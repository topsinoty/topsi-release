use crate::model::{
    Manifest, ManifestFile, ManifestInput, OriginKind, OsEntry, ReleaseOptions, ReleaseParts,
    SourceIdentity, Verification,
};
use serde::Serialize;
use serde_bytes::ByteBuf;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

fn canonical_bytes<T: Serialize>(value: &T) -> Result<ByteBuf, String> {
    let value = serde_json::to_value(value).map_err(|error| error.to_string())?;
    serde_json::to_vec(&value)
        .map(ByteBuf::from)
        .map_err(|error| error.to_string())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ReleaseIdentity<'a> {
    commit: &'a str,
    source_date_epoch: i64,
    tracked: &'a BTreeMap<String, String>,
    local: &'a BTreeMap<String, String>,
    locks: BTreeMap<String, String>,
    node: &'a str,
    options: &'a ReleaseOptions,
}

pub(crate) fn release_id(
    source: SourceIdentity,
    locks: Vec<(String, ByteBuf)>,
    node: String,
    options: ReleaseOptions,
) -> Result<String, String> {
    if matches!(&options.profiles, crate::model::Profiles::All(value) if value != "all") {
        return Err("INVALID_PROFILES".into());
    }
    let locks = locks
        .into_iter()
        .map(|(path, bytes)| (path, fingerprint(&bytes).sha256))
        .collect();
    let data = ReleaseIdentity {
        commit: &source.commit,
        source_date_epoch: source.source_date_epoch,
        tracked: &source.tracked,
        local: &source.local,
        locks,
        node: &node,
        options: &options,
    };
    let bytes = canonical_bytes(&data)?;
    let hash = Sha256::digest(&bytes);
    Ok(hash.iter().map(|byte| format!("{byte:02x}")).collect())
}

pub(crate) fn is_file_path(path: &str) -> bool {
    path.starts_with('/')
        && path.encode_utf16().count() <= 4096
        && !path.chars().any(|character| {
            character < ' ' || matches!(character, '\u{7f}' | '\\' | '%' | '?' | '#')
        })
        && path
            .split('/')
            .skip(1)
            .all(|part| !matches!(part, "" | "." | ".."))
}

fn fingerprint(bytes: &[u8]) -> ManifestFile {
    let hash = Sha256::digest(bytes);
    let sha256 = hash.iter().map(|byte| format!("{byte:02x}")).collect();
    ManifestFile {
        path: String::new(),
        size: bytes.len(),
        sha256,
    }
}

pub(crate) fn create_manifest(
    files: Vec<(String, ByteBuf)>,
    inputs: ManifestInput,
) -> Result<Manifest, String> {
    let mut sorted = BTreeMap::new();
    for (path, bytes) in files {
        if !is_file_path(&path) {
            return Err(format!("INVALID_PATH: {path}"));
        }
        if sorted.insert(path.clone(), bytes).is_some() {
            return Err(format!("DUPLICATE_PATH: {path}"));
        }
    }
    let files = sorted
        .into_iter()
        .map(|(path, bytes)| {
            let mut item = fingerprint(&bytes);
            item.path = path;
            item
        })
        .collect();
    Ok(Manifest {
        release_id: inputs.release_id,
        commit: inputs.commit,
        source_date_epoch: inputs.source_date_epoch,
        files,
    })
}

pub(crate) fn assemble_release(parts: ReleaseParts) -> Result<Vec<(String, ByteBuf)>, String> {
    let mut os_files = parts.os;
    os_files.sort_by(|left, right| left.0.cmp(&right.0));
    let installed = parts
        .installed
        .iter()
        .map(|(path, _)| path.as_str())
        .collect::<std::collections::BTreeSet<_>>();
    let mut payload = parts.pages.iter().cloned().collect::<BTreeMap<_, _>>();
    payload.extend(parts.runtime);
    let mut index = Vec::new();
    for (path, bytes) in &os_files {
        let tracked = parts.source.tracked.get(&format!("os{path}"));
        let kind = if installed.contains(path.as_str()) {
            OriginKind::Installed
        } else if tracked.is_some() {
            OriginKind::Tracked
        } else {
            OriginKind::Generated
        };
        let blob = tracked
            .and_then(|value| value.split_once(' '))
            .map(|(_, rest)| rest.split(' ').next().unwrap_or("").to_owned());
        let mut file = fingerprint(bytes);
        file.path = path.clone();
        index.push(OsEntry {
            path: path.clone(),
            size: file.size,
            sha256: file.sha256,
            kind,
            blob,
        });
    }
    payload.insert("/_os/index.json".into(), canonical_bytes(&index)?);
    for (path, bytes) in os_files {
        payload.insert(format!("/_os{path}"), bytes);
    }
    let manifest = create_manifest(
        payload
            .iter()
            .map(|(path, bytes)| (path.clone(), bytes.clone()))
            .collect(),
        ManifestInput {
            release_id: parts.release_id.clone(),
            commit: parts.source.commit,
            source_date_epoch: parts.source.source_date_epoch,
        },
    )?;
    let manifest = canonical_bytes(&manifest)?;
    let root = format!("/releases/{}", parts.release_id);
    let mut output = parts.pages.into_iter().collect::<BTreeMap<_, _>>();
    for (path, bytes) in payload {
        output.insert(format!("{root}{path}"), bytes);
    }
    let manifest_path = format!("{root}/manifest.json");
    output.insert(manifest_path.clone(), manifest.clone());
    let pointer = serde_json::json!({
        "releaseId": parts.release_id,
        "manifest": manifest_path,
        "sha256": fingerprint(&manifest).sha256,
    });
    let record = canonical_bytes(&pointer)?;
    output.insert(format!("{root}/_build.json"), record.clone());
    output.insert("/_build.json".into(), record);
    Ok(output.into_iter().collect())
}

pub(crate) fn verify_manifest(files: Vec<(String, ByteBuf)>, manifest: Manifest) -> Verification {
    let actual = files.into_iter().collect::<BTreeMap<_, _>>();
    let expected = manifest
        .files
        .into_iter()
        .map(|file| (file.path.clone(), file))
        .collect::<BTreeMap<_, _>>();
    let missing: Vec<String> = expected
        .keys()
        .filter(|path| !actual.contains_key(*path))
        .cloned()
        .collect();
    let extra: Vec<String> = actual
        .keys()
        .filter(|path| !expected.contains_key(*path))
        .cloned()
        .collect();
    let changed = actual
        .iter()
        .filter_map(|(path, bytes)| {
            expected.get(path).and_then(|file| {
                let current = fingerprint(bytes);
                (file.size != current.size || file.sha256 != current.sha256).then(|| path.clone())
            })
        })
        .collect::<Vec<_>>();
    let ok = missing.is_empty() && extra.is_empty() && changed.is_empty();
    Verification {
        ok,
        missing,
        extra,
        changed,
    }
}
