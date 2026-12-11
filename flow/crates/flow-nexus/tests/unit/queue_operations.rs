//! The operations that empty, force and read a queue (Clear, ClearAll,
//! Push, Queues, Hot), Remind, the routing of an answer to the sender of
//! the request it names, and the answers every caller gets alike: the owner
//! at a terminal and a caller in no flow are served as a flow is.

use super::NexusFixture;
use super::waking::SpawnedProcess;
use crate::Dispatches;
use crate::queue_operations::OperatesOnRequestsAndQueues;
use crate::sending::SendsRequests;
use crate::store::faculty_fixture::NamesFixtureFaculty as _;
use crate::store::faculty_fixture::ReadsFixtureWord as _;
use crate::store::logical_delivery::{MintsRequestIds, RecordsLogicalDeliveries};
use crate::store::metaflow::{SeedsMetaflow, SleepsMetaflows};
use crate::store::turn_end::RecordsTurnEnds;
use crate::store::{FlowStore, ReadsFlowMemory};
use flow_ethos::Metaflow;
use flow_ethos::State;
use signal_flow::{
    DeliveryState, Faculty, FacultyQueue, HarnessKind, Input, Message, MessageSender, Model,
    NativeReceipt, Order_Data, Origin, Output, PrivateSendResponse, Reading, Request,
    SendAcceptance, SendRequest, SentBy, TurnEnd,
};

pub(super) fn at(topic: &str) -> Faculty {
    format!("{topic}MindSol").fixture_faculty()
}

/// Declares the permaflow `address` names, on Sol: a metaflow is a
/// declared faculty's, and a Send reaches only a declared faculty.
fn declared(fixture: &NexusFixture, address: &Faculty) {
    super::waking::declare_maintained(fixture, address.clone(), signal_flow::Model::Sol);
}

pub(super) fn asleep(fixture: &NexusFixture, address: &Faculty) {
    declared(fixture, address);
    fixture.nexus.store.seed_metaflow(Metaflow {
        faculty: address.clone(),
        state: State::Asleep,
        past: flow_ethos::Past(vec![]),
        queue: flow_ethos::Queue(vec![]),
    });
}

fn awake_as(fixture: &NexusFixture, address: &Faculty, flow_id: &flow_ethos::FlowId) {
    declared(fixture, address);
    fixture.nexus.store.seed_metaflow(Metaflow {
        faculty: address.clone(),
        state: State::Awake(flow_id.clone()),
        past: flow_ethos::Past(vec![]),
        queue: flow_ethos::Queue(vec![]),
    });
}

// The queue's receiving state has a confirmed Flow row; test deliveries
// remain queued until a simulated native receipt explicitly takes them.
pub(super) fn running(fixture: &NexusFixture, address: &Faculty) {
    use crate::store::{FlowRegistration, RegistersFlowIdentity};
    let mut node = fixture.node();
    node.flow_id = flow_ethos::FlowId(address.fixture_word());
    node.session_id = signal_flow::SessionId(address.fixture_word());
    let id = node.flow_id.clone();
    assert!(matches!(
        fixture.nexus.store.register_flow(node),
        Ok(FlowRegistration::Registered(_))
    ));
    awake_as(fixture, address, &id);
}

/// Admits `request` for `recipient` from `sender`, queued.
pub(super) fn admitted(
    fixture: &NexusFixture,
    recipient: &Faculty,
    sender: SentBy,
    request: Request,
) -> SendAcceptance {
    let PrivateSendResponse::SendAccepted(accepted) = fixture
        .nexus
        .store
        .accept_logical_delivery(
            recipient,
            sender,
            flow_ethos::Delivery::Queue,
            Message::Soft(request),
            None,
        )
        .expect("admission")
    else {
        panic!("admitted")
    };
    accepted
}

