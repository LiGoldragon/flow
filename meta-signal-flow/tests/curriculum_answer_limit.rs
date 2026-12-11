//! The Curriculum answer limit is a Configure value: CurriculumAnswerLimit,
//! the length in bytes past which one Curriculum answer frame is refused. It
//! is set and echoed whole, the snapshot carries it after the Codex
//! app-server timeout, and a value below 1 is refused.

use meta_signal_flow::{ByteBound, ConfigurationChange, ConfigureRefusal, Input, Output};

#[test]
fn the_answer_limit_is_a_configuration_value_on_the_binary_wire() {
    for value in [67_108_864, 1, 0, -1] {
        let change = ConfigurationChange::CurriculumAnswerLimit(ByteBound(value));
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
    let refused = Output::ConfigureRefused(ConfigureRefusal::CurriculumAnswerLimitRefused);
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
    use meta_signal_flow::{ConfigurationSnapshot, ConfiguredCurriculumAnswerLimit};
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
        let text = "Configure.CurriculumAnswerLimit.67108864";
        let query = Potential::<Input>::from(text)
            .actualize(&mut budget())
            .unwrap();
        assert_eq!(
            query,
            Input::Configure(ConfigurationChange::CurriculumAnswerLimit(ByteBound(
                67_108_864
            )))
        );
        assert_eq!(query.datomize(vec![]).protosize().compact(), text);
        for reply in [
            "Configured.CurriculumAnswerLimit.4096",
            "ConfigureRefused.CurriculumAnswerLimitRefused",
        ] {
            let output = Potential::<Output>::from(reply)
                .actualize(&mut budget())
                .unwrap();
            assert_eq!(output.datomize(vec![]).protosize().compact(), reply);
        }
        assert_eq!(
            Potential::<Output>::from("ConfigureRefused.CurriculumAnswerLimitRefused")
                .actualize(&mut budget())
                .unwrap(),
            Output::ConfigureRefused(ConfigureRefusal::CurriculumAnswerLimitRefused)
        );
        // A value below 1 is a well-formed datom: Flow refuses it.
        assert_eq!(
            Potential::<Input>::from("Configure.CurriculumAnswerLimit.0")
                .actualize(&mut budget())
                .unwrap(),
            Input::Configure(ConfigurationChange::CurriculumAnswerLimit(ByteBound(0)))
        );
    }

    #[test]
    fn the_snapshot_carries_the_answer_limit_after_the_codex_app_server_timeout() {
        let nexus = "{ /home/li/primary { /bin/stable /tmp/stable /tmp/stable.sock [ stable-model ] } { /bin/next /tmp/next /tmp/next.sock [ next-model ] } [] [] None None /tmp/curriculum.sock 60 None main /srv/herdr-config }";
        let preceding = format!(
            "{nexus} [] [] Unconfigured Unconfigured Unconfigured 60000 [] [] [] None None [] [] {{ 1 1 1 }} 32 3 Unconfigured [] [] guidance 64 [] [] 64 50 [] [] 3 100 10000"
        );
        let snapshot = Potential::<ConfigurationSnapshot>::from(format!(
            "{{ {preceding} 4096 flow [] [] None }}"
        ))
        .actualize(&mut budget())
        .unwrap();
        assert_eq!(
            snapshot.configured_curriculum_answer_limit,
            ConfiguredCurriculumAnswerLimit(ByteBound(4096))
        );
        let output = Output::Configuration(snapshot);
        let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&output).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Output, rkyv::rancor::Error>(&bytes).unwrap(),
            output
        );
        let rendered = output.datomize(vec![]).protosize().compact();
        assert!(
            rendered.ends_with(" 3 100 10000 4096 flow [] [] None }"),
            "{rendered}"
        );
        assert_eq!(
            Potential::<Output>::from(rendered)
                .actualize(&mut budget())
                .unwrap(),
            output
        );
        // A snapshot that stops at the Codex app-server timeout is
        // incomplete.
        assert!(
            Potential::<ConfigurationSnapshot>::from(format!("{{ {preceding} }}"))
                .actualize(&mut budget())
                .is_err()
        );
    }
}
