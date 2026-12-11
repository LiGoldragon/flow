//! A harness's workspace trust is one value on the meta socket: declared
//! whole by Configure.WorkspaceTrust, taken away by Remove.WorkspaceTrust,
//! refused WorkspaceTrustRefused, and shown in the snapshot after the readiness
//! lines.

use meta_signal_flow::{
    ConfigurationChange, ConfigureRefusal, HarnessKind, Input, Output, Removal, TrustFileLocation,
    TrustKey, TrustKeySegment, TrustRootRule, TrustValue, WorkspaceTrust,
    WorkspaceTrustDeclarationFault,
};

fn claude() -> WorkspaceTrust {
    WorkspaceTrust {
        harness_kind: HarnessKind::Claude,
        trust_file_location: TrustFileLocation::UnderHome(
            meta_signal_flow::generated::signal::Path(".claude.json".into()),
        ),
        trust_key: TrustKey(vec![
            TrustKeySegment::Key("projects".into()),
            TrustKeySegment::TrustRoot,
            TrustKeySegment::Key("hasTrustDialogAccepted".into()),
        ]),
        trust_value: TrustValue("true".into()),
        trust_root_rule: TrustRootRule::RepositoryMainCheckout,
    }
}

#[test]
fn a_declaration_its_removal_and_its_refusal_archive_and_read_back() {
    let inputs = [
        Input::Configure(ConfigurationChange::WorkspaceTrust(claude())),
        Input::Remove(Removal::WorkspaceTrust(HarnessKind::Claude)),
    ];
    for input in inputs {
        let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&input).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Input, rkyv::rancor::Error>(&bytes).unwrap(),
            input
        );
    }
    let outputs = [
        Output::Configured(ConfigurationChange::WorkspaceTrust(claude())),
        Output::Removed(Removal::WorkspaceTrust(HarnessKind::Codex)),
        Output::ConfigureRefused(ConfigureRefusal::WorkspaceTrustRefused(
            WorkspaceTrustDeclarationFault::TrustRootNotOnce,
        )),
    ];
    for output in outputs {
        let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&output).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Output, rkyv::rancor::Error>(&bytes).unwrap(),
            output
        );
    }
}

#[cfg(feature = "datom")]
mod textual {
    use super::*;
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use meta_signal_flow::ConfigurationSnapshot;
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
    fn the_claude_declaration_reads_and_writes_as_datom() {
        let text = "Configure.WorkspaceTrust.{ Claude UnderHome.«.claude.json» [ Key.«projects» TrustRoot Key.«hasTrustDialogAccepted» ] «true» RepositoryMainCheckout }";
        let input = Potential::<Input>::from(text)
            .actualize(&mut budget())
            .unwrap_or_else(|error| panic!("{text}: {error:?}"));
        assert_eq!(
            input,
            Input::Configure(ConfigurationChange::WorkspaceTrust(claude()))
        );
        let rendered = input.datomize(vec![]).protosize().compact();
        assert_eq!(
            Potential::<Input>::from(rendered)
                .actualize(&mut budget())
                .unwrap(),
            input
        );
        for (text, expected) in [
            (
                "Remove.WorkspaceTrust.Claude",
                Input::Remove(Removal::WorkspaceTrust(HarnessKind::Claude)),
            ),
            (
                "Configure.WorkspaceTrust.{ Codex Absolute./srv/trust.json [ TrustRoot ] «{}» LaunchDirectory }",
                Input::Configure(ConfigurationChange::WorkspaceTrust(WorkspaceTrust {
                    harness_kind: HarnessKind::Codex,
                    trust_file_location: TrustFileLocation::Absolute(
                        meta_signal_flow::generated::signal::Path("/srv/trust.json".into()),
                    ),
                    trust_key: TrustKey(vec![TrustKeySegment::TrustRoot]),
                    trust_value: TrustValue("{}".into()),
                    trust_root_rule: TrustRootRule::LaunchDirectory,
                })),
            ),
        ] {
            assert_eq!(
                Potential::<Input>::from(text)
                    .actualize(&mut budget())
                    .unwrap_or_else(|error| panic!("{text}: {error:?}")),
                expected
            );
        }
        let refused = "ConfigureRefused.WorkspaceTrustRefused.ValueNotJson";
        let output = Potential::<Output>::from(refused)
            .actualize(&mut budget())
            .unwrap();
        assert_eq!(
            output,
            Output::ConfigureRefused(ConfigureRefusal::WorkspaceTrustRefused(
                WorkspaceTrustDeclarationFault::ValueNotJson
            ))
        );
        assert_eq!(output.datomize(vec![]).protosize().compact(), refused);
    }

    #[test]
    fn the_snapshot_shows_every_declaration_after_the_readiness_lines() {
        let nexus = "{ /home/li/primary { /bin/stable /tmp/stable /tmp/stable.sock [ stable-model ] } { /bin/next /tmp/next /tmp/next.sock [ next-model ] } [] [] None None /tmp/curriculum.sock 60 None main /srv/herdr-config }";
        let preceding = format!(
            "{nexus} [] [] Unconfigured Unconfigured Unconfigured 60000 [] [] [] None None [] [] {{ 1 1 1 }} 32 3 Unconfigured [] [] guidance 64 [] [] 64 50"
        );
        let text = format!(
            "{{ {preceding} [ {{ Claude UnderHome.«.claude.json» [ Key.«projects» TrustRoot Key.«hasTrustDialogAccepted» ] «true» RepositoryMainCheckout }} ] [] 3 100 10000 67108864 flow [] [] None }}"
        );
        let snapshot = Potential::<ConfigurationSnapshot>::from(text)
            .actualize(&mut budget())
            .unwrap();
        assert_eq!(snapshot.configured_workspace_trusts.0, vec![claude()]);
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
        // A snapshot that stops at the readiness lines is incomplete.
        assert!(
            Potential::<ConfigurationSnapshot>::from(format!("{{ {preceding} }}"))
                .actualize(&mut budget())
                .is_err()
        );
    }
}
