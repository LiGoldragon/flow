use datom_codec::Datomizable;
use protos::{Protosizable, Textualizable};

/// Flow's own spelling of a value, independent of the place-file codec.
pub(crate) trait WritesFlowDatom {
    fn flow_datom(&self) -> String;
}

impl<T: Datomizable> WritesFlowDatom for T {
    fn flow_datom(&self) -> String {
        self.datomize(Vec::new()).protosize().textualize()
    }
}
