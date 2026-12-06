//! Exact ordinary 0.79, the form threads and CLIs were taught before a
//! message named no priority, and its tagged entrance. The greeting selects
//! a checked old root type. A Send and a SendSeveral are kept as written, so
//! every request keeps the priority it wrote; every other input is the
//! current Input it projects to, and a successful reply is encoded as the
//! old type.

use crate::retained_ordinary::{
    Arrival, KeepsAnswer, ProjectionFailure, project_rejections, project_variants,
};
use rkyv::rancor::Error;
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
        Ok(Arrival::Current(project_variants!(self, From => To;
            unit: [ClearAll, Queues, Hot];
            shared: [
                Refresh, Stop, ResolveCaller, Identify, ArchiveRequest, Release, Current,
                DeliverAll, Restart, Glance, Read, Cancel, Silence, Clear, CloseRequest,
                Start, TakeDown,
            ];
            payload: [
                StartProfile, ResolveRecipient, Replace, LaunchStatus, Report, Lock,
                Bind, Deliver, Acknowledge, IdentifyThread, ObserveSends, ObserveSender,
                ObserveDeliveries, Launch, Rehearse, BindSeat, Adopt, Keep, Drop, Push, Remind,
                SnapshotSends,
            ];
            projected: [Observe.observe];
            kept: [Send.as_written, SendSeveral.as_written, Answer.answer_as_written];
            // The old Metaflows read, and the old Observe of the Metaflows
            // selection, are refused: the retained contract has no answer
            // to give them.
            absent: [Metaflows];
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
        if matches!(self, old::ObserveSelection::Metaflows) {
            return Err(ProjectionFailure::NoOldReply(stringify!(Observe.Metaflows)));
        }
        let archive = rkyv::to_bytes::<Error>(self)?;
        Ok(current::Input::Observe(rkyv::from_bytes::<
            current::ObserveSelection,
            Error,
        >(&archive)?))
    }
}

/// An old request kept as written. A SendRequest's declaration is the
/// current one's, the request the Nexus admits, so it is kept whole.
pub(super) trait KeepsWritten079 {
    fn as_written(&self) -> Result<Arrival, Error>;
}

trait CarriesWrittenRequests {
    fn written_requests(&self) -> Result<Vec<current::SendRequest>, Error>;
}

impl CarriesWrittenRequests for old::SendRequest {
    fn written_requests(&self) -> Result<Vec<current::SendRequest>, Error> {
        let archive = rkyv::to_bytes::<Error>(self)?;
        Ok(vec![rkyv::from_bytes::<current::SendRequest, Error>(
            &archive,
        )?])
    }
}

/// As the serving 0.79 expanded it: a ToOne as written, a ToSeveral one
/// request per address with the same message, in the order written.
impl CarriesWrittenRequests for old::Sending {
    fn written_requests(&self) -> Result<Vec<current::SendRequest>, Error> {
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
    fn as_written(&self) -> Result<Arrival, Error> {
        let mut written = self.written_requests()?;
        Ok(Arrival::AsWritten(written.remove(0)))
    }
}

impl KeepsWritten079 for Vec<old::Sending> {
    fn as_written(&self) -> Result<Arrival, Error> {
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
        Ok(project_variants!(self, From => To;
            unit: [Reported, Acknowledged, Released, DeliverKeyReused];
            shared: [
                Stopped, Locked, Bound, Identified, RequestArchived, ThreadIdentified,
                SeatBound, Adopted, Restarted, Cancelled, Silenced, Cleared, AllCleared, Pushed,
                Reminded, RequestClosed, Woken, MetaflowGone,
                RestartQueued, Down, TakenDown,
            ];
            payload: [
                Started, Refreshed, RecipientResolved, Replaced, LaunchInspected, AgentObserved,
                CallerResolved, SendAccepted, Current, Sent, SendsObserved, SendChanged,
                DeliveriesObserved, Drained, LaunchPending, Rehearsed, Kept, Dropped, Glanced,
                Handover, Queues, Hot, SendsSnapshotted, StartAmbiguous, StartRejected,
                RehearseRejected, RefreshRejected, RecipientResolutionRejected, StopRejected,
                ReplaceRejected, LaunchStatusRejected, CallerResolutionRejected, RetirementObserved,
                RetirementChanged, RetirementObservationFailed, Refused, SendRefused, Failed,
                RestartRefused, KeepRefused, DropRefused, GlanceRefused, ReadRefused,
                RefreshQueued, FrameRefused, UndecodableObserved,
                TurnEndsObserved, TurnEnded, AnswerRejected,
                ReapPending, HandoverPending, HandoverSuperseded,
                TakeDownRejected, StartedDry, SentSeveral,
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
            // spelling. Never answered.
            absent: [
                Answered, UnknownFaculty, Listed, MetaflowsObserved, MetaflowChanged,
                ListedWithIds,
            ];
        ))
    }
}

project_rejections!(old);

#[cfg(test)]
mod tests {
    use super::*;

    fn address() -> old::Address {
        old::Address {
            aspect: old::Aspect::Mind,
            topic: old::Topic("messageForm".into()),
            model: old::Model::Opus,
        }
    }

    fn notice(text: &str) -> old::SendableRequest {
        old::SendableRequest::Notice(text.into())
    }

    #[test]
    fn the_old_greetings_differ_from_the_current_and_from_076() {
        use signal::Contracted;
        assert_ne!(
            old::Input::contract_digest(),
            current::Input::contract_digest()
        );
        assert_ne!(
            old::Input::contract_digest(),
            signal_flow_076::Input::contract_digest()
        );
        assert_ne!(
            FromFlowId::contract_digest(),
            flow_mcp_signal::ordinary::FromFlowId::contract_digest(),
        );
        assert_ne!(
            FromFlowId::contract_digest(),
            crate::ordinary_076::FromFlowId::contract_digest(),
        );
    }

    #[test]
    fn a_soft_send_is_kept_soft() {
        let send = old::Input::Send(old::SendRequest {
            address: address(),
            sendable_message: old::SendableMessage::Soft(notice("kept")),
        });
        match send.arrival().unwrap() {
            Arrival::AsWritten(request) => assert!(matches!(
                request.sendable_message,
                current::SendableMessage::Soft(_)
            )),
            other => panic!("not kept as written: {other:?}"),
        }
    }

    #[test]
    fn several_expand_in_written_order_each_at_its_priority() {
        let mut second = address();
        second.topic = old::Topic("core".into());
        let several = old::Input::SendSeveral(vec![
            old::Sending::ToOne(old::SendRequest {
                address: address(),
                sendable_message: old::SendableMessage::HardAbrupt(notice("first")),
            }),
            old::Sending::ToSeveral(old::ToSeveral_Data {
                address_vector: vec![address(), second.clone()],
                sendable_message: old::SendableMessage::Soft(notice("then")),
            }),
        ]);
        let Arrival::AsWrittenSeveral(requests) = several.arrival().unwrap() else {
            panic!("not kept as written");
        };
        let shape: Vec<_> = requests
            .iter()
            .map(|request| {
                (
                    request.address.topic.0.clone(),
                    matches!(
                        request.sendable_message,
                        current::SendableMessage::HardAbrupt(_)
                    ),
                    matches!(request.sendable_message, current::SendableMessage::Soft(_)),
                )
            })
            .collect();
        assert_eq!(
            shape,
            vec![
                ("messageForm".into(), true, false),
                ("messageForm".into(), false, true),
                ("core".into(), false, true),
            ]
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
            Arrival::Current(current::Input::Observe(
                current::ObserveSelection::TurnEnds
            ))
        );
    }

    #[test]
    fn the_metaflow_records_have_no_old_reply() {
        let faculty = current::Faculty(flow_ethos::Role::Design(flow_ethos::Domain::System));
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
            (current::Output::MetaflowsObserved(vec![metaflow.clone()]), "MetaflowsObserved"),
            (current::Output::MetaflowChanged(metaflow), "MetaflowChanged"),
        ] {
            assert!(matches!(
                output.output_079(),
                Err(ProjectionFailure::NoOldReply(named)) if named == variant
            ));
        }
    }

    #[test]
    fn sent_several_is_answered_and_answered_is_held() {
        assert!(matches!(
            current::Output::SentSeveral(Vec::new()).output_079(),
            Ok(old::Output::SentSeveral(_))
        ));
        assert_eq!(
            current::Output::Reported.output_079().unwrap(),
            old::Output::Reported
        );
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
}
