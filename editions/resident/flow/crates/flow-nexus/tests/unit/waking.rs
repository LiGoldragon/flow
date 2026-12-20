//! Live drains, continuity, and recovery under the fixture Herdr. Admitted
//! work stays durable until native history receipts it; a down address is
//! never started by that work.

use super::{ControlsHerdrSnapshot, NexusFixture, PromptFixture};
use crate::codex::FixturesCodexEndpoints;
use crate::composition::ComposesLaunch;
use crate::fixture_executable::{FixtureExecutable, InstallsScript};
use crate::generated::operation::{Operation, Outcome};
use crate::harness_reset::ProvesPreviousSeatExit;
use crate::herdr::launch::ChecksComposedLaunch;
use crate::herdr::reservation::ChoosesNativeSession;
use crate::live::HoldsLiveValue;
use crate::performing::Performs;
use crate::reporting::RecordsReports;
use crate::store::ManagesMetaflowState;
use crate::store::context::RecordsContextSize;
use crate::store::current_seat::RecordsCurrentSeats;
use crate::store::delivery_record_key::KeysDeliveryRecord;
use crate::store::logical_delivery::{RecordsLogicalDeliveries, RecordsQueueWrites};
use crate::store::metaflow::{SeedsMetaflow, SleepsMetaflows};
use crate::store::{
    OpensFlowStore, ReadsFlowRows, RecordsFlowLifecycle, RecordsNativeLaunchBinding,
    RecordsNativeLaunchIntent, RegistersFlowIdentity, ReservesLaunchAttempt,
};
use crate::title::ReadsNativeTitle;
use crate::waking::{
    AtStop, HoldsWakingMetaflows, IdentifiesWakingLease, KeptAtStop, PerformsWakeAndDrain,
    SleepsAndWakesSeats,
};
use flow_ethos::Metaflow;
use flow_ethos::{Delivery, State};
use signal_flow::{
    Address, Aspect, EndpointSelection, FlowLifecycle, FlowNode, FlowOrigin, HarnessKind,
    HerdrRoute, HerdrRouteSelection, LaunchProfile, Message, Model, NativeLaunchBinding,
    NativeLaunchIntent, Origin, QueueEntry, Request, SentBy,
};
use std::fs;

pub(super) fn address(model: Model) -> Address {
    Address {
        aspect: Aspect::Mind,
        topic: flow_ethos::Topic("flow".into()),
        model,
    }
}

pub(super) fn metaflow(
    model: Model,
    state: State,
    past: Vec<&str>,
    queue: Vec<Request>,
) -> Metaflow {
    Metaflow {
        address: address(model),
        state,
        past: flow_ethos::Past(
            past.into_iter()
                .map(|flow| flow_ethos::FlowId(flow.into()))
                .collect(),
        ),
        queue: flow_ethos::Queue(queue.unsent()),
    }
}

/// A request as it is queued with no sender kept: what seeding a queue in
/// these tests stands for, and what a request queued before Flow kept
/// senders reads as.
trait Unsent {
    type Queued;
    fn unsent(self) -> Self::Queued;
}

impl Unsent for Request {
    type Queued = QueueEntry;
    fn unsent(self) -> QueueEntry {
        use sha2::Digest;
        let digest = sha2::Sha256::digest(format!("{self:?}").as_bytes());
        QueueEntry {
            request_id: flow_ethos::RequestId(format!("{digest:x}")[..4].into()),
            delivery_id: flow_ethos::DeliveryId(i64::from(u32::from_be_bytes([
                digest[0], digest[1], digest[2], digest[3],
            ]))),
            sent_by: SentBy::Unknown,
            delivery: flow_ethos::Delivery::Wake,
            message: Message::MiddleAbrupt(self),
        }
    }
}

impl Unsent for Vec<Request> {
    type Queued = Vec<QueueEntry>;
    fn unsent(self) -> Vec<QueueEntry> {
        let mut ids = std::collections::HashSet::new();
        self.into_iter()
            .enumerate()
            .map(|(index, request)| {
                let mut entry = request.unsent();
                if !ids.insert(entry.delivery_id) {
                    entry.delivery_id.0 += (index as i64 + 1) << 32;
                    ids.insert(entry.delivery_id);
                    use sha2::Digest;
                    entry.request_id = flow_ethos::RequestId(
                        format!(
                            "{:x}",
                            sha2::Sha256::digest(entry.delivery_id.0.to_be_bytes())
                        )[..4]
                            .into(),
                    );
                }
                entry
            })
            .collect()
    }
}

/// Declares the metaflow at `address` Maintained: it always has a flow, and
/// an idle seat keeps its harness.
pub(super) fn maintain(fixture: &NexusFixture, address: Address) {
    maintain_at_root(fixture, address, None, true);
}

pub(super) fn maintain_without_prompt(fixture: &NexusFixture, address: Address) {
    maintain_at_root(fixture, address, None, false);
}

fn maintain_at_root(
    fixture: &NexusFixture,
    address: Address,
    root_option: Option<meta_signal_flow::Root>,
    with_prompt: bool,
) {
    let declarations = vec![meta_signal_flow::ConfigureMetaflow {
        faculty: address.fixture_faculty(),
        effort: meta_signal_flow::Effort::Default,
        leave_outs: signal_flow::LeaveOuts(Vec::new()),
        root_option,
        address,
        system_modules: signal_flow::SystemModules(vec![
            signal_flow::ModuleIdentity("spirit:core:0".into()),
            signal_flow::ModuleIdentity("intent:flow:0".into()),
        ]),
        prompt_modules: signal_flow::PromptModules(
            with_prompt
                .then(|| signal_flow::ModuleIdentity("knowledge:main-flow:0".into()))
                .into_iter()
                .collect(),
        ),
        flow_kind: signal_flow::FlowKind::Regular,
        tool_set: signal_flow::ToolSet::Default,
        continuity: meta_signal_flow::Continuity::Maintained,
        refresh_mode: meta_signal_flow::RefreshMode::Automatic,
        purpose: meta_signal_flow::Purpose(String::new()),
        records: meta_signal_flow::Records(vec![]),
    }];
    fixture
        .nexus
        .store
        .configure_change(declarations.fixture_domains())
        .expect("fixture names are registered");
    fixture
        .nexus
        .store
        .configure_change(meta_signal_flow::ConfigurationChange::Metaflows(
            declarations,
        ))
        .expect("metaflow declared Maintained");
}

/// Declares the permaflow at `address` OneShot with the fixture's modules,
/// beside every other declaration.
pub(super) fn declare_on_demand(fixture: &NexusFixture, address: Address) {
    let declaration = meta_signal_flow::ConfigureMetaflow {
        faculty: address.fixture_faculty(),
        effort: meta_signal_flow::Effort::Default,
        leave_outs: signal_flow::LeaveOuts(Vec::new()),
        root_option: None,
        address,
        system_modules: signal_flow::SystemModules(vec![
            signal_flow::ModuleIdentity("spirit:core:0".into()),
            signal_flow::ModuleIdentity("intent:flow:0".into()),
        ]),
        prompt_modules: signal_flow::PromptModules(vec![signal_flow::ModuleIdentity(
            "knowledge:main-flow:0".into(),
        )]),
        flow_kind: signal_flow::FlowKind::Regular,
        tool_set: signal_flow::ToolSet::Default,
        continuity: meta_signal_flow::Continuity::OneShot,
        refresh_mode: meta_signal_flow::RefreshMode::Automatic,
        purpose: meta_signal_flow::Purpose(String::new()),
        records: meta_signal_flow::Records(vec![]),
    };
    fixture
        .nexus
        .store
        .configure_change(std::slice::from_ref(&declaration).fixture_domains())
        .expect("fixture names are registered");
    fixture
        .nexus
        .store
        .configure_change(meta_signal_flow::ConfigurationChange::PermaflowAtAddress(
            declaration,
        ))
        .expect("the permaflow is declared");
}

/// Declares the permaflow a launch of record started, OneShot, with the
/// modules, kind and tools that launch named, beside every other
/// declaration: a wake composes its fresh flow from a declaration alone.
pub(super) fn declare_launched(fixture: &NexusFixture, profile: &LaunchProfile) {
    use crate::store::metaflow_declaration::ReadsMetaflowDeclarations;
    if matches!(
        fixture.nexus.store.metaflow_declaration(&profile.address),
        Ok(Some(_))
    ) {
        return;
    }
    let declaration = meta_signal_flow::ConfigureMetaflow {
        faculty: profile.address.fixture_faculty(),
        effort: meta_signal_flow::Effort::Default,
        leave_outs: signal_flow::LeaveOuts(Vec::new()),
        root_option: None,
        address: profile.address.clone(),
        system_modules: profile.system_modules.clone(),
        prompt_modules: profile.prompt_modules.clone(),
        flow_kind: profile.flow_kind.clone(),
        // The launch-of-record fixture preserves the historical
        // explicit empty set required by its stored zero-part intent.
        // Fresh Simplified behavior is exercised with Default; exact
        // explicit Claude denial has separate Start/HarnessReset tests.
        tool_set: if profile.flow_kind == signal_flow::FlowKind::Simplified {
            signal_flow::ToolSet::Default
        } else {
            profile.tool_set.clone()
        },
        continuity: meta_signal_flow::Continuity::OneShot,
        refresh_mode: meta_signal_flow::RefreshMode::Automatic,
        purpose: meta_signal_flow::Purpose(String::new()),
        records: meta_signal_flow::Records(vec![]),
    };
    fixture
        .nexus
        .store
        .configure_change(std::slice::from_ref(&declaration).fixture_domains())
        .expect("fixture names are registered");
    fixture
        .nexus
        .store
        .configure_change(meta_signal_flow::ConfigurationChange::PermaflowAtAddress(
            declaration,
        ))
        .expect("the launched permaflow is declared");
}

pub(super) fn stored(fixture: &NexusFixture, model: Model) -> Metaflow {
    fixture
        .nexus
        .store
        .metaflow(&address(model))
        .expect("metaflow readable")
        .expect("metaflow held")
}

fn closes(fixture: &NexusFixture) -> bool {
    fs::read_to_string(fixture.directory.path().join("herdr-operations.log"))
        .unwrap_or_default()
        .contains("pane close w1:p3")
}

/// A Claude seat `c1a0de` resting in pane w1:p3 of the fixture Herdr, its
/// claim written, its native transcript showing a context of `tokens`, its
/// last turn event its own Stop with nothing in flight.
pub(super) const CLAUDE_SEAT: &str = "c1a0de";
pub(super) const CLAUDE_SESSION: &str = "c1a0de00-0000-4000-8000-000000000001";

pub(super) fn claude_agent(fixture: &NexusFixture) -> serde_json::Value {
    let mut agent = fixture.settled_agent();
    agent["agent"] = serde_json::Value::String("claude".into());
    agent["agent_session"] = serde_json::json!({
        "source":"herdr:claude","agent":"claude","kind":"id","value":CLAUDE_SESSION
    });
    agent
}

/// An agent that reports no native session, as a remote-resumed Codex TUI
/// shows in Herdr.
fn quiet_agent(fixture: &NexusFixture) -> serde_json::Value {
    let mut agent = fixture.settled_agent();
    if let Some(fields) = agent.as_object_mut() {
        fields.remove("agent_session");
    }
    agent
}

pub(super) fn claude_seat(fixture: &NexusFixture, tokens: i64) {
    let mut node = fixture.node();
    node.flow_id = flow_ethos::FlowId(CLAUDE_SEAT.into());
    node.session_id = signal_flow::SessionId(CLAUDE_SESSION.into());
    node.harness_kind = HarnessKind::Claude;
    node.endpoint_selection = EndpointSelection::Unavailable;
    fixture
        .nexus
        .store
        .register_flow(node)
        .expect("Claude seat registered");
    // This fixture represents a confirmed resting seat; its audit Stop below
    // is not a substitute for the observed current record.
    fixture
        .nexus
        .store
        .record_observation(
            CLAUDE_SEAT,
            Some(crate::generated::memory::SeatStanding::Alive(
                crate::generated::memory::SeatActivity::Resting,
            )),
        )
        .unwrap();
    fs::write(
        fixture
            .directory
            .path()
            .join(format!("flows/.{CLAUDE_SEAT}.flow-id")),
        format!(
            "version=1\nharness=claude\nidentity={}\nalias={CLAUDE_SEAT}\nuuid-version=uuid-v4\n",
            CLAUDE_SESSION.replace('-', "")
        ),
    )
    .unwrap();
    let project = fixture
        .directory
        .path()
        .join("native-transcripts/claude/-home-li-primary");
    fs::create_dir_all(&project).unwrap();
    fs::write(
        project.join(format!("{CLAUDE_SESSION}.jsonl")),
        format!(
            "{}\n",
            serde_json::json!({"type":"assistant","message":{"usage":{
                "input_tokens": 3,
                "cache_read_input_tokens": tokens - 13,
                "cache_creation_input_tokens": 10,
                "output_tokens": 50
            }}})
        ),
    )
    .unwrap();
    use crate::store::events::RecordsHarnessEvents;
    fixture
        .nexus
        .store
        .record_event(CLAUDE_SEAT, claude_stop(fixture))
        .expect("the seat's rest recorded");
}

/// The Stop the seat's own hook reports when its turn ends with
/// `background_work` in flight.
pub(super) fn claude_stop_with(
    fixture: &NexusFixture,
    background_work: Vec<signal_flow::BackgroundTask>,
) -> signal_flow::Event {
    signal_flow::Event::Stopped(signal_flow::NativeStop {
        native_session_id_option: Some(signal_flow::NativeSessionId(CLAUDE_SESSION.into())),
        transcript_path_option: Some(signal_flow::TranscriptPath(
            claude_transcript(fixture).to_string_lossy().into_owned(),
        )),
        last_assistant_message_option: signal_flow::LastAssistantMessageOption(None),
        background_work: signal_flow::BackgroundWork(background_work),
    })
}

/// That Stop as the hook sends it: recorded, answered, then acted on.
pub(super) fn report_claude_stop(
    fixture: &NexusFixture,
    background_work: Vec<signal_flow::BackgroundTask>,
) {
    let stop = claude_stop_with(fixture, background_work);
    assert_eq!(
        fixture.nexus.report(signal_flow::Report_Data {
            flow_id: flow_ethos::FlowId(CLAUDE_SEAT.into()),
            process_option: None,
            event: stop.clone(),
        }),
        signal_flow::Output::Reported
    );
    fixture.nexus.after_report(
        &flow_ethos::FlowId(CLAUDE_SEAT.to_owned().to_owned()),
        &stop,
    );
}

/// `flow_id`'s own Stop with nothing in flight, recorded as its last turn
/// event: the flow rests.
pub(super) fn rested_at_stop(fixture: &NexusFixture, flow_id: &str) {
    use crate::generated::memory::{SeatActivity, SeatStanding};
    use crate::seat_observation::ReadsNativeStanding;
    use crate::waking::ReadsClaudeDelivery;
    let node = fixture.nexus.store.flow_node(flow_id).unwrap().unwrap();
    let transcript = fixture
        .nexus
        .claude_transcript(&node)
        .expect("the flow's transcript");
    // This test process stands in for the foreground native process, using
    // its actual birth and the registered session's already-ended transcript.
    let pid = std::process::id();
    let stat = fs::read_to_string("/proc/self/stat").unwrap();
    let birth = stat
        .rsplit_once(") ")
        .unwrap()
        .1
        .split_whitespace()
        .nth(19)
        .unwrap();
    let registry = &fixture.nexus.herdr.claude_sessions.directory;
    assert!(registry.starts_with(fixture.directory.path()));
    fs::create_dir_all(registry).unwrap();
    fs::write(
        registry.join(format!("{pid}.json")),
        serde_json::json!({"sessionId":node.session_id.0,"pid":pid,"procStart":birth}).to_string(),
    )
    .unwrap();
    let standing = fixture.nexus.read_native_standing(&node);
    assert_eq!(standing, Some(SeatStanding::Alive(SeatActivity::Resting)));
    fixture
        .nexus
        .store
        .record_observation(flow_id, standing)
        .unwrap();
    assert_eq!(
        fixture.nexus.report(signal_flow::Report_Data {
            flow_id: node.flow_id,
            process_option: None,
            event: signal_flow::Event::Stopped(signal_flow::NativeStop {
                native_session_id_option: Some(signal_flow::NativeSessionId(node.session_id.0)),
                transcript_path_option: Some(signal_flow::TranscriptPath(
                    transcript.to_string_lossy().into_owned()
                )),
                last_assistant_message_option: signal_flow::LastAssistantMessageOption(None),
                background_work: signal_flow::BackgroundWork(vec![])
            })
        }),
        signal_flow::Output::Reported
    );
}

/// The seat's own session took a prompt after its last Stop.
pub(super) fn claude_prompt_taken(fixture: &NexusFixture) {
    use crate::generated::memory::{SeatActivity, SeatStanding};
    use crate::store::current_seat::SeatDecision;
    assert_eq!(
        fixture.nexus.report(signal_flow::Report_Data {
            flow_id: flow_ethos::FlowId(CLAUDE_SEAT.into()),
            process_option: None,
            event: signal_flow::Event::PromptSubmitted(signal_flow::NativePrompt {
                native_session_id_option: Some(signal_flow::NativeSessionId(CLAUDE_SESSION.into())),
                prompt_id_option: None,
                prompt_sha256: signal_flow::PromptSha256("0".repeat(64))
            })
        }),
        signal_flow::Output::Reported
    );
    assert!(matches!(
        fixture.nexus.store.seat_decision(CLAUDE_SEAT).unwrap(),
        SeatDecision::Observed(SeatStanding::Alive(SeatActivity::Working))
    ));
}

/// One task in flight, as Claude Code names it in a Stop.
pub(super) fn background_task(
    id: &str,
    kind: signal_flow::BackgroundTaskKind,
) -> signal_flow::BackgroundTask {
    signal_flow::BackgroundTask {
        background_task_id: signal_flow::BackgroundTaskId(id.into()),
        background_task_kind: kind,
        background_task_status: signal_flow::BackgroundTaskStatus("running".into()),
        description: signal_flow::Description(format!("task {id}")),
    }
}

/// The seat's own Claude transcript.
pub(super) fn claude_transcript(fixture: &NexusFixture) -> std::path::PathBuf {
    fixture
        .directory
        .path()
        .join("native-transcripts/claude/-home-li-primary")
        .join(format!("{CLAUDE_SESSION}.jsonl"))
}

/// The Stop the seat's own hook reports: its registered session and that
/// session's transcript.
pub(super) fn claude_stop(fixture: &NexusFixture) -> signal_flow::Event {
    signal_flow::Event::Stopped(signal_flow::NativeStop {
        native_session_id_option: Some(signal_flow::NativeSessionId(CLAUDE_SESSION.into())),
        transcript_path_option: Some(signal_flow::TranscriptPath(
            claude_transcript(fixture).to_string_lossy().into_owned(),
        )),
        last_assistant_message_option: signal_flow::LastAssistantMessageOption(None),
        background_work: signal_flow::BackgroundWork(vec![]),
    })
}

/// An idle Maintained Claude flow of any model keeps its pane and stays
/// Awake: its Stop writes its context size and, with nothing queued, leaves
/// the seat as it is.
#[test]
fn an_idle_maintained_claude_flow_keeps_its_pane_and_stays_awake() {
    use crate::store::NamesLiveFlow;
    for model in [Model::Astra, Model::Sol, Model::Luna] {
        let fixture = NexusFixture::new();
        fixture.accept_pane_operations(
            vec![claude_agent(&fixture)],
            PromptFixture::Prompted("w1:p3"),
        );
        claude_seat(&fixture, 151_000);
        fixture.nexus.store.seed_metaflow(metaflow(
            model.clone(),
            State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into())),
            vec![],
            vec![],
        ));
        maintain(&fixture, address(model.clone()));

        fixture.nexus.after_report(
            &flow_ethos::FlowId(CLAUDE_SEAT.to_owned().to_owned()),
            &claude_stop(&fixture),
        );
        assert_eq!(fixture.nexus.settle_stopped(CLAUDE_SEAT), AtStop::Idle);

        assert_eq!(
            fixture.nexus.store.context_size(CLAUDE_SEAT).unwrap(),
            Some(151_000),
            "the context size is written at the Stop"
        );
        assert!(!closes(&fixture), "{model:?}: the idle seat keeps its pane");
        let kept = stored(&fixture, model.clone());
        assert_eq!(
            kept.state,
            State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into()))
        );
        assert!(kept.past.0.is_empty());
        let node = fixture
            .nexus
            .store
            .flow_node(CLAUDE_SEAT)
            .unwrap()
            .expect("flow row kept");
        assert!(node.flow_lifecycle.is_live(), "{:?}", node.flow_lifecycle);
    }
}

/// An idle Maintained Codex flow keeps its pane and stays Awake: its thread
/// coming to rest with nothing queued settles nothing, and a turn end read
/// then leaves the seat as it is.
#[test]
fn an_idle_maintained_codex_flow_keeps_its_pane_and_stays_awake() {
    let fixture = NexusFixture::new();
    fixture.accept_pane_operations(
        vec![fixture.settled_agent()],
        PromptFixture::Prompted("w1:p3"),
    );
    fixture.register_with(FlowLifecycle::Active);
    fixture.nexus.store.seed_metaflow(metaflow(
        Model::Sol,
        State::Awake(flow_ethos::FlowId("908786".into())),
        vec![],
        vec![],
    ));
    maintain(&fixture, address(Model::Sol));
    assert_eq!(
        fixture.nexus.settle_stopped("908786"),
        AtStop::Kept(KeptAtStop::InTurn)
    );

    // Test 5: the thread's coming to rest settles the seat itself, once,
    // and a Maintained seat with nothing queued stays Idle.
    let thread = fixture.node().session_id;
    assert_eq!(family(&fixture, &thread.0, Resting), Some(AtStop::Idle));
    assert!(!closes(&fixture), "the idle seat keeps its pane");
    let kept = stored(&fixture, Model::Sol);
    assert_eq!(
        kept.state,
        State::Awake(flow_ethos::FlowId("908786".into()))
    );
    assert!(kept.past.0.is_empty());
    let node = fixture
        .nexus
        .store
        .flow_node("908786")
        .unwrap()
        .expect("flow row kept");
    assert_eq!(node.flow_lifecycle, FlowLifecycle::Active);
}

/// An idle OneShot Claude flow, its turn ended with nothing queued, sleeps:
/// its harness is closed, its flow recorded Stopped and its metaflow Asleep
/// with the flow in Past, its Address and the flow's row and transcript
/// kept.
#[test]
fn an_idle_on_demand_claude_flow_closes_its_harness_and_keeps_its_address() {
    let fixture = NexusFixture::new();
    fixture.accept_pane_operations(
        vec![claude_agent(&fixture)],
        PromptFixture::Prompted("w1:p3"),
    );
    claude_seat(&fixture, 40_000);
    append_main_rows(&fixture, &[end_turn("last-turn")]);
    super::refresh_and_compaction::declare_seat(
        &fixture,
        meta_signal_flow::Continuity::OneShot,
        vec!["spirit:core:0".into(), "intent:flow:0".into()],
    );
    fixture.nexus.store.seed_metaflow(metaflow(
        Model::Sol,
        State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into())),
        vec![],
        vec![],
    ));

    assert_eq!(
        fixture.nexus.settle_stopped(CLAUDE_SEAT),
        AtStop::Slept(address(Model::Sol))
    );
    assert!(closes(&fixture), "the idle seat's harness is closed");
    assert!(fixture.typed().is_none(), "nothing is typed");
    let slept = stored(&fixture, Model::Sol);
    assert_eq!(slept.state, State::Asleep);
    assert_eq!(
        slept.past,
        flow_ethos::Past(vec![flow_ethos::FlowId(CLAUDE_SEAT.to_owned())])
    );
    let node = fixture
        .nexus
        .store
        .flow_node(CLAUDE_SEAT)
        .unwrap()
        .expect("the flow's row is kept");
    assert_eq!(node.flow_lifecycle, FlowLifecycle::Stopped);
    assert_eq!(
        node.session_id.0, CLAUDE_SESSION,
        "its transcript stays named"
    );
    assert!(claude_transcript(&fixture).exists(), "its transcript stays");
}

/// An idle OneShot Codex flow sleeps once its app-server shows its thread
/// resting with nothing queued.
#[test]
fn an_idle_on_demand_codex_flow_closes_its_harness() {
    let fixture = NexusFixture::new();
    fixture.accept_pane_operations(
        vec![fixture.settled_agent()],
        PromptFixture::Prompted("w1:p3"),
    );
    fixture.register_with(FlowLifecycle::Active);
    super::refresh_and_compaction::declare_seat(
        &fixture,
        meta_signal_flow::Continuity::OneShot,
        vec!["spirit:core:0".into(), "intent:flow:0".into()],
    );
    fixture.nexus.store.seed_metaflow(metaflow(
        Model::Sol,
        State::Awake(flow_ethos::FlowId("908786".into())),
        vec![],
        vec![],
    ));
    // Test 4: the thread's rest settles the seat itself; it sleeps.
    let thread = fixture.node().session_id;
    assert_eq!(
        family(&fixture, &thread.0, Resting),
        Some(AtStop::Slept(address(Model::Sol)))
    );
    assert!(closes(&fixture), "the idle seat's harness is closed");
    let slept = stored(&fixture, Model::Sol);
    assert_eq!(slept.state, State::Asleep);
    assert_eq!(
        slept.past,
        flow_ethos::Past(vec![flow_ethos::FlowId("908786".to_owned())])
    );
}

/// An Order queued for an idle Awake Claude flow is handed into its live
/// pane at once: no Stop is awaited, no pane is opened, and the metaflow
/// stays Awake as the same flow.
#[test]
fn a_request_to_an_idle_awake_claude_flow_is_delivered_into_its_pane() {
    let fixture = NexusFixture::new();
    fixture.accept_pane_operations(
        vec![claude_agent(&fixture)],
        PromptFixture::Prompted("w1:p3"),
    );
    claude_seat(&fixture, 40_000);
    append_main_rows(&fixture, &[end_turn("idle-turn")]);
    fixture.nexus.store.seed_metaflow(metaflow(
        Model::Sol,
        State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into())),
        vec![],
        vec![],
    ));
    maintain(&fixture, address(Model::Sol));
    assert_eq!(fixture.nexus.settle_stopped(CLAUDE_SEAT), AtStop::Idle);
    assert!(fixture.typed().is_none(), "nothing typed while idle");

    let mut idle = stored(&fixture, Model::Sol);
    idle.queue
        .0
        .push(Request::Order("Read the new ruling.".into()).unsent());
    fixture.nexus.store.seed_metaflow(idle);
    fixture.nexus.wake_due(address(Model::Sol));

    let typed = fixture.typed().expect("typed into the live pane");
    assert!(typed.contains("Read the new ruling."), "{typed}");
    assert!(!closes(&fixture));
    assert_eq!(
        stored(&fixture, Model::Sol).state,
        State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into())),
        "the same flow, still Awake"
    );
}

/// A Maintained Claude seat Awake at the Sol Address, and a caller bound in
/// pane-1 to send it work. Returns the caller, killed on drop, and its
/// process.
pub(super) fn soft_recipient(
    fixture: &NexusFixture,
    resting: bool,
) -> (super::MarkedProcess, signal_flow::Process) {
    use crate::store::{FlowStore, ReadsFlowMemory};
    super::bind_existing_caller(fixture, "a001", "pane-1");
    claude_seat(fixture, 40_000);
    fixture.nexus.store.seed_metaflow(metaflow(
        Model::Sol,
        State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into())),
        vec![],
        vec![],
    ));
    maintain(fixture, address(Model::Sol));
    soft_recipient_shows(fixture, resting);
    let caller = super::MarkedProcess::spawn("sleep", &["30"], "pane-1");
    let peer = FlowStore::process_identity_for_pid(caller.0.id()).unwrap();
    (caller, peer)
}

/// Shows the seat in its turn, Herdr showing it Working, its transcript
/// recording no end of its main turn and its last report Working, or
/// resting, its transcript recording that end, Herdr showing it Idle and its
/// last report Idle.
pub(super) fn soft_recipient_shows(fixture: &NexusFixture, resting: bool) {
    if resting {
        append_main_rows(fixture, &[end_turn("turn-ended")]);
    }
    let seat = if resting {
        claude_agent(fixture)
    } else {
        working_claude_agent(fixture)
    };
    fixture.accept_pane_operations(
        vec![super::codex_agent_in("pane-1", "terminal-pane-1"), seat],
        PromptFixture::Prompted("w1:p3"),
    );
    // Feed the real Claude reporting boundary. report_event alone is
    // audit-only for Claude; it is not the writer of the current row.
    let event = if resting {
        claude_stop(fixture)
    } else {
        signal_flow::Event::PromptSubmitted(signal_flow::NativePrompt {
            native_session_id_option: Some(signal_flow::NativeSessionId(CLAUDE_SESSION.into())),
            prompt_id_option: None,
            prompt_sha256: signal_flow::PromptSha256("0".repeat(64)),
        })
    };
    assert_eq!(
        fixture.nexus.report(signal_flow::Report_Data {
            flow_id: flow_ethos::FlowId(CLAUDE_SEAT.into()),
            process_option: None,
            event
        }),
        signal_flow::Output::Reported
    );
    use crate::generated::memory::{SeatActivity, SeatStanding};
    use crate::store::current_seat::SeatDecision;
    assert!(
        matches!(fixture.nexus.store.seat_decision(CLAUDE_SEAT).unwrap(),SeatDecision::Observed(SeatStanding::Alive(activity)) if (activity==SeatActivity::Resting)==resting)
    );
}

/// Sends `body` Soft from `peer` to the seat as a flow's own Send is
/// answered: a request left pending is scheduled again once answered.
pub(super) fn send_soft(
    fixture: &NexusFixture,
    peer: &signal_flow::Process,
    body: &str,
) -> signal_flow::Output {
    use crate::sending::SendsRequests;
    let answer = fixture.nexus.send_request(
        signal_flow::SendRequest {
            address: address(Model::Sol),
            sendable_message: super::sendable_message(Message::Soft(Request::Order(body.into()))),
        },
        Some(peer),
    );
    if let Some(pending) = answer.pending {
        fixture.nexus.wake_due(pending.address);
    }
    answer.response
}

/// A Soft request to a seat in its turn is held in its queue, and the
/// seat's Stop, its idle event, hands it over.
#[test]
fn a_held_soft_is_delivered_at_its_recipients_idle_event() {
    let fixture = NexusFixture::new();
    let (_caller, peer) = soft_recipient(&fixture, false);
    let response = send_soft(&fixture, &peer, "Read the ruling when you rest.");
    assert!(
        matches!(&response, signal_flow::Output::SendAccepted(accepted) if accepted.visible_delivery_state == signal_flow::VisibleDeliveryState::Queued),
        "{response:?}"
    );
    assert!(fixture.typed().is_none(), "nothing typed during the turn");
    assert_eq!(stored(&fixture, Model::Sol).queue.0.len(), 1, "held");

    soft_recipient_shows(&fixture, true);
    fixture.nexus.after_report(
        &flow_ethos::FlowId(CLAUDE_SEAT.to_owned().to_owned()),
        &claude_stop(&fixture),
    );

    let typed = fixture.typed().expect("typed at the Stop");
    assert!(typed.contains("Read the ruling when you rest."), "{typed}");
    assert!(stored(&fixture, Model::Sol).queue.0.is_empty());
    assert_eq!(
        stored(&fixture, Model::Sol).state,
        State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into()))
    );
}

#[test]
fn a_refused_claude_drain_is_retried_at_the_next_stop_of_its_session() {
    let fixture = NexusFixture::new();
    let (_caller, peer) = soft_recipient(&fixture, false);
    for body in ["Oldest retained.", "Next retained."] {
        assert!(matches!(
            send_soft(&fixture, &peer, body),
            signal_flow::Output::SendAccepted(accepted) if accepted.visible_delivery_state == signal_flow::VisibleDeliveryState::Queued
        ));
    }
    let signal_flow::Event::Stopped(stop) = claude_stop(&fixture) else {
        unreachable!("fixture is a Stop");
    };
    let session = stop.native_session_id_option.as_ref().unwrap();
    assert!(matches!(
        fixture.nexus.settle_native_rest(CLAUDE_SEAT, &session.0),
        AtStop::Kept(KeptAtStop::InTurn)
    ));
    assert!(fixture.typed().is_none());
    let retained = stored(&fixture, Model::Sol).queue.0;
    assert_eq!(retained.len(), 2);

    // The later native evidence is ready. A different session's rest can
    // neither consume the retained queue nor start a replacement.
    append_main_rows(&fixture, &[end_turn("rest-after-refusal")]);
    fixture.accept_pane_operations(
        vec![claude_agent(&fixture)],
        PromptFixture::Prompted("w1:p3"),
    );
    assert_eq!(
        fixture
            .nexus
            .settle_native_rest(CLAUDE_SEAT, "another-session"),
        AtStop::Kept(KeptAtStop::OtherSession)
    );
    assert_eq!(stored(&fixture, Model::Sol).queue.0, retained);
    assert!(fixture.typed().is_none());

    assert_eq!(
        fixture.nexus.report(signal_flow::Report_Data {
            flow_id: flow_ethos::FlowId(CLAUDE_SEAT.into()),
            process_option: None,
            event: signal_flow::Event::Stopped(stop.clone()),
        }),
        signal_flow::Output::Reported
    );
    fixture.nexus.after_report(
        &flow_ethos::FlowId(CLAUDE_SEAT.into()),
        &signal_flow::Event::Stopped(stop),
    );
    let payload = fixture.typed().expect("next bound Stop drains the queue");
    for entry in &retained {
        assert!(payload.contains(&entry.request_id.0));
    }
    assert!(payload.find("Oldest retained.").unwrap() < payload.find("Next retained.").unwrap());
    assert!(stored(&fixture, Model::Sol).queue.0.is_empty());
}

/// Several Soft requests held during one turn are handed over together at
/// its one idle event, oldest first.
#[test]
fn several_held_soft_messages_are_delivered_in_order_at_one_idle_event() {
    let fixture = NexusFixture::new();
    let (_caller, peer) = soft_recipient(&fixture, false);
    for body in ["First held.", "Second held.", "Third held."] {
        let response = send_soft(&fixture, &peer, body);
        assert!(
            matches!(&response, signal_flow::Output::SendAccepted(accepted) if accepted.visible_delivery_state == signal_flow::VisibleDeliveryState::Queued),
            "{response:?}"
        );
    }
    assert!(fixture.typed().is_none(), "nothing typed during the turn");
    assert_eq!(stored(&fixture, Model::Sol).queue.0.len(), 3, "all held");

    soft_recipient_shows(&fixture, true);
    fixture.nexus.after_report(
        &flow_ethos::FlowId(CLAUDE_SEAT.to_owned().to_owned()),
        &claude_stop(&fixture),
    );

    let typed = fixture.typed().expect("typed at the Stop");
    let at = |body: &str| {
        typed
            .find(body)
            .unwrap_or_else(|| panic!("{body}: {typed}"))
    };
    assert!(
        at("First held.") < at("Second held.") && at("Second held.") < at("Third held."),
        "oldest first: {typed}"
    );
    assert_eq!(
        super::prompts(&fixture.directory.path().join("herdr-operations.log")).len(),
        1,
        "one idle event, one hand-over"
    );
    assert!(stored(&fixture, Model::Sol).queue.0.is_empty());
}

/// A hand-over types every queued message as its own NativeInput under
/// its own sender: a Task from one flow, the reminder Flow raised for it
/// and a Done from another flow reach the pane as one top-level vector,
/// oldest first, each naming who sent it, none folded into another's
/// Notice. What is typed is exactly the text whose receipt settles them.
#[test]
fn an_abrupt_cohort_is_typed_as_one_vector_each_input_naming_its_sender() {
    use datom_codec::{Actualizing, Potential};
    let fixture = NexusFixture::new();
    fixture.accept_pane_operations(
        vec![claude_agent(&fixture)],
        PromptFixture::Prompted("w1:p3"),
    );
    claude_seat(&fixture, 40_000);
    append_main_rows(&fixture, &[end_turn("idle-turn")]);
    fixture.nexus.store.seed_metaflow(metaflow(
        Model::Sol,
        State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into())),
        vec![],
        vec![],
    ));
    maintain(&fixture, address(Model::Sol));
    assert_eq!(fixture.nexus.settle_stopped(CLAUDE_SEAT), AtStop::Idle);

    let from = |aspect: Aspect, model: Model| {
        SentBy::Sender(Address {
            aspect,
            topic: flow_ethos::Topic("flow".into()),
            model,
        })
    };
    let task = QueueEntry {
        delivery_id: flow_ethos::DeliveryId(1),
        request_id: flow_ethos::RequestId("t001".into()),
        sent_by: from(Aspect::Psyche, Model::Astra),
        delivery: flow_ethos::Delivery::Wake,
        message: Message::MiddleAbrupt(Request::Task(flow_ethos::AnswerableTask {
            minutes: flow_ethos::Minutes(30),
            string: "Draft the proposal.".into(),
        })),
    };
    let reminder = QueueEntry {
        delivery_id: flow_ethos::DeliveryId(2),
        request_id: flow_ethos::RequestId("t002".into()),
        sent_by: SentBy::Flow,
        delivery: flow_ethos::Delivery::Wake,
        message: Message::Soft(Request::Reminder(flow_ethos::Reminder_Data {
            request_id: flow_ethos::RequestId("t001".into()),
            string: "The task to Mind flow Sol has no Done after 30 minutes.".into(),
        })),
    };
    let done = QueueEntry {
        delivery_id: flow_ethos::DeliveryId(3),
        request_id: flow_ethos::RequestId("t003".into()),
        sent_by: from(Aspect::Mind, Model::Sol),
        delivery: flow_ethos::Delivery::Wake,
        message: Message::Soft(Request::Done(flow_ethos::DonePayload::Historical(
            flow_ethos::Historical_Data {
                delivery_id: flow_ethos::DeliveryId(0),
                string: "Proposal drafted.".into(),
            },
        ))),
    };
    let cohort = vec![task, reminder, done];
    let mut idle = stored(&fixture, Model::Sol);
    idle.queue = flow_ethos::Queue(cohort.clone());
    fixture.nexus.store.seed_metaflow(idle);
    fixture.nexus.wake_due(address(Model::Sol));

    let typed = fixture.typed().expect("typed into the live pane");
    let mut budget = datom_codec::Budget {
        remaining: 65536,
        reader: protos::ReaderBudget::try_from(65536).expect("a constant reader budget"),
        depth: 0,
        maximum_depth: 1024,
    };
    let inputs = Potential::<Vec<signal_flow::Reading>>::from(typed.clone())
        .actualize(&mut budget)
        .unwrap_or_else(|error| panic!("{typed}: {error:?}"));
    use crate::message_projection::{NameDirectory, ProjectsReading};
    use crate::store::faculty_fixture::NamesFixtureFaculty;
    let sol = address(Model::Sol);
    let names = NameDirectory(vec![(
        sol.clone(),
        flow_ethos::MessageSender::Named(sol.fixture_faculty()),
    )]);
    let expected = cohort
        .iter()
        .map(|entry| entry.reading(&names))
        .collect::<Vec<_>>();
    assert_eq!(inputs, expected, "{typed}");
    use crate::composition::RendersQueuedWork;
    assert_eq!(
        typed,
        expected.prompt_text(),
        "the receipt text is what was typed"
    );
}

/// A flow whose pane is gone, closed by the living or crashed, is Asleep
/// once work for it finds the pane gone: its flow is recorded Exited and
/// joins Past. The previously accepted Order cannot start another seat.
#[test]
fn a_known_ended_seat_stays_down_with_legacy_work() {
    let mut fixture = NexusFixture::new();
    let at = address(Model::Sol);
    fixture.nexus.store.seed_metaflow(metaflow(
        Model::Sol,
        State::Awake(flow_ethos::FlowId("abc123".into())),
        vec![],
        vec![],
    ));
    // Live in Flow's records; the fixture Herdr lists no agent: its pane is
    // gone.
    let seat = launched_claude_ended_by(&fixture, |_| true);
    let mut awake = stored(&fixture, Model::Sol);
    assert_eq!(
        awake.state,
        State::Awake(flow_ethos::FlowId("abc123".into()))
    );
    let queue = vec![Request::Order("Carry on.".into())];
    awake.queue = flow_ethos::Queue(queue.clone().unsent());
    fixture.nexus.store.seed_metaflow(awake);

    fixture.nexus.drain_awake(&at);
    assert_eq!(
        stored(&fixture, Model::Sol).state,
        State::Awake(flow_ethos::FlowId("abc123".into()))
    );
    assert_eq!(stored(&fixture, Model::Sol).queue.0.len(), 1);
    let world = fixture.fresh_claude_world();
    let ended = signal_flow::Event::Ended(Some(signal_flow::NativeSessionId(seat.session.clone())));
    let id = flow_ethos::FlowId("abc123".into());
    let lease = fixture
        .nexus
        .waking
        .hold(&at)
        .expect("inspect the end before the committed wake");
    assert_eq!(
        fixture.nexus.report(signal_flow::Report_Data {
            flow_id: id.clone(),
            event: ended.clone(),
            process_option: None
        }),
        signal_flow::Output::Reported
    );
    fixture.nexus.after_report(&id, &ended);
    drop(lease);
    let asleep = stored(&fixture, Model::Sol);
    assert_eq!(asleep.state, State::Asleep);
    assert_eq!(
        asleep.past,
        flow_ethos::Past(vec![flow_ethos::FlowId("abc123".to_owned())])
    );
    assert_eq!(
        fixture
            .nexus
            .store
            .flow_node("abc123")
            .unwrap()
            .unwrap()
            .flow_lifecycle,
        FlowLifecycle::Exited
    );
    fixture.nexus.wake_due(at);
    fixture.nexus.recover_wakes();
    assert_eq!(stored(&fixture, Model::Sol), asleep);
    assert_eq!(asleep.queue.0.len(), 1);
    assert_eq!(world.claude_starts(), 0, "{}", world.calls());
}

/// A seat that goes idle with work queued hands over its whole ordered
/// cohort and removes it after the exact native receipt.
#[test]
fn a_resting_seat_with_work_queued_is_handed_the_oldest_request_and_stays_awake() {
    let fixture = NexusFixture::new();
    fixture.accept_pane_operations(
        vec![claude_agent(&fixture)],
        PromptFixture::Prompted("w1:p3"),
    );
    claude_seat(&fixture, 40_000);
    let queued = vec![
        Request::Notice("first".into()),
        Request::Result(flow_ethos::ResultPayload::Historical("second".into())),
    ]
    .unsent();
    let expected_prompt = super::prompt_of(&queued);
    fixture.nexus.store.seed_metaflow(Metaflow {
        address: address(Model::Sol),
        state: State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into())),
        past: flow_ethos::Past(vec![]),
        queue: flow_ethos::Queue(queued),
    });

    assert!(matches!(
        fixture.nexus.settle_stopped(CLAUDE_SEAT),
        AtStop::Drained(_)
    ));
    let kept = stored(&fixture, Model::Sol);
    assert_eq!(
        kept.state,
        State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into()))
    );
    assert!(
        kept.queue.0.is_empty(),
        "the exact receipt settles the cohort"
    );
    assert!(!closes(&fixture), "it keeps its pane");
    assert_eq!(
        fixture.typed().as_deref(),
        Some(expected_prompt.as_str()),
        "the resting seat receives the whole ordered cohort"
    );
}

/// An explicit all-queue delivery settles the whole ordered cohort on its
/// exact native receipt.
#[test]
fn explicit_delivery_hands_over_every_queued_request_in_order() {
    let fixture = NexusFixture::new();
    fixture.accept_pane_operations(
        vec![claude_agent(&fixture)],
        PromptFixture::Prompted("w1:p3"),
    );
    claude_seat(&fixture, 40_000);
    let first = Request::Notice("first".into()).unsent();
    let second = Request::Result(flow_ethos::ResultPayload::Historical("second".into())).unsent();
    fixture.nexus.store.seed_metaflow(Metaflow {
        address: address(Model::Sol),
        state: State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into())),
        past: flow_ethos::Past(vec![]),
        queue: flow_ethos::Queue(vec![first.clone(), second.clone()]),
    });

    assert_eq!(
        fixture.nexus.drain_all(address(Model::Sol)),
        Outcome::Drained(vec![first, second])
    );
    assert!(stored(&fixture, Model::Sol).queue.0.is_empty());
}

/// A Claude agent Herdr shows Working, as its screen reads while its main
/// turn runs or while background agents run after it ended.
pub(super) fn working_claude_agent(fixture: &NexusFixture) -> serde_json::Value {
    let mut agent = fixture.current_agent();
    agent["agent"] = serde_json::Value::String("claude".into());
    agent["agent_session"] = serde_json::json!({
        "source":"herdr:claude","agent":"claude","kind":"id","value":CLAUDE_SESSION
    });
    agent
}

/// Appends rows of the seat's own main thread to its transcript.
pub(super) fn append_main_rows(fixture: &NexusFixture, rows: &[serde_json::Value]) {
    use std::io::Write;
    let mut transcript = fs::OpenOptions::new()
        .append(true)
        .open(claude_transcript(fixture))
        .unwrap();
    for row in rows {
        writeln!(transcript, "{row}").unwrap();
    }
}

pub(super) fn end_turn(uuid: &str) -> serde_json::Value {
    serde_json::json!({"type":"assistant","sessionId":CLAUDE_SESSION,"uuid":uuid,
        "message":{"stop_reason":"end_turn","content":[{"type":"text","text":"done"}]}})
}

#[test]
fn a_flow_that_stopped_while_working_or_awaited_is_kept() {
    // Herdr still shows the seat Working.
    let working = NexusFixture::new();
    working.accept_pane_operations(
        vec![working_claude_agent(&working)],
        PromptFixture::Prompted("w1:p3"),
    );
    claude_seat(&working, 40_000);
    working.nexus.store.seed_metaflow(metaflow(
        Model::Sol,
        State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into())),
        vec![],
        vec![],
    ));
    maintain(&working, address(Model::Sol));
    working
        .nexus
        .store
        .record_observation(
            CLAUDE_SEAT,
            Some(crate::generated::memory::SeatStanding::Alive(
                crate::generated::memory::SeatActivity::Working,
            )),
        )
        .unwrap();
    assert!(matches!(
        working.nexus.settle_stopped(CLAUDE_SEAT),
        AtStop::Kept(KeptAtStop::InTurn)
    ));
    // Its main turn ended while a background agent still runs, as its Stop
    // names: Herdr still shows Working, and the seat, with nothing queued,
    // stays idle in its pane.
    append_main_rows(&working, &[end_turn("main-ended")]);
    report_claude_stop(
        &working,
        vec![background_task(
            "a1",
            signal_flow::BackgroundTaskKind::Subagent,
        )],
    );
    assert_eq!(working.nexus.settle_stopped(CLAUDE_SEAT), AtStop::Idle);
    assert_eq!(
        stored(&working, Model::Sol).state,
        State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into()))
    );
    assert!(!closes(&working));

    // Resting and unawaited, but a wake holds its metaflow.
    let waking = NexusFixture::new();
    waking.accept_pane_operations(
        vec![waking.settled_agent()],
        PromptFixture::Prompted("w1:p3"),
    );
    waking.register_with(FlowLifecycle::Active);
    waking.nexus.store.seed_metaflow(metaflow(
        Model::Sol,
        State::Awake(flow_ethos::FlowId("908786".into())),
        vec![],
        vec![],
    ));
    waking
        .nexus
        .store
        .record_observation(
            "908786",
            Some(crate::generated::memory::SeatStanding::Alive(
                crate::generated::memory::SeatActivity::Resting,
            )),
        )
        .unwrap();
    let _lease = waking.nexus.waking.hold(&address(Model::Sol));
    assert_eq!(
        waking.nexus.settle_stopped("908786"),
        AtStop::Kept(KeptAtStop::Waking)
    );
    assert!(!closes(&waking));
}

#[test]
fn the_store_sleeps_and_awakens_removing_only_the_confirmed_startup_batch() {
    let fixture = NexusFixture::new();
    let store = &fixture.nexus.store;
    let at = address(Model::Luna);
    store.seed_metaflow(metaflow(
        Model::Luna,
        State::Awake(flow_ethos::FlowId("aaaaaa".into())),
        vec![],
        vec![],
    ));
    assert!(
        !store.sleep_metaflow(&at, "bbbbbb").unwrap(),
        "not Awake as it"
    );
    assert!(store.sleep_metaflow(&at, "aaaaaa").unwrap());
    assert!(
        !store.sleep_metaflow(&at, "aaaaaa").unwrap(),
        "already Asleep"
    );
    let mut asleep = store.metaflow(&at).unwrap().unwrap();
    asleep.queue = flow_ethos::Queue(
        vec![
            Request::Order("A".into()),
            Request::Order("B".into()),
            Request::Order("C".into()),
        ]
        .unsent(),
    );
    store.seed_metaflow(asleep);
    assert!(
        !store.awaken_metaflow(&at, "aaaaaa", 4).unwrap(),
        "more delivered than queued"
    );
    assert!(!store.awaken_metaflow(&at, "bbbbbb", 2).unwrap());
    assert!(store.awaken_metaflow(&at, "bbbbbb", 0).unwrap());
    let startup = store.metaflow(&at).unwrap().unwrap().queue.0[..2].to_vec();
    let receipt = signal_flow::NativeReceipt {
        harness_kind: HarnessKind::Claude,
        native_session_id: signal_flow::NativeSessionId("legacy-session-receipt".into()),
        native_prompt_id: signal_flow::NativePromptId("legacy-prompt-receipt".into()),
    };
    assert!(
        store
            .record_hand_over(
                &at,
                "bbbbbb",
                &startup,
                signal_flow::DeliveryState::Delivered(receipt.clone())
            )
            .unwrap()
    );
    let woken = store.metaflow(&at).unwrap().unwrap();
    assert_eq!(
        woken.state,
        State::Awake(flow_ethos::FlowId("bbbbbb".into()))
    );
    assert_eq!(
        woken.past,
        flow_ethos::Past(vec![flow_ethos::FlowId("aaaaaa".to_owned())]),
        "the flow that slept stays in Past; the woken flow is current"
    );
    assert_eq!(
        woken.queue,
        flow_ethos::Queue(vec![Request::Order("C".into())].unsent()),
        "the later arrival remains behind the confirmed startup batch"
    );
    for entry in startup {
        assert!(matches!(
            store
                .logical_delivery_snapshot(&entry.delivery_id)
                .unwrap()
                .unwrap()
                .delivery_state,
            signal_flow::DeliveryState::Delivered(ref delivered) if delivered == &receipt
        ));
    }
    assert!(
        store
            .remove_oldest_queued(&at, &Request::Order("C".into()).unsent())
            .unwrap()
    );
    assert!(store.metaflow(&at).unwrap().unwrap().queue.0.is_empty());
    assert_eq!(
        store.metaflow_awake_as("bbbbbb").unwrap().unwrap().address,
        at
    );
}

/// A hand-over records the requests it carried and takes exactly them
/// from the head of the queue, in one commit; the request behind them
/// stays queued.
#[test]
fn a_hand_over_takes_its_logical_prefix_atomically_and_preserves_the_suffix() {
    let fixture = NexusFixture::new();
    let store = &fixture.nexus.store;
    let at = address(Model::Luna);
    store.seed_metaflow(metaflow(
        Model::Luna,
        State::Awake(flow_ethos::FlowId("bbbbbb".into())),
        vec![],
        vec![],
    ));
    let sender = address(Model::Terra);
    for body in ["A", "B", "C"] {
        let accepted = store
            .accept_logical_delivery(
                &at,
                SentBy::Sender(sender.clone()),
                Delivery::Wake,
                Message::MiddleAbrupt(Request::Order(body.into())),
                None,
            )
            .unwrap();
        assert!(matches!(
            accepted,
            signal_flow::PrivateSendResponse::SendAccepted(_)
        ));
    }
    let queued = store.metaflow(&at).unwrap().unwrap().queue;
    let startup = queued.0[..2].to_vec();
    let later = queued.0[2].clone();
    let receipt = signal_flow::NativeReceipt {
        harness_kind: HarnessKind::Claude,
        native_session_id: signal_flow::NativeSessionId("session-receipt".into()),
        native_prompt_id: signal_flow::NativePromptId("prompt-receipt".into()),
    };

    let delivered = signal_flow::DeliveryState::Delivered(receipt.clone());
    assert!(
        !store
            .record_hand_over(&at, "notbbb", &startup, delivered.clone())
            .unwrap(),
        "a different flow changes neither lifecycle nor queue"
    );
    assert_eq!(store.metaflow(&at).unwrap().unwrap().queue, queued);
    assert!(
        !store
            .record_hand_over(&at, "bbbbbb", &startup[1..], delivered.clone())
            .unwrap(),
        "a non-prefix changes neither lifecycle nor queue"
    );
    assert_eq!(store.metaflow(&at).unwrap().unwrap().queue, queued);
    assert!(
        store
            .record_hand_over(&at, "bbbbbb", &startup, delivered)
            .unwrap()
    );
    let settled = store.metaflow(&at).unwrap().unwrap();
    assert_eq!(settled.queue, flow_ethos::Queue(vec![later.clone()]));
    for entry in &startup {
        assert!(matches!(
            store
                .logical_delivery_snapshot(&entry.delivery_id)
                .unwrap()
                .unwrap()
                .delivery_state,
            signal_flow::DeliveryState::Delivered(ref delivered) if delivered == &receipt
        ));
    }
    assert!(matches!(
        store
            .logical_delivery_snapshot(&later.delivery_id)
            .unwrap()
            .unwrap()
            .delivery_state,
        signal_flow::DeliveryState::Queued
    ));
    let NexusFixture {
        directory, nexus, ..
    } = fixture;
    let path = directory.path().join("flow.sema");
    drop(nexus);
    let reopened = crate::store::FlowStore::open(&path).unwrap();
    assert_eq!(
        reopened.metaflow(&at).unwrap().unwrap().queue,
        flow_ethos::Queue(vec![later])
    );
    for entry in startup {
        assert!(matches!(
            reopened
                .logical_delivery_snapshot(&entry.delivery_id)
                .unwrap()
                .unwrap()
                .delivery_state,
            signal_flow::DeliveryState::Delivered(ref delivered) if delivered == &receipt
        ));
    }
}

/// A short-lived process standing as a peer that Bind binds: no flow Flow
/// launched runs it, so its Address is Awake as an id that names no flow.
struct BoundPeer(std::process::Child);

impl BoundPeer {
    fn spawn() -> Self {
        Self(
            std::process::Command::new("sleep")
                .arg("30")
                .spawn()
                .expect("peer process"),
        )
    }

    fn process(&self) -> signal_flow::Process {
        let pid = self.0.id();
        let stat = fs::read_to_string(format!("/proc/{pid}/stat")).expect("peer stat");
        let (_, fields) = stat.rsplit_once(") ").expect("stat fields");
        signal_flow::Process {
            pid: flow_ethos::Pid(i64::from(pid)),
            started: flow_ethos::Started(
                fields
                    .split_whitespace()
                    .nth(19)
                    .and_then(|field| field.parse().ok())
                    .expect("start time"),
            ),
        }
    }

    fn bind(&self, fixture: &NexusFixture, address: Address) {
        use crate::store::metaflow::MutatesMetaflows;
        let process = self.process();
        assert!(matches!(
            fixture.nexus.store.bind_metaflow(
                signal_flow::Bind_Data {
                    address,
                    process: process.clone(),
                },
                None,
            ),
            Ok(signal_flow::Output::Bound(_))
        ));
    }

    fn end(mut self) {
        self.0.kill().expect("peer killed");
        self.0.wait().expect("peer reaped");
    }
}

fn current(fixture: &NexusFixture, address: Address) -> signal_flow::Output {
    use crate::Dispatches;
    fixture.nexus.dispatch(signal_flow::Input::Current(address))
}

/// Wait on the exact ordinary peer's pidfd as the route supervisor does,
/// then let the same observer reconcile its exit; Current itself does no
/// process I/O. At recovery the first observation also sees an earlier exit.
fn finish_bound_peer(fixture: &NexusFixture, peer: BoundPeer, at: &Address, after_reopen: bool) {
    use crate::event_wait::AwaitsDescriptors;
    use crate::harness_reset::ProcFs;
    use crate::seat_routes::WatchesBoundPeers;
    use std::os::fd::AsFd;
    let process = peer.process();
    let State::Awake(id) = fixture.nexus.store.metaflow(at).unwrap().unwrap().state else {
        panic!("bound peer owns seat")
    };
    if after_reopen {
        peer.end();
    } else {
        let end = fixture
            .nexus
            .watch_bound_peer(at, &id, &process, &ProcFs)
            .expect("live peer's pidfd");
        peer.end();
        assert_eq!(
            [end.as_fd()]
                .ready(Some(
                    std::time::Instant::now() + std::time::Duration::from_secs(5)
                ))
                .unwrap(),
            vec![true]
        );
    }
    fixture.nexus.watch_bound_peer(at, &id, &process, &ProcFs);
}

#[test]
fn an_unobservable_or_superseded_bound_peer_cannot_retire_an_address() {
    use crate::harness_reset::{ProcFs, ReadsProcessStatus};
    use crate::seat_routes::WatchesBoundPeers;
    struct Denied;
    impl ReadsProcessStatus for Denied {
        fn process_stat(&self, _: u32) -> std::io::Result<String> {
            Err(std::io::ErrorKind::PermissionDenied.into())
        }
        fn pid_max(&self) -> Option<u32> {
            Some(u32::MAX)
        }
    }
    let fixture = NexusFixture::new();
    let at = address(Model::Sol);
    let old = BoundPeer::spawn();
    old.bind(&fixture, at.clone());
    let process = old.process();
    let State::Awake(id) = fixture.nexus.store.metaflow(&at).unwrap().unwrap().state else {
        panic!("bound")
    };
    old.end();
    fixture.nexus.watch_bound_peer(&at, &id, &process, &Denied);
    assert_eq!(
        fixture.nexus.store.bound_process(&at).unwrap(),
        Some(process.clone())
    );
    let next = BoundPeer::spawn();
    next.bind(&fixture, at.clone());
    fixture.nexus.watch_bound_peer(&at, &id, &process, &ProcFs);
    assert_eq!(
        fixture.nexus.store.bound_process(&at).unwrap(),
        Some(next.process())
    );
    next.end();
}

/// An Address Flow holds only through a binding is forgotten once the bound
/// process has ended: Flow can neither deliver to it nor wake it, and the
/// seat behind it is no flow Flow holds.
#[test]
fn an_address_held_only_through_an_ended_binding_is_forgotten() {
    let fixture = NexusFixture::new();
    let peer = BoundPeer::spawn();
    peer.bind(&fixture, address(Model::Sol));
    assert!(matches!(
        current(&fixture, address(Model::Sol)),
        signal_flow::Output::Current(signal_flow::Current_Data::Awake(_))
    ));
    finish_bound_peer(&fixture, peer, &address(Model::Sol), false);
    assert_eq!(
        current(&fixture, address(Model::Sol)),
        signal_flow::Output::Current(signal_flow::Current_Data::Unknown)
    );
    assert_eq!(
        fixture.nexus.store.metaflow(&address(Model::Sol)).unwrap(),
        None
    );
}

/// An ended binding whose Address holds work is not forgotten: the metaflow
/// is rested Asleep, its work still queued.
#[test]
fn an_ended_binding_holding_work_rests_asleep() {
    let fixture = NexusFixture::new();
    let peer = BoundPeer::spawn();
    peer.bind(&fixture, address(Model::Sol));
    let mut bound = fixture
        .nexus
        .store
        .metaflow(&address(Model::Sol))
        .unwrap()
        .expect("bound metaflow");
    bound.queue = flow_ethos::Queue(vec![Request::Order("Kept.".into()).unsent()]);
    fixture.nexus.store.seed_metaflow(bound);
    finish_bound_peer(&fixture, peer, &address(Model::Sol), true);
    assert_eq!(
        current(&fixture, address(Model::Sol)),
        signal_flow::Output::Current(signal_flow::Current_Data::Asleep)
    );
    let rested = fixture
        .nexus
        .store
        .metaflow(&address(Model::Sol))
        .unwrap()
        .expect("rested metaflow");
    assert_eq!(
        rested.queue,
        flow_ethos::Queue(vec![Request::Order("Kept.".into()).unsent()])
    );
}

/// The Claude flow `abc123` Flow launched at the Mind flow Secondary, its
/// launch of record kept, in pane w1:p3 of `fixture-session`.
pub(super) struct LaunchedClaude {
    pub(super) profile: LaunchProfile,
    pub(super) session: String,
}

/// The launched Claude flow abc123, Stopped: the flow a metaflow that
/// slept was last Awake as.
pub(super) fn ended_claude(fixture: &NexusFixture) -> LaunchedClaude {
    launched_claude_ended_by(fixture, |store| store.record_stopped("abc123").unwrap())
}

/// The launched Claude flow abc123, Simplified and still Active.
fn active_simplified_claude(fixture: &NexusFixture) -> LaunchedClaude {
    launched_claude_ended_by_with(fixture, signal_flow::FlowKind::Simplified, "", |_| true)
}

/// The launched Claude flow abc123, ended by `end`. The fixture Herdr logs
/// every call and lists no agent; a wake replaces it with the fresh world.
pub(super) fn launched_claude_ended_by(
    fixture: &NexusFixture,
    end: impl FnOnce(&crate::store::FlowStore) -> bool,
) -> LaunchedClaude {
    launched_claude_ended_by_with(
        fixture,
        signal_flow::FlowKind::Regular,
        "fixture instruction",
        end,
    )
}

fn launched_claude_ended_by_with(
    fixture: &NexusFixture,
    flow_kind: signal_flow::FlowKind,
    instruction_prompt: &str,
    end: impl FnOnce(&crate::store::FlowStore) -> bool,
) -> LaunchedClaude {
    // The launch of record opened in the session the Nexus declares.
    fixture.declare_launch_session("fixture-session");
    let profile = LaunchProfile {
        launch_request_id: signal_flow::LaunchRequestId("launched-request".into()),
        system_modules: signal_flow::SystemModules(vec![
            signal_flow::ModuleIdentity("spirit:core:0".into()),
            signal_flow::ModuleIdentity("intent:flow:0".into()),
        ]),
        prompt_modules: signal_flow::PromptModules(vec![signal_flow::ModuleIdentity(
            "knowledge:main-flow:0".into(),
        )]),
        flow_kind: flow_kind.clone(),
        tool_set: if flow_kind == signal_flow::FlowKind::Simplified {
            signal_flow::ToolSet::Explicit(Vec::new())
        } else {
            signal_flow::ToolSet::Default
        },
        address: signal_flow::Address {
            aspect: Aspect::Mind,
            topic: flow_ethos::Topic("flow".into()),
            model: signal_flow::Model::Sol,
        },
        model_name: flow_ethos::ModelName("claude-fixture".into()),
        effort: signal_flow::Effort("medium".into()),
        flow_id_option: None,
        remembering: signal_flow::Remembering::Predecessors(signal_flow::RememberingDepth(0)),
        herdr_session_name: signal_flow::HerdrSessionName("fixture-session".into()),
        leave_outs_option: None,
        instruction_prompt: signal_flow::InstructionPrompt(instruction_prompt.into()),
    };
    // The launch that bound abc123.
    let composed = fixture
        .nexus
        .composer
        .current()
        .compose(
            crate::composition::HarnessedProfile {
                remembered_flows: crate::generated::starter::RememberedFlows(Vec::new()),
                harness_kind: HarnessKind::Claude,
                launch_profile: profile.clone(),
            },
            Vec::<signal_flow::LeaveOut>::new(),
        )
        .expect("composes");
    let session = fixture
        .nexus
        .herdr
        .reserved_native_session_id(&composed)
        .expect("a Claude launch has a Flow-chosen session");
    let origin = Origin::Flow(FlowOrigin {
        flow_id: flow_ethos::FlowId("caller".into()),
        session_id: signal_flow::SessionId("caller-session".into()),
    });
    declare_launched(fixture, &profile);
    fixture
        .nexus
        .store
        .reserve_launch_attempt(&composed, origin.clone())
        .expect("reserved");
    assert!(
        fixture
            .nexus
            .store
            .record_native_launch_intent(NativeLaunchIntent {
                launch_request_id: profile.launch_request_id.clone(),
                prompt_sha256: composed.first_prompt_payload.prompt_sha256.clone(),
                harness_kind: HarnessKind::Claude,
                model_name: profile.model_name.clone(),
                effort: profile.effort.clone(),
                system_prompt_sha256: composed.system_prompt.system_prompt_sha256.clone(),
                prompt_sha256_vector: composed
                    .first_prompt_payload
                    .prompt_part_vector
                    .iter()
                    .map(|part| part.prompt_sha256.clone())
                    .collect(),
            })
            .unwrap()
    );
    let old_pane = signal_flow::HerdrPaneBinding {
        launch_request_id: profile.launch_request_id.clone(),
        herdr_session_name: signal_flow::HerdrSessionName("fixture-session".into()),
        herdr_agent_name: signal_flow::HerdrAgentName(composed.launch_agent_name()),
        herdr_workspace_id: signal_flow::HerdrWorkspaceId("w1".into()),
        herdr_pane_id: signal_flow::HerdrPaneId("w1:p3".into()),
        herdr_terminal_id: signal_flow::HerdrTerminalId("term-old".into()),
    };
    assert!(
        fixture
            .nexus
            .store
            .record_native_launch_binding(NativeLaunchBinding {
                launch_request_id: profile.launch_request_id.clone(),
                flow_id: flow_ethos::FlowId("abc123".into()),
                native_session_id: signal_flow::NativeSessionId(session.clone()),
                harness_kind: HarnessKind::Claude,
                herdr_pane_binding: old_pane,
            })
            .unwrap()
    );
    fixture
        .nexus
        .store
        .register_flow(FlowNode {
            flow_id: flow_ethos::FlowId("abc123".into()),
            session_id: signal_flow::SessionId(session.clone()),
            harness_kind: HarnessKind::Claude,
            endpoint_selection: EndpointSelection::Unavailable,
            herdr_route_selection: HerdrRouteSelection::Available(HerdrRoute {
                herdr_session_name: signal_flow::HerdrSessionName("fixture-session".into()),
                herdr_agent_name: signal_flow::HerdrAgentName(composed.launch_agent_name()),
                herdr_pane_id: signal_flow::HerdrPaneId("w1:p3".into()),
                herdr_terminal_id: signal_flow::HerdrTerminalId("term-old".into()),
            }),
            origin,
            flow_lifecycle: FlowLifecycle::Active,
        })
        .expect("registered");
    assert!(end(&fixture.nexus.store));
    fs::write(
        fixture.directory.path().join("flows/.abc123.flow-id"),
        format!(
            "version=1\nharness=claude\nidentity={}\nalias=abc123\nuuid-version=uuid-v5\n",
            session.replace('-', "")
        ),
    )
    .unwrap();
    let calls = fixture.directory.path().join("herdr-calls.log");
    FixtureExecutable {
        path: fixture.snapshot_program.clone(),
    }
    .install(&format!(
        "#!/bin/sh\n{sessions}\nprintf '%s\\n' \"$*\" >> '{calls}'\ncase \"$*\" in\n  *\"api snapshot\"*) printf '%s\\n' '{{\"id\":\"cli:api:snapshot\",\"result\":{{\"snapshot\":{{\"agents\":[],\"protocol\":22,\"version\":\"0.9.5\"}},\"type\":\"session_snapshot\"}}}}' ;;\n  *\"pane close\"*) printf '%s\\n' '{{\"result\":{{}}}}' ;;\n  *) exit 64 ;;\nesac\n",
        sessions = fixture.session_listing(),
        calls = calls.display(),
    ));
    // The flow's own transcript, its last turn ended: it stays as it was.
    let transcript = fixture
        .directory
        .path()
        .join("native-transcripts/claude/-home-li-primary")
        .join(format!("{session}.jsonl"));
    fs::create_dir_all(transcript.parent().unwrap()).unwrap();
    fs::write(
        transcript,
        format!(
            "{}\n",
            serde_json::json!({
                "type": "assistant",
                "sessionId": session,
                "uuid": "fixture-end-turn",
                "message": { "stop_reason": "end_turn" }
            })
        ),
    )
    .unwrap();
    LaunchedClaude { profile, session }
}

/// The fresh world a wake of the Mind flow Secondary runs in, with its
/// model's Claude model configured and FlowIds claimed as `flow-id claude`
/// claims them.
pub(super) trait WakesFreshClaude {
    fn fresh_claude_world(&mut self) -> FreshWorld;
}

impl WakesFreshClaude for NexusFixture {
    fn fresh_claude_world(&mut self) -> FreshWorld {
        self.claims_flow_ids();
        configure_secondary_model(self, "claude-fixture");
        self.fresh_world("unused")
    }
}

/// What the fresh world saw.
pub(super) trait ReadsFreshWorld {
    /// Every Herdr call, one per line.
    fn calls(&self) -> String;
    /// The Claude harness starts, each on a session Flow chose.
    fn claude_starts(&self) -> usize;
    /// The native session of the last harness started.
    fn session(&self) -> String;
    /// The text of every user turn the last started Claude session's
    /// transcript holds, oldest first.
    fn user_turns(&self, fixture: &NexusFixture) -> Vec<String>;
}

impl ReadsFreshWorld for FreshWorld {
    fn calls(&self) -> String {
        fs::read_to_string(self.state.join("calls")).unwrap_or_default()
    }

    fn claude_starts(&self) -> usize {
        self.calls()
            .lines()
            .filter(|line| line.contains("agent start") && line.contains("--session-id"))
            .count()
    }

    fn session(&self) -> String {
        fs::read_to_string(self.state.join("session")).unwrap_or_default()
    }

    fn user_turns(&self, fixture: &NexusFixture) -> Vec<String> {
        fs::read_to_string(
            fixture
                .directory
                .path()
                .join("native-transcripts/claude/-home-li-primary")
                .join(format!("{}.jsonl", self.session())),
        )
        .unwrap_or_default()
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|row| row["type"] == "user")
        .filter_map(|row| {
            row.pointer("/message/content")
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned)
        })
        .collect()
    }
}

/// A lease is a capability of its owning waking registry, not merely an
/// address-shaped token that another registry may reuse.
#[test]
fn waking_lease_requires_its_exact_registry_owner() {
    let first = crate::waking::WakingMetaflows::default();
    let second = crate::waking::WakingMetaflows::default();
    let at = address(Model::Sol);
    let lease = first.hold(&at).expect("first registry owns the address");
    assert!(lease.owned_by(&first));
    assert!(!lease.owned_by(&second));
}

/// A direct empty Simplified Start with the ordinary Default tool policy
/// opens and confirms a dry session without a user turn. The durable zero-part
/// intent survives a Nexus restart; the first real delivery is the session's
/// first user turn, exactly once.
#[test]
fn an_empty_simplified_default_start_is_dry_until_its_first_delivery_after_reopen() {
    use crate::Dispatches;
    use signal_flow::{Input, Output, ToolSet};

    let mut fixture = NexusFixture::new();
    let world = fixture.fresh_claude_world();
    let mut profile =
        super::model::seat(Aspect::Mind, Model::Sol, "claude-fixture", "dry-simplified");
    profile.flow_kind = signal_flow::FlowKind::Simplified;
    profile.tool_set = ToolSet::Default;
    profile.instruction_prompt.0.clear();
    let at = profile.address.clone();

    let Output::Started(started) = fixture.nexus.dispatch(Input::StartProfile(profile)) else {
        panic!("the independently empty launch starts: {}", world.calls())
    };
    assert_eq!(world.claude_starts(), 1, "{}", world.calls());
    assert!(world.user_turns(&fixture).is_empty(), "no synthetic turn");
    assert_eq!(
        fixture
            .nexus
            .store
            .flow_node(&started.flow_id.0)
            .unwrap()
            .expect("the dry flow is registered")
            .flow_lifecycle,
        FlowLifecycle::Active,
        "a dry session is Started, not resting"
    );
    use crate::generated::transitions::{AskedFlow, RecordsTransitions};
    assert_eq!(
        fixture
            .nexus
            .store
            .state_of(AskedFlow(started.flow_id.clone()))
            .unwrap(),
        None,
        "Dry is never recorded as Working or Resting"
    );
    use crate::observe_agent::ObservesAgent;
    assert!(
        matches!(
            fixture.nexus.agent_observation(&started.flow_id.0),
            signal_flow::Output::AgentObserved(signal_flow::AgentObservation {
                agent_state: signal_flow::AgentState::Unknown,
                ..
            })
        ),
        "Started plus its persisted zero-part intent is the truthful v0 view"
    );
    assert!(
        fixture
            .nexus
            .store
            .dry_available(&started.flow_id.0)
            .unwrap()
    );

    fixture.restarted();
    assert!(
        world.user_turns(&fixture).is_empty(),
        "reopen types nothing"
    );
    let sender = Address {
        aspect: Aspect::Psyche,
        topic: flow_ethos::Topic("core".into()),
        model: Model::Opus,
    };
    fn accept(
        fixture: &NexusFixture,
        at: &Address,
        sender: &Address,
        message: Message,
    ) -> signal_flow::SendAcceptance {
        let signal_flow::PrivateSendResponse::SendAccepted(accepted) = fixture
            .nexus
            .store
            .accept_logical_delivery(
                at,
                SentBy::Sender(sender.clone()),
                Delivery::Queue,
                message,
                None,
            )
            .unwrap()
        else {
            panic!("the real delivery is accepted")
        };
        accepted
    }
    let notice = accept(
        &fixture,
        &at,
        &sender,
        Message::Soft(Request::Notice("the notice arrived first".into())),
    );
    fixture.nexus.wake_due(at.clone());
    assert!(
        world.user_turns(&fixture).is_empty(),
        "a Notice alone leaves the session Dry"
    );
    assert!(
        fixture
            .nexus
            .store
            .dry_available(&started.flow_id.0)
            .unwrap(),
        "a Notice alone does not claim the first input"
    );
    fixture.restarted();
    let accepted = accept(
        &fixture,
        &at,
        &sender,
        Message::Soft(Request::Order("the first real input".into())),
    );

    // Crash after the queue and exact DrySeat claim commit, but before a
    // PaneLease exists: no external effect was possible, so reopen restores
    // the original batch and its Dry availability instead of guessing.
    let batch = fixture.nexus.store.metaflow(&at).unwrap().unwrap().queue.0;
    assert!(
        fixture
            .nexus
            .store
            .begin_queue_write(&at, &started.flow_id.0, &batch)
            .unwrap()
    );
    assert!(
        !fixture
            .nexus
            .store
            .dry_available(&started.flow_id.0)
            .unwrap()
    );
    use crate::store::queue_delivery::{AccountsQueueDelivery, RequestState};
    use signal_flow::DeliveryState;
    let reads = |fixture: &NexusFixture,
                 entries: &[QueueEntry]|
     -> Vec<(DeliveryState, Option<RequestState>)> {
        entries
            .iter()
            .map(|entry| {
                (
                    fixture
                        .nexus
                        .store
                        .logical_delivery_snapshot(&entry.delivery_id)
                        .unwrap()
                        .unwrap()
                        .delivery_state,
                    fixture
                        .nexus
                        .store
                        .queue_request_state(&entry.delivery_id.record_key())
                        .unwrap(),
                )
            })
            .collect()
    };
    assert_eq!(
        reads(&fixture, &batch),
        vec![(DeliveryState::Attempting, Some(RequestState::InFlight)); batch.len()],
        "the claimed batch may reach the pane at any moment, so it never reads Queued"
    );
    fixture.restarted();
    assert!(
        fixture
            .nexus
            .store
            .dry_available(&started.flow_id.0)
            .unwrap(),
        "a pre-pane crash restores the positive Dry authority"
    );
    assert_eq!(
        reads(&fixture, &batch),
        vec![(DeliveryState::Queued, Some(RequestState::Queued)); batch.len()],
        "the dry seat's claim returns its entries to Queued, snapshot and request state"
    );
    assert_eq!(
        fixture.nexus.store.metaflow(&at).unwrap().unwrap().queue.0,
        batch,
        "the exact Notice+ask batch is recoverable"
    );

    fixture.nexus.wake_due(at.clone());
    fixture.nexus.wake_due(at.clone());
    fixture.restarted();
    fixture.nexus.wake_due(at);

    let turns = world.user_turns(&fixture);
    assert_eq!(turns.len(), 1, "the ordered batch is typed once: {turns:?}");
    let notice_at = turns[0]
        .find("the notice arrived first")
        .expect("the queued Notice rides in the first turn");
    let order_at = turns[0]
        .find("the first real input")
        .expect("the waking Soft Order is the first input");
    assert!(notice_at < order_at, "oldest first: {turns:?}");
    let crate::store::logical_delivery::SimplifiedReplyStanding::Received(binding, receipt) =
        fixture
            .nexus
            .store
            .simplified_reply_receipt(&started.flow_id.0)
            .unwrap()
    else {
        panic!("the first real input has a durable native receipt")
    };
    assert_eq!(
        binding.input_delivery_id,
        crate::generated::memory::InputDeliveryId(accepted.delivery_id)
    );
    assert_eq!(receipt.native_session_id.0, world.session());
    assert!(
        !fixture
            .nexus
            .store
            .dry_available(&started.flow_id.0)
            .unwrap(),
        "the atomic claim survives reopen"
    );
    let notice_snapshot = fixture
        .nexus
        .store
        .logical_delivery_snapshot(&notice.delivery_id)
        .unwrap()
        .expect("the Notice remains durable");
    assert!(matches!(
        notice_snapshot.delivery_state,
        signal_flow::DeliveryState::Delivered(_) | signal_flow::DeliveryState::Read
    ));
    let snapshot = fixture
        .nexus
        .store
        .logical_delivery_snapshot(&accepted.delivery_id)
        .unwrap()
        .expect("the delivery remains durable");
    assert!(
        matches!(
            snapshot.delivery_state,
            signal_flow::DeliveryState::Delivered(_) | signal_flow::DeliveryState::Read
        ),
        "native evidence settles the one delivery: {snapshot:?}"
    );
}

#[test]
fn positive_native_activity_irrevocably_ends_dry_authority() {
    use crate::Dispatches;
    use crate::generated::memory::{LeaseStep, PaneLease, SeatActivity, SeatStanding};
    use crate::store::current_seat::{RecordsCurrentSeats, SeatDecision};
    use signal_flow::{Input, Output, ToolSet};

    let mut fixture = NexusFixture::new();
    let world = fixture.fresh_claude_world();
    let mut profile =
        super::model::seat(Aspect::Mind, Model::Sol, "claude-fixture", "dry-activity");
    profile.flow_kind = signal_flow::FlowKind::Simplified;
    profile.tool_set = ToolSet::Default;
    profile.instruction_prompt.0.clear();
    let at = profile.address.clone();
    let Output::Started(started) = fixture.nexus.dispatch(Input::StartProfile(profile)) else {
        panic!("dry start")
    };
    assert!(
        fixture
            .nexus
            .store
            .dry_available(&started.flow_id.0)
            .unwrap()
    );
    let signal_flow::PrivateSendResponse::SendAccepted(accepted) = fixture
        .nexus
        .store
        .accept_logical_delivery(
            &at,
            SentBy::Sender(address(Model::Opus)),
            Delivery::Queue,
            Message::Soft(Request::Order("must not cross a stale Dry cut".into())),
            None,
        )
        .unwrap()
    else {
        panic!("delivery accepted")
    };
    let batch = fixture.nexus.store.metaflow(&at).unwrap().unwrap().queue.0;
    assert!(
        fixture
            .nexus
            .store
            .begin_queue_write(&at, &started.flow_id.0, &batch)
            .unwrap()
    );
    use crate::delivery::FindsDeliveryTarget;
    let selected = fixture
        .nexus
        .delivery_target(&started.flow_id.0, Some(&accepted.delivery_id.record_key()))
        .expect("selection observes the exact claimed Dry batch");
    fixture
        .nexus
        .store
        .record_observation(
            &started.flow_id.0,
            Some(SeatStanding::Alive(SeatActivity::Working)),
        )
        .unwrap();
    assert!(
        !fixture
            .nexus
            .store
            .acquire_dry_lease(
                PaneLease {
                    typing_idempotency_key: meta_signal_flow::TypingIdempotencyKey(
                        accepted.delivery_id.record_key()
                    ),
                    flow_id: started.flow_id.clone(),
                    herdr_pane_id: selected.route.herdr_pane_id.clone(),
                    lease_step: LeaseStep::Acquired,
                },
                &selected.route
            )
            .unwrap(),
        "the durable pre-effect cut rejects a target cached before native activity"
    );
    assert!(
        !fixture
            .nexus
            .store
            .dry_available(&started.flow_id.0)
            .unwrap()
    );
    fixture
        .nexus
        .store
        .record_observation(&started.flow_id.0, None)
        .unwrap();
    assert!(matches!(
        fixture
            .nexus
            .store
            .seat_decision(&started.flow_id.0)
            .unwrap(),
        SeatDecision::NoRecord
    ));
    assert!(
        !fixture
            .nexus
            .store
            .dry_available(&started.flow_id.0)
            .unwrap(),
        "loss of the later snapshot never revives Dry"
    );
    assert!(world.user_turns(&fixture).is_empty());
}

#[test]
fn a_crash_after_the_exact_pane_lease_is_uncertain_and_never_retypes_the_dry_batch() {
    use crate::Dispatches;
    use crate::store::delivery::{LeaseStep, PaneLease, RecordsDeliveries};
    use signal_flow::{Input, Output, ToolSet};

    let mut fixture = NexusFixture::new();
    let world = fixture.fresh_claude_world();
    let mut profile =
        super::model::seat(Aspect::Mind, Model::Sol, "claude-fixture", "dry-ambiguous");
    profile.flow_kind = signal_flow::FlowKind::Simplified;
    profile.tool_set = ToolSet::Default;
    profile.instruction_prompt.0.clear();
    let at = profile.address.clone();
    let Output::Started(started) = fixture.nexus.dispatch(Input::StartProfile(profile)) else {
        panic!("dry start")
    };
    let signal_flow::PrivateSendResponse::SendAccepted(accepted) = fixture
        .nexus
        .store
        .accept_logical_delivery(
            &at,
            SentBy::Sender(address(Model::Opus)),
            Delivery::Queue,
            Message::Soft(Request::Order("possibly placed once".into())),
            None,
        )
        .unwrap()
    else {
        panic!("accepted")
    };
    let batch = fixture.nexus.store.metaflow(&at).unwrap().unwrap().queue.0;
    assert!(
        fixture
            .nexus
            .store
            .begin_queue_write(&at, &started.flow_id.0, &batch)
            .unwrap()
    );
    let node = fixture
        .nexus
        .store
        .flow_node(&started.flow_id.0)
        .unwrap()
        .unwrap();
    let HerdrRouteSelection::Available(route) = node.herdr_route_selection else {
        panic!("route")
    };
    fixture
        .nexus
        .store
        .record_lease_step(PaneLease {
            typing_idempotency_key: meta_signal_flow::TypingIdempotencyKey(
                accepted.delivery_id.record_key(),
            ),
            flow_id: started.flow_id.clone(),
            herdr_pane_id: route.herdr_pane_id,
            lease_step: LeaseStep::Acquired,
        })
        .unwrap();
    assert_eq!(
        fixture
            .nexus
            .store
            .logical_delivery_snapshot(&accepted.delivery_id)
            .unwrap()
            .unwrap()
            .delivery_state,
        signal_flow::DeliveryState::Attempting,
        "a possibly placed request reads Attempting until the crash settles it"
    );

    fixture.restarted();
    fixture.nexus.wake_due(at.clone());
    fixture.nexus.wake_due(at);
    assert!(world.user_turns(&fixture).is_empty(), "never retransmitted");
    let snapshot = fixture
        .nexus
        .store
        .logical_delivery_snapshot(&accepted.delivery_id)
        .unwrap()
        .unwrap();
    assert_eq!(
        snapshot.delivery_state,
        signal_flow::DeliveryState::Uncertain
    );
    assert!(
        !fixture
            .nexus
            .store
            .dry_available(&started.flow_id.0)
            .unwrap()
    );
}

/// A Simplified flow already owes one reply. Further ordinary Sends are
/// durably admitted in order and answered with their original acceptance;
/// waiting for that native turn is not a failed delivery attempt.
#[test]
fn a_simplified_reply_wait_returns_each_durable_acceptance_without_native_input() {
    use crate::sending::SendsRequests;
    use crate::store::logical_delivery::SimplifiedReplyBinding;
    use crate::store::{FlowStore, ReadsFlowMemory};
    use signal_flow::{DeliveryState, Output, SendRequest};

    let fixture = NexusFixture::new();
    super::bind_existing_caller(&fixture, "a001", "pane-1");
    let launched = active_simplified_claude(&fixture);
    let at = address(Model::Sol);
    fixture.nexus.store.seed_metaflow(Metaflow {
        address: at.clone(),
        state: State::Awake(flow_ethos::FlowId("abc123".into())),
        past: flow_ethos::Past(vec![]),
        queue: flow_ethos::Queue(vec![]),
    });
    let mut recipient_agent = fixture.settled_agent();
    recipient_agent["agent"] = serde_json::Value::String("claude".into());
    recipient_agent["agent_session"] = serde_json::json!({
        "source":"herdr:claude", "agent":"claude", "kind":"id",
        "value": launched.session
    });
    fixture.accept_pane_operations(
        vec![
            super::codex_agent_in("pane-1", "terminal-pane-1"),
            recipient_agent,
        ],
        PromptFixture::PromptedUnrecorded("w1:p3"),
    );
    fixture
        .nexus
        .store
        .bind_simplified_reply(SimplifiedReplyBinding {
            flow_id: flow_ethos::FlowId("abc123".into()),
            input_delivery_id: crate::generated::memory::InputDeliveryId(flow_ethos::DeliveryId(
                101,
            )),
            source: crate::generated::memory::Source(at.clone()),
            recipient: crate::generated::memory::Recipient(Address {
                aspect: Aspect::Mind,
                topic: flow_ethos::Topic("core".into()),
                model: Model::Sol,
            }),
            completed: crate::generated::memory::Completed(false),
        })
        .unwrap();
    let caller = super::MarkedProcess::spawn("sleep", &["30"], "pane-1");
    let peer = FlowStore::process_identity_for_pid(caller.0.id()).unwrap();
    let send = |body: &str| {
        fixture.nexus.send_request(
            SendRequest {
                address: at.clone(),
                sendable_message: super::sendable_message(Message::Soft(Request::Order(
                    body.into(),
                ))),
            },
            Some(&peer),
        )
    };

    let first = send("first waits");
    let second = send("second waits behind it");
    let accepted = [first, second].map(|answer| {
        assert!(matches!(answer.response, Output::SendAccepted(_)));
        assert!(answer.pending.is_some(), "waiting remains scheduled");
        let signal_flow::PrivateSendResponse::SendAccepted(acceptance) = answer.private_response
        else {
            panic!("waiting is answered with its durable acceptance")
        };
        let snapshot = fixture
            .nexus
            .store
            .logical_delivery_snapshot(&acceptance.delivery_id)
            .unwrap()
            .unwrap();
        assert_eq!(snapshot.delivery_cursor.0, acceptance.delivery_id.0);
        assert_eq!(snapshot.delivery_state, DeliveryState::Queued);
        acceptance.delivery_id
    });
    assert_ne!(accepted[0], accepted[1]);
    let queued = fixture.nexus.store.metaflow(&at).unwrap().unwrap().queue;
    assert_eq!(
        queued
            .0
            .iter()
            .map(|entry| entry.delivery_id)
            .collect::<Vec<_>>(),
        accepted
    );
    assert!(
        fixture.typed().unwrap_or_default().is_empty(),
        "waiting before a native attempt types nothing"
    );
}

/// The direct send answers a waiting recipient with its durable acceptance,
/// and each retained ordinary wire reads that acceptance with its delivery
/// id as the old cursor, the cursor of its admission.
#[test]
fn a_direct_send_acceptance_reads_its_delivery_id_as_the_old_cursor() {
    use crate::ordinary_079::ProjectsOutput079;
    use crate::sending::SendsRequests;
    use crate::store::logical_delivery::SimplifiedReplyBinding;
    use crate::store::{FlowStore, ReadsFlowMemory};
    use signal_flow::{Output, SendRequest};

    let fixture = NexusFixture::new();
    super::bind_existing_caller(&fixture, "a001", "pane-1");
    let launched = active_simplified_claude(&fixture);
    let at = address(Model::Sol);
    fixture.nexus.store.seed_metaflow(Metaflow {
        address: at.clone(),
        state: State::Awake(flow_ethos::FlowId("abc123".into())),
        past: flow_ethos::Past(vec![]),
        queue: flow_ethos::Queue(vec![]),
    });
    let mut recipient_agent = fixture.settled_agent();
    recipient_agent["agent"] = serde_json::Value::String("claude".into());
    recipient_agent["agent_session"] = serde_json::json!({
        "source":"herdr:claude", "agent":"claude", "kind":"id",
        "value": launched.session
    });
    fixture.accept_pane_operations(
        vec![
            super::codex_agent_in("pane-1", "terminal-pane-1"),
            recipient_agent,
        ],
        PromptFixture::PromptedUnrecorded("w1:p3"),
    );
    fixture
        .nexus
        .store
        .bind_simplified_reply(SimplifiedReplyBinding {
            flow_id: flow_ethos::FlowId("abc123".into()),
            input_delivery_id: crate::generated::memory::InputDeliveryId(flow_ethos::DeliveryId(
                101,
            )),
            source: crate::generated::memory::Source(at.clone()),
            recipient: crate::generated::memory::Recipient(Address {
                aspect: Aspect::Mind,
                topic: flow_ethos::Topic("core".into()),
                model: Model::Sol,
            }),
            completed: crate::generated::memory::Completed(false),
        })
        .unwrap();
    let caller = super::MarkedProcess::spawn("sleep", &["30"], "pane-1");
    let peer = FlowStore::process_identity_for_pid(caller.0.id()).unwrap();
    let answer = fixture.nexus.send_request(
        SendRequest {
            address: at.clone(),
            sendable_message: super::sendable_message(Message::Soft(Request::Order(
                "direct".into(),
            ))),
        },
        Some(&peer),
    );
    assert!(answer.pending.is_some(), "waiting remains scheduled");
    let signal_flow::PrivateSendResponse::SendAccepted(acceptance) = &answer.private_response
    else {
        panic!("waiting is answered with its durable acceptance")
    };
    let Output::SendAccepted(visible) = &answer.response else {
        panic!("the visible answer is the acceptance")
    };
    assert_eq!(visible.delivery_id, acceptance.delivery_id);
    let signal_flow_079::Output::SendAccepted(old_079) = answer.response.output_079().unwrap()
    else {
        panic!("ordinary 0.79 reads the acceptance")
    };
    assert_eq!(old_079.delivery_cursor.0, acceptance.delivery_id.0);
}

/// An address lease never holds admission or another recipient: the held
/// recipient answers promptly with its acceptance while the other dispatches.
#[test]
fn a_held_down_address_refuses_without_blocking_an_independent_recipient() {
    use crate::sending::SendsRequests;
    use crate::store::{FlowStore, ReadsFlowMemory};
    use signal_flow::{Output, SendRequest};

    let fixture = NexusFixture::new();
    super::bind_existing_caller(&fixture, "a001", "pane-1");
    let held = address(Model::Sol);
    fixture.nexus.store.seed_metaflow(Metaflow {
        address: held.clone(),
        state: State::Asleep,
        past: flow_ethos::Past(vec![]),
        queue: flow_ethos::Queue(vec![]),
    });
    let mut independent = address(Model::Sol);
    independent.topic = flow_ethos::Topic("independent".into());
    claude_seat(&fixture, 40_000);
    fixture.nexus.store.seed_metaflow(Metaflow {
        address: independent.clone(),
        state: State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into())),
        past: flow_ethos::Past(vec![]),
        queue: flow_ethos::Queue(vec![]),
    });
    fixture.accept_pane_operations(
        vec![
            super::codex_agent_in("pane-1", "terminal-pane-1"),
            claude_agent(&fixture),
        ],
        PromptFixture::PromptedUnrecorded("w1:p3"),
    );
    let caller = super::MarkedProcess::spawn("sleep", &["30"], "pane-1");
    let peer = FlowStore::process_identity_for_pid(caller.0.id()).unwrap();
    let lease = fixture.nexus.waking.hold(&held).expect("address held");
    let first = fixture.nexus.send_request(
        SendRequest {
            address: held.clone(),
            sendable_message: super::sendable_message(Message::MiddleAbrupt(Request::Order(
                "held admission".into(),
            ))),
        },
        Some(&peer),
    );
    assert_eq!(first.response, Output::Down(held.clone()));
    assert!(first.pending.is_none());
    assert!(stored(&fixture, Model::Sol).queue.0.is_empty());
    fixture
        .nexus
        .store
        .accept_logical_delivery(
            &independent,
            SentBy::Sender(address(Model::Luna)),
            Delivery::Wake,
            Message::Soft(Request::Order("independent dispatch".into())),
            None,
        )
        .unwrap();
    assert!(matches!(
        fixture.nexus.perform(Operation::Drain(independent)),
        Outcome::Drained(_)
    ));
    assert!(
        fixture
            .typed()
            .unwrap_or_default()
            .contains("independent dispatch"),
        "the other address dispatches while the first lease remains held"
    );
    drop(lease);
}

#[test]
fn a_wake_that_cannot_start_puts_the_work_back_and_stays_asleep() {
    let fixture = NexusFixture::new();
    let at = address(Model::Sol);
    let queue = vec![Request::Order("A".into())];
    fixture
        .nexus
        .store
        .seed_metaflow(metaflow(Model::Sol, State::Asleep, vec![], queue.clone()));
    assert!(matches!(
        fixture.nexus.perform(Operation::Wake(at.clone())),
        Outcome::Failed(_)
    ));
    let asleep = stored(&fixture, Model::Sol);
    assert_eq!(asleep.state, State::Asleep);
    assert_eq!(asleep.queue, flow_ethos::Queue(queue.clone().unsent()));
}

/// Boot leaves formerly admitted work at down seats without starting them.
#[test]
fn boot_does_not_start_an_address_with_legacy_queued_work() {
    let mut fixture = NexusFixture::new();
    ended_claude(&fixture);
    let queue = vec![Request::Notice("B".into()), Request::Order("A".into())];
    fixture.nexus.store.seed_metaflow(metaflow(
        Model::Sol,
        State::Asleep,
        vec!["abc123"],
        queue.clone(),
    ));
    // Only a Result is queued for this one: nothing wakes it.
    fixture.nexus.store.seed_metaflow(metaflow(
        Model::Luna,
        State::Asleep,
        vec![],
        vec![Request::Result(flow_ethos::ResultPayload::Historical(
            "r".into(),
        ))],
    ));
    // An Order queued for a Primary no launch names.
    let primary = metaflow(
        Model::Astra,
        State::Asleep,
        vec![],
        vec![Request::Order("p".into())],
    );
    fixture.nexus.store.seed_metaflow(primary);
    let world = fixture.fresh_claude_world();

    fixture.nexus.recover_wakes();
    // A second pass, as a second start would make, finds nothing due.
    fixture.nexus.recover_wakes();

    let down = stored(&fixture, Model::Sol);
    assert_eq!(down.state, State::Asleep);
    assert_eq!(down.queue, flow_ethos::Queue(queue.unsent()));
    assert_eq!(world.claude_starts(), 0, "{}", world.calls());
    assert_eq!(stored(&fixture, Model::Luna).state, State::Asleep);
    let primary = stored(&fixture, Model::Astra);
    assert_eq!(primary.state, State::Asleep);
    assert_eq!(
        primary.queue,
        flow_ethos::Queue(vec![Request::Order("p".into())].unsent())
    );
}

/// The pane check itself: a Codex flow is held by its recorded pane's
/// Codex agent reporting no session or its own thread, and by any pane
/// reporting its thread; not by its recorded pane reporting another
/// thread, by a Codex agent without a session in another pane, by its
/// recorded pane in another Herdr session, or, for a Claude flow, by a
/// pane reporting no session.
#[test]
fn the_wake_pane_check_binds_a_codex_flow_by_pane_agent_and_thread() {
    use crate::herdr::ReadsHerdrPanes;
    let fixture = NexusFixture::new();
    let node = fixture.node();
    let held = |agents: Vec<serde_json::Value>, node: &FlowNode, session: &str| {
        fixture.set_agents(agents);
        fixture.nexus.herdr.holds_native_session(session, node)
    };
    let quiet = quiet_agent(&fixture);
    let reporting = |value: &str| {
        let mut agent = fixture.settled_agent();
        agent["agent_session"] = serde_json::json!({
            "source":"herdr:codex","agent":"codex","kind":"id","value":value
        });
        agent
    };
    let mut elsewhere = quiet_agent(&fixture);
    elsewhere["pane_id"] = serde_json::Value::String("w1:p9".into());
    elsewhere["terminal_id"] = serde_json::Value::String("term-elsewhere".into());
    let mut elsewhere_reporting = reporting(&node.session_id.0);
    elsewhere_reporting["pane_id"] = serde_json::Value::String("w1:p9".into());
    elsewhere_reporting["terminal_id"] = serde_json::Value::String("term-elsewhere".into());

    assert_eq!(
        held(vec![quiet.clone()], &node, "messaging-build"),
        Some(true)
    );
    assert_eq!(
        held(
            vec![reporting(&node.session_id.0)],
            &node,
            "messaging-build"
        ),
        Some(true)
    );
    assert_eq!(
        held(vec![elsewhere_reporting], &node, "messaging-build"),
        Some(true)
    );
    assert_eq!(
        held(
            vec![reporting("01a0b22c-0000-7000-8000-000000000000")],
            &node,
            "messaging-build"
        ),
        Some(false)
    );
    assert_eq!(held(vec![elsewhere], &node, "messaging-build"), Some(false));
    assert_eq!(
        held(vec![quiet.clone()], &node, "other-session"),
        Some(false)
    );
    let mut claude = node.clone();
    claude.harness_kind = HarnessKind::Claude;
    let mut claude_agent = quiet;
    claude_agent["agent"] = serde_json::Value::String("claude".into());
    assert_eq!(
        held(vec![claude_agent], &claude, "messaging-build"),
        Some(false)
    );
}

/// A launch takes its Address by Bind's rules: an Address Awake as a live
/// flow is refused unless that flow is the predecessor the launch replaces;
/// one Awake as a flow no longer live, or Asleep, is taken, a displaced
/// flow joining Past. A flow that takes an Address is never also in its
/// Past.
#[test]
fn a_launch_takes_its_address_by_binds_rules() {
    use crate::store::metaflow::{AddressTaking, TakesLaunchAddress};
    use signal_flow::StartRejection;
    let fixture = NexusFixture::new();
    let store = &fixture.nexus.store;
    let at = address(Model::Luna);
    let taken = |predecessor: Option<&str>, flow_id: &str| match store
        .address_taking(&at, flow_id, predecessor, 0)
        .unwrap()
    {
        AddressTaking::Takes(_) => Ok(()),
        AddressTaking::Refused(rejection) => Err(rejection),
    };

    // No metaflow yet: taken, and recorded only by the write.
    assert_eq!(taken(None, "aaaaaa"), Ok(()));
    assert!(store.awaken_metaflow(&at, "aaaaaa", 0).unwrap());
    assert_eq!(
        stored(&fixture, Model::Luna).state,
        State::Awake(flow_ethos::FlowId("aaaaaa".into()))
    );

    // Awake as a flow with no live row: taken over, the old flow Past.
    assert!(store.awaken_metaflow(&at, "bbbbbb", 0).unwrap());
    let over = stored(&fixture, Model::Luna);
    assert_eq!(
        over.state,
        State::Awake(flow_ethos::FlowId("bbbbbb".into()))
    );
    assert_eq!(
        over.past,
        flow_ethos::Past(vec![flow_ethos::FlowId("aaaaaa".to_owned())])
    );

    // Awake as a live flow: refused, but not to its successor.
    store
        .register_flow(fixture.node())
        .expect("live flow registered");
    store.seed_metaflow(metaflow(
        Model::Luna,
        State::Awake(flow_ethos::FlowId("908786".into())),
        vec![],
        vec![],
    ));
    assert_eq!(taken(None, "cccccc"), Err(StartRejection::AddressAwake));
    assert!(!store.awaken_metaflow(&at, "cccccc", 0).unwrap());
    assert_eq!(taken(Some("908786"), "cccccc"), Ok(()));
    assert_eq!(
        taken(None, "908786"),
        Ok(()),
        "a flow keeps its own Address"
    );

    // Asleep: taken; a flow taking it is never also in its Past.
    store.seed_metaflow(metaflow(
        Model::Luna,
        State::Asleep,
        vec!["dddddd"],
        vec![Request::Order("A".into())],
    ));
    assert!(!store.awaken_metaflow(&at, "dddddd", 1).unwrap());
    assert!(store.awaken_metaflow(&at, "dddddd", 0).unwrap());
    let taken_by = stored(&fixture, Model::Luna);
    assert_eq!(
        taken_by.state,
        State::Awake(flow_ethos::FlowId("dddddd".into()))
    );
    assert!(taken_by.past.0.is_empty());
    assert_eq!(
        taken_by.queue,
        flow_ethos::Queue(vec![Request::Order("A".into())].unsent())
    );
}

/// A seat Flow launched sends through Message: Message names the sending
/// process, which runs in the launched seat's pane, and Flow identifies it
/// as the Address its launch took. Its Order to an Asleep seat is queued
/// and wakes that seat, which is handed the Order.
/// Message, running as its own process and an ancestor of no seat, bound
/// at Field message Primary as the configured Message Nexus binary.
pub(super) fn message_peer(fixture: &NexusFixture) -> (super::MarkedProcess, signal_flow::Process) {
    use crate::metaflow::DispatchesMetaflowPeer;
    use crate::store::{FlowStore, ReadsFlowMemory};
    use signal_flow::{Bind_Data, Output};
    // Message runs as its own process, an ancestor of no seat.
    let message_child = super::MarkedProcess::spawn("sleep", &["30"], "w0:p0");
    let message_executable = fs::canonicalize(format!("/proc/{}/exe", message_child.0.id()))
        .unwrap()
        .to_string_lossy()
        .into_owned();
    use crate::store::SeedsConfiguration;
    let settings = crate::store::DefaultConfiguration {
        home: fixture.directory.path().join("home"),
        runtime_directory: fixture.directory.path().join("runtime"),
    }
    .configuration();
    fixture
        .nexus
        .store
        .configure_change(meta_signal_flow::ConfigurationChange::Nexus(
            meta_signal_flow::ConfigureNexus {
                source_root: flow_ethos::SourceRoot(
                    fixture.directory.path().to_string_lossy().into_owned(),
                ),
                first_codex_endpoint: settings.stable_codex,
                second_codex_endpoint: settings.next_codex,
                harness_profiles: flow_ethos::HarnessProfiles(settings.harness_profile_vector),
                meta_aspects: flow_ethos::MetaAspects(settings.meta_aspects),
                message_nexus_path_option: Some(flow_ethos::MessageNexusPath(
                    settings.message_nexus_path.clone(),
                )),
                message_nexus_binary_option: Some(flow_ethos::MessageNexusBinary(
                    message_executable,
                )),
                curriculum_nexus_path: meta_signal_flow::CurriculumNexusPath(
                    "/fixture/curriculum.sock".into(),
                ),
                lease: flow_ethos::Lease(30),
                presentation_prompt_option: None,
                herdr_session_name: signal_flow::HerdrSessionName("messaging-build".into()),
                herdr_config_root: meta_signal_flow::HerdrConfigRoot(
                    fixture
                        .directory
                        .path()
                        .join("herdr-config")
                        .to_string_lossy()
                        .into_owned(),
                ),
            },
        ))
        .expect("Nexus configured");
    let message = FlowStore::process_identity_for_pid(message_child.0.id()).unwrap();
    let message_address = Address {
        aspect: Aspect::Field,
        topic: flow_ethos::Topic("message".into()),
        model: Model::Astra,
    };
    assert!(matches!(
        fixture
            .nexus
            .dispatch_metaflow_peer(
                signal_flow::Input::Bind(Bind_Data {
                    address: message_address,
                    process: message.clone(),
                }),
                Some(&message),
            )
            .response,
        Output::Bound(_)
    ));
    (message_child, message)
}

#[test]
fn a_launched_sender_identifies_but_deliver_to_a_down_seat_is_not_retained() {
    authenticates_without_starting_the_recipient(State::Asleep);
}

/// A metaflow an older Nexus left Awake as its Stopped flow is read as
/// Asleep: the Order queued for it is recorded against an Asleep metaflow
/// and wakes it, as a fresh flow.
#[test]
fn stale_awake_registration_does_not_admit_locked_deliver() {
    authenticates_without_starting_the_recipient(State::Awake(flow_ethos::FlowId("abc123".into())));
}

fn authenticates_without_starting_the_recipient(recipient: State) {
    use crate::metaflow::DispatchesMetaflowPeer;
    use crate::store::metaflow::TakesLaunchAddress;
    use crate::store::send_outcome::RecordsSendOutcomes;
    use crate::store::{FlowStore, ReadsFlowMemory};
    use signal_flow::{Deliver_Data, Lock_Data, Output};

    let fixture = NexusFixture::new();
    ended_claude(&fixture);
    let (_message_child, message) = message_peer(&fixture);

    // The sending seat: a flow Flow launched into pane w5:p1, its launch
    // having taken the Address Field flow Quaternary.
    let sender_address = Address {
        aspect: Aspect::Field,
        topic: flow_ethos::Topic("flow".into()),
        model: Model::Terra,
    };
    let sender_route = HerdrRoute {
        herdr_session_name: signal_flow::HerdrSessionName("messaging-build".into()),
        herdr_agent_name: signal_flow::HerdrAgentName("sender-agent".into()),
        herdr_pane_id: signal_flow::HerdrPaneId("w5:p1".into()),
        herdr_terminal_id: signal_flow::HerdrTerminalId("term-sender".into()),
    };
    fixture
        .nexus
        .store
        .register_flow_in_role(
            FlowNode {
                flow_id: flow_ethos::FlowId("5e4de7".into()),
                session_id: signal_flow::SessionId("5e4de700-0000-4000-8000-000000000001".into()),
                harness_kind: HarnessKind::Claude,
                endpoint_selection: EndpointSelection::Unavailable,
                herdr_route_selection: HerdrRouteSelection::Available(sender_route),
                origin: Origin::Flow(FlowOrigin {
                    flow_id: flow_ethos::FlowId("da2038".into()),
                    session_id: signal_flow::SessionId("field-session".into()),
                }),
                flow_lifecycle: FlowLifecycle::Active,
            },
            signal_flow::CallerIdentity {
                flow_id: flow_ethos::FlowId("5e4de7".into()),
                aspect: Aspect::Field,
                model_name: flow_ethos::ModelName("haiku".into()),
            },
        )
        .expect("sender registered");
    assert!(matches!(
        fixture
            .nexus
            .store
            .address_taking(&sender_address, "5e4de7", None, 0)
            .unwrap(),
        crate::store::metaflow::AddressTaking::Takes(_)
    ));
    assert!(
        fixture
            .nexus
            .store
            .awaken_metaflow(&sender_address, "5e4de7", 0)
            .unwrap()
    );
    // Herdr shows the sender's pane.
    let script = fs::read_to_string(&fixture.snapshot_program).unwrap();
    let sender_agent = r#"{"agent":"claude","agent_status":"working","name":"sender-agent","pane_id":"w5:p1","terminal_id":"term-sender","workspace_id":"w5"}"#;
    FixtureExecutable {
        path: fixture.snapshot_program.clone(),
    }
    .install(&script.replace(r#""agents":[]"#, &format!(r#""agents":[{sender_agent}]"#)));

    // The process that sends runs in the sender's pane, its pane ID alone
    // marked, as in Herdr's default session.
    let sender = super::MarkedProcess::spawn("sleep", &["30"], "w5:p1");
    let sender_process = FlowStore::process_identity_for_pid(sender.0.id()).unwrap();
    assert_eq!(
        fixture
            .nexus
            .dispatch_metaflow_peer(
                signal_flow::Input::Identify(sender_process.clone()),
                Some(&message)
            )
            .response,
        Output::Identified(sender_address.clone())
    );
    // A process in no launched seat's pane names no one.
    let stranger = super::MarkedProcess::spawn("sleep", &["30"], "w8:p8");
    let stranger_process = FlowStore::process_identity_for_pid(stranger.0.id()).unwrap();
    assert!(matches!(
        fixture
            .nexus
            .dispatch_metaflow_peer(
                signal_flow::Input::Identify(stranger_process),
                Some(&message)
            )
            .response,
        Output::Refused(signal_flow::Refusal::Unidentified(_))
    ));

    // The seat the Order is for: Asleep, or left Awake as its Stopped flow.
    let at = address(Model::Sol);
    let past = if recipient == State::Asleep {
        vec!["abc123"]
    } else {
        vec![]
    };
    fixture
        .nexus
        .store
        .seed_metaflow(metaflow(Model::Sol, recipient, past, vec![]));
    let Output::Locked(lock) = fixture
        .nexus
        .dispatch_metaflow_peer(
            signal_flow::Input::Lock(Lock_Data {
                first_address: sender_address.clone(),
                second_address: at.clone(),
            }),
            Some(&message),
        )
        .response
    else {
        panic!("the identified sender locks the recipient")
    };
    let before = fixture.nexus.store.read_send_outcomes().unwrap();
    let deliver = Deliver_Data {
        lock,
        deliver_key: super::deliver_key(11),
        sendable_message: super::sendable_message(Message::MiddleAbrupt(Request::Order(
            "do not start another seat".into(),
        ))),
    };
    for _ in 0..2 {
        assert_eq!(
            fixture
                .nexus
                .dispatch_metaflow_peer(
                    signal_flow::Input::Deliver(deliver.clone()),
                    Some(&message),
                )
                .response,
            Output::Down(at.clone()),
        );
    }
    assert!(stored(&fixture, Model::Sol).queue.0.is_empty());
    assert_eq!(fixture.nexus.store.read_send_outcomes().unwrap(), before);
}

#[test]
fn deliver_all_reports_down_and_preserves_the_existing_queue() {
    use crate::metaflow::DispatchesMetaflowPeer;
    use crate::sending::SendsRequests;
    use crate::store::metaflow::TakesLaunchAddress;
    use crate::store::{FlowStore, ReadsFlowMemory};
    use signal_flow::{
        CallerIdentity, EndpointSelection, FlowLifecycle, FlowNode, FlowOrigin, HarnessKind,
        HerdrRoute, HerdrRouteSelection, Origin, Output,
    };

    let fixture = NexusFixture::new();
    let (_message_child, message) = message_peer(&fixture);
    let sender_address = Address {
        aspect: Aspect::Field,
        topic: flow_ethos::Topic("flow".into()),
        model: Model::Terra,
    };
    let route = HerdrRoute {
        herdr_session_name: signal_flow::HerdrSessionName("messaging-build".into()),
        herdr_agent_name: signal_flow::HerdrAgentName("sender-agent".into()),
        herdr_pane_id: signal_flow::HerdrPaneId("w5:p1".into()),
        herdr_terminal_id: signal_flow::HerdrTerminalId("term-sender".into()),
    };
    fixture
        .nexus
        .store
        .register_flow_in_role(
            FlowNode {
                flow_id: flow_ethos::FlowId("deliver-all-sender".into()),
                session_id: signal_flow::SessionId("deliver-all-sender-session".into()),
                harness_kind: HarnessKind::Claude,
                endpoint_selection: EndpointSelection::Unavailable,
                herdr_route_selection: HerdrRouteSelection::Available(route),
                origin: Origin::Flow(FlowOrigin {
                    flow_id: flow_ethos::FlowId("parent".into()),
                    session_id: signal_flow::SessionId("parent-session".into()),
                }),
                flow_lifecycle: FlowLifecycle::Active,
            },
            CallerIdentity {
                flow_id: flow_ethos::FlowId("deliver-all-sender".into()),
                aspect: Aspect::Field,
                model_name: flow_ethos::ModelName("haiku".into()),
            },
        )
        .expect("sender registered");
    fixture
        .nexus
        .store
        .address_taking(&sender_address, "deliver-all-sender", None, 0)
        .unwrap();
    fixture
        .nexus
        .store
        .awaken_metaflow(&sender_address, "deliver-all-sender", 0)
        .unwrap();
    fixture.set_agents(vec![serde_json::json!({
        "agent":"claude",
        "agent_status":"working",
        "name":"sender-agent",
        "pane_id":"w5:p1",
        "terminal_id":"term-sender",
        "workspace_id":"w5"
    })]);
    let sender = super::MarkedProcess::spawn("sleep", &["30"], "w5:p1");
    let sender_process = FlowStore::process_identity_for_pid(sender.0.id()).unwrap();
    assert_eq!(
        fixture
            .nexus
            .dispatch_metaflow_peer(
                signal_flow::Input::Identify(sender_process.clone()),
                Some(&message)
            )
            .response,
        Output::Identified(sender_address),
    );

    let empty = address(Model::Sol);
    fixture
        .nexus
        .store
        .seed_metaflow(metaflow(Model::Sol, State::Asleep, vec![], vec![]));
    assert_eq!(
        fixture.nexus.deliver_all(empty.clone()),
        Output::Down(empty.clone())
    );

    // With no launch record the sleeping seat cannot be woken. DeliverAll
    // must preserve its queued work and report that it remains queued.
    let queued = address(Model::Luna);
    let request = Request::Order("retain this request".into());
    fixture.nexus.store.seed_metaflow(metaflow(
        Model::Luna,
        State::Asleep,
        vec![],
        vec![request.clone()],
    ));
    assert_eq!(
        fixture.nexus.deliver_all(queued.clone()),
        Output::Down(queued.clone())
    );
    assert_eq!(
        fixture
            .nexus
            .store
            .metaflow(&queued)
            .unwrap()
            .unwrap()
            .queue,
        flow_ethos::Queue(vec![request.clone().unsent()]),
    );
}

/// A process spawned for a test, killed when it is dropped.
pub(super) struct SpawnedProcess(pub(super) std::process::Child);

impl Drop for SpawnedProcess {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// The child whose pid its parent wrote at `written`, read at each change
/// in that file's directory until it is there, bounded.
fn child_written_at(written: &std::path::Path) -> signal_flow::Process {
    use crate::event_wait::AwaitsDirectory;
    use crate::store::{FlowStore, ReadsFlowMemory};
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    let child = || {
        fs::read_to_string(written)
            .ok()?
            .trim()
            .parse::<u32>()
            .ok()
            .and_then(FlowStore::process_identity_for_pid)
    };
    let directory = written.parent().expect("the pid file's directory");
    assert!(
        directory.until_holds(deadline, &mut || child().is_some()),
        "the child started"
    );
    child().expect("the child started")
}

/// A Codex thread on a shared app-server sends through an MCP send server
/// the app-server runs for it: a process in no pane, whose only account of
/// its flow is the thread id Codex stamped on the call. Message names that
/// process and the thread; Flow trusts it only as the configured send
/// server under its paired app-server (here the test process itself), and
/// names the metaflow Awake as the Codex flow it recorded on that thread.
#[test]
fn a_trusted_send_server_identifies_the_awake_flow_of_its_codex_thread() {
    use crate::metaflow::DispatchesMetaflowPeer;
    use crate::store::metaflow::TakesLaunchAddress;
    use crate::store::{FlowStore, ReadsFlowMemory};
    use signal_flow::{IdentifyThread_Data, Output};

    let fixture = NexusFixture::new();
    let (_message_child, message) = message_peer(&fixture);
    let thread = "01a0fdcc-c1a1-7f43-8c23-06d41fa34438";
    let identify = |process: &signal_flow::Process, thread: &str, peer: &signal_flow::Process| {
        fixture
            .nexus
            .dispatch_metaflow_peer(
                signal_flow::Input::IdentifyThread(IdentifyThread_Data {
                    process: process.clone(),
                    native_session_id: signal_flow::NativeSessionId(thread.into()),
                }),
                Some(peer),
            )
            .response
    };

    // The send server: a child of the app-server, in no pane.
    let send_server = SpawnedProcess(
        std::process::Command::new("sleep")
            .arg("30")
            .env_remove("HERDR_PANE_ID")
            .env_remove("HERDR_SESSION")
            .spawn()
            .unwrap(),
    );
    let send_server_process = FlowStore::process_identity_for_pid(send_server.0.id()).unwrap();
    let send_server_executable = fs::canonicalize(format!("/proc/{}/exe", send_server.0.id()))
        .unwrap()
        .to_string_lossy()
        .into_owned();
    let app_server_executable = fs::canonicalize(std::env::current_exe().unwrap())
        .unwrap()
        .to_string_lossy()
        .into_owned();

    // Before Flow records a flow on the thread, the thread names no one,
    // whether or not a send server is configured.
    super::assert_unidentified(
        identify(&send_server_process, thread, &message),
        &send_server_process,
    );
    assert_eq!(
        fixture
            .nexus
            .store
            .configure_change(meta_signal_flow::ConfigurationChange::SendServers(vec![
                meta_signal_flow::ConfigureSendServer {
                    codex_app_server_binary: meta_signal_flow::CodexAppServerBinary(
                        app_server_executable
                    ),
                    mcp_send_server_binary: meta_signal_flow::McpSendServerBinary(
                        send_server_executable
                    ),
                },
            ]))
            .unwrap(),
        crate::store::ConfigurationCommit::Written
    );

    // The Codex flow Flow recorded on the thread, Awake at its Address. Its
    // TUI runs in a pane; the send server runs under the app-server, in none.
    let sender_address = Address {
        aspect: Aspect::Mind,
        topic: flow_ethos::Topic("flow".into()),
        model: Model::Luna,
    };
    let registration = fixture
        .nexus
        .store
        .register_flow_in_role(
            FlowNode {
                flow_id: flow_ethos::FlowId("41fa34".into()),
                session_id: signal_flow::SessionId(thread.into()),
                harness_kind: HarnessKind::Codex,
                endpoint_selection: EndpointSelection::Unavailable,
                herdr_route_selection: HerdrRouteSelection::Available(HerdrRoute {
                    herdr_session_name: signal_flow::HerdrSessionName("messaging-build".into()),
                    herdr_agent_name: signal_flow::HerdrAgentName("codex-agent".into()),
                    herdr_pane_id: signal_flow::HerdrPaneId("w6:p1".into()),
                    herdr_terminal_id: signal_flow::HerdrTerminalId("term-codex".into()),
                }),
                origin: Origin::Unbound,
                flow_lifecycle: FlowLifecycle::Active,
            },
            signal_flow::CallerIdentity {
                flow_id: flow_ethos::FlowId("41fa34".into()),
                aspect: Aspect::Mind,
                model_name: flow_ethos::ModelName("gpt-6.1-luna".into()),
            },
        )
        .unwrap();
    assert!(
        matches!(registration, crate::store::FlowRegistration::Registered(_)),
        "the Codex flow is registered: {registration:?}"
    );
    assert!(matches!(
        fixture
            .nexus
            .store
            .address_taking(&sender_address, "41fa34", None, 0)
            .unwrap(),
        crate::store::metaflow::AddressTaking::Takes(_)
    ));
    assert!(
        fixture
            .nexus
            .store
            .awaken_metaflow(&sender_address, "41fa34", 0)
            .unwrap()
    );

    // The trusted send server names the flow of its thread.
    assert_eq!(
        identify(&send_server_process, thread, &message),
        Output::ThreadIdentified(sender_address.clone())
    );
    // A thread Flow recorded for no flow names no one.
    super::assert_unidentified(
        identify(
            &send_server_process,
            "01a0fdcc-0000-7000-8000-000000000000",
            &message,
        ),
        &send_server_process,
    );
    super::assert_unidentified(
        identify(&send_server_process, "", &message),
        &send_server_process,
    );
    // The right thread from another executable names the same flow: the
    // thread is asked about, not the process. The shell writes its child's
    // pid once the child has started.
    let child_pid = tempfile::tempdir().unwrap();
    let child_pid_file = child_pid.path().join("child.pid");
    let shell = SpawnedProcess(
        std::process::Command::new("sh")
            .args(["-c", "sleep 30 & printf '%s' \"$!\" > \"$0\"; wait; :"])
            .arg(&child_pid_file)
            .spawn()
            .unwrap(),
    );
    let shell_process = FlowStore::process_identity_for_pid(shell.0.id()).unwrap();
    assert_eq!(
        identify(&shell_process, thread, &message),
        Output::ThreadIdentified(sender_address.clone())
    );
    let foreign_child = child_written_at(&child_pid_file);
    assert_eq!(
        identify(&foreign_child, thread, &message),
        Output::ThreadIdentified(sender_address.clone())
    );
    // Any caller may ask, the Message process or another.
    assert_eq!(
        identify(&send_server_process, thread, &send_server_process),
        Output::ThreadIdentified(sender_address.clone())
    );
    // The send server runs in no pane: pane identification names no one.
    super::assert_unidentified(
        fixture
            .nexus
            .dispatch_metaflow_peer(
                signal_flow::Input::Identify(send_server_process.clone()),
                Some(&message),
            )
            .response,
        &send_server_process,
    );

    // Once its metaflow sleeps, the thread names no one.
    assert!(
        fixture
            .nexus
            .store
            .sleep_metaflow(&sender_address, "41fa34")
            .unwrap()
    );
    super::assert_unidentified(
        identify(&send_server_process, thread, &message),
        &send_server_process,
    );
}

/// A seat launched into the pane Message's marked processes name: its
/// binding witnessed and acknowledged, its first prompt typed, and no answer
/// of its yet recorded.
fn launched_unanswered(fixture: &NexusFixture, launch_request_id: &str) -> super::StagedLaunch {
    let mut launch = fixture.staged_launch(launch_request_id, None);
    launch.pane.herdr_session_name = signal_flow::HerdrSessionName("messaging-build".into());
    launch.pane.herdr_pane_id = signal_flow::HerdrPaneId("w5:p1".into());
    launch.pane.herdr_agent_name = signal_flow::HerdrAgentName("sender-agent".into());
    launch.pane.herdr_terminal_id = signal_flow::HerdrTerminalId("term-sender".into());
    launch.binding.herdr_pane_binding = launch.pane.clone();
    launch.stage_to_ambiguity(&fixture.nexus);
    fixture.set_agents(vec![serde_json::json!({
        "agent":"codex","agent_status":"working","name":"sender-agent",
        "pane_id":"w5:p1","terminal_id":"term-sender","workspace_id":"w5"
    })]);
    launch
}

/// The living's rule is that a seat's first turn does real work: a seat
/// whose first tool call sends, before any answer of its is recorded, is
/// already identified at its Address and its Order is queued.
#[test]
fn a_launched_seat_sends_an_order_from_its_first_tool_call_before_any_answer() {
    use crate::metaflow::DispatchesMetaflowPeer;
    use crate::store::{FlowStore, ReadsFlowMemory, ReadsLaunchAttempt};
    use signal_flow::{Deliver_Data, LaunchAttemptPhase, Lock_Data, Output};

    let fixture = NexusFixture::new();
    let (_message_child, message) = message_peer(&fixture);
    let launch = launched_unanswered(&fixture, "first-turn-request");
    let sender_address = launch.profile.address.clone();
    assert_eq!(
        fixture
            .nexus
            .store
            .launch_attempt("first-turn-request")
            .unwrap()
            .unwrap()
            .launch_attempt_phase,
        LaunchAttemptPhase::PromptAmbiguous,
        "no answer of the seat is recorded"
    );

    let first_tool_call = super::MarkedProcess::spawn("sleep", &["30"], "w5:p1");
    let process = FlowStore::process_identity_for_pid(first_tool_call.0.id()).unwrap();
    assert_eq!(
        fixture
            .nexus
            .dispatch_metaflow_peer(signal_flow::Input::Identify(process), Some(&message))
            .response,
        Output::Identified(sender_address.clone())
    );
    claude_seat(&fixture, 40_000);
    let at = address(Model::Sol);
    fixture.nexus.store.seed_metaflow(metaflow(
        Model::Sol,
        State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into())),
        vec![],
        vec![],
    ));
    let Output::Locked(lock) = fixture
        .nexus
        .dispatch_metaflow_peer(
            signal_flow::Input::Lock(Lock_Data {
                first_address: sender_address.clone(),
                second_address: at.clone(),
            }),
            Some(&message),
        )
        .response
    else {
        panic!("the identified seat locks its recipient")
    };
    let order = Request::Order("Run the tier tests.".into());
    let response = fixture.nexus.dispatch_metaflow_peer(
        signal_flow::Input::Deliver(Deliver_Data {
            lock,
            deliver_key: super::deliver_key(12),
            sendable_message: super::sendable_message(Message::Soft(order.clone())),
        }),
        Some(&message),
    );
    let signal_flow::PrivateSendResponse::SendAccepted(accepted) = response.private_response else {
        panic!("the identified sender's message is admitted")
    };
    let metaflow = stored(&fixture, Model::Sol);
    let [entry] = metaflow.queue.0.as_slice() else {
        panic!("one logical entry is retained")
    };
    assert_eq!(entry.delivery_id, accepted.delivery_id);
    assert_eq!(entry.sent_by, SentBy::Sender(sender_address));
    assert_eq!(entry.delivery, flow_ethos::Delivery::Wake);
    assert_eq!(entry.message, Message::Soft(order));
}

/// A launch refused before it was confirmed gives the Address back as it
/// found it, keeping what was queued meanwhile; a flow that ends unconfirmed
/// gives back an Address that had no metaflow by removing it.
#[test]
fn an_unconfirmed_launch_that_fails_or_ends_leaves_no_awake_registration() {
    use crate::launching::LaunchesFlows;
    use crate::store::address_hold::HoldsLaunchAddress;
    use signal_flow::Output;

    let fixture = NexusFixture::new();
    // An Address that was Asleep: refused, it is Asleep again.
    let mut asleep = fixture.staged_launch("asleep-request", None);
    asleep.profile.address = address(Model::Sol);
    asleep.composed.launch_profile.address = address(Model::Sol);
    fixture.nexus.store.seed_metaflow(metaflow(
        Model::Sol,
        State::Asleep,
        vec!["abc123"],
        vec![Request::Order("A".into())],
    ));
    asleep.stage_to_ambiguity(&fixture.nexus);
    let held = stored(&fixture, Model::Sol);
    assert_eq!(
        held.state,
        State::Awake(flow_ethos::FlowId("908786".into()))
    );
    assert_eq!(
        held.past,
        flow_ethos::Past(vec![flow_ethos::FlowId("abc123".to_owned())])
    );
    let mut queued = held.clone();
    queued.queue.0.push(Request::Notice("B".into()).unsent());
    fixture.nexus.store.seed_metaflow(queued);

    assert_eq!(
        fixture
            .nexus
            .settle("asleep-request", Output::StartRejected(naming_refused())),
        Output::StartRejected(naming_refused())
    );
    assert_eq!(
        stored(&fixture, Model::Sol),
        metaflow(
            Model::Sol,
            State::Asleep,
            vec!["abc123"],
            vec![Request::Order("A".into()), Request::Notice("B".into())],
        )
    );
    assert_eq!(
        fixture.nexus.store.metaflow_awake_as("908786").unwrap(),
        None
    );
    assert_eq!(fixture.nexus.store.address_hold("908786").unwrap(), None);

    // An Address with no metaflow: the flow's pane goes before any answer.
    let fixture = NexusFixture::new();
    let mut absent = fixture.staged_launch("absent-request", None);
    let at = absent.profile.address.clone();
    absent.stage_to_ambiguity(&fixture.nexus);
    assert!(
        fixture
            .nexus
            .store
            .metaflow_awake_as("908786")
            .unwrap()
            .is_some()
    );
    assert!(fixture.nexus.store.record_exited("908786").unwrap());
    assert_eq!(fixture.nexus.store.metaflow(&at).unwrap(), None);
    assert_eq!(fixture.nexus.store.address_hold("908786").unwrap(), None);
}

/// A native rest stands while Herdr still shows a spinner. No terminal
/// idle or timer is required to keep a maintained seat resting.
#[test]
fn a_seat_herdr_shows_working_at_its_native_rest_stays_idle() {
    let fixture = NexusFixture::new();
    fixture.accept_pane_operations(
        vec![working_claude_agent(&fixture)],
        PromptFixture::Prompted("w1:p3"),
    );
    claude_seat(&fixture, 40_000);
    fixture.nexus.store.seed_metaflow(metaflow(
        Model::Sol,
        State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into())),
        vec![],
        vec![],
    ));
    maintain(&fixture, address(Model::Sol));
    assert_eq!(fixture.nexus.settle_stopped(CLAUDE_SEAT), AtStop::Idle);
    assert_eq!(
        stored(&fixture, Model::Sol).state,
        State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into()))
    );
    assert!(!closes(&fixture));
}

/// Every early exit names its reason: a seat still working after the wait
/// says so, as does a seat nothing holds Awake.
#[test]
fn a_stop_that_leaves_its_seat_names_why() {
    let fixture = NexusFixture::new();
    fixture.accept_pane_operations(
        vec![{
            let mut agent = claude_agent(&fixture);
            agent["agent_status"] = serde_json::Value::String("working".into());
            agent
        }],
        PromptFixture::Prompted("w1:p3"),
    );
    claude_seat(&fixture, 40_000);
    assert_eq!(
        fixture.nexus.settle_stopped(CLAUDE_SEAT),
        AtStop::Kept(KeptAtStop::NotAwake)
    );
    fixture.nexus.store.seed_metaflow(metaflow(
        Model::Sol,
        State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into())),
        vec![],
        vec![],
    ));
    fixture
        .nexus
        .store
        .record_observation(
            CLAUDE_SEAT,
            Some(crate::generated::memory::SeatStanding::Alive(
                crate::generated::memory::SeatActivity::Working,
            )),
        )
        .unwrap();
    assert!(matches!(
        fixture.nexus.settle_stopped(CLAUDE_SEAT),
        AtStop::Kept(KeptAtStop::InTurn)
    ));
    assert_eq!(
        stored(&fixture, Model::Sol).state,
        State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into()))
    );
}

/// A committed Stop answers and closes its peer before a post-report pane
/// write can block. The only release of that write is the peer's observed EOF.
#[test]
fn the_hook_has_its_answer_and_its_connection_closed_before_the_rest_wait_ends() {
    use crate::event_wait::AwaitsPath;
    use crate::{CarriesSignalFrames, Connection, ServesConnection};
    use std::io::Read;
    use std::os::unix::net::UnixStream;
    use std::time::{Duration, Instant};
    let fixture = NexusFixture::new();
    let release = fixture.directory.path().join("hook-closed");
    fixture.accept_pane_operations(
        vec![working_claude_agent(&fixture)],
        PromptFixture::Stalled("w1:p3", &release),
    );
    claude_seat(&fixture, 40_000);
    append_main_rows(&fixture, &[end_turn("confirmed-native-rest")]);
    let mut queued = metaflow(
        Model::Sol,
        State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into())),
        vec![],
        vec![],
    );
    queued.queue = flow_ethos::Queue(vec![Request::Order("socket-hook-test".into())].unsent());
    fixture.nexus.store.seed_metaflow(queued);
    let (peer, mut hook) = UnixStream::pair().unwrap();
    hook.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    let marker = "SOCKET-HOOK-assistant-marker-雪";
    let mut event = claude_stop(&fixture);
    let signal_flow::Event::Stopped(stop) = &mut event else {
        unreachable!()
    };
    stop.last_assistant_message_option =
        signal_flow::LastAssistantMessageOption(Some(marker.repeat(4096)));
    std::thread::scope(|scope| {
        let nexus = &fixture.nexus;
        let serving =
            scope.spawn(move || Connection::accepted(peer).unwrap().serve_ordinary(nexus));
        // On an I/O error, release the fixture before unwinding or joining.
        let receipt = (|| -> Result<_, String> {
            super::GreetsOrdinarySocket::greet_ordinary(&mut hook);
            hook.write_query(&signal_flow::Input::Report(signal_flow::Report_Data {
                flow_id: flow_ethos::FlowId(CLAUDE_SEAT.into()),
                process_option: None,
                event,
            }))?;
            let reply = hook.read_response()?;
            let eof = hook
                .read_to_end(&mut Vec::new())
                .map_err(|e| e.to_string())?;
            let entered = release
                .with_extension("entered")
                .appeared_by(Instant::now() + Duration::from_secs(5));
            Ok((reply, eof, entered))
        })();
        std::fs::write(&release, "").unwrap();
        drop(hook);
        serving.join().unwrap().unwrap();
        assert_eq!(receipt.unwrap(), (signal_flow::Output::Reported, 0, true));
    });
    use datom_codec::Datomizable;
    use protos::{Compactable, Protosizable};
    let metadata = fixture
        .nexus
        .read_events(flow_ethos::FlowId(CLAUDE_SEAT.into()))
        .datomize(vec![])
        .protosize()
        .compact();
    assert!(
        !metadata.contains(marker),
        "Report stores and serves metadata alone"
    );
    assert!(
        stored(&fixture, Model::Sol).queue.0.is_empty(),
        "the released write settled"
    );
}

/// A topic never dies: the Stop of the flow its metaflow is Awake as
/// records the metaflow Asleep in the same write, the flow in Past, so a
/// fresh Start may take the Address.
#[test]
fn the_stop_of_a_confirmed_seat_leaves_its_metaflow_asleep_to_wake_fresh() {
    use crate::store::metaflow::TakesLaunchAddress;
    let fixture = NexusFixture::new();
    fixture.nexus.store.seed_metaflow(metaflow(
        Model::Sol,
        State::Awake(flow_ethos::FlowId("abc123".into())),
        vec![],
        vec![],
    ));
    let launched = ended_claude(&fixture);
    let slept = stored(&fixture, Model::Sol);
    assert_eq!(slept.state, State::Asleep);
    assert_eq!(
        slept.past,
        flow_ethos::Past(vec![flow_ethos::FlowId("abc123".to_owned())])
    );
    let mut fresh = launched.profile.clone();
    fresh.launch_request_id = signal_flow::LaunchRequestId("fresh-after-stop".into());
    assert_eq!(
        fixture.nexus.store.launch_address_refusal(&fresh).unwrap(),
        None,
        "a fresh Start may take the Address"
    );
}

/// A Retired flow joins Past and stays down even with old queued work.
#[test]
fn a_retired_seat_stays_down_with_preexisting_queued_work() {
    let fixture = NexusFixture::new();
    fixture.nexus.store.seed_metaflow(metaflow(
        Model::Sol,
        State::Awake(flow_ethos::FlowId("abc123".into())),
        vec![],
        vec![],
    ));
    launched_claude_ended_by(&fixture, |store| {
        store.record_active("abc123").unwrap() && store.record_retired("abc123").unwrap()
    });
    let mut retired = stored(&fixture, Model::Sol);
    assert_eq!(retired.state, State::Asleep);
    assert_eq!(
        retired.past,
        flow_ethos::Past(vec![flow_ethos::FlowId("abc123".to_owned())])
    );
    retired
        .queue
        .0
        .push(Request::Order("Carry on.".into()).unsent());
    fixture.nexus.store.seed_metaflow(retired.clone());
    fixture.nexus.wake_due(retired.address.clone());
    assert_eq!(stored(&fixture, Model::Sol), retired);
}

/// At the Nexus's start every metaflow left Awake as an ended flow is
/// recorded Asleep; one Awake as a flow Flow holds no row for, as Bind
/// names, is left as it is.
#[test]
fn a_nexus_start_puts_every_metaflow_left_awake_as_an_ended_flow_to_sleep() {
    let fixture = NexusFixture::new();
    ended_claude(&fixture);
    fixture.nexus.store.seed_metaflow(metaflow(
        Model::Sol,
        State::Awake(flow_ethos::FlowId("abc123".into())),
        vec![],
        vec![],
    ));
    fixture.nexus.store.seed_metaflow(metaflow(
        Model::Luna,
        State::Awake(flow_ethos::FlowId("flow-0000000000000001".into())),
        vec![],
        vec![],
    ));
    fixture.nexus.recover_wakes();
    let rested = stored(&fixture, Model::Sol);
    assert_eq!(rested.state, State::Asleep);
    assert_eq!(
        rested.past,
        flow_ethos::Past(vec![flow_ethos::FlowId("abc123".to_owned())])
    );
    assert_eq!(
        stored(&fixture, Model::Luna).state,
        State::Awake(flow_ethos::FlowId("flow-0000000000000001".into()))
    );
}

fn naming_refused() -> signal_flow::StartRejection {
    signal_flow::StartRejection::NativeLaunchRefused(signal_flow::NativeLaunchRefusal {
        native_launch_stage: signal_flow::NativeLaunchStage::Naming,
        native_launch_failure: signal_flow::NativeLaunchFailure::NotReady,
    })
}

/// A whole fresh launch run by a wake, against fakes of everything outside
/// the Nexus: a Herdr that opens one pane (w7:p1), starts the harness the
/// Nexus asks for in it and reports it as Herdr 0.8.2 does (a Claude pane
/// with its session, a remote-resumed Codex pane with none), labels it and
/// lists it, and takes later work typed into a Claude pane as the user turn
/// it becomes in the session's transcript; a Claude-side Herdr server
/// socket that, given the typed first part, writes the user turn and the
/// flow's answer to the Claude transcript; and a Codex app-server that
/// opens one new thread, names it and reads its settings back.
pub(super) struct FreshWorld {
    pub(super) state: std::path::PathBuf,
}

const FRESH_THREAD: &str = "01a0b22c-f00d-7000-8000-00000000f7e5";
/// The threads of two Codex launches the start sweep meets: one started, one
/// under way.
const STARTED_THREAD: &str = "01a0b22c-f00d-7000-8000-0000007b8c9d";
const UNDER_WAY_THREAD: &str = "01a0b22c-f00d-7000-8000-0000008c9d0e";
const FRESH_CODEX_FLOW: &str = "f7e5a1";

/// One server-to-client WebSocket text frame, as `printf %b` octal escapes.
fn websocket_frame(json: &str) -> String {
    let mut bytes = vec![0x81];
    match u8::try_from(json.len()) {
        Ok(short) if short < 126 => bytes.push(short),
        _ => {
            bytes.push(126);
            bytes.extend_from_slice(&u16::try_from(json.len()).unwrap().to_be_bytes());
        }
    }
    bytes.extend_from_slice(json.as_bytes());
    bytes.iter().map(|byte| format!("\\{byte:03o}")).collect()
}

trait BuildsFreshWorld {
    /// Installs the fake Herdr, the Claude-side Herdr server socket for the
    /// session `fixture-session`, and the Codex app-server, all with empty
    /// state.
    fn fresh_world(&mut self, codex_title: &str) -> FreshWorld;
}

impl BuildsFreshWorld for NexusFixture {
    fn fresh_world(&mut self, codex_title: &str) -> FreshWorld {
        use crate::herdr::ConfiguresHerdrCli;
        let root = self.directory.path().to_path_buf();
        assert!(
            self.nexus
                .herdr
                .claude_sessions
                .directory
                .starts_with(&root)
        );
        let state = root.join("fresh-world");
        fs::create_dir_all(&state).unwrap();
        let claude_root = root.join("native-transcripts/claude/-home-li-primary");
        fs::create_dir_all(&claude_root).unwrap();
        let herdr = format!(
            r##"#!/bin/sh
{sessions}
{submitted}
S='{state}'
printf '%s\n' "$*" >> "$S/calls"
# The first pane is w7:p1 on terminal term-fresh; each later one is the next
# workspace, w8:p1 on term-fresh-8 and so on.
ws=$(cat "$S/workspace" 2>/dev/null || printf 7); pane="w$ws:p1"
term=term-fresh; [ "$ws" = 7 ] || term="term-fresh-$ws"
agent() {{
  harness=$(cat "$S/harness"); title=$(cat "$S/title" 2>/dev/null)
  session=''
  reported=$(cat "$S/report-session" 2>/dev/null || cat "$S/session")
  [ "$harness" = claude ] && session=$(printf ',"agent_session":{{"source":"herdr:claude","agent":"claude","kind":"id","value":"%s"}}' "$reported")
  printf '{{"name":"%s","agent":"%s","agent_status":"idle","workspace_id":"w%s","tab_id":"w%s:t1","pane_id":"%s","terminal_id":"%s","focused":false,"revision":1,"interactive_ready":true,"terminal_title_stripped":"%s"%s}}' "$(cat "$S/name")" "$harness" "$ws" "$ws" "$pane" "$term" "$title" "$session"
}}
# A restart world also shows the seat a restart replaces (OLD_AGENT, its
# harness OLD_PID in pane OLD_PANE) and lists the panes it made, so a pane
# with no agent yet is shown; a pane it closes is gone.
agents() {{
  list=; [ -f "$S/old-agent" ] && list=$(cat "$S/old-agent")
  [ -f "$S/harness" ] && list="${{list:+$list,}}$(agent)"
  printf '%s' "$list"
}}
panes() {{
  separator=
  if [ -f "$S/force-include-old-pane" ] && [ -f "$S/old-agent" ]; then
    printf '{{"pane_id":"%s","terminal_id":"term-old"}}' "$(cat "$S/old-pane")"
    separator=,
  fi
  [ -f "$S/restart-world" ] && [ -f "$S/workspace" ] && [ ! -f "$S/closed-$ws" ] && printf '%s{{"pane_id":"%s","terminal_id":"%s","workspace_id":"w%s","tab_id":"w%s:t1","focused":false,"agent_status":"unknown","revision":1}}' "$separator" "$pane" "$term" "$ws" "$ws"
}}
# The Bare proof uses the complete pinned SessionSnapshot. Only tests
# exercising that proof request it; other fake snapshot replies stay as-is.
bare_snapshot() {{
  focus=; workspaces=; tabs=; panes=; layouts=
  if [ -f "$S/bare-inventory-multitab" ] && [ -f "$S/workspace" ] && [ ! -f "$S/closed-$ws" ]; then
    rect='{{"x":0,"y":0,"width":80,"height":24}}'
    left='{{"x":0,"y":0,"width":40,"height":24}}'
    right='{{"x":40,"y":0,"width":40,"height":24}}'
    tab="w$ws:t1"; tab2="w$ws:t2"; p2="w$ws:p2"; p3="w$ws:p3"
    workspaces=$(printf '{{"workspace_id":"w%s","number":1,"label":"fixture","focused":false,"pane_count":3,"tab_count":2,"active_tab_id":"%s","agent_status":"unknown"}}' "$ws" "$tab")
    tabs=$(printf '{{"tab_id":"%s","workspace_id":"w%s","number":1,"label":"one","focused":false,"pane_count":2,"agent_status":"unknown"}},{{"tab_id":"%s","workspace_id":"w%s","number":2,"label":"two","focused":false,"pane_count":1,"agent_status":"unknown"}}' "$tab" "$ws" "$tab2" "$ws")
    pane_row='{{"pane_id":"%s","terminal_id":"%s","workspace_id":"w%s","tab_id":"%s","focused":false,"agent_status":"unknown","revision":1}}'
    panes=$(printf "$pane_row,$pane_row,$pane_row" "$pane" "$term" "$ws" "$tab" "$p2" "$term-2" "$ws" "$tab" "$p3" "$term-3" "$ws" "$tab2")
    layouts=$(printf '{{"workspace_id":"w%s","tab_id":"%s","zoomed":false,"area":%s,"focused_pane_id":"%s","panes":[{{"pane_id":"%s","focused":true,"rect":%s}},{{"pane_id":"%s","focused":false,"rect":%s}}],"splits":[{{"id":"split_0_root","direction":"right","ratio":0.5,"rect":%s}}]}},' "$ws" "$tab" "$rect" "$pane" "$pane" "$left" "$p2" "$right" "$rect")
    layouts="$layouts$(printf '{{"workspace_id":"w%s","tab_id":"%s","zoomed":true,"area":%s,"focused_pane_id":"%s","panes":[{{"pane_id":"%s","focused":true,"rect":%s}}],"splits":[]}}' "$ws" "$tab2" "$rect" "$p3" "$p3" "$rect")"
  elif [ -f "$S/workspace" ] && [ ! -f "$S/closed-$ws" ]; then
    tab="w$ws:t1"
    rect='{{"x":0,"y":0,"width":80,"height":24}}'
    focus=$(printf '"focused_workspace_id":"w%s","focused_tab_id":"%s","focused_pane_id":"%s",' "$ws" "$tab" "$pane")
    workspaces=$(printf '{{"workspace_id":"w%s","number":1,"label":"fixture","focused":true,"pane_count":1,"tab_count":1,"active_tab_id":"%s","agent_status":"unknown"}}' "$ws" "$tab")
    tabs=$(printf '{{"tab_id":"%s","workspace_id":"w%s","number":1,"label":"fixture","focused":true,"pane_count":1,"agent_status":"unknown"}}' "$tab" "$ws")
    panes=$(printf '{{"pane_id":"%s","terminal_id":"%s","workspace_id":"w%s","tab_id":"%s","focused":true,"agent_status":"unknown","revision":1}}' "$pane" "$term" "$ws" "$tab")
    layouts=$(printf '{{"workspace_id":"w%s","tab_id":"%s","zoomed":false,"area":%s,"focused_pane_id":"%s","panes":[{{"pane_id":"%s","focused":true,"rect":%s}}],"splits":[]}}' "$ws" "$tab" "$rect" "$pane" "$pane" "$rect")
  fi
  printf '{{"id":"cli:api:snapshot","result":{{"type":"session_snapshot","snapshot":{{%s"version":"0.9.5","protocol":22,"workspaces":[%s],"tabs":[%s],"panes":[%s],"layouts":[%s],"agents":[]}}}}}}\n' "$focus" "$workspaces" "$tabs" "$panes" "$layouts"
}}
# A process's end, awaited on its pidfd (util-linux waitpid): one already
# ended, a zombie included, is not waited for.
gone() {{
  waitpid --exited --timeout 30 "$1" > /dev/null 2>&1 || :
}}
case "$*" in
  *"workspace create"*)
    if [ -f "$S/workspace" ]; then ws=$((ws + 1)); fi; printf '%s' "$ws" > "$S/workspace"
    term=term-fresh; [ "$ws" = 7 ] || term="term-fresh-$ws"
    # These replies are deliberately damaged *after* the workspace exists.
    if [ -f "$S/workspace-create-missing-terminal" ]; then
      printf '{{"result":{{"workspace":{{"workspace_id":"w%s"}},"root_pane":{{"pane_id":"w%s:p1"}}}}}}\n' "$ws" "$ws"
      exit 0
    fi
    if [ -f "$S/workspace-create-unreadable" ]; then
      printf '%s\n' 'not JSON'; exit 0
    fi
    printf '{{"result":{{"workspace":{{"workspace_id":"w%s"}},"root_pane":{{"pane_id":"w%s:p1","terminal_id":"%s"}}}}}}\n' "$ws" "$ws" "$term" ;;
  *"pane run"*) sh -c "$6" > "$S/marker" ;;
  *"pane wait-output"*)
    line=$(grep -e FLOW_CLAUDE_ENV_READY_ -e FLOW_PANE_READY_ "$S/marker")
    if [ -f "$S/wrong-claude-readiness" ] || [ -f "$S/pane-not-ready" ]; then
      : > "$S/observed-wrong-claude-readiness"; line=unrelated-readiness
    fi
    printf '{{"result":{{"pane_id":"%s","matched_line":"%s"}}}}\n' "$pane" "$line" ;;
  *"agent start"*)
    printf '%s' "$5" > "$S/name"; harness=codex; prev=; resumed=
    for a in "$@"; do
      case "$prev" in
        --session-id) harness=claude; printf '%s' "$a" > "$S/session" ;;
        --resume) harness=claude; resumed=1; printf '%s' "$a" > "$S/session" ;;
        --name) printf '%s' "$a" > "$S/title" ;;
        resume) printf '%s' "$a" > "$S/session" ;;
      esac
      prev=$a
    done
    # A resume HOLD_START holds is held until RELEASE_START, START_HELD
    # telling the test it is held; RESUME_REFUSED refuses it.
    if [ -n "$resumed" ] && [ -f "$S/hold-start" ]; then
      : > "$S/start-held"
      timeout 20 sh -c ': < "$0"' "$S/release-start" || true
    fi
    if [ -n "$resumed" ] && [ -f "$S/resume-refused" ]; then printf '%s\n' '{{"id":"cli:agent:start","error":{{"code":"agent_start_failed","message":"resume refused"}}}}'; exit 1; fi
    # RESUME_REFUSED_ONCE refuses the next resume only.
    if [ -n "$resumed" ] && [ -f "$S/resume-refused-once" ]; then rm -f "$S/resume-refused-once"; printf '%s\n' '{{"id":"cli:agent:start","error":{{"code":"agent_start_failed","message":"resume refused once"}}}}'; exit 1; fi
    # REPORT_SESSION_ONCE is the session the next resumed pane reports; a
    # later one reports its own.
    if [ -n "$resumed" ] && [ -f "$S/reported-once" ]; then rm -f "$S/reported-once" "$S/report-session"; fi
    if [ -n "$resumed" ] && [ -f "$S/report-session-once" ]; then mv "$S/report-session-once" "$S/report-session"; : > "$S/reported-once"; fi
    # A resume started while an earlier resumed harness, or the old one,
    # still runs is written to OVERLAP.
    if [ -n "$resumed" ]; then
      for p in $(cat "$S/resumed-pids" "$S/old-pid" 2>/dev/null); do
        if [ -e "/proc/$p" ] && ! grep -q ') Z' "/proc/$p/stat" 2>/dev/null; then printf '%s\n' "$p" >> "$S/overlap"; fi
      done
    fi
    printf '%s' "$harness" > "$S/harness"
    # A resumed Claude runs `--resume <session>` in the pane's foreground,
    # marked as Herdr marks a pane's processes; its hook (HOOK_PID) is a
    # child whose environment is scrubbed.
    if [ -n "$resumed" ]; then
      HERDR_PANE_ID="$pane" HERDR_SESSION=fixture-session sh -c 's=$(command -v sleep); env -i "$s" 120 & printf "%s" "$!" > "$0"; sleep 120; :' "$S/hook-pid" --resume "$(cat "$S/session")" < /dev/null > /dev/null 2>&1 &
      printf '%s' "$!" > "$S/pid"
      printf '%s\n' "$!" >> "$S/resumed-pids"
      p=$!; birth=$(awk '{{print $22}}' "/proc/$p/stat")
      mkdir -p '{registry}'
      printf '{{"sessionId":"%s","pid":%s,"procStart":"%s"}}' "$(cat "$S/session")" "$p" "$birth" > '{registry}'/"$p.json"

    fi
    # REFUSED_AFTER_START refuses every resume once its harness runs in the
    # pane; REFUSED_AFTER_START_ONCE the next one only.
    if [ -n "$resumed" ] && [ -f "$S/refused-after-start" ]; then printf '%s\n' '{{"id":"cli:agent:start","error":{{"code":"timeout","message":"refused after the harness started"}}}}'; exit 1; fi
    if [ -n "$resumed" ] && [ -f "$S/refused-after-start-once" ]; then rm -f "$S/refused-after-start-once"; printf '%s\n' '{{"id":"cli:agent:start","error":{{"code":"timeout","message":"refused once after the harness started"}}}}'; exit 1; fi
    # The Codex TUI runs `resume <thread>` in the pane's foreground.
    if [ "$harness" = codex ]; then
      sh -c 'sleep 120; :' resume "$(cat "$S/session")" < /dev/null > /dev/null 2>&1 &
      printf '%s' "$!" > "$S/pid"
    fi
    if [ "$harness" = claude ]; then
      printf '{{"type":"custom-title","customTitle":"%s","sessionId":"%s"}}\n' "$(cat "$S/title")" "$(cat "$S/session")" >> '{claude_root}/'"$(cat "$S/session")"'.jsonl'
    fi
    # As Herdr 0.8.2 does, a Codex start returns only once the agent is idle:
    # with START_WAITS, a start that meets a running turn (TURN_STARTED, the
    # test having seen a turn/start reach the app-server) waits for its end,
    # which no fixture turn has, and times out as Herdr does. START_REFUSED
    # then refuses the start.
    if [ "$harness" = codex ] && [ -f "$S/start-waits" ] && [ -f "$S/turn-started" ]; then
      printf '%s\n' '{{"id":"cli:agent:start","error":{{"code":"timeout","message":"timed out waiting for agent startup"}}}}'; exit 1
    fi
    if [ "$harness" = codex ] && [ -f "$S/start-refused" ]; then printf '%s\n' '{{"id":"cli:agent:start","error":{{"code":"agent_start_failed","message":"refused after the first turn"}}}}'; exit 1; fi
    if [ "$harness" = claude ] && [ -f "$S/unreadable-claude-start-reply" ]; then
      printf '%s\n' 'not a JSON reply'; exit 0
    fi
    printf '{{"result":{{"agent":{{"name":"%s"}}}}}}\n' "$5" ;;
  *"agent wait"*)
    # A pane whose turn runs is not at rest.
    if [ -f "$S/turn-started" ]; then printf '%s\n' '{{"id":"cli:agent:wait","error":{{"code":"timeout","message":"timed out"}}}}'; exit 1; fi
    printf '%s\n' '{{"result":{{"status":"idle"}}}}' ;;
  *"agent get"*) printf '{{"result":{{"agent":%s}}}}\n' "$(agent)" ;;
  *"api snapshot"*)
    if [ -f "$S/bare-inventory-post" ] && [ -f "$S/closed-$ws" ]; then
      : > "$S/bare-inventory-certified"; cat "$S/bare-inventory-post"; exit 0
    fi
    if [ -f "$S/bare-inventory" ] && [ -f "$S/workspace" ]; then
      if [ ! -f "$S/bare-inventory-after-close" ] || [ -f "$S/closed-$ws" ]; then
        : > "$S/bare-inventory-replied"; cat "$S/bare-inventory"; exit 0
      fi
    fi
    if [ -f "$S/bare-inventory-full" ]; then bare_snapshot; exit 0; fi
    if [ -f "$S/restart-world" ]; then printf '{{"id":"cli:api:snapshot","result":{{"snapshot":{{"agents":[%s],"panes":[%s],"protocol":22,"version":"0.9.5"}},"type":"session_snapshot"}}}}\n' "$(agents)" "$(panes)"; else a=; [ -f "$S/harness" ] && a=$(agent); printf '{{"id":"cli:api:snapshot","result":{{"snapshot":{{"agents":[%s],"protocol":22,"version":"0.9.5"}},"type":"session_snapshot"}}}}\n' "$a"; fi ;;
  *"pane rename "*) printf '%s' "$6" > "$S/label"; printf '%s\n' '{{"result":{{}}}}' ;;
  *"pane report-metadata "*) printf '%s' "$9" > "$S/display-agent"; printf '%s\n' '{{"result":{{}}}}' ;;
  *"pane get "*) printf '{{"result":{{"pane":{{"pane_id":"%s","terminal_id":"%s","label":"%s","display_agent":"%s"}}}}}}\n' "$pane" "$term" "$(cat "$S/label")" "$(cat "$S/display-agent")" ;;
  *"workspace rename "*) printf '%s' "$6" > "$S/workspace-label-$5"; printf '%s\n' '{{"result":{{}}}}' ;;
  *"workspace get "*) printf '{{"result":{{"workspace":{{"workspace_id":"%s","label":"%s"}}}}}}\n' "$5" "$(cat "$S/workspace-label-$5" 2>/dev/null)" ;;
  *"pane process-info"*)
    if [ -f "$S/old-pane" ] && [ "$6" = "$(cat "$S/old-pane")" ]; then
      printf '{{"result":{{"process_info":{{"pane_id":"%s","foreground_processes":[{{"pid":%s}}]}}}}}}\n' "$6" "$(cat "$S/old-pid")"
    else
      printf '{{"result":{{"process_info":{{"pane_id":"%s","foreground_processes":[{{"pid":%s}}]}}}}}}\n' "$pane" "$(cat "$S/pid" 2>/dev/null || printf 1)"
    fi ;;
  *"pane close"*)
    [ -f "$S/watch-close" ] && printf '%s' "$5" > "$S/close-entered";
    # CLOSE_REFUSED refuses every close. A restart world's close takes the
    # pane and its harness down; with ORPHAN_ON_CLOSE the pane goes and the
    # harness of a restart's pane outlives it.
    if [ -f "$S/close-refused" ]; then printf '%s\n' '{{"error":{{"code":"pane_close_failed","message":"refused"}}}}' >&2; exit 1; fi
    if [ -f "$S/old-pane" ] && [ "$5" = "$(cat "$S/old-pane")" ]; then rm -f "$S/old-agent"; p=$(cat "$S/old-pid" 2>/dev/null); [ -n "$p" ] && kill "$p" 2>/dev/null && gone "$p"; fi
    if [ -f "$S/restart-world" ] && [ "$5" = "$pane" ]; then rm -f "$S/harness"; : > "$S/closed-$ws"; p=$(cat "$S/pid" 2>/dev/null); [ -n "$p" ] && [ ! -f "$S/orphan-on-close" ] && kill "$p" 2>/dev/null && gone "$p"; rm -f "$S/pid"; fi
    printf '%s\n' '{{"result":{{}}}}' ;;
  *"agent read"*) printf '%s\n' '❯ ' ;;
  *"agent prompt"*)
    # PROMPT_REFUSED: Herdr refuses every prompt into the pane before input.
    if [ -f "$S/prompt-refused" ]; then printf '%s\n' '{{"error":{{"code":"agent_blocked","message":"the agent is working"}}}}' >&2; exit 1; fi
    s=$(cat "$S/session"); t='{claude_root}/'"$s"'.jsonl'
    escaped=$(printf '%s' "$6" | sed ':a;N;$!ba;s/\\/\\\\/g;s/"/\\"/g;s/\n/\\n/g')
    # With rows-later, Claude has not yet written the user row: it is held
    # for the test to append once the prompt's hook has reported.
    row=$(printf '{{"type":"user","sessionId":"%s","uuid":"typed-%s","message":{{"content":"%s"}}}}' "$s" "$(wc -l < "$t")" "$escaped")
    if [ -f "$S/rows-later" ]; then printf '%s\n' "$row" > "$S/held-row"; else printf '%s\n' "$row" >> "$t"; fi
    submitted "$5" "$6"
    printf '{{"id":"cli:agent:prompt","result":{{"type":"agent_prompted","agent":%s}}}}\n' "$(agent)" ;;
  *) exit 64 ;;
esac
"##,
            sessions = self.session_listing(),
            submitted = self.submission_report(),
            state = state.display(),
            claude_root = claude_root.display(),
            registry = self.nexus.herdr.claude_sessions.directory.display(),
        );
        FixtureExecutable {
            path: self.snapshot_program.clone(),
        }
        .install(&herdr);

        // The Claude-side Herdr server: the typed part becomes the user turn,
        // and the flow answers it, in the session's own transcript.
        let socket = root.join("fresh-herdr.sock");
        let listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
        let served_state = state.clone();
        let served_root = claude_root.clone();
        std::thread::spawn(move || {
            use std::io::{BufRead, Write};
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { return };
                let mut line = String::new();
                if std::io::BufReader::new(&stream)
                    .read_line(&mut line)
                    .is_err()
                {
                    continue;
                }
                let request: serde_json::Value = serde_json::from_str(&line).unwrap_or_default();
                // A title readback's subscription to the pane's events is
                // started and announces nothing: the fresh seat shows its
                // title at the first read.
                if request.get("method").and_then(serde_json::Value::as_str)
                    == Some("events.subscribe")
                {
                    let _ = stream.write_all(
                        b"{\"id\":\"flow-nexus:title\",\"result\":{\"type\":\"subscription_started\"}}\n",
                    );
                    // A standing session stream outlives title readback. Let
                    // other ordinary calls proceed while the client holds it.
                    std::thread::spawn(move || {
                        use std::io::Read;
                        let _ = stream.read(&mut [0_u8; 1]);
                    });
                    continue;
                }
                let text = request
                    .pointer("/params/text")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or_default();
                let session = fs::read_to_string(served_state.join("session")).unwrap_or_default();
                // One opt-in pause at the actual startup socket before it
                // writes transcript evidence or replies, not at the later
                // CLI queue-delivery path.
                if served_state.join("hold-startup-prompt").exists()
                    && !served_state.join("startup-prompt-held").exists()
                {
                    use crate::event_wait::AwaitsDirectory;
                    use std::time::{Duration, Instant};
                    fs::write(served_state.join("startup-prompt-held"), "").unwrap();
                    if !served_state
                        .until_holds(Instant::now() + Duration::from_secs(20), &mut || {
                            served_state.join("release-startup-prompt").exists()
                        })
                    {
                        continue;
                    }
                }
                if served_state.join("refuse-startup-prompt").exists() {
                    let _ = stream.write_all(
                        b"{\"id\":\"flow:prompt\",\"error\":{\"code\":\"agent_blocked\",\"message\":\"fixture refuses after Ack\"}}\n",
                    );
                    continue;
                }
                // Each first-prompt part the pane took, one line each.
                let _ = fs::OpenOptions::new()
                    .append(true)
                    .create(true)
                    .open(served_state.join("startup-prompts"))
                    .and_then(|mut file| writeln!(file, "{session}"));
                // With STARTUP_ROWS_LATER, Claude has not yet written the
                // part's rows when Herdr answers: they are held for the test
                // to append.
                let written = if served_state.join("startup-rows-later").exists() {
                    served_state.join("held-startup-rows")
                } else {
                    served_root.join(format!("{session}.jsonl"))
                };
                let rows = [
                    serde_json::json!({"type":"user","sessionId":session,"message":{"role":"user","content":text}}),
                    serde_json::json!({"type":"assistant","sessionId":session,"uuid":"fresh-answer","message":{"model":"claude-fixture","content":[{"type":"text","text":"Woken."}]}}),
                ];
                let _ = fs::OpenOptions::new()
                    .append(true)
                    .create(true)
                    .open(written)
                    .and_then(|mut file| rows.iter().try_for_each(|row| writeln!(file, "{row}")));
                let _ = stream.write_all(
                    b"{\"id\":\"flow:prompt\",\"result\":{\"type\":\"agent_prompted\"}}\n",
                );
            }
        });
        self.list_herdr_sessions(&[("fixture-session", socket)]);

        // The Codex app-server: the send-tool probe, the opening (which
        // names the thread), the Title's naming and the settings readback
        // with the first turn a fresh launch makes, in that order, each its
        // own proxy; with START_REFUSED, the account of the thread whose
        // start was refused in place of the naming. Each connection's client
        // frames are kept (record-N), and its start is logged among the
        // Herdr calls. The opening connection is subscribed to the thread it
        // started and stays open; every connection is held until the client
        // closes it.
        let invocations = state.join("codex-invocations");
        let opened = |id: u64| {
            websocket_frame(
                &serde_json::json!({"id":id,"result":{"thread":{"id":FRESH_THREAD},"model":"fixture-model","reasoningEffort":"medium","instructionSources":[]}})
                    .to_string(),
            )
        };
        let initialized = websocket_frame(r#"{"id":1,"result":{}}"#);
        let probe = [
            initialized.clone(),
            websocket_frame(
                r#"{"id":2,"error":{"code":-32600,"message":"thread/start.dynamicTools requires experimentalApi capability"}}"#,
            ),
        ]
        .concat();
        let named = |id: u64| {
            websocket_frame(
                &serde_json::json!({"id":id,"result":{"thread":{"id":FRESH_THREAD,"name":codex_title}}})
                    .to_string(),
            )
        };
        let opening = [
            initialized.clone(),
            opened(2),
            websocket_frame(r#"{"id":3,"result":{}}"#),
            named(4),
            websocket_frame(r#"{"id":5,"result":{}}"#),
        ]
        .concat();
        let naming = [
            initialized.clone(),
            websocket_frame(r#"{"id":2,"result":{}}"#),
            named(3),
        ]
        .concat();
        // The readback, then the FlowId told the seat, then its first turn.
        let readback = [
            initialized.clone(),
            opened(2),
            websocket_frame(r#"{"id":3,"result":{}}"#),
        ]
        .concat();
        let turn = websocket_frame(r#"{"id":4,"result":{"turn":{"id":"turn-fresh"}}}"#);
        let initialized_again = initialized.clone();
        let account = [
            initialized,
            websocket_frame(r#"{"id":2,"result":{"data":[]}}"#),
            websocket_frame(r#"{"id":3,"result":{}}"#),
        ]
        .concat();
        // The thread of a refused start, once archived, is deleted on a
        // connection of its own.
        let deleted = [
            initialized_again,
            websocket_frame(r#"{"id":2,"result":{}}"#),
        ]
        .concat();
        let app_server = root.join("fresh-codex");
        FixtureExecutable {
            path: app_server.clone(),
        }
        .install(&format!(
            "#!/bin/sh\nS='{state}'\nn=$(cat '{counter}' 2>/dev/null || printf 0); n=$((n + 1)); printf '%s' \"$n\" > '{counter}'\nprintf 'app-server connection %s\\n' \"$n\" >> \"$S/calls\"\nwhile IFS= read -r line; do line=$(printf '%s' \"$line\" | tr -d '\\r'); [ -z \"$line\" ] && break; done\nexec 3<&0; cat <&3 > \"$S/record-$n\" &\nprintf '%b' 'HTTP/1.1 101 Switching Protocols\\r\\nUpgrade: websocket\\r\\nConnection: Upgrade\\r\\nSec-WebSocket-Accept: s3pPLMBiTxaQ9kYGzzhZRbK+xOo=\\r\\n\\r\\n'\ncase \"$n\" in\n  1) printf '%b' '{probe}' ;;\n  2) printf '%b' '{opening}' ;;\n  3) if [ -f \"$S/start-refused\" ]; then printf '%b' '{account}'; else printf '%b' '{naming}'; fi ;;\n  4) if [ -f \"$S/start-refused\" ]; then printf '%b' '{deleted}'; else printf '%b' '{readback}{turn}'; fi ;;\n  *) exit 1 ;;\nesac\nwait\n",
            state = state.display(),
            counter = invocations.display(),
        ));
        self.nexus
            .codex_endpoints
            .edit()
            .legacy_mut(flow_ethos::CodexServer::First)
            .client_path = app_server;
        // A Codex TUI is started only against an absolute endpoint socket.
        self.nexus
            .codex_endpoints
            .edit()
            .legacy_mut(flow_ethos::CodexServer::First)
            .socket = root.join("codex.sock").to_string_lossy().into_owned();
        let endpoints = (*self.nexus.codex_endpoints.current()).clone();
        let flows = root.join("flows");
        let herdr = std::mem::replace(
            &mut self.nexus.herdr,
            crate::herdr::HerdrCli::at(self.snapshot_program.clone(), flows),
        );
        self.nexus.herdr = herdr.with_codex_endpoints(endpoints);
        FreshWorld { state }
    }
}

fn configure_secondary_model(fixture: &NexusFixture, native: &str) {
    use crate::store::SeedsConfiguration;
    // A wake reads its model's model from the committed configuration,
    // which exists once the Nexus family is declared.
    let settings = crate::store::DefaultConfiguration {
        home: fixture.directory.path().join("home"),
        runtime_directory: fixture.directory.path().join("runtime"),
    }
    .configuration();
    fixture
        .nexus
        .store
        .configure_change(meta_signal_flow::ConfigurationChange::Nexus(
            meta_signal_flow::ConfigureNexus {
                source_root: flow_ethos::SourceRoot(
                    fixture.directory.path().to_string_lossy().into_owned(),
                ),
                first_codex_endpoint: settings.stable_codex,
                second_codex_endpoint: settings.next_codex,
                harness_profiles: flow_ethos::HarnessProfiles(settings.harness_profile_vector),
                meta_aspects: flow_ethos::MetaAspects(settings.meta_aspects),
                message_nexus_path_option: Some(flow_ethos::MessageNexusPath(
                    settings.message_nexus_path.clone(),
                )),
                message_nexus_binary_option: Some(flow_ethos::MessageNexusBinary(
                    "/fixture/message-nexus".into(),
                )),

                curriculum_nexus_path: meta_signal_flow::CurriculumNexusPath(
                    "/fixture/curriculum.sock".into(),
                ),
                lease: flow_ethos::Lease(30),
                presentation_prompt_option: None,
                herdr_session_name: signal_flow::HerdrSessionName("fixture-session".into()),
                herdr_config_root: meta_signal_flow::HerdrConfigRoot(
                    fixture
                        .directory
                        .path()
                        .join("herdr-config")
                        .to_string_lossy()
                        .into_owned(),
                ),
            },
        ))
        .expect("Nexus configured");
    fixture
        .nexus
        .store
        .configure_change(meta_signal_flow::ConfigurationChange::Models(vec![
            meta_signal_flow::ConfigureModel {
                model: Model::Sol,
                native: meta_signal_flow::Native(native.into()),
            },
        ]))
        .expect("model configured");
}

/// The first-turn send of a fresh Codex launch, against the fresh world: a
/// Codex seat at SENDER whose first turn calls the send tool while the
/// launch submits it, and the sleeping Claude seat abc123 the call orders.
struct FirstTurnSend {
    world: FreshWorld,
    sender: LaunchProfile,
    recipient: Address,
}

/// The id of the first turn's tool call as the app-server sends it.
const FIRST_CALL_REQUEST: u64 = 77;
const FIRST_CALL_BODY: &str = "Wake and reply.";

fn first_call_key() -> crate::generated::send_tool::ToolCallKey {
    crate::generated::send_tool::ToolCallKey {
        thread_id: crate::generated::send_tool::ThreadId(FRESH_THREAD.into()),
        turn_id: crate::generated::send_tool::TurnId("turn-fresh".into()),
        call_id: crate::generated::send_tool::CallId("call-first".into()),
    }
}

trait SetsUpFirstTurnSend {
    /// The fresh world with the sender's first turn calling `send` towards
    /// `recipient`, Herdr's start and wait refusing a seat whose turn runs,
    /// the rollout and the FlowId claims a fresh Codex and a fresh Claude
    /// launch read.
    fn first_turn_send(&mut self, recipient: Address) -> FirstTurnSend;
}

impl SetsUpFirstTurnSend for NexusFixture {
    fn first_turn_send(&mut self, recipient: Address) -> FirstTurnSend {
        use crate::store::SeedsConfiguration;
        use crate::title::TitlesFlow;
        let sender = LaunchProfile {
            launch_request_id: signal_flow::LaunchRequestId("first-turn-send".into()),
            system_modules: signal_flow::SystemModules(vec![
                signal_flow::ModuleIdentity("spirit:core:0".into()),
                signal_flow::ModuleIdentity("intent:flow:0".into()),
            ]),
            prompt_modules: signal_flow::PromptModules(vec![signal_flow::ModuleIdentity(
                "knowledge:main-flow:0".into(),
            )]),
            flow_kind: signal_flow::FlowKind::Regular,
            tool_set: signal_flow::ToolSet::Default,
            address: Address {
                aspect: Aspect::Field,
                topic: flow_ethos::Topic("sendProof".into()),
                model: Model::Luna,
            },
            model_name: flow_ethos::ModelName("fixture-model".into()),
            effort: signal_flow::Effort("medium".into()),
            flow_id_option: None,
            remembering: signal_flow::Remembering::Predecessors(signal_flow::RememberingDepth(0)),
            herdr_session_name: signal_flow::HerdrSessionName("fixture-session".into()),
            leave_outs_option: None,
            instruction_prompt: signal_flow::InstructionPrompt("Call the send tool once.".into()),
        };
        let settings = crate::store::DefaultConfiguration {
            home: self.directory.path().join("home"),
            runtime_directory: self.directory.path().join("runtime"),
        }
        .configuration();
        self.nexus
            .store
            .configure_change(meta_signal_flow::ConfigurationChange::Nexus(
                meta_signal_flow::ConfigureNexus {
                    source_root: flow_ethos::SourceRoot(
                        self.directory.path().to_string_lossy().into_owned(),
                    ),
                    first_codex_endpoint: settings.stable_codex,
                    second_codex_endpoint: settings.next_codex,
                    harness_profiles: flow_ethos::HarnessProfiles(settings.harness_profile_vector),
                    meta_aspects: flow_ethos::MetaAspects(settings.meta_aspects),
                    message_nexus_path_option: Some(flow_ethos::MessageNexusPath(
                        settings.message_nexus_path.clone(),
                    )),
                    message_nexus_binary_option: Some(flow_ethos::MessageNexusBinary(
                        "/fixture/message-nexus".into(),
                    )),

                    curriculum_nexus_path: meta_signal_flow::CurriculumNexusPath(
                        "/fixture/curriculum.sock".into(),
                    ),
                    lease: flow_ethos::Lease(30),
                    presentation_prompt_option: None,
                    herdr_session_name: signal_flow::HerdrSessionName("fixture-session".into()),
                    herdr_config_root: meta_signal_flow::HerdrConfigRoot(
                        self.directory
                            .path()
                            .join("herdr-config")
                            .to_string_lossy()
                            .into_owned(),
                    ),
                },
            ))
            .expect("Nexus configured");
        self.nexus
            .store
            .configure_change(meta_signal_flow::ConfigurationChange::Models(vec![
                meta_signal_flow::ConfigureModel {
                    model: Model::Sol,
                    native: meta_signal_flow::Native("claude-fixture".into()),
                },
                meta_signal_flow::ConfigureModel {
                    model: Model::Luna,
                    native: meta_signal_flow::Native("fixture-model".into()),
                },
            ]))
            .expect("models configured");
        let first_part = self
            .nexus
            .composer
            .current()
            .compose(
                crate::composition::HarnessedProfile {
                    remembered_flows: crate::generated::starter::RememberedFlows(Vec::new()),
                    harness_kind: HarnessKind::Codex,
                    launch_profile: sender.clone(),
                },
                Vec::<signal_flow::LeaveOut>::new(),
            )
            .unwrap()
            .first_prompt_payload
            .prompt_part_vector[0]
            .prompt_part_text
            .clone();
        let title = sender
            .native_title(None, signal_flow::FlowId(FRESH_CODEX_FLOW.into()))
            .unwrap();
        let title = title.text().to_owned();
        let world = self.fresh_world(&title);
        // Herdr 0.8.2: `agent start` returns once the agent is idle, and
        // times out while a turn runs.
        fs::write(world.state.join("start-waits"), "").unwrap();
        let call = serde_json::json!({
            "id": FIRST_CALL_REQUEST,
            "method": "item/tool/call",
            "params": {
                "threadId": FRESH_THREAD,
                "turnId": "turn-fresh",
                "callId": "call-first",
                "tool": "send",
                "arguments": {
                    "target": {
                        "aspect": "Mind",
                        "topic": recipient.topic.0,
                        "model": format!("{:?}", recipient.model)
                    },
                    "kind": "Order",
                    "body": FIRST_CALL_BODY
                }
            }
        });
        fs::write(
            world.state.join("first-call"),
            websocket_frame(&call.to_string()),
        )
        .unwrap();
        let rollouts = self.directory.path().join("native-transcripts/codex");
        fs::create_dir_all(&rollouts).unwrap();
        let rows = [
            serde_json::json!({"type":"session_meta","payload":{"id":FRESH_THREAD}}),
            serde_json::json!({"type":"turn_context","payload":{"model":"fixture-model","effort":"medium","turn_id":"turn-fresh"}}),
            serde_json::json!({"type":"event_msg","payload":{"thread_id":FRESH_THREAD,"turn_id":"turn-fresh","item":{"type":"UserMessage","content":[{"type":"text","text":first_part.0}]}}}),
            serde_json::json!({"type":"response_item","payload":{"type":"message","role":"assistant","content":[{"type":"output_text","text":"Queued."}]}}),
        ];
        fs::write(
            rollouts.join(format!("rollout-{FRESH_THREAD}.jsonl")),
            rows.iter()
                .map(|row| format!("{row}\n"))
                .collect::<String>(),
        )
        .unwrap();
        // `flow-id codex` for the new thread, `flow-id claude` for a fresh
        // Claude session.
        FixtureExecutable {
            path: self.directory.path().join("native-transcripts/flow-id"),
        }
        .install(&format!(
            r#"#!/bin/sh
if [ "$1" = codex ]; then
  [ "$CODEX_SESSION_ID" = '{FRESH_THREAD}' ] || exit 2
  printf 'version=1\nharness=codex\nidentity={identity}\nalias={FRESH_CODEX_FLOW}\n' > "$3/.{FRESH_CODEX_FLOW}.flow-id"
  printf '{FRESH_CODEX_FLOW}\n'
  exit 0
fi
[ "$1" = claude ] && [ "$2" = --flows-root ] && [ "$4" = --parent-session ] || exit 2
identity=$(printf '%s' "$5" | tr -d -)
alias=$(printf '%s' "$identity" | cut -c1-6)
: > "$3/.$alias.flow-id.lock"
mkdir -p "$3/$alias"
printf 'version=1\nharness=claude\nidentity=%s\nalias=%s\nuuid-version=uuid-v5\n' "$identity" "$alias" > "$3/.$alias.flow-id"
printf '%s\n' "$alias"
"#,
            identity = FRESH_THREAD.replace('-', ""),
        ));
        FirstTurnSend {
            world,
            sender,
            recipient,
        }
    }
}

/// Stands for the app-server's view of the first turn: once any connection
/// has carried a `turn/start`, TURN_STARTED is written, which the fake Herdr
/// reads as a turn running. Returns the connection that carried it.
fn turn_started_when_requested(
    state: std::path::PathBuf,
) -> std::thread::JoinHandle<Option<std::path::PathBuf>> {
    use super::send_tool::ReadsClientFrames;
    std::thread::spawn(move || {
        use crate::event_wait::AwaitsDirectory;
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
        let started = || {
            (1..=6)
                .map(|n| state.join(format!("record-{n}")))
                .find(|record| {
                    record.client_messages().iter().any(|message| {
                        message.get("method").and_then(serde_json::Value::as_str)
                            == Some("turn/start")
                    })
                })
        };
        // Each frame a connection records is a write in the state directory.
        if !state.until_holds(deadline, &mut || started().is_some()) {
            return None;
        }
        let record = started();
        fs::write(state.join("turn-started"), "").unwrap();
        record
    })
}

/// The order of a fresh Codex launch as the app-server and Herdr saw it:
/// the connection that opened the thread is logged before the Codex
/// `agent start`, and the connection that carried the first `turn/start`
/// after it; the opening connection named the thread and started no turn.
trait ShowsCodexLaunchOrder {
    fn shows_thread_start_then_agent_start_then_turn_start(
        &self,
        turn_record: Option<std::path::PathBuf>,
    );
}

impl ShowsCodexLaunchOrder for FirstTurnSend {
    fn shows_thread_start_then_agent_start_then_turn_start(
        &self,
        turn_record: Option<std::path::PathBuf>,
    ) {
        use super::send_tool::ReadsClientFrames;
        let state = &self.world.state;
        assert_eq!(turn_record, Some(state.join("record-4")));
        let calls = fs::read_to_string(state.join("calls")).unwrap_or_default();
        let line_of = |needle: &str| {
            calls
                .lines()
                .position(|line| line.contains(needle))
                .unwrap_or_else(|| panic!("{needle} not among the calls: {calls}"))
        };
        let opening = line_of("app-server connection 2");
        let attach = line_of(&format!("resume {FRESH_THREAD}"));
        let turn = line_of("app-server connection 4");
        assert!(opening < attach && attach < turn, "{calls}");
        let methods = |record: &str| {
            state
                .join(record)
                .client_messages()
                .iter()
                .filter_map(|message| message.get("method")?.as_str().map(str::to_owned))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            methods("record-2"),
            [
                "initialize",
                "initialized",
                "thread/start",
                "thread/name/set",
                "thread/read",
                "thread/section/move"
            ]
        );
        assert_eq!(
            methods("record-4"),
            [
                "initialize",
                "initialized",
                "thread/resume",
                "thread/inject_items",
                "turn/start"
            ]
        );
        // The submission resumes the thread with the configuration it
        // started with, and with the FlowId, directory and socket its launch
        // named it by once it was opened.
        let config = |record: &str, method: &str| {
            state
                .join(record)
                .client_messages()
                .into_iter()
                .find(|message| {
                    message.get("method").and_then(serde_json::Value::as_str) == Some(method)
                })
                .and_then(|message| message.pointer("/params/config").cloned())
                .unwrap_or_else(|| panic!("{record} {method} has a config"))
        };
        let started = config("record-2", "thread/start");
        let resumed = config("record-4", "thread/resume");
        let mut named = started.as_object().expect("a config object").clone();
        for name in ["FLOW_ID", "FLOW_DIRECTORY", "FLOW_SOCKET"] {
            let key = format!("shell_environment_policy.set.{name}");
            assert!(named.get(&key).is_none(), "{key} is set only once named");
            let value = resumed
                .get(&key)
                .unwrap_or_else(|| panic!("{key} in {resumed}"));
            named.insert(key, value.clone());
        }
        assert_eq!(resumed, serde_json::Value::Object(named));
    }
}

/// A first turn that runs far longer than Herdr's start waits refuses
/// nothing: Herdr's start, waiting for an idle seat as Herdr 0.8.2 does,
/// meets the opened thread before any turn, and the bind before it too;
/// the turn starts after both and never ends here, and the launch is
/// Started all the same.
#[test]
fn a_codex_first_turn_starts_after_the_tui_attached_and_a_long_turn_refuses_nothing() {
    use crate::Dispatches;
    let mut fixture = NexusFixture::new();
    ended_claude(&fixture);
    let recipient = address(Model::Sol);
    fixture
        .nexus
        .store
        .seed_metaflow(metaflow(Model::Sol, State::Asleep, vec![], vec![]));
    let setup = fixture.first_turn_send(recipient);
    // The turn calls nothing and never ends.
    fs::remove_file(setup.world.state.join("first-call")).unwrap();
    let started = turn_started_when_requested(setup.world.state.clone());

    // This native-ordering witness uses the cfg(test) direct fixture path;
    // public StartProfile authority is covered by start_admission tests.
    let response = fixture
        .nexus
        .dispatch(signal_flow::Input::StartProfile(setup.sender.clone()));

    let calls = fs::read_to_string(setup.world.state.join("calls")).unwrap_or_default();
    let signal_flow::Output::Started(started_flow) = &response else {
        panic!("the launch completes: {response:?}; Herdr calls: {calls}");
    };
    assert_eq!(started_flow.flow_id.0, FRESH_CODEX_FLOW);
    setup.shows_thread_start_then_agent_start_then_turn_start(started.join().unwrap());
}

/// Sets the Codex server the next launch takes, through
/// Configure.DefaultCodexServer: the address has no faculty server of its
/// own, so it follows the default.
fn choose_codex_server(fixture: &NexusFixture, server: Option<flow_ethos::CodexServer>) {
    fixture
        .nexus
        .store
        .configure_change(meta_signal_flow::ConfigurationChange::DefaultCodexServer(
            server,
        ))
        .expect("the default Codex server configured");
}

/// Everything TakeDown weighs before it fences a live seat, read as it
/// stands: the address's competing effects, the seat's hold, row, birth and
/// bound process, and what Herdr shows of its pane and harness process.
fn take_down_custody(fixture: &NexusFixture, at: &Address, flow: &str) -> String {
    use crate::harness_reset::{FindsSeatProcesses, ReadsHarnessResetCustody};
    use crate::herdr::ReadsHerdrPanes;
    use crate::store::address_hold::HoldsLaunchAddress;
    use crate::store::down::RecordsDown;
    use crate::store::fresh_launch::TracksFreshLaunches;
    use crate::store::harness_reset::RecordsHarnessResets;
    use crate::waking::HoldsWakingMetaflows;
    let nexus = &fixture.nexus;
    let store = &nexus.store;
    let node = store.flow_node(flow).ok().flatten();
    let route = node
        .as_ref()
        .and_then(|node| match &node.herdr_route_selection {
            HerdrRouteSelection::Available(route) => Some(route.clone()),
            _ => None,
        });
    let shown = match (&node, &route) {
        (Some(node), Some(route)) => Some(nexus.herdr.harness_process(route, &node.session_id.0)),
        _ => None,
    };
    let foreground = route
        .as_ref()
        .map(|route| format!("{:?}", nexus.herdr.foreground_processes(route)));
    format!(
        "harness_reset={} refreshing={} unresolved_harness_reset={:?} fresh_cohort={:?} \
         competing_launch={:?} address_hold={:?} down={:?} metaflow={:?} \
         node_session={:?} lifecycle={:?} route={route:?} birth={:?} bound={:?} \
         shown={shown:?} foreground={foreground:?} presence={:?}",
        nexus.harness_reset.is_waking(at),
        nexus.refreshing.is_waking(at),
        nexus.unresolved_harness_reset_at(at).ok(),
        store.fresh_cohort(at).ok().map(|cohort| cohort.is_some()),
        store.down_has_competing_launch(at).ok(),
        store.address_hold(flow).ok().map(|hold| hold.is_some()),
        store.down(at).ok().map(|down| down.is_some()),
        store
            .metaflow(at)
            .ok()
            .flatten()
            .map(|metaflow| metaflow.state),
        node.as_ref().map(|node| node.session_id.0.clone()),
        node.as_ref().map(|node| node.flow_lifecycle.clone()),
        store
            .seat_birth(flow)
            .ok()
            .flatten()
            .map(|birth| birth.process),
        store.bound_process(at).ok().flatten(),
        node.as_ref().map(|node| nexus.herdr.pane_presence(node)),
    )
}

/// Declares the two Codex servers as the fixture's live endpoints hold
/// them, so the store that pins a launch sees the servers the launch uses.
fn declare_live_codex_servers(fixture: &NexusFixture) {
    use crate::store::SeedsConfiguration;
    let endpoints = fixture.nexus.codex_endpoints.current();
    let declared = |endpoint: &crate::codex::CodexEndpoint| flow_ethos::CodexEndpoint {
        client_path: flow_ethos::ClientPath(endpoint.client_path.to_string_lossy().into_owned()),
        home: flow_ethos::Home(endpoint.home.to_string_lossy().into_owned()),
        control_socket_path: flow_ethos::ControlSocketPath(endpoint.socket.clone()),
        model_name_vector: endpoint
            .model_names
            .iter()
            .cloned()
            .map(flow_ethos::ModelName)
            .collect(),
    };
    let settings = crate::store::DefaultConfiguration {
        home: fixture.directory.path().join("home"),
        runtime_directory: fixture.directory.path().join("runtime"),
    }
    .configuration();
    fixture
        .nexus
        .store
        .configure_change(meta_signal_flow::ConfigurationChange::Nexus(
            meta_signal_flow::ConfigureNexus {
                source_root: flow_ethos::SourceRoot(
                    fixture.directory.path().to_string_lossy().into_owned(),
                ),
                first_codex_endpoint: declared(endpoints.legacy(flow_ethos::CodexServer::First)),
                second_codex_endpoint: declared(endpoints.legacy(flow_ethos::CodexServer::Second)),
                harness_profiles: flow_ethos::HarnessProfiles(settings.harness_profile_vector),
                meta_aspects: flow_ethos::MetaAspects(settings.meta_aspects),
                message_nexus_path_option: Some(flow_ethos::MessageNexusPath(
                    settings.message_nexus_path.clone(),
                )),
                message_nexus_binary_option: Some(flow_ethos::MessageNexusBinary(
                    "/fixture/message-nexus".into(),
                )),
                curriculum_nexus_path: meta_signal_flow::CurriculumNexusPath(
                    "/fixture/curriculum.sock".into(),
                ),
                lease: flow_ethos::Lease(30),
                presentation_prompt_option: None,
                herdr_session_name: signal_flow::HerdrSessionName("fixture-session".into()),
                herdr_config_root: meta_signal_flow::HerdrConfigRoot(
                    fixture
                        .directory
                        .path()
                        .join("herdr-config")
                        .to_string_lossy()
                        .into_owned(),
                ),
            },
        ))
        .expect("both Codex servers declared");
}

/// One thread moved across the two Codex servers and back. Both servers
/// list its model, so only the chosen server decides where it goes. Its
/// first flow is launched on the second server: that app-server alone
/// opens and starts the thread, and the TUI attaches to its socket. Taken
/// down and started again with the first server chosen, the successor
/// opens on the first app-server and its TUI attaches there, while the
/// first flow stays pinned to the second.
#[test]
fn a_codex_thread_moves_to_the_second_server_and_back() {
    use super::send_tool::ReadsClientFrames;
    use crate::Dispatches;
    use crate::codex::CodexPlacement;
    use crate::herdr::ConfiguresHerdrCli;
    use crate::store::codex_server_pin::ReadsCodexPlacement;
    use flow_ethos::CodexServer;
    use signal_flow::{Input, Output};
    let mut fixture = NexusFixture::new();
    ended_claude(&fixture);
    let recipient = address(Model::Sol);
    fixture
        .nexus
        .store
        .seed_metaflow(metaflow(Model::Sol, State::Asleep, vec![], vec![]));
    let setup = fixture.first_turn_send(recipient);
    // Herdr as it is: its snapshot lists the panes, and a pane closed is
    // gone with the TUI that ran in it. Without that, TakeDown cannot prove
    // the across flow's pane closed and its harness ended, and refuses.
    fs::write(setup.world.state.join("restart-world"), "").unwrap();
    fs::remove_file(setup.world.state.join("first-call")).unwrap();
    let at = setup.sender.address.clone();
    // The way back is Start of the address, which launches what the
    // address declares: the permaflow is declared, as a living one is.
    maintain_without_prompt(&fixture, at.clone());
    let root = fixture.directory.path().to_path_buf();
    let first_state = setup.world.state.clone();

    // The second server: the same app-server, keeping its own state.
    let second_state = root.join("second-world");
    fs::create_dir_all(&second_state).unwrap();
    let second_app_server = root.join("second-codex");
    FixtureExecutable {
        path: second_app_server.clone(),
    }
    .install(
        &fs::read_to_string(root.join("fresh-codex"))
            .unwrap()
            .replace(
                &first_state.display().to_string(),
                &second_state.display().to_string(),
            ),
    );
    let second_socket = root
        .join("second-codex.sock")
        .to_string_lossy()
        .into_owned();
    {
        let endpoints = fixture.nexus.codex_endpoints.edit();
        let first_models = endpoints.legacy(CodexServer::First).model_names.clone();
        let second = endpoints.legacy_mut(CodexServer::Second);
        second.client_path = second_app_server;
        second.socket = second_socket.clone();
        second.model_names = first_models;
    }
    let first_socket = fixture
        .nexus
        .codex_endpoints
        .current()
        .legacy(flow_ethos::CodexServer::First)
        .socket
        .clone();
    let endpoints = (*fixture.nexus.codex_endpoints.current()).clone();
    let herdr = std::mem::replace(
        &mut fixture.nexus.herdr,
        crate::herdr::HerdrCli::at(fixture.snapshot_program.clone(), root.join("flows")),
    );
    fixture.nexus.herdr = herdr
        .with_codex_endpoints(endpoints)
        .with_codex_placements(fixture.nexus.store.clone());
    declare_live_codex_servers(&fixture);
    // Each server keeps its own transcripts: the across thread's rollout is
    // under the second server's root, where its app-server writes it.
    let second_transcripts = fixture
        .nexus
        .codex_endpoints
        .current()
        .legacy(flow_ethos::CodexServer::Second)
        .transcript_root
        .clone();
    fs::create_dir_all(&second_transcripts).unwrap();
    let rollout = format!("rollout-{FRESH_THREAD}.jsonl");
    fs::rename(
        root.join("native-transcripts/codex").join(&rollout),
        second_transcripts.join(&rollout),
    )
    .unwrap();
    let methods = |state: &std::path::Path| {
        fs::read_dir(state)
            .unwrap()
            .filter_map(Result::ok)
            .filter(|entry| entry.file_name().to_string_lossy().starts_with("record-"))
            .flat_map(|entry| entry.path().client_messages())
            .filter_map(|frame| frame.get("method")?.as_str().map(str::to_owned))
            .collect::<Vec<_>>()
    };
    let attaches = |socket: &str| {
        setup
            .world
            .calls()
            .lines()
            .filter(|line| {
                line.contains("agent start") && line.contains(&format!("--remote unix://{socket}"))
            })
            .count()
    };

    // Across: the first flow on the second server.
    choose_codex_server(&fixture, Some(CodexServer::Second));
    let across = fixture
        .nexus
        .dispatch(Input::StartProfile(setup.sender.clone()));
    let Output::Started(across) = &across else {
        panic!("across: {across:?}; Herdr calls: {}", setup.world.calls());
    };
    assert_eq!(across.flow_id.0, FRESH_CODEX_FLOW);
    let second_methods = methods(&second_state);
    assert!(
        second_methods.iter().any(|method| method == "thread/start")
            && second_methods.iter().any(|method| method == "turn/start"),
        "{second_methods:?}"
    );
    assert_eq!(methods(&first_state), Vec::<String>::new());
    assert_eq!(attaches(&second_socket), 1, "{}", setup.world.calls());
    assert_eq!(attaches(&first_socket), 0, "{}", setup.world.calls());

    // Back: down, then a fresh flow on the first server.
    let custody = take_down_custody(&fixture, &at, FRESH_CODEX_FLOW);
    let taken = fixture.nexus.dispatch(Input::TakeDown(at.clone()));
    assert_eq!(
        taken,
        Output::TakenDown(at.clone()),
        "custody before TakeDown: {custody}; Herdr calls: {}",
        setup.world.calls()
    );
    choose_codex_server(&fixture, Some(CodexServer::First));
    // The first app-server has not been met yet.
    assert!(!first_state.join("codex-invocations").exists());
    fs::write(first_state.join("codex-invocations"), "0").unwrap();
    install_codex_refusal_proof_controls(&fixture);
    script_another_codex_thread(&fixture, &setup);
    let back = fixture.nexus.dispatch(Input::Start(at.clone()));
    let Output::StartedDry(back) = back else {
        panic!("back: {back:?}; Herdr calls: {}", setup.world.calls());
    };
    assert_eq!(back.flow_id.0, NEXT_REFUSAL_FLOW);
    assert!(
        methods(&first_state)
            .iter()
            .any(|method| method == "thread/start"),
        "{:?}",
        methods(&first_state)
    );
    assert_eq!(attaches(&first_socket), 1, "{}", setup.world.calls());
    assert_eq!(attaches(&second_socket), 1, "{}", setup.world.calls());
    let live = fixture.nexus.codex_endpoints.current();
    let pinned = |server: CodexServer, endpoint: &crate::codex::CodexEndpoint| {
        CodexPlacement::Pinned(crate::codex::PinnedCodexEndpoint {
            server: meta_signal_flow::CodexEndpointKey::Legacy(server),
            client_path: endpoint.client_path.clone(),
            home: endpoint.home.clone(),
            socket: endpoint.socket.clone(),
        })
    };
    assert_eq!(
        fixture
            .nexus
            .store
            .codex_placement_of_flow(FRESH_CODEX_FLOW)
            .unwrap(),
        pinned(CodexServer::Second, live.legacy(CodexServer::Second))
    );
    assert_eq!(
        fixture
            .nexus
            .store
            .codex_placement_of_flow(NEXT_REFUSAL_FLOW)
            .unwrap(),
        pinned(CodexServer::First, live.legacy(CodexServer::First))
    );
}

/// A named endpoint uses exactly the same launch, attach and reconnect
/// placement as the legacy pair. The third endpoint comes only from Configure.
#[test]
fn a_third_configured_codex_endpoint_opens_the_thread_and_keeps_its_pin() {
    use super::send_tool::ReadsClientFrames;
    use crate::Dispatches;
    use crate::codex::{
        CodexAdapterUnavailable, CodexPlacement, CodexServerUnserved, CodexUnplaced,
        PlacesCodexThreads, SelectsCodexEndpoint,
    };
    use crate::herdr::ConfiguresHerdrCli;
    use crate::store::codex_server_pin::ReadsCodexPlacement;
    use meta_signal_flow as meta;
    let mut fixture = NexusFixture::new();
    ended_claude(&fixture);
    fixture
        .nexus
        .store
        .seed_metaflow(metaflow(Model::Sol, State::Asleep, vec![], vec![]));
    let setup = fixture.first_turn_send(address(Model::Sol));
    let address = setup.sender.address.clone();
    maintain_without_prompt(&fixture, address.clone());
    fs::remove_file(setup.world.state.join("first-call")).unwrap();
    declare_live_codex_servers(&fixture);

    let key = meta::CodexEndpointKey::Named(meta::CodexEndpointName("isolated-preview".into()));
    let root = fixture.directory.path();
    let herdr = std::mem::replace(
        &mut fixture.nexus.herdr,
        crate::herdr::HerdrCli::at(fixture.snapshot_program.clone(), root.join("flows")),
    );
    fixture.nexus.herdr = herdr.with_codex_placements(fixture.nexus.store.clone());
    let third = root.join("preview-world");
    let client = root.join("preview-codex");
    let socket = third.join("control.sock").to_string_lossy().into_owned();
    let sessions = third.join("home/sessions");
    fs::create_dir_all(&sessions).unwrap();
    FixtureExecutable {
        path: client.clone(),
    }
    .install(
        &fs::read_to_string(root.join("fresh-codex"))
            .unwrap()
            .replace(
                &setup.world.state.display().to_string(),
                &third.display().to_string(),
            ),
    );
    let rollout = format!("rollout-{FRESH_THREAD}.jsonl");
    fs::rename(
        root.join("native-transcripts/codex").join(&rollout),
        sessions.join(&rollout),
    )
    .unwrap();
    let configure = |nexus: &crate::RunningNexus, change: meta::ConfigurationChange| {
        assert_eq!(
            nexus.dispatch_meta(meta::Input::Configure(change.clone())),
            meta::Output::Configured(change),
        );
    };
    let endpoint = flow_ethos::CodexEndpoint {
        client_path: flow_ethos::ClientPath(client.to_string_lossy().into_owned()),
        home: flow_ethos::Home(third.join("home").to_string_lossy().into_owned()),
        control_socket_path: flow_ethos::ControlSocketPath(socket.clone()),
        model_name_vector: vec![flow_ethos::ModelName("fixture-model".into())],
    };
    configure(
        &fixture.nexus,
        meta::ConfigurationChange::CodexEndpoint(meta::CodexEndpointRecord {
            codex_endpoint_key: key.clone(),
            codex_endpoint: endpoint.clone(),
        }),
    );
    let meta::Output::Configuration(snapshot) =
        fixture.nexus.dispatch_meta(meta::Input::Configuration)
    else {
        panic!("configured endpoint list did not read back");
    };
    assert_eq!(snapshot.configured_codex_endpoints.0.len(), 3);
    assert!(
        snapshot
            .configured_codex_endpoints
            .0
            .contains(&meta::CodexEndpointRecord {
                codex_endpoint_key: key.clone(),
                codex_endpoint: endpoint.clone(),
            })
    );
    assert!(matches!(
        fixture
            .nexus
            .codex_endpoints
            .current()
            .server_for_launch(None, "fixture-model"),
        Err(CodexServerUnserved::Ambiguous(_))
    ));
    configure(
        &fixture.nexus,
        meta::ConfigurationChange::NextCodexEndpoint(meta::CodexEndpointSelection {
            faculty: address.fixture_faculty(),
            codex_endpoint_key_option: Some(key.clone()),
        }),
    );

    // The fixture's static WebSocket acceptance is for the sample nonce.
    // Configuration supplies the route; only the mock handshake is seeded.
    let nonce = std::sync::Arc::new(crate::codex::SampleNonce);
    fixture.nexus.codex_endpoints.edit().nonces = nonce.clone();
    fixture.nexus.herdr.codex_endpoints.edit().nonces = nonce;

    let reply = fixture
        .nexus
        .dispatch(signal_flow::Input::StartProfile(setup.sender.clone()));
    let signal_flow::Output::Started(launched) = reply else {
        panic!(
            "named endpoint launch failed: {reply:?}; {}",
            setup.world.calls()
        );
    };
    let flow = &launched.flow_id.0;
    assert_eq!(flow, FRESH_CODEX_FLOW);
    let node = fixture.nexus.store.flow_node(flow).unwrap().unwrap();
    assert_eq!(node.session_id.0, FRESH_THREAD);
    let methods: Vec<_> = fs::read_dir(&third)
        .unwrap()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_name().to_string_lossy().starts_with("record-"))
        .flat_map(|entry| entry.path().client_messages())
        .filter_map(|message| {
            message
                .get("method")
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned)
        })
        .collect();
    assert!(
        methods.iter().any(|m| m == "thread/start") && methods.iter().any(|m| m == "turn/start"),
        "{methods:?}"
    );
    assert!(!setup.world.state.join("codex-invocations").exists());
    let calls = setup.world.calls();
    let attaches: Vec<_> = calls
        .lines()
        .filter(|line| line.contains("agent start") && line.contains("--remote"))
        .collect();
    assert_eq!(attaches.len(), 1, "{calls}");
    assert!(
        attaches[0].contains(&format!("--remote unix://{socket}")),
        "{calls}"
    );
    assert!(
        matches!(fixture.nexus.store.codex_placement_of_flow(flow).unwrap(),
        CodexPlacement::Pinned(pin) if pin.server==key && pin.socket==socket)
    );

    // The old own-choice command changes only a future launch. The
    // running thread's resolver continues to choose its pinned endpoint.
    configure(
        &fixture.nexus,
        meta::ConfigurationChange::NextCodexServer(meta::NextCodexServer_Data {
            target: flow_ethos::Target::Addressed(address),
            codex_server_option: Some(flow_ethos::CodexServer::First),
        }),
    );
    assert_eq!(
        fixture
            .nexus
            .flow_codex_endpoint(flow, "fixture-model")
            .unwrap()
            .socket,
        socket
    );
    assert_eq!(
        fixture
            .nexus
            .store
            .flow_node(flow)
            .unwrap()
            .unwrap()
            .session_id
            .0,
        FRESH_THREAD
    );
    assert_eq!(
        fixture
            .nexus
            .dispatch_meta(meta::Input::Remove(meta::Removal::CodexEndpoint(
                key.clone()
            ))),
        meta::Output::Removed(meta::Removal::CodexEndpoint(key.clone()))
    );
    assert!(
        matches!(fixture.nexus.flow_codex_adapter(flow,"fixture-model"),
        Err(CodexAdapterUnavailable::Unplaced(CodexUnplaced::Moved(missing))) if missing == key)
    );
    assert!(!setup.world.state.join("codex-invocations").exists());
}

/// A durable opened thread is not a crash while its exact owner is in
/// Herdr attach. Meta.Resume may inspect other work, but cannot archive,
/// close or settle that thread out from under the active launch.
#[test]
fn resume_leaves_a_live_codex_launch_between_open_and_bind() {
    use super::send_tool::ReadsClientFrames;
    use crate::Dispatches;
    use crate::event_wait::AwaitsDirectory;
    use crate::fixture_executable::{HoldsLatch, Latch};
    use crate::store::RecordsLaunchOutcome;
    use crate::store::launch_cleanup::KeepsLaunchCleanups;
    use crate::store::opened_thread::RecordsOpenedThreads;
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    let mut fixture = NexusFixture::new();
    let setup = fixture.first_turn_send(address(Model::Sol));
    fs::remove_file(setup.world.state.join("first-call")).unwrap();
    let state = &setup.world.state;
    let released = Latch::closed(state.join("release-codex-attach"));
    let marker = r#"    # The Codex TUI runs"#;
    let script = fs::read_to_string(&fixture.snapshot_program).unwrap();
    assert!(script.contains(marker));
    FixtureExecutable {
        path: fixture.snapshot_program.clone(),
    }
    .install(&script.replacen(
        marker,
        &format!(
            r#"    if [ "$harness" = codex ]; then
      : > "$S/codex-attach-held"
      timeout 20 sh -c ': < "$0"' "$S/release-codex-attach" || exit 1
    fi
{marker}"#
        ),
        1,
    ));
    let native_order = turn_started_when_requested(state.clone());
    let (resume, replay, result) = std::thread::scope(|scope| {
        let launch = scope.spawn(|| {
            fixture
                .nexus
                .dispatch(signal_flow::Input::StartProfile(setup.sender.clone()))
        });
        assert!(
            state.until_holds(Instant::now() + Duration::from_secs(5), &mut || {
                state.join("codex-attach-held").exists()
            })
        );
        let request = &setup.sender.launch_request_id.0;
        assert_eq!(
            fixture
                .nexus
                .store
                .opened_thread(request)
                .unwrap()
                .as_deref(),
            Some(FRESH_THREAD)
        );
        let attempt =
            crate::store::ReadsLaunchAttempt::launch_attempt(&*fixture.nexus.store, request)
                .unwrap()
                .unwrap();
        assert!(attempt.native_launch_binding_option.is_none());
        let (sent, received) = mpsc::channel();
        let nexus = &fixture.nexus;
        let sender = setup.sender.clone();
        scope.spawn(move || {
            let resume = nexus.dispatch_meta(meta_signal_flow::Input::Resume);
            let replay = crate::DispatchesSerially::dispatch_serially(
                nexus,
                signal_flow::Input::StartProfile(sender),
                Origin::Unbound,
            );
            let _ = sent.send((resume, replay));
        });
        let answer = received.recv_timeout(Duration::from_secs(5));
        // Read this before releasing native attach; completion must not
        // erase any historical cleanup that wrongly began.
        let cleanup = fixture.nexus.store.launch_cleanup(request).unwrap();
        let outcome = fixture.nexus.store.launch_outcome(request).unwrap();
        released.release();
        assert!(cleanup.is_none());
        assert!(outcome.is_none());
        let (resume, replay) = answer.expect("Resume and exact replay finish during live attach");
        (resume, replay, launch.join().unwrap())
    });
    assert_eq!(resume, meta_signal_flow::Output::Resumed);
    assert!(
        matches!(replay, signal_flow::Output::LaunchPending(_)),
        "{replay:?}"
    );
    let signal_flow::Output::Started(started) = result else {
        panic!("{result:?}")
    };
    assert_eq!(started.flow_id.0, FRESH_CODEX_FLOW);
    setup.shows_thread_start_then_agent_start_then_turn_start(native_order.join().unwrap());
    let calls = fs::read_to_string(state.join("calls")).unwrap();
    assert!(!calls.contains("pane close"), "{calls}");
    for n in 1..=4 {
        assert!(
            state
                .join(format!("record-{n}"))
                .client_messages()
                .iter()
                .all(|message| message["method"] != "thread/archive")
        );
    }
}

/// The directory a launch's link and binding file are made in, and an MCP
/// executable, so that a Codex launch declares a private binding file.
fn configure_launch_links(fixture: &NexusFixture, directory: &std::path::Path) {
    use crate::store::socket_links::ConfiguresSocketLinks;
    fixture
        .nexus
        .store
        .configure_socket_link(&meta_signal_flow::SocketLinkChange::Directory(Some(
            meta_signal_flow::SocketLinkDirectory(directory.to_string_lossy().into_owned()),
        )))
        .unwrap();
    fixture
        .nexus
        .store
        .configure_socket_link(&meta_signal_flow::SocketLinkChange::OrdinaryMcp(Some(
            meta_signal_flow::OrdinaryMcpExecutable(
                directory.join("flow-mcp").to_string_lossy().into_owned(),
            ),
        )))
        .unwrap();
}

/// A thread's flow tool is the one beside this Nexus's own executable,
/// whatever path OrdinaryMcp stored: the setting says only that threads get
/// one (vision:versioning:0, One source).
#[test]
fn a_thread_flow_tool_is_the_one_beside_this_nexus() {
    use crate::socket_link::{NamesFlowTool, NexusExecutable};
    use crate::store::socket_links::ConfiguresSocketLinks;
    let fixture = NexusFixture::new();
    assert_eq!(fixture.nexus.store.launch_sockets().unwrap().mcp, None);
    let links = tempfile::tempdir().unwrap();
    configure_launch_links(&fixture, links.path());
    let beside = NexusExecutable
        .flow_tool()
        .expect("the test executable is named");
    assert_ne!(beside, links.path().join("flow-mcp"));
    assert_eq!(
        fixture.nexus.store.launch_sockets().unwrap().mcp,
        Some(beside)
    );
}

/// A crash between a launch's link and its refusal left the link and the
/// binding file, and flows that ended left theirs, a started Codex flow's
/// among them, whose claim stays for good: the next start's sweep takes them
/// away, and leaves the link of a live flow, of a launch under way and
/// another Nexus's link.
#[test]
fn the_start_sweep_takes_away_what_a_crash_in_a_refusal_and_ended_flows_left() {
    use crate::Dispatches;
    use crate::launching::SweepsLaunchLeftovers;
    use crate::socket_link::{DeclaresCodexSocketBinding, LinksOrdinarySocket};
    use crate::store::socket_links::ConfiguresSocketLinks;
    let mut fixture = NexusFixture::new();
    let recipient = address(Model::Astra);
    fixture
        .nexus
        .store
        .seed_metaflow(metaflow(Model::Astra, State::Asleep, vec![], vec![]));
    let setup = fixture.first_turn_send(recipient.clone());
    let links = tempfile::tempdir().unwrap();
    configure_launch_links(&fixture, links.path());
    fs::write(setup.world.state.join("start-refused"), "").unwrap();
    fs::write(setup.world.state.join("restart-world"), "").unwrap();
    fs::remove_file(setup.world.state.join("first-call")).unwrap();
    let response = fixture
        .nexus
        .dispatch(signal_flow::Input::StartProfile(setup.sender.clone()));
    assert!(
        matches!(
            &response,
            signal_flow::Output::StartRejected(signal_flow::StartRejection::HarnessSpawnRefused(_))
        ),
        "the start is refused: {response:?}"
    );
    // A flow this Nexus ran before, named in its seat's Past, has ended;
    // the flow its other seat is Awake as is live.
    fixture
        .nexus
        .store
        .seed_metaflow(metaflow(Model::Sol, State::Asleep, vec!["2c3d4e"], vec![]));
    fixture.nexus.store.seed_metaflow(metaflow(
        Model::Luna,
        State::Awake(flow_ethos::FlowId("4e5f6a".into())),
        vec![],
        vec![],
    ));
    // Of two flows the Memory holds rows of, one is live and one ended.
    let row = |flow_id: &str, pane: &str, flow_lifecycle: signal_flow::FlowLifecycle| {
        let session = signal_flow::SessionId(format!("session-{flow_id}"));
        signal_flow::FlowNode {
            flow_id: flow_ethos::FlowId(flow_id.into()),
            session_id: session.clone(),
            harness_kind: HarnessKind::Claude,
            endpoint_selection: signal_flow::EndpointSelection::Unavailable,
            herdr_route_selection: signal_flow::HerdrRouteSelection::Available(
                signal_flow::HerdrRoute {
                    herdr_session_name: signal_flow::HerdrSessionName("sweep".into()),
                    herdr_agent_name: signal_flow::HerdrAgentName(flow_id.into()),
                    herdr_pane_id: signal_flow::HerdrPaneId(pane.into()),
                    herdr_terminal_id: signal_flow::HerdrTerminalId(format!("term-{flow_id}")),
                },
            ),
            origin: signal_flow::Origin::Flow(signal_flow::FlowOrigin {
                flow_id: flow_ethos::FlowId(flow_id.into()),
                session_id: session,
            }),
            flow_lifecycle,
        }
    };
    {
        use crate::store::RegistersFlowIdentity;
        for node in [
            row("5f6a7b", "w9:p1", signal_flow::FlowLifecycle::Active),
            row("6a7b8c", "w9:p2", signal_flow::FlowLifecycle::Stopped),
        ] {
            fixture.nexus.store.register_flow(node).unwrap();
        }
    }
    let ordinary = fixture.nexus.herdr.ordinary_socket.clone();
    let sockets = fixture.nexus.store.launch_sockets().unwrap();
    // What the refused start would have left had it crashed before taking
    // its leftovers away: its link and its bound binding file.
    let dead = signal_flow::FlowId("0a1b2c".into());
    let dead_link = sockets.publish_link(&dead, &ordinary).unwrap();
    let dead_binding = sockets
        .prepare_codex_binding()
        .unwrap()
        .unwrap()
        .bind(FRESH_THREAD, &dead)
        .unwrap();
    let link_of = |flow_id: &str| {
        sockets
            .publish_link(&signal_flow::FlowId(flow_id.into()), &ordinary)
            .unwrap()
    };
    let ended_link = link_of("2c3d4e");
    let ended_binding = sockets
        .prepare_codex_binding()
        .unwrap()
        .unwrap()
        .bind("thread-ended", &signal_flow::FlowId("2c3d4e".into()))
        .unwrap();
    let stopped_link = link_of("6a7b8c");
    let awake_link = link_of("4e5f6a");
    let live_link = link_of("5f6a7b");
    // Two Codex launches opened their threads and claimed their flows. One
    // started, and its flow has since ended and been forgotten: no row and
    // no seat names it, and its claim stays. The other is under way.
    {
        use crate::live::HoldsLiveValue;
        use crate::store::opened_thread::RecordsOpenedThreads;
        use crate::store::{LaunchOutcome, LaunchedRecord, RecordsLaunchOutcome};
        let flows_root = fixture.nexus.herdr.flows_root.current().to_path_buf();
        fs::create_dir_all(&flows_root).unwrap();
        for (launch, thread, flow_id) in [
            ("launch-started", STARTED_THREAD, "7b8c9d"),
            ("launch-under-way", UNDER_WAY_THREAD, "8c9d0e"),
        ] {
            let identity: String = thread.chars().filter(|byte| *byte != '-').collect();
            fs::write(
                flows_root.join(format!(".{flow_id}.flow-id")),
                format!("version=1\nharness=codex\nidentity={identity}\nalias={flow_id}\n"),
            )
            .unwrap();
            assert!(
                fixture
                    .nexus
                    .store
                    .record_opened_thread(launch, thread)
                    .unwrap()
            );
        }
        let session = signal_flow::SessionId(STARTED_THREAD.into());
        let flow_id = flow_ethos::FlowId("7b8c9d".into());
        fixture
            .nexus
            .store
            .record_launch_outcome(
                "launch-started",
                LaunchOutcome::Started(LaunchedRecord {
                    flow_id: flow_id.clone(),
                    session_id: session.clone(),
                    origin: signal_flow::Origin::Flow(signal_flow::FlowOrigin {
                        flow_id,
                        session_id: session,
                    }),
                }),
            )
            .unwrap();
    }
    let started_link = link_of("7b8c9d");
    let started_binding = sockets
        .prepare_codex_binding()
        .unwrap()
        .unwrap()
        .bind(STARTED_THREAD, &signal_flow::FlowId("7b8c9d".into()))
        .unwrap();
    let under_way_link = link_of("8c9d0e");
    let other = links.path().join("other.sock");
    let _other = std::os::unix::net::UnixListener::bind(&other).unwrap();
    let foreign = sockets
        .publish_link(&signal_flow::FlowId("3d4e5f".into()), &other)
        .unwrap();
    fixture.restarted();
    fixture.nexus.sweep_launch_leftovers();
    for gone in [
        &dead_link,
        &dead_binding,
        &ended_link,
        &ended_binding,
        &stopped_link,
        &started_link,
        &started_binding,
    ] {
        assert!(
            fs::symlink_metadata(gone).is_err(),
            "{} stays",
            gone.display()
        );
    }
    for kept in [&awake_link, &live_link, &under_way_link] {
        assert_eq!(fs::read_link(kept).unwrap(), ordinary);
    }
    assert_eq!(fs::read_link(&foreign).unwrap(), other);
}

/// A reap an earlier Flow settled left its predecessor's row Stopped and its
/// seat alive: the start closes it, and leaves a live flow's seat alive.
#[test]
fn the_start_closes_an_ended_flow_whose_seat_reads_alive() {
    use crate::generated::memory::{SeatActivity, SeatStanding};
    use crate::seat_observation::ObservesCurrentSeats;
    use crate::store::RegistersFlowIdentity;
    use crate::store::current_seat::{RecordsCurrentSeats, SeatDecision};
    let fixture = NexusFixture::new();
    let row = |flow_id: &str, pane: &str, flow_lifecycle: signal_flow::FlowLifecycle| {
        let session = signal_flow::SessionId(format!("session-{flow_id}"));
        signal_flow::FlowNode {
            flow_id: flow_ethos::FlowId(flow_id.into()),
            session_id: session.clone(),
            harness_kind: HarnessKind::Claude,
            endpoint_selection: signal_flow::EndpointSelection::Unavailable,
            herdr_route_selection: signal_flow::HerdrRouteSelection::Available(
                signal_flow::HerdrRoute {
                    herdr_session_name: signal_flow::HerdrSessionName("close".into()),
                    herdr_agent_name: signal_flow::HerdrAgentName(flow_id.into()),
                    herdr_pane_id: signal_flow::HerdrPaneId(pane.into()),
                    herdr_terminal_id: signal_flow::HerdrTerminalId(format!("term-{flow_id}")),
                },
            ),
            origin: signal_flow::Origin::Flow(signal_flow::FlowOrigin {
                flow_id: flow_ethos::FlowId(flow_id.into()),
                session_id: session,
            }),
            flow_lifecycle,
        }
    };
    let resting = Some(SeatStanding::Alive(SeatActivity::Resting));
    for (flow_id, pane, lifecycle) in [
        ("9e0f1a", "w8:p1", signal_flow::FlowLifecycle::Stopped),
        ("0f1a2b", "w8:p2", signal_flow::FlowLifecycle::Active),
    ] {
        fixture
            .nexus
            .store
            .register_flow(row(flow_id, pane, lifecycle))
            .unwrap();
        fixture
            .nexus
            .store
            .record_observation(flow_id, resting.clone())
            .unwrap();
    }
    fixture.nexus.close_ended_flows();
    assert!(matches!(
        fixture.nexus.store.seat_decision("9e0f1a").unwrap(),
        SeatDecision::Observed(SeatStanding::Ended)
    ));
    assert!(matches!(
        fixture.nexus.store.seat_decision("0f1a2b").unwrap(),
        SeatDecision::Observed(SeatStanding::Alive(SeatActivity::Resting))
    ));
}

/// Herdr refuses the start: the launch is refused, and the thread it
/// opened, named and idle, is accounted for and archived; no turn was
/// ever started on it, and nothing was queued from it.
#[test]
fn a_refused_codex_start_archives_its_idle_thread_and_starts_no_turn() {
    use super::send_tool::ReadsClientFrames;
    use crate::store::launch_cleanup::{CompletesCleanup, KeepsLaunchCleanups};
    use crate::store::send_call::KeepsSendCalls;
    use crate::{Dispatches, DispatchesSerially};
    let mut fixture = NexusFixture::new();
    let recipient = address(Model::Astra);
    fixture
        .nexus
        .store
        .seed_metaflow(metaflow(Model::Astra, State::Asleep, vec![], vec![]));
    let setup = fixture.first_turn_send(recipient.clone());
    // The start publishes a link and keeps a binding file in this directory.
    let links = tempfile::tempdir().unwrap();
    configure_launch_links(&fixture, links.path());
    fs::write(setup.world.state.join("start-refused"), "").unwrap();
    fs::write(setup.world.state.join("restart-world"), "").unwrap();
    fs::remove_file(setup.world.state.join("first-call")).unwrap();

    // This native-abort witness uses the cfg(test) direct fixture path;
    // public StartProfile authority is covered by start_admission tests.
    let response = fixture
        .nexus
        .dispatch(signal_flow::Input::StartProfile(setup.sender.clone()));

    let signal_flow::Output::StartRejected(signal_flow::StartRejection::HarnessSpawnRefused(
        refusal,
    )) = &response
    else {
        panic!("the start is refused: {response:?}");
    };
    // The thread had no turn to read: the account names none.
    assert_eq!(
        refusal.opened_thread_option,
        Some(signal_flow::OpenedThread {
            native_session_id: signal_flow::NativeSessionId(FRESH_THREAD.into()),
            first_turn: signal_flow::FirstTurn::Unread,
            thread_archive: signal_flow::ThreadArchive::Archived,
        })
    );
    let cleanup = fixture
        .nexus
        .store
        .launch_cleanup(&setup.sender.launch_request_id.0)
        .unwrap()
        .expect("the exact native archive is durable, not just in the refusal");
    assert_eq!(cleanup.native_session_id.0, FRESH_THREAD);
    assert!(cleanup.is_complete());
    let account = setup.world.state.join("record-3").client_messages();
    assert!(
        account.iter().any(|message| {
            message.get("method").and_then(serde_json::Value::as_str) == Some("thread/archive")
        }),
        "{account:?}"
    );
    // The archived thread never ran a turn, so it is deleted, on its own
    // connection and after the archive.
    let deletion = setup.world.state.join("record-4").client_messages();
    let delete = deletion
        .iter()
        .find(|message| message["method"] == "thread/delete")
        .unwrap_or_else(|| panic!("the thread is deleted: {deletion:?}"));
    assert_eq!(delete["params"]["threadId"], FRESH_THREAD);
    // No link and no binding file stay in the link directory.
    let left = fs::read_dir(links.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect::<Vec<_>>();
    assert!(left.is_empty(), "the link directory is clean: {left:?}");
    // The pane was proved ready before the thread was opened.
    let calls = fs::read_to_string(setup.world.state.join("calls")).unwrap();
    let at = |needle: &str| {
        calls
            .find(needle)
            .unwrap_or_else(|| panic!("{needle}: {calls}"))
    };
    assert!(at("pane run") < at("pane wait-output"));
    assert!(at("pane wait-output") < at("app-server connection 1"));
    assert!(at("app-server connection 1") < at("agent start"));
    for n in 1..=4 {
        let record = setup
            .world
            .state
            .join(format!("record-{n}"))
            .client_messages();
        assert!(
            !record
                .iter()
                .any(|message| message["method"] == "turn/start"),
            "record-{n}: {record:?}"
        );
    }
    assert_eq!(
        fixture.nexus.store.send_call(&first_call_key()).unwrap(),
        None
    );
    assert!(stored(&fixture, Model::Astra).queue.0.is_empty());
    // After the refusal the thread is no launch's: a call now sends as
    // Unbound.
    assert_eq!(
        fixture.nexus.store.thread_sender(FRESH_THREAD).unwrap(),
        signal_flow::SentBy::Unbound
    );

    // Incumbent Spawn refusals recorded the exact archive in the terminal
    // answer but had no cleanup row. Reopening this shape must take that
    // proof and observe the old pane absent, not issue either effect again.
    let request = &setup.sender.launch_request_id.0;
    let connections = next_refusal_connection(&setup.world.state);
    let close_count = || {
        setup
            .world
            .calls()
            .lines()
            .filter(|line| line.contains("pane close"))
            .count()
    };
    let closed = close_count();
    assert_eq!(closed, 1);
    fixture
        .nexus
        .store
        .forget_launch_cleanup_for_fixture(request)
        .unwrap();
    fixture.restarted();
    assert_eq!(fixture.nexus.store.launch_cleanup(request).unwrap(), None);
    assert_eq!(
        fixture.nexus.dispatch_meta(meta_signal_flow::Input::Resume),
        meta_signal_flow::Output::Resumed,
    );
    assert_eq!(
        fixture.nexus.store.launch_cleanup(request).unwrap(),
        Some(cleanup)
    );
    assert_eq!(
        fixture.nexus.dispatch_serially(
            signal_flow::Input::StartProfile(setup.sender.clone()),
            Origin::Unbound
        ),
        response,
    );
    assert_eq!(next_refusal_connection(&setup.world.state), connections);
    assert_eq!(close_count(), closed);
}

/// The same native runner as `first_turn_send`, but with selectable proof
/// failures after the thread has opened and the TUI has attached.
fn install_codex_refusal_proof_controls(fixture: &NexusFixture) {
    let app_server = fixture.directory.path().join("fresh-codex");
    let source = fs::read_to_string(&app_server).unwrap();
    let fallback = r#"case "$n" in"#;
    assert!(source.contains(fallback));
    let overrides = r#"
if [ -f "$S/refusal-frames-$n" ]; then
    if [ "$n" = 3 ] && [ -p "$S/allow-first-archive" ]; then
        : > "$S/first-archive-entered"
        timeout 10 sh -c ': < "$0"' "$S/allow-first-archive" || exit 1
    fi
    if [ -p "$S/release-refusal-reply-$n" ]; then
        printf '%b' "$(cat "$S/refusal-initialized-$n")"
        timeout 10 sh -c ': < "$0"' "$S/release-refusal-reply-$n" || exit 1
    fi
    printf '%b' "$(cat "$S/refusal-frames-$n")"
    wait
    exit
fi
"#;
    FixtureExecutable { path: app_server }.install(&source.replacen(
        fallback,
        &format!("{overrides}{fallback}"),
        1,
    ));

    let source = fs::read_to_string(&fixture.snapshot_program).unwrap();
    let ordinary_agent_get = r#"  *"agent get"*)"#;
    assert!(source.contains(ordinary_agent_get));
    let override_agent_get = r#"  *"agent get"*)
    if [ -f "$S/bind-refused" ]; then
        printf '%s\n' '{"result":{}}'
        exit 0
    fi
"#;
    FixtureExecutable {
        path: fixture.snapshot_program.clone(),
    }
    .install(&source.replacen(ordinary_agent_get, override_agent_get, 1));
}

fn write_codex_refusal_frames(state: &std::path::Path, connection: u64, replies: &[&str]) {
    let frames = std::iter::once(r#"{"id":1,"result":{}}"#)
        .chain(replies.iter().copied())
        .map(websocket_frame)
        .collect::<String>();
    fs::write(state.join(format!("refusal-frames-{connection}")), frames).unwrap();
}

fn write_archive_answer(state: &std::path::Path, connection: u64, archived: bool) {
    let result = if archived {
        r#"{"id":3,"result":{}}"#
    } else {
        r#"{"id":3,"error":{"code":-32603,"message":"archive refused"}}"#
    };
    write_codex_refusal_frames(
        state,
        connection,
        &[r#"{"id":2,"result":{"data":[]}}"#, result],
    );
}

fn write_recovery_attempt(state: &std::path::Path, first_connection: u64, archived: bool) {
    // The interrupted-thread subscriber probes, then resumes the exact
    // thread and crosses its reply/readback barrier before archive.
    write_codex_refusal_frames(
        state,
        first_connection,
        &[
            r#"{"id":2,"error":{"code":-32600,"message":"thread/start.dynamicTools requires experimentalApi capability"}}"#,
        ],
    );
    write_codex_refusal_frames(
        state,
        first_connection + 1,
        &[
            r#"{"id":2,"result":{"thread":{}}}"#,
            r#"{"id":3,"result":{"thread":{}}}"#,
            r#"{"id":4,"result":{"thread":{}}}"#,
        ],
    );
    write_archive_answer(state, first_connection + 2, archived);
}

fn recorded_codex_method(state: &std::path::Path, method: &str, thread: &str) -> usize {
    use super::send_tool::ReadsClientFrames;
    fs::read_dir(state)
        .unwrap()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_name().to_string_lossy().starts_with("record-"))
        .flat_map(|entry| entry.path().client_messages())
        .filter(|frame| frame["method"] == method && frame["params"]["threadId"] == thread)
        .count()
}

fn next_refusal_connection(state: &std::path::Path) -> u64 {
    // No connection is made until one is counted.
    fs::read_to_string(state.join("codex-invocations"))
        .map_or(0, |count| count.parse::<u64>().unwrap())
        + 1
}

const NEXT_REFUSAL_THREAD: &str = "01a0b22c-f00d-7000-8000-00000000f7e6";
const NEXT_REFUSAL_FLOW: &str = "f7e6a1";

fn script_another_codex_thread(fixture: &NexusFixture, setup: &FirstTurnSend) {
    use crate::title::TitlesFlow;
    let state = &setup.world.state;
    let next = next_refusal_connection(state);
    let title = setup
        .sender
        .native_title(None, signal_flow::FlowId(NEXT_REFUSAL_FLOW.into()))
        .unwrap();
    let title = title.text().to_owned();
    let opened = serde_json::json!({"id":2,"result":{
        "thread":{"id":NEXT_REFUSAL_THREAD}, "model":"fixture-model",
        "reasoningEffort":"medium", "instructionSources":[]
    }})
    .to_string();
    let named = |id| {
        serde_json::json!({"id":id,"result":{
            "thread":{"id":NEXT_REFUSAL_THREAD,"name":title.as_str()}
        }})
        .to_string()
    };
    write_codex_refusal_frames(
        state,
        next,
        &[
            r#"{"id":2,"error":{"code":-32600,"message":"thread/start.dynamicTools requires experimentalApi capability"}}"#,
        ],
    );
    write_codex_refusal_frames(
        state,
        next + 1,
        &[
            &opened,
            r#"{"id":3,"result":{}}"#,
            &named(4),
            r#"{"id":5,"result":{}}"#,
        ],
    );
    write_codex_refusal_frames(state, next + 2, &[r#"{"id":2,"result":{}}"#, &named(3)]);
    let claim = fixture.directory.path().join("native-transcripts/flow-id");
    let source = fs::read_to_string(&claim)
        .unwrap()
        .replace(FRESH_THREAD, NEXT_REFUSAL_THREAD)
        .replace(
            &FRESH_THREAD.replace('-', ""),
            &NEXT_REFUSAL_THREAD.replace('-', ""),
        )
        .replace(FRESH_CODEX_FLOW, NEXT_REFUSAL_FLOW);
    FixtureExecutable { path: claim }.install(&source);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CodexRefusalFixture {
    NativeBind,
    BindingCommit,
    LegacyTerminalWithoutCleanup,
}

/// Spawn and native Bind actually run against the offline app-server and
/// Herdr fixtures. Both a refused Bind and a refused binding write must
/// publish exact cleanup custody before returning a terminal result.
fn exact_codex_refusal_cleanup(refusal: CodexRefusalFixture) {
    use crate::event_wait::AwaitsDirectory;
    use crate::fixture_executable::{HoldsLatch, Latch};
    use crate::store::down::{DownPhase, RecordsDown};
    use crate::store::launch_cleanup::{
        CleanupPart, CleanupStep, CompletesCleanup, KeepsLaunchCleanups,
    };
    use crate::store::opened_thread::RecordsOpenedThreads;
    use crate::store::{ReadsLaunchAttempt, RecordsLaunchOutcome};
    use crate::test_faults::{InjectsCrashes, RefusedWrite};
    use crate::{Dispatches, DispatchesSerially};
    use signal_flow::{Input, Output, StartRejection};
    use std::time::{Duration, Instant};

    let mut fixture = NexusFixture::new();
    let setup = fixture.first_turn_send(address(Model::Sol));
    let at = setup.sender.address.clone();
    maintain_without_prompt(&fixture, at.clone());
    let state = &setup.world.state;
    fs::remove_file(state.join("first-call")).unwrap();
    // Let Herdr enumerate the exact old pane even without an agent, and
    // make its eventual successful close observable as a gone pane.
    for marker in ["restart-world", "close-refused"] {
        fs::write(state.join(marker), "").unwrap();
    }
    install_codex_refusal_proof_controls(&fixture);
    fixture.nexus.codex_endpoints.edit().timeout = Duration::from_secs(5);
    if refusal == CodexRefusalFixture::BindingCommit {
        fixture
            .nexus
            .store
            .faults
            .refuse_next(RefusedWrite::NativeLaunchBinding);
    } else {
        fs::write(state.join("bind-refused"), "").unwrap();
    }
    write_archive_answer(state, 3, false);
    let latch = Latch::closed(state.join("allow-first-archive"));
    let (first, request) = std::thread::scope(|scope| {
        let launched = scope.spawn(|| fixture.nexus.dispatch(Input::Start(at.clone())));
        let seen = state.until_holds(Instant::now() + Duration::from_secs(5), &mut || {
            state.join("first-archive-entered").exists()
        });
        let down = fixture.nexus.store.down(&at).unwrap();
        let DownPhase::Starting(request) = down.expect("Start fenced the address").phase else {
            panic!("Start owns the exact in-flight request")
        };
        let opened = fixture.nexus.store.opened_thread(&request.0).unwrap();
        let cleanup = fixture.nexus.store.launch_cleanup(&request.0).unwrap();
        let settled = fixture.nexus.store.launch_outcome(&request.0).unwrap();
        latch.release();
        let first = launched.join().unwrap();
        assert!(seen, "the real native refusal reached archive: {first:?}");
        assert_eq!(opened.as_deref(), Some(FRESH_THREAD));
        let cleanup = cleanup.expect("archive cannot precede durable cleanup custody");
        assert_eq!(cleanup.launch_request_id, request);
        assert_eq!(cleanup.native_session_id.0, FRESH_THREAD);
        assert_eq!(cleanup.step(CleanupPart::Thread), CleanupStep::Pending);
        assert!(
            settled.is_none(),
            "terminal result comes after custody is durable"
        );
        (first, request)
    });
    if refusal == CodexRefusalFixture::BindingCommit {
        assert_eq!(
            first,
            Output::StartRejected(StartRejection::LaunchPersistenceRefused)
        );
    } else {
        let Output::StartRejected(StartRejection::NativeLaunchRefused(refusal)) = &first else {
            panic!("expected native Bind refusal: {first:?}")
        };
        assert_eq!(
            refusal.native_launch_stage,
            signal_flow::NativeLaunchStage::Bind
        );
    }
    let cleanup = fixture
        .nexus
        .store
        .launch_cleanup(&request.0)
        .unwrap()
        .unwrap();
    assert_eq!(cleanup.step(CleanupPart::Thread), CleanupStep::Pending);
    assert_eq!(cleanup.step(CleanupPart::Pane), CleanupStep::Pending);
    assert!(
        fixture
            .nexus
            .store
            .launch_outcome(&request.0)
            .unwrap()
            .is_some()
    );
    let attempt = fixture
        .nexus
        .store
        .launch_attempt(&request.0)
        .unwrap()
        .unwrap();
    assert!(attempt.native_launch_binding_option.is_none());
    let replay = || Input::StartProfile(attempt.launch_profile.clone());
    let count = next_refusal_connection(state);
    assert_eq!(
        fixture.nexus.dispatch_serially(replay(), Origin::Unbound),
        first,
    );
    assert_eq!(fixture.nexus.dispatch(Input::Start(at.clone())), first);
    assert_eq!(
        next_refusal_connection(state),
        count,
        "terminal replay cannot reopen or retry"
    );

    if refusal == CodexRefusalFixture::LegacyTerminalWithoutCleanup {
        // Recreate the exact shape the old Nexus left: a terminal opened
        // launch, an owned Down.Starting, but no durable cleanup row.
        fixture
            .nexus
            .store
            .forget_launch_cleanup_for_fixture(&request.0)
            .unwrap();
        fixture.restarted();
        assert!(
            fixture
                .nexus
                .store
                .launch_cleanup(&request.0)
                .unwrap()
                .is_none()
        );
        assert_eq!(
            fixture.nexus.store.down(&at).unwrap().unwrap().phase,
            DownPhase::Starting(request.clone())
        );
        assert_eq!(
            fixture.nexus.dispatch_serially(replay(), Origin::Unbound),
            first
        );
        assert_eq!(fixture.nexus.dispatch(Input::Start(at.clone())), first);
        assert_eq!(next_refusal_connection(state), count);
    }

    // Resume can now prove only the old pane. The archive remains refused
    // and so the old request still fences new native work.
    fs::remove_file(state.join("close-refused")).unwrap();
    write_recovery_attempt(state, count, false);
    assert_eq!(
        fixture.nexus.dispatch_meta(meta_signal_flow::Input::Resume),
        meta_signal_flow::Output::Resumed,
    );
    let cleanup = fixture
        .nexus
        .store
        .launch_cleanup(&request.0)
        .unwrap()
        .unwrap();
    assert_eq!(cleanup.step(CleanupPart::Thread), CleanupStep::Pending);
    assert_eq!(cleanup.step(CleanupPart::Pane), CleanupStep::Done);
    let pane_closes = setup
        .world
        .calls()
        .lines()
        .filter(|line| line.contains("pane close w7:p1"))
        .count();
    assert_eq!(pane_closes, 2, "refused close and one proved retry");
    fixture.restarted();
    assert_eq!(
        fixture.nexus.store.down(&at).unwrap().unwrap().phase,
        DownPhase::Starting(request.clone()),
    );
    assert_eq!(fixture.nexus.dispatch(Input::Start(at.clone())), first);
    assert_eq!(
        fixture
            .nexus
            .dispatch_meta(meta_signal_flow::Input::HoldPermaflow(at.clone())),
        meta_signal_flow::Output::PermaflowHeld(at.clone()),
    );

    // A per-address Release after reopening resumes just the incomplete
    // thread step. It never repeats the proved pane close or starts a seat.
    let count = next_refusal_connection(state);
    write_recovery_attempt(state, count, true);
    assert_eq!(
        fixture
            .nexus
            .dispatch_meta(meta_signal_flow::Input::ReleasePermaflow(at.clone())),
        meta_signal_flow::Output::PermaflowReleased(at.clone()),
    );
    assert!(
        fixture
            .nexus
            .store
            .launch_cleanup(&request.0)
            .unwrap()
            .unwrap()
            .is_complete()
    );
    assert_eq!(
        fixture.nexus.store.down(&at).unwrap().unwrap().phase,
        DownPhase::Down
    );
    assert_eq!(
        recorded_codex_method(state, "thread/archive", FRESH_THREAD),
        3
    );
    assert_eq!(
        setup
            .world
            .calls()
            .lines()
            .filter(|line| line.contains("pane close w7:p1"))
            .count(),
        pane_closes,
    );
    let starts = |calls: &str| {
        calls
            .lines()
            .filter(|line| line.contains("agent start"))
            .count()
    };
    assert_eq!(starts(&setup.world.calls()), 1);
    let before = next_refusal_connection(state);
    assert_eq!(
        fixture.nexus.dispatch_serially(replay(), Origin::Unbound),
        first
    );
    assert_eq!(next_refusal_connection(state), before);

    fs::remove_file(state.join("bind-refused")).ok();
    script_another_codex_thread(&fixture, &setup);
    let answer = fixture.nexus.dispatch(Input::Start(at.clone()));
    let Output::StartedDry(started) = answer else {
        panic!("fresh explicit Start: {answer:?}")
    };
    assert_eq!(started.flow_id.0, NEXT_REFUSAL_FLOW);
    let new_request = fixture
        .nexus
        .store
        .thread_launch(NEXT_REFUSAL_THREAD)
        .unwrap()
        .expect("the fresh Start durably owns its distinct opened thread");
    assert_ne!(new_request, request.0);
    assert_eq!(
        fixture
            .nexus
            .store
            .opened_thread(&new_request)
            .unwrap()
            .as_deref(),
        Some(NEXT_REFUSAL_THREAD)
    );
    assert_eq!(
        fixture
            .nexus
            .store
            .opened_thread(&request.0)
            .unwrap()
            .as_deref(),
        Some(FRESH_THREAD)
    );
    assert!(fixture.nexus.store.down(&at).unwrap().is_none());
    assert_eq!(starts(&setup.world.calls()), 2);
    let before = next_refusal_connection(state);
    assert_eq!(
        fixture.nexus.dispatch_serially(replay(), Origin::Unbound),
        first
    );
    assert_eq!(next_refusal_connection(state), before);
}

#[test]
fn native_codex_bind_refusal_keeps_exact_cleanup_across_reopen_and_release() {
    exact_codex_refusal_cleanup(CodexRefusalFixture::NativeBind);
}

#[test]
fn codex_binding_commit_refusal_keeps_exact_cleanup_across_reopen_and_release() {
    exact_codex_refusal_cleanup(CodexRefusalFixture::BindingCommit);
}

#[test]
fn legacy_terminal_codex_bind_refusal_backfills_exact_cleanup_after_reopen() {
    exact_codex_refusal_cleanup(CodexRefusalFixture::LegacyTerminalWithoutCleanup);
}

/// A native refusal is not an absent launch effect unless the adapter
/// positively observed the boundary before native submission. Exercise the
/// actual Herdr and Codex fixture adapters, not a synthesized refusal row.
#[derive(Clone, Copy)]
enum NoNativeFixture {
    ClaudeCommandTooLong,
    ClaudeEnvironmentReadinessRefused,
    ClaudeSystemPromptFdRefused,
    ClaudeStartReplyUnreadable,
    CodexInitializationRefused,
    /// The pane's shell does not answer the readiness line, so the start
    /// is refused before any thread is opened.
    CodexPaneNotReady,
    CodexThreadStartReply {
        ephemeral: bool,
        reply: CodexThreadStartReply,
    },
    CodexThreadStartDisconnected,
}

#[derive(Clone, Copy)]
enum CodexThreadStartReply {
    ExperimentalGate,
    ContradictoryGate,
    CodeOnly,
    NonObjectError,
    ReplyWithParams,
    InvalidRpcVersion,
    GateLookalike,
    GateWithData,
    UncorrelatedGate,
    DuplicateEnvelopeId,
    DuplicateErrorCode,
    MethodNotFound,
    GenericError,
}

#[derive(Clone, Copy)]
enum BareInventoryField {
    Missing,
    WrongType,
    Empty,
}

#[derive(Clone, Copy)]
enum BareInventoryShape {
    PaneField(&'static str, BareInventoryField),
    AgentField(&'static str, BareInventoryField),
    SnapshotField(&'static str, BareInventoryField),
    UnsupportedProtocol,
    TargetFocusContradiction,
    TargetLayoutContradiction,
    WrongActiveTab,
    WrongTabWorkspace,
    WrongWorkspaceCount,
    WrongTabStatus,
    MissingLayout,
    WrongLayoutFocus,
    MalformedLayoutRect,
    MalformedLayoutSplit,
    ContradictoryPane,
    DuplicatePane,
    DuplicateTerminal,
    DuplicateAgent,
    MissingAgentPane,
    MissingLabeledPaneAgent,
    AgentTerminalMismatch,
    AgentSessionMismatch,
    TargetNativeSession,
    ResultAndError,
    ErrorOnly,
}

#[derive(Clone, Copy)]
enum BareInventoryFault {
    BeforeClose(BareInventoryShape),
    AfterClose(BareInventoryShape),
}

fn bare_inventory_wire(
    target_present: bool,
    shape: Option<BareInventoryShape>,
) -> serde_json::Value {
    use BareInventoryField::{Empty, Missing, WrongType};
    use BareInventoryShape::*;
    use serde_json::{Value, json};
    let target = json!({
        "pane_id":"w7:p1", "terminal_id":"term-fresh", "workspace_id":"w7",
        "tab_id":"w7:t1", "focused":true, "agent_status":"unknown", "revision":1
    });
    let other_pane = json!({
        "pane_id":"w5:p2", "terminal_id":"term-other", "workspace_id":"w5",
        "tab_id":"w5:t1", "focused":!target_present, "agent_status":"idle", "revision":1,
        "agent":"claude",
        "agent_session":{"source":"herdr:claude","agent":"claude","kind":"id","value":"unrelated-session"}
    });
    let mut other_agent = other_pane.clone();
    other_agent["name"] = json!("unrelated");
    let mut panes = vec![other_pane];
    let mut agents = vec![other_agent];
    if target_present {
        panes.push(target.clone());
    }

    let break_field = |row: &mut Value, field: &str, malformed| match malformed {
        Missing => {
            row.as_object_mut().unwrap().remove(field);
        }
        WrongType if row[field].is_array() => row[field] = json!({}),
        WrongType => row[field] = json!([]),
        Empty => row[field] = json!(""),
    };

    let rect = json!({"x":0,"y":0,"width":80,"height":24});
    let mut workspaces = Vec::new();
    let mut tabs = Vec::new();
    let mut layouts = Vec::new();
    for (index, pane) in panes.iter().enumerate() {
        let workspace = &pane["workspace_id"];
        let tab = &pane["tab_id"];
        let focused = &pane["focused"];
        let status = &pane["agent_status"];
        let id = &pane["pane_id"];
        workspaces.push(json!({
            "workspace_id":workspace, "number":index+1, "label":"fixture",
            "focused":focused, "pane_count":1, "tab_count":1,
            "active_tab_id":tab, "agent_status":status
        }));
        tabs.push(json!({
            "tab_id":tab, "workspace_id":workspace, "number":1, "label":"fixture",
            "focused":focused, "pane_count":1, "agent_status":status
        }));
        layouts.push(json!({
            "workspace_id":workspace, "tab_id":tab, "zoomed":false,
            "area":rect, "focused_pane_id":id,
            "panes":[{"pane_id":id,"focused":true,"rect":rect}], "splits":[]
        }));
    }
    let focus = panes.last().unwrap();
    let mut snapshot = json!({
        "focused_workspace_id":focus["workspace_id"],
        "focused_tab_id":focus["tab_id"],
        "focused_pane_id":focus["pane_id"],
        "workspaces":workspaces, "tabs":tabs, "layouts":layouts,
        "protocol":22, "version":"0.9.5"
    });
    match shape {
        Some(PaneField(field, malformed)) => break_field(&mut panes[0], field, malformed),
        Some(AgentField(field, malformed)) => break_field(&mut agents[0], field, malformed),
        Some(ContradictoryPane) => {
            let mut contradiction = target.clone();
            contradiction["terminal_id"] = json!("foreign-terminal");
            panes.push(contradiction);
        }
        Some(DuplicatePane) => panes.push(panes[0].clone()),
        Some(DuplicateTerminal) => {
            let mut contradiction = panes[0].clone();
            contradiction["pane_id"] = json!("w5:p3");
            panes.push(contradiction);
        }
        Some(DuplicateAgent) => agents.push(agents[0].clone()),
        Some(MissingAgentPane) => {
            panes.remove(0);
        }
        Some(MissingLabeledPaneAgent) => agents.clear(),
        Some(AgentTerminalMismatch) => agents[0]["terminal_id"] = json!("foreign-terminal"),
        Some(AgentSessionMismatch) => {
            agents[0]["agent_session"]["value"] = json!("different-session")
        }
        Some(TargetNativeSession) => {
            let mut occupied = target;
            occupied["agent_session"] = json!({
                "source":"herdr:claude", "agent":"claude", "kind":"id",
                "value":"4334b0d0-73f9-4d56-8eec-3c7362e52dd1"
            });
            if target_present {
                panes[1] = occupied;
            } else {
                panes.push(occupied);
            }
        }
        _ => {}
    }
    snapshot["panes"] = json!(panes);
    snapshot["agents"] = json!(agents);
    match shape {
        Some(SnapshotField(field, malformed)) => break_field(&mut snapshot, field, malformed),
        Some(UnsupportedProtocol) => snapshot["protocol"] = json!(19),
        Some(TargetFocusContradiction) => {
            snapshot["focused_pane_id"] = json!("w7:p1");
            snapshot["focused_tab_id"] = json!("w5:t1");
        }
        Some(TargetLayoutContradiction) => {
            snapshot["layouts"][0]["panes"][0]["pane_id"] = json!("w7:p1");
            snapshot["layouts"][0]["focused_pane_id"] = json!("w7:p1");
        }
        Some(WrongActiveTab) => snapshot["workspaces"][0]["active_tab_id"] = json!("w5:t3"),
        Some(WrongTabWorkspace) => snapshot["tabs"][0]["workspace_id"] = json!("w6"),
        Some(WrongWorkspaceCount) => snapshot["workspaces"][0]["pane_count"] = json!(2),
        Some(WrongTabStatus) => {
            snapshot["tabs"][0]["agent_status"] = json!("working");
            snapshot["workspaces"][0]["agent_status"] = json!("working");
        }
        Some(MissingLayout) => {
            snapshot["layouts"].as_array_mut().unwrap().pop();
        }
        Some(WrongLayoutFocus) => snapshot["layouts"][0]["panes"][0]["focused"] = json!(false),
        Some(MalformedLayoutRect) => {
            snapshot["layouts"][0]["panes"][0]["rect"]["width"] = json!(65536);
        }
        Some(MalformedLayoutSplit) => {
            snapshot["layouts"][0]["splits"] = json!([{
                "id":"split_0_root","direction":"right","ratio":0.5,"rect":rect
            }]);
        }
        _ => {}
    }
    match shape {
        Some(ResultAndError) => json!({
            "id":"cli:api:snapshot",
            "result":{"snapshot":snapshot,"type":"session_snapshot"},
            "error":{"code":"contradictory_snapshot","message":"result and error"}
        }),
        Some(ErrorOnly) => json!({
            "id":"cli:api:snapshot",
            "error":{"code":"snapshot_failed","message":"no snapshot"}
        }),
        _ => json!({
            "id":"cli:api:snapshot",
            "result":{"snapshot":snapshot,"type":"session_snapshot"}
        }),
    }
}

#[test]
fn bare_pane_boot_recovers_the_exact_reserved_claude_flow_after_crash() {
    use crate::Dispatches;
    use crate::launching::ReconcilesInterruptedLaunches;
    use crate::store::down::{DownPhase, RecordsDown};
    use crate::store::events::RecordsHarnessEvents;
    use crate::store::launch_reservation_owner::KeepsLaunchReservationOwners;
    use crate::store::native_absence::KeepsNativeAbsence;
    use crate::test_faults::{CRASH_MESSAGE, CrashPoint, InjectsCrashes};

    let mut fixture = NexusFixture::new();
    let world = fixture.fresh_claude_world();
    let at = address(Model::Sol);
    maintain(&fixture, at.clone());
    fs::write(world.state.join("restart-world"), "").unwrap();
    fs::write(world.state.join("bare-inventory-full"), "").unwrap();
    fs::write(world.state.join("bare-inventory-multitab"), "").unwrap();
    fs::write(world.state.join("wrong-claude-readiness"), "").unwrap();
    fixture
        .nexus
        .store
        .faults
        .crash_at(CrashPoint::BeforeProvenReservationRelease);
    let crash = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        fixture
            .nexus
            .dispatch(signal_flow::Input::Start(at.clone()))
    }))
    .expect_err("proof and terminal refusal are durable before release");
    assert!(
        crash
            .downcast_ref::<String>()
            .is_some_and(|message| message.starts_with(CRASH_MESSAGE))
    );
    let DownPhase::Starting(request) = fixture.nexus.store.down(&at).unwrap().unwrap().phase else {
        panic!("the issued Start remains fenced");
    };
    let owner = fixture
        .nexus
        .store
        .reservation_for_launch(&request)
        .unwrap()
        .unwrap();
    let marker =
        std::path::Path::new(&owner.flows_root).join(format!(".{}.flow-id", owner.flow_id.0));
    let retained = |fixture: &NexusFixture| {
        assert!(marker.is_file(), "the exact claim remains");
        assert_eq!(
            fixture.nexus.store.events(&owner.flow_id.0).unwrap(),
            Some(Vec::new())
        );
        assert!(
            fixture
                .nexus
                .store
                .completed_native_absence(&request)
                .unwrap()
        );
    };
    retained(&fixture);
    let before = world.calls();
    assert_eq!(
        before
            .lines()
            .filter(|line| line.contains("pane close"))
            .count(),
        1
    );
    assert_eq!(world.claude_starts(), 0);
    fixture.restarted();
    retained(&fixture);
    for _ in 0..2 {
        fixture.nexus.reconcile_interrupted_launches();
        assert!(
            fixture
                .nexus
                .store
                .reservation_for_launch(&request)
                .unwrap()
                .is_none()
        );
        assert_eq!(fixture.nexus.store.events(&owner.flow_id.0).unwrap(), None);
        assert_eq!(
            fixture.nexus.store.down(&at).unwrap().unwrap().phase,
            DownPhase::Down
        );
        assert!(!marker.exists());
    }
    assert_eq!(
        world.calls(),
        before,
        "recovery never re-opens or re-closes"
    );
}

fn refusal_before_native_launch(kind: NoNativeFixture) {
    refusal_before_native_launch_with_inventory(kind, None);
}

fn refusal_before_native_launch_with_inventory(
    kind: NoNativeFixture,
    inventory: Option<BareInventoryFault>,
) {
    use super::send_tool::ReadsClientFrames;
    use crate::event_wait::AwaitsDirectory;
    use crate::fixture_executable::{HoldsLatch, Latch};
    use crate::store::down::{DownPhase, RecordsDown};
    use crate::store::native_absence::{KeepsNativeAbsence, NativeAbsence};
    use crate::store::opened_thread::RecordsOpenedThreads;
    use crate::store::{ReadsLaunchAttempt, RecordsLaunchOutcome};
    use crate::{Dispatches, DispatchesSerially};
    use signal_flow::{Input, Output, StartRejection};
    use std::time::{Duration, Instant};

    let mut fixture = NexusFixture::new();
    let codex = matches!(
        kind,
        NoNativeFixture::CodexInitializationRefused
            | NoNativeFixture::CodexPaneNotReady
            | NoNativeFixture::CodexThreadStartReply { .. }
            | NoNativeFixture::CodexThreadStartDisconnected
    )
    .then(|| fixture.first_turn_send(address(Model::Sol)));
    let claude = codex.is_none().then(|| fixture.fresh_claude_world());
    let at = codex
        .as_ref()
        .map(|setup| setup.sender.address.clone())
        .unwrap_or_else(|| address(Model::Sol));
    maintain_without_prompt(&fixture, at.clone());
    let world = codex
        .as_ref()
        .map(|setup| &setup.world)
        .or(claude.as_ref())
        .unwrap();
    let state = &world.state;
    fs::write(state.join("restart-world"), "").unwrap();
    if let Some(fault) = inventory {
        let (shape, after_close) = match fault {
            BareInventoryFault::BeforeClose(shape) => (shape, false),
            BareInventoryFault::AfterClose(shape) => {
                fs::write(state.join("bare-inventory-after-close"), "").unwrap();
                (shape, true)
            }
        };
        let envelope = bare_inventory_wire(!after_close, Some(shape));
        fs::write(
            state.join("bare-inventory"),
            serde_json::to_vec(&envelope).unwrap(),
        )
        .unwrap();
    } else {
        fs::write(state.join("close-refused"), "").unwrap();
    }
    let harness_flags = |fixture: &NexusFixture, flags: &str| {
        fixture
            .nexus
            .store
            .configure_change(meta_signal_flow::ConfigurationChange::HarnessFlags(vec![
                meta_signal_flow::ConfigureHarnessFlags {
                    address: at.clone(),
                    harness_flag_text: meta_signal_flow::HarnessFlagText(flags.into()),
                },
            ]))
            .unwrap();
    };
    match kind {
        NoNativeFixture::ClaudeCommandTooLong => harness_flags(&fixture, &"x".repeat(4600)),
        NoNativeFixture::ClaudeEnvironmentReadinessRefused => {
            fs::write(state.join("wrong-claude-readiness"), "").unwrap();
        }
        NoNativeFixture::ClaudeSystemPromptFdRefused => {}
        NoNativeFixture::ClaudeStartReplyUnreadable => {
            fs::write(state.join("unreadable-claude-start-reply"), "").unwrap();
        }
        NoNativeFixture::CodexInitializationRefused => {
            install_codex_refusal_proof_controls(&fixture);
            fs::remove_file(state.join("first-call")).unwrap();
            fs::write(
                state.join("refusal-frames-1"),
                websocket_frame(r#"{"id":1,"error":{"code":-32603,"message":"fixture initialization refused"}}"#),
            )
            .unwrap();
        }
        NoNativeFixture::CodexPaneNotReady => {
            install_codex_refusal_proof_controls(&fixture);
            fs::remove_file(state.join("first-call")).unwrap();
            fs::write(state.join("pane-not-ready"), "").unwrap();
        }
        NoNativeFixture::CodexThreadStartReply { ephemeral, reply } => {
            install_codex_refusal_proof_controls(&fixture);
            fs::remove_file(state.join("first-call")).unwrap();
            let gate = serde_json::json!({
                "code":-32600,
                "message":"thread/start.dynamicTools requires experimentalApi capability",
            });
            let generic = serde_json::json!({
                "id":2, "error":{"code":-32603, "message":"fixture refused thread/start"}
            });
            let messages = match reply {
                CodexThreadStartReply::ExperimentalGate => {
                    vec![serde_json::json!({"id":2, "error":gate})]
                }
                CodexThreadStartReply::ContradictoryGate => vec![serde_json::json!({
                    "id":2,
                    "error":gate,
                    "result":{"thread":{"id":"unaccounted-thread"}},
                })],
                CodexThreadStartReply::CodeOnly => {
                    vec![serde_json::json!({"id":2, "error":{"code":-32601}})]
                }
                CodexThreadStartReply::NonObjectError => {
                    vec![serde_json::json!({"id":2, "error":gate.to_string()})]
                }
                CodexThreadStartReply::ReplyWithParams => {
                    vec![serde_json::json!({"id":2, "params":{}, "error":gate})]
                }
                CodexThreadStartReply::InvalidRpcVersion => {
                    vec![serde_json::json!({"id":2, "jsonrpc":"1.0", "error":gate})]
                }
                CodexThreadStartReply::GateLookalike => vec![serde_json::json!({
                    "id":2,
                    "error":{
                        "code":-32600,
                        "message":"thread/start.dynamicTools reported failure after experimentalApi initialization",
                    },
                })],
                CodexThreadStartReply::GateWithData => {
                    let mut error = gate;
                    error["data"] = serde_json::json!({"origin":"application"});
                    vec![serde_json::json!({"id":2, "error":error})]
                }
                CodexThreadStartReply::UncorrelatedGate => vec![
                    serde_json::json!({"id":9, "error":gate}),
                    serde_json::json!({"id":"2", "error":gate}),
                    serde_json::json!({"id":2, "method":"fixture/request", "error":gate}),
                    generic,
                ],
                CodexThreadStartReply::DuplicateEnvelopeId
                | CodexThreadStartReply::DuplicateErrorCode => Vec::new(),
                CodexThreadStartReply::MethodNotFound => vec![serde_json::json!({
                    "id":2, "error":{"code":-32601, "message":"method not found"}
                })],
                CodexThreadStartReply::GenericError => vec![generic],
            };
            let connection = if ephemeral { 1 } else { 2 };
            fs::write(
                state.join(format!("refusal-initialized-{connection}")),
                websocket_frame(r#"{"id":1,"result":{}}"#),
            )
            .unwrap();
            // Keep duplicate members literal: json! would collapse them
            // before the reply reaches the wire decoder.
            let frames = match reply {
                CodexThreadStartReply::DuplicateEnvelopeId => websocket_frame(
                    r#"{"id":9,"id":2,"error":{"code":-32600,"message":"thread/start.dynamicTools requires experimentalApi capability"}}"#,
                ),
                CodexThreadStartReply::DuplicateErrorCode => websocket_frame(
                    r#"{"id":2,"error":{"code":-32603,"code":-32600,"message":"thread/start.dynamicTools requires experimentalApi capability"}}"#,
                ),
                _ => messages
                    .iter()
                    .map(|message| websocket_frame(&message.to_string()))
                    .collect::<String>(),
            };
            fs::write(state.join(format!("refusal-frames-{connection}")), frames).unwrap();
            fixture.nexus.codex_endpoints.edit().timeout = Duration::from_secs(10);
        }
        NoNativeFixture::CodexThreadStartDisconnected => {
            let app_server = fixture.directory.path().join("fresh-codex");
            let source = fs::read_to_string(&app_server).unwrap();
            let fallback = r#"case "$n" in"#;
            assert!(source.contains(fallback));
            let disconnect = format!(
                r#"
if [ "$n" = 2 ]; then
    recording=$!
    printf '%b' '{initialized}'
    timeout 12 sh -c ': < "$0"' "$S/disconnect-after-start"
    kill "$recording" 2>/dev/null || :
    wait "$recording" 2>/dev/null || :
    exit
fi
"#,
                initialized = websocket_frame(r#"{"id":1,"result":{}}"#),
            );
            FixtureExecutable { path: app_server }.install(&source.replacen(
                fallback,
                &format!("{disconnect}{fallback}"),
                1,
            ));
            fixture.nexus.codex_endpoints.edit().timeout = Duration::from_secs(10);
            fs::remove_file(state.join("first-call")).unwrap();
        }
    }
    let disconnected = matches!(kind, NoNativeFixture::CodexThreadStartDisconnected);
    let unreadable = matches!(kind, NoNativeFixture::ClaudeStartReplyUnreadable);
    let ambiguous = disconnected
        || unreadable
        || matches!(kind, NoNativeFixture::CodexThreadStartReply { reply, .. }
            if !matches!(reply, CodexThreadStartReply::ExperimentalGate));
    if !ambiguous {
        fs::write(state.join("bare-inventory-full"), "").unwrap();
    }
    let native_starts = usize::from(unreadable);
    let start = || fixture.nexus.dispatch(Input::Start(at.clone()));
    let response = if let NoNativeFixture::CodexThreadStartReply { ephemeral, .. } = kind {
        let connection = if ephemeral { 1 } else { 2 };
        let reply = Latch::closed(state.join(format!("release-refusal-reply-{connection}")));
        let recording = state.join(format!("record-{connection}"));
        std::thread::scope(|scope| {
            let pending = scope.spawn(start);
            let observed = state.until_holds(Instant::now() + Duration::from_secs(5), &mut || {
                recording.client_messages().iter().any(|message| {
                    message["id"] == 2
                        && message["method"] == "thread/start"
                        && message["params"]["ephemeral"] == ephemeral
                })
            });
            reply.release();
            let response = pending.join().unwrap();
            assert!(
                observed,
                "the exact thread/start preceded its reply: {response:?}"
            );
            response
        })
    } else if disconnected {
        let disconnect = Latch::closed(state.join("disconnect-after-start"));
        std::thread::scope(|scope| {
            let pending = scope.spawn(start);
            let observed = state.until_holds(Instant::now() + Duration::from_secs(5), &mut || {
                state
                    .join("record-2")
                    .client_messages()
                    .iter()
                    .any(|message| {
                        message["method"] == "thread/start"
                            && message["params"]["ephemeral"] == false
                    })
            });
            disconnect.release();
            let response = pending.join().unwrap();
            assert!(
                observed,
                "the actual native start was requested: {response:?}"
            );
            response
        })
    } else if matches!(kind, NoNativeFixture::ClaudeSystemPromptFdRefused) {
        crate::herdr::launch::with_refused_system_prompt_allocation(start)
    } else {
        start()
    };
    let DownPhase::Starting(request) = fixture.nexus.store.down(&at).unwrap().unwrap().phase else {
        panic!("the exact attempt still owns Down.Starting")
    };
    let attempt = fixture
        .nexus
        .store
        .launch_attempt(&request.0)
        .unwrap()
        .unwrap();
    assert!(attempt.native_launch_binding_option.is_none());
    assert_eq!(fixture.nexus.store.opened_thread(&request.0).unwrap(), None);
    let proof = fixture.nexus.store.native_absence(&request).unwrap();
    let refusal = if ambiguous {
        let Output::StartRejected(refusal) = &response else {
            panic!(
                "expected the prior ambiguous refusal: {response:?}; {}",
                world.calls()
            );
        };
        assert!(
            proof.is_none(),
            "ambiguous native responses cannot mint no-effect proof"
        );
        refusal.clone()
    } else {
        assert_eq!(response, Output::LaunchPending(attempt.clone()));
        assert!(
            fixture
                .nexus
                .store
                .launch_outcome(&request.0)
                .unwrap()
                .is_none(),
            "uncertified pane teardown cannot terminalize the original ID"
        );
        proof
            .as_ref()
            .expect("durable native-absence plan")
            .rejection
            .clone()
    };
    let terminal = Output::StartRejected(refusal.clone());
    match kind {
        NoNativeFixture::ClaudeCommandTooLong => assert!(
            matches!(&refusal, StartRejection::HarnessSpawnRefused(refusal)
                if refusal.spawn_refusal_cause == signal_flow::SpawnRefusalCause::CommandTooLong
                    && refusal.opened_thread_option.is_none()),
            "{refusal:?}"
        ),
        _ => assert!(
            matches!(&refusal, StartRejection::NativeLaunchRefused(refusal)
            if refusal.native_launch_stage ==
                if codex.is_some() {
                    signal_flow::NativeLaunchStage::CodexThread
                } else {
                    signal_flow::NativeLaunchStage::Spawn
                }),
            "{refusal:?}"
        ),
    }
    if matches!(kind, NoNativeFixture::ClaudeEnvironmentReadinessRefused) {
        assert!(state.join("observed-wrong-claude-readiness").is_file());
    }
    if unreadable {
        assert_eq!(fs::read_to_string(state.join("harness")).unwrap(), "claude");
        assert!(
            !world.session().is_empty(),
            "native start appeared before reply"
        );
    }
    if matches!(kind, NoNativeFixture::CodexPaneNotReady) {
        // Nothing was created: no app-server connection, so no thread, no
        // link and no binding file, and Agent.Start was never submitted.
        assert_eq!(next_refusal_connection(state), 1);
        assert!(!state.join("record-1").exists());
        assert!(world.calls().contains("pane wait-output"));
    }
    if matches!(kind, NoNativeFixture::CodexInitializationRefused) {
        assert_eq!(next_refusal_connection(state), 2);
        assert!(
            state
                .join("record-1")
                .client_messages()
                .iter()
                .all(|message| message["method"] != "thread/start")
        );
    }
    if let NoNativeFixture::CodexThreadStartReply { ephemeral, .. } = kind {
        let connection = if ephemeral { 1 } else { 2 };
        assert_eq!(next_refusal_connection(state), connection + 1);
        let probe_record = state.join("record-1");
        let start_record = state.join(format!("record-{connection}"));
        let exact_start = |request: &serde_json::Value| {
            request["id"] == 2
                && request["method"] == "thread/start"
                && request["params"]["ephemeral"] == ephemeral
        };
        assert!(
            state.until_holds(Instant::now() + Duration::from_secs(5), &mut || {
                probe_record.client_messages().iter().any(|request| {
                    request["method"] == "thread/start" && request["params"]["ephemeral"] == true
                }) && start_record.client_messages().iter().any(exact_start)
            }),
            "the probe and the expected exact thread/start were emitted"
        );
        let start = start_record.client_messages();
        assert!(start.iter().any(|request| {
            request["method"] == "initialize"
                && (request["params"]["capabilities"]["experimentalApi"] == true) != ephemeral
        }));
        assert_eq!(
            start.iter().filter(|request| exact_start(request)).count(),
            1,
            "{start:?}"
        );
    }
    let replay = || Input::StartProfile(attempt.launch_profile.clone());
    let pane_closes = || {
        world
            .calls()
            .lines()
            .filter(|line| line.contains("pane close w7:p1"))
            .count()
    };
    let starts = || {
        world
            .calls()
            .lines()
            .filter(|line| line.contains("agent start"))
            .count()
    };
    let workspaces = || {
        world
            .calls()
            .lines()
            .filter(|line| line.contains("workspace create"))
            .count()
    };
    if !ambiguous {
        let proof = proof.unwrap();
        assert_eq!(proof.request, request);
        assert_eq!(proof.pane.launch_request_id, request);
        assert_eq!(proof.pane.herdr_pane_id.0, "w7:p1");
        assert_eq!(proof.pane.herdr_terminal_id.0, "term-fresh");
        assert_eq!(
            proof.proof,
            if codex.is_some() {
                NativeAbsence::CodexThreadNotOpened
            } else {
                NativeAbsence::ClaudeShellNotSubmitted
            }
        );
        assert_eq!(proof.rejection, refusal);
        assert!(!proof.pane_done);
        match inventory {
            Some(BareInventoryFault::BeforeClose(_)) => {
                assert!(state.join("bare-inventory-replied").is_file());
                assert_eq!(
                    pane_closes(),
                    0,
                    "malformed pre-Close view authorizes no Close"
                );
            }
            Some(BareInventoryFault::AfterClose(_)) => {
                assert!(
                    state.join("closed-7").is_file(),
                    "the exact Close succeeded"
                );
                assert!(state.join("bare-inventory-replied").is_file());
                assert_eq!(pane_closes(), 1, "only the positively Bare pane was closed");
            }
            None => assert_eq!(pane_closes(), 1, "first close was refused"),
        }
    }
    assert_eq!(workspaces(), 1);
    assert_eq!(starts(), native_starts);
    assert_eq!(
        fixture.nexus.dispatch_serially(replay(), Origin::Unbound),
        response
    );
    assert_eq!(fixture.nexus.dispatch(Input::Start(at.clone())), response);

    fixture.restarted();
    let stable = fixture.nexus.store.native_absence(&request).unwrap();
    assert_eq!(
        fixture.nexus.dispatch_meta(meta_signal_flow::Input::Resume),
        meta_signal_flow::Output::Resumed
    );
    assert_eq!(
        fixture.nexus.store.native_absence(&request).unwrap(),
        stable
    );
    assert_eq!(
        fixture.nexus.store.down(&at).unwrap().unwrap().phase,
        DownPhase::Starting(request.clone())
    );
    assert_eq!(workspaces(), 1, "Resume never starts a second launch");
    assert_eq!(starts(), native_starts);

    if !ambiguous {
        assert!(
            fixture
                .nexus
                .store
                .launch_outcome(&request.0)
                .unwrap()
                .is_none(),
            "Resume still cannot settle without a certified absence"
        );
    }
    if let Some(fault) = inventory {
        assert_eq!(
            pane_closes(),
            usize::from(matches!(fault, BareInventoryFault::AfterClose(_))),
            "recovery must not authorize an additional Close from malformed inventory"
        );
        assert!(
            !fixture
                .nexus
                .store
                .completed_native_absence(&request)
                .unwrap()
        );
        // Restore a full, consistent roster: the target is Bare before
        // any still-owed Close; after Close, only an unrelated seat remains.
        for (name, present) in [("bare-inventory", true), ("bare-inventory-post", false)] {
            fs::write(
                state.join(name),
                serde_json::to_vec(&bare_inventory_wire(present, None)).unwrap(),
            )
            .unwrap();
        }
    } else {
        fs::remove_file(state.join("close-refused")).unwrap();
    }
    if ambiguous {
        // Even positive pane absence alone cannot absolve unknown effects.
        fs::write(state.join("closed-7"), "").unwrap();
        if unreadable {
            fs::remove_file(state.join("harness")).unwrap();
        }
    }
    assert_eq!(
        fixture
            .nexus
            .dispatch_meta(meta_signal_flow::Input::HoldPermaflow(at.clone())),
        meta_signal_flow::Output::PermaflowHeld(at.clone())
    );
    assert_eq!(
        fixture
            .nexus
            .dispatch_meta(meta_signal_flow::Input::ReleasePermaflow(at.clone())),
        meta_signal_flow::Output::PermaflowReleased(at.clone())
    );
    assert_eq!(workspaces(), 1, "Release never starts a second launch");
    assert_eq!(starts(), native_starts);
    assert_eq!(
        fixture.nexus.dispatch_serially(replay(), Origin::Unbound),
        terminal
    );
    if ambiguous {
        assert!(
            fixture
                .nexus
                .store
                .native_absence(&request)
                .unwrap()
                .is_none()
        );
        assert_eq!(
            fixture.nexus.store.down(&at).unwrap().unwrap().phase,
            DownPhase::Starting(request)
        );
        assert_eq!(fixture.nexus.dispatch(Input::Start(at)), response);
        if codex.is_some() {
            assert_eq!(
                next_refusal_connection(state),
                if matches!(
                    kind,
                    NoNativeFixture::CodexThreadStartReply {
                        ephemeral: true,
                        ..
                    }
                ) {
                    2
                } else {
                    3
                },
                "no retry after ambiguity"
            );
        }
        assert_eq!(starts(), native_starts, "no retry after ambiguity");
        assert_eq!(workspaces(), 1, "no new pane after ambiguity");
        return;
    }

    assert!(
        fixture
            .nexus
            .store
            .completed_native_absence(&request)
            .unwrap()
    );
    assert_eq!(
        fixture.nexus.store.down(&at).unwrap().unwrap().phase,
        DownPhase::Down
    );
    assert_eq!(
        fixture.nexus.store.launch_outcome(&request.0).unwrap(),
        Some(crate::store::LaunchOutcome::StartRejected(refusal)),
        "the certified cleanup settles the original ID with its recorded refusal"
    );
    let closes = pane_closes();
    if inventory.is_some() {
        assert!(state.join("bare-inventory-certified").is_file());
        fs::remove_file(state.join("bare-inventory")).unwrap();
        fs::remove_file(state.join("bare-inventory-post")).unwrap();
        assert_eq!(
            closes, 1,
            "a known exact Bare pane closes once and a complete empty readback releases custody"
        );
    } else {
        assert_eq!(closes, 3, "two refused closes and one exact close");
    }
    fixture.restarted();
    assert_eq!(
        fixture.nexus.dispatch_meta(meta_signal_flow::Input::Resume),
        meta_signal_flow::Output::Resumed
    );
    assert_eq!(pane_closes(), closes, "proved teardown is not repeated");
    assert_eq!(
        fixture.nexus.dispatch_serially(replay(), Origin::Unbound),
        terminal
    );
    if let Some(setup) = &codex {
        if matches!(kind, NoNativeFixture::CodexPaneNotReady) {
            fs::remove_file(state.join("pane-not-ready")).unwrap();
        }
        script_another_codex_thread(&fixture, setup);
    } else {
        match kind {
            NoNativeFixture::ClaudeCommandTooLong => harness_flags(&fixture, ""),
            NoNativeFixture::ClaudeEnvironmentReadinessRefused => {
                fs::remove_file(state.join("wrong-claude-readiness")).unwrap();
            }
            NoNativeFixture::ClaudeSystemPromptFdRefused => {}
            _ => unreachable!("only affirmative Claude cases can release custody"),
        }
    }
    fs::remove_file(state.join("bare-inventory-full")).unwrap();
    let answer = fixture.nexus.dispatch(Input::Start(at.clone()));
    assert!(
        matches!(answer, Output::StartedDry(_)),
        "explicit fresh Start: {answer:?}; {}",
        world.calls()
    );
    assert_eq!(workspaces(), 2);
    assert_eq!(starts(), 1);
    assert!(fixture.nexus.store.down(&at).unwrap().is_none());
    assert_eq!(
        fixture.nexus.dispatch_serially(replay(), Origin::Unbound),
        terminal
    );
    assert_eq!(starts(), 1, "old request replay remains a refusal");
}

#[test]
fn claude_bare_pane_pre_submit_refusal_replays_until_release_proves_close() {
    refusal_before_native_launch(NoNativeFixture::ClaudeCommandTooLong);
}

#[test]
fn claude_pane_environment_readiness_refusal_keeps_exact_custody() {
    refusal_before_native_launch(NoNativeFixture::ClaudeEnvironmentReadinessRefused);
}

#[test]
fn claude_system_prompt_fd_refusal_keeps_exact_custody() {
    refusal_before_native_launch(NoNativeFixture::ClaudeSystemPromptFdRefused);
}

#[test]
fn claude_unreadable_reply_after_agent_start_never_proves_absence() {
    refusal_before_native_launch(NoNativeFixture::ClaudeStartReplyUnreadable);
}

const UNCERTIFIED_BARE_ROSTERS: &[BareInventoryShape] = {
    use BareInventoryField::{Empty, Missing, WrongType};
    use BareInventoryShape::*;
    &[
        PaneField("pane_id", Missing),
        PaneField("terminal_id", Missing),
        PaneField("terminal_id", WrongType),
        PaneField("terminal_id", Empty),
        PaneField("workspace_id", Empty),
        PaneField("tab_id", WrongType),
        PaneField("focused", WrongType),
        PaneField("agent_status", Empty),
        PaneField("revision", Missing),
        AgentField("pane_id", Missing),
        AgentField("terminal_id", Missing),
        AgentField("terminal_id", WrongType),
        AgentField("terminal_id", Empty),
        AgentField("workspace_id", WrongType),
        AgentField("tab_id", Empty),
        AgentField("focused", Missing),
        AgentField("agent_status", WrongType),
        AgentField("revision", Empty),
        ContradictoryPane,
        DuplicatePane,
        DuplicateTerminal,
        DuplicateAgent,
        MissingAgentPane,
        MissingLabeledPaneAgent,
        AgentTerminalMismatch,
        AgentSessionMismatch,
        TargetNativeSession,
        ResultAndError,
        ErrorOnly,
    ]
};

#[test]
fn malformed_pre_close_herdr_inventory_cannot_authorize_bare_pane_close() {
    for &shape in UNCERTIFIED_BARE_ROSTERS {
        refusal_before_native_launch_with_inventory(
            NoNativeFixture::ClaudeCommandTooLong,
            Some(BareInventoryFault::BeforeClose(shape)),
        );
    }
}

#[test]
fn malformed_post_close_herdr_inventory_cannot_release_down_start() {
    for &shape in UNCERTIFIED_BARE_ROSTERS {
        refusal_before_native_launch_with_inventory(
            NoNativeFixture::ClaudeCommandTooLong,
            Some(BareInventoryFault::AfterClose(shape)),
        );
    }
}

const INCOMPLETE_BARE_SESSIONS: &[BareInventoryShape] = {
    use BareInventoryField::{Empty, Missing, WrongType};
    use BareInventoryShape::*;
    &[
        SnapshotField("version", Missing),
        SnapshotField("version", WrongType),
        SnapshotField("version", Empty),
        SnapshotField("protocol", Missing),
        SnapshotField("protocol", WrongType),
        UnsupportedProtocol,
        SnapshotField("workspaces", Missing),
        SnapshotField("workspaces", WrongType),
        SnapshotField("tabs", Missing),
        SnapshotField("tabs", WrongType),
        SnapshotField("layouts", Missing),
        SnapshotField("layouts", WrongType),
        SnapshotField("panes", Missing),
        SnapshotField("panes", WrongType),
        SnapshotField("agents", Missing),
        SnapshotField("agents", WrongType),
        SnapshotField("focused_pane_id", WrongType),
        TargetFocusContradiction,
        TargetLayoutContradiction,
        WrongActiveTab,
        WrongTabWorkspace,
        WrongWorkspaceCount,
        WrongTabStatus,
        MissingLayout,
        WrongLayoutFocus,
        MalformedLayoutRect,
        MalformedLayoutSplit,
    ]
};

#[test]
fn incomplete_session_snapshot_cannot_authorize_bare_pane_close() {
    for &shape in INCOMPLETE_BARE_SESSIONS {
        refusal_before_native_launch_with_inventory(
            NoNativeFixture::ClaudeCommandTooLong,
            Some(BareInventoryFault::BeforeClose(shape)),
        );
    }
}

#[test]
fn incomplete_session_snapshot_cannot_complete_bare_pane_close() {
    for &shape in INCOMPLETE_BARE_SESSIONS {
        refusal_before_native_launch_with_inventory(
            NoNativeFixture::ClaudeCommandTooLong,
            Some(BareInventoryFault::AfterClose(shape)),
        );
    }
}

#[test]
fn codex_pre_thread_init_refusal_replays_until_release_proves_close() {
    refusal_before_native_launch(NoNativeFixture::CodexInitializationRefused);
}

#[test]
fn codex_pane_not_ready_opens_no_thread_and_replays_until_release_proves_close() {
    refusal_before_native_launch(NoNativeFixture::CodexPaneNotReady);
}

#[test]
fn codex_thread_start_exact_gate_replays_until_exact_pane_proof() {
    refusal_before_native_launch(NoNativeFixture::CodexThreadStartReply {
        ephemeral: false,
        reply: CodexThreadStartReply::ExperimentalGate,
    });
}

#[test]
fn codex_generic_rpc_refusal_after_thread_start_does_not_prove_absence() {
    refusal_before_native_launch(NoNativeFixture::CodexThreadStartReply {
        ephemeral: false,
        reply: CodexThreadStartReply::GenericError,
    });
}

#[test]
fn codex_method_not_found_on_thread_start_does_not_prove_absence() {
    for ephemeral in [true, false] {
        refusal_before_native_launch(NoNativeFixture::CodexThreadStartReply {
            ephemeral,
            reply: CodexThreadStartReply::MethodNotFound,
        });
    }
}

#[test]
fn codex_contradictory_thread_start_gate_never_proves_absence() {
    for ephemeral in [true, false] {
        refusal_before_native_launch(NoNativeFixture::CodexThreadStartReply {
            ephemeral,
            reply: CodexThreadStartReply::ContradictoryGate,
        });
    }
}

#[test]
fn codex_malformed_or_untrusted_thread_start_gate_never_proves_absence() {
    for ephemeral in [true, false] {
        for reply in [
            CodexThreadStartReply::CodeOnly,
            CodexThreadStartReply::NonObjectError,
            CodexThreadStartReply::ReplyWithParams,
            CodexThreadStartReply::InvalidRpcVersion,
            CodexThreadStartReply::GateLookalike,
            CodexThreadStartReply::GateWithData,
            CodexThreadStartReply::UncorrelatedGate,
            CodexThreadStartReply::DuplicateEnvelopeId,
            CodexThreadStartReply::DuplicateErrorCode,
        ] {
            refusal_before_native_launch(NoNativeFixture::CodexThreadStartReply {
                ephemeral,
                reply,
            });
        }
    }
}

#[test]
fn codex_disconnect_after_thread_start_remains_fenced_even_if_pane_is_gone() {
    refusal_before_native_launch(NoNativeFixture::CodexThreadStartDisconnected);
}

/// Reserve actually runs the Claude flow-id helper before Open. A fixture
/// latch there captures the exact Down.Starting request and can make the
/// fake Herdr binary genuinely unspawnable before workspace/create.
#[derive(Clone, Copy)]
enum WorkspaceCreateFixture {
    Unspawned,
    RootGoneAfterReserve,
    MissingTerminalAfterCreate,
    UnreadableAfterCreate,
    UnrecordedAfterCreate,
}

fn refused_workspace_create(kind: WorkspaceCreateFixture) {
    use crate::event_wait::AwaitsDirectory;
    use crate::fixture_executable::{HoldsLatch, Latch};
    use crate::store::down::{DownPhase, RecordsDown};
    use crate::store::launch_no_pane::KeepsLaunchNoPane;
    use crate::store::opened_thread::RecordsOpenedThreads;
    use crate::store::{ReadsCreatedLaunchPane, ReadsLaunchAttempt};
    use crate::test_faults::{InjectsCrashes, RefusedWrite};
    use crate::{Dispatches, DispatchesSerially};
    use signal_flow::{Input, LaunchAttemptPhase, NativeLaunchStage, Output, StartRejection};
    use std::time::{Duration, Instant};

    let mut fixture = NexusFixture::new();
    let world = fixture.fresh_claude_world();
    let state = &world.state;
    let at = address(Model::Sol);
    let root = state.join("launch-root");
    fs::create_dir(&root).unwrap();
    maintain_at_root(
        &fixture,
        at.clone(),
        Some(meta_signal_flow::Root(root.to_string_lossy().into_owned())),
        false,
    );
    fs::write(state.join("restart-world"), "").unwrap();
    let proved_no_workspace = matches!(
        kind,
        WorkspaceCreateFixture::Unspawned | WorkspaceCreateFixture::RootGoneAfterReserve
    );
    match kind {
        WorkspaceCreateFixture::Unspawned => {
            fs::write(state.join("remove-herdr-on-reserve"), "").unwrap();
        }
        WorkspaceCreateFixture::RootGoneAfterReserve => {
            fs::write(state.join("remove-root-on-reserve"), "").unwrap();
        }
        WorkspaceCreateFixture::MissingTerminalAfterCreate => {
            fs::write(state.join("workspace-create-missing-terminal"), "").unwrap();
        }
        WorkspaceCreateFixture::UnreadableAfterCreate => {
            fs::write(state.join("workspace-create-unreadable"), "").unwrap();
        }
        WorkspaceCreateFixture::UnrecordedAfterCreate => {
            fixture
                .nexus
                .store
                .faults
                .refuse_next(RefusedWrite::CreatedLaunchPane);
        }
    }

    let helper = fixture.directory.path().join("native-transcripts/flow-id");
    let mut script = fs::read_to_string(&helper).unwrap();
    let release = Latch::closed(state.join("release-workspace-reserve"));
    let hidden_herdr = state.join("herdr-unspawnable");
    script.push_str(&format!(
        r#"
if [ -p '{latch}' ]; then
    : > '{state}/workspace-reserve-entered'
    timeout 10 sh -c ': < "$0"' '{latch}' || exit 1
fi
if [ -f '{state}/remove-herdr-on-reserve' ]; then
    mv '{herdr}' '{hidden}' || exit 1
    rm '{state}/remove-herdr-on-reserve'
fi
if [ -f '{state}/remove-root-on-reserve' ]; then
    rmdir '{root}' || exit 1
    rm '{state}/remove-root-on-reserve'
fi
"#,
        latch = release.path.display(),
        state = state.display(),
        herdr = fixture.snapshot_program.display(),
        hidden = hidden_herdr.display(),
        root = root.display(),
    ));
    FixtureExecutable { path: helper }.install(&script);

    let (response, request) = std::thread::scope(|scope| {
        let start = scope.spawn(|| fixture.nexus.dispatch(Input::Start(at.clone())));
        let entered = state.until_holds(Instant::now() + Duration::from_secs(5), &mut || {
            state.join("workspace-reserve-entered").is_file()
        });
        let down = fixture.nexus.store.down(&at).unwrap();
        release.release();
        let response = start.join().unwrap();
        assert!(entered, "the real Reserve was reached: {response:?}");
        let DownPhase::Starting(request) = down.expect("exact issued Start fence").phase else {
            panic!("Reserve did not have an exact Start owner");
        };
        (response, request)
    });
    drop(release);
    let Output::StartRejected(rejection) = &response else {
        panic!("workspace/create refused: {response:?}; {}", world.calls());
    };
    if matches!(kind, WorkspaceCreateFixture::UnrecordedAfterCreate) {
        assert_eq!(*rejection, StartRejection::LaunchPersistenceRefused);
    } else {
        assert!(
            matches!(rejection, StartRejection::NativeLaunchRefused(refusal)
            if refusal.native_launch_stage == NativeLaunchStage::Open)
        );
    }
    let attempt = fixture
        .nexus
        .store
        .launch_attempt(&request.0)
        .unwrap()
        .unwrap();
    assert_eq!(
        attempt.launch_attempt_phase,
        LaunchAttemptPhase::NativeLaunchIntentRecorded
    );
    assert_eq!(
        attempt
            .native_launch_intent_option
            .unwrap()
            .launch_request_id,
        request
    );
    assert!(attempt.native_launch_binding_option.is_none());
    assert_eq!(fixture.nexus.store.opened_thread(&request.0).unwrap(), None);
    assert_eq!(
        fixture
            .nexus
            .store
            .recorded_launch_pane(&request.0)
            .unwrap(),
        None
    );
    let replay = || Input::StartProfile(attempt.launch_profile.clone());
    let expected_phase = if proved_no_workspace {
        DownPhase::Down
    } else {
        DownPhase::Starting(request.clone())
    };
    let assert_custody = |fixture: &NexusFixture| {
        let store = &fixture.nexus.store;
        assert_eq!(store.down(&at).unwrap().unwrap().phase, expected_phase);
        assert_eq!(
            store.completed_launch_no_pane(&request).unwrap(),
            proved_no_workspace
        );
        let proof = store.launch_no_pane(&request).unwrap();
        if proved_no_workspace {
            let proof = proof.expect("affirmative no-workspace evidence survives reopen");
            assert_eq!(proof.request, request);
            assert_eq!(&proof.rejection, rejection);
        } else {
            assert!(proof.is_none(), "an unrecorded pane cannot mint a proof");
        }
    };
    assert_custody(&fixture);
    let workspaces = || {
        world
            .calls()
            .lines()
            .filter(|line| line.contains("workspace create"))
            .count()
    };
    assert_eq!(workspaces(), usize::from(!proved_no_workspace));
    assert_eq!(world.claude_starts(), 0);
    assert!(
        !world.calls().contains("pane close"),
        "no known pane may be closed"
    );
    if proved_no_workspace {
        assert!(!state.join("workspace").exists());
        match kind {
            WorkspaceCreateFixture::Unspawned => {
                assert!(hidden_herdr.is_file());
                assert!(!fixture.snapshot_program.exists());
                fs::rename(&hidden_herdr, &fixture.snapshot_program).unwrap();
            }
            WorkspaceCreateFixture::RootGoneAfterReserve => {
                assert!(!root.exists());
                fs::create_dir(&root).unwrap();
            }
            _ => unreachable!(),
        }
    } else {
        assert_eq!(fs::read_to_string(state.join("workspace")).unwrap(), "7");
        // The unknown effect remains fenced even when Herdr later reports
        // an empty inventory: an absent mapping is not a no-create proof.
        fs::write(state.join("closed-7"), "").unwrap();
    }
    assert_eq!(
        fixture.nexus.dispatch_serially(replay(), Origin::Unbound),
        response
    );
    fixture.restarted();
    assert_custody(&fixture);
    assert_eq!(
        fixture.nexus.dispatch_meta(meta_signal_flow::Input::Resume),
        meta_signal_flow::Output::Resumed
    );
    assert_eq!(
        fixture
            .nexus
            .dispatch_meta(meta_signal_flow::Input::HoldPermaflow(at.clone())),
        meta_signal_flow::Output::PermaflowHeld(at.clone()),
    );
    assert_eq!(
        fixture
            .nexus
            .dispatch_meta(meta_signal_flow::Input::ReleasePermaflow(at.clone())),
        meta_signal_flow::Output::PermaflowReleased(at.clone()),
    );
    assert_custody(&fixture);
    assert_eq!(
        fixture.nexus.dispatch_serially(replay(), Origin::Unbound),
        response
    );
    assert_eq!(workspaces(), usize::from(!proved_no_workspace));
    assert_eq!(world.claude_starts(), 0, "Resume/Release never opens again");

    let separately_explicit = fixture.nexus.dispatch(Input::Start(at.clone()));
    if proved_no_workspace {
        assert!(
            matches!(separately_explicit, Output::StartedDry(_)),
            "{separately_explicit:?}; {}",
            world.calls()
        );
        assert!(fixture.nexus.store.down(&at).unwrap().is_none());
        assert_eq!(world.claude_starts(), 1);
    } else {
        assert_eq!(separately_explicit, response);
        assert_custody(&fixture);
        assert_eq!(world.claude_starts(), 0);
    }
    assert_eq!(
        fixture.nexus.dispatch_serially(replay(), Origin::Unbound),
        response
    );
    assert_eq!(
        workspaces(),
        1,
        "neither recovery nor same-request replay creates a second workspace"
    );
    assert!(!world.calls().contains("pane close"));
}

#[test]
fn unspawned_herdr_create_gives_back_exact_down_start_custody() {
    refused_workspace_create(WorkspaceCreateFixture::Unspawned);
}

#[test]
fn root_disappearing_after_reserve_proves_no_workspace_was_created() {
    refused_workspace_create(WorkspaceCreateFixture::RootGoneAfterReserve);
}

#[test]
fn herdr_create_with_missing_terminal_keeps_unknown_workspace_effect_fenced() {
    refused_workspace_create(WorkspaceCreateFixture::MissingTerminalAfterCreate);
}

#[test]
fn unreadable_herdr_create_reply_keeps_unknown_workspace_effect_fenced() {
    refused_workspace_create(WorkspaceCreateFixture::UnreadableAfterCreate);
}

#[test]
fn unrecorded_herdr_pane_keeps_known_workspace_effect_fenced() {
    refused_workspace_create(WorkspaceCreateFixture::UnrecordedAfterCreate);
}

/// A Codex launch as a Nexus that exited mid-way left it: reserved, its
/// native intent recorded, its pane created and its thread recorded, its
/// first turn pending on a send call; nothing settled. Returns the
/// sender's profile and the state directory of the fakes.
fn interrupted_launch(fixture: &mut NexusFixture) -> FirstTurnSend {
    use crate::store::RecordsCreatedLaunchPane;
    use crate::store::opened_thread::RecordsOpenedThreads;
    let recipient = address(Model::Sol);
    fixture
        .nexus
        .store
        .seed_metaflow(metaflow(Model::Sol, State::Asleep, vec![], vec![]));
    let setup = fixture.first_turn_send(recipient);
    // The startup snapshot includes the pane inventory. No pane appears
    // until a test explicitly supplies one; a missing inventory is unknown.
    fs::write(setup.world.state.join("restart-world"), "").unwrap();
    let composed = fixture
        .nexus
        .composer
        .current()
        .compose(
            crate::composition::HarnessedProfile {
                remembered_flows: crate::generated::starter::RememberedFlows(Vec::new()),
                harness_kind: HarnessKind::Codex,
                launch_profile: setup.sender.clone(),
            },
            Vec::<signal_flow::LeaveOut>::new(),
        )
        .unwrap();
    fixture
        .nexus
        .store
        .reserve_launch_attempt(&composed, Origin::Unbound)
        .unwrap();
    assert!(
        fixture
            .nexus
            .store
            .record_native_launch_intent(NativeLaunchIntent {
                launch_request_id: setup.sender.launch_request_id.clone(),
                prompt_sha256: composed.first_prompt_payload.prompt_sha256.clone(),
                harness_kind: HarnessKind::Codex,
                model_name: setup.sender.model_name.clone(),
                effort: setup.sender.effort.clone(),
                system_prompt_sha256: composed.system_prompt.system_prompt_sha256.clone(),
                prompt_sha256_vector: composed.part_hashes(),
            })
            .unwrap()
    );
    assert!(
        fixture
            .nexus
            .store
            .record_created_launch_pane(signal_flow::HerdrPaneBinding {
                launch_request_id: setup.sender.launch_request_id.clone(),
                herdr_session_name: signal_flow::HerdrSessionName("fixture-session".into()),
                herdr_agent_name: signal_flow::HerdrAgentName(composed.launch_agent_name()),
                herdr_workspace_id: signal_flow::HerdrWorkspaceId("w7".into()),
                herdr_pane_id: signal_flow::HerdrPaneId("w7:p1".into()),
                herdr_terminal_id: signal_flow::HerdrTerminalId("term-fresh".into()),
            })
            .unwrap()
    );
    assert!(
        fixture
            .nexus
            .store
            .record_opened_thread(&setup.sender.launch_request_id.0, FRESH_THREAD)
            .unwrap()
    );
    // The app-server the restarted Nexus meets: the send-tool probe; the
    // connection that resumes the thread, to which the pending calls are
    // replayed after its answer, then the barrier's answer, then the
    // calls again (the barrier is itself a resume), then the answer to the
    // read that shows the answers read; and the account that archives the
    // thread.
    let initialized = websocket_frame(r#"{"id":1,"result":{}}"#);
    let probe = [
        initialized.clone(),
        websocket_frame(
            r#"{"id":2,"error":{"code":-32600,"message":"thread/start.dynamicTools requires experimentalApi capability"}}"#,
        ),
    ]
    .concat();
    let resumed = [
        initialized.clone(),
        websocket_frame(r#"{"id":2,"result":{"thread":{}}}"#),
    ]
    .concat();
    let barrier = [
        websocket_frame(r#"{"id":3,"result":{"thread":{}}}"#),
        websocket_frame(r#"{"id":4,"result":{"thread":{}}}"#),
    ];
    let (barrier, answers_read) = (&barrier[0], &barrier[1]);
    let account = [
        initialized.clone(),
        websocket_frame(r#"{"id":2,"result":{"data":[{"status":"inProgress"}]}}"#),
        websocket_frame(r#"{"id":3,"result":{}}"#),
    ]
    .concat();
    let archive_refused = [
        initialized,
        websocket_frame(r#"{"id":2,"result":{"data":[{"status":"inProgress"}]}}"#),
        websocket_frame(r#"{"id":3,"error":{"code":-32603,"message":"archive refused"}}"#),
    ]
    .concat();
    let app_server = fixture.directory.path().join("restarted-codex");
    FixtureExecutable {
        path: app_server.clone(),
    }
    .install(&format!(
        "#!/bin/sh\nS='{state}'\nn=$(cat \"$S/restart-invocations\" 2>/dev/null || printf 0); n=$((n + 1)); printf '%s' \"$n\" > \"$S/restart-invocations\"\nwhile IFS= read -r line; do line=$(printf '%s' \"$line\" | tr -d '\\r'); [ -z \"$line\" ] && break; done\nexec 3<&0; cat <&3 > \"$S/restart-record-$n\" &\nprintf '%b' 'HTTP/1.1 101 Switching Protocols\\r\\nUpgrade: websocket\\r\\nConnection: Upgrade\\r\\nSec-WebSocket-Accept: s3pPLMBiTxaQ9kYGzzhZRbK+xOo=\\r\\n\\r\\n'\ncase \"$((n % 3))\" in\n  1) printf '%b' '{probe}' ;;\n  2) printf '%b' '{resumed}'; replay() {{ for c in first-call second-call; do [ -e \"$S/$c\" ] && printf '%b' \"$(cat \"$S/$c\")\"; done; }}; replay; printf '%b' '{barrier}'; replay; printf '%b' '{answers_read}' ;;\n  0) if [ -e \"$S/archive-refused\" ]; then printf '%b' '{archive_refused}'; else printf '%b' '{account}'; fi ;;\nesac\nwait\n",
        state = setup.world.state.display(),
    ));
    fixture
        .nexus
        .codex_endpoints
        .edit()
        .legacy_mut(flow_ethos::CodexServer::First)
        .client_path = app_server;
    setup
}

/// What the restarted Nexus wrote on the connection `record` that resumed
/// the interrupted thread, once it holds the read that shows the answers
/// read: the Nexus writes that read after the answers, and the fixture
/// copies the connection in order.
fn resumed_connection(state: &std::path::Path, record: &str) -> Vec<serde_json::Value> {
    use super::send_tool::ReadsClientFrames;
    use crate::event_wait::AwaitsDirectory;
    let path = state.join(record);
    let shows_read = |messages: &[serde_json::Value]| {
        messages.iter().any(|message| {
            message.get("method").and_then(serde_json::Value::as_str) == Some("thread/read")
                && message.get("id") == Some(&serde_json::json!(4))
        })
    };
    let held = state.until_holds(
        std::time::Instant::now() + std::time::Duration::from_secs(30),
        &mut || shows_read(&path.client_messages()),
    );
    let messages = path.client_messages();
    assert!(held, "the answers are shown read: {messages:?}");
    messages
}

fn assert_archived_on_connection(state: &std::path::Path, record: &str) {
    use super::send_tool::ReadsClientFrames;
    use crate::event_wait::AwaitsDirectory;
    let path = state.join(record);
    // The fixture writes its reply separately from the background copy of
    // the request. The observed reply does not mean the copy has caught up.
    let held = state.until_holds(
        std::time::Instant::now() + std::time::Duration::from_secs(30),
        &mut || {
            path.client_messages()
                .iter()
                .any(|message| message["method"] == "thread/archive")
        },
    );
    assert!(
        held,
        "the archive request was not recorded: {:?}",
        path.client_messages()
    );
}

/// A persisted global Hold keeps startup reconciliation from settling or
/// cleaning an interrupted native launch. Only the owner's Resume takes up
/// that debt, using the same cleanup body as a normal unheld startup.
#[test]
fn persisted_global_hold_defers_interrupted_launch_cleanup_until_owner_resume() {
    use crate::Dispatches;
    use crate::generated::overriding::{Holding, RemembersOverrides};
    use crate::launching::ReconcilesInterruptedLaunches;
    use crate::send_tool::{KeepsSendToolResponders, SendToolResponders};
    use crate::store::opened_thread::RecordsOpenedThreads;
    use crate::store::{ReadsLaunchAttempt, RecordsCreatedLaunchPane, RecordsLaunchOutcome};
    use crate::test_faults::{InjectsCrashes, RefusedWrite};
    for registered in [false, true] {
        use crate::store::launch_cleanup::{CompletesCleanup, KeepsLaunchCleanups};
        let mut fixture = NexusFixture::new();
        let setup = interrupted_launch(&mut fixture);
        let state = setup.world.state.clone();
        let launch = setup.sender.launch_request_id.clone();
        let herdr = launch_pane_herdr(&fixture);
        fs::write(
            herdr.join("agents"),
            serde_json::json!([launch_pane_agent(Some(FRESH_THREAD))]).to_string(),
        )
        .unwrap();
        let pane = fixture
            .nexus
            .store
            .request_harness_start(&launch.0)
            .unwrap()
            .unwrap();
        if registered {
            let binding = NativeLaunchBinding {
                launch_request_id: launch.clone(),
                flow_id: flow_ethos::FlowId("abc123".into()),
                native_session_id: signal_flow::NativeSessionId(FRESH_THREAD.into()),
                harness_kind: HarnessKind::Codex,
                herdr_pane_binding: pane.clone(),
            };
            assert!(
                fixture
                    .nexus
                    .store
                    .record_native_launch_binding(binding.clone())
                    .unwrap()
            );
            let mut node = fixture.node();
            node.flow_id = binding.flow_id.clone();
            node.session_id = signal_flow::SessionId(FRESH_THREAD.into());
            node.flow_lifecycle = FlowLifecycle::Pending;
            node.origin = Origin::Unbound;
            node.endpoint_selection = EndpointSelection::Unavailable;
            node.herdr_route_selection = HerdrRouteSelection::Available(HerdrRoute {
                herdr_session_name: pane.herdr_session_name,
                herdr_agent_name: pane.herdr_agent_name,
                herdr_pane_id: pane.herdr_pane_id,
                herdr_terminal_id: pane.herdr_terminal_id,
            });
            fixture
                .nexus
                .store
                .register_flow_in_role(
                    node,
                    signal_flow::CallerIdentity {
                        flow_id: binding.flow_id,
                        aspect: setup.sender.address.aspect.clone(),
                        model_name: setup.sender.model_name.clone(),
                    },
                )
                .unwrap();
        }
        let acknowledged = fixture.staged_launch("acknowledged-live", None);
        acknowledged.reserve(&fixture.nexus);
        acknowledged.record_native_intent(&fixture.nexus);
        acknowledged.bind(&fixture.nexus);
        acknowledged.register_and_acknowledge(&fixture.nexus);
        // This independent thread is observable even though its launch
        // remains unconfirmed. Resume must snapshot it before switching.
        fixture.native_activity(&acknowledged.binding.flow_id.0, Working);
        assert!(
            fixture
                .nexus
                .store
                .seats()
                .unwrap()
                .iter()
                .any(|seat| seat.flow_id == acknowledged.binding.flow_id)
        );
        assert!(
            fixture
                .nexus
                .store
                .record_opened_thread(
                    &acknowledged.profile.launch_request_id.0,
                    &acknowledged.binding.native_session_id.0,
                )
                .unwrap()
        );
        let mut responders = SendToolResponders::default();
        let wanted = responders.wanted(&fixture.nexus);
        assert!(!wanted.contains_key(FRESH_THREAD));
        assert!(wanted.contains_key(&acknowledged.binding.native_session_id.0));
        assert_eq!(
            fixture.nexus.dispatch_meta(meta_signal_flow::Input::Hold),
            meta_signal_flow::Output::Held
        );
        let held = fixture.nexus.store.holding().unwrap();
        assert!(matches!(held, Holding::Held(_)));
        let attempt = fixture.nexus.store.launch_attempt(&launch.0).unwrap();
        let calls = fs::read(herdr.join("calls")).unwrap_or_default();

        fixture.restarted();
        assert_eq!(fixture.nexus.store.holding().unwrap(), held);
        let wanted = responders.wanted(&fixture.nexus);
        assert!(!wanted.contains_key(FRESH_THREAD));
        assert!(wanted.contains_key(&acknowledged.binding.native_session_id.0));
        fixture.nexus.reconcile_interrupted_launches();
        fixture.nexus.recover_wakes();
        assert_eq!(fixture.nexus.store.holding().unwrap(), held);
        assert_eq!(
            fixture.nexus.store.launch_attempt(&launch.0).unwrap(),
            attempt
        );
        assert_eq!(fixture.nexus.store.launch_outcome(&launch.0).unwrap(), None);
        assert_eq!(fixture.nexus.store.launch_cleanup(&launch.0).unwrap(), None);
        assert!(!state.join("restart-invocations").exists());
        assert_eq!(fs::read(herdr.join("calls")).unwrap_or_default(), calls);

        fixture
            .nexus
            .store
            .faults
            .refuse_next(RefusedWrite::OverrideTransition);
        assert!(matches!(
            fixture.nexus.dispatch_meta(meta_signal_flow::Input::Resume),
            meta_signal_flow::Output::Refused(meta_signal_flow::Refused_Data::StoreRefused(_))
        ));
        assert_eq!(fixture.nexus.store.holding().unwrap(), held);
        assert_eq!(fixture.nexus.store.launch_cleanup(&launch.0).unwrap(), None);
        assert!(!state.join("restart-invocations").exists());
        assert_eq!(
            fixture.nexus.dispatch_meta(meta_signal_flow::Input::Resume),
            meta_signal_flow::Output::Resumed
        );
        assert_eq!(fixture.nexus.store.holding().unwrap(), Holding::Acting);
        assert!(!responders.wanted(&fixture.nexus).contains_key(FRESH_THREAD));
        assert!(
            fixture
                .nexus
                .store
                .launch_outcome(&launch.0)
                .unwrap()
                .is_some()
        );
        let cleanup = fixture
            .nexus
            .store
            .launch_cleanup(&launch.0)
            .unwrap()
            .unwrap();
        assert!(cleanup.is_complete(), "{cleanup:?}");
        let calls = fs::read_to_string(herdr.join("calls")).unwrap();
        assert!(calls.contains("pane close"), "{calls}");
        let native_calls = fs::read_to_string(state.join("restart-invocations")).unwrap();
        assert_eq!(native_calls, "3");
        let settled = fixture.nexus.store.launch_outcome(&launch.0).unwrap();
        fixture.nexus.reconcile_interrupted_launches();
        assert_eq!(
            fixture.nexus.store.launch_outcome(&launch.0).unwrap(),
            settled
        );
        assert_eq!(
            fs::read_to_string(state.join("restart-invocations")).unwrap(),
            native_calls
        );
        assert_eq!(fs::read_to_string(herdr.join("calls")).unwrap(), calls);
    }
}

/// The calls an app-server replays on resume are all taken, however many:
/// the Nexus resumes the thread a second time as the replay's end (the
/// app-server answers each resume of a running thread only after the
/// replay of the one before it), answers each call once, after that end,
/// and closes the connection only once a read's answer shows its answers
/// read. No window is waited out: the calls the barrier's own resume
/// replays again after its answer are not answered twice.
#[test]
fn every_call_replayed_before_the_resume_barrier_is_answered_once() {
    use crate::launching::ReconcilesInterruptedLaunches;
    let mut fixture = NexusFixture::new();
    let setup = interrupted_launch(&mut fixture);
    let state = setup.world.state.clone();
    let second = serde_json::json!({
        "id": FIRST_CALL_REQUEST + 1,
        "method": "item/tool/call",
        "params": {
            "threadId": FRESH_THREAD,
            "turnId": "turn-fresh",
            "callId": "call-second",
            "tool": "send",
            "arguments": {
                "target": {
                    "aspect": "Mind",
                    "topic": setup.recipient.topic.0,
                    "model": format!("{:?}", setup.recipient.model)
                },
                "kind": "Order",
                "body": "a second call"
            }
        }
    });
    fs::write(
        state.join("second-call"),
        websocket_frame(&second.to_string()),
    )
    .unwrap();

    // The thread's launch configuration, as its launch recorded it.
    let configuration = {
        use crate::codex::NamesCodexThread;
        use crate::store::codex_thread_configuration::KeepsCodexThreadConfiguration;
        let configuration = crate::codex::CodexThreadConfiguration(
            serde_json::json!({
                "mcp_servers.flow": { "command": "/bin/flow-mcp", "args": ["--socket-links", "/links"] },
                "shell_environment_policy.set.PATH": "/nexus/bin:/bin"
            })
            .as_object()
            .unwrap()
            .clone(),
        )
        .named(
            "123456",
            std::path::Path::new("/workspace/flows/123456"),
            std::path::Path::new("/links/123456.sock"),
        );
        assert!(
            fixture
                .nexus
                .store
                .record_codex_thread_configuration(FRESH_THREAD, &configuration)
                .unwrap()
        );
        configuration
    };

    fixture.nexus.reconcile_interrupted_launches();

    let written = resumed_connection(&state, "restart-record-2");
    let position = |holds: &dyn Fn(&serde_json::Value) -> bool| {
        written
            .iter()
            .position(holds)
            .unwrap_or_else(|| panic!("not written: {written:?}"))
    };
    let request = |id: u64, method: &'static str| {
        move |message: &serde_json::Value| {
            message.get("id") == Some(&serde_json::json!(id))
                && message.get("method").and_then(serde_json::Value::as_str) == Some(method)
        }
    };
    let resumed = position(&request(2, "thread/resume"));
    let barrier = position(&request(3, "thread/resume"));
    let read = position(&request(4, "thread/read"));
    // The restarted Nexus resumes the thread with the launch configuration
    // its launch recorded.
    assert_eq!(
        written[resumed].pointer("/params/config"),
        Some(&serde_json::Value::Object(configuration.0.clone()))
    );
    for call in [FIRST_CALL_REQUEST, FIRST_CALL_REQUEST + 1] {
        let answers = written
            .iter()
            .enumerate()
            .filter(|(_, message)| {
                message.get("id") == Some(&serde_json::json!(call))
                    && message.get("method").is_none()
            })
            .collect::<Vec<_>>();
        assert_eq!(answers.len(), 1, "call {call} answered once: {written:?}");
        let (at, answer) = answers[0];
        assert!(
            resumed < barrier && barrier < at && at < read,
            "{written:?}"
        );
        assert!(answer.to_string().contains("ThreadUnowned"), "{answer}");
    }
    assert!(stored(&fixture, Model::Sol).queue.0.is_empty());
}

/// A Nexus restarted after a Codex launch had durably opened its thread
/// and its first turn's send call was pending: the launch is reconciled at
/// the start. The replayed call is refused and nothing is queued, the
/// thread is archived, and the launch is settled refused; no second launch
/// is made, a replayed Start answers the settlement, and a second start
/// finds nothing to reconcile.
#[test]
fn a_launch_interrupted_with_its_first_call_pending_is_refused_archived_and_settled_at_restart() {
    use crate::DispatchesSerially;
    use crate::launching::ReconcilesInterruptedLaunches;
    use crate::store::RecordsLaunchOutcome;
    use crate::store::send_call::KeepsSendCalls;
    let mut fixture = NexusFixture::new();
    let setup = interrupted_launch(&mut fixture);
    let state = setup.world.state.clone();

    fixture.nexus.reconcile_interrupted_launches();

    let replayed = resumed_connection(&state, "restart-record-2");
    // A thread whose launch recorded no configuration is resumed with none.
    let resume = replayed
        .iter()
        .find(|message| {
            message.get("id") == Some(&serde_json::json!(2))
                && message.get("method").and_then(serde_json::Value::as_str)
                    == Some("thread/resume")
        })
        .unwrap_or_else(|| panic!("the thread is resumed: {replayed:?}"));
    assert_eq!(resume.pointer("/params/config"), None, "{resume}");
    let answer = replayed
        .iter()
        .find(|message| message.get("id") == Some(&serde_json::json!(FIRST_CALL_REQUEST)))
        .unwrap_or_else(|| panic!("the replayed call is answered: {replayed:?}"));
    assert_eq!(
        answer.pointer("/result/success"),
        Some(&serde_json::json!(false))
    );
    assert!(answer.to_string().contains("ThreadUnowned"), "{answer}");
    assert_archived_on_connection(&state, "restart-record-3");
    assert!(stored(&fixture, Model::Sol).queue.0.is_empty());
    assert_eq!(
        fixture.nexus.store.send_call(&first_call_key()).unwrap(),
        None
    );
    let refused =
        signal_flow::StartRejection::NativeLaunchRefused(signal_flow::NativeLaunchRefusal {
            native_launch_stage: signal_flow::NativeLaunchStage::Spawn,
            native_launch_failure: signal_flow::NativeLaunchFailure::Unclassified,
        });
    assert_eq!(
        fixture
            .nexus
            .store
            .launch_outcome(&setup.sender.launch_request_id.0)
            .unwrap(),
        Some(crate::store::LaunchOutcome::StartRejected(refused.clone()))
    );
    assert_eq!(
        fixture.nexus.store.thread_sender(FRESH_THREAD).unwrap(),
        signal_flow::SentBy::Unbound
    );
    // No second launch: a replayed Start answers the settlement, and a
    // second start reconciles nothing.
    assert_eq!(
        fixture.nexus.dispatch_serially(
            signal_flow::Input::StartProfile(setup.sender.clone()),
            Origin::Unbound
        ),
        signal_flow::Output::StartRejected(refused)
    );
    fixture.nexus.reconcile_interrupted_launches();
    assert_eq!(
        fs::read_to_string(state.join("restart-invocations")).unwrap(),
        "3"
    );
    let calls = fs::read_to_string(state.join("calls")).unwrap_or_default();
    assert!(!calls.contains("agent start"), "{calls}");
    assert!(!calls.contains("workspace create"), "{calls}");
}

/// While a launch runs, its thread's calls are sent from its Address only
/// while no other flow holds that Address; otherwise, and once the launch
/// is settled, they are sent as Unbound.
#[test]
fn a_launch_whose_address_another_flow_holds_sends_as_unbound() {
    use crate::store::RecordsLaunchOutcome;
    use crate::store::send_call::KeepsSendCalls;
    let mut fixture = NexusFixture::new();
    let setup = interrupted_launch(&mut fixture);
    assert_eq!(
        fixture.nexus.store.thread_sender(FRESH_THREAD).unwrap(),
        signal_flow::SentBy::Sender(setup.sender.address.clone()),
        "an unsettled launch whose Address is free sends from it"
    );
    let owner = fixture.node();
    fixture.nexus.store.register_flow(owner.clone()).unwrap();
    fixture.nexus.store.seed_metaflow(Metaflow {
        address: setup.sender.address.clone(),
        state: State::Awake(owner.flow_id.clone()),
        past: flow_ethos::Past(vec![]),
        queue: flow_ethos::Queue(vec![]),
    });
    assert_eq!(
        fixture.nexus.store.thread_sender(FRESH_THREAD).unwrap(),
        signal_flow::SentBy::Unbound,
        "another live flow holds the Address"
    );
    let mut settled = NexusFixture::new();
    let setup = interrupted_launch(&mut settled);
    settled
        .nexus
        .store
        .record_launch_outcome(
            &setup.sender.launch_request_id.0,
            crate::store::LaunchOutcome::StartRejected(
                signal_flow::StartRejection::LaunchPersistenceRefused,
            ),
        )
        .unwrap();
    assert_eq!(
        settled.nexus.store.thread_sender(FRESH_THREAD).unwrap(),
        signal_flow::SentBy::Unbound,
        "a settled launch is no sender"
    );
}

/// A Herdr for the pane an interrupted launch created, w7:p1 on terminal
/// term-fresh of `fixture-session`: its snapshot shows the agents written to
/// `agents` beside that pane, its process information shows the pid written
/// to `pid` in the pane's foreground, and every call is logged to `calls`.
fn launch_pane_herdr(fixture: &NexusFixture) -> std::path::PathBuf {
    let directory = fixture.directory.path().join("launch-pane-herdr");
    fs::create_dir_all(&directory).unwrap();
    fs::write(directory.join("agents"), "[]").unwrap();
    fs::write(directory.join("pid"), "1").unwrap();
    let script = r#"#!/bin/sh
LISTING
D='DIRECTORY'
printf '%s\n' "$*" >> "$D/calls"
case "$3 $4" in
  "api snapshot")
    agents=$(cat "$D/agents")
    panes='[{"pane_id":"w7:p1","terminal_id":"term-fresh"}]'
    if [ -f "$D/pane-closed" ]; then agents='[]'; panes='[]'; fi
    printf '{"id":"cli:api:snapshot","result":{"snapshot":{"agents":%s,"panes":%s,"protocol":22,"version":"0.9.5"},"type":"session_snapshot"}}\n' "$agents" "$panes" ;;
  "pane process-info") printf '{"result":{"process_info":{"pane_id":"%s","foreground_processes":[{"pid":%s}]}}}\n' "$6" "$(cat "$D/pid")" ;;
  "pane close") : > "$D/pane-closed"; printf '%s\n' '{"result":{}}' ;;
  *) exit 64 ;;
esac
"#
    .replace("LISTING", &fixture.session_listing())
    .replace("DIRECTORY", &directory.display().to_string());
    FixtureExecutable {
        path: fixture.snapshot_program.clone(),
    }
    .install(&script);
    directory
}

/// The Codex agent Herdr shows at the launch's pane, reporting `session`
/// when one is given.
fn launch_pane_agent(session: Option<&str>) -> serde_json::Value {
    let mut agent = serde_json::json!({
        "agent":"codex","agent_status":"idle","name":"fixture-agent",
        "pane_id":"w7:p1","terminal_id":"term-fresh","workspace_id":"w7"
    });
    if let Some(session) = session {
        agent["agent_session"] = serde_json::json!({
            "source":"herdr:codex","agent":"codex","kind":"id","value":session
        });
    }
    agent
}

/// A process whose command line resumes `thread`, as a Codex TUI attached
/// to it runs; killed when dropped.
pub(super) struct ResumingProcess(pub(super) std::process::Child);

impl Drop for ResumingProcess {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

pub(super) trait SpawnsResumingProcess {
    fn resuming(thread: &str) -> ResumingProcess;
}

impl SpawnsResumingProcess for ResumingProcess {
    fn resuming(thread: &str) -> ResumingProcess {
        ResumingProcess(
            std::process::Command::new("/bin/sh")
                .args(["-c", "sleep 60; :", "resume", thread])
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()
                .expect("resuming process"),
        )
    }
}

/// Teardown closes only a pane proven the launch's own. An interrupted
/// launch's pane, recorded for recovery, now runs a replacement session:
/// Herdr reports another session there, then reports none while the pane's
/// foreground process resumes another thread. Neither restart closes
/// anything; the launch is settled, its pane stays recorded and its pane
/// step Pending. Once the pane's foreground process resumes the launch's
/// own thread, the next start closes it and the cleanup completes.
#[test]
fn an_interrupted_launch_pane_running_a_replacement_session_is_never_closed() {
    use crate::launching::ReconcilesInterruptedLaunches;
    use crate::store::launch_cleanup::{
        CleanupStep, CompletesCleanup, KeepsLaunchCleanups, LaunchCleanup,
    };
    use crate::store::{ReadsCreatedLaunchPane, RecordsCreatedLaunchPane, RecordsLaunchOutcome};
    let mut fixture = NexusFixture::new();
    let setup = interrupted_launch(&mut fixture);
    let launch = setup.sender.launch_request_id.clone();
    fixture
        .nexus
        .store
        .request_harness_start(&launch.0)
        .unwrap();
    let herdr = launch_pane_herdr(&fixture);
    let cleanup = |fixture: &NexusFixture| -> LaunchCleanup {
        fixture
            .nexus
            .store
            .launch_cleanup(&launch.0)
            .unwrap()
            .expect("the cleanup is recorded")
    };

    // A replacement session reported at the recorded pane and terminal.
    fs::write(
        herdr.join("agents"),
        serde_json::json!([launch_pane_agent(Some("replacement-thread"))]).to_string(),
    )
    .unwrap();
    fixture.nexus.reconcile_interrupted_launches();
    let calls = fs::read_to_string(herdr.join("calls")).unwrap_or_default();
    assert!(!calls.contains("pane close"), "{calls}");
    assert!(
        fixture
            .nexus
            .store
            .launch_outcome(&launch.0)
            .unwrap()
            .is_some(),
        "the launch is settled whatever its cleanup came to"
    );
    assert_eq!(
        cleanup(&fixture).thread_step,
        crate::generated::memory::ThreadStep(CleanupStep::Done)
    );
    assert_eq!(
        cleanup(&fixture).pane_step,
        crate::generated::memory::PaneStep(CleanupStep::Pending)
    );
    assert!(
        fixture
            .nexus
            .store
            .recoverable_launch_pane(&launch.0)
            .unwrap()
            .is_some()
    );

    // A replacement reporting no session, its foreground process resuming
    // another thread.
    let other = ResumingProcess::resuming("another-thread");
    fs::write(
        herdr.join("agents"),
        serde_json::json!([launch_pane_agent(None)]).to_string(),
    )
    .unwrap();
    fs::write(herdr.join("pid"), other.0.id().to_string()).unwrap();
    fixture.nexus.reconcile_interrupted_launches();
    let calls = fs::read_to_string(herdr.join("calls")).unwrap_or_default();
    assert!(calls.contains("pane process-info"), "{calls}");
    assert!(!calls.contains("pane close"), "{calls}");
    assert_eq!(
        cleanup(&fixture).pane_step,
        crate::generated::memory::PaneStep(CleanupStep::Pending)
    );
    drop(other);

    // The pane's foreground process resumes the launch's own thread.
    let own = ResumingProcess::resuming(FRESH_THREAD);
    fs::write(herdr.join("pid"), own.0.id().to_string()).unwrap();
    fixture.nexus.reconcile_interrupted_launches();
    let calls = fs::read_to_string(herdr.join("calls")).unwrap_or_default();
    assert!(calls.contains("pane close w7:p1"), "{calls}");
    assert!(cleanup(&fixture).is_complete());
    assert_eq!(
        fixture
            .nexus
            .store
            .recoverable_launch_pane(&launch.0)
            .unwrap(),
        None
    );
    // The app-server was met once: the thread step was not taken again.
    assert_eq!(
        fs::read_to_string(setup.world.state.join("restart-invocations")).unwrap(),
        "3"
    );
}

/// The launch's settlement and its cleanup are apart. A restart whose
/// archive of the thread is refused, and whose Herdr cannot be read,
/// settles the launch but leaves both cleanup steps Pending; the next
/// start resumes them (the replayed call refused again, nothing queued),
/// the settlement unchanged, and only then is the cleanup complete.
#[test]
fn an_interrupted_launch_whose_cleanup_fails_is_settled_and_its_cleanup_resumed() {
    use crate::launching::ReconcilesInterruptedLaunches;
    use crate::store::launch_cleanup::{CleanupStep, CompletesCleanup, KeepsLaunchCleanups};
    use crate::store::{ReadsCreatedLaunchPane, RecordsCreatedLaunchPane, RecordsLaunchOutcome};
    let mut fixture = NexusFixture::new();
    let setup = interrupted_launch(&mut fixture);
    let state = setup.world.state.clone();
    let launch = setup.sender.launch_request_id.clone();
    fixture
        .nexus
        .store
        .request_harness_start(&launch.0)
        .unwrap();
    fs::write(state.join("archive-refused"), "").unwrap();
    FixtureExecutable {
        path: fixture.snapshot_program.clone(),
    }
    .install("#!/bin/sh\nexit 64\n");

    fixture.nexus.reconcile_interrupted_launches();

    let settled = fixture.nexus.store.launch_outcome(&launch.0).unwrap();
    assert!(settled.is_some(), "the launch is settled");
    let cleanup = fixture
        .nexus
        .store
        .launch_cleanup(&launch.0)
        .unwrap()
        .unwrap();
    assert_eq!(
        cleanup.thread_step,
        crate::generated::memory::ThreadStep(CleanupStep::Pending),
        "archive refused"
    );
    assert_eq!(
        cleanup.pane_step,
        crate::generated::memory::PaneStep(CleanupStep::Pending),
        "Herdr unreadable"
    );
    assert!(!cleanup.is_complete());
    assert!(
        fixture
            .nexus
            .store
            .recoverable_launch_pane(&launch.0)
            .unwrap()
            .is_some()
    );

    // The next start: the archive succeeds, and Herdr's snapshot shows
    // neither the pane nor its binding.
    fs::remove_file(state.join("archive-refused")).unwrap();
    FixtureExecutable {
        path: fixture.snapshot_program.clone(),
    }
    .install(&format!(
        "#!/bin/sh\n{}\ncase \"$3 $4\" in\n  \"api snapshot\") printf '%s\\n' '{{\"id\":\"cli:api:snapshot\",\"result\":{{\"snapshot\":{{\"agents\":[],\"panes\":[],\"protocol\":22,\"version\":\"0.9.5\"}},\"type\":\"session_snapshot\"}}}}' ;;\n  *) exit 64 ;;\nesac\n",
        fixture.session_listing()
    ));
    fixture.nexus.reconcile_interrupted_launches();

    assert_eq!(
        fixture.nexus.store.launch_outcome(&launch.0).unwrap(),
        settled
    );
    let replayed = resumed_connection(&state, "restart-record-5");
    assert!(
        replayed
            .iter()
            .any(|message| message.to_string().contains("ThreadUnowned")),
        "{replayed:?}"
    );
    assert!(stored(&fixture, Model::Sol).queue.0.is_empty());
    assert_archived_on_connection(&state, "restart-record-6");
    let cleanup = fixture
        .nexus
        .store
        .launch_cleanup(&launch.0)
        .unwrap()
        .unwrap();
    assert!(cleanup.is_complete(), "{cleanup:?}");
    assert_eq!(
        fixture
            .nexus
            .store
            .recoverable_launch_pane(&launch.0)
            .unwrap(),
        None
    );
    // Complete and settled: a further start does nothing.
    fixture.nexus.reconcile_interrupted_launches();
    assert_eq!(
        fs::read_to_string(state.join("restart-invocations")).unwrap(),
        "6"
    );
}

/// A send call the earlier Nexus committed with a logical identity before it
/// could answer, then the Nexus exited: the restarted Nexus answers the
/// replay from its record and queues nothing more.
#[test]
fn a_send_committed_before_its_reply_keeps_its_one_request_across_a_restart() {
    use crate::generated::send_tool::{HandlesSendCall, ReadsToolCall, SendOutcome, ToolCall};
    use crate::launching::ReconcilesInterruptedLaunches;
    use crate::store::send_call::KeepsSendCalls;
    let mut fixture = NexusFixture::new();
    let setup = interrupted_launch(&mut fixture);
    let state = setup.world.state.clone();
    declare_on_demand(&fixture, setup.recipient.clone());
    claude_seat(&fixture, 40_000);
    fixture.nexus.store.seed_metaflow(metaflow(
        Model::Sol,
        State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into())),
        vec![],
        vec![],
    ));
    let recipient = setup.recipient.clone();
    let params = serde_json::json!({
        "threadId": FRESH_THREAD,
        "turnId": "turn-fresh",
        "callId": "call-first",
        "tool": "send",
        "arguments": {
            "target": {
                "aspect": "Mind",
                "topic": recipient.topic.0,
            "model": format!("{:?}", recipient.model)
            },
            "kind": "Order",
            "body": FIRST_CALL_BODY
        }
    });
    let call = ToolCall::read_tool_call(params).expect("the call reads");
    let _held = fixture
        .nexus
        .waking
        .hold(&recipient)
        .expect("the interrupted launch holds delivery before its answer");
    // The earlier Nexus commits the call; its answer never leaves.
    let committed = fixture.nexus.handle_send_call(call);
    let SendOutcome::Accepted(accepted) = &committed else {
        panic!("the call is committed with a logical identity: {committed:?}")
    };
    assert_eq!(
        accepted.sent_by,
        signal_flow::SentBy::Sender(setup.sender.address.clone())
    );
    let delivery_id = accepted.send_acceptance.delivery_id;
    assert_eq!(stored(&fixture, Model::Sol).queue.0.len(), 1);

    // The Nexus exits: the store as it lies on disk opens in a new one.
    let app_server = fixture
        .nexus
        .codex_endpoints
        .current()
        .legacy(flow_ethos::CodexServer::First)
        .client_path
        .clone();
    let written = fixture.directory.path().join("flow.sema");
    let mut restarted = NexusFixture::with_store(|store| {
        fs::copy(&written, store).expect("the store as written");
    });
    restarted
        .nexus
        .codex_endpoints
        .edit()
        .legacy_mut(flow_ethos::CodexServer::First)
        .client_path = app_server;

    restarted.nexus.reconcile_interrupted_launches();

    let replayed = resumed_connection(&state, "restart-record-2");
    let answer = replayed
        .iter()
        .find(|message| message.get("id") == Some(&serde_json::json!(FIRST_CALL_REQUEST)))
        .unwrap_or_else(|| panic!("the replayed call is answered: {replayed:?}"));
    assert_eq!(
        answer.pointer("/result/success"),
        Some(&serde_json::json!(true))
    );
    assert!(answer.to_string().contains("Accepted"), "{answer}");
    assert_eq!(
        restarted
            .nexus
            .store
            .send_call(&first_call_key())
            .unwrap()
            .map(|call| call.send_outcome),
        Some(committed.clone())
    );
    let target = stored(&restarted, Model::Sol);
    assert_eq!(target.queue.0.len(), 1, "exactly one enqueue");
    assert_eq!(
        target.queue.0[0].sent_by,
        SentBy::Sender(setup.sender.address.clone()),
        "its sender is kept"
    );
    assert_eq!(target.queue.0[0].delivery_id, delivery_id);
    assert_eq!(
        target.queue.0[0].message,
        Message::MiddleAbrupt(Request::Order(FIRST_CALL_BODY.into()))
    );
}

/// The sender seat c1a0de, Awake at { Mind flow Sol }, holding a
/// lock on { Mind flow Astra }.
fn sender_holding_a_lock(fixture: &NexusFixture) -> Address {
    use crate::store::SeedsConfiguration;
    use crate::store::metaflow::MutatesMetaflows;
    let settings = crate::store::DefaultConfiguration {
        home: fixture.directory.path().join("home"),
        runtime_directory: fixture.directory.path().join("runtime"),
    }
    .configuration();
    fixture
        .nexus
        .store
        .configure_change(meta_signal_flow::ConfigurationChange::Nexus(
            meta_signal_flow::ConfigureNexus {
                source_root: flow_ethos::SourceRoot(
                    fixture.directory.path().to_string_lossy().into_owned(),
                ),
                first_codex_endpoint: settings.stable_codex,
                second_codex_endpoint: settings.next_codex,
                harness_profiles: flow_ethos::HarnessProfiles(settings.harness_profile_vector),
                meta_aspects: flow_ethos::MetaAspects(settings.meta_aspects),
                message_nexus_path_option: Some(flow_ethos::MessageNexusPath(
                    settings.message_nexus_path.clone(),
                )),
                message_nexus_binary_option: Some(flow_ethos::MessageNexusBinary(
                    "/fixture/bin/message-nexus".into(),
                )),

                curriculum_nexus_path: meta_signal_flow::CurriculumNexusPath(
                    "/fixture/curriculum.sock".into(),
                ),
                lease: flow_ethos::Lease(30),
                presentation_prompt_option: None,
                herdr_session_name: signal_flow::HerdrSessionName("messaging-build".into()),
                herdr_config_root: meta_signal_flow::HerdrConfigRoot(
                    fixture
                        .directory
                        .path()
                        .join("herdr-config")
                        .to_string_lossy()
                        .into_owned(),
                ),
            },
        ))
        .expect("Nexus configured");
    claude_seat(fixture, 40_000);
    fixture.nexus.store.seed_metaflow(metaflow(
        Model::Sol,
        State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into())),
        vec![],
        vec![],
    ));
    let recipient = address(Model::Astra);
    fixture
        .nexus
        .store
        .seed_metaflow(metaflow(Model::Astra, State::Asleep, vec![], vec![]));
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let locked = fixture
        .nexus
        .store
        .lock_metaflow(
            signal_flow::Lock_Data {
                first_address: address(Model::Sol),
                second_address: recipient.clone(),
            },
            now,
        )
        .expect("lock written");
    assert!(
        matches!(locked, signal_flow::Output::Locked(_)),
        "{locked:?}"
    );
    assert!(
        fixture
            .nexus
            .store
            .stored_metaflow_lock(&recipient)
            .unwrap()
            .is_some()
    );
    recipient
}

/// A lock is retracted in the write that ends its sender's flow, however
/// it ended: Stopped, Exited or Retired. The recipient is never held by a
/// sender that has ended.
#[test]
fn a_terminal_sender_retracts_its_locks() {
    use crate::generated::operation::Record_Data;
    for end in [
        Record_Data::Stopped(flow_ethos::FlowId(CLAUDE_SEAT.into())),
        Record_Data::Exited(flow_ethos::FlowId(CLAUDE_SEAT.into())),
        Record_Data::Retired(flow_ethos::FlowId(CLAUDE_SEAT.into())),
    ] {
        let fixture = NexusFixture::new();
        let recipient = sender_holding_a_lock(&fixture);
        assert_eq!(
            fixture.nexus.perform(Operation::Record(end.clone())),
            Outcome::Recorded,
            "{end:?}"
        );
        assert!(
            fixture
                .nexus
                .store
                .stored_metaflow_lock(&recipient)
                .unwrap()
                .is_none(),
            "{end:?}: the ended sender's lock is retracted"
        );
        assert_eq!(stored(&fixture, Model::Sol).state, State::Asleep);
    }
}

/// A flow Observe sees Gone, its pane absent from a readable Herdr, is
/// recorded Exited, and the lock it held as a sender goes with it.
#[test]
fn a_sender_observe_reports_gone_is_exited_and_its_lock_released() {
    use crate::observe_agent::ObservesAgent;
    let fixture = NexusFixture::new();
    fixture.accept_pane_operations(vec![], PromptFixture::Prompted("w1:p3"));
    let recipient = sender_holding_a_lock(&fixture);

    assert!(
        matches!(fixture.nexus.agent_observation(CLAUDE_SEAT),signal_flow::Output::AgentObserved(standing) if standing.agent_state==signal_flow::AgentState::Idle)
    );
    assert!(
        fixture
            .nexus
            .store
            .stored_metaflow_lock(&recipient)
            .unwrap()
            .is_some()
    );
    let end = signal_flow::Event::Ended(Some(signal_flow::NativeSessionId(CLAUDE_SESSION.into())));
    let id = flow_ethos::FlowId(CLAUDE_SEAT.into());
    assert_eq!(
        fixture.nexus.report(signal_flow::Report_Data {
            flow_id: id.clone(),
            process_option: None,
            event: end.clone()
        }),
        signal_flow::Output::Reported
    );
    fixture.nexus.after_report(&id, &end);
    assert_eq!(
        fixture.nexus.agent_observation(CLAUDE_SEAT),
        signal_flow::Output::AgentObserved(signal_flow::AgentObservation {
            flow_id: flow_ethos::FlowId(CLAUDE_SEAT.into()),
            agent_state: signal_flow::AgentState::Gone,
        })
    );
    let node = fixture.nexus.store.flow_node(CLAUDE_SEAT).unwrap().unwrap();
    assert_eq!(node.flow_lifecycle, FlowLifecycle::Exited);
    assert!(
        fixture
            .nexus
            .store
            .stored_metaflow_lock(&recipient)
            .unwrap()
            .is_none()
    );
}

/// Neither continuity permits an unexpected exit to start another seat.
#[test]
fn an_exit_owes_no_successor_for_either_continuity() {
    use crate::generated::operation::Record_Data;
    use crate::store::successor::OwesSuccessors;
    for maintained in [true, false] {
        let fixture = NexusFixture::new();
        claude_seat(&fixture, 40_000);
        fixture.nexus.store.seed_metaflow(metaflow(
            Model::Sol,
            State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into())),
            vec![],
            vec![],
        ));
        if maintained {
            maintain(&fixture, address(Model::Sol));
        } else {
            declare_on_demand(&fixture, address(Model::Sol));
        }
        assert_eq!(
            fixture
                .nexus
                .perform(Operation::Record(Record_Data::Exited(flow_ethos::FlowId(
                    CLAUDE_SEAT.into()
                )))),
            Outcome::Recorded
        );
        let intent = fixture
            .nexus
            .store
            .successor_intent(&address(Model::Sol))
            .unwrap();
        let asleep = stored(&fixture, Model::Sol);
        assert_eq!(asleep.state, State::Asleep);
        assert_eq!(intent, None);
    }
}

/// A Stop the owner asks for is not an unexpected exit: a Maintained
/// metaflow so stopped is owed no successor.
#[test]
fn a_maintained_metaflow_stopped_deliberately_is_owed_no_successor() {
    use crate::generated::operation::Record_Data;
    use crate::store::successor::OwesSuccessors;
    let fixture = NexusFixture::new();
    claude_seat(&fixture, 40_000);
    fixture.nexus.store.seed_metaflow(metaflow(
        Model::Sol,
        State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into())),
        vec![],
        vec![],
    ));
    maintain(&fixture, address(Model::Sol));
    for end in [
        Record_Data::Stopped(flow_ethos::FlowId(CLAUDE_SEAT.into())),
        Record_Data::Retired(flow_ethos::FlowId(CLAUDE_SEAT.into())),
    ] {
        let _ = fixture.nexus.perform(Operation::Record(end));
    }
    assert_eq!(
        fixture
            .nexus
            .store
            .successor_intent(&address(Model::Sol))
            .unwrap(),
        None
    );
}

/// A launch's Remembering resolves to flows: the metaflow's lineage, its
/// past then the flow it is Awake as, to the depth, oldest first, or the
/// flows named one by one.
#[test]
fn a_launch_remembers_its_metaflow_s_last_flows_to_its_depth_or_those_it_names() {
    use crate::store::metaflow::ResolvesRemembering;
    use signal_flow::Remembering;
    let fixture = NexusFixture::new();
    fixture.nexus.store.seed_metaflow(metaflow(
        Model::Sol,
        State::Awake(flow_ethos::FlowId("c3c3c3".into())),
        vec!["a1a1a1", "b2b2b2"],
        vec![],
    ));
    let mut profile = crate::composition::tests::fixture_profile();
    profile.address = address(Model::Sol);
    profile.launch_request_id = signal_flow::LaunchRequestId("remember-request".into());
    for (remembering, expected) in [
        (
            Remembering::Predecessors(signal_flow::RememberingDepth(0)),
            vec![],
        ),
        (
            Remembering::Predecessors(signal_flow::RememberingDepth(2)),
            vec!["b2b2b2", "c3c3c3"],
        ),
        (
            Remembering::Predecessors(signal_flow::RememberingDepth(5)),
            vec!["a1a1a1", "b2b2b2", "c3c3c3"],
        ),
        (
            Remembering::Custom(vec![flow_ethos::FlowId("36b71b".into())]),
            vec!["36b71b"],
        ),
    ] {
        profile.remembering = remembering.clone();
        assert_eq!(
            fixture.nexus.store.remembered_flows(&profile).unwrap(),
            expected
                .into_iter()
                .map(|flow| flow_ethos::FlowId(flow.into()))
                .collect::<Vec<_>>(),
            "{remembering:?}"
        );
    }
}

/// Legacy Exit intents are readable but grant no launch authority.
#[test]
fn boot_forgets_historical_exit_intents() {
    use crate::store::successor::{OwesSuccessors, SuccessionCause, SuccessorIntent};
    let fixture = NexusFixture::new();
    fixture
        .nexus
        .store
        .record_observation(
            "def456",
            Some(crate::generated::memory::SeatStanding::Ended),
        )
        .unwrap();

    claude_seat(&fixture, 40_000);
    fixture.nexus.store.seed_metaflow(metaflow(
        Model::Sol,
        State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into())),
        vec!["abc123"],
        vec![],
    ));
    fixture
        .nexus
        .store
        .owe_successor(SuccessorIntent {
            address: address(Model::Sol),
            predecessor: crate::generated::memory::Predecessor("abc123".into()),
            succession_cause: SuccessionCause::Exit,
            launch_request_id: signal_flow::LaunchRequestId(String::new()),
        })
        .unwrap();
    fixture.nexus.store.seed_metaflow(metaflow(
        Model::Astra,
        State::Asleep,
        vec!["def456"],
        vec![],
    ));
    fixture
        .nexus
        .store
        .owe_successor(SuccessorIntent {
            address: address(Model::Astra),
            predecessor: crate::generated::memory::Predecessor("def456".into()),
            succession_cause: SuccessionCause::Exit,
            launch_request_id: signal_flow::LaunchRequestId(String::new()),
        })
        .unwrap();

    fixture.nexus.recover_wakes();

    assert_eq!(
        fixture
            .nexus
            .store
            .successor_intent(&address(Model::Sol))
            .unwrap(),
        None,
        "the successor Awake as another flow was given"
    );
    assert_eq!(stored(&fixture, Model::Astra).state, State::Asleep);
    assert_eq!(
        fixture
            .nexus
            .store
            .successor_intent(&address(Model::Astra))
            .unwrap(),
        None
    );
}

fn assert_no_successor_native_calls(log: &std::path::Path) {
    let calls = fs::read_to_string(log).unwrap_or_default();
    assert!(
        !calls.lines().any(|line| {
            [
                "workspace create",
                "agent start",
                "agent prompt",
                "pane close",
            ]
            .iter()
            .any(|operation| line.contains(operation))
        }),
        "recovery issued a native effect: {calls}"
    );
}

#[test]
fn stale_successor_reservations_are_settled_before_unlinking() {
    use crate::generated::overriding::ResumesPermaflowWork;
    use crate::store::metaflow::TakesLaunchAddress;
    use crate::store::successor::{OwesSuccessors, SuccessionCause, SuccessorIntent};
    use crate::store::{LaunchOutcome, RecordsLaunchOutcome};
    let fixture = NexusFixture::new();
    let calls = fixture.herdr_for_replacement(0);
    for (id, cause, predecessor, release) in [
        ("old-exit-reserved", SuccessionCause::Exit, None, false),
        (
            "old-refresh-reserved",
            SuccessionCause::Refresh,
            Some("abc123"),
            true,
        ),
    ] {
        let launch = fixture.staged_launch(id, predecessor);
        let address = launch.profile.address.clone();
        fixture.nexus.store.seed_metaflow(flow_ethos::Metaflow {
            address: address.clone(),
            state: State::Asleep,
            past: flow_ethos::Past(vec![flow_ethos::FlowId("abc123".into())]),
            queue: flow_ethos::Queue(vec![]),
        });
        launch.reserve(&fixture.nexus);
        fixture
            .nexus
            .store
            .owe_successor(SuccessorIntent {
                address: address.clone(),
                predecessor: crate::generated::memory::Predecessor("abc123".into()),
                succession_cause: cause,
                launch_request_id: launch.profile.launch_request_id.clone(),
            })
            .unwrap();
        let mut fresh = launch.profile.clone();
        fresh.launch_request_id.0.push_str("-new");
        assert!(
            fixture
                .nexus
                .store
                .launch_address_refusal(&fresh)
                .unwrap()
                .is_some()
        );
        if release {
            assert!(fixture.nexus.resume_permaflow(address.clone()));
        } else {
            fixture.nexus.recover_wakes();
        }
        assert_eq!(
            fixture.nexus.store.launch_outcome(id).unwrap(),
            Some(LaunchOutcome::StartRejected(
                signal_flow::StartRejection::StartRequired
            ))
        );
        assert_eq!(
            fixture.nexus.store.successor_intent(&address).unwrap(),
            None
        );
        assert_eq!(
            fixture.nexus.store.launch_address_refusal(&fresh).unwrap(),
            None
        );
    }
    assert_no_successor_native_calls(&calls);
}

#[test]
fn legacy_exit_keeps_rejected_native_only_cohort_until_proof() {
    use crate::Dispatches;
    use crate::generated::overriding::ResumesPermaflowWork;
    use crate::store::fresh_launch::TracksFreshLaunches;
    use crate::store::successor::{OwesSuccessors, SuccessionCause, SuccessorIntent};
    use crate::store::{LaunchOutcome, ReadsLaunchAttempt, RecordsLaunchOutcome};
    let mut fixture = NexusFixture::new();
    let calls = fixture.herdr_for_replacement(0);
    let launch = fixture.staged_launch("old-exit-native", None);
    let address = launch.profile.address.clone();
    let id = launch.profile.launch_request_id.clone();
    fixture.nexus.store.seed_metaflow(flow_ethos::Metaflow {
        address: address.clone(),
        state: State::Asleep,
        past: flow_ethos::Past(vec![]),
        queue: flow_ethos::Queue(vec![]),
    });
    let exit = SuccessorIntent {
        address: address.clone(),
        predecessor: crate::generated::memory::Predecessor("abc123".into()),
        succession_cause: SuccessionCause::Exit,
        launch_request_id: signal_flow::LaunchRequestId(String::new()),
    };
    fixture.nexus.store.owe_successor(exit.clone()).unwrap();
    assert!(fixture.nexus.store.claim_fresh(&address, &id, &[]).unwrap());
    launch.reserve(&fixture.nexus);
    launch.record_native_intent(&fixture.nexus);
    fixture
        .nexus
        .store
        .record_launch_outcome(
            &id.0,
            LaunchOutcome::StartRejected(signal_flow::StartRejection::LaunchPersistenceRefused),
        )
        .unwrap();
    let attempt = fixture.nexus.store.launch_attempt(&id.0).unwrap();
    let mut fresh = launch.profile.clone();
    fresh.launch_request_id.0.push_str("-new");
    for _ in 0..2 {
        fixture.restarted();
        fixture.nexus.recover_wakes();
        assert!(fixture.nexus.resume_permaflow(address.clone()));
        assert_eq!(
            fixture.nexus.store.successor_intent(&address).unwrap(),
            Some(exit.clone())
        );
        assert_eq!(
            fixture
                .nexus
                .store
                .fresh_cohort(&address)
                .unwrap()
                .unwrap()
                .launch_request_id,
            id
        );
        assert_eq!(fixture.nexus.store.launch_attempt(&id.0).unwrap(), attempt);
        assert_eq!(
            fixture
                .nexus
                .dispatch(signal_flow::Input::StartProfile(fresh.clone())),
            signal_flow::Output::StartRejected(signal_flow::StartRejection::AddressAwake)
        );
    }
    assert_no_successor_native_calls(&calls);
}

#[test]
fn issued_emergency_refresh_keeps_its_request_across_refusal_and_release() {
    use crate::generated::memory::{EmergencyRefreshWithoutHandover_Data, RefreshCaller};
    use crate::generated::overriding::ResumesPermaflowWork;
    use crate::store::successor::{OwesSuccessors, SuccessionCause, SuccessorIntent};
    use crate::store::{LaunchOutcome, ReadsLaunchAttempt, RecordsLaunchOutcome};
    use crate::waking::{PermitsAutomaticSuccessors, WaitsForRestToReplace, WakesInParts};
    let mut fixture = NexusFixture::new();
    let calls = fixture.herdr_for_replacement(0);
    let launch = fixture.staged_launch("old-emergency-refresh", Some("abc123"));
    declare_launched(&fixture, &launch.profile);
    let address = launch.profile.address.clone();
    let metaflow = flow_ethos::Metaflow {
        address: address.clone(),
        state: State::Awake(flow_ethos::FlowId("abc123".into())),
        past: flow_ethos::Past(vec![]),
        queue: flow_ethos::Queue(vec![]),
    };
    fixture.nexus.store.seed_metaflow(metaflow.clone());
    let id = &launch.profile.launch_request_id;
    let emergency = SuccessorIntent {
        address: address.clone(),
        predecessor: crate::generated::memory::Predecessor("abc123".into()),
        succession_cause: SuccessionCause::EmergencyRefreshWithoutHandover(
            EmergencyRefreshWithoutHandover_Data {
                flow_id: flow_ethos::FlowId("abc123".into()),
                transcript_path_option: None,
            },
        ),
        launch_request_id: id.clone(),
    };
    fixture
        .nexus
        .store
        .owe_successor(emergency.clone())
        .unwrap();
    launch.reserve(&fixture.nexus);
    launch.record_native_intent(&fixture.nexus);
    fixture
        .nexus
        .store
        .record_launch_outcome(
            &id.0,
            LaunchOutcome::StartRejected(signal_flow::StartRejection::LaunchPersistenceRefused),
        )
        .unwrap();
    let attempt = fixture.nexus.store.launch_attempt(&id.0).unwrap();
    fixture.restarted();
    fixture.nexus.recover_wakes();
    assert!(fixture.nexus.resume_permaflow(address.clone()));
    assert_eq!(
        fixture.nexus.store.successor_intent(&address).unwrap(),
        Some(emergency.clone())
    );
    assert!(matches!(
        fixture.nexus.refresh_successor_first(
            "abc123",
            &metaflow,
            SuccessionCause::Ordered(RefreshCaller::Elsewhere(Origin::Unbound))
        ),
        AtStop::Kept(KeptAtStop::MissingKeptHandover(_))
    ));
    let mut conflict = launch.profile.clone();
    conflict.flow_id_option = Some(flow_ethos::FlowId("def456".into()));
    assert_eq!(
        fixture.nexus.replace_owed(conflict, Origin::Unbound),
        signal_flow::Output::ReplaceRejected(signal_flow::ReplaceRejection::LaunchRefused(
            signal_flow::StartRejection::LaunchRequestConflict
        ))
    );
    assert_eq!(
        fixture.nexus.store.successor_intent(&address).unwrap(),
        Some(emergency)
    );
    assert_eq!(fixture.nexus.store.launch_attempt(&id.0).unwrap(), attempt);
    assert!(matches!(
        fixture.nexus.store.launch_outcome(&id.0).unwrap(),
        Some(LaunchOutcome::StartRejected(
            signal_flow::StartRejection::LaunchPersistenceRefused
        ))
    ));
    assert!(
        fixture
            .nexus
            .unresolved_successor(&address, &signal_flow::LaunchRequestId("new".into()))
            .unwrap()
    );
    assert_no_successor_native_calls(&calls);
}

/// Nothing starts first: a Start of { Mind flow Astra } whose declared
/// { Mind flow Sol } sleeps is the Astra's launch alone, whatever it comes
/// to. The Sol metaflow stays Asleep as it was, and no seat is started for
/// it.
#[test]
fn a_start_starts_no_other_models_seat_first() {
    use crate::Dispatches;
    let mut fixture = NexusFixture::new();
    ended_claude(&fixture);
    fixture
        .nexus
        .store
        .seed_metaflow(metaflow(Model::Sol, State::Asleep, vec!["abc123"], vec![]));
    let world = fixture.fresh_claude_world();
    let declarations = vec![meta_signal_flow::ConfigureMetaflow {
        faculty: address(Model::Sol).fixture_faculty(),
        effort: meta_signal_flow::Effort::Default,
        leave_outs: signal_flow::LeaveOuts(Vec::new()),
        root_option: None,
        address: address(Model::Sol),
        system_modules: signal_flow::SystemModules(vec![
            signal_flow::ModuleIdentity("spirit:core:0".into()),
            signal_flow::ModuleIdentity("intent:flow:0".into()),
        ]),
        prompt_modules: signal_flow::PromptModules(vec![signal_flow::ModuleIdentity(
            "knowledge:main-flow:0".into(),
        )]),
        flow_kind: signal_flow::FlowKind::Regular,
        tool_set: signal_flow::ToolSet::Default,
        continuity: meta_signal_flow::Continuity::OneShot,
        refresh_mode: meta_signal_flow::RefreshMode::Automatic,
        purpose: meta_signal_flow::Purpose(String::new()),
        records: meta_signal_flow::Records(vec![]),
    }];
    fixture
        .nexus
        .store
        .configure_change(declarations.fixture_domains())
        .expect("fixture names are registered");
    fixture
        .nexus
        .store
        .configure_change(meta_signal_flow::ConfigurationChange::Metaflows(
            declarations,
        ))
        .expect("the Sol metaflow is declared");
    let mut primary = crate::composition::tests::fixture_profile();
    primary.launch_request_id = signal_flow::LaunchRequestId("primary-request".into());
    primary.address = address(Model::Astra);
    primary.flow_id_option = None;
    primary.remembering = signal_flow::Remembering::Predecessors(signal_flow::RememberingDepth(0));

    let response = fixture
        .nexus
        .dispatch(signal_flow::Input::StartProfile(primary));

    assert!(
        !matches!(response, signal_flow::Output::Started(_)),
        "the Astra's own launch, not a Sol's, answers: {response:?}"
    );
    assert_eq!(
        stored(&fixture, Model::Sol),
        metaflow(Model::Sol, State::Asleep, vec!["abc123"], vec![]),
        "the Sol metaflow is left as it was"
    );
    assert_eq!(
        world.claude_starts(),
        0,
        "no seat starts for the Sol: {}",
        world.calls()
    );
}

/// A Claude flow's own SessionEnd, reported by its hook, is its exit as an
/// event: it is recorded Exited without anything looking at its pane, and
/// never grants a successor. A session end naming another changes nothing.
#[test]
fn a_reported_session_end_exits_only_the_matching_flow() {
    use crate::store::NamesLiveFlow;
    use crate::store::successor::OwesSuccessors;
    for (session, ends) in [("another-session", false), (CLAUDE_SESSION, true)] {
        let fixture = NexusFixture::new();
        claude_seat(&fixture, 40_000);
        fixture.nexus.store.seed_metaflow(metaflow(
            Model::Sol,
            State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into())),
            vec![],
            vec![],
        ));
        maintain(&fixture, address(Model::Sol));

        fixture.nexus.after_report(
            &flow_ethos::FlowId(CLAUDE_SEAT.to_owned().to_owned()),
            &signal_flow::Event::Ended(Some(signal_flow::NativeSessionId(session.into()))),
        );

        let node = fixture.nexus.store.flow_node(CLAUDE_SEAT).unwrap().unwrap();
        let intent = fixture
            .nexus
            .store
            .successor_intent(&address(Model::Sol))
            .unwrap();
        if ends {
            assert_eq!(node.flow_lifecycle, FlowLifecycle::Exited);
            assert_eq!(stored(&fixture, Model::Sol).state, State::Asleep);
            assert_eq!(intent, None);
        } else {
            assert!(node.flow_lifecycle.is_live(), "{:?}", node.flow_lifecycle);
            assert_eq!(intent, None);
        }
    }
}

/// The actual startup sequence must not resume an old automatic Exit birth.
#[test]
fn daemon_start_does_not_start_a_historical_exit_successor() {
    use crate::launching::ReconcilesInterruptedLaunches;
    use crate::store::successor::{OwesSuccessors, SuccessionCause, SuccessorIntent};
    let mut fixture = NexusFixture::new();
    ended_claude(&fixture);
    fixture
        .nexus
        .store
        .seed_metaflow(metaflow(Model::Sol, State::Asleep, vec!["abc123"], vec![]));
    maintain(&fixture, address(Model::Sol));
    fixture
        .nexus
        .store
        .owe_successor(SuccessorIntent {
            address: address(Model::Sol),
            predecessor: crate::generated::memory::Predecessor("abc123".into()),
            succession_cause: SuccessionCause::Exit,
            launch_request_id: signal_flow::LaunchRequestId(String::new()),
        })
        .unwrap();
    let world = fixture.fresh_claude_world();

    fixture.nexus.reconcile_interrupted_launches();
    fixture.nexus.recover_wakes();

    let down = stored(&fixture, Model::Sol);
    assert_eq!(down.state, State::Asleep);
    assert_eq!(world.claude_starts(), 0, "{}", world.calls());
}

/// A witnessed native end leaves an actually down Maintained seat down.
#[test]
fn reported_session_end_does_not_start_a_maintained_successor() {
    use crate::store::successor::OwesSuccessors;
    let mut fixture = NexusFixture::new();
    let seat = launched_claude_ended_by(&fixture, |_| true);
    fixture.nexus.store.seed_metaflow(metaflow(
        Model::Sol,
        State::Awake(flow_ethos::FlowId("abc123".into())),
        vec![],
        vec![],
    ));
    maintain(&fixture, address(Model::Sol));
    let world = fixture.fresh_claude_world();

    let id = signal_flow::FlowId("abc123".into());
    let end = signal_flow::Event::Ended(Some(signal_flow::NativeSessionId(seat.session.clone())));
    assert_eq!(
        fixture.nexus.report(signal_flow::Report_Data {
            flow_id: id.clone(),
            event: end.clone(),
            process_option: None
        }),
        signal_flow::Output::Reported
    );
    fixture.nexus.after_report(&id, &end);
    assert_eq!(stored(&fixture, Model::Sol).state, State::Asleep);
    assert_eq!(world.claude_starts(), 0, "{}", world.calls());
    assert_eq!(
        fixture
            .nexus
            .store
            .successor_intent(&address(Model::Sol))
            .unwrap(),
        None,
        "the owed successor is given"
    );
}

/// A metaflow left Awake as a flow that has ended is put Asleep, and the
/// ended flow's locks as a sender are retracted in that write.
#[test]
fn a_metaflow_put_asleep_for_an_ended_flow_retracts_its_sender_locks() {
    use crate::store::metaflow::SleepsMetaflows;
    let fixture = NexusFixture::new();
    let recipient = sender_holding_a_lock(&fixture);
    assert!(
        fixture
            .nexus
            .store
            .sleep_metaflow(&address(Model::Sol), CLAUDE_SEAT)
            .unwrap()
    );
    assert_eq!(stored(&fixture, Model::Sol).state, State::Asleep);
    assert!(
        fixture
            .nexus
            .store
            .stored_metaflow_lock(&recipient)
            .unwrap()
            .is_none(),
        "the ended sender's lock is retracted"
    );
}

/// The ordinary explicit Start recovery path gives a Down Codex address one
/// confirmed successor and accounts the exact delivery that was queued for
/// its predecessor. This is an adapter fixture, not a daemon-path witness.
#[test]
fn explicit_codex_recovery_confirms_one_successor_and_receipts_the_original_queue_entry() {
    use crate::Dispatches;
    use crate::generated::memory::{
        OrderedReplacement, Predecessor, RefreshCaller, ReplacementOrder,
    };
    use crate::store::down::RecordsDown;
    use crate::store::ordered_replacement::OrdersReplacements;
    use datom_codec::{Actualizing, Budget, Potential};
    use signal_flow::{Input, Output};

    let mut fixture = NexusFixture::new();
    ended_claude(&fixture);
    fixture
        .nexus
        .store
        .seed_metaflow(metaflow(Model::Sol, State::Asleep, vec![], vec![]));
    let setup = fixture.first_turn_send(address(Model::Sol));
    let at = setup.sender.address.clone();
    fs::write(setup.world.state.join("restart-world"), "").unwrap();
    fs::remove_file(setup.world.state.join("first-call")).unwrap();
    maintain_without_prompt(&fixture, at.clone());

    let Output::Started(predecessor) = fixture
        .nexus
        .dispatch(Input::StartProfile(setup.sender.clone()))
    else {
        panic!("the predecessor starts: {}", setup.world.calls());
    };
    assert_eq!(predecessor.flow_id.0, FRESH_CODEX_FLOW);
    let predecessor_node = fixture
        .nexus
        .store
        .flow_node(FRESH_CODEX_FLOW)
        .unwrap()
        .expect("the predecessor node is durable");
    fixture
        .nexus
        .store
        .order_replacement(OrderedReplacement {
            address: at.clone(),
            predecessor: Predecessor(predecessor.flow_id.0.clone()),
            replacement_order: ReplacementOrder::Refresh(RefreshCaller::AddressFlow(
                predecessor.flow_id.clone(),
            )),
        })
        .unwrap();
    let grant_text = format!(
        "{{ {{ Field sendProof Luna }} {} {} }}",
        predecessor.flow_id.0, predecessor_node.session_id.0
    );
    let grant = Potential::<crate::taking_down::ExactRecoveryGrant>::from(grant_text)
        .actualize(&mut Budget {
            remaining: 4096,
            reader: protos::ReaderBudget::try_from(4096_usize).unwrap(),
            depth: 0,
            maximum_depth: 16,
        })
        .expect("the private exact-owner grant parses without process environment");
    fixture.nexus.exact_recovery_grant = Some(grant);
    let signal_flow::PrivateSendResponse::SendAccepted(accepted) = fixture
        .nexus
        .store
        .accept_logical_delivery(
            &at,
            SentBy::Sender(address(Model::Terra)),
            Delivery::Queue,
            Message::Soft(Request::Order("original queued recovery work".into())),
            None,
        )
        .unwrap()
    else {
        panic!("the original delivery is accepted");
    };
    let original = fixture
        .nexus
        .store
        .metaflow(&at)
        .unwrap()
        .unwrap()
        .queue
        .0
        .into_iter()
        .find(|entry| entry.delivery_id == accepted.delivery_id)
        .expect("the accepted entry is the exact queued entry");

    install_codex_refusal_proof_controls(&fixture);
    let standing_connection = next_refusal_connection(&setup.world.state);
    write_codex_refusal_frames(
        &setup.world.state,
        standing_connection,
        &[r#"{"id":2,"result":{"data":[],"nextCursor":null}}"#],
    );
    assert_eq!(
        fixture.nexus.dispatch(Input::TakeDown(at.clone())),
        Output::TakenDown(at.clone()),
        "the fixture predecessor has exact custody: {}",
        take_down_custody(&fixture, &at, FRESH_CODEX_FLOW)
    );
    assert!(fixture.nexus.store.down(&at).unwrap().is_some());
    assert_eq!(
        fixture.nexus.store.metaflow(&at).unwrap().unwrap().queue.0,
        vec![original],
        "TakeDown fences without replacing the admitted identity"
    );

    script_another_codex_thread(&fixture, &setup);
    let recheck_connection = next_refusal_connection(&setup.world.state);
    for connection in (recheck_connection..=recheck_connection + 2).rev() {
        fs::rename(
            setup
                .world
                .state
                .join(format!("refusal-frames-{connection}")),
            setup
                .world
                .state
                .join(format!("refusal-frames-{}", connection + 1)),
        )
        .unwrap();
    }
    write_codex_refusal_frames(
        &setup.world.state,
        recheck_connection,
        &[r#"{"id":2,"result":{"data":[],"nextCursor":null}}"#],
    );
    let started = fixture.nexus.dispatch(Input::Start(at.clone()));
    let Output::StartedDry(successor) = started else {
        panic!(
            "explicit recovery confirms its successor: {started:?}; {}",
            setup.world.calls()
        );
    };
    assert_eq!(successor.flow_id.0, NEXT_REFUSAL_FLOW);
    assert_ne!(successor.flow_id, predecessor.flow_id);
    assert!(fixture.nexus.store.down(&at).unwrap().is_none());
    assert_eq!(
        fixture.nexus.store.metaflow(&at).unwrap().unwrap().state,
        State::Awake(successor.flow_id.clone())
    );
    let successor_node = fixture
        .nexus
        .store
        .flow_node(&successor.flow_id.0)
        .unwrap()
        .unwrap();
    let HerdrRouteSelection::Available(route) = successor_node.herdr_route_selection else {
        panic!("the successor has its exact Herdr route");
    };
    fixture.accept_pane_operations(
        vec![serde_json::json!({
            "name": route.herdr_agent_name.0,
            "agent": "codex",
            "agent_status": "idle",
            "workspace_id": "w8",
            "tab_id": "w8:t1",
            "pane_id": route.herdr_pane_id.0,
            "terminal_id": route.herdr_terminal_id.0,
            "agent_session": {
                "source": "herdr:codex", "agent": "codex",
                "kind": "id", "value": NEXT_REFUSAL_THREAD,
            }
        })],
        PromptFixture::Prompted("w8:p1"),
    );

    fixture.nexus.wake_due(at.clone());
    fixture.restarted();
    fixture.nexus.wake_due(at);
    let snapshot = fixture
        .nexus
        .store
        .logical_delivery_snapshot(&accepted.delivery_id)
        .unwrap()
        .expect("the original logical delivery remains readable");
    assert_eq!(snapshot.request_id, accepted.request_id);
    assert!(
        matches!(
            snapshot.delivery_state,
            signal_flow::DeliveryState::Delivered(_) | signal_flow::DeliveryState::Read
        ),
        "the successor must receipt the original delivery: {snapshot:?}; calls: {}",
        setup.world.calls()
    );
    assert!(
        fixture
            .nexus
            .store
            .metaflow(&setup.sender.address)
            .unwrap()
            .unwrap()
            .queue
            .0
            .is_empty()
    );
}

/// Hook A is transient; the ended answer B belongs to the exact input receipt
/// in the bound native transcript and is delivered once.
#[test]
fn a_simplified_answer_uses_bound_transcript_b_and_never_hook_a() {
    use crate::store::logical_delivery::SimplifiedReplyBinding;
    use crate::waking::{QueuesSimplifiedAnswers, SimplifiedAnswer};
    let fixture = NexusFixture::new();
    let launched = active_simplified_claude(&fixture);
    let at = launched.profile.address.clone();
    let sender = address(Model::Astra);
    for (address, state) in [
        (
            at.clone(),
            State::Awake(flow_ethos::FlowId("abc123".into())),
        ),
        (sender.clone(), State::Asleep),
    ] {
        fixture.nexus.store.seed_metaflow(Metaflow {
            address,
            state,
            past: flow_ethos::Past(vec![]),
            queue: flow_ethos::Queue(vec![]),
        });
    }
    let signal_flow::PrivateSendResponse::SendAccepted(input) = fixture
        .nexus
        .store
        .accept_logical_delivery(
            &at,
            SentBy::Sender(sender.clone()),
            Delivery::Wake,
            Message::MiddleAbrupt(Request::Order("input".into())),
            None,
        )
        .unwrap()
    else {
        panic!("input accepted")
    };
    fixture
        .nexus
        .store
        .bind_simplified_reply(SimplifiedReplyBinding {
            flow_id: flow_ethos::FlowId("abc123".into()),
            input_delivery_id: crate::generated::memory::InputDeliveryId(input.delivery_id),
            source: crate::generated::memory::Source(at.clone()),
            recipient: crate::generated::memory::Recipient(sender.clone()),
            completed: crate::generated::memory::Completed(false),
        })
        .unwrap();
    let startup = fixture.nexus.store.metaflow(&at).unwrap().unwrap().queue.0;
    assert!(
        fixture
            .nexus
            .store
            .record_hand_over(
                &at,
                "abc123",
                &startup,
                signal_flow::DeliveryState::Delivered(signal_flow::NativeReceipt {
                    harness_kind: HarnessKind::Claude,
                    native_session_id: signal_flow::NativeSessionId(launched.session.clone()),
                    native_prompt_id: signal_flow::NativePromptId("bound-prompt".into()),
                }),
            )
            .unwrap()
    );
    let transcript = fixture
        .directory
        .path()
        .join("native-transcripts/claude/-home-li-primary")
        .join(format!("{}.jsonl", launched.session));
    let hook_a = "HOOK-A-assistant-only-marker";
    let transcript_b = "TRANSCRIPT-B-intended-answer";
    // The Stop arrives first. Neither its content nor an unbound old answer is used.
    let stop = signal_flow::Event::Stopped(signal_flow::NativeStop {
        native_session_id_option: Some(signal_flow::NativeSessionId(launched.session.clone())),
        transcript_path_option: Some(signal_flow::TranscriptPath(
            transcript.display().to_string(),
        )),
        last_assistant_message_option: signal_flow::LastAssistantMessageOption(Some(hook_a.into())),
        background_work: signal_flow::BackgroundWork(vec![]),
    });
    assert_eq!(
        fixture.nexus.report(signal_flow::Report_Data {
            flow_id: flow_ethos::FlowId("abc123".into()),
            process_option: None,
            event: stop,
        }),
        signal_flow::Output::Reported
    );
    assert!(matches!(
        fixture.nexus.queue_simplified_answer("abc123"),
        SimplifiedAnswer::TurnUnanswered { .. }
    ));
    let rows = [
        serde_json::json!({"type":"user","sessionId":launched.session,"uuid":"bound-prompt","message":{"content":"input"}}),
        serde_json::json!({"type":"assistant","sessionId":launched.session,"uuid":"answer",
            "message":{"stop_reason":"end_turn","content":[{"type":"text","text":transcript_b}]}}),
    ];
    fs::write(
        &transcript,
        rows.iter()
            .map(|row| format!("{row}\n"))
            .collect::<String>(),
    )
    .unwrap();
    assert!(matches!(
        fixture.nexus.queue_simplified_answer("abc123"),
        SimplifiedAnswer::Queued { .. }
    ));
    assert_eq!(
        fixture.nexus.queue_simplified_answer("abc123"),
        SimplifiedAnswer::NoneOwed
    );
    let queued = fixture
        .nexus
        .store
        .metaflow(&sender)
        .unwrap()
        .unwrap()
        .queue
        .0;
    assert_eq!(queued.len(), 1);
    assert_eq!(
        queued[0].message,
        Message::Soft(Request::Result(flow_ethos::ResultPayload::Historical(
            transcript_b.into()
        )))
    );
    use datom_codec::Datomizable;
    use protos::{Compactable, Protosizable};
    let metadata = fixture
        .nexus
        .read_events(flow_ethos::FlowId("abc123".into()))
        .datomize(vec![])
        .protosize()
        .compact();
    assert!(!metadata.contains(hook_a));
    assert!(
        !metadata.contains(transcript_b),
        "ReadEvents remains metadata-only"
    );
    // A regular seat has no simplified binding and receives no automatic answer.
    assert_eq!(
        fixture.nexus.queue_simplified_answer("regular-seat"),
        SimplifiedAnswer::NoneOwed
    );
}

use crate::generated::memory::SeatActivity::{Resting, Working};
use crate::store::faculty_fixture::{NamesFixtureFaculty, RegistersFixtureNames};

fn family(
    fixture: &NexusFixture,
    thread: &str,
    activity: crate::generated::memory::SeatActivity,
) -> Option<AtStop> {
    use crate::send_tool::RespondsToSendCalls;
    fixture.nexus.apply_thread_family(
        thread,
        Some(crate::generated::memory::SeatStanding::Alive(activity)),
    )
}

/// An Awake Codex seat 908786 at Sol with `queue`, declared `continuity`
/// with a successor that composes; its thread named.
fn codex_rest_seat(
    fixture: &NexusFixture,
    continuity: Option<meta_signal_flow::Continuity>,
    queue: Vec<signal_flow::QueueEntry>,
) -> String {
    fixture.accept_pane_operations(
        vec![fixture.settled_agent()],
        PromptFixture::Prompted("w1:p3"),
    );
    fixture.register_with(FlowLifecycle::Active);
    if let Some(continuity) = continuity {
        super::refresh_and_compaction::declare_seat(
            fixture,
            continuity,
            vec!["spirit:core:0".into(), "intent:flow:0".into()],
        );
    }
    fixture.nexus.store.seed_metaflow(Metaflow {
        address: address(Model::Sol),
        state: State::Awake(flow_ethos::FlowId("908786".into())),
        past: flow_ethos::Past(vec![]),
        queue: flow_ethos::Queue(queue),
    });
    fixture.node().session_id.0
}

/// The Codex thread of the working seat abc123 in the fresh world.
pub(super) const WORKING_CODEX_THREAD: &str = "01a0b22c-c0de-7000-8000-0000000abc12";

/// The Maintained Mind flow Sol, Awake as the Codex flow abc123 on the
/// thread `WORKING_CODEX_THREAD` in pane w1:p3 of `fixture-session`, which
/// Herdr shows until it is closed; its refresh's successor is started in
/// the fresh world, as the Claude model the Address's model is configured
/// to run.
pub(super) fn codex_seat_in_fresh_world(fixture: &mut NexusFixture) -> FreshWorld {
    fixture.declare_launch_session("fixture-session");
    let mut node = fixture.node();
    node.flow_id = flow_ethos::FlowId("abc123".into());
    node.session_id = signal_flow::SessionId(WORKING_CODEX_THREAD.into());
    node.herdr_route_selection = HerdrRouteSelection::Available(HerdrRoute {
        herdr_session_name: signal_flow::HerdrSessionName("fixture-session".into()),
        herdr_agent_name: signal_flow::HerdrAgentName("codex-abc123".into()),
        herdr_pane_id: signal_flow::HerdrPaneId("w1:p3".into()),
        herdr_terminal_id: signal_flow::HerdrTerminalId("term-old".into()),
    });
    node.origin = Origin::Unbound;
    node.flow_lifecycle = FlowLifecycle::Active;
    fixture
        .nexus
        .store
        .register_flow(node)
        .expect("the Codex seat registered");
    fixture
        .nexus
        .store
        .record_observation(
            "abc123",
            Some(crate::generated::memory::SeatStanding::Alive(
                crate::generated::memory::SeatActivity::Working,
            )),
        )
        .unwrap();
    fs::write(
        fixture.directory.path().join("flows/.abc123.flow-id"),
        format!(
            "version=1\nharness=codex\nidentity={}\nalias=abc123\n",
            WORKING_CODEX_THREAD.replace('-', "")
        ),
    )
    .unwrap();
    let world = fixture.fresh_claude_world();
    fs::write(world.state.join("restart-world"), "").unwrap();
    fs::write(world.state.join("old-pane"), "w1:p3").unwrap();
    fs::write(
        world.state.join("old-agent"),
        serde_json::json!({
            "name": "codex-abc123",
            "agent": "codex",
            "agent_status": "working",
            "workspace_id": "w1",
            "tab_id": "w1:t1",
            "pane_id": "w1:p3",
            "terminal_id": "term-old",
            "agent_session": {
                "source": "herdr:codex", "agent": "codex",
                "kind": "id", "value": WORKING_CODEX_THREAD,
            }
        })
        .to_string(),
    )
    .unwrap();
    maintain(fixture, address(Model::Sol));
    fixture.nexus.store.seed_metaflow(metaflow(
        Model::Sol,
        State::Awake(flow_ethos::FlowId("abc123".into())),
        vec![],
        vec![],
    ));
    world
}

/// A past route is checked independently of the configured Herdr session.
/// With no local harness for that old route, the exact exit proof succeeds
/// without asking the configured session to read it.
#[test]
fn past_route_without_a_local_harness_is_proven_exited_independently() {
    let mut fixture = NexusFixture::new();
    let _world = codex_seat_in_fresh_world(&mut fixture);
    let mut node = fixture.node();
    node.herdr_route_selection = HerdrRouteSelection::Available(HerdrRoute {
        herdr_session_name: signal_flow::HerdrSessionName("past-session".into()),
        herdr_agent_name: signal_flow::HerdrAgentName("codex-abc123".into()),
        herdr_pane_id: signal_flow::HerdrPaneId("w1:p3".into()),
        herdr_terminal_id: signal_flow::HerdrTerminalId("term-old".into()),
    });
    assert!(
        fixture
            .nexus
            .previous_seat_exit_proven(
                &node,
                &signal_flow::HerdrSessionName("fixture-session".into()),
            )
            .unwrap()
    );
}

#[test]
fn past_route_with_a_live_claude_owner_has_no_exit_proof() {
    let fixture = NexusFixture::new();
    let registry = &fixture.nexus.herdr.claude_sessions.directory;
    assert!(registry.starts_with(fixture.directory.path()));
    fs::create_dir_all(registry).unwrap();
    let mut node = fixture.node();
    node.harness_kind = HarnessKind::Claude;
    let HerdrRouteSelection::Available(route) = &mut node.herdr_route_selection else {
        panic!("the fixture has a route");
    };
    route.herdr_session_name = signal_flow::HerdrSessionName("past-session".into());
    let configured = signal_flow::HerdrSessionName("fixture-session".into());
    assert!(
        fixture
            .nexus
            .previous_seat_exit_proven(&node, &configured)
            .unwrap()
    );
    let pid = std::process::id();
    let stat = fs::read_to_string("/proc/self/stat").unwrap();
    let birth = stat
        .rsplit_once(") ")
        .unwrap()
        .1
        .split_whitespace()
        .nth(19)
        .unwrap();
    fs::write(
        registry.join(format!("{pid}.json")),
        serde_json::json!({"sessionId": node.session_id.0, "pid": pid, "procStart": birth})
            .to_string(),
    )
    .unwrap();
    assert!(
        !fixture
            .nexus
            .previous_seat_exit_proven(&node, &configured)
            .unwrap()
    );
}

/// Refresh itself supplies the reason to launch, even for an OneShot
/// Codex flow with no queued work.
#[test]
fn a_codex_ordered_refresh_with_nothing_queued_is_carried_out_at_its_rest() {
    assert_codex_ordered_refresh_at_rest(meta_signal_flow::Continuity::OneShot);
}

#[test]
fn a_codex_ordered_refresh_of_a_maintained_seat_starts_its_successor_at_its_rest() {
    assert_codex_ordered_refresh_at_rest(meta_signal_flow::Continuity::Maintained);
}

fn assert_codex_ordered_refresh_at_rest(continuity: meta_signal_flow::Continuity) {
    use crate::store::ordered_replacement::OrdersReplacements;
    use crate::store::pending_reap::RecordsPendingReaps;
    use crate::{Dispatches, store::ReadsFlowRows};
    use signal_flow::{Input, Output};
    let mut fixture = NexusFixture::new();
    let world = codex_seat_in_fresh_world(&mut fixture);
    let at = address(Model::Sol);
    super::refresh_and_compaction::kept_for_refresh(&fixture, &at, "abc123", "fixture");
    fixture
        .nexus
        .store
        .configure_change(meta_signal_flow::ConfigurationChange::AmendAtAddress(
            meta_signal_flow::AmendAtAddress_Data {
                address: at.clone(),
                change: meta_signal_flow::Change::Continuity(continuity),
            },
        ))
        .unwrap();
    assert_eq!(
        family(&fixture, WORKING_CODEX_THREAD, Working),
        None,
        "a turn that starts is no rest"
    );
    let ordered = fixture.nexus.dispatch(Input::Refresh(at.clone()));
    assert!(matches!(ordered, Output::RefreshQueued(_)), "{ordered:?}");
    assert_eq!(world.claude_starts(), 0, "nothing starts while it works");

    // A second working cut is not the event that spends the order.
    assert_eq!(family(&fixture, WORKING_CODEX_THREAD, Working), None);
    assert_eq!(world.claude_starts(), 0);
    assert!(!world.calls().contains("pane close w1:p3"));
    let at_rest = family(&fixture, WORKING_CODEX_THREAD, Resting);
    let Some(AtStop::ReapPending(pending)) = &at_rest else {
        panic!("{at_rest:?}; Herdr calls: {}", world.calls());
    };
    assert_eq!(pending.address, at);
    assert_eq!(pending.predecessor.0.0, "abc123");
    assert_eq!(pending.reap_standing, signal_flow::ReapStanding::Owed);
    assert_eq!(world.claude_starts(), 1, "{}", world.calls());
    let successor = pending.launched.flow_id.clone();
    assert_ne!(successor.0, "abc123");
    let node = fixture
        .nexus
        .store
        .flow_node(&successor.0)
        .unwrap()
        .unwrap();
    assert_ne!(node.session_id.0, WORKING_CODEX_THREAD);
    assert!(
        matches!(&node.herdr_route_selection, HerdrRouteSelection::Available(route)
        if route.herdr_pane_id.0 != "w1:p3")
    );
    let metaflow = stored(&fixture, Model::Sol);
    assert_eq!(metaflow.state, State::Awake(successor));
    assert!(metaflow.queue.0.is_empty());
    assert_eq!(
        fixture
            .nexus
            .store
            .flow_node("abc123")
            .unwrap()
            .expect("the predecessor's row is kept")
            .flow_lifecycle,
        FlowLifecycle::Stopped
    );
    assert_eq!(
        fixture
            .nexus
            .store
            .pending_reap("abc123")
            .unwrap()
            .map(|row| row.reap_standing),
        Some(signal_flow::ReapStanding::Owed)
    );
    assert_eq!(
        fixture.nexus.store.ordered_replacement(&at).unwrap(),
        None,
        "the order is spent"
    );
    assert!(
        !world.calls().contains("pane close w1:p3"),
        "the predecessor's close is its worker's, outside the rest: {}",
        world.calls()
    );
}

/// Test 2 (Part A): a Codex seat past its threshold is refreshed at its
/// rest with nothing queued.
#[test]
fn a_one_shot_codex_seat_past_its_threshold_closes_without_a_successor() {
    use crate::store::SeedsRole;
    use crate::store::context::RecordsContextSize;
    let fixture = NexusFixture::new();
    let thread = codex_rest_seat(
        &fixture,
        Some(meta_signal_flow::Continuity::OneShot),
        vec![],
    );
    fixture.nexus.store.seed_role(signal_flow::CallerIdentity {
        flow_id: flow_ethos::FlowId("908786".into()),
        aspect: signal_flow::Aspect::Mind,
        model_name: flow_ethos::ModelName("gpt-sol".into()),
    });
    fixture
        .nexus
        .store
        .configure_change(meta_signal_flow::ConfigurationChange::Thresholds(vec![
            meta_signal_flow::ConfigureThreshold {
                model_name: flow_ethos::ModelName("gpt-sol".into()),
                refresh_threshold: meta_signal_flow::RefreshThreshold(100),
            },
        ]))
        .unwrap();
    fixture
        .nexus
        .store
        .record_context_size("908786", 500)
        .unwrap();
    let at_rest = family(&fixture, &thread, Resting);
    assert!(
        matches!(&at_rest, Some(AtStop::Slept(at)) if *at == address(Model::Sol)),
        "{at_rest:?}"
    );
}

/// Test 3 (Part A), the status half: a status seen twice is no second
/// rest: a second Status(Idle) while resting settles nothing.
#[test]
fn a_second_idle_status_of_a_resting_codex_seat_settles_nothing() {
    let fixture = NexusFixture::new();
    let thread = codex_rest_seat(&fixture, None, vec![]);
    maintain(&fixture, address(Model::Sol));
    assert_eq!(family(&fixture, &thread, Resting), Some(AtStop::Idle));
    assert_eq!(
        family(&fixture, &thread, Resting),
        None,
        "a second Status(Idle) while resting is no new rest"
    );
}

/// A native rest after an ordinary warning is not a successful Keep.
#[test]
fn a_warned_codex_seat_does_not_refresh_without_a_current_keep() {
    use crate::store::SeedsRole;
    use crate::store::handover_reminders::SchedulesHandoverReminders;
    const WORDS: &str = "Write your handover now.";
    let mut fixture = NexusFixture::new();
    let thread = codex_rest_seat(
        &fixture,
        Some(meta_signal_flow::Continuity::Maintained),
        vec![],
    );
    fixture.nexus.store.seed_role(signal_flow::CallerIdentity {
        flow_id: flow_ethos::FlowId("908786".into()),
        aspect: signal_flow::Aspect::Mind,
        model_name: flow_ethos::ModelName("gpt-sol".into()),
    });
    fixture
        .nexus
        .store
        .configure_change(meta_signal_flow::ConfigurationChange::Thresholds(vec![
            meta_signal_flow::ConfigureThreshold {
                model_name: flow_ethos::ModelName("gpt-sol".into()),
                refresh_threshold: meta_signal_flow::RefreshThreshold(200_000),
            },
        ]))
        .unwrap();
    fixture
        .nexus
        .store
        .configure_change(meta_signal_flow::ConfigurationChange::HandoverPolicies(
            vec![meta_signal_flow::HandoverPolicy {
                model_name: flow_ethos::ModelName("gpt-sol".into()),
                warning_share_left: meta_signal_flow::WarningShareLeft(15),
                reminder_text: meta_signal_flow::ReminderText(WORDS.into()),
                every_minutes: meta_signal_flow::EveryMinutes(5),
            }],
        ))
        .unwrap();
    // Inside the warning share (15 percent before 200,000), below the
    // threshold.
    fixture
        .nexus
        .store
        .record_context_size("908786", 175_000)
        .unwrap();
    use super::send_tool::RunsFakeAppServer;
    let codex = super::send_tool::accepting_codex_endpoint(&mut fixture, "gpt-sol", &thread);

    // The rest that opens the warning: the warning is typed and the seat,
    // handed it, is in the turn it opens; it is not refreshed.
    let warned_at = family(&fixture, &thread, Resting);
    assert_eq!(
        warned_at,
        Some(AtStop::Idle),
        "typing a warning cannot assert a native Codex turn began; it prevents sleep on that same edge"
    );
    let reminder = fixture
        .nexus
        .store
        .handover_reminder(&address(Model::Sol), 0)
        .unwrap()
        .expect("the warning opened");
    assert_eq!(reminder.sent, crate::generated::memory::Sent(1));
    let typed = fixture.typed().expect("the warning reached the pane");
    assert!(typed.contains(WORDS), "{typed}");
    assert!(
        !typed.contains("handover.md") && !typed.contains("Refresh."),
        "{typed}"
    );
    assert!(!closes(&fixture), "the warned seat is not refreshed yet");
    assert!(
        codex.queued_turn_texts().is_empty(),
        "the warning is typed, never a native turn"
    );

    // The warning's turn ends without a Keep. Reaching the threshold at
    // that rest must neither start nor record a successor.
    family(&fixture, &thread, Working);
    fixture
        .nexus
        .store
        .record_context_size("908786", 200_000)
        .unwrap();
    assert_eq!(family(&fixture, &thread, Resting), Some(AtStop::Idle));
    use crate::store::successor::OwesSuccessors;
    assert!(
        fixture
            .nexus
            .store
            .successor_intent(&address(Model::Sol))
            .unwrap()
            .is_none()
    );
    assert!(!closes(&fixture), "the running predecessor is kept");
    assert_eq!(
        stored(&fixture, Model::Sol).state,
        State::Awake(flow_ethos::FlowId("908786".into()))
    );
}

/// Test 6 (Part A): a resting Codex seat with work queued is handed the
/// oldest request at its rest: the whole queue is typed into its pane,
/// oldest first, in one hand-over through the app-server's anchor, the
/// queue left empty and no native turn started.
#[test]
fn a_resting_codex_seat_with_work_queued_is_handed_the_oldest_request() {
    use crate::store::SeedsRole;
    let mut fixture = NexusFixture::new();
    let queued = |id: i64, text: &str| signal_flow::QueueEntry {
        delivery_id: flow_ethos::DeliveryId(100 + id),
        request_id: flow_ethos::RequestId(format!("cr{id:02}")),
        sent_by: signal_flow::SentBy::Unknown,
        delivery: flow_ethos::Delivery::Queue,
        message: signal_flow::Message::Soft(signal_flow::Request::Order(text.into())),
    };
    let oldest = queued(0, "Oldest.");
    let newer = queued(1, "Newer.");
    let thread = codex_rest_seat(&fixture, None, vec![oldest.clone(), newer.clone()]);
    maintain(&fixture, address(Model::Sol));
    // The seat's model selects the endpoint whose app-server anchors the
    // hand-over (`thread/turns/list`) before anything is typed.
    fixture.nexus.store.seed_role(signal_flow::CallerIdentity {
        flow_id: flow_ethos::FlowId("908786".into()),
        aspect: signal_flow::Aspect::Mind,
        model_name: flow_ethos::ModelName("gpt-sol".into()),
    });
    use super::send_tool::RunsFakeAppServer;
    let codex = super::send_tool::accepting_codex_endpoint(&mut fixture, "gpt-sol", &thread);
    assert!(fixture.typed().is_none(), "nothing typed before the rest");

    let at_rest = family(&fixture, &thread, Resting);
    assert_eq!(at_rest, Some(AtStop::Drained(oldest)), "{at_rest:?}");
    let typed = fixture.typed().expect("the queue is typed into the pane");
    assert!(
        typed.find("Oldest.").is_some() && typed.find("Oldest.") < typed.find("Newer."),
        "oldest first: {typed}"
    );
    assert!(
        stored(&fixture, Model::Sol).queue.0.is_empty(),
        "the queue is handed over"
    );
    assert!(
        codex.queued_turn_texts().is_empty(),
        "pane delivery never starts a Codex turn"
    );
    assert_eq!(
        stored(&fixture, Model::Sol).state,
        State::Awake(flow_ethos::FlowId("908786".into()))
    );
}

/// No declaration means the Nexus cannot close an adopted seat as OneShot.
#[test]
fn an_undeclared_adopted_codex_seat_is_not_treated_as_one_shot() {
    let fixture = NexusFixture::new();
    let thread = codex_rest_seat(&fixture, None, vec![]);
    let at_rest = family(&fixture, &thread, Resting);
    assert_eq!(at_rest, Some(AtStop::Idle));
    assert!(!closes(&fixture), "the seat stays Awake");
    assert!(fixture.typed().is_none(), "no successor-refused notice");
    assert_eq!(
        stored(&fixture, Model::Sol).state,
        State::Awake(flow_ethos::FlowId("908786".into()))
    );
}

#[test]
fn a_successor_refusal_routes_once_to_the_configured_investigator() {
    use crate::store::queue_delivery::AccountsQueueDelivery;
    use crate::waking::{NotesRefreshRefusals, WakesInParts};
    for investigator in [None, Some(Model::Sol), Some(Model::Astra)] {
        let fixture = NexusFixture::new();
        let kept = address(Model::Sol);
        let investigator_address = address(Model::Astra);
        codex_rest_seat(&fixture, None, vec![]);
        fixture.nexus.store.seed_metaflow(Metaflow {
            address: investigator_address.clone(),
            state: State::Asleep,
            past: flow_ethos::Past(vec![flow_ethos::FlowId("a57a01".into())]),
            queue: flow_ethos::Queue(vec![]),
        });
        fixture
            .nexus
            .store
            .record_observation(
                "a57a01",
                Some(crate::generated::memory::SeatStanding::Ended),
            )
            .unwrap();
        if let Some(model) = &investigator {
            fixture
                .nexus
                .store
                .configure_change(meta_signal_flow::ConfigurationChange::Investigation(
                    address(model.clone()),
                ))
                .expect("the investigator is configured");
        }

        let refusal = KeptAtStop::RefreshUnplaceable;
        fixture.nexus.successor_refused("908786", &refusal);
        fixture.nexus.successor_refused("908786", &refusal);

        assert!(fixture.nexus.refresh_refusals.holds("908786"));
        let retained = stored(&fixture, Model::Sol);
        assert_eq!(retained.address, kept);
        assert_eq!(
            retained.state,
            State::Awake(flow_ethos::FlowId("908786".into()))
        );
        let admitted = fixture.nexus.store.retained_logical_requests().unwrap();
        let prompts: Vec<_> = admitted
            .iter()
            .filter(|value| value.entry.sent_by == SentBy::Flow)
            .collect();
        let Some(model) = investigator else {
            assert!(prompts.is_empty());
            assert!(fixture.typed().is_none());
            continue;
        };
        let [fault] = prompts.as_slice() else {
            panic!("the configured investigator receives exactly one order");
        };
        assert_eq!(fault.address, address(model.clone()));
        assert_eq!(fault.entry.delivery, Delivery::Wake);
        assert!(
            matches!(&fault.entry.message, Message::Soft(Request::Order(words))
            if words.contains("908786") && words.contains("RefreshUnplaceable"))
        );
        if model == Model::Astra {
            assert!(retained.queue.0.is_empty(), "no status notice was queued");
            assert!(
                fixture.typed().is_none(),
                "nothing was typed at the kept seat"
            );
            assert_eq!(stored(&fixture, Model::Astra).state, State::Asleep);
        }
    }
}

#[test]
fn a_retained_investigator_receives_one_order_through_its_existing_drain() {
    use crate::send_tool::ServesLaunchCalls;
    use crate::store::SeedsRole;
    use crate::waking::WakesInParts;

    let mut fixture = NexusFixture::new();
    let kept = address(Model::Sol);
    let thread = codex_rest_seat(&fixture, None, vec![]);
    maintain(&fixture, kept.clone());
    fixture.nexus.store.seed_role(signal_flow::CallerIdentity {
        flow_id: flow_ethos::FlowId("908786".into()),
        aspect: signal_flow::Aspect::Mind,
        model_name: flow_ethos::ModelName("gpt-sol".into()),
    });
    let endpoint = super::send_tool::accepting_codex_endpoint(&mut fixture, "gpt-sol", &thread);
    fixture
        .nexus
        .store
        .configure_change(meta_signal_flow::ConfigurationChange::Investigation(
            kept.clone(),
        ))
        .expect("the retained seat is also the investigator");
    assert_eq!(family(&fixture, &thread, Resting), Some(AtStop::Idle));

    fixture
        .nexus
        .successor_refused("908786", &KeptAtStop::RefreshUnplaceable);

    let typed = fixture
        .typed()
        .expect("the existing seat drained the order");
    assert_eq!(
        typed.matches("Investigate the refused successor").count(),
        1,
        "{typed}"
    );
    assert!(typed.contains("Order.{"), "{typed}");
    assert!(!typed.contains("Notice"), "{typed}");
    assert!(stored(&fixture, Model::Sol).queue.0.is_empty());
    assert_eq!(
        stored(&fixture, Model::Sol).state,
        State::Awake(flow_ethos::FlowId("908786".into()))
    );
    assert!(!fixture.nexus.has_deferred_wake(&kept));
    use super::send_tool::RunsFakeAppServer;
    assert!(
        endpoint.queued_turn_texts().is_empty(),
        "no separate turn/start"
    );
}

/// Sends `message` to the Sol Address from no flow, as the living at a
/// shell sends, and schedules the request it left pending as a flow's own
/// Send is answered.
fn send_unbound(fixture: &NexusFixture, message: Message) -> signal_flow::Output {
    use crate::sending::SendsRequests;
    let answer = fixture.nexus.send_request(
        signal_flow::SendRequest {
            address: address(Model::Sol),
            sendable_message: super::sendable_message(message),
        },
        None,
    );
    if let Some(pending) = answer.pending {
        fixture.nexus.wake_due(pending.address);
    }
    answer.response
}

/// What wakes a sleeping permaflow is the request's kind: every kind but a
/// Notice and a Reminder wakes it, at every priority, and a Notice waits at
/// every priority. A Reminder wakes by the mark it was queued with: Wake for
/// one a flow asked for with Remind, Queue for a Task's reminder.
#[test]
fn the_request_kind_alone_decides_whether_a_sleeping_permaflow_wakes() {
    use crate::request_waking::WakesSleepingPermaflow;
    let waking = [
        Request::Order("order".into()),
        Request::Question("question".into()),
        Request::Living(flow_ethos::Living_Data {
            context: flow_ethos::Context("the drain".into()),
            verbatim: flow_ethos::Verbatim("Fix it today.".into()),
        }),
        Request::Result(flow_ethos::ResultPayload::Historical("result".into())),
        Request::Task(flow_ethos::AnswerableTask {
            minutes: flow_ethos::Minutes(30),
            string: "task".into(),
        }),
        Request::Done(flow_ethos::DonePayload::Historical(
            flow_ethos::Historical_Data {
                delivery_id: flow_ethos::DeliveryId(102),
                string: "done".into(),
            },
        )),
    ];
    for request in waking {
        for message in [
            Message::HardAbrupt(request.clone()),
            Message::MiddleAbrupt(request.clone()),
            Message::Soft(request.clone()),
        ] {
            assert!(message.wakes_sleeping_permaflow(), "{message:?} wakes");
            assert_eq!(message.queued_delivery(), Delivery::Wake, "{message:?}");
        }
    }
    let notice = Request::Notice("fyi".into());
    for message in [
        Message::HardAbrupt(notice.clone()),
        Message::MiddleAbrupt(notice.clone()),
        Message::Soft(notice.clone()),
    ] {
        assert!(!message.wakes_sleeping_permaflow(), "{message:?} waits");
        assert_eq!(message.queued_delivery(), Delivery::Queue, "{message:?}");
        assert!(
            !super::sendable_message(message.clone()).wakes_sleeping_permaflow(),
            "{message:?} waits on the wire too"
        );
    }
    let reminder = Request::Reminder(flow_ethos::Reminder_Data {
        request_id: flow_ethos::RequestId("r3m1".into()),
        string: "reminder".into(),
    });
    for message in [
        Message::HardAbrupt(reminder.clone()),
        Message::MiddleAbrupt(reminder.clone()),
        Message::Soft(reminder.clone()),
    ] {
        assert!(
            !message.wakes_sleeping_permaflow(),
            "{message:?} by its kind"
        );
        for (delivery, wakes) in [(Delivery::Wake, true), (Delivery::Queue, false)] {
            let entry = QueueEntry {
                delivery_id: flow_ethos::DeliveryId(103),
                request_id: flow_ethos::RequestId("r3m2".into()),
                sent_by: SentBy::Flow,
                delivery,
                message: message.clone(),
            };
            assert_eq!(entry.wakes_sleeping_permaflow(), wakes, "{entry:?}");
        }
    }
}

/// Nothing about priority or continuity can promote an Address to running.
#[test]
fn a_send_to_an_explicitly_stopped_seat_is_down_and_not_saved() {
    let mut fixture = NexusFixture::new();
    ended_claude(&fixture);
    let at = address(Model::Sol);
    maintain(&fixture, at.clone());
    let before = metaflow(Model::Sol, State::Asleep, vec!["abc123"], vec![]);
    fixture.nexus.store.seed_metaflow(before.clone());
    let world = fixture.fresh_claude_world();
    for message in [
        Message::Soft(Request::Order("live work only".into())),
        Message::HardAbrupt(Request::Question("are you running?".into())),
        Message::MiddleAbrupt(Request::Notice("do not queue me".into())),
    ] {
        assert_eq!(
            send_unbound(&fixture, message),
            signal_flow::Output::Down(at.clone())
        );
    }
    fixture.nexus.recover_wakes();
    assert_eq!(stored(&fixture, Model::Sol), before);
    assert_eq!(world.claude_starts(), 0, "{}", world.calls());
}

/// Pushes the Sol Address's queue at Soft, as the owner's `Push` does.
fn push_sol(fixture: &NexusFixture) -> signal_flow::Output {
    use crate::Dispatches;
    fixture
        .nexus
        .dispatch(signal_flow::Input::Push(signal_flow::Push_Data {
            address: address(Model::Sol),
            priority: signal_flow::Priority::Soft,
        }))
}

/// The Asleep Sol permaflow holding `requests`, each queued Soft and
/// recorded waiting, as an entry its admission did not mark Wake.
fn asleep_holding(fixture: &NexusFixture, requests: Vec<Request>) {
    let mut asleep = metaflow(Model::Sol, State::Asleep, vec!["abc123"], requests);
    for entry in &mut asleep.queue.0 {
        let (Message::HardAbrupt(request)
        | Message::MiddleAbrupt(request)
        | Message::Soft(request)) = entry.message.clone();
        entry.message = Message::Soft(request);
        entry.delivery = Delivery::Queue;
    }
    fixture.nexus.store.seed_metaflow(asleep);
}

/// A Push follows the request kind: a queue holding Notices alone leaves
/// its Asleep permaflow asleep, each Notice still waiting and unmarked. On
/// the first 0.59.4 build a Push marked every entry Wake and woke it.
#[test]
fn a_push_of_notices_alone_leaves_an_asleep_permaflow_asleep() {
    let mut fixture = NexusFixture::new();
    ended_claude(&fixture);
    asleep_holding(
        &fixture,
        vec![
            Request::Notice("The build is green.".into()),
            Request::Notice("The deploy is done.".into()),
        ],
    );
    let world = fixture.fresh_claude_world();

    assert_eq!(push_sol(&fixture), signal_flow::Output::Pushed(vec![]));

    let asleep = stored(&fixture, Model::Sol);
    assert_eq!(asleep.state, State::Asleep, "{asleep:?}");
    assert_eq!(world.claude_starts(), 0, "{}", world.calls());
    assert_eq!(asleep.queue.0.len(), 2, "both Notices wait: {asleep:?}");
    assert!(
        asleep
            .queue
            .0
            .iter()
            .all(|entry| entry.delivery == Delivery::Queue),
        "the Push marks nothing: {asleep:?}"
    );
}

/// Administrative queue treatment cannot birth a seat either.
#[test]
fn push_on_a_down_seat_does_not_start_or_deliver() {
    let mut fixture = NexusFixture::new();
    ended_claude(&fixture);
    asleep_holding(
        &fixture,
        vec![
            Request::Notice("old".into()),
            Request::Order("carry on".into()),
        ],
    );
    let snapshot = stored(&fixture, Model::Sol);
    let world = fixture.fresh_claude_world();
    let _ = push_sol(&fixture);
    assert_eq!(stored(&fixture, Model::Sol).state, State::Asleep);
    assert_eq!(
        stored(&fixture, Model::Sol).queue.0.len(),
        snapshot.queue.0.len()
    );
    assert_eq!(world.claude_starts(), 0, "{}", world.calls());
}

#[test]
fn a_durable_launch_receipt_confirms_and_accounts_its_prefix_once_on_reopen() {
    check_fresh_receipt(false);
}

#[test]
fn a_late_fresh_receipt_cannot_relabel_terminal_uncertainty_or_consume_a_suffix() {
    check_fresh_receipt(true);
}

fn check_fresh_receipt(late: bool) {
    use crate::herdr::launch::ObservesNativeTargetReceipt;
    use crate::store::RecordsPromptDeliveryResult;
    use crate::store::fresh_launch::TracksFreshLaunches;
    use crate::store::successor::{OwesSuccessors, SuccessionCause, SuccessorIntent};
    let mut fixture = NexusFixture::new();
    let calls = fixture.herdr_for_replacement(0);
    let mut launch = fixture.staged_launch("fresh-cohort-proof", None);
    let at = launch.profile.address.clone();
    fixture.nexus.store.seed_metaflow(flow_ethos::Metaflow {
        address: at.clone(),
        state: State::Asleep,
        past: flow_ethos::Past(vec![]),
        queue: flow_ethos::Queue(vec![]),
    });
    let exit = SuccessorIntent {
        address: at.clone(),
        predecessor: crate::generated::memory::Predecessor("abc123".into()),
        succession_cause: SuccessionCause::Exit,
        launch_request_id: signal_flow::LaunchRequestId(String::new()),
    };
    fixture.nexus.store.owe_successor(exit.clone()).unwrap();
    let admit = |store: &crate::store::FlowStore, body: &str| {
        let signal_flow::PrivateSendResponse::SendAccepted(accepted) = store
            .accept_logical_delivery(
                &at,
                SentBy::Sender(address(Model::Terra)),
                Delivery::Wake,
                Message::Soft(Request::Order(body.into())),
                None,
            )
            .unwrap()
        else {
            panic!("admitted")
        };
        accepted.delivery_id
    };
    let first = admit(&fixture.nexus.store, "fixed prefix");
    let prefix = fixture.nexus.store.metaflow(&at).unwrap().unwrap().queue.0;
    assert!(
        fixture
            .nexus
            .store
            .claim_fresh(&at, &launch.profile.launch_request_id, &prefix)
            .unwrap()
    );
    launch.stage_to_ambiguity(&fixture.nexus);
    let terminal = if late {
        fixture.restarted();
        fixture.nexus.recover_wakes();
        assert_eq!(
            fixture.nexus.store.successor_intent(&at).unwrap(),
            Some(exit)
        );
        let snapshot = fixture
            .nexus
            .store
            .logical_delivery_snapshot(&first)
            .unwrap()
            .unwrap();
        assert_eq!(
            snapshot.delivery_state,
            signal_flow::DeliveryState::Uncertain
        );
        Some(snapshot)
    } else {
        None
    };
    launch.write_receipt();
    let crate::generated::starter::StartupProgress::Received(receipt) = fixture
        .nexus
        .herdr
        .observe_native_target_receipt(launch.intent.as_ref().unwrap())
        .unwrap()
    else {
        panic!("conclusive native evidence")
    };
    for invalid in 0..3 {
        let mut bad = receipt.clone();
        match invalid {
            0 => bad.native_session_id.0.push_str("-foreign"),
            1 => bad.launch_request_id.0.push_str("-foreign"),
            _ => bad.prompt_sha256_vector.clear(),
        }
        assert!(
            !fixture
                .nexus
                .store
                .record_prompt_delivery_result(signal_flow::PromptDeliveryResult::Observed(bad))
                .unwrap()
        );
    }
    assert!(fixture.nexus.store.fresh_cohort(&at).unwrap().is_some());
    fixture
        .nexus
        .store
        .record_prompt_delivery_result(signal_flow::PromptDeliveryResult::Observed(receipt.clone()))
        .unwrap();
    let tail = admit(&fixture.nexus.store, "unclaimed suffix");
    fixture.restarted();
    let stored = fixture.nexus.store.metaflow(&at).unwrap().unwrap();
    assert_eq!(stored.state, State::Awake(receipt.flow_id.clone()));
    assert_eq!(
        stored
            .queue
            .0
            .iter()
            .map(|q| &q.delivery_id)
            .collect::<Vec<_>>(),
        vec![&tail]
    );
    let delivered = fixture
        .nexus
        .store
        .logical_delivery_snapshot(&first)
        .unwrap()
        .unwrap();
    if let Some(snapshot) = terminal {
        assert_eq!(
            delivered, snapshot,
            "a late receipt cannot revise a terminal request"
        );
    } else {
        assert!(
            matches!(&delivered.delivery_state,signal_flow::DeliveryState::Delivered(native) if native.native_prompt_id.0==receipt.native_turn_id.0)
        );
    }
    assert!(fixture.nexus.store.fresh_cohort(&at).unwrap().is_none());
    assert!(fixture.nexus.store.successor_intent(&at).unwrap().is_none());
    fixture.restarted();
    assert_eq!(
        fixture
            .nexus
            .store
            .logical_delivery_snapshot(&first)
            .unwrap()
            .unwrap(),
        delivered,
        "no second settlement/cursor increment"
    );
    assert_no_successor_native_calls(&calls);
}

#[test]
fn boot_refuses_a_legacy_parked_wake_before_native_effect() {
    use crate::generated::operation::LaunchReservation;
    use crate::generated::overriding::ParksHeldLaunches;
    use crate::seat_observation::ObservesCurrentSeats;
    use crate::store::fresh_launch::TracksFreshLaunches;
    let mut fixture = NexusFixture::new();
    let launch = fixture.staged_launch("parked-cut", None);
    declare_launched(&fixture, &launch.profile);
    let at = launch.profile.address.clone();
    fixture.nexus.store.seed_metaflow(flow_ethos::Metaflow {
        address: at.clone(),
        state: State::Asleep,
        past: flow_ethos::Past(vec![]),
        queue: flow_ethos::Queue(vec![]),
    });
    assert!(matches!(
        fixture
            .nexus
            .store
            .accept_logical_delivery(
                &at,
                SentBy::Sender(address(Model::Terra)),
                Delivery::Wake,
                Message::Soft(Request::Order("park this".into())),
                None
            )
            .unwrap(),
        signal_flow::PrivateSendResponse::SendAccepted(_)
    ));
    let prefix = fixture.nexus.store.metaflow(&at).unwrap().unwrap().queue.0;
    let id = &launch.profile.launch_request_id;
    assert!(fixture.nexus.store.claim_fresh(&at, id, &prefix).unwrap());
    assert!(matches!(
        fixture
            .nexus
            .store
            .park_held_launch(LaunchReservation {
                composed_launch: launch.composed,
                origin: Origin::Unbound
            })
            .unwrap(),
        signal_flow::LaunchAttemptReservation::Reserved(_)
    ));
    fixture
        .nexus
        .store
        .configure_change(meta_signal_flow::ConfigurationChange::Metaflows(vec![]))
        .unwrap();
    fixture.restarted();
    use crate::store::{LaunchOutcome, RecordsLaunchOutcome};
    assert_eq!(
        fixture.nexus.store.launch_outcome(&id.0).unwrap(),
        Some(LaunchOutcome::StartRejected(
            signal_flow::StartRejection::StartRequired
        ))
    );
    fixture.nexus.observe_takeover().unwrap();
    assert!(!fixture.nexus.store.marked_held_launch(id.clone()).unwrap());
    assert!(fixture.nexus.store.fresh_cohort(&at).unwrap().is_none());
    assert_eq!(
        fixture.nexus.store.metaflow(&at).unwrap().unwrap().queue.0,
        prefix
    );
    assert_eq!(
        fixture.nexus.store.metaflow(&at).unwrap().unwrap().state,
        State::Asleep
    );
}

#[test]
fn explicit_start_cannot_replace_a_confirmed_seat_by_naming_its_flow() {
    use crate::Dispatches;
    let fixture = NexusFixture::new();
    configure_secondary_model(&fixture, "claude-fixture");
    let mut profile = launched_claude_ended_by(&fixture, |_| true).profile;
    fixture.nexus.store.seed_metaflow(metaflow(
        Model::Sol,
        State::Awake(flow_ethos::FlowId("abc123".into())),
        vec![],
        vec![],
    ));
    profile.launch_request_id = signal_flow::LaunchRequestId("start-is-not-replace".into());
    profile.flow_id_option = Some(signal_flow::FlowId("abc123".into()));
    assert_eq!(
        fixture
            .nexus
            .dispatch(signal_flow::Input::StartProfile(profile)),
        signal_flow::Output::StartRejected(signal_flow::StartRejection::AddressAwake)
    );
    assert_eq!(
        stored(&fixture, Model::Sol).state,
        State::Awake(flow_ethos::FlowId("abc123".into()))
    );
}

#[test]
fn explicit_start_cannot_duplicate_a_native_session_left_after_a_durable_end() {
    use crate::Dispatches;
    let fixture = NexusFixture::new();
    configure_secondary_model(&fixture, "claude-fixture");
    let seat = ended_claude(&fixture);
    fixture
        .nexus
        .store
        .seed_metaflow(metaflow(Model::Sol, State::Asleep, vec!["abc123"], vec![]));
    let mut live = claude_agent(&fixture);
    live["agent_session"]["value"] = serde_json::Value::String(seat.session);
    fixture.accept_pane_operations(vec![live], PromptFixture::Prompted("w1:p3"));
    let mut profile = seat.profile;
    profile.launch_request_id = signal_flow::LaunchRequestId("no-native-duplicate".into());
    assert_eq!(
        fixture
            .nexus
            .dispatch(signal_flow::Input::StartProfile(profile)),
        signal_flow::Output::StartRejected(signal_flow::StartRejection::AddressAwake)
    );
    assert_eq!(stored(&fixture, Model::Sol).state, State::Asleep);
    assert!(fixture.typed().is_none());
}

#[test]
fn release_start_reconciles_only_the_target_lost_order() {
    use crate::Dispatches;
    use crate::generated::memory::{OrderedLaunch, OrderedReplacement, Predecessor, PromptSha256};
    use crate::generated::overriding::{ParksHeldLaunches, RemembersOverrides};
    use crate::store::ordered_replacement::{
        NamesOrderedLaunch, OrdersReplacements, ReplacementOrder,
    };
    use crate::store::{ReadsLaunchAttempt, RecordsLaunchOutcome};
    use crate::waking::WaitsForRestToReplace;
    use meta_signal_flow::{Input as MetaInput, ParkedLaunchDisposition, ParkedLaunchRelease};

    let mut fixture = NexusFixture::new();
    let seat = ended_claude(&fixture);
    let calls = fixture.directory.path().join("herdr-calls.log");
    let at = address(Model::Sol);
    let mut profile = seat.profile;
    profile.launch_request_id = signal_flow::LaunchRequestId("release-lost-ordered".into());
    profile.flow_id_option = Some(signal_flow::FlowId(CLAUDE_SEAT.into()));
    let Outcome::Composed(composed) = fixture.nexus.perform(Operation::Compose(profile.clone()))
    else {
        panic!("ordered launch must compose");
    };
    fixture
        .nexus
        .store
        .order_replacement(OrderedReplacement {
            address: at.clone(),
            predecessor: Predecessor(CLAUDE_SEAT.into()),
            replacement_order: ReplacementOrder::Launch(Box::new(OrderedLaunch {
                launch_profile: profile.clone(),
                origin: Origin::Unbound,
                prompt_sha256: PromptSha256(composed.first_prompt_payload.prompt_sha256.0.clone()),
            })),
        })
        .unwrap();
    assert!(matches!(
        fixture
            .nexus
            .store
            .reserve_launch_attempt(&composed, Origin::Unbound),
        Ok(signal_flow::LaunchAttemptReservation::Reserved(_))
    ));

    // A separate address carries an unrelated ordered request and genuine
    // held custody; neither may be touched by this address's release.
    let unrelated_at = address(Model::Opus);
    let mut unrelated_profile = profile.clone();
    unrelated_profile.address = unrelated_at.clone();
    unrelated_profile.launch_request_id =
        signal_flow::LaunchRequestId("release-unrelated-order".into());
    let Outcome::Composed(unrelated_composed) = fixture
        .nexus
        .perform(Operation::Compose(unrelated_profile.clone()))
    else {
        panic!("unrelated launch must compose");
    };
    fixture
        .nexus
        .store
        .order_replacement(OrderedReplacement {
            address: unrelated_at.clone(),
            predecessor: Predecessor(CLAUDE_SEAT.into()),
            replacement_order: ReplacementOrder::Launch(Box::new(OrderedLaunch {
                launch_profile: unrelated_profile.clone(),
                origin: Origin::Unbound,
                prompt_sha256: PromptSha256(
                    unrelated_composed
                        .first_prompt_payload
                        .prompt_sha256
                        .0
                        .clone(),
                ),
            })),
        })
        .unwrap();
    assert!(matches!(
        fixture
            .nexus
            .store
            .reserve_launch_attempt(&unrelated_composed, Origin::Unbound),
        Ok(signal_flow::LaunchAttemptReservation::Reserved(_))
    ));

    let mut held_profile = unrelated_profile.clone();
    held_profile.launch_request_id = signal_flow::LaunchRequestId("release-held-custody".into());
    let Outcome::Composed(held_composed) = fixture
        .nexus
        .perform(Operation::Compose(held_profile.clone()))
    else {
        panic!("held launch must compose");
    };
    assert!(matches!(
        fixture
            .nexus
            .store
            .park_held_launch(crate::generated::operation::LaunchReservation {
                composed_launch: held_composed,
                origin: Origin::Unbound,
            })
            .unwrap(),
        signal_flow::LaunchAttemptReservation::Reserved(_)
    ));
    assert!(
        fixture
            .nexus
            .store
            .marked_held_launch(held_profile.launch_request_id.clone())
            .unwrap()
    );
    assert!(matches!(
        fixture
            .nexus
            .dispatch_meta(meta_signal_flow::Input::HoldPermaflow(at.clone())),
        meta_signal_flow::Output::PermaflowHeld(_)
    ));
    assert!(matches!(
        fixture
            .nexus
            .dispatch_meta(meta_signal_flow::Input::HoldPermaflow(unrelated_at.clone())),
        meta_signal_flow::Output::PermaflowHeld(_)
    ));
    fixture.nexus.store.seed_metaflow(metaflow(
        Model::Sol,
        State::Asleep,
        vec![CLAUDE_SEAT],
        vec![],
    ));
    fixture.nexus.store.seed_metaflow(metaflow(
        Model::Opus,
        State::Asleep,
        vec![CLAUDE_SEAT],
        vec![],
    ));
    fixture.restarted();
    fixture.nexus.recover_ordered_replacements();
    assert!(
        fixture
            .nexus
            .store
            .ordered_replacement(&at)
            .unwrap()
            .is_some()
    );
    assert!(fixture.nexus.store.permaflow_held(at.clone()).unwrap());
    let response = fixture
        .nexus
        .dispatch_meta(MetaInput::ReleaseParkedLaunches(ParkedLaunchRelease {
            address: at.clone(),
            parked_launch_disposition: ParkedLaunchDisposition::Start,
            launch_request_id_vector: vec![profile.launch_request_id.clone()],
        }));
    assert!(matches!(
        response,
        meta_signal_flow::Output::ParkedLaunchesReleased(_)
    ));
    assert!(
        fixture
            .nexus
            .store
            .ordered_replacement(&at)
            .unwrap()
            .is_none()
    );
    assert!(
        fixture
            .nexus
            .store
            .launch_attempt(&profile.launch_request_id.0)
            .unwrap()
            .is_some()
    );
    assert_eq!(
        fixture
            .nexus
            .store
            .launch_outcome(&profile.launch_request_id.0)
            .unwrap(),
        Some(crate::store::LaunchOutcome::StartRejected(
            signal_flow::StartRejection::StartRequired
        )),
    );
    assert_eq!(
        fixture
            .nexus
            .store
            .ordered_replacement(&unrelated_at)
            .unwrap()
            .as_ref()
            .and_then(|order| order.ordered_launch())
            .map(|launch| &launch.launch_profile.launch_request_id),
        Some(&unrelated_profile.launch_request_id)
    );
    assert!(
        fixture
            .nexus
            .store
            .launch_attempt(&unrelated_profile.launch_request_id.0)
            .unwrap()
            .is_some()
    );
    assert!(
        fixture
            .nexus
            .store
            .marked_held_launch(held_profile.launch_request_id)
            .unwrap()
    );
    assert!(
        fixture
            .nexus
            .store
            .launch_outcome("release-held-custody")
            .unwrap()
            .is_none()
    );
    assert_no_successor_native_calls(&calls);
}

#[test]
fn release_start_reconciles_exact_ended_awake_order_without_inferring_unknown_loss() {
    use crate::Dispatches;
    use crate::generated::memory::{OrderedLaunch, OrderedReplacement, Predecessor, PromptSha256};
    use crate::generated::overriding::RemembersOverrides;
    use crate::store::RecordsLaunchOutcome;
    use crate::store::current_seat::RecordsCurrentSeats;
    use crate::store::ordered_replacement::{OrdersReplacements, ReplacementOrder};
    use crate::waking::WaitsForRestToReplace;
    use meta_signal_flow::{Input as MetaInput, ParkedLaunchDisposition, ParkedLaunchRelease};

    for standing in [
        Some(crate::generated::memory::SeatStanding::Ended),
        Some(crate::generated::memory::SeatStanding::Alive(
            crate::generated::memory::SeatActivity::Working,
        )),
        None,
    ] {
        let mut fixture = NexusFixture::new();
        let seat = launched_claude_ended_by(&fixture, |_| true);
        let calls = fixture.directory.path().join("herdr-calls.log");
        let at = address(Model::Sol);
        fixture.nexus.store.seed_metaflow(metaflow(
            Model::Sol,
            State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into())),
            vec![],
            vec![],
        ));
        let mut profile = seat.profile;
        profile.launch_request_id = signal_flow::LaunchRequestId(format!(
            "release-ended-awake-{}",
            standing.clone().map_or("unknown", |value| match value {
                crate::generated::memory::SeatStanding::Ended => "ended",
                crate::generated::memory::SeatStanding::Alive(_) => "alive",
            })
        ));
        profile.flow_id_option = Some(signal_flow::FlowId(CLAUDE_SEAT.into()));
        let Outcome::Composed(composed) =
            fixture.nexus.perform(Operation::Compose(profile.clone()))
        else {
            panic!("ordered launch must compose");
        };
        let order = OrderedReplacement {
            address: at.clone(),
            predecessor: Predecessor(CLAUDE_SEAT.into()),
            replacement_order: ReplacementOrder::Launch(Box::new(OrderedLaunch {
                launch_profile: profile.clone(),
                origin: Origin::Unbound,
                prompt_sha256: PromptSha256(composed.first_prompt_payload.prompt_sha256.0.clone()),
            })),
        };
        fixture
            .nexus
            .store
            .order_replacement(order.clone())
            .unwrap();
        assert!(matches!(
            fixture
                .nexus
                .store
                .reserve_launch_attempt(&composed, Origin::Unbound),
            Ok(signal_flow::LaunchAttemptReservation::Reserved(_))
        ));
        if let Some(standing) = standing.clone() {
            fixture
                .nexus
                .store
                .record_observation(CLAUDE_SEAT, Some(standing))
                .unwrap();
        }
        match standing {
            Some(crate::generated::memory::SeatStanding::Ended) => assert!(matches!(
                fixture.nexus.store.seat_decision(CLAUDE_SEAT).unwrap(),
                crate::store::current_seat::SeatDecision::Observed(
                    crate::generated::memory::SeatStanding::Ended
                )
            )),
            Some(crate::generated::memory::SeatStanding::Alive(_)) => assert!(matches!(
                fixture.nexus.store.seat_decision(CLAUDE_SEAT).unwrap(),
                crate::store::current_seat::SeatDecision::Observed(
                    crate::generated::memory::SeatStanding::Alive(_)
                )
            )),
            None => assert!(matches!(
                fixture.nexus.store.seat_decision(CLAUDE_SEAT).unwrap(),
                crate::store::current_seat::SeatDecision::NoRecord
            )),
        }
        assert!(matches!(
            fixture
                .nexus
                .dispatch_meta(MetaInput::HoldPermaflow(at.clone())),
            meta_signal_flow::Output::PermaflowHeld(_)
        ));
        fixture.restarted();
        fixture.nexus.recover_ordered_replacements();
        assert!(fixture.nexus.store.permaflow_held(at.clone()).unwrap());
        assert_eq!(
            fixture.nexus.store.metaflow(&at).unwrap().unwrap().state,
            State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into()))
        );
        let response = fixture
            .nexus
            .dispatch_meta(MetaInput::ReleaseParkedLaunches(ParkedLaunchRelease {
                address: at.clone(),
                parked_launch_disposition: ParkedLaunchDisposition::Start,
                launch_request_id_vector: vec![profile.launch_request_id.clone()],
            }));
        assert!(matches!(
            response,
            meta_signal_flow::Output::ParkedLaunchesReleased(_)
        ));
        if matches!(
            standing,
            Some(crate::generated::memory::SeatStanding::Ended)
        ) {
            assert!(
                fixture
                    .nexus
                    .store
                    .ordered_replacement(&at)
                    .unwrap()
                    .is_none()
            );
            assert_eq!(
                fixture
                    .nexus
                    .store
                    .launch_outcome(&profile.launch_request_id.0)
                    .unwrap(),
                Some(crate::store::LaunchOutcome::StartRejected(
                    signal_flow::StartRejection::StartRequired
                ))
            );
        } else {
            assert_eq!(
                fixture.nexus.store.ordered_replacement(&at).unwrap(),
                Some(order)
            );
            assert!(
                fixture
                    .nexus
                    .store
                    .launch_outcome(&profile.launch_request_id.0)
                    .unwrap()
                    .is_none()
            );
        }
        assert_no_successor_native_calls(&calls);
    }
}

#[test]
fn release_start_reconciles_exact_order_when_seat_ends_during_resume() {
    use crate::Dispatches;
    use crate::generated::memory::{
        OrderedLaunch, OrderedReplacement, Predecessor, PromptSha256, SeatActivity, SeatStanding,
    };
    use crate::generated::overriding::RemembersOverrides;
    use crate::store::RecordsLaunchOutcome;
    use crate::store::current_seat::{RecordsCurrentSeats, SeatDecision};
    use crate::store::launch_reservation_owner::{ClaimAttemptPhase, TracksLaunchClaims};
    use crate::store::ordered_replacement::{OrdersReplacements, ReplacementOrder};
    use crate::test_faults::PausesReleaseNormalization;
    use meta_signal_flow::{Input as MetaInput, ParkedLaunchDisposition, ParkedLaunchRelease};
    use std::time::Duration;

    for begun in [false, true] {
        let fixture = NexusFixture::new();
        let seat = launched_claude_ended_by(&fixture, |_| true);
        let calls = fixture.directory.path().join("herdr-calls.log");
        let at = address(Model::Sol);
        fixture.nexus.store.seed_metaflow(metaflow(
            Model::Sol,
            State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into())),
            vec![],
            vec![],
        ));
        let mut profile = seat.profile;
        profile.launch_request_id =
            signal_flow::LaunchRequestId("release-ends-during-resume".into());
        profile.flow_id_option = Some(signal_flow::FlowId(CLAUDE_SEAT.into()));
        let Outcome::Composed(composed) =
            fixture.nexus.perform(Operation::Compose(profile.clone()))
        else {
            panic!("ordered launch must compose");
        };
        let order = OrderedReplacement {
            address: at.clone(),
            predecessor: Predecessor(CLAUDE_SEAT.into()),
            replacement_order: ReplacementOrder::Launch(Box::new(OrderedLaunch {
                launch_profile: profile.clone(),
                origin: Origin::Unbound,
                prompt_sha256: PromptSha256(composed.first_prompt_payload.prompt_sha256.0.clone()),
            })),
        };
        fixture
            .nexus
            .store
            .order_replacement(order.clone())
            .unwrap();
        assert!(matches!(
            fixture
                .nexus
                .store
                .reserve_launch_attempt(&composed, Origin::Unbound),
            Ok(signal_flow::LaunchAttemptReservation::Reserved(_))
        ));
        assert!(matches!(
            fixture
                .nexus
                .dispatch_meta(MetaInput::HoldPermaflow(at.clone())),
            meta_signal_flow::Output::PermaflowHeld(_)
        ));
        fixture
            .nexus
            .store
            .record_observation(
                CLAUDE_SEAT,
                Some(SeatStanding::Alive(SeatActivity::Working)),
            )
            .unwrap();
        let (reached, release) = fixture.nexus.store.faults.hold_release_normalization();
        let response = std::thread::scope(|scope| {
            let task = scope.spawn(|| {
                fixture
                    .nexus
                    .dispatch_meta(MetaInput::ReleaseParkedLaunches(ParkedLaunchRelease {
                        address: at.clone(),
                        parked_launch_disposition: ParkedLaunchDisposition::Start,
                        launch_request_id_vector: vec![profile.launch_request_id.clone()],
                    }))
            });
            reached
                .recv_timeout(Duration::from_secs(5))
                .expect("release paused before seat normalization");
            assert!(!fixture.nexus.store.permaflow_held(at.clone()).unwrap());
            assert!(matches!(
                fixture.nexus.store.seat_decision(CLAUDE_SEAT).unwrap(),
                SeatDecision::Observed(SeatStanding::Alive(SeatActivity::Working))
            ));
            if begun {
                fixture
                    .nexus
                    .store
                    .begin_launch_claim(
                        &profile.launch_request_id,
                        &signal_flow::NativeSessionId("live-ordered-session".into()),
                        "/tmp/live-ordered-root",
                    )
                    .unwrap();
            }
            fixture
                .nexus
                .store
                .record_observation(CLAUDE_SEAT, Some(SeatStanding::Ended))
                .unwrap();
            release.send(()).unwrap();
            task.join().unwrap()
        });
        assert!(matches!(
            response,
            meta_signal_flow::Output::ParkedLaunchesReleased(_)
        ));
        assert_eq!(
            fixture.nexus.store.metaflow(&at).unwrap().unwrap().state,
            State::Asleep
        );
        if begun {
            assert_eq!(
                fixture.nexus.store.ordered_replacement(&at).unwrap(),
                Some(order)
            );
            assert_eq!(
                fixture
                    .nexus
                    .store
                    .launch_claim(&profile.launch_request_id)
                    .unwrap()
                    .unwrap()
                    .phase,
                ClaimAttemptPhase::Begun
            );
            assert!(
                fixture
                    .nexus
                    .store
                    .launch_outcome(&profile.launch_request_id.0)
                    .unwrap()
                    .is_none()
            );
        } else {
            assert!(
                fixture
                    .nexus
                    .store
                    .ordered_replacement(&at)
                    .unwrap()
                    .is_none()
            );
            assert_eq!(
                fixture
                    .nexus
                    .store
                    .launch_outcome(&profile.launch_request_id.0)
                    .unwrap(),
                Some(crate::store::LaunchOutcome::StartRejected(
                    signal_flow::StartRejection::StartRequired
                ))
            );
        }
        assert_no_successor_native_calls(&calls);
    }
}

#[test]
fn owed_decision_retires_only_untouched_order_after_exact_predecessor_loss() {
    use crate::generated::memory::{OrderedLaunch, OrderedReplacement, Predecessor, PromptSha256};
    use crate::generated::overriding::ParksHeldLaunches;
    use crate::store::RecordsLaunchOutcome;
    use crate::store::launch_reservation_owner::{ClaimAttemptPhase, TracksLaunchClaims};
    use crate::store::ordered_replacement::{OrdersReplacements, ReplacementOrder};
    use crate::store::overriding::DecidesParkedLaunches;
    use crate::store::queue_delivery::AccountsQueueDelivery;
    use crate::store::successor::{OwesSuccessors, SuccessionCause, SuccessorIntent};
    use crate::store::unbegun_launch::TracksUnbegunLaunches;
    use crate::test_faults::PausesOwedReconciliation;
    use crate::waking::WakesInParts;
    use std::time::Duration;

    for custody in [
        "untouched",
        "already-asleep",
        "held",
        "begun",
        "foreign-past",
    ] {
        let fixture = NexusFixture::new();
        let seat = launched_claude_ended_by(&fixture, |_| true);
        let calls = fixture.directory.path().join("herdr-calls.log");
        let at = address(Model::Sol);
        let before = metaflow(
            Model::Sol,
            match custody {
                "already-asleep" | "foreign-past" => State::Asleep,
                _ => State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into())),
            },
            match custody {
                "already-asleep" => vec![CLAUDE_SEAT],
                "foreign-past" => vec!["different-predecessor"],
                _ => vec![],
            },
            vec![Request::Order("owed pending work".into())],
        );
        let queued = before.queue.0[0].delivery_id;
        fixture.nexus.store.seed_metaflow(before.clone());
        let mut profile = seat.profile;
        profile.launch_request_id = signal_flow::LaunchRequestId("owed-ended-order".into());
        profile.flow_id_option = Some(signal_flow::FlowId(CLAUDE_SEAT.into()));
        let Outcome::Composed(composed) =
            fixture.nexus.perform(Operation::Compose(profile.clone()))
        else {
            panic!("owed launch must compose");
        };
        let order = OrderedReplacement {
            address: at.clone(),
            predecessor: Predecessor(CLAUDE_SEAT.into()),
            replacement_order: ReplacementOrder::Launch(Box::new(OrderedLaunch {
                launch_profile: profile.clone(),
                origin: Origin::Unbound,
                prompt_sha256: PromptSha256(composed.first_prompt_payload.prompt_sha256.0.clone()),
            })),
        };
        fixture
            .nexus
            .store
            .order_replacement(order.clone())
            .unwrap();
        let reserved = if custody == "held" {
            fixture
                .nexus
                .store
                .park_held_launch(crate::generated::operation::LaunchReservation {
                    composed_launch: composed,
                    origin: Origin::Unbound,
                })
        } else {
            fixture
                .nexus
                .store
                .reserve_launch_attempt(&composed, Origin::Unbound)
        };
        assert!(matches!(
            reserved,
            Ok(signal_flow::LaunchAttemptReservation::Reserved(_))
        ));
        let intent = SuccessorIntent {
            address: at.clone(),
            predecessor: Predecessor(CLAUDE_SEAT.into()),
            succession_cause: SuccessionCause::Replace,
            launch_request_id: profile.launch_request_id.clone(),
        };
        fixture.nexus.store.owe_successor(intent.clone()).unwrap();
        let foreign = address(Model::Opus);
        let foreign_intent = SuccessorIntent {
            address: foreign.clone(),
            predecessor: Predecessor("foreign-predecessor".into()),
            succession_cause: SuccessionCause::Replace,
            launch_request_id: signal_flow::LaunchRequestId("foreign-owed".into()),
        };
        fixture.nexus.store.seed_metaflow(metaflow(
            Model::Opus,
            State::Asleep,
            vec![],
            vec![Request::Order("foreign pending".into())],
        ));
        fixture
            .nexus
            .store
            .owe_successor(foreign_intent.clone())
            .unwrap();
        fixture
            .nexus
            .store
            .record_observation(
                CLAUDE_SEAT,
                Some(crate::generated::memory::SeatStanding::Alive(
                    crate::generated::memory::SeatActivity::Working,
                )),
            )
            .unwrap();
        assert!(matches!(
            fixture.nexus.store.seat_decision(CLAUDE_SEAT).unwrap(),
            crate::store::current_seat::SeatDecision::Observed(
                crate::generated::memory::SeatStanding::Alive(_)
            )
        ));
        if custody == "begun" {
            fixture
                .nexus
                .store
                .begin_launch_claim(
                    &profile.launch_request_id,
                    &signal_flow::NativeSessionId("owed-begun".into()),
                    "/tmp",
                )
                .unwrap();
        }
        let (reached, release) = fixture.nexus.store.faults.hold_owed_reconciliation();
        std::thread::scope(|scope| {
            let run = scope.spawn(|| fixture.nexus.take_up_owed(intent.clone()));
            reached
                .recv_timeout(Duration::from_secs(5))
                .expect("owed decision paused after intent admission");
            if custody != "foreign-past" {
                fixture
                    .nexus
                    .store
                    .record_observation(
                        CLAUDE_SEAT,
                        Some(crate::generated::memory::SeatStanding::Ended),
                    )
                    .unwrap();
            }
            release.send(()).unwrap();
            assert!(matches!(run.join().unwrap(), AtStop::Idle));
        });
        let after = fixture.nexus.store.metaflow(&at).unwrap().unwrap();
        if matches!(custody, "untouched" | "already-asleep") {
            assert_eq!(after.state, State::Asleep);
            assert!(after.queue.0.is_empty(), "owed queue was not rejected");
            assert_eq!(
                fixture
                    .nexus
                    .store
                    .queue_request_state(&queued.record_key())
                    .unwrap(),
                Some(crate::generated::memory::RequestState::Parked)
            );
            assert!(
                fixture
                    .nexus
                    .store
                    .ordered_replacement(&at)
                    .unwrap()
                    .is_none()
            );
            assert_eq!(
                fixture
                    .nexus
                    .store
                    .launch_outcome(&profile.launch_request_id.0)
                    .unwrap(),
                Some(crate::store::LaunchOutcome::StartRejected(
                    signal_flow::StartRejection::StartRequired
                ))
            );
            assert!(fixture.nexus.store.successor_intent(&at).unwrap().is_none());
            assert!(
                !fixture
                    .nexus
                    .store
                    .start_permitted(&profile.launch_request_id)
                    .unwrap()
            );
            assert!(
                fixture
                    .nexus
                    .store
                    .unbegun_launch(&profile.launch_request_id)
                    .unwrap()
                    .is_none()
            );
        } else {
            assert_eq!(after, before);
            assert_eq!(
                fixture.nexus.store.ordered_replacement(&at).unwrap(),
                Some(order)
            );
            assert_eq!(
                fixture.nexus.store.successor_intent(&at).unwrap(),
                Some(intent)
            );
            assert!(
                fixture
                    .nexus
                    .store
                    .launch_outcome(&profile.launch_request_id.0)
                    .unwrap()
                    .is_none()
            );
            if custody == "held" {
                assert!(
                    fixture
                        .nexus
                        .store
                        .marked_held_launch(profile.launch_request_id.clone())
                        .unwrap()
                );
            }
            if custody == "begun" {
                assert_eq!(
                    fixture
                        .nexus
                        .store
                        .launch_claim(&profile.launch_request_id)
                        .unwrap()
                        .unwrap()
                        .phase,
                    ClaimAttemptPhase::Begun,
                );
            }
        }
        assert_eq!(
            fixture.nexus.store.successor_intent(&foreign).unwrap(),
            Some(foreign_intent)
        );
        assert_eq!(
            fixture
                .nexus
                .store
                .metaflow(&foreign)
                .unwrap()
                .unwrap()
                .queue
                .0
                .len(),
            1
        );
        assert_no_successor_native_calls(&calls);
    }
}

#[test]
fn release_start_disposes_only_proved_down_ordered_queue_entries() {
    for in_flight in [true, false] {
        retired_order_disposes_its_accepted_queue(false, in_flight);
    }
}

#[test]
fn boot_resume_disposes_only_proved_down_ordered_queue_entries() {
    for in_flight in [true, false] {
        retired_order_disposes_its_accepted_queue(true, in_flight);
    }
}

fn retired_order_disposes_its_accepted_queue(boot: bool, in_flight: bool) {
    use crate::Dispatches;
    use crate::generated::memory::{
        OrderedLaunch, OrderedReplacement, Predecessor, PromptSha256, RequestState, SeatStanding,
    };
    use crate::observe_sends::SendSelection;
    use crate::store::RecordsLaunchOutcome;
    use crate::store::down::RecordsDown;
    use crate::store::metaflow::SleepsMetaflows;
    use crate::store::ordered_replacement::{OrdersReplacements, ReplacementOrder};
    use crate::store::queue_delivery::AccountsQueueDelivery;
    use crate::store::successor::{OwesSuccessors, SuccessionCause, SuccessorIntent};
    use crate::waking::{PermitsAutomaticSuccessors, WakesInParts};
    use crate::{CarriesSignalFrames, ServesConnection};
    use meta_signal_flow::{Input as MetaInput, ParkedLaunchDisposition, ParkedLaunchRelease};
    use signal_flow::{DeliveryState, Output, PrivateSendResponse, Refusal};
    use std::os::unix::net::UnixStream;
    use std::time::Duration;

    let mut fixture = NexusFixture::new();
    let seat = launched_claude_ended_by(&fixture, |_| true);
    configure_secondary_model(&fixture, "claude-fixture");
    let calls = fixture.directory.path().join("herdr-calls.log");
    let at = address(Model::Sol);
    let predecessor = flow_ethos::FlowId(CLAUDE_SEAT.into());
    fixture.nexus.store.seed_metaflow(metaflow(
        Model::Sol,
        State::Awake(predecessor.clone()),
        vec![],
        vec![],
    ));
    let mut profile = seat.profile;
    profile.launch_request_id = signal_flow::LaunchRequestId("retired-order-real-queue".into());
    profile.flow_id_option = Some(predecessor.clone());
    let Outcome::Composed(composed) = fixture.nexus.perform(Operation::Compose(profile.clone()))
    else {
        panic!("ordered launch must compose");
    };
    let order = OrderedReplacement {
        address: at.clone(),
        predecessor: Predecessor(predecessor.0.clone()),
        replacement_order: ReplacementOrder::Launch(Box::new(OrderedLaunch {
            launch_profile: profile.clone(),
            origin: Origin::Unbound,
            prompt_sha256: PromptSha256(composed.first_prompt_payload.prompt_sha256.0.clone()),
        })),
    };
    let intent = SuccessorIntent {
        address: at.clone(),
        predecessor: order.predecessor.clone(),
        succession_cause: SuccessionCause::Replace,
        launch_request_id: profile.launch_request_id.clone(),
    };
    fixture
        .nexus
        .store
        .order_replacement(order.clone())
        .unwrap();
    fixture.nexus.store.owe_successor(intent.clone()).unwrap();
    assert!(matches!(
        fixture
            .nexus
            .store
            .reserve_launch_attempt(&composed, Origin::Unbound),
        Ok(signal_flow::LaunchAttemptReservation::Reserved(_))
    ));

    let accept = |sender: &Address, body: &str| {
        let PrivateSendResponse::SendAccepted(accepted) = fixture
            .nexus
            .store
            .accept_logical_delivery(
                &at,
                SentBy::Sender(sender.clone()),
                Delivery::Queue,
                Message::Soft(Request::Order(body.into())),
                None,
            )
            .unwrap()
        else {
            panic!("delivery must be accepted");
        };
        accepted
    };
    let first_sender = address(Model::Opus);
    let second_sender = address(Model::Terra);
    let first = accept(
        &first_sender,
        "first may already be in the predecessor's pane",
    );
    let second = accept(
        &second_sender,
        "second never reached the predecessor's pane",
    );
    assert_ne!(first.delivery_id, second.delivery_id);
    if boot {
        if !in_flight {
            fixture
                .nexus
                .store
                .record_observation(&predecessor.0, Some(SeatStanding::Ended))
                .unwrap();
        }
        fixture.restarted();
        assert_eq!(
            fixture.nexus.store.ordered_replacement(&at).unwrap(),
            Some(order)
        );
        assert_eq!(
            fixture.nexus.store.successor_intent(&at).unwrap(),
            Some(intent.clone())
        );
    } else {
        assert!(matches!(
            fixture
                .nexus
                .dispatch_meta(MetaInput::HoldPermaflow(at.clone())),
            meta_signal_flow::Output::PermaflowHeld(_)
        ));
    }
    let store = &fixture.nexus.store;
    let queued = store.metaflow(&at).unwrap().unwrap().queue.0;
    assert_eq!(
        queued.iter().map(|q| &q.delivery_id).collect::<Vec<_>>(),
        [&first.delivery_id, &second.delivery_id]
    );
    if in_flight {
        // Crash-open itself already accounts for pre-open InFlight writes.
        // In the cold fixture, make this cut after reopening but before the
        // real recover_wakes pass; the accepted rows and intent were durable.
        assert!(
            store
                .begin_queue_write(&at, &predecessor.0, &queued[..1])
                .unwrap()
        );
        assert_eq!(
            store
                .queue_request_state(&first.delivery_id.record_key())
                .unwrap(),
            Some(RequestState::InFlight)
        );
    }
    let first_before = store
        .logical_delivery_snapshot(&first.delivery_id)
        .unwrap()
        .unwrap();
    // A write begun may already have placed the text: its record reads
    // Attempting, never Queued.
    assert_eq!(
        first_before.delivery_state,
        if in_flight {
            DeliveryState::Attempting
        } else {
            DeliveryState::Queued
        }
    );
    if !boot || in_flight {
        store
            .record_observation(&predecessor.0, Some(SeatStanding::Ended))
            .unwrap();
    }
    assert!(matches!(
        store.seat_decision(&predecessor.0).unwrap(),
        crate::store::current_seat::SeatDecision::Observed(SeatStanding::Ended)
    ));
    assert_eq!(
        store.metaflow(&at).unwrap().unwrap().state,
        State::Awake(predecessor.clone())
    );

    if boot {
        // Exercise the non-Awake recovery branch directly, with exact
        // predecessor history and no change to either accepted entry.
        assert!(store.sleep_metaflow(&at, &predecessor.0).unwrap());
        assert_eq!(store.metaflow(&at).unwrap().unwrap().state, State::Asleep);
        fixture.nexus.recover_wakes();
    } else {
        assert!(matches!(
            fixture
                .nexus
                .dispatch_meta(MetaInput::ReleaseParkedLaunches(ParkedLaunchRelease {
                    address: at.clone(),
                    parked_launch_disposition: ParkedLaunchDisposition::Start,
                    launch_request_id_vector: vec![profile.launch_request_id.clone()],
                })),
            meta_signal_flow::Output::ParkedLaunchesReleased(_)
        ));
    }

    let after = store.metaflow(&at).unwrap().unwrap();
    assert_eq!(after.state, State::Asleep);
    assert_eq!(after.past.0.last(), Some(&predecessor));
    assert!(store.ordered_replacement(&at).unwrap().is_none());
    assert_eq!(
        store.launch_outcome(&profile.launch_request_id.0).unwrap(),
        Some(crate::store::LaunchOutcome::StartRejected(
            signal_flow::StartRejection::StartRequired
        ))
    );
    let second_after = store
        .logical_delivery_snapshot(&second.delivery_id)
        .unwrap()
        .unwrap();
    assert_eq!(second_after.request_id, second.request_id);
    assert_eq!(second_after.sent_by, SentBy::Sender(second_sender.clone()));
    assert_eq!(
        second_after.delivery_state,
        DeliveryState::Failed(Refusal::Asleep)
    );
    assert_eq!(
        store
            .queue_request_state(&second.delivery_id.record_key())
            .unwrap(),
        Some(RequestState::Parked)
    );

    let (peer, mut observer) = UnixStream::pair().unwrap();
    observer
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let (opened, failed) = std::thread::scope(|scope| {
        let nexus = &fixture.nexus;
        let cursor = second.delivery_id.0;
        let server = scope.spawn(move || {
            crate::Connection {
                peer,
                process: None,
                entrance: crate::SignalEntrance::Direct,
            }
            .serve_sends(
                nexus,
                &SendSelection::Sent(SentBy::Sender(second_sender)),
                Some(cursor),
            )
        });
        let opened = observer.read_response();
        let failed = observer.read_response();
        drop(observer);
        let _ = server.join().unwrap();
        (opened.unwrap(), failed.unwrap())
    });
    assert!(matches!(opened, Output::SendsObserved(_)), "{opened:?}");
    assert_eq!(
        failed,
        Output::Failed(signal_flow::VisibleSendFailure::Admitted(
            signal_flow::VisibleSendFailure_Admitted_Data {
                request_id: second.request_id,
                visible_send_failure_reason:
                    signal_flow::VisibleSendFailureReason::RecipientUnavailable(at.clone()),
            },
        ))
    );

    let rival = signal_flow::LaunchRequestId("different-start".into());
    if in_flight {
        assert_eq!(&after.queue.0, &queued[..1]);
        assert_eq!(
            store
                .queue_request_state(&first.delivery_id.record_key())
                .unwrap(),
            Some(RequestState::InFlight)
        );
        assert_eq!(
            store.logical_delivery_snapshot(&first.delivery_id).unwrap(),
            Some(first_before)
        );
        assert_eq!(store.successor_intent(&at).unwrap(), Some(intent.clone()));
        assert!(fixture.nexus.unresolved_successor(&at, &rival).unwrap());
        assert!(
            fixture
                .nexus
                .unresolved_successor(&at, &intent.launch_request_id)
                .unwrap()
        );

        // Public Start cannot claim this address while the possible write
        // and its exact successor still own the queue.
        assert!(store.down(&at).unwrap().is_none());
        assert_eq!(
            fixture
                .nexus
                .dispatch(signal_flow::Input::Start(at.clone())),
            Output::StartRejected(signal_flow::StartRejection::AddressAwake)
        );
        assert!(store.down(&at).unwrap().is_none());

        // Accounting for the possible write is an independent terminal
        // disposition. Only then is it safe to unlink the exact intent.
        assert!(
            store
                .finish_queue_write(
                    &at,
                    &predecessor.0,
                    &queued[..1],
                    Some(DeliveryState::Uncertain),
                )
                .unwrap()
        );
        assert!(matches!(fixture.nexus.take_up_owed(intent), AtStop::Idle));
        assert_eq!(
            store
                .logical_delivery_snapshot(&first.delivery_id)
                .unwrap()
                .unwrap()
                .delivery_state,
            DeliveryState::Uncertain
        );
    } else {
        assert!(after.queue.0.is_empty());
        assert_eq!(
            store
                .logical_delivery_snapshot(&first.delivery_id)
                .unwrap()
                .unwrap()
                .delivery_state,
            DeliveryState::Failed(Refusal::Asleep)
        );
    }
    assert!(store.successor_intent(&at).unwrap().is_none());
    assert!(!fixture.nexus.unresolved_successor(&at, &rival).unwrap());
    assert_no_successor_native_calls(&calls);
}
