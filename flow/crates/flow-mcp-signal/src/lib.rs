//! Two tagged entrances, layered over the unchanged ordinary and meta
//! Signals. Their greetings select their frame types before request decoding.

// Keep the existing domain outputs unboxed in the generated reply.
#![allow(clippy::large_enum_variant)]

include!(concat!(env!("OUT_DIR"), "/ingresses.rs"));

pub mod retained_0_95;
pub mod retained_0_96;
pub mod retained_0_97;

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

    /// The four current entrances and the four Flow 0.97.0 to 0.97.3 spoke,
    /// direct and tagged, each greet with a digest of its own, so a greeting
    /// selects exactly one of them.
    #[test]
    fn the_current_and_the_0_97_entrances_have_distinct_contract_digests() {
        let digests = [
            signal_flow::Input::contract_digest(),
            meta_signal_flow::Input::contract_digest(),
            ordinary::FromFlowId::contract_digest(),
            meta::FromFlowId::contract_digest(),
            signal_flow_090::Input::contract_digest(),
            meta_signal_flow_140::Input::contract_digest(),
            retained_0_97::ordinary::FromFlowId::contract_digest(),
            retained_0_97::meta::FromFlowId::contract_digest(),
        ];
        assert_eq!(digests.iter().collect::<BTreeSet<_>>().len(), digests.len());
    }
}