/// Marks `accepted` delivered and takes it out of its queue, as its seat's
/// receipt would.
pub(super) fn delivered(fixture: &NexusFixture, recipient: &Faculty, accepted: &SendAcceptance) {
    fixture
        .nexus
        .store
        .transition_logical_delivery(
            &accepted.delivery_id,
            DeliveryState::Delivered(NativeReceipt {
                harness_kind: HarnessKind::Codex,
                native_session_id: signal_flow::NativeSessionId("operations-session".into()),
                native_prompt_id: signal_flow::NativePromptId("operations-prompt".into()),
            }),
        )
        .expect("delivered");
    let entry = queued(fixture, recipient)
        .into_iter()
        .find(|entry| entry.delivery_id == accepted.delivery_id)
        .expect("the request is queued");
    assert!(
        fixture
            .nexus
            .store
            .remove_oldest_queued(recipient, &entry)
            .expect("the queue reads")
    );
}

fn queued(fixture: &NexusFixture, address: &Faculty) -> Vec<flow_ethos::QueueEntry> {
    fixture
        .nexus
        .store
        .metaflow(address)
        .expect("metaflow reads")
        .expect("metaflow held")
        .queue
        .0
}

/// Clear empties one queue and answers the ids that left; ClearAll empties
/// every queue; Queues reads what is queued, each request with its id and
/// its sender, as it would land in the prompt.
#[test]
fn clear_and_clear_all_empty_queues_that_queues_reads() {
    let fixture = NexusFixture::new();
    let first = at("clearFirst");
    let second = at("clearSecond");
    asleep(&fixture, &first);
    asleep(&fixture, &second);
    let a = admitted(
        &fixture,
        &first,
        SentBy::Unbound,
        Request::Order("a".into()),
    );
    let b = admitted(
        &fixture,
        &first,
        SentBy::Sender(at("clearAsker")),
        Request::Order("b".into()),
    );
    let c = admitted(
        &fixture,
        &second,
        SentBy::Unbound,
        Request::Order("c".into()),
    );

    let Output::Queues(held) = fixture.nexus.dispatch(Input::Queues) else {
        panic!("Queues reads")
    };
    let first_queue: &FacultyQueue = held
        .iter()
        .find(|queue| queue.faculty == first)
        .expect("the first queue holds something");
    assert_eq!(
        first_queue.reading_vector,
        vec![
            Reading::Order(Order_Data {
                message_sender: MessageSender::Unbound,
                request_id: a.request_id.clone(),
                string: "a".into(),
            }),
            Reading::Order(Order_Data {
                message_sender: MessageSender::Named(at("clearAsker")),
                request_id: b.request_id.clone(),
                string: "b".into(),
            }),
        ]
    );

    assert_eq!(
        fixture.nexus.dispatch(Input::Clear(first.clone())),
        Output::Cleared(vec![a.request_id, b.request_id])
    );
    assert!(queued(&fixture, &first).is_empty());
    assert_eq!(
        fixture.nexus.dispatch(Input::ClearAll),
        Output::AllCleared(vec![c.request_id])
    );
    assert!(queued(&fixture, &second).is_empty());
    assert_eq!(
        fixture.nexus.dispatch(Input::Queues),
        Output::Queues(vec![])
    );
    assert_eq!(
        fixture.nexus.dispatch(Input::Clear(at("neverHeld"))),
        Output::Refused(signal_flow::Refusal::Unknown(
            signal_flow::Unknown_Data::Faculty(at("neverHeld"))
        ))
    );
}

/// Push delivers a queue: an Address Flow holds no metaflow for is
/// unknown, an empty queue pushes nothing, and an Asleep metaflow holding a
/// Notice alone keeps its queue, the Notice still waiting for a waking.
#[test]
fn push_forces_a_queue_and_answers_what_was_delivered() {
    let fixture = NexusFixture::new();
    let recipient = at("pushRecipient");
    asleep(&fixture, &recipient);
    let push = |address: &Faculty, priority| {
        fixture.nexus.dispatch(Input::Push(signal_flow::Push_Data {
            faculty: address.clone(),
            priority,
        }))
    };
    assert_eq!(
        push(&at("neverHeld"), signal_flow::Priority::HardAbrupt),
        Output::Refused(signal_flow::Refusal::Unknown(
            signal_flow::Unknown_Data::Faculty(at("neverHeld"))
        ))
    );
    assert_eq!(
        push(&recipient, signal_flow::Priority::HardAbrupt),
        Output::Pushed(vec![])
    );
    let held = admitted(
        &fixture,
        &recipient,
        SentBy::Unbound,
        Request::Notice("held".into()),
    );
    assert_eq!(
        push(&recipient, signal_flow::Priority::HardAbrupt),
        Output::Pushed(vec![]),
        "a Notice alone wakes nothing; nothing was delivered"
    );
    let entries = queued(&fixture, &recipient);
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].request_id, held.request_id);
    assert_eq!(entries[0].delivery, flow_ethos::Delivery::Queue);
}

