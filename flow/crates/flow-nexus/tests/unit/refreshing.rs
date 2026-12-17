//! An explicit Refresh confirms a successor before retiring the predecessor,
//! including an OneShot flow with no waking request. While the address is
//! held, a Send queues and nothing reaches the ending flow.

use super::refresh_and_compaction::{
    SUCCESSOR_REQUEST, declare_seat, owe_staged_successor, staged_refresh_successor,
};
use super::send_tool::accepting_codex_endpoint;
use super::waking::{CLAUDE_SEAT, ReadsFreshWorld, address, claude_agent, claude_seat};
use super::{
    ControlsHerdrSnapshot, MarkedProcess, NexusFixture, PromptFixture, bind_existing_caller,
    codex_agent_in,
};
use crate::fixture_executable::{FixtureExecutable, InstallsScript};
use crate::generated::operation::{Operation, Outcome};
use crate::performing::Performs;
use crate::sending::SendsRequests;
use crate::store::context::JudgesThreshold;
use crate::store::faculty_fixture::{NamesFixtureFaculty, RegistersFixtureNames};
use crate::store::logical_delivery::RecordsLogicalDeliveries as _;
use crate::store::metaflow::{SeedsMetaflow, SleepsMetaflows};
use crate::store::successor::{OwesSuccessors, SuccessionCause, SuccessorIntent};
use crate::store::{FlowStore, ManagesMetaflowState, ReadsFlowMemory, ReadsFlowRows};
use crate::waking::{HoldsWakingMetaflows, SleepsAndWakesSeats};
use crate::{Dispatches, DispatchesSerially};
use flow_ethos::Delivery;
use flow_ethos::Metaflow;
use flow_ethos::State;
use meta_signal_flow::{ConfigurationChange, ConfigureMetaflow, Continuity};
use signal_flow::{
    Address, FlowLifecycle, HerdrRouteSelection, Input, Message, Model, Origin, Output,
    RefreshRejection, Refusal, ReplaceRejection, Request, SendRequest, SentBy, Unknown_Data,
};
use std::fs;

fn seat_address() -> Address {
    address(Model::Sol)
}

fn gap_tool_call(
    address: &Address,
    id: &str,
    prompt: &str,
) -> crate::generated::send_tool::ToolCall {
    let mut call = super::send_tool::tool_call("refresh-tool-thread", id, prompt);
    call.arguments = crate::generated::send_tool::Arguments(
        serde_json::json!({
            "target": {
                "aspect": format!("{:?}", address.aspect),
                "topic": address.topic.0,
                "model": format!("{:?}", address.model),
            },
            "kind": "Question", "body": prompt
        })
        .to_string(),
    );
    call
}

/// Stop a real Refresh after its successor intent authorizes the gap but
/// before it can reserve any native work: the eventual refusal is definite.
#[derive(Debug)]
struct RefusesAfterRefreshAdmission {
    entered: std::sync::mpsc::SyncSender<()>,
    finish: std::sync::Mutex<std::sync::mpsc::Receiver<()>>,
}

impl crate::context::ResolvesModule for RefusesAfterRefreshAdmission {
    fn resolve_module(&self, _: &signal_flow::ModuleIdentity) -> crate::context::ModuleStanding {
        crate::context::ModuleStanding::Held
    }
}

impl crate::context::ComposesContext for RefusesAfterRefreshAdmission {
    fn compose(
        &self,
        _: &crate::context::ContextRequest,
    ) -> Result<signal_curriculum_nexus::StartupComposition, signal_flow::ContextRefusal> {
        self.entered.send(()).unwrap();
        self.finish
            .lock()
            .unwrap()
            .recv_timeout(std::time::Duration::from_secs(12))
            .unwrap();
        Err(signal_flow::ContextRefusal::ModuleTooLarge)
    }
}

#[test]
fn real_refresh_definite_failure_settles_the_original_gap_request_down() {
    use crate::composition::{FixtureSuccessorRecovery, LaunchComposer, OpensLaunchComposer};
    use crate::context::ContextComposer;
    use crate::generated::memory::SeatStanding;
    use crate::generated::send_tool::{HandlesSendCall, SendOutcome, Target};
    use crate::live::{HoldsLiveValue, Live};
    use crate::store::current_seat::RecordsCurrentSeats;
    use crate::store::{ReadsLaunchAttempt, RecordsFlowLifecycle};
    use signal_flow::{DeliveryState, PrivateSendResponse, SendableMessage, SendableRequest};
    use std::sync::{Arc, Mutex, mpsc};
    use std::time::Duration;

    let (mut fixture, world) = super::open_requests::resting_seat();
    let (entered, at_composition) = mpsc::sync_channel(1);
    let (finish, released) = mpsc::channel();
    fixture.nexus.composer = Live::holding(LaunchComposer::with_context(
        ContextComposer(Arc::new(RefusesAfterRefreshAdmission {
            entered,
            finish: Mutex::new(released),
        })),
        Arc::new(FixtureSuccessorRecovery::default()),
    ));
    let target = seat_address();
    let request = |text: &str| SendRequest {
        address: target.clone(),
        sendable_message: SendableMessage::Soft(SendableRequest::Question(text.into())),
    };
    let (accepted, result, tool_acceptance) = std::thread::scope(|scope| {
        let refresh = scope.spawn(|| {
            fixture
                .nexus
                .dispatch_serially(Input::Refresh(target.clone()), Origin::Unbound)
        });
        at_composition
            .recv_timeout(Duration::from_secs(5))
            .expect("real Refresh reached composition");
        let intent = fixture
            .nexus
            .store
            .successor_intent(&target)
            .unwrap()
            .expect("durable gap authority");
        assert_eq!(intent.predecessor.0, super::open_requests::RESTING_SEAT);
        fixture
            .nexus
            .store
            .record_observation(
                super::open_requests::RESTING_SEAT,
                Some(SeatStanding::Ended),
            )
            .unwrap();

        let tool_outcome = fixture.nexus.handle_send_call(gap_tool_call(
            &target,
            "refresh-tool-call",
            "tool admitted during exact Refresh gap",
        ));
        let SendOutcome::Accepted(tool_acceptance) = tool_outcome else {
            panic!("tool Send did not admit during Refresh gap: {tool_outcome:?}");
        };

        let (reply, received) = mpsc::channel();
        let req = request("admitted during exact Refresh gap");
        let nexus = &fixture.nexus;
        scope.spawn(move || {
            let _ = reply.send(nexus.admit_ordinary_send(req, None).private_response);
        });
        let PrivateSendResponse::SendAccepted(accepted) = received
            .recv_timeout(Duration::from_secs(5))
            .expect("Send finished before Refresh resumed")
        else {
            panic!("ordinary Send was not admitted during live Refresh");
        };
        let tool_accepted = tool_acceptance.send_acceptance;
        let delivery = |id| {
            nexus
                .store
                .logical_delivery_snapshot(id)
                .unwrap()
                .expect("delivery remains addressable by its original ID")
        };
        {
            // A reported End alone left the predecessor Awake. Record its
            // exact Exit to put the address Asleep while composition waits.
            let _turn = nexus.dispatch_gate.lock().unwrap();
            assert!(
                nexus
                    .store
                    .record_exited(super::open_requests::RESTING_SEAT)
                    .unwrap()
            );
        }
        assert_eq!(stored(&fixture).state, State::Asleep);
        assert_eq!(
            nexus
                .store
                .launch_attempt(&intent.launch_request_id.0)
                .unwrap(),
            None
        );
        let ordinary_before = delivery(&accepted.delivery_id);
        let tool_before = delivery(&tool_accepted.delivery_id);
        assert_eq!(ordinary_before.delivery_state, DeliveryState::Queued);
        assert_eq!(tool_before.delivery_state, DeliveryState::Queued);

        // Dispatch the real per-address Release while the Refresh still
        // owns this exact intent but has not reserved a launch. It must
        // not confuse that phase with an abandoned historical intent.
        use meta_signal_flow::{Input::ReleasePermaflow, Output::PermaflowReleased};
        assert_eq!(
            nexus.dispatch_meta_serially(ReleasePermaflow(target.clone()), None),
            PermaflowReleased(target.clone())
        );
        assert_eq!(nexus.store.successor_intent(&target).unwrap(), Some(intent));
        assert_eq!(delivery(&accepted.delivery_id), ordinary_before);
        assert_eq!(delivery(&tool_accepted.delivery_id), tool_before);
        assert_eq!(stored(&fixture).queue.0.len(), 2);

        finish.send(()).unwrap();
        (accepted, refresh.join().unwrap(), tool_accepted)
    });
    assert!(matches!(result, Output::RefreshRejected(_)), "{result:?}");
    let delivery = fixture
        .nexus
        .store
        .logical_delivery_snapshot(&accepted.delivery_id)
        .unwrap()
        .unwrap();
    assert_eq!(delivery.request_id, accepted.request_id);
    assert_eq!(
        delivery.delivery_state,
        DeliveryState::Failed(Refusal::Asleep)
    );
    let tool_delivery = fixture
        .nexus
        .store
        .logical_delivery_snapshot(&tool_acceptance.delivery_id)
        .unwrap()
        .expect("tool Send delivery remains addressable by its original ID");
    assert_eq!(
        tool_delivery.delivery_state,
        DeliveryState::Failed(Refusal::Asleep)
    );
    assert_eq!(tool_delivery.request_id, tool_acceptance.request_id);
    let down_tool = gap_tool_call(
        &target,
        "refresh-tool-after-failure",
        "must be Down after failed Refresh",
    );
    assert_eq!(
        fixture.nexus.handle_send_call(down_tool),
        SendOutcome::Down(Target(target.clone()))
    );
    assert!(stored(&fixture).queue.0.is_empty());
    assert!(
        fixture
            .nexus
            .store
            .successor_intent(&target)
            .unwrap()
            .is_none()
    );
    assert_eq!(
        fixture
            .nexus
            .admit_ordinary_send(request("not retained after failure"), None)
            .private_response,
        PrivateSendResponse::Down(target)
    );
    assert!(world.user_turns(&fixture).is_empty());
}

/// A reopened Nexus can settle the exact queued Sends of a historical
/// failed Refresh only when both independent teardown proofs are durable.
#[test]
fn historical_refused_refresh_keeps_gap_ids_until_both_cleanup_proofs() {
    use crate::generated::send_tool::{HandlesSendCall, SendOutcome};
    use crate::store::RecordsCreatedLaunchPane;
    use crate::store::launch_cleanup::{
        CleanupPart, CleanupStep, CompletesCleanup, KeepsLaunchCleanups,
    };
    use crate::store::opened_thread::RecordsOpenedThreads;
    use crate::store::{
        LaunchOutcome, ReadsLaunchAttempt, RecordsFlowLifecycle, RecordsLaunchOutcome,
    };
    use meta_signal_flow::{Input::ReleasePermaflow, Output::PermaflowReleased};
    use signal_flow::{DeliveryState, PrivateSendResponse, SendableMessage, SendableRequest};

    for first in [CleanupPart::Pane, CleanupPart::Thread] {
        let (mut fixture, _) = super::open_requests::resting_seat();
        let target = seat_address();
        let predecessor = super::open_requests::RESTING_SEAT;
        let request = "refused-refresh-without-proof";
        let intent = SuccessorIntent {
            address: target.clone(),
            predecessor: crate::generated::memory::Predecessor(predecessor.into()),
            succession_cause: SuccessionCause::Refresh,
            launch_request_id: signal_flow::LaunchRequestId(request.into()),
        };
        let live = {
            let _turn = fixture.nexus.dispatch_gate.lock().unwrap();
            let live = fixture.nexus.refreshing.hold(&target).unwrap();
            fixture.nexus.store.owe_successor(intent.clone()).unwrap();
            assert!(fixture.nexus.store.record_exited(predecessor).unwrap());
            live
        };
        assert_eq!(stored(&fixture).state, State::Asleep);
        let ordinary = fixture.nexus.admit_ordinary_send(
            SendRequest {
                address: target.clone(),
                sendable_message: SendableMessage::Soft(SendableRequest::Question(
                    "ordinary Send during historical gap".into(),
                )),
            },
            None,
        );
        let PrivateSendResponse::SendAccepted(ordinary) = ordinary.private_response else {
            panic!("ordinary Send must be admitted to the exact live Refresh gap");
        };
        let tool = fixture.nexus.handle_send_call(gap_tool_call(
            &target,
            "historical-gap-tool",
            "tool Send during historical gap",
        ));
        let SendOutcome::Accepted(tool) = tool else {
            panic!("tool Send must be admitted to the exact live Refresh gap");
        };
        let tool = tool.send_acceptance;

        // Stage the same durable facts that a native Bind refusal leaves:
        // a reserved Codex intent, requested pane, exact opened thread, and
        // terminal result. Neither native proof is obtainable in this fixture.
        let refusal = LaunchOutcome::ReplaceRejected(ReplaceRejection::LaunchRefused(
            signal_flow::StartRejection::NativeLaunchRefused(signal_flow::NativeLaunchRefusal {
                native_launch_stage: signal_flow::NativeLaunchStage::Bind,
                native_launch_failure: signal_flow::NativeLaunchFailure::HerdrUnreadable,
            }),
        ));
        let stage_refusal = |intent: &SuccessorIntent, thread: &str| {
            let id = &intent.launch_request_id.0;
            let mut staged = fixture.staged_launch(id, Some(&intent.predecessor.0));
            staged.profile.address = intent.address.clone();
            staged.profile.model_name.0 = "no-configured-codex-adapter".into();
            staged.composed.launch_profile = staged.profile.clone();
            staged.reserve(&fixture.nexus);
            staged.record_native_intent(&fixture.nexus);
            let store = &fixture.nexus.store;
            assert!(
                store
                    .record_created_launch_pane(staged.pane.clone())
                    .unwrap()
            );
            assert_eq!(store.request_harness_start(id).unwrap(), Some(staged.pane));
            assert!(store.record_opened_thread(id, thread).unwrap());
            let cleanup = store.begin_launch_cleanup(id, thread).unwrap();
            assert_eq!(cleanup.step(CleanupPart::Pane), CleanupStep::Pending);
            assert_eq!(cleanup.step(CleanupPart::Thread), CleanupStep::Pending);
            store.record_launch_outcome(id, refusal.clone()).unwrap();
            cleanup
        };
        stage_refusal(&intent, "01a0b22c-f00d-7000-8000-00000000f7e5");

        let unrelated = SuccessorIntent {
            address: Address {
                topic: flow_ethos::Topic("unrelatedCleanup".into()),
                ..target.clone()
            },
            predecessor: crate::generated::memory::Predecessor("other-ended".into()),
            succession_cause: SuccessionCause::Refresh,
            launch_request_id: signal_flow::LaunchRequestId("unrelated-durable-cleanup".into()),
        };
        fixture.nexus.store.seed_metaflow(Metaflow {
            address: unrelated.address.clone(),
            state: State::Asleep,
            past: flow_ethos::Past(vec![flow_ethos::FlowId(unrelated.predecessor.0.clone())]),
            queue: flow_ethos::Queue(vec![]),
        });
        fixture
            .nexus
            .store
            .owe_successor(unrelated.clone())
            .unwrap();
        let other_cleanup = stage_refusal(&unrelated, "01a0b22c-f00d-7000-8000-00000000f7e6");
        drop(live);

        // Pane information is unobservable; log every requested operation
        // so a recovery retry would be detectable even though it cannot run.
        let calls = fixture.directory.path().join("refresh-cleanup-herdr.log");
        FixtureExecutable {
            path: fixture.snapshot_program.clone(),
        }
        .install(&format!(
            "#!/bin/sh\nprintf '%s\n' \"$*\" >> '{}'\nexit 1\n",
            calls.display(),
        ));
        fixture.restarted();
        let store = &fixture.nexus.store;
        let release = || {
            assert_eq!(
                fixture
                    .nexus
                    .dispatch_meta_serially(ReleasePermaflow(target.clone()), None),
                PermaflowReleased(target.clone()),
            )
        };
        let deliveries = [&ordinary, &tool];
        let read = |acceptance: &signal_flow::SendAcceptance| {
            store
                .logical_delivery_snapshot(&acceptance.delivery_id)
                .unwrap()
                .unwrap()
        };
        let before = deliveries.map(read);
        assert!(
            before
                .iter()
                .all(|row| row.delivery_state == DeliveryState::Queued)
        );
        let attempt = store.launch_attempt(request).unwrap().unwrap();
        assert!(attempt.native_launch_binding_option.is_none());
        assert_eq!(
            attempt.launch_attempt_phase,
            signal_flow::LaunchAttemptPhase::NativeLaunchIntentRecorded
        );
        let pending = store.launch_cleanup(request).unwrap().unwrap();

        release();
        fixture.nexus.recover_wakes();
        assert_eq!(store.launch_cleanup(request).unwrap(), Some(pending));
        assert_eq!(
            store.successor_intent(&target).unwrap(),
            Some(intent.clone())
        );
        assert_eq!(deliveries.map(read), before);
        assert_eq!(stored(&fixture).queue.0.len(), 2);

        let second = match first {
            CleanupPart::Pane => CleanupPart::Thread,
            CleanupPart::Thread => CleanupPart::Pane,
        };
        let half = store.finish_cleanup_step(request, first).unwrap().unwrap();
        assert_eq!(half.step(first), CleanupStep::Done);
        assert_eq!(half.step(second), CleanupStep::Pending);
        release();
        fixture.nexus.recover_wakes();
        assert_eq!(store.launch_cleanup(request).unwrap(), Some(half));
        assert_eq!(store.successor_intent(&target).unwrap(), Some(intent));
        assert_eq!(deliveries.map(read), before);
        assert_eq!(stored(&fixture).queue.0.len(), 2);

        assert!(
            store
                .finish_cleanup_step(request, second)
                .unwrap()
                .unwrap()
                .is_complete()
        );
        fixture.nexus.recover_wakes();
        assert_eq!(store.successor_intent(&target).unwrap(), None);
        assert!(stored(&fixture).queue.0.is_empty());
        for acceptance in deliveries {
            let row = read(acceptance);
            assert_eq!(row.request_id, acceptance.request_id);
            assert_eq!(row.delivery_state, DeliveryState::Failed(Refusal::Asleep));
        }
        assert_eq!(store.launch_attempt(request).unwrap(), Some(attempt));
        assert_eq!(store.launch_outcome(request).unwrap(), Some(refusal));
        assert_eq!(
            store.successor_intent(&unrelated.address).unwrap(),
            Some(unrelated.clone())
        );
        assert_eq!(
            store
                .launch_cleanup(&unrelated.launch_request_id.0)
                .unwrap(),
            Some(other_cleanup)
        );
        assert!(
            fs::read_to_string(&calls)
                .unwrap_or_default()
                .lines()
                .all(|line| ![
                    "workspace create",
                    "agent start",
                    "agent prompt",
                    "pane close"
                ]
                .iter()
                .any(|effect| line.contains(effect)))
        );
    }
}

