//! Readdress moves a held permaflow at rest to another Address in one
//! commit, keeping its flow, its queue, its open requests in both
//! directions, its reminders, its handover and what is configured for it.

use super::NexusFixture;
use super::queue_operations::{admitted, answer_to, asleep, at, delivered, running};
use super::waking::maintain;
use crate::Dispatches;
use crate::generated::memory::{Recipient, SeatActivity, SeatStanding};
use crate::generated::overriding::RemembersOverrides;
use crate::sending::SendsRequests;
use crate::store::current_seat::RecordsCurrentSeats;
use crate::store::delivery_record_key::KeysDeliveryRecord;
use crate::store::faculties::{ReadsFaculties, ResolvesInDirectory};
use crate::store::faculty_fixture::NamesFixtureFaculty;
use crate::store::handover::HoldsHandovers;
use crate::store::logical_delivery::{HoldsOpenRequests, RecordsLogicalDeliveries};
use crate::store::metaflow::{MutatesMetaflows, SleepsMetaflows};
use crate::store::metaflow_declaration::ReadsMetaflowDeclarations;
use crate::store::reminder::RecordsReminders;
use crate::store::{ManagesMetaflowState, ReadsFlowRoles, SeedsRole};
use crate::waking::HoldsWakingMetaflows;
use flow_ethos::{AnswerableTask, FlowId, Minutes, QueueEntry, State, Target};
use meta_signal_flow as meta;
use signal_flow::{
    Address, Aspect, Body, Current_Data, Description, Input, Message, Output, Request, Section,
    SendRequest, SentBy, Title, Touch,
};

/// The faculty `from`, Awake as the flow `from`'s topic names and held, and
/// the Address it will move to, which holds nothing.
struct Faculty {
    fixture: NexusFixture,
    from: Address,
    to: Address,
    flow: FlowId,
}

fn faculty(topic: &str) -> Faculty {
    let fixture = NexusFixture::new();
    let from = at(&format!("{topic}From"));
    let to = at(&format!("{topic}To"));
    maintain(&fixture, from.clone());
    running(&fixture, &from);
    let flow = FlowId(from.topic.0.clone());
    Faculty {
        fixture,
        from,
        to,
        flow,
    }
}

fn hold(fixture: &NexusFixture, at: &Address) {
    assert_eq!(
        fixture
            .nexus
            .dispatch_meta(meta::Input::HoldPermaflow(at.clone())),
        meta::Output::PermaflowHeld(at.clone()),
    );
}

fn readdress(fixture: &NexusFixture, target: Target, to: &Address) -> meta::Output {
    fixture
        .nexus
        .dispatch_meta(meta::Input::Readdress(meta::Readdress_Data {
            target,
            address: to.clone(),
        }))
}

fn current(fixture: &NexusFixture, address: &Address) -> Current_Data {
    match fixture.nexus.dispatch(Input::Current(address.clone())) {
        Output::Current(state) => state,
        answer => panic!("current {address:?}: {answer:?}"),
    }
}

fn queued(fixture: &NexusFixture, address: &Address) -> Vec<QueueEntry> {
    fixture
        .nexus
        .store
        .metaflow(address)
        .expect("metaflow reads")
        .expect("metaflow held")
        .queue
        .0
}

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64
}

fn section() -> Section {
    Section {
        title: Title("Left to do".into()),
        description: Description("The drain fix".into()),
        body: Body("Review it.".into()),
    }
}

fn task(text: &str) -> Request {
    Request::Task(AnswerableTask {
        minutes: Minutes(30),
        string: text.into(),
    })
}

