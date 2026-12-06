use crate::store::delivery_record_key::KeysDeliveryRecord;
use super::*;
use crate::generated::memory::{
    NativeHistoryAnchor, NativeRequestId, QueueDeliveryAttempt, QueueDeliveryPhase, ThreadId,
};
use crate::store::{
    RecordsFlowLifecycle,
    metaflow::{SeedsMetaflow, SleepsMetaflows},
    queue_delivery::SeedsStockQueueAttempts,
    send_outcome::RecordsSendOutcomes,
};
use flow_mcp_signal::{meta, ordinary};
use rkyv::rancor::Error;
use signal::Contracted;
use signal_flow::{FlowId, SentBy};

/// One exchange with the greeting, the request and the reply, and what the
/// serving connection returned. A request the entrance refuses is answered
/// and then ends the serving with that refusal.
macro_rules! exchange_serving {
    ($nexus:expr, $serve:ident, $greet:ty, $request:expr, $reply:ty) => {{
        std::thread::scope(|scope| {
            let (peer, mut client) = UnixStream::pair().unwrap();
            let served = scope.spawn(|| Connection::accepted(peer).unwrap().$serve($nexus));
            let greeting = <$greet>::greeting();
            client
                .write_frame(&rkyv::to_bytes::<Error>(&greeting).unwrap())
                .unwrap();
            let receipt =
                rkyv::from_bytes::<signal::HandshakeReceipt, Error>(&client.read_frame().unwrap())
                    .unwrap();
            assert_eq!(
                receipt,
                signal::HandshakeReceipt::Greeted(greeting.contract_digest)
            );
            client
                .write_frame(&rkyv::to_bytes::<Error>(&$request).unwrap())
                .unwrap();
            let reply = rkyv::from_bytes::<$reply, Error>(&client.read_frame().unwrap()).unwrap();
            (reply, served.join().unwrap())
        })
    }};
}

macro_rules! exchange {
    ($nexus:expr, $serve:ident, $greet:ty, $request:expr, $reply:ty) => {{
        let (reply, served) = exchange_serving!($nexus, $serve, $greet, $request, $reply);
        served.unwrap();
        reply
    }};
}

#[test]
fn tagged_entrances_are_exact_and_coexist_with_both_legacy_entrances() {
    let fixture = NexusFixture::new();
    fixture.set_agents(vec![fixture.current_agent()]);
    fixture.register_with(FlowLifecycle::Active);
    let nexus = &fixture.nexus;
    let short = fixture.node();
    let mut long = short.clone();
    long.flow_id = FlowId(format!("{}e", short.flow_id.0));
    long.session_id = signal_flow::SessionId("01a0b22c-e24f-7452-9940-644908786e0f".into());
    assert!(matches!(
        nexus.store.register_flow(long.clone()).unwrap(),
        crate::store::FlowRegistration::Registered(_)
    ));
    let a = signal_flow::Address {
        aspect: Aspect::Psyche,
        topic: flow_ethos::Topic("core".into()),
        model: Model::Opus,
    };
    let b = signal_flow::Address {
        aspect: Aspect::Mind,
        topic: flow_ethos::Topic("longAlias".into()),
        model: Model::Sol,
    };
    for (flow, address) in [(&short, &a), (&long, &b)] {
        nexus.store.seed_metaflow(flow_ethos::Metaflow {
            address: address.clone(),
            state: flow_ethos::State::Awake(flow.flow_id.clone()),
            past: flow_ethos::Past(vec![]),
            queue: flow_ethos::Queue(vec![]),
        });
    }
    let ordinary = |text: &str| {
        super::send_input(
            &a,
            signal_flow::SendableMessage::Soft(signal_flow::SendableRequest::Notice(text.into())),
        )
    };
    let tagged = |id: FlowId, text| {
        exchange!(
            nexus,
            serve_ordinary,
            ordinary::FromFlowId,
            ordinary::FromFlowId {
                flow_id: id,
                input: ordinary(text)
            },
            ordinary::Reply
        )
    };
    let unbound = FlowId(format!("{}ef", short.flow_id.0));
    assert_eq!(
        tagged(unbound.clone(), "must not be admitted"),
        ordinary::Reply::UnknownFlow(unbound.clone())
    );
    assert!(nexus.store.read_send_outcomes().unwrap().is_empty());
    for (row, message) in [(&short, "short"), (&long, "long")] {
        assert!(matches!(
            tagged(row.flow_id.clone(), message),
            ordinary::Reply::Answered(Output::SendAccepted(_))
        ));
    }
    assert!(matches!(
        exchange!(nexus, serve_ordinary, Input, ordinary("legacy"), Output),
        Output::SendAccepted(_)
    ));
    let records = nexus.store.read_send_outcomes().unwrap();
    assert_eq!(
        records
            .into_iter()
            .map(|record| record.sent_by)
            .collect::<Vec<_>>(),
        [
            SentBy::Sender(a.clone()),
            SentBy::Sender(b),
            SentBy::Unbound
        ]
    );

    let abandon = |id: &str| {
        meta_signal_flow::Input::AbandonQueueDelivery(meta_signal_flow::AbandonQueueDelivery_Data {
            queue_attempt_id: meta_signal_flow::QueueAttemptId(id.into()),
            queue_resolution_reason: meta_signal_flow::QueueResolutionReason("scratch".into()),
        })
    };
    let tagged_meta = |id: FlowId, input| {
        exchange!(
            nexus,
            serve_meta,
            meta::FromFlowId,
            meta::FromFlowId { flow_id: id, input },
            meta::Reply
        )
    };
    assert_eq!(
        tagged_meta(unbound.clone(), abandon("not-admitted")),
        meta::Reply::UnknownFlow(unbound.clone())
    );
    for (index, origin) in [Some(short.flow_id), Some(long.flow_id.clone()), None]
        .into_iter()
        .enumerate()
    {
        let attempt_id = format!("{index:016x}");
        let entry = nexus.store.metaflow(&a).unwrap().unwrap().queue.0.remove(0);
        nexus.store.seed_stock_queue_attempt(QueueDeliveryAttempt {
            queue_request_id: meta_signal_flow::QueueRequestId(entry.delivery_id.record_key()),
            queue_attempt_id: meta_signal_flow::QueueAttemptId(attempt_id.clone()),
            native_request_id: NativeRequestId(index as i64),
            flow_id: fixture.node().flow_id,
            thread_id: ThreadId(fixture.node().session_id.0),
            harness_kind: signal_flow::HarnessKind::Codex,
            native_history_anchor: NativeHistoryAnchor::CodexTurns(None),
            address: a.clone(),
            queue_evidence: meta_signal_flow::QueueEvidence::Logical(entry),
            queue_delivery_phase: QueueDeliveryPhase::Prepared,
        });
        let input = abandon(&attempt_id);
        if index == 0 {
            assert_eq!(
                tagged_meta(unbound.clone(), input.clone()),
                meta::Reply::UnknownFlow(unbound.clone())
            );
        }
        let output = match &origin {
            Some(flow_id) => match tagged_meta(flow_id.clone(), input) {
                meta::Reply::Answered(output) => output,
                other => panic!("expected ordinary meta output: {other:?}"),
            },
            None => exchange!(
                nexus,
                serve_meta,
                meta_signal_flow::Input,
                input,
                meta_signal_flow::Output
            ),
        };
        let meta_signal_flow::Output::QueueDeliveryAbandoned(abandoned) = output else {
            panic!("expected successful abandonment: {output:?}");
        };
        let meta_signal_flow::AbandonmentCause::Owner(resolver) =
            abandoned.abandonment_record.abandonment_cause
        else {
            panic!("expected owner evidence");
        };
        assert_eq!(resolver.flow_id_option, origin);
        assert_eq!(
            resolver.process_identity.process_id.0,
            i64::from(std::process::id())
        );
    }

    // Ordinary Bind can hold this same ID Awake at two addresses. Tagged
    // callers must never pick one, even if ending the row forgets only one.
    nexus.store.seed_metaflow(flow_ethos::Metaflow {
        address: signal_flow::Address {
            aspect: Aspect::Field,
            topic: flow_ethos::Topic("secondAddress".into()),
            model: Model::Sol,
        },
        state: flow_ethos::State::Awake(long.flow_id.clone()),
        past: flow_ethos::Past(vec![]),
        queue: flow_ethos::Queue(vec![]),
    });
    for ended in [false, true] {
        if ended {
            assert!(nexus.store.record_stopped(&long.flow_id.0).unwrap());
        }
        assert_eq!(
            tagged(long.flow_id.clone(), "no uniquely bound caller"),
            ordinary::Reply::UnknownFlow(long.flow_id.clone())
        );
        assert_eq!(
            tagged_meta(long.flow_id.clone(), meta_signal_flow::Input::Configuration),
            meta::Reply::UnknownFlow(long.flow_id.clone())
        );
    }
    assert_eq!(nexus.store.read_send_outcomes().unwrap().len(), 3);
}

