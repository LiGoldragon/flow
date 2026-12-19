//! The direct meta entrance for meta 0.139, the meta contract Flow 0.96
//! spoke. Its greeting selects its own reader and writer: meta 0.139 greets
//! with the digest of its own Ethos text, the ordinary 0.89 text it nests and
//! the flow-ethos text, and the current meta contract with its own and the
//! current ordinary text, so the two never greet as one.
//!
//! Meta 0.139 is built on the current flow-ethos and on signal-flow 0.89, so
//! every flow-ethos type it names is the current one, and each type of its own
//! that holds a signal-flow type is a different Rust type from the current
//! one. Meta 0.140 appended the input `Readdress`, the outputs `Readdressed`
//! and `ReaddressRefused`, the `ConfigurationChange` variant
//! `TaskReminderText` and the last field of `ConfigurationSnapshot`; ordinary
//! 0.90 appended `WrongAnswer` to a refusal.
//!
//! Every request a 0.139 peer writes is a current request: all but Configure
//! cross by the archive of their payload, and Configure, which holds a
//! `ConfigurationChange` whose declaration gained a variant, crosses variant
//! by variant. The replies that hold a changed type are projected by their
//! type: Configuration (the snapshot, without its `TaskReminderText`),
//! Configured, OrdinaryRefused, DeliveryDebugged and SendOutcomesRead, the
//! last three through the refusal projections of ordinary 0.89. The replies
//! Readdressed and ReaddressRefused, and a Configured that echoes the
//! `TaskReminderText` it set, have no 0.139 form and fail the projection
//! before any reply is written. Every other reply holds no changed type and
//! crosses by its archive.
//!
//! The test `the_meta_0_139_entrance_differs_only_in_what_0_140_appended` pins
//! both texts to exactly those declarations, so a later change to either is
//! seen before any payload is misread.

use crate::retained_ordinary::{
    ProjectsToCurrent, ProjectsToOld, WordsProjectionFailure, project_crossing,
};
use crate::retained_signal_types::translate_variants;
use ::meta_signal_flow_139 as old;
use meta_signal_flow as current;
use rkyv::rancor::Error;

#[cfg(test)]
pub(super) trait ReadsMeta139Request {
    fn read_meta_139_request(&self) -> Result<current::Input, String>;
}

#[cfg(test)]
impl ReadsMeta139Request for [u8] {
    fn read_meta_139_request(&self) -> Result<current::Input, String> {
        rkyv::from_bytes::<old::Input, Error>(self)
            .map_err(|error| error.to_string())?
            .current_input()
    }
}

/// An Input already read as meta 0.139's own, whether it arrived by its direct
/// entrance or inside the tagged request Flow 0.96's flow-mcp wrote.
pub(super) trait ReadsMeta139Input {
    fn current_input(&self) -> Result<current::Input, String>;
}

impl ReadsMeta139Input for old::Input {
    fn current_input(&self) -> Result<current::Input, String> {
        use current::Input as To;
        use old::Input as From;
        let input = self;
        Ok(
            translate_variants!(input, From => To via to_current in "meta 0.139";
                empty: [
                    Configuration, ReadSendOutcomes, ObserveLegacyArchive, ObserveConfiguration, Hold,
                    Resume, SocketLinkConfiguration, Faculties, Harnesses, PermaflowDefinitions,
                ];
                typed: [Configure, Remove];
                payload: [
                    InspectModelEffort, ConsumeReset, RegisterFlow, MetaBindExisting, TypeMessage, Vet, Command, ResolvePeer, ReadEvents, ReadQueueDeliveries, Debug,
                    ResolveQueueDelivery, Inspect, DebugDelivery, Rebind, Withdraw,
                    SetState, CrystallizeNow, Renew, Close, DeliverAtAddress, Unlock, Forget,
                    HoldPermaflow, ReleasePermaflow, AbandonQueueDelivery, ReleaseParkedLaunches,
                    ForceAssign, ConfigureSocketLink, Register, ExportDatabase, Deliver,
                    AdmitCallerOnly, RemoveCallerOnly, RegisterVisitor,
                ];
                absent: [Restart];
            ),
        )
    }
}

pub(super) trait EncodesMeta139Reply {
    fn meta_139_reply(&self) -> Result<Vec<u8>, String>;
}

impl EncodesMeta139Reply for current::Output {
    fn meta_139_reply(&self) -> Result<Vec<u8>, String> {
        rkyv::to_bytes::<Error>(&self.meta_139_output()?)
            .map(|bytes| bytes.to_vec())
            .map_err(|error| error.to_string())
    }
}

/// A current Output as meta 0.139's own, by projection.
pub(super) trait ProjectsMeta139Output {
    fn meta_139_output(&self) -> Result<old::Output, String>;
}

