//! The two tagged entrances the flow-mcp of Flow 0.97.0 to 0.97.3
//! (flow-mcp-signal 0.6.0) greeted with, which a thread started before the
//! switch to Flow 0.97.4 keeps: the request carries its FlowId and an
//! ordinary 0.90 or a meta 0.140 Input.
//!
//! The wire types are declared here once, where the Nexus that serves them
//! reaches them. Ordinary 0.90 and meta 0.140 are built on the current
//! flow-ethos, so the FlowId is the current one. The ethos files beside the
//! current ones are unchanged since 0.6.0, and the greeting joins them as
//! 0.6.0 joined them: the entrance's source, then the base sources it was
//! built on and the flow-ethos text. The greeting differs from the current
//! entrance's, which fingerprints the ordinary 0.91 and meta 0.141 texts.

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
    signal_flow_090::Input,
    signal_flow_090::Output,
    [signal_flow_090::ETHOS, flow_ethos::ETHOS]
);
retained!(
    meta,
    "meta",
    meta_signal_flow_140::Input,
    meta_signal_flow_140::Output,
    [
        meta_signal_flow_140::ETHOS,
        signal_flow_090::ETHOS,
        flow_ethos::ETHOS
    ]
);

#[cfg(test)]
mod tests {
    use signal::{Contracted, Handshake};

    /// The digests Flow 0.97.3's flow-mcp-signal 0.6.0 greeted with: its
    /// entrance's ethos source joined with the base sources and the
    /// flow-ethos text, computed as it computed them.
    fn flow_0_97_digest(source: &str, bases: &[&str]) -> i64 {
        let mut parts = vec![source];
        parts.extend_from_slice(bases);
        Handshake::of_source(&parts.join("\n")).contract_digest.0
    }

    #[test]
    fn the_retained_greetings_are_the_ones_flow_0_97_greeted_with() {
        assert_eq!(
            super::ordinary::FromFlowId::contract_digest().0,
            flow_0_97_digest(
                include_str!("../ethos/ordinary.ethos"),
                &[signal_flow_090::ETHOS, flow_ethos::ETHOS]
            )
        );
        assert_eq!(
            super::meta::FromFlowId::contract_digest().0,
            flow_0_97_digest(
                include_str!("../ethos/meta.ethos"),
                &[
                    meta_signal_flow_140::ETHOS,
                    signal_flow_090::ETHOS,
                    flow_ethos::ETHOS
                ]
            )
        );
    }

    /// The values Flow 0.97.3's flow-mcp-signal 0.6.0 computed: the FNV-1a
    /// digest of the texts at Flow 0.97.3 (19f23325), the same texts Flow
    /// 0.97.0 shipped.
    #[test]
    fn the_retained_greetings_are_pinned_to_the_released_values() {
        assert_eq!(
            super::ordinary::FromFlowId::contract_digest().0,
            -2_437_742_839_184_755_729
        );
        assert_eq!(
            super::meta::FromFlowId::contract_digest().0,
            -7_105_849_258_149_330_586
        );
    }

    /// The direct ordinary 0.90 and meta 0.140 greetings of the Flow 0.97.3
    /// CLI, hooks and flow-meta, computed the same way.
    #[test]
    fn the_retained_direct_greetings_are_pinned_to_the_released_values() {
        assert_eq!(
            signal_flow_090::Input::contract_digest().0,
            -3_381_104_060_865_735_048
        );
        assert_eq!(
            meta_signal_flow_140::Input::contract_digest().0,
            8_782_414_174_450_503_267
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
        assert_ne!(
            signal_flow::Input::contract_digest(),
            signal_flow_090::Input::contract_digest()
        );
        assert_ne!(
            meta_signal_flow::Input::contract_digest(),
            meta_signal_flow_140::Input::contract_digest()
        );
    }
}