/// A held faculty at rest, Awake as its flow, holds what the faculty keeps:
/// a queue, a Question it sent and a Task it received, both open, the
/// Task's reminder and one for a Task it sent, a handover, harness flags
/// and a lock each way. After Readdress it is all at the new Address, the
/// old one is unknown, and each answer is routed as it was before.
#[test]
fn a_held_faculty_at_rest_moves_with_everything_it_keeps() {
    let Faculty {
        fixture,
        from,
        to,
        flow,
    } = faculty("moving");
    let sender = at("movingSender");
    let locked = at("movingLocked");
    running(&fixture, &sender);
    asleep(&fixture, &locked);
    let store = &fixture.nexus.store;

    // A Question the faculty sent, delivered to its recipient and open.
    let question = admitted(
        &fixture,
        &sender,
        SentBy::Sender(from.clone()),
        Request::Question("Is the drain fix green?".into()),
    );
    delivered(&fixture, &sender, &question);
    // A Task the faculty sent: its reminder tells the faculty.
    let sent_task = admitted(
        &fixture,
        &sender,
        SentBy::Sender(from.clone()),
        task("Review the fix."),
    );
    delivered(&fixture, &sender, &sent_task);
    // A Task it received, delivered and open, and an Order still queued.
    let received_task = admitted(
        &fixture,
        &from,
        SentBy::Sender(sender.clone()),
        task("Move the repositories."),
    );
    delivered(&fixture, &from, &received_task);
    admitted(
        &fixture,
        &from,
        SentBy::Sender(sender.clone()),
        Request::Order("Queued before the move.".into()),
    );
    let queue = queued(&fixture, &from);
    assert_eq!(queue.len(), 1);
    let open = store.open_requests(&from).unwrap();
    assert_eq!(open.len(), 1, "{open:?}");

    store
        .keep_handover(&from, &from, section(), Touch::Unknown)
        .unwrap();
    store
        .configure_change(meta::ConfigurationChange::HarnessFlags(vec![
            meta::ConfigureHarnessFlags {
                address: from.clone(),
                harness_flag_text: meta::HarnessFlagText("--keep-me".into()),
            },
        ]))
        .unwrap();
    for lock in [
        signal_flow::Lock_Data {
            first_address: sender.clone(),
            second_address: from.clone(),
        },
        signal_flow::Lock_Data {
            first_address: from.clone(),
            second_address: locked.clone(),
        },
    ] {
        assert!(matches!(
            store.lock_metaflow(lock, now()).unwrap(),
            signal_flow::Output::Locked(_)
        ));
    }
    hold(&fixture, &from);
    let faculty_name = from.fixture_faculty();
    let cursor_before = store
        .read_every_delivery_snapshot(None)
        .unwrap()
        .delivery_cursor;

    assert_eq!(
        readdress(&fixture, Target::Named(faculty_name.clone()), &to),
        meta::Output::Readdressed(meta::Readdressed_Data {
            faculty: faculty_name.clone(),
            first_address: from.clone(),
            second_address: to.clone(),
        }),
    );

    // The flow is at the new Address, the old one is unknown.
    assert_eq!(current(&fixture, &to), Current_Data::Awake(flow.clone()));
    assert_eq!(current(&fixture, &from), Current_Data::Unknown);
    assert!(store.metaflow(&from).unwrap().is_none());
    let moved = store.metaflow(&to).unwrap().expect("the row moved");
    assert_eq!(moved.state, State::Awake(flow.clone()));
    assert_eq!(moved.queue.0, queue, "the queue is intact");
    // The directory and the declaration name the new Address.
    let directory = store.faculty_directory().unwrap();
    let entry = directory
        .resolve(&Target::Named(faculty_name.clone()))
        .expect("the faculty is still named");
    assert_eq!(entry.address, to);
    assert!(directory.stored_under(&from).is_none());
    assert!(store.metaflow_declaration(&to).unwrap().is_some());
    assert!(store.metaflow_declaration(&from).unwrap().is_none());
    // The hold stands at the new Address, and only there.
    assert!(store.permaflow_held(to.clone()).unwrap());
    assert!(!store.permaflow_held(from.clone()).unwrap());
    // What is configured for it, and its handover.
    assert_eq!(store.harness_flags(&to).unwrap(), "--keep-me");
    assert_eq!(store.harness_flags(&from).unwrap(), "");
    assert_eq!(store.handover(&to).unwrap(), vec![section()]);
    assert!(store.handover(&from).unwrap().is_empty());
    // Its locks, as recipient and as sender.
    let at_to = store.stored_metaflow_lock(&to).unwrap().expect("its lock");
    assert_eq!(at_to.lock.first_address, sender);
    assert_eq!(at_to.lock.second_address, to);
    assert!(store.stored_metaflow_lock(&from).unwrap().is_none());
    let sent = store
        .stored_metaflow_lock(&locked)
        .unwrap()
        .expect("the lock it holds");
    assert_eq!(sent.lock.first_address, to);
    // Its reminders: the one it is reminded by, and the one it awaits.
    let awaited = store
        .reminder(&received_task.delivery_id.record_key())
        .unwrap()
        .expect("the Task it received keeps its reminder");
    assert_eq!(awaited.address, sender);
    assert_eq!(awaited.recipient, Recipient(to.clone()));
    let reminding = store
        .reminder(&sent_task.delivery_id.record_key())
        .unwrap()
        .expect("the Task it sent keeps its reminder");
    assert_eq!(reminding.address, to);
    // Its open requests are the new Address's alone.
    assert_eq!(store.open_requests(&to).unwrap(), open);
    assert!(store.open_requests(&from).unwrap().is_empty());
    // No delivery names the old Address, and each changed one is told to an
    // observer as an event.
    let snapshots = store.read_every_delivery_snapshot(None).unwrap();
    assert!(snapshots.delivery_snapshot_vector.iter().all(|snapshot| {
        snapshot.address != from && snapshot.sent_by != SentBy::Sender(from.clone())
    }));
    let told = store
        .read_every_delivery_snapshot(Some(cursor_before.0))
        .unwrap();
    assert!(
        told.delivery_snapshot_vector
            .iter()
            .any(|snapshot| snapshot.request_id == question.request_id),
        "{told:?}"
    );

    // The Question's Result reaches the faculty at its new Address, and the
    // Task's Done the sender that sent it.
    let result = fixture
        .nexus
        .send_request(answer_to(&sender, &question.request_id), None);
    assert!(
        matches!(result.response, Output::SendAccepted(_) | Output::Sent(_)),
        "{:?}",
        result.response
    );
    assert!(queued(&fixture, &to).iter().any(|entry| matches!(
        &entry.message,
        Message::Soft(Request::Result(flow_ethos::ResultPayload::Answered(answered)))
            if answered.request_id == question.request_id
    )));
    let done = fixture.nexus.send_request(
        SendRequest {
            address: to.clone(),
            sendable_message: signal_flow::SendableMessage::Soft(
                signal_flow::SendableRequest::Done(signal_flow::SendableRequest_Done_Data {
                    request_id: received_task.request_id.clone(),
                    string: "Moved.".into(),
                }),
            ),
        },
        None,
    );
    assert!(
        matches!(done.response, Output::SendAccepted(_) | Output::Sent(_)),
        "{:?}",
        done.response
    );
    assert!(queued(&fixture, &sender).iter().any(|entry| matches!(
        &entry.message,
        Message::Soft(Request::Done(flow_ethos::DonePayload::Answered(answered)))
            if answered.request_id == received_task.request_id
    )));
}

