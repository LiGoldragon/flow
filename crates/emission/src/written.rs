//! A value as a flow reads it: its datom, on one line.

use datom_codec::Datomizable;
use protos::{Compactable, Protosizable};

pub trait Written {
    fn written(&self) -> String;
}

impl<Value: Datomizable> Written for Value {
    fn written(&self) -> String {
        self.datomize(Vec::new()).protosize().compact()
    }
}