/// Hot names every live flow's Address by the minutes since its own last
/// turn ended: a flow none of whose turns has ended, the warmest, first.
#[test]
fn hot_reads_each_live_flow_by_its_last_turn_end() {
    use super::waking::{CLAUDE_SEAT, claude_seat};
    let fixture = NexusFixture::new();
    claude_seat(&fixture, 100);
    let seat = super::waking::address(Model::Sol);
    fixture.nexus.store.seed_metaflow(super::waking::metaflow(
        Model::Sol,
        State::Awake(flow_ethos::FlowId(CLAUDE_SEAT.into())),
        vec![],
        vec![],
    ));
    assert_eq!(
        fixture.nexus.hot(),
        Output::Hot(vec![signal_flow::Warmth {
            faculty: seat.clone(),
            minutes_option: None,
        }])
    );
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    fixture
        .nexus
        .store
        .record_turn_end(TurnEnd {
            faculty: seat.clone(),
            harness_kind: HarnessKind::Claude,
            flow_id: flow_ethos::FlowId(CLAUDE_SEAT.into()),
            observed_at: signal_flow::ObservedAt(i64::try_from(now).unwrap() - 600),
        })
        .unwrap();
    assert_eq!(
        fixture.nexus.dispatch(Input::Hot),
        Output::Hot(vec![signal_flow::Warmth {
            faculty: seat,
            minutes_option: Some(flow_ethos::Minutes(10)),
        }])
    );
    assert_eq!(
        fixture.nexus.store.last_turn_ends().unwrap().len(),
        1,
        "the per-Address record is not one of the harnesses' turn ends"
    );
}

/// The owner at a terminal and a caller in no flow are served as a flow
/// is: a Send from either is accepted as Unbound, a DeliverAll and an
/// ObserveSends answer alike.
#[test]
fn the_owner_and_an_unbound_caller_are_served_as_a_flow_is() {
    use crate::sending::IdentifiesSender;
    let fixture = NexusFixture::new();
    let recipient = at("servedRecipient");
    running(&fixture, &recipient);
    // The test process is the owner at a terminal: in no flow's pane.
    let owner = FlowStore::process_identity_for_pid(std::process::id()).unwrap();
    let shell = SpawnedProcess(
        std::process::Command::new("sleep")
            .arg("30")
            .spawn()
            .unwrap(),
    );
    let unbound = FlowStore::process_identity_for_pid(shell.0.id()).unwrap();
    for caller in [&owner, &unbound] {
        assert_eq!(fixture.nexus.sender_of(caller).unwrap(), SentBy::Unbound);
        let answer = fixture.nexus.send_request(
            SendRequest {
                faculty: recipient.clone(),
                sendable_message: super::sendable_message(Message::Soft(Request::Order(
                    "From a shell.".into(),
                ))),
            },
            Some(caller),
        );
        assert!(
            matches!(answer.response, Output::SendAccepted(_)),
            "{:?}",
            answer.response
        );
    }
    let entries = queued(&fixture, &recipient);
    assert_eq!(entries.len(), 2);
    assert!(entries.iter().all(|entry| entry.sent_by == SentBy::Unbound));
    assert_eq!(
        fixture.nexus.dispatch(Input::DeliverAll(recipient.clone())),
        fixture
            .nexus
            .dispatch_from(Input::DeliverAll(recipient.clone()), Origin::Unbound),
    );
    let Output::SendsObserved(observed) = fixture.nexus.dispatch(Input::ObserveSends(None)) else {
        panic!("every send is observed")
    };
    assert!(
        observed
            .faculty_delivery_snapshot_vector
            .iter()
            .filter(|snapshot| snapshot.message_sender == MessageSender::Unbound)
            .count()
            >= 2
    );
}

