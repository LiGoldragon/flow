//! Each emission, emitted: by the way into the harness it is for.

use nexus::Unobserved;
use signal_flow::Refusal;
use translator::Worded;
use translator_contract::Emittable;

use crate::shown::Showing;
use crate::tuned::Declared;
use crate::tuning::Tuning;
use crate::{Close, Emission, Open, Opened, Outcome, Prompt, Put, Rest, Seat, Still};

/// A way into a harness: a flow is started there by it, and reached.
pub trait Harnessing {
    fn open(&self, open: &Open) -> Result<Opened, Refusal>;

    /// Puts in the text of this prompt.
    fn prompt(&self, prompt: &Prompt, text: String) -> Result<Put, Refusal>;

    /// Waits until the flow there rests.
    fn rest(&self, seat: &Seat) -> Result<Still, Refusal>;

    fn close(&self, close: &Close) -> Result<(), Refusal>;
}

impl Emittable for Emission {
    type Outcome = Outcome;

    fn emit(&self) -> Result<Outcome, Unobserved> {
        let tuning = Tuning::held();
        let way = |target| tuning.as_ref().map_err(Refusal::clone)?.way(target);
        Ok(match self {
            Self::Open(open) => {
                let opened = way(&open.target).and_then(|way| way.open(open));
                Outcome::Opening(opened)
            }
            Self::Prompt(prompt) => {
                let put = way(&prompt.seat.target);
                Outcome::Prompting(put.and_then(|way| way.prompt(prompt, prompt.text()?)))
            }
            Self::Rest(Rest(seat)) => {
                let still = way(&seat.target).and_then(|way| way.rest(seat));
                Outcome::Resting(still)
            }
            Self::Close(close) => {
                let closed = way(&close.seat.target).and_then(|way| way.close(close));
                Outcome::Closing(closed.map(|()| close.seat.flow_id.clone()))
            }
            Self::Note(note) => {
                eprintln!("{}", note.word());
                Outcome::Noted
            }
        })
    }
}
