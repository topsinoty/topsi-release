mod model;
mod ops;
#[cfg(test)]
mod tests;

use model::{Config, Effect, Message, State};
use topsi_core::Package;

pub struct Release;

impl Package for Release {
    type Config = Config;
    type Message = Message;
    type Effect = Effect;
    type State = State;
    type Error = String;

    fn new(_: Config) -> Result<Self, Self::Error> {
        Ok(Self)
    }

    fn step(&mut self, message: Message) -> Result<Vec<Effect>, Self::Error> {
        let effect = match message {
            Message::ReleaseId {
                source,
                locks,
                node,
                options,
            } => Effect::Identity {
                value: ops::release_id(source, locks, node, options)?,
            },
            Message::AssembleRelease { parts } => Effect::Files {
                files: ops::assemble_release(parts)?,
            },
            Message::CreateManifest { files, inputs } => Effect::Manifest {
                value: ops::create_manifest(files, inputs)?,
            },
            Message::VerifyManifest { files, manifest } => Effect::Verification {
                value: ops::verify_manifest(files, manifest),
            },
            Message::CollectChanges { changes } => Effect::Collected {
                value: ops::collect_changes(changes),
            },
            Message::RenderPatch { changes, base } => Effect::Patch {
                text: ops::render_patch(changes, base),
            },
            Message::ZipChanges { changes } => Effect::Archive {
                bytes: ops::zip_changes(changes)?,
            },
            Message::Exclusion { path, bytes } => Effect::Excluded {
                reason: ops::exclusion(&path, bytes.as_ref().map(|value| value.as_slice())),
            },
            Message::IsText { bytes } => Effect::Text {
                value: ops::is_text(&bytes),
            },
            Message::GroupByRepository { changes } => Effect::Groups {
                values: ops::groups(changes),
            },
            Message::SecretIn { path, text } => Effect::Secret {
                reason: ops::secret_in(&path, &text),
            },
        };
        Ok(vec![effect])
    }

    fn save(&self) -> State {
        State {}
    }

    fn restore(_: State) -> Result<Self, Self::Error> {
        Ok(Self)
    }
}

topsi_core::export!(Release);
