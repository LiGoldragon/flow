//! The waits, the ancestry limit and the readiness line window are Configure
//! values, one at a time: a Wait names one step and its milliseconds, an
//! AncestryLimit the ancestors of a calling process that are read, and
//! ReadinessLines the recent lines of a launch pane read for its readiness
//! marker. Each is set and echoed whole, the snapshot carries them last, and a
//! negative value is refused.

use meta_signal_flow::{
    AncestorBound, ConfigurationChange, ConfigureRefusal, Duration, Input, LineBound, Output,
    StepWait, WaitName,
};

/// Every step that has a wait, with the name its datom spells.
const STEPS: [(WaitName, &str); 8] = [
    (WaitName::AgentStart, "AgentStart"),
    (WaitName::PaneReady, "PaneReady"),
    (WaitName::HerdrReply, "HerdrReply"),
    (WaitName::CurriculumExchange, "CurriculumExchange"),
    (WaitName::PaneTitle, "PaneTitle"),
    (WaitName::AgentRest, "AgentRest"),
    (WaitName::PromptSubmission, "PromptSubmission"),
    (WaitName::PaneRender, "PaneRender"),
];

fn wait(wait_name: WaitName, milliseconds: i64) -> ConfigurationChange {
    ConfigurationChange::Wait(StepWait {
        wait_name,
        duration: Duration(milliseconds),
    })
}

#[test]
fn the_waits_and_the_limit_are_configuration_values_on_the_binary_wire() {
    let mut changes = vec![
        wait(WaitName::AgentStart, 30_000),
        wait(WaitName::PaneReady, 0),
        ConfigurationChange::AncestryLimit(AncestorBound(64)),
        ConfigurationChange::ReadinessLines(LineBound(50)),
    ];
    changes.extend(STEPS.iter().map(|(name, _)| wait(name.clone(), 1)));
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
    let mut refusals = vec![
        ConfigureRefusal::AncestryLimitRefused,
        ConfigureRefusal::ReadinessLinesRefused,
    ];
    refusals.extend(
        STEPS
            .iter()
            .map(|(name, _)| ConfigureRefusal::WaitRefused(name.clone())),
    );
    for refusal in refusals {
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
    use meta_signal_flow::{
        ConfigurationSnapshot, ConfiguredAncestryLimit, ConfiguredReadinessLines, ConfiguredWaits,
    };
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
            (
                "Configure.ReadinessLines.50",
                Input::Configure(ConfigurationChange::ReadinessLines(LineBound(50))),
            ),
            (
                "Configure.Wait.{ HerdrReply 30000 }",
                Input::Configure(wait(WaitName::HerdrReply, 30_000)),
            ),
            (
                "Configure.Wait.{ CurriculumExchange 30000 }",
                Input::Configure(wait(WaitName::CurriculumExchange, 30_000)),
            ),
            (
                "Configure.Wait.{ PaneTitle 10000 }",
                Input::Configure(wait(WaitName::PaneTitle, 10_000)),
            ),
            (
                "Configure.Wait.{ AgentRest 30000 }",
                Input::Configure(wait(WaitName::AgentRest, 30_000)),
            ),
            (
                "Configure.Wait.{ PromptSubmission 5000 }",
                Input::Configure(wait(WaitName::PromptSubmission, 5000)),
            ),
            (
                "Configure.Wait.{ PaneRender 1000 }",
                Input::Configure(wait(WaitName::PaneRender, 1000)),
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
            "Configured.ReadinessLines.50",
            "ConfigureRefused.ReadinessLinesRefused",
            "Configured.Wait.{ HerdrReply 30000 }",
            "ConfigureRefused.WaitRefused.HerdrReply",
            "ConfigureRefused.WaitRefused.CurriculumExchange",
            "ConfigureRefused.WaitRefused.PaneTitle",
            "ConfigureRefused.WaitRefused.AgentRest",
            "ConfigureRefused.WaitRefused.PromptSubmission",
            "ConfigureRefused.WaitRefused.PaneRender",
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
        assert_eq!(
            Potential::<Input>::from("Configure.ReadinessLines.-1")
                .actualize(&mut budget())
                .unwrap(),
            Input::Configure(ConfigurationChange::ReadinessLines(LineBound(-1)))
        );
        for (name, spelled) in STEPS {
            assert_eq!(
                Potential::<Input>::from(format!("Configure.Wait.{{ {spelled} -1 }}"))
                    .actualize(&mut budget())
                    .unwrap(),
                Input::Configure(wait(name, -1))
            );
        }
    }

    #[test]
    fn the_snapshot_ends_with_the_waits_the_limit_and_the_readiness_lines() {
        let nexus = "{ /home/li/primary { /bin/stable /tmp/stable /tmp/stable.sock [ stable-model ] } { /bin/next /tmp/next /tmp/next.sock [ next-model ] } [] [] None None /tmp/curriculum.sock 60 None main /srv/herdr-config }";
        let preceding = format!(
            "{nexus} [] [] Unconfigured Unconfigured Unconfigured 60000 [] [] [] None None [] [] {{ 1 1 1 }} 32 3 Unconfigured [] [] guidance 64 []"
        );
        let text = format!(
            "{{ {preceding} [ {{ AgentStart 45000 }} {{ PaneReady 5000 }} {{ PaneRender 1000 }} ] 7 120 [] [] 3 100 10000 67108864 flow [] [] None }}"
        );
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
                StepWait {
                    wait_name: WaitName::PaneRender,
                    duration: Duration(1000)
                },
            ])
        );
        assert_eq!(
            snapshot.configured_readiness_lines,
            ConfiguredReadinessLines(LineBound(120))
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
