//! Exact ordinary 0.90, the ordinary contract Flow 0.97.0 to 0.97.3 spoke,
//! before Current took a faculty's name: the flow CLI and the hooks built on
//! it greet with it. A thread started before this Nexus keeps the hook it was
//! started with, so its every report arrives here. Its greeting selects its
//! own reader and writer.
//!
//! Ordinary 0.90 is built on the current flow-ethos, so every flow-ethos type
//! it names is the current one. Ordinary 0.91 changed one declaration: the
//! input `Current.Address` became `Current.Target`, and nothing else changed.
//! A Current an ordinary 0.90 peer writes is projected to
//! `Current.Target::Addressed`, never crossed by its archive, whose bytes are
//! an Address's and not a Target's. Every other request it writes is a current
//! request, and every reply the Nexus answers it with is a 0.90 reply: what
//! crosses is each variant's payload, restored as the type of the same
//! declaration on the other side.
//!
//! The test `the_ordinary_0_90_entrance_differs_only_in_the_current_target`
//! pins the text, so a later change to either is seen before any payload is
//! misread.

use crate::retained_ordinary::{ProjectionFailure, WordsProjectionFailure};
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
                empty: [Metaflows, ClearAll, Queues, Hot, MetaflowsWithIds];
                typed: [];
                payload: [
                    StartProfile, Refresh, ResolveRecipient, Stop, Replace, LaunchStatus, Observe,
                    ResolveCaller, Report, Lock, Bind, Identify, Deliver, Acknowledge,
                    ArchiveRequest, Release, IdentifyThread, Send, ObserveSends, ObserveSender,
                    ObserveDeliveries, DeliverAll, Launch, Rehearse, BindSeat, Adopt, Restart,
                    Keep, Drop, Glance, Read, Cancel, Silence, Clear, Push, Remind, Answer,
                    CloseRequest, SnapshotSends, Start, TakeDown, SendSeveral, Interrupt,
                    StartWithHandover,
                ];
                absent: [];
                projected: [Current.current_by_address];
            ),
        )
    }
}

/// An ordinary 0.90 Current names its flow by an Address alone; the current
/// Current takes a Target, a faculty's name or an Address, so the Address is
/// read as `Target::Addressed`. Its Address is the current flow-ethos's.
trait ReadsCurrent090 {
    fn current_by_address(&self) -> Result<current::Input, ProjectionFailure>;
}

impl ReadsCurrent090 for old::Address {
    fn current_by_address(&self) -> Result<current::Input, ProjectionFailure> {
        Ok(current::Input::Current(current::Target::Addressed(
            self.clone(),
        )))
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
