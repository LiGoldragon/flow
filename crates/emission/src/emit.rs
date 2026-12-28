//! Each emission, emitted.

use nexus::Unobserved;
use signal_flow::Refusal;
use translator::Worded;
use translator_contract::Emittable;

use crate::{Emission, Outcome};

/// One emission, made: what it gives, or why it could not be made.
pub trait Making {
    type Made;

    fn make(&self) -> Result<Self::Made, Refusal>;
}

impl Emittable for Emission {
    type Outcome = Outcome;

    fn emit(&self) -> Result<Outcome, Unobserved> {
        Ok(match self {
            Self::Open(open) => Outcome::Opening(open.make()),
            Self::Prompt(prompt) => Outcome::Prompting(prompt.make()),
            Self::Close(close) => Outcome::Closing(close.make()),
            Self::Note(note) => {
                eprintln!("{}", note.word());
                Outcome::Noted
            }
            Self::Listen(listen) => Outcome::Listening(listen.make()),
        })
    }
}