/// The retained ordinary 0.79 contract names a priority on every Send. Direct
/// and tagged entrances keep the priority the caller wrote, answer in 0.79's
/// own Output, and the tagged one still refuses an unbound flow id.
#[test]
fn retained_0_79_entrances_keep_caller_priority_and_reply() {
    use crate::ordinary_079::{FromFlowId, Reply};
    use signal_flow_079 as old;
    let fixture = NexusFixture::new();
    fixture.set_agents(vec![fixture.current_agent()]);
    fixture.register_with(FlowLifecycle::Active);
    let nexus = &fixture.nexus;
    let short = fixture.node();
    let a = signal_flow::Address {
        aspect: Aspect::Psyche,
        topic: flow_ethos::Topic("core".into()),
        model: Model::Opus,
    };
    nexus.store.seed_metaflow(flow_ethos::Metaflow {
        address: a.clone(),
        state: flow_ethos::State::Awake(short.flow_id.clone()),
        past: flow_ethos::Past(vec![]),
        queue: flow_ethos::Queue(vec![]),
    });
    let old_a = old::Address {
        aspect: old::Aspect::Psyche,
        topic: old::Topic("core".into()),
        model: old::Model::Opus,
    };
    let notice = |text: &str| old::SendableRequest::Notice(text.into());
    let send = |message: old::SendableMessage| {
        old::Input::Send(old::SendRequest {
            address: old_a.clone(),
            sendable_message: message,
        })
    };
    // The message queued at `a` under this request id, as the Nexus kept it.
    let queued = |request_id: &str| {
        nexus
            .store
            .metaflow(&a)
            .unwrap()
            .unwrap()
            .queue
            .0
            .into_iter()
            .find(|entry| entry.request_id.0 == request_id)
            .unwrap_or_else(|| panic!("request {request_id} is not queued at a"))
            .message
    };
    let notice_kept = |text: &str| flow_ethos::Request::Notice(text.into());

    // 1. A direct 0.79 Send written Soft: answered in 0.79's Output, from no
    //    bound flow, and kept Soft.
    let old::Output::SendAccepted(direct) = exchange!(
        nexus,
        serve_ordinary,
        old::Input,
        send(old::SendableMessage::Soft(notice("direct soft"))),
        old::Output
    ) else {
        panic!("expected the 0.79 SendAccepted for a direct Send");
    };
    assert_eq!(
        queued(&direct.request_id.0),
        flow_ethos::Message::Soft(notice_kept("direct soft"))
    );

    // 2. A tagged 0.79 Send from the bound flow, written HardAbrupt.
    let tagged = |flow_id: &str, input: old::Input| {
        exchange!(
            nexus,
            serve_ordinary,
            FromFlowId,
            FromFlowId {
                flow_id: old::FlowId(flow_id.into()),
                input
            },
            Reply
        )
    };
    let Reply::Answered(old::Output::SendAccepted(bound)) = tagged(
        &short.flow_id.0,
        send(old::SendableMessage::HardAbrupt(notice("tagged hard"))),
    ) else {
        panic!("expected the 0.79 SendAccepted for the bound flow");
    };
    assert_eq!(
        queued(&bound.request_id.0),
        flow_ethos::Message::HardAbrupt(notice_kept("tagged hard"))
    );
    assert_eq!(
        nexus
            .store
            .read_send_outcomes()
            .unwrap()
            .into_iter()
            .map(|record| record.sent_by)
            .collect::<Vec<_>>(),
        [SentBy::Unbound, SentBy::Sender(a.clone())]
    );

    // 3. A tagged 0.79 call from an unbound flow id admits nothing.
    let unbound = format!("{}ef", short.flow_id.0);
    let Reply::UnknownFlow(refused) = tagged(
        &unbound,
        send(old::SendableMessage::Soft(notice("must not be admitted"))),
    ) else {
        panic!("expected UnknownFlow for an unbound flow id");
    };
    assert_eq!(refused, old::FlowId(unbound));
    assert_eq!(nexus.store.read_send_outcomes().unwrap().len(), 2);

    // 4. A direct 0.79 SendSeveral answers one Sent per address, in the
    //    order written, each queued at the priority it wrote.
    let old::Output::SentSeveral(reached) = exchange!(
        nexus,
        serve_ordinary,
        old::Input,
        old::Input::SendSeveral(vec![
            old::Sending::ToOne(old::SendRequest {
                address: old_a.clone(),
                sendable_message: old::SendableMessage::MiddleAbrupt(notice("several middle")),
            }),
            old::Sending::ToSeveral(old::ToSeveral_Data {
                address_vector: vec![old_a.clone()],
                sendable_message: old::SendableMessage::Soft(notice("several soft")),
            }),
        ]),
        old::Output
    ) else {
        panic!("expected the 0.79 SentSeveral");
    };
    let ids: Vec<_> = reached
        .into_iter()
        .map(|each| match each {
            old::Reached::Sent(request_id) => request_id.0,
            other => panic!("expected a Sent per address: {other:?}"),
        })
        .collect();
    assert_eq!(ids.len(), 2);
    assert_eq!(
        queued(&ids[0]),
        flow_ethos::Message::MiddleAbrupt(notice_kept("several middle"))
    );
    assert_eq!(
        queued(&ids[1]),
        flow_ethos::Message::Soft(notice_kept("several soft"))
    );
}

