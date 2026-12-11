//! Offline recovery of the actual implicit Start and its durable pane receipt.

use super::NexusFixture;
use super::waking::{
    FreshWorld, ReadsFreshWorld, WakesFreshClaude, address, maintain, maintain_without_prompt,
    metaflow,
};
use crate::fixture_executable::{FixtureExecutable, InstallsScript};
use crate::generated::operation::{LaunchReservation, Operation, Outcome, Reserved_Data};
use crate::generated::starter::CarriesFlowId;
use crate::herdr::launch::ChecksComposedLaunch;
use crate::launching::ReconcilesInterruptedLaunches;
use crate::performing::Performs;
use crate::sending::LaunchesDeclared;
use crate::store::down::{DownPhase, ImplicitStartAdmission, ReadsRefusedClaudePanes, RecordsDown};
use crate::store::launch_reservation_owner::{ClaimAttemptPhase, TracksLaunchClaims};
use crate::store::logical_delivery::RecordsLogicalDeliveries;
use crate::store::metaflow::{SeedsMetaflow, SleepsMetaflows};
use crate::store::successor::OwesSuccessors;
use crate::store::{
    LaunchOutcome, ReadsCreatedLaunchPane, ReadsFlowRows, ReadsLaunchAttempt,
    RecordsCreatedLaunchPane, RecordsLaunchOutcome, RecordsNativeLaunchIntent,
};
use crate::waking::SleepsAndWakesSeats;
use crate::{Dispatches, DispatchesSerially};
use flow_ethos::{Delivery, State};
use signal_flow::{
    DeliveryId, DeliveryState, Faculty, HarnessKind, HerdrAgentName, HerdrPaneBinding, HerdrPaneId,
    HerdrTerminalId, HerdrWorkspaceId, Input, InstructionPrompt, LaunchAttemptReservation,
    LaunchRequest, LaunchRequestId, Message, Model, NativeLaunchIntent, Origin, Output,
    PrivateSendResponse, RefreshRejection, Remembering, RememberingDepth, ReplaceRejection,
    Request, SentBy, StartRejection,
};
use std::fs;

#[derive(Clone, Copy)]
enum Snapshot {
    Bare,
    Absent,
    Incomplete,
}

struct CrashFoundStart {
    fixture: NexusFixture,
    world: FreshWorld,
    address: Faculty,
    request: LaunchRequestId,
    queued: DeliveryId,
    pane: HerdrPaneBinding,
}

impl CrashFoundStart {
    fn new(snapshot: Snapshot, spawn_requested: bool) -> Self {
        let mut fixture = NexusFixture::new();
        let world = fixture.fresh_claude_world();
        let address = address(Model::Sol);
        maintain(&fixture, address.clone(), Model::Sol);
        fixture
            .nexus
            .store
            .seed_metaflow(metaflow(Model::Sol, State::Asleep, vec![], vec![]));
        let PrivateSendResponse::SendAccepted(delivery) = fixture
            .nexus
            .store
            .accept_logical_delivery(
                &address,
                SentBy::Sender(super::waking::address(Model::Opus)),
                Delivery::Queue,
                Message::Soft(Request::Notice(
                    "the exact Start owns this admission".into(),
                )),
                None,
            )
            .unwrap()
        else {
            panic!("fixture delivery must be admitted");
        };
        let (mut profile, predecessor) = fixture
            .nexus
            .declared_profile(
                LaunchRequest {
                    faculty: address.clone(),
                    remembering: Remembering::Predecessors(RememberingDepth(0)),
                    instruction_prompt: InstructionPrompt(String::new()),
                },
                false,
            )
            .unwrap();
        assert!(predecessor.is_none());
        profile.prompt_modules.0.clear();
        profile.instruction_prompt.0.clear();
        let request = profile.launch_request_id.clone();
        assert_eq!(
            fixture
                .nexus
                .store
                .begin_implicit_down_start(&address, &request, None, String::new())
                .unwrap(),
            ImplicitStartAdmission::Started
        );
        let composed = fixture.nexus.perform(Operation::Compose(profile));
        let Outcome::Composed(composed) = composed else {
            panic!("fixture Start did not compose: {composed:?}");
        };
        assert_eq!(composed.harness_kind, HarnessKind::Claude);
        let reserved = fixture.nexus.perform(Operation::Reserve(LaunchReservation {
            composed_launch: composed.clone(),
            origin: Origin::Unbound,
        }));
        let Outcome::Reserved(Reserved_Data {
            launch_attempt_reservation: LaunchAttemptReservation::Reserved(_),
            flow_id_option: Some(alias),
        }) = reserved
        else {
            panic!("fixture Start did not reserve its Claude identity: {reserved:?}");
        };
        let composed = composed.carrying_flow_id(&alias.0);
        assert!(
            fixture
                .nexus
                .store
                .record_native_launch_intent(NativeLaunchIntent {
                    launch_request_id: request.clone(),
                    prompt_sha256: composed.first_prompt_payload.prompt_sha256.clone(),
                    harness_kind: composed.harness_kind.clone(),
                    model_name: composed.launch_profile.model_name.clone(),
                    effort: composed.launch_profile.effort.clone(),
                    system_prompt_sha256: composed.system_prompt.system_prompt_sha256.clone(),
                    prompt_sha256_vector: composed.part_hashes(),
                })
                .unwrap()
        );
        // The synthetic Open already returned these IDs before the crash;
        // no workspace create or harness start is performed by fixture setup.
        let pane = HerdrPaneBinding {
            launch_request_id: request.clone(),
            herdr_session_name: composed.launch_profile.herdr_session_name.clone(),
            herdr_agent_name: HerdrAgentName(composed.launch_agent_name()),
            herdr_workspace_id: HerdrWorkspaceId("w7".into()),
            herdr_pane_id: HerdrPaneId("w7:p1".into()),
            herdr_terminal_id: HerdrTerminalId("term-fresh".into()),
        };
        assert!(
            fixture
                .nexus
                .store
                .record_created_launch_pane(pane.clone())
                .unwrap()
        );
        if spawn_requested {
            // A crash after this one-shot write may have submitted Spawn
            // even though no harness is visible in the later inventory.
            assert_eq!(
                fixture
                    .nexus
                    .store
                    .request_harness_start(&request.0)
                    .unwrap(),
                Some(pane.clone())
            );
        }
        fs::write(world.state.join("workspace"), "7").unwrap();
        if !matches!(snapshot, Snapshot::Incomplete) {
            fs::write(world.state.join("bare-inventory-full"), "").unwrap();
        }
        if matches!(snapshot, Snapshot::Absent) {
            fs::write(world.state.join("closed-7"), "").unwrap();
        }

        // The stock fake has a complete strict snapshot for the pre-Spawn
        // probe. After agent start restore its ordinary live-agent roster so
        // the real Register/Title/Confirm tail sees the started agent.
        let base = world.state.join("herdr-base");
        fs::rename(&fixture.snapshot_program, &base).unwrap();
        FixtureExecutable {
            path: fixture.snapshot_program.clone(),
        }
        .install(&format!(
            "#!/bin/sh\ncase \"$*\" in *'agent start'*) rm -f '{}/bare-inventory-full';; esac\nexec '{}' \"$@\"\n",
            world.state.display(),
            base.display()
        ));
        fixture.restarted();
        fs::write(world.state.join("calls"), "").unwrap();
        let crash = Self {
            fixture,
            world,
            address,
            request,
            queued: delivery.delivery_id,
            pane,
        };
        crash.assert_fenced();
        crash
    }

