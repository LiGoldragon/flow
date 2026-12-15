//! Address operations on the same synthetic Herdr and durable Memory that
//! the HarnessReset and fresh Start process fixtures use.

use super::NexusFixture;
use super::harness_reset::{SeatsHarnessResetWorld, settle_original_launch};
use super::model::seat;
use super::waking::{
    FreshWorld, ReadsFreshWorld, WakesFreshClaude, address, maintain, maintain_without_prompt,
    metaflow,
};
use crate::Dispatches;
use crate::generated::overriding::RemembersOverrides;
use crate::generated::transitions::{AskedFlow, RecordsTransitions};
use crate::store::RecordsLaunchOutcome;
use crate::store::down::{DownPhase, ImplicitStartAdmission, RecordsDown};
use crate::store::handover::HoldsHandovers;
use crate::store::logical_delivery::RecordsLogicalDeliveries;
use crate::store::metaflow::SleepsMetaflows;
use crate::store::metaflow::{MutatesMetaflows, SeedsMetaflow};
use crate::store::send_outcome::RecordsSendOutcomes;
use crate::store::{
    ManagesMetaflowState, ReadsFlowMemory, ReadsFlowRows, ReadsLaunchAttempt, RegistersFlowIdentity,
};
use crate::taking_down::ControlsDownAddresses;
use crate::test_faults::{InjectsCrashes, RefusedWrite};
use crate::waking::SleepsAndWakesSeats;
use flow_ethos::Delivery;
use signal_flow::{
    Address, Aspect, Body, Current_Data, Description, Input, Message, Model, Output,
    PrivateSendResponse, Request, Section, SentBy, StartRejection, Title,
};
use std::process::Command;

fn native_effects(world: &FreshWorld) -> Vec<String> {
    world
        .calls()
        .lines()
        .filter(|line| {
            [
                "workspace create",
                "pane close",
                "pane run",
                "agent start",
                "agent prompt",
            ]
            .iter()
            .any(|effect| line.contains(effect))
        })
        .map(str::to_owned)
        .collect()
}

fn current(fixture: &NexusFixture, address: &Address) -> Current_Data {
    match fixture.nexus.dispatch(Input::Current(address.clone())) {
        Output::Current(state) => state,
        answer => panic!("current {address:?}: {answer:?}"),
    }
}

fn release(fixture: &NexusFixture, at: &Address) {
    use meta_signal_flow as meta;
    assert_eq!(
        fixture
            .nexus
            .dispatch_meta(meta::Input::HoldPermaflow(at.clone())),
        meta::Output::PermaflowHeld(at.clone()),
    );
    assert_eq!(
        fixture
            .nexus
            .dispatch_meta(meta::Input::ReleasePermaflow(at.clone())),
        meta::Output::PermaflowReleased(at.clone()),
    );
}

fn keep(fixture: &NexusFixture, at: &Address, title: &str, body: &str) {
    let answer = fixture.nexus.dispatch(Input::Keep(signal_flow::Keep_Data {
        address: at.clone(),
        section: Section {
            title: Title(title.into()),
            description: Description("description".into()),
            body: Body(body.into()),
        },
    }));
    assert!(matches!(answer, Output::Kept(_)), "{answer:?}");
}

fn down_keeps_no_send(fixture: &NexusFixture, at: &Address) {
    let before_deliveries = fixture
        .nexus
        .store
        .read_every_delivery_snapshot(None)
        .unwrap();
    let before_outcomes = fixture.nexus.store.read_send_outcomes().unwrap();
    let before_metaflow = fixture.nexus.store.metaflow(at).unwrap();
    for message in [
        signal_flow::SendableMessage::HardAbrupt(signal_flow::SendableRequest::Question(
            "never kept".into(),
        )),
        signal_flow::SendableMessage::Soft(signal_flow::SendableRequest::Notice(
            "never kept either".into(),
        )),
    ] {
        let answer = fixture.nexus.dispatch(super::send_input(at, message));
        assert_eq!(answer, Output::Down(at.clone()));
    }
    assert_eq!(
        fixture.nexus.store.read_send_outcomes().unwrap(),
        before_outcomes
    );
    assert_eq!(
        fixture
            .nexus
            .store
            .read_every_delivery_snapshot(None)
            .unwrap(),
        before_deliveries
    );
    assert_eq!(fixture.nexus.store.metaflow(at).unwrap(), before_metaflow);
}

/// An implicit Start owns the address and its admitted queue atomically.  If
/// the process dies before a launch attempt exists, reopening must leave the
/// exact Starting marker and queue in place: Unknown is not a refusal and may
/// not discard sender-visible work.
#[test]
fn implicit_start_without_attempt_reopens_fenced_with_admitted_queue() {
    use flow_ethos::State;

    let mut fixture = NexusFixture::new();
    let world = fixture.fresh_claude_world();
    let at = address(Model::Sol);
    fixture
        .nexus
        .store
        .seed_metaflow(metaflow(Model::Sol, State::Asleep, vec![], vec![]));
    let sender = address(Model::Opus);
    let PrivateSendResponse::SendAccepted(accepted) = fixture
        .nexus
        .store
        .accept_logical_delivery(
            &at,
            SentBy::Sender(sender.clone()),
            Delivery::Queue,
            Message::Soft(Request::Order("retained while Starting".into())),
            None,
        )
        .unwrap()
    else {
        panic!("logical delivery must be admitted");
    };
    let request = signal_flow::LaunchRequestId("implicit-start-no-attempt".into());
    assert_eq!(
        fixture
            .nexus
            .store
            .begin_implicit_down_start(&at, &request, None, String::new())
            .unwrap(),
        ImplicitStartAdmission::Started
    );
    assert!(
        fixture
            .nexus
            .store
            .implicit_down_start(&at, &request)
            .unwrap()
    );
    assert_eq!(
        fixture.nexus.store.down(&at).unwrap().unwrap().phase,
        DownPhase::Starting(request.clone())
    );
    fixture.restarted();
    fixture.nexus.recover_implicit_down_starts();
    assert!(native_effects(&world).is_empty());
    assert!(
        fixture
            .nexus
            .store
            .implicit_down_start(&at, &request)
            .unwrap()
    );
    assert_eq!(
        fixture.nexus.store.down(&at).unwrap().unwrap().phase,
        DownPhase::Starting(request)
    );
    let stored = fixture.nexus.store.metaflow(&at).unwrap().unwrap();
    assert_eq!(stored.state, State::Asleep);
    assert_eq!(stored.queue.0.len(), 1);
    assert_eq!(stored.queue.0[0].delivery_id, accepted.delivery_id);
    let delivery = fixture
        .nexus
        .store
        .logical_delivery_snapshot(&accepted.delivery_id)
        .unwrap()
        .unwrap();
    assert_eq!(delivery.sent_by, SentBy::Sender(sender));
    assert_eq!(delivery.request_id, accepted.request_id);
    assert_eq!(delivery.delivery_state, signal_flow::DeliveryState::Queued);
    assert!(!fixture.nexus.store.permaflow_held(at.clone()).unwrap());
}

