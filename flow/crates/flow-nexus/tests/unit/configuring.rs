//! Configure declares one configuration family whole: the declaration
//! replaces the committed family in one commit and leaves every other row as
//! it was, so the effective family is always the last declaration. A refused
//! declaration changes nothing. The running Nexus takes a replaced value at
//! once, without a restart, and a subscription sees it.

use super::handover_configuration::APPROVED_RECOVERY_TEXT;
use crate::generated::operation::{Operation, Outcome};
use crate::live::HoldsLiveValue;
use crate::performing::Performs;
use crate::store::faculty_fixture::NamesFixtureFaculty as _;
use crate::store::harness_features::seeded::{CapsuleSeed, ReadsSeededHarnesses};
use crate::store::metaflow::MutatesMetaflows;
use crate::store::{
    ConfigurationOnlyStore, ConfiguresOnlyStore, DefaultConfiguration, FlowStore,
    ManagesMetaflowState, OpensFlowStore, ReadsFlowRows, RegistersFlowIdentity, SeedsConfiguration,
};
use crate::{Dispatches, OpensRunningNexus, RunningNexus};
use meta_signal_flow::{
    ConfigurationChange, ConfigurationSnapshot, ConfigureHarnessFlags, ConfigureMetaflow,
    ConfigureModel, ConfigureNexus, ConfigureRefusal, ConfigureThreshold, HeartbeatConfig,
    Output as MetaResponse,
};
use signal_flow::{
    Bind_Data, EndpointSelection, Faculty, FlowLifecycle, FlowNode, FlowOrigin, HarnessKind,
    HerdrRoute, HerdrRouteSelection, Lock_Data, Model, Origin, Output, Process,
};
use std::collections::BTreeSet;

/// This test process as Flow identifies a peer: its pid and its start time
/// in clock ticks, field 22 of `/proc/<pid>/stat`.
fn this_process() -> Process {
    let stat = std::fs::read_to_string("/proc/self/stat").expect("own stat");
    let (_, fields) = stat.rsplit_once(") ").expect("stat fields");
    let started = fields
        .split_whitespace()
        .nth(19)
        .and_then(|field| field.parse().ok())
        .map(flow_ethos::Started)
        .expect("start time");
    Process {
        pid: flow_ethos::Pid(i64::from(std::process::id())),
        started,
    }
}

#[test]
fn harness_flags_are_per_metaflow_persistent_and_absent_by_default() {
    let fixture = ConfiguredStore::new();
    let nexus = fixture.open();
    let address = "flagsTestFieldSol".fixture_faculty();
    assert!(
        nexus
            .store
            .configuration_snapshot()
            .unwrap()
            .unwrap()
            .configured_harness_flags
            .0
            .is_empty(),
        "an older configuration has the empty family"
    );
    assert_eq!(nexus.store.harness_flags(&address).unwrap(), "");
    assert_eq!(
        configure(
            &nexus,
            ConfigurationChange::HarnessFlags(vec![
                ConfigureHarnessFlags {
                    faculty: address.clone(),
                    harness_flag_text: meta_signal_flow::HarnessFlagText(
                        "--one 'two three'".into()
                    ),
                },
                ConfigureHarnessFlags {
                    faculty: address.clone(),
                    harness_flag_text: meta_signal_flow::HarnessFlagText("--duplicate".into()),
                },
            ])
        ),
        MetaResponse::ConfigureRefused(ConfigureRefusal::DuplicateEntry)
    );
    assert_eq!(nexus.store.harness_flags(&address).unwrap(), "");
    configures(
        &nexus,
        ConfigurationChange::HarnessFlags(vec![ConfigureHarnessFlags {
            faculty: address.clone(),
            harness_flag_text: meta_signal_flow::HarnessFlagText("--one 'two three'".into()),
        }]),
    );
    assert_eq!(
        nexus.store.harness_flags(&address).unwrap(),
        "--one 'two three'"
    );
    drop(nexus);
    let reopened = fixture.open();
    assert_eq!(
        reopened.store.harness_flags(&address).unwrap(),
        "--one 'two three'"
    );
}

#[test]
fn heartbeat_configuration_requires_a_positive_period_and_unique_recipients() {
    let fixture = ConfiguredStore::new();
    let nexus = fixture.open();
    let recipient = "heartbeatTestFieldSol".fixture_faculty();
    assert_eq!(
        configure(
            &nexus,
            ConfigurationChange::Heartbeat(Some(HeartbeatConfig {
                heartbeat_period_seconds: meta_signal_flow::HeartbeatPeriodSeconds(60),
                heartbeat_recipients: meta_signal_flow::HeartbeatRecipients(vec![
                    recipient.clone(),
                    recipient
                ]),
            }))
        ),
        MetaResponse::ConfigureRefused(ConfigureRefusal::DuplicateEntry),
    );
    assert_eq!(
        configure(
            &nexus,
            ConfigurationChange::Heartbeat(Some(HeartbeatConfig {
                heartbeat_period_seconds: meta_signal_flow::HeartbeatPeriodSeconds(0),
                heartbeat_recipients: meta_signal_flow::HeartbeatRecipients(vec![]),
            }))
        ),
        MetaResponse::ConfigureRefused(ConfigureRefusal::StoreRefused),
    );
}

/// A further MCP server under `name`, running `command` with `arguments`
/// and forwarding `environment`.
fn mcp_server(
    name: &str,
    command: &str,
    arguments: &[&str],
    environment: &[&str],
) -> meta_signal_flow::McpServer {
    let owned = |words: &[&str]| words.iter().map(|word| (*word).to_owned()).collect();
    meta_signal_flow::McpServer {
        mcp_server_name: meta_signal_flow::McpServerName(name.into()),
        mcp_server_command: meta_signal_flow::McpServerCommand(command.into()),
        mcp_server_arguments: meta_signal_flow::McpServerArguments(owned(arguments)),
        mcp_server_environment: meta_signal_flow::McpServerEnvironment(owned(environment)),
    }
}

/// The further MCP servers a launch reads, in the order of their names.
fn launched_mcp_servers(nexus: &RunningNexus) -> Vec<meta_signal_flow::McpServer> {
    use crate::store::socket_links::ConfiguresSocketLinks;
    nexus
        .store
        .launch_sockets()
        .expect("the launch sockets read")
        .configured_mcp
}

/// A further MCP server is declared whole under its name, replaced by a
/// Configure of its name, taken away by Remove, and kept across a reopen;
/// the snapshot and every launch read them in the order of their names. A
/// store no server was declared in holds none. A server whose command is not
/// an absolute path, or that takes the name Flow's own server has, is
/// refused and changes nothing. A store opened for configuration only
/// declares one the same way.
#[test]
fn further_mcp_servers_are_configured_replaced_removed_and_kept_across_a_reopen() {
    use meta_signal_flow::{Input, McpServerFault, McpServerName, Removal};
    let fixture = ConfiguredStore::new();
    let nexus = fixture.open();
    assert!(snapshot(&nexus).configured_mcp_servers.0.is_empty());
    assert!(launched_mcp_servers(&nexus).is_empty());
    let communication = mcp_server(
        "communication",
        "/opt/communication/bin/communication-mcp",
        &["{ communication «Hand the living something.» «One datom.» }"],
        &["XDG_CONFIG_HOME", "XDG_RUNTIME_DIR"],
    );
    let archive = mcp_server("archive", "/opt/archive/bin/archive-mcp", &[], &[]);
    configures(
        &nexus,
        ConfigurationChange::McpServer(communication.clone()),
    );
    configures(&nexus, ConfigurationChange::McpServer(archive.clone()));
    configures_nothing(
        &fixture,
        &nexus,
        ConfigurationChange::McpServer(archive.clone()),
    );
    assert_eq!(
        snapshot(&nexus).configured_mcp_servers.0,
        vec![archive.clone(), communication.clone()]
    );
    // A Configure of a name held replaces that server whole.
    let replaced = mcp_server(
        "communication",
        "/opt/communication-next/bin/communication-mcp",
        &["--quiet"],
        &[],
    );
    configures(&nexus, ConfigurationChange::McpServer(replaced.clone()));
    assert_eq!(
        launched_mcp_servers(&nexus),
        vec![archive.clone(), replaced.clone()]
    );
    for (declared, fault) in [
        (
            mcp_server("relative", "bin/relative-mcp", &[], &[]),
            McpServerFault::CommandNotAbsolute,
        ),
        (
            mcp_server("flow", "/opt/other/bin/flow-mcp", &[], &[]),
            McpServerFault::NameIsFlows,
        ),
    ] {
        let before = store_bytes(&fixture);
        assert_eq!(
            configure(&nexus, ConfigurationChange::McpServer(declared)),
            MetaResponse::ConfigureRefused(ConfigureRefusal::McpServerRefused(fault))
        );
        assert!(store_bytes(&fixture) == before, "a refusal writes nothing");
    }
    drop(nexus);
    let reopened = fixture.open();
    assert_eq!(
        snapshot(&reopened).configured_mcp_servers.0,
        vec![archive.clone(), replaced.clone()]
    );
    assert_eq!(
        launched_mcp_servers(&reopened),
        vec![archive.clone(), replaced]
    );
    let removal = Removal::McpServer(McpServerName("communication".into()));
    assert_eq!(
        reopened.dispatch_meta(Input::Remove(removal.clone())),
        MetaResponse::Removed(removal.clone())
    );
    assert_eq!(launched_mcp_servers(&reopened), vec![archive.clone()]);
    // Removed again, with no server of that name held, nothing is written.
    let before = store_bytes(&fixture);
    assert_eq!(
        reopened.dispatch_meta(Input::Remove(removal.clone())),
        MetaResponse::Removed(removal)
    );
    assert!(
        store_bytes(&fixture) == before,
        "the store is byte-identical"
    );
    drop(reopened);
    let configuration =
        ConfigurationOnlyStore::open(fixture.path()).expect("the configuration store opens");
    assert_eq!(
        configuration
            .configure_change(ConfigurationChange::McpServer(communication.clone()))
            .expect("the configuration store declares it"),
        crate::store::ConfigurationCommit::Written
    );
    assert!(matches!(
        configuration.configure_change(ConfigurationChange::McpServer(mcp_server(
            "relative",
            "relative-mcp",
            &[],
            &[]
        ))),
        Err(crate::store::StoreError::ConfigureRefused(
            ConfigureRefusal::McpServerRefused(McpServerFault::CommandNotAbsolute)
        ))
    ));
    drop(configuration);
    assert_eq!(
        launched_mcp_servers(&fixture.open()),
        vec![archive, communication]
    );
}

const TERRA: &str = "gpt-6.1-terra";
const SOL: &str = "gpt-6.2-sol";
const LUNA: &str = "gpt-6-luna";

pub(crate) struct ConfiguredStore {
    _directory: tempfile::TempDir,
    defaults: DefaultConfiguration,
    place: crate::place::Place,
    store_path: String,
}

impl ConfiguredStore {
    pub(crate) fn path(&self) -> &std::path::Path {
        std::path::Path::new(&self.store_path)
    }
    /// A configured store: Nexus, Models and Thresholds declared through
    /// Configure, a registered flow, Message bound and a lock held.
    pub(crate) fn new() -> Self {
        let directory = tempfile::tempdir().expect("temporary state");
        let defaults = DefaultConfiguration {
            home: directory.path().join("home"),
            runtime_directory: directory.path().join("runtime"),
        };
        let path = |name: &str| directory.path().join(name).to_string_lossy().into_owned();
        // The place keeps its memory at <State>/flow.sema.
        let place = crate::place::Place {
            place_name: crate::place::PlaceName("main".into()),
            runtime: crate::place::Runtime(path("runtime/nexus/main")),
            state: crate::place::State(directory.path().to_string_lossy().into_owned()),
        };
        let store_path = path("flow.sema");
        let configuration = ConfigurationOnlyStore::open(std::path::Path::new(&store_path))
            .expect("configuration store");
        for change in [
            ConfigurationChange::Nexus(Self::nexus(&defaults, &[TERRA, SOL, LUNA], 30)),
            ConfigurationChange::Models(vec![ConfigureModel {
                model: Model::Astra,
                native: meta_signal_flow::Native("gpt-6.2-astra".into()),
            }]),
            ConfigurationChange::Thresholds(vec![ConfigureThreshold {
                model_name: flow_ethos::ModelName("claude-fable-5-2".into()),
                refresh_threshold: meta_signal_flow::RefreshThreshold(200_000),
            }]),
        ]
        .into_iter()
        .chain(
            CapsuleSeed::seeded_harnesses()
                .into_iter()
                .map(ConfigurationChange::Harness),
        ) {
            configuration
                .configure_change(change)
                .expect("configuration commits");
        }
        drop(configuration);
        let store = FlowStore::open_configured(std::path::Path::new(&store_path))
            .expect("configured store opens");
        store
            .register_flow(Self::flow_node())
            .expect("flow registers");
        let peer = this_process();
        assert!(matches!(
            store
                .bind_metaflow(
                    Bind_Data {
                        faculty: Self::message(),
                        process: peer.clone(),
                    },
                    None,
                )
                .expect("bind reads"),
            Output::Bound(_)
        ));
        assert!(matches!(
            store
                .lock_metaflow(
                    Lock_Data {
                        first_faculty: Self::message(),
                        second_faculty: Self::message(),
                    },
                    100,
                )
                .expect("lock reads"),
            Output::Locked(_)
        ));
        drop(store);
        Self {
            _directory: directory,
            defaults,
            place,
            store_path,
        }
    }

    fn nexus(defaults: &DefaultConfiguration, stable: &[&str], lease: i64) -> ConfigureNexus {
        let settings = defaults.configuration();
        let mut stable_codex = settings.stable_codex;
        let stable_names: Vec<String> = stable.iter().map(|model| (*model).to_owned()).collect();
        let stable_name_set: BTreeSet<_> = stable_names.iter().cloned().collect();
        stable_codex.model_name_vector = stable_names
            .iter()
            .map(|model| flow_ethos::ModelName(model.clone()))
            .collect();
        let mut next_codex = settings.next_codex;
        next_codex
            .model_name_vector
            .retain(|model| !stable_name_set.contains(&model.0));
        ConfigureNexus {
            source_root: flow_ethos::SourceRoot(settings.source_root),
            first_codex_endpoint: stable_codex,
            second_codex_endpoint: next_codex,
            harness_profiles: flow_ethos::HarnessProfiles(settings.harness_profile_vector),
            meta_faculties: flow_ethos::MetaFaculties(settings.meta_faculties),
            message_nexus_path_option: Some(flow_ethos::MessageNexusPath(
                settings.message_nexus_path.clone(),
            )),
            message_nexus_binary_option: Some(flow_ethos::MessageNexusBinary(
                std::env::current_exe()
                    .expect("test executable")
                    .to_string_lossy()
                    .into_owned(),
            )),
            curriculum_nexus_path: meta_signal_flow::CurriculumNexusPath(
                "/fixture/curriculum.sock".into(),
            ),
            lease: flow_ethos::Lease(lease),
            presentation_prompt_option: None,
            herdr_session_name: signal_flow::HerdrSessionName("messaging-build".into()),
            herdr_config_root: meta_signal_flow::HerdrConfigRoot(
                defaults
                    .home
                    .join("herdr-config")
                    .to_string_lossy()
                    .into_owned(),
            ),
        }
    }

    fn message() -> Faculty {
        "messageFieldAstra".fixture_faculty()
    }

    fn flow_node() -> FlowNode {
        FlowNode {
            flow_id: flow_ethos::FlowId("da1e3f".into()),
            session_id: signal_flow::SessionId("claude-session".into()),
            harness_kind: HarnessKind::Claude,
            endpoint_selection: EndpointSelection::Unavailable,
            herdr_route_selection: HerdrRouteSelection::Available(HerdrRoute {
                herdr_session_name: signal_flow::HerdrSessionName("messaging-build".into()),
                herdr_agent_name: signal_flow::HerdrAgentName("recipient".into()),
                herdr_pane_id: signal_flow::HerdrPaneId("w1:p2".into()),
                herdr_terminal_id: signal_flow::HerdrTerminalId("term-current".into()),
            }),
            origin: Origin::Flow(FlowOrigin {
                flow_id: flow_ethos::FlowId("da1e3f".into()),
                session_id: signal_flow::SessionId("claude-session".into()),
            }),
            flow_lifecycle: FlowLifecycle::Active,
        }
    }

    pub(crate) fn open(&self) -> RunningNexus {
        RunningNexus::open(&self.place).expect("configured Nexus opens")
    }
}

/// Everything a store holds outside its Nexus value, read through the
/// operations that serve it.
#[derive(Debug, PartialEq)]
struct OtherRows {
    models: Vec<ConfigureModel>,
    thresholds: Vec<ConfigureThreshold>,
    flow: Option<FlowNode>,
    metaflows: Vec<flow_ethos::Metaflow>,
    message_bound: bool,
    message_locked: bool,
}

fn other_rows(nexus: &RunningNexus) -> OtherRows {
    let ConfigurationSnapshot {
        configured_models: meta_signal_flow::ConfiguredModels(models),
        configured_thresholds: meta_signal_flow::ConfiguredThresholds(thresholds),
        ..
    } = snapshot(nexus);
    let peer = this_process();
    OtherRows {
        models,
        thresholds,
        flow: nexus.store.flow_node("da1e3f").expect("flow reads"),
        metaflows: nexus.store.list_metaflows().expect("metaflows read"),
        message_bound: nexus
            .store
            .bound_process(&ConfiguredStore::message())
            .expect("binding reads")
            == Some(peer),
        message_locked: nexus
            .store
            .stored_metaflow_lock(&ConfiguredStore::message())
            .expect("lock reads")
            .is_some(),
    }
}

fn snapshot(nexus: &RunningNexus) -> ConfigurationSnapshot {
    nexus
        .store
        .configuration_snapshot()
        .expect("snapshot reads")
        .expect("store configured")
}

fn stable_models(nexus: &RunningNexus) -> BTreeSet<String> {
    nexus.codex_endpoints.current().stable.model_names.clone()
}

fn configure(nexus: &RunningNexus, change: ConfigurationChange) -> MetaResponse {
    nexus.dispatch_meta(meta_signal_flow::Input::Configure(change))
}

/// A Configure the Nexus takes is answered Configured with the change it
/// was given, echoed whole.
fn configures(nexus: &RunningNexus, change: ConfigurationChange) {
    assert_eq!(
        configure(nexus, change.clone()),
        MetaResponse::Configured(change)
    );
}

/// The store's Memory file, byte for byte as it stands.
fn store_bytes(fixture: &ConfiguredStore) -> Vec<u8> {
    std::fs::read(fixture.path()).expect("the store file reads")
}

/// A Configure that changes nothing is answered Configured with its change
/// echoed, as every Configure is, and writes nothing: the store's file is
/// byte-identical after it.
fn configures_nothing(
    fixture: &ConfiguredStore,
    nexus: &RunningNexus,
    change: ConfigurationChange,
) {
    let before = store_bytes(fixture);
    configures(nexus, change);
    assert!(
        store_bytes(fixture) == before,
        "the store is byte-identical"
    );
}

/// A permaflow of `faculty` on `model` with `leave_outs`, a versioned system
/// module and nothing else.
pub(crate) fn permaflow(
    faculty: Faculty,
    model: Model,
    leave_outs: Vec<signal_flow::LeaveOut>,
) -> ConfigureMetaflow {
    ConfigureMetaflow {
        effort: meta_signal_flow::Effort::Default,
        faculty,
        model,
        root_option: None,
        leave_outs: signal_flow::LeaveOuts(leave_outs),
        system_modules: signal_flow::SystemModules(vec![signal_flow::ModuleIdentity(
            "spirit:core:0".into(),
        )]),
        prompt_modules: signal_flow::PromptModules(Vec::new()),
        flow_kind: signal_flow::FlowKind::Regular,
        tool_set: signal_flow::ToolSet::Default,
        continuity: meta_signal_flow::Continuity::OneShot,
        refresh_mode: meta_signal_flow::RefreshMode::Automatic,
        purpose: meta_signal_flow::Purpose(String::new()),
        records: meta_signal_flow::Records(Vec::new()),
    }
}

fn quaternary_field() -> Faculty {
    "flowFieldTerra".fixture_faculty()
}

