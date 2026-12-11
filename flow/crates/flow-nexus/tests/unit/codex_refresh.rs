//! A restarted Codex thread is given the Flow clients now configured: the
//! configuration composed anew, the stored row replaced, the thread resumed
//! with it once nothing is subscribed, and the new flow-mcp proven running
//! as a child of the app-server. The test process stands as the app-server:
//! it listens on the endpoint's socket, so the kernel names it, and a child
//! it spawns when the fake receives the resume is the thread's new MCP
//! server; a resume the app-server "ignores" spawns none.

use super::NexusFixture;
use super::send_tool::{
    FakeAppServer, RunsFakeAppServer as _, SeatsCodexFlows as _, accepting_codex_endpoint,
};
use crate::codex::CodexThreadConfiguration;
use crate::codex_refresh::RefreshesCodexThread;
use crate::live::HoldsLiveValue;
use crate::store::ReadsFlowRows as _;
use crate::store::codex_thread_configuration::KeepsCodexThreadConfiguration;
use crate::store::faculty_fixture::NamesFixtureFaculty as _;
use crate::store::restart::RecordsRestarts;
use meta_signal_flow::{OldSeat, RestartFailure, RestartPhase, RestartRecord};
use signal_flow::{Faculty, HarnessKind, HerdrRouteSelection};
use std::{
    fs,
    os::unix::{net::UnixListener, process::CommandExt as _},
    path::PathBuf,
    process::{Command, Stdio},
};

const THREAD: &str = "01a0b22c-0000-7000-8000-0000000000a1";
const FLOW: &str = "a1a1a1";
const OLD_FLOW_MCP: &str = "/nix/store/old-flow/bin/flow-mcp";

fn seat_address() -> Faculty {
    "operatorFieldLuna".fixture_faculty()
}

/// The world of one restart: a Codex seat on its thread, an app-server the
/// test process stands as, and the clients' directory the hook names.
struct World {
    fixture: NexusFixture,
    fake: FakeAppServer,
    _server: UnixListener,
    /// `<tmp>/current/bin`, where flow-hook and flow-mcp are.
    clients: PathBuf,
    links: PathBuf,
    record: RestartRecord,
    launch: signal_flow::ComposedLaunch,
}

impl World {
    /// The harness hook Configured at `<tmp>/current/bin/flow-hook`.
    fn new() -> Self {
        let mut fixture = NexusFixture::new();
        fixture.codex_seat(FLOW, THREAD, "w1:p5", "gpt-sol", seat_address());
        let fake = accepting_codex_endpoint(&mut fixture, "gpt-sol", THREAD);
        let root = fixture.directory.path().to_path_buf();
        // The test process is the app-server the endpoint's socket reaches.
        let socket = root.join("app-server.sock");
        let server = UnixListener::bind(&socket).expect("app-server socket");
        {
            let endpoints = fixture.nexus.codex_endpoints.edit();
            for endpoint in [&mut endpoints.stable, &mut endpoints.next] {
                if endpoint.model_names.contains("gpt-sol") {
                    endpoint.socket = socket.to_string_lossy().into_owned();
                }
            }
        }
        let clients = root.join("current/bin");
        fs::create_dir_all(&clients).unwrap();
        let links = root.join("links");
        fs::create_dir_all(&links).unwrap();
        {
            use crate::store::socket_links::ConfiguresSocketLinks;
            let store = &fixture.nexus.store;
            store
                .configure_socket_link(&meta_signal_flow::SocketLinkChange::Directory(Some(
                    meta_signal_flow::SocketLinkDirectory(links.to_string_lossy().into_owned()),
                )))
                .unwrap();
            store
                .configure_socket_link(&meta_signal_flow::SocketLinkChange::OrdinaryMcp(Some(
                    meta_signal_flow::OrdinaryMcpExecutable(
                        clients.join("flow-mcp").to_string_lossy().into_owned(),
                    ),
                )))
                .unwrap();
        }
        // What a Configure of the HarnessHook does to the running Nexus
        // (the launching_nexus test configures it itself; a Configure also
        // resets the fixture's endpoints, which this world sets after).
        fixture
            .nexus
            .herdr
            .harness_hook
            .replace(clients.join("flow-hook"));
        let node = fixture.nexus.store.flow_node(FLOW).unwrap().unwrap();
        let HerdrRouteSelection::Available(route) = node.herdr_route_selection else {
            panic!("the seat is routed")
        };
        let record = RestartRecord {
            flow_id: flow_ethos::FlowId(FLOW.into()),
            native_session_id: signal_flow::NativeSessionId(THREAD.into()),
            faculty: seat_address(),
            old_seat: OldSeat {
                herdr_route: route,
                process_option: None,
            },
            restart_phase: RestartPhase::Closed,
            attempts: meta_signal_flow::Attempts(1),
        };
        let mut launch = crate::herdr::launch::tests::launch(HarnessKind::Codex);
        launch.launch_profile.faculty = seat_address();
        launch.launch_profile.model_name = flow_ethos::ModelName("gpt-sol".into());
        Self {
            fixture,
            fake,
            _server: server,
            clients,
            links,
            record,
            launch,
        }
    }

