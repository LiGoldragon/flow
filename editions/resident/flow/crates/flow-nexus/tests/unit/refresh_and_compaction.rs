//! A flow past its model's refresh threshold is given no new message and is
//! replaced as it goes idle, reaped in the same event; a compaction its
//! harness made while it kept working raises a warning.

use super::waking::{
    CLAUDE_SEAT, append_main_rows, claude_agent, claude_seat, claude_stop, claude_transcript,
    end_turn,
};
use super::{ControlsHerdrSnapshot, NexusFixture, PromptFixture, StagedLaunch};
use crate::compacting::{CodexContextSignal, WatchesCompactions, WritesTranscriptTime};
use crate::composition::{ComposesInRoot, HandoverRoot, HarnessedProfile};
use crate::live::HoldsLiveValue;
use crate::reporting::RecordsReports;
use crate::store::compaction::{Investigation, RecordsCompactions};
use crate::store::context::{
    JudgesThreshold, NamesFlowModel, RecordsContextSize, ThresholdStanding,
};
use crate::store::faculty_fixture::{NamesFixtureFaculty, RegistersFixtureNames};
use crate::store::handover::HoldsHandovers;
use crate::store::handover_configuration::ReadsHandoverConfiguration;
use crate::store::metaflow::{SeedsMetaflow, SleepsMetaflows};
use crate::store::successor::{OwesSuccessors, SuccessionCause, SuccessorIntent};
use crate::store::{ManagesMetaflowState, ReadsFlowRows, SeedsRole};
use crate::waking::{AtStop, SleepsAndWakesSeats};
use flow_ethos::Metaflow;
use flow_ethos::State;
use meta_signal_flow::{
    ConfigurationChange, ConfigureMetaflow, ConfigureModel, ConfigureThreshold, Continuity,
};
use signal_flow::{
    Address, Aspect, CallerIdentity, FlowLifecycle, Message, Model, Request, Section, SentBy,
};
use std::fs;
use std::io::Write;

const CLAUDE_MODEL: &str = "claude-opus-5-5";

fn seat_address() -> Address {
    Address {
        aspect: Aspect::Mind,
        topic: flow_ethos::Topic("flow".into()),
        model: Model::Sol,
    }
}

/// An exact current Keep for fixtures whose subject is a later launch step.
pub(super) fn kept_for_refresh(fixture: &NexusFixture, at: &Address, owner: &str, body: &str) {
    let store = &fixture.nexus.store;
    store.ensure_live_handover(at, owner).unwrap();
    store
        .keep_handover(
            at,
            at,
            Section {
                title: signal_flow::Title("Handover".into()),
                description: signal_flow::Description("fixture".into()),
                body: signal_flow::Body(body.into()),
            },
            signal_flow::Touch::Unknown,
        )
        .unwrap();
}

/// The Claude seat runs `CLAUDE_MODEL`, whose refresh threshold is
/// `refresh` tokens, and has written a handover qualified for its warning
/// window.
pub(super) fn seat_refreshing_at(fixture: &NexusFixture, refresh: i64) {
    seat_warned_at(fixture, refresh, "fixture");
    fixture
        .nexus
        .store
        .ensure_live_handover(&seat_address(), CLAUDE_SEAT)
        .expect("the fixture seat owns its handover");
    fixture
        .nexus
        .store
        .keep_handover(
            &seat_address(),
            &seat_address(),
            signal_flow::Section {
                title: signal_flow::Title("Handover".into()),
                description: signal_flow::Description("fixture".into()),
                body: signal_flow::Body("fixture".into()),
            },
            signal_flow::Touch::Known(signal_flow::Known_Data {
                flow_id: flow_ethos::FlowId(CLAUDE_SEAT.into()),
                tokens: signal_flow::Tokens(refresh),
                timestamp: signal_flow::Timestamp(1),
            }),
        )
        .expect("handover touch configured");
}

/// The Claude seat runs `CLAUDE_MODEL`, whose refresh threshold is
/// `refresh` tokens and whose handover warning, `words`, goes 15 percent
/// before it; the seat has written no handover.
pub(super) fn seat_warned_at(fixture: &NexusFixture, refresh: i64, words: &str) {
    fixture.nexus.store.seed_role(CallerIdentity {
        flow_id: flow_ethos::FlowId(CLAUDE_SEAT.into()),
        aspect: Aspect::Mind,
        model_name: flow_ethos::ModelName(CLAUDE_MODEL.into()),
    });
    fixture
        .nexus
        .store
        .configure_change(ConfigurationChange::Thresholds(vec![ConfigureThreshold {
            model_name: flow_ethos::ModelName(CLAUDE_MODEL.into()),
            refresh_threshold: meta_signal_flow::RefreshThreshold(refresh),
        }]))
        .expect("threshold configured");
    fixture
        .nexus
        .store
        .configure_change(ConfigurationChange::HandoverPolicies(vec![
            meta_signal_flow::HandoverPolicy {
                model_name: flow_ethos::ModelName(CLAUDE_MODEL.into()),
                warning_share_left: meta_signal_flow::WarningShareLeft(15),
                reminder_text: meta_signal_flow::ReminderText(words.into()),
                every_minutes: meta_signal_flow::EveryMinutes(5),
            },
        ]))
        .expect("handover policy configured");
}

pub(super) fn seat_metaflow(fixture: &NexusFixture, queue: Vec<Request>) {
    fixture.nexus.store.seed_metaflow(seat_metaflow_with(queue));
}

fn seat_metaflow_with(queue: Vec<Request>) -> Metaflow {
    Metaflow {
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
    }
}

