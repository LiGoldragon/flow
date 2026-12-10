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

/// A value of the other pin's type of the same declaration, restored from
/// the archive of this one: the way a test names a retained peer's value
/// whose type tree is declared identically at both pins.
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
/// Answered, over the direct 0.79 entrance; an id no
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

    assert!(nexus.store.read_send_outcomes().unwrap().is_empty());
}

/// Every old input the retained entrances refuse is refused before it takes
/// any effect: nothing is admitted and no outcome is recorded, and the
/// refusal names the arm.
#[test]
fn retained_refused_arms_are_refused_before_effect() {
    let fixture = NexusFixture::new();
    let nexus = &fixture.nexus;
    let before = nexus.store.read_send_outcomes().unwrap().len();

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
    assert_eq!(nexus.store.read_send_outcomes().unwrap().len(), before);
}

/// The retained ordinary wire reads a send's acceptance with its delivery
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

/// Ordinary 0.87 is the text of ordinary 0.89 but for `HeldElsewhere.Address`,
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
    let without = signal_flow_089::ETHOS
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

/// Ordinary 0.88 is the text of ordinary 0.89, and greets with a digest of its
/// own where ordinary 0.89 adds the flow-ethos text its types come from.
#[test]
fn the_ordinary_0_88_entrance_has_the_current_text_and_its_own_greeting() {
    assert_eq!(signal_flow_088::ETHOS, signal_flow_089::ETHOS);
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

/// What a meta 0.138 peer writes and is answered with where a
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

/// Meta 0.138 is the text of meta 0.139 but for the names: a permaflow
/// declaration's and a rename's `role`, the names a refusal holds of a
/// declared name that differs, and `NameTaken`, each a Role where meta 0.139
/// has a Faculty. It greets with a digest of its own text and the
/// ordinary 0.88 text it nests.
#[test]
fn the_meta_0_138_entrance_differs_only_in_the_names() {
    use meta_signal_flow_138 as old;
    assert_eq!(
        written_beyond(old::ETHOS, meta_signal_flow_139::ETHOS),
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

/// The tagged request the flow-mcp of Flow 0.95 writes, ordinary 0.88 inside
/// its FromFlowId, is greeted by its own digest, which is neither the current
/// tagged entrance's nor the direct one's, and is answered inside the old
/// Reply.
mod flow_0_95_flow_mcp {
    use super::*;
    use flow_mcp_signal::retained_0_95 as retained;
    use retained_flow_ethos_role_names as frozen;
    use signal_flow_088 as old;

    pub(super) fn bound_flow(fixture: &NexusFixture) -> FlowId {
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
        ];
        assert_eq!(
            digests
                .iter()
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            digests.len()
        );
        // The retained one is the digest Flow 0.95's flow-mcp-signal 0.4.1
        // greeted with.
        assert_eq!(
            retained::ordinary::FromFlowId::contract_digest().0,
            -8_959_963_932_636_827_683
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
}

/// Ordinary 0.89 is the current text but for the one refusal variant ordinary
/// 0.90 appended to `Refusal` and to `VisibleRefusal`, `WrongAnswer`, and the
/// `RequestKind` it names, and for the input Current, which took an Address
/// where ordinary 0.91 takes a Target. It is built on the current flow-ethos,
/// so it greets with its own text and that text, as the current contract does.
#[test]
fn the_ordinary_0_89_entrance_differs_only_in_the_wrong_answer() {
    assert_eq!(
        written_beyond(signal_flow_089::ETHOS, signal_flow::ETHOS),
        [
            "Current.Address",
            "HeldElsewhere.Address ]",
            "HeldElsewhere.Address ]",
        ]
    );
    assert_eq!(
        written_beyond(signal_flow::ETHOS, signal_flow_089::ETHOS),
        [
            "Current.Target",
            "HeldElsewhere.Address",
            "HeldElsewhere.Address",
            "RequestKind.[ Order Question Living Result Notice Task Done Reminder ]",
            "WrongAnswer.{ RequestId RequestKind } ]",
            "WrongAnswer.{ RequestId RequestKind } ]",
        ]
    );
    assert_eq!(
        <signal_flow_089::Input as Contracted>::contract_digest(),
        signal::Handshake::of_source(&format!(
            "{}\n{}",
            signal_flow_089::ETHOS,
            flow_ethos::ETHOS
        ))
        .contract_digest
    );
    assert_ne!(
        <signal_flow_089::Input as Contracted>::contract_digest(),
        Input::contract_digest()
    );
    assert_ne!(
        <signal_flow_089::Input as Contracted>::contract_digest(),
        <signal_flow_088::Input as Contracted>::contract_digest()
    );
}

/// An ordinary 0.89 peer is greeted and answered in its own contract, at its
/// own entrance and no other, and what it writes is the current request.
#[test]
fn an_ordinary_0_89_peer_is_greeted_and_answered() {
    use crate::ordinary_089::ReadsInput089;
    use signal_flow_089 as old;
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
        old::Input::Current(at.clone()),
        old::Output
    );
    served.unwrap();
    let old::Output::Current(_) = reply else {
        panic!("an ordinary 0.89 Current is answered Current: {reply:?}");
    };
    assert_eq!(old::Input::Metaflows.current_input(), Ok(Input::Metaflows));
    assert_eq!(
        old::Input::Answer(flow_ethos::RequestId("ab12".into())).current_input(),
        Ok(Input::Answer(flow_ethos::RequestId("ab12".into())))
    );
    assert_eq!(
        old::Input::Current(at.clone()).current_input(),
        Ok(Input::Current(signal_flow::Target::Addressed(at)))
    );
}

/// A wrong answer is the `Unresolved` an ordinary 0.89 peer was answered
/// with, wherever a refusal stands: the replies Refused and SendRefused, and
/// the refusal a failed send, a reached recipient, a delivery state and a
/// send observation hold. Every other refusal crosses as it is.
#[test]
fn a_wrong_answer_is_unresolved_to_an_ordinary_0_89_peer() {
    use crate::ordinary_089::ProjectsOutput089;
    use signal_flow_089 as old;
    let wrong = || {
        signal_flow::Refusal::WrongAnswer(signal_flow::Refusal_WrongAnswer_Data {
            request_id: flow_ethos::RequestId("ab12".into()),
            request_kind: signal_flow::RequestKind::Question,
        })
    };
    let visible_wrong = || {
        signal_flow::VisibleRefusal::WrongAnswer(signal_flow::VisibleRefusal_WrongAnswer_Data {
            request_id: flow_ethos::RequestId("ab12".into()),
            request_kind: signal_flow::RequestKind::Order,
        })
    };
    assert_eq!(
        signal_flow::Output::Refused(wrong()).output_089(),
        Ok(old::Output::Refused(old::Refusal::Unresolved))
    );
    assert_eq!(
        signal_flow::Output::SendRefused(visible_wrong()).output_089(),
        Ok(old::Output::SendRefused(old::VisibleRefusal::Unresolved))
    );
    assert_eq!(
        signal_flow::Output::Failed(signal_flow::VisibleSendFailure::Unadmitted(
            signal_flow::VisibleSendFailureReason::Refused(visible_wrong())
        ))
        .output_089(),
        Ok(old::Output::Failed(old::VisibleSendFailure::Unadmitted(
            old::VisibleSendFailureReason::Refused(old::VisibleRefusal::Unresolved)
        )))
    );
    assert_eq!(
        signal_flow::Output::SentSeveral(vec![
            signal_flow::Reached::Down(a_permaflow_address_of_no_known_harness()),
            signal_flow::Reached::Refused(visible_wrong()),
        ])
        .output_089(),
        Ok(old::Output::SentSeveral(vec![
            old::Reached::Down(a_permaflow_address_of_no_known_harness()),
            old::Reached::Refused(old::VisibleRefusal::Unresolved),
        ]))
    );
    let accepted = |state| signal_flow::VisibleSendAcceptance {
        request_id: flow_ethos::RequestId("ab12".into()),
        delivery_id: flow_ethos::DeliveryId(7),
        visible_delivery_state: state,
    };
    assert_eq!(
        signal_flow::Output::SendAccepted(accepted(signal_flow::VisibleDeliveryState::Failed(
            visible_wrong()
        )))
        .output_089(),
        Ok(old::Output::SendAccepted(old::VisibleSendAcceptance {
            request_id: flow_ethos::RequestId("ab12".into()),
            delivery_id: flow_ethos::DeliveryId(7),
            visible_delivery_state: old::VisibleDeliveryState::Failed(
                old::VisibleRefusal::Unresolved
            ),
        }))
    );
    // A refusal the 0.89 contract has crosses as it is, with its payload.
    let at = a_permaflow_address_of_no_known_harness();
    assert_eq!(
        signal_flow::Output::Refused(signal_flow::Refusal::HeldElsewhere(at.clone())).output_089(),
        Ok(old::Output::Refused(old::Refusal::HeldElsewhere(at)))
    );
    assert_eq!(
        signal_flow::Output::Refused(signal_flow::Refusal::Unresolved).output_089(),
        Ok(old::Output::Refused(old::Refusal::Unresolved))
    );
}

/// Meta 0.139 is the current text but for what meta 0.140 appended: the input
/// Readdress, the outputs Readdressed and ReaddressRefused with the types they
/// hold, the `TaskReminderText` variant of a configuration change and the last
/// field of the snapshot. It greets with a digest of its own text, the
/// ordinary 0.89 text it nests and the flow-ethos text.
#[test]
fn the_meta_0_139_entrance_differs_only_in_what_0_140_appended() {
    assert_eq!(
        written_beyond(meta_signal_flow_139::ETHOS, meta_signal_flow::ETHOS),
        [
            "ConfigurationSnapshot.{ ConfiguredNexus.ConfigureNexus ConfiguredModels.⟦ \
                ConfigureModel ⟧ ConfiguredThresholds.⟦ ConfigureThreshold ⟧ \
                ConfiguredHandoverPolicies.HandoverPoliciesConfiguration \
                ConfiguredHandoverArchive.HandoverArchiveConfiguration \
                ConfiguredHandoverCount.HandoverCountConfiguration \
                ConfiguredPublicationDeadline.Duration ConfiguredSendServers.⟦ \
                ConfigureSendServer ⟧ ConfiguredMetaflows.⟦ ConfigureMetaflow ⟧ \
                ConfiguredHarnessFlags.⟦ ConfigureHarnessFlags ⟧ \
                ConfiguredInvestigation.Option<Address> ConfiguredDefaultMinutes.Minutes \
                ConfiguredHeartbeat.Option<HeartbeatConfig> ConfiguredProtectedAddresses.⟦ \
                Address ⟧ ConfiguredCounters.ConfigureCounters \
                ConfiguredRequestIdDraws.DrawBound ConfiguredAnnouncementTries.TryBound \
                ConfiguredHarnessHook.HarnessHookConfiguration \
                ConfiguredContextWarningPolicies.⟦ ContextWarningPolicy ⟧ \
                ConfiguredHarnessHookEvents.⟦ HarnessHookEvent ⟧ SuccessorRecoveryText \
                ConfiguredEndedTurnRetention.TurnRetentionBound ConfiguredModelEfforts.⟦ \
                ModelEffort ⟧ ConfiguredWaits.⟦ StepWait ⟧ ConfiguredAncestryLimit.AncestorBound \
                ConfiguredReadinessLines.LineBound }",
            "ReadinessLines.LineBound ]",
            "RegisterVisitor.{ Address Session } ]",
            "VisitorRegistered.FlowId ]",
        ]
    );
    assert_eq!(
        written_beyond(meta_signal_flow::ETHOS, meta_signal_flow_139::ETHOS),
        [
            "AddressHold ]",
            "ConfigurationSnapshot.{ ConfiguredNexus.ConfigureNexus ConfiguredModels.⟦ \
                ConfigureModel ⟧ ConfiguredThresholds.⟦ ConfigureThreshold ⟧ \
                ConfiguredHandoverPolicies.HandoverPoliciesConfiguration \
                ConfiguredHandoverArchive.HandoverArchiveConfiguration \
                ConfiguredHandoverCount.HandoverCountConfiguration \
                ConfiguredPublicationDeadline.Duration ConfiguredSendServers.⟦ \
                ConfigureSendServer ⟧ ConfiguredMetaflows.⟦ ConfigureMetaflow ⟧ \
                ConfiguredHarnessFlags.⟦ ConfigureHarnessFlags ⟧ \
                ConfiguredInvestigation.Option<Address> ConfiguredDefaultMinutes.Minutes \
                ConfiguredHeartbeat.Option<HeartbeatConfig> ConfiguredProtectedAddresses.⟦ \
                Address ⟧ ConfiguredCounters.ConfigureCounters \
                ConfiguredRequestIdDraws.DrawBound ConfiguredAnnouncementTries.TryBound \
                ConfiguredHarnessHook.HarnessHookConfiguration \
                ConfiguredContextWarningPolicies.⟦ ContextWarningPolicy ⟧ \
                ConfiguredHarnessHookEvents.⟦ HarnessHookEvent ⟧ SuccessorRecoveryText \
                ConfiguredEndedTurnRetention.TurnRetentionBound ConfiguredModelEfforts.⟦ \
                ModelEffort ⟧ ConfiguredWaits.⟦ StepWait ⟧ ConfiguredAncestryLimit.AncestorBound \
                ConfiguredReadinessLines.LineBound TaskReminderText }",
            "Down",
            "FreshLaunch",
            "NotAtRest",
            "NotHeld",
            "OrderedReplacement",
            "Parked",
            "Pending.ReaddressPending",
            "Readdress.{ Target Address } ]",
            "ReaddressPending.[ Handover",
            "ReaddressRefusal.[ Unknown.Target",
            "ReaddressRefused.ReaddressRefusal ]",
            "Readdressed.{ Faculty Address Address }",
            "ReadinessLines.LineBound",
            "RegisterVisitor.{ Address Session }",
            "Restart",
            "StoreRefused.StoreFailure ]",
            "SuccessorIntent",
            "Taken.Address",
            "TaskReminderText ]",
            "TaskReminderText.String",
            "UnbegunLaunch",
            "VisitorRegistered.FlowId",
        ]
    );
    assert_eq!(
        <meta_signal_flow_139::Input as Contracted>::contract_digest(),
        signal::Handshake::of_source(&format!(
            "{}\n{}\n{}",
            meta_signal_flow_139::ETHOS,
            signal_flow_089::ETHOS,
            flow_ethos::ETHOS
        ))
        .contract_digest
    );
    assert_ne!(
        <meta_signal_flow_139::Input as Contracted>::contract_digest(),
        meta_signal_flow::Input::contract_digest()
    );
    assert_ne!(
        <meta_signal_flow_139::Input as Contracted>::contract_digest(),
        <meta_signal_flow_138::Input as Contracted>::contract_digest()
    );
}

/// A meta 0.139 peer is greeted and answered in its own contract, at its own
/// entrance: its Configuration is the snapshot without the task reminder text,
/// and a configuration change it writes is the current one.
#[test]
fn a_meta_0_139_peer_is_greeted_and_answered() {
    use super::configuring::{ConfiguredStore, permaflow};
    use meta_signal_flow::{ConfigurationChange, Input as Meta, Output as Reply};
    use meta_signal_flow_139 as old;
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
            old::Input,
            old::Input::Configure(restored!(&change)),
            old::Output
        ),
        old::Output::Configured(restored!(&change))
    );
    let old::Output::Configuration(snapshot) = exchange!(
        &nexus,
        serve_meta,
        old::Input,
        old::Input::Configuration,
        old::Output
    ) else {
        panic!("a 0.139 peer reads the Configuration");
    };
    assert!(
        snapshot
            .configured_metaflows
            .0
            .iter()
            .any(|declared| declared.address == at)
    );
    // The current snapshot, read over the current contract, is the same
    // declarations and one field more.
    let Reply::Configuration(current) =
        exchange!(&nexus, serve_meta, Meta, Meta::Configuration, Reply)
    else {
        panic!("the current peer reads the Configuration");
    };
    assert_eq!(
        snapshot.configured_metaflows,
        restored!(&current.configured_metaflows)
    );
}

/// What meta 0.140 appended has no 0.139 form: a Readdressed, a
/// ReaddressRefused and a Configured that echoes the task reminder text fail
/// the projection before any reply is written, worded as the other retained
/// contracts word it; what a 0.139 peer has is projected as it was.
#[test]
fn what_meta_0_140_appended_cannot_answer_a_meta_0_139_peer() {
    use crate::retained_meta_139::{EncodesMeta139Reply, ReadsMeta139Request};
    use meta_signal_flow::{ConfigurationChange, Output as Reply};
    use meta_signal_flow_139 as old;
    let at = a_permaflow_address_of_no_known_harness();
    let faculty = flow_ethos::Faculty {
        role: flow_ethos::Role::Design,
        domain: flow_ethos::Domain::System,
    };
    assert_eq!(
        Reply::Readdressed(meta_signal_flow::Readdressed_Data {
            faculty,
            first_address: at.clone(),
            second_address: at.clone(),
        })
        .meta_139_reply(),
        Err("meta 0.139 contract's Readdressed has no current counterpart".to_owned())
    );
    assert_eq!(
        Reply::ReaddressRefused(meta_signal_flow::ReaddressRefusal::NotHeld).meta_139_reply(),
        Err("meta 0.139 contract's ReaddressRefused has no current counterpart".to_owned())
    );
    assert_eq!(
        Reply::Configured(ConfigurationChange::TaskReminderText(
            meta_signal_flow::TaskReminderText("Remind {faculty}.".into())
        ))
        .meta_139_reply(),
        Err("meta 0.139 has no ConfigurationChange.TaskReminderText reply".to_owned())
    );
    // The refusal an ordinary request met, answered to a 0.139 peer as to an
    // ordinary 0.89 one: a wrong answer is Unresolved.
    assert_eq!(
        rkyv::from_bytes::<old::Output, Error>(
            &Reply::OrdinaryRefused(signal_flow::Refusal::WrongAnswer(
                signal_flow::Refusal_WrongAnswer_Data {
                    request_id: flow_ethos::RequestId("ab12".into()),
                    request_kind: signal_flow::RequestKind::Done,
                }
            ))
            .meta_139_reply()
            .unwrap()
        )
        .unwrap(),
        old::Output::OrdinaryRefused(signal_flow_089::Refusal::Unresolved)
    );
    // A 0.139 request is the current one.
    let read = |request: old::Input| {
        rkyv::to_bytes::<Error>(&request)
            .unwrap()
            .as_slice()
            .read_meta_139_request()
    };
    assert_eq!(
        read(old::Input::Faculties),
        Ok(meta_signal_flow::Input::Faculties)
    );
}

/// The tagged requests the flow-mcp of Flow 0.96 writes, ordinary 0.89 and
/// meta 0.139 each inside its FromFlowId, are greeted by their own digest,
/// which is neither the current tagged entrance's, the direct one's nor Flow
/// 0.95's, and are answered inside the old Reply.
mod flow_0_96_flow_mcp {
    use super::flow_0_95_flow_mcp::bound_flow;
    use super::*;
    use flow_mcp_signal::retained_0_96 as retained;
    use signal_flow_089 as old;

    #[test]
    fn the_retained_greetings_are_their_own() {
        let digests = [
            Input::contract_digest(),
            meta_signal_flow::Input::contract_digest(),
            ordinary::FromFlowId::contract_digest(),
            meta::FromFlowId::contract_digest(),
            old::Input::contract_digest(),
            meta_signal_flow_139::Input::contract_digest(),
            retained::ordinary::FromFlowId::contract_digest(),
            retained::meta::FromFlowId::contract_digest(),
            flow_mcp_signal::retained_0_95::ordinary::FromFlowId::contract_digest(),
        ];
        assert_eq!(
            digests
                .iter()
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            digests.len()
        );
        // The two retained ones are the digests Flow 0.96's flow-mcp-signal
        // 0.5.0 greeted with.
        assert_eq!(
            retained::ordinary::FromFlowId::contract_digest().0,
            392_977_280_656_053_127
        );
        assert_eq!(
            retained::meta::FromFlowId::contract_digest().0,
            9_008_893_948_001_871_124
        );
    }

    #[test]
    fn a_0_96_ordinary_request_is_answered_in_the_old_ordinary() {
        let fixture = NexusFixture::new();
        let flow_id = bound_flow(&fixture);
        let retained::ordinary::Reply::Answered(old::Output::Listed(_)) = exchange!(
            &fixture.nexus,
            serve_ordinary,
            retained::ordinary::FromFlowId,
            retained::ordinary::FromFlowId {
                flow_id: flow_id.clone(),
                input: old::Input::Metaflows
            },
            retained::ordinary::Reply
        ) else {
            panic!("a 0.96 ordinary request is answered with the old listing");
        };
        let unbound = FlowId(format!("{}ef", flow_id.0));
        assert_eq!(
            exchange!(
                &fixture.nexus,
                serve_ordinary,
                retained::ordinary::FromFlowId,
                retained::ordinary::FromFlowId {
                    flow_id: unbound.clone(),
                    input: old::Input::Metaflows
                },
                retained::ordinary::Reply
            ),
            retained::ordinary::Reply::UnknownFlow(unbound)
        );
    }

    #[test]
    fn a_0_96_meta_request_is_answered_in_the_old_meta() {
        let fixture = NexusFixture::new();
        let flow_id = bound_flow(&fixture);
        let retained::meta::Reply::Answered(meta_signal_flow_139::Output::FacultyDirectory(_)) = exchange!(
            &fixture.nexus,
            serve_meta,
            retained::meta::FromFlowId,
            retained::meta::FromFlowId {
                flow_id: flow_id.clone(),
                input: meta_signal_flow_139::Input::Faculties
            },
            retained::meta::Reply
        ) else {
            panic!("a 0.96 meta request is answered with the old directory");
        };
        let unbound = FlowId(format!("{}ef", flow_id.0));
        assert_eq!(
            exchange!(
                &fixture.nexus,
                serve_meta,
                retained::meta::FromFlowId,
                retained::meta::FromFlowId {
                    flow_id: unbound.clone(),
                    input: meta_signal_flow_139::Input::Faculties
                },
                retained::meta::Reply
            ),
            retained::meta::Reply::UnknownFlow(unbound)
        );
    }
}

/// A Current a retained ordinary peer writes names its flow by an Address
/// alone. It crosses into the current Current as `Target::Addressed`, by
/// projection and never by its archive, whose bytes are an Address's and not
/// a Target's.
#[test]
fn a_retained_current_crosses_into_an_addressed_target() {
    use crate::ordinary_079::ProjectsInput079;
    use crate::ordinary_087::ReadsInput087;
    use crate::ordinary_088::ReadsInput088;
    use crate::ordinary_089::ReadsInput089;
    use crate::ordinary_090::ReadsInput090;
    use crate::retained_ordinary::Arrival;
    let at = signal_flow::Address {
        aspect: Aspect::Psyche,
        topic: flow_ethos::Topic("core".into()),
        model: Model::Opus,
    };
    let addressed = || Input::Current(signal_flow::Target::Addressed(at.clone()));
    assert_eq!(
        signal_flow_090::Input::Current(at.clone()).current_input(),
        Ok(addressed())
    );
    assert_eq!(
        signal_flow_089::Input::Current(at.clone()).current_input(),
        Ok(addressed())
    );
    assert_eq!(
        signal_flow_088::Input::Current(restored!(&at)).current_input(),
        Ok(addressed())
    );
    assert_eq!(
        signal_flow_087::Input::Current(restored!(&at)).current_input(),
        Ok(addressed())
    );
    assert_eq!(
        signal_flow_079::Input::Current(signal_flow_079::Address {
            aspect: signal_flow_079::Aspect::Psyche,
            topic: signal_flow_079::Topic("core".into()),
            model: signal_flow_079::Model::Opus,
        })
        .arrival()
        .ok(),
        Some(Arrival::Current(Box::new(addressed())))
    );
}

/// Ordinary 0.90 is the current text but for the input Current, which took
/// an Address where ordinary 0.91 takes a Target. It is built on the current
/// flow-ethos, so it greets with its own text and that text, as the current
/// contract does, and that digest is the one the flow CLI and hooks of Flow
/// 0.97.3 greet with.
#[test]
fn the_ordinary_0_90_entrance_differs_only_in_the_current_target() {
    assert_eq!(
        written_beyond(signal_flow_090::ETHOS, signal_flow::ETHOS),
        ["Current.Address"]
    );
    assert_eq!(
        written_beyond(signal_flow::ETHOS, signal_flow_090::ETHOS),
        ["Current.Target"]
    );
    assert_eq!(
        <signal_flow_090::Input as Contracted>::contract_digest(),
        signal::Handshake::of_source(&format!(
            "{}\n{}",
            signal_flow_090::ETHOS,
            flow_ethos::ETHOS
        ))
        .contract_digest
    );
    assert_eq!(
        <signal_flow_090::Input as Contracted>::contract_digest().0,
        -3_381_104_060_865_735_048
    );
    assert_ne!(
        <signal_flow_090::Input as Contracted>::contract_digest(),
        Input::contract_digest()
    );
    assert_ne!(
        <signal_flow_090::Input as Contracted>::contract_digest(),
        <signal_flow_089::Input as Contracted>::contract_digest()
    );
}

/// An ordinary 0.90 peer is greeted and answered in its own contract, at its
/// own entrance and no other: its Current, by an Address, is answered
/// Current.
#[test]
fn an_ordinary_0_90_peer_is_greeted_and_answered() {
    use signal_flow_090 as old;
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
        old::Input::Current(at),
        old::Output
    );
    served.unwrap();
    assert_eq!(
        reply,
        old::Output::Current(old::Current_Data::Asleep),
        "an ordinary 0.90 Current is answered Current"
    );
}