    fn assert_fenced(&self) {
        let store = &self.fixture.nexus.store;
        assert!(
            store
                .implicit_down_start(&self.address, &self.request)
                .unwrap()
        );
        assert_eq!(
            store.down(&self.address).unwrap().unwrap().phase,
            DownPhase::Starting(self.request.clone())
        );
        assert_eq!(
            store.metaflow(&self.address).unwrap().unwrap().queue.0[0].delivery_id,
            self.queued
        );
        assert_eq!(
            store
                .logical_delivery_snapshot(&self.queued)
                .unwrap()
                .unwrap()
                .delivery_state,
            DeliveryState::Queued
        );
        assert!(store.launch_outcome(&self.request.0).unwrap().is_none());
    }

    fn native_calls(&self, command: &str) -> usize {
        self.world
            .calls()
            .lines()
            .filter(|line| line.contains(command))
            .count()
    }

    fn start_replay(&self) -> Output {
        self.fixture
            .nexus
            .dispatch(Input::Start(self.address.clone()))
    }
}

#[test]
fn implicit_start_recovery_adopts_exact_bare_pane_without_opening_another() {
    let crash = CrashFoundStart::new(Snapshot::Bare, false);
    crash.fixture.nexus.reconcile_interrupted_launches();
    let store = &crash.fixture.nexus.store;
    assert!(
        store.down(&crash.address).unwrap().is_none(),
        "{}",
        crash.world.calls()
    );
    assert_eq!(crash.native_calls("workspace create"), 0);
    assert_eq!(crash.world.claude_starts(), 1);
    let attempt = store.launch_attempt(&crash.request.0).unwrap().unwrap();
    assert!(matches!(
        store.launch_outcome(&crash.request.0).unwrap(),
        Some(LaunchOutcome::Started(_))
    ));
    assert_eq!(
        attempt
            .native_launch_binding_option
            .unwrap()
            .herdr_pane_binding,
        crash.pane
    );
}

#[test]
fn implicit_start_recovery_proven_absence_reopens_same_request_once() {
    let crash = CrashFoundStart::new(Snapshot::Absent, false);
    let response = crash.start_replay();
    assert!(
        matches!(response, Output::StartedDry(_)),
        "{response:?}; {}",
        crash.world.calls()
    );
    let store = &crash.fixture.nexus.store;
    assert!(store.down(&crash.address).unwrap().is_none());
    let new = store
        .recorded_launch_pane(&crash.request.0)
        .unwrap()
        .unwrap();
    assert_eq!(new.launch_request_id, crash.request);
    assert_eq!(new.herdr_pane_id.0, "w8:p1");
    assert_eq!(new.herdr_terminal_id.0, "term-fresh-8");
    assert_eq!(crash.native_calls("workspace create"), 1);
    assert_eq!(crash.world.claude_starts(), 1);
    crash.fixture.nexus.reconcile_interrupted_launches();
    assert_eq!(crash.native_calls("workspace create"), 1);
    assert_eq!(crash.world.claude_starts(), 1);
}