/// Once the exact implicit Start is durably refused, releasing its marker
/// settles only the writable queue entries as Failed.Asleep and leaves the
/// address Down.  No permaflow hold is invented by this cleanup.
#[test]
fn implicit_start_refusal_releases_marker_and_projects_admitted_queue() {
    use flow_ethos::State;

    let fixture = NexusFixture::new();
    let at = address(Model::Sol);
    fixture
        .nexus
        .store
        .seed_metaflow(metaflow(Model::Sol, State::Asleep, vec![], vec![]));
    let sender = address(Model::Opus);
    let PrivateSendResponse::SendAccepted(accepted) = fixture
        .nexus
        .store
        .accept_logical_delivery(
            &at,
            SentBy::Sender(sender.clone()),
            Delivery::Queue,
            Message::Soft(Request::Order("refused implicit Start".into())),
            None,
        )
        .unwrap()
    else {
        panic!("logical delivery must be admitted");
    };
    let request = signal_flow::LaunchRequestId("implicit-start-refused".into());
    assert_eq!(
        fixture
            .nexus
            .store
            .begin_implicit_down_start(&at, &request, None, String::new())
            .unwrap(),
        ImplicitStartAdmission::Started
    );
    fixture
        .nexus
        .store
        .record_launch_outcome(
            &request.0,
            crate::store::LaunchOutcome::StartRejected(StartRejection::StartRequired),
        )
        .unwrap();
    assert!(
        fixture
            .nexus
            .store
            .release_down_start(&at, &request)
            .unwrap()
    );
    assert!(
        !fixture
            .nexus
            .store
            .implicit_down_start(&at, &request)
            .unwrap()
    );
    assert_eq!(
        fixture.nexus.store.down(&at).unwrap().unwrap().phase,
        DownPhase::Down
    );
    assert!(!fixture.nexus.store.permaflow_held(at.clone()).unwrap());
    assert!(
        fixture
            .nexus
            .store
            .metaflow(&at)
            .unwrap()
            .unwrap()
            .queue
            .0
            .is_empty()
    );
    let delivery = fixture
        .nexus
        .store
        .logical_delivery_snapshot(&accepted.delivery_id)
        .unwrap()
        .unwrap();
    assert_eq!(delivery.sent_by, SentBy::Sender(sender));
    assert_eq!(delivery.request_id, accepted.request_id);
    assert_eq!(
        delivery.delivery_state,
        signal_flow::DeliveryState::Failed(signal_flow::Refusal::Asleep)
    );
    down_keeps_no_send(&fixture, &at);
    let before = fixture
        .nexus
        .store
        .read_every_delivery_snapshot(None)
        .unwrap();
    assert_eq!(
        fixture
            .nexus
            .store
            .accept_logical_delivery(
                &at,
                SentBy::Flow,
                Delivery::Queue,
                Message::Soft(Request::Order("not admitted while Down".into())),
                None,
            )
            .unwrap(),
        PrivateSendResponse::Down(at)
    );
    assert_eq!(
        fixture
            .nexus
            .store
            .read_every_delivery_snapshot(None)
            .unwrap(),
        before
    );
}

#[test]
fn implicit_start_success_delivers_the_original_admitted_queue() {
    let mut fixture = NexusFixture::new();
    let world = fixture.fresh_claude_world();
    let at = address(Model::Sol);
    maintain_without_prompt(&fixture, at.clone());
    fixture.nexus.store.seed_metaflow(metaflow(
        Model::Sol,
        flow_ethos::State::Asleep,
        vec![],
        vec![],
    ));
    let sender = address(Model::Opus);
    let words = "accepted before implicit Start";
    let PrivateSendResponse::SendAccepted(accepted) = fixture
        .nexus
        .store
        .accept_logical_delivery(
            &at,
            SentBy::Sender(sender.clone()),
            Delivery::Queue,
            Message::Soft(Request::Order(words.into())),
            None,
        )
        .unwrap()
    else {
        panic!("logical delivery must be admitted");
    };
    let answer = fixture.nexus.dispatch(Input::Start(at.clone()));
    let Output::StartedDry(started) = answer else {
        panic!(
            "implicit Start did not confirm: {answer:?}\n{}",
            world.calls()
        );
    };
    assert_eq!(current(&fixture, &at), Current_Data::Awake(started.flow_id));
    assert!(fixture.nexus.store.down(&at).unwrap().is_none());
    assert!(
        fixture
            .nexus
            .store
            .implicit_down_starts()
            .unwrap()
            .is_empty()
    );
    assert_eq!(world.claude_starts(), 1);
    let turns = world.user_turns(&fixture);
    assert_eq!(
        turns.len(),
        1,
        "the admitted queue is typed once: {turns:?}"
    );
    assert!(turns[0].contains(words));
    let delivery = fixture
        .nexus
        .store
        .logical_delivery_snapshot(&accepted.delivery_id)
        .unwrap()
        .unwrap();
    assert_eq!(delivery.request_id, accepted.request_id);
    assert_eq!(delivery.sent_by, SentBy::Sender(sender));
    assert!(
        matches!(
            delivery.delivery_state,
            signal_flow::DeliveryState::Delivered(_) | signal_flow::DeliveryState::Read
        ),
        "{delivery:?}"
    );
}

#[test]
fn live_target_without_exact_birth_refuses_before_native_close() {
    let fixture = NexusFixture::new();
    let at = address(Model::Sol);
    let mut node = fixture.node();
    node.flow_id = flow_ethos::FlowId("live-missing-birth".into());
    node.session_id = signal_flow::SessionId("native-session-without-birth".into());
    fixture.nexus.store.register_flow(node).unwrap();
    fixture.nexus.store.seed_metaflow(flow_ethos::Metaflow {
        address: at.clone(),
        state: flow_ethos::State::Awake(flow_ethos::FlowId("live-missing-birth".into())),
        past: flow_ethos::Past(vec![]),
        queue: flow_ethos::Queue(vec![]),
    });
    let before = fixture.nexus.store.flow_node("live-missing-birth").unwrap();
    assert_eq!(
        fixture.nexus.dispatch(Input::TakeDown(at.clone())),
        Output::TakeDownRejected(signal_flow::TakeDownRejection::CustodyUnresolved)
    );
    assert_eq!(fixture.nexus.store.down(&at).unwrap(), None);
    assert_eq!(
        fixture.nexus.store.flow_node("live-missing-birth").unwrap(),
        before
    );
}

#[test]
fn asleep_legacy_address_with_live_bound_process_refuses_start() {
    let mut fixture = NexusFixture::new();
    let world = fixture.harness_reset_world(true);
    settle_original_launch(&fixture, &world);
    let at = address(Model::Sol);
    maintain(&fixture, at.clone());
    let Current_Data::Awake(old) = current(&fixture, &at) else {
        panic!("old seat active")
    };
    assert!(fixture.nexus.store.sleep_metaflow(&at, &old.0).unwrap());

    let mut child = Command::new("sleep").arg("60").spawn().unwrap();
    let process = crate::store::FlowStore::process_identity_for_pid(child.id()).unwrap();
    assert!(matches!(
        fixture.nexus.store.bind_metaflow(
            signal_flow::Bind_Data {
                address: at.clone(),
                process: process.clone(),
            },
            None,
        ),
        Ok(Output::Bound(_))
    ));
    let before = native_effects(&world.fresh);
    assert_eq!(
        fixture.nexus.dispatch(Input::Start(at.clone())),
        Output::StartRejected(StartRejection::AddressAwake)
    );
    assert_eq!(
        fixture.nexus.store.bound_process(&at).unwrap(),
        Some(process)
    );
    assert_eq!(native_effects(&world.fresh), before);
    let _ = child.kill();
    let _ = child.wait_with_output();
}

