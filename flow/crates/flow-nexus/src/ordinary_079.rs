//! Exact ordinary 0.79, the form threads and CLIs were taught before a
//! message named no priority, and its tagged entrance. The greeting selects
//! a checked old root type. A Send and a SendSeveral are kept as written, so
//! every request keeps the priority it wrote; every other input is the
//! current Input it projects to, and a successful reply is encoded as the
//! old type.
//!
//! Ordinary 0.79 is built on the frozen flow-ethos, so each old input crosses
//! to the current one, and each current output to the old one, by the named
//! projection of its type (`retained_ordinary`, `retained_signal_types`),
//! field by field. Nothing is shared and no type is archived as another's
//! bytes except the leaf payloads listed `payload:`, whose whole type tree is
//! declared identically at both pins and holds no flow-ethos type. The old
//! delivery id is carried by no arm here.

use crate::retained_ordinary::{
    Arrival, KeepsAnswer, ProjectionFailure, ProjectsToCurrent, ProjectsToOld, project_rejections,
    project_variants,
};
use crate::retained_signal_types::{project_ordinary_079_types, project_ordinary_types};
use signal_flow as current;
use signal_flow_079 as old;

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
pub(super) struct FromFlowId {
    pub(super) flow_id: old::FlowId,
    pub(super) input: old::Input,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[allow(clippy::large_enum_variant)]
pub(super) enum Reply {
    Answered(old::Output),
    UnknownFlow(old::FlowId),
}

impl signal::Contracted for FromFlowId {
    // The tagged ordinary source is the one 0.76 and 0.79 shipped alike; the
    // greeting differs by the ordinary ethos beside it.
    const CONTRACT_SOURCE: &'static str = include_str!("../ethos/ordinary-076-tagged.ethos");