/// Meta 0.140 is the current meta text, and nests ordinary 0.90, whose
/// Current took an Address: it greets with its own text, the ordinary 0.90
/// text and the flow-ethos text, the digest flow-meta of Flow 0.97.3 greets
/// with.
#[test]
fn the_meta_0_140_entrance_has_the_current_text_and_its_own_greeting() {
    assert_eq!(meta_signal_flow_140::ETHOS, meta_signal_flow::ETHOS);
    assert_eq!(
        <meta_signal_flow_140::Input as Contracted>::contract_digest(),
        signal::Handshake::of_source(&format!(
            "{}\n{}\n{}",
            meta_signal_flow_140::ETHOS,
            signal_flow_090::ETHOS,
            flow_ethos::ETHOS
        ))
        .contract_digest
    );
    assert_eq!(
        <meta_signal_flow_140::Input as Contracted>::contract_digest().0,
        8_782_414_174_450_503_267
    );
    assert_ne!(
        <meta_signal_flow_140::Input as Contracted>::contract_digest(),
        meta_signal_flow::Input::contract_digest()
    );
    assert_ne!(
        <meta_signal_flow_140::Input as Contracted>::contract_digest(),
        <meta_signal_flow_139::Input as Contracted>::contract_digest()
    );
}

/// A meta 0.140 peer is greeted and answered in its own contract, at its own
/// entrance.
#[test]
fn a_meta_0_140_peer_is_greeted_and_answered() {
    use meta_signal_flow_140 as old;
    let fixture = NexusFixture::new();
    let old::Output::FacultyDirectory(_) = exchange!(
        &fixture.nexus,
        serve_meta,
        old::Input,
        old::Input::Faculties,
        old::Output
    ) else {
        panic!("a meta 0.140 peer reads the faculty directory");
    };
}

