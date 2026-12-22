use super::package::is_file_path;
use crate::model::{ChangeSet, Collected, ReleaseChange, Skipped, WorkspaceChange, WorkspaceKind};
use serde::Serialize;
use serde_bytes::ByteBuf;
use similar::TextDiff;
use std::collections::BTreeMap;
use std::io::{Cursor, Write};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipWriter};

const MAX_FILE_BYTES: usize = 1024 * 1024;
const MAX_FILES: usize = 200;
const PERSONAL: [&str; 7] = [
    "/home/", "/tmp/", "/run/", "/proc/", "/sys/", "/dev/", "/mnt/",
];
const GENERATED: [&str; 4] = [
    "/var/",
    "/usr/share/applications/",
    "/opt/",
    "/etc/packages.lock",
];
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
                    kept.push(ReleaseChange::Write { path, content });
                }
            }
            WorkspaceKind::Remove => kept.push(ReleaseChange::Delete { path }),
            WorkspaceKind::Mkdir => {}
        }
    }
    Collected {
        changes: kept,
        skipped,
    }
}

pub(crate) fn render_patch(
    changes: Vec<ReleaseChange>,
    base: BTreeMap<String, Option<String>>,
) -> String {
    let mut output = String::new();
    for change in changes {
        let path = match &change {
            ReleaseChange::Write { path, .. } | ReleaseChange::Delete { path } => path,
        };
        let previous = base.get(path).and_then(Option::as_deref);
        let next = match &change {
            ReleaseChange::Write { content, .. } => Some(content.as_str()),
            ReleaseChange::Delete { .. } => None,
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
            ReleaseChange::Write { path, content } => {
                written.push(format!("os{path}"));
                files.push((format!("files/os{path}"), content.into_bytes()));
            }
            ReleaseChange::Delete { path } => deleted.push(format!("os{path}")),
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

pub(crate) fn groups(changes: Vec<ReleaseChange>) -> Vec<(String, Vec<ReleaseChange>)> {
    let mut result: Vec<(String, Vec<ReleaseChange>)> = Vec::new();
    for change in changes {
        let path = match &change {
            ReleaseChange::Write { path, .. } | ReleaseChange::Delete { path } => path,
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