    fn greeting() -> signal::Handshake {
        signal::Handshake::of_source(&format!("{}\n{}", Self::CONTRACT_SOURCE, old::ETHOS))
    }
}

pub(super) trait ProjectsInput079 {
    fn arrival(&self) -> Result<Arrival, ProjectionFailure>;
}

impl ProjectsInput079 for old::Input {
    fn arrival(&self) -> Result<Arrival, ProjectionFailure> {
        use current::Input as To;
        use old::Input as From;
        Ok(Arrival::Current(Box::new(
            project_variants!(self, From => To via to_current;
                unit: [ClearAll, Queues, Hot];
                typed: [
                    StartProfile, Refresh, ResolveRecipient, Stop, Replace, ResolveCaller, Report, Lock,
                    Bind, Identify, Deliver, ArchiveRequest, Release, IdentifyThread,
                    ObserveSender, DeliverAll, Launch, Rehearse, BindSeat, Adopt, Restart, Keep, Drop,
                    Glance, Read, Cancel, Silence, Clear, Push, Remind, CloseRequest, Start, TakeDown,
                ];
                payload: [
                    LaunchStatus, Acknowledge, ObserveSends, ObserveDeliveries, SnapshotSends,
                ];
                projected: [Observe.observe, Current.current_by_address];
                kept: [Send.as_written, SendSeveral.as_written, Answer.answer_as_written];
                // The old Metaflows read, and the old Observe of the Metaflows
                // selection, are refused: the retained contract has no answer
                // to give them.
                absent: [Metaflows];
            ),
        )))
    }
}

/// An old Current names its flow by an Address alone; the current Current
/// takes a Target, a faculty's name or an Address, so the Address is read as
/// `Target::Addressed`.
trait ReadsCurrent079 {
    fn current_by_address(&self) -> Result<current::Input, ProjectionFailure>;
}

impl ReadsCurrent079 for old::Address {
    fn current_by_address(&self) -> Result<current::Input, ProjectionFailure> {
        Ok(current::Input::Current(current::Target::Addressed(
            self.to_current()?,
        )))
    }
}

/// An old Observe projects as the current one, except its Metaflows
/// selection, which is refused.
trait ProjectsObserve079 {
    fn observe(&self) -> Result<current::Input, ProjectionFailure>;
}

impl ProjectsObserve079 for old::ObserveSelection {
    fn observe(&self) -> Result<current::Input, ProjectionFailure> {
        use current::ObserveSelection as To;
        use old::ObserveSelection as From;
        Ok(current::Input::Observe(match self {
            From::Launch(launch_request_id) => To::Launch(launch_request_id.to_current()?),
            From::Agent(flow_id) => To::Agent(flow_id.to_current()?),
            From::Retirement(address) => To::Retirement(address.to_current()?),
            From::Undecodable => To::Undecodable,
            From::TurnEnds => To::TurnEnds,
            From::Metaflows => {
                return Err(ProjectionFailure::NoOldReply(stringify!(Observe.Metaflows)));
            }
        }))
    }
}

/// An old request kept as written. A SendRequest's declaration is the
/// current one's, the request the Nexus admits; it is projected field by
/// field and kept whole.
pub(super) trait KeepsWritten079 {
    fn as_written(&self) -> Result<Arrival, ProjectionFailure>;
}

trait CarriesWrittenRequests {
    fn written_requests(&self) -> Result<Vec<current::SendRequest>, ProjectionFailure>;
}

impl CarriesWrittenRequests for old::SendRequest {
    fn written_requests(&self) -> Result<Vec<current::SendRequest>, ProjectionFailure> {
        Ok(vec![self.to_current()?])
    }
}

/// As the serving 0.79 expanded it: a ToOne as written, a ToSeveral one
/// request per address with the same message, in the order written.
impl CarriesWrittenRequests for old::Sending {
    fn written_requests(&self) -> Result<Vec<current::SendRequest>, ProjectionFailure> {
        match self {
            old::Sending::ToOne(send) => send.written_requests(),
            old::Sending::ToSeveral(several) => several
                .address_vector
                .iter()
                .map(|address| {
                    old::SendRequest {
                        address: address.clone(),
                        sendable_message: several.sendable_message.clone(),
                    }
                    .written_requests()
                })
                .collect::<Result<Vec<_>, _>>()
                .map(|each| each.into_iter().flatten().collect()),
        }
    }
}

impl KeepsWritten079 for old::SendRequest {
    fn as_written(&self) -> Result<Arrival, ProjectionFailure> {
        let mut written = self.written_requests()?;
        Ok(Arrival::AsWritten(written.remove(0)))
    }
}

impl KeepsWritten079 for Vec<old::Sending> {
    fn as_written(&self) -> Result<Arrival, ProjectionFailure> {
        let mut requests = Vec::new();
        for sending in self {
            requests.extend(sending.written_requests()?);
        }
        Ok(Arrival::AsWrittenSeveral(requests))
    }
}

pub(super) trait ProjectsOutput079 {
    fn output_079(&self) -> Result<old::Output, ProjectionFailure>;
}

impl ProjectsOutput079 for current::Output {
    fn output_079(&self) -> Result<old::Output, ProjectionFailure> {
        use current::Output as From;
        use old::Output as To;
        Ok(project_variants!(self, From => To via to_old;
            unit: [Reported, Acknowledged, Released, DeliverKeyReused];
            typed: [
                Started, Refreshed, RecipientResolved, Stopped, Replaced, LaunchInspected,
                AgentObserved, CallerResolved, Locked, Bound, Identified, SendAccepted,
                RequestArchived, Current, ThreadIdentified, Sent,
                Drained, LaunchPending, SeatBound, Adopted, Restarted, Kept,
                Dropped, Cancelled, Silenced, Cleared, AllCleared, Pushed, Hot, Reminded,
                RequestClosed, StartAmbiguous, StartRejected, RehearseRejected,
                RefreshRejected, ReplaceRejected, CallerResolutionRejected, RetirementObserved,
                RetirementChanged, Woken, Refused, SendRefused, Failed, RestartRefused, RefreshQueued,
                FrameRefused, UndecodableObserved, TurnEndsObserved, TurnEnded, MetaflowGone,
                RestartQueued, ReapPending, HandoverPending, HandoverSuperseded, Down, TakenDown,
                StartedDry, SentSeveral,
            ];
            payload: [
                Rehearsed, Glanced, Handover, RecipientResolutionRejected, StopRejected,
                LaunchStatusRejected, RetirementObservationFailed, KeepRefused, DropRefused,
                GlanceRefused, ReadRefused, AnswerRejected, TakeDownRejected,
            ];
            projected: [
                ArchiveRejected.archive_rejected, CancelRejected.cancel_rejected,
                SilenceRejected.silence_rejected,
                CloseRequestRejected.close_request_rejected,
            ];
            kept: [];
            // 0.79 answered an Answer with VisibleNativeInput; the Nexus now
            // answers with a Reading, from which that cannot be rebuilt. An
            // old Answer is answered from the kept message, not from this.
            // Listed and ListedWithIds answer the current Metaflows and
            // MetaflowsWithIds, which have no old form. MetaflowsObserved
            // and MetaflowChanged carry each metaflow's queue, whose entries
            // name their delivery by the current id, which has no old
            // spelling. UnknownFaculty has no old variant. Never answered.
            absent: [
                Listed, Answered, MetaflowsObserved, MetaflowChanged, ListedWithIds, UnknownFaculty, HandoverFileRefused,
                Queues, SendsObserved, SendChanged, DeliveriesObserved, SendsSnapshotted,
            ];
            renamed: [QueuesAtAddresses => Queues, SendsObservedAtAddresses => SendsObserved, SendChangedAtAddresses => SendChanged, DeliveriesObservedAtAddresses => DeliveriesObserved, SendsSnapshottedAtAddresses => SendsSnapshotted];
        ))
    }
}

project_rejections!(old);

// The typed projection of every type the arms above carry that is, or holds,
// a flow-ethos type, and the Reached of the ordered SendSeveral outcomes.
project_ordinary_types!(old);
project_ordinary_079_types!(old);

#[cfg(test)]
mod tests {
    use super::*;
    use retained_flow_ethos as frozen;

