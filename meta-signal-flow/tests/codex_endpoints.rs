//! The named endpoint controls use additive meta wire variants.
use meta_signal_flow::{ConfigurationChange, Input, Output, Removal};

trait WireRoundTrip: Sized {
    fn round_trip(&self);
}

impl WireRoundTrip for Input {
    fn round_trip(&self) {
        let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(self).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Self, rkyv::rancor::Error>(&bytes).unwrap(),
            *self
        );
    }
}

impl WireRoundTrip for Output {
    fn round_trip(&self) {
        let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(self).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Self, rkyv::rancor::Error>(&bytes).unwrap(),
            *self
        );
    }
}

#[test]
fn the_meta_configures_and_removes_a_typed_endpoint_key() {
    use flow_ethos::{ClientPath, CodexEndpoint, CodexServer, ControlSocketPath, Home};
    use meta_signal_flow::{CodexEndpointKey, CodexEndpointName, CodexEndpointRecord, ModelName};

    let named = CodexEndpointKey::Named(CodexEndpointName("third".into()));
    for change in [
        ConfigurationChange::CodexEndpoint(CodexEndpointRecord {
            codex_endpoint_key: named.clone(),
            codex_endpoint: CodexEndpoint {
                client_path: ClientPath("/bin/third-codex".into()),
                home: Home("/srv/third-codex".into()),
                control_socket_path: ControlSocketPath("/run/third-codex.sock".into()),
                model_name_vector: vec![ModelName("gpt-6-luna".into())],
            },
        }),
        ConfigurationChange::DefaultCodexEndpoint(Some(CodexEndpointKey::Legacy(
            CodexServer::Second,
        ))),
        ConfigurationChange::DefaultCodexEndpoint(None),
    ] {
        Input::Configure(change.clone()).round_trip();
        Output::Configured(change).round_trip();
    }
    let removal = Removal::CodexEndpoint(named);
    Input::Remove(removal.clone()).round_trip();
    Output::Removed(removal).round_trip();
}

#[cfg(feature = "datom")]
mod datom {
    use super::WireRoundTrip;
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use meta_signal_flow::{
        CodexEndpointKey, CodexEndpointName, ConfigurationSnapshot, Input, Output,
    };
    use protos::{Compactable, Protosizable, ReaderBudget};

    struct TextBudget;

    trait BudgetsText {
        fn budget() -> Budget;
    }

    impl BudgetsText for TextBudget {
        fn budget() -> Budget {
            Budget {
                remaining: 16384,
                reader: ReaderBudget::try_from(16384).unwrap(),
                depth: 0,
                maximum_depth: 1024,
            }
        }
    }

    #[test]
    fn the_endpoint_changes_have_concrete_datoms() {
        for (ask, answer) in [
            (
                "Configure.CodexEndpoint.{ Named.third { /bin/third /srv/third /run/third.sock [ gpt-6-luna ] } }",
                "Configured.CodexEndpoint.{ Named.third { /bin/third /srv/third /run/third.sock [ gpt-6-luna ] } }",
            ),
            (
                "Configure.NextCodexEndpoint.{ { Code FlowZero } Some.Named.third }",
                "Configured.NextCodexEndpoint.{ { Code FlowZero } Some.Named.third }",
            ),
            (
                "Configure.NextCodexEndpoint.{ { Code FlowZero } None }",
                "Configured.NextCodexEndpoint.{ { Code FlowZero } None }",
            ),
            (
                "Configure.DefaultCodexEndpoint.Some.Legacy.First",
                "Configured.DefaultCodexEndpoint.Some.Legacy.First",
            ),
            (
                "Remove.CodexEndpoint.Named.third",
                "Removed.CodexEndpoint.Named.third",
            ),
        ] {
            let input = Potential::<Input>::from(ask)
                .actualize(&mut TextBudget::budget())
                .unwrap();
            assert_eq!(input.datomize(vec![]).protosize().compact(), ask);
            input.round_trip();
            let output = Potential::<Output>::from(answer)
                .actualize(&mut TextBudget::budget())
                .unwrap();
            assert_eq!(output.datomize(vec![]).protosize().compact(), answer);
            output.round_trip();
        }
    }

    #[test]
    fn the_configuration_snapshot_appends_named_endpoint_settings() {
        let nexus = "{ /home/li/primary { /bin/stable /tmp/stable /tmp/stable.sock [ stable-model ] } { /bin/next /tmp/next /tmp/next.sock [ next-model ] } [] [] None None /tmp/curriculum.sock 60 None main /srv/herdr-config }";
        let previous = format!(
            "{nexus} [] [] Unconfigured Unconfigured Unconfigured 60000 [] [] [] None None [] [] {{ 1 1 1 }} 32 3 Unconfigured [] [] guidance 64 [] [] 64 50 [] [] 3 100 10000 67108864 flow"
        );
        let named = CodexEndpointKey::Named(CodexEndpointName("third".into()));
        let text = format!(
            "{{ {previous} [ {{ Named.third {{ /bin/third /srv/third /run/third.sock [ gpt-6-luna ] }} }} ] [ {{ {{ Code FlowZero }} Some.Named.third }} ] Some.Named.third }}"
        );
        let snapshot = Potential::<ConfigurationSnapshot>::from(text)
            .actualize(&mut TextBudget::budget())
            .unwrap();
        let [endpoint] = snapshot.configured_codex_endpoints.0.as_slice() else {
            panic!("expected one endpoint declaration");
        };
        let [selection] = snapshot.configured_codex_endpoint_selections.0.as_slice() else {
            panic!("expected one endpoint selection");
        };
        assert_eq!(endpoint.codex_endpoint_key, named);
        assert_eq!(selection.codex_endpoint_key_option.as_ref(), Some(&named));
        assert_eq!(snapshot.configured_default_codex_endpoint.0, Some(named));

        let output = Output::Configuration(snapshot);
        output.round_trip();
        let compact = output.datomize(vec![]).protosize().compact();
        assert_eq!(
            Potential::<Output>::from(compact)
                .actualize(&mut TextBudget::budget())
                .unwrap(),
            output
        );
        assert!(
            Potential::<ConfigurationSnapshot>::from(format!("{{ {previous} }}"))
                .actualize(&mut TextBudget::budget())
                .is_err()
        );
    }
}
