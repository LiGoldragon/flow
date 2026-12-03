//! Exact ordinary 0.76 and its tagged entrance. The greeting selects a
//! checked old root type. The common adapter only ever receives a current
//! Input, and a successful old reply has itself been encoded as the old type.

use rkyv::rancor::Error;
use signal_flow as current;
use signal_flow_076 as old;
use std::fmt;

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

// These are exhaustive matches of the source roots. Only the separately
// named leaf payloads are archived/restored between pins, and only where
// their declarations are unchanged. Never restore one root as another.
macro_rules! project_variants {
    ($value:expr, $from:ident => $to:ident;
        unit: [$($unit:ident),* $(,)?];
        shared: [$($shared:ident),* $(,)?];
        payload: [$($payload:ident),* $(,)?];
        absent: [$($absent:ident),* $(,)?];
    ) => {
        match $value {
            $($from::$unit => $to::$unit,)*
            $($from::$shared(body) => $to::$shared(body.clone()),)*
            $($from::$payload(body) => {
                let archive = rkyv::to_bytes::<Error>(body)?;
                $to::$payload(rkyv::from_bytes::<_, Error>(&archive)?)
            },)*
            $($from::$absent(_) => return Err(ProjectionFailure::NoOldReply(stringify!($absent))),)*
        }
    };
}

pub(super) trait ProjectsOldInput {
    fn current_input(&self) -> Result<current::Input, Error>;
}

impl ProjectsOldInput for old::Input {
    fn current_input(&self) -> Result<current::Input, Error> {
        use current::Input as To;
        use old::Input as From;
        Ok(project_variants!(self, From => To;
            unit: [Metaflows, ClearAll, Queues, Hot];
            shared: [
                Refresh, Stop, ResolveCaller, Identify, ArchiveRequest, Release, Current,
                DeliverAll, Restart, Glance, Read, Cancel, Silence, Clear, Answer, CloseRequest,
                Start, TakeDown,
            ];
            payload: [
                StartProfile, ResolveRecipient, Replace, LaunchStatus, Observe, Report, Lock,
                Bind, Deliver, Acknowledge, IdentifyThread, Send, ObserveSends, ObserveSender,
                ObserveDeliveries, Launch, Rehearse, BindSeat, Adopt, Keep, Drop, Push, Remind,
                SnapshotSends,
            ];
            absent: [];
        ))
    }
}

#[derive(Debug)]
pub(super) enum ProjectionFailure {
    Archive(Error),
    NoOldReply(&'static str),
}

impl From<Error> for ProjectionFailure {
    fn from(error: Error) -> Self {
        Self::Archive(error)
    }
}

impl fmt::Display for ProjectionFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Archive(error) => write!(f, "ordinary 0.76 reply projection failed: {error}"),
            Self::NoOldReply(variant) => write!(f, "ordinary 0.76 has no {variant} reply"),
        }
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
                Stopped, Locked, Bound, Identified, RequestArchived, Listed, ThreadIdentified,
                SeatBound, Adopted, Restarted, Cancelled, Silenced, Cleared, AllCleared, Pushed,
                Reminded, RequestClosed, Woken, MetaflowsObserved, MetaflowChanged, MetaflowGone,
                RestartQueued, Down, TakenDown,
            ];
            payload: [
                Started, Refreshed, RecipientResolved, Replaced, LaunchInspected, AgentObserved,
                CallerResolved, SendAccepted, Current, Sent, SendsObserved, SendChanged,
                DeliveriesObserved, Drained, LaunchPending, Rehearsed, Kept, Dropped, Glanced,
                Handover, Queues, Hot, Answered, SendsSnapshotted, StartAmbiguous, StartRejected,
                RehearseRejected, RefreshRejected, RecipientResolutionRejected, StopRejected,
                ReplaceRejected, LaunchStatusRejected, CallerResolutionRejected, RetirementObserved,
                RetirementChanged, RetirementObservationFailed, Refused, SendRefused, Failed,
                RestartRefused, KeepRefused, DropRefused, GlanceRefused, ReadRefused,
                ArchiveRejected, RefreshQueued, FrameRefused, UndecodableObserved,
                TurnEndsObserved, TurnEnded, CancelRejected, SilenceRejected, AnswerRejected,
                CloseRequestRejected, ReapPending, HandoverPending, HandoverSuperseded,
                TakeDownRejected, StartedDry,
            ];
            absent: [SentSeveral];
        ))
    }
}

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
    fn old_and_current_report_payloads_keep_their_identity_and_event() {
        let id = old::FlowId("019ad2f1".into());
        let session = "019ad2f1-7c3e-7000-8a1b-c2d3e4f5a6b7";
        let request = old::Input::Report(old::Report_Data {
            flow_id: id.clone(),
            event: old::Event::Started(Some(old::NativeSessionId(session.into()))),
            process_option: None,
        });
        assert_eq!(
            request.current_input().unwrap(),
            current::Input::Report(current::Report_Data {
                flow_id: id,
                event: current::Event::Started(Some(current::NativeSessionId(session.into()))),
                process_option: None,
            })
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
}
