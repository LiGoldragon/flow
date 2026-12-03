//! Offline recovery of the actual implicit Start and its durable pane receipt.

use super::NexusFixture;
use super::waking::{FreshWorld, ReadsFreshWorld, WakesFreshClaude, address, maintain, metaflow};
use crate::Dispatches;
use crate::fixture_executable::{FixtureExecutable, InstallsScript};
use crate::generated::operation::{LaunchReservation, Operation, Outcome, Reserved_Data};
use crate::generated::starter::CarriesFlowId;
use crate::herdr::launch::ChecksComposedLaunch;
use crate::launching::ReconcilesInterruptedLaunches;
use crate::performing::Performs;
use crate::sending::LaunchesDeclared;
use crate::store::down::{DownPhase, ImplicitStartAdmission, RecordsDown};
use crate::store::logical_delivery::RecordsLogicalDeliveries;
use crate::store::metaflow::{SeedsMetaflow, SleepsMetaflows};
use crate::store::{
    LaunchOutcome, ReadsCreatedLaunchPane, ReadsLaunchAttempt, RecordsCreatedLaunchPane,
    RecordsLaunchOutcome, RecordsNativeLaunchIntent,
};
use flow_ethos::{Delivery, State};
use signal_flow::{
    Address, DeliveryState, HarnessKind, HerdrAgentName, HerdrPaneBinding, HerdrPaneId,
    HerdrTerminalId, HerdrWorkspaceId, Input, InstructionPrompt, LaunchAttemptReservation,
    LaunchRequest, LaunchRequestId, LogicalDeliveryId, Message, Model, NativeLaunchIntent, Origin,
    Output, PrivateSendResponse, Remembering, RememberingDepth, Request, SentBy,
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
    queued: LogicalDeliveryId,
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
            queued: delivery.logical_delivery_id,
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
            store.metaflow(&self.address).unwrap().unwrap().queue.0[0].logical_delivery_id,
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
