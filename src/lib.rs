mod changes;
mod model;
mod package;

use model::{Config, Effect, Message, State};
use topsi_core::Package;

pub struct Release;

impl Package for Release {
    type Config = Config;
    type Message = Message;
    type Effect = Effect;
    type State = State;
    type Error = String;

    fn new(_config: Config) -> Result<Self, Self::Error> {
        Ok(Self)
    }

    fn step(&mut self, message: Message) -> Result<Vec<Effect>, Self::Error> {
        let effect = match message {
            Message::AssembleRelease { parts } => Effect::Files {
                files: package::assemble_release(parts)?,
            },
            Message::ReleaseId {
                source,
                locks,
                node,
                options,
            } => Effect::Identity {
                value: package::release_id(source, locks, node, options)?,
            },
            Message::CreateManifest { files, inputs } => Effect::Manifest {
                value: package::create_manifest(files, inputs)?,
            },
            Message::VerifyManifest { files, manifest } => Effect::Verification {
                value: package::verify_manifest(files, manifest),
            },
            Message::CollectChanges { changes } => Effect::Collected {
                value: changes::collect_changes(changes),
            },
            Message::RenderPatch { changes, base } => Effect::Patch {
                text: changes::render_patch(changes, base),
            },
            Message::ZipChanges { changes } => Effect::Archive {
                bytes: changes::zip_changes(changes)?,
            },
            Message::GroupByRepository { changes } => Effect::Groups {
                values: changes::groups(changes),
            },
            Message::SecretIn { path, text } => Effect::Secret {
                reason: changes::secret_in(&path, &text),
            },
            Message::Exclusion { path, bytes } => Effect::Excluded {
                reason: changes::exclusion(&path, bytes.as_ref().map(|v| v.as_ref())),
            },
            Message::IsText { bytes } => Effect::Text {
                value: changes::is_text(bytes.as_ref()),
            },
        };
        Ok(vec![effect])
    }

    fn save(&self) -> State {
        State {}
    }

    fn restore(_state: State) -> Result<Self, Self::Error> {
        Ok(Self)
    }
}

topsi_core::export!(Release);