    fn stored(&self) -> Option<CodexThreadConfiguration> {
        self.fixture
            .nexus
            .store
            .codex_thread_configuration(THREAD)
            .unwrap()
    }

    fn fake(&self) -> &FakeAppServer {
        &self.fake
    }
}

fn entry(configuration: &CodexThreadConfiguration, key: &str) -> serde_json::Value {
    configuration.0[key].clone()
}

/// What the stored configuration gives the thread, whole: the flow-mcp
/// command, its binding, and the tool shell's PATH.
fn flow_mcp_command(configuration: &CodexThreadConfiguration) -> String {
    entry(configuration, "mcp_servers.flow")["command"]
        .as_str()
        .unwrap()
        .to_owned()
}

fn shell_path(configuration: &CodexThreadConfiguration) -> String {
    entry(configuration, "shell_environment_policy.set.PATH")
        .as_str()
        .unwrap()
        .to_owned()
}

/// The app-server loading the thread cold: the MCP server its new
/// configuration names under `name` runs as a child of this process, its
/// first argument the configured command as Codex starts it, blocked on its
/// input until the test ends it.
fn loads_thread(resume: &serde_json::Value, name: &str) -> std::process::Child {
    let server = &resume["params"]["config"][format!("mcp_servers.{name}")];
    Command::new("sh")
        .arg0(server["command"].as_str().unwrap())
        .args(["-c", "read line"])
        .stdin(Stdio::piped())
        .env(
            "FLOW_MCP_CODEX_BINDINGS",
            server["env"]["FLOW_MCP_CODEX_BINDINGS"].as_str().unwrap(),
        )
        .spawn()
        .expect("the thread's flow-mcp starts")
}

/// A restart applies the refresh while the app-server loads the thread cold
/// from the resume, or ignores the resume as it does a thread it holds with
/// a subscriber.
fn applied(world: &World, cold: bool) -> (Result<(), RestartFailure>, serde_json::Value) {
    applied_under(world, cold, "flow")
}

/// As `applied`, the app-server starting the server the resume names
/// `name`.
fn applied_under(
    world: &World,
    cold: bool,
    name: &str,
) -> (Result<(), RestartFailure>, serde_json::Value) {
    let refresh = world
        .fixture
        .nexus
        .composed_codex_refresh(&world.record, &world.launch)
        .expect("the configuration composes");
    std::thread::scope(|scope| {
        let server = scope.spawn(|| {
            let sent = world
                .fake()
                .written_on(1, |message| message["method"] == "thread/resume");
            let resume = sent
                .iter()
                .find(|message| message["method"] == "thread/resume")
                .cloned()
                .expect("the thread is resumed");
            let child = cold.then(|| loads_thread(&resume, name));
            (resume, child)
        });
        let result = world
            .fixture
            .nexus
            .applied_codex_refresh(&world.record, refresh);
        let (resume, child) = server.join().unwrap();
        if let Some(mut child) = child {
            let _ = child.kill();
            let _ = child.wait();
        }
        (result, resume)
    })
}

