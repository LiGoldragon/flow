//! Each emission, emitted.

use nexus::Unobserved;
use signal_flow::{Refusal, Text};
use translator::Worded;
use translator_contract::Emittable;

use crate::{Emission, Outcome, ReadHandover};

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
            Self::ReadHandover(read) => Outcome::Reading(read.make()),
            Self::Note(note) => {
                eprintln!("{}", note.word());
                Outcome::Noted
            }
        })
    }
}

impl Making for ReadHandover {
    type Made = Text;

    fn make(&self) -> Result<Text, Refusal> {
        std::fs::read_to_string(&self.0.0)
            .map(Text)
            .map_err(|_| Refusal::NoHandoverFile(self.0.clone()))
    }
}
