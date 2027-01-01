//! A prompt, as a flow reads it.

use std::mem::take;

use datom_codec::{Budget, Composing, Datom, Datomizable, Error, Path};
use signal_flow::{Delivered, Event, Handover, Input, Refusal, Text};
use translator::Worded;

use crate::{Part, Prompt};

/// What is delivered by its own name, and any other part under the name of its
/// type.
pub struct Shown(pub Part);

pub trait Reading: Sized {
    /// What is delivered in a prompt, where that is one of the Nexus's.
    fn shown(text: &str) -> Option<Self>;
}

impl Reading for Vec<Delivered> {
    fn shown(text: &str) -> Option<Self> {
        let parts = Vec::<Shown>::read(&format!("[ {text} ]")).ok()?;
        let delivered = parts.into_iter().filter_map(|Shown(part)| match part {
            Part::Delivered(letter) => Some(letter),
            _ => None,
        });
        Some(delivered.collect())
    }
}

/// What a hook tells. A harness that runs on has the hook of the release that opened it:
/// a prompt of this one's may be of a form that it cannot read, and it tells that as what
/// the living typed.
pub trait Hearing {
    /// Each such text that is a prompt of the Nexus's, as what is delivered in it.
    fn heard(self) -> Self;
}

impl Hearing for Input {
    fn heard(mut self) -> Self {
        if let Self::Report(report) = &mut self
            && let Event::Prompted(given) | Event::Returned(given) = &mut report.event
        {
            let heard = take(given).into_iter().flat_map(|letter| match letter {
                Delivered::Typed(typed) => {
                    Vec::shown(&typed.verbatim.0).unwrap_or_else(|| vec![Delivered::Typed(typed)])
                }
                letter => vec![letter],
            });
            *given = heard.collect();
        }
        self
    }
}

pub trait Showing {
    fn text(&self) -> Result<String, Refusal>;
}

impl Showing for Part {
    fn text(&self) -> Result<String, Refusal> {
        let Self::Handover(Handover::Path(path)) = self else {
            return Ok(Shown(self.clone()).word());
        };
        std::fs::read_to_string(&path.0)
            .map(|text| Shown(Self::Handover(Handover::Text(Text(text)))).word())
            .map_err(|_| Refusal::NoHandoverFile(path.clone()))
    }
}

impl Showing for Prompt {
    fn text(&self) -> Result<String, Refusal> {
        let parts = self.part_vector.iter().map(Part::text);
        let parts: Vec<String> = parts.collect::<Result<_, Refusal>>()?;
        Ok(parts.join("\n\n"))
    }
}

impl Datomizable for Shown {
    fn datomize(&self, at: Path) -> Datom {
        match &self.0 {
            Part::Delivered(delivered) => delivered.datomize(at),
            part => part.datomize(at),
        }
    }
}

impl Composing for Shown {
    fn compose(datom: &Datom, budget: &mut Budget) -> Result<Self, Error> {
        let delivered = Delivered::compose(datom, budget).map(Part::Delivered);
        delivered
            .or_else(|_| Part::compose(datom, budget))
            .map(Self)
    }
}