/// An old Answer is answered with the kept message in the old contract's own
/// Answered, over the direct 0.79 and the direct 0.76 entrances; an id no
/// request holds is answered the old AnswerRejected.
#[test]
fn retained_entrances_answer_an_old_answer_in_its_own_form() {
    use super::queue_operations::{admitted, answer_to, asleep, at, delivered, running};
    use crate::sending::SendsRequests;
    use crate::store::kept_answer::RoutesAnswers;
    let fixture = NexusFixture::new();
    let nexus = &fixture.nexus;
    let answerer = at("keptAnswerer");
    let elsewhere = at("keptElsewhere");
    asleep(&fixture, &answerer);
    running(&fixture, &elsewhere);
    let question = admitted(
        &fixture,
        &answerer,
        SentBy::Unbound,
        flow_ethos::Request::Question("Which revision?".into()),
    );
    delivered(&fixture, &answerer, &question);
    assert_eq!(
        nexus
            .send_request(answer_to(&elsewhere, &question.request_id), None)
            .response,
        Output::Sent(signal_flow::VisibleSendReceipt(question.request_id.clone()))
    );
    let kept = nexus
        .store
        .kept_answer(&question.request_id)
        .unwrap()
        .expect("the answer is kept")
        .visible_native_input;
    let request_id = question.request_id.clone();
    let unknown = flow_ethos::RequestId("zzzz".into());

    macro_rules! answers_as_written {
        ($old:ident) => {{
            // The kept message projected field by field to the old
            // declaration, which names the frozen flow-ethos types.
            let expected: $old::VisibleNativeInput =
                crate::retained_ordinary::ProjectsToOld::to_old(&kept).unwrap();
            assert_eq!(
                exchange!(
                    nexus,
                    serve_ordinary,
                    $old::Input,
                    $old::Input::Answer($old::RequestId(request_id.0.clone())),
                    $old::Output
                ),
                $old::Output::Answered(expected.clone())
            );
            assert_eq!(expected.visible_sender, $old::VisibleSender::Unbound);
            assert!(matches!(
                expected.delivered_message,
                $old::DeliveredMessage::Soft($old::DeliveredRequest::Result(_))
            ));
            assert_eq!(
                exchange!(
                    nexus,
                    serve_ordinary,
                    $old::Input,
                    $old::Input::Answer($old::RequestId(unknown.0.clone())),
                    $old::Output
                ),
                $old::Output::AnswerRejected($old::AnswerRejection::UnknownRequest)
            );
        }};
    }
    {
        use signal_flow_079 as old;
        answers_as_written!(old);
    }
    {
        use signal_flow_076 as old;
        answers_as_written!(old);
    }
}