    fn old_address(topic: &str) -> old::Address {
        old::Address {
            aspect: old::Aspect::Mind,
            topic: old::Topic(topic.into()),
            model: old::Model::Opus,
        }
    }

    fn current_address(topic: &str) -> current::Address {
        current::Address {
            aspect: current::Aspect::Mind,
            topic: current::Topic(topic.into()),
            model: current::Model::Opus,
        }
    }

    fn old_lock() -> old::Lock {
        old::Lock {
            first_address: old_address("first"),
            second_address: old_address("second"),
            until: frozen::Until(900),
        }
    }

    fn current_lock() -> current::Lock {
        current::Lock {
            first_address: current_address("first"),
            second_address: current_address("second"),
            until: flow_ethos::Until(900),
        }
    }

    #[test]
    fn the_old_greetings_differ_from_the_current() {
        use signal::Contracted;
        assert_ne!(
            old::Input::contract_digest(),
            current::Input::contract_digest()
        );
        assert_ne!(
            FromFlowId::contract_digest(),
            flow_mcp_signal::ordinary::FromFlowId::contract_digest(),
        );
    }

    #[test]
    fn an_old_answer_arrives_as_an_answer_as_written() {
        let id = old::RequestId("ab12".into());
        assert_eq!(
            old::Input::Answer(id.clone()).arrival().unwrap(),
            Arrival::AnswerAsWritten(current::RequestId(id.0))
        );
    }

