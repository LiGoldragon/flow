//! The direct meta entrance for meta 0.140, the meta contract Flow 0.97.0 to
//! 0.97.3 spoke. Its greeting selects its own reader and writer: meta 0.140
//! greets with the digest of its own Ethos text, the ordinary 0.90 text it
//! nests and the flow-ethos text, and the current meta contract with its own
//! and the current ordinary text, so the two never greet as one.
//!
//! Meta 0.140 is built on the current flow-ethos and on signal-flow 0.90, so
//! every flow-ethos type it names is the current one, and each type of its own
//! that holds a signal-flow type is a different Rust type from the current
//! one. Meta 0.141 has the same Ethos text; the ordinary 0.91 it nests changed
//! the input `Current` alone, which no meta type holds. Every signal-flow type
//! meta names is therefore declared the same at both pins, and every request a
//! 0.140 peer writes, and every reply it is answered with, crosses by the
//! archive of its payload.
//!
//! The test `the_meta_0_140_entrance_has_the_current_text_and_its_own_greeting`
//! pins both texts, so a later change to either is seen before any payload is
//! misread.

use crate::retained_signal_types::translate_variants;
use ::meta_signal_flow_140 as old;
use meta_signal_flow as current;
use rkyv::rancor::Error;

pub(super) trait ReadsMeta140Request {
    fn read_meta_140_request(&self) -> Result<current::Input, String>;
}

impl ReadsMeta140Request for [u8] {
    fn read_meta_140_request(&self) -> Result<current::Input, String> {
        rkyv::from_bytes::<old::Input, Error>(self)
            .map_err(|error| error.to_string())?
            .current_input()
    }
}

/// An Input already read as meta 0.140's own, whether it arrived by its direct
/// entrance or inside the tagged request Flow 0.97.3's flow-mcp wrote.
pub(super) trait ReadsMeta140Input {
    fn current_input(&self) -> Result<current::Input, String>;
}

impl ReadsMeta140Input for old::Input {
    fn current_input(&self) -> Result<current::Input, String> {
        use current::Input as To;
        use old::Input as From;
        let input = self;
        Ok(
            translate_variants!(input, From => To via to_current in "meta 0.140";
                empty: [
                    Configuration, ReadSendOutcomes, ObserveLegacyArchive, ObserveConfiguration, Hold,
                    Resume, SocketLinkConfiguration, Faculties, Harnesses, PermaflowDefinitions,
                ];
                typed: [];
                payload: [
                    InspectModelEffort, ConsumeReset, RegisterFlow, MetaBindExisting, Restart,
                    TypeMessage, Vet, Command, ResolvePeer, ReadEvents, ReadQueueDeliveries, Debug,
                    ResolveQueueDelivery, Inspect, DebugDelivery, Rebind, Withdraw, Remove,
                    SetState, CrystallizeNow, Renew, Close, DeliverAtAddress, Unlock, Forget,
                    HoldPermaflow, ReleasePermaflow, AbandonQueueDelivery, ReleaseParkedLaunches,
                    ForceAssign, ConfigureSocketLink, Register, ExportDatabase, Deliver,
                    AdmitCallerOnly, RemoveCallerOnly, RegisterVisitor, Configure, Readdress,
                ];
                absent: [];
            ),
        )
    }
}

pub(super) trait EncodesMeta140Reply {
    fn meta_140_reply(&self) -> Result<Vec<u8>, String>;
}

impl EncodesMeta140Reply for current::Output {
    fn meta_140_reply(&self) -> Result<Vec<u8>, String> {
        rkyv::to_bytes::<Error>(&self.meta_140_output()?)
            .map(|bytes| bytes.to_vec())
            .map_err(|error| error.to_string())
    }
}

/// A current Output as meta 0.140's own, by the archive of its payload.
pub(super) trait ProjectsMeta140Output {
    fn meta_140_output(&self) -> Result<old::Output, String>;
}

impl ProjectsMeta140Output for current::Output {
    fn meta_140_output(&self) -> Result<old::Output, String> {
        use current::Output as From;
        use old::Output as To;
        Ok(
            translate_variants!(self, From => To via to_old in "meta 0.140";
                empty: [
                    Vetted, Withdrawn, Unconfigured, Held, Resumed, ReadSendOutcomesRejected,
                    InspectRejected,
                ];
                typed: [];
                payload: [
                    ModelEffortInspected, ResetConsumed, FlowRegistered, BoundExisting, Restarted,
                    MessageTyped, Commanded, PeerResolved, EventsRead, QueueDeliveriesRead,
                    LegacyArchiveObserved, Debugged, QueueDeliveryResolved, Inspected, Rebound,
                    Removed, StateSet, Asked, Renewed, Closed, DeliveredAtAddress, Unlocked,
                    Forgotten, PermaflowHeld, PermaflowReleased, QueueDeliveryAbandoned,
                    ParkedLaunchesReleased, ForceAssigned, SocketLinkConfigured,
                    SocketLinkConfiguration, Registered, DatabaseExported, ConfigureRefused,
                    ResetRejected, FlowRegistrationRejected, BindExistingRejected, RestartRefused,
                    DeliveryRejected, CommandRejected, PeerResolutionRejected, Refused,
                    ReadEventsRejected, ReadQueueDeliveriesRejected, ObserveLegacyArchiveRejected,
                    ResolveQueueDeliveryRejected, RebindRejected, DebugDeliveryRejected,
                    WithdrawRejected, RestartQueued, AbandonQueueDeliveryRejected,
                    ParkedLaunchReleaseRejected, ForceAssignRejected, SocketLinkRefused,
                    FacultyDirectory, HarnessDeclarations, PermaflowDefinitions, Delivered,
                    DeliveryFacultyUnknown, CallerOnlyAdmitted, CallerOnlyRemoved,
                    CallerOnlyRejected, DatabaseExportRefused, VisitorRegistered, Configuration,
                    Configured, SendOutcomesRead, DeliveryDebugged, OrdinaryRefused, Readdressed,
                    ReaddressRefused,
                ];
                absent: [];
            ),
        )
    }
}
