//! The start-path waits and the ancestry limit are Configure values, one at
//! a time: a Wait names one step of a launch and its milliseconds, an
//! AncestryLimit the ancestors of a calling process that are read. Each is
//! set and echoed whole, the snapshot carries them last, and a negative value
//! is refused.

use meta_signal_flow::{
    AncestorBound, ConfigurationChange, ConfigureRefusal, Duration, Input, Output, StepWait,
    WaitName,
};

fn wait(wait_name: WaitName, milliseconds: i64) -> ConfigurationChange {
    ConfigurationChange::Wait(StepWait {
        wait_name,
        duration: Duration(milliseconds),
    })
}

#[test]
fn the_waits_and_the_limit_are_configuration_values_on_the_binary_wire() {
    let changes = [
        wait(WaitName::AgentStart, 30_000),
        wait(WaitName::PaneReady, 0),
        ConfigurationChange::AncestryLimit(AncestorBound(64)),
    ];
    for change in changes {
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
    for refusal in [
        ConfigureRefusal::WaitRefused(WaitName::AgentStart),
        ConfigureRefusal::WaitRefused(WaitName::PaneReady),
        ConfigureRefusal::AncestryLimitRefused,
    ] {
        let refused = Output::ConfigureRefused(refusal);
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
    use meta_signal_flow::{ConfigurationSnapshot, ConfiguredAncestryLimit, ConfiguredWaits};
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
        for (text, change) in [
            (
                "Configure.Wait.{ AgentStart 30000 }",
                Input::Configure(wait(WaitName::AgentStart, 30_000)),
            ),
            (
                "Configure.Wait.{ PaneReady 5000 }",
                Input::Configure(wait(WaitName::PaneReady, 5000)),
            ),
            (
                "Configure.AncestryLimit.64",
                Input::Configure(ConfigurationChange::AncestryLimit(AncestorBound(64))),
            ),
        ] {
            let query = Potential::<Input>::from(text)
                .actualize(&mut budget())
                .unwrap();
            assert_eq!(query, change);
            assert_eq!(query.datomize(vec![]).protosize().compact(), text);
        }
        for reply in [
            "Configured.Wait.{ AgentStart 30000 }",
            "Configured.Wait.{ PaneReady 5000 }",
            "Configured.AncestryLimit.64",
            "ConfigureRefused.WaitRefused.AgentStart",
            "ConfigureRefused.WaitRefused.PaneReady",
            "ConfigureRefused.AncestryLimitRefused",
        ] {
            let output = Potential::<Output>::from(reply)
                .actualize(&mut budget())
                .unwrap();
            assert_eq!(output.datomize(vec![]).protosize().compact(), reply);
        }
        // A negative value is a well-formed datom: Flow refuses it.
        assert_eq!(
            Potential::<Input>::from("Configure.Wait.{ AgentStart -1 }")
                .actualize(&mut budget())
                .unwrap(),
            Input::Configure(wait(WaitName::AgentStart, -1))
        );
        assert_eq!(
            Potential::<Input>::from("Configure.AncestryLimit.-1")
                .actualize(&mut budget())
                .unwrap(),
            Input::Configure(ConfigurationChange::AncestryLimit(AncestorBound(-1)))
        );
    }

    #[test]
    fn the_snapshot_ends_with_the_waits_and_the_limit() {
        let nexus = "{ /home/li/primary { /bin/stable /tmp/stable /tmp/stable.sock [ stable-model ] } { /bin/next /tmp/next /tmp/next.sock [ next-model ] } [] [] None None /tmp/curriculum.sock 60 None main /srv/herdr-config }";
        let preceding = format!(
            "{nexus} [] [] Unconfigured Unconfigured Unconfigured 60000 [] [] [] None 30 None [] {{ 1 1 1 }} 32 3 Unconfigured [] [] guidance 64 []"
        );
        let text = format!("{{ {preceding} [ {{ AgentStart 45000 }} {{ PaneReady 5000 }} ] 7 }}");
        let snapshot = Potential::<ConfigurationSnapshot>::from(text)
            .actualize(&mut budget())
            .unwrap();
        assert_eq!(
            snapshot.configured_waits,
            ConfiguredWaits(vec![
                StepWait {
                    wait_name: WaitName::AgentStart,
                    duration: Duration(45_000)
                },
                StepWait {
                    wait_name: WaitName::PaneReady,
                    duration: Duration(5000)
                },
            ])
        );
        assert_eq!(
            snapshot.configured_ancestry_limit,
            ConfiguredAncestryLimit(AncestorBound(7))
        );
        let output = Output::Configuration(snapshot);
        let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&output).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Output, rkyv::rancor::Error>(&bytes).unwrap(),
            output
        );
        let rendered = output.datomize(vec![]).protosize().compact();
        assert_eq!(
            Potential::<Output>::from(rendered)
                .actualize(&mut budget())
                .unwrap(),
            output
        );
        // A snapshot that stops at the model efforts is incomplete.
        assert!(
            Potential::<ConfigurationSnapshot>::from(format!("{{ {preceding} }}"))
                .actualize(&mut budget())
                .is_err()
        );
    }
}
