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

#[test]
fn incumbent_meta_stream_starts_with_its_own_configuration_snapshot() {
    use ::incumbent_meta as old;
    let fixture = NexusFixture::new();
    let nexus = &fixture.nexus;
    let expected = exchange!(
        nexus,
        serve_meta,
        old::Input,
        old::Input::Configuration,
        old::Output
    );
    assert!(matches!(expected, old::Output::Configuration(_)));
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
        client
            .write_frame(&rkyv::to_bytes::<Error>(&old::Input::ObserveConfiguration).unwrap())
            .unwrap();
        assert_eq!(
            rkyv::from_bytes::<old::Output, Error>(&client.read_frame().unwrap()).unwrap(),
            expected
        );
        // Change only fixture metadata through a separate request, while
        // the original peer keeps its own negotiated stream.
        let change = old::ConfigurationChange::DefaultMinutes(
            flow_ethos_before_integer_delivery_ids::Minutes(45),
        );
        assert_eq!(
            exchange!(
                nexus,
                serve_meta,
                old::Input,
                old::Input::Configure(change.clone()),
                old::Output
            ),
            old::Output::Configured(change)
        );
        let observed =
            rkyv::from_bytes::<old::Output, Error>(&client.read_frame().unwrap()).unwrap();
        assert_ne!(observed, expected);
        let old::Output::Configuration(ref snapshot) = observed else {
            panic!("expected a changed incumbent Configuration");
        };
        assert_eq!(
            snapshot.configured_default_minutes.0,
            flow_ethos_before_integer_delivery_ids::Minutes(45)
        );
        assert_eq!(
            observed,
            exchange!(
                nexus,
                serve_meta,
                old::Input,
                old::Input::Configuration,
                old::Output
            )
        );
        // The client is local to the scope body: a failed read/assertion
        // drops it on unwind before scope joins the server's EOF watcher.
        drop(client);
        assert!(served.join().unwrap().is_err());
    });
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
        logical_delivery_id: flow_ethos_before_integer_delivery_ids::LogicalDeliveryId(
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
