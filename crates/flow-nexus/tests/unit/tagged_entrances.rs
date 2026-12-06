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

/// The declarations of an Ethos text, one per line with its comment dropped,
/// each as many times as it is written.
fn ethos_declarations(text: &str) -> std::collections::BTreeMap<String, usize> {
    let mut lines = std::collections::BTreeMap::new();
    for line in text.lines() {
        let declaration = line.split(';').next().unwrap_or_default().trim();
        if !declaration.is_empty() {
            *lines.entry(declaration.to_owned()).or_insert(0) += 1;
        }
    }
    lines
}

/// The declarations `text` writes more often than `other` does, sorted.
fn written_beyond(text: &str, other: &str) -> Vec<String> {
    let other = ethos_declarations(other);
    let mut beyond = Vec::new();
    for (declaration, count) in ethos_declarations(text) {
        let known = other.get(&declaration).copied().unwrap_or(0);
        for _ in known..count {
            beyond.push(declaration.clone());
        }
    }
    beyond
}

/// What signal-flow 0.81's Ethos text writes that the current one does not,
/// and the other way round: the one premise ordinary 0.81 and meta 0.118
/// both cross by. A variant whose type tree reaches none of these four
/// declarations crosses by its archive; the others are projected.
#[test]
fn the_signal_flow_0_81_text_differs_from_the_current_one_in_exactly_four_declarations() {
    assert_eq!(
        written_beyond(signal_flow_081::ETHOS, signal_flow::ETHOS),
        [
            "LeaveOut.[ ClaudeAiConnectors ConfiguredMcpServers AgentTool ExplorePlanAgents \
                FileTools WorkflowTool ScheduleWakeupTool ReportFindingsTool ListAgentsTool \
                CronTools WebTools DeferredTools SkillTool BundledSkills ClaudeMd \
                GitInstructions AttributionReminder UserSettings ToolSearch BashTool \
                CodexSkillListing CodexAgentsMd CodexCollaborationMode CodexEnvironmentContext \
                CodexPermissions CodexDeveloperInstructions ]",
            "LeaveOutRefusal.[ Indispensable.LeaveOut NeedsWorkflowLeftOut.LeaveOut \
                NotForHarness.LeaveOut ]",
            "SendAcceptance.{ DeliveryId RequestId DeliveryCursor DeliveryState }",
            "VisibleSendAcceptance.{ RequestId DeliveryCursor VisibleDeliveryState }",
            "flow_ethos:[ Aspect Address FlowId Request Context Verbatim SentBy QueueEntry \
                NativeInput DeliveryId Message Process ObservedMetaflow.Metaflow State Faculty \
                Key Model Topic Subaspect OrdinarySocketPath MetaSocketPath ModelName \
                HarnessKind Minutes AnswerableTask RequestId ResultPayload MessageSender \
                Target ] ]",
        ]
    );
    assert_eq!(
        written_beyond(signal_flow::ETHOS, signal_flow_081::ETHOS),
        [
            "LeaveOut.FeatureName",
            "LeaveOutRefusal.[ UnknownFeature.LeaveOut ]",
            "SendAcceptance.{ DeliveryId RequestId DeliveryState }",
            "VisibleSendAcceptance.{ RequestId DeliveryId VisibleDeliveryState }",
            "flow_ethos:[ Aspect Address FlowId Request Context Verbatim SentBy QueueEntry \
                NativeInput DeliveryId Message Process ObservedMetaflow.Metaflow State Faculty \
                Key Model Topic Subaspect OrdinarySocketPath MetaSocketPath ModelName \
                HarnessKind Minutes AnswerableTask RequestId ResultPayload MessageSender \
                Target FeatureName ] ]",
        ]
    );
}

/// Ordinary 0.81 crosses a variant by its archive unless its type tree
/// reaches one of the four declarations above, and projects the rest. The
/// variants that reach them, found by following the types of both Input and
/// Output transitively through the Ethos text, are StartProfile and Replace
/// of the Input, and of the Output SendAccepted, LaunchInspected,
/// LaunchPending, StartAmbiguous, StartRejected, RehearseRejected,
/// RefreshRejected, ReplaceRejected, SendsObserved, SendChanged,
/// DeliveriesObserved and SendsSnapshotted. The entrance's greeting is the
/// digest of its own text, as the real 0.78.4 build's was, and differs from
/// the current ordinary greeting and the current tagged ordinary greeting.
#[test]
fn the_ordinary_0_81_entrances_differ_only_in_the_declared_changes() {
    use crate::ordinary_081::FromFlowId;
    assert_eq!(
        <signal_flow_081::Input as Contracted>::contract_digest(),
        signal::Handshake::of_source(signal_flow_081::ETHOS).contract_digest
    );
    assert_ne!(
        <signal_flow_081::Input as Contracted>::contract_digest(),
        Input::contract_digest()
    );
    assert_eq!(
        FromFlowId::contract_digest(),
        signal::Handshake::of_source(&format!(
            "{}\n{}",
            <FromFlowId as Contracted>::CONTRACT_SOURCE,
            signal_flow_081::ETHOS
        ))
        .contract_digest
    );
    assert_ne!(
        FromFlowId::contract_digest(),
        ordinary::FromFlowId::contract_digest()
    );
}

