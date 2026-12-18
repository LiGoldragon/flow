//! Offline recovery of the actual implicit Start and its durable pane receipt.

use super::NexusFixture;
use super::waking::{
    FreshWorld, ReadsFreshWorld, WakesFreshClaude, address, maintain, maintain_without_prompt,
    metaflow,
};
use crate::Dispatches;
use crate::fixture_executable::{FixtureExecutable, InstallsScript};
use crate::generated::operation::{LaunchReservation, Operation, Outcome, Reserved_Data};
use crate::generated::starter::CarriesFlowId;
use crate::herdr::launch::ChecksComposedLaunch;
use crate::launching::ReconcilesInterruptedLaunches;
use crate::performing::Performs;
use crate::sending::LaunchesDeclared;
use crate::store::down::{DownPhase, ImplicitStartAdmission, ReadsRefusedClaudePanes, RecordsDown};
use crate::store::launch_reservation_owner::TracksLaunchClaims;
use crate::store::logical_delivery::RecordsLogicalDeliveries;
use crate::store::metaflow::{SeedsMetaflow, SleepsMetaflows};
use crate::store::{
    LaunchOutcome, ReadsCreatedLaunchPane, ReadsLaunchAttempt, RecordsCreatedLaunchPane,
    RecordsLaunchOutcome, RecordsNativeLaunchIntent,
};
use flow_ethos::{Delivery, State};
use signal_flow::{
    Address, DeliveryId, DeliveryState, HarnessKind, HerdrAgentName, HerdrPaneBinding, HerdrPaneId,
    HerdrTerminalId, HerdrWorkspaceId, Input, InstructionPrompt, LaunchAttemptReservation,
    LaunchRequest, LaunchRequestId, Message, Model, NativeLaunchIntent, Origin, Output,
    PrivateSendResponse, Remembering, RememberingDepth, Request, SentBy,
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
    address: Address,
    request: LaunchRequestId,
    queued: DeliveryId,
    pane: HerdrPaneBinding,
}

