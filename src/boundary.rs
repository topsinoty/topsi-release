use crate::model;
use crate::wit;
use serde_bytes::ByteBuf;

pub fn files(items: Vec<(String, Vec<u8>)>) -> Vec<(String, ByteBuf)> {
    items
        .into_iter()
        .map(|(path, bytes)| (path, ByteBuf::from(bytes)))
        .collect()
}

pub fn listed(items: Vec<(String, ByteBuf)>) -> Vec<(String, Vec<u8>)> {
    items
        .into_iter()
        .map(|(path, bytes)| (path, bytes.into_vec()))
        .collect()
}

pub fn source(value: wit::SourceIdentity) -> model::SourceIdentity {
    model::SourceIdentity {
        commit: value.commit,
        source_date_epoch: value.source_date_epoch,
        tracked: value.tracked.into_iter().collect(),
        local: value.local.into_iter().collect(),
    }
}

pub fn parts(value: wit::ReleaseParts) -> model::ReleaseParts {
    model::ReleaseParts {
        release_id: value.release_id,
        source: source(value.source),
        pages: files(value.pages),
        os: files(value.os),
        runtime: files(value.runtime),
    }
}