/// Meta 0.118 crosses a payload whose whole type tree is declared identically
/// at both pins by its archive, and projects the rest, on a premise this test
/// pins: its Ethos text is meta 0.119's but for the declarations that name a
/// leave-out, a Codex tool group or a harness, and signal-flow 0.81's text is
/// the current one's but for the leave-out, its refusal, and the send
/// acceptance, which the test above pins. Each side's declarations, one per
/// line and comments dropped, differ by exactly the lines below: a later
/// change to either text is seen here before any payload is misread. Its greeting is still the digest of
/// its own text, and differs from the current meta greeting and the current
/// tagged meta greeting.
#[test]
fn the_meta_0_118_entrance_differs_only_in_the_declared_changes() {
    use ::retained_meta_118 as old;

    assert_eq!(
        written_beyond(old::ETHOS, meta_signal_flow::ETHOS),
        [
            "CodexToolGroup",
            "CodexToolGroup.CodexToolGroupName ]",
            "CodexToolGroup.CodexToolGroupName ]",
            "CodexToolGroupConfiguration ]",
            "CodexToolGroupConfiguration.{ Groups.Vector<CodexToolGroup>",
            "CodexToolGroups ]",
            "CodexToolGroupsLeftOut.{ Address Vector<CodexToolGroupName> }",
            "ConfigureRefusal.[ \
                ContextWarningConfigurationRefused.ContextWarningConfigurationRefusal \
                HandoverConfigurationRefused.HandoverConfigurationRefusal StoreRefused \
                DuplicateEntry CodexModelsOverlap TopicRefused.Topic \
                MinutesRefused.MinutesRefusal CountersRefused.CountersRefusal \
                RequestIdDrawsRefused AnnouncementTriesRefused UnknownPermaflow.Address \
                UnknownFeature.LeaveOut UnknownModule.ModuleIdentity CurriculumUnavailable \
                EndedTurnRetentionRefused EffortModelMismatch.Model \
                UndeclaredModelRange.ConfigureModel UnknownFaculty.Target NameTaken.Role \
                NameUnregistered.VariantName NameDiffers.DeclaredNameDiffers \
                VariantFixed.VariantName UnknownCodexToolGroup.CodexToolGroupName \
                CodexToolGroupNamed.CodexToolGroupName \
                CodexToolGroupNotForHarness.CodexToolGroupName ]",
            "Harness.HarnessKind",
            "Harness.HarnessProfile",
            "LeaveOut",
            "LeftOut.Vector<CodexToolGroupsLeftOut> }",
            "flow_ethos:[ Context Verbatim NativeInput QueueEntry OrdinarySocketPath \
                MetaSocketPath SourceRoot ClientPath Home ControlSocketPath CodexEndpoint \
                KeyName CommandSigil InterruptKeys SubmitKeys HarnessProfile HarnessProfiles \
                MetaAspects MessageNexusPath MessageNexusBinary Lease Subaspect Topic Model \
                Address DeliveryId RequestId Metaflow MetaflowState.State Lock Minutes Role \
                VariantName Target CodexServer FacultyId FacultyDirectoryEntry \
                CodexToolGroupName CodexToolGroup ] ]",
        ]
    );
    assert_eq!(
        written_beyond(meta_signal_flow::ETHOS, old::ETHOS),
        [
            "ConfigureRefusal.[ \
                ContextWarningConfigurationRefused.ContextWarningConfigurationRefusal \
                HandoverConfigurationRefused.HandoverConfigurationRefusal StoreRefused \
                DuplicateEntry CodexModelsOverlap TopicRefused.Topic \
                MinutesRefused.MinutesRefusal CountersRefused.CountersRefusal \
                RequestIdDrawsRefused AnnouncementTriesRefused UnknownPermaflow.Address \
                UnknownFeature.FeatureName UnknownModule.ModuleIdentity CurriculumUnavailable \
                EndedTurnRetentionRefused EffortModelMismatch.Model \
                UndeclaredModelRange.ConfigureModel UnknownFaculty.Target NameTaken.Role \
                NameUnregistered.VariantName NameDiffers.DeclaredNameDiffers \
                VariantFixed.VariantName ]",
            "Harness.HarnessFeatures",
            "Harness.HarnessName ]",
            "HarnessDeclarations ]",
            "HarnessDeclarations.Vector<HarnessFeatures>",
            "HarnessProfile.HarnessKind",
            "HarnessProfile.HarnessProfile",
            "Harnesses ]",
            "LeaveOut ]",
            "flow_ethos:[ Context Verbatim NativeInput QueueEntry OrdinarySocketPath \
                MetaSocketPath SourceRoot ClientPath Home ControlSocketPath CodexEndpoint \
                KeyName CommandSigil InterruptKeys SubmitKeys HarnessProfile HarnessProfiles \
                MetaAspects MessageNexusPath MessageNexusBinary Lease Subaspect Topic Model \
                Address DeliveryId RequestId Metaflow MetaflowState.State Lock Minutes Role \
                VariantName Target CodexServer FacultyId FacultyDirectoryEntry FeatureName \
                HarnessName HarnessFeatures ] ]",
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
            sent_by: signal_flow_081::SentBy::Unknown,
            address_option: None,
            request_digest: old::RequestDigest("digest".into()),
            visible_ordinary_send_outcome: old::VisibleOrdinarySendOutcome::Accepted(
                signal_flow_081::VisibleSendAcceptance {
                    request_id: signal_flow_081::RequestId("k7ph".into()),
                    delivery_cursor: signal_flow_081::DeliveryCursor(9584),
                    visible_delivery_state: signal_flow_081::VisibleDeliveryState::Queued,
                },
            ),
        },
        old::VisibleSendOutcomeRecord {
            process_option: None,
            sent_by: signal_flow_081::SentBy::Unknown,
            address_option: None,
            request_digest: old::RequestDigest("digest".into()),
            visible_ordinary_send_outcome: old::VisibleOrdinarySendOutcome::Sent(
                signal_flow_081::VisibleSendReceipt(signal_flow_081::RequestId("m2qa".into())),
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
            old::Input::ReadEvents(signal_flow_081::FlowId("absent".into())),
            old::Output
        ),
        old::Output::ReadEventsRejected(old::ReadEventsRejected_Data::UnknownFlow)
    );
}

/// A value of the other pin's type of the same declaration, restored from
/// the archive of this one: the way a test names a 0.118 value whose type
/// tree is declared identically at both pins.
macro_rules! restored {
    ($value:expr) => {
        rkyv::from_bytes::<_, Error>(&rkyv::to_bytes::<Error>($value).unwrap()).unwrap()
    };
}

/// A permaflow of a Model with no native model configured: its harness is
/// not yet known, so a leave-out of either harness is taken as declared.
fn a_permaflow_address_of_no_known_harness() -> signal_flow::Address {
    signal_flow::Address {
        aspect: signal_flow::Aspect::Field,
        topic: flow_ethos::Topic("flow".into()),
        model: signal_flow::Model::Terra,
    }
}

/// The 0.118 spelling of a permaflow declaration, its leave-outs the closed
/// variants of its enum.
fn old_permaflow(
    address: &signal_flow::Address,
    leave_outs: Vec<signal_flow_081::LeaveOut>,
) -> ::retained_meta_118::ConfigureMetaflow {
    use super::configuring::permaflow;
    let entry = permaflow(address.clone(), vec![]);
    ::retained_meta_118::ConfigureMetaflow {
        address: restored!(&entry.address),
        role: restored!(&entry.role),
        root_option: restored!(&entry.root_option),
        leave_outs: signal_flow_081::LeaveOuts(leave_outs),
        system_modules: restored!(&entry.system_modules),
        prompt_modules: restored!(&entry.prompt_modules),
        flow_kind: restored!(&entry.flow_kind),
        tool_set: restored!(&entry.tool_set),
        continuity: restored!(&entry.continuity),
        refresh_mode: restored!(&entry.refresh_mode),
        purpose: restored!(&entry.purpose),
        records: restored!(&entry.records),
        effort: restored!(&entry.effort),
    }
}

/// The configured Configuration as the current meta peer reads it.
fn current_configuration(nexus: &RunningNexus) -> meta_signal_flow::ConfigurationSnapshot {
    use crate::Dispatches;
    let meta_signal_flow::Output::Configuration(snapshot) =
        nexus.dispatch_meta(meta_signal_flow::Input::Configuration)
    else {
        panic!("the configured Nexus answers a Configuration");
    };
    snapshot
}

/// A 0.118 Configure.Permaflow names its leave-outs by the closed variants of
/// its enum, a Claude one and a Codex one, and is configured with the names
/// the Nexus reads them by: the variant's own name, the six Codex leave-outs
/// without their `Codex` prefix. Read back over 0.118, the Configuration
/// holds the same closed variants, and the Configure answers with them.
#[test]
fn a_meta_0_118_permaflow_is_configured_with_names_and_read_back_closed() {
    use super::configuring::ConfiguredStore;
    use crate::Dispatches;
    use crate::store::faculty_fixture::NamesFixtureFaculty;
    use ::retained_meta_118 as old;
    let fixture = ConfiguredStore::new();
    let nexus = fixture.open();
    let address = a_permaflow_address_of_no_known_harness();
    assert_eq!(
        nexus.dispatch_meta(meta_signal_flow::Input::Configure(
            meta_signal_flow::ConfigurationChange::Domains(vec![address.fixture_domain()])
        )),
        meta_signal_flow::Output::Configured(meta_signal_flow::ConfigurationChange::Domains(
            vec![address.fixture_domain()]
        ))
    );

    let declared = old_permaflow(
        &address,
        vec![
            signal_flow_081::LeaveOut::ClaudeMd,
            signal_flow_081::LeaveOut::CodexAgentsMd,
        ],
    );
    assert_eq!(
        exchange!(
            &nexus,
            serve_meta,
            old::Input,
            old::Input::Configure(old::ConfigurationChange::Permaflow(declared.clone())),
            old::Output
        ),
        old::Output::Configured(old::ConfigurationChange::Permaflow(declared.clone()))
    );

    // The Nexus holds the names, the Codex one without its prefix.
    let configured = current_configuration(&nexus)
        .configured_metaflows
        .0
        .into_iter()
        .find(|entry| entry.address == address)
        .expect("the permaflow is configured");
    assert_eq!(
        configured.leave_outs,
        signal_flow::LeaveOuts(vec![
            signal_flow::LeaveOut(flow_ethos::FeatureName("ClaudeMd".into())),
            signal_flow::LeaveOut(flow_ethos::FeatureName("AgentsMd".into())),
        ])
    );

    // A 0.118 peer reads the closed variants back.
    let old::Output::Configuration(snapshot) = exchange!(
        &nexus,
        serve_meta,
        old::Input,
        old::Input::Configuration,
        old::Output
    ) else {
        panic!("a 0.118 peer reads the Configuration");
    };
    let old_address: signal_flow_081::Address = restored!(&address);
    let read = snapshot
        .configured_metaflows
        .0
        .into_iter()
        .find(|entry| entry.address == old_address)
        .expect("the permaflow is read back");
    assert_eq!(read, declared);
}

/// A Codex tool group is a 0.118 declaration the current contract has no
/// word for: declared, removed, or added to or removed from a permaflow as
/// an element, it is refused before any effect, as is the read of every
/// group. The request is read as nothing, the connection ends with no reply
/// frame, and the configuration stays as it was.
#[test]
fn a_meta_0_118_codex_tool_group_is_refused_before_effect() {
    use super::configuring::ConfiguredStore;
    use crate::retained_meta_118::ReadsMeta118Request;
    use ::retained_meta_118 as old;
    use retained_flow_ethos_harness_features as frozen;
    let fixture = ConfiguredStore::new();
    let nexus = fixture.open();
    let before = current_configuration(&nexus);
    let sends_before = nexus.store.read_send_outcomes().unwrap().len();
    let address = a_permaflow_address_of_no_known_harness();
    let name = || frozen::CodexToolGroupName("Plan".into());
    for (request, refusal) in [
        (
            old::Input::Configure(old::ConfigurationChange::CodexToolGroup(
                frozen::CodexToolGroup {
                    codex_tool_group_name: name(),
                    codex_setting_vector: vec![],
                },
            )),
            "meta 0.118 has no ConfigurationChange.CodexToolGroup reply",
        ),
        (
            old::Input::Configure(old::ConfigurationChange::Amend(old::Amend_Data {
                address: restored!(&address),
                change: old::Change::Add(old::Element::CodexToolGroup(name())),
            })),
            "meta 0.118 has no Element.CodexToolGroup reply",
        ),
        (
            old::Input::Configure(old::ConfigurationChange::Amend(old::Amend_Data {
                address: restored!(&address),
                change: old::Change::Remove(old::Element::CodexToolGroup(name())),
            })),
            "meta 0.118 has no Element.CodexToolGroup reply",
        ),
        (
            old::Input::Remove(old::Removal::CodexToolGroup(name())),
            "meta 0.118 has no Removal.CodexToolGroup reply",
        ),
        (
            old::Input::CodexToolGroups,
            "meta 0.118 contract's CodexToolGroups has no current counterpart",
        ),
    ] {
        let frame = rkyv::to_bytes::<Error>(&request).unwrap();
        assert_eq!(
            frame.as_slice().read_meta_118_request(),
            Err(refusal.to_owned())
        );
        std::thread::scope(|scope| {
            let (peer, mut client) = UnixStream::pair().unwrap();
            client
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let served = scope.spawn(|| Connection::accepted(peer).unwrap().serve_meta(&nexus));
            client
                .write_frame(&rkyv::to_bytes::<Error>(&old::Input::greeting()).unwrap())
                .unwrap();
            assert_eq!(
                rkyv::from_bytes::<signal::HandshakeReceipt, Error>(&client.read_frame().unwrap())
                    .unwrap(),
                signal::HandshakeReceipt::Greeted(old::Input::contract_digest())
            );
            client.write_frame(&frame).unwrap();
            assert!(client.read_frame().is_err(), "{refusal} is answered by no frame");
            drop(client);
            assert_eq!(served.join().unwrap(), Err(refusal.to_owned()));
        });
    }
    assert_eq!(current_configuration(&nexus), before);
    assert_eq!(nexus.store.read_send_outcomes().unwrap().len(), sends_before);
}

/// What 0.118 calls a Harness is a HarnessProfile now, declared or removed.
#[test]
fn a_meta_0_118_harness_is_read_as_a_harness_profile() {
    use crate::retained_meta_118::ReadsMeta118Request;
    use ::retained_meta_118 as old;
    let profile = flow_ethos::HarnessProfile {
        harness_kind: flow_ethos::HarnessKind::Codex,
        command_sigil_vector: vec![flow_ethos::CommandSigil("/".into())],
        interrupt_keys: flow_ethos::InterruptKeys(vec![flow_ethos::KeyName("C-c".into())]),
        submit_keys: flow_ethos::SubmitKeys(vec![flow_ethos::KeyName("Enter".into())]),
    };
    let read = |request: old::Input| {
        rkyv::to_bytes::<Error>(&request)
            .unwrap()
            .as_slice()
            .read_meta_118_request()
    };
    assert_eq!(
        read(old::Input::Configure(old::ConfigurationChange::Harness(restored!(&profile)))),
        Ok(meta_signal_flow::Input::Configure(
            meta_signal_flow::ConfigurationChange::HarnessProfile(profile)
        ))
    );
    assert_eq!(
        read(old::Input::Remove(old::Removal::Harness(
            signal_flow_081::HarnessKind::Claude
        ))),
        Ok(meta_signal_flow::Input::Remove(
            meta_signal_flow::Removal::HarnessProfile(signal_flow::HarnessKind::Claude)
        ))
    );
    // An unchanged request still crosses by its archive.
    assert_eq!(
        read(old::Input::Remove(old::Removal::Refresh(signal_flow_081::ModelName(
            "claude-fable-5-2".into()
        )))),
        Ok(meta_signal_flow::Input::Remove(meta_signal_flow::Removal::Refresh(
            signal_flow::ModelName("claude-fable-5-2".into())
        )))
    );
}

/// A feature name no 0.118 leave-out is written for has no 0.118 spelling:
/// the Configuration that holds it is a typed projection failure, in the
/// words of the contract, and nothing is written for the peer, not a
/// misread. A reply that holds no such name is still written, and the
/// current peer reads the name as it was configured.
#[test]
fn a_feature_name_with_no_0_118_variant_fails_the_0_118_configuration_reply() {
    use super::configuring::{ConfiguredStore, permaflow};
    use crate::Dispatches;
    use crate::retained_meta_118::EncodesMeta118Reply;
    use crate::store::faculty_fixture::NamesFixtureFaculty;
    use meta_signal_flow::ConfigurationChange;
    use ::retained_meta_118 as old;
    let fixture = ConfiguredStore::new();
    let nexus = fixture.open();
    let address = a_permaflow_address_of_no_known_harness();
    let configured = |change: ConfigurationChange| {
        assert_eq!(
            nexus.dispatch_meta(meta_signal_flow::Input::Configure(change.clone())),
            meta_signal_flow::Output::Configured(change)
        );
    };
    configured(ConfigurationChange::Domains(vec![address.fixture_domain()]));
    let unlisted = || signal_flow::LeaveOut(flow_ethos::FeatureName("PlanMode".into()));
    let entry = permaflow(address.clone(), vec![unlisted()]);
    configured(ConfigurationChange::Permaflow(entry));

    let configuration = nexus.dispatch_meta(meta_signal_flow::Input::Configuration);
    assert!(matches!(&configuration, meta_signal_flow::Output::Configuration(_)));
    assert_eq!(
        configuration.meta_118_reply(),
        Err("meta 0.118 has no LeaveOut.UndeclaredInOldWire reply".to_owned())
    );
    // Echoing the same Configure back, and a refusal of it, are no better.
    let echoed = nexus.dispatch_meta(meta_signal_flow::Input::Configure(
        ConfigurationChange::Permaflow(permaflow(address.clone(), vec![unlisted()])),
    ));
    assert_eq!(
        echoed.meta_118_reply(),
        Err("meta 0.118 has no LeaveOut.UndeclaredInOldWire reply".to_owned())
    );
    assert_eq!(
        meta_signal_flow::Output::ConfigureRefused(
            meta_signal_flow::ConfigureRefusal::UnknownFeature(flow_ethos::FeatureName(
                "PlanMode".into()
            ))
        )
        .meta_118_reply(),
        Err("meta 0.118 has no LeaveOut.UndeclaredInOldWire reply".to_owned())
    );
    // A name the old enum spells is refused as the old enum spells it.
    let named = meta_signal_flow::Output::ConfigureRefused(
        meta_signal_flow::ConfigureRefusal::UnknownFeature(flow_ethos::FeatureName(
            "SkillListing".into(),
        )),
    );
    assert_eq!(
        rkyv::from_bytes::<old::Output, Error>(&named.meta_118_reply().unwrap()).unwrap(),
        old::Output::ConfigureRefused(old::ConfigureRefusal::UnknownFeature(
            signal_flow_081::LeaveOut::CodexSkillListing
        ))
    );
    // The declarations of a harness have no 0.118 spelling.
    assert_eq!(
        meta_signal_flow::Output::HarnessDeclarations(meta_signal_flow::HarnessDeclarations(
            vec![]
        ))
        .meta_118_reply(),
        Err("meta 0.118 contract's HarnessDeclarations has no current counterpart".to_owned())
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
        request_id: old::RequestId("k7ph".into()),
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
            target: old::Target::Addressed(restored!(&a)),
            sendable_request: old::SendableRequest::Notice(text.into()),
        })
    };
    // The Nexus holds the id as its own RequestId, and the 0.81 peer reads it
    // as its own: they are one String.
    let queued_id = |request_id: &old::RequestId| {
        nexus
            .store
            .metaflow(&a)
            .unwrap()
            .unwrap()
            .queue
            .0
            .into_iter()
            .find(|entry| entry.request_id.0 == request_id.0)
            .unwrap_or_else(|| panic!("request {request_id:?} is not queued at a"))
            .delivery_id
    };
    let expected = |request_id: &old::RequestId| {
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

/// One exchange on the ordinary socket with the greeting a peer sends, its
/// request frame, and the reply frame as it arrives.
fn ordinary_exchange(nexus: &RunningNexus, greeting: signal::Handshake, request: &[u8]) -> Vec<u8> {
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
        client.write_frame(request).unwrap();
        let reply = client.read_frame().unwrap();
        served.join().unwrap().unwrap();
        reply
    })
}