#[test]
fn implicit_start_recovery_incomplete_snapshot_keeps_exact_pane_and_queue() {
    let crash = CrashFoundStart::new(Snapshot::Incomplete, false);
    assert!(
        matches!(crash.start_replay(), Output::LaunchPending(attempt)
        if attempt.launch_request_id == crash.request)
    );
    crash.assert_fenced();
    let store = &crash.fixture.nexus.store;
    assert_eq!(
        store.recorded_launch_pane(&crash.request.0).unwrap(),
        Some(crash.pane.clone())
    );
    assert!(crash.native_calls("api snapshot") > 0);
    assert_eq!(crash.native_calls("workspace create"), 0);
    assert_eq!(crash.native_calls("agent start"), 0);
}

#[test]
fn implicit_start_recovery_issued_spawn_cannot_retry_on_pane_absence() {
    let crash = CrashFoundStart::new(Snapshot::Absent, true);
    assert!(
        matches!(crash.start_replay(), Output::LaunchPending(attempt)
        if attempt.launch_request_id == crash.request)
    );
    crash.assert_fenced();
    assert_eq!(
        crash
            .fixture
            .nexus
            .store
            .recoverable_launch_pane(&crash.request.0)
            .unwrap(),
        Some(crash.pane.clone())
    );
    assert!(crash.native_calls("api snapshot") > 0);
    assert_eq!(crash.native_calls("workspace create"), 0);
    assert_eq!(crash.native_calls("agent start"), 0);
}

/// A Claude implicit Start that Herdr refused `agent_not_ready`, as it does
/// at the workspace-trust prompt, while its pane still shows the agent.
struct TrustPromptStart {
    fixture: NexusFixture,
    world: FreshWorld,
    address: Faculty,
    request: LaunchRequestId,
    refused: Output,
}

impl TrustPromptStart {
    fn snapshot(panes: Vec<serde_json::Value>, agents: Vec<serde_json::Value>) -> String {
        use serde_json::json;
        let rect = json!({"x":0,"y":0,"width":80,"height":24});
        let (mut workspaces, mut tabs, mut layouts) = (Vec::new(), Vec::new(), Vec::new());
        for (index, pane) in panes.iter().enumerate() {
            let (workspace, tab, id) = (&pane["workspace_id"], &pane["tab_id"], &pane["pane_id"]);
            let (focused, status) = (&pane["focused"], &pane["agent_status"]);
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
        let focus = panes.last().unwrap().clone();
        json!({
            "id":"cli:api:snapshot",
            "result":{"type":"session_snapshot","snapshot":{
                "focused_workspace_id":focus["workspace_id"],
                "focused_tab_id":focus["tab_id"],
                "focused_pane_id":focus["pane_id"],
                "workspaces":workspaces, "tabs":tabs, "layouts":layouts,
                "panes":panes, "agents":agents, "protocol":22, "version":"0.9.5"
            }}
        })
        .to_string()
    }

    fn new() -> Self {
        Self::with_handover(None)
    }

    fn with_handover(text: Option<&str>) -> Self {
        let mut fixture = NexusFixture::new();
        let world = fixture.fresh_claude_world();
        let address = address(Model::Sol);
        maintain_without_prompt(&fixture, address.clone(), Model::Sol);
        Self::install_herdr(&fixture, &world);
        let input = if let Some(text) = text {
            let path = world.state.join("handover.md");
            fs::write(&path, text).unwrap();
            Input::StartWithHandover(signal_flow::StartWithHandover_Data {
                faculty: address.clone(),
                handover_path: signal_flow::HandoverPath(path.to_str().unwrap().into()),
            })
        } else {
            Input::Start(address.clone())
        };
        let refused = fixture.nexus.dispatch(input);
        let DownPhase::Starting(request) =
            fixture.nexus.store.down(&address).unwrap().unwrap().phase
        else {
            panic!("the refused Start still owns Down.Starting: {refused:?}");
        };
        let start = Self {
            fixture,
            world,
            address,
            request,
            refused,
        };
        start.assert_fenced();
        start
    }

    /// The fresh world's Herdr, refusing `agent start` `agent_not_ready`
    /// while the `agent-not-ready` flag stands, and showing the refused agent
    /// in its pane, w7:p1, until `pane-gone` makes the pane gone. Its calls
    /// are counted from here.
    fn install_herdr(fixture: &NexusFixture, world: &FreshWorld) {
        use serde_json::json;
        fs::write(world.state.join("restart-world"), "").unwrap();
        let other = json!({
            "pane_id":"w5:p2", "terminal_id":"term-other", "workspace_id":"w5",
            "tab_id":"w5:t1", "focused":false, "agent_status":"idle", "revision":1,
            "agent":"claude",
            "agent_session":{"source":"herdr:claude","agent":"claude","kind":"id","value":"unrelated-session"}
        });
        let mut other_agent = other.clone();
        other_agent["name"] = json!("unrelated");
        let target = json!({
            "pane_id":"w7:p1", "terminal_id":"term-fresh", "workspace_id":"w7",
            "tab_id":"w7:t1", "focused":true, "agent_status":"idle", "revision":1,
            "agent":"claude"
        });
        let mut target_agent = target.clone();
        target_agent["name"] = json!("__REFUSED_NAME__");
        fs::write(
            world.state.join("snapshot-with-agent"),
            Self::snapshot(
                vec![other.clone(), target],
                vec![other_agent.clone(), target_agent],
            ),
        )
        .unwrap();
        // The refused pane gone, the other pane is the session's focus.
        let mut focused = other;
        focused["focused"] = json!(true);
        let mut focused_agent = other_agent;
        focused_agent["focused"] = json!(true);
        fs::write(
            world.state.join("snapshot-pane-gone"),
            Self::snapshot(vec![focused], vec![focused_agent]),
        )
        .unwrap();
        fs::write(world.state.join("agent-not-ready"), "").unwrap();
        // Herdr refuses `agent start` while the flag stands, and shows the
        // refused agent in its pane until the pane is made to be gone.
        let base = world.state.join("herdr-base");
        fs::rename(&fixture.snapshot_program, &base).unwrap();
        FixtureExecutable {
            path: fixture.snapshot_program.clone(),
        }
        .install(&format!(
            r##"#!/bin/sh
S='{state}'
case "$*" in
  *'agent start'*)
    if [ -f "$S/agent-not-ready" ]; then
      printf '%s\n' "$*" >> "$S/calls"
      printf '%s' "$5" > "$S/refused-name"
      printf '%s\n' '{{"id":"cli:agent:start","error":{{"code":"agent_not_ready","message":"agent is blocked during startup and is not ready for prompts"}}}}'
      exit 1
    fi ;;
  *'api snapshot'*)
    if [ -f "$S/pane-gone" ]; then cat "$S/snapshot-pane-gone"; exit 0; fi
    if [ -f "$S/agent-not-ready" ] && [ -f "$S/refused-name" ]; then
      printf '%s\n' "$*" >> "$S/calls"
      sed "s/__REFUSED_NAME__/$(cat "$S/refused-name")/" "$S/snapshot-with-agent"; exit 0
    fi ;;
esac
exec '{base}' "$@"
"##,
            state = world.state.display(),
            base = base.display(),
        ));
        fs::write(world.state.join("calls"), "").unwrap();
    }

    fn assert_fenced(&self) {
        let store = &self.fixture.nexus.store;
        assert!(
            matches!(
                &self.refused,
                Output::StartRejected(signal_flow::StartRejection::HarnessSpawnRefused(_))
            ),
            "{:?}; {}",
            self.refused,
            self.world.calls()
        );
        assert!(
            store
                .implicit_down_start(&self.address, &self.request)
                .unwrap()
        );
        assert_eq!(
            store.down(&self.address).unwrap().unwrap().phase,
            DownPhase::Starting(self.request.clone())
        );
        let pane = store
            .refused_claude_pane(&self.request)
            .unwrap()
            .expect("the refused launch keeps its pane custody");
        assert!(!pane.orphaned.0);
        assert!(!store.reservation_clear(&self.request).unwrap());
        assert!(!matches!(
            self.fixture
                .nexus
                .dispatch(Input::Current(self.address.clone())),
            Output::Current(_)
        ));
    }

    fn release(&self) {
        assert_eq!(
            self.fixture
                .nexus
                .dispatch_meta(meta_signal_flow::Input::ReleasePermaflow(
                    self.address.clone()
                )),
            meta_signal_flow::Output::PermaflowReleased(self.address.clone())
        );
    }
}