/// A failed Refresh with no mapped thread still owns its gap until it
/// has affirmative native absence and exact pane absence. The queue
/// keeps both Send channels' original IDs across reopen and Release.
#[test]
fn failed_refresh_without_opened_thread_requires_native_and_pane_proofs() {
    use crate::generated::send_tool::{HandlesSendCall, SendOutcome};
    use crate::store::RecordsCreatedLaunchPane;
    use crate::store::native_absence::{KeepsNativeAbsence, NativeAbsence};
    use crate::store::opened_thread::RecordsOpenedThreads;
    use crate::store::{
        LaunchOutcome, RecordsFlowLifecycle, RecordsLaunchOutcome, RecordsReplacement, Replacement,
    };
    use meta_signal_flow::{Input::ReleasePermaflow, Output::PermaflowReleased};
    use signal_flow::{
        DeliveryState, NativeLaunchFailure, NativeLaunchRefusal, NativeLaunchStage,
        PrivateSendResponse, SendableMessage, SendableRequest, StartRejection,
    };

    for affirmative in [false, true] {
        let (mut fixture, _) = super::open_requests::resting_seat();
        let target = seat_address();
        let predecessor = super::open_requests::RESTING_SEAT;
        let intent = SuccessorIntent {
            address: target.clone(),
            predecessor: crate::generated::memory::Predecessor(predecessor.into()),
            succession_cause: SuccessionCause::Refresh,
            launch_request_id: signal_flow::LaunchRequestId("no-native-refresh".into()),
        };
        let active = {
            let _turn = fixture.nexus.dispatch_gate.lock().unwrap();
            let active = fixture.nexus.refreshing.hold(&target).unwrap();
            fixture.nexus.store.owe_successor(intent.clone()).unwrap();
            assert!(fixture.nexus.store.record_exited(predecessor).unwrap());
            active
        };
        let ordinary = fixture.nexus.admit_ordinary_send(
            SendRequest {
                address: target.clone(),
                sendable_message: SendableMessage::Soft(SendableRequest::Question(
                    "ordinary Send during no-native Refresh gap".into(),
                )),
            },
            None,
        );
        let PrivateSendResponse::SendAccepted(ordinary) = ordinary.private_response else {
            panic!("ordinary Send is accepted into the exact live Refresh gap");
        };
        let SendOutcome::Accepted(tool) = fixture.nexus.handle_send_call(gap_tool_call(
            &target,
            "no-native-refresh-tool",
            "tool Send during no-native Refresh gap",
        )) else {
            panic!("tool Send is accepted into the exact live Refresh gap");
        };
        let deliveries = [&ordinary, &tool.send_acceptance];

        let request = &intent.launch_request_id;
        let mut staged = fixture.staged_launch(&request.0, Some(predecessor));
        staged.profile.address = target.clone();
        staged.composed.launch_profile = staged.profile.clone();
        fixture
            .nexus
            .store
            .record_replacement(Replacement {
                launch_request_id: request.clone(),
                predecessor: intent.predecessor.clone(),
            })
            .unwrap();
        staged.reserve(&fixture.nexus);
        staged.record_native_intent(&fixture.nexus);
        assert!(
            fixture
                .nexus
                .store
                .record_created_launch_pane(staged.pane.clone())
                .unwrap()
        );
        assert_eq!(
            fixture
                .nexus
                .store
                .request_harness_start(&request.0)
                .unwrap(),
            Some(staged.pane)
        );
        assert_eq!(fixture.nexus.store.opened_thread(&request.0).unwrap(), None);
        let refusal = StartRejection::NativeLaunchRefused(NativeLaunchRefusal {
            native_launch_stage: NativeLaunchStage::CodexThread,
            native_launch_failure: NativeLaunchFailure::AdapterRefused,
        });
        if affirmative {
            fixture
                .nexus
                .store
                .begin_native_absence(
                    request,
                    NativeAbsence::CodexThreadNotOpened,
                    refusal.clone(),
                )
                .unwrap();
        }
        let refusal = LaunchOutcome::ReplaceRejected(ReplaceRejection::LaunchRefused(refusal));
        let settle = fixture
            .nexus
            .store
            .record_launch_outcome(&request.0, refusal.clone());
        if affirmative {
            assert!(settle.is_err(), "a native-absence plan is not pane proof");
            assert_eq!(
                fixture.nexus.store.launch_outcome(&request.0).unwrap(),
                None
            );
        } else {
            // A legacy terminal refusal without an exact proof still
            // cannot release the gap.
            settle.unwrap();
        }
        drop(active);

        // The first inventory cannot rule out the exact recorded pane
        // or its agent. Only a subsequent complete empty view can.
        let calls = fixture.directory.path().join("no-native-refresh-herdr.log");
        let gone = fixture.directory.path().join("exact-pane-gone");
        FixtureExecutable {
            path: fixture.snapshot_program.clone(),
        }
        .install(&format!(
            r#"#!/bin/sh
printf '%s
' "$*" >> '{}'
case "$*" in
  *"api snapshot"*) if [ -f '{}' ]; then
    printf '%s\n' '{{"id":"cli:api:snapshot","result":{{"type":"session_snapshot","snapshot":{{"agents":[],"panes":[],"workspaces":[],"tabs":[],"layouts":[],"protocol":22,"version":"0.9.5"}}}}}}'
    exit 0
  fi
  printf '%s\n' '{{"id":"cli:api:snapshot","result":{{"type":"session_snapshot","snapshot":{{"agents":[{{}}],"panes":[{{}}],"workspaces":[],"tabs":[],"layouts":[],"protocol":22,"version":"0.9.5"}}}}}}'
  exit 0 ;;
esac
exit 1
"#,
            calls.display(),
            gone.display(),
        ));
        fixture.restarted();
        let store = &fixture.nexus.store;
        let release = || {
            assert_eq!(
                fixture
                    .nexus
                    .dispatch_meta_serially(ReleasePermaflow(target.clone()), None),
                PermaflowReleased(target.clone()),
            );
            fixture.nexus.recover_wakes();
        };
        let read = |acceptance: &signal_flow::SendAcceptance| {
            store
                .logical_delivery_snapshot(&acceptance.delivery_id)
                .unwrap()
                .unwrap()
        };
        let before = deliveries.map(read);
        assert!(
            before
                .iter()
                .all(|row| row.delivery_state == DeliveryState::Queued)
        );
        release();
        assert_eq!(
            store.successor_intent(&target).unwrap(),
            Some(intent.clone())
        );
        assert_eq!(deliveries.map(read), before);
        assert_eq!(stored(&fixture).queue.0.len(), 2);
        assert!(!store.completed_native_absence(request).unwrap());

        fs::write(&gone, "").unwrap();
        release();
        if affirmative {
            assert!(store.completed_native_absence(request).unwrap());
            assert_eq!(store.successor_intent(&target).unwrap(), None);
            assert!(stored(&fixture).queue.0.is_empty());
            for acceptance in deliveries {
                let row = read(acceptance);
                assert_eq!(row.request_id, acceptance.request_id);
                assert_eq!(row.delivery_state, DeliveryState::Failed(Refusal::Asleep));
            }
        } else {
            assert!(store.native_absence(request).unwrap().is_none());
            assert_eq!(
                store.successor_intent(&target).unwrap(),
                Some(intent.clone())
            );
            assert_eq!(deliveries.map(read), before);
            assert_eq!(stored(&fixture).queue.0.len(), 2);
        }
        let accounted = deliveries.map(read);
        release();
        assert_eq!(deliveries.map(read), accounted, "recovery is idempotent");
        assert_eq!(store.launch_outcome(&request.0).unwrap(), Some(refusal));
        assert!(
            fs::read_to_string(&calls)
                .unwrap_or_default()
                .lines()
                .all(|line| ![
                    "workspace create",
                    "agent start",
                    "agent prompt",
                    "pane close"
                ]
                .iter()
                .any(|effect| line.contains(effect))),
            "historical absence never issues a new native effect"
        );
    }
}

/// An Open refusal with no pane row keeps a Refresh gap fenced unless
/// workspace creation was affirmatively not issued. Release after reopen
/// settles the exact plan and both original Send IDs without native work.
#[test]
fn failed_refresh_without_opened_thread_requires_exact_no_pane_proof() {
    use crate::generated::send_tool::{HandlesSendCall, SendOutcome};
    use crate::store::launch_no_pane::{KeepsLaunchNoPane, NoPaneEvidence};
    use crate::store::opened_thread::RecordsOpenedThreads;
    use crate::store::{
        LaunchOutcome, RecordsFlowLifecycle, RecordsLaunchOutcome, RecordsReplacement, Replacement,
    };
    use meta_signal_flow::{Input::ReleasePermaflow, Output::PermaflowReleased};
    use signal_flow::{
        DeliveryState, NativeLaunchFailure, NativeLaunchRefusal, NativeLaunchStage,
        PrivateSendResponse, SendableMessage, SendableRequest, StartRejection,
    };

    for affirmative in [false, true] {
        let (mut fixture, world) = super::open_requests::resting_seat();
        let target = seat_address();
        let predecessor = super::open_requests::RESTING_SEAT;
        let intent = SuccessorIntent {
            address: target.clone(),
            predecessor: crate::generated::memory::Predecessor(predecessor.into()),
            succession_cause: SuccessionCause::Refresh,
            launch_request_id: signal_flow::LaunchRequestId("no-native-refresh".into()),
        };
        let active = {
            let _turn = fixture.nexus.dispatch_gate.lock().unwrap();
            let active = fixture.nexus.refreshing.hold(&target).unwrap();
            fixture.nexus.store.owe_successor(intent.clone()).unwrap();
            assert!(fixture.nexus.store.record_exited(predecessor).unwrap());
            active
        };
        let ordinary = fixture.nexus.admit_ordinary_send(
            SendRequest {
                address: target.clone(),
                sendable_message: SendableMessage::Soft(SendableRequest::Question(
                    "ordinary Send during no-native Refresh gap".into(),
                )),
            },
            None,
        );
        let PrivateSendResponse::SendAccepted(ordinary) = ordinary.private_response else {
            panic!("ordinary Send is accepted into the exact live Refresh gap");
        };
        let SendOutcome::Accepted(tool) = fixture.nexus.handle_send_call(gap_tool_call(
            &target,
            "no-native-refresh-tool",
            "tool Send during no-native Refresh gap",
        )) else {
            panic!("tool Send is accepted into the exact live Refresh gap");
        };
        let deliveries = [&ordinary, &tool.send_acceptance];

        let request = &intent.launch_request_id;
        let mut staged = fixture.staged_launch(&request.0, Some(predecessor));
        staged.profile.address = target.clone();
        staged.composed.launch_profile = staged.profile.clone();
        fixture
            .nexus
            .store
            .record_replacement(Replacement {
                launch_request_id: request.clone(),
                predecessor: intent.predecessor.clone(),
            })
            .unwrap();
        staged.reserve(&fixture.nexus);
        staged.record_native_intent(&fixture.nexus);
        assert_eq!(fixture.nexus.store.opened_thread(&request.0).unwrap(), None);
        let refusal = StartRejection::NativeLaunchRefused(NativeLaunchRefusal {
            native_launch_stage: NativeLaunchStage::Open,
            native_launch_failure: NativeLaunchFailure::AdapterRefused,
        });
        if affirmative {
            fixture
                .nexus
                .store
                .begin_launch_no_pane(
                    request,
                    NoPaneEvidence::WorkspaceProcessUnstarted,
                    refusal.clone(),
                )
                .unwrap();
        }
        let refusal = LaunchOutcome::ReplaceRejected(ReplaceRejection::LaunchRefused(refusal));
        if !affirmative {
            fixture
                .nexus
                .store
                .record_launch_outcome(&request.0, refusal.clone())
                .unwrap();
        }
        drop(active);

        fixture.restarted();
        let store = &fixture.nexus.store;
        assert_eq!(
            store.launch_outcome(&request.0).unwrap(),
            (!affirmative).then(|| refusal.clone()),
        );
        let calls_before = world.calls().lines().count();
        let release = || {
            assert_eq!(
                fixture
                    .nexus
                    .dispatch_meta_serially(ReleasePermaflow(target.clone()), None),
                PermaflowReleased(target.clone()),
            );
            fixture.nexus.recover_wakes();
        };
        let read = |acceptance: &signal_flow::SendAcceptance| {
            store
                .logical_delivery_snapshot(&acceptance.delivery_id)
                .unwrap()
                .unwrap()
        };
        let before = deliveries.map(read);
        assert!(
            before
                .iter()
                .all(|row| row.delivery_state == DeliveryState::Queued)
        );
        release();
        if affirmative {
            assert!(store.completed_launch_no_pane(request).unwrap());
            assert_eq!(store.successor_intent(&target).unwrap(), None);
            assert!(stored(&fixture).queue.0.is_empty());
            for acceptance in deliveries {
                let row = read(acceptance);
                assert_eq!(row.request_id, acceptance.request_id);
                assert_eq!(row.delivery_state, DeliveryState::Failed(Refusal::Asleep));
            }
        } else {
            assert!(store.launch_no_pane(request).unwrap().is_none());
            assert_eq!(
                store.successor_intent(&target).unwrap(),
                Some(intent.clone())
            );
            assert_eq!(deliveries.map(read), before);
            assert_eq!(stored(&fixture).queue.0.len(), 2);
        }
        let accounted = deliveries.map(read);
        release();
        assert_eq!(deliveries.map(read), accounted, "recovery is idempotent");
        assert_eq!(store.launch_outcome(&request.0).unwrap(), Some(refusal));
        assert!(!world.calls().lines().skip(calls_before).any(|line| {
            ["workspace create", "agent start", "pane close"]
                .iter()
                .any(|effect| line.contains(effect))
        }));
    }
}