fn seat_metaflow_now(fixture: &NexusFixture) -> Metaflow {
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

/// The launch request a refresh's successor is staged under; the intent the
/// tests owe names it, so the refresh resumes the staged launch.
pub(super) const SUCCESSOR_REQUEST: &str = "refresh-c1a0de";

/// Declares the seat's metaflow, continuing as `continuity`, and the model
/// its model and aspect run.
pub(super) fn declare_seat(
    fixture: &NexusFixture,
    continuity: Continuity,
    system_modules: Vec<String>,
) {
    let declarations = vec![ConfigureMetaflow {
        faculty: seat_address().fixture_faculty(),
        effort: meta_signal_flow::Effort::Default,
        leave_outs: signal_flow::LeaveOuts(Vec::new()),
        root_option: None,
        address: seat_address(),
        system_modules: signal_flow::SystemModules(
            system_modules
                .into_iter()
                .map(signal_flow::ModuleIdentity)
                .collect(),
        ),
        prompt_modules: signal_flow::PromptModules(vec![signal_flow::ModuleIdentity(
            "knowledge:main-flow:0".into(),
        )]),
        flow_kind: signal_flow::FlowKind::Regular,
        tool_set: signal_flow::ToolSet::Default,
        continuity,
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
        .configure_change(ConfigurationChange::Metaflows(declarations))
        .expect("metaflow declared");
    fixture
        .nexus
        .store
        .configure_change(ConfigurationChange::Models(vec![ConfigureModel {
            model: Model::Sol,
            native: meta_signal_flow::Native("fixture-model".into()),
        }]))
        .expect("successor model configured");
}

/// The successor a refresh of the seat launches, staged as far as its
/// ambiguous first prompt, whose receipt the fixture then writes: the
/// refresh's Replace resumes it and finds it confirmed.
pub(super) fn staged_refresh_successor(fixture: &NexusFixture) -> StagedLaunch {
    let mut successor = fixture.staged_launch(SUCCESSOR_REQUEST, Some(CLAUDE_SEAT));
    successor.profile.address = seat_address();
    successor.profile.model_name = flow_ethos::ModelName("fixture-model".into());
    // staged_launch already declares fixture-session and binds this launch
    // to that named test route; do not substitute Herdr's unnamed profile.
    successor.profile.remembering =
        signal_flow::Remembering::Predecessors(signal_flow::RememberingDepth(0));
    successor.profile.instruction_prompt.0.clear();
    let store = &fixture.nexus.store;
    if store
        .kept_handover_body(&seat_address(), CLAUDE_SEAT)
        .unwrap()
        .is_none()
    {
        kept_for_refresh(fixture, &seat_address(), CLAUDE_SEAT, "fixture");
    }
    let kept = store
        .kept_handover_body(&seat_address(), CLAUDE_SEAT)
        .unwrap()
        .unwrap();
    successor.composed = fixture
        .nexus
        .composer
        .current()
        .compose_in_root(
            HarnessedProfile {
                remembered_flows: crate::generated::starter::RememberedFlows(Vec::new()),
                harness_kind: signal_flow::HarnessKind::Codex,
                launch_profile: successor.profile.clone(),
            },
            Vec::new(),
            HandoverRoot::Kept(&kept),
            &[],
        )
        .expect("refresh successor composes");
    successor
}

/// The refresh's successor is owed under the staged launch's request.
pub(super) fn owe_staged_successor(fixture: &NexusFixture) {
    fixture
        .nexus
        .store
        .owe_successor(SuccessorIntent {
            address: seat_address(),
            predecessor: crate::generated::memory::Predecessor(CLAUDE_SEAT.into()),
            succession_cause: SuccessionCause::Refresh,
            launch_request_id: signal_flow::LaunchRequestId(SUCCESSOR_REQUEST.into()),
        })
        .expect("successor owed");
}

/// A real Refresh races both admission paths while Ack holds a staged
/// queue snapshot. Before the first native submission receipts, the
/// Pending successor owns the exact address hold and both original
/// acceptance IDs must be present in that successor's durable queue.
#[test]
fn refresh_ack_serializes_both_admissions_and_pending_successor_keeps_exact_ids() {
    successor_ack_serializes_both_admissions(ReplacementEntry::Refresh);
}

#[test]
fn immediate_replace_post_ack_admits_both_sends_to_the_exact_pending_successor() {
    successor_ack_serializes_both_admissions(ReplacementEntry::Replace);
}

#[test]
fn launch_as_replace_post_ack_admits_both_sends_to_the_exact_pending_successor() {
    successor_ack_serializes_both_admissions(ReplacementEntry::Launch);
}

#[test]
fn ordered_launch_post_ack_admits_both_sends_to_the_exact_pending_successor() {
    successor_ack_serializes_both_admissions(ReplacementEntry::OrderedLaunch);
}

enum ReplacementEntry {
    Refresh,
    Replace,
    Launch,
    OrderedLaunch,
}

fn successor_ack_serializes_both_admissions(entry: ReplacementEntry) {
    use crate::DispatchesSerially;
    use crate::event_wait::AwaitsDirectory;
    use crate::generated::memory::{SeatActivity, SeatStanding};
    use crate::generated::send_tool::{Arguments, HandlesSendCall, SendOutcome};
    use crate::sending::{LaunchesDeclared, SendsRequests};
    use crate::store::ReadsLaunchAttempt;
    use crate::store::address_hold::HoldsLaunchAddress;
    use crate::store::current_seat::RecordsCurrentSeats;
    use crate::store::logical_delivery::RecordsLogicalDeliveries;
    use crate::store::ordered_replacement::OrdersReplacements;
    use crate::test_faults::PausesAckCommit;
    use signal_flow::{
        DeliveryState, Input, InstructionPrompt, LaunchRequest, Origin, Output,
        PrivateSendResponse, Remembering, RememberingDepth, SendRequest, SendableMessage,
        SendableRequest,
    };
    use std::sync::{TryLockError, mpsc};
    use std::time::{Duration, Instant};

    let (fixture, world) = super::open_requests::resting_seat();
    let target = seat_address();
    let nexus = &fixture.nexus;
    let store = &nexus.store;
    let (ack_staged, commit_ack) = store.faults.hold_ack_commit();

    // Stop the actual startup socket's first submission before it
    // writes the transcript receipt or replies.
    fs::write(world.state.join("hold-startup-prompt"), "").unwrap();
    let before_receipt = world.state.join("startup-prompt-held");
    let declared = || LaunchRequest {
        address: target.clone(),
        remembering: Remembering::Predecessors(RememberingDepth(1)),
        instruction_prompt: InstructionPrompt("Take over at the address.".into()),
    };
    let predecessor = super::open_requests::RESTING_SEAT;
    let (input, ordered_request) = match entry {
        ReplacementEntry::Refresh => (Some(Input::Refresh(target.clone())), None),
        ReplacementEntry::Replace => (Some(nexus.declared_launch(declared()).unwrap()), None),
        ReplacementEntry::Launch => (Some(Input::Launch(declared())), None),
        ReplacementEntry::OrderedLaunch => {
            store
                .record_observation(
                    predecessor,
                    Some(SeatStanding::Alive(SeatActivity::Working)),
                )
                .unwrap();
            let ordered = nexus.dispatch_serially(Input::Launch(declared()), Origin::Unbound);
            let Output::LaunchPending(attempt) = ordered else {
                panic!("the Launch must wait for the predecessor's rest: {ordered:?}");
            };
            assert!(
                store
                    .ordered_launch_request(&attempt.launch_request_id.0)
                    .unwrap()
                    .is_some()
            );
            super::waking::rested_at_stop(&fixture, predecessor);
            (None, Some(attempt.launch_request_id))
        }
    };

    std::thread::scope(|scope| {
        let replacement = scope.spawn(|| match input {
            Some(input) => Ok(nexus.dispatch_serially(input, Origin::Unbound)),
            None => Err(nexus.settle_stopped(predecessor)),
        });
        ack_staged
            .recv_timeout(Duration::from_secs(8))
            .expect("actual successor reached Ack with its queue snapshot staged");
        assert!(matches!(
            nexus.dispatch_gate.try_lock(),
            Err(TryLockError::WouldBlock)
        ));
        let old = store.metaflow(&target).unwrap().unwrap();
        assert_eq!(
            old.state,
            State::Awake(flow_ethos::FlowId(
                super::open_requests::RESTING_SEAT.into()
            ))
        );
        assert!(old.queue.0.is_empty());

        let (ordinary_reply, ordinary_answer) = mpsc::channel();
        let (tool_reply, tool_answer) = mpsc::channel();
        let ordinary_target = target.clone();
        scope.spawn(move || {
            let answer = nexus.admit_ordinary_send(
                SendRequest {
                    address: ordinary_target,
                    sendable_message: SendableMessage::Soft(SendableRequest::Question(
                        "ordinary across staged Ack".into(),
                    )),
                },
                None,
            );
            ordinary_reply.send(answer.private_response).unwrap();
        });
        let mut tool = super::send_tool::tool_call(
            "ack-race-thread",
            "ack-race-call",
            "tool across staged Ack",
        );
        tool.arguments = Arguments(
            serde_json::json!({
                "target": {"aspect":"Mind", "topic":"flow", "model":"Sol"},
                "kind":"Question", "body":"tool across staged Ack",
            })
            .to_string(),
        );
        scope.spawn(move || tool_reply.send(nexus.handle_send_call(tool)).unwrap());
        assert_eq!(
            ordinary_answer.recv_timeout(Duration::from_millis(100)),
            Err(mpsc::RecvTimeoutError::Timeout)
        );
        assert_eq!(
            tool_answer.recv_timeout(Duration::from_millis(100)),
            Err(mpsc::RecvTimeoutError::Timeout)
        );
        commit_ack.send(()).unwrap();

        assert!(
            world
                .state
                .until_holds(Instant::now() + Duration::from_secs(8), &mut || {
                    before_receipt.exists()
                })
        );
        let pending = store.metaflow(&target).unwrap().unwrap();
        let State::Awake(successor) = &pending.state else {
            panic!("{pending:?}")
        };
        assert_ne!(successor.0, super::open_requests::RESTING_SEAT);
        let node = store.flow_node(&successor.0).unwrap().unwrap();
        assert_eq!(node.flow_lifecycle, FlowLifecycle::Pending);
        let hold = store.address_hold(&successor.0).unwrap().unwrap();
        assert_eq!(hold.address, target);
        let intent = store.successor_intent(&target).unwrap().unwrap();
        if let Some(expected) = ordered_request {
            assert_eq!(intent.launch_request_id, expected);
        }
        let attempt = store
            .launch_attempt(&intent.launch_request_id.0)
            .unwrap()
            .unwrap();
        assert_eq!(
            attempt.registration_acknowledgement_option.unwrap().flow_id,
            *successor
        );
        assert!(
            attempt.prompt_delivery_result_option.is_none(),
            "startup still has no receipt"
        );

        let PrivateSendResponse::SendAccepted(ordinary) = ordinary_answer
            .recv_timeout(Duration::from_secs(5))
            .expect("ordinary admission completes while native submission waits")
        else {
            panic!("ordinary admission did not accept the exact Pending successor");
        };
        let SendOutcome::Accepted(tool) = tool_answer
            .recv_timeout(Duration::from_secs(5))
            .expect("tool admission completes while native submission waits")
        else {
            panic!("tool did not accept the exact Pending successor");
        };
        let tool = tool.send_acceptance;
        let queue = store.metaflow(&target).unwrap().unwrap().queue;
        assert_eq!(queue.0.len(), 2);
        for accepted in [&ordinary, &tool] {
            assert!(
                queue.0.iter().any(|entry| {
                    entry.request_id == accepted.request_id
                        && entry.delivery_id == accepted.delivery_id
                }),
                "accepted ID missing from durable queue: {accepted:?}"
            );
            let logical = store
                .logical_delivery_snapshot(&accepted.delivery_id)
                .unwrap()
                .unwrap();
            assert_eq!(logical.request_id, accepted.request_id);
            assert_eq!(logical.delivery_state, DeliveryState::Queued);
        }

        fs::write(world.state.join("release-startup-prompt"), "").unwrap();
        let response = replacement.join().unwrap();
        assert!(
            matches!(
                response,
                Ok(Output::Refreshed(_) | Output::Replaced(_) | Output::ReapPending(_))
                    | Err(AtStop::Refreshed(_) | AtStop::ReapPending(_))
            ),
            "{response:?}"
        );
        for accepted in [&ordinary, &tool] {
            let logical = store
                .logical_delivery_snapshot(&accepted.delivery_id)
                .unwrap()
                .unwrap();
            assert_eq!(logical.request_id, accepted.request_id);
            if logical.delivery_state == DeliveryState::Queued {
                let final_queue = store.metaflow(&target).unwrap().unwrap().queue;
                assert!(
                    final_queue
                        .0
                        .iter()
                        .any(|entry| entry.delivery_id == accepted.delivery_id)
                );
            } else {
                assert!(
                    matches!(
                        logical.delivery_state,
                        DeliveryState::Delivered(_) | DeliveryState::Read
                    ),
                    "{logical:?}"
                );
            }
        }
    });
}

fn lifecycle(fixture: &NexusFixture, flow_id: &str) -> FlowLifecycle {
    fixture
        .nexus
        .store
        .flow_node(flow_id)
        .unwrap()
        .expect("the flow's row is kept")
        .flow_lifecycle
}

/// The threshold belongs to the model: a flow's last measured context is
/// judged against the threshold configured for the model it runs, and a
/// model with none configured is never refreshed.
#[test]
fn a_flow_s_context_is_judged_against_its_model_s_threshold() {
    let fixture = NexusFixture::new();
    claude_seat(&fixture, 150_000);
    assert_eq!(
        fixture.nexus.store.threshold_standing(CLAUDE_SEAT).unwrap(),
        ThresholdStanding::NoThreshold,
        "Flow knows no model for the seat"
    );
    seat_refreshing_at(&fixture, 200_000);
    assert_eq!(
        fixture.nexus.store.threshold_standing(CLAUDE_SEAT).unwrap(),
        ThresholdStanding::Unmeasured
    );
    fixture
        .nexus
        .store
        .record_context_size(CLAUDE_SEAT, 199_999)
        .unwrap();
    assert!(!fixture.nexus.store.past_threshold(CLAUDE_SEAT).unwrap());
    fixture
        .nexus
        .store
        .record_context_size(CLAUDE_SEAT, 200_000)
        .unwrap();
    fixture
        .nexus
        .store
        .keep_handover(
            &seat_address(),
            &seat_address(),
            signal_flow::Section {
                title: signal_flow::Title("fixture".into()),
                description: signal_flow::Description("fixture".into()),
                body: signal_flow::Body("fixture".into()),
            },
            signal_flow::Touch::Known(signal_flow::Known_Data {
                flow_id: flow_ethos::FlowId(CLAUDE_SEAT.into()),
                tokens: signal_flow::Tokens(200_000),
                timestamp: signal_flow::Timestamp(1),
            }),
        )
        .unwrap();
    assert!(fixture.nexus.store.past_threshold(CLAUDE_SEAT).unwrap());
    // Another model's threshold is not this flow's.
    fixture
        .nexus
        .store
        .configure_change(ConfigurationChange::Thresholds(vec![ConfigureThreshold {
            model_name: flow_ethos::ModelName("gpt-6.2-sol".into()),
            refresh_threshold: meta_signal_flow::RefreshThreshold(150_000),
        }]))
        .unwrap();
    assert_eq!(
        fixture.nexus.store.threshold_standing(CLAUDE_SEAT).unwrap(),
        ThresholdStanding::NoThreshold
    );
}

/// A seat that rests past its model's threshold is told nothing and handed
/// nothing: its pane is closed and its flow recorded Stopped, its metaflow
/// Asleep with the flow in Past, in the same event, and the Notice queued
/// for it, which wakes nothing, stays queued for the metaflow's next flow.
#[test]
fn a_seat_resting_past_its_threshold_is_reaped_and_its_work_kept_for_the_next_flow() {
    let fixture = NexusFixture::new();
    fixture.accept_pane_operations(
        vec![claude_agent(&fixture)],
        PromptFixture::Prompted("w1:p3"),
    );
    claude_seat(&fixture, 230_000);
    append_main_rows(&fixture, &[end_turn("last-turn")]);
    seat_refreshing_at(&fixture, 200_000);
    declare_seat(
        &fixture,
        Continuity::OneShot,
        vec!["spirit:core:0".into(), "intent:flow:0".into()],
    );
    seat_metaflow(
        &fixture,
        vec![Request::Notice("Held for the next flow.".into())],
    );

    fixture.nexus.after_report(
        &flow_ethos::FlowId(CLAUDE_SEAT.to_owned().to_owned()),
        &claude_stop(&fixture),
    );
    assert_eq!(
        fixture.nexus.store.context_size(CLAUDE_SEAT).unwrap(),
        Some(230_000)
    );

    assert!(closed(&fixture), "the seat's pane is closed");
    assert!(
        fixture.typed().is_none(),
        "nothing is typed into a seat past its threshold"
    );
    let node = fixture
        .nexus
        .store
        .flow_node(CLAUDE_SEAT)
        .unwrap()
        .expect("the flow's row is kept");
    assert_eq!(node.flow_lifecycle, FlowLifecycle::Stopped);
    let metaflow = seat_metaflow_now(&fixture);
    assert_eq!(metaflow.state, State::Asleep);
    assert_eq!(
        metaflow.past,
        flow_ethos::Past(vec![flow_ethos::FlowId(CLAUDE_SEAT.to_owned())])
    );
    assert_eq!(
        metaflow
            .queue
            .0
            .iter()
            .map(|queued| match &queued.message {
                Message::HardAbrupt(request)
                | Message::MiddleAbrupt(request)
                | Message::Soft(request) => request,
            })
            .collect::<Vec<_>>(),
        [&Request::Notice("Held for the next flow.".into())],
        "the work waits for the next flow"
    );
}

/// A seat past its threshold whose Stop finds it working, Herdr showing its
/// pane Working and its transcript no ended turn, is refreshed at that Stop:
/// the Stop is its idle event, whatever it shows. Its pane is closed, its
/// flow recorded Stopped, and the Notice queued for it stays queued for its
/// next flow.
#[test]
fn a_seat_past_its_threshold_shown_working_is_refreshed_at_its_stop() {
    let fixture = NexusFixture::new();
    fixture.accept_pane_operations(
        vec![{
            let mut agent = claude_agent(&fixture);
            agent["agent_status"] = serde_json::Value::String("working".into());
            agent
        }],
        PromptFixture::Prompted("w1:p3"),
    );
    claude_seat(&fixture, 230_000);
    seat_warned_at(&fixture, 200_000, "fixture");
    declare_seat(
        &fixture,
        Continuity::OneShot,
        vec!["spirit:core:0".into(), "intent:flow:0".into()],
    );
    seat_metaflow(
        &fixture,
        vec![Request::Notice("Held for the next flow.".into())],
    );

    fixture.nexus.after_report(
        &flow_ethos::FlowId(CLAUDE_SEAT.to_owned().to_owned()),
        &claude_stop(&fixture),
    );

    assert!(closed(&fixture), "the working seat's pane is closed");
    assert!(fixture.typed().is_none(), "nothing is typed into it");
    assert_eq!(lifecycle(&fixture, CLAUDE_SEAT), FlowLifecycle::Stopped);
    let metaflow = seat_metaflow_now(&fixture);
    assert_eq!(metaflow.state, State::Asleep);
    assert_eq!(
        metaflow.queue.0.len(),
        1,
        "the work waits for the next flow"
    );
}

/// A seat past its threshold whose turn ends with a subagent and a monitor
/// in flight keeps both its jobs and its refresh obligation until a safe Stop.
#[test]
fn an_overdue_refresh_preserves_live_background_work_until_a_safe_stop() {
    use super::waking::{background_task, report_claude_stop};
    use signal_flow::BackgroundTaskKind;
    let fixture = NexusFixture::new();
    fixture.accept_pane_operations(
        vec![claude_agent(&fixture)],
        PromptFixture::Prompted("w1:p3"),
    );
    claude_seat(&fixture, 230_000);
    append_main_rows(&fixture, &[end_turn("last-turn")]);
    seat_warned_at(&fixture, 200_000, "fixture");
    declare_seat(
        &fixture,
        Continuity::OneShot,
        vec!["spirit:core:0".into(), "intent:flow:0".into()],
    );
    seat_metaflow(
        &fixture,
        vec![Request::Notice("Held for the next flow.".into())],
    );

    report_claude_stop(
        &fixture,
        vec![
            background_task("a1", BackgroundTaskKind::Subagent),
            background_task("m1", BackgroundTaskKind::Monitor),
        ],
    );
    use crate::generated::memory::{SeatActivity, SeatStanding};
    use crate::store::current_seat::{CurrentSeatRead, RecordsCurrentSeats};
    use crate::waking::JudgesClosingRest;
    assert!(!closed(&fixture));
    assert_eq!(lifecycle(&fixture, CLAUDE_SEAT), FlowLifecycle::Active);
    // Temporarily losing the source cannot certify that either job ended.
    fixture
        .nexus
        .store
        .record_observation(CLAUDE_SEAT, None)
        .unwrap();
    assert!(matches!(
        fixture.nexus.store.current_seat(CLAUDE_SEAT).unwrap(),
        CurrentSeatRead::NoRecord
    ));
    fixture
        .nexus
        .store
        .record_observation(
            CLAUDE_SEAT,
            Some(SeatStanding::Alive(SeatActivity::Resting)),
        )
        .unwrap();
    assert!(!fixture.nexus.rests_for_closing(CLAUDE_SEAT));
    report_claude_stop(&fixture, vec![]);
    assert!(closed(&fixture), "the seat's pane is closed");
    assert!(fixture.typed().is_none(), "nothing is typed into it");
    assert_eq!(lifecycle(&fixture, CLAUDE_SEAT), FlowLifecycle::Stopped);
    let metaflow = seat_metaflow_now(&fixture);
    assert_eq!(metaflow.state, State::Asleep);
    assert_eq!(
        metaflow.past,
        flow_ethos::Past(vec![flow_ethos::FlowId(CLAUDE_SEAT.to_owned())])
    );
    assert_eq!(
        metaflow.queue.0.len(),
        1,
        "the work waits for the next flow"
    );
}

/// A flow busy across several turns, every Stop naming background work and
/// Herdr showing it Working, is sent its handover warning once its context
/// reaches the warning share of its threshold, at MiddleAbrupt, the
/// configured words and nothing else. Neither the warning, a failed Keep,
/// nor reaching the threshold moves the seat.
#[test]
fn a_busy_maintained_flow_is_warned_once_and_kept_until_a_successor_confirms() {
    use super::waking::{background_task, report_claude_stop};
    use crate::store::handover_reminders::SchedulesHandoverReminders;
    use signal_flow::BackgroundTaskKind;
    const WORDS: &str = "Write your handover now.";
    let usage = |tokens: i64| {
        serde_json::json!({"type":"assistant","message":{"usage":{
            "input_tokens": 3,
            "cache_read_input_tokens": tokens - 13,
            "cache_creation_input_tokens": 10,
            "output_tokens": 50
        }}})
    };
    let fixture = NexusFixture::new();
    fixture.accept_pane_operations(
        vec![{
            let mut agent = claude_agent(&fixture);
            agent["agent_status"] = serde_json::Value::String("working".into());
            agent
        }],
        PromptFixture::Prompted("w1:p3"),
    );
    claude_seat(&fixture, 150_000);
    seat_warned_at(&fixture, 200_000, WORDS);
    declare_seat(
        &fixture,
        Continuity::Maintained,
        vec!["spirit:core:0".into(), "intent:flow:0".into()],
    );
    seat_metaflow(&fixture, vec![]);
    fixture
        .nexus
        .store
        .ensure_live_handover(&seat_address(), CLAUDE_SEAT)
        .unwrap();
    let busy = || {
        vec![
            background_task("a1", BackgroundTaskKind::Subagent),
            background_task("b1", BackgroundTaskKind::Shell),
        ]
    };

    // Two turns below the warning share: neither warned nor refreshed.
    report_claude_stop(&fixture, busy());
    append_main_rows(&fixture, &[usage(160_000)]);
    report_claude_stop(&fixture, busy());
    assert_eq!(
        fixture.nexus.store.context_size(CLAUDE_SEAT).unwrap(),
        Some(160_000)
    );
    assert!(!closed(&fixture), "below the warning the seat runs on");
    assert!(
        fixture
            .nexus
            .store
            .handover_reminder(&seat_address(), 0)
            .unwrap()
            .is_none()
    );

    // The turn that reaches the warning share is warned, not refreshed.
    append_main_rows(&fixture, &[usage(175_000)]);
    report_claude_stop(&fixture, busy());
    let reminder = fixture
        .nexus
        .store
        .handover_reminder(&seat_address(), 0)
        .unwrap()
        .expect("the warning opened");
    assert_eq!(reminder.sent, crate::generated::memory::Sent(1));
    assert!(!closed(&fixture), "the warned seat is not refreshed yet");
    assert_eq!(
        seat_metaflow_now(&fixture).state,
        State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into()))
    );
    let typed = fixture.typed().expect("the warning reached the pane");
    let notice = WORDS;
    assert!(typed.contains(notice), "{typed}");
    assert!(!typed.contains("handover.md"), "{typed}");
    assert!(!typed.contains("Refresh."), "{typed}");

    // The warning stays owed without destroying the busy harness.
    append_main_rows(&fixture, &[usage(180_000)]);
    report_claude_stop(&fixture, busy());
    assert!(!closed(&fixture));
    assert_eq!(
        fixture
            .nexus
            .store
            .handover_reminder(&seat_address(), 0)
            .unwrap()
            .unwrap()
            .sent,
        crate::generated::memory::Sent(1)
    );
    let rejected = fixture.nexus.store.keep_handover_for_flow(
        &crate::store::handover::HandoverWriter {
            address: seat_address(),
            flow_id: "not-the-current-writer".into(),
        },
        signal_flow::Section {
            title: signal_flow::Title("Handover".into()),
            description: signal_flow::Description("new".into()),
            body: signal_flow::Body("not admitted".into()),
        },
        signal_flow::Touch::Unknown,
    );
    assert_eq!(rejected, Err(signal_flow::HandoverRefusal::NotOwner));
    for tokens in [180_000, 200_000, 230_000] {
        append_main_rows(&fixture, &[usage(tokens)]);
        report_claude_stop(&fixture, vec![]);
        assert!(!closed(&fixture));
        assert_eq!(lifecycle(&fixture, CLAUDE_SEAT), FlowLifecycle::Active);
        assert_eq!(
            seat_metaflow_now(&fixture).state,
            State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into()))
        );
        use crate::store::successor::OwesSuccessors;
        assert!(
            fixture
                .nexus
                .store
                .successor_intent(&seat_address())
                .unwrap()
                .is_none()
        );
    }
}