#[test]
fn asleep_rebound_birth_missing_from_roster_still_blocks_start_and_take_down() {
    use super::MarkedProcess;
    use super::harness_reset::born_at_route;
    use crate::herdr::ReadsHerdrPanes;
    use crate::store::RecordsFlowLifecycle;
    use crate::store::harness_reset::RecordsHarnessResets;

    let mut fixture = NexusFixture::new();
    let world = fixture.harness_reset_world(false);
    settle_original_launch(&fixture, &world);
    let at = address(Model::Sol);
    maintain(&fixture, at.clone());
    let child = MarkedProcess::spawn("sleep", &["60"], "w1:p3");
    let process = crate::store::FlowStore::process_identity_for_pid(child.0.id()).unwrap();
    let birth = born_at_route(&fixture, process.clone());
    let store = &fixture.nexus.store;
    assert!(store.record_stopped(&birth.flow_id.0).unwrap());
    assert_eq!(current(&fixture, &at), Current_Data::Asleep);
    let asleep = store.metaflow(&at).unwrap().unwrap();
    assert_eq!(asleep.past.0.last(), Some(&birth.flow_id));
    let node = store.flow_node(&birth.flow_id.0).unwrap().unwrap();
    assert_eq!(
        fixture.nexus.herdr.pane_presence(&node),
        crate::herdr::PanePresence::Absent
    );
    assert_eq!(store.bound_process(&at).unwrap(), None);
    assert_eq!(store.harness_reset_record(&birth.flow_id.0).unwrap(), None);
    assert_eq!(
        store.seat_birth(&birth.flow_id.0).unwrap(),
        Some(birth.clone())
    );

    let before = native_effects(&world.fresh);
    assert_eq!(
        fixture.nexus.dispatch(Input::Start(at.clone())),
        Output::StartRejected(StartRejection::AddressAwake)
    );
    assert_eq!(
        fixture.nexus.dispatch(Input::TakeDown(at.clone())),
        Output::TakeDownRejected(signal_flow::TakeDownRejection::CustodyUnresolved)
    );
    assert_eq!(store.down(&at).unwrap(), None);
    assert_eq!(store.seat_birth(&birth.flow_id.0).unwrap(), Some(birth));
    assert_eq!(native_effects(&world.fresh), before);
    assert!(crate::store::FlowStore::process_is_live(&process));

    // Only a positive exit changes the answer; the Down row keeps the
    // exact birth, not an inference from the very same absent roster.
    drop(child);
    assert_eq!(
        fixture.nexus.dispatch(Input::TakeDown(at.clone())),
        Output::TakenDown(at.clone())
    );
    assert_eq!(store.down(&at).unwrap().unwrap().process, Some(process));
    assert_eq!(native_effects(&world.fresh), before);
}

#[test]
fn take_down_ends_the_exact_old_seat_once_and_only_address_start_uses_its_crystals() {
    let mut fixture = NexusFixture::new();
    let world = fixture.harness_reset_world(true);
    settle_original_launch(&fixture, &world);
    let at = address(Model::Sol);
    maintain(&fixture, at.clone());
    let Current_Data::Awake(old) = current(&fixture, &at) else {
        panic!("old seat active")
    };
    let acting = fixture
        .nexus
        .dispatch_meta(meta_signal_flow::Input::SetState(
            meta_signal_flow::SetState_Data {
                flow_id: old.clone(),
                state: meta_signal_flow::State::Acting,
            },
        ));
    assert!(
        matches!(acting, meta_signal_flow::Output::StateSet(_)),
        "{acting:?}"
    );
    keep(&fixture, &at, "Retained", "whole body\nending line\n");
    keep(
        &fixture,
        &at,
        "Dropped",
        "should not be seen by the next seat",
    );
    let drop = fixture.nexus.dispatch(Input::Drop(signal_flow::Drop_Data {
        address: at.clone(),
        title: Title("Dropped".into()),
    }));
    assert!(matches!(drop, Output::Dropped(_)), "{drop:?}");
    let before = native_effects(&world.fresh);
    let taken = fixture.nexus.dispatch(Input::TakeDown(at.clone()));
    assert_eq!(
        taken,
        Output::TakenDown(at.clone()),
        "{}",
        world.fresh.calls()
    );
    let effects = native_effects(&world.fresh);
    assert_eq!(&effects[..before.len()], &before);
    let [close] = &effects[before.len()..] else {
        panic!("expected one native close, got {effects:?}")
    };
    assert!(close.contains("pane close w1:p3"), "{close}");
    assert_eq!(current(&fixture, &at), Current_Data::Down);
    assert_eq!(
        fixture
            .nexus
            .store
            .state_of(AskedFlow(old.clone()))
            .unwrap(),
        Some(meta_signal_flow::State::Down)
    );
    assert_eq!(
        fixture
            .nexus
            .store
            .flow_node(&old.0)
            .unwrap()
            .unwrap()
            .flow_lifecycle,
        signal_flow::FlowLifecycle::Stopped
    );
    let record = fixture.nexus.store.down(&at).unwrap().unwrap();
    assert_eq!(record.phase, DownPhase::Down);
    assert_eq!(record.flow_id.as_ref(), Some(&old));
    use crate::harness_reset::{ExitProof, ProcFs, ProvesExit};
    assert!(matches!(
        record
            .process
            .as_ref()
            .expect("the old process birth was named")
            .exit_proof(&ProcFs),
        ExitProof::Exited(_)
    ));
    assert_eq!(
        record.crystals,
        "## Retained\ndescription\nwhole body\nending line\n"
    );
    assert_eq!(fixture.nexus.store.handover(&at).unwrap().len(), 1);
    down_keeps_no_send(&fixture, &at);

    let mut profile = seat(
        Aspect::Mind,
        Model::Sol,
        "claude-fixture",
        "implicit-lift-refused",
    );
    profile.address = at.clone();
    assert_eq!(
        fixture.nexus.dispatch(Input::StartProfile(profile)),
        Output::StartRejected(StartRejection::StartRequired)
    );
    assert!(
        fixture
            .nexus
            .store
            .launch_attempt("implicit-lift-refused")
            .unwrap()
            .is_none()
    );
    for _ in 0..2 {
        fixture.restarted();
        fixture.nexus.recover_wakes();
        release(&fixture, &at);
        assert_eq!(
            fixture.nexus.dispatch(Input::TakeDown(at.clone())),
            Output::TakenDown(at.clone())
        );
        assert_eq!(current(&fixture, &at), Current_Data::Down);
        assert_eq!(fixture.nexus.store.down(&at).unwrap().unwrap(), record);
        assert_eq!(
            native_effects(&world.fresh),
            effects,
            "no close or start is replayed"
        );
    }

    let answer = fixture.nexus.dispatch(Input::Start(at.clone()));
    let Output::Started(launched) = answer else {
        panic!(
            "a crystal start must open a fresh flow: {answer:?}\n{}",
            world.fresh.calls()
        );
    };
    assert_ne!(launched.flow_id, old);
    assert_eq!(
        current(&fixture, &at),
        Current_Data::Awake(launched.flow_id)
    );
    assert_eq!(world.fresh.claude_starts(), 1);
    let turns = world.fresh.user_turns(&fixture);
    let [first] = turns.as_slice() else {
        panic!("expected a single native startup turn: {turns:?}");
    };
    assert!(first.contains("Main flow body."));
    assert!(first.ends_with(&record.crystals));
    assert_eq!(first.matches(&record.crystals).count(), 1);
    assert!(fixture.nexus.store.down(&at).unwrap().is_none());
}