/// The domain a fixture faculty carries, as Configure.Domains registers it.
fn fixture_domain(faculty: &Faculty) -> flow_ethos::CamelId {
    use crate::store::faculty_fixture::{NamesFixtureFaculty, ReadsFixtureWord};
    faculty.fixture_word().fixture_domain()
}

/// The Herdr placement is the session's name alone: `default`, Herdr's own
/// default session, is accepted and placed; a name Herdr would not take is
/// refused and changes nothing. The configured root is read by no code.
#[test]
fn configure_accepts_the_default_herdr_session_by_its_name_alone() {
    use crate::herdr::HerdrTarget;
    let fixture = ConfiguredStore::new();
    let nexus = fixture.open();
    let mut default = ConfiguredStore::nexus(&fixture.defaults, &[TERRA, SOL, LUNA], 30);
    default.herdr_session_name = signal_flow::HerdrSessionName("default".into());
    default.herdr_config_root = meta_signal_flow::HerdrConfigRoot("relative/unread".into());
    configures(&nexus, ConfigurationChange::Nexus(default.clone()));
    assert!(matches!(
        nexus.herdr.target.current().as_ref(),
        HerdrTarget::Named(placed) if placed.session == "default"
    ));
    for refused in ["", "..", "a/b", "with space"] {
        let mut invalid = default.clone();
        invalid.herdr_session_name = signal_flow::HerdrSessionName(refused.into());
        assert_eq!(
            configure(&nexus, ConfigurationChange::Nexus(invalid)),
            MetaResponse::ConfigureRefused(ConfigureRefusal::StoreRefused),
            "{refused:?}"
        );
    }
    assert_eq!(snapshot(&nexus).configured_nexus.0, default);
}

/// A Configure value applied to a running Nexus takes effect without a
/// restart: the next launch reads the replaced Codex endpoints.
#[test]
fn configure_nexus_replaces_only_the_nexus_value_and_takes_effect_without_a_restart() {
    let fixture = ConfiguredStore::new();
    let nexus = fixture.open();
    let before = other_rows(&nexus);
    assert_eq!(before.models.len(), 1);
    assert_eq!(before.thresholds.len(), 1);
    assert!(before.flow.is_some() && before.message_bound && before.message_locked);
    assert_eq!(before.metaflows.len(), 1);

    let replaced = ConfiguredStore::nexus(&fixture.defaults, &[SOL, LUNA], 45);
    configures(&nexus, ConfigurationChange::Nexus(replaced.clone()));
    assert_eq!(
        snapshot(&nexus).configured_nexus.0,
        replaced,
        "the whole value replaced"
    );
    assert_eq!(other_rows(&nexus), before, "no other row changed");
    // The same declaration again writes nothing.
    configures_nothing(
        &fixture,
        &nexus,
        ConfigurationChange::Nexus(replaced.clone()),
    );

    // The running Nexus serves the replaced endpoints at once.
    assert_eq!(
        stable_models(&nexus),
        BTreeSet::from([SOL.to_owned(), LUNA.to_owned()])
    );
    drop(nexus);

    // The next open serves the replaced value and still holds every row.
    let reopened = fixture.open();
    assert_eq!(
        stable_models(&reopened),
        BTreeSet::from([SOL.to_owned(), LUNA.to_owned()])
    );
    assert_eq!(snapshot(&reopened).configured_nexus.0, replaced);
    assert_eq!(other_rows(&reopened), before);
}

/// ObserveConfiguration sees the configuration on open, then the value a
/// Configure replaced, as it is applied: the subscriber sleeps until the
/// change is announced.
#[test]
fn a_subscription_sees_the_configuration_as_it_changes() {
    use crate::observe_configuration::ObservesConfiguration;
    use crate::store::AnnouncesLaunchChanges;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;
    let fixture = ConfiguredStore::new();
    let nexus = fixture.open();
    let replaced = ConfiguredStore::nexus(&fixture.defaults, &[SOL, LUNA], 45);
    let disconnected = AtomicBool::new(false);
    let (frames, received) = std::sync::mpsc::channel();
    std::thread::scope(|scope| {
        let observer = scope.spawn(|| {
            nexus.observe_configuration(&disconnected, &mut |response| {
                frames
                    .send(response.clone())
                    .map_err(|error| error.to_string())
            })
        });
        let MetaResponse::Configuration(first) = received
            .recv_timeout(Duration::from_secs(10))
            .expect("the configuration on open")
        else {
            panic!("a configured store answers its snapshot")
        };
        assert_ne!(first.configured_nexus.0, replaced);
        configures(&nexus, ConfigurationChange::Nexus(replaced.clone()));
        let MetaResponse::Configuration(second) = received
            .recv_timeout(Duration::from_secs(10))
            .expect("the configuration as it changed")
        else {
            panic!("the change is a snapshot")
        };
        assert_eq!(second.configured_nexus.0, replaced);
        disconnected.store(true, Ordering::Release);
        nexus.configuration_changes.announce();
        assert!(observer.join().expect("observer joins").is_err());
    });
}

/// A model both Codex servers list is served by either: the thread's chosen
/// server places it.
#[test]
fn one_model_on_both_codex_servers_is_configured() {
    let fixture = ConfiguredStore::new();
    let nexus = fixture.open();
    let mut overlapping = ConfiguredStore::nexus(&fixture.defaults, &[SOL, LUNA], 45);
    overlapping
        .second_codex_endpoint
        .model_name_vector
        .push(flow_ethos::ModelName(LUNA.to_owned()));
    assert_eq!(
        configure(&nexus, ConfigurationChange::Nexus(overlapping.clone())),
        MetaResponse::Configured(ConfigurationChange::Nexus(overlapping.clone()))
    );
    assert_eq!(snapshot(&nexus).configured_nexus.0, overlapping);
}

#[test]
fn a_refused_declaration_changes_nothing() {
    let fixture = ConfiguredStore::new();
    let nexus = fixture.open();
    let before = snapshot(&nexus);
    let rows = other_rows(&nexus);
    // One key named twice is not a family.
    let model = |native: &str| ConfigureModel {
        model: Model::Sol,
        native: meta_signal_flow::Native(native.into()),
    };
    assert_eq!(
        configure(
            &nexus,
            ConfigurationChange::Models(vec![model("gpt-6.2-sol"), model("gpt-6.2-sol")])
        ),
        MetaResponse::ConfigureRefused(ConfigureRefusal::DuplicateEntry)
    );
    assert_eq!(snapshot(&nexus), before);
    assert_eq!(other_rows(&nexus), rows);
    drop(nexus);
    let reopened = fixture.open();
    assert_eq!(snapshot(&reopened), before);
    assert_eq!(other_rows(&reopened), rows);
}

#[test]
fn each_family_is_its_last_declaration() {
    let fixture = ConfiguredStore::new();
    let nexus = fixture.open();
    let nexus_before = snapshot(&nexus).configured_nexus;

    // In the order the snapshot reads them, by Model name.
    let models = vec![
        ConfigureModel {
            model: Model::Haiku,
            native: meta_signal_flow::Native("claude-haiku-5-5".into()),
        },
        ConfigureModel {
            model: Model::Opus,
            native: meta_signal_flow::Native("claude-opus-5-5".into()),
        },
        ConfigureModel {
            model: Model::Sol,
            native: meta_signal_flow::Native(SOL.into()),
        },
    ];
    configures(&nexus, ConfigurationChange::Models(models.clone()));
    // The Primary model the store held is gone: it is not declared.
    assert_eq!(snapshot(&nexus).configured_models.0, models);
    configures_nothing(
        &fixture,
        &nexus,
        ConfigurationChange::Models(models.clone()),
    );

    let thresholds = vec![
        ConfigureThreshold {
            model_name: flow_ethos::ModelName("claude-opus-5-5".into()),
            refresh_threshold: meta_signal_flow::RefreshThreshold(200_000),
        },
        ConfigureThreshold {
            model_name: flow_ethos::ModelName("gpt-6.2-sol".into()),
            refresh_threshold: meta_signal_flow::RefreshThreshold(150_000),
        },
    ];
    configures(&nexus, ConfigurationChange::Thresholds(thresholds.clone()));
    assert_eq!(snapshot(&nexus).configured_thresholds.0, thresholds);

    // A permaflow carries its leave-outs: the Metaflows family declared
    // again replaces each permaflow whole, and one it leaves out is gone
    // with its leave-outs.
    let first = vec![
        permaflow(
            quaternary_field(),
            Model::Terra,
            vec![signal_flow::LeaveOut(flow_ethos::FeatureName(
                "SkillTool".to_string(),
            ))],
        ),
        permaflow(
            ConfiguredStore::message(),
            Model::Astra,
            vec![signal_flow::LeaveOut(flow_ethos::FeatureName(
                "ClaudeMd".to_string(),
            ))],
        ),
    ];
    {
        use crate::store::faculty_fixture::RegistersFixtureNames;
        configures(&nexus, first.fixture_domains());
    }
    configures(&nexus, ConfigurationChange::Metaflows(first));
    let second = vec![permaflow(
        quaternary_field(),
        Model::Terra,
        vec![
            signal_flow::LeaveOut(flow_ethos::FeatureName("SkillTool".to_string())),
            signal_flow::LeaveOut(flow_ethos::FeatureName("WorkflowTool".to_string())),
        ],
    )];
    configures(&nexus, ConfigurationChange::Metaflows(second.clone()));
    assert_eq!(snapshot(&nexus).configured_metaflows.0, second);
    assert!(
        nexus
            .store
            .declared_leave_outs(&ConfiguredStore::message())
            .unwrap()
            .is_empty()
    );
    // A fresh store trusts no send server; a declaration names each pair.
    assert!(snapshot(&nexus).configured_send_servers.0.is_empty());
    let send_servers = vec![meta_signal_flow::ConfigureSendServer {
        codex_app_server_binary: meta_signal_flow::CodexAppServerBinary(
            "/nix/store/codex/bin/codex".into(),
        ),
        mcp_send_server_binary: meta_signal_flow::McpSendServerBinary(
            "/nix/store/send/bin/flow-send-mcp".into(),
        ),
    }];
    configures(
        &nexus,
        ConfigurationChange::SendServers(send_servers.clone()),
    );
    assert_eq!(snapshot(&nexus).configured_send_servers.0, send_servers);
    // The effective snapshot equals the last declaration of every family,
    // across a restart.
    drop(nexus);
    let reopened = fixture.open();
    assert_eq!(
        snapshot(&reopened),
        ConfigurationSnapshot {
            configured_model_efforts: snapshot(&reopened).configured_model_efforts,
            successor_recovery_text: meta_signal_flow::SuccessorRecoveryText(
                APPROVED_RECOVERY_TEXT.into()
            ),
            configured_nexus: nexus_before,
            configured_models: meta_signal_flow::ConfiguredModels(models),
            configured_thresholds: meta_signal_flow::ConfiguredThresholds(thresholds),
            configured_send_servers: meta_signal_flow::ConfiguredSendServers(send_servers),
            configured_metaflows: meta_signal_flow::ConfiguredMetaflows(second),
            configured_harness_flags: meta_signal_flow::ConfiguredHarnessFlags(Vec::new()),
            configured_investigation: meta_signal_flow::ConfiguredInvestigation(None),
            configured_heartbeat: meta_signal_flow::ConfiguredHeartbeat(None),
            configured_protected_faculties: meta_signal_flow::ConfiguredProtectedFaculties(vec![]),
            configured_presentation_faculties: meta_signal_flow::ConfiguredPresentationFaculties(
                vec![]
            ),
            configured_handover_policies: meta_signal_flow::ConfiguredHandoverPolicies(
                meta_signal_flow::HandoverPoliciesConfiguration::Unconfigured
            ),
            configured_handover_archive: meta_signal_flow::ConfiguredHandoverArchive(
                meta_signal_flow::HandoverArchiveConfiguration::Unconfigured
            ),
            configured_handover_count: meta_signal_flow::ConfiguredHandoverCount(
                meta_signal_flow::HandoverCountConfiguration::Unconfigured
            ),
            configured_publication_deadline: meta_signal_flow::ConfiguredPublicationDeadline(
                meta_signal_flow::Duration(60_000)
            ),
            configured_counters: meta_signal_flow::ConfiguredCounters(
                meta_signal_flow::ConfigureCounters {
                    logical_delivery: meta_signal_flow::LogicalDelivery(1),
                    queue_attempt: meta_signal_flow::QueueAttempt(3),
                    send_outcome: meta_signal_flow::SendOutcome(1),
                }
            ),
            configured_request_id_draws: meta_signal_flow::ConfiguredRequestIdDraws(
                meta_signal_flow::DrawBound(64)
            ),
            configured_announcement_tries: meta_signal_flow::ConfiguredAnnouncementTries(
                meta_signal_flow::TryBound(3)
            ),
            configured_context_warning_policies: meta_signal_flow::ConfiguredContextWarningPolicies(
                vec![]
            ),
            configured_harness_hook_events: meta_signal_flow::ConfiguredHarnessHookEvents(vec![]),
            configured_harness_hook: meta_signal_flow::ConfiguredHarnessHook(
                meta_signal_flow::HarnessHookConfiguration::Unconfigured
            ),
            configured_ended_turn_retention: meta_signal_flow::ConfiguredEndedTurnRetention(
                meta_signal_flow::TurnRetentionBound(crate::store::SEEDED_ENDED_TURN_RETENTION)
            ),
            configured_waits: seeded_waits(),
            configured_ancestry_limit: meta_signal_flow::ConfiguredAncestryLimit(
                meta_signal_flow::AncestorBound(crate::store::SEEDED_ANCESTRY_LIMIT)
            ),
            configured_readiness_lines: meta_signal_flow::ConfiguredReadinessLines(
                meta_signal_flow::LineBound(crate::store::SEEDED_READINESS_LINES)
            ),
            configured_workspace_trusts: meta_signal_flow::ConfiguredWorkspaceTrusts(vec![]),
            configured_mcp_servers: meta_signal_flow::ConfiguredMcpServers(vec![]),
            configured_codex_cold_resumes: meta_signal_flow::ConfiguredCodexColdResumes(
                meta_signal_flow::ResumeBound(3)
            ),
            configured_codex_child_poll: meta_signal_flow::ConfiguredCodexChildPoll(
                meta_signal_flow::Duration(100)
            ),
            configured_codex_app_server_timeout: meta_signal_flow::ConfiguredCodexAppServerTimeout(
                meta_signal_flow::Duration(10_000)
            ),
            configured_curriculum_answer_limit: meta_signal_flow::ConfiguredCurriculumAnswerLimit(
                meta_signal_flow::ByteBound(67_108_864)
            ),
            configured_flow_mcp_server_name: meta_signal_flow::ConfiguredFlowMcpServerName(
                meta_signal_flow::McpServerName("flow".into())
            ),
            configured_remembering_depth: meta_signal_flow::ConfiguredRememberingDepth(
                signal_flow::RememberingDepth(1)
            ),
        }
    );
    // An empty declaration empties the family.
    configures(&reopened, ConfigurationChange::Metaflows(Vec::new()));
    assert!(snapshot(&reopened).configured_metaflows.0.is_empty());
    configures_nothing(
        &fixture,
        &reopened,
        ConfigurationChange::Metaflows(Vec::new()),
    );
}

#[test]
fn a_launch_after_a_replaced_declaration_takes_the_new_defaults() {
    let fixture = ConfiguredStore::new();
    let mut nexus = fixture.open();
    *nexus.composer.edit() = crate::composition::tests::fixture_composer();
    let mut profile = crate::composition::tests::fixture_profile();
    profile.faculty = quaternary_field();
    // A first launch: it names no predecessor, so no handover is read under
    // the store's root.
    profile.flow_id_option = None;
    profile.model_name = flow_ethos::ModelName("claude-haiku-5-5".into());
    let composed_leave_outs =
        |nexus: &RunningNexus| match nexus.perform(Operation::Compose(profile.clone())) {
            Outcome::Composed(launch) => launch.leave_outs.0,
            outcome => panic!("launch not composed: {outcome:?}"),
        };
    {
        configures(
            &nexus,
            ConfigurationChange::Domains(vec![fixture_domain(&quaternary_field())]),
        );
    }
    configures(
        &nexus,
        ConfigurationChange::Permaflow(crate::store::faculty_fixture::permaflow(permaflow(
            quaternary_field(),
            Model::Terra,
            vec![signal_flow::LeaveOut(flow_ethos::FeatureName(
                "WorkflowTool".to_string(),
            ))],
        ))),
    );
    assert_eq!(
        composed_leave_outs(&nexus),
        [signal_flow::LeaveOut(flow_ethos::FeatureName(
            "WorkflowTool".to_string()
        ))]
    );
    // The leave-outs an Amend adds are the ones the next launch takes.
    for leave_out in [
        signal_flow::LeaveOut(flow_ethos::FeatureName("SkillTool".to_string())),
        signal_flow::LeaveOut(flow_ethos::FeatureName("ClaudeMd".to_string())),
    ] {
        configures(
            &nexus,
            ConfigurationChange::Amend(meta_signal_flow::Amend_Data {
                faculty: quaternary_field(),
                change: meta_signal_flow::Change::Add(meta_signal_flow::Element::LeaveOut(
                    leave_out,
                )),
            }),
        );
    }
    assert_eq!(
        composed_leave_outs(&nexus),
        [
            signal_flow::LeaveOut(flow_ethos::FeatureName("WorkflowTool".to_string())),
            signal_flow::LeaveOut(flow_ethos::FeatureName("SkillTool".to_string())),
            signal_flow::LeaveOut(flow_ethos::FeatureName("ClaudeMd".to_string()))
        ]
    );
}

/// A launch names its model exactly: the transcript's model is compared with
/// it string for string. A Claude alias, which Claude Code resolves without
/// telling, and a name carrying a context suffix are not composed, so no
/// pane is opened and no prompt is typed for them; the full name the
/// transcript records is composed; a model a Codex endpoint lists is exact
/// by that list.
#[test]
fn a_launch_naming_a_claude_alias_is_not_composed_and_its_full_name_is() {
    use crate::generated::starter::DerivesHarness;
    let fixture = ConfiguredStore::new();
    let mut nexus = fixture.open();
    *nexus.composer.edit() = crate::composition::tests::fixture_composer();
    let mut profile = crate::composition::tests::fixture_profile();
    profile.faculty = quaternary_field();
    // A first launch: it names no predecessor, so no handover is read under
    // the store's root.
    profile.flow_id_option = None;
    for inexact in [
        "haiku",
        "claude-opus-5-5[1m]",
        "Claude-Haiku-5-5",
        "claude-",
    ] {
        profile.model_name = flow_ethos::ModelName(inexact.into());
        assert_eq!(
            nexus.perform(Operation::Compose(profile.clone())),
            Outcome::Failed(
                crate::generated::operation::Failed_Data::CompositionRefused(
                    signal_flow::CompositionRefusal::InexactModel
                )
            ),
            "{inexact}"
        );
    }
    profile.model_name = flow_ethos::ModelName("claude-haiku-5-5".into());
    assert!(matches!(
        nexus.perform(Operation::Compose(profile.clone())),
        Outcome::Composed(_)
    ));
    assert_eq!(
        nexus.codex_endpoints.current().harness_for(SOL),
        HarnessKind::Codex
    );
    assert!(nexus.codex_endpoints.current().launches_exactly(SOL));
    assert!(
        !nexus
            .codex_endpoints
            .current()
            .launches_exactly("gpt-6-unlisted")
    );
}