/// A Claude replacement can refuse after Ack has taken the Address.
/// There is an RMW both when Close succeeded (Record.Stopped) and when
/// Close failed (settlement returns the still-held Address). In either
/// case a competing tool admission holding dispatch must finish first.
#[test]
fn claude_post_ack_refusal_handback_serializes_competing_admission() {
    use crate::event_wait::AwaitsDirectory;
    use crate::generated::send_tool::{HandlesSendCall, SendOutcome};
    use crate::sending::LaunchesDeclared;
    use crate::store::RecordsLaunchOutcome;
    use crate::store::address_hold::HoldsLaunchAddress;
    use crate::test_faults::{PausesRefusalHandback, PausesToolAdmission};
    use signal_flow::{
        DeliveryState, InstructionPrompt, LaunchRequest, PrivateSendResponse, Remembering,
        RememberingDepth, SendableMessage, SendableRequest, StartRejection,
    };
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    for close_refused in [false, true] {
        let (fixture, world) = super::open_requests::resting_seat();
        let nexus = &fixture.nexus;
        let store = &nexus.store;
        let target = seat_address();
        let state = &world.state;
        let input = nexus
            .declared_launch(LaunchRequest {
                address: target.clone(),
                remembering: Remembering::Predecessors(RememberingDepth(1)),
                instruction_prompt: InstructionPrompt("Take over at the address.".into()),
            })
            .unwrap();
        let Input::Replace(profile) = &input else {
            panic!("fixture has an exact predecessor");
        };
        let request = profile.launch_request_id.clone();
        for marker in [
            "hold-startup-prompt",
            "refuse-startup-prompt",
            "watch-close",
        ] {
            fs::write(state.join(marker), "").unwrap();
        }
        if close_refused {
            fs::write(state.join("close-refused"), "").unwrap();
        }
        let (handback_staged, commit_handback) = store.faults.hold_refusal_handback();
        let (tool_staged, commit_tool) = store.faults.hold_tool_admission();

        std::thread::scope(|scope| {
            let replacement = scope.spawn(|| nexus.dispatch_serially(input, Origin::Unbound));
            assert!(
                state.until_holds(Instant::now() + Duration::from_secs(8), &mut || {
                    state.join("startup-prompt-held").exists()
                })
            );
            let State::Awake(successor) = stored(&fixture).state else {
                panic!("Ack already took the Address");
            };
            let predecessor = super::open_requests::RESTING_SEAT;
            assert_ne!(successor.0, predecessor);
            assert_eq!(
                store
                    .flow_node(&successor.0)
                    .unwrap()
                    .unwrap()
                    .flow_lifecycle,
                FlowLifecycle::Pending
            );
            assert_eq!(
                store.address_hold(&successor.0).unwrap().unwrap().address,
                target
            );

            let ordinary = nexus.admit_ordinary_send(
                SendRequest {
                    address: target.clone(),
                    sendable_message: SendableMessage::Soft(SendableRequest::Question(
                        "ordinary before refused handback".into(),
                    )),
                },
                None,
            );
            let PrivateSendResponse::SendAccepted(ordinary) = ordinary.private_response else {
                panic!("ordinary admission must target the live Pending successor");
            };
            let call = gap_tool_call(
                &target,
                "handback-racing-tool",
                "tool races refused handback",
            );
            let tool = scope.spawn(move || {
                let _turn = nexus.dispatch_gate.lock().unwrap();
                nexus.handle_held_send_call(call)
            });
            tool_staged
                .recv_timeout(Duration::from_secs(6))
                .expect("competing tool has staged its write while holding dispatch");

            // Native Close must not wait for the blocked admission. But
            // neither Record.Stopped nor refusal settlement may read the
            // queue while that admission still has the live dispatch turn.
            fs::write(state.join("release-startup-prompt"), "").unwrap();
            let closed_outside_dispatch =
                state.until_holds(Instant::now() + Duration::from_secs(6), &mut || {
                    fs::read_to_string(state.join("close-entered"))
                        .ok()
                        .as_deref()
                        == Some("w7:p1")
                });
            let raced = handback_staged.recv_timeout(Duration::from_millis(300));
            commit_tool.send(()).unwrap();
            let SendOutcome::Accepted(tool) = tool.join().unwrap() else {
                panic!("tool admission must commit its exact ID");
            };
            match raced {
                Ok(()) => {} // Allow even a stale handback to finish before asserting.
                Err(mpsc::RecvTimeoutError::Timeout) => handback_staged
                    .recv_timeout(Duration::from_secs(6))
                    .expect("handback stages after actual tool admission commits"),
                Err(other) => panic!("handback witness failed: {other:?}"),
            }
            commit_handback.send(()).unwrap();
            let response = replacement.join().unwrap();
            assert!(closed_outside_dispatch, "native Close held dispatch");
            let Output::ReplaceRejected(ReplaceRejection::LaunchRefused(
                StartRejection::NativeLaunchRefused(refusal),
            )) = response
            else {
                panic!("actual Claude startup refused: {response:?}");
            };
            assert_eq!(
                refusal.native_launch_stage,
                signal_flow::NativeLaunchStage::Confirm
            );
            assert_eq!(
                store
                    .flow_node(&successor.0)
                    .unwrap()
                    .unwrap()
                    .flow_lifecycle,
                if close_refused {
                    FlowLifecycle::Pending
                } else {
                    FlowLifecycle::Stopped
                },
            );
            assert!(store.address_hold(&successor.0).unwrap().is_none());
            assert!(store.launch_outcome(&request.0).unwrap().is_some());
            let now = stored(&fixture);
            assert_eq!(
                now.state,
                State::Awake(flow_ethos::FlowId(predecessor.into()))
            );
            assert_eq!(
                now.queue.0.len(),
                2,
                "handback must not overwrite the admission"
            );
            for accepted in [ordinary, tool.send_acceptance] {
                assert_eq!(
                    now.queue
                        .0
                        .iter()
                        .filter(|entry| {
                            entry.request_id == accepted.request_id
                                && entry.delivery_id == accepted.delivery_id
                        })
                        .count(),
                    1,
                );
                let durable = store
                    .logical_delivery_snapshot(&accepted.delivery_id)
                    .unwrap()
                    .unwrap();
                assert_eq!(durable.request_id, accepted.request_id);
                assert_eq!(durable.delivery_state, DeliveryState::Queued);
            }
            assert_eq!(
                raced,
                Err(mpsc::RecvTimeoutError::Timeout),
                "stale handback staged while another thread held dispatch"
            );
        });
    }
}

/// Once inner Start drops its live replacement lease, its failed Close
/// must already have handed the Address back. Stop the outer wrapper at
/// that exact seam; neither Send may see a false Down while it waits.
#[test]
fn claude_failed_close_hands_back_before_its_live_replacement_lease_ends() {
    use crate::event_wait::AwaitsDirectory;
    use crate::generated::send_tool::{HandlesSendCall, SendOutcome};
    use crate::sending::LaunchesDeclared;
    use crate::store::address_hold::HoldsLaunchAddress;
    use crate::store::{LaunchOutcome, RecordsLaunchOutcome};
    use crate::test_faults::PausesOuterReplacement;
    use signal_flow::{
        DeliveryState, InstructionPrompt, LaunchRequest, PrivateSendResponse, Remembering,
        RememberingDepth, SendableMessage, SendableRequest,
    };
    use std::time::{Duration, Instant};

    let (fixture, world) = super::open_requests::resting_seat();
    let nexus = &fixture.nexus;
    let store = &nexus.store;
    let target = seat_address();
    let predecessor = super::open_requests::RESTING_SEAT;
    let input = nexus
        .declared_launch(LaunchRequest {
            address: target.clone(),
            remembering: Remembering::Predecessors(RememberingDepth(1)),
            instruction_prompt: InstructionPrompt("Take over at the address.".into()),
        })
        .unwrap();
    let Input::Replace(profile) = &input else {
        panic!("fixture has an exact predecessor");
    };
    let request = profile.launch_request_id.clone();
    let state = &world.state;
    for marker in [
        "hold-startup-prompt",
        "refuse-startup-prompt",
        "watch-close",
        "close-refused",
    ] {
        fs::write(state.join(marker), "").unwrap();
    }
    let (inner_returned, resume_outer) = store.faults.hold_outer_replacement();

    std::thread::scope(|scope| {
        let replacement = scope.spawn(|| nexus.dispatch_serially(input, Origin::Unbound));
        assert!(
            state.until_holds(Instant::now() + Duration::from_secs(8), &mut || {
                state.join("startup-prompt-held").exists()
            })
        );
        let State::Awake(successor) = stored(&fixture).state else {
            panic!("Ack already took the Address");
        };
        assert_ne!(successor.0, predecessor);
        assert!(store.address_hold(&successor.0).unwrap().is_some());
        fs::write(state.join("release-startup-prompt"), "").unwrap();
        inner_returned
            .recv_timeout(Duration::from_secs(8))
            .expect("inner Start returned; outer Replace cannot settle");

        let ordinary = nexus.admit_ordinary_send(
            SendRequest {
                address: target.clone(),
                sendable_message: SendableMessage::Soft(SendableRequest::Question(
                    "ordinary at the inner return".into(),
                )),
            },
            None,
        );
        let tool = nexus.handle_send_call(gap_tool_call(
            &target,
            "failed-close-at-inner-return",
            "tool at the inner return",
        ));
        let at_inner_return = stored(&fixture);
        let terminal = store.launch_outcome(&request.0).unwrap();
        resume_outer.send(()).unwrap();
        let response = replacement.join().unwrap();

        let PrivateSendResponse::SendAccepted(ordinary) = ordinary.private_response else {
            panic!(
                "inner Start exposed false Down to ordinary Send: {:?}",
                ordinary.private_response
            );
        };
        let SendOutcome::Accepted(tool) = tool else {
            panic!("inner Start exposed false Down to tool Send: {tool:?}");
        };
        let Some(LaunchOutcome::ReplaceRejected(rejection)) = terminal else {
            panic!("handback had not settled at inner return: {terminal:?}");
        };
        assert_eq!(response, Output::ReplaceRejected(rejection));
        assert_eq!(
            fs::read_to_string(state.join("close-entered")).unwrap(),
            "w7:p1"
        );
        assert_eq!(
            store
                .flow_node(&successor.0)
                .unwrap()
                .unwrap()
                .flow_lifecycle,
            FlowLifecycle::Pending
        );
        assert!(store.address_hold(&successor.0).unwrap().is_none());
        assert_eq!(
            at_inner_return.state,
            State::Awake(flow_ethos::FlowId(predecessor.into()))
        );
        let final_queue = stored(&fixture).queue;
        assert_eq!(at_inner_return.queue.0.len(), 2);
        assert_eq!(final_queue, at_inner_return.queue);
        for accepted in [ordinary, tool.send_acceptance] {
            assert_eq!(
                final_queue
                    .0
                    .iter()
                    .filter(|entry| {
                        entry.request_id == accepted.request_id
                            && entry.delivery_id == accepted.delivery_id
                    })
                    .count(),
                1
            );
            let durable = store
                .logical_delivery_snapshot(&accepted.delivery_id)
                .unwrap()
                .unwrap();
            assert_eq!(durable.request_id, accepted.request_id);
            assert_eq!(durable.delivery_state, DeliveryState::Queued);
        }
    });
}

