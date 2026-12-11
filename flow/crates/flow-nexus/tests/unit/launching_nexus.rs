//! A Nexus opens in its place: its memory in State, the socket its flows
//! report to in Runtime. Durable Nexus settings come from the committed Meta
//! configuration snapshot, and a Configure applies to the running Nexus.

use crate::herdr::launch::{ChecksComposedLaunch, PreparesClaudePane, tests::launch};
use crate::live::HoldsLiveValue;
use crate::place::{LaysOutPlace, Place};
use crate::store::ConfiguresOnlyStore;
use crate::store::faculty_fixture::NamesFixtureFaculty as _;
use crate::{Dispatches, OpensRunningNexus, RunningNexus, store::ConfigurationOnlyStore};
use meta_signal_flow::{ConfigurationChange, ConfigureNexus};
use signal_flow::HarnessKind;
use std::path::{Path, PathBuf};

/// The place `name` under a fixture's runtime and state roots, as the
/// deployment lays it out: `<runtime>/nexus/<name>`, `<state>/nexus/<name>`.
fn place(root: &Path, name: &str) -> Place {
    Place {
        place_name: crate::place::PlaceName(name.into()),
        runtime: crate::place::Runtime(
            root.join("run/nexus")
                .join(name)
                .to_string_lossy()
                .into_owned(),
        ),
        state: crate::place::State(
            root.join("state/nexus")
                .join(name)
                .to_string_lossy()
                .into_owned(),
        ),
    }
}

fn nexus_configuration(root: &Path) -> ConfigureNexus {
    ConfigureNexus {
        source_root: flow_ethos::SourceRoot(root.to_string_lossy().into_owned()),
        first_codex_endpoint: endpoint(root, "stable"),
        second_codex_endpoint: endpoint(root, "next"),
        harness_profiles: flow_ethos::HarnessProfiles(vec![]),
        meta_faculties: flow_ethos::MetaFaculties(vec!["psycheCore".fixture_faculty()]),
        message_nexus_path_option: Some(flow_ethos::MessageNexusPath(
            root.join("message.sock").to_string_lossy().into_owned(),
        )),
        message_nexus_binary_option: Some(flow_ethos::MessageNexusBinary(
            root.join("message-nexus").to_string_lossy().into_owned(),
        )),
        curriculum_nexus_path: meta_signal_flow::CurriculumNexusPath(
            root.join("run/curriculum/curriculum.sock")
                .to_string_lossy()
                .into_owned(),
        ),
        lease: flow_ethos::Lease(60),
        presentation_prompt_option: None,
        herdr_session_name: signal_flow::HerdrSessionName("fixture-session".into()),
        herdr_config_root: meta_signal_flow::HerdrConfigRoot(
            root.join("herdr-config").to_string_lossy().into_owned(),
        ),
    }
}

/// A configured memory in the place's State.
fn configured(place: &Place, root: &Path) {
    std::fs::create_dir_all(place.state_directory()).expect("state directory");
    let config = ConfigurationOnlyStore::open(&place.store()).expect("config store");
    config
        .configure_change(ConfigurationChange::Nexus(nexus_configuration(root)))
        .expect("whole typed Nexus configuration commits");
    config
        .configure_change(ConfigurationChange::HarnessHookEvents(vec![
            meta_signal_flow::HarnessHookEvent::SessionStart,
            meta_signal_flow::HarnessHookEvent::PostToolUse,
            meta_signal_flow::HarnessHookEvent::UserPromptSubmit,
            meta_signal_flow::HarnessHookEvent::Stop,
            meta_signal_flow::HarnessHookEvent::SessionEnd,
        ]))
        .expect("these hook command fixtures explicitly select every event");
}

/// Every hook command a Claude flow is launched with.
fn hook_commands(nexus: &RunningNexus) -> Vec<String> {
    let settings: serde_json::Value = serde_json::from_str(
        &nexus.herdr.claude_flag_settings(
            &launch(HarnessKind::Claude)
                .lean_start(crate::generated::starter::ComposedEffects(Vec::new())),
        ),
    )
    .expect("settings JSON");
    [
        "SessionStart",
        "PostToolUse",
        "UserPromptSubmit",
        "Stop",
        "SessionEnd",
    ]
    .into_iter()
    .map(|event| {
        settings["hooks"][event][0]["hooks"][0]["command"]
            .as_str()
            .expect("hook command")
            .to_owned()
    })
    .collect()
}

#[test]
fn a_launch_receives_the_socket_of_the_place_the_nexus_opened_in() {
    let directory = tempfile::tempdir().expect("fixture root");
    let main = place(directory.path(), "main");
    configured(&main, directory.path());
    let nexus = RunningNexus::open(&main).expect("configured Nexus opens");
    assert_eq!(
        nexus.herdr.ordinary_socket,
        directory.path().join("run/nexus/main/flow.sock")
    );
    // The context composer asks the Curriculum socket the configuration names.
    let composer = format!("{:?}", nexus.composer);
    assert!(
        composer.contains(&format!(
            "socket: {:?}",
            directory.path().join("run/curriculum/curriculum.sock")
        )),
        "{composer}"
    );
    drop(nexus);

    // The same memory opened at another place serves that place's socket.
    let elsewhere = Place {
        runtime: crate::place::Runtime(
            directory
                .path()
                .join("run/nexus/next")
                .to_string_lossy()
                .into_owned(),
        ),
        ..main.clone()
    };
    let reopened = RunningNexus::open(&elsewhere).expect("configured Nexus reopens");
    assert_eq!(
        reopened.herdr.ordinary_socket,
        directory.path().join("run/nexus/next/flow.sock")
    );
}

