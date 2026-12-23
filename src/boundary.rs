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

pub fn options(value: wit::ReleaseOptions) -> model::ReleaseOptions {
    model::ReleaseOptions {
        profiles: match value.profiles {
            wit::Profiles::All => model::Profiles::All("all".into()),
            wit::Profiles::Only(names) => model::Profiles::List(names),
        },
        origin: value.origin,
        base: value.base,
        features: value.features.into_iter().collect(),
    }
}

pub fn inputs(value: wit::ManifestInput) -> model::ManifestInput {
    model::ManifestInput {
        release_id: value.release_id,
        commit: value.commit,
        source_date_epoch: value.source_date_epoch,
    }
}

pub fn manifest(value: wit::Manifest) -> Result<model::Manifest, String> {
    Ok(model::Manifest {
        release_id: value.release_id,
        commit: value.commit,
        source_date_epoch: value.source_date_epoch,
        files: value
            .files
            .into_iter()
            .map(|file| {
                Ok(model::ManifestFile {
                    path: file.path,
                    size: usize::try_from(file.size).map_err(|error| error.to_string())?,
                    sha256: file.sha256,
                })
            })
            .collect::<Result<_, String>>()?,
    })
}

pub fn manifested(value: model::Manifest) -> Result<wit::Manifest, String> {
    Ok(wit::Manifest {
        release_id: value.release_id,
        commit: value.commit,
        source_date_epoch: value.source_date_epoch,
        files: value
            .files
            .into_iter()
            .map(|file| {
                Ok(wit::ManifestFile {
                    size: u32::try_from(file.size)
                        .map_err(|_| format!("FILE_TOO_LARGE: {}", file.path))?,
                    path: file.path,
                    sha256: file.sha256,
                })
            })
            .collect::<Result<_, String>>()?,
    })
}

pub fn verification(value: model::Verification) -> wit::Verification {
    wit::Verification {
        ok: value.ok,
        missing: value.missing,
        extra: value.extra,
        changed: value.changed,
    }
}
