//! Two tagged entrances, layered over the unchanged ordinary and meta
//! Signals. Their greetings select their frame types before request decoding.

// Keep the existing domain outputs unboxed in the generated reply.
#![allow(clippy::large_enum_variant)]

include!(concat!(env!("OUT_DIR"), "/ingresses.rs"));

pub mod retained_0_90;
pub mod retained_0_95;
pub mod retained_0_96;
pub mod retained_0_97;
pub mod retained_meta_0_153;

macro_rules! contract {
    ($name:ident, $file:literal, $($base:ident),+) => {
        impl signal::Contracted for $name::FromFlowId {
            const CONTRACT_SOURCE: &'static str =
                include_str!(concat!("../ethos/", $file, ".ethos"));

            fn greeting() -> signal::Handshake {
                // The projection imports the base types, and the meta base
                // nests the ordinary one. Fingerprint every source so changes
                // to nested wire types change this greeting.
                signal::Handshake::of_source(&[Self::CONTRACT_SOURCE, $($base::ETHOS),+].join("\n"))
            }
        }
    };
}

// flow-ethos is fingerprinted too: a faculty's name is a flow-ethos type, and
// the ordinary Ethos text did not change when the name became a struct.
contract!(ordinary, "ordinary", signal_flow, flow_ethos);
contract!(meta, "meta", meta_signal_flow, signal_flow, flow_ethos);

#[cfg(test)]
mod tests {
    use super::*;
    use signal::Contracted;
    use std::collections::BTreeSet;

    #[test]
    fn the_four_entrances_have_distinct_contract_digests() {
        assert_eq!(
            BTreeSet::from([
                signal_flow::Input::contract_digest(),
                meta_signal_flow::Input::contract_digest(),
                ordinary::FromFlowId::contract_digest(),
                meta::FromFlowId::contract_digest(),
            ])
            .len(),
            4,
        );
    }
}