/// The Send of a Result, naming `request_id`, written to `written`.
pub(super) fn answer_to(written: &Faculty, request_id: &flow_ethos::RequestId) -> SendRequest {
    SendRequest {
        faculty: written.clone(),
        sendable_message: signal_flow::SendableMessage::Soft(signal_flow::SendableRequest::Result(
            signal_flow::SendableRequest_Result_Data {
                request_id: request_id.clone(),
                string: "Reviewed; green.".into(),
            },
        )),
    }
}

fn answer_targeted(
    written: &Faculty,
    request_id: &flow_ethos::RequestId,
) -> signal_flow::TargetedRequest {
    signal_flow::TargetedRequest {
        faculty: written.clone(),
        sendable_request: signal_flow::SendableRequest::Result(
            signal_flow::SendableRequest_Result_Data {
                request_id: request_id.clone(),
                string: "Reviewed; green.".into(),
            },
        ),
    }
}

/// A Result goes to the sender of the request it names, whatever Address
/// its Send writes: the Nexus routes it, and the Address named is given
/// nothing.
#[test]
fn a_result_goes_to_the_requests_sender_whatever_address_it_names() {
    let fixture = NexusFixture::new();
    let asker = at("routeAsker");
    let answerer = at("routeAnswerer");
    let elsewhere = at("routeElsewhere");
    for address in [&asker, &answerer, &elsewhere] {
        running(&fixture, address);
    }
    let question = admitted(
        &fixture,
        &answerer,
        SentBy::Sender(asker.clone()),
        Request::Question("Is the drain fix green?".into()),
    );
    delivered(&fixture, &answerer, &question);
    let answer = fixture
        .nexus
        .send_request(answer_to(&elsewhere, &question.request_id), None);
    assert!(
        matches!(answer.response, Output::SendAccepted(_) | Output::Sent(_)),
        "{:?}",
        answer.response
    );
    assert!(queued(&fixture, &elsewhere).is_empty());
    let routed = queued(&fixture, &asker);
    assert_eq!(routed.len(), 1);
    assert!(matches!(
        &routed[0].message,
        Message::Soft(Request::Result(flow_ethos::ResultPayload::Answered(result)))
            if result.request_id == question.request_id
    ));
}