#[test]
fn refused_flow_ended_after_close_retries_without_a_second_native_close() {
    let mut fixture = NexusFixture::new();
    let world = fixture.harness_reset_world(true);
    settle_original_launch(&fixture, &world);
    let at = address(Model::Sol);
    maintain(&fixture, at.clone());

    let before = native_effects(&world.fresh);
    fixture
        .nexus
        .store
        .faults
        .refuse_next(RefusedWrite::FlowEnded);
    let refused = fixture.nexus.dispatch(Input::TakeDown(at.clone()));
    assert!(
        matches!(refused, Output::TakeDownRejected(_)),
        "{refused:?}"
    );
    let after_close = native_effects(&world.fresh);
    assert_eq!(after_close.len(), before.len() + 1, "{after_close:?}");
    assert!(
        after_close
            .last()
            .is_some_and(|call| call.contains("pane close w1:p3"))
    );
    assert_eq!(
        fixture.nexus.store.down(&at).unwrap().unwrap().phase,
        DownPhase::TakingDown
    );

    for _ in 0..2 {
        fixture.restarted();
        fixture.nexus.recover_wakes();
        release(&fixture, &at);
        down_keeps_no_send(&fixture, &at);
        assert_eq!(
            native_effects(&world.fresh),
            after_close,
            "restart/release replayed native work"
        );
    }

    assert_eq!(
        fixture.nexus.dispatch(Input::TakeDown(at.clone())),
        Output::TakenDown(at.clone())
    );
    assert_eq!(
        fixture.nexus.store.down(&at).unwrap().unwrap().phase,
        DownPhase::Down
    );
    assert_eq!(
        native_effects(&world.fresh),
        after_close,
        "retry issued a second native close"
    );
}

#[test]
fn start_with_prompt_modules_and_no_brief_submits_one_native_user_turn() {
    for explicitly_down in [false, true] {
        let mut fixture = NexusFixture::new();
        let world = fixture.fresh_claude_world();
        let at = address(Model::Sol);
        maintain(&fixture, at.clone());
        if explicitly_down {
            assert_eq!(
                fixture.nexus.dispatch(Input::TakeDown(at.clone())),
                Output::TakenDown(at.clone())
            );
        }
        let answer = fixture.nexus.dispatch(Input::Start(at.clone()));
        let Output::Started(started) = answer else {
            panic!("{answer:?}\n{}", world.calls());
        };
        assert_eq!(
            current(&fixture, &at),
            Current_Data::Awake(started.flow_id.clone())
        );
        assert!(
            !fixture
                .nexus
                .store
                .dry_available(&started.flow_id.0)
                .unwrap()
        );
        assert_eq!(
            fixture.nexus.dispatch(Input::Start(at.clone())),
            Output::StartRejected(StartRejection::AddressAwake)
        );
        assert_eq!(world.claude_starts(), 1);
        let turns = world.user_turns(&fixture);
        let [first] = turns.as_slice() else {
            panic!("expected a single native startup turn: {turns:?}");
        };
        assert_eq!(first.matches("Main flow body.").count(), 1);
        assert!(!first.contains("Spirit body."));
        assert!(!first.contains("Predecessor:"));
    }
}

#[test]
fn start_address_from_no_crystals_confirms_without_native_prompt() {
    let mut fixture = NexusFixture::new();
    let world = fixture.fresh_claude_world();
    let at = address(Model::Sol);
    maintain_without_prompt(&fixture, at.clone());
    assert_eq!(
        fixture.nexus.dispatch(Input::TakeDown(at.clone())),
        Output::TakenDown(at.clone())
    );
    assert_eq!(current(&fixture, &at), Current_Data::Down);
    assert!(native_effects(&world).is_empty());
    down_keeps_no_send(&fixture, &at);

    let answer = fixture.nexus.dispatch(Input::Start(at.clone()));
    let Output::StartedDry(started) = answer else {
        panic!("{answer:?}\n{}", world.calls());
    };
    assert_eq!(
        current(&fixture, &at),
        Current_Data::Awake(started.flow_id.clone())
    );
    assert!(fixture.nexus.store.down(&at).unwrap().is_none());
    assert_eq!(world.claude_starts(), 1);
    assert!(world.user_turns(&fixture).is_empty());
    assert!(!world.calls().contains("agent prompt"));
    assert!(
        fixture
            .nexus
            .store
            .dry_available(&started.flow_id.0)
            .unwrap()
    );
}

#[test]
fn take_down_fences_only_its_address_while_native_close_is_held() {
    take_down_with_session_end(CloseInterleave::ExactExit);
}

#[test]
fn take_down_exit_cannot_validate_a_foreign_lineage() {
    take_down_with_session_end(CloseInterleave::ForeignLineage);
}

#[test]
fn take_down_exit_cannot_validate_a_rebound_birth() {
    take_down_with_session_end(CloseInterleave::ReboundBirth);
}

#[derive(Clone, Copy)]
enum CloseInterleave {
    ExactExit,
    ForeignLineage,
    ReboundBirth,
}