/// A Send admitted while Refresh is in its native successor-start gap is
/// retained on the exact predecessor address and does not wait on the global
/// dispatch turn.  The fake Claude helper's start latch gives this a bounded,
/// deterministic native boundary.
#[test]
fn a_send_is_admitted_during_refresh_native_successor_start() {
    use crate::fixture_executable::{HoldsLatch, Latch};
    use crate::generated::send_tool::{HandlesSendCall, SendOutcome};
    use crate::store::RegistersFlowIdentity;
    use signal_flow::{PrivateSendResponse, SendableMessage, SendableRequest};
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    let (fixture, world) = super::open_requests::resting_seat();
    let target = seat_address();
    let unrelated = Address {
        topic: flow_ethos::Topic("independent".into()),
        ..target.clone()
    };
    let mut other = fixture
        .nexus
        .store
        .flow_node(super::open_requests::RESTING_SEAT)
        .unwrap()
        .unwrap();
    other.flow_id = flow_ethos::FlowId("unrelated".into());
    other.session_id.0.clear();
    fixture.nexus.store.register_flow(other.clone()).unwrap();
    fixture.nexus.store.seed_metaflow(Metaflow {
        address: unrelated.clone(),
        state: State::Awake(other.flow_id),
        past: flow_ethos::Past(Vec::new()),
        queue: flow_ethos::Queue(Vec::new()),
    });
    declare_many(&fixture, vec![target.clone(), unrelated.clone()]);

    // HOLD_START in the shared script is for HarnessReset (native resume) only.
    // Gate Refresh's actual successor creation instead, after native intent.
    let entered = world.state.join("refresh-open-held");
    let release = Latch::closed(world.state.join("release-refresh-open"));
    let script = fs::read_to_string(&fixture.snapshot_program).unwrap();
    let pattern = r#"  *"workspace create"*)"#;
    assert!(script.contains(pattern));
    FixtureExecutable { path: fixture.snapshot_program.clone() }.install(
        &script.replacen(
            pattern,
            &format!(
                "{pattern}\n    : > \"$S/refresh-open-held\"\n    timeout 20 sh -c ': < \"$0\"' \"$S/release-refresh-open\" || exit 1"
            ),
            1,
        ),
    );

    std::thread::scope(|scope| {
        let refresh = scope.spawn(|| {
            fixture
                .nexus
                .dispatch_serially(Input::Refresh(target.clone()), Origin::Unbound)
        });
        let deadline = Instant::now() + Duration::from_secs(5);
        while !entered.exists() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(10));
        }
        let at_gap = entered.exists();
        let (reply, received) = mpsc::channel();
        for recipient in [target.clone(), unrelated.clone()] {
            let reply = reply.clone();
            let nexus = &fixture.nexus;
            scope.spawn(move || {
                let answer = nexus.admit_ordinary_send(
                    SendRequest {
                        address: recipient,
                        sendable_message: SendableMessage::Soft(SendableRequest::Notice(
                            "during refresh native gap".into(),
                        )),
                    },
                    None,
                );
                let _ = reply.send(answer.private_response);
            });
        }
        let (tool_reply, tool_received) = mpsc::channel();
        for (recipient, id) in [
            (target.clone(), "tool-target"),
            (unrelated.clone(), "tool-unrelated"),
        ] {
            let reply = tool_reply.clone();
            let nexus = &fixture.nexus;
            scope.spawn(move || {
                let turn = nexus.dispatch_gate.lock().unwrap();
                let outcome = nexus.handle_held_send_call(gap_tool_call(&recipient, id, id));
                drop(turn);
                let _ = reply.send((recipient, outcome));
            });
        }
        let answers = [
            received.recv_timeout(Duration::from_secs(5)),
            received.recv_timeout(Duration::from_secs(5)),
        ];
        let tool_answers = [
            tool_received.recv_timeout(Duration::from_secs(5)),
            tool_received.recv_timeout(Duration::from_secs(5)),
        ];
        let queued_on_target = stored(&fixture).queue.0.len();
        let queued_on_unrelated = fixture
            .nexus
            .store
            .metaflow(&unrelated)
            .unwrap()
            .unwrap()
            .queue
            .0
            .len();
        release.release();
        let result = refresh.join().unwrap();
        assert!(
            at_gap,
            "refresh did not reach gated native successor creation"
        );
        assert!(
            answers
                .iter()
                .all(|answer| matches!(answer, Ok(PrivateSendResponse::SendAccepted(_)))),
            "both Sends must be admitted before native release: {answers:?}"
        );
        assert!(
            tool_answers.iter().all(|answer| matches!(
                answer, Ok((at, SendOutcome::Accepted(accepted))) if accepted.target.0 == *at
            )),
            "both tool Sends must be admitted before native release: {tool_answers:?}"
        );
        assert_eq!(queued_on_target, 2);
        assert_eq!(queued_on_unrelated, 2);
        assert!(
            matches!(result, Output::ReapPending(_) | Output::Refreshed(_)),
            "{result:?}"
        );
    });
}

#[test]
fn force_assign_preempts_an_explicit_refresh_in_open() {
    use crate::fixture_executable::{HoldsLatch, Latch};
    use crate::store::force_assign::PlacesForcedSeats;
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    let (mut fixture, world) = super::open_requests::resting_seat();
    let target = seat_address();
    let old = stored(&fixture).state;
    let entered = world.state.join("refresh-open-held");
    let release = Latch::closed(world.state.join("release-refresh-open"));
    let script = fs::read_to_string(&fixture.snapshot_program).unwrap();
    let pattern = r#"  *"workspace create"*)"#;
    assert!(script.contains(pattern));
    let snapshot = r#"  *"api snapshot"*)"#;
    assert!(script.contains(snapshot));
    FixtureExecutable { path: fixture.snapshot_program.clone() }.install(
        &script.replacen(
            pattern,
            &format!(
                "{pattern}
    : > \"$S/refresh-open-held\"
    timeout 20 sh -c ': < \"$0\"' \"$S/release-refresh-open\" || exit 1"
            ),
            1,
        ).replacen(
            snapshot,
            &format!(
                r#"{snapshot}
    if [ -f "$S/refresh-open-held" ]; then
      printf '%s\n' '{{"result":{{"snapshot":{{"panes":[{{"pane_id":"w7:p1","terminal_id":"term-fresh"}}],"agents":[]}}}}}}'
      exit 0
    fi"#
            ),
            1,
        ),
    );
    let original = fixture.nexus.herdr.flow_id_executable.clone();
    let identity = fixture.directory.path().join("force-claim");
    FixtureExecutable { path: identity.clone() }.install(&format!(
        "#!/bin/sh\nif [ \"$5\" = 'manual-refresh-seat' ]; then printf 'cccccc\\n'; else exec '{}' \"$@\"; fi\n",
        original.display()
    ));
    fixture.nexus.herdr.flow_id_executable = identity;

    std::thread::scope(|scope| {
        let refresh = scope.spawn(|| {
            fixture
                .nexus
                .dispatch_serially(Input::Refresh(target.clone()), Origin::Unbound)
        });
        let until = Instant::now() + Duration::from_secs(5);
        while !entered.exists() && Instant::now() < until && !refresh.is_finished() {
            std::thread::sleep(Duration::from_millis(5));
        }
        if !entered.exists() {
            release.release();
            panic!("Refresh never issued Open: {:?}", refresh.join().unwrap());
        }
        let intent = fixture
            .nexus
            .store
            .successor_intent(&target)
            .unwrap()
            .unwrap();
        let mut call = super::assignment_call(&target, "w7:p1", "manual-refresh-seat");
        let meta_signal_flow::Input::ForceAssign(request) = &mut call else {
            unreachable!()
        };
        request.seat_pane.herdr_session_name =
            signal_flow::HerdrSessionName("fixture-session".into());
        let (answer, receipt) = mpsc::channel();
        let nexus = &fixture.nexus;
        scope.spawn(move || {
            answer
                .send(nexus.dispatch_meta_serially(call, Some(super::adoption_resolver())))
                .unwrap();
        });
        let before_open_finished = receipt.recv_timeout(Duration::from_secs(3));
        release.release();
        assert!(
            matches!(
                before_open_finished,
                Ok(meta_signal_flow::Output::ForceAssigned(_))
            ),
            "{before_open_finished:?}"
        );
        let answer = refresh.join().unwrap();
        assert!(matches!(answer, Output::RefreshRejected(_)), "{answer:?}");
        assert!(
            fixture
                .nexus
                .store
                .successor_intent(&target)
                .unwrap()
                .is_none()
        );
        assert!(
            fixture
                .nexus
                .store
                .launch_revoked(&intent.launch_request_id.0)
                .unwrap()
        );
    });
    let after = stored(&fixture);
    assert_ne!(after.state, old);
    assert_eq!(
        after.state,
        State::Awake(flow_ethos::FlowId("cccccc".into()))
    );
    let log = world.calls();
    assert!(!log.contains("agent start"), "{log}");
    assert!(!log.contains("pane close"), "{log}");
}

/// The seat's metaflow is declared OneShot, with modules the fixture
/// context verifies, so a wake can compose its successor.
fn declare(fixture: &NexusFixture, at: Address) {
    declare_many(fixture, vec![at]);
}

fn declare_many(fixture: &NexusFixture, addresses: Vec<Address>) {
    let declarations: Vec<ConfigureMetaflow> = addresses
        .into_iter()
        .map(|address| ConfigureMetaflow {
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
            continuity: Continuity::OneShot,
            refresh_mode: meta_signal_flow::RefreshMode::Automatic,
            purpose: meta_signal_flow::Purpose(String::new()),
            records: meta_signal_flow::Records(vec![]),
        })
        .collect();
    fixture
        .nexus
        .store
        .configure_change(declarations.fixture_domains())
        .expect("fixture names are registered");
    fixture
        .nexus
        .store
        .configure_change(ConfigurationChange::Metaflows(declarations))
        .expect("metaflows declared");
}

/// The Claude seat Awake at the Secondary address, its pane live in Herdr,
/// holding `queue`.
fn awake_seat(fixture: &NexusFixture, queue: Vec<Request>) {
    claude_seat(fixture, 40_000);
    fixture.nexus.store.seed_metaflow(Metaflow {
        address: seat_address(),
        state: State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into())),
        past: flow_ethos::Past(vec![]),
        queue: flow_ethos::Queue(
            queue
                .into_iter()
                .enumerate()
                .map(|(index, request)| signal_flow::QueueEntry {
                    delivery_id: flow_ethos::DeliveryId(100 + index as i64),
                    request_id: flow_ethos::RequestId("test".into()),
                    sent_by: SentBy::Unknown,
                    delivery: flow_ethos::Delivery::Queue,
                    message: Message::Soft(request),
                })
                .collect(),
        ),
    });
}

fn stored(fixture: &NexusFixture) -> Metaflow {
    fixture
        .nexus
        .store
        .metaflow(&seat_address())
        .expect("metaflow readable")
        .expect("metaflow held")
}

fn closed(fixture: &NexusFixture) -> bool {
    ["herdr-operations.log", "herdr-calls.log"]
        .into_iter()
        .any(|name| {
            fs::read_to_string(fixture.directory.path().join(name))
                .unwrap_or_default()
                .contains("pane close w1:p3")
        })
}

fn lifecycle(fixture: &NexusFixture) -> FlowLifecycle {
    fixture
        .nexus
        .store
        .flow_node(CLAUDE_SEAT)
        .unwrap()
        .expect("the flow's row is kept")
        .flow_lifecycle
}

fn requests(metaflow: &Metaflow) -> Vec<Request> {
    metaflow
        .queue
        .0
        .iter()
        .map(|entry| match &entry.message {
            Message::HardAbrupt(request)
            | Message::MiddleAbrupt(request)
            | Message::Soft(request) => request.clone(),
        })
        .collect()
}

/// An explicit Refresh always starts the successor itself, even when an
/// OneShot metaflow holds only Notices. The Notice keeps its original
/// queue identity for the successor, and nothing is typed into the ending
/// flow.
#[test]
fn an_explicit_refresh_starts_an_on_demand_successor_for_notices() {
    let notice_id = flow_ethos::DeliveryId(101);
    let notice_request = flow_ethos::RequestId("n0t1".into());
    let (fixture, _) = refreshable_with_queue(
        Continuity::OneShot,
        vec![signal_flow::QueueEntry {
            delivery_id: notice_id,
            request_id: notice_request.clone(),
            sent_by: SentBy::Unknown,
            delivery: Delivery::Queue,
            message: Message::Soft(Request::Notice("Kept for the successor.".into())),
        }],
        true,
    );
    fixture
        .nexus
        .store
        .configure_change(ConfigurationChange::AmendAtAddress(
            meta_signal_flow::AmendAtAddress_Data {
                address: seat_address(),
                change: meta_signal_flow::Change::RefreshMode(
                    meta_signal_flow::RefreshMode::Manual,
                ),
            },
        ))
        .unwrap();

    let refreshed = fixture
        .nexus
        .dispatch_serially(Input::Refresh(seat_address()), Origin::Unbound);
    assert!(
        matches!(&refreshed, Output::ReapPending(pending)
            if pending.address == seat_address()
                && pending.predecessor.0.0 == CLAUDE_SEAT),
        "{refreshed:?}"
    );
    super::reaping::finish_owned_reaps(&fixture);
    assert!(closed(&fixture), "the predecessor's pane is closed");
    assert!(
        fixture.typed().is_none(),
        "the ending flow is given no turn"
    );
    assert_eq!(lifecycle(&fixture), FlowLifecycle::Stopped);
    let metaflow = stored(&fixture);
    assert_eq!(
        metaflow.state,
        State::Awake(flow_ethos::FlowId("908786".into())),
        "the explicit Refresh starts its successor"
    );
    assert_eq!(
        metaflow.past,
        flow_ethos::Past(vec![flow_ethos::FlowId(CLAUDE_SEAT.to_owned())])
    );
    assert_eq!(metaflow.queue.0.len(), 1);
    assert_eq!(metaflow.queue.0[0].delivery_id, notice_id);
    assert_eq!(metaflow.queue.0[0].request_id, notice_request);
    assert_eq!(
        requests(&metaflow),
        vec![Request::Notice("Kept for the successor.".into())]
    );
    assert!(
        !fixture.nexus.waking.is_waking(&seat_address()),
        "the lock is released"
    );
}

/// A metaflow that is not Awake has no flow to end: an Asleep one, and one
/// declared but never held, are refused NotAwake; an Address neither held
/// nor declared is unknown.
#[test]
fn a_refresh_of_a_metaflow_not_awake_is_refused_not_awake() {
    let fixture = NexusFixture::new();
    fixture.accept_pane_operations(
        vec![claude_agent(&fixture)],
        PromptFixture::Prompted("w1:p3"),
    );
    claude_seat(&fixture, 40_000);
    let asleep = Metaflow {
        address: seat_address(),
        state: State::Asleep,
        past: flow_ethos::Past(vec![flow_ethos::FlowId(CLAUDE_SEAT.into())]),
        queue: flow_ethos::Queue(vec![]),
    };
    fixture.nexus.store.seed_metaflow(asleep.clone());
    assert_eq!(
        fixture.nexus.dispatch(Input::Refresh(seat_address())),
        Output::RefreshRejected(RefreshRejection::NotAwake)
    );
    assert_eq!(stored(&fixture), asleep, "nothing is written");

    let declared = address(Model::Luna);
    declare(&fixture, declared.clone());
    assert_eq!(
        fixture.nexus.dispatch(Input::Refresh(declared)),
        Output::RefreshRejected(RefreshRejection::NotAwake)
    );

    let unknown = address(Model::Terra);
    assert_eq!(
        fixture.nexus.dispatch(Input::Refresh(unknown.clone())),
        Output::Refused(Refusal::Unknown(Unknown_Data::Address(unknown)))
    );
    assert!(!closed(&fixture));
}