/// A permaflow naming a leave-out of another harness than its Model runs
/// on is refused UnknownFeature, naming it, whether declared whole, in the
/// Metaflows family or added by an Amend: nothing is written. While the
/// Model has no native model configured the harness is not known and the
/// leave-outs are taken as declared.
#[test]
fn a_leave_out_of_another_harness_is_an_unknown_feature_and_writes_nothing() {
    let fixture = ConfiguredStore::new();
    let nexus = fixture.open();
    // Sol runs a model the stable Codex endpoint lists: on Codex.
    configures(
        &nexus,
        ConfigurationChange::Models(vec![
            ConfigureModel {
                model: Model::Astra,
                native: meta_signal_flow::Native("gpt-6.2-astra".into()),
            },
            ConfigureModel {
                model: Model::Sol,
                native: meta_signal_flow::Native(SOL.into()),
            },
        ]),
    );
    let codex = "codexSeatMindSol".fixture_faculty();
    {
        configures(
            &nexus,
            ConfigurationChange::Domains(vec![
                fixture_domain(&codex),
                fixture_domain(&quaternary_field()),
            ]),
        );
    }
    configures(
        &nexus,
        ConfigurationChange::Permaflow(crate::store::faculty_fixture::permaflow(permaflow(
            codex.clone(),
            Model::Sol,
            vec![signal_flow::LeaveOut(flow_ethos::FeatureName(
                "AgentsMd".to_string(),
            ))],
        ))),
    );
    let before = snapshot(&nexus);
    let rows = other_rows(&nexus);
    for refused in [
        ConfigurationChange::Permaflow(crate::store::faculty_fixture::permaflow(permaflow(
            codex.clone(),
            Model::Sol,
            vec![
                signal_flow::LeaveOut(flow_ethos::FeatureName("AgentsMd".to_string())),
                signal_flow::LeaveOut(flow_ethos::FeatureName("ClaudeMd".to_string())),
            ],
        ))),
        ConfigurationChange::Metaflows(vec![
            permaflow(
                quaternary_field(),
                Model::Terra,
                vec![signal_flow::LeaveOut(flow_ethos::FeatureName(
                    "SkillTool".to_string(),
                ))],
            ),
            permaflow(
                codex.clone(),
                Model::Sol,
                vec![signal_flow::LeaveOut(flow_ethos::FeatureName(
                    "ClaudeMd".to_string(),
                ))],
            ),
        ]),
        ConfigurationChange::Amend(meta_signal_flow::Amend_Data {
            faculty: codex.clone(),
            change: meta_signal_flow::Change::Add(meta_signal_flow::Element::LeaveOut(
                signal_flow::LeaveOut(flow_ethos::FeatureName("ClaudeMd".to_string())),
            )),
        }),
    ] {
        assert_eq!(
            configure(&nexus, refused),
            MetaResponse::ConfigureRefused(ConfigureRefusal::UnknownFeature(
                flow_ethos::FeatureName("ClaudeMd".to_string())
            ))
        );
        assert_eq!(snapshot(&nexus), before);
        assert_eq!(other_rows(&nexus), rows);
    }
    // Terra has no native model: its harness is not known yet.
    configures(
        &nexus,
        ConfigurationChange::Permaflow(crate::store::faculty_fixture::permaflow(permaflow(
            quaternary_field(),
            Model::Terra,
            vec![signal_flow::LeaveOut(flow_ethos::FeatureName(
                "ClaudeMd".to_string(),
            ))],
        ))),
    );
    // The configuration-only listener refuses the same entry the same way.
    drop(nexus);
    let configuration = ConfigurationOnlyStore::open(std::path::Path::new(&fixture.store_path))
        .expect("stopped store reopens");
    let committed = configuration
        .configuration_snapshot()
        .expect("reads")
        .expect("configured")
        .metaflows;
    assert!(matches!(
        configuration.configure_change(ConfigurationChange::Permaflow(crate::store::faculty_fixture::permaflow(permaflow(
            codex.clone(),
            Model::Sol,
            vec![signal_flow::LeaveOut(flow_ethos::FeatureName("SkillTool".to_string()))]
        )))),
        Err(crate::store::StoreError::UnknownFeature(name)) if name.0 == "SkillTool"
    ));
    assert_eq!(
        configuration
            .configuration_snapshot()
            .expect("reads")
            .expect("configured")
            .metaflows,
        committed
    );
}

/// A Start naming no leave-outs takes its permaflow's, which are of the
/// harness its Model runs on. A Start on the other harness, which only a
/// Models or Nexus change since the declaration makes, is refused rather
/// than started without them; a Start naming its own replaces them.
#[test]
fn a_start_takes_its_permaflow_s_leave_outs_and_another_harness_refuses_them() {
    let fixture = ConfiguredStore::new();
    let mut nexus = fixture.open();
    *nexus.composer.edit() = crate::composition::tests::fixture_composer();
    {
        configures(
            &nexus,
            ConfigurationChange::Domains(vec![fixture_domain(&quaternary_field())]),
        );
    }
    configures(
        &nexus,
        ConfigurationChange::Permaflow(crate::store::faculty_fixture::permaflow(permaflow(
            quaternary_field(),
            Model::Terra,
            vec![
                signal_flow::LeaveOut(flow_ethos::FeatureName("WorkflowTool".to_string())),
                signal_flow::LeaveOut(flow_ethos::FeatureName("ClaudeMd".to_string())),
            ],
        ))),
    );
    let mut profile = crate::composition::tests::fixture_profile();
    profile.faculty = quaternary_field();
    // A first launch: it names no predecessor, so no handover is read under
    // the store's root.
    profile.flow_id_option = None;
    profile.leave_outs_option = None;
    profile.model_name = flow_ethos::ModelName(SOL.into());
    assert_eq!(
        nexus.perform(Operation::Compose(profile.clone())),
        Outcome::Failed(crate::generated::operation::Failed_Data::LeaveOutRefused(
            signal_flow::LeaveOutRefusal(signal_flow::LeaveOut(flow_ethos::FeatureName(
                "WorkflowTool".to_string()
            )))
        ))
    );
    let mut own = profile.clone();
    own.leave_outs_option = Some(signal_flow::LeaveOuts(vec![signal_flow::LeaveOut(
        flow_ethos::FeatureName("AgentsMd".to_string()),
    )]));
    match nexus.perform(Operation::Compose(own)) {
        Outcome::Composed(launch) => {
            assert_eq!(launch.harness_kind, HarnessKind::Codex);
            assert_eq!(
                launch.leave_outs.0,
                [signal_flow::LeaveOut(flow_ethos::FeatureName(
                    "AgentsMd".to_string()
                ))]
            );
        }
        outcome => panic!("Codex launch not composed: {outcome:?}"),
    }
    profile.model_name = flow_ethos::ModelName("claude-haiku-5-5".into());
    match nexus.perform(Operation::Compose(profile)) {
        Outcome::Composed(launch) => assert_eq!(
            launch.leave_outs.0,
            [
                signal_flow::LeaveOut(flow_ethos::FeatureName("WorkflowTool".to_string())),
                signal_flow::LeaveOut(flow_ethos::FeatureName("ClaudeMd".to_string()))
            ]
        ),
        outcome => panic!("Claude launch not composed: {outcome:?}"),
    }
}

#[test]
fn a_fresh_store_takes_its_first_nexus_declaration() {
    let directory = tempfile::tempdir().expect("temporary state");
    let defaults = DefaultConfiguration {
        home: directory.path().join("home"),
        runtime_directory: directory.path().join("runtime"),
    };
    let path = directory.path().join("flow.sema");
    let store = ConfigurationOnlyStore::open(&path).expect("fresh store");
    assert_eq!(store.configuration_snapshot().expect("reads"), None);
    let declared = ConfiguredStore::nexus(&defaults, &[SOL, LUNA], 45);
    assert_eq!(
        store
            .configure_change(ConfigurationChange::Nexus(declared.clone()))
            .expect("first declaration commits"),
        crate::store::ConfigurationCommit::Written
    );
    assert_eq!(
        store
            .configuration_snapshot()
            .expect("reads")
            .map(|snapshot| snapshot.nexus),
        Some(declared)
    );
}

#[test]
fn a_store_configured_while_stopped_opens_with_the_replaced_value() {
    let fixture = ConfiguredStore::new();
    let path = std::path::Path::new(&fixture.store_path);
    let rows = other_rows(&fixture.open());
    let replaced = ConfiguredStore::nexus(&fixture.defaults, &[SOL, LUNA], 30);
    let configuration = ConfigurationOnlyStore::open(path).expect("stopped store reopens");
    assert_eq!(
        configuration
            .configure_change(ConfigurationChange::Nexus(replaced.clone()))
            .expect("stopped store takes the declaration"),
        crate::store::ConfigurationCommit::Written
    );
    drop(configuration);
    let nexus = fixture.open();
    assert_eq!(snapshot(&nexus).configured_nexus.0, replaced);
    assert_eq!(other_rows(&nexus), rows);
    assert!(!stable_models(&nexus).contains(TERRA));
}

/// The counters a Configure declared are kept in Memory: a reopen reads
/// them back as the snapshot's last field and allocates from them.
#[test]
fn configured_counters_are_kept_across_a_reopen() {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use protos::{Compactable, Protosizable, ReaderBudget};
    let ask = |nexus: &RunningNexus, text: &str| -> String {
        let mut budget = Budget {
            remaining: 65536,
            reader: ReaderBudget::try_from(65536).expect("a constant reader budget"),
            depth: 0,
            maximum_depth: 1024,
        };
        let query = Potential::<meta_signal_flow::Input>::from(text)
            .actualize(&mut budget)
            .unwrap_or_else(|error| panic!("{text}: {error:?}"));
        nexus
            .dispatch_meta(query)
            .datomize(vec![])
            .protosize()
            .compact()
    };
    let fixture = ConfiguredStore::new();
    let nexus = fixture.open();
    assert_eq!(
        ask(&nexus, "Configure.Counters.{ 120 45 300 }"),
        "Configured.Counters.{ 120 45 300 }"
    );
    drop(nexus);
    let reopened = fixture.open();
    let kept = ask(&reopened, "Configuration");
    assert!(
        kept.ends_with(&format!(
            " None None [] [] {{ 120 45 300 }} 64 3 Unconfigured [] [] «{APPROVED_RECOVERY_TEXT}» 64 [] [ {{ AgentStart 30000 }} {{ PaneReady 5000 }} {{ HerdrReply 30000 }} {{ CurriculumExchange 30000 }} {{ PaneTitle 10000 }} {{ AgentRest 30000 }} {{ PromptSubmission 5000 }} {{ PaneRender 1000 }} ] 64 50 [] [] 3 100 10000 67108864 flow 1 }}"
        )),
        "kept across a reopen: {kept}"
    );
    assert_eq!(
        ask(&reopened, "Configure.Counters.{ 119 45 300 }"),
        "ConfigureRefused.CountersRefused.Lowered.{ 120 45 300 }"
    );
}

/// ProtectedFaculties is one family: declared whole, one entry per Address,
/// read back in Address order, and kept across a reopen. An Address named
/// twice, or one whose topic is not camelCase, is refused and changes
/// nothing.
#[test]
fn protected_addresses_persist_across_reopen() {
    let fixture = ConfiguredStore::new();
    let nexus = fixture.open();
    let fable = "corePsycheFable".fixture_faculty();
    let other = "versionZeroMindAstra".fixture_faculty();
    assert_eq!(
        snapshot(&nexus).configured_protected_faculties,
        meta_signal_flow::ConfiguredProtectedFaculties(Vec::<Faculty>::new())
    );
    configures(
        &nexus,
        ConfigurationChange::ProtectedFaculties(vec![fable.clone(), other.clone()]),
    );
    configures_nothing(
        &fixture,
        &nexus,
        ConfigurationChange::ProtectedFaculties(vec![other.clone(), fable.clone()]),
    );
    assert_eq!(
        configure(
            &nexus,
            ConfigurationChange::ProtectedFaculties(vec![fable.clone(), fable.clone()])
        ),
        MetaResponse::ConfigureRefused(ConfigureRefusal::DuplicateEntry)
    );
    let declared = snapshot(&nexus).configured_protected_faculties;
    assert_eq!(declared.0.len(), 2);
    assert!(declared.0.contains(&fable) && declared.0.contains(&other));
    drop(nexus);
    let reopened = fixture.open();
    assert_eq!(snapshot(&reopened).configured_protected_faculties, declared);
    configures(
        &reopened,
        ConfigurationChange::ProtectedFaculties(vec![fable.clone()]),
    );
    drop(reopened);
    assert_eq!(
        snapshot(&fixture.open()).configured_protected_faculties,
        meta_signal_flow::ConfiguredProtectedFaculties(vec![fable])
    );
}

#[test]
fn request_policy_fields_replace_independently_validate_and_survive_reopen() {
    let fixture = ConfiguredStore::new();
    let nexus = fixture.open();
    let seeded = snapshot(&nexus);
    assert_eq!(
        seeded.configured_request_id_draws,
        meta_signal_flow::ConfiguredRequestIdDraws(meta_signal_flow::DrawBound(64))
    );
    assert_eq!(
        seeded.configured_announcement_tries,
        meta_signal_flow::ConfiguredAnnouncementTries(meta_signal_flow::TryBound(3))
    );

    configures(
        &nexus,
        ConfigurationChange::AnnouncementTries(meta_signal_flow::TryBound(7)),
    );
    let after_tries = snapshot(&nexus);
    assert_eq!(
        after_tries.configured_request_id_draws,
        meta_signal_flow::ConfiguredRequestIdDraws(meta_signal_flow::DrawBound(64))
    );
    assert_eq!(
        after_tries.configured_announcement_tries,
        meta_signal_flow::ConfiguredAnnouncementTries(meta_signal_flow::TryBound(7))
    );

    configures(
        &nexus,
        ConfigurationChange::RequestIdDraws(meta_signal_flow::DrawBound(19)),
    );
    let after_draws = snapshot(&nexus);
    assert_eq!(
        after_draws.configured_request_id_draws,
        meta_signal_flow::ConfiguredRequestIdDraws(meta_signal_flow::DrawBound(19))
    );
    assert_eq!(
        after_draws.configured_announcement_tries,
        meta_signal_flow::ConfiguredAnnouncementTries(meta_signal_flow::TryBound(7))
    );
    assert_eq!(
        configure(
            &nexus,
            ConfigurationChange::RequestIdDraws(meta_signal_flow::DrawBound(0))
        ),
        MetaResponse::ConfigureRefused(ConfigureRefusal::RequestIdDrawsRefused)
    );
    assert_eq!(
        configure(
            &nexus,
            ConfigurationChange::AnnouncementTries(meta_signal_flow::TryBound(-1))
        ),
        MetaResponse::ConfigureRefused(ConfigureRefusal::AnnouncementTriesRefused)
    );
    assert_eq!(snapshot(&nexus), after_draws);
    drop(nexus);
    let reopened = fixture.open();
    assert_eq!(snapshot(&reopened), after_draws);

    configures(
        &reopened,
        ConfigurationChange::RequestIdDraws(meta_signal_flow::DrawBound(23)),
    );
    configures(
        &reopened,
        ConfigurationChange::AnnouncementTries(meta_signal_flow::TryBound(5)),
    );
    let opposite = snapshot(&reopened);
    assert_eq!(
        opposite.configured_request_id_draws,
        meta_signal_flow::ConfiguredRequestIdDraws(meta_signal_flow::DrawBound(23))
    );
    assert_eq!(
        opposite.configured_announcement_tries,
        meta_signal_flow::ConfiguredAnnouncementTries(meta_signal_flow::TryBound(5))
    );
}

/// The two permaflows the Amend tests change one value of and keep: Alpha
/// on Codex (Sol runs a model the stable Codex endpoint lists), Beta on
/// Claude (Opus runs a Claude model). Models declared to say so.
fn amend_world() -> (
    ConfiguredStore,
    RunningNexus,
    ConfigureMetaflow,
    ConfigureMetaflow,
) {
    let fixture = ConfiguredStore::new();
    let nexus = fixture.open();
    configures(
        &nexus,
        ConfigurationChange::Models(vec![
            ConfigureModel {
                model: Model::Astra,
                native: meta_signal_flow::Native("gpt-6.2-astra".into()),
            },
            ConfigureModel {
                model: Model::Opus,
                native: meta_signal_flow::Native("claude-opus-5-5".into()),
            },
            ConfigureModel {
                model: Model::Sol,
                native: meta_signal_flow::Native(SOL.into()),
            },
        ]),
    );
    let mut alpha = permaflow(
        "atomicTrialAlphaMindSol".fixture_faculty(),
        Model::Sol,
        vec![signal_flow::LeaveOut(flow_ethos::FeatureName(
            "AgentsMd".to_string(),
        ))],
    );
    alpha.purpose = meta_signal_flow::Purpose("Alpha before".into());
    alpha.prompt_modules =
        signal_flow::PromptModules(vec![signal_flow::ModuleIdentity("knowledge:flow:0".into())]);
    let mut beta = permaflow(
        "atomicTrialBetaPsycheOpus".fixture_faculty(),
        Model::Opus,
        vec![signal_flow::LeaveOut(flow_ethos::FeatureName(
            "ClaudeMd".to_string(),
        ))],
    );
    beta.purpose = meta_signal_flow::Purpose("Beta fixed".into());
    {
        use crate::store::faculty_fixture::RegistersFixtureNames;
        configures(&nexus, [alpha.clone(), beta.clone()].fixture_domains());
    }
    for declared in [&alpha, &beta] {
        configures(
            &nexus,
            ConfigurationChange::Permaflow(crate::store::faculty_fixture::permaflow(
                declared.clone(),
            )),
        );
    }
    (fixture, nexus, alpha, beta)
}

fn amend(address: &Faculty, change: meta_signal_flow::Change) -> ConfigurationChange {
    ConfigurationChange::Amend(meta_signal_flow::Amend_Data {
        faculty: address.clone(),
        change,
    })
}

/// The snapshot `before` with one permaflow replaced by `changed`.
fn with_permaflow(
    before: &ConfigurationSnapshot,
    changed: &ConfigureMetaflow,
) -> ConfigurationSnapshot {
    let mut expected = before.clone();
    let row = expected
        .configured_metaflows
        .0
        .iter_mut()
        .find(|row| row.faculty == changed.faculty)
        .expect("the permaflow is declared");
    *row = changed.clone();
    expected
}

/// One Amend's Change and what it does to the permaflow it names.
type AmendStep = (
    meta_signal_flow::Change,
    Box<dyn Fn(&mut ConfigureMetaflow)>,
);