#[test]
fn incumbent_meta_preserves_direct_contracts_and_shifted_refusals() {
    use ::incumbent_meta as old;
    let fixture = NexusFixture::new();
    let nexus = &fixture.nexus;
    assert_ne!(
        old::Input::contract_digest(),
        meta_signal_flow::Input::contract_digest()
    );
    assert!(matches!(
        exchange!(nexus, serve_ordinary, Input, Input::Metaflows, Output),
        Output::Listed(_)
    ));
    let missing = FlowId("absent".into());
    let old_missing = signal_flow_076::FlowId("absent".into());
    // ForceAssigned was inserted before this refusal in 0.110.0. A current
    // Output written unconverted is not the incumbent peer's typed answer.
    assert_eq!(
        exchange!(
            nexus,
            serve_meta,
            old::Input,
            old::Input::ReadEvents(old_missing),
            old::Output
        ),
        old::Output::ReadEventsRejected(old::ReadEventsRejected_Data::UnknownFlow)
    );
    assert_eq!(
        exchange!(
            nexus,
            serve_meta,
            meta_signal_flow::Input,
            meta_signal_flow::Input::ReadEvents(missing),
            meta_signal_flow::Output
        ),
        meta_signal_flow::Output::ReadEventsRejected(
            meta_signal_flow::ReadEventsRejected_Data::UnknownFlow
        )
    );
}

/// The incumbent has no spelling for a Configuration, which holds every
/// declaration with its faculty's name, so Configuration and
/// ObserveConfiguration are refused when the request is read, as Withdraw
/// is: the connection closes after the request frame, with no reply frame,
/// nothing is dispatched and no watcher is opened.
#[test]
fn incumbent_configuration_requests_are_refused_by_closing_after_the_request_frame() {
    use crate::incumbent_meta::ReadsIncumbentRequest;
    use ::incumbent_meta as old;
    let fixture = NexusFixture::new();
    let nexus = &fixture.nexus;
    let before = nexus.store.read_send_outcomes().unwrap().len();
    for (request, arm) in [
        (old::Input::Configuration, "Configuration"),
        (old::Input::ObserveConfiguration, "ObserveConfiguration"),
    ] {
        let frame = rkyv::to_bytes::<Error>(&request).unwrap();
        assert_eq!(
            frame.as_slice().read_incumbent_request(),
            Err(format!(
                "incumbent meta contract's {arm} has no current counterpart"
            ))
        );
        std::thread::scope(|scope| {
            let (peer, mut client) = UnixStream::pair().unwrap();
            client
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let served = scope.spawn(|| Connection::accepted(peer).unwrap().serve_meta(nexus));
            client
                .write_frame(&rkyv::to_bytes::<Error>(&old::Input::greeting()).unwrap())
                .unwrap();
            assert_eq!(
                rkyv::from_bytes::<signal::HandshakeReceipt, Error>(&client.read_frame().unwrap())
                    .unwrap(),
                signal::HandshakeReceipt::Greeted(old::Input::contract_digest())
            );
            client.write_frame(&frame).unwrap();
            // No reply frame: the peer reads the close after its request.
            assert!(client.read_frame().is_err(), "{arm} is answered by no frame");
            // The client is local to the scope body: a failed assertion
            // drops it on unwind before scope joins the serving thread.
            drop(client);
            assert!(served.join().unwrap().is_err(), "{arm} ends the serving");
        });
    }
    assert_eq!(nexus.store.read_send_outcomes().unwrap().len(), before);
}

#[test]
fn incumbent_meta_is_not_an_ordinary_or_arbitrary_meta_greeting() {
    use crate::store::undecodable_frame::RecordsUndecodableFrames;
    use ::incumbent_meta as old;
    let fixture = NexusFixture::new();
    fn refused(
        nexus: &RunningNexus,
        serve: fn(Connection, &RunningNexus) -> Result<(), String>,
        greeting: signal::Handshake,
        expected: signal::ContractDigest,
    ) {
        let (peer, mut client) = UnixStream::pair().unwrap();
        client
            .write_frame(&rkyv::to_bytes::<Error>(&greeting).unwrap())
            .unwrap();
        assert!(serve(Connection::accepted(peer).unwrap(), nexus).is_err());
        assert_eq!(
            rkyv::from_bytes::<signal::HandshakeReceipt, Error>(&client.read_frame().unwrap())
                .unwrap(),
            signal::HandshakeReceipt::GreetingRefused(
                signal::HandshakeRejection::ContractMismatch(expected)
            )
        );
        assert!(client.read_frame().is_err());
    }
    refused(
        &fixture.nexus,
        Connection::serve_ordinary,
        old::Input::greeting(),
        Input::contract_digest(),
    );
    refused(
        &fixture.nexus,
        Connection::serve_meta,
        Input::greeting(),
        meta_signal_flow::Input::contract_digest(),
    );
    refused(
        &fixture.nexus,
        Connection::serve_meta,
        meta_signal_flow_77::Query::greeting(),
        meta_signal_flow::Input::contract_digest(),
    );
    assert_eq!(fixture.nexus.store.undecodable_frames().unwrap().len(), 3);
}

