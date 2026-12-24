mod boundary;
mod model;
mod package;

wit_bindgen::generate!({
    path: ["../../os/share/interfaces/core@1.wit", "../../os/share/interfaces/release@1.wit"],
    world: "topsi:release/releaser",
    generate_all,
});

use exports::topsi::release::release as wit_release;
use topsi_core::Package;

mod wit {
    pub use crate::exports::topsi::release::release::*;
}

pub struct Release;

impl Package for Release {
    type Config = ();
    type Message = wit::Message;
    type Effect = wit::Effect;
    type State = ();
    type Error = String;

    fn new((): ()) -> Result<Self, Self::Error> {
        Ok(Self)
    }

    fn step(&mut self, message: wit::Message) -> Result<Vec<wit::Effect>, Self::Error> {
        let effect = match message {
            wit::Message::AssembleRelease(parts) => wit::Effect::Files(boundary::listed(
                package::assemble_release(boundary::parts(parts))?,
            )),
        };
        Ok(vec![effect])
    }

    fn save(&self) {}

    fn restore((): ()) -> Result<Self, Self::Error> {
        Ok(Self)
    }
}

topsi_core::component!(Release, wit_release, without config or state);
