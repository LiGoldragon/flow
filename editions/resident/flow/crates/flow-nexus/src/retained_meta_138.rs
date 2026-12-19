//! The direct meta entrance for meta 0.138, the meta contract spoken before a
//! faculty's name became a Faculty of two fields. Its greeting selects its own
//! reader and writer: meta 0.138 greets with the digest of its own Ethos text
//! and the ordinary 0.88 text it nests, and the current meta contract with its
//! own and the current ordinary text, so the two never greet as one.
//!
//! Meta 0.138 is built on the frozen flow-ethos whose faculty name is a Role
//! carrying its Domain, `Design.System`, and on signal-flow 0.88, so each of
//! its types that is, or holds, a flow-ethos type is a different Rust type
//! from the current one. Its Ethos text is meta 0.139's, the contract that followed it, but for the name:
//! a permaflow declaration's `role`, a rename's `role`, the two names of a
//! refusal that a declared name differs from the held one, and `NameTaken`
//! hold a Role where the current ones hold a Faculty.
//!
//! Every variant that holds a name is projected by its type, field by field,
//! and never by archive, because a name has a different layout in the two
//! flow-ethos: the inputs Configure, TypeMessage, Vet, Remove and Deliver, and
//! the outputs Configuration, Configured, Removed, ConfigureRefused,
//! FacultyDirectory, PermaflowDefinitions, Delivered and DeliveryFacultyUnknown.
//! The two forms cross word by word in `faculty_crossing`, and a name read in
//! the old form is journaled as amiss. Every other input and output holds no
//! name, is declared identically at both pins and crosses by its archive.
//!
//! The test `the_meta_0_138_entrance_differs_only_in_the_names` pins both
//! texts to exactly those declarations, so a later change to either is seen
//! before any payload is misread.

use crate::retained_meta_types::{project_meta_delivery_types, project_meta_name_types};
use crate::retained_ordinary::{
    ProjectionFailure, ProjectsToCurrent, ProjectsToOld, WordsProjectionFailure, cross,
    project_crossing,
};
use crate::retained_signal_types::translate_variants;
use ::meta_signal_flow_138 as old;
use meta_signal_flow as current;
use rkyv::rancor::Error;

#[cfg(test)]
pub(super) trait ReadsMeta138Request {
    fn read_meta_138_request(&self) -> Result<current::Input, String>;
}

#[cfg(test)]
impl ReadsMeta138Request for [u8] {
    fn read_meta_138_request(&self) -> Result<current::Input, String> {
        rkyv::from_bytes::<old::Input, Error>(self)
            .map_err(|error| error.to_string())?
            .current_input()
    }
}

/// An Input already read as meta 0.138's own, whether it arrived by its direct
/// entrance or inside the tagged request Flow 0.95's flow-mcp wrote.
pub(super) trait ReadsMeta138Input {
    fn current_input(&self) -> Result<current::Input, String>;
}

impl ReadsMeta138Input for old::Input {
    fn current_input(&self) -> Result<current::Input, String> {
        use current::Input as To;
        use old::Input as From;
        let input = self;
        Ok(
            translate_variants!(input, From => To via to_current in "meta 0.138";
                empty: [
                    Configuration, ReadSendOutcomes, ObserveLegacyArchive, ObserveConfiguration, Hold,
                    Resume, SocketLinkConfiguration, Faculties, Harnesses, PermaflowDefinitions,
                ];
                typed: [Configure, TypeMessage, Vet, Remove, Deliver];
                payload: [
                    InspectModelEffort, ConsumeReset, RegisterFlow, MetaBindExisting, Command, ResolvePeer, ReadEvents, ReadQueueDeliveries, Debug,
                    ResolveQueueDelivery, Inspect, DebugDelivery, Rebind, Withdraw, SetState,
                    CrystallizeNow, Renew, Close, DeliverAtAddress, Unlock, Forget, HoldPermaflow,
                    ReleasePermaflow, AbandonQueueDelivery, ReleaseParkedLaunches, ForceAssign,
                    ConfigureSocketLink, Register, ExportDatabase, AdmitCallerOnly,
                    RemoveCallerOnly, RegisterVisitor,
                ];
                absent: [Restart];
            ),
        )
    }
}

pub(super) trait EncodesMeta138Reply {
    fn meta_138_reply(&self) -> Result<Vec<u8>, String>;
}

impl EncodesMeta138Reply for current::Output {
    fn meta_138_reply(&self) -> Result<Vec<u8>, String> {
        rkyv::to_bytes::<Error>(&self.meta_138_output()?)
            .map(|bytes| bytes.to_vec())
            .map_err(|error| error.to_string())
    }
}

