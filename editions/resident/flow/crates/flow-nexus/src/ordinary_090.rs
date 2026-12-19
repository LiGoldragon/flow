//! Exact ordinary 0.90. The selected greeting determines the old frame type.
//! Every non-reset request has the same payload layout. The renamed stop
//! refusal retains its discriminant. Only the retired command and the current
//! facet's HarnessReset replies have no counterpart.

use crate::retained_signal_types::translate_variants;
use rkyv::rancor::Error;
use signal_flow as current;
use signal_flow_090 as old;

pub(super) trait ReadsInput090 {
    fn current_input(&self) -> Result<current::Input, String>;
}

impl ReadsInput090 for old::Input {
    fn current_input(&self) -> Result<current::Input, String> {
        use current::Input as To;
        use old::Input as From;
        Ok(
            translate_variants!(self, From => To via to_current in "ordinary 0.90";
                    empty: [
                        Metaflows, ClearAll, Queues, Hot, MetaflowsWithIds,
                    ];
                    typed: [];
                    payload: [
                        StartProfile, Refresh, ResolveRecipient, Stop, Replace, LaunchStatus,
                        Observe, ResolveCaller, Report, Lock, Bind, Identify, Deliver,
                        Acknowledge, ArchiveRequest, Release, Current, IdentifyThread, Send,
                        ObserveSends, ObserveSender, ObserveDeliveries, DeliverAll, Launch,
                        Rehearse, BindSeat, Adopt, Keep, Drop, Glance, Read, Cancel, Silence,
                        Clear, Push, Remind, Answer, CloseRequest, SnapshotSends, Start,
                        TakeDown, SendSeveral, Interrupt, StartWithHandover,
                    ];
                    absent: [Restart];
            ),
        )
    }
}

pub(super) trait ProjectsOutput090 {
    fn output_090(&self) -> Result<old::Output, String>;
}

impl ProjectsOutput090 for current::Output {
    fn output_090(&self) -> Result<old::Output, String> {
        use current::Output as From;
        use old::Output as To;
        Ok(
            translate_variants!(self, From => To via to_old in "ordinary 0.90";
                    empty: [
                        Reported, Acknowledged, Released, DeliverKeyReused,
                    ];
                    typed: [];
                    payload: [
                        Started, Refreshed, RecipientResolved, Stopped, Replaced,
                        LaunchInspected, AgentObserved, CallerResolved, Locked, Bound,
                        Identified, SendAccepted, RequestArchived, Current, Listed,
                        ThreadIdentified, Sent, SendsObservedAtAddresses, SendChangedAtAddresses,
                        DeliveriesObservedAtAddresses, Drained, LaunchPending, Rehearsed,
                        SeatBound, Adopted, Kept, Dropped, Glanced, Handover, Cancelled,
                        Silenced, Cleared, AllCleared, Pushed, QueuesAtAddresses, Hot, Reminded,
                        Answered, RequestClosed, SendsSnapshottedAtAddresses, StartAmbiguous,
                        StartRejected, RehearseRejected, RefreshRejected,
                        RecipientResolutionRejected, StopRejected, ReplaceRejected,
                        LaunchStatusRejected, CallerResolutionRejected, RetirementObserved,
                        RetirementChanged, RetirementObservationFailed, Woken, Refused,
                        SendRefused, Failed, KeepRefused, DropRefused, GlanceRefused,
                        ReadRefused, ArchiveRejected, RefreshQueued, FrameRefused,
                        UndecodableObserved, TurnEndsObserved, TurnEnded, MetaflowsObserved,
                        MetaflowChanged, MetaflowGone, CancelRejected, SilenceRejected,
                        AnswerRejected, CloseRequestRejected, ReapPending, HandoverPending,
                        HandoverSuperseded, Down, TakenDown, TakeDownRejected, StartedDry,
                        SentSeveral, UnknownFaculty, ListedWithIds, Queues, SendsObserved,
                        SendChanged, DeliveriesObserved, SendsSnapshotted, HandoverFileRefused,
                    ];
                    absent: [HarnessResetCompleted, HarnessResetQueued, HarnessResetRefused, Moved];
            ),
        )
    }
}