    /// An old Report crosses field by field: the flow id, the process with
    /// its pid and start, and the event with its native session.
    #[test]
    fn old_and_current_report_payloads_keep_their_identity_and_event() {
        let session = "019ad2f1-7c3e-7000-8a1b-c2d3e4f5a6b7";
        let request = old::Input::Report(old::Report_Data {
            flow_id: old::FlowId("019ad2f1".into()),
            event: old::Event::Started(Some(old::NativeSessionId(session.into()))),
            process_option: Some(old::Process {
                pid: frozen::Pid(41),
                started: frozen::Started(1_700_000_000),
            }),
        });
        assert_eq!(
            request.arrival().unwrap(),
            Arrival::Current(Box::new(current::Input::Report(current::Report_Data {
                flow_id: current::FlowId("019ad2f1".into()),
                event: current::Event::Started(Some(current::NativeSessionId(session.into()))),
                process_option: Some(current::Process {
                    pid: flow_ethos::Pid(41),
                    started: flow_ethos::Started(1_700_000_000),
                }),
            })))
        );
        assert_eq!(
            current::Output::Reported.output_079().unwrap(),
            old::Output::Reported
        );
    }

    /// The address-only, lock-carrying, minutes-carrying and task-carrying
    /// requests, each a family of the typed projections.
    #[test]
    fn old_inputs_project_field_by_field_to_the_current_ones() {
        let arrives = |input: old::Input| match input.arrival().unwrap() {
            Arrival::Current(input) => *input,
            other => panic!("not a current input: {other:?}"),
        };
        assert_eq!(
            arrives(old::Input::Refresh(old_address("core"))),
            current::Input::Refresh(current_address("core"))
        );
        assert_eq!(
            arrives(old::Input::Stop(old::FlowId("flow1".into()))),
            current::Input::Stop(current::FlowId("flow1".into()))
        );
        assert_eq!(
            arrives(old::Input::Release(old_lock())),
            current::Input::Release(current_lock())
        );
        assert_eq!(
            arrives(old::Input::Remind(old::Remind_Data {
                address: old_address("core"),
                minutes: frozen::Minutes(30),
                string: "check".into(),
            })),
            current::Input::Remind(current::Remind_Data {
                address: current_address("core"),
                minutes: flow_ethos::Minutes(30),
                string: "check".into(),
            })
        );
        assert_eq!(
            arrives(old::Input::Deliver(old::Deliver_Data {
                lock: old_lock(),
                deliver_key: old::DeliverKey {
                    namespace: old::Namespace("space".into()),
                    counter: old::Counter(3),
                },
                sendable_message: old::SendableMessage::HardAbrupt(old::SendableRequest::Task(
                    old::AnswerableTask {
                        minutes: frozen::Minutes(15),
                        string: "do it".into(),
                    },
                )),
            })),
            current::Input::Deliver(current::Deliver_Data {
                lock: current_lock(),
                deliver_key: current::DeliverKey {
                    namespace: current::Namespace("space".into()),
                    counter: current::Counter(3),
                },
                sendable_message: current::SendableMessage::HardAbrupt(
                    current::SendableRequest::Task(current::AnswerableTask {
                        minutes: flow_ethos::Minutes(15),
                        string: "do it".into(),
                    })
                ),
            })
        );
        assert_eq!(
            arrives(old::Input::ResolveCaller(Some(old::FlowId("flow2".into())))),
            current::Input::ResolveCaller(Some(current::FlowId("flow2".into())))
        );
    }

    /// An old Send, kept as written, keeps its address and the priority it
    /// wrote, projected field by field.
    #[test]
    fn an_old_send_is_kept_as_written_field_by_field() {
        let send = old::Input::Send(old::SendRequest {
            address: old_address("core"),
            sendable_message: old::SendableMessage::HardAbrupt(old::SendableRequest::Living(
                old::SendableRequest_Living_Data {
                    context: old::Context("the drain".into()),
                    verbatim: old::Verbatim("Fix it today.".into()),
                },
            )),
        });
        assert_eq!(
            send.arrival().unwrap(),
            Arrival::AsWritten(current::SendRequest {
                address: current_address("core"),
                sendable_message: current::SendableMessage::HardAbrupt(
                    current::SendableRequest::Living(current::SendableRequest_Living_Data {
                        context: current::Context("the drain".into()),
                        verbatim: current::Verbatim("Fix it today.".into()),
                    })
                ),
            })
        );
    }