/// An OnDemand seat resting past its threshold whose successor cannot be
/// composed is not closed: its Address keeps its flow, which is handed what
/// is queued for it, and the refusal is told to no flow.
#[test]
fn a_seat_whose_successor_cannot_compose_stays_and_is_handed_its_queue() {
    let fixture = NexusFixture::new();
    fixture.accept_pane_operations(
        vec![claude_agent(&fixture)],
        PromptFixture::Prompted("w1:p3"),
    );
    claude_seat(&fixture, 230_000);
    append_main_rows(&fixture, &[end_turn("last-turn")]);
    seat_refreshing_at(&fixture, 200_000);
    // No declaration and no launch of the seat's names a successor.
    seat_metaflow(&fixture, vec![Request::Order("Still yours.".into())]);
    // The Astra of the seat's aspect and topic, and the Psyche core Opus
    // a refused successor was once told to, are held: neither is told.
    let held = [
        signal_flow::Address {
            model: Model::Astra,
            ..seat_address()
        },
        signal_flow::Address {
            aspect: Aspect::Psyche,
            topic: flow_ethos::Topic("core".into()),
            model: Model::Opus,
        },
    ];
    for address in &held {
        fixture.nexus.store.seed_metaflow(Metaflow {
            address: address.clone(),
            state: State::Asleep,
            past: flow_ethos::Past(vec![]),
            queue: flow_ethos::Queue(vec![]),
        });
    }

    fixture.nexus.after_report(
        &flow_ethos::FlowId(CLAUDE_SEAT.to_owned().to_owned()),
        &claude_stop(&fixture),
    );

    assert!(!closed(&fixture), "the seat's pane stays open");
    assert!(
        fixture
            .typed()
            .is_some_and(|typed| typed.contains("Still yours.")),
        "the kept seat is handed its queue"
    );
    assert_eq!(
        seat_metaflow_now(&fixture).state,
        State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into()))
    );
    // The refusal is told to no flow: no message is queued anywhere, and
    // only the seat's own metaflow and the two held are Flow's.
    let metaflows = crate::store::ManagesMetaflowState::list_metaflows(&*fixture.nexus.store)
        .expect("metaflows list");
    assert_eq!(metaflows.len(), 3, "{metaflows:?}");
    for address in &held {
        let metaflow = fixture
            .nexus
            .store
            .metaflow(address)
            .unwrap()
            .expect("the held metaflow");
        assert!(metaflow.queue.0.is_empty(), "{address:?} is told nothing");
    }
}