/// A feature name, as the current contract spells a leave-out.
fn leave_out_named(name: &str) -> signal_flow::LeaveOut {
    signal_flow::LeaveOut(flow_ethos::FeatureName(name.into()))
}

/// The leave-outs of the pinned values, [ClaudeMd, CodexPermissions] on the
/// old wire, as the Nexus names them: the variant's own name, the Codex one
/// without its prefix.
fn pinned_leave_out_names() -> signal_flow::LeaveOuts {
    signal_flow::LeaveOuts(vec![
        leave_out_named("ClaudeMd"),
        leave_out_named("Permissions"),
    ])
}

/// Ordinary 0.81 bytes the real Flow 0.78.4 build wrote, carrying leave-outs,
/// read through the direct and the tagged entrance, and the current replies
/// projected through each, are the pinned bytes the 0.78.4 build wrote of
/// the same values. The pins are the archives of a 0.78.4 build with its own
/// flow-ethos, not of the frozen crate this tree holds.
#[test]
fn the_real_0_78_4_ordinary_leave_out_bytes_read_as_current_names_and_current_replies_archive_to_them()
{
    use crate::ordinary_081::{FromFlowId, ProjectsOutput081, ReadsInput081, Reply};
    use signal_flow_081 as old;

    // An input: StartProfile and Replace, direct, and StartProfile tagged.
    let held_leave_outs = old::LeaveOuts(vec![old::LeaveOut::ClaudeMd, old::LeaveOut::CodexPermissions]);
    for (pin, replaces) in [
        ("direct_start_profile_leave_outs", false),
        ("direct_replace_leave_outs", true),
        ("tagged_start_profile_leave_outs", false),
    ] {
        let bytes = pinned_0784_bytes(pin);
        let input = if pin.starts_with("tagged") {
            let tagged = rkyv::from_bytes::<FromFlowId, Error>(&bytes).unwrap();
            assert_eq!(tagged.flow_id, FlowId("aaaaaa".into()));
            tagged.input
        } else {
            rkyv::from_bytes::<old::Input, Error>(&bytes).unwrap()
        };
        // The frozen crate reads the 0.78.4 bytes as the leave-outs they hold.
        let (old::Input::StartProfile(held) | old::Input::Replace(held)) = &input else {
            panic!("{pin} is a StartProfile or a Replace");
        };
        assert_eq!(held.leave_outs_option, Some(held_leave_outs.clone()), "{pin}");
        // Through the entrance, the current names, and the rest of the profile.
        let (is_replace, profile) = match input.current_input().unwrap() {
            Input::StartProfile(profile) => (false, profile),
            Input::Replace(profile) => (true, profile),
            other => panic!("{pin} is read as {other:?}"),
        };
        assert_eq!(is_replace, replaces, "{pin}");
        assert_eq!(profile.leave_outs_option, Some(pinned_leave_out_names()), "{pin}");
        assert_eq!(
            profile.launch_request_id,
            signal_flow::LaunchRequestId("pinl".into())
        );
        assert_eq!(profile.model_name, flow_ethos::ModelName("pin-model".into()));
        assert_eq!(
            profile.address,
            signal_flow::Address {
                aspect: Aspect::Psyche,
                topic: flow_ethos::Topic("core".into()),
                model: Model::Opus,
            }
        );
    }

    // An output: the current refusals, each through both entrances.
    let direct = |output: &Output| {
        rkyv::to_bytes::<Error>(&output.output_081().unwrap())
            .unwrap()
            .to_vec()
    };
    let tagged = |output: &Output| {
        rkyv::to_bytes::<Error>(&Reply::Answered(output.output_081().unwrap()))
            .unwrap()
            .to_vec()
    };
    let rejected = |name: &str| {
        Output::StartRejected(StartRejection::LeaveOutRefused(
            signal_flow::LeaveOutRefusal::UnknownFeature(leave_out_named(name)),
        ))
    };
    // An unknown Codex feature is the old wire's refusal of a leave-out of
    // the other harness, under the old variant's own name.
    let not_for_harness = rejected("Permissions");
    assert_eq!(
        direct(&not_for_harness),
        pinned_0784_bytes("direct_start_rejected_not_for_harness_codex_permissions")
    );
    assert_eq!(
        tagged(&not_for_harness),
        pinned_0784_bytes("tagged_start_rejected_not_for_harness_codex_permissions")
    );
    assert_eq!(
        rkyv::from_bytes::<old::Output, Error>(&direct(&not_for_harness)).unwrap(),
        old::Output::StartRejected(old::StartRejection::LeaveOutRefused(
            old::LeaveOutRefusal::NotForHarness(old::LeaveOut::CodexPermissions)
        ))
    );
    // A delivery whose retry holds the refusal.
    let changed = Output::SendChanged(signal_flow::VisibleDeliverySnapshot {
        request_id: flow_ethos::RequestId("k7ph".into()),
        delivery_cursor: signal_flow::DeliveryCursor(9584),
        visible_sender: signal_flow::VisibleSender::Unbound,
        address: signal_flow::Address {
            aspect: Aspect::Psyche,
            topic: flow_ethos::Topic("core".into()),
            model: Model::Opus,
        },
        visible_delivery_state: signal_flow::VisibleDeliveryState::Retryable(
            signal_flow::RetryCause::WakeRefused(StartRejection::LeaveOutRefused(
                signal_flow::LeaveOutRefusal::UnknownFeature(leave_out_named("Permissions")),
            )),
        ),
    });
    assert_eq!(
        direct(&changed),
        pinned_0784_bytes("direct_send_changed_not_for_harness_codex_permissions")
    );
    assert_eq!(
        tagged(&changed),
        pinned_0784_bytes("tagged_send_changed_not_for_harness_codex_permissions")
    );

    // Indispensable is a word of the old wire the current contract has no
    // word for. The frozen crate reads the 0.78.4 bytes as what they hold, no
    // current refusal is ever written as it, and its bytes are not read as a
    // current feature of that name.
    let indispensable = pinned_0784_bytes("direct_start_rejected_indispensable_agent_tool");
    assert_eq!(
        rkyv::from_bytes::<old::Output, Error>(&indispensable).unwrap(),
        old::Output::StartRejected(old::StartRejection::LeaveOutRefused(
            old::LeaveOutRefusal::Indispensable(old::LeaveOut::AgentTool)
        ))
    );
    let agent_tool = rejected("AgentTool");
    assert_ne!(direct(&agent_tool), indispensable);
    assert_eq!(
        rkyv::from_bytes::<old::Output, Error>(&direct(&agent_tool)).unwrap(),
        old::Output::StartRejected(old::StartRejection::LeaveOutRefused(
            old::LeaveOutRefusal::NotForHarness(old::LeaveOut::AgentTool)
        ))
    );
    assert_ne!(
        tagged(&agent_tool),
        pinned_0784_bytes("tagged_start_rejected_indispensable_agent_tool")
    );
    assert!(
        !matches!(
            rkyv::from_bytes::<Output, Error>(&indispensable),
            Ok(Output::StartRejected(StartRejection::LeaveOutRefused(
                signal_flow::LeaveOutRefusal::UnknownFeature(name)
            ))) if name == leave_out_named("AgentTool")
        ),
        "the old Indispensable is not read as the current unknown feature"
    );
}

