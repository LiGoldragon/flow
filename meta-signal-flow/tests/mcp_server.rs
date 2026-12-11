//! A further MCP server is one value on the meta socket: declared whole by
//! Configure.McpServer, taken away by Remove.McpServer by its name, refused
//! McpServerRefused, and shown in the snapshot after the workspace trusts.

use meta_signal_flow::{
    ConfigurationChange, ConfigureRefusal, Input, McpServer, McpServerArguments, McpServerCommand,
    McpServerEnvironment, McpServerFault, McpServerName, Output, Removal,
};

/// The Communication MCP as Flow 0.98.1's notes declare it.
fn communication() -> McpServer {
    McpServer {
        mcp_server_name: McpServerName("communication".into()),
        mcp_server_command: McpServerCommand("/home/li/.nix-profile/bin/communication-mcp".into()),
        mcp_server_arguments: McpServerArguments(vec![
            "{ communication «Hand the living something through the Communication Nexus: it is posted to him on Matrix as a thread of its own, and his reply comes back to the named faculty as a Living.» «One Communication Nexus Input datom, e.g. Communicate.{ { Code Communication } «The reset rule» «Is it ready to ship?» }» }".into(),
        ]),
        mcp_server_environment: McpServerEnvironment(vec![
            "XDG_CONFIG_HOME".into(),
            "XDG_RUNTIME_DIR".into(),
        ]),
    }
}

#[test]
fn a_server_its_removal_and_its_refusals_archive_and_read_back() {
    let inputs = [
        Input::Configure(ConfigurationChange::McpServer(communication())),
        Input::Remove(Removal::McpServer(McpServerName("communication".into()))),
    ];
    for input in inputs {
        let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&input).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Input, rkyv::rancor::Error>(&bytes).unwrap(),
            input
        );
    }
    let outputs = [
        Output::Configured(ConfigurationChange::McpServer(communication())),
        Output::Removed(Removal::McpServer(McpServerName("communication".into()))),
        Output::ConfigureRefused(ConfigureRefusal::McpServerRefused(
            McpServerFault::CommandNotAbsolute,
        )),
        Output::ConfigureRefused(ConfigureRefusal::McpServerRefused(
            McpServerFault::NameIsFlows,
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

    /// The Configure Flow 0.98.1's notes give for the Communication MCP.
    const COMMUNICATION: &str = "Configure.McpServer.{ communication /home/li/.nix-profile/bin/communication-mcp [ «{ communication «Hand the living something through the Communication Nexus: it is posted to him on Matrix as a thread of its own, and his reply comes back to the named faculty as a Living.» «One Communication Nexus Input datom, e.g. Communicate.{ { Code Communication } «The reset rule» «Is it ready to ship?» }» }» ] [ XDG_CONFIG_HOME XDG_RUNTIME_DIR ] }";

    fn budget() -> Budget {
        Budget {
            remaining: 16384,
            reader: ReaderBudget::try_from(16384).unwrap(),
            depth: 0,
            maximum_depth: 1024,
        }
    }

    #[test]
    fn the_communication_server_reads_and_writes_as_datom() {
        let input = Potential::<Input>::from(COMMUNICATION)
            .actualize(&mut budget())
            .unwrap_or_else(|error| panic!("{COMMUNICATION}: {error:?}"));
        assert_eq!(
            input,
            Input::Configure(ConfigurationChange::McpServer(communication()))
        );
        let rendered = input.datomize(vec![]).protosize().compact();
        assert_eq!(rendered, COMMUNICATION);
        let removal = "Remove.McpServer.communication";
        let input = Potential::<Input>::from(removal)
            .actualize(&mut budget())
            .unwrap();
        assert_eq!(
            input,
            Input::Remove(Removal::McpServer(McpServerName("communication".into())))
        );
        assert_eq!(input.datomize(vec![]).protosize().compact(), removal);
        for (refused, fault) in [
            (
                "ConfigureRefused.McpServerRefused.CommandNotAbsolute",
                McpServerFault::CommandNotAbsolute,
            ),
            (
                "ConfigureRefused.McpServerRefused.NameIsFlows",
                McpServerFault::NameIsFlows,
            ),
        ] {
            let output = Potential::<Output>::from(refused)
                .actualize(&mut budget())
                .unwrap();
            assert_eq!(
                output,
                Output::ConfigureRefused(ConfigureRefusal::McpServerRefused(fault))
            );
            assert_eq!(output.datomize(vec![]).protosize().compact(), refused);
        }
    }

    #[test]
    fn the_snapshot_shows_every_server_after_the_workspace_trusts() {
        let nexus = "{ /home/li/primary { /bin/stable /tmp/stable /tmp/stable.sock [ stable-model ] } { /bin/next /tmp/next /tmp/next.sock [ next-model ] } [] [] None None /tmp/curriculum.sock 60 None main /srv/herdr-config }";
        let preceding = format!(
            "{nexus} [] [] Unconfigured Unconfigured Unconfigured 60000 [] [] [] None None [] [] {{ 1 1 1 }} 32 3 Unconfigured [] [] guidance 64 [] [] 64 50 []"
        );
        let text = format!(
            "{{ {preceding} [ {{ communication /home/li/.nix-profile/bin/communication-mcp [ «{{ communication «Hand the living something through the Communication Nexus: it is posted to him on Matrix as a thread of its own, and his reply comes back to the named faculty as a Living.» «One Communication Nexus Input datom, e.g. Communicate.{{ {{ Code Communication }} «The reset rule» «Is it ready to ship?» }}» }}» ] [ XDG_CONFIG_HOME XDG_RUNTIME_DIR ] }} ] 3 100 10000 67108864 flow [] [] None }}"
        );
        let snapshot = Potential::<ConfigurationSnapshot>::from(text)
            .actualize(&mut budget())
            .unwrap();
        assert_eq!(snapshot.configured_mcp_servers.0, vec![communication()]);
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
        // A snapshot that stops at the workspace trusts is incomplete.
        assert!(
            Potential::<ConfigurationSnapshot>::from(format!("{{ {preceding} }}"))
                .actualize(&mut budget())
                .is_err()
        );
    }
}