impl ProjectsMeta139Output for current::Output {
    fn meta_139_output(&self) -> Result<old::Output, String> {
        use current::Output as From;
        use old::Output as To;
        if matches!(self, From::ForgetHandoverOwner(_)) {
            return Ok(To::Refused(old::Refused_Data::StoreRefused(
                old::StoreFailure(crate::store::StoreError::HandoverOwned.to_string()),
            )));
        }
        Ok(
            translate_variants!(self, From => To via to_old in "meta 0.139";
                empty: [
                    Vetted, Withdrawn, Unconfigured, Held, Resumed, ReadSendOutcomesRejected,
                    InspectRejected,
                ];
                typed: [
                    Configuration, Configured, Removed, SendOutcomesRead, DeliveryDebugged, OrdinaryRefused,
                ];
                payload: [
                    ModelEffortInspected, ResetConsumed, FlowRegistered, BoundExisting, MessageTyped, Commanded, PeerResolved, EventsRead, QueueDeliveriesRead,
                    LegacyArchiveObserved, Debugged, QueueDeliveryResolved, Inspected, Rebound,
                    StateSet, Asked, Renewed, Closed, DeliveredAtAddress, Unlocked,
                    Forgotten, PermaflowHeld, PermaflowReleased, QueueDeliveryAbandoned,
                    ParkedLaunchesReleased, ForceAssigned, SocketLinkConfigured,
                    SocketLinkConfiguration, Registered, DatabaseExported, ConfigureRefused,
                    ResetRejected, FlowRegistrationRejected, BindExistingRejected, DeliveryRejected, CommandRejected, PeerResolutionRejected, Refused,
                    ReadEventsRejected, ReadQueueDeliveriesRejected, ObserveLegacyArchiveRejected,
                    ResolveQueueDeliveryRejected, RebindRejected, DebugDeliveryRejected,
                    WithdrawRejected, AbandonQueueDeliveryRejected,
                    ParkedLaunchReleaseRejected, ForceAssignRejected, SocketLinkRefused,
                    FacultyDirectory, HarnessDeclarations, PermaflowDefinitions, Delivered,
                    DeliveryFacultyUnknown, CallerOnlyAdmitted, CallerOnlyRemoved,
                    CallerOnlyRejected, DatabaseExportRefused, VisitorRegistered,
                ];
                absent: [Readdressed, ReaddressRefused, ConsumeResetEndpointInspected, MissingHandoverInspected, MissingHandoverSettled, MissingHandoverRefused, ForgetHandoverOwner, RetiredClaudeStartSettled, RetiredClaudeStartRefused, HarnessResetCompleted, HarnessResetQueued, HarnessResetRefused, Sealed, Unsealed, Taken, Moved, SwitchRefused];
            ),
        )
    }
}

// The configuration a peer sets and reads back. The one variant meta 0.140
// appended, `TaskReminderText`, has no 0.139 form: a Configure never holds it
// from a 0.139 peer, and a Configured that echoes it is not answered.
project_crossing!(both; enum old::ConfigurationChange => current::ConfigurationChange {
    unit: [];
    typed: [];
    crossed: [
        ModelEffort, Models, Thresholds, HandoverPolicies, HandoverArchive, HandoverCount,
        PublicationDeadline, Nexus, SendServers, Metaflows, HarnessFlags, Investigation,
        DefaultMinutes, Heartbeat, ProtectedAddresses, Counters, RequestIdDraws,
        AnnouncementTries, HarnessHook, ContextWarningPolicy, HarnessHookEvents,
        PermaflowAtAddress, HarnessProfile, Refresh, AmendAtAddress, SuccessorRecoveryText,
        EndedTurnRetention, Wait, AncestryLimit, Rename, NextModel, NextCodexServer,
        DefaultCodexServer, Roles, Domains, Harness, PlainSendPriority, Permaflow, Amend,
        ReadinessLines
    ];
    old_only: [];
    cur_only: [TaskReminderText, CodexEndpoint, NextCodexEndpoint, DefaultCodexEndpoint, ModelWithEfforts, ConsumeResetEndpoint];
});
// The snapshot without its last field, `TaskReminderText`, which a 0.139 peer
// does not read.
project_crossing!(outputs; struct old::ConfigurationSnapshot => current::ConfigurationSnapshot {
    typed: [];
    crossed: [
        configured_nexus, configured_models, configured_thresholds, configured_handover_policies,
        configured_handover_archive, configured_handover_count,
        configured_publication_deadline, configured_send_servers, configured_metaflows,
        configured_harness_flags, configured_investigation, configured_default_minutes,
        configured_heartbeat, configured_protected_addresses, configured_counters,
        configured_request_id_draws, configured_announcement_tries, configured_harness_hook,
        configured_context_warning_policies, configured_harness_hook_events,
        successor_recovery_text, configured_ended_turn_retention, configured_model_efforts,
        configured_waits, configured_ancestry_limit, configured_readiness_lines
    ];
});
// What a refusal is held in, by the projections of ordinary 0.89
// (`retained_signal_types::project_refusal_types`).
project_crossing!(outputs; struct old::DeliveryDebugged_Data => current::DeliveryDebugged_Data {
    typed: [delivery_snapshot];
    crossed: [receipt, read_by];
});
project_crossing!(outputs; enum old::VisibleOrdinarySendOutcome => current::VisibleOrdinarySendOutcome {
    unit: [];
    typed: [Accepted, Refused, Failed];
    crossed: [PriorAdmission, Sent];
    old_only: [];
    cur_only: [];
});
project_crossing!(outputs; struct old::VisibleSendOutcomeRecord => current::VisibleSendOutcomeRecord {
    typed: [visible_ordinary_send_outcome];
    crossed: [process_option, sent_by, address_option, request_digest];
});

project_crossing!(both; enum old::Removal => current::Removal {
    unit: [];
    typed: [];
    crossed: [Permaflow, PermaflowAtAddress, HarnessProfile, Refresh, ContextWarning, Harness];
    old_only: [];
    cur_only: [CodexEndpoint, Domain];
});