/// An Address of another Aspect is another role, as the flow's type reads it.
#[test]
fn a_move_to_another_aspect_changes_the_role() {
    let Faculty {
        fixture,
        from,
        flow,
        ..
    } = faculty("aspect");
    let to = Address {
        aspect: Aspect::Field,
        topic: flow_ethos::Topic("aspectMoved".into()),
        model: from.model.clone(),
    };
    fixture.nexus.store.seed_role(signal_flow::CallerIdentity {
        flow_id: flow.clone(),
        aspect: from.aspect.clone(),
        model_name: signal_flow::ModelName("fixture-model".into()),
    });
    hold(&fixture, &from);
    assert!(matches!(
        readdress(&fixture, Target::Addressed(from.clone()), &to),
        meta::Output::Readdressed(_)
    ));
    let role = fixture.nexus.store.role(&flow.0).unwrap().expect("a role");
    assert_eq!(role.aspect, Aspect::Field);
    assert_eq!(role.model_name.0, "fixture-model");
}

fn refused(fixture: &NexusFixture, target: Target, to: &Address) -> meta::ReaddressRefusal {
    match readdress(fixture, target, to) {
        meta::Output::ReaddressRefused(refusal) => refusal,
        answer => panic!("the move is refused: {answer:?}"),
    }
}

