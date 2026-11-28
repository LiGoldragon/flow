use super::{ControlsHerdrSnapshot, GreetsOrdinarySocket, NexusFixture};
use crate::generated::memory::SeatStanding;
use crate::store::counters::ConfiguresCounters;
use crate::store::current_seat::RecordsCurrentSeats;
use crate::store::logical_delivery::RecordsLogicalDeliveries;
use crate::store::metaflow::{SeedsMetaflow, SleepsMetaflows};
use crate::store::send_outcome::RecordsSendOutcomes;
use crate::{CarriesSignalFrames, Connection, ServesConnection};
use flow_ethos::{Aspect, Delivery, Model, Past, Queue, State, Topic};
use signal_flow::{
    Address, Deliver_Data, FlowLifecycle, Input, Message, Metaflow, Output, Request, SendRequest,
    SendableMessage, SendableRequest, SentBy,
};
use std::os::unix::net::UnixStream;
use std::time::Duration;

fn address(topic: &str) -> Address {
    Address {
        aspect: Aspect::Field,
        topic: Topic(topic.into()),
        model: Model::Sol,
    }
}

fn seed(fixture: &NexusFixture, address: Address, state: State) {
    fixture.nexus.store.seed_metaflow(Metaflow {
        address,
        state,
        past: Past(vec![]),
        queue: Queue(vec![]),
    });
}

// Use the same framed handshake and ordinary connection adapter as the CLI.
fn ordinary(fixture: &NexusFixture, input: Input) -> Output {
    let (peer, mut client) = UnixStream::pair().expect("ordinary socket pair");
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
        client.write_query(&input).unwrap();
        let response = client.read_response().expect("one ordinary reply");
        assert!(server.join().unwrap().is_ok());
        assert!(
            client.read_response().is_err(),
            "reply closes the connection"
        );
        response
    })
}

fn send(address: &Address, message: SendableMessage) -> Input {
    Input::Send(SendRequest {
        address: address.clone(),
        sendable_message: message,
    })
}

fn question() -> SendableMessage {
    SendableMessage::Soft(SendableRequest::Question("Are you running?".into()))
}

#[test]
fn ordinary_send_to_unknown_or_asleep_addresses_has_no_retained_effect() {
    let fixture = NexusFixture::new();
    let unknown = address("unknownTarget");
    let asleep = address("asleepTarget");
    seed(&fixture, asleep.clone(), State::Asleep);
    let store = &fixture.nexus.store;
    let counters_before = store.counters().unwrap();
    let delivery_before = store.read_every_delivery_snapshot(None).unwrap();

    for (target, message) in [
        (
            &unknown,
            SendableMessage::HardAbrupt(SendableRequest::Order("Run".into())),
        ),
        (
            &asleep,
            SendableMessage::MiddleAbrupt(SendableRequest::Task(signal_flow::AnswerableTask {
                minutes: flow_ethos::Minutes(5),
                string: "Run".into(),
            })),
        ),
        (&asleep, question()),
        (
            &asleep,
            SendableMessage::Soft(SendableRequest::Notice("Notice".into())),
        ),
        // A down address must not attempt to resolve an answer or report it
        // as an open request failure.
        (
            &asleep,
            SendableMessage::MiddleAbrupt(SendableRequest::Result(
                signal_flow::SendableRequest_Result_Data {
                    request_id: signal_flow::RequestId("none".into()),
                    string: "Answer".into(),
                },
            )),
        ),
    ] {
        assert_eq!(
            ordinary(&fixture, send(target, message)),
            Output::Down(target.clone())
        );
    }

    assert_eq!(store.counters().unwrap(), counters_before);
    assert_eq!(
        store.read_every_delivery_snapshot(None).unwrap(),
        delivery_before
    );
    assert!(store.read_send_outcomes().unwrap().is_empty());
    assert!(store.metaflow(&unknown).unwrap().is_none());
    let seat = store.metaflow(&asleep).unwrap().unwrap();
    assert_eq!(seat.state, State::Asleep);
    assert!(seat.queue.0.is_empty());
}

#[test]
fn ordinary_send_and_locked_deliver_refuse_a_pending_start_without_minting() {
    let fixture = NexusFixture::new();
    fixture.set_agents(vec![fixture.current_agent()]);
    fixture.register_with(FlowLifecycle::Pending);
    let target = address("pendingTarget");
    seed(
        &fixture,
        target.clone(),
        State::Awake(fixture.node().flow_id),
    );
    let lock = match ordinary(
        &fixture,
        Input::Lock(signal_flow::Lock_Data {
            first_address: address("deliverySender"),
            second_address: target.clone(),
        }),
    ) {
        Output::Locked(lock) => lock,
        other => panic!("fixture gets a delivery lock, got {other:?}"),
    };
    let store = &fixture.nexus.store;
    let before = store.counters().unwrap();
    assert_eq!(
        ordinary(&fixture, send(&target, question())),
        Output::Down(target.clone())
    );

    let key = super::deliver_key(101);
    assert_eq!(
        ordinary(
            &fixture,
            Input::Deliver(Deliver_Data {
                lock,
                deliver_key: key.clone(),
                sendable_message: question(),
            }),
        ),
        Output::Down(target.clone())
    );
    assert_eq!(store.counters().unwrap(), before);
    assert!(store.deliver_call(&key).unwrap().is_none());
    assert!(store.read_send_outcomes().unwrap().is_empty());
    assert!(store.metaflow(&target).unwrap().unwrap().queue.0.is_empty());
}