/// A resting OneShot closes normally on both sides of a refresh threshold.
#[test]
fn a_one_shot_finishes_without_refresh_both_sides_of_the_threshold() {
    for tokens in [199_999, 200_000] {
        let fixture = NexusFixture::new();
        fixture.accept_pane_operations(
            vec![claude_agent(&fixture)],
            PromptFixture::Prompted("w1:p3"),
        );
        claude_seat(&fixture, tokens);
        append_main_rows(&fixture, &[end_turn("last-turn")]);
        // This test isolates the hard threshold; the warning-band case
        // has a separate oracle for the warning turn and the next safe rest.
        fixture.nexus.store.seed_role(CallerIdentity {
            flow_id: flow_ethos::FlowId(CLAUDE_SEAT.into()),
            aspect: Aspect::Mind,
            model_name: flow_ethos::ModelName(CLAUDE_MODEL.into()),
        });
        fixture
            .nexus
            .store
            .configure_change(ConfigurationChange::Thresholds(vec![ConfigureThreshold {
                model_name: flow_ethos::ModelName(CLAUDE_MODEL.into()),
                refresh_threshold: meta_signal_flow::RefreshThreshold(200_000),
            }]))
            .unwrap();
        declare_seat(
            &fixture,
            Continuity::OneShot,
            vec!["spirit:core:0".into(), "intent:flow:0".into()],
        );
        seat_metaflow(&fixture, vec![]);
        fixture
            .nexus
            .store
            .record_context_size(CLAUDE_SEAT, tokens)
            .unwrap();
        let at_stop = fixture.nexus.settle_stopped(CLAUDE_SEAT);
        assert_eq!(at_stop, AtStop::Slept(seat_address()));
        assert_eq!(seat_metaflow_now(&fixture).state, State::Asleep);
        assert!(closed(&fixture), "{tokens}");
    }
}

