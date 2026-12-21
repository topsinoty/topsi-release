use crate::model::{Change, ChangeSet, ManifestInput, WorkspaceChange, WorkspaceKind};
use crate::ops::{collect_changes, create_manifest, secret_in, verify_manifest, zip_changes};
use serde_bytes::ByteBuf;
use std::io::Read;
use zip::ZipArchive;

#[test]
fn manifest_hashes_are_sha256_and_verification_reports_each_difference() {
    let input = ManifestInput {
        release_id: "release".into(),
        commit: "commit".into(),
        source_date_epoch: 0,
    };
    let manifest = create_manifest(vec![("/index.html".into(), b"abc".to_vec().into())], input)
        .expect("manifest");
    assert_eq!(
        manifest.files[0].sha256,
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    let changed = verify_manifest(
        vec![
            ("/index.html".into(), b"bad".to_vec().into()),
            ("/extra".into(), vec![].into()),
        ],
        manifest,
    );
    assert_eq!(changed.missing, Vec::<String>::new());
    assert_eq!(changed.extra, vec!["/extra"]);
    assert_eq!(changed.changed, vec!["/index.html"]);
}

#[test]
fn change_collection_keeps_the_latest_writes_and_rejects_private_files() {
    let changes = collect_changes(vec![
        WorkspaceChange {
            kind: WorkspaceKind::Write,
            path: "/srv/site/content/a.md".into(),
            value: Some(ByteBuf::from(b"old".to_vec())),
        },
        WorkspaceChange {
            kind: WorkspaceKind::Write,
            path: "/srv/site/content/a.md".into(),
            value: Some(ByteBuf::from(b"new".to_vec())),
        },
        WorkspaceChange {
            kind: WorkspaceKind::Write,
            path: "/home/visitor/notes".into(),
            value: Some(ByteBuf::from(b"private".to_vec())),
        },
        WorkspaceChange {
            kind: WorkspaceKind::Mkdir,
            path: "/srv/site/empty".into(),
            value: None,
        },
    ]);
    assert!(matches!(
        changes.changes.as_slice(),
        [Change::Write { path, content }] if path == "/srv/site/content/a.md" && content == "new"
    ));
    assert_eq!(changes.skipped[0].path, "/home/visitor/notes");
}

#[test]
fn change_archives_are_deterministic_and_keep_metadata_last() {
    let set = ChangeSet {
        base_release: "a".repeat(64),
        base_commit: "b".repeat(40),
        files: vec![
            Change::Write {
                path: "/srv/site/a.md".into(),
                content: "a".into(),
            },
            Change::Delete {
                path: "/srv/site/b.md".into(),
            },
        ],
    };
    let bytes = zip_changes(set.clone()).expect("zip");
    assert_eq!(bytes, zip_changes(set).expect("repeat zip"));
    let mut archive = ZipArchive::new(std::io::Cursor::new(bytes)).expect("archive");
    assert_eq!(
        archive.file_names().collect::<Vec<_>>(),
        vec!["files/os/srv/site/a.md", "changes.json"]
    );
    let mut metadata = String::new();
    archive
        .by_name("changes.json")
        .expect("metadata")
        .read_to_string(&mut metadata)
        .expect("read");
    assert!(metadata.contains("baseCommit"));
}

#[test]
fn secret_names_and_markers_are_owned_by_the_release_package() {
    assert!(secret_in("/etc/credentials.pem", "safe").is_some());
    assert!(secret_in("/etc/token", "token=ghp_abcd").is_some());
    assert!(secret_in("/srv/site/content/page.md", "ordinary text").is_none());
}