#[test]
fn ordinary_send_admits_a_running_seat_but_not_a_seat_with_an_observed_end() {
    let fixture = NexusFixture::new();
    fixture.set_agents(vec![fixture.current_agent()]);
    fixture.register_with(FlowLifecycle::Active);
    let target = address("runningTarget");
    let flow_id = fixture.node().flow_id;
    seed(&fixture, target.clone(), State::Awake(flow_id.clone()));
    let store = &fixture.nexus.store;

    let Output::SendAccepted(accepted) = ordinary(&fixture, send(&target, question())) else {
        panic!("running seat still admits work");
    };
    let queued = store.metaflow(&target).unwrap().unwrap().queue;
    assert_eq!(queued.0.len(), 1);
    assert_eq!(queued.0[0].request_id, accepted.request_id);
    store
        .record_observation(&flow_id.0, Some(SeatStanding::Ended))
        .unwrap();
    let before = store.counters().unwrap();

    assert_eq!(
        ordinary(&fixture, send(&target, question())),
        Output::Down(target.clone())
    );
    assert_eq!(store.counters().unwrap(), before);
    assert_eq!(store.metaflow(&target).unwrap().unwrap().queue, queued);
    assert_eq!(store.read_send_outcomes().unwrap().len(), 1);
}

#[test]
fn ordinary_send_admits_a_verified_adoption_before_its_first_observation() {
    use crate::store::current_seat::CurrentSeatRead;

    let fixture = NexusFixture::new();
    super::bind_existing_caller(&fixture, "a001", "pane-1");
    let target = Address {
        aspect: Aspect::Mind,
        ..address("core")
    };
    let store = &fixture.nexus.store;
    assert!(matches!(
        store.current_seat("a001").unwrap(),
        CurrentSeatRead::NoRecord
    ));
    assert!(matches!(
        ordinary(&fixture, send(&target, question())),
        Output::SendAccepted(_)
    ));
    assert_eq!(store.metaflow(&target).unwrap().unwrap().queue.0.len(), 1);
}

#[test]
fn deliver_all_never_starts_a_down_seat_holding_historical_work() {
    let fixture = NexusFixture::new();
    let target = address("oldQueueTarget");
    seed(&fixture, target.clone(), State::Asleep);
    let store = &fixture.nexus.store;
    store
        .accept_logical_delivery(
            &target,
            SentBy::Sender(address("oldSender")),
            Delivery::Wake,
            Message::MiddleAbrupt(Request::Question("Was already admitted".into())),
            None,
        )
        .unwrap();
    let seat = store.metaflow(&target).unwrap().unwrap();
    let before = store.counters().unwrap();

    assert_eq!(
        ordinary(&fixture, Input::DeliverAll(target.clone())),
        Output::Down(target.clone())
    );
    assert_eq!(store.counters().unwrap(), before);
    assert_eq!(store.metaflow(&target).unwrap().unwrap(), seat);
}

#[test]
fn a_reply_routed_to_a_down_sender_keeps_the_original_question_open() {
    use crate::store::logical_delivery::{MintsRequestIds, RequestClosure};

    let fixture = NexusFixture::new();
    fixture.set_agents(vec![fixture.current_agent()]);
    fixture.register_with(FlowLifecycle::Active);
    let recipient = address("runningAnswerRecipient");
    let down_sender = address("downQuestionSender");
    seed(
        &fixture,
        recipient.clone(),
        State::Awake(fixture.node().flow_id),
    );
    seed(&fixture, down_sender.clone(), State::Asleep);
    let store = &fixture.nexus.store;
    let signal_flow::PrivateSendResponse::SendAccepted(question) = store
        .accept_logical_delivery(
            &recipient,
            SentBy::Sender(down_sender.clone()),
            Delivery::Queue,
            Message::Soft(Request::Question("Existing question".into())),
            None,
        )
        .unwrap()
    else {
        panic!("fixture admits the question");
    };
    store
        .transition_logical_delivery(
            &question.logical_delivery_id,
            signal_flow::DeliveryState::Delivered(signal_flow::NativeReceipt {
                harness_kind: signal_flow::HarnessKind::Codex,
                native_session_id: signal_flow::NativeSessionId("fixture-session".into()),
                native_prompt_id: signal_flow::NativePromptId("fixture-prompt".into()),
            }),
        )
        .unwrap();
    let before = store.counters().unwrap();

    assert_eq!(
        ordinary(
            &fixture,
            send(
                &recipient,
                SendableMessage::MiddleAbrupt(SendableRequest::Result(
                    signal_flow::SendableRequest_Result_Data {
                        request_id: question.request_id.clone(),
                        string: "Not retained".into(),
                    },
                )),
            ),
        ),
        Output::Down(down_sender.clone())
    );
    assert_eq!(store.counters().unwrap(), before);
    assert_eq!(
        store
            .request_binding(&question.request_id)
            .unwrap()
            .unwrap()
            .request_closure,
        RequestClosure::Open
    );
    assert!(
        store
            .metaflow(&down_sender)
            .unwrap()
            .unwrap()
            .queue
            .0
            .is_empty()
    );
}