#[test]
fn a_one_shot_close_retains_specific_route_failure() {
    use crate::HoldsStopRequest;
    use crate::store::recipient_retries::{ObservesRetryCompletion, RetriesRecipients};
    use std::time::{Duration, Instant};
    let fixture = NexusFixture::new();
    fixture.accept_pane_operations(vec![], PromptFixture::Prompted("w1:p3"));
    claude_seat(&fixture, 210_000);
    append_main_rows(&fixture, &[end_turn("ready-on-transport")]);
    seat_warned_at(&fixture, 200_000, "threshold");
    declare_seat(
        &fixture,
        Continuity::OneShot,
        vec!["spirit:core:0".into(), "intent:flow:0".into()],
    );
    seat_metaflow(&fixture, vec![]);
    fixture
        .nexus
        .store
        .record_context_size(CLAUDE_SEAT, 210_000)
        .unwrap();
    assert_eq!(
        fixture.nexus.settle_stopped(CLAUDE_SEAT),
        AtStop::Kept(crate::waking::KeptAtStop::SleepRefused(Box::new(
            crate::generated::operation::Outcome::Failed(
                crate::generated::operation::Failed_Data::HerdrRefused
            )
        )))
    );
    assert!(!closed(&fixture));
    fixture.accept_pane_operations(
        vec![claude_agent(&fixture)],
        PromptFixture::Prompted("w1:p3"),
    );
    fixture.nexus.watch_recipient_retries().unwrap();
    std::thread::scope(|scope| {
        struct Stop<'a>(&'a crate::RunningNexus);
        impl Drop for Stop<'_> {
            fn drop(&mut self) {
                self.0.stopping.request();
            }
        }
        scope.spawn(|| fixture.nexus.serve_recipient_retries());
        let _stop = Stop(&fixture.nexus);
        fixture.nexus.route_ready(&seat_address(), CLAUDE_SEAT);
        assert!(
            fixture
                .nexus
                .store
                .completed_by(&[seat_address()], Instant::now() + Duration::from_secs(8))
        );
        assert_eq!(seat_metaflow_now(&fixture).state, State::Asleep);
        assert!(closed(&fixture));
    });
}

#[test]
fn manual_maintained_keeps_cold_context_and_drains_work_to_the_same_seat() {
    use crate::store::handover_reminders::SchedulesHandoverReminders;
    use crate::store::logical_delivery::RecordsLogicalDeliveries;
    use crate::store::metaflow_declaration::ReadsMetaflowDeclarations;
    let fixture = NexusFixture::new();
    fixture.accept_pane_operations(
        vec![claude_agent(&fixture)],
        PromptFixture::Prompted("w1:p3"),
    );
    claude_seat(&fixture, 230_000);
    let mut old_turn = end_turn("cold-turn");
    old_turn["timestamp"] = serde_json::Value::String("2020-01-01T00:00:00.000Z".into());
    append_main_rows(&fixture, &[old_turn]);
    seat_warned_at(&fixture, 200_000, "automatic threshold warning");
    declare_seat(
        &fixture,
        Continuity::Maintained,
        vec!["spirit:core:0".into()],
    );
    seat_metaflow(&fixture, vec![]);
    owe_staged_successor(&fixture);
    let at = seat_address();
    let generation = fixture
        .nexus
        .store
        .ensure_live_handover(&at, CLAUDE_SEAT)
        .unwrap()
        .handover_generation;
    fixture
        .nexus
        .store
        .hold_handover_reminder(crate::generated::memory::HandoverReminder {
            address: at.clone(),
            handover_generation: generation,
            model_name: flow_ethos::ModelName(CLAUDE_MODEL.into()),
            opened_at: crate::generated::memory::OpenedAt(0),
            next_due: crate::generated::memory::NextDue(0),
            sent: crate::generated::memory::Sent(0),
            every_minutes: meta_signal_flow::EveryMinutes(5),
            reminder_text: meta_signal_flow::ReminderText("old automatic warning".into()),
        })
        .unwrap();
    let change = ConfigurationChange::AmendAtAddress(meta_signal_flow::AmendAtAddress_Data {
        address: at.clone(),
        change: meta_signal_flow::Change::RefreshMode(meta_signal_flow::RefreshMode::Manual),
    });
    fixture.nexus.store.configure_change(change).unwrap();
    assert_eq!(
        fixture.nexus.store.refresh_mode(&at).unwrap(),
        meta_signal_flow::RefreshMode::Manual
    );
    let configured = fixture
        .nexus
        .store
        .configuration_snapshot()
        .unwrap()
        .unwrap();
    assert!(
        configured
            .configured_metaflows
            .0
            .iter()
            .any(|declared| declared.address == at
                && declared.refresh_mode == meta_signal_flow::RefreshMode::Manual)
    );
    let before = fixture.nexus.store.flow_node(CLAUDE_SEAT).unwrap().unwrap();

    fixture.nexus.recover_wakes();
    assert!(fixture.nexus.store.successor_intent(&at).unwrap().is_none());
    super::waking::report_claude_stop(&fixture, vec![]);
    assert_eq!(
        fixture
            .nexus
            .store
            .handover_reminder(&at, generation.0)
            .unwrap()
            .unwrap()
            .sent
            .0,
        1
    );
    assert!(
        fixture
            .typed()
            .is_some_and(|text| text.contains("automatic threshold warning")
                && !text.contains("old automatic warning")
                && !text.contains("Refresh."))
    );
    assert_eq!(
        fixture.nexus.store.context_size(CLAUDE_SEAT).unwrap(),
        Some(230_000)
    );
    assert_eq!(
        fixture
            .nexus
            .store
            .flow_node(CLAUDE_SEAT)
            .unwrap()
            .unwrap()
            .session_id,
        before.session_id
    );
    assert!(!closed(&fixture));

    super::waking::report_claude_stop(&fixture, vec![]);
    assert!(crate::waking::HoldsSoftForIdle::rests_now(
        &fixture.nexus,
        CLAUDE_SEAT
    ));

    fixture
        .nexus
        .store
        .accept_logical_delivery(
            &at,
            SentBy::Unbound,
            flow_ethos::Delivery::Wake,
            Message::Soft(Request::Order("Work for the retained seat.".into())),
            None,
        )
        .unwrap();
    fixture.nexus.wake_due(at);
    assert!(
        fixture
            .typed()
            .is_some_and(|text| text.contains("Work for the retained seat."))
    );
    assert_eq!(
        seat_metaflow_now(&fixture).state,
        State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into()))
    );
    assert!(!closed(&fixture));
}