    /// The leaf payloads whose whole type tree is declared identically at
    /// both pins and holds no flow-ethos type cross as their own bytes.
    ///   LaunchRequestId, DeliveryCursor, DeliverKey (Namespace, Counter):
    ///     ordinary-076 ethos/signal.ethos and signal-flow 8844fb6
    ///     ethos/signal.ethos, the lines `LaunchRequestId.String`,
    ///     `DeliveryCursor.Integer`, `DeliverKey.{ Namespace Counter }`,
    ///     `Namespace.String`, `Counter.Integer`: textually equal.
    #[test]
    fn identical_leaf_payloads_cross_as_their_own_archive() {
        assert_eq!(
            old::Input::LaunchStatus(old::LaunchRequestId("launch".into()))
                .arrival()
                .unwrap(),
            Arrival::Current(Box::new(current::Input::LaunchStatus(
                current::LaunchRequestId("launch".into())
            )))
        );
        assert_eq!(
            old::Input::ObserveSends(Some(old::DeliveryCursor(12)))
                .arrival()
                .unwrap(),
            Arrival::Current(Box::new(current::Input::ObserveSends(Some(
                current::DeliveryCursor(12)
            ))))
        );
        assert_eq!(
            old::Input::Acknowledge(vec![old::DeliverKey {
                namespace: old::Namespace("space".into()),
                counter: old::Counter(9),
            }])
            .arrival()
            .unwrap(),
            Arrival::Current(Box::new(current::Input::Acknowledge(vec![
                current::DeliverKey {
                    namespace: current::Namespace("space".into()),
                    counter: current::Counter(9),
                }
            ])))
        );
    }

    /// Every old Input arm that is refused is refused at the projection,
    /// before any effect: the old Metaflows read, and the old Observe of the
    /// Metaflows selection, whatever else a selection projects.
    #[test]
    fn an_old_metaflows_and_its_observe_are_refused_and_other_selections_project() {
        assert!(matches!(
            old::Input::Metaflows.arrival(),
            Err(ProjectionFailure::NoOldReply("Metaflows"))
        ));
        assert!(matches!(
            old::Input::Observe(old::ObserveSelection::Metaflows).arrival(),
            Err(ProjectionFailure::NoOldReply("Observe.Metaflows"))
        ));
        assert_eq!(
            old::Input::Observe(old::ObserveSelection::TurnEnds)
                .arrival()
                .unwrap(),
            Arrival::Current(Box::new(current::Input::Observe(
                current::ObserveSelection::TurnEnds
            )))
        );
        assert_eq!(
            old::Input::Observe(old::ObserveSelection::Agent(old::FlowId("flow3".into())))
                .arrival()
                .unwrap(),
            Arrival::Current(Box::new(current::Input::Observe(
                current::ObserveSelection::Agent(current::FlowId("flow3".into()))
            )))
        );
        assert_eq!(
            old::Input::Observe(old::ObserveSelection::Retirement(old_address("core")))
                .arrival()
                .unwrap(),
            Arrival::Current(Box::new(current::Input::Observe(
                current::ObserveSelection::Retirement(current_address("core"))
            )))
        );
    }

    /// Outputs project current to old, field by field: a flow id, a lock, a
    /// request id list, a warmth with its optional minutes, a flow's state.
    #[test]
    fn current_outputs_project_field_by_field_to_the_old_ones() {
        assert_eq!(
            current::Output::Stopped(current::FlowId("flow1".into()))
                .output_079()
                .unwrap(),
            old::Output::Stopped(old::FlowId("flow1".into()))
        );
        assert_eq!(
            current::Output::Locked(current_lock())
                .output_079()
                .unwrap(),
            old::Output::Locked(old_lock())
        );
        assert_eq!(
            current::Output::Cleared(vec![
                current::RequestId("ab12".into()),
                current::RequestId("cd34".into())
            ])
            .output_079()
            .unwrap(),
            old::Output::Cleared(vec![
                old::RequestId("ab12".into()),
                old::RequestId("cd34".into())
            ])
        );
        assert_eq!(
            current::Output::Hot(vec![current::Warmth {
                address: current_address("core"),
                minutes_option: Some(flow_ethos::Minutes(4)),
            }])
            .output_079()
            .unwrap(),
            old::Output::Hot(vec![old::Warmth {
                address: old_address("core"),
                minutes_option: Some(frozen::Minutes(4)),
            }])
        );
        assert_eq!(
            current::Output::Current(current::Current_Data::Awake(current::FlowId("f".into())))
                .output_079()
                .unwrap(),
            old::Output::Current(old::Current_Data::Awake(old::FlowId("f".into())))
        );
    }

