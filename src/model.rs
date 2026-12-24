use serde::{Deserialize, Serialize};
use serde_bytes::ByteBuf;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifestInput {
    pub release_id: String,
    pub commit: String,
    pub source_date_epoch: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceIdentity {
    pub commit: String,
    pub source_date_epoch: i64,
    pub tracked: BTreeMap<String, String>,
    pub local: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OriginKind {
    Tracked,
    Generated,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OsEntry {
    pub path: String,
    pub size: usize,
    pub kind: OriginKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blob: Option<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseParts {
    pub release_id: String,
    pub source: SourceIdentity,
    pub pages: Vec<(String, ByteBuf)>,
    pub os: Vec<(String, ByteBuf)>,
    pub runtime: Vec<(String, ByteBuf)>,
}