#[test]
fn a_refused_claude_start_whose_pane_is_gone_is_settled_by_release_permaflow() {
    use signal_flow::Current_Data;
    let start = TrustPromptStart::new();
    let state = &start.world.state;
    // Flow's own Herdr snapshot no longer shows the pane, and Claude's own
    // session registry shows no process of the session it reserved.
    fs::write(state.join("pane-gone"), "").unwrap();
    claude_registry(&start.fixture, None);
    start.release();
    let store = &start.fixture.nexus.store;
    assert_eq!(
        store.down(&start.address).unwrap().unwrap().phase,
        DownPhase::Down
    );
    assert!(
        !store
            .implicit_down_start(&start.address, &start.request)
            .unwrap()
    );
    assert!(
        store
            .completed_orphaned_claude_pane(&start.request)
            .unwrap()
    );
    assert!(store.reservation_clear(&start.request).unwrap());
    assert_eq!(
        start
            .fixture
            .nexus
            .dispatch(Input::Current(start.address.clone())),
        Output::Current(Current_Data::Down)
    );
    // A new Start launches fresh, with a new request.
    fs::remove_file(state.join("pane-gone")).unwrap();
    fs::remove_file(state.join("agent-not-ready")).unwrap();
    let answer = start
        .fixture
        .nexus
        .dispatch(Input::Start(start.address.clone()));
    assert!(
        matches!(answer, Output::StartedDry(_)),
        "{answer:?}; {}",
        start.world.calls()
    );
    assert!(store.down(&start.address).unwrap().is_none());
    assert_eq!(start.world.claude_starts(), 2);
    assert_eq!(
        start
            .world
            .calls()
            .lines()
            .filter(|line| line.contains("workspace create"))
            .count(),
        2
    );
    assert_eq!(
        store.launch_outcome(&start.request.0).unwrap(),
        Some(LaunchOutcome::StartRejected(match &start.refused {
            Output::StartRejected(refusal) => refusal.clone(),
            other => panic!("{other:?}"),
        }))
    );
}

