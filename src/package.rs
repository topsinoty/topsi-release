use crate::model::{ManifestInput, OriginKind, OsEntry, ReleaseParts};
use serde::Serialize;
use serde_bytes::ByteBuf;
use std::collections::BTreeMap;

fn canonical_bytes<T: Serialize>(value: &T) -> Result<ByteBuf, String> {
    let value = serde_json::to_value(value).map_err(|error| error.to_string())?;
    serde_json::to_vec(&value)
        .map(ByteBuf::from)
        .map_err(|error| error.to_string())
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

pub(crate) fn assemble_release(parts: ReleaseParts) -> Result<Vec<(String, ByteBuf)>, String> {
    let mut os_files = parts.os;
    os_files.sort_by(|left, right| left.0.cmp(&right.0));
    let mut payload = parts.pages.iter().cloned().collect::<BTreeMap<_, _>>();
    payload.extend(parts.runtime);
    let mut index = Vec::new();
    for (path, bytes) in &os_files {
        let tracked = parts.source.tracked.get(&format!("os{path}"));
        let kind = if tracked.is_some() {
            OriginKind::Tracked
        } else {
            OriginKind::Generated
        };
        let blob = tracked
            .and_then(|value| value.split_once(' '))
            .map(|(_, rest)| rest.split(' ').next().unwrap_or("").to_owned());
        index.push(OsEntry {
            path: path.clone(),
            size: bytes.len(),
            kind,
            blob,
        });
    }
    payload.insert("/_os/index.json".into(), canonical_bytes(&index)?);
    for (path, bytes) in os_files {
        payload.insert(format!("/_os{path}"), bytes);
    }
    if let Some(path) = payload.keys().find(|path| !is_file_path(path)) {
        return Err(format!("INVALID_PATH: {path}"));
    }
    let manifest = ManifestInput {
        release_id: parts.release_id.clone(),
        commit: parts.source.commit,
        source_date_epoch: parts.source.source_date_epoch,
    };
    let root = format!("/releases/{}", parts.release_id);
    let mut output = parts.pages.into_iter().collect::<BTreeMap<_, _>>();
    for (path, bytes) in payload {
        output.insert(format!("{root}{path}"), bytes);
    }
    output.insert(format!("{root}/manifest.json"), canonical_bytes(&manifest)?);
    let pointer = serde_json::json!({
        "releaseId": parts.release_id,
        "published": [parts.release_id],
    });
    output.insert("/_build.json".into(), canonical_bytes(&pointer)?);
    Ok(output.into_iter().collect())
}
