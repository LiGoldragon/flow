//! Two tagged entrances, layered over the unchanged ordinary and meta
//! Signals. Their greetings select their frame types before request decoding.

// Keep the existing domain outputs unboxed in the generated reply.
#![allow(clippy::large_enum_variant)]

include!(concat!(env!("OUT_DIR"), "/ingresses.rs"));

macro_rules! contract {
    ($name:ident, $base:ident, $file:literal) => {
        impl signal::Contracted for $name::FromFlowId {
            const CONTRACT_SOURCE: &'static str =
                include_str!(concat!("../ethos/", $file, ".ethos"));

            fn greeting() -> signal::Handshake {
                // The projection imports the base types. Fingerprint both
                // sources so changes to nested wire types change this greeting.
                signal::Handshake::of_source(&format!(
                    "{}\n{}",
                    Self::CONTRACT_SOURCE,
                    $base::ETHOS,
                ))
            }
        }
    };
}

contract!(ordinary, signal_flow, "ordinary");
contract!(meta, meta_signal_flow, "meta");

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