impl CrashFoundStart {
    fn new(snapshot: Snapshot, spawn_requested: bool) -> Self {
        let mut fixture = NexusFixture::new();
        let world = fixture.fresh_claude_world();
        let address = address(Model::Sol);
        maintain(&fixture, address.clone());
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
                    address: address.clone(),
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
    address: Address,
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
        use serde_json::json;
        let mut fixture = NexusFixture::new();
        let world = fixture.fresh_claude_world();
        let address = address(Model::Sol);
        maintain_without_prompt(&fixture, address.clone());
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
        let refused = fixture.nexus.dispatch(Input::Start(address.clone()));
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
    // Flow's own Herdr snapshot no longer shows the pane.
    fs::write(state.join("pane-gone"), "").unwrap();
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

#[test]
fn attested_retired_claude_start_settles_only_the_exact_fence() {
    use crate::DispatchesSerially;
    use crate::performing::ReleasesLaunchReservations;
    use crate::send_tool::KeepsLaunchEffects;
    use crate::test_faults::{CrashPoint, InjectsCrashes, RefusedWrite};
    use meta_signal_flow::{
        Input as Meta, Output as Reply, RetiredClaudeStart, RetiredClaudeStartRefusal,
    };
    use signal_flow::Current_Data;

    let start = TrustPromptStart::new();
    let nexus = &start.fixture.nexus;
    let store = &nexus.store;
    let pane = store.refused_claude_pane(&start.request).unwrap().unwrap();
    let claim = store.launch_claim(&start.request).unwrap().unwrap();
    let crate::store::launch_reservation_owner::ClaimAttemptPhase::Held(flow_id) = claim.phase
    else {
        panic!("the fixture must hold the exact alias");
    };
    let exact = RetiredClaudeStart {
        address: start.address.clone(),
        herdr_pane_binding: pane.herdr_pane_binding.clone(),
        flow_id,
    };
    let call =
        |expected| nexus.dispatch_meta_serially(Meta::SettleRetiredClaudeStart(expected), None);
    let mut wrong_session = exact.clone();
    wrong_session
        .herdr_pane_binding
        .herdr_session_name
        .0
        .push_str("-stale");
    let mut wrong_pane = exact.clone();
    wrong_pane
        .herdr_pane_binding
        .herdr_pane_id
        .0
        .push_str("-stale");
    let mut wrong_terminal = exact.clone();
    wrong_terminal
        .herdr_pane_binding
        .herdr_terminal_id
        .0
        .push_str("-stale");
    let mut wrong_request = exact.clone();
    wrong_request
        .herdr_pane_binding
        .launch_request_id
        .0
        .push_str("-stale");
    let mut wrong_alias = exact.clone();
    wrong_alias.flow_id.0.push_str("-stale");
    let mut wrong_address = exact.clone();
    wrong_address.address = address(Model::Opus);

    let calls = start.world.calls();
    let before = store.down(&start.address).unwrap().unwrap();
    let attempt = store.launch_attempt(&start.request.0).unwrap().unwrap();
    let outcome = store.launch_outcome(&start.request.0).unwrap().unwrap();
    for stale in [
        wrong_session,
        wrong_pane,
        wrong_terminal,
        wrong_request,
        wrong_alias,
        wrong_address,
    ] {
        assert_eq!(
            call(stale),
            Reply::RetiredClaudeStartRefused(RetiredClaudeStartRefusal::Stale)
        );
        start.assert_fenced();
    }

    let in_flight = nexus.launch_calls.try_effect(&start.request.0).unwrap();
    assert_eq!(
        call(exact.clone()),
        Reply::RetiredClaudeStartRefused(RetiredClaudeStartRefusal::Busy)
    );
    drop(in_flight);
    start.assert_fenced();

    store
        .faults
        .refuse_next(RefusedWrite::LaunchReservationRelease);
    assert_eq!(
        call(exact.clone()),
        Reply::RetiredClaudeStartRefused(RetiredClaudeStartRefusal::ReservationNotReturned)
    );
    assert!(
        store
            .completed_orphaned_claude_pane(&start.request)
            .unwrap()
    );
    assert_eq!(store.down(&start.address).unwrap().unwrap(), before);
    assert!(!store.reservation_clear(&start.request).unwrap());

    store
        .faults
        .crash_at(CrashPoint::AfterReservationMarkerRemoval);
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| call(exact.clone()))).is_err()
    );
    assert_eq!(store.down(&start.address).unwrap().unwrap(), before);
    assert!(!store.reservation_clear(&start.request).unwrap());
    // Emulate a restart after the ordinary exact return finished, but before
    // the final fence write: the alias remains in the Returned claim record.
    nexus.release_launch_reservation(&start.request).unwrap();
    assert!(store.reservation_clear(&start.request).unwrap());
    assert_eq!(store.down(&start.address).unwrap().unwrap(), before);

    assert_eq!(
        call(exact.clone()),
        Reply::RetiredClaudeStartSettled(exact.clone())
    );
    assert_eq!(
        nexus.dispatch(Input::Current(start.address.clone())),
        Output::Current(Current_Data::Down)
    );
    assert_eq!(
        store.down(&start.address).unwrap().unwrap(),
        crate::store::down::DownRecord {
            phase: DownPhase::Down,
            ..before
        }
    );
    assert!(store.reservation_clear(&start.request).unwrap());
    assert_eq!(
        store.launch_attempt(&start.request.0).unwrap(),
        Some(attempt)
    );
    assert_eq!(
        store.launch_outcome(&start.request.0).unwrap(),
        Some(outcome)
    );
    assert_eq!(
        call(exact),
        Reply::RetiredClaudeStartRefused(RetiredClaudeStartRefusal::Stale)
    );
    assert_eq!(
        start.world.calls(),
        calls,
        "settlement invokes no Herdr action"
    );

    fs::remove_file(start.world.state.join("agent-not-ready")).unwrap();
    assert!(matches!(
        nexus.dispatch(Input::Start(start.address.clone())),
        Output::StartedDry(_)
    ));
    assert_eq!(start.world.claude_starts(), 2);
}