/// The hook settings of every Claude flow a Nexus at the main place
/// launches name the main place's socket, `$XDG_RUNTIME_DIR/nexus/main/
/// flow.sock`, and no versioned directory: a later version started at main
/// serves that same socket, so a flow keeps reporting to whichever version
/// is main.
#[test]
fn the_hook_settings_name_the_main_place_socket() {
    let directory = tempfile::tempdir().expect("fixture root");
    let main = place(directory.path(), "main");
    configured(&main, directory.path());
    let nexus = RunningNexus::open(&main).expect("configured Nexus opens");
    let socket = directory.path().join("run/nexus/main/flow.sock");
    for command in hook_commands(&nexus) {
        assert!(
            command.ends_with(&format!("'{{ {} 64 }}'", socket.display())),
            "{command}"
        );
    }
}

/// The hook command comes from the configuration's HarnessHook, applied to
/// the running Nexus at once: no environment is read, and no restart is
/// needed. Unconfigured, it is the flow-hook beside the executable.
#[test]
fn a_configured_harness_hook_takes_effect_in_the_running_nexus_without_a_restart() {
    let directory = tempfile::tempdir().expect("fixture root");
    let main = place(directory.path(), "main");
    configured(&main, directory.path());
    let nexus = RunningNexus::open(&main).expect("configured Nexus opens");
    let beside = std::env::current_exe()
        .expect("test executable")
        .parent()
        .expect("executable directory")
        .join("flow-hook");
    assert_eq!(*nexus.herdr.harness_hook.current(), beside);
    let stable = PathBuf::from("/home/someone/.local/bin/flow-hook");
    let declared = ConfigurationChange::HarnessHook(meta_signal_flow::generated::signal::Path(
        stable.to_string_lossy().into_owned(),
    ));
    assert_eq!(
        nexus.dispatch_meta(meta_signal_flow::Input::Configure(declared.clone())),
        meta_signal_flow::Output::Configured(declared)
    );
    assert_eq!(*nexus.herdr.harness_hook.current(), stable);
    for command in hook_commands(&nexus) {
        assert!(
            command.starts_with(&format!("'{}' ", stable.display())),
            "{command}"
        );
    }
    drop(nexus);
    // The memory keeps it: the next start writes the same hook.
    let reopened = RunningNexus::open(&main).expect("configured Nexus reopens");
    assert_eq!(*reopened.herdr.harness_hook.current(), stable);
}

fn endpoint(root: &std::path::Path, name: &str) -> meta_signal_flow::CodexEndpoint {
    meta_signal_flow::CodexEndpoint {
        client_path: flow_ethos::ClientPath(root.join(name).to_string_lossy().into_owned()),
        home: flow_ethos::Home(
            root.join(format!("{name}-home"))
                .to_string_lossy()
                .into_owned(),
        ),
        control_socket_path: flow_ethos::ControlSocketPath(
            root.join(format!("{name}.sock"))
                .to_string_lossy()
                .into_owned(),
        ),
        model_name_vector: vec![flow_ethos::ModelName(format!("{name}-model"))],
    }
}

