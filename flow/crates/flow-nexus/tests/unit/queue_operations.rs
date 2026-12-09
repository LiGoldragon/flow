//! The operations that end, empty, force and read a request, a reminder or
//! a queue (Cancel, Silence, Clear, ClearAll, Push, Queues, Hot), and the
//! answers every caller gets alike: the owner at a terminal and a caller in
//! no flow are served as a flow is.

use super::waking::SpawnedProcess;
use super::{ControlsHerdrSnapshot, NexusFixture};
use crate::Dispatches;
use crate::queue_operations::OperatesOnRequestsAndQueues;
use crate::sending::SendsRequests;
use crate::store::delivery_record_key::KeysDeliveryRecord;
use crate::store::logical_delivery::{MintsRequestIds, RecordsLogicalDeliveries};
use crate::store::metaflow::{SeedsMetaflow, SleepsMetaflows};
use crate::store::reminder::RecordsReminders;
use crate::store::turn_end::RecordsTurnEnds;
use crate::store::{FlowStore, ReadsFlowMemory};
use flow_ethos::Metaflow;
use flow_ethos::State;
use signal_flow::{
    Address, Aspect, DeliveredMessage, DeliveredRequest, DeliveryState, HarnessKind, Input,
    Message, Model, NativeReceipt, Origin, Output, PrivateSendResponse, Request, RequestRejection,
    SendAcceptance, SendRequest, SentBy, TurnEnd, VisibleNativeInput, VisibleSender,
};

pub(super) fn at(topic: &str) -> Address {
    Address {
        aspect: Aspect::Mind,
        topic: flow_ethos::Topic(topic.into()),
        model: Model::Sol,
    }
}

pub(super) fn asleep(fixture: &NexusFixture, address: &Address) {
    fixture.nexus.store.seed_metaflow(Metaflow {
        address: address.clone(),
        state: State::Asleep,
        past: flow_ethos::Past(vec![]),
        queue: flow_ethos::Queue(vec![]),
    });
}

fn awake_as(fixture: &NexusFixture, address: &Address, flow_id: &flow_ethos::FlowId) {
    fixture.nexus.store.seed_metaflow(Metaflow {
        address: address.clone(),
        state: State::Awake(flow_id.clone()),
        past: flow_ethos::Past(vec![]),
        queue: flow_ethos::Queue(vec![]),
    });
}

// The queue's receiving state has a confirmed Flow row; test deliveries
// remain queued until a simulated native receipt explicitly takes them.
pub(super) fn running(fixture: &NexusFixture, address: &Address) {
    use crate::store::{FlowRegistration, RegistersFlowIdentity};
    let mut node = fixture.node();
    node.flow_id = flow_ethos::FlowId(address.topic.0.clone());
    node.session_id = signal_flow::SessionId(address.topic.0.clone());
    let id = node.flow_id.clone();
    assert!(matches!(
        fixture.nexus.store.register_flow(node),
        Ok(FlowRegistration::Registered(_))
    ));
    awake_as(fixture, address, &id);
}

fn origin_of(flow_id: flow_ethos::FlowId) -> Origin {
    Origin::Flow(signal_flow::FlowOrigin {
        flow_id,
        session_id: signal_flow::SessionId("queue-operations-session".into()),
    })
}

