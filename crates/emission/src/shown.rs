//! A part of a prompt, as a flow reads it.

use datom_codec::{Budget, Composing, Datom, Datomizable, Error, Path};
use signal_flow::{Delivered, Handover, Refusal, Text};

use crate::Part;
use crate::emit::Making;

/// What is delivered by its own name, and any other part under the name of its
/// type.
pub struct Shown(pub Part);

impl Making for Part {
    type Made = Shown;

    fn make(&self) -> Result<Shown, Refusal> {
        let Self::Handover(Handover::Path(path)) = self else {
            return Ok(Shown(self.clone()));
        };
        std::fs::read_to_string(&path.0)
            .map(|text| Shown(Self::Handover(Handover::Text(Text(text)))))
            .map_err(|_| Refusal::NoHandoverFile(path.clone()))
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
