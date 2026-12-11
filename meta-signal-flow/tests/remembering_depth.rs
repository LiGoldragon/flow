//! The remembering depth is a Configure value: RememberingDepth, how many of
//! its permaflow's last flows a successor started on a refresh remembers. It
//! is set and echoed whole, the snapshot carries it last, after the Flow MCP
//! server name, and a depth below 0 is refused.

use meta_signal_flow::{ConfigurationChange, ConfigureRefusal, Input, Output};
use signal_flow::RememberingDepth;

#[test]
fn the_depth_is_a_configuration_value_on_the_binary_wire() {
    for value in [1, 0, 3, -1] {
        let change = ConfigurationChange::RememberingDepth(RememberingDepth(value));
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
    let refused = Output::ConfigureRefused(ConfigureRefusal::RememberingDepthRefused);
    let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&refused).unwrap();
    assert_eq!(
        rkyv::from_bytes::<Output, rkyv::rancor::Error>(&bytes).unwrap(),
        refused
    );
}

#[cfg(feature = "datom")]
mod textual {
    use super::*;
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use meta_signal_flow::{ConfigurationSnapshot, ConfiguredRememberingDepth};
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
        let text = "Configure.RememberingDepth.3";
        let query = Potential::<Input>::from(text)
            .actualize(&mut budget())
            .unwrap();
        assert_eq!(
            query,
            Input::Configure(ConfigurationChange::RememberingDepth(RememberingDepth(3)))
        );
        assert_eq!(query.datomize(vec![]).protosize().compact(), text);
        for reply in [
            "Configured.RememberingDepth.0",
            "ConfigureRefused.RememberingDepthRefused",
        ] {
            let output = Potential::<Output>::from(reply)
                .actualize(&mut budget())
                .unwrap();
            assert_eq!(output.datomize(vec![]).protosize().compact(), reply);
        }
        // A depth below 0 is a well-formed datom: Flow refuses it.
        assert_eq!(
            Potential::<Input>::from("Configure.RememberingDepth.-1")
                .actualize(&mut budget())
                .unwrap(),
            Input::Configure(ConfigurationChange::RememberingDepth(RememberingDepth(-1)))
        );
    }

    #[test]
    fn the_snapshot_carries_the_depth_after_the_flow_mcp_server_name() {
        let nexus = "{ /home/li/primary { /bin/stable /tmp/stable /tmp/stable.sock [ stable-model ] } { /bin/next /tmp/next /tmp/next.sock [ next-model ] } [] [] None None /tmp/curriculum.sock 60 None main /srv/herdr-config }";
        let preceding = format!(
            "{nexus} [] [] Unconfigured Unconfigured Unconfigured 60000 [] [] [] None None [] [] {{ 1 1 1 }} 32 3 Unconfigured [] [] guidance 64 [] [] 64 50 [] [] 3 100 10000 67108864 flow"
        );
        let snapshot = Potential::<ConfigurationSnapshot>::from(format!("{{ {preceding} 4 }}"))
            .actualize(&mut budget())
            .unwrap();
        assert_eq!(
            snapshot.configured_remembering_depth,
            ConfiguredRememberingDepth(RememberingDepth(4))
        );
        let output = Output::Configuration(snapshot);
        let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&output).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Output, rkyv::rancor::Error>(&bytes).unwrap(),
            output
        );
        let rendered = output.datomize(vec![]).protosize().compact();
        assert!(rendered.ends_with(" 67108864 flow 4 }"), "{rendered}");
        assert_eq!(
            Potential::<Output>::from(rendered)
                .actualize(&mut budget())
                .unwrap(),
            output
        );
        // A snapshot that stops at the Flow MCP server name is incomplete.
        assert!(
            Potential::<ConfigurationSnapshot>::from(format!("{{ {preceding} }}"))
                .actualize(&mut budget())
                .is_err()
        );
    }
}
