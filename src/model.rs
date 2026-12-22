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
}

#[derive(Serialize, Deserialize, Tsify)]
#[serde(rename_all = "camelCase")]
pub enum Effect {
    Files { files: Vec<(String, ByteBuf)> },
    Identity { value: String },
    Manifest { value: Manifest },
    Verification { value: Verification },
}

#[derive(Serialize, Deserialize, Tsify)]
pub struct State {}
