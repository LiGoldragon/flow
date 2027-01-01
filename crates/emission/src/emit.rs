//! Each emission, emitted: by the way into the harness it is for.

use nexus::Unobserved;
use signal_flow::{FlowId, Refusal};
use translator::Worded;
use translator_contract::Emittable;

use crate::alone::{Alone, Taking};
use crate::left::Relaying;
use crate::session::Beginning;
use crate::shown::Showing;
use crate::tuned::Declared;
use crate::tuning::{Harness, Tuning};
use crate::{Close, Emission, Find, Open, Opened, Outcome, Prompt, Put, Rest, Seat, Still, Title};

/// Who asked for one may have ended since, and another asks for it once more: what
/// the first began is done before the second looks at what is there.
static OPENING: Alone = Alone::nobody();

/// A way into a harness: a flow is started there by it, and reached.
pub trait Harnessing {
    fn open(&self, open: &Open) -> Result<Opened, Refusal>;

    /// Puts in the text of this prompt.
    fn prompt(&self, prompt: &Prompt, text: String) -> Result<Put, Refusal>;

    /// Waits until the flow there rests.
    fn rest(&self, seat: &Seat) -> Result<Still, Refusal>;

    fn close(&self, close: &Close) -> Result<(), Refusal>;

    /// Where those of these flows are whose harness is there. Where nobody is there to
    /// say so, none is.
    fn find(&self, seats: &[&Seat]) -> Result<Vec<Seat>, Refusal>;

    /// Gives a flow that is there this title.
    fn title(&self, title: &Title) -> Result<Put, Refusal>;
}

trait Finding {
    /// Those of them that are there, in whichever harness.
    fn found(&self, find: &Find) -> Result<Vec<Seat>, Refusal>;
}

impl Finding for Tuning {
    fn found(&self, find: &Find) -> Result<Vec<Seat>, Refusal> {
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

trait Following {
    /// The flow whose harness this gives to, or waits for, or ends, or opens anew.
    fn followed(&self) -> Option<&FlowId>;
}

impl Following for Emission {
    fn followed(&self) -> Option<&FlowId> {
        match self {
            Self::Open(open) => open.current_option.as_ref().map(|before| &before.flow_id),
            Self::Prompt(Prompt { seat, .. })
            | Self::Rest(Rest(seat))
            | Self::Close(Close { seat, .. })
            | Self::Title(Title { seat, .. }) => Some(&seat.flow_id),
            Self::Find(_) | Self::Note(_) => None,
        }
    }
}

impl Emittable for Emission {
    type Outcome = Outcome;

    fn emit(&self) -> Result<Outcome, Unobserved> {
        let tuning = Tuning::held();
        if let (Ok(tuning), Some(flow)) = (&tuning, self.followed()) {
            tuning.directory.relay(flow);
        }
        let way = |target| tuning.as_ref().map_err(Refusal::clone)?.way(target);
        Ok(match self {
            Self::Open(open) => {
                let current = open.current_option.as_ref();
                let flow = current.map_or_else(|| open.session_id.flow(), |it| it.flow_id.clone());
                let opens = || way(&open.target).and_then(|way| way.open(open));
                Outcome::Opening(OPENING.alone(&flow, opens))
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
                let flow = &close.seat.flow_id;
                let closes = || way(&close.seat.target).and_then(|way| way.close(close));
                let closed = OPENING.alone(flow, closes);
                Outcome::Closing(closed.map(|()| flow.clone()))
            }
            Self::Find(find) => {
                let found = tuning.as_ref().map_err(Refusal::clone);
                Outcome::Finding(found.and_then(|tuning| tuning.found(find)))
            }
            Self::Title(title) => {
                let titles = || way(&title.seat.target).and_then(|way| way.title(title));
                Outcome::Titling(OPENING.alone(&title.seat.flow_id, titles))
            }
            Self::Note(note) => {
                eprintln!("{}", note.word());
                Outcome::Noted
            }
        })
    }
}