/// A Maintained metaflow is never left without a flow: its seat resting
/// past its threshold with nothing queued has its successor started and
/// confirmed first; only then is the predecessor recorded Stopped and its
/// pane closed, and the owed successor is given in the write that confirms
/// it.
#[test]
fn a_maintained_seat_refreshed_with_nothing_queued_starts_its_successor_first() {
    let fixture = NexusFixture::new();
    claude_seat(&fixture, 200_000);
    append_main_rows(&fixture, &[end_turn("last-turn")]);
    seat_refreshing_at(&fixture, 200_000);
    seat_metaflow(&fixture, vec![]);
    let mut successor = staged_refresh_successor(&fixture);
    successor.stage_to_ambiguity(&fixture.nexus);
    successor.write_receipt();
    declare_seat(
        &fixture,
        Continuity::Maintained,
        vec!["spirit:core:0".into(), "intent:flow:0".into()],
    );
    seat_metaflow(&fixture, vec![]);
    owe_staged_successor(&fixture);
    fixture.herdr_for_replacement_showing(0, vec![claude_agent(&fixture)]);
    fixture
        .nexus
        .store
        .record_context_size(CLAUDE_SEAT, 200_000)
        .unwrap();
    let before = seat_metaflow_now(&fixture);
    let standing = fixture.nexus.store.threshold_standing(CLAUDE_SEAT).unwrap();
    let green = fixture
        .nexus
        .store
        .handover_green(&seat_address(), CLAUDE_SEAT, 200_000)
        .unwrap();
    assert!(
        matches!(before.state, State::Awake(ref id) if id.0 == CLAUDE_SEAT),
        "state={:?} row={:?}",
        before.state,
        fixture
            .nexus
            .store
            .handover_memory(&seat_address())
            .unwrap()
    );
    assert!(
        matches!(standing, ThresholdStanding::Past { .. }),
        "standing={standing:?} model={:?}",
        fixture.nexus.store.flow_model(CLAUDE_SEAT).unwrap()
    );
    assert!(
        green,
        "green={green} row={:?} policies={:?} model={:?}",
        fixture
            .nexus
            .store
            .handover_memory(&seat_address())
            .unwrap(),
        fixture.nexus.store.handover_policies().unwrap(),
        fixture.nexus.store.flow_model(CLAUDE_SEAT).unwrap()
    );

    // The successor started first; the predecessor's reap is owed, and its
    // worker closes the pane and hands the generation on.
    let at_stop = fixture.nexus.settle_stopped(CLAUDE_SEAT);
    assert!(
        matches!(
            &at_stop,
            AtStop::ReapPending(pending)
                if pending.address == seat_address()
                    && pending.reap_standing == signal_flow::ReapStanding::Owed
        ),
        "{at_stop:?}"
    );
    super::reaping::finish_owned_reaps(&fixture);
    let metaflow = seat_metaflow_now(&fixture);
    assert_eq!(
        metaflow.state,
        State::Awake(flow_ethos::FlowId("908786".into()))
    );
    assert_eq!(
        metaflow.past,
        flow_ethos::Past(vec![flow_ethos::FlowId(CLAUDE_SEAT.to_owned())])
    );
    assert_eq!(lifecycle(&fixture, CLAUDE_SEAT), FlowLifecycle::Stopped);
    assert!(closed(&fixture), "the predecessor's pane is closed");
    assert_eq!(
        fixture
            .nexus
            .store
            .successor_intent(&seat_address())
            .unwrap(),
        None,
        "the successor owed is given"
    );
    let handover = fixture
        .nexus
        .store
        .handover_memory(&seat_address())
        .unwrap()
        .unwrap();
    assert_eq!(
        handover
            .flow_id_option
            .as_ref()
            .map(|value| value.0.as_str()),
        Some("908786")
    );
    assert_eq!(handover.touch_option, None);
    assert_eq!(handover.closed_handover_vector.len(), 1);
    assert_eq!(
        handover.closed_handover_vector[0].predecessor.0,
        CLAUDE_SEAT
    );
    assert!(handover.section_vector.is_empty());
    assert_eq!(
        handover.closed_handover_vector[0].section_vector,
        vec![Section {
            title: signal_flow::Title("Handover".into()),
            description: signal_flow::Description("fixture".into()),
            body: signal_flow::Body("fixture".into()),
        }]
    );
}

/// An admitted Order goes to the same live OneShot even above threshold.
#[test]
fn one_shot_drains_due_work_on_its_current_seat_without_starting_a_successor() {
    let fixture = NexusFixture::new();
    fixture.accept_pane_operations(
        vec![claude_agent(&fixture)],
        PromptFixture::Prompted("w1:p3"),
    );
    claude_seat(&fixture, 230_000);
    append_main_rows(&fixture, &[end_turn("last-turn")]);
    seat_refreshing_at(&fixture, 200_000);
    declare_seat(
        &fixture,
        Continuity::OneShot,
        vec!["spirit:core:0".into(), "intent:flow:0".into()],
    );
    let mut due = seat_metaflow_with(vec![Request::Order("To the current seat.".into())]);
    due.queue.0[0].delivery = flow_ethos::Delivery::Wake;
    due.queue.0[0].message = Message::MiddleAbrupt(Request::Order("To the current seat.".into()));
    fixture.nexus.store.seed_metaflow(due);
    fixture
        .nexus
        .store
        .record_context_size(CLAUDE_SEAT, 230_000)
        .unwrap();

    assert!(matches!(
        fixture.nexus.settle_stopped(CLAUDE_SEAT),
        AtStop::Drained(_)
    ));
    assert!(
        fixture
            .typed()
            .is_some_and(|s| s.contains("To the current seat."))
    );
    assert_eq!(
        seat_metaflow_now(&fixture).state,
        State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into()))
    );
    assert!(
        fixture
            .nexus
            .store
            .successor_intent(&seat_address())
            .unwrap()
            .is_none()
    );
    assert!(!closed(&fixture));
}

/// A successor whose launch is refused leaves the predecessor Awake and
/// live, its pane open; the refused launch is not owed again under the same
/// request. Past its threshold, the kept Claude flow is compacted, once for
/// the refusal that stands.
#[test]
fn a_refused_successor_launch_keeps_the_predecessor() {
    let fixture = NexusFixture::new();
    let log = fixture.accept_pane_operations(
        vec![claude_agent(&fixture)],
        PromptFixture::Prompted("w1:p3"),
    );
    claude_seat(&fixture, 200_000);
    append_main_rows(&fixture, &[end_turn("last-turn")]);
    seat_refreshing_at(&fixture, 200_000);
    seat_metaflow(&fixture, vec![]);
    // The declared module is absent from the verified fixture context, so
    // the successor launch is refused before any native seat starts.
    declare_seat(
        &fixture,
        Continuity::Maintained,
        vec!["missing-module".into()],
    );

    assert!(matches!(
        fixture.nexus.settle_stopped(CLAUDE_SEAT),
        AtStop::Kept(crate::waking::KeptAtStop::RefreshLaunchRefused(_))
    ));
    assert!(!closed(&fixture));
    assert_eq!(lifecycle(&fixture, CLAUDE_SEAT), FlowLifecycle::Active);
    let compactions = || {
        std::fs::read_to_string(&log)
            .unwrap_or_default()
            .lines()
            .filter(|line| line.contains(" agent prompt ") && line.contains("/compact"))
            .count()
    };
    assert_eq!(
        compactions(),
        1,
        "past its threshold, the kept flow is compacted"
    );
    // The refusal standing, the next Stop compacts nothing more.
    let _ = fixture.nexus.settle_stopped(CLAUDE_SEAT);
    assert_eq!(compactions(), 1);
    assert_eq!(
        seat_metaflow_now(&fixture).state,
        State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into()))
    );
    assert_eq!(
        fixture
            .nexus
            .store
            .successor_intent(&seat_address())
            .unwrap(),
        None
    );
}