/// Meta 0.118 bytes the real Flow 0.78.4 build wrote, carrying leave-outs,
/// read through the direct meta 0.118 entrance, and the current replies
/// projected through it, are the pinned bytes the 0.78.4 build wrote of the
/// same values.
#[test]
fn the_real_0_78_4_meta_leave_out_bytes_read_as_current_names_and_current_replies_archive_to_them()
{
    use crate::retained_meta_118::{EncodesMeta118Reply, ReadsMeta118Request};
    use ::retained_meta_118 as old;

    // Configure.Permaflow.
    let request = pinned_0784_bytes("meta_configure_permaflow_leave_outs");
    let old::Input::Configure(old::ConfigurationChange::Permaflow(held)) =
        rkyv::from_bytes::<old::Input, Error>(&request).unwrap()
    else {
        panic!("the pinned request is a 0.118 Configure.Permaflow");
    };
    assert_eq!(
        held.leave_outs,
        signal_flow_081::LeaveOuts(vec![
            signal_flow_081::LeaveOut::ClaudeMd,
            signal_flow_081::LeaveOut::CodexPermissions,
        ])
    );
    let meta_signal_flow::Input::Configure(meta_signal_flow::ConfigurationChange::Permaflow(
        permaflow,
    )) = request.as_slice().read_meta_118_request().unwrap()
    else {
        panic!("the pinned request is read as a Configure.Permaflow");
    };
    assert_eq!(permaflow.leave_outs, pinned_leave_out_names());
    assert_eq!(permaflow.address.topic, flow_ethos::Topic("core".into()));
    assert_eq!(permaflow.purpose, meta_signal_flow::Purpose("pin".into()));

    // The Configured and the Configuration replies that hold the permaflow.
    assert_eq!(
        meta_signal_flow::Output::Configured(meta_signal_flow::ConfigurationChange::Permaflow(
            permaflow.clone()
        ))
        .meta_118_reply()
        .unwrap(),
        pinned_0784_bytes("meta_configured_permaflow_leave_outs")
    );
    let pinned = pinned_0784_bytes("meta_configuration_permaflow_leave_outs");
    let old::Output::Configuration(mut snapshot) =
        rkyv::from_bytes::<old::Output, Error>(&pinned).unwrap()
    else {
        panic!("the pinned reply is a 0.118 Configuration");
    };
    assert_eq!(snapshot.configured_metaflows.0, vec![held]);
    // The rest of the snapshot is declared identically at both pins: it
    // crosses by its archive, with no permaflow to carry a leave-out.
    snapshot.configured_metaflows = old::ConfiguredMetaflows(vec![]);
    let mut current_snapshot: meta_signal_flow::ConfigurationSnapshot =
        rkyv::from_bytes::<_, Error>(&rkyv::to_bytes::<Error>(&snapshot).unwrap()).unwrap();
    current_snapshot.configured_metaflows =
        meta_signal_flow::ConfiguredMetaflows(vec![permaflow]);
    assert_eq!(
        meta_signal_flow::Output::Configuration(current_snapshot)
            .meta_118_reply()
            .unwrap(),
        pinned
    );

    // ConfigureRefused: an unknown feature, as the leave-out of its name.
    assert_eq!(
        meta_signal_flow::Output::ConfigureRefused(
            meta_signal_flow::ConfigureRefusal::UnknownFeature(flow_ethos::FeatureName(
                "Permissions".into()
            ))
        )
        .meta_118_reply()
        .unwrap(),
        pinned_0784_bytes("meta_configure_refused_unknown_feature_codex_permissions")
    );
}

