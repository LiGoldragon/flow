use super::{GreetsOrdinarySocket, NexusFixture};
use crate::store::logical_delivery::RecordsLogicalDeliveries;
use crate::{CarriesSignalFrames, Connection, ServesConnection};
use flow_ethos::{Aspect, Delivery, Model, Topic};
use signal_flow::{Address, DeliveryCursor, Input, Message, Output, Request, SentBy};
use std::os::unix::net::UnixStream;
use std::time::Duration;

fn address(aspect: Aspect, topic: &str, model: Model) -> Address {
    Address {
        aspect,
        topic: Topic(topic.into()),
        model,
    }
}

fn accept(
    fixture: &NexusFixture,
    sender: &Address,
    recipient: &Address,
    text: &str,
) -> signal_flow::SendAcceptance {
    let signal_flow::PrivateSendResponse::SendAccepted(accepted) = fixture
        .nexus
        .store
        .accept_logical_delivery(
            recipient,
            SentBy::Sender(sender.clone()),
            Delivery::Queue,
            Message::Soft(Request::Order(text.into())),
            None,
        )
        .expect("logical delivery accepted")
    else {
        panic!("send is admitted")
    };
    accepted
}

fn snapshot_over_socket(fixture: &NexusFixture, cursor: Option<DeliveryCursor>) -> Output {
    let (peer, mut client) = UnixStream::pair().expect("snapshot socket pair");
    client
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    std::thread::scope(|scope| {
        let server = scope.spawn(|| {
            Connection::accepted(peer)
                .unwrap()
                .serve_ordinary(&fixture.nexus)
        });
        client.greet_ordinary();
        client.write_query(&Input::SnapshotSends(cursor)).unwrap();
        let response = client.read_response().expect("one snapshot frame");
        assert!(server.join().unwrap().is_ok());
        assert!(
            client.read_response().is_err(),
            "SnapshotSends closes after exactly one reply"
        );
        response
    })
}

#[test]
fn snapshot_sends_is_a_cursor_filtered_public_snapshot_and_then_eof() {
    let fixture = NexusFixture::new();
    let sender = address(Aspect::Field, "snapshotSender", Model::Luna);
    let recipient = address(Aspect::Mind, "snapshotRecipient", Model::Sol);
    use crate::store::metaflow::SeedsMetaflow;
    fixture.nexus.store.seed_metaflow(flow_ethos::Metaflow {
        address: recipient.clone(),
        state: flow_ethos::State::Asleep,
        past: flow_ethos::Past(vec![]),
        queue: flow_ethos::Queue(vec![]),
    });
    let first = accept(&fixture, &sender, &recipient, "first");
    let Output::SendsSnapshotted(first_view) = snapshot_over_socket(&fixture, None) else {
        panic!("first admission is visible")
    };
    let second = accept(&fixture, &sender, &recipient, "second");
    // A later change to an older delivery separates event order from id order.
    let changed = fixture
        .nexus
        .store
        .transition_logical_delivery(&first.delivery_id, signal_flow::DeliveryState::Attempting)
        .unwrap();

    let Output::SendsSnapshotted(initial) = snapshot_over_socket(&fixture, None) else {
        panic!("SnapshotSends answers SendsSnapshotted")
    };
    assert_eq!(initial.faculty_delivery_snapshot_vector.len(), 2);
    assert_eq!(
        initial.faculty_delivery_snapshot_vector[0].request_id,
        second.request_id
    );
    assert!(initial.faculty_delivery_snapshot_vector.iter().all(|row| {
        row.target == flow_ethos::Target::Addressed(recipient.clone())
            && row.message_sender == flow_ethos::MessageSender::Addressed(sender.clone())
    }));

    let Output::SendsSnapshotted(after_first) =
        snapshot_over_socket(&fixture, Some(first_view.delivery_cursor))
    else {
        panic!("cursor snapshot answers SendsSnapshotted")
    };
    assert_eq!(
        after_first
            .faculty_delivery_snapshot_vector
            .iter()
            .map(|row| row.request_id.clone())
            .collect::<Vec<_>>(),
        vec![second.request_id, first.request_id]
    );
    assert_eq!(after_first.delivery_cursor, changed.delivery_cursor);
}

