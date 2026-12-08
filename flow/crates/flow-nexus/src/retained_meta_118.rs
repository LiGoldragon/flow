//! The direct meta entrance for meta 0.118, the meta contract Flow 0.78
//! spoke. Its greeting selects its own reader and writer: meta 0.118 greets
//! with the digest of its own Ethos text alone, and meta 0.119 with its text
//! and the ordinary text it nests, so the two never greet as one.
//!
//! Meta 0.118 is built on the frozen flow-ethos of Flow 0.79
//! (`flow-ethos-before-harness-features`) and on signal-flow 0.81, so each of
//! its types is a different Rust type from the current one, even where the
//! two declare it identically. Its Ethos text is meta 0.119's but for the
//! declarations that name a leave-out, a Codex tool group or a harness, and
//! signal-flow 0.81's is the current one's but for the leave-out, its
//! refusal, and the send acceptance, which named the cursor of its admission
//! where the current one names its delivery id. A payload whose whole type
//! tree is declared identically at both pins crosses by its archive (`cross!`),
//! whatever flow-ethos type it holds, since an archive is the layout of the
//! declaration alone. A payload whose tree holds a changed declaration is
//! projected, field by field and variant by variant, down to the changed
//! type and no further:
//!
//! - a leave-out is a closed enum on the old wire and a feature name now: an
//!   old variant's own name is the feature name, with the `Codex` prefix of
//!   the six Codex leave-outs dropped, as the other retained wires read it;
//!   a current name no old variant is written for has no old spelling, and
//!   the reply that holds it is not written;
//! - `Configure.Harness` and `Remove.Harness` of 0.118 are `HarnessProfile`
//!   now; the Codex tool group a 0.118 peer declares, removes, adds or
//!   removes as an element has no current counterpart, and the request is
//!   refused before any effect, as the `CodexToolGroups` read is;
//! - a current `Harness` declaration and `HarnessDeclarations` have no 0.118
//!   spelling and are not written;
//! - an accepted outcome's cursor is its delivery id, the cursor its
//!   admission always had.
//!
//! The signal-flow 0.81 types the replies reach (the leave-out, its refusal,
//! the launch and delivery types that hold them, and the send acceptance) are
//! projected once, in `ordinary_081::signal_types`, which this entrance and
//! the ordinary 0.81 entrances alike read their replies through.
//!
//! The test `the_meta_0_118_entrance_differs_only_in_the_declared_changes`
//! pins both texts to exactly those declarations, so a later change to
//! either is seen before any payload is misread.

use crate::incumbent_meta::translate_variants;
use crate::retained_ordinary::{
    ProjectsToCurrent, ProjectsToOld, WordsProjectionFailure, project_crossing, project_type,
};
use ::retained_meta_118 as old;
use meta_signal_flow as current;
use rkyv::rancor::Error;

pub(super) trait ReadsMeta118Request {
    fn read_meta_118_request(&self) -> Result<current::Input, String>;
}

impl ReadsMeta118Request for [u8] {
    fn read_meta_118_request(&self) -> Result<current::Input, String> {
        use current::Input as To;
        use old::Input as From;
        let input = rkyv::from_bytes::<From, Error>(self).map_err(|error| error.to_string())?;
        // Configure and Remove hold a leave-out or a harness declaration, so
        // each is projected to its current spelling; a Codex tool group has
        // none, and CodexToolGroups has no current read: all three are
        // refused before any effect. Every other input crosses whole.
        Ok(
            translate_variants!(&input, From => To via to_current in "meta 0.118";
                empty: [
                    Configuration, ReadSendOutcomes, ObserveLegacyArchive, ObserveConfiguration, Hold,
                    Resume, SocketLinkConfiguration, Faculties,
                ];
                typed: [Configure, Remove];
                payload: [
                    InspectModelEffort, ConsumeReset, RegisterFlow, MetaBindExisting, Restart,
                    TypeMessage, Vet, Command, ResolvePeer, ReadEvents, ReadQueueDeliveries, Debug,
                    ResolveQueueDelivery, Inspect, DebugDelivery, Rebind, Withdraw, SetState,
                    CrystallizeNow, Renew, Close, Unlock, Forget, HoldPermaflow,
                    ReleasePermaflow, AbandonQueueDelivery, ReleaseParkedLaunches, ForceAssign,
                    ConfigureSocketLink, Register,
                ];
                absent: [CodexToolGroups];
                renamed: [Deliver => DeliverAtAddress];
            ),
        )
    }
}