/// While a refresh or a wake holds the metaflow, another refresh is refused
/// Locked and changes nothing; once the hold is released it runs.
#[test]
fn a_refresh_is_refused_locked_while_another_holds_the_metaflow() {
    let (fixture, _) = refreshable_with_queue(Continuity::OneShot, vec![], true);

    let held = fixture
        .nexus
        .waking
        .hold(&seat_address())
        .expect("the first hold is taken");
    assert_eq!(
        fixture
            .nexus
            .dispatch_serially(Input::Refresh(seat_address()), Origin::Unbound),
        Output::RefreshRejected(RefreshRejection::Locked)
    );
    assert!(!closed(&fixture), "nothing is closed while the hold stands");
    assert_eq!(
        stored(&fixture).state,
        State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into()))
    );
    assert_eq!(lifecycle(&fixture), FlowLifecycle::Active);

    drop(held);
    let refreshed = fixture
        .nexus
        .dispatch_serially(Input::Refresh(seat_address()), Origin::Unbound);
    assert!(matches!(refreshed, Output::ReapPending(_)), "{refreshed:?}");
    super::reaping::finish_owned_reaps(&fixture);
    assert_eq!(
        stored(&fixture).state,
        State::Awake(flow_ethos::FlowId("908786".into()))
    );
}

/// An explicit Refresh with no queue may compose an independently empty
/// Simplified successor. It opens and confirms that successor dry: no filler
/// prompt is invented before or after reopening the Nexus.
#[test]
fn an_explicit_refresh_confirms_an_empty_simplified_successor_dry() {
    let (mut fixture, world) = super::open_requests::resting_seat();
    std::fs::remove_file(fixture.directory.path().join("flows/abc123/handover.md"))
        .expect("the predecessor has no handover input");
    fixture
        .nexus
        .store
        .configure_change(ConfigurationChange::AmendAtAddress(
            meta_signal_flow::AmendAtAddress_Data {
                address: seat_address(),
                change: meta_signal_flow::Change::Kind(signal_flow::FlowKind::Simplified),
            },
        ))
        .unwrap();

    let refreshed = fixture
        .nexus
        .dispatch_serially(Input::Refresh(seat_address()), Origin::Unbound);
    let Output::ReapPending(pending) = refreshed else {
        panic!("the explicit Refresh confirms its dry successor: {refreshed:?}")
    };
    assert_eq!(world.claude_starts(), 1, "{}", world.calls());
    assert!(world.user_turns(&fixture).is_empty(), "no filler prompt");
    assert_eq!(
        fixture
            .nexus
            .store
            .flow_node(&pending.launched.flow_id.0)
            .unwrap()
            .expect("the dry successor is registered")
            .flow_lifecycle,
        FlowLifecycle::Active
    );

    fixture.restarted();
    assert!(
        world.user_turns(&fixture).is_empty(),
        "reopening a dry successor types nothing"
    );
}

/// An explicit Refresh of an OneShot metaflow with no queue and no owed
/// successor creates and confirms exactly one successor itself. The predecessor
/// is never given another turn and is reaped only after the successor is Awake.
#[test]
fn an_explicit_refresh_with_no_queue_creates_its_successor() {
    const ENDING: &str = "abc123";
    let (fixture, world) = super::open_requests::resting_seat();
    fixture
        .nexus
        .store
        .configure_change(ConfigurationChange::AmendAtAddress(
            meta_signal_flow::AmendAtAddress_Data {
                address: seat_address(),
                change: meta_signal_flow::Change::Continuity(Continuity::OneShot),
            },
        ))
        .unwrap();
    assert!(stored(&fixture).queue.0.is_empty());
    assert_eq!(
        fixture
            .nexus
            .store
            .successor_intent(&seat_address())
            .unwrap(),
        None,
        "no earlier event owes a successor"
    );

    let refreshed = fixture
        .nexus
        .dispatch_serially(Input::Refresh(seat_address()), Origin::Unbound);
    assert!(
        matches!(&refreshed, Output::ReapPending(pending)
            if pending.predecessor.0.0 == ENDING
                && pending.launched.flow_id.0 != ENDING
                && pending.reap_standing == signal_flow::ReapStanding::Owed),
        "{refreshed:?}"
    );
    assert_eq!(world.claude_starts(), 1, "{}", world.calls());
    let successor = stored(&fixture);
    assert!(
        matches!(&successor.state, State::Awake(flow_id) if flow_id.0 != ENDING),
        "the confirmed successor is current: {successor:?}"
    );
    assert!(successor.queue.0.is_empty());
    assert_eq!(
        fixture
            .nexus
            .store
            .successor_intent(&seat_address())
            .unwrap(),
        None,
        "confirmation gives the successor intent"
    );
    assert!(fixture.typed().is_none(), "the predecessor gets no turn");

    assert!(
        !world.calls().contains("pane close w1:p3"),
        "the owned reap, not Refresh, closes the predecessor"
    );
    assert_eq!(
        fixture
            .nexus
            .store
            .flow_node(ENDING)
            .unwrap()
            .expect("the predecessor row remains")
            .flow_lifecycle,
        FlowLifecycle::Stopped
    );
}

/// The fixture Herdr's answer to `pane close` becomes `answer`, a shell
/// fragment run in its place.
pub(super) fn close_answers(fixture: &NexusFixture, answer: &str) {
    let script = fs::read_to_string(&fixture.snapshot_program).expect("fixture Herdr");
    let pattern = "  \"pane close\"|\"pane send-keys\"|\"agent wait\")";
    assert!(script.contains(pattern), "{script}");
    FixtureExecutable {
        path: fixture.snapshot_program.clone(),
    }
    .install(&script.replacen(
        pattern,
        &format!("  \"pane close\") {answer} ;;\n{pattern}"),
        1,
    ));
}

/// The Herdr calls the replacement fixture logged that would type into a
/// pane.
fn typing_calls(fixture: &NexusFixture) -> Vec<String> {
    fs::read_to_string(fixture.directory.path().join("herdr-calls.log"))
        .unwrap_or_default()
        .lines()
        .filter(|call| {
            call.contains("agent prompt")
                || call.contains("send-keys")
                || call.contains("send-text")
        })
        .map(str::to_owned)
        .collect()
}

/// The Claude seat Awake at the Secondary address, its metaflow declared
/// as `continuity`, holding one Order queued with `delivery`, and its
/// successor staged so a Replace of `LaunchProfile` resumes it and finds it
/// confirmed.
pub(super) fn refreshable_with_successor(
    continuity: Continuity,
    delivery: Delivery,
) -> (NexusFixture, signal_flow::LaunchProfile) {
    refreshable_with_staged_successor(continuity, delivery, true, false)
}

/// As [`refreshable_with_successor`], the successor's receipt written only
/// when `confirmed`: without it the successor's launch stays ambiguous.
fn refreshable_with_staged_successor(
    continuity: Continuity,
    delivery: Delivery,
    confirmed: bool,
    ordered: bool,
) -> (NexusFixture, signal_flow::LaunchProfile) {
    refreshable_with_queue_and_order(
        continuity,
        vec![signal_flow::QueueEntry {
            delivery_id: flow_ethos::DeliveryId(102),
            request_id: flow_ethos::RequestId("test".into()),
            sent_by: SentBy::Unknown,
            delivery: delivery.clone(),
            message: match &delivery {
                Delivery::Wake => signal_flow::Message::MiddleAbrupt(signal_flow::Request::Order(
                    "For the successor.".into(),
                )),
                Delivery::Queue => signal_flow::Message::Soft(signal_flow::Request::Order(
                    "For the successor.".into(),
                )),
            },
        }],
        confirmed,
        ordered,
    )
}

/// An Awake predecessor and a staged successor, with exactly `queue` kept
/// on their metaflow. This lets Refresh tests distinguish a successor owed
/// by the explicit operation from one owed by queued waking work.
fn refreshable_with_queue(
    continuity: Continuity,
    queue: Vec<signal_flow::QueueEntry>,
    confirmed: bool,
) -> (NexusFixture, signal_flow::LaunchProfile) {
    refreshable_with_queue_and_order(continuity, queue, confirmed, false)
}

fn refreshable_with_queue_and_order(
    continuity: Continuity,
    queue: Vec<signal_flow::QueueEntry>,
    confirmed: bool,
    ordered: bool,
) -> (NexusFixture, signal_flow::LaunchProfile) {
    let fixture = NexusFixture::new();
    claude_seat(&fixture, 40_000);
    let mut successor = staged_refresh_successor(&fixture);
    if ordered {
        use crate::generated::memory::{OrderedLaunch, OrderedReplacement, ReplacementOrder};
        use crate::store::ordered_replacement::OrdersReplacements;
        fixture
            .nexus
            .store
            .order_replacement(OrderedReplacement {
                address: seat_address(),
                predecessor: crate::generated::memory::Predecessor(CLAUDE_SEAT.into()),
                replacement_order: ReplacementOrder::Launch(Box::new(OrderedLaunch {
                    launch_profile: successor.request(),
                    origin: successor.origin.clone(),
                    prompt_sha256: crate::generated::memory::PromptSha256(
                        successor
                            .composed
                            .first_prompt_payload
                            .prompt_sha256
                            .0
                            .clone(),
                    ),
                })),
            })
            .unwrap();
    }
    successor.stage_to_ambiguity(&fixture.nexus);
    if confirmed {
        successor.write_receipt();
    }
    declare_seat(
        &fixture,
        continuity,
        vec!["spirit:core:0".into(), "intent:flow:0".into()],
    );
    fixture.nexus.store.seed_metaflow(Metaflow {
        address: seat_address(),
        state: State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into())),
        past: flow_ethos::Past(vec![]),
        queue: flow_ethos::Queue(queue),
    });
    owe_staged_successor(&fixture);
    fixture.herdr_for_replacement_showing(0, vec![claude_agent(&fixture)]);
    (fixture, successor.request())
}

/// A refresh of a Maintained metaflow, or of one whose queue holds a request
/// that asks for a wake, starts the successor in the same event: it is
/// started and its receipt confirmed before the ending flow is reaped, the
/// metaflow is Awake as it, the queue is its successor's, and the answer
/// still names the flow that ended. Nothing is typed into the ending flow.
#[test]
fn a_refresh_owed_a_successor_starts_it_before_the_ending_flow_is_reaped() {
    for (continuity, delivery) in [
        (Continuity::Maintained, flow_ethos::Delivery::Queue),
        (Continuity::OneShot, flow_ethos::Delivery::Wake),
    ] {
        let (fixture, _) = refreshable_with_successor(continuity.clone(), delivery.clone());
        // The successor started and receives; the ending flow's reap is owed
        // and answered pending at once, and its worker closes its pane.
        let refreshed = fixture.nexus.dispatch(Input::Refresh(seat_address()));
        assert!(
            matches!(
                &refreshed,
                Output::ReapPending(pending)
                    if pending.address == seat_address()
                        && pending.predecessor.0.0 == CLAUDE_SEAT
                        && pending.reap_standing == signal_flow::ReapStanding::Owed
            ),
            "{continuity:?} {delivery:?}: {refreshed:?}"
        );
        super::reaping::finish_owned_reaps(&fixture);
        let metaflow = stored(&fixture);
        assert_eq!(
            metaflow.state,
            State::Awake(flow_ethos::FlowId("908786".into())),
            "the successor is Awake: {continuity:?} {delivery:?}"
        );
        assert_eq!(
            metaflow.past,
            flow_ethos::Past(vec![flow_ethos::FlowId(CLAUDE_SEAT.to_owned())])
        );
        assert!(
            typing_calls(&fixture)
                .iter()
                .all(|call| !call.contains("w1:p3")),
            "nothing is typed into the ending flow: {:?}",
            typing_calls(&fixture)
        );
        // The queue is the successor's: a Soft request waits for its idle
        // event, a MiddleAbrupt one is handed to it at once.
        let kept_for_the_successor = match delivery {
            flow_ethos::Delivery::Queue => vec![Request::Order("For the successor.".into())],
            flow_ethos::Delivery::Wake => Vec::new(),
        };
        assert_eq!(
            requests(&metaflow),
            kept_for_the_successor,
            "{continuity:?} {delivery:?}"
        );
        assert_eq!(lifecycle(&fixture), FlowLifecycle::Stopped);
        assert!(
            fs::read_to_string(fixture.directory.path().join("herdr-calls.log"))
                .unwrap_or_default()
                .contains("pane close w1:p3"),
            "the ending flow's pane is closed"
        );
        assert_eq!(
            fixture
                .nexus
                .store
                .successor_intent(&seat_address())
                .unwrap(),
            None,
            "the successor owed is given"
        );
        assert!(!fixture.nexus.waking.is_waking(&seat_address()));
    }
}

/// A refresh whose owed successor's launch is still ambiguous when the
/// confirmation wait ends answers SuccessorUnconfirmed, never Locked: the
/// ending flow stays Awake, live and unreaped, the successor stays owed,
/// and the lock is released.
#[test]
fn a_refresh_whose_successor_stays_unconfirmed_answers_successor_unconfirmed() {
    let (fixture, _) = refreshable_with_queue(Continuity::OneShot, vec![], false);
    assert_eq!(
        fixture.nexus.dispatch(Input::Refresh(seat_address())),
        Output::RefreshRejected(RefreshRejection::SuccessorUnconfirmed)
    );
    assert_eq!(
        stored(&fixture).state,
        State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into()))
    );
    assert_eq!(lifecycle(&fixture), FlowLifecycle::Active);
    assert!(
        !fs::read_to_string(fixture.directory.path().join("herdr-calls.log"))
            .unwrap_or_default()
            .contains("pane close w1:p3"),
        "the ending flow's pane stays open"
    );
    assert!(
        fixture
            .nexus
            .store
            .successor_intent(&seat_address())
            .unwrap()
            .is_some(),
        "the successor stays owed"
    );
    assert!(!fixture.nexus.waking.is_waking(&seat_address()));
}

#[test]
fn force_assign_after_ambiguous_refresh_hands_over_once_without_ending_the_predecessor() {
    settle_ambiguous_refresh_handover(AmbiguousPlacement::Unassigned);
}

#[test]
fn force_assign_repairs_a_stale_handover_after_the_successor_is_already_current() {
    settle_ambiguous_refresh_handover(AmbiguousPlacement::AlreadyAssigned);
}

#[test]
fn force_assign_does_not_take_a_live_handover_owner_outside_the_lineage() {
    settle_ambiguous_refresh_handover(AmbiguousPlacement::WithoutLineage);
}

enum AmbiguousPlacement {
    Unassigned,
    AlreadyAssigned,
    WithoutLineage,
}