/// Admits `request` for `recipient` from `sender`, queued.
pub(super) fn admitted(
    fixture: &NexusFixture,
    recipient: &Address,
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
pub(super) fn delivered(fixture: &NexusFixture, recipient: &Address, accepted: &SendAcceptance) {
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

fn queued(fixture: &NexusFixture, address: &Address) -> Vec<flow_ethos::QueueEntry> {
    fixture
        .nexus
        .store
        .metaflow(address)
        .expect("metaflow reads")
        .expect("metaflow held")
        .queue
        .0
}

fn notices(fixture: &NexusFixture, address: &Address) -> Vec<String> {
    queued(fixture, address)
        .into_iter()
        .filter_map(|entry| match entry.message {
            Message::Soft(Request::Notice(text)) if entry.sent_by == SentBy::Flow => Some(text),
            _ => None,
        })
        .collect()
}

/// Cancel archives a delivered Question and tells no flow: the answer
/// Cancelled is the whole of what its caller is told (vision:flow-nexus:0).
/// A second Cancel names no request.
#[test]
fn cancel_closes_a_delivered_question_and_tells_no_flow() {
    let fixture = NexusFixture::new();
    let sender = at("cancelSender");
    let recipient = at("cancelRecipient");
    asleep(&fixture, &sender);
    asleep(&fixture, &recipient);
    let order = admitted(
        &fixture,
        &recipient,
        SentBy::Sender(sender.clone()),
        Request::Question("Review the drain fix.".into()),
    );
    delivered(&fixture, &recipient, &order);

    assert_eq!(
        fixture
            .nexus
            .dispatch(Input::Cancel(order.request_id.clone())),
        Output::Cancelled(order.request_id.clone())
    );
    assert_eq!(
        fixture
            .nexus
            .store
            .request_binding(&order.request_id)
            .unwrap(),
        None,
        "the request's id is closed"
    );
    assert!(notices(&fixture, &sender).is_empty());
    assert!(notices(&fixture, &recipient).is_empty());
    assert_eq!(
        fixture
            .nexus
            .dispatch(Input::Cancel(order.request_id.clone())),
        Output::CancelRejected(RequestRejection::UnknownRequest)
    );
}

/// The cancelling sender has Cancelled as its answer, and the recipient
/// the request reached is told nothing.
#[test]
fn cancel_by_the_sender_only_replies_to_the_call() {
    let fixture = NexusFixture::new();
    let sender = at("selfCancelSender");
    let recipient = at("selfCancelRecipient");
    let caller_flow = flow_ethos::FlowId("selfCancelFlow".into());
    awake_as(&fixture, &sender, &caller_flow);
    asleep(&fixture, &recipient);
    let order = admitted(
        &fixture,
        &recipient,
        SentBy::Sender(sender.clone()),
        Request::Question("Review the drain fix.".into()),
    );
    delivered(&fixture, &recipient, &order);

    assert_eq!(
        fixture.nexus.dispatch_from(
            Input::Cancel(order.request_id.clone()),
            origin_of(caller_flow),
        ),
        Output::Cancelled(order.request_id.clone())
    );
    assert!(notices(&fixture, &sender).is_empty());
    assert!(notices(&fixture, &recipient).is_empty());
}

/// The receiver gets the typed reply when it cancels its own request.
#[test]
fn cancel_by_the_receiver_only_replies_to_the_call() {
    let fixture = NexusFixture::new();
    let sender = at("cancelRecipientSender");
    let recipient = at("cancelRecipientSelf");
    let caller_flow = flow_ethos::FlowId("cancelRecipientFlow".into());
    asleep(&fixture, &sender);
    awake_as(&fixture, &recipient, &caller_flow);
    let order = admitted(
        &fixture,
        &recipient,
        SentBy::Sender(sender.clone()),
        Request::Question("Review the drain fix.".into()),
    );
    delivered(&fixture, &recipient, &order);

    assert_eq!(
        fixture.nexus.dispatch_from(
            Input::Cancel(order.request_id.clone()),
            origin_of(caller_flow),
        ),
        Output::Cancelled(order.request_id.clone())
    );
    assert!(notices(&fixture, &sender).is_empty());
    assert!(notices(&fixture, &recipient).is_empty());
}

/// A third party gets the reply; neither the sender nor the receiver is
/// told.
#[test]
fn cancel_by_a_third_flow_only_replies_to_the_call() {
    let fixture = NexusFixture::new();
    let sender = at("thirdCancelSender");
    let recipient = at("thirdCancelRecipient");
    let caller = at("thirdCancelCaller");
    let caller_flow = flow_ethos::FlowId("thirdCancelFlow".into());
    asleep(&fixture, &sender);
    asleep(&fixture, &recipient);
    awake_as(&fixture, &caller, &caller_flow);
    let order = admitted(
        &fixture,
        &recipient,
        SentBy::Sender(sender.clone()),
        Request::Question("Review the drain fix.".into()),
    );
    delivered(&fixture, &recipient, &order);

    assert_eq!(
        fixture.nexus.dispatch_from(
            Input::Cancel(order.request_id.clone()),
            origin_of(caller_flow),
        ),
        Output::Cancelled(order.request_id.clone())
    );
    assert!(notices(&fixture, &sender).is_empty());
    assert!(notices(&fixture, &caller).is_empty());
    assert!(notices(&fixture, &recipient).is_empty());
}

/// A flow that cancels the reminder it asked for is told nothing beyond
/// its answer Cancelled.
#[test]
fn cancel_does_not_notice_the_asker_flow_of_its_own_reminder() {
    use crate::store::scheduled_reminder::SchedulesReminders;
    let fixture = NexusFixture::new();
    let reminded = at("ownReminderSeat");
    let asker = at("ownReminderAsker");
    let caller_flow = flow_ethos::FlowId("ownReminderFlow".into());
    asleep(&fixture, &reminded);
    awake_as(&fixture, &asker, &caller_flow);
    let Output::Reminded(request_id) = fixture.nexus.remind(
        signal_flow::Remind_Data {
            address: reminded.clone(),
            minutes: flow_ethos::Minutes(5),
            string: "Later.".into(),
        },
        SentBy::Sender(asker.clone()),
    ) else {
        panic!("a reminder is kept")
    };

    assert_eq!(
        fixture
            .nexus
            .dispatch_from(Input::Cancel(request_id.clone()), origin_of(caller_flow)),
        Output::Cancelled(request_id.clone())
    );
    assert_eq!(
        fixture.nexus.store.scheduled_reminder(&request_id).unwrap(),
        None
    );
    assert!(notices(&fixture, &asker).is_empty());
    assert!(queued(&fixture, &reminded).is_empty());
}

/// A Notice takes no answer and is finished once it reaches its recipient,
/// delivered or uncertain: Cancel and CloseRequest naming it are refused
/// Closed, neither end is told, and its id stays as it was.
#[test]
fn a_notice_that_reached_its_recipient_is_closed_to_cancel_and_close_request() {
    let fixture = NexusFixture::new();
    let sender = at("noticeSender");
    let recipient = at("noticeRecipient");
    asleep(&fixture, &sender);
    asleep(&fixture, &recipient);
    let delivered_notice = admitted(
        &fixture,
        &recipient,
        SentBy::Sender(sender.clone()),
        Request::Notice("The revision is ready.".into()),
    );
    delivered(&fixture, &recipient, &delivered_notice);
    let uncertain_notice = admitted(
        &fixture,
        &recipient,
        SentBy::Sender(sender.clone()),
        Request::Notice("The gate is open.".into()),
    );
    fixture
        .nexus
        .store
        .transition_logical_delivery(&uncertain_notice.delivery_id, DeliveryState::Uncertain)
        .expect("the Notice is placed without its receipt");
    let recipient_queue = queued(&fixture, &recipient);

    for notice in [&delivered_notice, &uncertain_notice] {
        let binding = fixture
            .nexus
            .store
            .request_binding(&notice.request_id)
            .unwrap();
        assert_eq!(
            fixture
                .nexus
                .dispatch(Input::Cancel(notice.request_id.clone())),
            Output::CancelRejected(RequestRejection::Closed)
        );
        assert_eq!(
            fixture
                .nexus
                .dispatch(Input::CloseRequest(notice.request_id.clone())),
            Output::CloseRequestRejected(RequestRejection::Closed)
        );
        assert_eq!(
            fixture
                .nexus
                .store
                .request_binding(&notice.request_id)
                .unwrap(),
            binding
        );
        assert_eq!(
            closed_record(&fixture, &notice.delivery_id, &notice.request_id),
            None
        );
    }
    assert!(queued(&fixture, &sender).is_empty());
    assert_eq!(queued(&fixture, &recipient), recipient_queue);
}

/// Delivers `request`, which takes no answer, from one flow to another
/// and checks it finished: Cancel and CloseRequest naming it are refused
/// Closed, neither end is told, and its id and its queue stay as they were.
fn assert_closed_to_cancel_and_close_request_once_delivered(request: Request) {
    let fixture = NexusFixture::new();
    let sender = at("noAnswerSender");
    let recipient = at("noAnswerRecipient");
    asleep(&fixture, &sender);
    asleep(&fixture, &recipient);
    let reached = admitted(
        &fixture,
        &recipient,
        SentBy::Sender(sender.clone()),
        request,
    );
    delivered(&fixture, &recipient, &reached);
    let binding = fixture
        .nexus
        .store
        .request_binding(&reached.request_id)
        .unwrap();

    assert_eq!(
        fixture
            .nexus
            .dispatch(Input::Cancel(reached.request_id.clone())),
        Output::CancelRejected(RequestRejection::Closed)
    );
    assert_eq!(
        fixture
            .nexus
            .dispatch(Input::CloseRequest(reached.request_id.clone())),
        Output::CloseRequestRejected(RequestRejection::Closed)
    );
    assert_eq!(
        fixture
            .nexus
            .store
            .request_binding(&reached.request_id)
            .unwrap(),
        binding
    );
    assert_eq!(
        closed_record(&fixture, &reached.delivery_id, &reached.request_id),
        None
    );
    assert!(queued(&fixture, &sender).is_empty());
    assert!(queued(&fixture, &recipient).is_empty());
}

/// An Order takes no answer: delivered, it is finished, as a Notice is.
#[test]
fn an_order_that_reached_its_recipient_is_closed_to_cancel_and_close_request() {
    assert_closed_to_cancel_and_close_request_once_delivered(Request::Order(
        "Review the drain fix.".into(),
    ));
}

/// A Living takes no answer: delivered, it is finished, as a Notice is.
#[test]
fn a_living_that_reached_its_recipient_is_closed_to_cancel_and_close_request() {
    assert_closed_to_cancel_and_close_request_once_delivered(Request::Living(
        flow_ethos::Living_Data {
            context: flow_ethos::Context("the drain".into()),
            verbatim: flow_ethos::Verbatim("Fix it today.".into()),
        },
    ));
}

/// A Result, a Done and a Reminder take no answer either: of every kind,
/// only a Question and a Task do, at every priority.
#[test]
fn only_a_question_and_a_task_take_an_answer() {
    use crate::store::logical_delivery::TakesAnswer;
    let answered = [
        Request::Question("Which revision?".into()),
        Request::Task(flow_ethos::AnswerableTask {
            minutes: flow_ethos::Minutes(30),
            string: "Land the line.".into(),
        }),
    ];
    let unanswered = [
        Request::Order("Review the drain fix.".into()),
        Request::Living(flow_ethos::Living_Data {
            context: flow_ethos::Context("the drain".into()),
            verbatim: flow_ethos::Verbatim("Fix it today.".into()),
        }),
        Request::Result(flow_ethos::ResultPayload::Historical("result".into())),
        Request::Notice("The revision is ready.".into()),
        Request::Done(flow_ethos::DonePayload::Historical(
            flow_ethos::Historical_Data {
                delivery_id: flow_ethos::DeliveryId(101),
                string: "done".into(),
            },
        )),
        Request::Reminder(flow_ethos::Reminder_Data {
            request_id: flow_ethos::RequestId("rmnd".into()),
            string: "reminder".into(),
        }),
    ];
    for request in answered {
        assert!(Message::HardAbrupt(request.clone()).takes_answer());
        assert!(Message::MiddleAbrupt(request.clone()).takes_answer());
        assert!(Message::Soft(request).takes_answer());
    }
    for request in unanswered {
        assert!(!Message::HardAbrupt(request.clone()).takes_answer());
        assert!(!Message::MiddleAbrupt(request.clone()).takes_answer());
        assert!(!Message::Soft(request).takes_answer());
    }
}

/// A Notice still queued never reached its recipient: Cancel takes it out
/// of its queue without prompting anyone.
#[test]
fn cancel_withdraws_a_queued_notice_silently() {
    let fixture = NexusFixture::new();
    let sender = at("queuedNoticeSender");
    let recipient = at("queuedNoticeRecipient");
    asleep(&fixture, &sender);
    asleep(&fixture, &recipient);
    let notice = admitted(
        &fixture,
        &recipient,
        SentBy::Sender(sender.clone()),
        Request::Notice("The revision is ready.".into()),
    );

    assert_eq!(
        fixture
            .nexus
            .dispatch(Input::Cancel(notice.request_id.clone())),
        Output::Cancelled(notice.request_id.clone())
    );
    assert!(queued(&fixture, &recipient).is_empty());
    assert!(notices(&fixture, &sender).is_empty());
}

/// A Task still queued is cancelled: it leaves its queue, its reminder goes
/// with it, and neither party receives a prompt.
#[test]
fn cancel_takes_a_queued_task_out_with_its_reminder() {
    let fixture = NexusFixture::new();
    let sender = at("taskSender");
    let recipient = at("taskRecipient");
    asleep(&fixture, &sender);
    asleep(&fixture, &recipient);
    let task = admitted(
        &fixture,
        &recipient,
        SentBy::Sender(sender.clone()),
        Request::Task(flow_ethos::AnswerableTask {
            minutes: flow_ethos::Minutes(30),
            string: "Land the line.".into(),
        }),
    );
    assert!(
        fixture
            .nexus
            .store
            .reminder(&task.delivery_id.record_key())
            .unwrap()
            .is_some()
    );
    assert_eq!(
        fixture.nexus.cancel(&task.request_id, &Origin::Unbound),
        Output::Cancelled(task.request_id.clone())
    );
    assert!(queued(&fixture, &recipient).is_empty(), "it left the queue");
    assert_eq!(
        fixture
            .nexus
            .store
            .reminder(&task.delivery_id.record_key())
            .unwrap(),
        None,
        "its reminder went with it"
    );
    assert!(notices(&fixture, &sender).is_empty());
    assert!(notices(&fixture, &recipient).is_empty());
}

/// A Task handed over Uncertain is cancelled, and no flow is told.
#[test]
fn cancel_of_an_uncertain_task_tells_no_flow() {
    let fixture = NexusFixture::new();
    let sender = at("uncertainCancelSender");
    let recipient = at("uncertainCancelRecipient");
    let flow = flow_ethos::FlowId("uncertainCancelSeat".into());
    asleep(&fixture, &sender);
    awake_as(&fixture, &recipient, &flow);
    let task = admitted(
        &fixture,
        &recipient,
        SentBy::Sender(sender.clone()),
        Request::Task(flow_ethos::AnswerableTask {
            minutes: flow_ethos::Minutes(30),
            string: "Read this.".into(),
        }),
    );
    let store = &fixture.nexus.store;
    let handed = queued(&fixture, &recipient);
    assert!(
        store
            .record_hand_over(&recipient, &flow.0, &handed, DeliveryState::Uncertain)
            .unwrap()
    );
    assert_eq!(
        fixture.nexus.cancel(&task.request_id, &Origin::Unbound),
        Output::Cancelled(task.request_id.clone())
    );
    assert!(queued(&fixture, &sender).is_empty());
    assert!(notices(&fixture, &recipient).is_empty());
    assert!(fixture.typed().is_none());
    assert!(store.request_binding(&task.request_id).unwrap().is_none());
}

#[test]
fn cancel_of_abandoned_work_is_silent() {
    let fixture = NexusFixture::new();
    let sender = at("abandonedCancelSender");
    let recipient = at("abandonedCancelRecipient");
    asleep(&fixture, &sender);
    asleep(&fixture, &recipient);
    let work = admitted(
        &fixture,
        &recipient,
        SentBy::Sender(sender.clone()),
        Request::Question("Check the gate.".into()),
    );
    let store = &fixture.nexus.store;
    let entry = queued(&fixture, &recipient).remove(0);
    assert!(store.remove_oldest_queued(&recipient, &entry).unwrap());
    store
        .transition_logical_delivery(&work.delivery_id, DeliveryState::Abandoned)
        .unwrap();
    assert_eq!(
        fixture.nexus.cancel(&work.request_id, &Origin::Unbound),
        Output::Cancelled(work.request_id.clone())
    );
    assert!(queued(&fixture, &sender).is_empty());
    assert!(queued(&fixture, &recipient).is_empty());
    assert!(store.request_binding(&work.request_id).unwrap().is_none());
}

/// Silence stops a Task's reminders and leaves the Task open; a Silence of
/// an Order is no Task's, and an id no request holds is unknown.
#[test]
fn silence_stops_a_tasks_reminders_and_leaves_it_open() {
    let fixture = NexusFixture::new();
    let sender = at("silenceSender");
    let recipient = at("silenceRecipient");
    asleep(&fixture, &sender);
    asleep(&fixture, &recipient);
    let task = admitted(
        &fixture,
        &recipient,
        SentBy::Sender(sender.clone()),
        Request::Task(flow_ethos::AnswerableTask {
            minutes: flow_ethos::Minutes(30),
            string: "Watch the gate.".into(),
        }),
    );
    let order = admitted(
        &fixture,
        &recipient,
        SentBy::Sender(sender),
        Request::Order("Read it.".into()),
    );
    assert_eq!(
        fixture
            .nexus
            .dispatch(Input::Silence(task.request_id.clone())),
        Output::Silenced(task.request_id.clone())
    );
    assert_eq!(
        fixture
            .nexus
            .store
            .reminder(&task.delivery_id.record_key())
            .unwrap(),
        None
    );
    assert!(
        fixture
            .nexus
            .store
            .request_binding(&task.request_id)
            .unwrap()
            .is_some(),
        "the Task stays open"
    );
    assert_eq!(
        fixture.nexus.dispatch(Input::Silence(order.request_id)),
        Output::SilenceRejected(RequestRejection::NotTask)
    );
    assert_eq!(
        fixture
            .nexus
            .dispatch(Input::Silence(flow_ethos::RequestId("none".into()))),
        Output::SilenceRejected(RequestRejection::UnknownRequest)
    );
}

/// Clear empties one queue and answers the ids that left; ClearAll empties
/// every queue; Queues reads what is queued, each request with its id, its
/// sender and its priority, as it would land in the prompt.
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

    let Output::QueuesAtAddresses(held) = fixture.nexus.dispatch(Input::Queues) else {
        panic!("Queues reads")
    };
    let first_queue = held
        .iter()
        .find(|queue| queue.address == first)
        .expect("the first queue holds something");
    assert_eq!(
        first_queue.visible_native_input_vector,
        vec![
            VisibleNativeInput {
                visible_sender: VisibleSender::Unbound,
                delivered_message: DeliveredMessage::Soft(DeliveredRequest::Order(
                    signal_flow::DeliveredRequest_Order_Data {
                        request_id: a.request_id.clone(),
                        string: "a".into(),
                    }
                )),
            },
            VisibleNativeInput {
                visible_sender: VisibleSender::Sender(at("clearAsker")),
                delivered_message: DeliveredMessage::Soft(DeliveredRequest::Order(
                    signal_flow::DeliveredRequest_Order_Data {
                        request_id: b.request_id.clone(),
                        string: "b".into(),
                    }
                )),
            },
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
        Output::QueuesAtAddresses(vec![])
    );
    assert_eq!(
        fixture.nexus.dispatch(Input::Clear(at("neverHeld"))),
        Output::Refused(signal_flow::Refusal::Unknown(
            signal_flow::Unknown_Data::Address(at("neverHeld"))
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
    let push = |address: &Address, priority| {
        fixture.nexus.dispatch(Input::Push(signal_flow::Push_Data {
            address: address.clone(),
            priority,
        }))
    };
    assert_eq!(
        push(&at("neverHeld"), signal_flow::Priority::HardAbrupt),
        Output::Refused(signal_flow::Refusal::Unknown(
            signal_flow::Unknown_Data::Address(at("neverHeld"))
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
            address: seat.clone(),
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
            address: seat.clone(),
            harness_kind: HarnessKind::Claude,
            flow_id: flow_ethos::FlowId(CLAUDE_SEAT.into()),
            observed_at: signal_flow::ObservedAt(i64::try_from(now).unwrap() - 600),
        })
        .unwrap();
    assert_eq!(
        fixture.nexus.dispatch(Input::Hot),
        Output::Hot(vec![signal_flow::Warmth {
            address: seat,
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
/// ObserveSends answer alike. An unbound Question owes a Result; an Order
/// does not, even after delivery.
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
                address: recipient.clone(),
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
    let Output::SendsObservedAtAddresses(observed) =
        fixture.nexus.dispatch(Input::ObserveSends(None))
    else {
        panic!("every send is observed")
    };
    assert!(
        observed
            .visible_delivery_snapshot_vector
            .iter()
            .filter(|snapshot| snapshot.visible_sender == signal_flow::VisibleSender::Unbound)
            .count()
            >= 2
    );

    // A delivered unbound Order takes no Result. An unbound Question
    // resolves for the kept-answer path, whoever answers.
    assert!(matches!(
        fixture.nexus.clear(&recipient),
        Output::Cleared(cleared) if cleared.len() == 2
    ));
    let order = admitted(
        &fixture,
        &recipient,
        SentBy::Unbound,
        Request::Order("Answer anyone.".into()),
    );
    delivered(&fixture, &recipient, &order);
    assert!(matches!(
        fixture
            .nexus
            .store
            .resolve_sendable_message(signal_flow::SendableMessage::Soft(
                signal_flow::SendableRequest::Result(signal_flow::SendableRequest_Result_Data {
                    request_id: order.request_id.clone(),
                    string: "no answer owed".into(),
                },)
            ),),
        Ok(Err(signal_flow::Refusal::WrongAnswer(
            signal_flow::Refusal_WrongAnswer_Data {
                request_kind: signal_flow::RequestKind::Order,
                ..
            }
        ))),
    ));
    let question = admitted(
        &fixture,
        &recipient,
        SentBy::Unbound,
        Request::Question("Answer the unbound question.".into()),
    );
    delivered(&fixture, &recipient, &question);
    assert!(matches!(
        fixture
            .nexus
            .store
            .resolve_sendable_message(signal_flow::SendableMessage::Soft(
                signal_flow::SendableRequest::Result(signal_flow::SendableRequest_Result_Data {
                    request_id: question.request_id.clone(),
                    string: "done".into(),
                },)
            ),),
        Ok(Ok(Message::Soft(Request::Result(_))))
    ));
}

/// The Send of a Result, naming `request_id`, written to `written`.
pub(super) fn answer_to(written: &Address, request_id: &flow_ethos::RequestId) -> SendRequest {
    SendRequest {
        address: written.clone(),
        sendable_message: signal_flow::SendableMessage::Soft(signal_flow::SendableRequest::Result(
            signal_flow::SendableRequest_Result_Data {
                request_id: request_id.clone(),
                string: "Reviewed; green.".into(),
            },
        )),
    }
}

fn answer_targeted(
    written: &Address,
    request_id: &flow_ethos::RequestId,
) -> signal_flow::TargetedRequest {
    signal_flow::TargetedRequest {
        target: signal_flow::Target::Addressed(written.clone()),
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
    assert_eq!(
        fixture
            .nexus
            .dispatch(Input::Answer(question.request_id.clone())),
        Output::AnswerRejected(signal_flow::AnswerRejection::Routed)
    );
}

/// A Result or Done naming a delivered request it does not answer is
/// refused WrongAnswer with that request's kind: an Order takes no answer,
/// a Task takes a Done and a Question a Result. The request stays open.
#[test]
fn an_answer_to_the_wrong_kind_of_request_is_refused_naming_its_kind() {
    use signal_flow::{RequestKind, SendableRequest, VisibleRefusal};
    let fixture = NexusFixture::new();
    let asker = at("wrongAnswerAsker");
    let answerer = at("wrongAnswerAnswerer");
    running(&fixture, &asker);
    running(&fixture, &answerer);
    let order = admitted(
        &fixture,
        &answerer,
        SentBy::Sender(asker.clone()),
        Request::Order("Stop the deploy.".into()),
    );
    delivered(&fixture, &answerer, &order);
    let task = admitted(
        &fixture,
        &answerer,
        SentBy::Sender(asker.clone()),
        Request::Task(flow_ethos::AnswerableTask {
            minutes: flow_ethos::Minutes(30),
            string: "Review the fix.".into(),
        }),
    );
    delivered(&fixture, &answerer, &task);
    let question = admitted(
        &fixture,
        &answerer,
        SentBy::Sender(asker.clone()),
        Request::Question("Is it green?".into()),
    );
    delivered(&fixture, &answerer, &question);
    let send = |request: SendableRequest| {
        fixture
            .nexus
            .send_request(
                SendRequest {
                    address: asker.clone(),
                    sendable_message: signal_flow::SendableMessage::Soft(request),
                },
                None,
            )
            .response
    };
    let wrong = |request_id: &flow_ethos::RequestId, request_kind: RequestKind| {
        Output::SendRefused(VisibleRefusal::WrongAnswer(
            signal_flow::VisibleRefusal_WrongAnswer_Data {
                request_id: request_id.clone(),
                request_kind,
            },
        ))
    };
    let result = |request_id: &flow_ethos::RequestId| {
        SendableRequest::Result(signal_flow::SendableRequest_Result_Data {
            request_id: request_id.clone(),
            string: "Done.".into(),
        })
    };
    let done = |request_id: &flow_ethos::RequestId| {
        SendableRequest::Done(signal_flow::SendableRequest_Done_Data {
            request_id: request_id.clone(),
            string: "Done.".into(),
        })
    };

    assert_eq!(
        send(result(&order.request_id)),
        wrong(&order.request_id, RequestKind::Order)
    );
    assert_eq!(
        send(done(&order.request_id)),
        wrong(&order.request_id, RequestKind::Order)
    );
    assert_eq!(
        send(result(&task.request_id)),
        wrong(&task.request_id, RequestKind::Task)
    );
    assert_eq!(
        send(done(&question.request_id)),
        wrong(&question.request_id, RequestKind::Question)
    );
    assert!(matches!(
        send(done(&task.request_id)),
        Output::SendAccepted(_) | Output::Sent(_)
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
    let predecessor = flow_ethos::FlowId(asker.topic.0.clone());
    let task = admitted(
        &fixture,
        &answerer,
        SentBy::Sender(asker.clone()),
        Request::Task(flow_ethos::AnswerableTask {
            minutes: flow_ethos::Minutes(30),
            string: "Review the fix.".into(),
        }),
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
        address: asker.clone(),
        state: State::Awake(successor.clone()),
        past: flow_ethos::Past(vec![predecessor]),
        queue: flow_ethos::Queue(vec![]),
    });

    let done = fixture.nexus.send_request(
        SendRequest {
            address: asker.clone(),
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

#[test]
fn send_several_retains_a_kept_answer_and_groups_by_effective_recipient() {
    use crate::sending::{AdmitsSeveralSends, MessageCaller};
    use signal_flow::{Reached, SendableRequest, Sending};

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
    let kept = admitted(
        &fixture,
        &answerer,
        SentBy::Unbound,
        Request::Question("Does this stay?".into()),
    );
    delivered(&fixture, &answerer, &kept);

    let batch = fixture
        .nexus
        .admit_several(
            vec![
                Sending::ToOne(answer_targeted(&written, &routed.request_id)),
                Sending::ToOne(answer_targeted(&written, &kept.request_id)),
                Sending::ToOne(signal_flow::TargetedRequest {
                    target: signal_flow::Target::Addressed(asker.clone()),
                    sendable_request: SendableRequest::Notice("Same recipient".into()),
                }),
            ],
            MessageCaller::Process(None),
        )
        .expect("every target resolves");
    let reached = batch.reached.expect("all outcomes represented");
    let [
        Reached::Sent(first),
        Reached::Sent(stayed),
        Reached::Sent(last),
    ] = reached.as_slice()
    else {
        panic!("wrong admissions: {reached:?}");
    };
    assert_eq!(stayed, &kept.request_id);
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
            .all(|entry| entry.pending.address == asker)
    );
    assert!(matches!(
        fixture.nexus.dispatch(Input::Answer(kept.request_id)),
        Output::Answered(_)
    ));
}

/// A request whose sender is no Address keeps its answer: the Send is
/// answered Sent with the request's id, nothing is queued anywhere, the
/// request is closed, and Answer reads the answer with its sender;
/// priority. Before it, Answer says the request is open; an id no request
/// holds is unknown.
#[test]
fn an_answer_to_an_unbound_request_is_kept_and_read_by_answer() {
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
            .dispatch(Input::Answer(question.request_id.clone())),
        Output::AnswerRejected(signal_flow::AnswerRejection::Open)
    );
    let answer = fixture
        .nexus
        .send_request(answer_to(&elsewhere, &question.request_id), None);
    assert_eq!(
        answer.response,
        Output::Sent(signal_flow::VisibleSendReceipt(question.request_id.clone()))
    );
    assert!(queued(&fixture, &elsewhere).is_empty());
    assert!(queued(&fixture, &answerer).is_empty());
    assert_eq!(
        fixture
            .nexus
            .dispatch(Input::Answer(question.request_id.clone())),
        Output::Answered(signal_flow::Reading::Result(
            signal_flow::Reading_Result_Data {
                message_sender: flow_ethos::MessageSender::Unbound,
                request_id: question.request_id.clone(),
                string: "Reviewed; green.".into(),
            }
        ))
    );
    // The request is closed: a second answer resolves nothing.
    assert_eq!(
        fixture
            .nexus
            .send_request(answer_to(&elsewhere, &question.request_id), None)
            .response,
        Output::SendRefused(signal_flow::VisibleRefusal::Unresolved)
    );
    assert_eq!(
        fixture
            .nexus
            .dispatch(Input::Answer(flow_ethos::RequestId("zzzz".into()))),
        Output::AnswerRejected(signal_flow::AnswerRejection::UnknownRequest)
    );
}

/// Remind keeps a reminder for the Address it names and answers its id;
/// when its minutes lapse the Address is sent MiddleAbrupt
/// `Reminder.{ id words }` from whoever asked, marked Wake so a sleeping
/// Address is woken for it, and its request closes.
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
            address: reminded.clone(),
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
        fixture.nexus.dispatch(Input::Cancel(request_id)),
        Output::CancelRejected(RequestRejection::Closed)
    );
}

/// A reminder is a request like any other: Cancel ends it before it is
/// sent, and its asker is told. Its Minutes meets a Task's rule, and an
/// Address Flow holds no metaflow for is refused.
#[test]
fn cancel_ends_a_reminder_and_remind_refuses_what_a_task_refuses() {
    use crate::store::scheduled_reminder::SchedulesReminders;
    let fixture = NexusFixture::new();
    let reminded = at("cancelledReminder");
    let asker = at("cancellingAsker");
    asleep(&fixture, &reminded);
    asleep(&fixture, &asker);
    let remind = |minutes: i64, address: &Address| signal_flow::Remind_Data {
        address: address.clone(),
        minutes: flow_ethos::Minutes(minutes),
        string: "Later.".into(),
    };
    let Output::Reminded(request_id) = fixture
        .nexus
        .remind(remind(5, &reminded), SentBy::Sender(asker.clone()))
    else {
        panic!("a reminder is kept")
    };
    assert_eq!(
        fixture.nexus.dispatch(Input::Cancel(request_id.clone())),
        Output::Cancelled(request_id.clone())
    );
    assert_eq!(
        fixture.nexus.store.scheduled_reminder(&request_id).unwrap(),
        None
    );
    assert!(notices(&fixture, &asker).is_empty());
    assert!(notices(&fixture, &reminded).is_empty());
    assert!(queued(&fixture, &reminded).is_empty());
    assert_eq!(
        fixture.nexus.remind(remind(0, &reminded), SentBy::Unbound),
        Output::Refused(signal_flow::Refusal::MinutesRefused(
            signal_flow::MinutesRefusal::Zero
        ))
    );
    assert_eq!(
        fixture
            .nexus
            .remind(remind(5, &at("noSuchSeat")), SentBy::Unbound),
        Output::Refused(signal_flow::Refusal::Unknown(
            signal_flow::Unknown_Data::Address(at("noSuchSeat"))
        ))
    );
}

/// The record CloseRequest left for the request `request_id`, bound to
/// the delivery `delivery_id`.
fn closed_record(
    fixture: &NexusFixture,
    delivery_id: &signal_flow::DeliveryId,
    request_id: &signal_flow::RequestId,
) -> Option<crate::store::closed_request::ClosedRequest> {
    closed_record_of(
        fixture,
        &crate::store::closed_request::RequestBinding::Delivered(*delivery_id),
        request_id,
    )
}

/// The record CloseRequest left for the request `request_id`, bound as
/// `request_binding`.
fn closed_record_of(
    fixture: &NexusFixture,
    request_binding: &crate::store::closed_request::RequestBinding,
    request_id: &signal_flow::RequestId,
) -> Option<crate::store::closed_request::ClosedRequest> {
    use crate::store::closed_request::RecordsClosedRequests;
    fixture
        .nexus
        .store
        .closed_request(request_binding, request_id)
        .expect("the closed requests read")
}

/// A delivered Question is closed by anyone with no answer: its id archived,
/// no Notice queued for its sender or its recipient, and its closer
/// recorded. A Result naming it afterwards is refused Unresolved, and a
/// second CloseRequest names no request.
#[test]
fn close_request_closes_a_delivered_question_and_tells_no_one() {
    let fixture = NexusFixture::new();
    let sender = at("closeSender");
    let recipient = at("closeRecipient");
    let elsewhere = at("closeElsewhere");
    running(&fixture, &elsewhere);
    for address in [&sender, &recipient] {
        asleep(&fixture, address);
    }
    let order = admitted(
        &fixture,
        &recipient,
        SentBy::Sender(sender.clone()),
        Request::Question("Review the drain fix.".into()),
    );
    delivered(&fixture, &recipient, &order);

    assert_eq!(
        fixture
            .nexus
            .dispatch(Input::CloseRequest(order.request_id.clone())),
        Output::RequestClosed(order.request_id.clone())
    );
    assert_eq!(
        fixture
            .nexus
            .store
            .request_binding(&order.request_id)
            .unwrap(),
        None,
        "the request's id is closed"
    );
    assert!(
        queued(&fixture, &sender).is_empty(),
        "the sender is told nothing"
    );
    assert!(
        queued(&fixture, &recipient).is_empty(),
        "the recipient is told nothing"
    );
    assert_eq!(
        closed_record(&fixture, &order.delivery_id, &order.request_id),
        Some(crate::store::closed_request::ClosedRequest {
            request_binding: crate::store::closed_request::RequestBinding::Delivered(
                order.delivery_id
            ),
            request_id: order.request_id.clone(),
            closer: crate::store::closed_request::Closer(None),
        }),
        "no calling process stands behind a dispatch"
    );
    assert_eq!(
        fixture
            .nexus
            .send_request(answer_to(&elsewhere, &order.request_id), None)
            .response,
        Output::SendRefused(signal_flow::VisibleRefusal::Unresolved),
        "a Result finds the request closed"
    );
    assert!(queued(&fixture, &sender).is_empty());
    assert_eq!(
        fixture
            .nexus
            .dispatch(Input::CloseRequest(order.request_id.clone())),
        Output::CloseRequestRejected(RequestRejection::UnknownRequest)
    );
}

/// A delivered Task is closed with its reminder, no one told; a Done
/// naming it afterwards is refused Unresolved.
#[test]
fn close_request_closes_a_delivered_task_with_its_reminder() {
    let fixture = NexusFixture::new();
    let sender = at("closeTaskSender");
    let recipient = at("closeTaskRecipient");
    asleep(&fixture, &sender);
    running(&fixture, &recipient);
    let task = admitted(
        &fixture,
        &recipient,
        SentBy::Sender(sender.clone()),
        Request::Task(flow_ethos::AnswerableTask {
            minutes: flow_ethos::Minutes(30),
            string: "Land the line.".into(),
        }),
    );
    delivered(&fixture, &recipient, &task);
    assert!(
        fixture
            .nexus
            .store
            .reminder(&task.delivery_id.record_key())
            .unwrap()
            .is_some()
    );
    assert_eq!(
        fixture.nexus.close_request(&task.request_id, None),
        Output::RequestClosed(task.request_id.clone())
    );
    assert_eq!(
        fixture
            .nexus
            .store
            .reminder(&task.delivery_id.record_key())
            .unwrap(),
        None,
        "its reminder went with it"
    );
    assert!(queued(&fixture, &sender).is_empty());
    assert!(queued(&fixture, &recipient).is_empty());
    let done = SendRequest {
        address: recipient.clone(),
        sendable_message: signal_flow::SendableMessage::Soft(signal_flow::SendableRequest::Done(
            signal_flow::SendableRequest_Done_Data {
                request_id: task.request_id.clone(),
                string: "Landed.".into(),
            },
        )),
    };
    assert_eq!(
        fixture.nexus.send_request(done, None).response,
        Output::SendRefused(signal_flow::VisibleRefusal::Unresolved),
        "a Done finds the Task closed"
    );
}

/// A Task still queued is closed: it leaves its queue with its reminder,
/// and no one is told.
#[test]
fn close_request_takes_a_queued_task_out_and_tells_no_one() {
    let fixture = NexusFixture::new();
    let sender = at("closeQueuedSender");
    let recipient = at("closeQueuedRecipient");
    asleep(&fixture, &sender);
    asleep(&fixture, &recipient);
    let task = admitted(
        &fixture,
        &recipient,
        SentBy::Sender(sender.clone()),
        Request::Task(flow_ethos::AnswerableTask {
            minutes: flow_ethos::Minutes(30),
            string: "Land the line.".into(),
        }),
    );
    assert_eq!(
        fixture.nexus.close_request(&task.request_id, None),
        Output::RequestClosed(task.request_id.clone())
    );
    assert!(queued(&fixture, &recipient).is_empty(), "it left the queue");
    assert!(queued(&fixture, &sender).is_empty(), "no one is told");
    assert_eq!(
        fixture
            .nexus
            .store
            .reminder(&task.delivery_id.record_key())
            .unwrap(),
        None
    );
}

/// CloseRequest is refused as Cancel is: an id no request holds is
/// UnknownRequest, and a request already answered is Closed. A request
/// handed over Uncertain can be closed.
#[test]
fn close_request_is_refused_as_cancel_is() {
    let fixture = NexusFixture::new();
    let sender = at("refusedSender");
    let recipient = at("refusedRecipient");
    running(&fixture, &sender);
    asleep(&fixture, &recipient);

    assert_eq!(
        fixture
            .nexus
            .dispatch(Input::CloseRequest(flow_ethos::RequestId("zzzz".into()))),
        Output::CloseRequestRejected(RequestRejection::UnknownRequest)
    );

    let answered = admitted(
        &fixture,
        &recipient,
        SentBy::Sender(sender.clone()),
        Request::Question("Answered already.".into()),
    );
    delivered(&fixture, &recipient, &answered);
    assert!(matches!(
        fixture
            .nexus
            .send_request(answer_to(&sender, &answered.request_id), None)
            .response,
        Output::SendAccepted(_) | Output::Sent(_)
    ));
    assert_eq!(
        fixture
            .nexus
            .dispatch(Input::CloseRequest(answered.request_id.clone())),
        Output::CloseRequestRejected(RequestRejection::Closed)
    );

    // A seat Awake as unsettled-flow is handed a request its pane writer
    // could not see taken.
    let seat = at("refusedSeat");
    fixture.nexus.store.seed_metaflow(Metaflow {
        address: seat.clone(),
        state: State::Awake(flow_ethos::FlowId("unsettled-flow".into())),
        past: flow_ethos::Past(vec![]),
        queue: flow_ethos::Queue(vec![]),
    });
    let unsettled = admitted(
        &fixture,
        &seat,
        SentBy::Sender(sender.clone()),
        Request::Question("Still being handed over?".into()),
    );
    let handed = queued(&fixture, &seat);
    assert!(
        fixture
            .nexus
            .store
            .record_hand_over(&seat, "unsettled-flow", &handed, DeliveryState::Uncertain)
            .expect("the hand-over records")
    );
    assert_eq!(
        fixture
            .nexus
            .dispatch(Input::CloseRequest(unsettled.request_id.clone())),
        Output::RequestClosed(unsettled.request_id.clone())
    );
    assert!(
        fixture
            .nexus
            .store
            .request_binding(&unsettled.request_id)
            .unwrap()
            .is_none()
    );
    assert!(closed_record(&fixture, &unsettled.delivery_id, &unsettled.request_id).is_some());
    assert!(queued(&fixture, &seat).is_empty());
}

/// A reminder not yet sent is closed where it waits: it is never sent,
/// its asker is told nothing, and its closer is recorded.
#[test]
fn close_request_ends_a_reminder_and_tells_its_asker_nothing() {
    use crate::store::scheduled_reminder::SchedulesReminders;
    let fixture = NexusFixture::new();
    let reminded = at("closedReminder");
    let asker = at("closingAsker");
    asleep(&fixture, &reminded);
    asleep(&fixture, &asker);
    let Output::Reminded(request_id) = fixture.nexus.remind(
        signal_flow::Remind_Data {
            address: reminded.clone(),
            minutes: flow_ethos::Minutes(5),
            string: "Later.".into(),
        },
        SentBy::Sender(asker.clone()),
    ) else {
        panic!("a reminder is kept")
    };
    assert_eq!(
        fixture
            .nexus
            .dispatch(Input::CloseRequest(request_id.clone())),
        Output::RequestClosed(request_id.clone())
    );
    assert_eq!(
        fixture.nexus.store.scheduled_reminder(&request_id).unwrap(),
        None
    );
    assert!(
        queued(&fixture, &asker).is_empty(),
        "its asker is told nothing"
    );
    assert!(queued(&fixture, &reminded).is_empty());
    assert!(
        closed_record_of(
            &fixture,
            &crate::store::closed_request::RequestBinding::Scheduled,
            &request_id
        )
        .is_some()
    );
    assert_eq!(
        fixture
            .nexus
            .dispatch(Input::CloseRequest(request_id.clone())),
        Output::CloseRequestRejected(RequestRejection::Closed)
    );
}

/// The process that closed a request is recorded as the connection showed
/// it: a CloseRequest over the ordinary socket from this test's process
/// records this process.
#[test]
fn close_request_records_the_process_its_connection_showed() {
    use super::GreetsOrdinarySocket;
    use crate::{CarriesSignalFrames, Connection, ServesConnection};
    use std::os::unix::net::UnixStream;
    use std::time::Duration;
    let fixture = NexusFixture::new();
    let sender = at("socketCloseSender");
    let recipient = at("socketCloseRecipient");
    asleep(&fixture, &sender);
    asleep(&fixture, &recipient);
    let order = admitted(
        &fixture,
        &recipient,
        SentBy::Sender(sender.clone()),
        Request::Question("Review the drain fix.".into()),
    );
    delivered(&fixture, &recipient, &order);
    let (peer, mut client) = UnixStream::pair().unwrap();
    client
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    std::thread::scope(|scope| {
        let server = scope.spawn(|| {
            Connection::accepted(peer)
                .unwrap()
                .serve_ordinary(&fixture.nexus)
        });
        client.greet_ordinary();
        client
            .write_query(&Input::CloseRequest(order.request_id.clone()))
            .unwrap();
        assert_eq!(
            client.read_response().unwrap(),
            Output::RequestClosed(order.request_id.clone())
        );
        assert!(server.join().unwrap().is_ok());
    });
    let this_process =
        FlowStore::process_identity_for_pid(std::process::id()).expect("this process is read");
    assert_eq!(
        closed_record(&fixture, &order.delivery_id, &order.request_id).map(|record| record.closer),
        Some(crate::store::closed_request::Closer(Some(this_process)))
    );
    assert!(queued(&fixture, &sender).is_empty());
    assert!(queued(&fixture, &recipient).is_empty());
}
