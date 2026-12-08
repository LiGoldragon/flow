use super::*;
use crate::generated::memory::{
    NativeHistoryAnchor, NativeRequestId, QueueDeliveryAttempt, QueueDeliveryPhase, ThreadId,
};
use crate::store::delivery_record_key::KeysDeliveryRecord;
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

/// The retained 0.79 MCP greets as an external caller, not as a local seat.
#[test]
fn caller_only_079_sends_and_pulls_without_owning_a_seat() {
    use super::queue_operations::{at, delivered, running};
    use crate::ordinary_079::{FromFlowId, Reply};
    use crate::retained_ordinary::ProjectsToOld;
    use crate::store::logical_delivery::{
        RecordsLogicalDeliveries, SimplifiedReplyBinding, SimplifiedReplyDestination,
    };
    use crate::store::metaflow::ReadsCallerBinding;
    use crate::store::reminder::RecordsReminders;
    use signal_flow_079 as old;

    let fixture = NexusFixture::new();
    let nexus = &fixture.nexus;
    let receiver = at("receivesRequests");
    let external = at("externalSender");
    let caller = meta_signal_flow::CallerOnlyIdentity {
        flow_id: FlowId("ca11e0".into()),
        address: external.clone(),
    };
    // Even a second operator-admitted caller of the same address cannot pull
    // this FlowId's answer.
    let other = meta_signal_flow::CallerOnlyIdentity {
        flow_id: FlowId("ca11e1".into()),
        address: external.clone(),
    };
    running(&fixture, &receiver);
    let admin = |input| {
        exchange!(
            nexus,
            serve_meta,
            meta_signal_flow::Input,
            input,
            meta_signal_flow::Output
        )
    };
    let tagged = |caller: &meta_signal_flow::CallerOnlyIdentity, input| match exchange!(
        nexus,
        serve_ordinary,
        FromFlowId,
        FromFlowId {
            flow_id: old::FlowId(caller.flow_id.0.clone()),
            input,
        },
        Reply
    ) {
        Reply::Answered(output) => Ok(output),
        Reply::UnknownFlow(id) => Err(id),
    };
    let send = |address: &signal_flow::Address, request| {
        old::Input::Send(old::SendRequest {
            address: address.to_old().unwrap(),
            sendable_message: old::SendableMessage::Soft(request),
        })
    };
    let answer = |id: &flow_ethos::RequestId| old::Input::Answer(old::RequestId(id.0.clone()));
    let unknown_answer = Ok(old::Output::AnswerRejected(
        old::AnswerRejection::UnknownRequest,
    ));
    let refused = Ok(old::Output::Refused(old::Refusal::Unresolved));

    assert_eq!(
        tagged(&caller, old::Input::Hot),
        Err(old::FlowId(caller.flow_id.0.clone()))
    );
    for identity in [&caller, &other] {
        assert_eq!(
            admin(meta_signal_flow::Input::AdmitCallerOnly(identity.clone())),
            meta_signal_flow::Output::CallerOnlyAdmitted(identity.clone())
        );
    }
    assert!(matches!(
        tagged(&caller, old::Input::Hot),
        Ok(old::Output::Hot(_))
    ));
    assert!(
        nexus
            .store
            .caller_binding(&caller.flow_id)
            .unwrap()
            .is_none()
    );
    assert!(nexus.store.metaflow(&external).unwrap().is_none());
    let admitted = |request| {
        let Ok(old::Output::SendAccepted(accepted)) = tagged(&caller, send(&receiver, request))
        else {
            panic!("expected external request admission");
        };
        let entry = nexus
            .store
            .metaflow(&receiver)
            .unwrap()
            .unwrap()
            .queue
            .0
            .into_iter()
            .find(|entry| entry.request_id.0 == accepted.request_id.0)
            .expect("accepted entry was queued at the receiver");
        assert_eq!(entry.sent_by, SentBy::Sender(external.clone()));
        signal_flow::SendAcceptance {
            request_id: entry.request_id,
            delivery_id: entry.delivery_id,
            delivery_state: signal_flow::DeliveryState::Queued,
        }
    };
    let question = admitted(old::SendableRequest::Question("ready?".into()));
    let task = admitted(old::SendableRequest::Task(old::AnswerableTask {
        minutes: flow_ethos::Minutes(1).to_old().unwrap(),
        string: "review it".into(),
    }));
    let simplified = admitted(old::SendableRequest::Question("is it shorter?".into()));
    assert!(
        nexus
            .store
            .reminder(&task.delivery_id.record_key())
            .unwrap()
            .is_none(),
        "no local reminder is owed to the external Address"
    );
    for accepted in [&question, &task, &simplified] {
        assert_eq!(
            tagged(&caller, answer(&accepted.request_id)),
            Ok(old::Output::AnswerRejected(old::AnswerRejection::Open))
        );
        delivered(&fixture, &receiver, accepted);
    }
    assert_eq!(
        tagged(
            &caller,
            old::Input::Cancel(old::RequestId(question.request_id.0.clone()))
        ),
        refused
    );
    let result = || {
        old::SendableRequest::Result(old::SendableRequest_Result_Data {
            request_id: old::RequestId(question.request_id.0.clone()),
            string: "yes".into(),
        })
    };
    assert_eq!(
        tagged(&other, send(&receiver, result())),
        Ok(old::Output::SendRefused(old::VisibleRefusal::Unresolved)),
        "no external responder"
    );

    assert_eq!(
        admin(meta_signal_flow::Input::RemoveCallerOnly(
            caller.flow_id.clone()
        )),
        meta_signal_flow::Output::CallerOnlyRemoved(caller.flow_id.clone())
    );
    assert_eq!(
        tagged(&caller, answer(&question.request_id)),
        Err(old::FlowId(caller.flow_id.0.clone()))
    );
    let local_reply = |request, id: &flow_ethos::RequestId| {
        assert_eq!(
            exchange!(
                nexus,
                serve_ordinary,
                old::Input,
                send(&external, request),
                old::Output
            ),
            old::Output::Sent(old::VisibleSendReceipt(old::RequestId(id.0.clone())))
        );
    };
    local_reply(result(), &question.request_id);

    // A local seat of the same address is also not a delivery destination.
    running(&fixture, &external);
    local_reply(
        old::SendableRequest::Done(old::SendableRequest_Done_Data {
            request_id: old::RequestId(task.request_id.0.clone()),
            string: "reviewed".into(),
        }),
        &task.request_id,
    );
    nexus
        .store
        .bind_simplified_reply(SimplifiedReplyBinding {
            flow_id: FlowId("simplified".into()),
            input_delivery_id: crate::generated::memory::InputDeliveryId(simplified.delivery_id),
            source: crate::generated::memory::Source(receiver.clone()),
            recipient: crate::generated::memory::Recipient(external.clone()),
            completed: crate::generated::memory::Completed(false),
        })
        .unwrap();
    assert_eq!(
        nexus
            .store
            .deliver_simplified_reply(
                "simplified",
                &simplified.delivery_id,
                "operations-session",
                "operations-prompt",
                "shorter",
            )
            .unwrap(),
        Some(SimplifiedReplyDestination::Kept)
    );
    assert!(
        nexus
            .store
            .metaflow(&external)
            .unwrap()
            .unwrap()
            .queue
            .0
            .is_empty()
    );
    assert_eq!(
        admin(meta_signal_flow::Input::AdmitCallerOnly(caller.clone())),
        meta_signal_flow::Output::CallerOnlyAdmitted(caller.clone())
    );
    for (id, expected) in [
        (&question.request_id, "yes"),
        (&task.request_id, "reviewed"),
        (&simplified.request_id, "shorter"),
    ] {
        assert_eq!(tagged(&other, answer(id)), unknown_answer);
        assert_eq!(
            exchange!(nexus, serve_ordinary, old::Input, answer(id), old::Output),
            old::Output::AnswerRejected(old::AnswerRejection::UnknownRequest)
        );
        let Ok(old::Output::Answered(visible)) = tagged(&caller, answer(id)) else {
            panic!("the original FlowId pulls its answer after readmission");
        };
        let (actual_id, actual_body) = match visible.delivered_message {
            old::DeliveredMessage::Soft(old::DeliveredRequest::Result(result))
                if id != &task.request_id =>
            {
                (result.request_id, result.string)
            }
            old::DeliveredMessage::Soft(old::DeliveredRequest::Done(done))
                if id == &task.request_id =>
            {
                (done.request_id, done.string)
            }
            other => panic!("unexpected answer {other:?}"),
        };
        assert_eq!(actual_id.0, id.0);
        assert_eq!(actual_body, expected);
    }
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

/// The incumbent can neither declare a faculty's Role nor read it back.
/// Its nameless writes and unsupported reads close before dispatch.
#[test]
fn incumbent_configuration_without_a_faculty_name_closes_before_dispatch() {
    use super::configuring::ConfiguredStore;
    use crate::incumbent_meta::ReadsIncumbentRequest;
    use ::incumbent_meta as old;
    let fixture = ConfiguredStore::new();
    let nexus = fixture.open();
    let before = std::fs::read(fixture.path()).unwrap();
    let declaration = old::ConfigureMetaflow {
        address: retained_flow_ethos::Address {
            aspect: retained_flow_ethos::Aspect::Mind,
            topic: retained_flow_ethos::Topic("stageTwoOld".into()),
            model: retained_flow_ethos::Model::Sol,
        },
        root_option: None,
        leave_outs: signal_flow_076::LeaveOuts(vec![]),
        system_modules: signal_flow_076::SystemModules(vec![]),
        prompt_modules: signal_flow_076::PromptModules(vec![]),
        flow_kind: signal_flow_076::FlowKind::Regular,
        tool_set: signal_flow_076::ToolSet::Default,
        continuity: old::Continuity::Maintained,
        refresh_mode: old::RefreshMode::Automatic,
        purpose: old::Purpose(String::new()),
        records: old::Records(vec![]),
        effort: old::Effort::Default,
    };
    let nameless = "incumbent meta contract declares no faculty name: its Configure.Permaflow and Configure.Metaflows are refused";
    for (request, reason) in [
        (
            old::Input::Configure(old::ConfigurationChange::Permaflow(declaration.clone())),
            nameless,
        ),
        (
            old::Input::Configure(old::ConfigurationChange::Metaflows(vec![declaration])),
            nameless,
        ),
        (
            old::Input::Configuration,
            "incumbent meta contract's Configuration has no current counterpart",
        ),
        (
            old::Input::ObserveConfiguration,
            "incumbent meta contract's ObserveConfiguration has no current counterpart",
        ),
    ] {
        let frame = rkyv::to_bytes::<Error>(&request).unwrap();
        assert_eq!(
            frame.as_slice().read_incumbent_request(),
            Err(reason.into())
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
            assert!(
                client.read_frame().is_err(),
                "a refusal writes no reply frame"
            );
            drop(client);
            assert_eq!(served.join().unwrap(), Err(reason.into()));
        });
    }
    assert!(std::fs::read(fixture.path()).unwrap() == before);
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
    assert_eq!(
        served,
        Err("ordinary 0.76 has no Observe.Metaflows reply".into())
    );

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
    assert_eq!(
        served,
        Err("ordinary 0.79 has no Observe.Metaflows reply".into())
    );

    // An incumbent Withdraw names the old delivery id: refused at the
    // projection of the request, before any query or effect.
    use crate::incumbent_meta::ReadsIncumbentRequest;
    let withdrawn = incumbent::Input::Withdraw(incumbent::Withdraw_Data {
        address: signal_flow_076::Address {
            aspect: signal_flow_076::Aspect::Psyche,
            topic: signal_flow_076::Topic("core".into()),
            model: signal_flow_076::Model::Opus,
        },
        logical_delivery_id: retained_flow_ethos::LogicalDeliveryId("old-id".into()),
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
            let notice =
                |text: &str| old::SendableMessage::Soft(old::SendableRequest::Notice(text.into()));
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
            let old::Output::SendAccepted(delivered) = exchange!(
                nexus,
                serve_ordinary,
                old::Input,
                deliver.clone(),
                old::Output
            ) else {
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

/// The Ethos text of signal-flow 0.85.0 and of meta-signal-flow 0.134.0, the
/// last contracts that wrote vectors `Vector<T>`, frozen. The seams below
/// were measured against them; the current contracts write `⟦ T ⟧`, which
/// would make every vector line a seam of its own.
const SIGNAL_FLOW_0_85_ETHOS: &str = include_str!("fixtures/signal-flow-0.85.ethos");
const META_SIGNAL_FLOW_0_134_ETHOS: &str = include_str!("fixtures/meta-signal-flow-0.134.ethos");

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
/// both cross by. Frozen forwarding paths project changed payloads; faculty
/// readouts are produced only for the new native greeting.
#[test]
fn the_signal_flow_0_81_and_current_declarations_differ_only_at_known_seams() {
    assert_eq!(
        written_beyond(signal_flow_081::ETHOS, SIGNAL_FLOW_0_85_ETHOS),
        [
            "DeliveriesObserved.VisibleSendObservation",
            "LeaveOut.[ ClaudeAiConnectors ConfiguredMcpServers AgentTool ExplorePlanAgents FileTools \
                WorkflowTool ScheduleWakeupTool ReportFindingsTool ListAgentsTool CronTools WebTools \
                DeferredTools SkillTool BundledSkills ClaudeMd GitInstructions AttributionReminder UserSettings \
                ToolSearch BashTool CodexSkillListing CodexAgentsMd CodexCollaborationMode \
                CodexEnvironmentContext CodexPermissions CodexDeveloperInstructions ]",
            "LeaveOutRefusal.[ Indispensable.LeaveOut NeedsWorkflowLeftOut.LeaveOut NotForHarness.LeaveOut ]",
            "ListedWithIds.Vector<Metaflow> ]",
            "Queues.Vector<Queue>",
            "SendAcceptance.{ DeliveryId RequestId DeliveryCursor DeliveryState }",
            "SendChanged.VisibleDeliverySnapshot",
            "SendsObserved.VisibleSendObservation",
            "SendsSnapshotted.VisibleSendObservation",
            "VisibleDeliverySnapshot.{ RequestId DeliveryCursor VisibleSender Address VisibleDeliveryState }",
            "VisibleSendAcceptance.{ RequestId DeliveryCursor VisibleDeliveryState }",
            "flow_ethos:[ Aspect Address FlowId Request Context Verbatim SentBy QueueEntry NativeInput \
                DeliveryId Message Process ObservedMetaflow.Metaflow State Faculty Key Model Topic Subaspect \
                OrdinarySocketPath MetaSocketPath ModelName HarnessKind Minutes AnswerableTask RequestId \
                ResultPayload MessageSender Target ] ]",
        ]
    );
    assert_eq!(
        written_beyond(SIGNAL_FLOW_0_85_ETHOS, signal_flow_081::ETHOS),
        [
            "DeliveriesObserved.FacultySendObservation",
            "DeliveriesObservedAtAddresses.VisibleSendObservation",
            "FacultyDeliverySnapshot.{ DeliveryCursor DeliveryId RequestId MessageSender Target \
                VisibleDeliveryState }",
            "FacultyQueue.{ Target Vector<Reading> }",
            "FacultySendObservation.{ StoreIdentity DeliveryCursor Vector<FacultyDeliverySnapshot> }",
            "LeaveOut.FeatureName",
            "LeaveOutRefusal.[ UnknownFeature.LeaveOut ]",
            "ListedWithIds.Vector<Metaflow>",
            "Queues.Vector<FacultyQueue>",
            "QueuesAtAddresses.Vector<Queue>",
            "SendAcceptance.{ DeliveryId RequestId DeliveryState }",
            "SendChanged.FacultyDeliverySnapshot",
            "SendChangedAtAddresses.VisibleDeliverySnapshot",
            "SendsObserved.FacultySendObservation",
            "SendsObservedAtAddresses.VisibleSendObservation",
            "SendsSnapshotted.FacultySendObservation ]",
            "SendsSnapshottedAtAddresses.VisibleSendObservation",
            "VisibleDeliverySnapshot.{ RequestId DeliveryCursor VisibleSender Address VisibleDeliveryState \
                DeliveryId }",
            "VisibleSendAcceptance.{ RequestId DeliveryId VisibleDeliveryState }",
            "flow_ethos:[ Aspect Address FlowId Request Context Verbatim SentBy QueueEntry NativeInput \
                DeliveryId Message Process ObservedMetaflow.Metaflow State Faculty Key Model Topic Subaspect \
                OrdinarySocketPath MetaSocketPath ModelName HarnessKind Minutes AnswerableTask RequestId \
                ResultPayload MessageSender Target FeatureName ] ]",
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
/// leave-out, a Codex tool group or a harness, the database export and the visitor registration, and signal-flow 0.81's text is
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
        written_beyond(old::ETHOS, META_SIGNAL_FLOW_0_134_ETHOS),
        [
            "Amend.{ Address Change }",
            "CodexToolGroup",
            "CodexToolGroup.CodexToolGroupName ]",
            "CodexToolGroup.CodexToolGroupName ]",
            "CodexToolGroupConfiguration ]",
            "CodexToolGroupConfiguration.{ Groups.Vector<CodexToolGroup>",
            "CodexToolGroups ]",
            "CodexToolGroupsLeftOut.{ Address Vector<CodexToolGroupName> }",
            "ConfigureRefusal.[ ContextWarningConfigurationRefused.ContextWarningConfigurationRefusal \
                HandoverConfigurationRefused.HandoverConfigurationRefusal StoreRefused DuplicateEntry \
                CodexModelsOverlap TopicRefused.Topic MinutesRefused.MinutesRefusal \
                CountersRefused.CountersRefusal RequestIdDrawsRefused AnnouncementTriesRefused \
                UnknownPermaflow.Address UnknownFeature.LeaveOut UnknownModule.ModuleIdentity \
                CurriculumUnavailable EndedTurnRetentionRefused EffortModelMismatch.Model \
                UndeclaredModelRange.ConfigureModel UnknownFaculty.Target NameTaken.Role \
                NameUnregistered.VariantName NameDiffers.DeclaredNameDiffers VariantFixed.VariantName \
                UnknownCodexToolGroup.CodexToolGroupName CodexToolGroupNamed.CodexToolGroupName \
                CodexToolGroupNotForHarness.CodexToolGroupName ]",
            "Deliver.Address",
            "Delivered.Address",
            "Harness.HarnessKind",
            "Harness.HarnessProfile",
            "LeaveOut",
            "LeftOut.Vector<CodexToolGroupsLeftOut> }",
            "Permaflow.ConfigureMetaflow",
            "PlainSendPriority.PlainPriority ]",
            "RefreshMode ]",
            "Removal.[ Permaflow.Address",
            "flow_ethos:[ Context Verbatim NativeInput QueueEntry OrdinarySocketPath MetaSocketPath \
                SourceRoot ClientPath Home ControlSocketPath CodexEndpoint KeyName CommandSigil InterruptKeys \
                SubmitKeys HarnessProfile HarnessProfiles MetaAspects MessageNexusPath MessageNexusBinary Lease \
                Subaspect Topic Model Address DeliveryId RequestId Metaflow MetaflowState.State Lock Minutes \
                Role VariantName Target CodexServer FacultyId FacultyDirectoryEntry CodexToolGroupName \
                CodexToolGroup ] ]",
        ]
    );
    assert_eq!(
        written_beyond(META_SIGNAL_FLOW_0_134_ETHOS, old::ETHOS),
        [
            "AdmitCallerOnly.CallerOnlyIdentity",
            "AlreadyNamed.CallerOnlyIdentity",
            "Amend.{ Faculty Change } ]",
            "AmendAtAddress.{ Address Change }",
            "CallerOnlyAdmitted.CallerOnlyIdentity",
            "CallerOnlyIdentity.{ FlowId Address }",
            "CallerOnlyRejected.CallerOnlyRejection",
            "CallerOnlyRejection.[ Unknown.FlowId",
            "CallerOnlyRemoved.FlowId",
            "ConfigureRefusal.[ ContextWarningConfigurationRefused.ContextWarningConfigurationRefusal \
                HandoverConfigurationRefused.HandoverConfigurationRefusal StoreRefused DuplicateEntry \
                CodexModelsOverlap TopicRefused.Topic MinutesRefused.MinutesRefusal \
                CountersRefused.CountersRefusal RequestIdDrawsRefused AnnouncementTriesRefused \
                UnknownPermaflowAtAddress.Address UnknownFeature.FeatureName UnknownModule.ModuleIdentity \
                CurriculumUnavailable EndedTurnRetentionRefused EffortModelMismatch.Model \
                UndeclaredModelRange.ConfigureModel UnknownFaculty.Target NameTaken.Role \
                NameUnregistered.VariantName NameDiffers.DeclaredNameDiffers VariantFixed.VariantName \
                UnknownPermaflow.Faculty ]",
            "DatabaseExportRefused.StoreFailure",
            "DatabaseExported.{ Destination Snapshot }",
            "Deliver.Faculty",
            "DeliverAtAddress.Address",
            "Delivered.Faculty",
            "DeliveredAtAddress.Address",
            "DeliveryFacultyUnknown.Faculty",
            "Destination.Path",
            "ExportDatabase.Path",
            "Harness.HarnessFeatures",
            "Harness.HarnessName",
            "HarnessDeclarations",
            "HarnessDeclarations.Vector<HarnessFeatures>",
            "HarnessProfile.HarnessKind",
            "HarnessProfile.HarnessProfile",
            "Harnesses",
            "InvalidIdentity.CallerOnlyIdentity",
            "LeaveOut ]",
            "LocallyOwned.FlowId",
            "Model ]",
            "Name.Faculty",
            "Permaflow",
            "Permaflow.Faculty ]",
            "Permaflow.{ Faculty Model Option<Root> LeaveOuts SystemModules PromptModules FlowKind ToolSet \
                Continuity RefreshMode Purpose Records Effort }",
            "PermaflowAtAddress.ConfigureMetaflow",
            "PermaflowDefinitions",
            "PermaflowDefinitions.Vector<Permaflow>",
            "PlainSendPriority.PlainPriority",
            "RefreshMode",
            "RegisterVisitor.{ Address Session } ]",
            "Removal.[ PermaflowAtAddress.Address",
            "RemoveCallerOnly.FlowId",
            "Snapshot.Integer",
            "StoreRefused.StoreFailure ]",
            "VisitorRegistered.FlowId ]",
            "flow_ethos:[ Context Verbatim NativeInput QueueEntry OrdinarySocketPath MetaSocketPath \
                SourceRoot ClientPath Home ControlSocketPath CodexEndpoint KeyName CommandSigil InterruptKeys \
                SubmitKeys HarnessProfile HarnessProfiles MetaAspects MessageNexusPath MessageNexusBinary Lease \
                Subaspect Topic Model Address DeliveryId RequestId Metaflow MetaflowState.State Lock Minutes \
                Role VariantName Target CodexServer FacultyId Faculty FacultyDirectoryEntry FeatureName \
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

/// A faculty's name as a 0.118 peer writes it, a Role carrying its Domain.
fn old_118_role(faculty: &flow_ethos::Faculty) -> retained_flow_ethos_harness_features::Role {
    use crate::faculty_crossing::BecomesFormerName;
    faculty.former_name().unwrap()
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
        role: old_118_role(&entry.faculty),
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
    use ::retained_meta_118 as old;
    let fixture = ConfiguredStore::new();
    let nexus = fixture.open();
    let address = a_permaflow_address_of_no_known_harness();
    let faculty = flow_ethos::Faculty {
        role: flow_ethos::Role::Audit,
        domain: flow_ethos::Domain::System,
    };
    let mut declared = old_permaflow(
        &address,
        vec![
            signal_flow_081::LeaveOut::ClaudeMd,
            signal_flow_081::LeaveOut::CodexAgentsMd,
        ],
    );
    declared.role = old_118_role(&faculty);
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

    assert_eq!(configured.faculty, faculty);
    let meta_signal_flow::Output::FacultyDirectory(directory) =
        nexus.dispatch_meta(meta_signal_flow::Input::Faculties)
    else {
        panic!("Faculties reads the directory");
    };
    assert!(
        directory
            .directory
            .0
            .iter()
            .any(|entry| entry.address == address && entry.faculty == faculty)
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
            assert!(
                client.read_frame().is_err(),
                "{refusal} is answered by no frame"
            );
            drop(client);
            assert_eq!(served.join().unwrap(), Err(refusal.to_owned()));
        });
    }
    assert_eq!(current_configuration(&nexus), before);
    assert_eq!(
        nexus.store.read_send_outcomes().unwrap().len(),
        sends_before
    );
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
        read(old::Input::Configure(old::ConfigurationChange::Harness(
            restored!(&profile)
        ))),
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
        read(old::Input::Remove(old::Removal::Refresh(
            signal_flow_081::ModelName("claude-fable-5-2".into())
        ))),
        Ok(meta_signal_flow::Input::Remove(
            meta_signal_flow::Removal::Refresh(signal_flow::ModelName("claude-fable-5-2".into()))
        ))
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
    use ::retained_meta_118 as old;
    use meta_signal_flow::ConfigurationChange;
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
    configured(ConfigurationChange::PermaflowAtAddress(entry));

    let configuration = nexus.dispatch_meta(meta_signal_flow::Input::Configuration);
    assert!(matches!(
        &configuration,
        meta_signal_flow::Output::Configuration(_)
    ));
    assert_eq!(
        configuration.meta_118_reply(),
        Err("meta 0.118 has no LeaveOut.UndeclaredInOldWire reply".to_owned())
    );
    // Echoing the same Configure back, and a refusal of it, are no better.
    let echoed = nexus.dispatch_meta(meta_signal_flow::Input::Configure(
        ConfigurationChange::PermaflowAtAddress(permaflow(address.clone(), vec![unlisted()])),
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
    assert_eq!(
        old::Input::contract_digest().0,
        digest("direct_ordinary_digest")
    );
    assert_eq!(
        FromFlowId::contract_digest().0,
        digest("tagged_ordinary_digest")
    );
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
        rkyv::to_bytes::<Error>(&send("direct 0.81"))
            .unwrap()
            .to_vec(),
    );
    let old::Output::SendAccepted(direct) = rkyv::from_bytes::<old::Output, Error>(&reply).unwrap()
    else {
        panic!("a direct 0.81 Send is accepted");
    };
    assert_eq!(
        reply,
        rkyv::to_bytes::<Error>(&expected(&direct.request_id))
            .unwrap()
            .to_vec()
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
    let held_leave_outs = old::LeaveOuts(vec![
        old::LeaveOut::ClaudeMd,
        old::LeaveOut::CodexPermissions,
    ]);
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
        assert_eq!(
            held.leave_outs_option,
            Some(held_leave_outs.clone()),
            "{pin}"
        );
        // Through the entrance, the current names, and the rest of the profile.
        let (is_replace, profile) = match input.current_input().unwrap() {
            Input::StartProfile(profile) => (false, profile),
            Input::Replace(profile) => (true, profile),
            other => panic!("{pin} is read as {other:?}"),
        };
        assert_eq!(is_replace, replaces, "{pin}");
        assert_eq!(
            profile.leave_outs_option,
            Some(pinned_leave_out_names()),
            "{pin}"
        );
        assert_eq!(
            profile.launch_request_id,
            signal_flow::LaunchRequestId("pinl".into())
        );
        assert_eq!(
            profile.model_name,
            flow_ethos::ModelName("pin-model".into())
        );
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
            signal_flow::LeaveOutRefusal(leave_out_named(name)),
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
    let changed = Output::SendChangedAtAddresses(signal_flow::VisibleDeliverySnapshot {
        delivery_id: flow_ethos::DeliveryId(9580),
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
                signal_flow::LeaveOutRefusal(leave_out_named("Permissions")),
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
                signal_flow::LeaveOutRefusal(name)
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
    let meta_signal_flow::Input::Configure(
        meta_signal_flow::ConfigurationChange::PermaflowAtAddress(permaflow),
    ) = request.as_slice().read_meta_118_request().unwrap()
    else {
        panic!("the pinned request is read as a Configure.Permaflow");
    };
    assert_eq!(permaflow.leave_outs, pinned_leave_out_names());
    assert_eq!(permaflow.address.topic, flow_ethos::Topic("core".into()));
    assert_eq!(permaflow.purpose, meta_signal_flow::Purpose("pin".into()));

    // The Configured and the Configuration replies that hold the permaflow.
    assert_eq!(
        meta_signal_flow::Output::Configured(
            meta_signal_flow::ConfigurationChange::PermaflowAtAddress(permaflow.clone())
        )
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
    // Each field crosses by its archive; the two a later Flow added are the
    // seeds, which the 0.118 reply does not carry.
    fn crossed<Old, Now>(value: &Old) -> Now
    where
        Old: for<'a> rkyv::Serialize<
                rkyv::api::high::HighSerializer<
                    rkyv::util::AlignedVec,
                    rkyv::ser::allocator::ArenaHandle<'a>,
                    Error,
                >,
            >,
        Now: rkyv::Archive,
        Now::Archived: rkyv::Deserialize<Now, rkyv::api::high::HighDeserializer<Error>>
            + for<'a> rkyv::bytecheck::CheckBytes<rkyv::api::high::HighValidator<'a, Error>>,
    {
        rkyv::from_bytes::<Now, Error>(&rkyv::to_bytes::<Error>(value).unwrap()).unwrap()
    }
    let mut current_snapshot = meta_signal_flow::ConfigurationSnapshot {
        configured_nexus: crossed(&snapshot.configured_nexus),
        configured_models: crossed(&snapshot.configured_models),
        configured_thresholds: crossed(&snapshot.configured_thresholds),
        configured_handover_policies: crossed(&snapshot.configured_handover_policies),
        configured_handover_archive: crossed(&snapshot.configured_handover_archive),
        configured_handover_count: crossed(&snapshot.configured_handover_count),
        configured_publication_deadline: crossed(&snapshot.configured_publication_deadline),
        configured_send_servers: crossed(&snapshot.configured_send_servers),
        configured_harness_flags: crossed(&snapshot.configured_harness_flags),
        configured_investigation: crossed(&snapshot.configured_investigation),
        configured_default_minutes: crossed(&snapshot.configured_default_minutes),
        configured_heartbeat: crossed(&snapshot.configured_heartbeat),
        configured_protected_addresses: crossed(&snapshot.configured_protected_addresses),
        configured_counters: crossed(&snapshot.configured_counters),
        configured_request_id_draws: crossed(&snapshot.configured_request_id_draws),
        configured_announcement_tries: crossed(&snapshot.configured_announcement_tries),
        configured_harness_hook: crossed(&snapshot.configured_harness_hook),
        configured_context_warning_policies: crossed(&snapshot.configured_context_warning_policies),
        configured_harness_hook_events: crossed(&snapshot.configured_harness_hook_events),
        successor_recovery_text: crossed(&snapshot.successor_recovery_text),
        configured_ended_turn_retention: crossed(&snapshot.configured_ended_turn_retention),
        configured_model_efforts: crossed(&snapshot.configured_model_efforts),
        configured_metaflows: meta_signal_flow::ConfiguredMetaflows(vec![]),
        configured_waits: meta_signal_flow::ConfiguredWaits(vec![]),
        configured_ancestry_limit: meta_signal_flow::ConfiguredAncestryLimit(
            meta_signal_flow::AncestorBound(64),
        ),
        configured_readiness_lines: meta_signal_flow::ConfiguredReadinessLines(
            meta_signal_flow::LineBound(50),
        ),
    };
    current_snapshot.configured_metaflows = meta_signal_flow::ConfiguredMetaflows(vec![permaflow]);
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
    ($ns:ident, $leave_outs:expr, $rejection:expr, [$sends:ident, $deliveries:ident, $snapshot:ident, $changed:ident] $(, $id_field:ident: $id:expr)?) => {{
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
            $($id_field: $id,)?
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
            ns::Output::$sends(observation()),
            ns::Output::$deliveries(observation()),
            ns::Output::$snapshot(observation()),
            ns::Output::$changed(snapshot()),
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
        StartRejection::LeaveOutRefused(signal_flow::LeaveOutRefusal(
            leave_out_named("Permissions")
        )),
        [SendsObservedAtAddresses, DeliveriesObservedAtAddresses, SendsSnapshottedAtAddresses,
         SendChangedAtAddresses], delivery_id: flow_ethos::DeliveryId(9580)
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
        ),
        [
            SendsObserved,
            DeliveriesObserved,
            SendsSnapshotted,
            SendChanged
        ]
    );
    assert_eq!(current.len(), 11);
    for (current, old) in current.iter().zip(old) {
        assert_eq!(current.output_081().unwrap(), old, "{current:?}");
    }
    // A current feature the old wire has no word for is no reply.
    let undeclared = Output::StartRejected(StartRejection::LeaveOutRefused(
        signal_flow::LeaveOutRefusal(leave_out_named("Brand")),
    ));
    assert_eq!(
        undeclared.output_081(),
        Err("ordinary 0.81 has no LeaveOut.UndeclaredInOldWire reply".to_owned())
    );
}

#[test]
fn vzip2_native_delivery_readouts_name_the_faculties_but_081_keeps_its_addresses() {
    use super::configuring::{ConfiguredStore, permaflow};
    use crate::store::logical_delivery::RecordsLogicalDeliveries;
    use flow_ethos::{Domain, Faculty, MessageSender, Role, Target};
    use meta_signal_flow::{
        Amend_Data, Change, ConfigurationChange, Input as Meta, Output as Reply,
    };

    let fixture = ConfiguredStore::new();
    let nexus = fixture.open();
    let sender = signal_flow::Address {
        topic: flow_ethos::Topic("vzip2Sender".into()),
        ..a_permaflow_address_of_no_known_harness()
    };
    let recipient = a_permaflow_address_of_no_known_harness();
    let named = |role: Role| Faculty {
        role,
        domain: Domain::System,
    };
    let sender_name = named(Role::Design);
    let initial_name = named(Role::Audit);
    let current_name = named(Role::Operation);
    let meta = |input: Meta| exchange!(&nexus, serve_meta, Meta, input, Reply);
    for (address, name) in [(&sender, &sender_name), (&recipient, &initial_name)] {
        let mut definition = permaflow(address.clone(), Vec::new());
        definition.faculty = name.clone();
        let change = ConfigurationChange::PermaflowAtAddress(definition);
        assert_eq!(
            meta(Meta::Configure(change.clone())),
            Reply::Configured(change)
        );
    }
    nexus.store.seed_metaflow(flow_ethos::Metaflow {
        address: recipient.clone(),
        state: flow_ethos::State::Asleep,
        past: flow_ethos::Past(vec![]),
        queue: flow_ethos::Queue(vec![]),
    });
    let signal_flow::PrivateSendResponse::SendAccepted(accepted) = nexus
        .store
        .accept_logical_delivery(
            &recipient,
            SentBy::Sender(sender.clone()),
            flow_ethos::Delivery::Queue,
            signal_flow::Message::Soft(signal_flow::Request::Notice("Trial".into())),
            None,
        )
        .unwrap()
    else {
        panic!("queued notice is admitted");
    };

    let rename = ConfigurationChange::Amend(Amend_Data {
        faculty: initial_name,
        change: Change::Name(current_name.clone()),
    });
    assert_eq!(
        meta(Meta::Configure(rename.clone())),
        Reply::Configured(rename)
    );
    let Reply::PermaflowDefinitions(definitions) = meta(Meta::PermaflowDefinitions) else {
        panic!("the native meta greeting reads faculty definitions");
    };
    assert!(
        definitions
            .iter()
            .any(|definition| definition.faculty == current_name)
    );

    let Output::Queues(queues) = exchange!(&nexus, serve_ordinary, Input, Input::Queues, Output)
    else {
        panic!("the native ordinary greeting reads named queues");
    };
    let [queue] = queues.as_slice() else {
        panic!("one nonempty queue")
    };
    assert_eq!(queue.target, Target::Named(current_name.clone()));
    assert_eq!(
        queue.reading_vector,
        vec![signal_flow::Reading::Notice(
            signal_flow::Reading_Notice_Data {
                message_sender: MessageSender::Named(sender_name.clone()),
                request_id: accepted.request_id.clone(),
                string: "Trial".into(),
            },
        )]
    );
    let Output::SendsSnapshotted(seen) = exchange!(
        &nexus,
        serve_ordinary,
        Input,
        Input::SnapshotSends(None),
        Output
    ) else {
        panic!("the native ordinary greeting reads named deliveries");
    };
    let [seen] = seen.faculty_delivery_snapshot_vector.as_slice() else {
        panic!("one delivery");
    };
    assert_eq!(seen.target, Target::Named(current_name));
    assert_eq!(seen.message_sender, MessageSender::Named(sender_name));
    assert_eq!(seen.delivery_id, accepted.delivery_id);
    assert_eq!(seen.request_id, accepted.request_id);

    use signal_flow_081 as old;
    let old::Output::Queues(queues) = exchange!(
        &nexus,
        serve_ordinary,
        old::Input,
        old::Input::Queues,
        old::Output
    ) else {
        panic!("the frozen ordinary greeting still reads its own Queues");
    };
    let [queue] = queues.as_slice() else {
        panic!("one frozen queue")
    };
    assert_eq!(queue.address, restored!(&recipient));
    assert_eq!(
        queue.visible_native_input_vector[0].visible_sender,
        old::VisibleSender::Sender(restored!(&sender))
    );
}

/// Ordinary 0.87 is the current text but for `HeldElsewhere.Address`,
/// appended to Refusal and VisibleRefusal with the comment that names it,
/// and it greets with a digest of its own.
#[test]
fn the_ordinary_0_87_entrance_differs_only_in_the_held_elsewhere_refusal() {
    assert_eq!(
        <signal_flow_087::Input as Contracted>::contract_digest(),
        signal::Handshake::of_source(signal_flow_087::ETHOS).contract_digest
    );
    assert_ne!(
        <signal_flow_087::Input as Contracted>::contract_digest(),
        Input::contract_digest()
    );
    let without = signal_flow::ETHOS
        .replace(
            "  ; HeldElsewhere is an address whose flow this Nexus does not hold: its\n  \
             ; socket link reaches another Flow Nexus, or its registration here is not\n  \
             ; verified. A control at that address is refused with it.\n",
            "",
        )
        .replace(
            "            PermaflowHeld.Address\n            HeldElsewhere.Address ]",
            "            PermaflowHeld.Address ]",
        )
        .replace(
            "                   PermaflowHeld.Address\n                   HeldElsewhere.Address ]",
            "                   PermaflowHeld.Address ]",
        );
    assert_eq!(without, signal_flow_087::ETHOS);
}

/// A peer built on ordinary 0.87, as the flow CLI and the hooks of Flow
/// 0.93.2 to 0.94.2 are, is greeted and answered in its own contract.
#[test]
fn an_ordinary_0_87_peer_is_greeted_and_answered() {
    use signal_flow_087 as old;
    let fixture = NexusFixture::new();
    let at = signal_flow::Address {
        aspect: Aspect::Psyche,
        topic: flow_ethos::Topic("core".into()),
        model: Model::Opus,
    };
    fixture.nexus.store.seed_metaflow(flow_ethos::Metaflow {
        address: at.clone(),
        state: flow_ethos::State::Asleep,
        past: flow_ethos::Past(vec![]),
        queue: flow_ethos::Queue(vec![]),
    });
    let (reply, served) = exchange_serving!(
        &fixture.nexus,
        serve_ordinary,
        old::Input,
        old::Input::Current(old::Address {
            aspect: old::Aspect::Psyche,
            topic: old::Topic("core".into()),
            model: old::Model::Opus,
        }),
        old::Output
    );
    served.unwrap();
    let old::Output::Current(_) = reply else {
        panic!("an ordinary 0.87 Current is answered Current: {reply:?}");
    };
}

/// A reply that holds HeldElsewhere has no 0.87 form: the refusal itself is
/// named, and one nested in another reply fails the 0.87 declaration. Every
/// other reply crosses whole.
#[test]
fn ordinary_0_87_has_no_form_for_a_held_elsewhere_reply() {
    use crate::ordinary_087::ProjectsOutput087;
    use signal_flow_087 as old;
    let at = signal_flow::Address {
        aspect: Aspect::Psyche,
        topic: flow_ethos::Topic("core".into()),
        model: Model::Opus,
    };
    assert_eq!(
        signal_flow::Output::Refused(signal_flow::Refusal::HeldElsewhere(at.clone())).output_087(),
        Err("ordinary 0.87 has no Refusal.HeldElsewhere reply".to_owned())
    );
    assert!(
        signal_flow::Output::SendRefused(signal_flow::VisibleRefusal::HeldElsewhere(at.clone()))
            .output_087()
            .is_err()
    );
    assert_eq!(
        signal_flow::Output::Refused(signal_flow::Refusal::PermaflowHeld(at.clone())).output_087(),
        Ok(old::Output::Refused(old::Refusal::PermaflowHeld(
            old::Address {
                aspect: old::Aspect::Psyche,
                topic: old::Topic("core".into()),
                model: old::Model::Opus,
            }
        )))
    );
    assert_eq!(
        signal_flow::Output::Refused(signal_flow::Refusal::NotConfigured).output_087(),
        Ok(old::Output::Refused(old::Refusal::NotConfigured))
    );
}

/// Ordinary 0.88 is the current text, and greets with a digest of its own
/// where the current contract adds the flow-ethos text its types come from.
#[test]
fn the_ordinary_0_88_entrance_has_the_current_text_and_its_own_greeting() {
    assert_eq!(signal_flow_088::ETHOS, signal_flow::ETHOS);
    assert_eq!(
        <signal_flow_088::Input as Contracted>::contract_digest(),
        signal::Handshake::of_source(signal_flow_088::ETHOS).contract_digest
    );
    assert_ne!(
        <signal_flow_088::Input as Contracted>::contract_digest(),
        Input::contract_digest()
    );
    assert_ne!(
        <signal_flow_088::Input as Contracted>::contract_digest(),
        <signal_flow_087::Input as Contracted>::contract_digest()
    );
}

/// An ordinary 0.88 peer is greeted and answered in its own contract, at its
/// own entrance and no other.
#[test]
fn an_ordinary_0_88_peer_is_greeted_and_answered() {
    use signal_flow_088 as old;
    let fixture = NexusFixture::new();
    let at = signal_flow::Address {
        aspect: Aspect::Psyche,
        topic: flow_ethos::Topic("core".into()),
        model: Model::Opus,
    };
    fixture.nexus.store.seed_metaflow(flow_ethos::Metaflow {
        address: at.clone(),
        state: flow_ethos::State::Asleep,
        past: flow_ethos::Past(vec![]),
        queue: flow_ethos::Queue(vec![]),
    });
    let (reply, served) = exchange_serving!(
        &fixture.nexus,
        serve_ordinary,
        old::Input,
        old::Input::Current(restored!(&at)),
        old::Output
    );
    served.unwrap();
    let old::Output::Current(_) = reply else {
        panic!("an ordinary 0.88 Current is answered Current: {reply:?}");
    };
    // Nothing an ordinary 0.88 peer is answered with holds HeldElsewhere,
    // which its contract declares as the current one does.
    assert_eq!(
        crate::ordinary_088::ProjectsOutput088::output_088(&signal_flow::Output::Refused(
            signal_flow::Refusal::HeldElsewhere(at.clone())
        )),
        Ok(old::Output::Refused(old::Refusal::HeldElsewhere(
            restored!(&at)
        )))
    );
}

/// What an ordinary 0.87 or 0.88 peer writes and is answered with where a
/// faculty's name stands: the Role carrying its Domain of the frozen
/// flow-ethos, `Design.System`, and the Faculty `{ Design System }` the Nexus
/// holds. Every name-bearing variant is projected by its type, so each
/// arrives as the other form.
macro_rules! ordinary_name_tests {
    ($module:ident, $old:ident, $reads:path, $projects:path, $project:ident) => {
        mod $module {
            use super::*;
            use retained_flow_ethos_role_names as frozen;
            use $projects as _;
            use $reads as _;

            fn faculty(role: flow_ethos::Role) -> flow_ethos::Faculty {
                flow_ethos::Faculty {
                    role,
                    domain: flow_ethos::Domain::System,
                }
            }

            fn address() -> signal_flow::Address {
                signal_flow::Address {
                    aspect: Aspect::Psyche,
                    topic: flow_ethos::Topic("core".into()),
                    model: Model::Opus,
                }
            }

            #[test]
            fn a_name_an_old_peer_sends_arrives_as_the_current_faculty() {
                let named = || signal_flow::Target::Named(faculty(flow_ethos::Role::Design));
                let old_named =
                    || frozen::Target::Named(frozen::Role::Design(frozen::Domain::System));
                let addressed = || signal_flow::Target::Addressed(address());
                let old_addressed = || frozen::Target::Addressed(restored!(&address()));
                let notice = || signal_flow::SendableRequest::Notice("hello".into());
                let old_notice = || $old::SendableRequest::Notice("hello".into());
                let targeted = |target| signal_flow::TargetedRequest {
                    target,
                    sendable_request: notice(),
                };
                let old_targeted = |target| $old::TargetedRequest {
                    target,
                    sendable_request: old_notice(),
                };
                assert_eq!(
                    $old::Input::Send(old_targeted(old_named())).current_input(),
                    Ok(Input::Send(targeted(named())))
                );
                assert_eq!(
                    $old::Input::Interrupt(old_targeted(old_named())).current_input(),
                    Ok(Input::Interrupt(targeted(named())))
                );
                assert_eq!(
                    $old::Input::Send(old_targeted(old_addressed())).current_input(),
                    Ok(Input::Send(targeted(addressed())))
                );
                assert_eq!(
                    $old::Input::SendSeveral(vec![
                        $old::Sending::ToOne(old_targeted(old_named())),
                        $old::Sending::ToSeveral($old::ToSeveral_Data {
                            target_vector: vec![old_named(), old_addressed()],
                            sendable_request: old_notice(),
                        }),
                    ])
                    .current_input(),
                    Ok(Input::SendSeveral(vec![
                        signal_flow::Sending::ToOne(targeted(named())),
                        signal_flow::Sending::ToSeveral(signal_flow::ToSeveral_Data {
                            target_vector: vec![named(), addressed()],
                            sendable_request: notice(),
                        }),
                    ]))
                );
                // The arrival is the Faculty the two words name.
                let Ok(Input::Send(signal_flow::TargetedRequest {
                    target: signal_flow::Target::Named(arrived),
                    ..
                })) = $old::Input::Send(old_targeted(old_named())).current_input()
                else {
                    panic!("a named Send arrives named");
                };
                assert_eq!(arrived.role, flow_ethos::Role::Design);
                assert_eq!(arrived.domain, flow_ethos::Domain::System);
            }

            #[test]
            fn a_name_the_nexus_answers_with_reaches_the_old_peer_in_its_form() {
                let design = || frozen::Role::Design(frozen::Domain::System);
                let audit = || frozen::Role::Audit(frozen::Domain::System);
                let current_design = || faculty(flow_ethos::Role::Design);
                let current_audit = || faculty(flow_ethos::Role::Audit);

                assert_eq!(
                    Output::Listed(vec![current_design(), current_audit()]).$project(),
                    Ok($old::Output::Listed(vec![
                        frozen::Faculty(design()),
                        frozen::Faculty(audit()),
                    ]))
                );
                assert_eq!(
                    Output::ListedWithIds(vec![signal_flow::Metaflow {
                        faculty: current_design(),
                        state: flow_ethos::State::Asleep,
                    }])
                    .$project(),
                    Ok($old::Output::ListedWithIds(vec![$old::Metaflow {
                        faculty: frozen::Faculty(design()),
                        state: frozen::State::Asleep,
                    }]))
                );
                assert_eq!(
                    Output::UnknownFaculty(signal_flow::Target::Named(current_audit())).$project(),
                    Ok($old::Output::UnknownFaculty(frozen::Target::Named(audit())))
                );
                assert_eq!(
                    Output::Answered(signal_flow::Reading::Order(
                        signal_flow::Reading_Order_Data {
                            message_sender: flow_ethos::MessageSender::Named(current_design()),
                            request_id: flow_ethos::RequestId("ab12".into()),
                            string: "go".into(),
                        }
                    ))
                    .$project(),
                    Ok($old::Output::Answered($old::Reading::Order(
                        $old::Reading_Order_Data {
                            message_sender: frozen::MessageSender::Named(design()),
                            request_id: frozen::RequestId("ab12".into()),
                            string: "go".into(),
                        }
                    )))
                );
                assert_eq!(
                    Output::Queues(vec![signal_flow::FacultyQueue {
                        target: signal_flow::Target::Named(current_audit()),
                        reading_vector: vec![
                            signal_flow::Reading::Notice(signal_flow::Reading_Notice_Data {
                                message_sender: flow_ethos::MessageSender::Named(current_design()),
                                request_id: flow_ethos::RequestId("ab12".into()),
                                string: "Trial".into(),
                            }),
                            signal_flow::Reading::Reminder(signal_flow::Reading_Reminder_Data {
                                request_id: flow_ethos::RequestId("ab12".into()),
                                string: "again".into(),
                            }),
                            signal_flow::Reading::PriorDone(signal_flow::PriorDone_Data {
                                message_sender: flow_ethos::MessageSender::Flow,
                                string: "done".into(),
                            }),
                        ],
                    }])
                    .$project(),
                    Ok($old::Output::Queues(vec![$old::FacultyQueue {
                        target: frozen::Target::Named(audit()),
                        reading_vector: vec![
                            $old::Reading::Notice($old::Reading_Notice_Data {
                                message_sender: frozen::MessageSender::Named(design()),
                                request_id: frozen::RequestId("ab12".into()),
                                string: "Trial".into(),
                            }),
                            $old::Reading::Reminder($old::Reading_Reminder_Data {
                                request_id: frozen::RequestId("ab12".into()),
                                string: "again".into(),
                            }),
                            $old::Reading::PriorDone($old::PriorDone_Data {
                                message_sender: frozen::MessageSender::Flow,
                                string: "done".into(),
                            }),
                        ],
                    }]))
                );
                let snapshot = signal_flow::FacultyDeliverySnapshot {
                    delivery_cursor: signal_flow::DeliveryCursor(7),
                    delivery_id: flow_ethos::DeliveryId(9),
                    request_id: flow_ethos::RequestId("ab12".into()),
                    message_sender: flow_ethos::MessageSender::Named(current_design()),
                    target: signal_flow::Target::Named(current_audit()),
                    visible_delivery_state: signal_flow::VisibleDeliveryState::Queued,
                };
                let old_snapshot = || $old::FacultyDeliverySnapshot {
                    delivery_cursor: $old::DeliveryCursor(7),
                    delivery_id: frozen::DeliveryId(9),
                    request_id: frozen::RequestId("ab12".into()),
                    message_sender: frozen::MessageSender::Named(design()),
                    target: frozen::Target::Named(audit()),
                    visible_delivery_state: $old::VisibleDeliveryState::Queued,
                };
                let observation = signal_flow::FacultySendObservation {
                    store_identity: signal_flow::StoreIdentity("store".into()),
                    delivery_cursor: signal_flow::DeliveryCursor(7),
                    faculty_delivery_snapshot_vector: vec![snapshot.clone()],
                };
                let old_observation = || $old::FacultySendObservation {
                    store_identity: $old::StoreIdentity("store".into()),
                    delivery_cursor: $old::DeliveryCursor(7),
                    faculty_delivery_snapshot_vector: vec![old_snapshot()],
                };
                assert_eq!(
                    Output::SendChanged(snapshot).$project(),
                    Ok($old::Output::SendChanged(old_snapshot()))
                );
                assert_eq!(
                    Output::SendsObserved(observation.clone()).$project(),
                    Ok($old::Output::SendsObserved(old_observation()))
                );
                assert_eq!(
                    Output::DeliveriesObserved(observation.clone()).$project(),
                    Ok($old::Output::DeliveriesObserved(old_observation()))
                );
                assert_eq!(
                    Output::SendsSnapshotted(observation).$project(),
                    Ok($old::Output::SendsSnapshotted(old_observation()))
                );
            }

            /// A configured faculty is listed to the old peer by the name it
            /// holds, in the old peer's form.
            #[test]
            fn an_old_peer_reads_a_configured_faculty_in_its_form() {
                use super::super::configuring::{ConfiguredStore, permaflow};
                use meta_signal_flow::{ConfigurationChange, Input as Meta, Output as Reply};
                let fixture = ConfiguredStore::new();
                let nexus = fixture.open();
                let at = address();
                let mut definition = permaflow(at.clone(), Vec::new());
                definition.faculty = faculty(flow_ethos::Role::Audit);
                let change = ConfigurationChange::PermaflowAtAddress(definition);
                assert_eq!(
                    exchange!(
                        &nexus,
                        serve_meta,
                        Meta,
                        Meta::Configure(change.clone()),
                        Reply
                    ),
                    Reply::Configured(change)
                );
                nexus.store.seed_metaflow(flow_ethos::Metaflow {
                    address: at,
                    state: flow_ethos::State::Asleep,
                    past: flow_ethos::Past(vec![]),
                    queue: flow_ethos::Queue(vec![]),
                });
                let audit = || frozen::Role::Audit(frozen::Domain::System);
                assert_eq!(
                    exchange!(
                        &nexus,
                        serve_ordinary,
                        $old::Input,
                        $old::Input::Metaflows,
                        $old::Output
                    ),
                    $old::Output::Listed(vec![frozen::Faculty(audit())])
                );
                assert_eq!(
                    exchange!(
                        &nexus,
                        serve_ordinary,
                        $old::Input,
                        $old::Input::MetaflowsWithIds,
                        $old::Output
                    ),
                    $old::Output::ListedWithIds(vec![$old::Metaflow {
                        faculty: frozen::Faculty(audit()),
                        state: frozen::State::Asleep,
                    }])
                );
            }
        }
    };
}

ordinary_name_tests!(
    ordinary_0_87_names,
    signal_flow_087,
    crate::ordinary_087::ReadsInput087,
    crate::ordinary_087::ProjectsOutput087,
    output_087
);
ordinary_name_tests!(
    ordinary_0_88_names,
    signal_flow_088,
    crate::ordinary_088::ReadsInput088,
    crate::ordinary_088::ProjectsOutput088,
    output_088
);

/// What a meta 0.118 or 0.138 peer writes and is answered with where a
/// faculty's name stands: the Role carrying its Domain of the frozen
/// flow-ethos, and the Faculty `{ Design System }` the Nexus holds. Every
/// name-bearing arm is projected by its type, so each arrives as the other
/// form.
macro_rules! meta_name_tests {
    (
        $module:ident, $old:ident, $frozen:ident, $ordinary:ident, $permaflow:ident,
        $reads:path, $reads_fn:ident, $encodes:path, $reply_fn:ident
    ) => {
        mod $module {
            use super::*;
            use $encodes as _;
            use $frozen as frozen;
            use $reads as _;

            fn faculty(role: flow_ethos::Role) -> flow_ethos::Faculty {
                flow_ethos::Faculty {
                    role,
                    domain: flow_ethos::Domain::System,
                }
            }

            fn design() -> frozen::Role {
                frozen::Role::Design(frozen::Domain::System)
            }

            fn audit() -> frozen::Role {
                frozen::Role::Audit(frozen::Domain::System)
            }

            fn read(request: &$old::Input) -> Result<meta_signal_flow::Input, String> {
                rkyv::to_bytes::<Error>(request)
                    .unwrap()
                    .as_slice()
                    .$reads_fn()
            }

            fn answered(reply: &meta_signal_flow::Output) -> $old::Output {
                rkyv::from_bytes::<$old::Output, Error>(&reply.$reply_fn().unwrap()).unwrap()
            }

            #[test]
            fn a_name_an_old_peer_configures_arrives_as_the_current_faculty() {
                use meta_signal_flow::ConfigurationChange as Now;
                use $old::ConfigurationChange as Then;
                let old_target = || frozen::Target::Named(design());
                let target = || signal_flow::Target::Named(faculty(flow_ethos::Role::Design));
                assert_eq!(
                    read(&$old::Input::Configure(Then::Rename($old::Rename_Data {
                        target: old_target(),
                        role: audit(),
                    }))),
                    Ok(meta_signal_flow::Input::Configure(Now::Rename(
                        meta_signal_flow::Rename_Data {
                            target: target(),
                            faculty: faculty(flow_ethos::Role::Audit),
                        }
                    )))
                );
                assert_eq!(
                    read(&$old::Input::Configure(Then::NextModel(
                        $old::NextModel_Data {
                            target: old_target(),
                            model: restored!(&Model::Sol),
                        }
                    ))),
                    Ok(meta_signal_flow::Input::Configure(Now::NextModel(
                        meta_signal_flow::NextModel_Data {
                            target: target(),
                            model: Model::Sol,
                        }
                    )))
                );
                assert_eq!(
                    read(&$old::Input::Configure(Then::NextCodexServer(
                        $old::NextCodexServer_Data {
                            target: old_target(),
                            codex_server_option: None,
                        }
                    ))),
                    Ok(meta_signal_flow::Input::Configure(Now::NextCodexServer(
                        meta_signal_flow::NextCodexServer_Data {
                            target: target(),
                            codex_server_option: None,
                        }
                    )))
                );
                // A declaration's name is the Faculty its two words name.
                let at = a_permaflow_address_of_no_known_harness();
                let declared = super::super::configuring::permaflow(at.clone(), vec![]);
                let mut written = declared.clone();
                written.faculty = faculty(flow_ethos::Role::Audit);
                let meta_signal_flow::Input::Configure(Now::Metaflows(arrived)) =
                    read(&$old::Input::Configure(Then::Metaflows(vec![
                        old_declaration(&written),
                    ])))
                    .unwrap()
                else {
                    panic!("a Metaflows arrives as Metaflows");
                };
                assert_eq!(arrived, vec![written]);
            }

            fn old_declaration(
                entry: &meta_signal_flow::ConfigureMetaflow,
            ) -> $old::ConfigureMetaflow {
                $old::ConfigureMetaflow {
                    address: restored!(&entry.address),
                    role: {
                        use crate::faculty_crossing::BecomesFormerName;
                        entry.faculty.former_name().unwrap()
                    },
                    root_option: restored!(&entry.root_option),
                    leave_outs: restored!(&entry.leave_outs),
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

            #[test]
            fn a_name_in_a_message_an_old_peer_types_arrives_as_the_current_faculty() {
                let request = |message: fn($old::Letter) -> $old::Message| $old::DeliveryRequest {
                    typing_idempotency_key: $old::TypingIdempotencyKey("key".into()),
                    flow_id: restored!(&flow_ethos::FlowId("abcdef".into())),
                    message: message($old::Letter {
                        visible_sender: restored!(&signal_flow::VisibleSender::Unbound),
                        content: $old::Content::Waking(vec![$ordinary::Reading::Notice(
                            $ordinary::Reading_Notice_Data {
                                message_sender: frozen::MessageSender::Named(design()),
                                request_id: restored!(&flow_ethos::RequestId("ab12".into())),
                                string: "Trial".into(),
                            },
                        )]),
                    }),
                };
                let current =
                    |message: fn(meta_signal_flow::Letter) -> meta_signal_flow::Message| {
                        meta_signal_flow::DeliveryRequest {
                            typing_idempotency_key: meta_signal_flow::TypingIdempotencyKey(
                                "key".into(),
                            ),
                            flow_id: flow_ethos::FlowId("abcdef".into()),
                            message: message(meta_signal_flow::Letter {
                                visible_sender: signal_flow::VisibleSender::Unbound,
                                content: meta_signal_flow::Content::Waking(vec![
                                    signal_flow::Reading::Notice(
                                        signal_flow::Reading_Notice_Data {
                                            message_sender: flow_ethos::MessageSender::Named(
                                                faculty(flow_ethos::Role::Design),
                                            ),
                                            request_id: flow_ethos::RequestId("ab12".into()),
                                            string: "Trial".into(),
                                        },
                                    ),
                                ]),
                            }),
                        }
                    };
                assert_eq!(
                    read(&$old::Input::TypeMessage(request($old::Message::Soft))),
                    Ok(meta_signal_flow::Input::TypeMessage(current(
                        meta_signal_flow::Message::Soft
                    )))
                );
                assert_eq!(
                    read(&$old::Input::Vet(request($old::Message::HardAbrupt))),
                    Ok(meta_signal_flow::Input::Vet(current(
                        meta_signal_flow::Message::HardAbrupt
                    )))
                );
            }

            #[test]
            fn a_name_the_nexus_answers_with_reaches_the_old_peer_in_its_form() {
                let current_design = || faculty(flow_ethos::Role::Design);
                let current_audit = || faculty(flow_ethos::Role::Audit);
                let at = a_permaflow_address_of_no_known_harness();
                let refused = |refusal| meta_signal_flow::Output::ConfigureRefused(refusal);
                assert_eq!(
                    answered(&refused(
                        meta_signal_flow::ConfigureRefusal::UnknownFaculty(
                            signal_flow::Target::Named(current_design())
                        )
                    )),
                    $old::Output::ConfigureRefused($old::ConfigureRefusal::UnknownFaculty(
                        frozen::Target::Named(design())
                    ))
                );
                assert_eq!(
                    answered(&refused(meta_signal_flow::ConfigureRefusal::NameTaken(
                        current_audit()
                    ))),
                    $old::Output::ConfigureRefused($old::ConfigureRefusal::NameTaken(audit()))
                );
                assert_eq!(
                    answered(&refused(meta_signal_flow::ConfigureRefusal::NameDiffers(
                        meta_signal_flow::DeclaredNameDiffers {
                            address: at.clone(),
                            declared_name: meta_signal_flow::DeclaredName(current_design()),
                            held_name: meta_signal_flow::HeldName(current_audit()),
                        }
                    ))),
                    $old::Output::ConfigureRefused($old::ConfigureRefusal::NameDiffers(
                        $old::DeclaredNameDiffers {
                            address: restored!(&at),
                            declared_name: $old::DeclaredName(design()),
                            held_name: $old::HeldName(audit()),
                        }
                    ))
                );
                let directory = meta_signal_flow::Output::FacultyDirectory(
                    meta_signal_flow::FacultyDirectory {
                        directory: meta_signal_flow::Directory(vec![
                            flow_ethos::FacultyDirectoryEntry {
                                faculty_id: flow_ethos::FacultyId("id".into()),
                                address: at.clone(),
                                faculty: current_design(),
                                former: flow_ethos::Former(vec![current_audit()]),
                                model: Model::Terra,
                                codex_server_option: None,
                            },
                        ]),
                        added_roles: meta_signal_flow::AddedRoles(vec![]),
                        added_domains: meta_signal_flow::AddedDomains(vec![]),
                        default_server: meta_signal_flow::DefaultServer(None),
                    },
                );
                let $old::Output::FacultyDirectory(read) = answered(&directory) else {
                    panic!("a directory is answered as a directory");
                };
                let [entry] = read.directory.0.as_slice() else {
                    panic!("one entry");
                };
                assert_eq!(entry.role, design());
                assert_eq!(entry.former.0, vec![audit()]);
                assert_eq!(entry.address, restored!(&at));
                // A configured name is read back as the old peer's Role.
                let configured = super::super::configuring::permaflow(at.clone(), vec![]);
                let mut written = configured.clone();
                written.faculty = current_audit();
                let reply = answered(&meta_signal_flow::Output::Configured(
                    meta_signal_flow::ConfigurationChange::PermaflowAtAddress(written.clone()),
                ));
                let $old::Output::Configured($old::ConfigurationChange::$permaflow(declared)) =
                    reply
                else {
                    panic!("a configured declaration is answered as a declaration");
                };
                assert_eq!(declared.role, audit());
            }
        }
    };
}

meta_name_tests!(
    meta_0_118_names,
    retained_meta_118,
    retained_flow_ethos_harness_features,
    signal_flow_081,
    Permaflow,
    crate::retained_meta_118::ReadsMeta118Request,
    read_meta_118_request,
    crate::retained_meta_118::EncodesMeta118Reply,
    meta_118_reply
);
meta_name_tests!(
    meta_0_138_names,
    meta_signal_flow_138,
    retained_flow_ethos_role_names,
    signal_flow_088,
    PermaflowAtAddress,
    crate::retained_meta_138::ReadsMeta138Request,
    read_meta_138_request,
    crate::retained_meta_138::EncodesMeta138Reply,
    meta_138_reply
);

/// Meta 0.138 is the current text but for the names: a permaflow
/// declaration's and a rename's `role`, the names a refusal holds of a
/// declared name that differs, and `NameTaken`, each a Role where the current
/// contract has a Faculty. It greets with a digest of its own text and the
/// ordinary 0.88 text it nests.
#[test]
fn the_meta_0_138_entrance_differs_only_in_the_names() {
    use meta_signal_flow_138 as old;
    assert_eq!(
        written_beyond(old::ETHOS, meta_signal_flow::ETHOS),
        [
            "ConfigureMetaflow.{ Address Role Option<Root> LeaveOuts SystemModules PromptModules \
                FlowKind ToolSet Continuity RefreshMode Purpose Records Effort }",
            "ConfigureRefusal.[ ContextWarningConfigurationRefused.ContextWarningConfigurationRefusal \
                HandoverConfigurationRefused.HandoverConfigurationRefusal StoreRefused DuplicateEntry \
                CodexModelsOverlap TopicRefused.Topic MinutesRefused.MinutesRefusal \
                CountersRefused.CountersRefusal RequestIdDrawsRefused AnnouncementTriesRefused \
                UnknownPermaflowAtAddress.Address UnknownFeature.FeatureName UnknownModule.ModuleIdentity \
                CurriculumUnavailable EndedTurnRetentionRefused WaitRefused.WaitName AncestryLimitRefused \
                EffortModelMismatch.Model UndeclaredModelRange.ConfigureModel UnknownFaculty.Target \
                NameTaken.Role NameUnregistered.VariantName NameDiffers.DeclaredNameDiffers \
                VariantFixed.VariantName UnknownPermaflow.Faculty ReadinessLinesRefused ]",
            "DeclaredNameDiffers.{ Address DeclaredName.Role HeldName.Role }",
            "Rename.{ Target Role }",
            "flow_ethos:[ Context Verbatim NativeInput QueueEntry OrdinarySocketPath MetaSocketPath \
                SourceRoot ClientPath Home ControlSocketPath CodexEndpoint KeyName CommandSigil InterruptKeys \
                SubmitKeys HarnessProfile HarnessProfiles MetaAspects MessageNexusPath MessageNexusBinary Lease \
                Subaspect Topic Model Address DeliveryId RequestId Metaflow MetaflowState.State Lock Minutes \
                Role VariantName Target CodexServer FacultyId Faculty FacultyDirectoryEntry FeatureName \
                HarnessName HarnessFeatures ] ]",
        ]
    );
    assert_eq!(
        <meta_signal_flow_138::Input as Contracted>::contract_digest(),
        signal::Handshake::of_source(&format!(
            "{}\n{}",
            meta_signal_flow_138::ETHOS,
            signal_flow_088::ETHOS
        ))
        .contract_digest
    );
    assert_ne!(
        <meta_signal_flow_138::Input as Contracted>::contract_digest(),
        meta_signal_flow::Input::contract_digest()
    );
    assert_ne!(
        <meta_signal_flow_138::Input as Contracted>::contract_digest(),
        <::retained_meta_118::Input as Contracted>::contract_digest()
    );
}

/// A meta 0.138 peer is greeted and answered in its own contract, at its own
/// entrance, and reads a configured faculty by the Role carrying its Domain
/// that its contract writes.
#[test]
fn a_meta_0_138_peer_is_greeted_and_answered() {
    use super::configuring::{ConfiguredStore, permaflow};
    use meta_signal_flow::{ConfigurationChange, Input as Meta, Output as Reply};
    use meta_signal_flow_138 as old;
    let fixture = ConfiguredStore::new();
    let nexus = fixture.open();
    let at = a_permaflow_address_of_no_known_harness();
    let mut definition = permaflow(at.clone(), Vec::new());
    definition.faculty = flow_ethos::Faculty {
        role: flow_ethos::Role::Audit,
        domain: flow_ethos::Domain::System,
    };
    let change = ConfigurationChange::PermaflowAtAddress(definition);
    assert_eq!(
        exchange!(
            &nexus,
            serve_meta,
            Meta,
            Meta::Configure(change.clone()),
            Reply
        ),
        Reply::Configured(change)
    );
    let old::Output::FacultyDirectory(directory) = exchange!(
        &nexus,
        serve_meta,
        old::Input,
        old::Input::Faculties,
        old::Output
    ) else {
        panic!("a 0.138 peer reads the directory as a directory");
    };
    let entry = directory
        .directory
        .0
        .iter()
        .find(|entry| entry.address == restored!(&at))
        .expect("the configured faculty is listed");
    assert_eq!(
        entry.role,
        retained_flow_ethos_role_names::Role::Audit(retained_flow_ethos_role_names::Domain::System)
    );
    // The same Configuration read over 0.138 holds the declaration under the
    // 0.138 name.
    let old::Output::Configuration(snapshot) = exchange!(
        &nexus,
        serve_meta,
        old::Input,
        old::Input::Configuration,
        old::Output
    ) else {
        panic!("a 0.138 peer reads the Configuration");
    };
    assert!(snapshot.configured_metaflows.0.iter().any(|declared| {
        declared.address == restored!(&at)
            && declared.role
                == retained_flow_ethos_role_names::Role::Audit(
                    retained_flow_ethos_role_names::Domain::System,
                )
    }));
}

/// The names only meta 0.138 holds: a faculty delivered to or removed, a
/// declaration amended by its name, and the definitions read back, each the
/// 0.138 `Faculty` newtype of a Role on its wire.
#[test]
fn the_names_only_meta_0_138_holds_cross_by_their_type() {
    use crate::retained_meta_138::{EncodesMeta138Reply, ReadsMeta138Request};
    use meta_signal_flow_138 as old;
    use retained_flow_ethos_role_names as frozen;
    let design = || frozen::Faculty(frozen::Role::Design(frozen::Domain::System));
    let current = || flow_ethos::Faculty {
        role: flow_ethos::Role::Design,
        domain: flow_ethos::Domain::System,
    };
    let read = |request: old::Input| {
        rkyv::to_bytes::<Error>(&request)
            .unwrap()
            .as_slice()
            .read_meta_138_request()
    };
    let answered = |reply: meta_signal_flow::Output| {
        rkyv::from_bytes::<old::Output, Error>(&reply.meta_138_reply().unwrap()).unwrap()
    };
    assert_eq!(
        read(old::Input::Deliver(design())),
        Ok(meta_signal_flow::Input::Deliver(current()))
    );
    assert_eq!(
        read(old::Input::Remove(old::Removal::Permaflow(design()))),
        Ok(meta_signal_flow::Input::Remove(
            meta_signal_flow::Removal::Permaflow(current())
        ))
    );
    assert_eq!(
        read(old::Input::Configure(old::ConfigurationChange::Amend(
            old::Amend_Data {
                faculty: design(),
                change: old::Change::Name(design()),
            }
        ))),
        Ok(meta_signal_flow::Input::Configure(
            meta_signal_flow::ConfigurationChange::Amend(meta_signal_flow::Amend_Data {
                faculty: current(),
                change: meta_signal_flow::Change::Name(current()),
            })
        ))
    );
    assert_eq!(
        answered(meta_signal_flow::Output::Delivered(current())),
        old::Output::Delivered(design())
    );
    assert_eq!(
        answered(meta_signal_flow::Output::DeliveryFacultyUnknown(current())),
        old::Output::DeliveryFacultyUnknown(design())
    );
    assert_eq!(
        answered(meta_signal_flow::Output::Removed(
            meta_signal_flow::Removal::Permaflow(current())
        )),
        old::Output::Removed(old::Removal::Permaflow(design()))
    );
    assert_eq!(
        answered(meta_signal_flow::Output::ConfigureRefused(
            meta_signal_flow::ConfigureRefusal::UnknownPermaflow(current())
        )),
        old::Output::ConfigureRefused(old::ConfigureRefusal::UnknownPermaflow(design()))
    );
}

/// The tagged requests the flow-mcp of Flow 0.95 writes, ordinary 0.88 and
/// meta 0.138 each inside its FromFlowId, are greeted by their own digest,
/// which is neither the current tagged entrance's nor the direct one's, and
/// are answered inside the old Reply.
mod flow_0_95_flow_mcp {
    use super::*;
    use flow_mcp_signal::retained_0_95 as retained;
    use retained_flow_ethos_role_names as frozen;
    use signal_flow_088 as old;

    fn bound_flow(fixture: &NexusFixture) -> FlowId {
        fixture.set_agents(vec![fixture.current_agent()]);
        fixture.register_with(FlowLifecycle::Active);
        let flow_id = fixture.node().flow_id;
        fixture.nexus.store.seed_metaflow(flow_ethos::Metaflow {
            address: signal_flow::Address {
                aspect: Aspect::Psyche,
                topic: flow_ethos::Topic("core".into()),
                model: Model::Opus,
            },
            state: flow_ethos::State::Awake(flow_id.clone()),
            past: flow_ethos::Past(vec![]),
            queue: flow_ethos::Queue(vec![]),
        });
        flow_id
    }

    #[test]
    fn the_retained_greetings_are_their_own() {
        let digests = [
            Input::contract_digest(),
            meta_signal_flow::Input::contract_digest(),
            ordinary::FromFlowId::contract_digest(),
            meta::FromFlowId::contract_digest(),
            old::Input::contract_digest(),
            meta_signal_flow_138::Input::contract_digest(),
            retained::ordinary::FromFlowId::contract_digest(),
            retained::meta::FromFlowId::contract_digest(),
        ];
        assert_eq!(
            digests
                .iter()
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            digests.len()
        );
        // The two retained ones are the digests Flow 0.95's flow-mcp-signal
        // 0.4.1 greeted with.
        assert_eq!(
            retained::ordinary::FromFlowId::contract_digest().0,
            -8_959_963_932_636_827_683
        );
        assert_eq!(
            retained::meta::FromFlowId::contract_digest().0,
            -3_080_858_874_849_956_504
        );
    }

    #[test]
    fn a_name_a_0_95_flow_mcp_sends_arrives_as_the_current_faculty() {
        use crate::ordinary_088::ReadsInput088;
        let design = || {
            old::Input::Send(old::TargetedRequest {
                target: frozen::Target::Named(frozen::Role::Design(frozen::Domain::System)),
                sendable_request: old::SendableRequest::Notice("hello".into()),
            })
        };
        assert_eq!(
            design().current_input(),
            Ok(Input::Send(signal_flow::TargetedRequest {
                target: signal_flow::Target::Named(flow_ethos::Faculty {
                    role: flow_ethos::Role::Design,
                    domain: flow_ethos::Domain::System,
                }),
                sendable_request: signal_flow::SendableRequest::Notice("hello".into()),
            }))
        );
        // Through the Nexus: the name is read as the current Faculty, no
        // such faculty is declared, and the refusal is answered in the form
        // the sender wrote, inside the old Reply.
        let fixture = NexusFixture::new();
        let flow_id = bound_flow(&fixture);
        let reply = exchange!(
            &fixture.nexus,
            serve_ordinary,
            retained::ordinary::FromFlowId,
            retained::ordinary::FromFlowId {
                flow_id: flow_id.clone(),
                input: design()
            },
            retained::ordinary::Reply
        );
        assert_eq!(
            reply,
            retained::ordinary::Reply::Answered(old::Output::UnknownFaculty(
                frozen::Target::Named(frozen::Role::Design(frozen::Domain::System))
            ))
        );
        let unbound = FlowId(format!("{}ef", flow_id.0));
        assert_eq!(
            exchange!(
                &fixture.nexus,
                serve_ordinary,
                retained::ordinary::FromFlowId,
                retained::ordinary::FromFlowId {
                    flow_id: unbound.clone(),
                    input: design()
                },
                retained::ordinary::Reply
            ),
            retained::ordinary::Reply::UnknownFlow(unbound)
        );
    }

    #[test]
    fn a_0_95_meta_request_is_answered_in_the_old_meta() {
        let fixture = NexusFixture::new();
        let flow_id = bound_flow(&fixture);
        let retained::meta::Reply::Answered(meta_signal_flow_138::Output::FacultyDirectory(_)) = exchange!(
            &fixture.nexus,
            serve_meta,
            retained::meta::FromFlowId,
            retained::meta::FromFlowId {
                flow_id: flow_id.clone(),
                input: meta_signal_flow_138::Input::Faculties
            },
            retained::meta::Reply
        ) else {
            panic!("a 0.95 meta request is answered with the old directory");
        };
        let unbound = FlowId(format!("{}ef", flow_id.0));
        assert_eq!(
            exchange!(
                &fixture.nexus,
                serve_meta,
                retained::meta::FromFlowId,
                retained::meta::FromFlowId {
                    flow_id: unbound.clone(),
                    input: meta_signal_flow_138::Input::Faculties
                },
                retained::meta::Reply
            ),
            retained::meta::Reply::UnknownFlow(unbound)
        );
    }
}

/// A greeting through a retained entrance is kept once for each client
/// executable, so the journal says each pair once; the current contract's
/// entrances are not kept (15ni).
#[test]
fn a_retained_entrance_greeting_is_kept_once_for_each_executable() {
    use crate::caller::CallerProcess;
    use crate::tagged_entrance::{JournalsEntranceGreetings, SignalEntrance};
    let fixture = NexusFixture::new();
    let nexus = &fixture.nexus;
    let this = Some(CallerProcess {
        process_id: std::process::id(),
    });
    let kept = || {
        nexus
            .entrance_greetings
            .0
            .lock()
            .unwrap()
            .iter()
            .cloned()
            .collect::<Vec<_>>()
    };

    nexus.greeted_through(SignalEntrance::Direct, None, this);
    nexus.greeted_through(SignalEntrance::Tagged, None, this);
    assert!(kept().is_empty());

    nexus.greeted_through(SignalEntrance::Ordinary088, None, this);
    nexus.greeted_through(SignalEntrance::Ordinary088, None, this);
    nexus.greeted_through(SignalEntrance::TaggedMeta138, None, this);
    let mut greeted = kept();
    greeted.sort_by_key(|(entrance, _)| format!("{entrance:?}"));
    let executable = std::fs::read_link(format!("/proc/{}/exe", std::process::id())).ok();
    assert!(executable.is_some());
    assert_eq!(
        greeted,
        vec![
            (SignalEntrance::Ordinary088, executable.clone()),
            (SignalEntrance::TaggedMeta138, executable),
        ]
    );
}