/// The real attributed Claude SessionEnd reaches Record.Exited under dispatch
/// while its pane is still owned and the original TakeDown Close is latched.
fn take_down_with_session_end(interleave: CloseInterleave) {
    use super::harness_reset::born_at_route;
    use super::send_tool::tool_call;
    use crate::event_wait::AwaitsDirectory;
    use crate::fixture_executable::{FixtureExecutable, InstallsScript};
    use crate::generated::memory::{SeatActivity, SeatStanding};
    use crate::generated::send_tool::{Arguments, HandlesSendCall, SendOutcome, Target};
    use crate::harness_reset::FencesSeatEvents;
    use crate::herdr::{PanePresence, ReadsHerdrPanes};
    use crate::reporting::RecordsReports;
    use crate::sending::SendsRequests;
    use crate::store::current_seat::{RecordsCurrentSeats, SeatDecision};
    use crate::store::harness_reset::RecordsHarnessResets;
    use crate::store::send_call::KeepsSendCalls;
    use signal_flow::{
        Event, FlowLifecycle, NativeSessionId, PrivateSendResponse, Report_Data, SendRequest,
        SendableMessage, SendableRequest, TakeDownRejection,
    };
    use std::fs;
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    let mut fixture = NexusFixture::new();
    let world = fixture.harness_reset_world(true);
    settle_original_launch(&fixture, &world);
    let a = address(Model::Sol);
    maintain(&fixture, a.clone());
    let Current_Data::Awake(old) = current(&fixture, &a) else {
        panic!("original seat active")
    };
    let mut b = address(Model::Sol);
    b.topic = flow_ethos::Topic("otherTakeDownTarget".into());
    let nexus = &fixture.nexus;
    let store = &nexus.store;
    let pid = fs::read_to_string(world.fresh.state.join("old-pid"))
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    let original_process = crate::store::FlowStore::process_identity_for_pid(pid).unwrap();
    let original_birth = match store.seat_birth(&old.0).unwrap() {
        Some(birth) => birth,
        None => {
            let birth = born_at_route(&fixture, original_process.clone());
            store
                .record_observation(&old.0, Some(SeatStanding::Alive(SeatActivity::Resting)))
                .unwrap();
            birth
        }
    };
    assert_eq!(original_birth.process, original_process);
    let original_node = store.flow_node(&old.0).unwrap().unwrap();
    let mut original_lineage = store.metaflow(&a).unwrap().unwrap();
    original_lineage.past.0 = vec![flow_ethos::FlowId("first-history".into())];
    store.seed_metaflow(original_lineage);
    let mut other = fixture.node();
    other.flow_id = flow_ethos::FlowId("b0b111".into());
    other.session_id = signal_flow::SessionId("fixture-unrelated-session".into());
    store.register_flow(other.clone()).unwrap();
    store
        .record_observation(
            &other.flow_id.0,
            Some(SeatStanding::Alive(SeatActivity::Working)),
        )
        .unwrap();
    store.seed_metaflow(flow_ethos::Metaflow {
        address: b.clone(),
        state: flow_ethos::State::Awake(other.flow_id),
        past: flow_ethos::Past(vec![]),
        queue: flow_ethos::Queue(vec![]),
    });

    let script = fs::read_to_string(&fixture.snapshot_program).unwrap();
    let close_arm = r#"  *"pane close"*)"#;
    assert_eq!(script.matches(close_arm).count(), 1);
    let latched = script.replacen(
        close_arm,
        r#"  *"pane close"*)
    if [ "$5" = "w1:p3" ]; then
      : > "$S/take-down-close-entered"
      n=0
      while [ ! -f "$S/take-down-close-released" ]; do
        n=$((n+1)); [ "$n" -lt 450 ] || exit 75; sleep 0.02
      done
    fi"#,
        1,
    );
    FixtureExecutable {
        path: fixture.snapshot_program.clone(),
    }
    .install(&latched);
    let before_a = store.metaflow(&a).unwrap().unwrap();
    let a_deliveries = || {
        store
            .read_every_delivery_snapshot(None)
            .unwrap()
            .delivery_snapshot_vector
            .into_iter()
            .filter(|delivery| delivery.address == a)
            .collect::<Vec<_>>()
    };
    let before_a_deliveries = a_deliveries();
    let native_before = native_effects(&world.fresh);
    let request = |at: &Address, text: &str| SendRequest {
        address: at.clone(),
        sendable_message: SendableMessage::Soft(SendableRequest::Question(text.into())),
    };
    let call = |at: &Address, key: &str| {
        let mut call = tool_call("take-down-fixture-tool-thread", key, "tool question");
        call.arguments = Arguments(
            serde_json::json!({
                "target": {"aspect":"Mind", "topic":at.topic.0, "model":"Sol"},
                "kind":"Question", "body":"while A is closing",
            })
            .to_string(),
        );
        call
    };
    let a_tool = call(&a, "take-down-to-a");
    let a_tool_key = a_tool.tool_call_key.clone();
    let b_tool = call(&b, "take-down-to-b");

    let (a_ordinary, a_tool, b_ordinary, b_tool, taken) = std::thread::scope(|scope| {
        let take_down = scope.spawn(|| nexus.dispatch(Input::TakeDown(a.clone())));
        assert!(
            world
                .fresh
                .state
                .until_holds(Instant::now() + Duration::from_secs(5), &mut || {
                    world.fresh.state.join("take-down-close-entered").exists()
                }),
            "{}",
            world.fresh.calls()
        );
        let fenced = store.down(&a).unwrap().unwrap();
        assert_eq!(fenced.phase, DownPhase::TakingDown);
        assert_eq!(fenced.flow_id.as_ref(), Some(&old));
        assert_eq!(fenced.process.as_ref(), Some(&original_process));
        assert_eq!(
            nexus.herdr.pane_presence(&original_node),
            PanePresence::Present
        );
        let (observed, observation) = mpsc::channel();
        let event = Event::Ended(Some(NativeSessionId(original_node.session_id.0.clone())));
        let hook_flow = old.clone();
        let hook_birth = original_process.clone();
        scope.spawn(move || {
            assert!(nexus.report_acts(&hook_flow.0, Some(&hook_birth)));
            let reply = nexus.report(Report_Data {
                flow_id: hook_flow.clone(),
                process_option: Some(hook_birth),
                event: event.clone(),
            });
            assert_eq!(reply, Output::Reported);
            nexus.after_attributed_report(
                &hook_flow,
                &event,
                nexus.seat_witness(&hook_flow.0).as_ref(),
            );
            let _ = observed.send(());
        });
        let ended_before_unlatch = observation.recv_timeout(Duration::from_secs(2));
        if ended_before_unlatch.is_ok() {
            assert_eq!(
                store.flow_node(&old.0).unwrap().unwrap().flow_lifecycle,
                FlowLifecycle::Exited
            );
            assert!(matches!(
                store.seat_decision(&old.0).unwrap(),
                SeatDecision::Observed(SeatStanding::Ended)
            ));
            let mut ended = store.metaflow(&a).unwrap().unwrap();
            assert_eq!(ended.state, flow_ethos::State::Asleep);
            assert_eq!(
                ended.past.0,
                vec![flow_ethos::FlowId("first-history".into()), old.clone()]
            );
            let _turn = nexus.dispatch_gate.lock().unwrap();
            match interleave {
                CloseInterleave::ExactExit => {}
                CloseInterleave::ForeignLineage => {
                    // Same terminal seat id isn't authorization to discard a
                    // second lineage change that the Exit could not produce.
                    ended
                        .past
                        .0
                        .insert(1, flow_ethos::FlowId("foreign-history".into()));
                    store.seed_metaflow(ended);
                }
                CloseInterleave::ReboundBirth => {
                    let rebound =
                        crate::store::FlowStore::process_identity_for_pid(std::process::id())
                            .unwrap();
                    assert_ne!(rebound, original_process);
                    let birth = born_at_route(&fixture, rebound);
                    assert_eq!(store.seat_birth(&old.0).unwrap(), Some(birth));
                    // Keep the same durable Exited and terminal standing. A
                    // different birth alone has to invalidate Close proof.
                    store
                        .record_observation(&old.0, Some(SeatStanding::Ended))
                        .unwrap();
                }
            }
        }

        let (a_sender, a_reader) = mpsc::channel();
        let (b_sender, b_reader) = mpsc::channel();
        let ordinary_a = request(&a, "do not keep A");
        let ordinary_b = request(&b, "keep B without waiting for A");
        scope.spawn(move || {
            let ordinary = nexus.admit_ordinary_send(ordinary_a, None).private_response;
            let tool = nexus.handle_send_call(a_tool);
            let _ = a_sender.send((ordinary, tool));
        });
        scope.spawn(move || {
            let ordinary = nexus.admit_ordinary_send(ordinary_b, None).private_response;
            let tool = nexus.handle_send_call(b_tool);
            let _ = b_sender.send((ordinary, tool));
        });
        let while_closed_a = a_reader.recv_timeout(Duration::from_secs(2));
        let while_closed_b = b_reader.recv_timeout(Duration::from_secs(2));
        let a_unchanged = store.metaflow(&a).unwrap().unwrap().queue == before_a.queue
            && a_deliveries() == before_a_deliveries;
        let tool_a_not_kept = store.send_call(&a_tool_key).unwrap().is_none();
        let still_fenced = store.down(&a).unwrap().as_ref() == Some(&fenced);
        // Always unblock the fake before a failed timing assertion unwinds.
        fs::write(world.fresh.state.join("take-down-close-released"), "").unwrap();
        let taken = take_down.join().unwrap();
        ended_before_unlatch.expect("exact SessionEnd recorded without another native Close");
        let (a_ordinary, a_tool) = while_closed_a.expect("A rejected before Close returned");
        let (b_ordinary, b_tool) = while_closed_b.expect("B admitted before A's Close returned");
        assert!(a_unchanged && tool_a_not_kept && still_fenced);
        (a_ordinary, a_tool, b_ordinary, b_tool, taken)
    });
    assert_eq!(a_ordinary, PrivateSendResponse::Down(a.clone()));
    assert_eq!(a_tool, SendOutcome::Down(Target(a.clone())));
    let PrivateSendResponse::SendAccepted(ordinary) = b_ordinary else {
        panic!("unrelated ordinary Send: {b_ordinary:?}");
    };
    let SendOutcome::Accepted(tool) = b_tool else {
        panic!("unrelated tool Send: {b_tool:?}");
    };
    assert_ne!(ordinary.delivery_id, tool.send_acceptance.delivery_id);
    for id in [ordinary.delivery_id, tool.send_acceptance.delivery_id] {
        let delivery = store
            .logical_delivery_snapshot(&id)
            .unwrap()
            .expect("exact B ID kept");
        assert_eq!(delivery.delivery_state, signal_flow::DeliveryState::Queued);
    }
    let down = store.down(&a).unwrap().unwrap();
    match interleave {
        CloseInterleave::ExactExit => {
            assert_eq!(
                taken,
                Output::TakenDown(a.clone()),
                "{}",
                world.fresh.calls()
            );
            assert_eq!(down.phase, DownPhase::Down);
            assert_eq!(current(&fixture, &a), Current_Data::Down);
            assert_eq!(
                fixture.nexus.dispatch(Input::TakeDown(a.clone())),
                Output::TakenDown(a.clone())
            );
        }
        CloseInterleave::ForeignLineage | CloseInterleave::ReboundBirth => {
            assert_eq!(
                taken,
                Output::TakeDownRejected(TakeDownRejection::CustodyUnresolved)
            );
            assert_eq!(down.phase, DownPhase::TakingDown);
        }
    }
    assert_eq!(down.flow_id, Some(old));
    assert_eq!(down.process, Some(original_process));
    let after = native_effects(&world.fresh);
    assert_eq!(&after[..native_before.len()], &native_before);
    assert_eq!(after.len(), native_before.len() + 1);
    assert!(after.last().unwrap().contains("pane close w1:p3"));
}