fn stays(fixture: &NexusFixture, from: &Address, to: &Address, flow: &FlowId) {
    let store = &fixture.nexus.store;
    assert_eq!(
        store.metaflow(from).unwrap().expect("the row stays").state,
        State::Awake(flow.clone())
    );
    assert!(store.metaflow(to).unwrap().is_none());
}

#[test]
fn an_unknown_faculty_is_refused() {
    let Faculty { fixture, to, .. } = faculty("unknown");
    let nobody = Target::Addressed(at("nobody"));
    assert_eq!(
        refused(&fixture, nobody.clone(), &to),
        meta::ReaddressRefusal::Unknown(nobody)
    );
}

#[test]
fn a_permaflow_not_held_is_refused() {
    let Faculty {
        fixture,
        from,
        to,
        flow,
    } = faculty("notheld");
    assert_eq!(
        refused(&fixture, Target::Addressed(from.clone()), &to),
        meta::ReaddressRefusal::NotHeld
    );
    stays(&fixture, &from, &to, &flow);
}

#[test]
fn a_faculty_not_at_rest_is_refused() {
    let Faculty {
        fixture,
        from,
        to,
        flow,
    } = faculty("working");
    hold(&fixture, &from);
    // An effect under way at the Address.
    let lease = fixture.nexus.refreshing.hold(&from).expect("a lease");
    assert_eq!(
        refused(&fixture, Target::Addressed(from.clone()), &to),
        meta::ReaddressRefusal::NotAtRest
    );
    drop(lease);
    // A flow acting its turn.
    assert!(
        fixture
            .nexus
            .store
            .establish_observation(&flow.0, SeatStanding::Alive(SeatActivity::Working))
            .unwrap()
    );
    assert_eq!(
        refused(&fixture, Target::Addressed(from.clone()), &to),
        meta::ReaddressRefusal::NotAtRest
    );
    stays(&fixture, &from, &to, &flow);
}

#[test]
fn an_address_that_holds_a_record_is_refused() {
    let Faculty {
        fixture,
        from,
        to,
        flow,
    } = faculty("taken");
    asleep(&fixture, &to);
    hold(&fixture, &from);
    assert_eq!(
        refused(&fixture, Target::Addressed(from.clone()), &to),
        meta::ReaddressRefusal::Taken(to.clone())
    );
    assert!(
        fixture.nexus.store.metaflow(&to).unwrap().is_some(),
        "its own row is left"
    );
    assert_eq!(
        fixture.nexus.store.metaflow(&from).unwrap().unwrap().state,
        State::Awake(flow)
    );
}

#[test]
fn a_down_address_is_refused() {
    use crate::store::down::RecordsDown;
    let Faculty {
        fixture,
        from,
        to,
        flow,
    } = faculty("down");
    hold(&fixture, &from);
    assert!(
        fixture
            .nexus
            .store
            .begin_take_down(&from, Some(flow.0.as_str()), None, String::new())
            .unwrap()
    );
    assert_eq!(
        refused(&fixture, Target::Addressed(from.clone()), &to),
        meta::ReaddressRefusal::Down
    );
}