#[test]
fn retained_entrances_refuse_the_old_listing() {
    let fixture = NexusFixture::new();
    let nexus = &fixture.nexus;

    let (reply, served) = exchange_serving!(
        nexus,
        serve_ordinary,
        signal_flow_079::Input,
        signal_flow_079::Input::Metaflows,
        signal_flow_079::Output
    );
    assert_eq!(
        reply,
        signal_flow_079::Output::Refused(signal_flow_079::Refusal::Direct(
            "ordinary 0.79 has no Metaflows reply".into()
        ))
    );
    assert_eq!(served, Err("ordinary 0.79 has no Metaflows reply".into()));

    let (reply, served) = exchange_serving!(
        nexus,
        serve_ordinary,
        signal_flow_076::Input,
        signal_flow_076::Input::Metaflows,
        signal_flow_076::Output
    );
    assert_eq!(
        reply,
        signal_flow_076::Output::Refused(signal_flow_076::Refusal::Direct(
            "ordinary 0.76 has no Metaflows reply".into()
        ))
    );
    assert_eq!(served, Err("ordinary 0.76 has no Metaflows reply".into()));

    assert!(nexus.store.read_send_outcomes().unwrap().is_empty());
}

/// Every old input the retained entrances refuse is refused before it takes
/// any effect: nothing is admitted and no outcome is recorded, and the
/// refusal names the arm.
#[test]
fn retained_refused_arms_are_refused_before_effect() {
    use ::incumbent_meta as incumbent;
    let fixture = NexusFixture::new();
    let nexus = &fixture.nexus;
    let before = nexus.store.read_send_outcomes().unwrap().len();

    let (reply, served) = exchange_serving!(
        nexus,
        serve_ordinary,
        signal_flow_076::Input,
        signal_flow_076::Input::Observe(signal_flow_076::ObserveSelection::Metaflows),
        signal_flow_076::Output
    );
    assert_eq!(
        reply,
        signal_flow_076::Output::Refused(signal_flow_076::Refusal::Direct(
            "ordinary 0.76 has no Observe.Metaflows reply".into()
        ))
    );
    assert_eq!(served, Err("ordinary 0.76 has no Observe.Metaflows reply".into()));

    let (reply, served) = exchange_serving!(
        nexus,
        serve_ordinary,
        signal_flow_079::Input,
        signal_flow_079::Input::Observe(signal_flow_079::ObserveSelection::Metaflows),
        signal_flow_079::Output
    );
    assert_eq!(
        reply,
        signal_flow_079::Output::Refused(signal_flow_079::Refusal::Direct(
            "ordinary 0.79 has no Observe.Metaflows reply".into()
        ))
    );
    assert_eq!(served, Err("ordinary 0.79 has no Observe.Metaflows reply".into()));

    // An incumbent Withdraw names the old delivery id: refused at the
    // projection of the request, before any query or effect.
    use crate::incumbent_meta::ReadsIncumbentRequest;
    let withdrawn = incumbent::Input::Withdraw(incumbent::Withdraw_Data {
        address: signal_flow_076::Address {
            aspect: signal_flow_076::Aspect::Psyche,
            topic: signal_flow_076::Topic("core".into()),
            model: signal_flow_076::Model::Opus,
        },
        logical_delivery_id: retained_flow_ethos::LogicalDeliveryId(
            "old-id".into(),
        ),
    });
    let frame = rkyv::to_bytes::<Error>(&withdrawn).unwrap();
    assert_eq!(
        frame.as_slice().read_incumbent_request(),
        Err("incumbent meta contract's Withdraw has no current counterpart".to_owned())
    );
    assert_eq!(nexus.store.read_send_outcomes().unwrap().len(), before);
}

/// Both retained ordinary wires read a send's acceptance with its delivery
/// id as the old cursor, the cursor of its admission: a fresh Send, a fresh
/// Deliver, and that Deliver replayed from its stored call each answer with
/// the id the Nexus queued the request under. A later event of the delivery
/// takes a cursor of its own, past every acceptance.
#[test]
fn retained_wires_read_the_delivery_id_as_the_acceptance_cursor() {
    use crate::store::logical_delivery::RecordsLogicalDeliveries;
    macro_rules! reads_the_id_as_the_cursor {
        ($old:ident) => {{
            use $old as old;
            let fixture = NexusFixture::new();
            fixture.set_agents(vec![fixture.current_agent()]);
            fixture.register_with(FlowLifecycle::Active);
            let nexus = &fixture.nexus;
            let a = signal_flow::Address {
                aspect: Aspect::Psyche,
                topic: flow_ethos::Topic("core".into()),
                model: Model::Opus,
            };
            nexus.store.seed_metaflow(flow_ethos::Metaflow {
                address: a.clone(),
                state: flow_ethos::State::Awake(fixture.node().flow_id.clone()),
                past: flow_ethos::Past(vec![]),
                queue: flow_ethos::Queue(vec![]),
            });
            let old_address = |topic: &str| old::Address {
                aspect: old::Aspect::Psyche,
                topic: old::Topic(topic.into()),
                model: old::Model::Opus,
            };
            let notice = |text: &str| {
                old::SendableMessage::Soft(old::SendableRequest::Notice(text.into()))
            };
            // The delivery id the Nexus queued the request under.
            let queued_id = |request_id: &str| {
                nexus
                    .store
                    .metaflow(&a)
                    .unwrap()
                    .unwrap()
                    .queue
                    .0
                    .into_iter()
                    .find(|entry| entry.request_id.0 == request_id)
                    .unwrap_or_else(|| panic!("request {request_id} is not queued at a"))
                    .delivery_id
            };

            // A fresh Send.
            let old::Output::SendAccepted(sent) = exchange!(
                nexus,
                serve_ordinary,
                old::Input,
                old::Input::Send(old::SendRequest {
                    address: old_address("core"),
                    sendable_message: notice("fresh send"),
                }),
                old::Output
            ) else {
                panic!("a fresh Send is accepted");
            };
            let sent_id = queued_id(&sent.request_id.0);
            assert_eq!(sent.delivery_cursor.0, sent_id.0);

            // A fresh Deliver, whose acceptance is stored with its call.
            let old::Output::Locked(lock) = exchange!(
                nexus,
                serve_ordinary,
                old::Input,
                old::Input::Lock(old::Lock_Data {
                    first_address: old_address("deliverySender"),
                    second_address: old_address("core"),
                }),
                old::Output
            ) else {
                panic!("the delivery lock is taken");
            };
            let deliver = old::Input::Deliver(old::Deliver_Data {
                lock,
                deliver_key: old::DeliverKey {
                    namespace: old::Namespace("retainedAcceptance".into()),
                    counter: old::Counter(1),
                },
                sendable_message: notice("fresh deliver"),
            });
            let old::Output::SendAccepted(delivered) =
                exchange!(nexus, serve_ordinary, old::Input, deliver.clone(), old::Output)
            else {
                panic!("a fresh Deliver is accepted");
            };
            let delivered_id = queued_id(&delivered.request_id.0);
            assert_eq!(delivered.delivery_cursor.0, delivered_id.0);
            assert_ne!(delivered_id, sent_id);

            // The same Deliver again answers its stored acceptance and
            // queues nothing more.
            assert_eq!(
                exchange!(nexus, serve_ordinary, old::Input, deliver, old::Output),
                old::Output::SendAccepted(delivered.clone())
            );
            assert_eq!(nexus.store.metaflow(&a).unwrap().unwrap().queue.0.len(), 2);

            // A later event takes a cursor of its own.
            let moved = nexus
                .store
                .transition_logical_delivery(&sent_id, signal_flow::DeliveryState::Attempting)
                .unwrap();
            assert_eq!(moved.delivery_id, sent_id);
            assert!(moved.delivery_cursor.0 > delivered.delivery_cursor.0);
            assert_ne!(moved.delivery_cursor.0, sent.delivery_cursor.0);
        }};
    }
    reads_the_id_as_the_cursor!(signal_flow_076);
    reads_the_id_as_the_cursor!(signal_flow_079);
}