/// Configure.Amend changes one value of one permaflow alone: each Change
/// changes exactly its one field of that permaflow, and the whole rest of
/// the store, the other permaflow, every other family and the running
/// rows, reads as it did. The change is the declaration a next flow reads.
#[test]
fn each_amend_changes_exactly_its_one_value_and_nothing_else() {
    use meta_signal_flow::{Change, Element};
    let (_fixture, mut nexus, alpha, beta) = amend_world();
    *nexus.composer.edit() = crate::composition::tests::fixture_composer();
    let mut expected = alpha.clone();
    let steps: Vec<AmendStep> = vec![
        (
            Change::Purpose(meta_signal_flow::Purpose("Alpha after".into())),
            Box::new(|row: &mut ConfigureMetaflow| {
                row.purpose = meta_signal_flow::Purpose("Alpha after".into())
            }),
        ),
        (
            Change::Workspace(Some(meta_signal_flow::Root("/srv/alpha".into()))),
            Box::new(|row: &mut ConfigureMetaflow| {
                row.root_option = Some(meta_signal_flow::Root("/srv/alpha".into()))
            }),
        ),
        (
            Change::Kind(signal_flow::FlowKind::Simplified),
            Box::new(|row: &mut ConfigureMetaflow| {
                row.flow_kind = signal_flow::FlowKind::Simplified
            }),
        ),
        (
            Change::Continuity(meta_signal_flow::Continuity::Maintained),
            Box::new(|row: &mut ConfigureMetaflow| {
                row.continuity = meta_signal_flow::Continuity::Maintained
            }),
        ),
        (
            Change::Add(Element::SystemModule(signal_flow::ModuleIdentity(
                "intent:flow:0".into(),
            ))),
            Box::new(|row: &mut ConfigureMetaflow| {
                row.system_modules
                    .0
                    .push(signal_flow::ModuleIdentity("intent:flow:0".into()))
            }),
        ),
        (
            Change::Add(Element::PromptModule(signal_flow::ModuleIdentity(
                "knowledge:main-flow:0".into(),
            ))),
            Box::new(|row: &mut ConfigureMetaflow| {
                row.prompt_modules
                    .0
                    .push(signal_flow::ModuleIdentity("knowledge:main-flow:0".into()))
            }),
        ),
        (
            Change::Add(Element::LeaveOut(signal_flow::LeaveOut(
                flow_ethos::FeatureName("SkillListing".to_string()),
            ))),
            Box::new(|row: &mut ConfigureMetaflow| {
                row.leave_outs
                    .0
                    .push(signal_flow::LeaveOut(flow_ethos::FeatureName(
                        "SkillListing".to_string(),
                    )))
            }),
        ),
        (
            Change::Remove(Element::PromptModule(signal_flow::ModuleIdentity(
                "knowledge:flow:0".into(),
            ))),
            Box::new(|row: &mut ConfigureMetaflow| {
                row.prompt_modules
                    .0
                    .retain(|held| held.0 != "knowledge:flow:0")
            }),
        ),
        (
            Change::Remove(Element::SystemModule(signal_flow::ModuleIdentity(
                "spirit:core:0".into(),
            ))),
            Box::new(|row: &mut ConfigureMetaflow| {
                row.system_modules
                    .0
                    .retain(|held| held.0 != "spirit:core:0")
            }),
        ),
        (
            Change::Remove(Element::LeaveOut(signal_flow::LeaveOut(
                flow_ethos::FeatureName("AgentsMd".to_string()),
            ))),
            Box::new(|row: &mut ConfigureMetaflow| {
                row.leave_outs.0.retain(|held| {
                    held != &signal_flow::LeaveOut(flow_ethos::FeatureName("AgentsMd".to_string()))
                })
            }),
        ),
        (
            Change::Workspace(None),
            Box::new(|row: &mut ConfigureMetaflow| row.root_option = None),
        ),
    ];
    for (change, apply) in steps {
        let before = snapshot(&nexus);
        let rows = other_rows(&nexus);
        let amended = amend(&alpha.faculty, change.clone());
        assert_eq!(
            configure(&nexus, amended.clone()),
            MetaResponse::Configured(amended),
            "{change:?}"
        );
        apply(&mut expected);
        let after = snapshot(&nexus);
        assert_eq!(after, with_permaflow(&before, &expected), "{change:?}");
        assert_eq!(other_rows(&nexus), rows, "{change:?}");
        // The other permaflow, byte for byte as it was declared.
        let beta_after = after
            .configured_metaflows
            .0
            .iter()
            .find(|row| row.faculty == beta.faculty)
            .expect("beta stays");
        assert_eq!(
            rkyv::to_bytes::<rkyv::rancor::Error>(beta_after)
                .unwrap()
                .as_slice(),
            rkyv::to_bytes::<rkyv::rancor::Error>(&beta)
                .unwrap()
                .as_slice()
        );
        // The declaration a next flow of Alpha starts from is the amended one.
        {
            use crate::store::metaflow_declaration::ReadsMetaflowDeclarations;
            assert_eq!(
                nexus.store.metaflow_declaration(&alpha.faculty).unwrap(),
                Some(expected.clone())
            );
        }
        assert_eq!(
            nexus.store.declared_leave_outs(&alpha.faculty).unwrap(),
            expected.leave_outs.0
        );
    }
}

/// An Amend that would change nothing writes nothing, leaving the store
/// byte-identical, and still answers Configured with the Amend echoed: a
/// value the permaflow already holds, an element added that it holds, an
/// element removed that it does not.
#[test]
fn an_amend_that_changes_nothing_answers_its_echo_and_writes_nothing() {
    use meta_signal_flow::{Change, Element};
    let (fixture, nexus, alpha, _beta) = amend_world();
    let before = snapshot(&nexus);
    let rows = other_rows(&nexus);
    for change in [
        Change::Purpose(alpha.purpose.clone()),
        Change::Workspace(None),
        Change::Kind(signal_flow::FlowKind::Regular),
        Change::Continuity(meta_signal_flow::Continuity::OneShot),
        // Held already: Curriculum is not asked (none is reachable here).
        Change::Add(Element::SystemModule(signal_flow::ModuleIdentity(
            "spirit:core:0".into(),
        ))),
        Change::Add(Element::PromptModule(signal_flow::ModuleIdentity(
            "knowledge:flow:0".into(),
        ))),
        Change::Add(Element::LeaveOut(signal_flow::LeaveOut(
            flow_ethos::FeatureName("AgentsMd".to_string()),
        ))),
        Change::Remove(Element::SystemModule(signal_flow::ModuleIdentity(
            "vision:absent:0".into(),
        ))),
        Change::Remove(Element::PromptModule(signal_flow::ModuleIdentity(
            "vision:absent:0".into(),
        ))),
        Change::Remove(Element::LeaveOut(signal_flow::LeaveOut(
            flow_ethos::FeatureName("Permissions".to_string()),
        ))),
    ] {
        let amended = amend(&alpha.faculty, change.clone());
        let stored = store_bytes(&fixture);
        assert_eq!(
            configure(&nexus, amended.clone()),
            MetaResponse::Configured(amended),
            "{change:?}"
        );
        assert!(
            store_bytes(&fixture) == stored,
            "{change:?}: the store is byte-identical"
        );
        assert_eq!(snapshot(&nexus), before, "{change:?}");
        assert_eq!(other_rows(&nexus), rows, "{change:?}");
    }
}

/// Each refusal of an Amend changes nothing: no permaflow of the faculty,
/// a module Curriculum does not hold or an identity without its version, a
/// Curriculum that cannot be asked, a leave-out of another harness.
#[test]
fn each_amend_refusal_changes_nothing() {
    use meta_signal_flow::{Change, Element};
    let (_fixture, mut nexus, alpha, _beta) = amend_world();
    let before = snapshot(&nexus);
    let rows = other_rows(&nexus);
    let absent = signal_flow::ModuleIdentity("vision:absent:0".into());
    let refusals = || {
        vec![
            (
                amend(
                    &"atomicTrialGammaMindLuna".fixture_faculty(),
                    Change::Purpose(meta_signal_flow::Purpose("Gamma".into())),
                ),
                ConfigureRefusal::UnknownPermaflow("atomicTrialGammaMindLuna".fixture_faculty()),
            ),
            (
                amend(
                    &alpha.faculty,
                    Change::Add(Element::LeaveOut(signal_flow::LeaveOut(
                        flow_ethos::FeatureName("GitInstructions".to_string()),
                    ))),
                ),
                ConfigureRefusal::UnknownFeature(flow_ethos::FeatureName(
                    "GitInstructions".to_string(),
                )),
            ),
            (
                amend(
                    &alpha.faculty,
                    Change::Add(Element::PromptModule(signal_flow::ModuleIdentity(
                        "knowledge:flow".into(),
                    ))),
                ),
                ConfigureRefusal::UnknownModule(signal_flow::ModuleIdentity(
                    "knowledge:flow".into(),
                )),
            ),
        ]
    };
    let refuse_each = |nexus: &RunningNexus| {
        for (change, rejection) in refusals() {
            assert_eq!(
                configure(nexus, change),
                MetaResponse::ConfigureRefused(rejection)
            );
        }
    };
    refuse_each(&nexus);
    // The Curriculum socket the fixture configures cannot be reached.
    assert_eq!(
        configure(
            &nexus,
            amend(
                &alpha.faculty,
                Change::Add(Element::SystemModule(absent.clone()))
            )
        ),
        MetaResponse::ConfigureRefused(ConfigureRefusal::CurriculumUnavailable)
    );
    // A Curriculum that answers, but does not hold the module.
    *nexus.composer.edit() = crate::composition::tests::fixture_composer();
    for change in [
        Change::Add(Element::SystemModule(absent.clone())),
        Change::Add(Element::PromptModule(absent.clone())),
    ] {
        assert_eq!(
            configure(&nexus, amend(&alpha.faculty, change)),
            MetaResponse::ConfigureRefused(ConfigureRefusal::UnknownModule(absent.clone()))
        );
    }
    refuse_each(&nexus);
    assert_eq!(snapshot(&nexus), before);
    assert_eq!(other_rows(&nexus), rows);
    // The store asked with no composer cannot resolve a module either.
    assert!(matches!(
        nexus.store.configure_change(amend(
            &alpha.faculty,
            Change::Add(Element::SystemModule(signal_flow::ModuleIdentity(
                "intent:flow:0".into()
            )))
        )),
        Err(crate::store::StoreError::CurriculumUnavailable)
    ));
    assert_eq!(snapshot(&nexus), before);
}

#[test]
fn warning_configuration_is_validated_persisted_and_removed_per_model() {
    use crate::context_warnings::tests::fixture_policy;
    use meta_signal_flow::{ContextWarningConfigurationRefusal, HarnessHookEvent, Removal};

    let fixture = ConfiguredStore::new();
    let nexus = fixture.open();
    let initial = snapshot(&nexus);
    assert!(initial.configured_context_warning_policies.0.is_empty());
    assert!(initial.configured_harness_hook_events.0.is_empty());
    let policy = fixture_policy();
    configures(
        &nexus,
        ConfigurationChange::ContextWarningPolicy(policy.clone()),
    );
    let mut other = policy.clone();
    other.model_name = signal_flow::ModelName("another-model".into());
    configures(
        &nexus,
        ConfigurationChange::ContextWarningPolicy(other.clone()),
    );
    let mut replacement = policy.clone();
    replacement.context_warning_limit.warning_tokens.0 += 1;
    configures(
        &nexus,
        ConfigurationChange::ContextWarningPolicy(replacement.clone()),
    );
    let before_refusal = snapshot(&nexus);
    let mut invalid = policy.clone();
    invalid.context_warning_limit.warning_tokens.0 = 0;
    assert_eq!(
        configure(&nexus, ConfigurationChange::ContextWarningPolicy(invalid)),
        MetaResponse::ConfigureRefused(ConfigureRefusal::ContextWarningConfigurationRefused(
            ContextWarningConfigurationRefusal::InvalidWarningTokens,
        )),
    );
    assert_eq!(snapshot(&nexus), before_refusal);
    assert_eq!(
        configure(
            &nexus,
            ConfigurationChange::HarnessHookEvents(vec![
                HarnessHookEvent::Stop,
                HarnessHookEvent::Stop
            ])
        ),
        MetaResponse::ConfigureRefused(ConfigureRefusal::ContextWarningConfigurationRefused(
            ContextWarningConfigurationRefusal::DuplicateHookEvent,
        )),
    );
    assert_eq!(snapshot(&nexus), before_refusal);
    let hooks = vec![HarnessHookEvent::PostToolUse, HarnessHookEvent::Stop];
    configures(
        &nexus,
        ConfigurationChange::HarnessHookEvents(hooks.clone()),
    );
    let expected = snapshot(&nexus);
    assert_eq!(
        expected.configured_context_warning_policies.0,
        vec![other.clone(), replacement]
    );
    assert_eq!(expected.configured_harness_hook_events.0, hooks);
    drop(nexus);
    let reopened = fixture.open();
    assert_eq!(snapshot(&reopened), expected);
    assert!(matches!(
        reopened.dispatch_meta(meta_signal_flow::Input::Remove(Removal::ContextWarning(
            policy.model_name
        ))),
        MetaResponse::Removed(_),
    ));
    assert_eq!(
        snapshot(&reopened).configured_context_warning_policies.0,
        vec![other]
    );
    configures(
        &reopened,
        ConfigurationChange::HarnessHookEvents(Vec::new()),
    );
    assert!(
        snapshot(&reopened)
            .configured_harness_hook_events
            .0
            .is_empty()
    );
}

/// Pure store/operation fixtures: no harness is launched and no submission
/// stands for receipt. Dispatch custody is explicit at each operation.
#[test]
fn warning_admission_binds_actual_delivery_and_survives_reopen_and_policy_removal() {
    use crate::context_warnings::tests::fixture_policy;
    use crate::generated::memory::WarningStageState;
    use crate::generated::operation::{
        ContextWarning_Data, Record_Data, Record_Data_Context_Data, Tokens,
    };
    use crate::store::SeedsRole;
    use crate::store::context_warnings::ReadsContextWarningProgress;
    use crate::store::metaflow::SleepsMetaflows;
    use crate::store::repair::RepairsMetaflows;
    use meta_signal_flow::WarningStage;

    let fixture = ConfiguredStore::new();
    let nexus = fixture.open();
    let flow_id = ConfiguredStore::flow_node().flow_id;
    let mut policy = fixture_policy();
    policy.context_usage_projection =
        meta_signal_flow::ContextUsageProjection::ClaudeCompletedInputWithCache;
    policy
        .context_warning_limit
        .context_boundary_evidence
        .harness_kind = HarnessKind::Claude;
    nexus.store.seed_role(signal_flow::CallerIdentity {
        flow_id: flow_id.clone(),
        faculty: "callerField".fixture_faculty(),
        model_name: policy.model_name.clone(),
    });
    assert_eq!(
        nexus
            .store
            .rebind_current_flow(&ConfiguredStore::message(), &flow_id.0)
            .unwrap(),
        Ok(())
    );
    configures(
        &nexus,
        ConfigurationChange::ContextWarningPolicy(policy.clone()),
    );
    let notice = {
        let _dispatch = nexus.dispatch_gate.lock().unwrap();
        assert_eq!(
            nexus.perform(Operation::Record(Record_Data::Context(
                Record_Data_Context_Data {
                    flow_id: flow_id.clone(),
                    tokens: Tokens(180_000),
                }
            ))),
            Outcome::Recorded
        );
        let Outcome::ContextWarningAdmitted(id) =
            nexus.perform(Operation::ContextWarning(ContextWarning_Data {
                flow_id: flow_id.clone(),
                tokens: Tokens(180_000),
            }))
        else {
            panic!("crossing admits one notice")
        };
        id
    };
    let progress = nexus.store.warning_progress(&flow_id.0).unwrap().unwrap();
    for row in &progress.warning_stage_progress_vector {
        assert_eq!(
            row.warning_stage_state,
            if row.warning_stage == WarningStage::Emergency {
                WarningStageState::Admitted(notice)
            } else {
                WarningStageState::Passed
            }
        );
    }
    let queue = nexus
        .store
        .metaflow(&ConfiguredStore::message())
        .unwrap()
        .unwrap()
        .queue
        .0;
    assert_eq!(queue.len(), 1);
    assert_eq!(queue[0].delivery_id, notice);
    assert_eq!(
        queue[0].message,
        flow_ethos::Message::HardAbrupt(flow_ethos::Request::Notice(
            policy
                .warning_boundary_vector
                .iter()
                .find(|row| row.warning_stage == WarningStage::Emergency)
                .unwrap()
                .warning_text
                .0
                .clone()
        ))
    );
    let before = store_bytes(&fixture);
    {
        let _dispatch = nexus.dispatch_gate.lock().unwrap();
        assert_eq!(
            nexus.perform(Operation::ContextWarning(ContextWarning_Data {
                flow_id: flow_id.clone(),
                tokens: Tokens(180_000),
            })),
            Outcome::ContextWarningUnchanged
        );
    }
    assert_eq!(store_bytes(&fixture), before);
    assert!(matches!(
        nexus.dispatch_meta(meta_signal_flow::Input::Remove(
            meta_signal_flow::Removal::ContextWarning(policy.model_name.clone())
        )),
        MetaResponse::Removed(_)
    ));
    assert_eq!(
        nexus.store.warning_progress(&flow_id.0).unwrap(),
        Some(progress.clone())
    );
    drop(nexus);
    let reopened = fixture.open();
    configures(&reopened, ConfigurationChange::ContextWarningPolicy(policy));
    let _dispatch = reopened.dispatch_gate.lock().unwrap();
    assert_eq!(
        reopened.perform(Operation::ContextWarning(ContextWarning_Data {
            flow_id: flow_id.clone(),
            tokens: Tokens(180_000),
        })),
        Outcome::ContextWarningUnchanged
    );
    assert_eq!(
        reopened.store.warning_progress(&flow_id.0).unwrap(),
        Some(progress)
    );
    assert_eq!(
        reopened
            .store
            .metaflow(&ConfiguredStore::message())
            .unwrap()
            .unwrap()
            .queue
            .0
            .len(),
        1
    );
}

#[test]
fn dispatch_orders_rebind_and_transport_free_warning_admission_both_ways() {
    use crate::context_warnings::{ObservesContextWithDispatch, tests::fixture_policy};
    use crate::store::SeedsRole;
    use crate::store::context::RecordsContextSize;
    use crate::store::context_warnings::ReadsContextWarningProgress;
    use crate::store::metaflow::SleepsMetaflows;
    use crate::store::repair::RepairsMetaflows;

    let fixture = ConfiguredStore::new();
    let nexus = fixture.open();
    let node = ConfiguredStore::flow_node();
    let mut policy = fixture_policy();
    policy.context_usage_projection =
        meta_signal_flow::ContextUsageProjection::ClaudeCompletedInputWithCache;
    policy
        .context_warning_limit
        .context_boundary_evidence
        .harness_kind = HarnessKind::Claude;
    nexus.store.seed_role(signal_flow::CallerIdentity {
        flow_id: node.flow_id.clone(),
        faculty: "callerField".fixture_faculty(),
        model_name: policy.model_name.clone(),
    });
    configures(&nexus, ConfigurationChange::ContextWarningPolicy(policy));
    let mut successor = node.clone();
    successor.flow_id = flow_ethos::FlowId("fresh-warning-flow".into());
    successor.session_id = signal_flow::SessionId("fresh-warning-session".into());
    if let HerdrRouteSelection::Available(route) = &mut successor.herdr_route_selection {
        route.herdr_pane_id = signal_flow::HerdrPaneId("w1:p4".into());
        route.herdr_agent_name = signal_flow::HerdrAgentName("warning-successor".into());
        route.herdr_terminal_id = signal_flow::HerdrTerminalId("warning-successor-terminal".into());
    }
    successor.origin = Origin::Flow(FlowOrigin {
        flow_id: successor.flow_id.clone(),
        session_id: successor.session_id.clone(),
    });
    assert!(matches!(
        nexus.store.register_flow(successor.clone()).unwrap(),
        crate::store::FlowRegistration::Registered(_)
    ));
    assert_eq!(
        nexus
            .store
            .rebind_current_flow(&ConfiguredStore::message(), &node.flow_id.0)
            .unwrap(),
        Ok(())
    );

    // Rebind owns dispatch first. The observation has already captured the
    // old native node, then waits for that turn; it records and admits nothing.
    std::thread::scope(|scope| {
        let dispatch = nexus.dispatch_gate.lock().unwrap();
        let (entered, ready) = std::sync::mpsc::channel();
        let nexus = &nexus;
        let node = &node;
        let observer = scope.spawn(move || {
            entered.send(()).unwrap();
            let _dispatch = nexus.dispatch_gate.lock().unwrap();
            nexus.observe_context_with_dispatch(node, 180_000);
        });
        ready.recv().unwrap();
        assert_eq!(
            nexus
                .store
                .rebind_current_flow(&ConfiguredStore::message(), &successor.flow_id.0)
                .unwrap(),
            Ok(())
        );
        drop(dispatch);
        observer.join().unwrap();
    });
    assert_eq!(nexus.store.context_size(&node.flow_id.0).unwrap(), None);
    assert_eq!(nexus.store.warning_progress(&node.flow_id.0).unwrap(), None);
    assert!(
        nexus
            .store
            .metaflow(&ConfiguredStore::message())
            .unwrap()
            .unwrap()
            .queue
            .0
            .is_empty()
    );

    // Admission owns dispatch first. Rebind waits, and the single committed
    // Notice is identified by the old FlowId's terminal stage record.
    assert_eq!(
        nexus
            .store
            .rebind_current_flow(&ConfiguredStore::message(), &node.flow_id.0)
            .unwrap(),
        Ok(())
    );
    std::thread::scope(|scope| {
        let dispatch = nexus.dispatch_gate.lock().unwrap();
        let (entered, ready) = std::sync::mpsc::channel();
        let nexus = &nexus;
        let successor = &successor;
        let rebind = scope.spawn(move || {
            entered.send(()).unwrap();
            let _dispatch = nexus.dispatch_gate.lock().unwrap();
            assert_eq!(
                nexus
                    .store
                    .rebind_current_flow(&ConfiguredStore::message(), &successor.flow_id.0)
                    .unwrap(),
                Ok(())
            );
        });
        ready.recv().unwrap();
        nexus.observe_context_with_dispatch(&node, 180_000);
        drop(dispatch);
        rebind.join().unwrap();
    });
    let progress = nexus
        .store
        .warning_progress(&node.flow_id.0)
        .unwrap()
        .unwrap();
    let queue = nexus
        .store
        .metaflow(&ConfiguredStore::message())
        .unwrap()
        .unwrap()
        .queue
        .0;
    assert_eq!(queue.len(), 1);
    assert!(
        progress
            .warning_stage_progress_vector
            .iter()
            .any(|row| row.warning_stage_state
                == crate::generated::memory::WarningStageState::Admitted(queue[0].delivery_id))
    );
    assert_eq!(
        nexus.store.warning_progress(&successor.flow_id.0).unwrap(),
        None
    );
}