/// A Codex thread's context is measured from its app-server's token usage,
/// as a Claude seat's is from its transcript at each Stop.
#[test]
fn a_codex_flow_s_context_is_its_thread_s_last_input() {
    let fixture = NexusFixture::new();
    fixture.accept_pane_operations(
        vec![fixture.settled_agent()],
        PromptFixture::Prompted("w1:p3"),
    );
    fixture.register_with(FlowLifecycle::Active);
    let thread = fixture.node().session_id;
    fixture
        .nexus
        .codex_context_signal(&thread.0, CodexContextSignal::TokenUsage(160_000));
    assert_eq!(
        fixture.nexus.store.context_size("908786").unwrap(),
        Some(160_000)
    );
    // Another thread's usage is not this flow's.
    fixture
        .nexus
        .codex_context_signal("another-thread", CodexContextSignal::TokenUsage(5));
    assert_eq!(
        fixture.nexus.store.context_size("908786").unwrap(),
        Some(160_000)
    );
}

fn now_transcript_time() -> String {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
        .transcript_time()
}

fn append_boundary(fixture: &NexusFixture, uuid: &str, trigger: &str, timestamp: &str) {
    let mut file = fs::OpenOptions::new()
        .append(true)
        .open(claude_transcript(fixture))
        .unwrap();
    writeln!(
        file,
        "{}",
        serde_json::json!({
            "type": "system",
            "subtype": "compact_boundary",
            "uuid": uuid,
            "timestamp": timestamp,
            "isSidechain": false,
            "content": "Conversation compacted",
            "compactMetadata": {"trigger": trigger, "preTokens": 219_141}
        })
    )
    .unwrap();
}

/// A compaction the harness made on its own, while the flow kept working,
/// raises a warning once; one the flow was asked for raises nothing, and
/// one made before this Nexus watched the transcript raises nothing.
#[test]
fn a_compaction_during_continuous_work_is_recorded_once_without_an_order() {
    let fixture = NexusFixture::new();
    claude_seat(&fixture, 40_000);
    seat_metaflow(&fixture, vec![]);
    append_boundary(&fixture, "before-watch", "auto", "2020-01-01T00:00:00.000Z");
    append_boundary(&fixture, "asked", "manual", &now_transcript_time());
    append_boundary(&fixture, "continuous", "auto", &now_transcript_time());

    let started = signal_flow::Event::Started(None);
    fixture.nexus.after_report(
        &flow_ethos::FlowId(CLAUDE_SEAT.to_owned().to_owned()),
        &started,
    );
    fixture.nexus.after_report(
        &flow_ethos::FlowId(CLAUDE_SEAT.to_owned().to_owned()),
        &started,
    );

    let compactions = fixture.nexus.store.compactions_of(CLAUDE_SEAT).unwrap();
    assert_eq!(
        compactions
            .iter()
            .map(|compaction| compaction.boundary.0.as_str())
            .collect::<Vec<_>>(),
        ["continuous"]
    );
    assert_eq!(compactions[0].investigation, Investigation::NotConfigured);
    assert_eq!(compactions[0].address_option, Some(seat_address()));
}

/// With no Investigation seat configured the warning is logged and the
/// compaction recorded, and nothing else is started.
#[test]
fn a_compaction_with_no_investigation_seat_is_recorded_not_investigated() {
    let fixture = NexusFixture::new();
    claude_seat(&fixture, 40_000);
    seat_metaflow(&fixture, vec![]);
    append_boundary(&fixture, "continuous", "auto", &now_transcript_time());
    fixture.nexus.after_report(
        &flow_ethos::FlowId(CLAUDE_SEAT.to_owned().to_owned()),
        &signal_flow::Event::Started(None),
    );
    let compactions = fixture.nexus.store.compactions_of(CLAUDE_SEAT).unwrap();
    assert_eq!(compactions.len(), 1);
    assert_eq!(compactions[0].investigation, Investigation::NotConfigured);
}

/// A Codex compaction a Compact asked for is not continuous work; one the
/// thread made on its own is.
#[test]
fn a_codex_compaction_is_raised_unless_a_compact_asked_for_it() {
    let fixture = NexusFixture::new();
    fixture.accept_pane_operations(
        vec![fixture.settled_agent()],
        PromptFixture::Prompted("w1:p3"),
    );
    fixture.register_with(FlowLifecycle::Active);
    let thread = fixture.node().session_id;
    fixture.nexus.compaction_requested("908786");
    fixture.nexus.codex_context_signal(
        &thread.0,
        CodexContextSignal::Compacted("item-asked".into()),
    );
    assert!(
        fixture
            .nexus
            .store
            .compactions_of("908786")
            .unwrap()
            .is_empty()
    );
    fixture
        .nexus
        .codex_context_signal(&thread.0, CodexContextSignal::Compacted("item-own".into()));
    let compactions = fixture.nexus.store.compactions_of("908786").unwrap();
    assert_eq!(
        compactions
            .iter()
            .map(|compaction| compaction.boundary.0.as_str())
            .collect::<Vec<_>>(),
        ["item-own"]
    );
}

/// A successor that is never confirmed leaves its predecessor Active, its
/// pane open and its metaflow Awake as it, the successor still owed.
#[test]
fn unconfirmed_successor_keeps_predecessor_unreaped() {
    let fixture = NexusFixture::new();
    fixture.accept_pane_operations(
        vec![claude_agent(&fixture)],
        PromptFixture::Prompted("w1:p3"),
    );
    claude_seat(&fixture, 200_000);
    append_main_rows(&fixture, &[end_turn("last-turn")]);
    seat_refreshing_at(&fixture, 200_000);
    seat_metaflow(&fixture, vec![]);
    let mut successor = staged_refresh_successor(&fixture);
    successor.stage_to_ambiguity(&fixture.nexus);
    // No write_receipt: the successor's first turn is never authenticated.
    declare_seat(
        &fixture,
        Continuity::Maintained,
        vec!["spirit:core:0".into(), "intent:flow:0".into()],
    );
    seat_metaflow(&fixture, vec![]);
    owe_staged_successor(&fixture);
    fixture.herdr_for_replacement_showing(0, vec![claude_agent(&fixture)]);

    let at_stop = fixture.nexus.settle_stopped(CLAUDE_SEAT);
    assert!(
        matches!(
            at_stop,
            AtStop::Kept(crate::waking::KeptAtStop::RefreshLaunchRefused(_))
        ),
        "{at_stop:?}"
    );
    assert!(!closed(&fixture), "the predecessor's pane stays open");
    assert_eq!(lifecycle(&fixture, CLAUDE_SEAT), FlowLifecycle::Active);
    assert_eq!(
        seat_metaflow_now(&fixture).state,
        State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into()))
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
}

const FABLE_MODEL: &str = "claude-fable-5-2";

fn fable_address(topic: &str) -> Address {
    Address {
        aspect: Aspect::Psyche,
        topic: flow_ethos::Topic(topic.into()),
        model: Model::Fable,
    }
}

/// The Claude seat runs `FABLE_MODEL` past its 200 000 token threshold,
/// Awake at `{ Psyche core Fable }` with one Order queued, its metaflow
/// declared OnDemand; `protected` is the configured ProtectedAddresses.
fn fable_seat_past_its_threshold(fixture: &NexusFixture, protected: Vec<Address>) {
    fixture.accept_pane_operations(
        vec![claude_agent(fixture)],
        PromptFixture::Prompted("w1:p3"),
    );
    claude_seat(fixture, 230_000);
    append_main_rows(fixture, &[end_turn("last-turn")]);
    fixture.nexus.store.seed_role(CallerIdentity {
        flow_id: flow_ethos::FlowId(CLAUDE_SEAT.into()),
        aspect: Aspect::Psyche,
        model_name: flow_ethos::ModelName(FABLE_MODEL.into()),
    });
    let declarations = vec![ConfigureMetaflow {
        faculty: fable_address("core").fixture_faculty(),
        effort: meta_signal_flow::Effort::Default,
        leave_outs: signal_flow::LeaveOuts(Vec::new()),
        root_option: None,
        address: fable_address("core"),
        system_modules: signal_flow::SystemModules(vec![signal_flow::ModuleIdentity(
            "spirit:core:0".into(),
        )]),
        prompt_modules: signal_flow::PromptModules(vec![signal_flow::ModuleIdentity(
            "knowledge:main-flow:0".into(),
        )]),
        flow_kind: signal_flow::FlowKind::Regular,
        tool_set: signal_flow::ToolSet::Default,
        continuity: Continuity::OneShot,
        refresh_mode: meta_signal_flow::RefreshMode::Automatic,
        purpose: meta_signal_flow::Purpose(String::new()),
        records: meta_signal_flow::Records(vec![]),
    }];
    fixture
        .nexus
        .store
        .configure_change(declarations.fixture_domains())
        .expect("fixture names are registered");
    for change in [
        ConfigurationChange::Thresholds(vec![ConfigureThreshold {
            model_name: flow_ethos::ModelName(FABLE_MODEL.into()),
            refresh_threshold: meta_signal_flow::RefreshThreshold(200_000),
        }]),
        ConfigurationChange::Metaflows(declarations),
        ConfigurationChange::Models(vec![ConfigureModel {
            model: Model::Fable,
            native: meta_signal_flow::Native(FABLE_MODEL.into()),
        }]),
        ConfigurationChange::ProtectedAddresses(protected),
        ConfigurationChange::HandoverPolicies(vec![meta_signal_flow::HandoverPolicy {
            model_name: flow_ethos::ModelName(FABLE_MODEL.into()),
            warning_share_left: meta_signal_flow::WarningShareLeft(15),
            reminder_text: meta_signal_flow::ReminderText("fixture".into()),
            every_minutes: meta_signal_flow::EveryMinutes(5),
        }]),
    ] {
        fixture
            .nexus
            .store
            .configure_change(change)
            .expect("configured");
    }
    let mut metaflow = seat_metaflow_with(vec![Request::Notice("Kept for this flow.".into())]);
    metaflow.address = fable_address("core");
    fixture.nexus.store.seed_metaflow(metaflow);
    fixture
        .nexus
        .store
        .record_context_size(CLAUDE_SEAT, 230_000)
        .unwrap();
    fixture
        .nexus
        .store
        .keep_handover(
            &fable_address("core"),
            &fable_address("core"),
            signal_flow::Section {
                title: signal_flow::Title("fixture".into()),
                description: signal_flow::Description("fixture".into()),
                body: signal_flow::Body("fixture".into()),
            },
            signal_flow::Touch::Known(signal_flow::Known_Data {
                flow_id: flow_ethos::FlowId(CLAUDE_SEAT.into()),
                tokens: signal_flow::Tokens(230_000),
                timestamp: signal_flow::Timestamp(1),
            }),
        )
        .expect("handover touch configured");
}