/// Meta 0.118 crosses every payload but SendOutcomesRead by its archive, on
/// two premises this test pins: its Ethos text is meta 0.119's word for word,
/// and signal-flow 0.81's text is 0.82's but for the two acceptance lines.
/// Its greeting is still the digest of its own text, and differs from the
/// current meta greeting and the current tagged meta greeting.
#[test]
fn the_retained_0_118_and_0_81_entrances_differ_only_by_the_acceptance() {
    use ::retained_meta_118 as old;
    assert_eq!(old::ETHOS, meta_signal_flow::ETHOS);
    let before: Vec<&str> = signal_flow_081::ETHOS.lines().collect();
    let after: Vec<&str> = signal_flow::ETHOS.lines().collect();
    assert_eq!(before.len(), after.len());
    let changed: Vec<(&str, &str)> = before
        .iter()
        .zip(&after)
        .filter(|(before, after)| before != after)
        .map(|(before, after)| (before.trim(), after.trim()))
        .collect();
    assert_eq!(
        changed,
        [
            (
                "SendAcceptance.{ DeliveryId RequestId DeliveryCursor DeliveryState }",
                "SendAcceptance.{ DeliveryId RequestId DeliveryState }",
            ),
            (
                "VisibleSendAcceptance.{ RequestId DeliveryCursor VisibleDeliveryState }",
                "VisibleSendAcceptance.{ RequestId DeliveryId VisibleDeliveryState }",
            ),
        ]
    );
    assert_eq!(
        old::Input::contract_digest(),
        signal::Handshake::of_source(old::ETHOS).contract_digest
    );
    assert_ne!(
        old::Input::contract_digest(),
        meta_signal_flow::Input::contract_digest()
    );
    // The tagged meta greeting a flow MCP built on meta 0.118 sends.
    let old_tagged = signal::Handshake::of_source(&format!(
        "{}\n{}",
        <meta::FromFlowId as Contracted>::CONTRACT_SOURCE,
        old::ETHOS
    ));
    assert_ne!(
        old_tagged.contract_digest,
        meta::FromFlowId::contract_digest()
    );
}