#[test]
fn warning_refresh_requires_qualified_middle_handover_or_emergency_and_respects_protection() {
    use crate::context_warnings::tests::fixture_policy;
    use crate::store::SeedsRole;
    use crate::store::context::{JudgesThreshold, RecordsContextSize, ThresholdStanding};
    use crate::store::handover::HoldsHandovers;
    use crate::store::repair::RepairsMetaflows;

    let fixture = ConfiguredStore::new();
    let nexus = fixture.open();
    let id = ConfiguredStore::flow_node().flow_id;
    let address = ConfiguredStore::message();
    let policy = fixture_policy();
    nexus.store.seed_role(signal_flow::CallerIdentity {
        flow_id: id.clone(),
        faculty: "callerField".fixture_faculty(),
        model_name: policy.model_name.clone(),
    });
    assert_eq!(
        nexus.store.rebind_current_flow(&address, &id.0).unwrap(),
        Ok(())
    );
    configures(&nexus, ConfigurationChange::ContextWarningPolicy(policy));
    for tokens in [100_000, 150_000, 179_999] {
        nexus.store.record_context_size(&id.0, tokens).unwrap();
        assert!(matches!(
            nexus.store.threshold_standing(&id.0).unwrap(),
            ThresholdStanding::Below { .. }
        ));
    }
    nexus.store.ensure_live_handover(&address, &id.0).unwrap();
    let write = |tokens| {
        nexus
            .store
            .keep_handover(
                &address,
                &address,
                signal_flow::Section {
                    title: signal_flow::Title("warning fixture".into()),
                    description: signal_flow::Description("measured handover".into()),
                    body: signal_flow::Body("fixture; no native successor proof".into()),
                },
                signal_flow::Touch::Known(signal_flow::Known_Data {
                    flow_id: id.clone(),
                    tokens: signal_flow::Tokens(tokens),
                    timestamp: signal_flow::Timestamp(10),
                }),
            )
            .unwrap();
    };
    write(149_999);
    assert!(matches!(
        nexus.store.threshold_standing(&id.0).unwrap(),
        ThresholdStanding::Below { .. }
    ));
    write(150_000);
    assert!(matches!(
        nexus.store.threshold_standing(&id.0).unwrap(),
        ThresholdStanding::Past { .. }
    ));
    configures(
        &nexus,
        ConfigurationChange::ProtectedFaculties(vec![address.clone()]),
    );
    assert!(matches!(
        nexus.store.threshold_standing(&id.0).unwrap(),
        ThresholdStanding::Protected { .. }
    ));
    configures(&nexus, ConfigurationChange::ProtectedFaculties(vec![]));
    write(100_000);
    nexus.store.record_context_size(&id.0, 180_000).unwrap();
    assert!(matches!(
        nexus.store.threshold_standing(&id.0).unwrap(),
        ThresholdStanding::Past { .. }
    ));
}

#[test]
fn recovery_text_is_seeded_configured_preserved_by_other_setters_and_reopened() {
    use crate::store::handover_configuration::{
        ReadsHandoverConfiguration, SeedsSuccessorRecoveryText,
    };
    use meta_signal_flow::SuccessorRecoveryText;
    let fixture = ConfiguredStore::new();
    let nexus = fixture.open();
    assert_eq!(
        snapshot(&nexus).successor_recovery_text,
        SuccessorRecoveryText::initial()
    );
    let changed = SuccessorRecoveryText("Changed recovery guidance.".into());
    configures(
        &nexus,
        ConfigurationChange::SuccessorRecoveryText(changed.clone()),
    );
    {
        use crate::store::AnnouncesLaunchChanges;
        let before = nexus.configuration_changes.current();
        configures(
            &nexus,
            ConfigurationChange::SuccessorRecoveryText(changed.clone()),
        );
        assert_eq!(
            nexus.configuration_changes.current(),
            before,
            "equal configuration is unchanged"
        );
    }
    let refresh_model = flow_ethos::ModelName("recoveryModel".into());
    configures(
        &nexus,
        ConfigurationChange::Refresh(ConfigureThreshold {
            model_name: refresh_model.clone(),
            refresh_threshold: meta_signal_flow::RefreshThreshold(123456),
        }),
    );
    assert!(matches!(
        nexus.dispatch_meta(meta_signal_flow::Input::Remove(
            meta_signal_flow::Removal::Refresh(refresh_model)
        )),
        MetaResponse::Removed(_)
    ));
    assert_eq!(snapshot(&nexus).successor_recovery_text, changed);

    for other in [
        ConfigurationChange::HandoverPolicies(vec![]),
        ConfigurationChange::HandoverArchive(meta_signal_flow::generated::signal::Path(
            "/archive/new".into(),
        )),
        ConfigurationChange::HandoverCount(3),
        ConfigurationChange::PublicationDeadline(meta_signal_flow::Duration(12345)),
    ] {
        configures(&nexus, other);
        assert_eq!(snapshot(&nexus).successor_recovery_text, changed);
        assert_eq!(nexus.store.successor_recovery_text().unwrap(), changed);
    }
    // A negative count is refused before anything is written, with the
    // typed refusal the contract declares for it.
    assert_eq!(
        configure(&nexus, ConfigurationChange::HandoverCount(-1)),
        MetaResponse::ConfigureRefused(
            meta_signal_flow::ConfigureRefusal::HandoverConfigurationRefused(
                meta_signal_flow::HandoverConfigurationRefusal::NegativeHandoverCount
            )
        )
    );
    assert_eq!(
        configure(
            &nexus,
            ConfigurationChange::PublicationDeadline(meta_signal_flow::Duration(0))
        ),
        MetaResponse::ConfigureRefused(
            meta_signal_flow::ConfigureRefusal::HandoverConfigurationRefused(
                meta_signal_flow::HandoverConfigurationRefusal::InvalidPublicationDeadline
            )
        )
    );
    assert_eq!(snapshot(&nexus).successor_recovery_text, changed);
    drop(nexus);
    let nexus = fixture.open();
    assert_eq!(snapshot(&nexus).successor_recovery_text, changed);
    configures(
        &nexus,
        ConfigurationChange::SuccessorRecoveryText(SuccessorRecoveryText(String::new())),
    );
    drop(nexus);
    assert_eq!(snapshot(&fixture.open()).successor_recovery_text.0, "");
}

#[test]
fn recovery_configuration_subscription_announces_the_new_value() {
    use crate::observe_configuration::ObservesConfiguration;
    use crate::store::AnnouncesLaunchChanges;
    use std::sync::atomic::{AtomicBool, Ordering};
    let fixture = ConfiguredStore::new();
    let nexus = fixture.open();
    let disconnected = AtomicBool::new(false);
    let (sent, received) = std::sync::mpsc::channel();
    let changed = meta_signal_flow::SuccessorRecoveryText("Subscribed recovery guidance.".into());
    std::thread::scope(|scope| {
        let observer = scope.spawn(|| {
            nexus.observe_configuration(&disconnected, &mut |response| {
                sent.send(response.clone())
                    .map_err(|error| error.to_string())
            })
        });
        let MetaResponse::Configuration(initial) = received
            .recv_timeout(std::time::Duration::from_secs(10))
            .unwrap()
        else {
            panic!("initial snapshot")
        };
        assert_ne!(initial.successor_recovery_text, changed);
        configures(
            &nexus,
            ConfigurationChange::SuccessorRecoveryText(changed.clone()),
        );
        let MetaResponse::Configuration(current) = received
            .recv_timeout(std::time::Duration::from_secs(10))
            .unwrap()
        else {
            panic!("changed snapshot")
        };
        assert_eq!(current.successor_recovery_text, changed);
        disconnected.store(true, Ordering::Release);
        nexus.configuration_changes.announce();
        assert!(observer.join().unwrap().is_err());
    });
}

#[test]
fn one_live_store_value_reaches_both_composers_without_reconstructing_the_source() {
    use crate::composition::{ComposesInRoot, HandoverRoot, LaunchComposer, OpensLaunchComposer};
    use crate::store::successor::{OwesSuccessors, SuccessionCause, SuccessorIntent};
    let fixture = ConfiguredStore::new();
    let nexus = fixture.open();
    let profile = crate::composition::tests::fixture_profile();
    nexus
        .store
        .owe_successor(SuccessorIntent {
            faculty: profile.faculty.clone(),
            predecessor: crate::generated::memory::Predecessor(
                profile.flow_id_option.as_ref().unwrap().0.clone(),
            ),
            succession_cause: SuccessionCause::EmergencyRefreshWithoutHandover(
                crate::generated::memory::EmergencyRefreshWithoutHandover_Data {
                    flow_id: profile.flow_id_option.clone().unwrap(),
                    transcript_path_option: None,
                },
            ),
            launch_request_id: profile.launch_request_id.clone(),
        })
        .unwrap();
    let source = std::sync::Arc::new(crate::MemoryHandoverSource(nexus.store.clone()));
    let modules = [
        ("spirit:core:0", "Spirit body."),
        ("intent:flow:0", "Intent body."),
        ("knowledge:main-flow:0", "Main flow body."),
        ("knowledge:flow:0", "Knowledge body."),
    ];
    let composer = LaunchComposer::with_context(
        crate::context::ContextComposer(std::sync::Arc::new(
            crate::context::FixtureComposer::from(&modules[..]),
        )),
        source.clone(),
    )
    .with_handover_source(source);
    let root = tempfile::tempdir().unwrap();
    for text in ["Live initial guidance.", "Live changed guidance."] {
        configures(
            &nexus,
            ConfigurationChange::SuccessorRecoveryText(meta_signal_flow::SuccessorRecoveryText(
                text.into(),
            )),
        );
        for kind in [
            signal_flow::FlowKind::Regular,
            signal_flow::FlowKind::Simplified,
        ] {
            for brief in ["", "Continue."] {
                let mut next = profile.clone();
                next.flow_kind = kind.clone();
                next.instruction_prompt.0 = brief.into();
                let composed =
                    composer
                        .compose_in_root(
                            crate::composition::HarnessedProfile {
                                remembered_flows: crate::generated::starter::RememberedFlows(
                                    Vec::new(),
                                ),
                                harness_kind: HarnessKind::Claude,
                                launch_profile: next,
                            },
                            Vec::<signal_flow::LeaveOut>::new(),
                            HandoverRoot::At(root.path()),
                        )
                        .unwrap();
                assert!(
                    composed
                        .first_prompt_payload
                        .first_prompt_body
                        .0
                        .contains(text)
                );
                assert!(
                    composed
                        .first_prompt_payload
                        .first_prompt_body
                        .0
                        .contains("1b8ac0")
                );
            }
        }
    }
}

/// Models is the one list of native ids: any id is taken as written, and
/// Flow checks none against a model.
#[test]
fn a_models_declaration_takes_any_native_id_as_written() {
    let fixture = ConfiguredStore::new();
    let nexus = fixture.open();
    let rows = other_rows(&nexus);
    let other = ConfigureModel {
        model: Model::Sol,
        native: meta_signal_flow::Native("gpt-6.2-astra".into()),
    };
    let invented = ConfigureModel {
        model: Model::Opus,
        native: meta_signal_flow::Native("vendor:invented:model-id".into()),
    };
    // Sorted by Model name, as the snapshot reads them.
    let declared = vec![invented.clone(), other.clone()];

    configures(&nexus, ConfigurationChange::Models(declared.clone()));
    assert_eq!(snapshot(&nexus).configured_models.0, declared);
    assert_ne!(other_rows(&nexus).models, rows.models);
    drop(nexus);

    let reopened = fixture.open();
    assert_eq!(snapshot(&reopened).configured_models.0, declared);
}

/// A new Memory holds no ModelEffort row; a ModelEffort of any spelling is
/// Configured and read back as written, across a reopen.
#[test]
fn a_model_effort_of_any_spelling_is_configured_and_read_back_as_written() {
    use meta_signal_flow::{Effort, ModelEffort};

    let fixture = ConfiguredStore::new();
    let nexus = fixture.open();
    assert!(snapshot(&nexus).configured_model_efforts.0.is_empty());

    for (model, spelling) in [
        (Model::Fable, "low"),
        (Model::Opus, "xhigh"),
        (Model::Sonnet, "max"),
        (Model::Sol, "ultra"),
        (Model::Luna, "deliberate"),
        (Model::Terra, "Mixed-Case_7"),
    ] {
        let change = ConfigurationChange::ModelEffort(ModelEffort {
            model: model.clone(),
            effort: Effort::Native(spelling.into()),
        });
        configures(&nexus, change);
        let held = snapshot(&nexus).configured_model_efforts.0;
        let row = held.iter().find(|row| row.model == model).unwrap();
        assert_eq!(row.effort, Effort::Native(spelling.into()));
    }
    // A spelling is replaced by the next declaration of its Model, and Default
    // is a declaration too.
    configures(
        &nexus,
        ConfigurationChange::ModelEffort(ModelEffort {
            model: Model::Opus,
            effort: Effort::Default,
        }),
    );
    let held = snapshot(&nexus).configured_model_efforts.0;
    assert_eq!(held.len(), 6);
    assert_eq!(
        held.iter()
            .find(|row| row.model == Model::Opus)
            .unwrap()
            .effort,
        Effort::Default
    );
    let expected = snapshot(&nexus);
    drop(nexus);

    let reopened = fixture.open();
    assert_eq!(snapshot(&reopened), expected);
}

#[test]
fn effort_precedence_readback_and_reopen_preserve_each_configuration_layer() {
    use crate::store::effort_configuration::ReadsEffort;
    use meta_signal_flow::{Change, Effort, ModelEffort};

    let (fixture, nexus, alpha, beta) = amend_world();
    let before = snapshot(&nexus);
    // A new Memory holds no model effort: a launch carries none.
    assert!(before.configured_model_efforts.0.is_empty());
    assert_eq!(nexus.store.configured_effort(&alpha.faculty).unwrap(), "");
    assert_eq!(nexus.store.configured_effort(&beta.faculty).unwrap(), "");

    let native = |spelling: &str| Effort::Native(spelling.into());
    let choices = |default_text: &'static str| {
        vec![
            (Effort::Default, default_text),
            (native("high"), "high"),
            (native("medium"), "medium"),
            (native("low"), "low"),
            (native("xhigh"), "xhigh"),
            (native("max"), "max"),
            (native("ultra"), "ultra"),
            (native("deliberate"), "deliberate"),
        ]
    };

    // Beta runs another model: its row is never alpha's.
    configures(
        &nexus,
        ConfigurationChange::ModelEffort(ModelEffort {
            model: beta.model.clone(),
            effort: native("medium"),
        }),
    );
    for (model_effort, model_text) in choices("") {
        let mut expected = snapshot(&nexus);
        expected
            .configured_model_efforts
            .0
            .retain(|entry| entry.model != alpha.model);
        expected.configured_model_efforts.0.push(ModelEffort {
            model: alpha.model.clone(),
            effort: model_effort.clone(),
        });
        expected
            .configured_model_efforts
            .0
            .sort_by_key(|entry| format!("{:?}", entry.model));
        configures(
            &nexus,
            ConfigurationChange::ModelEffort(ModelEffort {
                model: alpha.model.clone(),
                effort: model_effort,
            }),
        );
        let mut held = snapshot(&nexus);
        held.configured_model_efforts
            .0
            .sort_by_key(|entry| format!("{:?}", entry.model));
        assert_eq!(held, expected);
        for (effort, text) in choices(model_text) {
            let mut changed = alpha.clone();
            changed.effort = effort.clone();
            let expected = with_permaflow(&snapshot(&nexus), &changed);
            configures(&nexus, amend(&alpha.faculty, Change::Effort(effort)));
            assert_eq!(snapshot(&nexus), expected);
            assert_eq!(nexus.store.configured_effort(&alpha.faculty).unwrap(), text);
            assert_eq!(
                nexus.store.configured_effort(&beta.faculty).unwrap(),
                "medium"
            );
        }
    }
    let expected = snapshot(&nexus);
    drop(nexus);
    let reopened = fixture.open();
    assert_eq!(snapshot(&reopened), expected);
    assert_eq!(
        reopened.store.configured_effort(&alpha.faculty).unwrap(),
        "deliberate"
    );
}

/// A permaflow's declared effort is its own whatever model it runs: it
/// starts the same on a model of either harness and is kept when its Model
/// is amended. A model with no ModelEffort row launches with no effort.
#[test]
fn a_declared_native_effort_is_used_on_any_model_and_kept_across_a_model_amend() {
    use crate::store::NamesConfiguredModel;
    use crate::store::effort_configuration::ReadsEffort;
    use meta_signal_flow::{Change, Effort, ModelEffort};

    let (_fixture, nexus, alpha, beta) = amend_world();
    let xhigh = Effort::Native("xhigh".into());
    // Alpha runs Sol (Codex), beta runs Opus (Claude); each declares xhigh.
    for declared in [&alpha, &beta] {
        configures(
            &nexus,
            amend(&declared.faculty, Change::Effort(xhigh.clone())),
        );
    }
    configures(
        &nexus,
        ConfigurationChange::ModelEffort(ModelEffort {
            model: Model::Fable,
            effort: Effort::Native("low".into()),
        }),
    );
    for faculty in [&alpha.faculty, &beta.faculty] {
        assert_eq!(nexus.store.configured_effort(faculty).unwrap(), "xhigh");
        // Whichever model the faculty is asked on, and whether or not the
        // model has a row of its own.
        for model in [Model::Fable, Model::Opus, Model::Sol, Model::Luna] {
            assert_eq!(
                nexus.store.effort_of_model(faculty, &model).unwrap(),
                "xhigh",
                "{faculty:?} on {model:?}"
            );
        }
    }

    // Amending the Model (NextModel) keeps the declared effort: the next
    // launch is on the other model and takes the same spelling, Codex or Claude.
    configures(
        &nexus,
        ConfigurationChange::Models(vec![
            ConfigureModel {
                model: Model::Astra,
                native: meta_signal_flow::Native("gpt-6.2-astra".into()),
            },
            ConfigureModel {
                model: Model::Opus,
                native: meta_signal_flow::Native("claude-opus-5-5".into()),
            },
            ConfigureModel {
                model: Model::Sonnet,
                native: meta_signal_flow::Native("claude-sonnet-5-5".into()),
            },
            ConfigureModel {
                model: Model::Sol,
                native: meta_signal_flow::Native(SOL.into()),
            },
        ]),
    );
    for (faculty, model, native) in [
        (&alpha.faculty, Model::Astra, "gpt-6.2-astra"),
        (&beta.faculty, Model::Sonnet, "claude-sonnet-5-5"),
        (&alpha.faculty, Model::Opus, "claude-opus-5-5"),
        (&beta.faculty, Model::Sol, SOL),
    ] {
        configures(
            &nexus,
            ConfigurationChange::NextModel(meta_signal_flow::NextModel_Data {
                faculty: faculty.clone(),
                model,
            }),
        );
        assert_eq!(
            nexus.store.configured_model(faculty).unwrap().as_deref(),
            Some(native)
        );
        assert_eq!(nexus.store.configured_effort(faculty).unwrap(), "xhigh");
    }
    let held = snapshot(&nexus).configured_metaflows.0;
    for declared in [&alpha, &beta] {
        let row = held
            .iter()
            .find(|row| row.faculty == declared.faculty)
            .unwrap();
        assert_eq!(row.effort, xhigh);
    }

    // A permaflow declared Default takes its model's row (Fable's "low"), and
    // a model with no row takes the harness's own level: no effort at all.
    configures(
        &nexus,
        amend(&alpha.faculty, Change::Effort(Effort::Default)),
    );
    assert_eq!(nexus.store.configured_effort(&alpha.faculty).unwrap(), "");
    for (model, row) in [(Model::Fable, "low"), (Model::Sol, ""), (Model::Astra, "")] {
        assert_eq!(
            nexus.store.effort_of_model(&alpha.faculty, &model).unwrap(),
            row,
            "{model:?}"
        );
    }
    configures(
        &nexus,
        ConfigurationChange::ModelEffort(ModelEffort {
            model: Model::Opus,
            effort: Effort::Native("ultra".into()),
        }),
    );
    // Alpha's next model is Opus now: its row is read, no other model's.
    assert_eq!(
        nexus.store.configured_effort(&alpha.faculty).unwrap(),
        "ultra"
    );
    assert_eq!(
        nexus
            .store
            .effort_of_model(&alpha.faculty, &Model::Sol)
            .unwrap(),
        ""
    );
}