/// An ordinary 0.81 peer sends a StartProfile that names a leave-out as the
/// old wire writes it, on the direct and the tagged entrance. The Nexus reads
/// it, and, since no Start of its address came first, refuses it before any
/// effect, answering in the old wire's own bytes, as the 0.81 crate archives
/// them. (The refusal of the leave-out itself, which follows the Start, is
/// pinned to the real 0.78.4 bytes above.)
#[test]
fn ordinary_0_81_peers_start_profile_with_old_leave_outs_is_read_and_answered_in_their_words() {
    use crate::ordinary_081::{FromFlowId, Reply};
    use crate::store::ReadsLaunchAttempt;
    use signal_flow_081 as old;
    let fixture = NexusFixture::new();
    fixture.set_agents(vec![fixture.current_agent()]);
    fixture.register_with(FlowLifecycle::Active);
    let nexus = &fixture.nexus;
    let bound = fixture.node().flow_id.clone();
    // The tagged peer is a flow bound to its Address.
    nexus.store.seed_metaflow(flow_ethos::Metaflow {
        address: signal_flow::Address {
            aspect: Aspect::Psyche,
            topic: flow_ethos::Topic("core".into()),
            model: Model::Opus,
        },
        state: flow_ethos::State::Awake(bound.clone()),
        past: flow_ethos::Past(vec![]),
        queue: flow_ethos::Queue(vec![]),
    });
    let launch = fixture.staged_launch("old-claude-leave-out", None);
    let current = &launch.profile;
    let profile = old::LaunchProfile {
        launch_request_id: restored!(&current.launch_request_id),
        system_modules: restored!(&current.system_modules),
        prompt_modules: restored!(&current.prompt_modules),
        remembering: restored!(&current.remembering),
        address: restored!(&current.address),
        model_name: restored!(&current.model_name),
        effort: restored!(&current.effort),
        flow_id_option: restored!(&current.flow_id_option),
        herdr_session_name: restored!(&current.herdr_session_name),
        leave_outs_option: Some(old::LeaveOuts(vec![old::LeaveOut::ClaudeMd])),
        flow_kind: restored!(&current.flow_kind),
        tool_set: restored!(&current.tool_set),
        instruction_prompt: restored!(&current.instruction_prompt),
    };
    let refused = old::Output::StartRejected(old::StartRejection::StartRequired);

    // Direct, as the 0.78 flow CLI and hooks greet.
    let reply = ordinary_exchange(
        nexus,
        old::Input::greeting(),
        &rkyv::to_bytes::<Error>(&old::Input::StartProfile(profile.clone())).unwrap(),
    );
    assert_eq!(
        rkyv::from_bytes::<old::Output, Error>(&reply).unwrap(),
        refused
    );
    assert_eq!(reply, rkyv::to_bytes::<Error>(&refused).unwrap().to_vec());

    // Tagged, as the 0.78 flow MCP beside a thread greets.
    let reply = ordinary_exchange(
        nexus,
        FromFlowId::greeting(),
        &rkyv::to_bytes::<Error>(&FromFlowId {
            flow_id: bound,
            input: old::Input::StartProfile(profile),
        })
        .unwrap(),
    );
    let Reply::Answered(answered) = rkyv::from_bytes::<Reply, Error>(&reply).unwrap() else {
        panic!("a tagged 0.81 StartProfile is answered");
    };
    assert_eq!(answered, refused);
    assert_eq!(
        reply,
        rkyv::to_bytes::<Error>(&Reply::Answered(refused))
            .unwrap()
            .to_vec()
    );
    assert_eq!(
        nexus.store.launch_attempt("old-claude-leave-out").unwrap(),
        None,
        "no launch was reserved"
    );
}