/// A genuine meta 0.118 peer greets the meta socket and reads the send
/// outcomes in its own layout, byte for byte: the expected bytes are an
/// Output the 0.118 crate archives itself, written by hand from the recorded
/// facts, with the accepted outcome's cursor the delivery id it was admitted
/// under. Every other outcome crosses as it was.
#[test]
fn a_meta_0_118_peer_reads_its_send_outcomes_in_its_own_bytes() {
    use ::retained_meta_118 as old;
    let fixture = NexusFixture::new();
    let nexus = &fixture.nexus;
    for response in [
        signal_flow::PrivateSendResponse::SendAccepted(signal_flow::SendAcceptance {
            delivery_id: flow_ethos::DeliveryId(9584),
            request_id: flow_ethos::RequestId("k7ph".into()),
            delivery_state: signal_flow::DeliveryState::Queued,
        }),
        signal_flow::PrivateSendResponse::Sent(signal_flow::SendReceipt {
            delivery_id: flow_ethos::DeliveryId(9585),
            request_id: flow_ethos::RequestId("m2qa".into()),
        }),
    ] {
        nexus
            .store
            .record_send_outcome(None, SentBy::Unknown, None, "digest".into(), response)
            .unwrap();
    }
    let expected = rkyv::to_bytes::<Error>(&old::Output::SendOutcomesRead(vec![
        old::VisibleSendOutcomeRecord {
            process_option: None,
            sent_by: SentBy::Unknown,
            address_option: None,
            request_digest: old::RequestDigest("digest".into()),
            visible_ordinary_send_outcome: old::VisibleOrdinarySendOutcome::Accepted(
                signal_flow_081::VisibleSendAcceptance {
                    request_id: flow_ethos::RequestId("k7ph".into()),
                    delivery_cursor: signal_flow_081::DeliveryCursor(9584),
                    visible_delivery_state: signal_flow_081::VisibleDeliveryState::Queued,
                },
            ),
        },
        old::VisibleSendOutcomeRecord {
            process_option: None,
            sent_by: SentBy::Unknown,
            address_option: None,
            request_digest: old::RequestDigest("digest".into()),
            visible_ordinary_send_outcome: old::VisibleOrdinarySendOutcome::Sent(
                signal_flow_081::VisibleSendReceipt(flow_ethos::RequestId("m2qa".into())),
            ),
        },
    ]))
    .unwrap();
    let (reply, served) = std::thread::scope(|scope| {
        let (peer, mut client) = UnixStream::pair().unwrap();
        let served = scope.spawn(|| Connection::accepted(peer).unwrap().serve_meta(nexus));
        client
            .write_frame(&rkyv::to_bytes::<Error>(&old::Input::greeting()).unwrap())
            .unwrap();
        assert_eq!(
            rkyv::from_bytes::<signal::HandshakeReceipt, Error>(&client.read_frame().unwrap())
                .unwrap(),
            signal::HandshakeReceipt::Greeted(old::Input::contract_digest())
        );
        client
            .write_frame(&rkyv::to_bytes::<Error>(&old::Input::ReadSendOutcomes).unwrap())
            .unwrap();
        (client.read_frame().unwrap(), served.join().unwrap())
    });
    served.unwrap();
    assert_eq!(reply, expected.to_vec());

    // The current meta peer reads the same outcomes with the delivery id.
    let meta_signal_flow::Output::SendOutcomesRead(current) = exchange!(
        nexus,
        serve_meta,
        meta_signal_flow::Input,
        meta_signal_flow::Input::ReadSendOutcomes,
        meta_signal_flow::Output
    ) else {
        panic!("the current meta peer reads the send outcomes");
    };
    assert!(matches!(
        &current[0].visible_ordinary_send_outcome,
        meta_signal_flow::VisibleOrdinarySendOutcome::Accepted(acceptance)
            if acceptance.delivery_id == flow_ethos::DeliveryId(9584)
    ));
}

/// A meta 0.118 peer's other requests reach the same dispatch as the
/// current meta peer's, and their replies cross whole.
#[test]
fn a_meta_0_118_peer_is_answered_as_the_current_meta_peer() {
    use ::retained_meta_118 as old;
    let fixture = NexusFixture::new();
    let nexus = &fixture.nexus;
    assert_eq!(
        exchange!(
            nexus,
            serve_meta,
            old::Input,
            old::Input::ReadEvents(FlowId("absent".into())),
            old::Output
        ),
        old::Output::ReadEventsRejected(old::ReadEventsRejected_Data::UnknownFlow)
    );
}

/// A value the real Flow 0.78.4 build gave, read from the pins it printed.
fn pinned_0784(name: &str) -> &'static str {
    include_str!("../fixtures/flow-0.78.4-pins.txt")
        .lines()
        .filter(|line| !line.starts_with(';'))
        .find_map(|line| line.strip_prefix(name)?.strip_prefix(' '))
        .unwrap_or_else(|| panic!("no 0.78.4 pin {name}"))
}

fn pinned_0784_bytes(name: &str) -> Vec<u8> {
    let hex = pinned_0784(name);
    (0..hex.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap())
        .collect()
}

/// The retained 0.81 and 0.118 entrances greet with the digests the real
/// Flow 0.78.4 build greeted with, and the tagged 0.81 frames archive as its
/// flow-mcp-signal 0.2.1 archived them. The tagged meta a 0.78.4 flow MCP
/// greets with has no retained entrance: it is neither the current tagged
/// meta nor any other.
#[test]
fn the_retained_0_81_and_0_118_entrances_greet_and_frame_as_flow_0_78_4() {
    use crate::ordinary_081::{FromFlowId, Reply};
    use signal_flow_081 as old;
    let digest = |name: &str| pinned_0784(name).parse::<i64>().unwrap();
    assert_eq!(old::Input::contract_digest().0, digest("direct_ordinary_digest"));
    assert_eq!(FromFlowId::contract_digest().0, digest("tagged_ordinary_digest"));
    assert_eq!(
        ::retained_meta_118::Input::contract_digest().0,
        digest("direct_meta_digest")
    );
    let old_tagged_meta = digest("tagged_meta_digest");
    assert_ne!(meta::FromFlowId::contract_digest().0, old_tagged_meta);
    for current in [
        Input::contract_digest(),
        ordinary::FromFlowId::contract_digest(),
        meta_signal_flow::Input::contract_digest(),
    ] {
        assert_ne!(current.0, digest("direct_ordinary_digest"));
        assert_ne!(current.0, digest("tagged_ordinary_digest"));
        assert_ne!(current.0, old_tagged_meta);
    }

    let accepted = old::Output::SendAccepted(old::VisibleSendAcceptance {
        request_id: flow_ethos::RequestId("k7ph".into()),
        delivery_cursor: old::DeliveryCursor(9584),
        visible_delivery_state: old::VisibleDeliveryState::Queued,
    });
    let archived = |value: &[u8]| value.to_vec();
    assert_eq!(
        archived(
            &rkyv::to_bytes::<Error>(&FromFlowId {
                flow_id: FlowId("aaaaaa".into()),
                input: old::Input::Metaflows,
            })
            .unwrap()
        ),
        pinned_0784_bytes("tagged_request")
    );
    assert_eq!(
        archived(&rkyv::to_bytes::<Error>(&accepted).unwrap()),
        pinned_0784_bytes("direct_accepted")
    );
    assert_eq!(
        archived(&rkyv::to_bytes::<Error>(&Reply::Answered(accepted)).unwrap()),
        pinned_0784_bytes("tagged_accepted")
    );
    assert_eq!(
        archived(&rkyv::to_bytes::<Error>(&Reply::UnknownFlow(FlowId("absent".into()))).unwrap()),
        pinned_0784_bytes("tagged_unknown")
    );
}