/// A protected Address's flow past its model's threshold stands Protected:
/// it is not past it for delivery, a Compact of it is refused as below it,
/// and at its Stop it is neither closed nor stopped, its metaflow Awake as
/// it and its queued work handed to it.
#[test]
fn a_protected_seat_past_its_threshold_is_kept_and_handed_its_work() {
    use crate::store::context::JudgesCompaction;
    let fixture = NexusFixture::new();
    fable_seat_past_its_threshold(&fixture, vec![fable_address("core")]);
    // Its work is an Order, a request that starts its next turn.
    let mut seated = fixture
        .nexus
        .store
        .metaflow(&fable_address("core"))
        .unwrap()
        .expect("metaflow held");
    seated.queue.0[0].delivery = flow_ethos::Delivery::Wake;
    seated.queue.0[0].message =
        signal_flow::Message::Soft(Request::Order("Kept for this flow.".into()));
    fixture.nexus.store.seed_metaflow(seated);
    assert_eq!(
        fixture.nexus.store.threshold_standing(CLAUDE_SEAT).unwrap(),
        ThresholdStanding::Protected {
            context: 230_000,
            refresh: 200_000
        }
    );
    assert!(!fixture.nexus.store.past_threshold(CLAUDE_SEAT).unwrap());
    assert_eq!(
        fixture.nexus.store.compaction_refusal(CLAUDE_SEAT).unwrap(),
        Some(meta_signal_flow::CompactionRefusal::BelowThreshold(
            meta_signal_flow::ContextBelowThreshold {
                context_tokens: meta_signal_flow::ContextTokens(230_000),
                refresh_tokens: meta_signal_flow::RefreshTokens(200_000),
            }
        ))
    );

    fixture.nexus.after_report(
        &flow_ethos::FlowId(CLAUDE_SEAT.to_owned().to_owned()),
        &claude_stop(&fixture),
    );

    assert!(!closed(&fixture), "the protected seat's pane stays");
    assert_eq!(lifecycle(&fixture, CLAUDE_SEAT), FlowLifecycle::Active);
    let metaflow = fixture
        .nexus
        .store
        .metaflow(&fable_address("core"))
        .unwrap()
        .expect("metaflow held");
    assert_eq!(
        metaflow.state,
        State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into()))
    );
    assert!(metaflow.past.0.is_empty());
    assert!(
        fixture
            .typed()
            .is_some_and(|typed| typed.contains("Kept for this flow.")),
        "the queued work is handed to the protected seat: {:?}",
        fixture.typed()
    );
}

/// A Fable seat whose Address is not protected is refreshed past its
/// threshold as any seat is, though another Address is protected: its pane
/// closed, its flow Stopped, its metaflow Asleep with its work kept.
#[test]
fn an_unprotected_fable_seat_past_its_threshold_is_refreshed() {
    let fixture = NexusFixture::new();
    fable_seat_past_its_threshold(&fixture, vec![fable_address("other")]);
    assert_eq!(
        fixture.nexus.store.threshold_standing(CLAUDE_SEAT).unwrap(),
        ThresholdStanding::Past {
            context: 230_000,
            refresh: 200_000
        }
    );

    fixture.nexus.after_report(
        &flow_ethos::FlowId(CLAUDE_SEAT.to_owned().to_owned()),
        &claude_stop(&fixture),
    );

    assert!(closed(&fixture), "the seat's pane is closed");
    assert!(fixture.typed().is_none(), "nothing is typed into it");
    assert_eq!(lifecycle(&fixture, CLAUDE_SEAT), FlowLifecycle::Stopped);
    let metaflow = fixture
        .nexus
        .store
        .metaflow(&fable_address("core"))
        .unwrap()
        .expect("metaflow held");
    assert_eq!(metaflow.state, State::Asleep);
    assert_eq!(
        metaflow.past,
        flow_ethos::Past(vec![flow_ethos::FlowId(CLAUDE_SEAT.to_owned())])
    );
    assert_eq!(
        metaflow.queue.0.len(),
        1,
        "the work waits for the next flow"
    );
}

#[test]
fn manual_protected_seat_at_threshold_warns_itself_and_the_configured_investigator_once() {
    use crate::handover_reminding::RemindsHandoverCallers;
    use crate::store::handover_reminders::SchedulesHandoverReminders;
    let fixture = NexusFixture::new();
    let at = seat_address();
    let investigator = Address {
        aspect: Aspect::Psyche,
        topic: flow_ethos::Topic("direction".into()),
        model: Model::Opus,
    };
    seat_warned_at(&fixture, 200_000, "Keep your current handover.");
    declare_seat(
        &fixture,
        Continuity::Maintained,
        vec!["spirit:core:0".into()],
    );
    seat_metaflow(&fixture, vec![]);
    let store = &fixture.nexus.store;
    store.seed_metaflow(Metaflow {
        address: investigator.clone(),
        state: State::Awake(flow_ethos::FlowId("director".into())),
        past: flow_ethos::Past(Vec::new()),
        queue: flow_ethos::Queue(Vec::new()),
    });
    store
        .configure_change(ConfigurationChange::Investigation(investigator.clone()))
        .unwrap();
    store
        .configure_change(ConfigurationChange::ProtectedAddresses(vec![at.clone()]))
        .unwrap();
    store
        .configure_change(ConfigurationChange::AmendAtAddress(
            meta_signal_flow::AmendAtAddress_Data {
                address: at.clone(),
                change: meta_signal_flow::Change::RefreshMode(
                    meta_signal_flow::RefreshMode::Manual,
                ),
            },
        ))
        .unwrap();
    let queue = |address| store.metaflow(address).unwrap().unwrap().queue.0;
    store.record_context_size(CLAUDE_SEAT, 199_999).unwrap();
    fixture.nexus.send_due_handover_reminders(100);
    assert!(queue(&at).is_empty() && queue(&investigator).is_empty());

    store.record_context_size(CLAUDE_SEAT, 200_000).unwrap();
    for now in [101, 102, 700] {
        fixture.nexus.send_due_handover_reminders(now);
    }
    let own = queue(&at);
    let reported = queue(&investigator);
    assert!(
        matches!(own.as_slice(), [entry] if matches!(
            &entry.message, Message::MiddleAbrupt(Request::Notice(words))
                if words == "Keep your current handover."
        )),
        "{own:?}"
    );
    assert!(
        matches!(reported.as_slice(), [entry] if matches!(
            &entry.message, Message::Soft(Request::Notice(words))
                if words.ends_with("\nKeep your current handover.") && words.starts_with("{ ")
        )),
        "{reported:?}"
    );
    assert_eq!(store.handover_reminder(&at, 0).unwrap().unwrap().sent.0, 2);
    assert!(store.successor_intent(&at).unwrap().is_none());
    assert!(
        matches!(store.metaflow(&at).unwrap().unwrap().state, State::Awake(id) if id.0 == CLAUDE_SEAT)
    );
}