/// The ordinary Outputs whose tree reaches a leave-out or its refusal, as one
/// namespace spells them: `$ns` is the crate (`signal_flow` or
/// `signal_flow_081`), `$leave_outs` the leave-outs of every profile, and
/// `$rejection` a StartRejection that refuses a leave-out.
macro_rules! leave_out_bearing_outputs {
    ($ns:ident, $leave_outs:expr, $rejection:expr) => {{
        use $ns as ns;
        let address = || ns::Address {
            aspect: ns::Aspect::Psyche,
            topic: ns::Topic("core".into()),
            model: ns::Model::Opus,
        };
        let launch_request_id = || ns::LaunchRequestId("pinl".into());
        let profile = || ns::LaunchProfile {
            launch_request_id: launch_request_id(),
            system_modules: ns::SystemModules(vec![ns::ModuleIdentity("spirit:core:0".into())]),
            prompt_modules: ns::PromptModules(vec![]),
            remembering: ns::Remembering::Predecessors(ns::RememberingDepth(1)),
            address: address(),
            model_name: ns::ModelName("pin-model".into()),
            effort: ns::Effort("high".into()),
            flow_id_option: None,
            herdr_session_name: ns::HerdrSessionName("pin".into()),
            leave_outs_option: Some($leave_outs),
            flow_kind: ns::FlowKind::Regular,
            tool_set: ns::ToolSet::Default,
            instruction_prompt: ns::InstructionPrompt("".into()),
        };
        let pane = || ns::HerdrPaneBinding {
            launch_request_id: launch_request_id(),
            herdr_session_name: ns::HerdrSessionName("pin".into()),
            herdr_agent_name: ns::HerdrAgentName("agent".into()),
            herdr_workspace_id: ns::HerdrWorkspaceId("workspace".into()),
            herdr_pane_id: ns::HerdrPaneId("w1:p1".into()),
            herdr_terminal_id: ns::HerdrTerminalId("terminal".into()),
        };
        let intent = || ns::PromptDeliveryIntent {
            launch_request_id: launch_request_id(),
            prompt_sha256: ns::PromptSha256("sha".into()),
            flow_id: ns::FlowId("aaaaaa".into()),
            native_session_id: ns::NativeSessionId("session".into()),
            harness_kind: ns::HarnessKind::Codex,
            model_name: ns::ModelName("pin-model".into()),
            effort: ns::Effort("high".into()),
            prompt_sha256_vector: vec![ns::PromptSha256("sha".into())],
            parts_submitted: ns::PartsSubmitted(1),
            stops_reported: ns::StopsReported(0),
            leave_outs: $leave_outs,
            herdr_pane_binding: pane(),
            native_transcript_boundary: ns::NativeTranscriptBoundary::Absent(
                ns::NativeTranscriptAbsence {
                    native_session_id: ns::NativeSessionId("session".into()),
                    harness_kind: ns::HarnessKind::Codex,
                    transcript_root_device: ns::TranscriptRootDevice("1".into()),
                    transcript_root_inode: ns::TranscriptRootInode("2".into()),
                },
            ),
        };
        let attempt = || ns::LaunchAttempt {
            launch_request_id: launch_request_id(),
            launch_profile: profile(),
            prompt_sha256: ns::PromptSha256("sha".into()),
            origin: ns::Origin::Unbound,
            launch_attempt_phase: ns::LaunchAttemptPhase::PromptIntentRecorded,
            native_launch_intent_option: None,
            native_launch_binding_option: None,
            registration_acknowledgement_option: None,
            prompt_delivery_intent_option: Some(intent()),
            prompt_delivery_result_option: Some(ns::PromptDeliveryResult::Ambiguous(intent())),
        };
        let replace_refused = || ns::ReplaceRejection::LaunchRefused($rejection);
        let snapshot = || ns::VisibleDeliverySnapshot {
            request_id: ns::RequestId("k7ph".into()),
            delivery_cursor: ns::DeliveryCursor(9584),
            visible_sender: ns::VisibleSender::Unbound,
            address: address(),
            visible_delivery_state: ns::VisibleDeliveryState::Retryable(
                ns::RetryCause::WakeRefused($rejection),
            ),
        };
        let observation = || ns::VisibleSendObservation {
            store_identity: ns::StoreIdentity("store".into()),
            delivery_cursor: ns::DeliveryCursor(9584),
            visible_delivery_snapshot_vector: vec![snapshot()],
        };
        vec![
            ns::Output::LaunchInspected(ns::LaunchInspection {
                launch_attempt: attempt(),
                launch_status_outcome_option: Some(ns::LaunchStatusOutcome::ReplaceRejected(
                    replace_refused(),
                )),
                flow_node_option: None,
            }),
            ns::Output::LaunchPending(attempt()),
            ns::Output::StartAmbiguous(intent()),
            ns::Output::StartRejected($rejection),
            ns::Output::RehearseRejected($rejection),
            ns::Output::ReplaceRejected(replace_refused()),
            ns::Output::RefreshRejected(ns::RefreshRejection::SuccessorRefused(replace_refused())),
            ns::Output::SendsObserved(observation()),
            ns::Output::DeliveriesObserved(observation()),
            ns::Output::SendsSnapshotted(observation()),
            ns::Output::SendChanged(snapshot()),
        ]
    }};
}

