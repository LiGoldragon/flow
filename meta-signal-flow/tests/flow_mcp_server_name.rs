//! The name Flow's own MCP server stands under is a Configure value:
//! FlowMcpServerName. It is set and echoed whole, the snapshot carries it
//! last, after the Curriculum answer limit, and an empty name, or one a
//! further MCP server holds, is refused FlowMcpServerNameRefused.

use meta_signal_flow::{
    ConfigurationChange, ConfigureRefusal, FlowMcpServerNameFault, Input, McpServerName, Output,
};

fn faults() -> [FlowMcpServerNameFault; 2] {
    [
        FlowMcpServerNameFault::Empty,
        FlowMcpServerNameFault::HeldByFurtherServer,
    ]
}

#[test]
fn the_name_is_a_configuration_value_on_the_binary_wire() {
    for name in ["flow", "flowNexus", ""] {
        let change = ConfigurationChange::FlowMcpServerName(McpServerName(name.into()));
        let input = Input::Configure(change.clone());
        let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&input).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Input, rkyv::rancor::Error>(&bytes).unwrap(),
            input
        );
        let output = Output::Configured(change);
        let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&output).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Output, rkyv::rancor::Error>(&bytes).unwrap(),
            output
        );
    }
    for fault in faults() {
        let refused = Output::ConfigureRefused(ConfigureRefusal::FlowMcpServerNameRefused(fault));
        let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&refused).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Output, rkyv::rancor::Error>(&bytes).unwrap(),
            refused
        );
    }
}

#[cfg(feature = "datom")]
mod textual {
    use super::*;
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use meta_signal_flow::{ConfigurationSnapshot, ConfiguredFlowMcpServerName};
    use protos::{Compactable, Protosizable, ReaderBudget};

    fn budget() -> Budget {
        Budget {
            remaining: 16384,
            reader: ReaderBudget::try_from(16384).unwrap(),
            depth: 0,
            maximum_depth: 1024,
        }
    }

    #[test]
    fn set_echo_and_refusal_have_concrete_datoms() {
        let text = "Configure.FlowMcpServerName.flowNexus";
        let query = Potential::<Input>::from(text)
            .actualize(&mut budget())
            .unwrap();
        assert_eq!(
            query,
            Input::Configure(ConfigurationChange::FlowMcpServerName(McpServerName(
                "flowNexus".into()
            )))
        );
        assert_eq!(query.datomize(vec![]).protosize().compact(), text);
        for (reply, fault) in [
            (
                "ConfigureRefused.FlowMcpServerNameRefused.Empty",
                FlowMcpServerNameFault::Empty,
            ),
            (
                "ConfigureRefused.FlowMcpServerNameRefused.HeldByFurtherServer",
                FlowMcpServerNameFault::HeldByFurtherServer,
            ),
        ] {
            let output = Potential::<Output>::from(reply)
                .actualize(&mut budget())
                .unwrap();
            assert_eq!(
                output,
                Output::ConfigureRefused(ConfigureRefusal::FlowMcpServerNameRefused(fault))
            );
            assert_eq!(output.datomize(vec![]).protosize().compact(), reply);
        }
        let echo = "Configured.FlowMcpServerName.flow";
        let output = Potential::<Output>::from(echo)
            .actualize(&mut budget())
            .unwrap();
        assert_eq!(output.datomize(vec![]).protosize().compact(), echo);
        // An empty name is a well-formed datom: Flow refuses it.
        assert_eq!(
            Potential::<Input>::from("Configure.FlowMcpServerName.«»")
                .actualize(&mut budget())
                .unwrap(),
            Input::Configure(ConfigurationChange::FlowMcpServerName(McpServerName(
                String::new()
            )))
        );
    }

    #[test]
    fn the_snapshot_carries_the_name_after_the_answer_limit() {
        let nexus = "{ /home/li/primary { /bin/stable /tmp/stable /tmp/stable.sock [ stable-model ] } { /bin/next /tmp/next /tmp/next.sock [ next-model ] } [] [] None None /tmp/curriculum.sock 60 None main /srv/herdr-config }";
        let preceding = format!(
            "{nexus} [] [] Unconfigured Unconfigured Unconfigured 60000 [] [] [] None None [] [] {{ 1 1 1 }} 32 3 Unconfigured [] [] guidance 64 [] [] 64 50 [] [] 3 100 10000 67108864"
        );
        let snapshot = Potential::<ConfigurationSnapshot>::from(format!(
            "{{ {preceding} flowNexus [] [] None }}"
        ))
        .actualize(&mut budget())
        .unwrap();
        assert_eq!(
            snapshot.configured_flow_mcp_server_name,
            ConfiguredFlowMcpServerName(McpServerName("flowNexus".into()))
        );
        let output = Output::Configuration(snapshot);
        let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&output).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Output, rkyv::rancor::Error>(&bytes).unwrap(),
            output
        );
        let rendered = output.datomize(vec![]).protosize().compact();
        assert!(
            rendered.ends_with(" 67108864 flowNexus [] [] None }"),
            "{rendered}"
        );
        assert_eq!(
            Potential::<Output>::from(rendered)
                .actualize(&mut budget())
                .unwrap(),
            output
        );
        // A snapshot that stops at the answer limit is incomplete.
        assert!(
            Potential::<ConfigurationSnapshot>::from(format!("{{ {preceding} }}"))
                .actualize(&mut budget())
                .is_err()
        );
    }
}