#[test]
fn a_refused_claude_start_whose_pane_still_shows_its_agent_keeps_the_fence() {
    let start = TrustPromptStart::new();
    let calls = start.world.calls().lines().count();
    start.release();
    start.assert_fenced();
    let launched = start
        .world
        .calls()
        .lines()
        .skip(calls)
        .any(|line| line.contains("workspace create") || line.contains("agent start"));
    assert!(
        !launched,
        "Release launches nothing: {}",
        start.world.calls()
    );
}

/// Makes Claude's own session registry readable. With `live`, it records
/// that session as run by a live process, this test process standing in
/// for its harness, and returns the record.
fn claude_registry(fixture: &NexusFixture, live: Option<&str>) -> Option<std::path::PathBuf> {
    let registry = &fixture.nexus.herdr.claude_sessions.directory;
    assert!(registry.starts_with(fixture.directory.path()));
    fs::create_dir_all(registry).unwrap();
    let session = live?;
    Some(claude_record(
        fixture,
        &std::process::id().to_string(),
        session,
    ))
}

/// Records `session` in Claude's own registry, as the record `name`, run by
/// a live process: this test process, standing in for its harness.
fn claude_record(fixture: &NexusFixture, name: &str, session: &str) -> std::path::PathBuf {
    let registry = &fixture.nexus.herdr.claude_sessions.directory;
    let pid = std::process::id();
    let stat = fs::read_to_string("/proc/self/stat").unwrap();
    let birth = stat
        .rsplit_once(") ")
        .unwrap()
        .1
        .split_whitespace()
        .nth(19)
        .unwrap()
        .to_owned();
    let record = registry.join(format!("{name}.json"));
    fs::write(
        &record,
        serde_json::json!({"sessionId": session, "pid": pid, "procStart": birth}).to_string(),
    )
    .unwrap();
    record
}

/// A harness can outlive its pane: while Claude's own registry shows a
/// live process of the session the refused launch reserved, its pane being
/// gone lifts no fence. Once that process is gone, Release settles it.
#[test]
fn a_refused_claude_start_whose_session_still_runs_keeps_the_fence_without_its_pane() {
    let start = TrustPromptStart::new();
    let store = &start.fixture.nexus.store;
    fs::write(start.world.state.join("pane-gone"), "").unwrap();
    let session = store
        .launch_claim(&start.request)
        .unwrap()
        .expect("the refused launch reserved a Claude session")
        .native_session_id;
    let record = claude_registry(&start.fixture, Some(session.0.as_str())).unwrap();
    start.release();
    start.assert_fenced();
    assert!(
        !store
            .completed_orphaned_claude_pane(&start.request)
            .unwrap()
    );

    fs::remove_file(record).unwrap();
    start.release();
    assert!(
        store
            .completed_orphaned_claude_pane(&start.request)
            .unwrap()
    );
    assert!(store.reservation_clear(&start.request).unwrap());
    assert_eq!(
        store.down(&start.address).unwrap().unwrap().phase,
        DownPhase::Down
    );
}

#[test]
fn failed_launch_owner_removal_requires_exact_identity_and_proved_absence() {
    use crate::store::metaflow_declaration::ReadsMetaflowDeclarations;
    use meta_signal_flow::{
        FailedLaunchOwner, FailedLaunchOwnerRemovalRefusal as Refusal, Input as Meta,
        Output as Answer, ParkedLaunchDisposition, ParkedLaunchRelease,
        ParkedLaunchReleaseRejected_Data, Refused_Data,
    };

    const HANDOVER: &str = "Whole saved handover.\nSecond line.\n";
    let start = TrustPromptStart::with_handover(Some(HANDOVER));
    let store = &start.fixture.nexus.store;
    let claim = store.launch_claim(&start.request).unwrap().unwrap();
    let ClaimAttemptPhase::Held(flow_id) = claim.phase else {
        panic!("refused launch must still hold its alias");
    };
    let owner = FailedLaunchOwner {
        faculty: start.address.clone(),
        launch_request_id: start.request.clone(),
        flow_id,
        native_session_id: claim.native_session_id,
    };
    let dispatch = |input| start.fixture.nexus.dispatch_meta_serially(input, None);
    assert_eq!(
        dispatch(Meta::Forget(owner.flow_id.clone())),
        Answer::Refused(Refused_Data::UnknownFlow(owner.flow_id.clone()))
    );
    assert_eq!(
        dispatch(Meta::ReleaseParkedLaunches(ParkedLaunchRelease {
            faculty: start.address.clone(),
            parked_launch_disposition: ParkedLaunchDisposition::Drop,
            launch_request_id_vector: vec![start.request.clone()],
        })),
        Answer::ParkedLaunchReleaseRejected(ParkedLaunchReleaseRejected_Data {
            faculty: start.address.clone(),
            launch_request_id_vector: vec![],
        })
    );
    start.assert_fenced();
    let declaration = store.metaflow_declaration(&start.address).unwrap().unwrap();
    let outcome = store.launch_outcome(&start.request.0).unwrap().unwrap();
    let before = store.down(&start.address).unwrap().unwrap();
    assert_eq!(before.crystals, HANDOVER);
    let calls = start.world.calls().lines().count();
    let mut wrong_alias = owner.clone();
    wrong_alias.flow_id.0.push_str("-wrong");
    let mut wrong_session = owner.clone();
    wrong_session.native_session_id.0.push_str("-wrong");
    for mismatch in [wrong_alias, wrong_session] {
        assert_eq!(
            dispatch(Meta::RemoveFailedLaunchOwner(mismatch)),
            Answer::FailedLaunchOwnerRemovalRefused(Refusal::IdentityMismatch)
        );
    }
    assert_eq!(store.down(&start.address).unwrap(), Some(before.clone()));
    assert_eq!(start.world.calls().lines().count(), calls);
    assert_eq!(
        dispatch(Meta::RemoveFailedLaunchOwner(owner.clone())),
        Answer::FailedLaunchOwnerRemovalRefused(Refusal::NativeAbsenceUnproved)
    );
    assert_eq!(store.down(&start.address).unwrap(), Some(before.clone()));
    assert!(!store.reservation_clear(&start.request).unwrap());

    fs::write(start.world.state.join("pane-gone"), "").unwrap();
    claude_registry(&start.fixture, None);
    assert_eq!(
        dispatch(Meta::RemoveFailedLaunchOwner(owner.clone())),
        Answer::FailedLaunchOwnerRemoved(owner)
    );
    assert!(store.reservation_clear(&start.request).unwrap());
    let after = store.down(&start.address).unwrap().unwrap();
    assert_eq!(after.phase, DownPhase::Down);
    assert_eq!(after.crystals, before.crystals);
    assert_eq!(
        store.launch_outcome(&start.request.0).unwrap(),
        Some(outcome)
    );
    assert_eq!(
        store.metaflow_declaration(&start.address).unwrap(),
        Some(declaration)
    );
    assert!(
        store
            .completed_orphaned_claude_pane(&start.request)
            .unwrap()
    );
    assert_eq!(
        start
            .fixture
            .nexus
            .dispatch(Input::Current(start.address.clone())),
        Output::Current(signal_flow::Current_Data::Down)
    );
    // The fixture still shows an unrelated live pane. Every Herdr call
    // after the baseline is a read; nothing targets it or the failed pane.
    assert!(
        start
            .world
            .calls()
            .lines()
            .skip(calls)
            .all(|line| line.contains("api snapshot")),
        "{}",
        start.world.calls(),
    );
}