/// A thread whose launch kept a row with store paths gets it replaced, whole,
/// by the configuration composed from the clients the hook names, and is
/// resumed with it once, on a connection of its own.
#[test]
fn a_restart_replaces_the_row_and_cold_resumes_with_the_fresh_configuration() {
    let world = World::new();
    let old = CodexThreadConfiguration(
        serde_json::json!({
            "mcp_servers.flow": { "command": OLD_FLOW_MCP, "args": ["--socket-links", "/old"] },
            "shell_environment_policy.set.PATH": "/nix/store/old-flow/bin:/usr/bin",
            "shell_environment_policy.set.FLOW_ID": FLOW,
        })
        .as_object()
        .unwrap()
        .clone(),
    );
    assert!(
        world
            .fixture
            .nexus
            .store
            .record_codex_thread_configuration(THREAD, &old)
            .unwrap()
    );

    let (result, resume) = applied(&world, true);
    assert_eq!(result, Ok(()));

    let fresh = world.stored().expect("the thread holds a row");
    assert_ne!(fresh, old);
    assert_eq!(
        flow_mcp_command(&fresh),
        format!("{}/flow-mcp", world.clients.display())
    );
    assert!(
        shell_path(&fresh).starts_with(&format!("{}:", world.clients.display())),
        "{}",
        shell_path(&fresh)
    );
    assert_eq!(entry(&fresh, "shell_environment_policy.set.FLOW_ID"), FLOW);
    assert_eq!(resume["params"]["threadId"], THREAD);
    assert_eq!(resume["params"]["excludeTurns"], true);
    assert_eq!(
        resume["params"]["config"],
        serde_json::Value::Object(fresh.0.clone())
    );
    // The binding file the new MCP server is told names this thread's flow.
    let binding = entry(&fresh, "mcp_servers.flow")["env"]["FLOW_MCP_CODEX_BINDINGS"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(binding.starts_with(&world.links.to_string_lossy().into_owned()));
    assert_eq!(
        fs::read_to_string(&binding).unwrap(),
        serde_json::json!([[THREAD, FLOW]]).to_string()
    );
}

/// A thread opened before Flow kept a row has none, and a restart gives it
/// one.
#[test]
fn a_row_less_thread_gets_one_at_its_restart() {
    let world = World::new();
    assert_eq!(world.stored(), None);
    let (result, _) = applied(&world, true);
    assert_eq!(result, Ok(()));
    let row = world.stored().expect("the restart gave the thread a row");
    assert_eq!(
        flow_mcp_command(&row),
        format!("{}/flow-mcp", world.clients.display())
    );
}

/// A resume the app-server ignores, a thread it holds with a subscriber,
/// answers success and starts no MCP server: the restart fails, naming the
/// configuration it did not apply.
#[test]
fn an_ignored_resume_is_a_failed_restart_naming_the_unapplied_configuration() {
    let world = World::new();
    let (result, _) = applied(&world, false);
    let Err(RestartFailure::ResumeRefused(reason)) = result else {
        panic!("{result:?}")
    };
    assert!(reason.starts_with("ConfigNotApplied"), "{reason}");
    assert!(
        reason.contains(&format!("{}/flow-mcp", world.clients.display())),
        "{reason}"
    );
}

/// The send-tool responder is kept off a thread while its restart record
/// stands, so no subscriber makes the app-server ignore the new
/// configuration; it comes back when the record is gone.
#[test]
fn the_responder_waits_off_the_thread_while_its_restart_record_stands() {
    use crate::send_tool::{KeepsSendToolResponders, SendToolResponders};
    let world = World::new();
    let mut responders = SendToolResponders::default();
    assert!(responders.wanted(&world.fixture.nexus).contains_key(THREAD));
    world
        .fixture
        .nexus
        .store
        .record_restart(world.record.clone())
        .unwrap();
    assert!(!responders.wanted(&world.fixture.nexus).contains_key(THREAD));
}

/// A further MCP server whose name sorts before Flow's own is never taken
/// for flow-mcp: the restart gives the thread both, finds flow-mcp by its
/// name and proves it running.
#[test]
fn a_restart_finds_flow_mcp_by_its_name_beside_a_server_that_sorts_before_it() {
    use crate::codex_refresh::NamesExpectedServer as _;
    use crate::store::ManagesMetaflowState as _;
    let world = World::new();
    let communication = meta_signal_flow::McpServer {
        mcp_server_name: meta_signal_flow::McpServerName("communication".into()),
        mcp_server_command: meta_signal_flow::McpServerCommand(
            "/opt/communication/bin/communication-mcp".into(),
        ),
        mcp_server_arguments: meta_signal_flow::McpServerArguments(vec![
            "{ communication «Hand the living something.» «One datom.» }".into(),
        ]),
        mcp_server_environment: meta_signal_flow::McpServerEnvironment(vec![
            "XDG_CONFIG_HOME".into(),
            "XDG_RUNTIME_DIR".into(),
        ]),
    };
    world
        .fixture
        .nexus
        .store
        .configure_change(meta_signal_flow::ConfigurationChange::McpServer(
            communication,
        ))
        .unwrap();

    let (result, resume) = applied(&world, true);
    assert_eq!(result, Ok(()));

    let fresh = world.stored().expect("the thread holds a row");
    assert_eq!(
        fresh
            .0
            .keys()
            .filter(|key| key.starts_with("mcp_servers."))
            .collect::<Vec<_>>(),
        ["mcp_servers.communication", "mcp_servers.flow"]
    );
    assert_eq!(
        entry(&fresh, "mcp_servers.communication"),
        serde_json::json!({
            "command": "/opt/communication/bin/communication-mcp",
            "args": ["{ communication «Hand the living something.» «One datom.» }"],
            "env_vars": ["XDG_CONFIG_HOME", "XDG_RUNTIME_DIR"],
        })
    );
    assert_eq!(
        resume["params"]["config"],
        serde_json::Value::Object(fresh.0.clone())
    );
    let expected = fresh
        .expected_server("flow")
        .expect("flow-mcp is found by its name");
    assert_eq!(expected.command, world.clients.join("flow-mcp"));
    assert_eq!(
        expected.binding,
        entry(&fresh, "mcp_servers.flow")["env"]["FLOW_MCP_CODEX_BINDINGS"]
            .as_str()
            .unwrap()
    );
    assert_eq!(fresh.expected_server("communication"), None);
}

/// A restart resumes the thread as many times as the configured pacing it
/// began with says before it calls the configuration unapplied: one resume
/// more is one app-server connection more.
#[test]
fn a_restart_resumes_as_many_times_as_the_configured_pacing_says() {
    use crate::codex_refresh::{ColdResumePacing, DeclaresColdResumePacing};
    let connections = |resumes: i64| {
        let world = World::new();
        world
            .fixture
            .nexus
            .cold_resume_pacing
            .replace(ColdResumePacing::of(
                meta_signal_flow::ResumeBound(resumes),
                meta_signal_flow::Duration(1),
            ));
        let before = world.fake().runs();
        let (result, _) = applied(&world, false);
        let Err(RestartFailure::ResumeRefused(reason)) = result else {
            panic!("{result:?}")
        };
        assert!(reason.starts_with("ConfigNotApplied"), "{reason}");
        world.fake().runs() - before
    };
    assert_eq!(connections(2), connections(1) + 1);
}

/// A restart reads the app-server's children as often as the configured
/// pacing it began with says: a poll longer than its patience for the one
/// resume is slept whole before the configuration is called unapplied, where
/// the seeded poll would have ended the wait at the patience.
#[test]
fn a_restart_polls_the_app_servers_children_as_the_configured_pacing_says() {
    use crate::codex_refresh::{ColdResumePacing, DeclaresColdResumePacing};
    let world = World::new();
    let patience = world.fixture.nexus.codex_endpoints.current().timeout;
    let poll = patience + std::time::Duration::from_secs(1);
    world
        .fixture
        .nexus
        .cold_resume_pacing
        .replace(ColdResumePacing::of(
            meta_signal_flow::ResumeBound(1),
            meta_signal_flow::Duration(i64::try_from(poll.as_millis()).unwrap()),
        ));
    let began = std::time::Instant::now();
    let (result, _) = applied(&world, false);
    let waited = began.elapsed();
    let Err(RestartFailure::ResumeRefused(reason)) = result else {
        panic!("{result:?}")
    };
    // The resume itself was answered: what is unapplied is the configuration.
    assert!(
        reason.contains(&format!("{}/flow-mcp", world.clients.display())),
        "{reason}"
    );
    assert!(waited >= poll, "waited {waited:?}, the poll is {poll:?}");
}

/// A thread launched while Flow's own server stood under `flow` restarts
/// after Configure.FlowMcpServerName names it otherwise: the restart composes
/// the name configured as it begins, finds flow-mcp by the name its binding
/// gives it, proves it running, and leaves the thread's row with the server
/// under the new name alone.
#[test]
fn a_thread_launched_under_the_old_name_restarts_under_the_configured_one() {
    use crate::codex_refresh::NamesExpectedServer as _;
    use crate::store::ManagesMetaflowState as _;
    let world = World::new();
    let old = CodexThreadConfiguration(
        serde_json::json!({
            "mcp_servers.flow": { "command": OLD_FLOW_MCP, "args": ["--socket-links", "/old"] },
            "shell_environment_policy.set.FLOW_ID": FLOW,
        })
        .as_object()
        .unwrap()
        .clone(),
    );
    assert!(
        world
            .fixture
            .nexus
            .store
            .record_codex_thread_configuration(THREAD, &old)
            .unwrap()
    );
    world
        .fixture
        .nexus
        .store
        .configure_change(meta_signal_flow::ConfigurationChange::FlowMcpServerName(
            meta_signal_flow::McpServerName("flowNexus".into()),
        ))
        .unwrap();

    let (result, resume) = applied_under(&world, true, "flowNexus");
    assert_eq!(result, Ok(()));

    let fresh = world.stored().expect("the thread holds a row");
    assert_eq!(
        fresh
            .0
            .keys()
            .filter(|key| key.starts_with("mcp_servers."))
            .collect::<Vec<_>>(),
        ["mcp_servers.flowNexus"]
    );
    assert_eq!(
        resume["params"]["config"],
        serde_json::Value::Object(fresh.0.clone())
    );
    let expected = fresh
        .expected_server("flowNexus")
        .expect("flow-mcp is found by the configured name");
    assert_eq!(expected.command, world.clients.join("flow-mcp"));
    assert_eq!(fresh.expected_server("flow"), None);
}
