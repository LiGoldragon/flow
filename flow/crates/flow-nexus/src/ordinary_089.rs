//! Exact ordinary 0.89, the ordinary contract Flow 0.96 spoke, before a
//! refusal named why an answer is wrong: the flow CLI and the hooks built on
//! it greet with it. A thread started before this Nexus keeps the hook it was
//! started with, so its every report arrives here. Its greeting selects its
//! own reader and writer.
//!
//! Ordinary 0.89 is built on the current flow-ethos, so every flow-ethos type
//! it names is the current one. Ordinary 0.90 appended one variant to
//! `Refusal` and to `VisibleRefusal`, `WrongAnswer.{ RequestId RequestKind }`,
//! and ordinary 0.91 made `Current` take a Target where it took an Address.
//! A Current an ordinary 0.89 peer writes is projected to
//! `Current.Target::Addressed`; every other request it writes is a current
//! request, and what crosses is each variant's payload, restored as the
//! current type of the same declaration.
//!
//! A reply holds a refusal in the types that carry one: the replies Refused,
//! SendRefused, Failed, SentSeveral, SendAccepted, and the send observations
//! and snapshots. Each is projected by its type, field by field
//! (`retained_signal_types::project_refusal_types`), and a `WrongAnswer` is
//! the `Unresolved` that a Nexus of Flow 0.96 answered a wrong answer with.
//! Every other reply holds no refusal and crosses by its archive.
//!
//! The test `the_ordinary_0_89_entrance_differs_only_in_the_wrong_answer` pins the text,
//! so a later change to either is seen before any payload is misread.

use crate::retained_ordinary::{ProjectionFailure, ProjectsToOld, WordsProjectionFailure};
use crate::retained_signal_types::translate_variants;
use rkyv::rancor::Error;
use signal_flow as current;
use signal_flow_089 as old;

crate::retained_signal_types::project_refusal_types!(old);

pub(super) trait ReadsInput089 {
    fn current_input(&self) -> Result<current::Input, String>;
}

impl ReadsInput089 for old::Input {
    fn current_input(&self) -> Result<current::Input, String> {
        use current::Input as To;
        use old::Input as From;
        Ok(
            translate_variants!(self, From => To via to_current in "ordinary 0.89";
                empty: [Metaflows, ClearAll, Queues, Hot, MetaflowsWithIds];
                typed: [];
                payload: [
                    StartProfile, Refresh, ResolveRecipient, Stop, Replace, LaunchStatus, Observe,
                    ResolveCaller, Report, Lock, Bind, Identify, Deliver, Acknowledge,
                    ArchiveRequest, Release, IdentifyThread, Send, ObserveSends,
                    ObserveSender, ObserveDeliveries, DeliverAll, Launch, Rehearse, BindSeat,
                    Adopt, Restart, Keep, Drop, Glance, Read, Cancel, Silence, Clear, Push,
                    Remind, Answer, CloseRequest, SnapshotSends, Start, TakeDown, SendSeveral,
                    Interrupt, StartWithHandover,
                ];
                absent: [];
                projected: [Current.current_by_address];
            ),
        )
    }
}

/// An ordinary 0.89 Current names its flow by an Address alone; the current
/// Current takes a Target, a faculty's name or an Address, so the Address is
/// read as `Target::Addressed`. The two payloads are different types, so it
/// never crosses by its archive. Its Address is the current flow-ethos's.
trait ReadsCurrent089 {
    fn current_by_address(&self) -> Result<current::Input, ProjectionFailure>;
}

impl ReadsCurrent089 for old::Address {
    fn current_by_address(&self) -> Result<current::Input, ProjectionFailure> {
        Ok(current::Input::Current(current::Target::Addressed(
            self.clone(),
        )))
    }
}

pub(super) trait ProjectsOutput089 {
    fn output_089(&self) -> Result<old::Output, String>;
}

impl ProjectsOutput089 for current::Output {
    fn output_089(&self) -> Result<old::Output, String> {
        use current::Output as From;
        use old::Output as To;
        Ok(
            translate_variants!(self, From => To via to_old in "ordinary 0.89";
                empty: [Reported, Acknowledged, Released, DeliverKeyReused];
                typed: [
                    SendAccepted, SendsObservedAtAddresses, SendChangedAtAddresses,
                    DeliveriesObservedAtAddresses, SendsSnapshottedAtAddresses, Refused,
                    SendRefused, Failed, SentSeveral, SendsObserved, SendChanged,
                    DeliveriesObserved, SendsSnapshotted,
                ];
                payload: [
                    Started, Refreshed, RecipientResolved, Stopped, Replaced, LaunchInspected,
                    AgentObserved, CallerResolved, Locked, Bound, Identified, RequestArchived,
                    Current, Listed, ThreadIdentified, Sent, Drained, LaunchPending, Rehearsed,
                    SeatBound, Adopted, Restarted, Kept, Dropped, Glanced, Handover, Cancelled,
                    Silenced, Cleared, AllCleared, Pushed, QueuesAtAddresses, Hot, Reminded,
                    Answered, RequestClosed, StartAmbiguous, StartRejected, RehearseRejected,
                    RefreshRejected, RecipientResolutionRejected, StopRejected, ReplaceRejected,
                    LaunchStatusRejected, CallerResolutionRejected, RetirementObserved,
                    RetirementChanged, RetirementObservationFailed, Woken, RestartRefused,
                    KeepRefused, DropRefused, GlanceRefused, ReadRefused, ArchiveRejected,
                    RefreshQueued, FrameRefused, UndecodableObserved, TurnEndsObserved, TurnEnded,
                    MetaflowsObserved, MetaflowChanged, MetaflowGone, CancelRejected,
                    SilenceRejected, AnswerRejected, CloseRequestRejected, RestartQueued,
                    ReapPending, HandoverPending, HandoverSuperseded, Down, TakenDown,
                    TakeDownRejected, StartedDry, UnknownFaculty, ListedWithIds, Queues,
                    HandoverFileRefused,
                ];
                absent: [];
            ),
        )
    }
}
