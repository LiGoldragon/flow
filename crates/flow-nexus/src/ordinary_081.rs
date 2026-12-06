//! Exact ordinary 0.81, the ordinary contract Flow 0.78 spoke, and its
//! tagged entrance: the flow CLI, the hooks and the flow MCP built with 0.78
//! greet with it. Its greeting selects its own reader and writer.
//!
//! Ordinary 0.81 is built on this Nexus's flow-ethos, and its Ethos text is
//! 0.82's but for the send acceptance, which named the cursor of its
//! admission where 0.82 names its delivery id. So every input, and every
//! output but SendAccepted, carries a payload whose whole type tree is
//! declared identically at both pins, and that payload crosses by its
//! archive, variant by variant. SendAccepted is projected, and its cursor is
//! the delivery id, the cursor its admission always had. The test
//! `the_retained_0_118_and_0_81_entrances_differ_only_by_the_acceptance` pins the two
//! texts, so a later change to either is seen before any payload is misread.

use crate::incumbent_meta::translate_variants;
use crate::retained_ordinary::{ProjectionFailure, WordsProjectionFailure};
use rkyv::rancor::Error;
use signal_flow as current;
use signal_flow_081 as old;

/// The tagged request a flow MCP built with Flow 0.78 sends: its own
/// FlowId, which is this Nexus's flow-ethos FlowId, and an ordinary 0.81
/// Input.
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
pub(super) struct FromFlowId {
    pub(super) flow_id: current::FlowId,
    pub(super) input: old::Input,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
#[allow(clippy::large_enum_variant)]
pub(super) enum Reply {
    Answered(old::Output),
    UnknownFlow(current::FlowId),
}

impl signal::Contracted for FromFlowId {
    // The tagged ordinary source 0.76, 0.79 and 0.81 shipped alike; the
    // greeting differs by the ordinary ethos beside it.
    const CONTRACT_SOURCE: &'static str = include_str!("../ethos/ordinary-076-tagged.ethos");

    fn greeting() -> signal::Handshake {
        signal::Handshake::of_source(&format!("{}\n{}", Self::CONTRACT_SOURCE, old::ETHOS))
    }
}

pub(super) trait ReadsInput081 {
    fn current_input(&self) -> Result<current::Input, String>;
}

impl ReadsInput081 for old::Input {
    fn current_input(&self) -> Result<current::Input, String> {
        use current::Input as To;
        use old::Input as From;
        // No input of ordinary 0.81 nests the send acceptance: each crosses
        // whole.
        Ok(translate_variants!(self, From => To via to_current in "ordinary 0.81";
            empty: [
                Metaflows, ClearAll, Queues, Hot, MetaflowsWithIds,
            ];
            typed: [];
            payload: [
                StartProfile, Refresh, ResolveRecipient, Stop, Replace, LaunchStatus, Observe,
                ResolveCaller, Report, Lock, Bind, Identify, Deliver, Acknowledge, ArchiveRequest,
                Release, Current, IdentifyThread, Send, ObserveSends, ObserveSender,
                ObserveDeliveries, DeliverAll, Launch, Rehearse, BindSeat, Adopt, Restart, Keep,
                Drop, Glance, Read, Cancel, Silence, Clear, Push, Remind, Answer, CloseRequest,
                SnapshotSends, Start, TakeDown, SendSeveral, Interrupt,
            ];
            absent: [];
        ))
    }
}

pub(super) trait ProjectsOutput081 {
    fn output_081(&self) -> Result<old::Output, String>;
}

impl ProjectsOutput081 for current::Output {
    fn output_081(&self) -> Result<old::Output, String> {
        use current::Output as From;
        use old::Output as To;
        Ok(translate_variants!(self, From => To via to_081 in "ordinary 0.81";
            empty: [
                Reported, Acknowledged, Released, DeliverKeyReused,
            ];
            typed: [SendAccepted];
            payload: [
                Started, Refreshed, RecipientResolved, Stopped, Replaced, LaunchInspected,
                AgentObserved, CallerResolved, Locked, Bound, Identified, RequestArchived, Current,
                Listed, ThreadIdentified, Sent, SendsObserved, SendChanged, DeliveriesObserved,
                Drained, LaunchPending, Rehearsed, SeatBound, Adopted, Restarted, Kept, Dropped,
                Glanced, Handover, Cancelled, Silenced, Cleared, AllCleared, Pushed, Queues, Hot,
                Reminded, Answered, RequestClosed, SendsSnapshotted, StartAmbiguous, StartRejected,
                RehearseRejected, RefreshRejected, RecipientResolutionRejected, StopRejected,
                ReplaceRejected, LaunchStatusRejected, CallerResolutionRejected,
                RetirementObserved, RetirementChanged, RetirementObservationFailed, Woken, Refused,
                SendRefused, Failed, RestartRefused, KeepRefused, DropRefused, GlanceRefused,
                ReadRefused, ArchiveRejected, RefreshQueued, FrameRefused, UndecodableObserved,
                TurnEndsObserved, TurnEnded, MetaflowsObserved, MetaflowChanged, MetaflowGone,
                CancelRejected, SilenceRejected, AnswerRejected, CloseRequestRejected,
                RestartQueued, ReapPending, HandoverPending, HandoverSuperseded, Down, TakenDown,
                TakeDownRejected, StartedDry, SentSeveral, UnknownFaculty, ListedWithIds,
            ];
            absent: [];
        ))
    }
}

/// The old acceptance answered with the cursor of the delivery's admission,
/// and the delivery id is that cursor: ordinary 0.81's cursor is the current
/// delivery id, as it always was. Meta 0.118 reads its accepted send
/// outcomes through the same projection.
pub(crate) trait ProjectsAcceptance081 {
    fn to_081(&self) -> Result<old::VisibleSendAcceptance, ProjectionFailure>;
}

impl ProjectsAcceptance081 for current::VisibleSendAcceptance {
    fn to_081(&self) -> Result<old::VisibleSendAcceptance, ProjectionFailure> {
        let state = rkyv::to_bytes::<Error>(&self.visible_delivery_state)?;
        Ok(old::VisibleSendAcceptance {
            request_id: self.request_id.clone(),
            delivery_cursor: old::DeliveryCursor(self.delivery_id.0),
            visible_delivery_state: rkyv::from_bytes::<_, Error>(&state)?,
        })
    }
}