fn settle_ambiguous_refresh_handover(placement: AmbiguousPlacement) {
    use crate::store::ReadsLaunchAttempt;
    use crate::store::force_assign::PlacesForcedSeats;
    use crate::store::handover::{HandoverWriter, HoldsHandovers};
    use signal_flow::{Body, Description, Keep_Data, Section, Title, Touch};

    let (fixture, profile) =
        refreshable_with_staged_successor(Continuity::Maintained, Delivery::Queue, false, false);
    let address = seat_address();
    let nexus = &fixture.nexus;
    let store = &nexus.store;
    let section = |title: &str| Section {
        title: Title(title.into()),
        description: Description(format!("About {title}")),
        body: Body(format!("Kept {title}")),
    };
    let keep = |section| {
        nexus.dispatch_serially(
            Input::Keep(Keep_Data {
                address: address.clone(),
                section,
            }),
            Origin::Unbound,
        )
    };
    let sections = vec![section("First"), section("Second")];
    for section in &sections {
        let answer = keep(section.clone());
        assert!(matches!(answer, Output::Kept(_)), "{answer:?}");
    }
    let handover = store.handover_memory(&address).unwrap().unwrap();
    let queue = stored(&fixture).queue;
    let predecessor = store.flow_node(CLAUDE_SEAT).unwrap().unwrap();

    assert_eq!(
        nexus.dispatch_serially(Input::Refresh(address.clone()), Origin::Unbound),
        Output::RefreshRejected(RefreshRejection::SuccessorUnconfirmed)
    );
    let attempt = store
        .launch_attempt(&profile.launch_request_id.0)
        .unwrap()
        .unwrap();
    assert_eq!(
        attempt.launch_attempt_phase,
        signal_flow::LaunchAttemptPhase::PromptAmbiguous
    );
    assert_eq!(
        store.handover_memory(&address).unwrap(),
        Some(handover.clone())
    );
    let successor = attempt.native_launch_binding_option.unwrap();
    let predecessor_id = flow_ethos::FlowId(CLAUDE_SEAT.into());
    let displaced = match placement {
        AmbiguousPlacement::Unassigned => Some(predecessor_id),
        AmbiguousPlacement::AlreadyAssigned | AmbiguousPlacement::WithoutLineage => {
            // Reproduce the old placement's Awake row with its stale
            // handover, or the same row without a lineage witness.
            let mut seated = stored(&fixture);
            seated.state = State::Awake(successor.flow_id.clone());
            if matches!(placement, AmbiguousPlacement::AlreadyAssigned) {
                seated.past.0.push(predecessor_id);
            }
            store.seed_metaflow(seated);
            None
        }
    };
    fixture.set_agents(vec![claude_agent(&fixture), fixture.successor_agent()]);
    FixtureExecutable {
        path: nexus.herdr.flow_id_executable.clone(),
    }
    .install(&format!(
        "#!/bin/sh\n[ \"$CODEX_SESSION_ID\" = '{}' ] || exit 64\nprintf '%s\\n' '{}'\n",
        successor.native_session_id.0, successor.flow_id.0
    ));
    let assign = || {
        nexus.dispatch_meta_serially(
            meta_signal_flow::Input::ForceAssign(meta_signal_flow::ForceAssign_Data {
                address: address.clone(),
                seat_pane: signal_flow::SeatPane {
                    herdr_session_name: successor.herdr_pane_binding.herdr_session_name.clone(),
                    herdr_pane_id: successor.herdr_pane_binding.herdr_pane_id.clone(),
                },
                native_session_id: successor.native_session_id.clone(),
            }),
            Some(super::adoption_resolver()),
        )
    };
    let reply = assign();
    let meta_signal_flow::Output::ForceAssigned(assigned) = reply else {
        panic!("{reply:?}");
    };
    assert_eq!(assigned.flow_id, successor.flow_id);
    assert_eq!(assigned.displaced.0, displaced);

    let carried = store.handover_memory(&address).unwrap().unwrap();
    let answer = keep(section("Successor"));
    assert_eq!(
        stored(&fixture).state,
        State::Awake(successor.flow_id.clone())
    );
    assert_eq!(stored(&fixture).queue, queue);
    assert_eq!(store.flow_node(CLAUDE_SEAT).unwrap(), Some(predecessor));
    assert_eq!(lifecycle(&fixture), FlowLifecycle::Active);
    assert!(store.launch_revoked(&profile.launch_request_id.0).unwrap());
    assert_eq!(store.successor_intent(&address).unwrap(), None);
    if matches!(placement, AmbiguousPlacement::WithoutLineage) {
        assert_eq!(
            answer,
            Output::KeepRefused(signal_flow::HandoverRefusal::NotOwner)
        );
        assert_eq!(store.handover_memory(&address).unwrap(), Some(handover));
        return;
    }
    assert!(matches!(answer, Output::Kept(_)), "{answer:?}");
    assert_eq!(carried.flow_id_option.as_ref(), Some(&successor.flow_id));
    assert_eq!(
        carried.handover_generation.0,
        handover.handover_generation.0 + 1
    );
    assert_eq!(carried.section_vector, sections);
    assert_eq!(carried.touch_option, None);
    let [closed] = carried.closed_handover_vector.as_slice() else {
        panic!("one closed handover for the predecessor");
    };
    assert_eq!(closed.predecessor.0, CLAUDE_SEAT);
    assert_eq!(closed.successor.0, successor.flow_id);
    assert_eq!(closed.handover_generation, handover.handover_generation);
    assert_eq!(closed.section_vector, sections);
    assert_eq!(closed.touch_option, handover.touch_option);
    assert_eq!(
        store.keep_handover_for_flow(
            &HandoverWriter {
                address: address.clone(),
                flow_id: CLAUDE_SEAT.into(),
            },
            section("Old writer"),
            Touch::Unknown,
        ),
        Err(signal_flow::HandoverRefusal::NotOwner)
    );
    let kept = store.handover_memory(&address).unwrap().unwrap();
    assert_eq!(
        kept.section_vector,
        [sections, vec![section("Successor")]].concat()
    );
    assert_eq!(kept.closed_handover_vector, carried.closed_handover_vector);
    let again = assign();
    assert!(
        matches!(again, meta_signal_flow::Output::ForceAssigned(_)),
        "{again:?}"
    );
    assert_eq!(store.handover_memory(&address).unwrap(), Some(kept));
    assert_eq!(stored(&fixture).queue, queue);
}

/// A HardAbrupt Send that asks for a wake, arriving while a refresh, a
/// threshold refresh or a waking holds the metaflow, is queued on the
/// metaflow and answered accepted: never RecipientBusy, and never typed
/// into the pane of the flow the holder is ending or starting.
#[test]
fn an_abrupt_send_to_a_held_metaflow_is_queued_never_refused_busy() {
    let fixture = NexusFixture::new();
    bind_existing_caller(&fixture, "a001", "pane-1");
    fixture.accept_pane_operations(
        vec![
            codex_agent_in("pane-1", "terminal-pane-1"),
            claude_agent(&fixture),
        ],
        PromptFixture::Prompted("w1:p3"),
    );
    awake_seat(&fixture, vec![]);
    declare(&fixture, seat_address());
    let caller = MarkedProcess::spawn("sleep", &["30"], "pane-1");
    let peer = FlowStore::process_identity_for_pid(caller.0.id()).unwrap();
    let request = Request::Order("Arrived under the hold.".into());

    let held = fixture
        .nexus
        .waking
        .hold(&seat_address())
        .expect("the holder takes the metaflow");
    let sent = fixture.nexus.send_request(
        SendRequest {
            address: seat_address(),
            sendable_message: super::sendable_message(Message::HardAbrupt(request.clone())),
        },
        Some(&peer),
    );
    assert!(
        matches!(sent.response, Output::SendAccepted(_)),
        "{:?}",
        sent.response
    );
    let pending = sent.pending.expect("the queued Send asks for a wake");
    let metaflow = stored(&fixture);
    assert_eq!(requests(&metaflow), vec![request]);
    assert!(matches!(
        metaflow.queue.0[0].message,
        Message::HardAbrupt(_)
    ));
    assert!(fixture.typed().is_none(), "nothing is typed under the hold");
    // The holder's own drain finds the metaflow held: nothing is typed.
    fixture.nexus.wake_due(pending.address);
    assert!(fixture.typed().is_none());
    drop(held);
}

/// A HardAbrupt or MiddleAbrupt Send to an ordinary Awake queue drains its
/// whole cohort immediately, and so does one to a seat past its refresh
/// threshold.
#[test]
fn an_abrupt_wake_send_to_a_busy_seat_is_queued_never_refused() {
    use crate::store::context::JudgesThreshold as _;
    use crate::store::context::RecordsContextSize as _;
    use crate::store::logical_delivery::RecordsLogicalDeliveries as _;
    #[derive(Clone, Copy, Debug)]
    enum Busy {
        QueueNotEmpty,
        PastThreshold,
    }
    for busy in [Busy::QueueNotEmpty, Busy::PastThreshold] {
        for abrupt in [
            Message::HardAbrupt as fn(Request) -> Message,
            Message::MiddleAbrupt,
        ] {
            let fixture = NexusFixture::new();
            bind_existing_caller(&fixture, "a001", "pane-1");
            fixture.accept_pane_operations(
                vec![
                    codex_agent_in("pane-1", "terminal-pane-1"),
                    claude_agent(&fixture),
                ],
                PromptFixture::Prompted("w1:p3"),
            );
            awake_seat(
                &fixture,
                match busy {
                    Busy::QueueNotEmpty | Busy::PastThreshold => {
                        vec![Request::Order("Already waiting.".into())]
                    }
                },
            );
            declare(&fixture, seat_address());
            match busy {
                Busy::QueueNotEmpty => {}
                Busy::PastThreshold => {
                    super::refresh_and_compaction::seat_refreshing_at(&fixture, 200_000);
                    fixture
                        .nexus
                        .store
                        .record_context_size(CLAUDE_SEAT, 200_000)
                        .unwrap();
                    assert!(fixture.nexus.store.past_threshold(CLAUDE_SEAT).unwrap());
                }
            }
            let caller = MarkedProcess::spawn("sleep", &["30"], "pane-1");
            let peer = FlowStore::process_identity_for_pid(caller.0.id()).unwrap();
            let sent = fixture.nexus.send_request(
                SendRequest {
                    address: seat_address(),
                    sendable_message: super::sendable_message(abrupt(Request::Order(
                        "Arrived while busy.".into(),
                    ))),
                },
                Some(&peer),
            );
            match busy {
                Busy::QueueNotEmpty => {
                    assert!(
                        matches!(sent.response, Output::Sent(_)),
                        "{:?}",
                        sent.response
                    );
                    assert!(
                        stored(&fixture).queue.0.is_empty(),
                        "the writer's result settles all"
                    );
                }
                Busy::PastThreshold => {
                    let Output::Sent(_) = &sent.response else {
                        panic!("{busy:?}: {:?}", sent.response)
                    };
                    let signal_flow::PrivateSendResponse::Sent(receipt) = &sent.private_response
                    else {
                        panic!("{busy:?}: {:?}", sent.private_response)
                    };
                    assert!(stored(&fixture).queue.0.is_empty(), "{busy:?}");
                    let typed = fixture.typed().expect("post-threshold cohort reached pane");
                    assert!(typed.contains("Already waiting."), "{typed}");
                    assert!(typed.contains("Arrived while busy."), "{typed}");
                    for delivery_id in [flow_ethos::DeliveryId(100), receipt.delivery_id] {
                        let snapshot = fixture
                            .nexus
                            .store
                            .logical_delivery_snapshot(&delivery_id)
                            .unwrap()
                            .unwrap();
                        assert!(matches!(
                            snapshot.delivery_state,
                            signal_flow::DeliveryState::Delivered(_)
                        ));
                    }
                }
            }
        }
    }
}

/// A Send between Primaries and from a Secondary to its Primary is queued
/// like any other: no route refuses it.
#[test]
fn a_send_to_a_primary_is_accepted_from_a_primary_and_from_a_secondary() {
    use crate::store::logical_delivery::RecordsLogicalDeliveries as _;
    let fixture = NexusFixture::new();
    let primary = |topic: &str| Address {
        aspect: signal_flow::Aspect::Mind,
        topic: flow_ethos::Topic(topic.into()),
        model: Model::Astra,
    };
    let target = primary("flow");
    fixture.nexus.store.seed_metaflow(Metaflow {
        address: target.clone(),
        state: State::Asleep,
        past: flow_ethos::Past(vec![]),
        queue: flow_ethos::Queue(vec![]),
    });
    for sender in [primary("other"), seat_address()] {
        for request in [
            Request::Order("An order.".into()),
            Request::Result(flow_ethos::ResultPayload::Historical("A result.".into())),
        ] {
            let response = fixture
                .nexus
                .store
                .accept_logical_delivery(
                    &target,
                    SentBy::Sender(sender.clone()),
                    flow_ethos::Delivery::Queue,
                    Message::Soft(request),
                    None,
                )
                .expect("accepted");
            assert!(
                matches!(response, signal_flow::PrivateSendResponse::SendAccepted(_)),
                "{sender:?}: {response:?}"
            );
        }
    }
}

/// A Launch addressed to a metaflow Awake as a live flow, from any caller,
/// names the Replace of that flow: no AddressAwake, and the flow it is
/// Awake as is the predecessor.
#[test]
fn a_launch_to_an_awake_metaflow_names_the_replace_of_its_flow() {
    use crate::sending::LaunchesDeclared;
    let fixture = NexusFixture::new();
    declare_seat(
        &fixture,
        Continuity::OneShot,
        vec!["spirit:core:0".into(), "intent:flow:0".into()],
    );
    awake_seat(&fixture, vec![]);
    let Ok(Input::Replace(profile)) = fixture.nexus.declared_launch(signal_flow::LaunchRequest {
        address: seat_address(),
        remembering: signal_flow::Remembering::Predecessors(signal_flow::RememberingDepth(1)),
        instruction_prompt: signal_flow::InstructionPrompt("Take up the work.".into()),
    }) else {
        panic!("a Launch to an Awake metaflow is a Replace");
    };
    assert_eq!(
        profile.flow_id_option,
        Some(flow_ethos::FlowId(CLAUDE_SEAT.to_owned()))
    );
    assert_eq!(profile.address, seat_address());
    assert_eq!(
        profile.instruction_prompt,
        signal_flow::InstructionPrompt("Take up the work.".into())
    );
}