/// A Refresh of the resting Claude seat abc123 whose successor's
/// `agent start` Herdr refused `agent_not_ready`, as at the workspace-trust
/// prompt, while the refused pane still shows the agent.
struct TrustPromptRefresh {
    fixture: NexusFixture,
    world: FreshWorld,
    address: Faculty,
    request: LaunchRequestId,
}

impl TrustPromptRefresh {
    fn new() -> Self {
        let (fixture, world) = super::refresh_and_compaction::resting_seat();
        let address = address(Model::Sol);
        TrustPromptStart::install_herdr(&fixture, &world);
        let refused = fixture
            .nexus
            .dispatch_serially(Input::Refresh(address.clone()), Origin::Unbound);
        assert!(
            matches!(
                &refused,
                Output::RefreshRejected(RefreshRejection::SuccessorRefused(
                    ReplaceRejection::LaunchRefused(StartRejection::HarnessSpawnRefused(_))
                ))
            ),
            "{refused:?}; {}",
            world.calls()
        );
        let store = &fixture.nexus.store;
        let request = store
            .successor_intent(&address)
            .unwrap()
            .expect("the refused successor stays owed")
            .launch_request_id;
        assert_eq!(
            store.launch_outcome(&request.0).unwrap(),
            Some(LaunchOutcome::ReplaceRejected(
                ReplaceRejection::LaunchRefused(match refused {
                    Output::RefreshRejected(RefreshRejection::SuccessorRefused(
                        ReplaceRejection::LaunchRefused(refusal),
                    )) => refusal,
                    other => panic!("{other:?}"),
                })
            ))
        );
        assert_eq!(world.claude_starts(), 1, "{}", world.calls());
        let refresh = Self {
            fixture,
            world,
            address,
            request,
        };
        refresh.assert_owed();
        refresh
    }

    fn refresh(&self) -> Output {
        self.fixture
            .nexus
            .dispatch_serially(Input::Refresh(self.address.clone()), Origin::Unbound)
    }

    /// The refused launch's pane custody stands, its reservation held, and
    /// the successor is owed under it; abc123 stays Awake.
    fn assert_owed(&self) {
        let store = &self.fixture.nexus.store;
        assert_eq!(
            store
                .successor_intent(&self.address)
                .unwrap()
                .map(|intent| intent.launch_request_id),
            Some(self.request.clone())
        );
        let pane = store
            .refused_claude_pane(&self.request)
            .unwrap()
            .expect("the refused launch keeps its pane custody");
        assert!(!pane.orphaned.0);
        assert!(!store.reservation_clear(&self.request).unwrap());
        self.assert_predecessor_awake();
    }

    fn assert_predecessor_awake(&self) {
        assert_eq!(
            self.fixture
                .nexus
                .store
                .metaflow(&self.address)
                .unwrap()
                .unwrap()
                .state,
            State::Awake(flow_ethos::FlowId(
                super::refresh_and_compaction::RESTING_SEAT.into()
            ))
        );
    }

    fn workspaces(&self) -> usize {
        self.world
            .calls()
            .lines()
            .filter(|line| line.contains("workspace create"))
            .count()
    }

    /// Herdr's snapshots looked at so far.
    fn looked(&self) -> usize {
        self.world
            .calls()
            .lines()
            .filter(|line| line.contains("api snapshot"))
            .count()
    }