/// The faculty directory (item 2 of the night of 5 December 2026): a
/// FacultyId for every declared faculty, the name its declaration gives and
/// a next model held beside it, the name being the storage key.
mod faculty_directory {
    use super::{ConfiguredStore, amend_world, configure, configures, fixture_domain};
    use crate::store::NamesConfiguredModel;
    use crate::store::effort_configuration::ReadsEffort;
    use crate::store::faculties::{AdmitsIncarnationModel, ReadsFaculties};
    use crate::store::faculty_fixture::NamesFixtureFaculty as _;
    use crate::{Dispatches, RunningNexus};
    use flow_ethos::{CamelId, Domain, Faculty, FacultyDirectoryEntry, OpenEnumRefusal, Role};
    use meta_signal_flow::{
        ConfigurationChange, ConfigureModel, ConfigureRefusal, Output as MetaResponse,
    };
    use signal_flow::Model;

    fn faculties(nexus: &RunningNexus) -> Vec<FacultyDirectoryEntry> {
        let MetaResponse::FacultyDirectory(directory) =
            nexus.dispatch_meta(meta_signal_flow::Input::Faculties)
        else {
            panic!("Faculties answers the directory")
        };
        directory.directory.0
    }

    /// The faculty that answers to `name`, its current name or one it has
    /// had.
    fn faculty_at(nexus: &RunningNexus, name: &Faculty) -> FacultyDirectoryEntry {
        faculties(nexus)
            .into_iter()
            .find(|faculty| &faculty.faculty == name || faculty.former.0.contains(name))
            .expect("a faculty answers to the name")
    }

    fn word(text: &str) -> CamelId {
        text.parse().expect("a camel ID")
    }

    fn name(text: &str) -> Faculty {
        use datom_codec::{Actualizing, Budget, Potential};
        Potential::<Faculty>::from(text)
            .actualize(&mut Budget {
                remaining: 4096,
                reader: protos::ReaderBudget::try_from(4096).expect("a constant reader budget"),
                depth: 0,
                maximum_depth: 1024,
            })
            .expect("a role and a domain")
    }

    fn rename(from: Faculty, to: Faculty) -> ConfigurationChange {
        ConfigurationChange::Rename(meta_signal_flow::Rename_Data {
            first_faculty: from,
            second_faculty: to,
        })
    }

    fn refused(nexus: &RunningNexus, change: ConfigurationChange, refusal: ConfigureRefusal) {
        assert_eq!(
            configure(nexus, change),
            MetaResponse::ConfigureRefused(refusal)
        );
    }

    #[test]
    fn vzip2_named_definition_changes_one_faculty_and_keeps_its_id() {
        use meta_signal_flow::{Amend_Data, Change, Input, Purpose, Removal};
        let (fixture, nexus, alpha, beta) = amend_world();
        let original = faculty_at(&nexus, &alpha.faculty);
        let original_beta = faculty_at(&nexus, &beta.faculty);
        let alpha_name = alpha.faculty.clone();
        let definitions = |nexus: &RunningNexus| {
            let MetaResponse::PermaflowDefinitions(definitions) =
                nexus.dispatch_meta(Input::PermaflowDefinitions)
            else {
                panic!("expected faculty definitions");
            };
            definitions
        };
        let before = definitions(&nexus);
        assert_eq!(before.len(), 2);

        let mut edited = before
            .iter()
            .find(|definition| definition.faculty == alpha_name)
            .unwrap()
            .clone();
        edited.model = Model::Astra;
        edited.purpose = Purpose("Named definition".into());
        let before_invalid = super::store_bytes(&fixture);
        refused(
            &nexus,
            ConfigurationChange::Permaflow(edited.clone()),
            ConfigureRefusal::UnknownFeature(flow_ethos::FeatureName("AgentsMd".into())),
        );
        assert_eq!(super::store_bytes(&fixture), before_invalid);
        edited.leave_outs.0.clear();
        let change = ConfigurationChange::Permaflow(edited.clone());
        configures(&nexus, change.clone());
        super::configures_nothing(&fixture, &nexus, change);
        assert!(definitions(&nexus).contains(&edited));
        assert_eq!(faculty_at(&nexus, &beta.faculty), original_beta);

        let held = faculty_at(&nexus, &alpha.faculty);
        assert_eq!(held.faculty_id, original.faculty_id);
        assert_eq!(held.faculty, original.faculty);
        assert_eq!(held.model, Model::Astra);

        let absent = name("{ Audit System }");
        let no_write = super::store_bytes(&fixture);
        refused(
            &nexus,
            ConfigurationChange::Amend(Amend_Data {
                faculty: absent.clone(),
                change: Change::Model(Model::Opus),
            }),
            ConfigureRefusal::UnknownPermaflow(absent),
        );
        assert_eq!(super::store_bytes(&fixture), no_write);

        let new_name = name("{ Code System }");
        configures(
            &nexus,
            ConfigurationChange::Amend(Amend_Data {
                faculty: alpha_name.clone(),
                change: Change::Name(new_name.clone()),
            }),
        );
        // An Amend takes the faculty as written: the name the rename left
        // names no permaflow, and the current name amends it.
        let no_write = super::store_bytes(&fixture);
        refused(
            &nexus,
            ConfigurationChange::Amend(Amend_Data {
                faculty: alpha_name.clone(),
                change: Change::Purpose(Purpose("Amended by its current name".into())),
            }),
            ConfigureRefusal::UnknownPermaflow(alpha_name.clone()),
        );
        assert_eq!(super::store_bytes(&fixture), no_write);
        configures(
            &nexus,
            ConfigurationChange::Amend(Amend_Data {
                faculty: new_name.clone(),
                change: Change::Purpose(Purpose("Amended by its current name".into())),
            }),
        );
        let expected = definitions(&nexus);
        let renamed = expected
            .iter()
            .find(|definition| definition.faculty == new_name)
            .expect("readback uses the current name");
        assert_eq!(renamed.model, Model::Astra);
        assert_eq!(renamed.purpose.0, "Amended by its current name");
        drop(nexus);
        let reopened = fixture.open();
        assert_eq!(definitions(&reopened), expected);
        assert_eq!(
            faculty_at(&reopened, &alpha.faculty).faculty_id,
            original.faculty_id
        );

        // The name moved with the rename: the declaration is removed by its
        // current name, and the faculty stays in the directory under it.
        let removal = Removal::Permaflow(new_name.clone());
        assert_eq!(
            reopened.dispatch_meta(Input::Remove(removal.clone())),
            MetaResponse::Removed(removal)
        );
        assert!(
            definitions(&reopened)
                .iter()
                .all(|definition| definition.faculty != new_name)
        );
        assert_eq!(
            faculty_at(&reopened, &alpha.faculty).faculty_id,
            original.faculty_id
        );
        configures(&reopened, ConfigurationChange::Permaflow(renamed.clone()));
        assert_eq!(definitions(&reopened), expected);
    }

    /// Every declaration has one faculty, under the name its declaration
    /// gives and with the model it declares, and a reopen keeps its id.
    #[test]
    fn every_declaration_has_one_named_faculty_and_a_reopen_keeps_its_id() {
        let (fixture, nexus, alpha, beta) = amend_world();
        let held = faculties(&nexus);
        assert_eq!(
            held.len(),
            2,
            "a faculty for each declaration, and none else"
        );
        for declared in [&alpha, &beta] {
            let faculty = faculty_at(&nexus, &declared.faculty);
            assert_eq!(faculty.faculty, declared.faculty);
            assert!(faculty.former.0.is_empty());
            assert_eq!(faculty.model, declared.model);
            assert_eq!(faculty.codex_server_option, None);
            assert_eq!(faculty.faculty_id.0.len(), 4);
        }
        let mut ids: Vec<_> = held
            .iter()
            .map(|faculty| faculty.faculty_id.clone())
            .collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), held.len(), "one id per faculty");
        drop(nexus);
        let reopened = ConfiguredStore::open(&fixture);
        assert_eq!(faculties(&reopened), held);
    }

    /// A renamed faculty is reached by its new name and every name it has
    /// had, each resolved to its current name; each of those is refused
    /// Taken to another faculty, and a word never added is refused by that
    /// word.
    #[test]
    fn a_renamed_faculty_answers_to_every_name_it_has_had() {
        let (fixture, nexus, alpha, beta) = amend_world();
        let id = faculty_at(&nexus, &beta.faculty).faculty_id;
        configures(&nexus, ConfigurationChange::Domains(vec![word("trial")]));
        refused(
            &nexus,
            rename(beta.faculty.clone(), name("{ Design untold }")),
            ConfigureRefusal::NameUnregistered(word("untold")),
        );
        configures(
            &nexus,
            rename(beta.faculty.clone(), name("{ Design trial }")),
        );
        configures(
            &nexus,
            rename(name("{ Design trial }"), name("{ Code trial }")),
        );
        let renamed = faculty_at(&nexus, &beta.faculty);
        assert_eq!(renamed.faculty_id, id);
        assert_eq!(renamed.faculty, name("{ Code trial }"));
        assert_eq!(
            renamed.former.0,
            vec![beta.faculty.clone(), name("{ Design trial }")]
        );
        for former in [
            beta.faculty.clone(),
            name("{ Design trial }"),
            name("{ Code trial }"),
        ] {
            assert_eq!(
                nexus.store.resolve_faculty(&former).unwrap(),
                Some(name("{ Code trial }"))
            );
        }
        for taken in ["{ Design trial }", "{ Code trial }"] {
            refused(
                &nexus,
                rename(alpha.faculty.clone(), name(taken)),
                ConfigureRefusal::NameTaken(name(taken)),
            );
        }
        refused(
            &nexus,
            rename(name("{ Audit trial }"), name("{ Design System }")),
            ConfigureRefusal::UnknownFaculty(name("{ Audit trial }")),
        );
        assert_eq!(
            "Design".parse::<CamelId>(),
            Err(OpenEnumRefusal::InitialNotLowercase("Design".into())),
            "a fixed variant's capitalized word is not a minted role"
        );
        assert_eq!(
            nexus
                .store
                .resolve_faculty(&name("{ Audit trial }"))
                .unwrap(),
            None
        );
        // The rename reads the same after a reopen, and a name the faculty
        // left can be taken back by it.
        drop(nexus);
        let reopened = ConfiguredStore::open(&fixture);
        // The open follows the declarations, and Rename wrote the new name
        // into beta's: the name stands.
        assert_eq!(
            faculty_at(&reopened, &beta.faculty).faculty,
            name("{ Code trial }")
        );
        configures(
            &reopened,
            rename(name("{ Code trial }"), name("{ Design trial }")),
        );
        let back = faculty_at(&reopened, &beta.faculty);
        assert_eq!(back.faculty_id, id);
        assert_eq!(back.faculty, name("{ Design trial }"));
        assert_eq!(
            back.former.0,
            vec![beta.faculty.clone(), name("{ Code trial }")]
        );
        {
            use datom_codec::Datomizable;
            use protos::{Compactable, Protosizable};
            assert_eq!(
                Faculty {
                    role: Role::Design,
                    domain: Domain::System
                }
                .datomize(vec![])
                .protosize()
                .compact(),
                "{ Design System }",
                "a fixed name prints as written"
            );
        }
    }

    /// A Rename is refused FacultyActing while an effect is under way at
    /// the name it leaves or at the name it takes, a restart's included,
    /// and the faculty keeps its name. Once no effect is under way it
    /// renames, through the serial dispatch the meta socket uses, which
    /// takes no lock twice.
    #[test]
    fn a_rename_is_refused_while_an_effect_is_under_way_at_either_name() {
        use crate::DispatchesSerially;
        use crate::generated::overriding::SerializesPermaflowEffects;
        use crate::waking::HoldsWakingMetaflows;
        let (_fixture, nexus, _alpha, beta) = amend_world();
        configures(&nexus, ConfigurationChange::Domains(vec![word("trial")]));
        let to = name("{ Design trial }");
        {
            let _effect = nexus.waking.effect(beta.faculty.clone());
            refused(
                &nexus,
                rename(beta.faculty.clone(), to.clone()),
                ConfigureRefusal::FacultyActing(beta.faculty.clone()),
            );
        }
        {
            let _effect = nexus.waking.effect(to.clone());
            refused(
                &nexus,
                rename(beta.faculty.clone(), to.clone()),
                ConfigureRefusal::FacultyActing(to.clone()),
            );
        }
        {
            let _restart = nexus
                .restarting
                .hold(&beta.faculty)
                .expect("no restart holds it");
            refused(
                &nexus,
                rename(beta.faculty.clone(), to.clone()),
                ConfigureRefusal::FacultyActing(beta.faculty.clone()),
            );
        }
        assert_eq!(faculty_at(&nexus, &beta.faculty).faculty, beta.faculty);
        let change = rename(beta.faculty.clone(), to.clone());
        assert_eq!(
            nexus.dispatch_meta_serially(meta_signal_flow::Input::Configure(change.clone()), None),
            MetaResponse::Configured(change)
        );
        assert_eq!(faculty_at(&nexus, &beta.faculty).faculty, to);
    }

    fn trial(topic: &str) -> meta_signal_flow::ConfigureMetaflow {
        super::permaflow(
            format!("{topic}MindSol").fixture_faculty(),
            Model::Sol,
            Vec::new(),
        )
    }

    /// The names a Configure declares are checked whole before anything is
    /// written: a name never registered, one name given twice, and a name
    /// another faculty has held are each refused, and the directory stays
    /// as it was.
    #[test]
    fn declared_names_are_checked_whole_before_anything_is_written() {
        use crate::store::faculty_fixture::RegistersFixtureNames;
        use meta_signal_flow::ConfigureMetaflow;
        let (_fixture, nexus, alpha, beta) = amend_world();
        configures(&nexus, ConfigurationChange::Domains(vec![word("trial")]));
        configures(
            &nexus,
            rename(beta.faculty.clone(), name("{ Design trial }")),
        );
        let renamed = ConfigureMetaflow {
            faculty: name("{ Design trial }"),
            ..beta.clone()
        };
        let before = faculties(&nexus);
        let gamma = trial("atomicTrialGamma");
        let delta = trial("atomicTrialDelta");
        refused(
            &nexus,
            ConfigurationChange::Permaflow(crate::store::faculty_fixture::permaflow(gamma.clone())),
            ConfigureRefusal::NameUnregistered(fixture_domain(&gamma.faculty)),
        );
        configures(&nexus, [gamma.clone(), delta.clone()].fixture_domains());
        // A faculty's name is its declaration's key: given twice, it is
        // a duplicate entry.
        let given_twice = ConfigureMetaflow {
            faculty: gamma.faculty.clone(),
            ..delta.clone()
        };
        refused(
            &nexus,
            ConfigurationChange::Metaflows(vec![alpha, renamed, gamma.clone(), given_twice]),
            ConfigureRefusal::DuplicateEntry,
        );
        // The name beta left is still beta's.
        let held = ConfigureMetaflow {
            faculty: beta.faculty.clone(),
            ..gamma
        };
        refused(
            &nexus,
            ConfigurationChange::Permaflow(crate::store::faculty_fixture::permaflow(held)),
            ConfigureRefusal::NameTaken(beta.faculty.clone()),
        );
        assert_eq!(faculties(&nexus), before);
    }

    /// Rename changes the faculty's name in the directory and in its
    /// declaration together, the name it leaves kept in Former.
    #[test]
    fn rename_changes_the_declaration_and_the_directory_together() {
        let (_fixture, nexus, _alpha, beta) = amend_world();
        configures(&nexus, ConfigurationChange::Domains(vec![word("trial")]));
        configures(
            &nexus,
            rename(beta.faculty.clone(), name("{ Design trial }")),
        );
        let entry = faculty_at(&nexus, &beta.faculty);
        assert_eq!(entry.faculty, name("{ Design trial }"));
        assert_eq!(entry.former.0, vec![beta.faculty.clone()]);
        let declared = super::snapshot(&nexus)
            .configured_metaflows
            .0
            .into_iter()
            .find(|row| row.faculty == name("{ Design trial }"))
            .expect("beta stays declared, under its new name");
        assert_eq!(
            declared,
            meta_signal_flow::ConfigureMetaflow {
                faculty: name("{ Design trial }"),
                ..beta
            }
        );
    }

    /// The table read back after a Rename replays unchanged: every
    /// declaration names its faculty as it is, so the replay is taken and
    /// leaves the directory and the configuration as they were.
    #[test]
    fn the_read_back_table_replays_unchanged_after_a_rename() {
        let (_fixture, nexus, _alpha, beta) = amend_world();
        configures(&nexus, ConfigurationChange::Domains(vec![word("trial")]));
        configures(
            &nexus,
            rename(beta.faculty.clone(), name("{ Design trial }")),
        );
        let before = (faculties(&nexus), super::snapshot(&nexus));
        configures(
            &nexus,
            ConfigurationChange::Metaflows(before.1.configured_metaflows.0.clone()),
        );
        assert_eq!(faculties(&nexus), before.0);
        assert_eq!(super::snapshot(&nexus), before.1);
    }

    /// Both listings show every declared faculty by its name, in the names'
    /// order: Awake as the flow that runs it, Asleep when none does.
    #[test]
    fn both_listings_show_every_declared_faculty_asleep_when_none_runs() {
        use crate::store::metaflow::SeedsMetaflow;
        let (_fixture, nexus, alpha, beta) = amend_world();
        let listings = || {
            let signal_flow::Output::Listed(listed) = nexus.dispatch(signal_flow::Input::Metaflows)
            else {
                panic!("Metaflows lists the faculties")
            };
            let signal_flow::Output::ListedWithIds(with_ids) =
                nexus.dispatch(signal_flow::Input::MetaflowsWithIds)
            else {
                panic!("MetaflowsWithIds lists them with their states")
            };
            (listed, with_ids)
        };
        let expected = |awake: Option<&flow_ethos::FlowId>| {
            use flow_ethos::NameOrdering;
            let mut declared = vec![(alpha.faculty.clone(), awake), (beta.faculty.clone(), None)];
            declared.sort_by_key(|(name, _)| name.listing_place());
            (
                declared
                    .iter()
                    .map(|(name, _)| name.clone())
                    .collect::<Vec<_>>(),
                declared
                    .into_iter()
                    .map(|(name, awake)| signal_flow::Metaflow {
                        faculty: name,
                        state: match awake {
                            Some(flow) => flow_ethos::State::Awake(flow.clone()),
                            None => flow_ethos::State::Asleep,
                        },
                    })
                    .collect::<Vec<_>>(),
            )
        };
        assert_eq!(listings(), expected(None));
        let flow = flow_ethos::FlowId("123abc".into());
        nexus.store.seed_metaflow(flow_ethos::Metaflow {
            faculty: alpha.faculty.clone(),
            state: flow_ethos::State::Awake(flow.clone()),
            past: flow_ethos::Past(Vec::new()),
            queue: flow_ethos::Queue(Vec::new()),
        });
        assert_eq!(listings(), expected(Some(&flow)));
    }

    /// NextModel changes what the faculty's next fresh thread launches on
    /// and the effort it takes, and is reached by a name the faculty has had;
    /// a thread already running keeps the effort of the model it runs.
    #[test]
    fn a_next_model_changes_the_next_fresh_launch_alone() {
        let (fixture, nexus, _alpha, beta) = amend_world();
        configures(
            &nexus,
            ConfigurationChange::Models(vec![
                ConfigureModel {
                    model: Model::Astra,
                    native: meta_signal_flow::Native("gpt-6.2-astra".into()),
                },
                ConfigureModel {
                    model: Model::Opus,
                    native: meta_signal_flow::Native("claude-opus-5-5".into()),
                },
                ConfigureModel {
                    model: Model::Fable,
                    native: meta_signal_flow::Native("claude-fable-5-2".into()),
                },
                ConfigureModel {
                    model: Model::Sol,
                    native: meta_signal_flow::Native(super::SOL.into()),
                },
            ]),
        );
        // No model has a row until one is declared: the launch carries none.
        assert_eq!(nexus.store.configured_effort(&beta.faculty).unwrap(), "");
        for (model, spelling) in [(Model::Opus, "medium"), (Model::Fable, "xhigh")] {
            configures(
                &nexus,
                ConfigurationChange::ModelEffort(meta_signal_flow::ModelEffort {
                    model,
                    effort: meta_signal_flow::Effort::Native(spelling.into()),
                }),
            );
        }
        let opus_effort = nexus.store.configured_effort(&beta.faculty).unwrap();
        assert_eq!(opus_effort, "medium");
        assert_eq!(
            nexus
                .store
                .configured_model(&beta.faculty)
                .unwrap()
                .as_deref(),
            Some("claude-opus-5-5")
        );
        configures(&nexus, ConfigurationChange::Domains(vec![word("trial")]));
        configures(
            &nexus,
            rename(beta.faculty.clone(), name("{ Design trial }")),
        );
        configures(
            &nexus,
            ConfigurationChange::NextModel(meta_signal_flow::NextModel_Data {
                faculty: beta.faculty.clone(),
                model: Model::Fable,
            }),
        );
        // Every row moved with the rename: the faculty is read by its name.
        let trial = name("{ Design trial }");
        assert_eq!(faculty_at(&nexus, &trial).model, Model::Fable);
        assert_eq!(
            nexus.store.configured_model(&trial).unwrap().as_deref(),
            Some("claude-fable-5-2")
        );
        let fable_effort = nexus.store.configured_effort(&trial).unwrap();
        assert_eq!(fable_effort, "xhigh");
        assert_eq!(
            fable_effort,
            nexus.store.effort_of_model(&trial, &Model::Fable).unwrap()
        );
        // A thread with no recorded launch, one adopted, is admitted on the
        // faculty's model alone, which is now its next model. A launched
        // thread's own recorded model is the store's launch fact, read by
        // the same call.
        assert!(
            nexus
                .store
                .admits_native_model(&trial, "adopted", "claude-fable-5-2")
                .unwrap()
        );
        for native in ["claude-opus-5-5", "gpt-6.2-astra"] {
            assert!(
                !nexus
                    .store
                    .admits_native_model(&trial, "adopted", native)
                    .unwrap(),
                "{native}"
            );
        }
        // A thread running on Opus keeps the effort Opus takes.
        assert_eq!(
            nexus
                .store
                .incarnation_effort(&trial, "claude-opus-5-5")
                .unwrap(),
            opus_effort
        );
        drop(nexus);
        let reopened = ConfiguredStore::open(&fixture);
        assert_eq!(
            reopened.store.configured_model(&trial).unwrap().as_deref(),
            Some("claude-fable-5-2")
        );
    }
}

