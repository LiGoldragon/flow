//! Exact ordinary 0.87, the ordinary contract Flow 0.93.2 to 0.94.2 spoke:
//! the flow CLI and the hooks those builds put beside a thread greet with
//! it. A thread started before this Nexus keeps the hook it was started
//! with, so its every report arrives here. Its greeting selects its own
//! reader and writer.
//!
//! Ordinary 0.87 is built on the current flow-ethos, and its Ethos text is
//! the current one's but for one change: the current `Refusal` and
//! `VisibleRefusal` append `HeldElsewhere.Address`. Every input of 0.87 is
//! therefore a current input, and crosses by its archive. Every output
//! crosses by its archive too: a reply that holds no HeldElsewhere is the
//! same value in both declarations, and one that holds it fails the 0.87
//! declaration's validation, so its reply is not written and the peer reads
//! a direct refusal naming why. A refusal that is HeldElsewhere itself is
//! named before any archive is made.
//!
//! The test `the_ordinary_0_87_entrance_differs_only_in_the_held_elsewhere_refusal`
//! pins the two texts to exactly that change, so a later change to either
//! is seen before any payload is misread.

use crate::incumbent_meta::translate_variants;
use rkyv::rancor::Error;
use signal_flow as current;
use signal_flow_087 as old;

pub(super) trait ReadsInput087 {
    fn current_input(&self) -> Result<current::Input, String>;
}

impl ReadsInput087 for old::Input {
    fn current_input(&self) -> Result<current::Input, String> {
        use current::Input as To;
        use old::Input as From;
        Ok(
            translate_variants!(self, From => To via to_current in "ordinary 0.87";
                empty: [Metaflows, ClearAll, Queues, Hot, MetaflowsWithIds];
                typed: [];
                payload: [
                    StartProfile, Refresh, ResolveRecipient, Stop, Replace, LaunchStatus, Observe,
                    ResolveCaller, Report, Lock, Bind, Identify, Deliver, Acknowledge,
                    ArchiveRequest, Release, Current, IdentifyThread, Send, ObserveSends,
                    ObserveSender, ObserveDeliveries, DeliverAll, Launch, Rehearse, BindSeat,
                    Adopt, Restart, Keep, Drop, Glance, Read, Cancel, Silence, Clear, Push,
                    Remind, Answer, CloseRequest, SnapshotSends, Start, TakeDown, SendSeveral,
                    Interrupt, StartWithHandover,
                ];
                absent: [];
            ),
        )
    }
}

pub(super) trait ProjectsOutput087 {
    fn output_087(&self) -> Result<old::Output, String>;
}

impl ProjectsOutput087 for current::Output {
    fn output_087(&self) -> Result<old::Output, String> {
        use current::Output as From;
        use old::Output as To;
        if let From::Refused(current::Refusal::HeldElsewhere(_)) = self {
            return Err("ordinary 0.87 has no Refusal.HeldElsewhere reply".into());
        }
        Ok(
            translate_variants!(self, From => To via to_old in "ordinary 0.87";
                empty: [Reported, Acknowledged, Released, DeliverKeyReused];
                typed: [];
                payload: [
                    Started, Refreshed, RecipientResolved, Stopped, Replaced, LaunchInspected,
                    AgentObserved, CallerResolved, Locked, Bound, Identified, SendAccepted,
                    RequestArchived, Current, Listed, ThreadIdentified, Sent,
                    SendsObservedAtAddresses, SendChangedAtAddresses,
                    DeliveriesObservedAtAddresses, Drained, LaunchPending, Rehearsed, SeatBound,
                    Adopted, Restarted, Kept, Dropped, Glanced, Handover, Cancelled, Silenced,
                    Cleared, AllCleared, Pushed, QueuesAtAddresses, Hot, Reminded, Answered,
                    RequestClosed, SendsSnapshottedAtAddresses, StartAmbiguous, StartRejected,
                    RehearseRejected, RefreshRejected, RecipientResolutionRejected, StopRejected,
                    ReplaceRejected, LaunchStatusRejected, CallerResolutionRejected,
                    RetirementObserved, RetirementChanged, RetirementObservationFailed, Woken,
                    Refused, SendRefused, Failed, RestartRefused, KeepRefused, DropRefused,
                    GlanceRefused, ReadRefused, ArchiveRejected, RefreshQueued, FrameRefused,
                    UndecodableObserved, TurnEndsObserved, TurnEnded, MetaflowsObserved,
                    MetaflowChanged, MetaflowGone, CancelRejected, SilenceRejected,
                    AnswerRejected, CloseRequestRejected, RestartQueued, ReapPending,
                    HandoverPending, HandoverSuperseded, Down, TakenDown, TakeDownRejected,
                    StartedDry, SentSeveral, UnknownFaculty, ListedWithIds, Queues,
                    SendsObserved, SendChanged, DeliveriesObserved, SendsSnapshotted,
                    HandoverFileRefused,
                ];
                absent: [];
            ),
        )
    }
}