/// The configured harness hook names the client directory: unconfigured, the
/// flow tool and the PATH directory are beside this Nexus's executable, as
/// before; Configured at `<state>/current/bin/flow-hook`, they are in that
/// directory, as configured, with no restart of the Nexus; and Codex's MCP
/// command and shell PATH follow.
#[test]
fn the_configured_harness_hook_names_the_directory_of_the_flow_clients() {
    use crate::performing::ComposesLaunchSockets;
    use crate::socket_link::{NamesFlowCliDirectory, NamesFlowClients, NamesFlowTool};
    use crate::store::socket_links::ConfiguresSocketLinks;
    let directory = tempfile::tempdir().expect("fixture root");
    let main = place(directory.path(), "main");
    configured(&main, directory.path());
    let nexus = RunningNexus::open(&main).expect("configured Nexus opens");
    let links = directory.path().join("links");
    nexus
        .store
        .configure_socket_link(&meta_signal_flow::SocketLinkChange::Directory(Some(
            meta_signal_flow::SocketLinkDirectory(links.to_string_lossy().into_owned()),
        )))
        .unwrap();
    nexus
        .store
        .configure_socket_link(&meta_signal_flow::SocketLinkChange::OrdinaryMcp(Some(
            meta_signal_flow::OrdinaryMcpExecutable("/ignored/flow-mcp".into()),
        )))
        .unwrap();

    let beside = std::env::current_exe()
        .expect("test executable")
        .parent()
        .expect("executable directory")
        .to_path_buf();
    assert_eq!(
        nexus.herdr.flow_clients().flow_cli_directory(),
        Some(beside.clone())
    );
    assert_eq!(
        nexus.herdr.flow_clients().flow_tool(),
        Some(beside.join("flow-mcp"))
    );
    assert_eq!(
        nexus.launch_sockets_now().unwrap().mcp,
        Some(beside.join("flow-mcp"))
    );

    let clients = directory.path().join("state/nexus/main/current/bin");
    let declared = ConfigurationChange::HarnessHook(meta_signal_flow::generated::signal::Path(
        clients.join("flow-hook").to_string_lossy().into_owned(),
    ));
    assert_eq!(
        nexus.dispatch_meta(meta_signal_flow::Input::Configure(declared.clone())),
        meta_signal_flow::Output::Configured(declared)
    );
    assert_eq!(
        nexus.herdr.flow_clients().flow_cli_directory(),
        Some(clients.clone())
    );
    assert_eq!(
        nexus.herdr.flow_clients().flow_tool(),
        Some(clients.join("flow-mcp"))
    );
    let sockets = nexus.launch_sockets_now().unwrap();
    assert_eq!(sockets.mcp, Some(clients.join("flow-mcp")));
    // Claude's MCP config names that path, never a resolved one.
    use crate::socket_link::DeclaresClaudeMcpServers;
    let config = sockets
        .claude_mcp_config(&links.join("abc123.sock"))
        .unwrap()
        .expect("threads get a flow tool");
    assert_eq!(
        config["mcpServers"]["flow"]["command"],
        clients.join("flow-mcp").to_string_lossy().as_ref()
    );
    // The hook the settings carry is the configured path itself.
    for command in hook_commands(&nexus) {
        assert!(
            command.starts_with(&format!("'{}' ", clients.join("flow-hook").display())),
            "{command}"
        );
    }
}

/// Every launch composes the name Flow's own MCP server stands under as
/// Configure declares it then: after Configure.FlowMcpServerName the next
/// launch's sockets give Claude's MCP configuration and a Codex thread's
/// start configuration the server under the new name, and under the old
/// name no more, with no restart of the Nexus.
#[test]
fn a_launch_after_a_configured_flow_mcp_server_name_names_flows_server_so() {
    use crate::performing::ComposesLaunchSockets;
    use crate::socket_link::{
        DeclaresClaudeMcpServers, DeclaresCodexSocketBinding, DeclaresCodexStartConfig,
        LinksOrdinarySocket,
    };
    use crate::store::socket_links::ConfiguresSocketLinks;
    let directory = tempfile::tempdir().expect("fixture root");
    let main = place(directory.path(), "main");
    configured(&main, directory.path());
    let nexus = RunningNexus::open(&main).expect("configured Nexus opens");
    let links = directory.path().join("links");
    std::fs::create_dir_all(&links).unwrap();
    nexus
        .store
        .configure_socket_link(&meta_signal_flow::SocketLinkChange::Directory(Some(
            meta_signal_flow::SocketLinkDirectory(links.to_string_lossy().into_owned()),
        )))
        .unwrap();
    nexus
        .store
        .configure_socket_link(&meta_signal_flow::SocketLinkChange::OrdinaryMcp(Some(
            meta_signal_flow::OrdinaryMcpExecutable("/ignored/flow-mcp".into()),
        )))
        .unwrap();
    // The names Flow's own server stands under in Claude's configuration
    // and in a Codex thread's.
    let composed = |nexus: &RunningNexus| {
        let sockets = nexus.launch_sockets_now().unwrap();
        let claude = sockets
            .claude_mcp_config(&links.join("abc123.sock"))
            .unwrap()
            .expect("threads get a flow tool")["mcpServers"]
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect::<Vec<_>>();
        let binding = sockets
            .prepare_codex_binding()
            .unwrap()
            .expect("threads get a flow tool");
        let named = binding.flow_server_name().map(str::to_owned);
        let codex = sockets
            .codex_start_config(Some(&binding))
            .unwrap()
            .0
            .into_keys()
            .filter(|key| key.starts_with("mcp_servers."))
            .collect::<Vec<_>>();
        (claude, codex, named)
    };
    assert_eq!(
        composed(&nexus),
        (
            vec!["flow".to_owned()],
            vec!["mcp_servers.flow".to_owned()],
            Some("flow".to_owned())
        )
    );

    let declared =
        ConfigurationChange::FlowMcpServerName(meta_signal_flow::McpServerName("flowNexus".into()));
    assert_eq!(
        nexus.dispatch_meta(meta_signal_flow::Input::Configure(declared.clone())),
        meta_signal_flow::Output::Configured(declared)
    );
    assert_eq!(
        composed(&nexus),
        (
            vec!["flowNexus".to_owned()],
            vec!["mcp_servers.flowNexus".to_owned()],
            Some("flowNexus".to_owned())
        )
    );
}