/// Every ordinary Output whose tree reaches a leave-out or its refusal, with
/// the current leave-out names and the current refusal, is answered as the
/// 0.81 crate would write the same facts with its closed leave-outs and its
/// NotForHarness refusal; the tagged entrance wraps the same value.
#[test]
fn every_ordinary_0_81_output_that_reaches_a_leave_out_is_projected_to_the_old_words() {
    use crate::ordinary_081::ProjectsOutput081;
    let current = leave_out_bearing_outputs!(
        signal_flow,
        pinned_leave_out_names(),
        StartRejection::LeaveOutRefused(signal_flow::LeaveOutRefusal::UnknownFeature(
            leave_out_named("Permissions")
        ))
    );
    let old = leave_out_bearing_outputs!(
        signal_flow_081,
        signal_flow_081::LeaveOuts(vec![
            signal_flow_081::LeaveOut::ClaudeMd,
            signal_flow_081::LeaveOut::CodexPermissions,
        ]),
        signal_flow_081::StartRejection::LeaveOutRefused(
            signal_flow_081::LeaveOutRefusal::NotForHarness(
                signal_flow_081::LeaveOut::CodexPermissions
            )
        )
    );
    assert_eq!(current.len(), 11);
    for (current, old) in current.iter().zip(old) {
        assert_eq!(current.output_081().unwrap(), old, "{current:?}");
    }
    // A current feature the old wire has no word for is no reply.
    let undeclared = Output::StartRejected(StartRejection::LeaveOutRefused(
        signal_flow::LeaveOutRefusal::UnknownFeature(leave_out_named("Brand")),
    ));
    assert_eq!(
        undeclared.output_081(),
        Err("ordinary 0.81 has no LeaveOut.UndeclaredInOldWire reply".to_owned())
    );
}