pub(super) trait EncodesMeta118Reply {
    fn meta_118_reply(&self) -> Result<Vec<u8>, String>;
}

impl EncodesMeta118Reply for current::Output {
    fn meta_118_reply(&self) -> Result<Vec<u8>, String> {
        use current::Output as From;
        use old::Output as To;
        // A reply that holds a leave-out, a leave-out refusal, a harness
        // declaration or the send acceptance is projected, and fails where
        // the old wire has no word for what it holds; HarnessDeclarations
        // has no 0.118 spelling at all.
        let reply = translate_variants!(self, From => To via to_old in "meta 0.118";
            empty: [
                Vetted, Withdrawn, Unconfigured, Held, Resumed, ReadSendOutcomesRejected,
                InspectRejected,
            ];
            typed: [
                SendOutcomesRead, Configuration, Configured, Removed, ConfigureRefused, Inspected,
                DeliveryDebugged, Refused,
            ];
            payload: [
                ModelEffortInspected, ResetConsumed, FlowRegistered, BoundExisting, Restarted,
                MessageTyped, Commanded, PeerResolved, EventsRead, QueueDeliveriesRead,
                LegacyArchiveObserved, Debugged, QueueDeliveryResolved, Rebound, StateSet, Asked,
                Renewed, Closed, Unlocked, Forgotten, PermaflowHeld, PermaflowReleased,
                QueueDeliveryAbandoned, ParkedLaunchesReleased, ForceAssigned,
                SocketLinkConfigured, SocketLinkConfiguration, Registered, ResetRejected,
                FlowRegistrationRejected, BindExistingRejected, RestartRefused, OrdinaryRefused,
                DeliveryRejected, CommandRejected, PeerResolutionRejected, ReadEventsRejected,
                ReadQueueDeliveriesRejected, ObserveLegacyArchiveRejected,
                ResolveQueueDeliveryRejected, RebindRejected, DebugDeliveryRejected,
                WithdrawRejected, RestartQueued, AbandonQueueDeliveryRejected,
                ParkedLaunchReleaseRejected, ForceAssignRejected, SocketLinkRefused,
                FacultyDirectory,
            ];
            absent: [
                HarnessDeclarations, PermaflowDefinitions, Delivered, DeliveryFacultyUnknown,
                CallerOnlyAdmitted, CallerOnlyRemoved, CallerOnlyRejected,
                DatabaseExported, DatabaseExportRefused, VisitorRegistered,
            ];
            renamed: [DeliveredAtAddress => Delivered];
        );
        rkyv::to_bytes::<Error>(&reply)
            .map(|bytes| bytes.to_vec())
            .map_err(|error| error.to_string())
    }
}

