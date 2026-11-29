//! Address operations on the same synthetic Herdr and durable Memory that
//! the Restart and fresh Start process fixtures use.

use super::NexusFixture;
use super::model::seat;
use super::restarting::{SeatsRestartWorld, settle_original_launch};
use super::waking::{FreshWorld, ReadsFreshWorld, WakesFreshClaude, address, maintain};
use crate::Dispatches;
use crate::generated::transitions::{AskedFlow, RecordsTransitions};
use crate::store::down::{DownPhase, RecordsDown};
use crate::store::handover::HoldsHandovers;
use crate::store::logical_delivery::RecordsLogicalDeliveries;
use crate::store::metaflow::SleepsMetaflows;
use crate::store::metaflow::{MutatesMetaflows, SeedsMetaflow};
use crate::store::send_outcome::RecordsSendOutcomes;
use crate::store::{
    ManagesMetaflowState, ReadsFlowMemory, ReadsFlowRows, ReadsLaunchAttempt, RegistersFlowIdentity,
};
use crate::test_faults::{InjectsCrashes, RefusedWrite};
use crate::waking::SleepsAndWakesSeats;
use signal_flow::{
    Address, Aspect, Body, Current_Data, Description, Input, Model, Output, Section,
    StartRejection, Title,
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
        let answer = fixture
            .nexus
            .dispatch(Input::Send(signal_flow::SendRequest {
                address: at.clone(),
                sendable_message: message,
            }));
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
    let world = fixture.restart_world(true);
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
    use super::restarting::born_at_route;
    use crate::herdr::ReadsHerdrPanes;
    use crate::store::RecordsFlowLifecycle;
    use crate::store::restart::RecordsRestarts;

    let mut fixture = NexusFixture::new();
    let world = fixture.restart_world(false);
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
    assert_eq!(store.restart_record(&birth.flow_id.0).unwrap(), None);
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
    let world = fixture.restart_world(true);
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
    use crate::restarting::{ExitProof, ProcFs, ProvesExit};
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
    assert_eq!(world.fresh.user_turns(&fixture), vec![record.crystals]);
    assert!(fixture.nexus.store.down(&at).unwrap().is_none());
}

#[test]
fn refused_flow_ended_after_close_retries_without_a_second_native_close() {
    let mut fixture = NexusFixture::new();
    let world = fixture.restart_world(true);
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
fn start_address_from_no_crystals_confirms_without_native_prompt() {
    let mut fixture = NexusFixture::new();
    let world = fixture.fresh_claude_world();
    let at = address(Model::Sol);
    maintain(&fixture, at.clone()); // A Regular declaration, not a Simplified launch.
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