/// A current Output as meta 0.138's own, by projection.
pub(super) trait ProjectsMeta138Output {
    fn meta_138_output(&self) -> Result<old::Output, String>;
}

impl ProjectsMeta138Output for current::Output {
    fn meta_138_output(&self) -> Result<old::Output, String> {
        use current::Output as From;
        use old::Output as To;
        if matches!(self, From::ForgetHandoverOwner(_)) {
            return Ok(To::Refused(old::Refused_Data::StoreRefused(
                old::StoreFailure(crate::store::StoreError::HandoverOwned.to_string()),
            )));
        }
        Ok(
            translate_variants!(self, From => To via to_old in "meta 0.138";
                empty: [
                    Vetted, Withdrawn, Unconfigured, Held, Resumed, ReadSendOutcomesRejected,
                    InspectRejected,
                ];
                typed: [
                    Configuration, Configured, Removed, ConfigureRefused, FacultyDirectory,
                    PermaflowDefinitions, Delivered, DeliveryFacultyUnknown,
                ];
                payload: [
                    ModelEffortInspected, ResetConsumed, FlowRegistered, BoundExisting, MessageTyped, Commanded, PeerResolved, EventsRead, QueueDeliveriesRead,
                    SendOutcomesRead, LegacyArchiveObserved, Debugged, QueueDeliveryResolved,
                    Inspected, DeliveryDebugged, Rebound, StateSet, Asked, Renewed, Closed,
                    DeliveredAtAddress, Unlocked, Forgotten, PermaflowHeld, PermaflowReleased,
                    QueueDeliveryAbandoned, ParkedLaunchesReleased, ForceAssigned,
                    SocketLinkConfigured, SocketLinkConfiguration, Registered, DatabaseExported,
                    ResetRejected, FlowRegistrationRejected, BindExistingRejected, OrdinaryRefused, DeliveryRejected, CommandRejected, PeerResolutionRejected,
                    Refused, ReadEventsRejected, ReadQueueDeliveriesRejected,
                    ObserveLegacyArchiveRejected, ResolveQueueDeliveryRejected, RebindRejected,
                    DebugDeliveryRejected, WithdrawRejected, AbandonQueueDeliveryRejected, ParkedLaunchReleaseRejected, ForceAssignRejected,
                    SocketLinkRefused, HarnessDeclarations, CallerOnlyAdmitted, CallerOnlyRemoved,
                    CallerOnlyRejected, DatabaseExportRefused, VisitorRegistered,
                ];
                absent: [Readdressed, ReaddressRefused, ConsumeResetEndpointInspected, MissingHandoverInspected, MissingHandoverSettled, MissingHandoverRefused, ForgetHandoverOwner, RetiredClaudeStartSettled, RetiredClaudeStartRefused, HarnessResetCompleted, HarnessResetQueued, HarnessResetRefused, Sealed, Unsealed, Taken, Moved, SwitchRefused];
            ),
        )
    }
}

