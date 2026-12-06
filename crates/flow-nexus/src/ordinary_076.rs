//! Exact ordinary 0.76 and its tagged entrance. The greeting selects a
//! checked old root type. The common adapter only ever receives a current
//! Input, and a successful old reply has itself been encoded as the old type.

use crate::retained_ordinary::{
    Arrival, KeepsAnswer, ProjectionFailure, project_rejections, project_variants,
};
use rkyv::rancor::Error;
use signal_flow as current;
use signal_flow_076 as old;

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
    const CONTRACT_SOURCE: &'static str = include_str!("../ethos/ordinary-076-tagged.ethos");

    fn greeting() -> signal::Handshake {
        signal::Handshake::of_source(&format!("{}\n{}", Self::CONTRACT_SOURCE, old::ETHOS))
    }
}

pub(super) trait ProjectsOldInput {
    fn arrival(&self) -> Result<Arrival, ProjectionFailure>;
}

impl ProjectsOldInput for old::Input {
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
            kept: [Send.as_written, Answer.answer_as_written];
            // The old Metaflows read, and the old Observe of the Metaflows
            // selection, are refused: the retained contract has no answer
            // to give them.
            absent: [Metaflows];
        )))
    }
}

/// An old Observe projects as the current one, except its Metaflows
/// selection, which is refused.
trait ProjectsOldObserve {
    fn observe(&self) -> Result<current::Input, ProjectionFailure>;
}

impl ProjectsOldObserve for old::ObserveSelection {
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

/// An old Send wrote its priority. Its declaration is the current
/// SendRequest's, the request the Nexus admits, so it is kept whole.
pub(super) trait KeepsOldSend {
    fn as_written(&self) -> Result<Arrival, Error>;
}

impl KeepsOldSend for old::SendRequest {
    fn as_written(&self) -> Result<Arrival, Error> {
        let archive = rkyv::to_bytes::<Error>(self)?;
        Ok(Arrival::AsWritten(rkyv::from_bytes::<
            current::SendRequest,
            Error,
        >(&archive)?))
    }
}

pub(super) trait ProjectsOldOutput {
    fn old_output(&self) -> Result<old::Output, ProjectionFailure>;
}

impl ProjectsOldOutput for current::Output {
    fn old_output(&self) -> Result<old::Output, ProjectionFailure> {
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
                TakeDownRejected, StartedDry,
            ];
            projected: [
                ArchiveRejected.archive_rejected, CancelRejected.cancel_rejected,
                SilenceRejected.silence_rejected,
                CloseRequestRejected.close_request_rejected,
            ];
            kept: [];
            // Listed and ListedWithIds answer the current Metaflows and
            // MetaflowsWithIds, which have no old form. MetaflowsObserved
            // and MetaflowChanged carry each metaflow's queue, whose entries
            // name their delivery by the current id, which has no old
            // spelling. Never answered.
            absent: [
                SentSeveral, Answered, UnknownFaculty, Listed, MetaflowsObserved, MetaflowChanged,
                ListedWithIds,
            ];
        ))
    }
}

project_rejections!(old);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_old_direct_and_tagged_greetings_are_the_released_source_digests() {
        use signal::Contracted;
        assert_eq!(old::Input::contract_digest().0, 0x28a4_b036_960f_604d);
        assert_eq!(FromFlowId::contract_digest().0, 0x4fb6_c3ad_869f_1654);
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

    #[test]
    fn old_and_current_report_payloads_keep_their_identity_and_event() {
        let id = old::FlowId("019ad2f1".into());
        let session = "019ad2f1-7c3e-7000-8a1b-c2d3e4f5a6b7";
        let request = old::Input::Report(old::Report_Data {
            flow_id: id.clone(),
            event: old::Event::Started(Some(old::NativeSessionId(session.into()))),
            process_option: None,
        });
        assert_eq!(
            request.arrival().unwrap(),
            Arrival::Current(current::Input::Report(current::Report_Data {
                flow_id: id,
                event: current::Event::Started(Some(current::NativeSessionId(session.into()))),
                process_option: None,
            }))
        );
        assert_eq!(
            current::Output::Reported.old_output().unwrap(),
            old::Output::Reported
        );
        assert!(matches!(
            current::Output::SentSeveral(Vec::new()).old_output(),
            Err(ProjectionFailure::NoOldReply("SentSeveral"))
        ));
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
                output.old_output(),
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
                    .old_output()
                    .unwrap(),
                old::Output::CancelRejected(old::RequestRejection::NotYet(then.clone()))
            );
            assert_eq!(
                current::Output::SilenceRejected(current::RequestRejection::NotYet(now.clone()))
                    .old_output()
                    .unwrap(),
                old::Output::SilenceRejected(old::RequestRejection::NotYet(then.clone()))
            );
            assert_eq!(
                current::Output::CloseRequestRejected(current::RequestRejection::NotYet(
                    now.clone()
                ))
                .old_output()
                .unwrap(),
                old::Output::CloseRequestRejected(old::RequestRejection::NotYet(then.clone()))
            );
            assert_eq!(
                current::Output::ArchiveRejected(current::ArchiveRejection::NotYet(now))
                    .old_output()
                    .unwrap(),
                old::Output::ArchiveRejected(old::ArchiveRejection::NotYet(then))
            );
        }
        assert_eq!(
            current::Output::CancelRejected(current::RequestRejection::NotTask)
                .old_output()
                .unwrap(),
            old::Output::CancelRejected(old::RequestRejection::NotTask)
        );
        assert_eq!(
            current::Output::ArchiveRejected(current::ArchiveRejection::StoreRefused)
                .old_output()
                .unwrap(),
            old::Output::ArchiveRejected(old::ArchiveRejection::StoreRefused)
        );
    }
}