/// A Replace of an Awake metaflow's flow, as a Launch names it, runs under
/// the metaflow's lock: refused Locked while another holds it; while it
/// reaps, the metaflow is held, and a drain that asks meanwhile types
/// nothing into the predecessor's pane; the queue is kept for the
/// successor.
#[test]
fn a_launch_ordered_replace_holds_the_metaflow_and_types_nothing_into_its_predecessor() {
    let (fixture, profile) =
        refreshable_with_successor(Continuity::OneShot, flow_ethos::Delivery::Queue);

    let held = fixture
        .nexus
        .waking
        .hold(&seat_address())
        .expect("another holds the metaflow");
    assert_eq!(
        fixture.nexus.dispatch(Input::Replace(profile.clone())),
        Output::ReplaceRejected(ReplaceRejection::Locked)
    );
    assert_eq!(lifecycle(&fixture), FlowLifecycle::Active);
    drop(held);

    // The Replace answers once its successor is confirmed and the reap is
    // owed: no Herdr call of the reap runs in it, and a drain asked after it
    // hands the queue to the successor, never the predecessor.
    let replaced = fixture.nexus.dispatch(Input::Replace(profile.clone()));
    assert!(
        matches!(&replaced, Output::ReapPending(pending)
            if pending.predecessor.0.0 == CLAUDE_SEAT
                && pending.reap_standing == signal_flow::ReapStanding::Owed),
        "{replaced:?}"
    );
    assert!(
        !fs::read_to_string(fixture.directory.path().join("herdr-calls.log"))
            .unwrap_or_default()
            .contains("pane close w1:p3"),
        "the reap's close is its worker's, outside the Replace"
    );
    assert_eq!(lifecycle(&fixture), FlowLifecycle::Stopped);
    let metaflow = stored(&fixture);
    assert_eq!(
        metaflow.state,
        State::Awake(flow_ethos::FlowId("908786".into()))
    );
    assert_eq!(
        requests(&metaflow),
        vec![Request::Order("For the successor.".into())]
    );
    assert_eq!(
        typing_calls(&fixture),
        Vec::<String>::new(),
        "nothing is typed into the predecessor"
    );
    assert!(!fixture.nexus.waking.is_waking(&seat_address()));
    super::reaping::finish_reaps(&fixture);
    assert_eq!(
        typing_calls(&fixture),
        Vec::<String>::new(),
        "nothing is typed into the predecessor while its reap settles"
    );
}

#[test]
fn an_idle_unwritable_claude_predecessor_yields_queued_work_to_its_ordered_successor() {
    use crate::generated::transitions::{ReportedEvent, ReportsEvents};
    use crate::reporting::RecordsReports;
    use crate::store::ordered_replacement::OrdersReplacements;

    let (mut fixture, _) =
        refreshable_with_staged_successor(Continuity::Maintained, Delivery::Queue, true, true);
    let at = seat_address();
    let startup_entry = stored(&fixture).queue.0.remove(0);
    assert!(
        fixture
            .nexus
            .store
            .remove_oldest_queued(&at, &startup_entry)
            .unwrap()
    );
    for body in ["First for the successor.", "Second for the successor."] {
        let admitted = fixture
            .nexus
            .store
            .accept_logical_delivery(
                &at,
                SentBy::Unknown,
                Delivery::Queue,
                Message::Soft(Request::Order(body.into())),
                None,
            )
            .unwrap();
        assert!(matches!(
            admitted,
            signal_flow::PrivateSendResponse::SendAccepted(_)
        ));
    }
    let retained = stored(&fixture).queue.0;
    fixture.nexus.report_event(ReportedEvent {
        flow_id: flow_ethos::FlowId(CLAUDE_SEAT.into()),
        event: crate::generated::memory::Event::Working(signal_flow::Tokens(40_000)),
    });
    let mut idle = claude_agent(&fixture);
    idle["agent_status"] = "idle".into();
    idle["interactive_ready"] = false.into();
    fixture.herdr_for_replacement_showing(0, vec![idle]);

    fixture.nexus.after_report(
        &flow_ethos::FlowId(CLAUDE_SEAT.into()),
        &super::waking::claude_stop(&fixture),
    );
    let successor_id = flow_ethos::FlowId("908786".into());
    let current = stored(&fixture);
    assert_eq!(current.state, State::Awake(successor_id.clone()));
    assert_eq!(current.queue.0, retained);
    assert_eq!(lifecycle(&fixture), FlowLifecycle::Stopped);
    assert!(
        fixture
            .nexus
            .store
            .ordered_replacement(&at)
            .unwrap()
            .is_none()
    );
    assert!(typing_calls(&fixture).is_empty());

    let successor = fixture
        .nexus
        .store
        .flow_node(&successor_id.0)
        .unwrap()
        .unwrap();
    let HerdrRouteSelection::Available(route) = successor.herdr_route_selection else {
        panic!("ordered successor has no route");
    };
    let _codex = accepting_codex_endpoint(&mut fixture, "fixture-model", &successor.session_id.0);
    let operations = fixture.accept_pane_operations(
        vec![fixture.successor_agent()],
        PromptFixture::Prompted(&route.herdr_pane_id.0),
    );
    assert_eq!(
        fixture.nexus.perform(Operation::Drain(at.clone())),
        Outcome::Drained(retained.clone())
    );
    let typed = fixture
        .typed()
        .expect("the successor takes the retained cohort");
    assert!(
        typed.find("First for the successor.").unwrap()
            < typed.find("Second for the successor.").unwrap()
    );
    for entry in &retained {
        assert_eq!(typed.matches(&entry.request_id.0).count(), 1);
    }
    assert!(stored(&fixture).queue.0.is_empty());
    let _ = fixture.nexus.perform(Operation::Drain(at));
    let calls = fs::read_to_string(operations).unwrap();
    assert_eq!(
        calls
            .lines()
            .filter(|call| call.contains("agent prompt"))
            .count(),
        1
    );
    assert!(calls.contains(&format!("agent prompt {}", route.herdr_pane_id.0)));
}

/// A refresh owed a successor that cannot start answers Refresh's own
/// rejection, never the replacement's answer: Undeclared when no model is
/// configured for the successor, SuccessorRefused with the Replace's
/// rejection when its launch is refused. Either leaves the flow Awake and
/// live, owes nothing, and releases the lock.
#[test]
fn a_successor_that_cannot_start_answers_refresh_s_own_rejection() {
    let fixture = NexusFixture::new();
    fixture.accept_pane_operations(
        vec![claude_agent(&fixture)],
        PromptFixture::Prompted("w1:p3"),
    );
    awake_seat(&fixture, vec![]);
    // Declared, with no model configured for its model and aspect.
    declare(&fixture, seat_address());
    assert_eq!(
        fixture.nexus.dispatch(Input::Refresh(seat_address())),
        Output::RefreshRejected(RefreshRejection::Undeclared)
    );
    assert_eq!(
        stored(&fixture).state,
        State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into()))
    );
    assert_eq!(lifecycle(&fixture), FlowLifecycle::Active);
    assert!(!closed(&fixture));
    assert!(!fixture.nexus.waking.is_waking(&seat_address()));

    // Maintained, its declared module absent from the verified context: the
    // successor's launch is refused before any native seat starts.
    declare_seat(
        &fixture,
        Continuity::Maintained,
        vec!["missing-module".into()],
    );
    let refused = fixture.nexus.dispatch(Input::Refresh(seat_address()));
    assert!(
        matches!(
            &refused,
            Output::RefreshRejected(RefreshRejection::SuccessorRefused(
                ReplaceRejection::LaunchRefused(_)
            ))
        ),
        "{refused:?}"
    );
    assert_eq!(
        stored(&fixture).state,
        State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into()))
    );
    assert_eq!(lifecycle(&fixture), FlowLifecycle::Active);
    assert!(!closed(&fixture));
    assert_eq!(
        fixture
            .nexus
            .store
            .successor_intent(&seat_address())
            .unwrap(),
        None,
        "a refused successor is not owed"
    );
    assert!(!fixture.nexus.waking.is_waking(&seat_address()));
}

/// A Launch-ordered Replace owes its successor until it is confirmed: the
/// intent is recorded before the launch and given with the confirmation.
#[test]
fn a_launch_ordered_replace_owes_its_successor_until_it_is_confirmed() {
    let (fixture, profile) = refreshable_with_queue(Continuity::OneShot, vec![], true);
    let at = seat_address();
    let store = &fixture.nexus.store;
    let setup = store
        .successor_intent(&at)
        .unwrap()
        .expect("the fixture owes its staged successor");
    store.forget_successor_without_work(&setup).unwrap();
    assert!(
        store.successor_intent(&at).unwrap().is_none(),
        "the setup intent is gone before Replace"
    );
    let replaced = fixture.nexus.dispatch(Input::Replace(profile));
    assert!(
        matches!(&replaced, Output::ReapPending(pending) if pending.predecessor.0.0 == CLAUDE_SEAT),
        "{replaced:?}"
    );
    assert_eq!(
        fixture
            .nexus
            .store
            .successor_intent(&seat_address())
            .unwrap(),
        None,
        "the successor owed is given"
    );
}

/// A successor an earlier Nexus owed after a Refresh ordered from outside,
/// or after a Replace, and did not see confirmed is started when the Nexus
/// starts, though the predecessor is nowhere near a refresh threshold: it
/// is confirmed before the predecessor is reaped, the metaflow is Awake as
/// it, and nothing is typed into the predecessor.
#[test]
fn a_nexus_start_starts_a_successor_owed_after_a_refresh_or_a_replace() {
    for cause in [
        SuccessionCause::Ordered(crate::generated::memory::RefreshCaller::Elsewhere(
            Origin::Unbound,
        )),
        SuccessionCause::Replace,
    ] {
        let (fixture, _) =
            refreshable_with_successor(Continuity::Maintained, flow_ethos::Delivery::Queue);
        fixture
            .nexus
            .store
            .owe_successor(SuccessorIntent {
                address: seat_address(),
                predecessor: crate::generated::memory::Predecessor(CLAUDE_SEAT.into()),
                succession_cause: cause.clone(),
                launch_request_id: signal_flow::LaunchRequestId(SUCCESSOR_REQUEST.into()),
            })
            .expect("successor owed");
        assert!(
            !fixture.nexus.store.past_threshold(CLAUDE_SEAT).unwrap(),
            "the predecessor is not past any threshold"
        );

        fixture.nexus.recover_wakes();
        // The reap the start owed is its worker's.
        super::reaping::finish_owned_reaps(&fixture);

        let metaflow = stored(&fixture);
        assert_eq!(
            metaflow.state,
            State::Awake(flow_ethos::FlowId("908786".into())),
            "the successor is Awake: {cause:?}"
        );
        assert_eq!(
            metaflow.past,
            flow_ethos::Past(vec![flow_ethos::FlowId(CLAUDE_SEAT.to_owned())]),
            "{cause:?}"
        );
        assert_eq!(lifecycle(&fixture), FlowLifecycle::Stopped, "{cause:?}");
        assert!(
            fs::read_to_string(fixture.directory.path().join("herdr-calls.log"))
                .unwrap_or_default()
                .contains("pane close w1:p3"),
            "the predecessor's pane is closed: {cause:?}"
        );
        assert!(
            typing_calls(&fixture)
                .iter()
                .all(|call| !call.contains("w1:p3")),
            "nothing is typed into the predecessor: {cause:?}"
        );
        assert_eq!(
            fixture
                .nexus
                .store
                .successor_intent(&seat_address())
                .unwrap(),
            None,
            "the successor owed is given: {cause:?}"
        );
        assert!(!fixture.nexus.waking.is_waking(&seat_address()));
    }
}

/// The seat's own origin, as the Secondary's own seat asks.
fn own_seat() -> Origin {
    Origin::Flow(signal_flow::FlowOrigin {
        flow_id: flow_ethos::FlowId(CLAUDE_SEAT.into()),
        session_id: signal_flow::SessionId(super::waking::CLAUDE_SESSION.into()),
    })
}

/// A flow that refreshes itself is working: its Refresh answers
/// RefreshQueued at once and closes nothing. At its real idle event the
/// ordered Refresh starts and confirms the successor before reaping it,
/// even though the OneShot metaflow has no queued work.
#[test]
fn a_self_refresh_of_a_working_seat_waits_for_its_idle_event_and_answers_refresh_queued() {
    use crate::store::ordered_replacement::OrdersReplacements;
    let (fixture, _) = refreshable_with_queue(Continuity::OneShot, vec![], true);
    super::waking::claude_prompt_taken(&fixture);

    assert_eq!(
        fixture
            .nexus
            .dispatch_from(Input::Refresh(seat_address()), own_seat()),
        Output::RefreshQueued(signal_flow::RefreshQueued {
            address: seat_address(),
            flow_id: flow_ethos::FlowId(CLAUDE_SEAT.into()),
        })
    );
    assert!(!closed(&fixture), "the working flow's pane stays open");
    assert_eq!(lifecycle(&fixture), FlowLifecycle::Active);
    assert_eq!(
        stored(&fixture).state,
        State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into()))
    );
    assert!(
        fixture
            .nexus
            .store
            .ordered_replacement(&seat_address())
            .unwrap()
            .is_some(),
        "the refresh is recorded"
    );
    assert!(!fixture.nexus.waking.is_waking(&seat_address()));

    super::waking::report_claude_stop(&fixture, vec![]);

    super::reaping::finish_owned_reaps(&fixture);
    assert!(
        closed(&fixture),
        "the predecessor's pane is closed by its reap"
    );
    assert!(
        fixture.typed().is_none(),
        "the ending flow is given no turn"
    );
    assert_eq!(lifecycle(&fixture), FlowLifecycle::Stopped);
    let metaflow = stored(&fixture);
    assert_eq!(
        metaflow.state,
        State::Awake(flow_ethos::FlowId("908786".into())),
        "the queued explicit Refresh starts its own successor"
    );
    assert_eq!(
        metaflow.past,
        flow_ethos::Past(vec![flow_ethos::FlowId(CLAUDE_SEAT.to_owned())])
    );
    assert_eq!(
        fixture
            .nexus
            .store
            .ordered_replacement(&seat_address())
            .unwrap(),
        None,
        "the order is spent"
    );
}

/// An ordered Refresh is carried out at the flow's next Stop though that
/// Stop names work in flight, a comment watch's monitor among it: the
/// background work keeps it awake until a later authenticated Stop clears it.
#[test]
fn an_ordered_refresh_waits_for_the_stop_that_confirms_no_background_work() {
    use super::waking::background_task;
    use crate::store::ordered_replacement::OrdersReplacements;
    let (fixture, _) = refreshable_with_queue(Continuity::OneShot, vec![], true);
    super::waking::claude_prompt_taken(&fixture);
    assert!(matches!(
        fixture
            .nexus
            .dispatch_from(Input::Refresh(seat_address()), own_seat()),
        Output::RefreshQueued(_)
    ));

    super::waking::report_claude_stop(
        &fixture,
        vec![background_task(
            "m1",
            signal_flow::BackgroundTaskKind::Monitor,
        )],
    );

    assert!(!closed(&fixture));
    assert_eq!(lifecycle(&fixture), FlowLifecycle::Active);
    assert!(
        fixture
            .nexus
            .store
            .ordered_replacement(&seat_address())
            .unwrap()
            .is_some()
    );
    super::waking::report_claude_stop(&fixture, vec![]);
    super::reaping::finish_owned_reaps(&fixture);
    assert!(closed(&fixture), "the predecessor is reaped at safe rest");
    assert!(
        fixture.typed().is_none(),
        "the ending flow is given no turn"
    );
    assert_eq!(lifecycle(&fixture), FlowLifecycle::Stopped);
    assert_eq!(
        stored(&fixture).state,
        State::Awake(flow_ethos::FlowId("908786".into()))
    );
    assert_eq!(
        fixture
            .nexus
            .store
            .ordered_replacement(&seat_address())
            .unwrap(),
        None,
        "the order is spent"
    );
}