    /// A send's visible acceptance carries the delivery id, and the old
    /// acceptance carries it as its cursor, the cursor of admission the old
    /// wire always answered with; a failure and a refusal carry their
    /// addresses, locks and processes through the typed projections.
    #[test]
    fn send_replies_project_the_delivery_id_as_the_old_cursor() {
        assert_eq!(
            current::Output::SendAccepted(current::VisibleSendAcceptance {
                request_id: current::RequestId("ab12".into()),
                delivery_id: flow_ethos::DeliveryId(9584),
                visible_delivery_state: current::VisibleDeliveryState::Queued,
            })
            .output_079()
            .unwrap(),
            old::Output::SendAccepted(old::VisibleSendAcceptance {
                request_id: old::RequestId("ab12".into()),
                delivery_cursor: old::DeliveryCursor(9584),
                visible_delivery_state: old::VisibleDeliveryState::Queued,
            })
        );
        assert_eq!(
            current::Output::Failed(current::VisibleSendFailure::Admitted(
                current::VisibleSendFailure_Admitted_Data {
                    request_id: current::RequestId("ab12".into()),
                    visible_send_failure_reason: current::VisibleSendFailureReason::Refused(
                        current::VisibleRefusal::Held(current_lock())
                    ),
                }
            ))
            .output_079()
            .unwrap(),
            old::Output::Failed(old::VisibleSendFailure::Admitted(
                old::VisibleSendFailure_Admitted_Data {
                    request_id: old::RequestId("ab12".into()),
                    visible_send_failure_reason: old::VisibleSendFailureReason::Refused(
                        old::VisibleRefusal::Held(old_lock())
                    ),
                }
            ))
        );
        assert_eq!(
            current::Output::Refused(current::Refusal::NotSendServer(current::Process {
                pid: flow_ethos::Pid(5),
                started: flow_ethos::Started(6),
            }))
            .output_079()
            .unwrap(),
            old::Output::Refused(old::Refusal::NotSendServer(old::Process {
                pid: frozen::Pid(5),
                started: frozen::Started(6),
            }))
        );
    }

    /// A queue's kept messages: the sender's address, the priority and the
    /// kept request with its id, minutes and words.
    #[test]
    fn a_queue_projects_its_senders_priorities_and_requests() {
        let current_queue = current::Queue {
            address: current_address("core"),
            visible_native_input_vector: vec![current::VisibleNativeInput {
                visible_sender: current::VisibleSender::Sender(current_address("sender")),
                delivered_message: current::DeliveredMessage::Soft(
                    current::DeliveredRequest::Task(current::DeliveredRequest_Task_Data {
                        request_id: current::RequestId("ab12".into()),
                        minutes: flow_ethos::Minutes(20),
                        string: "later".into(),
                    }),
                ),
            }],
        };
        let old_queue = old::Queue {
            address: old_address("core"),
            visible_native_input_vector: vec![old::VisibleNativeInput {
                visible_sender: old::VisibleSender::Sender(old_address("sender")),
                delivered_message: old::DeliveredMessage::Soft(old::DeliveredRequest::Task(
                    old::Task_Data {
                        request_id: old::RequestId("ab12".into()),
                        minutes: frozen::Minutes(20),
                        string: "later".into(),
                    },
                )),
            }],
        };
        assert_eq!(
            current::Output::QueuesAtAddresses(vec![current_queue])
                .output_079()
                .unwrap(),
            old::Output::Queues(vec![old_queue])
        );
    }