/// A request is the permaflow's, not the flow's (vision:flow-nexus:0): a
/// Done to a Task whose sending flow was refreshed reaches the flow now at
/// the sender's Address, its successor.
#[test]
fn a_done_reaches_the_successor_of_the_flow_that_sent_the_task() {
    let fixture = NexusFixture::new();
    let asker = at("successorAsker");
    let answerer = at("successorAnswerer");
    running(&fixture, &asker);
    running(&fixture, &answerer);
    let predecessor = flow_ethos::FlowId(asker.fixture_word());
    let task = admitted(
        &fixture,
        &answerer,
        SentBy::Sender(asker.clone()),
        Request::Task("Review the fix.".into()),
    );
    delivered(&fixture, &answerer, &task);
    let successor = flow_ethos::FlowId("successorAskerNext".into());
    {
        use crate::store::{FlowRegistration, RegistersFlowIdentity};
        let mut node = fixture.node();
        node.flow_id = successor.clone();
        node.session_id = signal_flow::SessionId(successor.0.clone());
        assert!(matches!(
            fixture.nexus.store.register_flow(node),
            Ok(FlowRegistration::Registered(_))
        ));
    }
    fixture.nexus.store.seed_metaflow(Metaflow {
        faculty: asker.clone(),
        state: State::Awake(successor.clone()),
        past: flow_ethos::Past(vec![predecessor]),
        queue: flow_ethos::Queue(vec![]),
    });

    let done = fixture.nexus.send_request(
        SendRequest {
            faculty: asker.clone(),
            sendable_message: signal_flow::SendableMessage::Soft(
                signal_flow::SendableRequest::Done(signal_flow::SendableRequest_Done_Data {
                    request_id: task.request_id.clone(),
                    string: "Reviewed.".into(),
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
    let metaflow = fixture
        .nexus
        .store
        .metaflow(&asker)
        .expect("metaflow reads")
        .expect("metaflow held");
    assert_eq!(metaflow.state, State::Awake(successor));
    assert_eq!(metaflow.queue.0.len(), 1);
    assert!(matches!(
        &metaflow.queue.0[0].message,
        Message::Soft(Request::Done(flow_ethos::DonePayload::Answered(answered)))
            if answered.request_id == task.request_id
    ));
}

/// A SendSeveral admits each answer as a Send would: a Result goes to the
/// sender of the request it names, grouped with what is written to that
/// sender, and one naming a request whose sender is no faculty is refused
/// Unresolved alone, the rest of the batch admitted.
#[test]
fn send_several_refuses_an_unbound_answer_and_groups_by_effective_recipient() {
    use crate::sending::{AdmitsSeveralSends, MessageCaller};
    use signal_flow::{Reached, SendableRequest, Sending, VisibleRefusal};

    let fixture = NexusFixture::new();
    let asker = at("batchAsker");
    let answerer = at("batchAnswerer");
    let written = at("batchWritten");
    for address in [&asker, &answerer, &written] {
        running(&fixture, address);
    }
    let routed = admitted(
        &fixture,
        &answerer,
        SentBy::Sender(asker.clone()),
        Request::Question("Does this route?".into()),
    );
    delivered(&fixture, &answerer, &routed);
    let unbound = admitted(
        &fixture,
        &answerer,
        SentBy::Unbound,
        Request::Question("Does this stay?".into()),
    );
    delivered(&fixture, &answerer, &unbound);

    let batch = fixture
        .nexus
        .admit_several(
            vec![
                Sending::ToOne(answer_targeted(&written, &routed.request_id)),
                Sending::ToOne(answer_targeted(&written, &unbound.request_id)),
                Sending::ToOne(signal_flow::TargetedRequest {
                    faculty: asker.clone(),
                    sendable_request: SendableRequest::Notice("Same recipient".into()),
                }),
            ],
            MessageCaller::Process(None),
        )
        .expect("every target resolves");
    let reached = batch.reached.expect("all outcomes represented");
    let [
        Reached::Sent(first),
        Reached::Refused(VisibleRefusal::Unresolved),
        Reached::Sent(last),
    ] = reached.as_slice()
    else {
        panic!("wrong admissions: {reached:?}");
    };
    assert!(queued(&fixture, &answerer).is_empty());
    assert!(queued(&fixture, &written).is_empty());
    let queue = queued(&fixture, &asker);
    assert_eq!(queue.len(), 2);
    assert_eq!([first, last], [&queue[0].request_id, &queue[1].request_id]);
    assert_eq!(batch.completion.len(), 2);
    assert!(
        batch
            .completion
            .iter()
            .all(|entry| entry.pending.faculty == asker)
    );
}

/// An answer to a request whose sender is no faculty reaches no one: the
/// Send is refused Unresolved, and nothing is queued anywhere, for the
/// faculty it writes or for the request's recipient.
#[test]
fn an_answer_to_an_unbound_request_is_refused_unresolved() {
    let fixture = NexusFixture::new();
    let answerer = at("keptAnswerer");
    let elsewhere = at("keptElsewhere");
    asleep(&fixture, &answerer);
    running(&fixture, &elsewhere);
    let question = admitted(
        &fixture,
        &answerer,
        SentBy::Unbound,
        Request::Question("Which revision?".into()),
    );
    delivered(&fixture, &answerer, &question);
    assert_eq!(
        fixture
            .nexus
            .send_request(answer_to(&elsewhere, &question.request_id), None)
            .response,
        Output::SendRefused(signal_flow::VisibleRefusal::Unresolved)
    );
    assert!(queued(&fixture, &elsewhere).is_empty());
    assert!(queued(&fixture, &answerer).is_empty());
}

/// Remind keeps a reminder for the faculty it names and answers its id;
/// when its minutes lapse the faculty is sent MiddleAbrupt
/// `Reminder.{ id words }` from whoever asked, marked Wake so a sleeping
/// faculty is woken for it, and the reminder is retired, its id drawn
/// again.
#[test]
fn remind_sends_its_address_a_reminder_when_its_minutes_lapse() {
    use crate::reminding::RemindsCallers;
    use crate::store::scheduled_reminder::SchedulesReminders;
    let fixture = NexusFixture::new();
    let reminded = at("remindedSeat");
    let asker = at("remindAsker");
    asleep(&fixture, &reminded);
    asleep(&fixture, &asker);
    let Output::Reminded(request_id) = fixture.nexus.remind(
        signal_flow::Remind_Data {
            faculty: reminded.clone(),
            minutes: flow_ethos::Minutes(30),
            string: "Check the gate.".into(),
        },
        SentBy::Sender(asker.clone()),
    ) else {
        panic!("a reminder is kept")
    };
    assert!(queued(&fixture, &reminded).is_empty(), "not yet due");
    assert!(
        fixture
            .nexus
            .store
            .scheduled_reminder(&request_id)
            .unwrap()
            .is_some(),
        "the reminder is kept"
    );
    // Its minutes lapse.
    fixture
        .nexus
        .store
        .rewind_scheduled_reminder(&request_id, 0)
        .unwrap();
    fixture.nexus.send_due_reminders();
    let sent = queued(&fixture, &reminded);
    assert!(
        sent.iter()
            .any(|entry| entry.sent_by == SentBy::Sender(asker.clone())
                && entry.delivery == flow_ethos::Delivery::Wake
                && entry.message
                    == Message::MiddleAbrupt(Request::Reminder(flow_ethos::Reminder_Data {
                        request_id: request_id.clone(),
                        string: "Check the gate.".into(),
                    }))),
        "{sent:?}"
    );
    assert_eq!(
        fixture.nexus.store.scheduled_reminder(&request_id).unwrap(),
        None
    );
    assert_eq!(
        fixture.nexus.store.request_binding(&request_id).unwrap(),
        None,
        "the reminder's id is drawn again"
    );
}

/// Remind's Minutes is above zero and its deadline inside the clock, and a
/// faculty Flow holds no metaflow for is refused; a refused Remind keeps
/// nothing.
#[test]
fn remind_refuses_minutes_out_of_rule_and_an_unknown_faculty() {
    use crate::store::scheduled_reminder::SchedulesReminders;
    let fixture = NexusFixture::new();
    let reminded = at("refusedReminder");
    asleep(&fixture, &reminded);
    let remind = |minutes: i64, address: &Faculty| signal_flow::Remind_Data {
        faculty: address.clone(),
        minutes: flow_ethos::Minutes(minutes),
        string: "Later.".into(),
    };
    for (minutes, refusal) in [
        (0, signal_flow::MinutesRefusal::Zero),
        (-1, signal_flow::MinutesRefusal::Negative),
        (i64::MAX, signal_flow::MinutesRefusal::Unreachable),
    ] {
        assert_eq!(
            fixture
                .nexus
                .remind(remind(minutes, &reminded), SentBy::Unbound),
            Output::Refused(signal_flow::Refusal::MinutesRefused(refusal)),
            "{minutes} minutes"
        );
    }
    assert_eq!(
        fixture
            .nexus
            .remind(remind(5, &at("noSuchSeat")), SentBy::Unbound),
        Output::Refused(signal_flow::Refusal::Unknown(
            signal_flow::Unknown_Data::Faculty(at("noSuchSeat"))
        ))
    );
    assert!(queued(&fixture, &reminded).is_empty());
    assert_eq!(
        fixture.nexus.store.next_scheduled_reminder_due(0).unwrap(),
        None,
        "no reminder is kept"
    );
}