// The types meta 0.118 declares itself whose tree holds a changed
// declaration, down to the leave-out. The Harness of 0.118 is a
// HarnessProfile now, and its CodexToolGroup stands in the slot of the
// current Harness declaration, which is a different type: the old group has
// no current counterpart, and the current declaration none in 0.118.
use retained_flow_ethos_harness_features as frozen;
project_crossing!(both; struct frozen::Address => flow_ethos::Address {
    typed: [];
    crossed: [aspect, topic, model];
});
project_crossing!(both; enum old::ConfigurationChange => current::ConfigurationChange {
    unit: [];
    typed: [Metaflows];
    crossed: [
        ModelEffort, Models, Thresholds, HandoverPolicies, HandoverArchive, HandoverCount,
        PublicationDeadline, Nexus, SendServers, HarnessFlags, Investigation, DefaultMinutes,
        Heartbeat, ProtectedAddresses, Counters, RequestIdDraws, AnnouncementTries, HarnessHook,
        ContextWarningPolicy, HarnessHookEvents, Refresh, SuccessorRecoveryText,
        EndedTurnRetention, Rename, NextModel, NextCodexServer, DefaultCodexServer, Roles,
        Domains, PlainSendPriority
    ];
    old_only: [CodexToolGroup];
    cur_only: [Harness, Permaflow, Amend, Wait, AncestryLimit, ReadinessLines];
    renamed: [Harness => HarnessProfile];
    renamed_typed: [Permaflow => PermaflowAtAddress, Amend => AmendAtAddress];
});
project_crossing!(both; enum old::Removal => current::Removal {
    unit: [];
    typed: [];
    crossed: [Refresh, ContextWarning];
    old_only: [CodexToolGroup];
    cur_only: [Harness, Permaflow];
    renamed: [Harness => HarnessProfile, Permaflow => PermaflowAtAddress];
});
project_crossing!(both; enum old::Element => current::Element {
    unit: [];
    typed: [LeaveOut];
    crossed: [SystemModule, PromptModule];
    old_only: [CodexToolGroup];
    cur_only: [];
});
project_crossing!(both; enum old::Change => current::Change {
    unit: [];
    typed: [Add, Remove];
    crossed: [Workspace, Purpose, Kind, Continuity, Effort, RefreshMode];
    old_only: [];
    cur_only: [Model, Name];
});
project_crossing!(both; struct old::Amend_Data => current::AmendAtAddress_Data {
    typed: [change];
    crossed: [address];
});
project_crossing!(both; struct old::ConfigureMetaflow => current::ConfigureMetaflow {
    typed: [leave_outs];
    crossed: [
        address, role, root_option, system_modules, prompt_modules, flow_kind, tool_set,
        continuity, refresh_mode, purpose, records, effort
    ];
});
project_type!(outputs; newtype old::ConfiguredMetaflows => current::ConfiguredMetaflows);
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
        successor_recovery_text, configured_ended_turn_retention, configured_model_efforts
    ];
});
// Every refusal of this declaration the current Nexus answers has an old
// spelling by name, an unknown feature by the leave-out of its name. The
// three Codex tool group refusals are the old wire's own and are never
// answered.
project_crossing!(outputs; enum old::ConfigureRefusal => current::ConfigureRefusal {
    unit: [
        StoreRefused, DuplicateEntry, CodexModelsOverlap, RequestIdDrawsRefused,
        AnnouncementTriesRefused, CurriculumUnavailable, EndedTurnRetentionRefused
    ];
    typed: [UnknownFeature];
    crossed: [
        ContextWarningConfigurationRefused, HandoverConfigurationRefused, TopicRefused,
        MinutesRefused, CountersRefused, UnknownModule, EffortModelMismatch,
        UndeclaredModelRange, UnknownFaculty, NameTaken, NameUnregistered, NameDiffers,
        VariantFixed
    ];
    old_only: [UnknownCodexToolGroup, CodexToolGroupNamed, CodexToolGroupNotForHarness];
    cur_only: [UnknownPermaflow, WaitRefused, AncestryLimitRefused, ReadinessLinesRefused];
    renamed: [UnknownPermaflow => UnknownPermaflowAtAddress];
});
project_crossing!(outputs; struct old::Inspected_Data => current::Inspected_Data {
    typed: [visible_attempt_vector];
    crossed: [visible_metaflow, binding, lock_vector, restart_record_option, permaflow_hold];
});
project_crossing!(outputs; enum old::VisibleAttempt => current::VisibleAttempt {
    unit: [];
    typed: [Launch];
    crossed: [Queued, Reap, Handover];
    old_only: [];
    cur_only: [];
});
project_crossing!(outputs; struct old::DeliveryDebugged_Data => current::DeliveryDebugged_Data {
    typed: [delivery_snapshot];
    crossed: [receipt, read_by];
});
project_crossing!(outputs; enum old::Refused_Data => current::Refused_Data {
    unit: [];
    typed: [Unrenewed];
    crossed: [
        UnknownFlow, UnknownAddress, Harnessed, Unharnessed, Restarting, CapsuleRefused,
        StoreRefused, PermaflowHeld
    ];
    old_only: [];
    cur_only: [];
});
project_crossing!(outputs; struct old::VisibleSendOutcomeRecord => current::VisibleSendOutcomeRecord {
    typed: [visible_ordinary_send_outcome];
    crossed: [process_option, sent_by, address_option, request_digest];
});
project_crossing!(outputs; enum old::VisibleOrdinarySendOutcome => current::VisibleOrdinarySendOutcome {
    unit: [];
    typed: [Accepted];
    crossed: [Refused, PriorAdmission, Sent, Failed];
    old_only: [];
    cur_only: [];
});
