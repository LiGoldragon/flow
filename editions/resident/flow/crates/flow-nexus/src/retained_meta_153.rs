//! Exact meta 0.153. The selected greeting determines the old frame type.
//! Only the retired FlowId command has no current request, and only the
//! faculty reset's replies have no old projection. Nested inspection and
//! refusal types keep field order and archive discriminants; only their
//! Rust and Datom names changed. Restore each unchanged payload separately.

use crate::retained_signal_types::translate_variants;
use meta_signal_flow as current;
use meta_signal_flow_153 as old;
use rkyv::rancor::Error;

pub(super) trait ReadsMeta153Input {
    fn current_input(&self) -> Result<current::Input, String>;
}

impl ReadsMeta153Input for old::Input {
    fn current_input(&self) -> Result<current::Input, String> {
        use current::Input as To;
        use old::Input as From;
        Ok(
            translate_variants!(self, From => To via to_current in "meta 0.153";
                    empty: [
                        Configuration, InspectConsumeResetEndpoint, ReadSendOutcomes,
                        ObserveLegacyArchive, ObserveConfiguration, Hold, Resume,
                        SocketLinkConfiguration, Faculties, Harnesses, PermaflowDefinitions,
                    ];
                    typed: [];
                    payload: [
                        InspectModelEffort, Configure, ConsumeReset, RegisterFlow,
                        MetaBindExisting, TypeMessage, Vet, Command, ResolvePeer, ReadEvents,
                        ReadQueueDeliveries, Debug, ResolveQueueDelivery, Inspect, DebugDelivery,
                        Rebind, Withdraw, Remove, SetState, CrystallizeNow, Renew, Close,
                        DeliverAtAddress, Unlock, Forget, HoldPermaflow, ReleasePermaflow,
                        AbandonQueueDelivery, ReleaseParkedLaunches, ForceAssign,
                        ConfigureSocketLink, Register, ExportDatabase, Deliver, AdmitCallerOnly,
                        RemoveCallerOnly, RegisterVisitor, Readdress, InspectMissingHandover,
                        SettleMissingHandover, SettleRetiredClaudeStart,
                    ];
                    absent: [Restart];
            ),
        )
    }
}

pub(super) trait ProjectsMeta153Output {
    fn meta_153_output(&self) -> Result<old::Output, String>;
}

impl ProjectsMeta153Output for current::Output {
    fn meta_153_output(&self) -> Result<old::Output, String> {
        use current::Output as From;
        use old::Output as To;
        Ok(
            translate_variants!(self, From => To via to_old in "meta 0.153";
                    empty: [
                        Vetted, Withdrawn, Unconfigured, Held, Resumed, ReadSendOutcomesRejected,
                        InspectRejected,
                    ];
                    typed: [];
                    payload: [
                        Configuration, ModelEffortInspected, Configured, ResetConsumed,
                        ConsumeResetEndpointInspected, FlowRegistered, BoundExisting,
                        MessageTyped, Commanded, PeerResolved, EventsRead, QueueDeliveriesRead,
                        SendOutcomesRead, LegacyArchiveObserved, Debugged, QueueDeliveryResolved,
                        Inspected, DeliveryDebugged, Rebound, Removed, StateSet, Asked, Renewed,
                        Closed, DeliveredAtAddress, Unlocked, Forgotten, PermaflowHeld,
                        PermaflowReleased, QueueDeliveryAbandoned, ParkedLaunchesReleased,
                        ForceAssigned, SocketLinkConfigured, SocketLinkConfiguration, Registered,
                        DatabaseExported, ConfigureRefused, ResetRejected,
                        FlowRegistrationRejected, BindExistingRejected, OrdinaryRefused,
                        DeliveryRejected, CommandRejected, PeerResolutionRejected, Refused,
                        ReadEventsRejected, ReadQueueDeliveriesRejected,
                        ObserveLegacyArchiveRejected, ResolveQueueDeliveryRejected,
                        RebindRejected, DebugDeliveryRejected, WithdrawRejected,
                        AbandonQueueDeliveryRejected, ParkedLaunchReleaseRejected,
                        ForceAssignRejected, SocketLinkRefused, FacultyDirectory,
                        HarnessDeclarations, PermaflowDefinitions, Delivered,
                        DeliveryFacultyUnknown, CallerOnlyAdmitted, CallerOnlyRemoved,
                        CallerOnlyRejected, DatabaseExportRefused, VisitorRegistered,
                        Readdressed, ReaddressRefused, MissingHandoverInspected,
                        MissingHandoverSettled, MissingHandoverRefused, ForgetHandoverOwner,
                        RetiredClaudeStartSettled, RetiredClaudeStartRefused,
                    ];
                    absent: [HarnessResetCompleted, HarnessResetQueued, HarnessResetRefused, Sealed, Unsealed, Taken, Moved, SwitchRefused];
            ),
        )
    }
}
