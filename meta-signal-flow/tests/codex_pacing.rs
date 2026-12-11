//! A Codex restart's cold resumes and child poll and the Codex app-server
//! timeout are Configure values, one at a time: CodexColdResumes the times a
//! restart resumes a thread cold, CodexChildPoll how often it reads the
//! app-server's children, and CodexAppServerTimeout how long one exchange
//! with an app-server is waited on. Each is set and echoed whole, the
//! snapshot carries them after the further MCP servers, and a value below 1
//! is refused.

use meta_signal_flow::{
    ConfigurationChange, ConfigureRefusal, Duration, Input, Output, ResumeBound,
};

/// The three values as a new Memory is seeded with them.
fn seeded() -> [ConfigurationChange; 3] {
    [
        ConfigurationChange::CodexColdResumes(ResumeBound(3)),
        ConfigurationChange::CodexChildPoll(Duration(100)),
        ConfigurationChange::CodexAppServerTimeout(Duration(10_000)),
    ]
}

fn refusals() -> [ConfigureRefusal; 3] {
    [
        ConfigureRefusal::CodexColdResumesRefused,
        ConfigureRefusal::CodexChildPollRefused,
        ConfigureRefusal::CodexAppServerTimeoutRefused,
    ]
}

#[test]
fn the_codex_pacing_values_are_configuration_values_on_the_binary_wire() {
    for change in seeded() {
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
    for refusal in refusals() {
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
        ConfigurationSnapshot, ConfiguredCodexAppServerTimeout, ConfiguredCodexChildPoll,
        ConfiguredCodexColdResumes,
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
        let [resumes, poll, timeout] = seeded();
        for (text, change) in [
            ("Configure.CodexColdResumes.3", Input::Configure(resumes)),
            ("Configure.CodexChildPoll.100", Input::Configure(poll)),
            (
                "Configure.CodexAppServerTimeout.10000",
                Input::Configure(timeout),
            ),
        ] {
            let query = Potential::<Input>::from(text)
                .actualize(&mut budget())
                .unwrap();
            assert_eq!(query, change);
            assert_eq!(query.datomize(vec![]).protosize().compact(), text);
        }
        for reply in [
            "Configured.CodexColdResumes.3",
            "Configured.CodexChildPoll.100",
            "Configured.CodexAppServerTimeout.10000",
            "ConfigureRefused.CodexColdResumesRefused",
            "ConfigureRefused.CodexChildPollRefused",
            "ConfigureRefused.CodexAppServerTimeoutRefused",
        ] {
            let output = Potential::<Output>::from(reply)
                .actualize(&mut budget())
                .unwrap();
            assert_eq!(output.datomize(vec![]).protosize().compact(), reply);
        }
        assert_eq!(
            Potential::<Output>::from("ConfigureRefused.CodexChildPollRefused")
                .actualize(&mut budget())
                .unwrap(),
            Output::ConfigureRefused(ConfigureRefusal::CodexChildPollRefused)
        );
        // A value below 1 is a well-formed datom: Flow refuses it.
        for (text, change) in [
            (
                "Configure.CodexColdResumes.0",
                ConfigurationChange::CodexColdResumes(ResumeBound(0)),
            ),
            (
                "Configure.CodexChildPoll.0",
                ConfigurationChange::CodexChildPoll(Duration(0)),
            ),
            (
                "Configure.CodexAppServerTimeout.-1",
                ConfigurationChange::CodexAppServerTimeout(Duration(-1)),
            ),
        ] {
            assert_eq!(
                Potential::<Input>::from(text)
                    .actualize(&mut budget())
                    .unwrap(),
                Input::Configure(change)
            );
        }
    }

    #[test]
    fn the_snapshot_carries_the_codex_pacing_after_the_mcp_servers() {
        let nexus = "{ /home/li/primary { /bin/stable /tmp/stable /tmp/stable.sock [ stable-model ] } { /bin/next /tmp/next /tmp/next.sock [ next-model ] } [] [] None None /tmp/curriculum.sock 60 None main /srv/herdr-config }";
        let preceding = format!(
            "{nexus} [] [] Unconfigured Unconfigured Unconfigured 60000 [] [] [] None None [] [] {{ 1 1 1 }} 32 3 Unconfigured [] [] guidance 64 [] [] 64 50 [] []"
        );
        let snapshot = Potential::<ConfigurationSnapshot>::from(format!(
            "{{ {preceding} 5 250 20000 67108864 flow [] [] None }}"
        ))
        .actualize(&mut budget())
        .unwrap();
        assert_eq!(
            snapshot.configured_codex_cold_resumes,
            ConfiguredCodexColdResumes(ResumeBound(5))
        );
        assert_eq!(
            snapshot.configured_codex_child_poll,
            ConfiguredCodexChildPoll(Duration(250))
        );
        assert_eq!(
            snapshot.configured_codex_app_server_timeout,
            ConfiguredCodexAppServerTimeout(Duration(20_000))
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
        // A snapshot that stops at the MCP servers is incomplete.
        assert!(
            Potential::<ConfigurationSnapshot>::from(format!("{{ {preceding} }}"))
                .actualize(&mut budget())
                .is_err()
        );
    }
}