/// A Launch naming a working flow answers LaunchPending at once with the
/// attempt it waits as, its profile naming that flow, and LaunchStatus
/// answers the same while it waits. Nothing is closed, and a Stop with a
/// monitor still in flight is no rest: the Launch keeps waiting.
#[test]
fn a_replacing_launch_of_a_working_seat_answers_launch_pending_and_waits() {
    use super::waking::background_task;
    use crate::store::ordered_replacement::OrdersReplacements;
    let fixture = NexusFixture::new();
    fixture.accept_pane_operations(
        vec![claude_agent(&fixture)],
        PromptFixture::Prompted("w1:p3"),
    );
    declare_seat(
        &fixture,
        Continuity::OneShot,
        vec!["spirit:core:0".into(), "intent:flow:0".into()],
    );
    awake_seat(&fixture, vec![]);
    super::waking::claude_prompt_taken(&fixture);

    let pending = fixture
        .nexus
        .dispatch(Input::Launch(signal_flow::LaunchRequest {
            address: seat_address(),
            remembering: signal_flow::Remembering::Predecessors(signal_flow::RememberingDepth(1)),
            instruction_prompt: signal_flow::InstructionPrompt("Take up the work.".into()),
        }));
    let Output::LaunchPending(attempt) = pending else {
        panic!("a Launch of a working flow waits: {pending:?}");
    };
    assert_eq!(
        attempt.launch_profile.flow_id_option,
        Some(flow_ethos::FlowId(CLAUDE_SEAT.to_owned()))
    );
    assert!(
        attempt
            .launch_profile
            .instruction_prompt
            .0
            .contains("Take up the work.")
    );
    assert_eq!(
        attempt.launch_attempt_phase,
        signal_flow::LaunchAttemptPhase::Reserved
    );
    assert_eq!(
        fixture
            .nexus
            .dispatch(Input::LaunchStatus(attempt.launch_request_id.clone())),
        Output::LaunchInspected(signal_flow::LaunchInspection {
            launch_attempt: attempt.clone(),
            launch_status_outcome_option: None,
            flow_node_option: None,
        })
    );
    assert!(!closed(&fixture), "the working flow's pane stays open");
    assert_eq!(lifecycle(&fixture), FlowLifecycle::Active);

    super::waking::report_claude_stop(
        &fixture,
        vec![background_task(
            "m1",
            signal_flow::BackgroundTaskKind::Monitor,
        )],
    );

    assert!(!closed(&fixture), "a monitor in flight is work in flight");
    assert_eq!(lifecycle(&fixture), FlowLifecycle::Active);
    assert_eq!(
        stored(&fixture).state,
        State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into()))
    );
    assert!(
        fixture
            .nexus
            .store
            .ordered_launch_request(&attempt.launch_request_id.0)
            .unwrap()
            .is_some(),
        "the Launch still waits"
    );
}

/// A Refresh's caller as the Nexus read it: a flow of another Address.
fn another_flows_caller() -> crate::generated::memory::RefreshCaller {
    crate::generated::memory::RefreshCaller::Elsewhere(Origin::Flow(signal_flow::FlowOrigin {
        flow_id: flow_ethos::FlowId("c0ffee".into()),
        session_id: signal_flow::SessionId("c0ffee-session".into()),
    }))
}

/// The store closed and opened again at the same path.
fn reopen_store(fixture: &mut NexusFixture) {
    use crate::store::{OpensFlowStore, SetsNativeOwnerEnvironmentForTests};
    let placeholder = FlowStore::open(&fixture.directory.path().join("placeholder.sema"))
        .expect("placeholder store");
    drop(std::mem::replace(
        &mut fixture.nexus.store,
        placeholder.into(),
    ));
    let mut reopened =
        FlowStore::open(&fixture.directory.path().join("flow.sema")).expect("store reopens");
    reopened.set_native_owner_environment_for_tests(crate::store::NativeOwnerEnvironment {
        host_id: "isolated-test-host".into(),
        boot_id: "isolated-test-boot".into(),
    });
    fixture.nexus.store = reopened.into();
}

/// A refresh recorded for a working flow is kept by a Nexus that starts
/// again on the same Memory: the reopened store holds it with the caller it
/// was called by, the new Nexus's start keeps it while the flow works, and
/// the flow's idle event carries it out. A second caller of the waiting
/// Refresh does not replace the first.
#[test]
fn the_ordered_replacement_survives_a_nexus_restart() {
    use crate::store::ordered_replacement::{OrdersReplacements, ReplacementOrder};
    use crate::waking::{RefreshesMetaflows, SleepsAndWakesSeats};
    let (mut fixture, staged) = refreshable_with_queue(Continuity::OneShot, vec![], true);
    super::waking::claude_prompt_taken(&fixture);
    let caller = another_flows_caller();
    assert!(matches!(
        fixture.nexus.refresh(&seat_address(), &caller),
        Output::RefreshQueued(_)
    ));
    // Another caller of the waiting Refresh is answered queued and leaves
    // the recorded caller as it was.
    assert!(matches!(
        fixture.nexus.refresh(
            &seat_address(),
            &crate::generated::memory::RefreshCaller::Elsewhere(Origin::Unbound)
        ),
        Output::RefreshQueued(_)
    ));
    assert_eq!(
        fixture
            .nexus
            .store
            .ordered_replacement(&seat_address())
            .unwrap()
            .expect("the refresh is queued")
            .replacement_order,
        ReplacementOrder::Refresh(caller.clone()),
        "a queued refresh keeps the caller that queued it"
    );

    reopen_store(&mut fixture);

    let order = fixture
        .nexus
        .store
        .ordered_replacement(&seat_address())
        .unwrap()
        .expect("the refresh survives");
    assert_eq!(order.predecessor.0, CLAUDE_SEAT);
    assert_eq!(
        order.replacement_order,
        ReplacementOrder::Refresh(caller.clone()),
        "the reopened store keeps the caller"
    );

    fixture.nexus.recover_wakes();
    assert_eq!(
        fixture
            .nexus
            .store
            .successor_intent(&seat_address())
            .unwrap()
            .unwrap()
            .launch_request_id,
        staged.launch_request_id,
        "boot cannot discard the prior attempt once its native effect is possible"
    );
    assert!(!closed(&fixture), "the working flow is not closed at start");
    assert!(
        fixture
            .nexus
            .store
            .ordered_replacement(&seat_address())
            .unwrap()
            .is_some(),
        "the refresh still waits"
    );

    super::waking::report_claude_stop(&fixture, vec![]);
    super::reaping::finish_owned_reaps(&fixture);
    assert!(closed(&fixture), "the predecessor's pane is reaped");
    assert_eq!(lifecycle(&fixture), FlowLifecycle::Stopped);
    assert_eq!(
        stored(&fixture).state,
        State::Awake(flow_ethos::FlowId("908786".into()))
    );
}

/// The succession a queued Refresh causes carries the caller the Refresh was
/// called by, through the queue and a Nexus restart: the Refresh of a
/// working Maintained flow waits for its rest, a Nexus starts again on the
/// same Memory, the flow rests, and the successor owed (its launch not yet
/// confirmed) records the cause `Ordered` with that caller, which a reopened
/// store reads back whole.
#[test]
fn a_queued_refresh_hands_its_caller_to_the_succession_it_causes() {
    use crate::store::ordered_replacement::OrdersReplacements;
    use crate::waking::{RefreshesMetaflows, SleepsAndWakesSeats};
    let (mut fixture, _) = refreshable_with_staged_successor(
        Continuity::Maintained,
        flow_ethos::Delivery::Queue,
        false,
        false,
    );
    super::waking::claude_prompt_taken(&fixture);
    let caller = another_flows_caller();
    assert!(matches!(
        fixture.nexus.refresh(&seat_address(), &caller),
        Output::RefreshQueued(_)
    ));
    assert_eq!(
        fixture
            .nexus
            .store
            .successor_intent(&seat_address())
            .unwrap()
            .map(|intent| intent.succession_cause),
        Some(SuccessionCause::Refresh),
        "the fixture owes the successor for the threshold only, while the flow works"
    );

    reopen_store(&mut fixture);
    assert_eq!(
        fixture
            .nexus
            .store
            .ordered_replacement(&seat_address())
            .unwrap()
            .expect("the refresh waits across the restart")
            .replacement_order,
        crate::store::ordered_replacement::ReplacementOrder::Refresh(caller.clone()),
        "the reopened store holds it with its caller"
    );

    // The new Nexus's start and the flow's rest carry it out, whichever
    // comes first: its order is read from the reopened Memory.
    fixture.nexus.recover_wakes();
    super::waking::report_claude_stop(&fixture, vec![]);
    let owed = fixture
        .nexus
        .store
        .successor_intent(&seat_address())
        .unwrap()
        .expect("the successor stays owed, its launch unconfirmed");
    assert_eq!(owed.predecessor.0, CLAUDE_SEAT);
    assert_eq!(
        owed.succession_cause,
        SuccessionCause::Ordered(caller.clone()),
        "the succession carries the caller of the Refresh that caused it"
    );

    reopen_store(&mut fixture);
    assert_eq!(
        fixture
            .nexus
            .store
            .successor_intent(&seat_address())
            .unwrap()
            .expect("the owed successor survives")
            .succession_cause,
        SuccessionCause::Ordered(caller),
        "the reopened store keeps it"
    );
}

/// A Refresh called while its flow rests carries its caller straight into
/// the succession it causes.
#[test]
fn an_immediate_refresh_records_its_caller_on_the_succession_it_causes() {
    use crate::waking::RefreshesMetaflows;
    let (fixture, _) = refreshable_with_staged_successor(
        Continuity::Maintained,
        flow_ethos::Delivery::Queue,
        false,
        false,
    );
    let caller = another_flows_caller();
    assert_eq!(
        fixture.nexus.refresh(&seat_address(), &caller),
        Output::RefreshRejected(RefreshRejection::SuccessorUnconfirmed)
    );
    assert_eq!(
        fixture
            .nexus
            .store
            .successor_intent(&seat_address())
            .unwrap()
            .expect("the successor stays owed")
            .succession_cause,
        SuccessionCause::Ordered(caller)
    );
}

/// primary-k7jy: a Refresh is bound to its caller. A flow of the Address
/// that is no longer the one it is Awake as, a past flow among them,
/// refreshes nothing: it is refused CallerNotCurrent, naming itself and
/// the flow the Address is Awake as, None while it is Asleep.
#[test]
fn a_flow_no_longer_current_is_refused_caller_not_current() {
    use crate::caller::ReadsRefreshCaller;
    use crate::generated::memory::RefreshCaller;
    use crate::waking::RefreshesMetaflows;
    let fixture = NexusFixture::new();
    fixture.accept_pane_operations(
        vec![claude_agent(&fixture)],
        PromptFixture::Prompted("w1:p3"),
    );
    claude_seat(&fixture, 40_000);
    let ended = flow_ethos::FlowId("0e068b".into());
    let current = flow_ethos::FlowId(CLAUDE_SEAT.into());
    fixture.nexus.store.seed_metaflow(Metaflow {
        address: seat_address(),
        state: State::Awake(current.clone()),
        past: flow_ethos::Past(vec![ended.clone()]),
        queue: flow_ethos::Queue(vec![]),
    });
    let caller = fixture.nexus.origin_refresh_caller(
        Origin::Flow(signal_flow::FlowOrigin {
            flow_id: ended.clone(),
            session_id: signal_flow::SessionId("0e068b-thread".into()),
        }),
        &seat_address(),
    );
    assert_eq!(caller, RefreshCaller::AddressFlow(ended.clone()));
    assert_eq!(
        fixture.nexus.refresh(&seat_address(), &caller),
        Output::RefreshRejected(RefreshRejection::CallerNotCurrent(
            signal_flow::CallerNotCurrent_Data {
                flow_id: ended.clone(),
                flow_id_option: Some(current.clone()),
            }
        ))
    );
    assert!(!closed(&fixture), "the current flow is untouched");
    assert_eq!(stored(&fixture).state, State::Awake(current));

    fixture.nexus.store.seed_metaflow(Metaflow {
        address: seat_address(),
        state: State::Asleep,
        past: flow_ethos::Past(vec![ended.clone()]),
        queue: flow_ethos::Queue(vec![]),
    });
    assert_eq!(
        fixture.nexus.refresh(&seat_address(), &caller),
        Output::RefreshRejected(RefreshRejection::CallerNotCurrent(
            signal_flow::CallerNotCurrent_Data {
                flow_id: ended,
                flow_id_option: None,
            }
        ))
    );
}

/// primary-k7jy: the current flow refreshes itself, and any other caller,
/// a flow of another Address or a process in no flow, refreshes the flow
/// the Address is Awake as.
#[test]
fn the_current_flow_and_any_other_caller_refresh_the_current_flow() {
    use crate::caller::ReadsRefreshCaller;
    use crate::generated::memory::RefreshCaller;
    use crate::waking::RefreshesMetaflows;
    let elsewhere = signal_flow::FlowOrigin {
        flow_id: flow_ethos::FlowId("c0ffee".into()),
        session_id: signal_flow::SessionId("c0ffee-session".into()),
    };
    for caller in [
        RefreshCaller::AddressFlow(flow_ethos::FlowId(CLAUDE_SEAT.into())),
        RefreshCaller::Elsewhere(Origin::Unbound),
        RefreshCaller::Elsewhere(Origin::Flow(elsewhere.clone())),
    ] {
        let (fixture, _) = refreshable_with_queue(Continuity::OneShot, vec![], true);
        let refreshed = fixture.nexus.refresh(&seat_address(), &caller);
        assert!(
            matches!(&refreshed, Output::ReapPending(pending)
                if pending.predecessor.0.0 == CLAUDE_SEAT),
            "{caller:?}: {refreshed:?}"
        );
        super::reaping::finish_owned_reaps(&fixture);
        assert!(closed(&fixture));
        assert_eq!(
            stored(&fixture).state,
            State::Awake(flow_ethos::FlowId("908786".into()))
        );
    }
    // A flow of another Address is no flow of this one.
    let fixture = NexusFixture::new();
    awake_seat(&fixture, vec![]);
    assert_eq!(
        fixture
            .nexus
            .origin_refresh_caller(Origin::Flow(elsewhere.clone()), &seat_address()),
        RefreshCaller::Elsewhere(Origin::Flow(elsewhere))
    );
    assert_eq!(
        fixture
            .nexus
            .origin_refresh_caller(Origin::Unbound, &seat_address()),
        RefreshCaller::Elsewhere(Origin::Unbound)
    );
}