#[test]
fn sterile_dry_start_receives_one_private_handover_as_its_first_native_prompt() {
    use super::GreetsOrdinarySocket;
    use crate::{CarriesSignalFrames, Connection, ServesConnection};
    use std::os::unix::net::UnixStream;
    use std::time::Duration;

    let mut fixture = NexusFixture::new();
    let world = fixture.fresh_claude_world();
    let at = address(Model::Sol);
    maintain_without_prompt(&fixture, at.clone());
    let result = fixture.nexus.dispatch(Input::Start(at.clone()));
    let Output::StartedDry(started) = result else {
        panic!("sterile B did not start dry: {result:?}; {}", world.calls());
    };
    let binding = fixture
        .nexus
        .store
        .flow_node(&started.flow_id.0)
        .unwrap()
        .unwrap();
    assert_eq!(
        current(&fixture, &at),
        Current_Data::Awake(binding.flow_id.clone())
    );
    assert!(world.user_turns(&fixture).is_empty());
    assert!(
        fixture
            .nexus
            .store
            .read_every_delivery_snapshot(None)
            .unwrap()
            .delivery_snapshot_vector
            .is_empty()
    );

    let handover = "## Synthetic private handover\nExact body: cedar-6gyt, rain after noon.";
    let (peer, mut client) = UnixStream::pair().unwrap();
    client
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let admitted = std::thread::scope(|scope| {
        let server = scope.spawn(|| {
            Connection::accepted(peer)
                .unwrap()
                .serve_ordinary(&fixture.nexus)
        });
        client.greet_ordinary();
        client
            .write_query(&super::send_input(
                &at,
                signal_flow::SendableMessage::Soft(signal_flow::SendableRequest::Order(
                    handover.into(),
                )),
            ))
            .unwrap();
        let reply = client.read_response().unwrap();
        drop(client);
        assert!(server.join().unwrap().is_ok());
        reply
    });
    let Output::SendAccepted(admitted) = admitted else {
        panic!(
            "expected address admission, got {admitted:?}; {}",
            world.calls()
        );
    };

    // An admitted id is not a receipt. Require the independent native
    // transcript and its recorded delivery receipt for this exact seat.
    let observation = fixture
        .nexus
        .store
        .read_every_delivery_snapshot(None)
        .unwrap();
    let [delivered] = observation.delivery_snapshot_vector.as_slice() else {
        panic!("expected only the handover admission: {observation:?}");
    };
    assert_eq!(delivered.request_id, admitted.request_id);
    assert_eq!(delivered.address, at);
    let signal_flow::DeliveryState::Delivered(receipt) = &delivered.delivery_state else {
        panic!("no native receipt for the handover: {delivered:?}");
    };
    assert_eq!(receipt.native_session_id.0, binding.session_id.0);
    assert_eq!(
        fixture
            .nexus
            .store
            .flow_node(&binding.flow_id.0)
            .unwrap()
            .as_ref(),
        Some(&binding)
    );
    assert_eq!(
        current(&fixture, &at),
        Current_Data::Awake(binding.flow_id.clone())
    );
    let turns = world.user_turns(&fixture);
    let [first] = turns.as_slice() else {
        panic!("expected exactly one first native prompt: {turns:?}");
    };
    assert_eq!(first.matches(handover).count(), 1, "{first:?}");
    assert_eq!(world.claude_starts(), 1);
}

fn handover_file(text: &[u8]) -> (tempfile::TempDir, String) {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("handover.md");
    std::fs::write(&path, text).unwrap();
    let path = path.to_str().unwrap().to_owned();
    (directory, path)
}

fn start_with_handover(at: &Address, path: &str) -> Input {
    Input::StartWithHandover(signal_flow::StartWithHandover_Data {
        address: at.clone(),
        handover_path: signal_flow::HandoverPath(path.into()),
    })
}