// The types meta 0.138 declares whose tree holds a name. A permaflow
// declaration's and a rename's name are a Role in 0.138 and a Faculty now,
// crossing by their words; the Faculty of 0.138 is a newtype of the Role, and
// is projected as the leaf of `faculty_crossing` does.
project_meta_name_types!(old, "meta 0.138");
project_meta_delivery_types!(old);
mod readings {
    use signal_flow as current;
    use signal_flow_088 as old;
    crate::retained_signal_types::project_reading_types!(inputs; old);
}
impl ProjectsToCurrent for old::ConfigureMetaflow {
    type Current = current::ConfigureMetaflow;
    fn to_current(&self) -> Result<current::ConfigureMetaflow, ProjectionFailure> {
        use crate::faculty_crossing::JournalsFormerName;
        Ok(current::ConfigureMetaflow {
            address: cross!(&self.address),
            faculty: self.role.journal_former_name("meta 0.138")?,
            root_option: cross!(&self.root_option),
            leave_outs: cross!(&self.leave_outs),
            system_modules: cross!(&self.system_modules),
            prompt_modules: cross!(&self.prompt_modules),
            flow_kind: cross!(&self.flow_kind),
            tool_set: cross!(&self.tool_set),
            continuity: cross!(&self.continuity),
            refresh_mode: cross!(&self.refresh_mode),
            purpose: cross!(&self.purpose),
            records: cross!(&self.records),
            effort: cross!(&self.effort),
        })
    }
}
impl ProjectsToOld<old::ConfigureMetaflow> for current::ConfigureMetaflow {
    fn to_old(&self) -> Result<old::ConfigureMetaflow, ProjectionFailure> {
        use crate::faculty_crossing::BecomesFormerName;
        Ok(old::ConfigureMetaflow {
            address: cross!(&self.address),
            role: self.faculty.former_name()?,
            root_option: cross!(&self.root_option),
            leave_outs: cross!(&self.leave_outs),
            system_modules: cross!(&self.system_modules),
            prompt_modules: cross!(&self.prompt_modules),
            flow_kind: cross!(&self.flow_kind),
            tool_set: cross!(&self.tool_set),
            continuity: cross!(&self.continuity),
            refresh_mode: cross!(&self.refresh_mode),
            purpose: cross!(&self.purpose),
            records: cross!(&self.records),
            effort: cross!(&self.effort),
        })
    }
}
project_crossing!(both; struct old::Permaflow => current::Permaflow {
    typed: [faculty];
    crossed: [
        model, root_option, leave_outs, system_modules, prompt_modules, flow_kind, tool_set,
        continuity, refresh_mode, purpose, records, effort
    ];
});
project_crossing!(both; enum old::Change => current::Change {
    unit: [];
    typed: [Name];
    crossed: [Workspace, Purpose, Kind, Continuity, Effort, Add, Remove, RefreshMode, Model];
    old_only: [];
    cur_only: [];
});
project_crossing!(both; struct old::Amend_Data => current::Amend_Data {
    typed: [faculty, change];
    crossed: [];
});
project_crossing!(both; struct old::AmendAtAddress_Data => current::AmendAtAddress_Data {
    typed: [change];
    crossed: [address];
});
project_crossing!(both; enum old::Removal => current::Removal {
    unit: [];
    typed: [Permaflow];
    crossed: [PermaflowAtAddress, HarnessProfile, Refresh, ContextWarning, Harness];
    old_only: [];
    cur_only: [CodexEndpoint, Domain];
});
project_crossing!(both; enum old::ConfigurationChange => current::ConfigurationChange {
    unit: [];
    typed: [
        Metaflows, PermaflowAtAddress, AmendAtAddress, Rename, NextModel, NextCodexServer,
        Permaflow, Amend
    ];
    crossed: [
        ModelEffort, Models, Thresholds, HandoverPolicies, HandoverArchive, HandoverCount,
        PublicationDeadline, Nexus, SendServers, HarnessFlags, Investigation, DefaultMinutes,
        Heartbeat, ProtectedAddresses, Counters, RequestIdDraws, AnnouncementTries, HarnessHook,
        ContextWarningPolicy, HarnessHookEvents, HarnessProfile, Refresh, SuccessorRecoveryText,
        EndedTurnRetention, Wait, AncestryLimit, DefaultCodexServer, Roles, Domains, Harness,
        PlainSendPriority, ReadinessLines
    ];
    old_only: [];
    cur_only: [TaskReminderText, CodexEndpoint, NextCodexEndpoint, DefaultCodexEndpoint, ModelWithEfforts, ConsumeResetEndpoint];
});
project_crossing!(outputs; struct old::ConfigurationSnapshot => current::ConfigurationSnapshot {
    typed: [configured_metaflows];
    crossed: [
        configured_nexus, configured_models, configured_thresholds, configured_handover_policies,
        configured_handover_archive, configured_handover_count,
        configured_publication_deadline, configured_send_servers, configured_harness_flags,
        configured_investigation, configured_default_minutes, configured_heartbeat,
        configured_protected_addresses, configured_counters, configured_request_id_draws,
        configured_announcement_tries, configured_harness_hook,
        configured_context_warning_policies, configured_harness_hook_events,
        successor_recovery_text, configured_ended_turn_retention, configured_model_efforts,
        configured_waits, configured_ancestry_limit, configured_readiness_lines
    ];
});
project_crossing!(outputs; enum old::ConfigureRefusal => current::ConfigureRefusal {
    unit: [
        StoreRefused, DuplicateEntry, CodexModelsOverlap, RequestIdDrawsRefused,
        AnnouncementTriesRefused, CurriculumUnavailable, EndedTurnRetentionRefused,
        AncestryLimitRefused, ReadinessLinesRefused
    ];
    typed: [UnknownFaculty, NameTaken, NameDiffers, UnknownPermaflow];
    crossed: [
        ContextWarningConfigurationRefused, HandoverConfigurationRefused, TopicRefused,
        MinutesRefused, CountersRefused, UnknownPermaflowAtAddress, UnknownFeature,
        UnknownModule, WaitRefused, EffortModelMismatch, UndeclaredModelRange,
        NameUnregistered, VariantFixed
    ];
    old_only: [];
    cur_only: [];
});