/// The tagged requests the flow-mcp of Flow 0.97.0 to 0.97.3 writes, ordinary
/// 0.90 and meta 0.140 each inside its FromFlowId, are greeted by their own
/// digest, which is none of the other entrances', and are answered inside the
/// old Reply.
mod flow_0_97_flow_mcp {
    use super::flow_0_95_flow_mcp::bound_flow;
    use super::*;
    use flow_mcp_signal::retained_0_97 as retained;
    use signal_flow_090 as old;

    #[test]
    fn the_retained_greetings_are_their_own() {
        let digests = [
            Input::contract_digest(),
            meta_signal_flow::Input::contract_digest(),
            ordinary::FromFlowId::contract_digest(),
            meta::FromFlowId::contract_digest(),
            old::Input::contract_digest(),
            meta_signal_flow_140::Input::contract_digest(),
            retained::ordinary::FromFlowId::contract_digest(),
            retained::meta::FromFlowId::contract_digest(),
            signal_flow_089::Input::contract_digest(),
            meta_signal_flow_139::Input::contract_digest(),
            flow_mcp_signal::retained_0_96::ordinary::FromFlowId::contract_digest(),
            flow_mcp_signal::retained_0_96::meta::FromFlowId::contract_digest(),
            flow_mcp_signal::retained_0_95::ordinary::FromFlowId::contract_digest(),
        ];
        assert_eq!(
            digests
                .iter()
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            digests.len()
        );
        // The two retained ones are the digests Flow 0.97.3's flow-mcp-signal
        // 0.6.0 greeted with.
        assert_eq!(
            retained::ordinary::FromFlowId::contract_digest().0,
            -2_437_742_839_184_755_729
        );
        assert_eq!(
            retained::meta::FromFlowId::contract_digest().0,
            -7_105_849_258_149_330_586
        );
    }