#[test]
fn a_start_with_handover_puts_the_file_text_in_the_first_prompt_in_place_of_the_taken_down_crystals()
 {
    let mut fixture = NexusFixture::new();
    let world = fixture.harness_reset_world(true);
    settle_original_launch(&fixture, &world);
    let at = address(Model::Sol);
    maintain(&fixture, at.clone());
    let Current_Data::Awake(old) = current(&fixture, &at) else {
        panic!("old seat active")
    };
    let acting = fixture
        .nexus
        .dispatch_meta(meta_signal_flow::Input::SetState(
            meta_signal_flow::SetState_Data {
                flow_id: old,
                state: meta_signal_flow::State::Acting,
            },
        ));
    assert!(
        matches!(acting, meta_signal_flow::Output::StateSet(_)),
        "{acting:?}"
    );
    keep(&fixture, &at, "Retained", "whole body\nending line\n");
    assert_eq!(
        fixture.nexus.dispatch(Input::TakeDown(at.clone())),
        Output::TakenDown(at.clone())
    );
    let frozen = fixture.nexus.store.down(&at).unwrap().unwrap();
    assert_eq!(
        frozen.crystals,
        "## Retained\ndescription\nwhole body\nending line\n"
    );

    let text = "## Written by hand\nThe file's own handover.\n";
    let (_directory, path) = handover_file(text.as_bytes());
    let answer = fixture.nexus.dispatch(start_with_handover(&at, &path));
    let Output::Started(launched) = answer else {
        panic!(
            "a handover start must open a fresh flow: {answer:?}\n{}",
            world.fresh.calls()
        );
    };
    assert_eq!(
        current(&fixture, &at),
        Current_Data::Awake(launched.flow_id)
    );
    let turns = world.fresh.user_turns(&fixture);
    let [first] = turns.as_slice() else {
        panic!("expected a single native startup turn: {turns:?}");
    };
    assert!(first.contains("Main flow body."));
    assert!(first.ends_with(text));
    assert_eq!(first.matches(text).count(), 1);
    assert!(!first.contains("whole body"), "{first}");
    assert!(fixture.nexus.store.down(&at).unwrap().is_none());
}

#[test]
fn a_start_with_handover_of_a_never_started_address_puts_the_file_text_last_in_its_first_prompt() {
    let mut fixture = NexusFixture::new();
    let world = fixture.fresh_claude_world();
    let at = address(Model::Sol);
    maintain(&fixture, at.clone());
    let text = "the file text alone";
    let (_directory, path) = handover_file(text.as_bytes());
    let answer = fixture.nexus.dispatch(start_with_handover(&at, &path));
    let Output::Started(started) = answer else {
        panic!("{answer:?}\n{}", world.calls());
    };
    assert_eq!(current(&fixture, &at), Current_Data::Awake(started.flow_id));
    let turns = world.user_turns(&fixture);
    let [first] = turns.as_slice() else {
        panic!("expected a single native startup turn: {turns:?}");
    };
    assert!(first.contains("Main flow body."));
    assert!(first.ends_with(text), "{first}");
    assert_eq!(first.matches(text).count(), 1);
    assert!(fixture.nexus.store.down(&at).unwrap().is_none());
    assert!(
        fixture
            .nexus
            .store
            .implicit_down_starts()
            .unwrap()
            .is_empty()
    );
}

#[test]
fn a_plain_start_places_no_file_text_and_follows_a_refused_start_with_handover() {
    let mut fixture = NexusFixture::new();
    let world = fixture.fresh_claude_world();
    let at = address(Model::Sol);
    maintain(&fixture, at.clone());
    let refused = fixture
        .nexus
        .dispatch(start_with_handover(&at, "/nonexistent/handover.md"));
    assert!(
        matches!(refused, Output::HandoverFileRefused(_)),
        "{refused:?}"
    );
    let answer = fixture.nexus.dispatch(Input::Start(at.clone()));
    let Output::Started(_) = answer else {
        panic!("{answer:?}\n{}", world.calls());
    };
    let turns = world.user_turns(&fixture);
    let [first] = turns.as_slice() else {
        panic!("expected a single native startup turn: {turns:?}");
    };
    assert!(first.contains("Main flow body."));
    assert!(!first.contains("nonexistent"), "{first}");
}

#[test]
fn a_start_with_handover_refuses_each_unusable_file_and_starts_nothing() {
    use signal_flow::HandoverFileRefusal as Refusal;
    let mut fixture = NexusFixture::new();
    let world = fixture.fresh_claude_world();
    let at = address(Model::Sol);
    maintain(&fixture, at.clone());
    let unstarted = current(&fixture, &at);
    let (directory, _) = handover_file(b"unused");
    let empty = directory.path().join("empty.md");
    std::fs::write(&empty, b"").unwrap();
    let binary = directory.path().join("binary.md");
    std::fs::write(&binary, [0xff, 0xfe, 0x00]).unwrap();
    let cases = [
        ("handover.md".to_owned(), Refusal::NotAbsolute),
        ("./handover.md".to_owned(), Refusal::NotAbsolute),
        (String::new(), Refusal::NotAbsolute),
        (
            directory.path().join("absent.md").to_str().unwrap().into(),
            Refusal::Unreadable,
        ),
        (
            directory.path().to_str().unwrap().into(),
            Refusal::Unreadable,
        ),
        (binary.to_str().unwrap().into(), Refusal::NotText),
        (empty.to_str().unwrap().into(), Refusal::Empty),
    ];
    for (path, refusal) in cases {
        assert_eq!(
            fixture.nexus.dispatch(start_with_handover(&at, &path)),
            Output::HandoverFileRefused(signal_flow::HandoverFileRefused_Data {
                handover_path: signal_flow::HandoverPath(path.clone()),
                handover_file_refusal: refusal,
            }),
            "{path}"
        );
        assert_eq!(current(&fixture, &at), unstarted);
        assert_eq!(world.claude_starts(), 0);
        assert!(native_effects(&world).is_empty());
        assert!(fixture.nexus.store.down(&at).unwrap().is_none());
        assert!(
            fixture
                .nexus
                .store
                .implicit_down_starts()
                .unwrap()
                .is_empty()
        );
    }
}

/// An address whose flow's socket link reaches another Flow Nexus is held
/// elsewhere: a Start or TakeDown at it is refused with that cause, before
/// anything native is done.
#[test]
fn a_start_at_an_address_held_elsewhere_is_refused_with_that_cause() {
    use crate::socket_link::{LaunchSockets, LinksOrdinarySocket};
    use crate::store::socket_links::ConfiguresSocketLinks;
    use std::os::unix::net::UnixListener;

    let mut fixture = NexusFixture::new();
    let at = address(Model::Sol);
    let predecessor = "abc123";
    fixture.nexus.store.seed_metaflow(metaflow(
        Model::Sol,
        flow_ethos::State::Asleep,
        vec![predecessor],
        vec![],
    ));
    let world = fixture.fresh_claude_world();
    let links = tempfile::tempdir().unwrap();
    let other = links.path().join("other.sock");
    let _other = UnixListener::bind(&other).unwrap();
    fixture
        .nexus
        .store
        .configure_socket_link(&meta_signal_flow::SocketLinkChange::Directory(Some(
            meta_signal_flow::SocketLinkDirectory(links.path().to_string_lossy().into_owned()),
        )))
        .unwrap();
    LaunchSockets {
        directory: Some(links.path().to_owned()),
        mcp: None,
        fixed_mcp: None,
    }
    .publish_link(&signal_flow::FlowId(predecessor.into()), &other)
    .unwrap();

    for input in [Input::Start(at.clone()), Input::TakeDown(at.clone())] {
        assert_eq!(
            fixture.nexus.dispatch(input),
            Output::Refused(signal_flow::Refusal::HeldElsewhere(at.clone()))
        );
    }
    assert!(native_effects(&world).is_empty());
    assert_eq!(fixture.nexus.store.down(&at).unwrap(), None);
}

