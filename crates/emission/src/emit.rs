//! Each emission, emitted: by the way into the harness it is for.

use nexus::Unobserved;
use signal_flow::{FlowId, Refusal};
use translator::Worded;
use translator_contract::Emittable;

use crate::shown::Showing;
use crate::tuned::Declared;
use crate::tuning::{Harness, Tuning};
use crate::{Close, Emission, Find, Open, Opened, Outcome, Prompt, Put, Rest, Seat, Still};

/// A way into a harness: a flow is started there by it, and reached.
pub trait Harnessing {
    fn open(&self, open: &Open) -> Result<Opened, Refusal>;

    /// Puts in the text of this prompt.
    fn prompt(&self, prompt: &Prompt, text: String) -> Result<Put, Refusal>;

    /// Waits until the flow there rests.
    fn rest(&self, seat: &Seat) -> Result<Still, Refusal>;

    fn close(&self, close: &Close) -> Result<(), Refusal>;

    /// The flows whose harness is there, of these. Where nobody is there to say so,
    /// none is.
    fn find(&self, seats: &[&Seat]) -> Result<Vec<FlowId>, Refusal>;
}

trait Finding {
    /// Those of them that are there, in whichever harness.
    fn found(&self, find: &Find) -> Result<Vec<FlowId>, Refusal>;
}

impl Finding for Tuning {
    fn found(&self, find: &Find) -> Result<Vec<FlowId>, Refusal> {
        let mut found = Vec::new();
        for Harness { target, .. } in &self.harness_vector {
            let seats = find.0.iter().filter(|seat| seat.target == *target);
            let seats: Vec<&Seat> = seats.collect();
            if !seats.is_empty() {
                found.append(&mut self.way(target)?.find(&seats)?);
            }
        }
        Ok(found)
    }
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
            Self::Find(find) => {
                let found = tuning.as_ref().map_err(Refusal::clone);
                Outcome::Finding(found.and_then(|tuning| tuning.found(find)))
            }
            Self::Note(note) => {
                eprintln!("{}", note.word());
                Outcome::Noted
            }
        })
    }
}