    /// The leaf outputs declared identically at both pins, with no
    /// flow-ethos type, are archived as their own bytes.
    ///   Command, Heading, Title, Description: `ordinary-076`
    ///     ethos/signal.ethos and signal-flow 8844fb6 ethos/signal.ethos hold
    ///     the same text for each (no hunk of their diff touches them).
    #[test]
    fn identical_leaf_outputs_cross_as_their_own_archive() {
        assert_eq!(
            current::Output::Rehearsed(current::Command("echo".into()))
                .output_079()
                .unwrap(),
            old::Output::Rehearsed(old::Command("echo".into()))
        );
        assert_eq!(
            current::Output::Glanced(vec![current::Heading {
                title: current::Title("t".into()),
                description: current::Description("d".into()),
            }])
            .output_079()
            .unwrap(),
            old::Output::Glanced(vec![old::Heading {
                title: old::Title("t".into()),
                description: old::Description("d".into()),
            }])
        );
        assert_eq!(
            current::Output::KeepRefused(current::HandoverRefusal::MissingTitle)
                .output_079()
                .unwrap(),
            old::Output::KeepRefused(old::HandoverRefusal::MissingTitle)
        );
    }

    /// Every current output with no old reply is refused at the projection,
    /// and none is written: the old listing, the observed metaflows with the
    /// queue ids they carry, the Reading an old Answer cannot be answered
    /// from, and the replies that did not exist.
    #[test]
    fn the_metaflow_records_have_no_old_reply() {
        let faculty = current::Faculty {
            role: flow_ethos::Role::Design,
            domain: flow_ethos::Domain::System,
        };
        let metaflow = flow_ethos::Metaflow {
            address: current::Address {
                aspect: current::Aspect::Psyche,
                topic: current::Topic("messageForm".into()),
                model: current::Model::Opus,
            },
            state: flow_ethos::State::Asleep,
            past: flow_ethos::Past(Vec::new()),
            queue: flow_ethos::Queue(Vec::new()),
        };
        for (output, variant) in [
            (current::Output::Listed(vec![faculty.clone()]), "Listed"),
            (
                current::Output::ListedWithIds(vec![current::Metaflow {
                    faculty,
                    state: flow_ethos::State::Asleep,
                }]),
                "ListedWithIds",
            ),
            (
                current::Output::MetaflowsObserved(vec![metaflow.clone()]),
                "MetaflowsObserved",
            ),
            (
                current::Output::MetaflowChanged(metaflow),
                "MetaflowChanged",
            ),
        ] {
            assert!(matches!(
                output.output_079(),
                Err(ProjectionFailure::NoOldReply(named)) if named == variant
            ));
        }
    }

    /// Each current hold, inside a CancelRejected and an ArchiveRejected, is
    /// the old hold of the same name, never the one at its archive byte.
    #[test]
    fn each_current_archive_hold_projects_to_the_old_hold_of_its_name() {
        use current::ArchiveHold as Now;
        use old::ArchiveHold as Then;
        for (now, then) in [
            (Now::AdmissionPending, Then::AdmissionPending),
            (Now::AttemptUnfinished, Then::AttemptUnfinished),
            (Now::SimplifiedReplyOpen, Then::SimplifiedReplyOpen),
            (Now::AnswerUndelivered, Then::AnswerUndelivered),
            (Now::DirectSendInFlight, Then::DirectSendInFlight),
            (Now::DeliveryNotEnded, Then::DeliveryNotEnded),
        ] {
            assert_eq!(
                current::Output::CancelRejected(current::RequestRejection::NotYet(now.clone()))
                    .output_079()
                    .unwrap(),
                old::Output::CancelRejected(old::RequestRejection::NotYet(then.clone()))
            );
            assert_eq!(
                current::Output::SilenceRejected(current::RequestRejection::NotYet(now.clone()))
                    .output_079()
                    .unwrap(),
                old::Output::SilenceRejected(old::RequestRejection::NotYet(then.clone()))
            );
            assert_eq!(
                current::Output::CloseRequestRejected(current::RequestRejection::NotYet(
                    now.clone()
                ))
                .output_079()
                .unwrap(),
                old::Output::CloseRequestRejected(old::RequestRejection::NotYet(then.clone()))
            );
            assert_eq!(
                current::Output::ArchiveRejected(current::ArchiveRejection::NotYet(now))
                    .output_079()
                    .unwrap(),
                old::Output::ArchiveRejected(old::ArchiveRejection::NotYet(then))
            );
        }
        assert_eq!(
            current::Output::CancelRejected(current::RequestRejection::NotTask)
                .output_079()
                .unwrap(),
            old::Output::CancelRejected(old::RequestRejection::NotTask)
        );
        assert_eq!(
            current::Output::ArchiveRejected(current::ArchiveRejection::StoreRefused)
                .output_079()
                .unwrap(),
            old::Output::ArchiveRejected(old::ArchiveRejection::StoreRefused)
        );
    }