    /// Claude's own registry made readable, showing abc123's session run
    /// by a live process. Returns the session the refused launch reserved,
    /// which no process runs.
    fn registry_shows_predecessor(&self) -> String {
        let store = &self.fixture.nexus.store;
        let running = store
            .flow_node(super::refresh_and_compaction::RESTING_SEAT)
            .unwrap()
            .expect("abc123 is registered")
            .session_id;
        claude_registry(&self.fixture, Some(running.0.as_str()));
        store
            .launch_claim(&self.request)
            .unwrap()
            .expect("the refused launch reserved a Claude session")
            .native_session_id
            .0
    }

    /// The cutover: the Nexus is configured to launch into the Herdr
    /// session "default", while the refused pane stays recorded in
    /// "fixture-session", where the fixture Herdr still shows its agent.
    fn cut_over(&self) {
        let pane = self
            .fixture
            .nexus
            .store
            .refused_claude_pane(&self.request)
            .unwrap()
            .expect("the refused launch keeps its pane custody");
        assert_eq!(
            pane.herdr_pane_binding.herdr_session_name.0,
            "fixture-session"
        );
        self.fixture.declare_launch_session("default");
    }

    /// A Nexus start: the store reopened, interrupted launches reconciled
    /// before anything is served, then owed successors taken up.
    fn nexus_start(&mut self) {
        self.fixture.restarted();
        self.fixture.nexus.reconcile_interrupted_launches();
        self.fixture.nexus.recover_wakes();
    }

    /// The refused launch settled and its successor retired: its pane
    /// custody orphaned, its reservation returned, nothing owed, nothing
    /// launched, and abc123 still Awake.
    fn assert_retired(&self) {
        let store = &self.fixture.nexus.store;
        assert!(store.completed_orphaned_claude_pane(&self.request).unwrap());
        assert!(store.reservation_clear(&self.request).unwrap());
        assert_eq!(store.successor_intent(&self.address).unwrap(), None);
        assert_eq!(self.world.claude_starts(), 1, "{}", self.world.calls());
        assert_eq!(self.workspaces(), 1);
        self.assert_predecessor_awake();
    }
}

/// A refusal stored for a successor is never the answer to a new Refresh.
/// While the refused pane still shows its agent, a Refresh, and the
/// successor's take-up at a Nexus start, leave it owed and start nothing:
/// the Refresh is answered unsettled. Once Herdr shows the pane gone and
/// Claude's own registry no process of its session, the next Refresh
/// retires it and launches anew, under a new request.
#[test]
fn a_refused_claude_refresh_is_retired_once_its_pane_and_harness_are_gone() {
    let mut refresh = TrustPromptRefresh::new();
    let state = refresh.world.state.clone();
    let first = fs::read_to_string(state.join("refused-name")).unwrap();
    let looked = |refresh: &TrustPromptRefresh| {
        refresh
            .world
            .calls()
            .lines()
            .filter(|line| line.contains("api snapshot"))
            .count()
    };

    let before = looked(&refresh);
    assert_eq!(
        refresh.refresh(),
        Output::RefreshRejected(RefreshRejection::SuccessorUnconfirmed)
    );
    assert!(
        looked(&refresh) > before,
        "the Refresh looked at the refused pane: {}",
        refresh.world.calls()
    );
    assert_eq!(
        refresh.world.claude_starts(),
        1,
        "{}",
        refresh.world.calls()
    );
    assert_eq!(refresh.workspaces(), 1);
    refresh.assert_owed();

    refresh.fixture.restarted();
    refresh.fixture.nexus.reconcile_interrupted_launches();
    refresh.fixture.nexus.recover_wakes();
    assert_eq!(
        refresh.world.claude_starts(),
        1,
        "{}",
        refresh.world.calls()
    );
    assert_eq!(refresh.workspaces(), 1);
    refresh.assert_owed();

    // Herdr shows the pane gone; Claude's registry shows abc123's session
    // still run, and no process of the session the refused launch reserved.
    let store = &refresh.fixture.nexus.store;
    let running = store
        .flow_node(super::refresh_and_compaction::RESTING_SEAT)
        .unwrap()
        .expect("abc123 is registered")
        .session_id;
    claude_registry(&refresh.fixture, Some(running.0.as_str()));
    fs::write(state.join("pane-gone"), "").unwrap();
    let before = store.launch_claim_requests().unwrap();
    let third = refresh.refresh();
    // Herdr refuses the new launch as well: that refusal is its own.
    assert!(
        matches!(
            &third,
            Output::RefreshRejected(RefreshRejection::SuccessorRefused(
                ReplaceRejection::LaunchRefused(StartRejection::HarnessSpawnRefused(_))
            ))
        ),
        "{third:?}; {}",
        refresh.world.calls()
    );
    assert_eq!(
        refresh.world.claude_starts(),
        2,
        "{}",
        refresh.world.calls()
    );
    assert_eq!(refresh.workspaces(), 2);
    assert!(
        store
            .completed_orphaned_claude_pane(&refresh.request)
            .unwrap()
    );
    assert!(store.reservation_clear(&refresh.request).unwrap());
    let minted = store
        .launch_claim_requests()
        .unwrap()
        .into_iter()
        .filter(|request| !before.contains(request))
        .collect::<Vec<_>>();
    assert_eq!(minted.len(), 1, "{minted:?}");
    assert_ne!(minted[0], refresh.request);
    assert_ne!(
        fs::read_to_string(state.join("refused-name")).unwrap(),
        first,
        "the new launch is named for its new request"
    );
    // Its pane gone at once and no process of its session, the new refusal
    // settles in the same Refresh: nothing is owed after it.
    assert!(store.completed_orphaned_claude_pane(&minted[0]).unwrap());
    assert!(store.reservation_clear(&minted[0]).unwrap());
    assert_eq!(store.successor_intent(&refresh.address).unwrap(), None);
    assert!(
        matches!(
            store.launch_outcome(&refresh.request.0).unwrap(),
            Some(LaunchOutcome::ReplaceRejected(
                ReplaceRejection::LaunchRefused(StartRejection::HarnessSpawnRefused(_))
            ))
        ),
        "the earlier request keeps its own refusal"
    );
    refresh.assert_predecessor_awake();
}