    #[test]
    fn a_0_97_ordinary_request_is_answered_in_the_old_ordinary() {
        use crate::Dispatches;
        let fixture = NexusFixture::new();
        let flow_id = bound_flow(&fixture);
        let retained::ordinary::Reply::Answered(old::Output::Listed(_)) = exchange!(
            &fixture.nexus,
            serve_ordinary,
            retained::ordinary::FromFlowId,
            retained::ordinary::FromFlowId {
                flow_id: flow_id.clone(),
                input: old::Input::Metaflows
            },
            retained::ordinary::Reply
        ) else {
            panic!("a 0.97 ordinary request is answered with the old listing");
        };
        // Its Current, by an Address, is answered as the current one is.
        assert_eq!(
            exchange!(
                &fixture.nexus,
                serve_ordinary,
                retained::ordinary::FromFlowId,
                retained::ordinary::FromFlowId {
                    flow_id: flow_id.clone(),
                    input: old::Input::Current(signal_flow::Address {
                        aspect: Aspect::Psyche,
                        topic: flow_ethos::Topic("core".into()),
                        model: Model::Opus,
                    })
                },
                retained::ordinary::Reply
            ),
            retained::ordinary::Reply::Answered(restored!(&fixture.nexus.dispatch(
                Input::Current(signal_flow::Target::Addressed(signal_flow::Address {
                    aspect: Aspect::Psyche,
                    topic: flow_ethos::Topic("core".into()),
                    model: Model::Opus,
                }))
            )))
        );
        let unbound = FlowId(format!("{}ef", flow_id.0));
        assert_eq!(
            exchange!(
                &fixture.nexus,
                serve_ordinary,
                retained::ordinary::FromFlowId,
                retained::ordinary::FromFlowId {
                    flow_id: unbound.clone(),
                    input: old::Input::Metaflows
                },
                retained::ordinary::Reply
            ),
            retained::ordinary::Reply::UnknownFlow(unbound)
        );
    }