/// Ordinary 0.81 peers, direct and tagged, send as Flow 0.78's CLI and MCP
/// did and read their acceptance in their own bytes, its cursor the
/// delivery id the Nexus queued it under. The expected bytes are archived by
/// the 0.81 crate from the queued facts; the pins above prove that crate and
/// the retained tagged frame archive as the real 0.78.4 build did.
#[test]
fn ordinary_0_81_peers_read_the_delivery_id_as_the_acceptance_cursor() {
    use crate::ordinary_081::{FromFlowId, Reply};
    use crate::store::logical_delivery::RecordsLogicalDeliveries;
    use signal_flow_081 as old;
    let fixture = NexusFixture::new();
    fixture.set_agents(vec![fixture.current_agent()]);
    fixture.register_with(FlowLifecycle::Active);
    let nexus = &fixture.nexus;
    let short = fixture.node();
    let a = signal_flow::Address {
        aspect: Aspect::Psyche,
        topic: flow_ethos::Topic("core".into()),
        model: Model::Opus,
    };
    nexus.store.seed_metaflow(flow_ethos::Metaflow {
        address: a.clone(),
        state: flow_ethos::State::Awake(short.flow_id.clone()),
        past: flow_ethos::Past(vec![]),
        queue: flow_ethos::Queue(vec![]),
    });
    let send = |text: &str| {
        old::Input::Send(old::TargetedRequest {
            target: flow_ethos::Target::Addressed(a.clone()),
            sendable_request: old::SendableRequest::Notice(text.into()),
        })
    };
    let queued_id = |request_id: &flow_ethos::RequestId| {
        nexus
            .store
            .metaflow(&a)
            .unwrap()
            .unwrap()
            .queue
            .0
            .into_iter()
            .find(|entry| &entry.request_id == request_id)
            .unwrap_or_else(|| panic!("request {request_id:?} is not queued at a"))
            .delivery_id
    };
    let expected = |request_id: &flow_ethos::RequestId| {
        old::Output::SendAccepted(old::VisibleSendAcceptance {
            request_id: request_id.clone(),
            delivery_cursor: old::DeliveryCursor(queued_id(request_id).0),
            visible_delivery_state: old::VisibleDeliveryState::Queued,
        })
    };
    // One exchange: the greeting the 0.81 peer sends, its request, and the
    // reply frame as it arrives.
    let exchange_raw = |greeting: signal::Handshake, request: Vec<u8>| {
        std::thread::scope(|scope| {
            let (peer, mut client) = UnixStream::pair().unwrap();
            let served = scope.spawn(|| Connection::accepted(peer).unwrap().serve_ordinary(nexus));
            client
                .write_frame(&rkyv::to_bytes::<Error>(&greeting).unwrap())
                .unwrap();
            assert_eq!(
                rkyv::from_bytes::<signal::HandshakeReceipt, Error>(&client.read_frame().unwrap())
                    .unwrap(),
                signal::HandshakeReceipt::Greeted(greeting.contract_digest)
            );
            client.write_frame(&request).unwrap();
            let reply = client.read_frame().unwrap();
            served.join().unwrap().unwrap();
            reply
        })
    };

    // Direct, as the 0.78 flow CLI and hooks greet.
    let reply = exchange_raw(
        old::Input::greeting(),
        rkyv::to_bytes::<Error>(&send("direct 0.81")).unwrap().to_vec(),
    );
    let old::Output::SendAccepted(direct) = rkyv::from_bytes::<old::Output, Error>(&reply).unwrap()
    else {
        panic!("a direct 0.81 Send is accepted");
    };
    assert_eq!(
        reply,
        rkyv::to_bytes::<Error>(&expected(&direct.request_id)).unwrap().to_vec()
    );

    // Tagged, as the 0.78 flow MCP beside a thread greets.
    let reply = exchange_raw(
        FromFlowId::greeting(),
        rkyv::to_bytes::<Error>(&FromFlowId {
            flow_id: short.flow_id.clone(),
            input: send("tagged 0.81"),
        })
        .unwrap()
        .to_vec(),
    );
    let Reply::Answered(old::Output::SendAccepted(tagged)) =
        rkyv::from_bytes::<Reply, Error>(&reply).unwrap()
    else {
        panic!("a tagged 0.81 Send is accepted");
    };
    assert_eq!(
        reply,
        rkyv::to_bytes::<Error>(&Reply::Answered(expected(&tagged.request_id)))
            .unwrap()
            .to_vec()
    );
    assert_ne!(queued_id(&direct.request_id), queued_id(&tagged.request_id));

    // A tagged flow id no flow is bound to is answered UnknownFlow.
    let reply = exchange_raw(
        FromFlowId::greeting(),
        rkyv::to_bytes::<Error>(&FromFlowId {
            flow_id: FlowId("absent".into()),
            input: old::Input::Metaflows,
        })
        .unwrap()
        .to_vec(),
    );
    assert_eq!(reply, pinned_0784_bytes("tagged_unknown"));

    // A later event takes a cursor of its own, past every acceptance.
    let moved = nexus
        .store
        .transition_logical_delivery(
            &queued_id(&direct.request_id),
            signal_flow::DeliveryState::Attempting,
        )
        .unwrap();
    assert!(moved.delivery_cursor.0 > tagged.delivery_cursor.0);
}