#[test]
fn work_bound_to_the_address_is_refused_as_pending() {
    use crate::store::successor::{OwesSuccessors, SuccessionCause, SuccessorIntent};
    let Faculty {
        fixture,
        from,
        to,
        flow,
    } = faculty("pending");
    hold(&fixture, &from);
    fixture
        .nexus
        .store
        .owe_successor(SuccessorIntent {
            address: from.clone(),
            predecessor: crate::generated::memory::Predecessor(flow.0.clone()),
            succession_cause: SuccessionCause::Refresh,
            launch_request_id: signal_flow::LaunchRequestId("pending-successor".into()),
        })
        .unwrap();
    assert_eq!(
        refused(&fixture, Target::Addressed(from.clone()), &to),
        meta::ReaddressRefusal::Pending(meta::ReaddressPending::SuccessorIntent)
    );
    stays(&fixture, &from, &to, &flow);
}

#[test]
fn a_held_model_move_through_the_meta_socket_leaves_ordinary_service_available() {
    use super::GreetsOrdinarySocket as _;
    use crate::{CarriesSignalFrames as _, Connection, ServesConnection as _};
    use rkyv::rancor::Error as ArchiveError;
    use signal::Contracted as _;
    use std::os::unix::net::UnixStream;
    use std::time::Duration;

    let Faculty {
        fixture,
        from,
        flow,
        ..
    } = faculty("socketMove");
    let to = Address {
        model: signal_flow::Model::Opus,
        ..from.clone()
    };
    assert_ne!(from.model, to.model);
    hold(&fixture, &from);
    let name = from.fixture_faculty();
    let request = meta::Input::Readdress(meta::Readdress_Data {
        target: Target::Named(name.clone()),
        address: to.clone(),
    });

    let (meta_peer, mut meta_client) = UnixStream::pair().unwrap();
    let (ordinary_peer, mut ordinary_client) = UnixStream::pair().unwrap();
    for client in [&meta_client, &ordinary_client] {
        client
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
    }

    // An owned server: a timed-out read must fail the test, not join a
    // deadlocked worker while unwinding a scoped thread.
    let server = std::thread::spawn(move || {
        Connection::accepted(meta_peer)
            .unwrap()
            .serve_meta(&fixture.nexus)
            .unwrap();
        Connection::accepted(ordinary_peer)
            .unwrap()
            .serve_ordinary(&fixture.nexus)
            .unwrap();
        fixture
    });
    let greeting = meta::Input::greeting();
    meta_client
        .write_frame(&rkyv::to_bytes::<ArchiveError>(&greeting).unwrap())
        .unwrap();
    assert_eq!(
        rkyv::from_bytes::<signal::HandshakeReceipt, ArchiveError>(
            &meta_client.read_frame().expect("meta greeting receipt")
        )
        .unwrap(),
        signal::HandshakeReceipt::Greeted(greeting.contract_digest)
    );
    meta_client
        .write_frame(&rkyv::to_bytes::<ArchiveError>(&request).unwrap())
        .unwrap();
    assert_eq!(
        rkyv::from_bytes::<meta::Output, ArchiveError>(
            &meta_client
                .read_frame()
                .expect("Readdress must answer through the meta socket")
        )
        .unwrap(),
        meta::Output::Readdressed(meta::Readdressed_Data {
            faculty: name,
            first_address: from,
            second_address: to.clone(),
        })
    );

    ordinary_client.greet_ordinary();
    ordinary_client
        .write_query(&Input::Current(to.clone()))
        .unwrap();
    let Output::Current(current) = ordinary_client
        .read_response()
        .expect("ordinary Current after Readdress")
    else {
        panic!("Current must find the moved seat");
    };
    assert_eq!(current, Current_Data::Awake(flow.clone()));
    let fixture = server.join().unwrap();
    assert_eq!(
        fixture.nexus.store.metaflow(&to).unwrap().unwrap().state,
        State::Awake(flow)
    );
}
