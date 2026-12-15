//! The retained meta 0.140 entrance uses the same ordinary and flow-ethos
//! contracts as current meta. It greets with its own exact Ethos text.
//!
//! Every 0.140 request is a current request. The Configure and Remove
//! variants cross variant by variant; all other payloads are unchanged and
//! cross by archive. In the other direction only Configured, Removed and
//! Configuration need projection: the snapshot omits the three added endpoint
//! fields, and replies echoing changes with no 0.140 form fail the projection
//! before a reply is written.

use crate::retained_ordinary::{
    ProjectsToCurrent, ProjectsToOld, WordsProjectionFailure, project_crossing,
};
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
/// entrance or inside the tagged request the retained flow-mcp wrote.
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
                    Configuration, ReadSendOutcomes, ObserveLegacyArchive, ObserveConfiguration,
                    Hold, Resume, SocketLinkConfiguration, Faculties, Harnesses,
                    PermaflowDefinitions,
                ];
                typed: [Configure, Remove];
                payload: [
                    InspectModelEffort, ConsumeReset, RegisterFlow, MetaBindExisting, Restart,
                    TypeMessage, Vet, Command, ResolvePeer, ReadEvents, ReadQueueDeliveries, Debug,
                    ResolveQueueDelivery, Inspect, DebugDelivery, Rebind, Withdraw, SetState,
                    CrystallizeNow, Renew, Close, DeliverAtAddress, Unlock, Forget, HoldPermaflow,
                    ReleasePermaflow, AbandonQueueDelivery, ReleaseParkedLaunches, ForceAssign,
                    ConfigureSocketLink, Register, ExportDatabase, Deliver, AdmitCallerOnly,
                    RemoveCallerOnly, RegisterVisitor, Readdress,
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

/// A current Output as meta 0.140's own, by projection.
pub(super) trait ProjectsMeta140Output {
    fn meta_140_output(&self) -> Result<old::Output, String>;
}

impl ProjectsMeta140Output for current::Output {
    fn meta_140_output(&self) -> Result<old::Output, String> {
        use current::Output as From;
        use old::Output as To;
        if matches!(self, From::ForgetHandoverOwner(_)) {
            return Ok(To::Refused(old::Refused_Data::StoreRefused(
                old::StoreFailure(crate::store::StoreError::HandoverOwned.to_string()),
            )));
        }
        Ok(
            translate_variants!(self, From => To via to_old in "meta 0.140";
                empty: [
                    Vetted, Withdrawn, Unconfigured, Held, Resumed, ReadSendOutcomesRejected,
                    InspectRejected,
                ];
                typed: [Configuration, Configured, Removed];
                payload: [
                    ModelEffortInspected, ResetConsumed, FlowRegistered, BoundExisting, Restarted,
                    MessageTyped, Commanded, PeerResolved, EventsRead, QueueDeliveriesRead,
                    SendOutcomesRead, LegacyArchiveObserved, Debugged, QueueDeliveryResolved,
                    Inspected, DeliveryDebugged, Rebound, StateSet, Asked, Renewed, Closed,
                    DeliveredAtAddress, Unlocked, Forgotten, PermaflowHeld, PermaflowReleased,
                    QueueDeliveryAbandoned, ParkedLaunchesReleased, ForceAssigned,
                    SocketLinkConfigured, SocketLinkConfiguration, Registered, DatabaseExported,
                    ConfigureRefused, ResetRejected, FlowRegistrationRejected, BindExistingRejected,
                    RestartRefused, OrdinaryRefused, DeliveryRejected, CommandRejected,
                    PeerResolutionRejected, Refused, ReadEventsRejected,
                    ReadQueueDeliveriesRejected, ObserveLegacyArchiveRejected,
                    ResolveQueueDeliveryRejected, RebindRejected, DebugDeliveryRejected,
                    WithdrawRejected, RestartQueued, AbandonQueueDeliveryRejected,
                    ParkedLaunchReleaseRejected, ForceAssignRejected, SocketLinkRefused,
                    FacultyDirectory, HarnessDeclarations, PermaflowDefinitions, Delivered,
                    DeliveryFacultyUnknown, CallerOnlyAdmitted, CallerOnlyRemoved,
                    CallerOnlyRejected, DatabaseExportRefused, VisitorRegistered, Readdressed,
                    ReaddressRefused,
                ];
                absent: [ConsumeResetEndpointInspected, MissingHandoverInspected, MissingHandoverSettled, MissingHandoverRefused, ForgetHandoverOwner, RetiredClaudeStartSettled, RetiredClaudeStartRefused];
            ),
        )
    }
}

// Legacy configuration changes remain verbatim; named endpoint changes have
// no 0.140 form.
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
        ReadinessLines, TaskReminderText,
    ];
    old_only: [];
    cur_only: [CodexEndpoint, NextCodexEndpoint, DefaultCodexEndpoint, ModelWithEfforts, ConsumeResetEndpoint];
});
project_crossing!(both; enum old::Removal => current::Removal {
    unit: [];
    typed: [];
    crossed: [PermaflowAtAddress, HarnessProfile, Refresh, ContextWarning, Harness, Permaflow];
    old_only: [];
    cur_only: [CodexEndpoint, Domain];
});

// A 0.140 peer reads the snapshot without the three named endpoint fields.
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
        configured_waits, configured_ancestry_limit, configured_readiness_lines, task_reminder_text,
    ];
});