/// A harness's features are configuration, set and read back as datom text:
/// a declaration holds a harness's features whole, replaced as written and
/// read back; a permaflow naming a feature no declaration holds is refused,
/// naming it; a launch's effects are its permaflow's named features alone,
/// composed from the declaration, merged by flag word, and pinned with the
/// launch, so a declaration changed afterwards reaches the next fresh
/// launch alone; and a declaration removed stays removed across a reopen.
#[test]
fn harness_features_are_configured_as_datom_and_read_at_launch() {
    use crate::store::harness_features::ReadsHarnessFeatures;
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use protos::{Compactable, Protosizable, ReaderBudget};
    let ask = |nexus: &RunningNexus, text: &str| -> String {
        let mut budget = Budget {
            remaining: 65536,
            reader: ReaderBudget::try_from(65536).expect("a constant reader budget"),
            depth: 0,
            maximum_depth: 1024,
        };
        let query = Potential::<meta_signal_flow::Input>::from(text)
            .actualize(&mut budget)
            .unwrap_or_else(|error| panic!("{text}: {error:?}"));
        nexus
            .dispatch_meta(query)
            .datomize(vec![])
            .protosize()
            .compact()
    };
    let (fixture, nexus, alpha, _beta) = amend_world();
    let declared = ask(&nexus, "Harnesses");
    for name in [
        "Claude",
        "Codex",
        "AgentsMd",
        "SkillListing",
        "SkillTool",
        "DeferredTools",
    ] {
        assert!(
            declared.contains(name),
            "the declarations read back {name}: {declared}"
        );
    }
    let alpha_faculty = alpha.faculty.clone().datomize(vec![]).protosize().compact();
    assert_eq!(
        ask(
            &nexus,
            &format!("Configure.Amend.{{ {alpha_faculty} Add.LeaveOut.Absent }}")
        ),
        "ConfigureRefused.UnknownFeature.Absent"
    );
    // The Codex declaration is replaced whole; the Claude one is not touched.
    let add = "Configure.Harness.{ Codex [ { AgentsMd [ Setting.{ project_doc_max_bytes 0 } ] } { Search [ Setting.{ web_search disabled } ] } ] }";
    assert_eq!(
        ask(&nexus, add),
        add.replacen("Configure.", "Configured.", 1)
    );
    let read = ask(&nexus, "Harnesses");
    assert!(
        read.contains("Search") && !read.contains("SkillListing"),
        "{read}"
    );
    assert!(read.contains("SkillTool"), "{read}");
    let named = format!("Configure.Amend.{{ {alpha_faculty} Add.LeaveOut.Search }}");
    assert_eq!(
        ask(&nexus, &named),
        named.replacen("Configure.", "Configured.", 1)
    );
    let launch_of = |request: &str| {
        use crate::composition::tests::{fixture_composer, fixture_profile};
        use crate::generated::starter::ComposesLaunch;
        let mut profile = fixture_profile();
        profile.faculty = alpha.faculty.clone();
        profile.launch_request_id = signal_flow::LaunchRequestId(request.into());
        fixture_composer()
            .compose(
                crate::composition::HarnessedProfile {
                    remembered_flows: crate::generated::starter::RememberedFlows(Vec::new()),
                    harness_kind: HarnessKind::Codex,
                    launch_profile: profile,
                },
                nexus
                    .store
                    .declared_leave_outs(&alpha.faculty)
                    .expect("the permaflow's leave-outs read"),
            )
            .expect("a Codex launch composes")
    };
    let first = launch_of("launch-first");
    let settings = |effects: crate::generated::starter::ComposedEffects| {
        effects
            .0
            .into_iter()
            .filter_map(|effect| match effect {
                flow_ethos::Effect::Setting(setting) => {
                    Some((setting.setting_name.0, setting.setting_value.0))
                }
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let pinned = settings(nexus.store.launch_effects(&first).unwrap());
    assert_eq!(
        pinned,
        [
            ("project_doc_max_bytes".to_owned(), "0".to_owned()),
            ("web_search".to_owned(), "disabled".to_owned())
        ]
    );
    let changed = "Configure.Harness.{ Codex [ { AgentsMd [ Setting.{ project_doc_max_bytes 0 } ] } { Search [ Setting.{ web_search cached } ] } ] }";
    assert_eq!(
        ask(&nexus, changed),
        changed.replacen("Configure.", "Configured.", 1)
    );
    assert_eq!(
        settings(nexus.store.launch_effects(&first).unwrap()),
        pinned,
        "pinned"
    );
    assert_eq!(
        settings(
            nexus
                .store
                .launch_effects(&launch_of("launch-next"))
                .unwrap()
        )[1],
        ("web_search".to_owned(), "cached".to_owned())
    );
    assert_eq!(ask(&nexus, "Remove.Harness.Codex"), "Removed.Harness.Codex");
    drop(nexus);
    let reopened = fixture.open();
    let after = ask(&reopened, "Harnesses");
    assert!(!after.contains("web_search"), "{after}");
    assert!(after.contains("SkillTool"), "{after}");
}

/// The way a request is sent decides its priority, and a request written to
/// a faculty is admitted to the current name the faculty directory resolves
/// it to: a Send at the plain send priority Configure.PlainSendPriority
/// sets, an Interrupt at HardAbrupt always, and a name no faculty holds
/// refused as an unknown faculty.
mod send_ways {
    use super::{amend_world, configures};
    use crate::sending::{AdmitsTargeted, AdmitsWays, AnswersUnadmitted, SendWay, Unadmitted};
    use flow_ethos::Faculty;
    use meta_signal_flow::{ConfigurationChange, PlainPriority};
    use signal_flow::{Output, SendableMessage, SendableRequest, TargetedRequest};

    fn order() -> SendableRequest {
        SendableRequest::Order("Do the work.".into())
    }

    fn name(text: &str) -> Faculty {
        use datom_codec::{Actualizing, Budget, Potential};
        Potential::<Faculty>::from(text)
            .actualize(&mut Budget {
                remaining: 4096,
                reader: protos::ReaderBudget::try_from(4096).expect("a constant reader budget"),
                depth: 0,
                maximum_depth: 1024,
            })
            .expect("a role and a domain")
    }

    fn targeted(faculty: Faculty) -> TargetedRequest {
        TargetedRequest {
            faculty,
            sendable_request: order(),
        }
    }

    fn rename(from: Faculty, to: Faculty) -> ConfigurationChange {
        ConfigurationChange::Rename(meta_signal_flow::Rename_Data {
            first_faculty: from,
            second_faculty: to,
        })
    }

    /// The Nexus of the two declared permaflows, the second renamed
    /// { Design trial }; the name it had is returned with it.
    fn named_world() -> (
        super::ConfiguredStore,
        crate::RunningNexus,
        Faculty,
        Faculty,
    ) {
        let (fixture, nexus, alpha, beta) = amend_world();
        configures(
            &nexus,
            ConfigurationChange::Domains(vec!["trial".parse().expect("a camel id")]),
        );
        configures(
            &nexus,
            rename(beta.faculty.clone(), name("{ Design trial }")),
        );
        (fixture, nexus, alpha.faculty, beta.faculty)
    }

    #[test]
    fn a_fresh_store_admits_a_send_at_middle_abrupt_and_an_interrupt_at_hard_abrupt() {
        let fixture = super::ConfiguredStore::new();
        let nexus = fixture.open();
        assert_eq!(
            nexus
                .store
                .sendable_message(&SendWay::Send, order())
                .unwrap(),
            SendableMessage::MiddleAbrupt(order())
        );
        assert_eq!(
            nexus
                .store
                .sendable_message(&SendWay::Interrupt, order())
                .unwrap(),
            SendableMessage::HardAbrupt(order())
        );
    }

    #[test]
    fn a_soft_plain_send_priority_admits_a_send_soft_and_an_interrupt_still_hard_abrupt() {
        let fixture = super::ConfiguredStore::new();
        let nexus = fixture.open();
        configures(
            &nexus,
            ConfigurationChange::PlainSendPriority(PlainPriority::Soft),
        );
        assert_eq!(
            nexus
                .store
                .sendable_message(&SendWay::Send, order())
                .unwrap(),
            SendableMessage::Soft(order())
        );
        assert_eq!(
            nexus
                .store
                .sendable_message(&SendWay::Interrupt, order())
                .unwrap(),
            SendableMessage::HardAbrupt(order())
        );
    }

    #[test]
    fn a_name_the_directory_holds_is_admitted_to_that_faculty_s_current_name() {
        let (_fixture, nexus, _alpha, beta) = named_world();
        for written in [name("{ Design trial }"), beta] {
            let request = targeted(written.clone());
            let Ok(admitted) = request.admitted(&SendWay::Send, nexus.store.as_ref()) else {
                panic!("a name the faculty has is admitted: {written:?}")
            };
            assert_eq!(admitted.faculty, name("{ Design trial }"));
            assert_eq!(
                admitted.sendable_message,
                SendableMessage::MiddleAbrupt(order())
            );
        }
    }

    #[test]
    fn a_named_target_no_faculty_holds_is_an_unknown_faculty_answered_as_such() {
        let (_fixture, nexus, _alpha, _beta) = named_world();
        let target = name("{ Audit trial }");
        let request = targeted(target.clone());
        match request.admitted(&SendWay::Send, nexus.store.as_ref()) {
            Err(Unadmitted::UnknownFaculty(unknown)) => {
                assert_eq!(unknown, target);
                assert_eq!(
                    Unadmitted::UnknownFaculty(unknown).output(),
                    Output::UnknownFaculty(target)
                );
            }
            Err(Unadmitted::Store(error)) => panic!("the store was unreadable: {error}"),
            Ok(_) => panic!("a name no faculty holds is not admitted"),
        }
    }
}

/// The waits a new Memory is seeded with, in the order of their names.
fn seeded_waits() -> meta_signal_flow::ConfiguredWaits {
    use meta_signal_flow::WaitName::{
        AgentRest, AgentStart, CurriculumExchange, HerdrReply, PaneReady, PaneRender, PaneTitle,
        PromptSubmission,
    };
    meta_signal_flow::ConfiguredWaits(
        [
            (AgentStart, 30_000),
            (PaneReady, 5_000),
            (HerdrReply, 30_000),
            (CurriculumExchange, 30_000),
            (PaneTitle, 10_000),
            (AgentRest, 30_000),
            (PromptSubmission, 5_000),
            (PaneRender, 1_000),
        ]
        .into_iter()
        .map(|(wait_name, milliseconds)| meta_signal_flow::StepWait {
            wait_name,
            duration: meta_signal_flow::Duration(milliseconds),
        })
        .collect(),
    )
}

fn wait(name: meta_signal_flow::WaitName, milliseconds: i64) -> ConfigurationChange {
    ConfigurationChange::Wait(meta_signal_flow::StepWait {
        wait_name: name,
        duration: meta_signal_flow::Duration(milliseconds),
    })
}

#[test]
fn a_new_memory_holds_the_seeded_waits_ancestry_limit_and_readiness_lines_and_configure_replaces_each()
 {
    use crate::herdr::{ConfiguresHerdrCli as _, HoldsStepWaits as _, SpansMilliseconds as _};
    use meta_signal_flow::WaitName::{
        AgentRest, AgentStart, CurriculumExchange, HerdrReply, PaneReady, PaneRender, PaneTitle,
        PromptSubmission,
    };
    let fixture = ConfiguredStore::new();
    let nexus = fixture.open();
    let before = snapshot(&nexus);
    assert_eq!(before.configured_waits, seeded_waits());
    assert_eq!(
        before.configured_ancestry_limit,
        meta_signal_flow::ConfiguredAncestryLimit(meta_signal_flow::AncestorBound(64))
    );
    assert_eq!(
        before.configured_readiness_lines,
        meta_signal_flow::ConfiguredReadinessLines(meta_signal_flow::LineBound(50))
    );
    assert_eq!(
        *nexus.herdr.step_waits.current(),
        crate::herdr::StepWaits::seeded()
    );
    assert_eq!(
        (
            crate::caller::KnowsHerdrServers::ancestry_limit(&nexus.herdr),
            nexus.herdr.step_waits.current().agent_start.0,
            nexus.herdr.readiness_lines.current().0,
            nexus.curriculum_exchange_wait.current().0,
        ),
        (64, 30_000, 50, 30_000)
    );

    // One wait at a time; the others keep their values; the Nexus reads it now.
    configures(&nexus, wait(AgentStart, 45_000));
    let after = snapshot(&nexus);
    assert_eq!(after.configured_waits.0[0].duration.0, 45_000);
    assert_eq!(after.configured_waits.0[1].duration.0, 5_000);
    assert_eq!(nexus.herdr.step_waits.current().agent_start.0, 45_000);
    assert_eq!(nexus.herdr.step_waits.current().pane_ready.0, 5_000);
    configures(&nexus, wait(PaneReady, 0));
    assert_eq!(nexus.herdr.step_waits.current().pane_ready.0, 0);
    for (name, milliseconds) in [
        (HerdrReply, 31_000),
        (CurriculumExchange, 32_000),
        (PaneTitle, 11_000),
        (AgentRest, 33_000),
        (PromptSubmission, 6_000),
        (PaneRender, 2_000),
    ] {
        configures(&nexus, wait(name.clone(), milliseconds));
        assert_eq!(
            snapshot(&nexus)
                .configured_waits
                .0
                .iter()
                .find(|stored| stored.wait_name == name)
                .map(|stored| stored.duration.0),
            Some(milliseconds)
        );
    }
    let waits = *nexus.herdr.step_waits.current();
    assert_eq!(waits.herdr_reply.duration().as_millis(), 31_000);
    assert_eq!(waits.pane_title.duration().as_millis(), 11_000);
    assert_eq!(waits.agent_rest.duration().as_millis(), 33_000);
    assert_eq!(waits.prompt_submission.duration().as_millis(), 6_000);
    assert_eq!(waits.pane_render.duration().as_millis(), 2_000);
    assert_eq!(waits.agent_start.0, 45_000);
    // The Curriculum composer, already built, reads the new wait.
    assert_eq!(nexus.curriculum_exchange_wait.current().0, 32_000);
    configures(
        &nexus,
        ConfigurationChange::AncestryLimit(meta_signal_flow::AncestorBound(7)),
    );
    assert_eq!(
        snapshot(&nexus).configured_ancestry_limit,
        meta_signal_flow::ConfiguredAncestryLimit(meta_signal_flow::AncestorBound(7))
    );
    assert_eq!(
        crate::caller::KnowsHerdrServers::ancestry_limit(&nexus.herdr),
        7
    );
    configures(
        &nexus,
        ConfigurationChange::ReadinessLines(meta_signal_flow::LineBound(0)),
    );
    configures(
        &nexus,
        ConfigurationChange::ReadinessLines(meta_signal_flow::LineBound(120)),
    );
    assert_eq!(
        snapshot(&nexus).configured_readiness_lines,
        meta_signal_flow::ConfiguredReadinessLines(meta_signal_flow::LineBound(120))
    );
    assert_eq!(nexus.herdr.readiness_lines.current().0, 120);

    // A negative value is refused and nothing changes.
    let held = snapshot(&nexus);
    let held_bytes = store_bytes(&fixture);
    for (change, refusal) in [
        (
            wait(AgentStart, -1),
            ConfigureRefusal::WaitRefused(AgentStart),
        ),
        (
            wait(PaneReady, -5000),
            ConfigureRefusal::WaitRefused(PaneReady),
        ),
        (
            wait(HerdrReply, -1),
            ConfigureRefusal::WaitRefused(HerdrReply),
        ),
        (
            wait(CurriculumExchange, -1),
            ConfigureRefusal::WaitRefused(CurriculumExchange),
        ),
        (
            wait(PaneTitle, -1),
            ConfigureRefusal::WaitRefused(PaneTitle),
        ),
        (
            wait(AgentRest, -1),
            ConfigureRefusal::WaitRefused(AgentRest),
        ),
        (
            wait(PromptSubmission, -1),
            ConfigureRefusal::WaitRefused(PromptSubmission),
        ),
        (
            wait(PaneRender, -1),
            ConfigureRefusal::WaitRefused(PaneRender),
        ),
        (
            ConfigurationChange::AncestryLimit(meta_signal_flow::AncestorBound(-1)),
            ConfigureRefusal::AncestryLimitRefused,
        ),
        (
            ConfigurationChange::ReadinessLines(meta_signal_flow::LineBound(-1)),
            ConfigureRefusal::ReadinessLinesRefused,
        ),
    ] {
        assert_eq!(
            configure(&nexus, change),
            MetaResponse::ConfigureRefused(refusal)
        );
    }
    assert_eq!(snapshot(&nexus), held);
    assert!(
        store_bytes(&fixture) == held_bytes,
        "a refusal writes nothing"
    );
    assert_eq!(nexus.herdr.step_waits.current().agent_start.0, 45_000);
    assert_eq!(nexus.herdr.readiness_lines.current().0, 120);

    // The declaration is the Memory's, across a restart.
    configures_nothing(&fixture, &nexus, wait(AgentStart, 45_000));
    drop(nexus);
    let reopened = fixture.open();
    assert_eq!(snapshot(&reopened), held);
    assert_eq!(reopened.herdr.step_waits.current().agent_start.0, 45_000);
    assert_eq!(reopened.herdr.step_waits.current().pane_render.0, 2_000);
    assert_eq!(reopened.curriculum_exchange_wait.current().0, 32_000);
    assert_eq!(reopened.herdr.readiness_lines.current().0, 120);
    assert_eq!(
        crate::caller::KnowsHerdrServers::ancestry_limit(&reopened.herdr),
        7
    );
    reopened.herdr.configure_step_waits(&[]);
    assert_eq!(
        *reopened.herdr.step_waits.current(),
        crate::herdr::StepWaits::seeded()
    );
}

/// A new Memory holds a Codex restart's seeded cold resumes and child poll and
/// the seeded Codex app-server timeout, and the running Nexus holds them; a
/// Configure replaces one value at a time, in the Memory and in the running
/// Nexus at once: the timeout in both copies of the Codex endpoints, and so
/// in every adapter built after it, the resumes and the poll in the pacing
/// the next refresh reads. A value below 1 is refused and nothing changes.
#[test]
fn a_new_memory_holds_the_seeded_codex_pacing_and_configure_replaces_each_value_live() {
    use crate::codex::SelectsCodexEndpoint;
    use crate::codex_refresh::{ColdResumePacing, DeclaresColdResumePacing};
    use meta_signal_flow::{Duration, ResumeBound};
    use std::time::Duration as Span;
    let fixture = ConfiguredStore::new();
    let nexus = fixture.open();
    // The timeout the Nexus's endpoints, Herdr's endpoints and an adapter
    // built from the Nexus's endpoints now wait.
    let timeouts = |nexus: &RunningNexus| {
        let endpoints = nexus.codex_endpoints.current();
        (
            endpoints.timeout,
            nexus.herdr.codex_endpoints.current().timeout,
            endpoints
                .adapter_of(&endpoints.stable, "fixture-model")
                .timeout,
        )
    };
    let before = snapshot(&nexus);
    assert_eq!(
        (
            before.configured_codex_cold_resumes,
            before.configured_codex_child_poll,
            before.configured_codex_app_server_timeout,
        ),
        (
            meta_signal_flow::ConfiguredCodexColdResumes(ResumeBound(3)),
            meta_signal_flow::ConfiguredCodexChildPoll(Duration(100)),
            meta_signal_flow::ConfiguredCodexAppServerTimeout(Duration(10_000)),
        )
    );
    assert_eq!(
        *nexus.cold_resume_pacing.current(),
        ColdResumePacing::seeded()
    );
    assert_eq!(
        *nexus.cold_resume_pacing.current(),
        ColdResumePacing::of(ResumeBound(3), Duration(100))
    );
    assert_eq!(
        timeouts(&nexus),
        (
            Span::from_secs(10),
            Span::from_secs(10),
            Span::from_secs(10)
        )
    );

    configures(
        &nexus,
        ConfigurationChange::CodexColdResumes(ResumeBound(5)),
    );
    assert_eq!(
        snapshot(&nexus).configured_codex_cold_resumes,
        meta_signal_flow::ConfiguredCodexColdResumes(ResumeBound(5))
    );
    assert_eq!(
        *nexus.cold_resume_pacing.current(),
        ColdResumePacing::of(ResumeBound(5), Duration(100))
    );
    configures(&nexus, ConfigurationChange::CodexChildPoll(Duration(250)));
    assert_eq!(
        snapshot(&nexus).configured_codex_child_poll,
        meta_signal_flow::ConfiguredCodexChildPoll(Duration(250))
    );
    assert_eq!(
        *nexus.cold_resume_pacing.current(),
        ColdResumePacing::of(ResumeBound(5), Duration(250))
    );
    configures(
        &nexus,
        ConfigurationChange::CodexAppServerTimeout(Duration(20_000)),
    );
    assert_eq!(
        snapshot(&nexus).configured_codex_app_server_timeout,
        meta_signal_flow::ConfiguredCodexAppServerTimeout(Duration(20_000))
    );
    assert_eq!(
        timeouts(&nexus),
        (
            Span::from_secs(20),
            Span::from_secs(20),
            Span::from_secs(20)
        )
    );
    // The smallest value each takes.
    configures(
        &nexus,
        ConfigurationChange::CodexColdResumes(ResumeBound(1)),
    );
    configures(&nexus, ConfigurationChange::CodexChildPoll(Duration(1)));
    configures(
        &nexus,
        ConfigurationChange::CodexAppServerTimeout(Duration(1)),
    );
    assert_eq!(
        *nexus.cold_resume_pacing.current(),
        ColdResumePacing::of(ResumeBound(1), Duration(1))
    );
    assert_eq!(
        timeouts(&nexus),
        (
            Span::from_millis(1),
            Span::from_millis(1),
            Span::from_millis(1)
        )
    );
    configures(
        &nexus,
        ConfigurationChange::CodexColdResumes(ResumeBound(4)),
    );
    configures(&nexus, ConfigurationChange::CodexChildPoll(Duration(50)));
    configures(
        &nexus,
        ConfigurationChange::CodexAppServerTimeout(Duration(12_000)),
    );

    // A value below 1 is refused, and nothing changes.
    let held = snapshot(&nexus);
    let held_bytes = store_bytes(&fixture);
    for value in [0, -1] {
        for (change, refusal) in [
            (
                ConfigurationChange::CodexColdResumes(ResumeBound(value)),
                ConfigureRefusal::CodexColdResumesRefused,
            ),
            (
                ConfigurationChange::CodexChildPoll(Duration(value)),
                ConfigureRefusal::CodexChildPollRefused,
            ),
            (
                ConfigurationChange::CodexAppServerTimeout(Duration(value)),
                ConfigureRefusal::CodexAppServerTimeoutRefused,
            ),
        ] {
            assert_eq!(
                configure(&nexus, change),
                MetaResponse::ConfigureRefused(refusal)
            );
        }
    }
    assert_eq!(snapshot(&nexus), held);
    assert!(
        store_bytes(&fixture) == held_bytes,
        "a refusal writes nothing"
    );
    assert_eq!(
        *nexus.cold_resume_pacing.current(),
        ColdResumePacing::of(ResumeBound(4), Duration(50))
    );
    assert_eq!(
        timeouts(&nexus),
        (
            Span::from_secs(12),
            Span::from_secs(12),
            Span::from_secs(12)
        )
    );

    // The declaration is the Memory's, across a restart.
    configures_nothing(
        &fixture,
        &nexus,
        ConfigurationChange::CodexChildPoll(Duration(50)),
    );
    drop(nexus);
    let reopened = fixture.open();
    assert_eq!(snapshot(&reopened), held);
    assert_eq!(
        *reopened.cold_resume_pacing.current(),
        ColdResumePacing::of(ResumeBound(4), Duration(50))
    );
    assert_eq!(
        timeouts(&reopened),
        (
            Span::from_secs(12),
            Span::from_secs(12),
            Span::from_secs(12)
        )
    );
}

/// A new Memory holds the seeded Curriculum answer limit, 64 MiB, and the
/// running Nexus holds it; a Configure replaces it in the Memory and in the
/// running Nexus at once, so the next exchange reads it. A limit below 1 is
/// refused and nothing changes; the declaration is kept across a reopen.
#[test]
fn a_new_memory_holds_the_seeded_curriculum_answer_limit_and_configure_replaces_it_live() {
    use meta_signal_flow::ByteBound;
    let fixture = ConfiguredStore::new();
    let nexus = fixture.open();
    assert_eq!(
        snapshot(&nexus).configured_curriculum_answer_limit,
        meta_signal_flow::ConfiguredCurriculumAnswerLimit(ByteBound(67_108_864))
    );
    assert_eq!(
        *nexus.curriculum_answer_limit.current(),
        ByteBound(67_108_864)
    );

    configures(
        &nexus,
        ConfigurationChange::CurriculumAnswerLimit(ByteBound(4096)),
    );
    assert_eq!(
        snapshot(&nexus).configured_curriculum_answer_limit,
        meta_signal_flow::ConfiguredCurriculumAnswerLimit(ByteBound(4096))
    );
    assert_eq!(*nexus.curriculum_answer_limit.current(), ByteBound(4096));
    // The smallest limit it takes.
    configures(
        &nexus,
        ConfigurationChange::CurriculumAnswerLimit(ByteBound(1)),
    );
    assert_eq!(*nexus.curriculum_answer_limit.current(), ByteBound(1));
    configures(
        &nexus,
        ConfigurationChange::CurriculumAnswerLimit(ByteBound(8192)),
    );

    // A limit below 1 is refused, and nothing changes.
    let held = snapshot(&nexus);
    let held_bytes = store_bytes(&fixture);
    for value in [0, -1] {
        assert_eq!(
            configure(
                &nexus,
                ConfigurationChange::CurriculumAnswerLimit(ByteBound(value))
            ),
            MetaResponse::ConfigureRefused(ConfigureRefusal::CurriculumAnswerLimitRefused)
        );
    }
    assert_eq!(snapshot(&nexus), held);
    assert!(
        store_bytes(&fixture) == held_bytes,
        "a refusal writes nothing"
    );
    assert_eq!(*nexus.curriculum_answer_limit.current(), ByteBound(8192));

    // The declaration is the Memory's, across a restart.
    configures_nothing(
        &fixture,
        &nexus,
        ConfigurationChange::CurriculumAnswerLimit(ByteBound(8192)),
    );
    drop(nexus);
    let reopened = fixture.open();
    assert_eq!(snapshot(&reopened), held);
    assert_eq!(*reopened.curriculum_answer_limit.current(), ByteBound(8192));
}

/// A new Memory holds the remembering depth the code held before it was
/// configuration, 1; a Configure replaces it, 0 or more, and it reads back
/// whole. A depth below 0 is refused and nothing changes; the declaration is
/// kept across a reopen.
#[test]
fn a_new_memory_holds_the_seeded_remembering_depth_and_configure_replaces_it() {
    use meta_signal_flow::ConfiguredRememberingDepth;
    use signal_flow::RememberingDepth;
    let fixture = ConfiguredStore::new();
    let nexus = fixture.open();
    assert_eq!(
        snapshot(&nexus).configured_remembering_depth,
        ConfiguredRememberingDepth(RememberingDepth(1))
    );

    configures(
        &nexus,
        ConfigurationChange::RememberingDepth(RememberingDepth(3)),
    );
    assert_eq!(
        snapshot(&nexus).configured_remembering_depth,
        ConfiguredRememberingDepth(RememberingDepth(3))
    );
    // The least depth it takes: a successor that remembers nothing.
    configures(
        &nexus,
        ConfigurationChange::RememberingDepth(RememberingDepth(0)),
    );
    assert_eq!(
        snapshot(&nexus).configured_remembering_depth,
        ConfiguredRememberingDepth(RememberingDepth(0))
    );
    configures(
        &nexus,
        ConfigurationChange::RememberingDepth(RememberingDepth(3)),
    );

    // A depth below 0 is refused, and nothing changes.
    let held = snapshot(&nexus);
    let held_bytes = store_bytes(&fixture);
    for value in [-1, i64::MIN] {
        assert_eq!(
            configure(
                &nexus,
                ConfigurationChange::RememberingDepth(RememberingDepth(value))
            ),
            MetaResponse::ConfigureRefused(ConfigureRefusal::RememberingDepthRefused)
        );
    }
    assert_eq!(snapshot(&nexus), held);
    assert!(
        store_bytes(&fixture) == held_bytes,
        "a refusal writes nothing"
    );

    // The declaration is the Memory's, across a restart.
    configures_nothing(
        &fixture,
        &nexus,
        ConfigurationChange::RememberingDepth(RememberingDepth(3)),
    );
    drop(nexus);
    let reopened = fixture.open();
    assert_eq!(snapshot(&reopened), held);
    assert_eq!(
        snapshot(&reopened).configured_remembering_depth,
        ConfiguredRememberingDepth(RememberingDepth(3))
    );
}

/// A new Memory holds `flow`, the name Flow's own MCP server stood under
/// before it was configuration, and every launch composes it; a Configure
/// replaces it, and the next launch composes the new name. An empty name, or
/// one a further server holds, is refused and nothing changes; a further
/// server is refused NameIsFlows for the name configured then, and `flow`,
/// left, is a further server's to take. A store opened for configuration
/// only refuses the same way, and the declaration is kept across a reopen.
#[test]
fn the_flow_mcp_server_name_is_seeded_replaced_and_guards_further_servers() {
    use crate::store::socket_links::ConfiguresSocketLinks;
    use meta_signal_flow::{FlowMcpServerNameFault, McpServerFault, McpServerName};
    let launched_name = |nexus: &RunningNexus| {
        nexus
            .store
            .launch_sockets()
            .expect("the launch sockets read")
            .flow_server_name
    };
    let fixture = ConfiguredStore::new();
    let nexus = fixture.open();
    assert_eq!(
        snapshot(&nexus).configured_flow_mcp_server_name,
        meta_signal_flow::ConfiguredFlowMcpServerName(McpServerName("flow".into()))
    );
    assert_eq!(launched_name(&nexus), McpServerName("flow".into()));
    // While the name is `flow`, a further server may not take it.
    let refused_further = |nexus: &RunningNexus, name: &str| {
        let before = store_bytes(&fixture);
        assert_eq!(
            configure(
                nexus,
                ConfigurationChange::McpServer(mcp_server(name, "/opt/other/bin/mcp", &[], &[]))
            ),
            MetaResponse::ConfigureRefused(ConfigureRefusal::McpServerRefused(
                McpServerFault::NameIsFlows
            ))
        );
        assert!(store_bytes(&fixture) == before, "a refusal writes nothing");
    };
    refused_further(&nexus, "flow");
    let communication = mcp_server(
        "communication",
        "/opt/communication/bin/communication-mcp",
        &[],
        &[],
    );
    configures(
        &nexus,
        ConfigurationChange::McpServer(communication.clone()),
    );

    let renamed = McpServerName("flowNexus".into());
    configures(
        &nexus,
        ConfigurationChange::FlowMcpServerName(renamed.clone()),
    );
    assert_eq!(
        snapshot(&nexus).configured_flow_mcp_server_name,
        meta_signal_flow::ConfiguredFlowMcpServerName(renamed.clone())
    );
    assert_eq!(launched_name(&nexus), renamed);
    // The configured name is guarded now, and `flow` is free.
    refused_further(&nexus, "flowNexus");
    let named_flow = mcp_server("flow", "/opt/other/bin/flow-like-mcp", &[], &[]);
    configures(&nexus, ConfigurationChange::McpServer(named_flow.clone()));

    // An empty name, or one a further server holds, is refused.
    let held = snapshot(&nexus);
    let held_bytes = store_bytes(&fixture);
    for (name, fault) in [
        ("", FlowMcpServerNameFault::Empty),
        ("communication", FlowMcpServerNameFault::HeldByFurtherServer),
        ("flow", FlowMcpServerNameFault::HeldByFurtherServer),
    ] {
        assert_eq!(
            configure(
                &nexus,
                ConfigurationChange::FlowMcpServerName(McpServerName(name.into()))
            ),
            MetaResponse::ConfigureRefused(ConfigureRefusal::FlowMcpServerNameRefused(fault))
        );
    }
    assert_eq!(snapshot(&nexus), held);
    assert!(
        store_bytes(&fixture) == held_bytes,
        "a refusal writes nothing"
    );
    assert_eq!(launched_name(&nexus), renamed);

    // The declaration is the Memory's, across a restart.
    configures_nothing(
        &fixture,
        &nexus,
        ConfigurationChange::FlowMcpServerName(renamed.clone()),
    );
    drop(nexus);
    let reopened = fixture.open();
    assert_eq!(snapshot(&reopened), held);
    assert_eq!(launched_name(&reopened), renamed);
    drop(reopened);

    // A store opened for configuration only guards the name the same way.
    let configuration =
        ConfigurationOnlyStore::open(fixture.path()).expect("the configuration store opens");
    assert!(matches!(
        configuration.configure_change(ConfigurationChange::McpServer(mcp_server(
            "flowNexus",
            "/opt/other/bin/mcp",
            &[],
            &[]
        ))),
        Err(crate::store::StoreError::ConfigureRefused(
            ConfigureRefusal::McpServerRefused(McpServerFault::NameIsFlows)
        ))
    ));
    assert!(matches!(
        configuration.configure_change(ConfigurationChange::FlowMcpServerName(McpServerName(
            "communication".into()
        ))),
        Err(crate::store::StoreError::ConfigureRefused(
            ConfigureRefusal::FlowMcpServerNameRefused(FlowMcpServerNameFault::HeldByFurtherServer)
        ))
    ));
    assert_eq!(
        configuration
            .configure_change(ConfigurationChange::FlowMcpServerName(McpServerName(
                "flowMcp".into()
            )))
            .expect("the configuration store declares it"),
        crate::store::ConfigurationCommit::Written
    );
    drop(configuration);
    assert_eq!(
        launched_name(&fixture.open()),
        McpServerName("flowMcp".into())
    );
}

/// The renamed Flow MCP server is the key rendered for Codex, and a fixed
/// pair keeps its own stable names whatever the configured name is.
#[test]
fn a_renamed_flow_mcp_server_is_the_rendered_codex_key_and_a_fixed_pair_keeps_its_names() {
    use crate::socket_link::{
        DeclaresCodexStartConfig, LaunchSockets, LinksOrdinarySocket, NamesFixtureFixedMcpPair,
    };
    use crate::store::socket_links::ConfiguresSocketLinks;
    use meta_signal_flow::McpServerName;
    let fixture = ConfiguredStore::new();
    let nexus = fixture.open();
    configures(
        &nexus,
        ConfigurationChange::FlowMcpServerName(McpServerName("toolbox".into())),
    );
    configures(
        &nexus,
        ConfigurationChange::McpServer(mcp_server("occupied", "/opt/occupied", &[], &[])),
    );
    let root = tempfile::tempdir().unwrap();
    let mut links = LaunchSockets {
        directory: Some(root.path().to_owned()),
        mcp: Some(root.path().join("flow-mcp")),
        ..nexus
            .store
            .launch_sockets()
            .expect("the launch sockets read")
    };
    let binding = links.prepare_codex_binding().unwrap().unwrap();
    let rendered = links.codex_start_config(Some(&binding)).unwrap().0;
    assert_eq!(
        rendered["mcp_servers.toolbox"]["command"],
        root.path().join("flow-mcp").to_str().unwrap()
    );
    assert!(!rendered.contains_key("mcp_servers.flow"));
    assert!(rendered.contains_key("mcp_servers.occupied"));

    links.fixed_mcp = Some(root.path().fixed_mcp_fixture());
    let binding = links.prepare_codex_binding().unwrap().unwrap();
    let rendered = links.codex_start_config(Some(&binding)).unwrap().0;
    assert!(!rendered.contains_key("mcp_servers.toolbox"));
    assert_eq!(
        rendered["mcp_servers.flow"]["args"][0],
        root.path().join("current.sock").to_str().unwrap()
    );
    assert_eq!(
        rendered["mcp_servers.flow-next"]["args"][0],
        root.path().join("next.sock").to_str().unwrap()
    );
}

/// A commit anywhere in the store, landing while the configuration is read
/// table by table, never refuses the read: it is read again, in one view.
#[test]
fn a_configuration_snapshot_read_under_concurrent_commits_is_never_refused() {
    use crate::store::metaflow::SeedsMetaflow;
    use std::sync::atomic::{AtomicBool, Ordering};
    let fixture = ConfiguredStore::new();
    let nexus = fixture.open();
    let store = nexus.store.clone();
    let stop = std::sync::Arc::new(AtomicBool::new(false));
    let writer = {
        let (store, stop) = (store.clone(), stop.clone());
        std::thread::spawn(move || {
            let mut written = 0u64;
            while !stop.load(Ordering::Acquire) {
                store.seed_metaflow(flow_ethos::Metaflow {
                    faculty: format!("busy{}FieldSol", written % 8).fixture_faculty(),
                    state: flow_ethos::State::Asleep,
                    past: flow_ethos::Past(vec![]),
                    queue: flow_ethos::Queue(vec![]),
                });
                written += 1;
            }
            written
        })
    };
    for _ in 0..200 {
        assert!(store.configuration_snapshot().unwrap().is_some());
    }
    stop.store(true, Ordering::Release);
    assert!(writer.join().unwrap() > 0);
}