/// A refused successor whose pane is recorded in a Herdr session other
/// than the configured one is out of reach: Herdr is not read for it, and
/// would still show its agent there. Claude's own registry showing no
/// process of the session the refused launch reserved, the Nexus start
/// settles the launch and retires the successor, and the next Refresh
/// launches under a new request, in the configured session.
#[test]
fn a_refused_claude_refresh_out_of_reach_is_retired_at_the_nexus_start() {
    let mut refresh = TrustPromptRefresh::new();
    refresh.registry_shows_predecessor();
    refresh.cut_over();
    refresh.nexus_start();
    refresh.assert_retired();

    let store = &refresh.fixture.nexus.store;
    let before = store.launch_claim_requests().unwrap();
    let next = refresh.refresh();
    // Herdr refuses the new launch as well: that refusal is its own.
    assert!(
        matches!(
            &next,
            Output::RefreshRejected(RefreshRejection::SuccessorRefused(
                ReplaceRejection::LaunchRefused(StartRejection::HarnessSpawnRefused(_))
            ))
        ),
        "{next:?}; {}",
        refresh.world.calls()
    );
    assert_eq!(
        refresh.world.claude_starts(),
        2,
        "{}",
        refresh.world.calls()
    );
    let minted = store
        .launch_claim_requests()
        .unwrap()
        .into_iter()
        .filter(|request| !before.contains(request))
        .collect::<Vec<_>>();
    assert_eq!(minted.len(), 1, "{minted:?}");
    assert_ne!(minted[0], refresh.request);
    assert_eq!(
        store
            .launch_attempt(&minted[0].0)
            .unwrap()
            .expect("the new launch is recorded")
            .launch_profile
            .herdr_session_name
            .0,
        "default"
    );
    assert!(
        matches!(
            store.launch_outcome(&minted[0].0).unwrap(),
            Some(LaunchOutcome::ReplaceRejected(
                ReplaceRejection::LaunchRefused(StartRejection::HarnessSpawnRefused(_))
            ))
        ),
        "the new request records its own refusal"
    );
    assert_ne!(
        store
            .successor_intent(&refresh.address)
            .unwrap()
            .map(|intent| intent.launch_request_id),
        Some(refresh.request.clone()),
        "the retired successor is not owed again"
    );
    refresh.assert_predecessor_awake();
}

/// Out of reach, a refused successor still waits for its harness: while
/// Claude's own registry shows a live process of the session the refused
/// launch reserved, the Nexus start keeps the fence and a Refresh launches
/// nothing. Once that process is gone, the next Nexus start retires it.
#[test]
fn a_refused_claude_refresh_out_of_reach_whose_session_still_runs_stays_owed() {
    let mut refresh = TrustPromptRefresh::new();
    let reserved = refresh.registry_shows_predecessor();
    let record = claude_record(&refresh.fixture, "reserved", &reserved);
    refresh.cut_over();
    refresh.nexus_start();
    refresh.assert_owed();
    assert!(
        !refresh
            .fixture
            .nexus
            .store
            .completed_orphaned_claude_pane(&refresh.request)
            .unwrap()
    );
    assert_eq!(
        refresh.refresh(),
        Output::RefreshRejected(RefreshRejection::SuccessorUnconfirmed)
    );
    assert_eq!(
        refresh.world.claude_starts(),
        1,
        "{}",
        refresh.world.calls()
    );
    assert_eq!(refresh.workspaces(), 1);
    refresh.assert_owed();

    fs::remove_file(record).unwrap();
    refresh.nexus_start();
    refresh.assert_retired();
}

/// A refused successor whose pane is recorded in the configured session is
/// held to Herdr's own snapshot, as before: with no process of its reserved
/// session in Claude's own registry, the Nexus start reads Herdr and keeps
/// it owed while Herdr shows the pane, and retires it once Herdr shows the
/// pane gone.
#[test]
fn a_refused_claude_refresh_in_the_configured_session_still_needs_its_pane_gone() {
    let mut refresh = TrustPromptRefresh::new();
    refresh.registry_shows_predecessor();
    let before = refresh.looked();
    refresh.nexus_start();
    assert!(
        refresh.looked() > before,
        "the Nexus start looked at the refused pane: {}",
        refresh.world.calls()
    );
    refresh.assert_owed();
    assert_eq!(refresh.world.claude_starts(), 1);

    fs::write(refresh.world.state.join("pane-gone"), "").unwrap();
    refresh.nexus_start();
    refresh.assert_retired();
}