/// Store-only oracle: exercise the exact atomic writes independently of the
/// serving path's separate native proof. No process is closed in this test.
#[test]
fn exact_recovery_retires_one_refresh_and_never_rewrites_pending_or_open_work() {
    use crate::generated::memory::{
        OrderedReplacement, Predecessor, RefreshCaller, ReplacementOrder,
    };
    use crate::message_projection::ProjectsReading;
    use crate::startup_carry::{AuthenticatedStartupCarry, FixturesStartupCarry};
    use crate::store::down::{ExactOwnerRecovery, KeepsExactOwnerRecovery};
    use crate::store::ordered_replacement::OrdersReplacements;
    use signal_flow::{DeliveryState, NativePromptId, NativeReceipt, NativeSessionId};

    let mut fixture = NexusFixture::new();
    let world = fixture.harness_reset_world(true);
    settle_original_launch(&fixture, &world);
    let at = address(Model::Sol);
    maintain(&fixture, at.clone());
    let store = &fixture.nexus.store;
    let Current_Data::Awake(old) = current(&fixture, &at) else {
        panic!("the original fixture seat is not active");
    };
    let old_node = store.flow_node(&old.0).unwrap().unwrap();
    let sender = address(Model::Opus);
    let admit = |address: &Address, request: Request| match store
        .accept_logical_delivery(
            address,
            SentBy::Sender(sender.clone()),
            Delivery::Queue,
            Message::Soft(request),
            None,
        )
        .unwrap()
    {
        PrivateSendResponse::SendAccepted(acceptance) => acceptance,
        other => panic!("not admitted: {other:?}"),
    };
    let open_question = admit(&at, Request::Question("already delivered question".into()));
    let open_task = admit(
        &at,
        Request::Task(flow_ethos::AnswerableTask {
            minutes: flow_ethos::Minutes(30),
            string: "already delivered task".into(),
        }),
    );
    let delivered = store.metaflow(&at).unwrap().unwrap().queue.0;
    assert!(
        store
            .record_hand_over(
                &at,
                &old.0,
                &delivered[..1],
                DeliveryState::Delivered(NativeReceipt {
                    harness_kind: old_node.harness_kind,
                    native_session_id: NativeSessionId(old_node.session_id.0.clone()),
                    native_prompt_id: NativePromptId("fixture-receipt".into()),
                })
            )
            .unwrap()
    );

    assert!(
        store
            .record_hand_over(&at, &old.0, &delivered[1..], DeliveryState::Uncertain)
            .unwrap()
    );
    assert!(store.recovery_needs_carry(&at).unwrap());

    let notice = admit(&at, Request::Notice("queued notice".into()));
    let question = admit(&at, Request::Question("queued question".into()));
    let task = admit(
        &at,
        Request::Task(flow_ethos::AnswerableTask {
            minutes: flow_ethos::Minutes(30),
            string: "queued task".into(),
        }),
    );
    let other = address(Model::Opus);
    store.seed_metaflow(metaflow(
        Model::Opus,
        flow_ethos::State::Asleep,
        vec![],
        vec![],
    ));
    let _ = admit(&other, Request::Notice("unrelated".into()));
    let before_other = store.metaflow(&other).unwrap();
    let before_deliveries = store.read_every_delivery_snapshot(None).unwrap();
    let before_queue = store.metaflow(&at).unwrap().unwrap().queue.0;
    assert_eq!(
        before_queue
            .iter()
            .map(|entry| &entry.request_id)
            .collect::<Vec<_>>(),
        [&notice.request_id, &question.request_id, &task.request_id],
    );
    let order = OrderedReplacement {
        address: at.clone(),
        predecessor: Predecessor(old.0.clone()),
        replacement_order: ReplacementOrder::Refresh(RefreshCaller::AddressFlow(old.clone())),
    };
    let exact = ExactOwnerRecovery {
        order: order.clone(),
        session: old_node.session_id.clone(),
    };
    let reading = delivered[1].reading(store.as_ref());
    let carry = AuthenticatedStartupCarry::carried(&exact, vec![reading.clone()]);
    let duplicate = AuthenticatedStartupCarry::carried(&exact, vec![reading.clone(), reading]);
    let unrelated =
        AuthenticatedStartupCarry::carried(&exact, vec![delivered[0].reading(store.as_ref())]);
    let check = || {
        assert_eq!(store.metaflow(&at).unwrap().unwrap().queue.0, before_queue);
        assert_eq!(store.metaflow(&other).unwrap(), before_other);
        assert_eq!(
            store.read_every_delivery_snapshot(None).unwrap(),
            before_deliveries
        );
        assert_eq!(
            store
                .delivered_recovery_requests(&exact, Some(&carry))
                .unwrap()
                .into_iter()
                .map(|entry| entry.request_id)
                .collect::<Vec<_>>(),
            [
                open_question.request_id.clone(),
                open_task.request_id.clone()
            ]
        );
    };
    check();

    store.order_replacement(order.clone()).unwrap();
    let process = crate::store::FlowStore::process_identity_for_pid(std::process::id()).unwrap();
    let wrong = ExactOwnerRecovery {
        order: OrderedReplacement {
            replacement_order: ReplacementOrder::HarnessReset,
            ..order.clone()
        },
        session: old_node.session_id.clone(),
    };
    assert!(
        !store
            .begin_exact_owner_recovery(wrong, process.clone(), "kept".into(), None)
            .unwrap()
    );
    assert_eq!(store.ordered_replacement(&at).unwrap(), Some(order.clone()));
    assert!(store.down(&at).unwrap().is_none());
    check();

    for incomplete in [None, Some(&unrelated), Some(&duplicate)] {
        assert!(
            store
                .begin_exact_owner_recovery(
                    exact.clone(),
                    process.clone(),
                    "kept".into(),
                    incomplete,
                )
                .is_err()
        );
        assert_eq!(
            store.ordered_replacement(&at).unwrap(),
            Some(exact.order.clone())
        );
        assert!(store.down(&at).unwrap().is_none());
        check();
    }
    assert!(
        store
            .begin_exact_owner_recovery(exact.clone(), process, "kept".into(), Some(&carry))
            .unwrap()
    );
    assert!(store.ordered_replacement(&at).unwrap().is_none());
    assert_eq!(
        store.exact_owner_recovery(&at).unwrap(),
        Some(exact.clone())
    );
    check();

    assert!(store.finish_take_down(&at, Some(&old.0)).unwrap());
    assert_eq!(current(&fixture, &at), Current_Data::Down);
    assert_eq!(
        store.metaflow(&at).unwrap().unwrap().state,
        flow_ethos::State::Asleep
    );
    assert_eq!(store.down(&at).unwrap().unwrap().phase, DownPhase::Down);
    check();

    let request = signal_flow::LaunchRequestId("explicit-failed-recovery".into());
    assert!(store.authorize_down_start(&at, &request, None).unwrap());
    assert_eq!(
        store.down(&at).unwrap().unwrap().phase,
        DownPhase::Starting(request.clone())
    );
    assert_eq!(
        store.exact_owner_recovery(&at).unwrap(),
        Some(exact.clone())
    );
    check();

    store
        .record_launch_outcome(
            &request.0,
            crate::store::LaunchOutcome::StartRejected(StartRejection::StartRequired),
        )
        .unwrap();
    assert!(store.release_down_start(&at, &request).unwrap());
    assert_eq!(store.down(&at).unwrap().unwrap().phase, DownPhase::Down);
    assert_eq!(
        store.exact_owner_recovery(&at).unwrap(),
        Some(exact.clone())
    );
    check();
}
