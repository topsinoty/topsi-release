use serde::{Deserialize, Serialize};
use serde_bytes::ByteBuf;
use std::collections::BTreeMap;
use tsify::Tsify;

#[derive(Clone, Debug, Serialize, Deserialize, Tsify)]
#[serde(rename_all = "camelCase")]
pub struct ManifestInput {
    pub release_id: String,
    pub commit: String,
    pub source_date_epoch: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize, Tsify)]
#[serde(rename_all = "camelCase")]
#[tsify(hashmap_as_object)]
pub struct SourceIdentity {
    pub commit: String,
    pub source_date_epoch: i64,
    pub tracked: BTreeMap<String, String>,
    pub local: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Tsify)]
#[serde(rename_all = "lowercase")]
pub enum OriginKind {
    Tracked,
    Generated,
    Installed,
}

#[derive(Clone, Debug, Serialize, Deserialize, Tsify)]
#[serde(rename_all = "camelCase")]
pub struct OsEntry {
    pub path: String,
    pub size: usize,
    pub sha256: String,
    pub kind: OriginKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[tsify(optional)]
    pub blob: Option<String>,
}

#[derive(Serialize, Deserialize, Tsify)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseParts {
    pub release_id: String,
    pub source: SourceIdentity,
    pub pages: Vec<(String, ByteBuf)>,
    pub os: Vec<(String, ByteBuf)>,
    pub installed: Vec<(String, ByteBuf)>,
    pub runtime: Vec<(String, ByteBuf)>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Tsify)]
#[serde(untagged)]
pub enum Profiles {
    All(String),
    List(Vec<String>),
}

#[derive(Clone, Debug, Serialize, Deserialize, Tsify)]
#[serde(rename_all = "camelCase")]
#[tsify(hashmap_as_object)]
pub struct ReleaseOptions {
    #[tsify(type = "\"all\" | string[]")]
    pub profiles: Profiles,
    pub origin: String,
    pub base: String,
    pub features: BTreeMap<String, bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[tsify(optional)]
    pub origins: Option<BTreeMap<String, String>>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Tsify)]
pub struct ManifestFile {
    pub path: String,
    pub size: usize,
    pub sha256: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Tsify)]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
    pub release_id: String,
    pub commit: String,
    pub source_date_epoch: i64,
    pub files: Vec<ManifestFile>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Tsify)]
pub struct Verification {
    pub ok: bool,
    pub missing: Vec<String>,
    pub extra: Vec<String>,
    pub changed: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Tsify)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ReleaseChange {
    Write { path: String, content: String },
    Delete { path: String },
}

#[derive(Clone, Debug, Serialize, Deserialize, Tsify)]
#[serde(rename_all = "camelCase")]
pub struct ChangeSet {
    pub base_release: String,
    pub base_commit: String,
    pub files: Vec<ReleaseChange>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Tsify)]
#[serde(rename_all = "lowercase")]
pub enum WorkspaceKind {
    Write,
    Remove,
    Mkdir,
}

#[derive(Clone, Debug, Serialize, Deserialize, Tsify)]
pub struct WorkspaceChange {
    #[serde(rename = "type")]
    pub kind: WorkspaceKind,
    pub path: String,
    #[serde(default)]
    #[tsify(optional)]
    pub value: Option<ByteBuf>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Tsify)]
pub struct Skipped {
    pub path: String,
    pub reason: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Tsify)]
pub struct Collected {
    pub changes: Vec<ReleaseChange>,
    pub skipped: Vec<Skipped>,
}

#[derive(Serialize, Deserialize, Tsify)]
pub struct Config {}

#[derive(Serialize, Deserialize, Tsify)]
#[serde(rename_all = "camelCase")]
pub enum Message {
    AssembleRelease {
        parts: ReleaseParts,
    },
    ReleaseId {
        source: SourceIdentity,
        locks: Vec<(String, ByteBuf)>,
        node: String,
        options: ReleaseOptions,
    },
    CreateManifest {
        files: Vec<(String, ByteBuf)>,
        inputs: ManifestInput,
    },
    VerifyManifest {
        files: Vec<(String, ByteBuf)>,
        manifest: Manifest,
    },
    CollectChanges {
        changes: Vec<WorkspaceChange>,
    },
    RenderPatch {
        changes: Vec<ReleaseChange>,
        base: BTreeMap<String, Option<String>>,
    },
    ZipChanges {
        changes: ChangeSet,
    },
    GroupByRepository {
        changes: Vec<ReleaseChange>,
    },
    SecretIn {
        path: String,
        text: String,
    },
    Exclusion {
        path: String,
        #[tsify(optional)]
        bytes: Option<ByteBuf>,
    },
    IsText {
        bytes: ByteBuf,
    },
}

#[derive(Serialize, Deserialize, Tsify)]
#[serde(rename_all = "camelCase")]
pub enum Effect {
    Files {
        files: Vec<(String, ByteBuf)>,
    },
    Identity {
        value: String,
    },
    Manifest {
        value: Manifest,
    },
    Verification {
        value: Verification,
    },
    Collected {
        value: Collected,
    },
    Patch {
        text: String,
    },
    Archive {
        #[tsify(type = "Uint8Array")]
        bytes: ByteBuf,
    },
    Excluded {
        reason: Option<String>,
    },
    Text {
        value: bool,
    },
    Groups {
        values: Vec<(String, Vec<ReleaseChange>)>,
    },
    Secret {
        reason: Option<String>,
    },
}

#[derive(Serialize, Deserialize, Tsify)]
pub struct State {}
