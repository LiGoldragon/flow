//! The two tagged entrances the flow-mcp of Flow 0.95 (flow-mcp-signal 0.4.1)
//! greeted with, which a thread started before the switch keeps: the request
//! carries its FlowId and an ordinary 0.88 or a meta 0.138 Input, whose
//! faculty names are the Role carrying its Domain, `Design.System`.
//!
//! The wire types are declared here once, where the Nexus that serves them
//! and the flow-mcp that falls back to them both reach them. The FlowId is the
//! current flow-ethos's: it is declared the same in the frozen one, so its
//! archive is the same bytes. The ethos files beside the current ones are
//! unchanged since 0.4.1, and the greeting joins them as 0.4.1 joined them:
//! the entrance's source, then the base sources it was built on. The
//! greeting differs from the current entrance's, which also fingerprints
//! flow-ethos.

macro_rules! retained {
    ($name:ident, $file:literal, $input:ty, $output:ty, [$($base:expr),+]) => {
        pub mod $name {
            /// The tagged request: the FlowId and the old Input.
            #[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
            #[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
            pub struct FromFlowId {
                pub flow_id: flow_ethos::FlowId,
                pub input: $input,
            }

            /// The tagged answer: the old Output, or the FlowId the Nexus has not bound.
            #[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
            #[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
            #[allow(clippy::large_enum_variant)]
            pub enum Reply {
                Answered($output),
                UnknownFlow(flow_ethos::FlowId),
            }

            impl signal::Contracted for FromFlowId {
                const CONTRACT_SOURCE: &'static str =
                    include_str!(concat!("../ethos/", $file, ".ethos"));

                fn greeting() -> signal::Handshake {
                    signal::Handshake::of_source(
                        &[Self::CONTRACT_SOURCE, $($base),+].join("\n"),
                    )
                }
            }
        }
    };
}

retained!(
    ordinary,
    "ordinary",
    signal_flow_088::Input,
    signal_flow_088::Output,
    [signal_flow_088::ETHOS]
);
retained!(
    meta,
    "meta",
    meta_signal_flow_138::Input,
    meta_signal_flow_138::Output,
    [meta_signal_flow_138::ETHOS, signal_flow_088::ETHOS]
);

#[cfg(test)]
mod tests {
    use signal::{Contracted, Handshake};

    /// The digests Flow 0.95's flow-mcp-signal 0.4.1 greeted with: its
    /// entrance's ethos source joined with the base sources, computed as it
    /// computed them, and pinned.
    fn flow_0_95_digest(source: &str, bases: &[&str]) -> i64 {
        let mut parts = vec![source];
        parts.extend_from_slice(bases);
        Handshake::of_source(&parts.join("\n")).contract_digest.0
    }

    #[test]
    fn the_retained_greetings_are_the_ones_flow_0_95_greeted_with() {
        assert_eq!(
            super::ordinary::FromFlowId::contract_digest().0,
            flow_0_95_digest(
                include_str!("../ethos/ordinary.ethos"),
                &[signal_flow_088::ETHOS]
            )
        );
        assert_eq!(
            super::meta::FromFlowId::contract_digest().0,
            flow_0_95_digest(
                include_str!("../ethos/meta.ethos"),
                &[meta_signal_flow_138::ETHOS, signal_flow_088::ETHOS]
            )
        );
    }

    /// The values Flow 0.95's flow-mcp-signal 0.4.1 computed, read from a
    /// build of that release.
    #[test]
    fn the_retained_greetings_are_pinned_to_the_released_values() {
        assert_eq!(
            super::ordinary::FromFlowId::contract_digest().0,
            -8_959_963_932_636_827_683
        );
        assert_eq!(
            super::meta::FromFlowId::contract_digest().0,
            -3_080_858_874_849_956_504
        );
    }

    #[test]
    fn the_current_greetings_differ_from_the_retained_ones() {
        assert_ne!(
            crate::ordinary::FromFlowId::contract_digest(),
            super::ordinary::FromFlowId::contract_digest()
        );
        assert_ne!(
            crate::meta::FromFlowId::contract_digest(),
            super::meta::FromFlowId::contract_digest()
        );
    }
}