    fn notice(text: &str) -> old::SendableRequest {
        old::SendableRequest::Notice(text.into())
    }

    fn current_notice(text: &str) -> current::SendableRequest {
        current::SendableRequest::Notice(text.into())
    }

    #[test]
    fn a_soft_send_is_kept_soft() {
        let send = old::Input::Send(old::SendRequest {
            address: old_address("messageForm"),
            sendable_message: old::SendableMessage::Soft(notice("kept")),
        });
        assert_eq!(
            send.arrival().unwrap(),
            Arrival::AsWritten(current::SendRequest {
                address: current_address("messageForm"),
                sendable_message: current::SendableMessage::Soft(current_notice("kept")),
            })
        );
    }

    #[test]
    fn several_expand_in_written_order_each_at_its_priority() {
        let several = old::Input::SendSeveral(vec![
            old::Sending::ToOne(old::SendRequest {
                address: old_address("messageForm"),
                sendable_message: old::SendableMessage::HardAbrupt(notice("first")),
            }),
            old::Sending::ToSeveral(old::ToSeveral_Data {
                address_vector: vec![old_address("messageForm"), old_address("core")],
                sendable_message: old::SendableMessage::Soft(notice("then")),
            }),
        ]);
        let Arrival::AsWrittenSeveral(requests) = several.arrival().unwrap() else {
            panic!("not kept as written");
        };
        assert_eq!(
            requests,
            vec![
                current::SendRequest {
                    address: current_address("messageForm"),
                    sendable_message: current::SendableMessage::HardAbrupt(current_notice("first")),
                },
                current::SendRequest {
                    address: current_address("messageForm"),
                    sendable_message: current::SendableMessage::Soft(current_notice("then")),
                },
                current::SendRequest {
                    address: current_address("core"),
                    sendable_message: current::SendableMessage::Soft(current_notice("then")),
                },
            ]
        );
    }

    /// The ordered SendSeveral outcomes cross field by field, each Reached
    /// by its own variant.
    #[test]
    fn sent_several_is_answered_by_each_reached_and_answered_is_held() {
        assert_eq!(
            current::Output::SentSeveral(vec![
                current::Reached::Sent(current::RequestId("ab12".into())),
                current::Reached::Down(current_address("gone")),
                current::Reached::Refused(current::VisibleRefusal::Held(current_lock())),
            ])
            .output_079()
            .unwrap(),
            old::Output::SentSeveral(vec![
                old::Reached::Sent(old::RequestId("ab12".into())),
                old::Reached::Down(old_address("gone")),
                old::Reached::Refused(old::VisibleRefusal::Held(old_lock())),
            ])
        );
        assert_eq!(
            current::Output::Reported.output_079().unwrap(),
            old::Output::Reported
        );
        assert!(matches!(
            current::Output::Listed(Vec::new()).output_079(),
            Err(ProjectionFailure::NoOldReply("Listed"))
        ));
    }
}
