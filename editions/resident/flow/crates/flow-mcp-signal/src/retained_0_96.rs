//! The two tagged entrances the flow-mcp of Flow 0.96 (flow-mcp-signal 0.5.0)
//! greeted with, which a thread started before the switch to Flow 0.97 keeps:
//! the request carries its FlowId and an ordinary 0.89 or a meta 0.139 Input.
//!
//! The wire types are declared here once, where the Nexus that serves them
//! and the flow-mcp that falls back to them both reach them. Ordinary 0.89
//! and meta 0.139 are built on the current flow-ethos, so the FlowId is the
//! current one. The ethos files beside the current ones are unchanged since
//! 0.5.0, and the greeting joins them as 0.5.0 joined them: the entrance's
//! source, then the base sources it was built on and the flow-ethos text. The
//! greeting differs from the current entrance's, which fingerprints the
//! ordinary 0.90 and meta 0.140 texts.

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

pub(crate) use retained;

retained!(
    ordinary,
    "ordinary",
    signal_flow_089::Input,
    signal_flow_089::Output,
    [signal_flow_089::ETHOS, flow_ethos::ETHOS]
);
retained!(
    meta,
    "meta",
    meta_signal_flow_139::Input,
    meta_signal_flow_139::Output,
    [
        meta_signal_flow_139::ETHOS,
        signal_flow_089::ETHOS,
        flow_ethos::ETHOS
    ]
);

#[cfg(test)]
mod tests {
    use signal::{Contracted, Handshake};

    /// The digests Flow 0.96's flow-mcp-signal 0.5.0 greeted with: its
    /// entrance's ethos source joined with the base sources and the
    /// flow-ethos text, computed as it computed them.
    fn flow_0_96_digest(source: &str, bases: &[&str]) -> i64 {
        let mut parts = vec![source];
        parts.extend_from_slice(bases);
        Handshake::of_source(&parts.join("\n")).contract_digest.0
    }

    #[test]
    fn the_retained_greetings_are_the_ones_flow_0_96_greeted_with() {
        assert_eq!(
            super::ordinary::FromFlowId::contract_digest().0,
            flow_0_96_digest(
                include_str!("../ethos/ordinary.ethos"),
                &[signal_flow_089::ETHOS, flow_ethos::ETHOS]
            )
        );
        assert_eq!(
            super::meta::FromFlowId::contract_digest().0,
            flow_0_96_digest(
                include_str!("../ethos/meta.ethos"),
                &[
                    meta_signal_flow_139::ETHOS,
                    signal_flow_089::ETHOS,
                    flow_ethos::ETHOS
                ]
            )
        );
    }

    /// The values Flow 0.96's flow-mcp-signal 0.5.0 computed, read from a
    /// build of that release.
    #[test]
    fn the_retained_greetings_are_pinned_to_the_released_values() {
        assert_eq!(
            super::ordinary::FromFlowId::contract_digest().0,
            392_977_280_656_053_127
        );
        assert_eq!(
            super::meta::FromFlowId::contract_digest().0,
            9_008_893_948_001_871_124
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