#[test]
fn direct_observers_resume_after_the_supplied_cursor_even_when_no_selected_event_follows() {
    use crate::Dispatches;
    use crate::store::logical_delivery::{DeliverCallSpec, VerifiedDeliveryLock};
    use crate::store::metaflow::{MutatesMetaflows, SeedsMetaflow};
    use flow_ethos::{FlowId, Metaflow, Past, Pid, Process, Queue, Started, State};
    use signal_flow::{Counter, DeliverKey, Lock_Data, Namespace, ObserveSender_Data};

    let fixture = NexusFixture::new();
    let nexus = &fixture.nexus;
    let sender = address(Aspect::Field, "observer", Model::Luna);
    let recipient = address(Aspect::Mind, "recipient", Model::Sol);
    for (address, state) in [
        (sender.clone(), State::Awake(FlowId("sender".into()))),
        (recipient.clone(), State::Asleep),
    ] {
        nexus.store.seed_metaflow(Metaflow {
            address,
            state,
            past: Past(vec![]),
            queue: Queue(vec![]),
        });
    }

    let Output::Locked(lock) = nexus
        .store
        .lock_metaflow(
            Lock_Data {
                first_address: sender.clone(),
                second_address: recipient.clone(),
            },
            100,
        )
        .unwrap()
    else {
        panic!("Message locks the recipient")
    };
    let message = nexus
        .store
        .accept_deliver_call(
            &recipient,
            sender.clone(),
            Delivery::Queue,
            Message::Soft(Request::Notice("from Message".into())),
            VerifiedDeliveryLock { lock, now: 100 },
            DeliverCallSpec {
                key: DeliverKey {
                    namespace: Namespace("observer".into()),
                    counter: Counter(1),
                },
                sender: sender.clone(),
                digest: "first".into(),
            },
        )
        .unwrap();
    assert!(matches!(
        message,
        signal_flow::PrivateSendResponse::SendAccepted(_)
    ));
    let ordinary = nexus
        .store
        .accept_logical_delivery(
            &recipient,
            SentBy::Unbound,
            Delivery::Queue,
            Message::Soft(Request::Order("from an unbound process".into())),
            None,
        )
        .unwrap();
    assert!(matches!(
        ordinary,
        signal_flow::PrivateSendResponse::SendAccepted(_)
    ));

    let from_process = |cursor| {
        Input::ObserveSender(ObserveSender_Data {
            process: Process {
                pid: Pid(0),
                started: Started(0),
            },
            native_session_id_option: None,
            delivery_cursor_option: cursor,
        })
    };
    let Output::SendsObservedAtAddresses(initial) = nexus.dispatch(from_process(None)) else {
        panic!("sender opens with its own sends")
    };
    assert_eq!(initial.visible_delivery_snapshot_vector.len(), 1);
    let Output::DeliveriesObservedAtAddresses(messages) =
        nexus.dispatch(Input::ObserveDeliveries(None))
    else {
        panic!("Message opens with its own deliveries")
    };
    assert_eq!(messages.visible_delivery_snapshot_vector.len(), 1);
    assert_eq!(messages.delivery_cursor, initial.delivery_cursor);

    // This advances the global cursor, but belongs to neither selection.
    accept(&fixture, &sender, &recipient, "unrelated");
    let after = Some(initial.delivery_cursor);
    let Output::SendsObservedAtAddresses(resumed) = nexus.dispatch(from_process(after)) else {
        panic!("sender resumes")
    };
    let Output::DeliveriesObservedAtAddresses(deliveries) =
        nexus.dispatch(Input::ObserveDeliveries(after))
    else {
        panic!("Message resumes")
    };
    assert!(resumed.delivery_cursor > initial.delivery_cursor);
    assert_eq!(resumed, deliveries);
    assert!(resumed.visible_delivery_snapshot_vector.is_empty());
}

#[test]
fn a_caught_up_observer_does_not_wait_for_the_delivery_writer() {
    use crate::store::logical_delivery::HoldsLogicalDeliveryGateForTest;
    let fixture = NexusFixture::new();
    let store = &fixture.nexus.store;
    let before = store.read_every_delivery_snapshot(None).unwrap();
    let (send, receive) = std::sync::mpsc::channel();
    let result = std::thread::scope(|scope| {
        store.with_logical_delivery_gate(|| {
            scope.spawn(|| {
                let observed = store.read_every_delivery_snapshot(Some(before.delivery_cursor.0));
                send.send(observed).unwrap();
            });
            receive.recv_timeout(Duration::from_secs(3))
        })
    });
    assert_eq!(
        result.expect("reader waited on the writer").unwrap(),
        before
    );
}