    #[test]
    fn a_0_97_meta_request_is_answered_in_the_old_meta() {
        let fixture = NexusFixture::new();
        let flow_id = bound_flow(&fixture);
        let retained::meta::Reply::Answered(meta_signal_flow_140::Output::FacultyDirectory(_)) = exchange!(
            &fixture.nexus,
            serve_meta,
            retained::meta::FromFlowId,
            retained::meta::FromFlowId {
                flow_id: flow_id.clone(),
                input: meta_signal_flow_140::Input::Faculties
            },
            retained::meta::Reply
        ) else {
            panic!("a 0.97 meta request is answered with the old directory");
        };
        let unbound = FlowId(format!("{}ef", flow_id.0));
        assert_eq!(
            exchange!(
                &fixture.nexus,
                serve_meta,
                retained::meta::FromFlowId,
                retained::meta::FromFlowId {
                    flow_id: unbound.clone(),
                    input: meta_signal_flow_140::Input::Faculties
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
    nexus.greeted_through(SignalEntrance::Meta138, None, this);
    nexus.greeted_through(SignalEntrance::Ordinary089, None, this);
    nexus.greeted_through(SignalEntrance::TaggedMeta139, None, this);
    let mut greeted = kept();
    greeted.sort_by_key(|(entrance, _)| format!("{entrance:?}"));
    let executable = std::fs::read_link(format!("/proc/{}/exe", std::process::id())).ok();
    assert!(executable.is_some());
    assert_eq!(
        greeted,
        vec![
            (SignalEntrance::Meta138, executable.clone()),
            (SignalEntrance::Ordinary088, executable.clone()),
            (SignalEntrance::Ordinary089, executable.clone()),
            (SignalEntrance::TaggedMeta139, executable),
        ]
    );
}
