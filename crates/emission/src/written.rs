//! A value as a flow reads it: its datom, on one line.

use datom_codec::{Budget, Composing, Datom, Datomizable, Error, Path};
use protos::{Compactable, Protosizable};
use signal_flow::Delivered;

use crate::Part;

pub trait Written {
    fn written(&self) -> String;
}

impl<Value: Datomizable> Written for Value {
    fn written(&self) -> String {
        self.datomize(Vec::new()).protosize().compact()
    }
}

/// A part of a prompt, as a flow reads it: what is delivered by its own name,
/// and any other part under the name of its type.
pub struct Shown(pub Part);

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
