//! Two tagged entrances, layered over the unchanged ordinary and meta
//! Signals. Their greetings select their frame types before request decoding.

// Keep the existing domain outputs unboxed in the generated reply.
#![allow(clippy::large_enum_variant)]

include!(concat!(env!("OUT_DIR"), "/ingresses.rs"));

/// A tagged entrance greets with the digest its generated namespace carries:
/// its own declaration composed with every namespace its imports reach.
macro_rules! contract {
    ($name:ident) => {
        impl signal::Contracted for $name::FromFlowId {
            const CONTRACT_DIGEST: signal::ContractDigest = $name::DIGEST;
        }
    };
}

contract!(ordinary);
contract!(meta);

#[cfg(test)]
mod tests {
    use super::*;
    use signal::Contracted;
    use std::collections::BTreeSet;

    #[test]
    fn the_four_entrances_have_distinct_contract_digests() {
        assert_eq!(
            BTreeSet::from([
                signal_flow::Input::CONTRACT_DIGEST,
                meta_signal_flow::Input::CONTRACT_DIGEST,
                ordinary::FromFlowId::CONTRACT_DIGEST,
                meta::FromFlowId::CONTRACT_DIGEST,
            ])
            .len(),
            4,
        );
    }
}
