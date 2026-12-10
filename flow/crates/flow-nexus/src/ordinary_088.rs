//! Exact ordinary 0.88, the ordinary contract spoken before a faculty's name
//! became a Faculty of two fields: the flow CLI and the hooks built on it
//! greet with it. A thread started before this Nexus keeps the hook it was
//! started with, so its every report arrives here. Its greeting selects its
//! own reader and writer.
//!
//! Ordinary 0.88 is built on the frozen flow-ethos whose faculty name is a
//! Role carrying its Domain, `Design.System`; the current one's is a Faculty
//! of two fields, `{ Design System }`. Its Ethos text is ordinary 0.89's, the
//! contract that followed it, exactly, and it declares `HeldElsewhere` as the current one does, so no
//! reply is without a 0.88 form on that account. It greets with the digest of
//! its Ethos text alone, where the current contract adds the flow-ethos text
//! its types come from, so the two never greet as one.
//!
//! Every variant that holds a name is projected by its type, field by field,
//! as ordinary 0.87's are (`retained_signal_types::project_ordinary_name_types`,
//! with the leaves of `faculty_crossing`), because a name has a different
//! layout in the two flow-ethos: the inputs Send, SendSeveral and Interrupt,
//! and the outputs Listed, Answered, UnknownFaculty, ListedWithIds, Queues,
//! SendsObserved, SendChanged, DeliveriesObserved and SendsSnapshotted. A
//! Current, whose Address the current contract (ordinary 0.91) reads as a
//! Target, is projected to `Target::Addressed`. Every other input and output
//! holds no name and crosses by its archive.
//!
//! The test `the_ordinary_0_88_entrance_has_the_current_text_and_its_own_greeting`
//! pins the two texts, so a later change to either is seen before any payload
//! is misread.

use crate::retained_ordinary::{
    ProjectionFailure, ProjectsToCurrent, ProjectsToOld, WordsProjectionFailure,
};
use crate::retained_signal_types::project_ordinary_name_types;
use crate::retained_signal_types::translate_variants;
use rkyv::rancor::Error;
use signal_flow as current;
use signal_flow_088 as old;

project_ordinary_name_types!(old);

pub(super) trait ReadsInput088 {
    fn current_input(&self) -> Result<current::Input, String>;
}

impl ReadsInput088 for old::Input {
    fn current_input(&self) -> Result<current::Input, String> {
        use current::Input as To;
        use old::Input as From;
        Ok(
            translate_variants!(self, From => To via to_current in "ordinary 0.88";
                empty: [Metaflows, ClearAll, Queues, Hot, MetaflowsWithIds];
                typed: [Send, SendSeveral, Interrupt];
                payload: [
                    StartProfile, Refresh, ResolveRecipient, Stop, Replace, LaunchStatus, Observe,
                    ResolveCaller, Report, Lock, Bind, Identify, Deliver, Acknowledge,
                    ArchiveRequest, Release, IdentifyThread, ObserveSends,
                    ObserveSender, ObserveDeliveries, DeliverAll, Launch, Rehearse, BindSeat,
                    Adopt, Restart, Keep, Drop, Glance, Read, Cancel, Silence, Clear, Push,
                    Remind, Answer, CloseRequest, SnapshotSends, Start, TakeDown,
                    StartWithHandover,
                ];
                absent: [];
                projected: [Current.current_by_address];
            ),
        )
    }
}

/// An ordinary 0.88 Current names its flow by an Address alone; the current
/// Current takes a Target, a faculty's name or an Address, so the Address is
/// read as `Target::Addressed`. The two payloads are different types, so it
/// never crosses by its archive. Its Address is the frozen flow-ethos's,
/// declared as the current one is, and crosses as a leaf.
trait ReadsCurrent088 {
    fn current_by_address(&self) -> Result<current::Input, ProjectionFailure>;
}

impl ReadsCurrent088 for old::Address {
    fn current_by_address(&self) -> Result<current::Input, ProjectionFailure> {
        use crate::retained_ordinary::cross;
        Ok(current::Input::Current(current::Target::Addressed(cross!(
            self
        ))))
    }
}

pub(super) trait ProjectsOutput088 {
    fn output_088(&self) -> Result<old::Output, String>;
}

impl ProjectsOutput088 for current::Output {
    fn output_088(&self) -> Result<old::Output, String> {
        use current::Output as From;
        use old::Output as To;
        Ok(
            translate_variants!(self, From => To via to_old in "ordinary 0.88";
                empty: [Reported, Acknowledged, Released, DeliverKeyReused];
                typed: [
                    Listed, Answered, UnknownFaculty, ListedWithIds, Queues, SendsObserved,
                    SendChanged, DeliveriesObserved, SendsSnapshotted,
                ];
                payload: [
                    Started, Refreshed, RecipientResolved, Stopped, Replaced, LaunchInspected,
                    AgentObserved, CallerResolved, Locked, Bound, Identified, SendAccepted,
                    RequestArchived, Current, ThreadIdentified, Sent,
                    SendsObservedAtAddresses, SendChangedAtAddresses,
                    DeliveriesObservedAtAddresses, Drained, LaunchPending, Rehearsed, SeatBound,
                    Adopted, Restarted, Kept, Dropped, Glanced, Handover, Cancelled, Silenced,
                    Cleared, AllCleared, Pushed, QueuesAtAddresses, Hot, Reminded,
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
                    StartedDry, SentSeveral, HandoverFileRefused,
                ];
                absent: [];
            ),
        )
    }
}
