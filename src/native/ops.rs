use crate::model::{
    Change, ChangeSet, Collected, Manifest, ManifestFile, ManifestInput, OriginKind, OsEntry,
    ReleaseOptions, ReleaseParts, Skipped, SourceIdentity, Verification, WorkspaceChange,
    WorkspaceKind,
};
use serde::Serialize;
use serde_bytes::ByteBuf;
use sha2::{Digest, Sha256};
use similar::TextDiff;
use std::collections::BTreeMap;
use std::io::{Cursor, Write};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipWriter};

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

const MAX_FILE_BYTES: usize = 1024 * 1024;
const MAX_FILES: usize = 200;
const PERSONAL: [&str; 7] = [
    "/home/", "/tmp/", "/run/", "/proc/", "/sys/", "/dev/", "/mnt/",
];
const GENERATED: [&str; 3] = ["/var/", "/usr/share/applications/", "/opt/"];
const MARKERS: [&str; 11] = [
    "-----BEGIN RSA PRIVATE KEY",
    "-----BEGIN OPENSSH PRIVATE KEY",
    "-----BEGIN EC PRIVATE KEY",
    "-----BEGIN PRIVATE KEY",
    "ghp_",
    "gho_",
    "github_pat_",
    "AKIA",
    "xoxb-",
    "sk-ant-",
    "-----BEGIN DSA PRIVATE KEY",
];
const SECRET_NAMES: [&str; 7] = [
    ".env",
    ".npmrc",
    ".netrc",
    "id_rsa",
    "id_ed25519",
    ".pem",
    ".key",
];

fn is_file_path(path: &str) -> bool {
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

pub(crate) fn is_text(bytes: &[u8]) -> bool {
    !bytes.contains(&0) && std::str::from_utf8(bytes).is_ok()
}

pub(crate) fn secret_in(path: &str, text: &str) -> Option<String> {
    let name = path.rsplit('/').next().unwrap_or(path);
    if SECRET_NAMES
        .iter()
        .any(|suffix| name == *suffix || name.ends_with(suffix))
    {
        return Some("a file that usually holds secrets".into());
    }
    MARKERS
        .iter()
        .find(|marker| text.contains(**marker))
        .map(|marker| format!("text that looks like a secret ({})", marker.trim()))
}

pub(crate) fn exclusion(path: &str, bytes: Option<&[u8]>) -> Option<String> {
    if !is_file_path(path) {
        return Some("an invalid path".into());
    }
    if PERSONAL.iter().any(|prefix| path.starts_with(prefix)) {
        return Some("a personal or runtime file".into());
    }
    if GENERATED.iter().any(|prefix| path.starts_with(prefix)) {
        return Some("generated or installed output".into());
    }
    let bytes = bytes?;
    if bytes.len() > MAX_FILE_BYTES {
        return Some("larger than 1 MB".into());
    }
    if !is_text(bytes) {
        return Some("not UTF-8 text".into());
    }
    secret_in(path, std::str::from_utf8(bytes).ok()?)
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

pub(crate) fn collect_changes(changes: Vec<WorkspaceChange>) -> Collected {
    let mut latest = BTreeMap::new();
    for change in changes {
        if !matches!(change.kind, WorkspaceKind::Mkdir) {
            latest.insert(change.path.clone(), change);
        }
    }
    let mut kept = Vec::new();
    let mut skipped = Vec::new();
    for (path, change) in latest {
        let value = change.value.as_ref().map(|bytes| bytes.as_slice());
        if let Some(reason) = exclusion(&path, value) {
            skipped.push(Skipped { path, reason });
            continue;
        }
        match change.kind {
            WorkspaceKind::Write => {
                if let Some(bytes) = value
                    && let Ok(content) = String::from_utf8(bytes.to_vec())
                {
                    kept.push(Change::Write { path, content });
                }
            }
            WorkspaceKind::Remove => kept.push(Change::Delete { path }),
            WorkspaceKind::Mkdir => {}
        }
    }
    Collected {
        changes: kept,
        skipped,
    }
}

pub(crate) fn render_patch(changes: Vec<Change>, base: BTreeMap<String, Option<String>>) -> String {
    let mut output = String::new();
    for change in changes {
        let path = match &change {
            Change::Write { path, .. } | Change::Delete { path } => path,
        };
        let previous = base.get(path).and_then(Option::as_deref);
        let next = match &change {
            Change::Write { content, .. } => Some(content.as_str()),
            Change::Delete { .. } => None,
        };
        if previous == next {
            continue;
        }
        let repo = format!("os{path}");
        output.push_str(&format!("diff --git a/{repo} b/{repo}\n"));
        if previous.is_none() {
            output.push_str("new file mode 100644\n");
        } else if next.is_none() {
            output.push_str("deleted file mode 100644\n");
        }
        let before_name = if previous.is_some() {
            format!("a/{repo}")
        } else {
            "/dev/null".into()
        };
        let after_name = if next.is_some() {
            format!("b/{repo}")
        } else {
            "/dev/null".into()
        };
        let diff = TextDiff::from_lines(previous.unwrap_or(""), next.unwrap_or(""));
        output.push_str(
            &diff
                .unified_diff()
                .context_radius(3)
                .header(&before_name, &after_name)
                .to_string(),
        );
    }
    output
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ArchiveIndex {
    base_commit: String,
    base_release: String,
    deleted: Vec<String>,
    written: Vec<String>,
}

pub(crate) fn zip_changes(changes: ChangeSet) -> Result<ByteBuf, String> {
    if changes.files.len() > MAX_FILES {
        return Err("TOO_MANY_CHANGES".into());
    }
    let mut files = Vec::new();
    let mut written = Vec::new();
    let mut deleted = Vec::new();
    for change in changes.files {
        match change {
            Change::Write { path, content } => {
                written.push(format!("os{path}"));
                files.push((format!("files/os{path}"), content.into_bytes()));
            }
            Change::Delete { path } => deleted.push(format!("os{path}")),
        }
    }
    let index = ArchiveIndex {
        base_commit: changes.base_commit,
        base_release: changes.base_release,
        deleted,
        written,
    };
    let metadata = serde_json::to_vec(&index).map_err(|error| error.to_string())?;
    files.sort_by(|left, right| left.0.cmp(&right.0));
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Stored)
        .last_modified_time(DateTime::default());
    for (path, bytes) in files {
        writer
            .start_file(path, options)
            .map_err(|error| error.to_string())?;
        writer
            .write_all(&bytes)
            .map_err(|error| error.to_string())?;
    }
    writer
        .start_file("changes.json", options)
        .map_err(|error| error.to_string())?;
    writer
        .write_all(&metadata)
        .map_err(|error| error.to_string())?;
    writer
        .finish()
        .map(|cursor| cursor.into_inner().into())
        .map_err(|error| error.to_string())
}

pub(crate) fn groups(changes: Vec<Change>) -> Vec<(String, Vec<Change>)> {
    let mut result: Vec<(String, Vec<Change>)> = Vec::new();
    for change in changes {
        let path = match &change {
            Change::Write { path, .. } | Change::Delete { path } => path,
        };
        let mut parts = path.split('/').skip(1);
        let root = parts.next().unwrap_or("");
        let name = parts.next().unwrap_or("");
        let owner = parts.next().unwrap_or("");
        let repo = if root == "usr" && name == "src" {
            format!("package {owner}")
        } else {
            "topsinoty/portfolio".into()
        };
        if let Some((_, values)) = result.iter_mut().find(|(key, _)| *key == repo) {
            values.push(change);
        } else {
            result.push((repo, vec![change]));
        }
    }
    result
}
