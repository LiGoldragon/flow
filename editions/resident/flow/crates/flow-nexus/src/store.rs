//! Durable Flow Nexus identity and dispatch state.
//!
//! The ordinary Signal contract remains the public boundary.  This module
//! owns its single `.sema` store and lowers a closed `signal_flow::Input`
//! into its typed, durable records.

use crate::store::current_seat::RecordsCurrentSeats;
use crate::store::delivery::RegistersDeliveryTables;
use crate::store::force_assign::{DescribesAssignmentTable, PlacesForcedSeats};
#[cfg(test)]
use crate::test_faults;
pub(crate) mod address_hold;
pub(crate) mod codex_bindings;
pub(crate) mod codex_endpoint_settings;
pub(crate) mod codex_reset_endpoint;
pub mod codex_server_pin;
pub(crate) mod codex_thread_configuration;
pub(crate) mod responder_authority;
use codex_bindings::PublishesCodexBindings;
use codex_endpoint_settings::{
    DescribesCodexEndpointSettings, ProjectsCodexEndpointSettings, StoredCodexEndpointSetting,
};
use codex_reset_endpoint::{DescribesCodexResetEndpoint, StoredCodexResetEndpoint};
use codex_server_pin::{
    CodexEndpointPin, CodexServerPin, DescribesCodexEndpointPin, DescribesCodexServerPin,
};
use codex_thread_configuration::{CodexThreadConfigurationRow, DescribesCodexThreadConfiguration};
use responder_authority::{
    DescribesResponderAuthority, ResponderAuthority, StagesResponderAuthority,
};
pub(crate) mod attempt_membership;
pub(crate) mod closed_request;
pub mod compaction;
pub mod context;
pub(crate) mod context_warnings;
pub(crate) mod counters;
mod created_pane;
#[cfg(test)]
pub(crate) use created_pane::RecordsCreatedLaunchPane as FixtureRecordsCreatedLaunchPane;
pub(crate) mod caller_only;
pub mod delivery;
pub(crate) mod down;
pub(crate) mod effort_configuration;
pub(crate) mod effort_upgrade;
mod event_upgrade;
pub mod events;
pub(crate) mod handover;
pub(crate) mod handover_configuration;
pub(crate) mod handover_reminders;
pub(crate) mod kept_answer;
pub(crate) mod launch_cleanup;
pub(crate) mod launch_no_pane;
pub(crate) mod launch_reservation_owner;
pub(crate) mod unbegun_launch;
use launch_no_pane::{DescribesLaunchNoPaneTable, MatchesLaunchNoPaneOutcome};
use launch_reservation_owner::{
    DescribesLaunchClaimAttemptTable, DescribesLaunchReservationOwnerTable,
};
use unbegun_launch::{DescribesUnbegunLaunchTable, TracksUnbegunLaunches};
pub(crate) mod leave_out_upgrade;
use effort_configuration::{
    NativeEffort, RegistersModelEffortChoices, RegistersModelEfforts, StoredModelEffort,
    StoredModelEffortChoices,
};
#[cfg(test)]
pub(crate) mod archived_layouts;
pub(crate) mod current_seat;
mod delivery_attempt_upgrade;
pub(crate) mod delivery_cursor_upgrade;
pub(crate) mod delivery_record_key;
pub mod delivery_retirement;
pub(crate) mod feature_name_upgrade;
pub(crate) mod fresh_launch;
pub(crate) mod living_upgrade;
pub(crate) mod logical_delivery;
#[cfg(test)]
mod memory_bytes;
#[cfg(test)]
mod memory_digest;
pub(crate) mod metaflow;
pub(crate) mod metaflow_declaration;
pub mod metaflow_watch;
pub(crate) mod native_absence;
use native_absence::{DescribesNativeAbsenceTable, MatchesNativeAbsenceOutcome};
pub(crate) mod faculties;
#[cfg(test)]
pub(crate) mod faculty_fixture;
pub(crate) mod faculty_struct_upgrade;
pub(crate) mod force_assign;
pub(crate) mod harness_features;
pub(crate) mod nexus_configuration;
pub(crate) mod opened_thread;
pub(crate) mod ordered_replacement;
pub(crate) mod overriding;
pub(crate) mod pending_handover;
pub(crate) mod pending_reap;
pub(crate) mod plain_send_priority;
pub(crate) mod queue_delivery;
pub(crate) mod readdress;
pub(crate) mod reap_upgrade;
pub mod recipient_retries;
pub(crate) mod recovery_upgrade;
pub(crate) mod refresh_caller_upgrade;
pub(crate) mod refusal_shape_upgrade;
pub(crate) mod registration;
pub(crate) mod registration_role_upgrade;
pub mod reminder;
pub(crate) mod repair;
pub(crate) mod socket_links;
use socket_links::DescribesSocketLinkSettings;
pub(crate) mod harness_reset;
pub(crate) mod scheduled_reminder;
pub(crate) mod send_call;
pub(crate) mod send_outcome;
pub(crate) mod send_server;
pub(crate) mod sent;
mod startup_validation;
pub(crate) use startup_validation::ChecksStartup;
pub(crate) mod writer_version;
use writer_version::{
    CURRENT_STATE, NamesMatrixFormat, OLD_STATE, StampsWrites, VersionsState, WritingEngine,
};
mod running_tables;
mod staged_open;
pub mod switch;
pub use running_tables::RegistersStoreTables;
use switch::{
    DescribesCustodyRecord, FinishesRunningTables, MatrixFile, OpenInitialization, OpenedMatrix,
    PinsMatrixFile, ReadsSwitchRecords, RunningOpen, RunningTables, SwitchRecord,
};
pub(crate) mod successor;
pub(crate) mod successor_upgrade;
pub(crate) mod transitions;
pub(crate) mod turn_end;
pub(crate) mod undecodable_frame;
pub(crate) use crate::generated::memory::{
    BaselineAwake, BaselineQueue, BaselineSent, BaselineWorking, BaselineWorkingComplete, BootId,
    FlowHerdrRouteRecord, FlowRecord, Generation, HostId, LatestAwake, LatestQueue, LatestSent,
    LatestWorking, LatestWorkingComplete, NativeOwnerProof, NativeOwnerProofRecord, NextCodex,
    RuntimeConfiguration, StableCodex, StoredHeartbeatStanding, StoredLaunchOutcome,
    StoredMetaflowProcess,
};
pub(crate) use crate::generated::memory::{
    FlowStoreConfiguration, FlowStoreState, NextFlowNumber, StoredLaunchAttempt,
    StoredMetaAncestryConfiguration, StoredMetaDefaultMinutesConfiguration,
    StoredMetaHarnessFlagsConfiguration, StoredMetaHarnessHookConfiguration,
    StoredMetaHeartbeatConfiguration, StoredMetaInvestigationConfiguration,
    StoredMetaModelConfiguration, StoredMetaProtectedAddressConfiguration,
    StoredMetaReadinessConfiguration, StoredMetaRequestPolicyConfiguration,
    StoredMetaTaskReminderConfiguration, StoredMetaThresholdConfiguration,
    StoredMetaTurnRetentionConfiguration, StoredMetaWaitConfiguration, StoredMetaflow,
    StoredMetaflowLock, StoredRole,
};
use address_hold::HoldsLaunchAddress;
use context_warnings::{
    ConfiguresContextWarnings, ContextWarningConfigurationTables, DescribesWarningRecord,
    HookConfigurationOrigin, ProjectsWarningPolicy, RegistersContextWarningConfiguration,
};
use created_pane::StoredLaunchPane;
pub use created_pane::{ReadsCreatedLaunchPane, RecordsCreatedLaunchPane};
use flow_ethos::State as MetaflowState;
pub(crate) use logical_delivery::RecordsLogicalDeliveries;
use logical_delivery::{DeclaresLogicalDeliveryTables, LogicalDeliveryTables};
use metaflow::{TakesLaunchAddress, WritesTakenAddress};
use nexus_configuration::{DescribesNexusConfigurationTable, StoredMetaNexusConfiguration};
use queue_delivery::{AccountsQueueDelivery, QueueDeliveryPhase};
use queue_delivery::{DeclaresQueueDeliveryTables, QueueDeliveryTables};
use send_outcome::{DeclaresSendOutcomeTables, SendOutcomeTables};
use staged_open::{StagedOpen, StagesOpen};

use crate::model::RunsModel;
use delivery::{DeliveryConfiguration, DeliveryTables, RecordsDeliveries};
use std::{
    fs,
    os::unix::fs::MetadataExt,
    path::Path,
    sync::{Arc, Condvar, Mutex},
};

use flow_ethos::Metaflow;
use meta_signal_flow::{
    ConfigurationChange, ConfigurationSnapshot, ConfigureCounters, ConfigureHarnessFlags,
    ConfigureMetaflow, ConfigureModel, ConfigureNexus, ConfigureSendServer, ConfigureThreshold,
    CountersRefusal, HeartbeatConfig,
};
use sema_engine::{
    Assertion, Engine, EngineOpen, EngineRecord, FamilyName, KeyedMutation, MemoryDefinition,
    MemoryVersion, QueryPlan, RecordKey, Retraction, SchemaHash, SchemaVersion, TableDescriptor,
    TableName, TableReference, TableRegistration,
};
#[cfg(test)]
use signal_flow::Request;
use signal_flow::{
    Address, Aspect, CallerIdentity, CallerResolutionRejection, ComposedLaunch, EndpointSelection,
    FlowLifecycle, FlowNode, HarnessKind, HerdrRouteSelection, Input, LaunchAttempt,
    LaunchAttemptPhase, LaunchAttemptReservation, LaunchProfile, Launched, LeaveOut, Lock, Model,
    NativeLaunchBinding, NativeLaunchIntent, Origin, Output, Process, PromptDeliveryIntent,
    PromptDeliveryResult, RecipientResolutionRejection, RegistrationAcknowledgement,
    ReplaceRejection, Replaced, RouteReadiness, StartRejection,
};

const FLOW_TABLE_NAME: TableName = TableName::new("flow_nexus_flows");
const FLOW_NATIVE_OWNER_PROOF_TABLE_NAME: TableName =
    TableName::new("flow_nexus_native_owner_proofs");
const FLOW_STATE_TABLE_NAME: TableName = TableName::new("flow_nexus_state");
const FLOW_CONFIGURATION_TABLE_NAME: TableName = TableName::new("flow_nexus_configuration");
const FLOW_HERDR_ROUTE_TABLE_NAME: TableName = TableName::new("flow_nexus_herdr_routes");
const FLOW_LAUNCH_PANE_TABLE_NAME: TableName = TableName::new("flow_nexus_launch_panes");
const FLOW_LAUNCH_ATTEMPT_TABLE_NAME: TableName = TableName::new("flow_nexus_launch_attempts");
const FLOW_RUNTIME_CONFIGURATION_TABLE_NAME: TableName =
    TableName::new("flow_nexus_runtime_configuration");
const FLOW_LAUNCH_OUTCOME_TABLE_NAME: TableName = TableName::new("flow_nexus_launch_outcomes");
const FLOW_REPLACEMENT_TABLE_NAME: TableName = TableName::new("flow_nexus_replacements");
const FLOW_ROLE_TABLE_NAME: TableName = TableName::new("flow_nexus_roles");
const METAFLOW_TABLE_NAME: TableName = TableName::new("flow_nexus_metaflows");
const METAFLOW_PROCESS_TABLE_NAME: TableName = TableName::new("flow_nexus_metaflow_processes");
const METAFLOW_LOCK_TABLE_NAME: TableName = TableName::new("flow_nexus_metaflow_locks");
const META_NEXUS_CONFIGURATION_TABLE_NAME: TableName =
    TableName::new("flow_nexus_meta_nexus_configuration");
const META_MODEL_CONFIGURATION_TABLE_NAME: TableName =
    TableName::new("flow_nexus_meta_model_configuration");
const META_THRESHOLD_CONFIGURATION_TABLE_NAME: TableName =
    TableName::new("flow_nexus_meta_model_threshold_configuration");
const META_THRESHOLD_CONFIGURATION_FAMILY: &str = "flow-nexus-meta-model-threshold-configuration";
const META_THRESHOLD_CONFIGURATION_SCHEMA: &str =
    "flow-nexus-meta-model-threshold-configuration-v1";
const INVESTIGATION_CONFIGURATION_KEY: &str = "investigation";
const META_INVESTIGATION_CONFIGURATION_TABLE_NAME: TableName =
    TableName::new("flow_nexus_meta_investigation_configuration");
const META_INVESTIGATION_CONFIGURATION_FAMILY: &str = "flow-nexus-meta-investigation-configuration";
const META_INVESTIGATION_CONFIGURATION_SCHEMA: &str =
    "flow-nexus-meta-investigation-configuration-v2";
const META_DEFAULT_MINUTES_CONFIGURATION_TABLE_NAME: TableName =
    TableName::new("flow_nexus_meta_default_minutes_configuration");
const META_DEFAULT_MINUTES_CONFIGURATION_FAMILY: &str =
    "flow-nexus-meta-default-minutes-configuration";
const META_DEFAULT_MINUTES_CONFIGURATION_SCHEMA: &str =
    "flow-nexus-meta-default-minutes-configuration-v1";
const META_REQUEST_POLICY_CONFIGURATION_TABLE_NAME: TableName =
    TableName::new("flow_nexus_meta_request_policy_configuration");
const META_REQUEST_POLICY_CONFIGURATION_FAMILY: &str =
    "flow-nexus-meta-request-policy-configuration";
const META_REQUEST_POLICY_CONFIGURATION_SCHEMA: &str =
    "flow-nexus-meta-request-policy-configuration-v1";
pub(crate) const SEEDED_REQUEST_ID_DRAWS: i64 = 64;
pub(crate) const SEEDED_ANNOUNCEMENT_TRIES: i64 = 3;
const META_HARNESS_FLAGS_CONFIGURATION_TABLE_NAME: TableName =
    TableName::new("flow_nexus_meta_harness_flags_configuration");
const META_HARNESS_FLAGS_CONFIGURATION_FAMILY: &str = "flow-nexus-meta-harness-flags-configuration";
const META_HARNESS_FLAGS_CONFIGURATION_SCHEMA: &str =
    "flow-nexus-meta-harness-flags-configuration-v2";
const META_HEARTBEAT_CONFIGURATION_TABLE_NAME: TableName =
    TableName::new("flow_nexus_meta_heartbeat_configuration");
const META_HEARTBEAT_CONFIGURATION_FAMILY: &str = "flow-nexus-meta-heartbeat-configuration";
const META_HEARTBEAT_CONFIGURATION_SCHEMA: &str = "flow-nexus-meta-heartbeat-configuration-v2";
const META_PROTECTED_ADDRESS_CONFIGURATION_TABLE_NAME: TableName =
    TableName::new("flow_nexus_meta_protected_address_configuration");
const META_PROTECTED_ADDRESS_CONFIGURATION_FAMILY: &str =
    "flow-nexus-meta-protected-address-configuration";
const META_PROTECTED_ADDRESS_CONFIGURATION_SCHEMA: &str =
    "flow-nexus-meta-protected-address-configuration-v1";
/// The families 0.53.1 added. A store 0.53.0 wrote holds every other
/// family and none of these; it is opened, and each is registered empty.
const ADDED_IN_0531: &[&str] = &["flow_nexus_meta_protected_address_configuration"];
const OPTIONAL_HANDOVER_TABLE: &str = "flow_nexus_meta_handover_configuration";
const OPTIONAL_HANDOVER_RUNTIME_TABLE: &str = "flow_nexus_handovers";
const OPTIONAL_HANDOVER_REMINDER_TABLE: &str = "flow_nexus_handover_reminders";
/// Added in 0.53.3; a 0.53.2 store has no ordered replacements.
const OPTIONAL_ORDERED_REPLACEMENT_TABLE: &str = "flow_nexus_ordered_replacements";
/// Added in 0.53.3; a 0.53.2 store has recorded no undecodable frame.
const OPTIONAL_UNDECODABLE_FRAME_TABLE: &str = "flow_nexus_undecodable_frames";
/// Added in 0.53.3; a 0.53.2 store has recorded no turn end.
const OPTIONAL_TURN_END_TABLE: &str = "flow_nexus_turn_ends";
/// Added in 0.54.3; an earlier store keeps no answer and holds no reminder.
const OPTIONAL_KEPT_ANSWER_TABLE: &str = "flow_nexus_kept_answers";
const OPTIONAL_SCHEDULED_REMINDER_TABLE: &str = "flow_nexus_scheduled_reminders";
/// Added in 0.54.7, with the launch-outcome family's v10; a 0.54.6 store
/// owes no reap and no handover as a row.
const OPTIONAL_PENDING_REAP_TABLE: &str = "flow_nexus_pending_reaps";
const OPTIONAL_PENDING_HANDOVER_TABLE: &str = "flow_nexus_pending_handovers";
/// Added in 0.53.3; a 0.53.2 store names no harness hook.
const OPTIONAL_HARNESS_HOOK_TABLE: &str = "flow_nexus_meta_harness_hook_configuration";
const META_HARNESS_HOOK_CONFIGURATION_TABLE_NAME: TableName =
    TableName::new("flow_nexus_meta_harness_hook_configuration");
const META_HARNESS_HOOK_CONFIGURATION_FAMILY: &str = "flow-nexus-meta-harness-hook-configuration";
const META_HARNESS_HOOK_CONFIGURATION_SCHEMA: &str =
    "flow-nexus-meta-harness-hook-configuration-v1";
/// Added with meta-signal-flow 83: a store written before it declares no
/// ended-turn retention, and holds the seed.
const OPTIONAL_TURN_RETENTION_TABLE: &str = "flow_nexus_meta_turn_retention_configuration";
/// Added in 0.57.0 with the override panel: a store written before holds no
/// flow's transitions and no switch, and is opened with each registered
/// empty.
const OPTIONAL_FLOW_TRANSITIONS_TABLE: &str = overriding::TRANSITIONS_TABLE;
const OPTIONAL_HOLD_TABLE: &str = overriding::HOLD_TABLE;
const OPTIONAL_PERMAFLOW_HOLD_TABLE: &str = overriding::PERMAFLOW_HOLD_TABLE;
const OPTIONAL_DRY_SEAT_TABLE: &str = logical_delivery::DRY_SEAT_TABLE;
const OPTIONAL_LAUNCH_START_PERMIT_TABLE: &str = overriding::LAUNCH_START_PERMIT_TABLE;
const OPTIONAL_HELD_LAUNCH_TABLE: &str = overriding::HELD_LAUNCH_TABLE;
/// Added in 0.60.0 with CloseRequest: a store written before holds no
/// closed request, and is opened with the family registered empty.
const OPTIONAL_CLOSED_REQUEST_TABLE: &str = closed_request::CLOSED_REQUEST_TABLE;
/// Added in 0.60.3: a store written before holds attempts and no
/// membership; its memberships are built at its first open.
const OPTIONAL_ATTEMPT_MEMBERSHIP_TABLE: &str = attempt_membership::ATTEMPT_MEMBERSHIP_TABLE;
const OPTIONAL_ATTEMPT_MEMBERSHIP_BUILT_TABLE: &str =
    attempt_membership::ATTEMPT_MEMBERSHIP_BUILT_TABLE;
const META_TURN_RETENTION_CONFIGURATION_TABLE_NAME: TableName =
    TableName::new("flow_nexus_meta_turn_retention_configuration");
const META_TURN_RETENTION_CONFIGURATION_FAMILY: &str =
    "flow-nexus-meta-turn-retention-configuration";
const META_TURN_RETENTION_CONFIGURATION_SCHEMA: &str =
    "flow-nexus-meta-turn-retention-configuration-v1";
/// The ended Codex turn ids one thread's turn ledger keeps until Configure
/// declares otherwise.
pub(crate) const SEEDED_ENDED_TURN_RETENTION: i64 = 64;
/// Added in 0.94.0: a store written before declares no launch wait and no
/// ancestry limit, and is opened with each family registered and seeded.
const OPTIONAL_WAIT_TABLE: &str = "flow_nexus_meta_wait_configuration";
const OPTIONAL_ANCESTRY_TABLE: &str = "flow_nexus_meta_ancestry_configuration";
const META_WAIT_CONFIGURATION_TABLE_NAME: TableName =
    TableName::new("flow_nexus_meta_wait_configuration");
const META_WAIT_CONFIGURATION_FAMILY: &str = "flow-nexus-meta-wait-configuration";
const META_WAIT_CONFIGURATION_SCHEMA: &str = "flow-nexus-meta-wait-configuration-v1";
const META_ANCESTRY_CONFIGURATION_TABLE_NAME: TableName =
    TableName::new("flow_nexus_meta_ancestry_configuration");
const META_ANCESTRY_CONFIGURATION_FAMILY: &str = "flow-nexus-meta-ancestry-configuration";
const META_ANCESTRY_CONFIGURATION_SCHEMA: &str = "flow-nexus-meta-ancestry-configuration-v1";
/// The milliseconds a Memory is seeded to wait for Herdr to start a harness
/// in its pane, and for a launch pane's shell to print its readiness marker.
pub(crate) const SEEDED_AGENT_START_WAIT: i64 = 30_000;
pub(crate) const SEEDED_PANE_READY_WAIT: i64 = 5_000;
/// The ancestors of a calling process a Memory is seeded to read.
pub(crate) const SEEDED_ANCESTRY_LIMIT: i64 = 64;
/// Added in 0.95.0: a store written before declares no wait for the six steps
/// after the first two and no readiness line window, and is opened with each
/// seeded; the wait family and its table are those of 0.94.
const OPTIONAL_READINESS_TABLE: &str = "flow_nexus_meta_readiness_configuration";
const META_READINESS_CONFIGURATION_TABLE_NAME: TableName =
    TableName::new("flow_nexus_meta_readiness_configuration");
const META_READINESS_CONFIGURATION_FAMILY: &str = "flow-nexus-meta-readiness-configuration";
const META_READINESS_CONFIGURATION_SCHEMA: &str = "flow-nexus-meta-readiness-configuration-v1";
/// The milliseconds a Memory is seeded to wait for Herdr to answer one socket
/// request, for one exchange on the Curriculum socket, for a launch's title,
/// for Herdr's agent wait, for a seat's word of a submission and for a
/// composer to show keys.
pub(crate) const SEEDED_HERDR_REPLY_WAIT: i64 = 30_000;
pub(crate) const SEEDED_CURRICULUM_EXCHANGE_WAIT: i64 = 30_000;
pub(crate) const SEEDED_PANE_TITLE_WAIT: i64 = 10_000;
pub(crate) const SEEDED_AGENT_REST_WAIT: i64 = 30_000;
pub(crate) const SEEDED_PROMPT_SUBMISSION_WAIT: i64 = 5_000;
pub(crate) const SEEDED_PANE_RENDER_WAIT: i64 = 1_000;
/// The recent lines of a launch pane a Memory is seeded to read for its
/// readiness marker.
pub(crate) const SEEDED_READINESS_LINES: i64 = 50;
/// Added in 0.97.0: a store written before declares no text for the reminder
/// of a Task left with no Done, and is opened with the seed; the text is
/// `reminder::SeedsTaskReminderText`'s.
const OPTIONAL_TASK_REMINDER_TABLE: &str = "flow_nexus_meta_task_reminder_configuration";
const META_TASK_REMINDER_CONFIGURATION_TABLE_NAME: TableName =
    TableName::new("flow_nexus_meta_task_reminder_configuration");
const META_TASK_REMINDER_CONFIGURATION_FAMILY: &str = "flow-nexus-meta-task-reminder-configuration";
const META_TASK_REMINDER_CONFIGURATION_SCHEMA: &str =
    "flow-nexus-meta-task-reminder-configuration-v1";
const OPTIONAL_REQUEST_ID_TABLE: &str = "flow_nexus_request_ids";
const OPTIONAL_STORE_IDENTITY_TABLE: &str = "flow_nexus_store_identity";
const OPTIONAL_DELIVER_CALL_TABLE: &str = "flow_nexus_deliver_calls";
const OPTIONAL_REQUEST_POLICY_TABLE: &str = "flow_nexus_meta_request_policy_configuration";
const HEARTBEAT_STANDING_TABLE_NAME: TableName = TableName::new("flow_nexus_heartbeat_standings");
const HEARTBEAT_STANDING_FAMILY: &str = "flow-nexus-heartbeat-standing";
const HEARTBEAT_STANDING_SCHEMA: &str = "flow-nexus-heartbeat-standing-v2";
/// The default Minutes a new Memory holds until Configure declares one:
/// the Minutes Flow gives a request that carries none of its own.
pub(crate) const SEEDED_DEFAULT_MINUTES: i64 = 30;
/// The leave-out family 0.55.0 retires: a store 0.54.7 wrote holds it, and
/// after its upgrade still holds it, empty and read by nothing; a new store
/// never has it.
const RETIRED_LEAVE_OUT_TABLE: &str = "flow_nexus_meta_leave_out_configuration";
/// The tables a configuration-only store holds, all of them.
const CONFIGURATION_ONLY_TABLES: &[&str] = &[
    "flow_nexus_state",
    "flow_nexus_configuration",
    "flow_nexus_runtime_configuration",
    "flow_nexus_delivery_configuration",
    "flow_nexus_meta_nexus_configuration",
    "flow_nexus_meta_model_configuration",
    "flow_nexus_meta_send_server_configuration",
    "flow_nexus_meta_model_threshold_configuration",
    "flow_nexus_meta_investigation_configuration",
    "flow_nexus_meta_default_minutes_configuration",
    "flow_nexus_meta_harness_flags_configuration",
    "flow_nexus_meta_heartbeat_configuration",
    "flow_nexus_meta_metaflow_configuration",
    "flow_nexus_meta_protected_address_configuration",
    "flow_nexus_meta_handover_configuration",
    OPTIONAL_HARNESS_HOOK_TABLE,
    socket_links::TABLE,
    faculties::TABLE,
    faculties::SETTINGS_TABLE,
    harness_features::TABLE,
    plain_send_priority::TABLE,
    OPTIONAL_TURN_RETENTION_TABLE,
    OPTIONAL_WAIT_TABLE,
    OPTIONAL_ANCESTRY_TABLE,
    OPTIONAL_READINESS_TABLE,
    OPTIONAL_TASK_REMINDER_TABLE,
    codex_endpoint_settings::TABLE,
    effort_configuration::CHOICES_TABLE,
    codex_reset_endpoint::TABLE,
];
/// The tables a running store holds, all of them.
const RUNNING_TABLES: &[&str] = &[
    switch::TABLE,
    "flow_nexus_flows",
    "flow_nexus_state",
    "flow_nexus_metaflows",
    "flow_nexus_metaflow_processes",
    "flow_nexus_metaflow_locks",
    "flow_nexus_configuration",
    "flow_nexus_runtime_configuration",
    "flow_nexus_herdr_routes",
    "flow_nexus_launch_attempts",
    "flow_nexus_launch_panes",
    "flow_nexus_launch_outcomes",
    "flow_nexus_replacements",
    "flow_nexus_roles",
    "flow_nexus_deliveries",
    "flow_nexus_pane_leases",
    "flow_nexus_delivery_configuration",
    "flow_nexus_meta_nexus_configuration",
    "flow_nexus_meta_model_configuration",
    "flow_nexus_flow_events",
    "flow_nexus_native_owner_proofs",
    responder_authority::TABLE,
    codex_server_pin::TABLE,
    codex_server_pin::ENDPOINT_PIN_TABLE,
    codex_thread_configuration::TABLE,
    "flow_nexus_flow_context_sizes",
    "flow_nexus_address_holds",
    "flow_nexus_launch_opened_threads",
    "flow_nexus_send_calls",
    "flow_nexus_launch_cleanups",
    "flow_nexus_meta_send_server_configuration",
    "flow_nexus_queue_delivery_counter",
    "flow_nexus_queue_delivery_requests",
    "flow_nexus_queue_delivery_attempts",
    "flow_nexus_meta_metaflow_configuration",
    "flow_nexus_meta_model_threshold_configuration",
    "flow_nexus_meta_investigation_configuration",
    "flow_nexus_meta_default_minutes_configuration",
    "flow_nexus_meta_harness_flags_configuration",
    "flow_nexus_meta_heartbeat_configuration",
    "flow_nexus_compactions",
    "flow_nexus_reminders",
    "flow_nexus_successor_intents",
    "flow_nexus_send_outcome_counter",
    "flow_nexus_send_outcomes",
    "flow_nexus_logical_delivery_counter",
    "flow_nexus_logical_delivery_current",
    "flow_nexus_logical_delivery_events",
    "flow_nexus_simplified_reply_bindings",
    "flow_nexus_logical_delivery_purposes",
    "flow_nexus_heartbeat_standings",
    "flow_nexus_restarts",
    "flow_nexus_seat_births",
    "flow_nexus_meta_protected_address_configuration",
    "flow_nexus_meta_handover_configuration",
    "flow_nexus_handovers",
    OPTIONAL_HANDOVER_REMINDER_TABLE,
    OPTIONAL_ORDERED_REPLACEMENT_TABLE,
    OPTIONAL_UNDECODABLE_FRAME_TABLE,
    OPTIONAL_TURN_END_TABLE,
    OPTIONAL_HARNESS_HOOK_TABLE,
    socket_links::TABLE,
    faculties::TABLE,
    faculties::SETTINGS_TABLE,
    harness_features::TABLE,
    plain_send_priority::TABLE,
    OPTIONAL_KEPT_ANSWER_TABLE,
    caller_only::REGISTRATION_TABLE,
    unregistration::TABLE,
    caller_only::RETURN_TABLE,
    OPTIONAL_SCHEDULED_REMINDER_TABLE,
    OPTIONAL_PENDING_REAP_TABLE,
    OPTIONAL_PENDING_HANDOVER_TABLE,
    OPTIONAL_TURN_RETENTION_TABLE,
    OPTIONAL_WAIT_TABLE,
    OPTIONAL_ANCESTRY_TABLE,
    OPTIONAL_READINESS_TABLE,
    OPTIONAL_TASK_REMINDER_TABLE,
    codex_endpoint_settings::TABLE,
    effort_configuration::CHOICES_TABLE,
    codex_reset_endpoint::TABLE,
    current_seat::TABLE,
    force_assign::TABLE,
    force_assign::REVOKED_TABLE,
    fresh_launch::TABLE,
    harness_features::PIN_TABLE,
    down::TABLE,
    down::IMPLICIT_START_TABLE,
    down::EXACT_RECOVERY_TABLE,
    native_absence::TABLE,
    launch_no_pane::TABLE,
    launch_reservation_owner::TABLE,
    launch_reservation_owner::CLAIM_TABLE,
    unbegun_launch::TABLE,
    OPTIONAL_FLOW_TRANSITIONS_TABLE,
    OPTIONAL_HOLD_TABLE,
    OPTIONAL_PERMAFLOW_HOLD_TABLE,
    OPTIONAL_HELD_LAUNCH_TABLE,
    OPTIONAL_LAUNCH_START_PERMIT_TABLE,
    OPTIONAL_DRY_SEAT_TABLE,
    OPTIONAL_CLOSED_REQUEST_TABLE,
    OPTIONAL_ATTEMPT_MEMBERSHIP_TABLE,
    OPTIONAL_ATTEMPT_MEMBERSHIP_BUILT_TABLE,
];
// These are this Flow source's authored Memory version candidates. They are
// separate from the generic Sema layout version: the registered state-family
// identity and its identity record must both match before a path is resumed.
// Flow Memory v3 begins with 0.52.0, which opens no earlier store.
// HarnessReset (0.53.0) adds one family, HarnessResetRecord; 0.53.0 also opens no earlier store.
pub(crate) const FLOW_SCHEMA_VERSION: u32 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FlowMemoryEra {
    Current,
    RequestIdPredecessor,
}
const FLOW_MEMORY_SCHEMA_VERSION: u64 = 3;
pub(crate) const STATE_KEY: &str = "identity";
const CONFIGURATION_KEY: &str = "configured";
const RUNTIME_CONFIGURATION_KEY: &str = "runtime";

const SEMA_META_TABLE: redb::TableDefinition<&str, u64> = redb::TableDefinition::new("__sema_meta");
pub(crate) const SEMA_CATALOG_TABLE: redb::TableDefinition<&str, &[u8]> =
    redb::TableDefinition::new("__sema_engine_catalog");
const SEMA_ENGINE_COUNTERS_TABLE: redb::TableDefinition<&str, &[u8]> =
    redb::TableDefinition::new("__sema_engine_counters");
const FLOW_STATE_RAW_TABLE: redb::TableDefinition<String, &[u8]> =
    redb::TableDefinition::new("flow_nexus_state");
const SEMA_SCHEMA_VERSION_KEY: &str = "schema_version";
const SEMA_ENGINE_STORAGE_LAYOUT_KEY: &str = "engine_storage_layout";
// This authored Memory candidate is pinned to sema-engine 9884905, whose
// Engine storage layout is 7. A later Engine layout needs an explicit Memory
// compatibility decision; Engine::open must not silently refold an occupant.
const FLOW_ENGINE_STORAGE_LAYOUT: u64 = 7;

/// Internal runtime view used by existing Flow launch adapters. The public
/// meta contract stores and returns `ConfigurationSnapshot` instead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Configuration {
    pub ordinary_socket_path: String,
    pub meta_socket_path: String,
    pub source_root: String,
    pub stable_codex: meta_signal_flow::CodexEndpoint,
    pub next_codex: meta_signal_flow::CodexEndpoint,
    pub harness_profile_vector: Vec<meta_signal_flow::HarnessProfile>,
    pub meta_aspects: Vec<Aspect>,
    pub message_nexus_path: String,
}

pub use flow_defaults::{DefaultConfiguration, LaysOutDefaults, ReadsAnchors};

/// The configuration a new store is seeded with, read off the default
/// layout: every path is anchored on the user's home or runtime directory,
/// and nothing names a particular user.
pub trait SeedsConfiguration {
    fn configuration(&self) -> Configuration;
    fn socket_configuration(&self) -> FlowStoreConfiguration;
    fn runtime_configuration(&self) -> RuntimeConfiguration;
    fn delivery_configuration(&self) -> DeliveryConfiguration;
}

impl SeedsConfiguration for DefaultConfiguration {
    fn configuration(&self) -> Configuration {
        self.socket_configuration().with_runtime(
            &SeedsConfiguration::runtime_configuration(self),
            &self.delivery_configuration(),
        )
    }

    fn socket_configuration(&self) -> FlowStoreConfiguration {
        FlowStoreConfiguration {
            ordinary_socket_path: signal_flow::OrdinarySocketPath(
                self.ordinary_socket_path().to_string_lossy().into_owned(),
            ),
            meta_socket_path: signal_flow::MetaSocketPath(
                self.meta_socket_path().to_string_lossy().into_owned(),
            ),
        }
    }

    fn runtime_configuration(&self) -> RuntimeConfiguration {
        RuntimeConfiguration {
            source_root: flow_ethos::SourceRoot(self.source_root().to_string_lossy().into_owned()),
            stable_codex: StableCodex(self.stable_codex().codex_endpoint()),
            next_codex: NextCodex(self.next_codex().codex_endpoint()),
        }
    }

    /// Psyche seats deploy and manage flows, so they alone among flows
    /// reach the meta socket by default. No Message Nexus executable is
    /// admitted by path until one is configured.
    fn delivery_configuration(&self) -> DeliveryConfiguration {
        use delivery::DefaultsHarnessProfile;
        DeliveryConfiguration {
            harness_profile_vector: vec![
                HarnessKind::Claude.default_profile(),
                HarnessKind::Codex.default_profile(),
            ],
            meta_aspects: flow_ethos::MetaAspects(vec![Aspect::Psyche]),
            message_nexus_path_option: None,
        }
    }
}

/// A default Codex endpoint as the contract's CodexEndpoint.
trait NamesDefaultCodexEndpoint {
    fn codex_endpoint(self) -> flow_ethos::CodexEndpoint;
}

impl NamesDefaultCodexEndpoint for flow_defaults::DefaultCodexEndpoint {
    fn codex_endpoint(self) -> flow_ethos::CodexEndpoint {
        flow_ethos::CodexEndpoint {
            client_path: flow_ethos::ClientPath(self.client_path),
            home: flow_ethos::Home(self.home),
            control_socket_path: flow_ethos::ControlSocketPath(self.socket),
            model_name_vector: self
                .model_names
                .into_iter()
                .map(flow_ethos::ModelName)
                .collect(),
        }
    }
}

impl From<&Configuration> for RuntimeConfiguration {
    fn from(configuration: &Configuration) -> Self {
        Self {
            source_root: flow_ethos::SourceRoot(configuration.source_root.clone()),
            stable_codex: StableCodex(configuration.stable_codex.clone()),
            next_codex: NextCodex(configuration.next_codex.clone()),
        }
    }
}

impl From<&ConfigureNexus> for RuntimeConfiguration {
    fn from(configuration: &ConfigureNexus) -> Self {
        Self {
            source_root: configuration.source_root.clone(),
            stable_codex: StableCodex(configuration.first_codex_endpoint.clone()),
            next_codex: NextCodex(configuration.second_codex_endpoint.clone()),
        }
    }
}

impl EngineRecord for RuntimeConfiguration {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(RUNTIME_CONFIGURATION_KEY)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct NativeOwnerEnvironment {
    pub(crate) host_id: String,
    pub(crate) boot_id: String,
}

trait ReadsNativeOwnerEnvironment: Send + Sync {
    fn native_owner_environment(&self) -> Option<NativeOwnerEnvironment>;
}

/// The host and boot the running system reports.
struct SystemNativeOwnerEnvironment;

/// A fixed host and boot, for a store a test opens away from the system's.
#[cfg(test)]
struct FixedNativeOwnerEnvironment(NativeOwnerEnvironment);

#[cfg(test)]
impl ReadsNativeOwnerEnvironment for FixedNativeOwnerEnvironment {
    fn native_owner_environment(&self) -> Option<NativeOwnerEnvironment> {
        Some(self.0.clone())
    }
}

trait ReadsSystemNativeOwnerEnvironment {
    fn system() -> Option<NativeOwnerEnvironment>;
}

impl ReadsNativeOwnerEnvironment for SystemNativeOwnerEnvironment {
    fn native_owner_environment(&self) -> Option<NativeOwnerEnvironment> {
        NativeOwnerEnvironment::system()
    }
}

impl ReadsSystemNativeOwnerEnvironment for NativeOwnerEnvironment {
    fn system() -> Option<NativeOwnerEnvironment> {
        Some(Self {
            host_id: fs::read_to_string("/etc/machine-id")
                .ok()?
                .trim()
                .to_owned(),
            boot_id: fs::read_to_string("/proc/sys/kernel/random/boot_id")
                .ok()?
                .trim()
                .to_owned(),
        })
        .filter(|environment| !environment.host_id.is_empty() && !environment.boot_id.is_empty())
    }
}

impl EngineRecord for NativeOwnerProofRecord {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.flow_id.0.clone())
    }
}

impl MemoryDefinition for NativeOwnerProofRecord {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label("flow-nexus-native-owner-proof-v1")
    }
}

trait DescribesNativeOwnerProofTable {
    fn descriptor() -> TableDescriptor<NativeOwnerProofRecord>;
}

impl DescribesNativeOwnerProofTable for NativeOwnerProofRecord {
    fn descriptor() -> TableDescriptor<NativeOwnerProofRecord> {
        TableDescriptor::new(
            FLOW_NATIVE_OWNER_PROOF_TABLE_NAME,
            FamilyName::new("flow-nexus-native-owner-proof"),
            NativeOwnerProofRecord::schema_hash(),
        )
    }
}

trait DerivesNativeOwnerProof {
    fn from_binding(
        binding: &meta_signal_flow::FlowBinding,
        environment: &NativeOwnerEnvironment,
    ) -> Option<Self>
    where
        Self: Sized;
    fn current_process_state(
        &self,
        environment: Option<&NativeOwnerEnvironment>,
    ) -> NativeOwnerState;
}

impl DerivesNativeOwnerProof for NativeOwnerProof {
    fn from_binding(
        binding: &meta_signal_flow::FlowBinding,
        environment: &NativeOwnerEnvironment,
    ) -> Option<Self> {
        (!environment.host_id.is_empty() && !environment.boot_id.is_empty()).then(|| Self {
            process_id: binding.process_identity.process_id,
            process_user_id: binding.process_identity.process_user_id,
            process_start_token: binding.process_identity.process_start_token.clone(),
            host_id: HostId(environment.host_id.clone()),
            boot_id: BootId(environment.boot_id.clone()),
            harness_kind: binding.harness_kind.clone(),
            native_session_id: binding.native_session_id.clone(),
        })
    }

    fn current_process_state(
        &self,
        environment: Option<&NativeOwnerEnvironment>,
    ) -> NativeOwnerState {
        let Some(environment) = environment else {
            return NativeOwnerState::Unknown;
        };
        if environment.host_id != self.host_id.0 || environment.boot_id != self.boot_id.0 {
            return NativeOwnerState::Unknown;
        }
        let Ok(process_id) = u32::try_from(self.process_id.0) else {
            return NativeOwnerState::Unknown;
        };
        let root = std::path::PathBuf::from(format!("/proc/{process_id}"));
        let metadata = match fs::metadata(&root) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return NativeOwnerState::Dead;
            }
            Err(_) => return NativeOwnerState::Unknown,
        };
        if i64::from(metadata.uid()) != self.process_user_id.0 {
            return NativeOwnerState::Unknown;
        }
        use crate::harness_reset::{ExitProof, ProcFs, ProvesExit};
        let Ok(started) = self.process_start_token.0.parse::<i64>() else {
            return NativeOwnerState::Dead;
        };
        let process = Process {
            pid: flow_ethos::generated::library::Pid(self.process_id.0),
            started: flow_ethos::generated::library::Started(started),
        };
        match process.exit_proof(&ProcFs) {
            ExitProof::Running => NativeOwnerState::Live,
            ExitProof::Exited(_) => NativeOwnerState::Dead,
            ExitProof::Unproven(_) => NativeOwnerState::Unknown,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NativeOwnerState {
    Live,
    Dead,
    Unknown,
}

trait ReadsNativeOwnerProof {
    fn native_owner_proof_record(
        &self,
        flow_id: &str,
    ) -> Result<Option<NativeOwnerProofRecord>, StoreError>;
    fn native_owner_proof(&self, flow_id: &str) -> Result<Option<NativeOwnerProof>, StoreError>;
}

impl ReadsNativeOwnerProof for FlowStore {
    fn native_owner_proof_record(
        &self,
        flow_id: &str,
    ) -> Result<Option<NativeOwnerProofRecord>, StoreError> {
        Ok(self
            .engine
            .match_records(QueryPlan::key(
                self.native_owner_proofs,
                RecordKey::new(flow_id.to_owned()),
            ))?
            .records()
            .first()
            .cloned())
    }

    fn native_owner_proof(&self, flow_id: &str) -> Result<Option<NativeOwnerProof>, StoreError> {
        Ok(self
            .native_owner_proof_record(flow_id)?
            .map(|record| record.native_owner_proof))
    }
}

impl ReadsNativeOwnerEnvironment for FlowStore {
    fn native_owner_environment(&self) -> Option<NativeOwnerEnvironment> {
        self.native_owner_environment_reader
            .native_owner_environment()
    }
}

impl EngineRecord for StoredMetaflow {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(FlowStore::address_record_key(&self.metaflow.address))
    }
}

impl MemoryDefinition for StoredMetaflow {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(9)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label("flow-nexus-metaflow-v9")
    }
}

/// The metaflow family.
pub(crate) trait DescribesMetaflowTable {
    fn metaflow_descriptor() -> TableDescriptor<StoredMetaflow>;
}

impl DescribesMetaflowTable for FlowStore {
    fn metaflow_descriptor() -> TableDescriptor<StoredMetaflow> {
        TableDescriptor::<StoredMetaflow>::new(
            METAFLOW_TABLE_NAME,
            FamilyName::new("flow-nexus-metaflow"),
            StoredMetaflow::schema_hash(),
        )
    }
}

impl EngineRecord for StoredMetaflowProcess {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(FlowStore::address_record_key(&self.address))
    }
}

impl MemoryDefinition for StoredMetaflowProcess {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(2)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label("flow-nexus-metaflow-process-v2")
    }
}

impl EngineRecord for StoredMetaflowLock {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(FlowStore::address_record_key(&self.lock.second_address))
    }
}

impl MemoryDefinition for StoredMetaflowLock {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(2)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label("flow-nexus-metaflow-lock-v2")
    }
}

impl EngineRecord for StoredMetaModelConfiguration {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(FlowStore::model_record_key(&self.configure_model.model))
    }
}

impl MemoryDefinition for StoredMetaModelConfiguration {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(3)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label("flow-nexus-meta-model-configuration-v3")
    }
}

/// The model family's descriptor, from v1 on.
pub(crate) trait DescribesModelTable {
    fn descriptor() -> TableDescriptor<StoredMetaModelConfiguration>;
}

impl DescribesModelTable for StoredMetaModelConfiguration {
    fn descriptor() -> TableDescriptor<StoredMetaModelConfiguration> {
        TableDescriptor::new(
            META_MODEL_CONFIGURATION_TABLE_NAME,
            FamilyName::new("flow-nexus-meta-model-configuration"),
            StoredMetaModelConfiguration::schema_hash(),
        )
    }
}

impl EngineRecord for StoredMetaThresholdConfiguration {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.configure_threshold.model_name.clone().0)
    }
}

trait DescribesThresholdTable {
    fn descriptor() -> TableDescriptor<StoredMetaThresholdConfiguration>;
}

impl DescribesThresholdTable for StoredMetaThresholdConfiguration {
    fn descriptor() -> TableDescriptor<StoredMetaThresholdConfiguration> {
        TableDescriptor::new(
            META_THRESHOLD_CONFIGURATION_TABLE_NAME,
            FamilyName::new(META_THRESHOLD_CONFIGURATION_FAMILY),
            SchemaHash::for_label(META_THRESHOLD_CONFIGURATION_SCHEMA),
        )
    }
}

impl EngineRecord for StoredMetaInvestigationConfiguration {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(INVESTIGATION_CONFIGURATION_KEY)
    }
}

impl MemoryDefinition for StoredMetaInvestigationConfiguration {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(2)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(META_INVESTIGATION_CONFIGURATION_SCHEMA)
    }
}

trait DescribesInvestigationTable {
    fn descriptor() -> TableDescriptor<StoredMetaInvestigationConfiguration>;
}

impl DescribesInvestigationTable for StoredMetaInvestigationConfiguration {
    fn descriptor() -> TableDescriptor<StoredMetaInvestigationConfiguration> {
        TableDescriptor::new(
            META_INVESTIGATION_CONFIGURATION_TABLE_NAME,
            FamilyName::new(META_INVESTIGATION_CONFIGURATION_FAMILY),
            SchemaHash::for_label(META_INVESTIGATION_CONFIGURATION_SCHEMA),
        )
    }
}

impl EngineRecord for StoredMetaDefaultMinutesConfiguration {
    fn record_key(&self) -> RecordKey {
        RecordKey::new("default-minutes")
    }
}

trait DescribesDefaultMinutesTable {
    fn descriptor() -> TableDescriptor<StoredMetaDefaultMinutesConfiguration>;
}

impl DescribesDefaultMinutesTable for StoredMetaDefaultMinutesConfiguration {
    fn descriptor() -> TableDescriptor<StoredMetaDefaultMinutesConfiguration> {
        TableDescriptor::new(
            META_DEFAULT_MINUTES_CONFIGURATION_TABLE_NAME,
            FamilyName::new(META_DEFAULT_MINUTES_CONFIGURATION_FAMILY),
            SchemaHash::for_label(META_DEFAULT_MINUTES_CONFIGURATION_SCHEMA),
        )
    }
}

impl EngineRecord for StoredMetaRequestPolicyConfiguration {
    fn record_key(&self) -> RecordKey {
        RecordKey::new("request-policy")
    }
}

impl MemoryDefinition for StoredMetaRequestPolicyConfiguration {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(META_REQUEST_POLICY_CONFIGURATION_SCHEMA)
    }
}

trait DescribesRequestPolicyTable {
    fn descriptor() -> TableDescriptor<StoredMetaRequestPolicyConfiguration>;
}

impl DescribesRequestPolicyTable for StoredMetaRequestPolicyConfiguration {
    fn descriptor() -> TableDescriptor<StoredMetaRequestPolicyConfiguration> {
        TableDescriptor::new(
            META_REQUEST_POLICY_CONFIGURATION_TABLE_NAME,
            FamilyName::new(META_REQUEST_POLICY_CONFIGURATION_FAMILY),
            SchemaHash::for_label(META_REQUEST_POLICY_CONFIGURATION_SCHEMA),
        )
    }
}

impl EngineRecord for StoredMetaHarnessFlagsConfiguration {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(FlowStore::address_record_key(
            &self.configure_harness_flags.address,
        ))
    }
}

impl MemoryDefinition for StoredMetaHarnessFlagsConfiguration {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(2)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(META_HARNESS_FLAGS_CONFIGURATION_SCHEMA)
    }
}

trait DescribesHarnessFlagsTable {
    fn descriptor() -> TableDescriptor<StoredMetaHarnessFlagsConfiguration>;
}

impl DescribesHarnessFlagsTable for StoredMetaHarnessFlagsConfiguration {
    fn descriptor() -> TableDescriptor<StoredMetaHarnessFlagsConfiguration> {
        TableDescriptor::new(
            META_HARNESS_FLAGS_CONFIGURATION_TABLE_NAME,
            FamilyName::new(META_HARNESS_FLAGS_CONFIGURATION_FAMILY),
            Self::schema_hash(),
        )
    }
}

impl EngineRecord for StoredMetaHeartbeatConfiguration {
    fn record_key(&self) -> RecordKey {
        RecordKey::new("heartbeat")
    }
}

impl MemoryDefinition for StoredMetaHeartbeatConfiguration {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(2)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(META_HEARTBEAT_CONFIGURATION_SCHEMA)
    }
}

trait DescribesHeartbeatTable {
    fn descriptor() -> TableDescriptor<StoredMetaHeartbeatConfiguration>;
}

impl DescribesHeartbeatTable for StoredMetaHeartbeatConfiguration {
    fn descriptor() -> TableDescriptor<StoredMetaHeartbeatConfiguration> {
        TableDescriptor::new(
            META_HEARTBEAT_CONFIGURATION_TABLE_NAME,
            FamilyName::new(META_HEARTBEAT_CONFIGURATION_FAMILY),
            SchemaHash::for_label(META_HEARTBEAT_CONFIGURATION_SCHEMA),
        )
    }
}

impl EngineRecord for StoredMetaHarnessHookConfiguration {
    fn record_key(&self) -> RecordKey {
        RecordKey::new("harness-hook")
    }
}

impl MemoryDefinition for StoredMetaHarnessHookConfiguration {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(META_HARNESS_HOOK_CONFIGURATION_SCHEMA)
    }
}

trait DescribesHarnessHookTable {
    fn descriptor() -> TableDescriptor<StoredMetaHarnessHookConfiguration>;
}

impl DescribesHarnessHookTable for StoredMetaHarnessHookConfiguration {
    fn descriptor() -> TableDescriptor<StoredMetaHarnessHookConfiguration> {
        TableDescriptor::new(
            META_HARNESS_HOOK_CONFIGURATION_TABLE_NAME,
            FamilyName::new(META_HARNESS_HOOK_CONFIGURATION_FAMILY),
            SchemaHash::for_label(META_HARNESS_HOOK_CONFIGURATION_SCHEMA),
        )
    }
}

impl EngineRecord for StoredMetaTurnRetentionConfiguration {
    fn record_key(&self) -> RecordKey {
        RecordKey::new("turn-retention")
    }
}

impl MemoryDefinition for StoredMetaTurnRetentionConfiguration {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(META_TURN_RETENTION_CONFIGURATION_SCHEMA)
    }
}

trait DescribesTurnRetentionTable {
    fn descriptor() -> TableDescriptor<StoredMetaTurnRetentionConfiguration>;
}

impl DescribesTurnRetentionTable for StoredMetaTurnRetentionConfiguration {
    fn descriptor() -> TableDescriptor<StoredMetaTurnRetentionConfiguration> {
        TableDescriptor::new(
            META_TURN_RETENTION_CONFIGURATION_TABLE_NAME,
            FamilyName::new(META_TURN_RETENTION_CONFIGURATION_FAMILY),
            SchemaHash::for_label(META_TURN_RETENTION_CONFIGURATION_SCHEMA),
        )
    }
}

/// What a step's row holds: its key, and the milliseconds a new Memory seeds.
pub(crate) trait NamesWaitRow {
    /// Every step that has a row, in the order the snapshot lists them.
    const EVERY: [meta_signal_flow::WaitName; 8];
    fn record_key(&self) -> &'static str;
    fn seeded_milliseconds(&self) -> i64;
}

impl NamesWaitRow for meta_signal_flow::WaitName {
    const EVERY: [meta_signal_flow::WaitName; 8] = [
        meta_signal_flow::WaitName::AgentStart,
        meta_signal_flow::WaitName::PaneReady,
        meta_signal_flow::WaitName::HerdrReply,
        meta_signal_flow::WaitName::CurriculumExchange,
        meta_signal_flow::WaitName::PaneTitle,
        meta_signal_flow::WaitName::AgentRest,
        meta_signal_flow::WaitName::PromptSubmission,
        meta_signal_flow::WaitName::PaneRender,
    ];

    fn record_key(&self) -> &'static str {
        match self {
            meta_signal_flow::WaitName::AgentStart => "agent-start",
            meta_signal_flow::WaitName::PaneReady => "pane-ready",
            meta_signal_flow::WaitName::HerdrReply => "herdr-reply",
            meta_signal_flow::WaitName::CurriculumExchange => "curriculum-exchange",
            meta_signal_flow::WaitName::PaneTitle => "pane-title",
            meta_signal_flow::WaitName::AgentRest => "agent-rest",
            meta_signal_flow::WaitName::PromptSubmission => "prompt-submission",
            meta_signal_flow::WaitName::PaneRender => "pane-render",
        }
    }

    fn seeded_milliseconds(&self) -> i64 {
        match self {
            meta_signal_flow::WaitName::AgentStart => SEEDED_AGENT_START_WAIT,
            meta_signal_flow::WaitName::PaneReady => SEEDED_PANE_READY_WAIT,
            meta_signal_flow::WaitName::HerdrReply => SEEDED_HERDR_REPLY_WAIT,
            meta_signal_flow::WaitName::CurriculumExchange => SEEDED_CURRICULUM_EXCHANGE_WAIT,
            meta_signal_flow::WaitName::PaneTitle => SEEDED_PANE_TITLE_WAIT,
            meta_signal_flow::WaitName::AgentRest => SEEDED_AGENT_REST_WAIT,
            meta_signal_flow::WaitName::PromptSubmission => SEEDED_PROMPT_SUBMISSION_WAIT,
            meta_signal_flow::WaitName::PaneRender => SEEDED_PANE_RENDER_WAIT,
        }
    }
}

impl EngineRecord for StoredMetaWaitConfiguration {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(NamesWaitRow::record_key(&self.step_wait.wait_name))
    }
}

impl MemoryDefinition for StoredMetaWaitConfiguration {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(META_WAIT_CONFIGURATION_SCHEMA)
    }
}

trait DescribesWaitTable {
    fn descriptor() -> TableDescriptor<StoredMetaWaitConfiguration>;
}

impl DescribesWaitTable for StoredMetaWaitConfiguration {
    fn descriptor() -> TableDescriptor<StoredMetaWaitConfiguration> {
        TableDescriptor::new(
            META_WAIT_CONFIGURATION_TABLE_NAME,
            FamilyName::new(META_WAIT_CONFIGURATION_FAMILY),
            SchemaHash::for_label(META_WAIT_CONFIGURATION_SCHEMA),
        )
    }
}

impl EngineRecord for StoredMetaAncestryConfiguration {
    fn record_key(&self) -> RecordKey {
        RecordKey::new("ancestry-limit")
    }
}

impl MemoryDefinition for StoredMetaAncestryConfiguration {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(META_ANCESTRY_CONFIGURATION_SCHEMA)
    }
}

trait DescribesAncestryTable {
    fn descriptor() -> TableDescriptor<StoredMetaAncestryConfiguration>;
}

impl DescribesAncestryTable for StoredMetaAncestryConfiguration {
    fn descriptor() -> TableDescriptor<StoredMetaAncestryConfiguration> {
        TableDescriptor::new(
            META_ANCESTRY_CONFIGURATION_TABLE_NAME,
            FamilyName::new(META_ANCESTRY_CONFIGURATION_FAMILY),
            SchemaHash::for_label(META_ANCESTRY_CONFIGURATION_SCHEMA),
        )
    }
}

impl EngineRecord for StoredMetaReadinessConfiguration {
    fn record_key(&self) -> RecordKey {
        RecordKey::new("readiness-lines")
    }
}

impl MemoryDefinition for StoredMetaReadinessConfiguration {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(META_READINESS_CONFIGURATION_SCHEMA)
    }
}

impl EngineRecord for StoredMetaTaskReminderConfiguration {
    fn record_key(&self) -> RecordKey {
        RecordKey::new("task-reminder-text")
    }
}

impl MemoryDefinition for StoredMetaTaskReminderConfiguration {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(META_TASK_REMINDER_CONFIGURATION_SCHEMA)
    }
}

trait DescribesTaskReminderTable {
    fn descriptor() -> TableDescriptor<StoredMetaTaskReminderConfiguration>;
}

impl DescribesTaskReminderTable for StoredMetaTaskReminderConfiguration {
    fn descriptor() -> TableDescriptor<StoredMetaTaskReminderConfiguration> {
        TableDescriptor::new(
            META_TASK_REMINDER_CONFIGURATION_TABLE_NAME,
            FamilyName::new(META_TASK_REMINDER_CONFIGURATION_FAMILY),
            SchemaHash::for_label(META_TASK_REMINDER_CONFIGURATION_SCHEMA),
        )
    }
}

trait DescribesReadinessTable {
    fn descriptor() -> TableDescriptor<StoredMetaReadinessConfiguration>;
}

impl DescribesReadinessTable for StoredMetaReadinessConfiguration {
    fn descriptor() -> TableDescriptor<StoredMetaReadinessConfiguration> {
        TableDescriptor::new(
            META_READINESS_CONFIGURATION_TABLE_NAME,
            FamilyName::new(META_READINESS_CONFIGURATION_FAMILY),
            SchemaHash::for_label(META_READINESS_CONFIGURATION_SCHEMA),
        )
    }
}

impl EngineRecord for StoredMetaProtectedAddressConfiguration {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(FlowStore::address_record_key(&self.address))
    }
}

impl MemoryDefinition for StoredMetaProtectedAddressConfiguration {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(META_PROTECTED_ADDRESS_CONFIGURATION_SCHEMA)
    }
}

trait DescribesProtectedAddressTable {
    fn descriptor() -> TableDescriptor<StoredMetaProtectedAddressConfiguration>;
}

impl DescribesProtectedAddressTable for StoredMetaProtectedAddressConfiguration {
    fn descriptor() -> TableDescriptor<StoredMetaProtectedAddressConfiguration> {
        TableDescriptor::new(
            META_PROTECTED_ADDRESS_CONFIGURATION_TABLE_NAME,
            FamilyName::new(META_PROTECTED_ADDRESS_CONFIGURATION_FAMILY),
            SchemaHash::for_label(META_PROTECTED_ADDRESS_CONFIGURATION_SCHEMA),
        )
    }
}

pub(crate) trait JudgesHeartbeatStanding {
    fn changed(&self) -> bool;
}
impl JudgesHeartbeatStanding for StoredHeartbeatStanding {
    fn changed(&self) -> bool {
        self.baseline_awake.0 != self.latest_awake.0
            || self.baseline_sent.0 != self.latest_sent.0
            || self.baseline_queue.0 != self.latest_queue.0
    }
}
impl EngineRecord for StoredHeartbeatStanding {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(FlowStore::address_record_key(&self.address))
    }
}

impl MemoryDefinition for StoredHeartbeatStanding {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(2)
    }
    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(HEARTBEAT_STANDING_SCHEMA)
    }
}
trait DescribesHeartbeatStandingTable {
    fn descriptor() -> TableDescriptor<StoredHeartbeatStanding>;
}
impl DescribesHeartbeatStandingTable for StoredHeartbeatStanding {
    fn descriptor() -> TableDescriptor<StoredHeartbeatStanding> {
        TableDescriptor::new(
            HEARTBEAT_STANDING_TABLE_NAME,
            FamilyName::new(HEARTBEAT_STANDING_FAMILY),
            Self::schema_hash(),
        )
    }
}

/// The native model a seat runs is the one configured for its Address's
/// Model, named exactly; nothing else is launched.
pub(crate) trait NamesConfiguredModel {
    /// The native model configured for the Address's Model, if any.
    fn configured_model(&self, address: &Address) -> Result<Option<String>, StoreError>;
}

impl NamesConfiguredModel for FlowStore {
    fn configured_model(&self, address: &Address) -> Result<Option<String>, StoreError> {
        use faculties::ReadsFaculties;
        let key = RecordKey::new(FlowStore::model_record_key(&self.next_model(address)?));
        Ok((self
            .engine
            .match_records(QueryPlan::key(self.meta_configuration_tables.models, key))?
            .records()
            .first()
            .map(|stored| stored.configure_model.native.clone()))
        .map(|value| value.0))
    }
}

/// Whether a lifecycle on the wire still names a reachable seat.
///
/// Stopped, Exited and Retired are all gone, and each names who ended the
/// flow: Flow closed a pane it held, the seat's own pane went away, or an
/// owner retired it. None can be sent to, resolved as a recipient, stopped
/// or replaced, and none is a deletion.
pub trait NamesLiveFlow {
    fn is_live(&self) -> bool;
}

impl NamesLiveFlow for FlowLifecycle {
    fn is_live(&self) -> bool {
        matches!(self, Self::Pending | Self::Active)
    }
}

impl EngineRecord for FlowRecord {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.flow_id.0.clone())
    }
}

impl MemoryDefinition for FlowRecord {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(6)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label("flow-nexus-flow-v6")
    }
}

impl EngineRecord for StoredRole {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.caller_identity.flow_id.clone().0)
    }
}

/// Seeds a flow's role directly, for tests of what reads its model.
#[cfg(test)]
pub(crate) trait SeedsRole {
    fn seed_role(&self, role: CallerIdentity);
}

#[cfg(test)]
impl SeedsRole for FlowStore {
    fn seed_role(&self, role: CallerIdentity) {
        self.engine
            .assert(Assertion::new(
                self.roles,
                StoredRole {
                    caller_identity: role,
                    visitor_registration_option: None,
                },
            ))
            .expect("role seeded");
    }
}

impl EngineRecord for FlowHerdrRouteRecord {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.flow_id.0.clone())
    }
}

impl MemoryDefinition for FlowStoreState {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(FLOW_MEMORY_SCHEMA_VERSION)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(CURRENT_STATE)
    }
}

impl EngineRecord for FlowStoreState {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(STATE_KEY)
    }
}

trait CompletesConfiguration {
    fn with_runtime(
        self,
        runtime: &RuntimeConfiguration,
        delivery: &DeliveryConfiguration,
    ) -> Configuration;
}

impl CompletesConfiguration for FlowStoreConfiguration {
    fn with_runtime(
        self,
        runtime: &RuntimeConfiguration,
        delivery: &DeliveryConfiguration,
    ) -> Configuration {
        Configuration {
            ordinary_socket_path: self.ordinary_socket_path.0,
            meta_socket_path: self.meta_socket_path.0,
            source_root: runtime.source_root.0.clone(),
            stable_codex: runtime.stable_codex.0.clone(),
            next_codex: runtime.next_codex.0.clone(),
            harness_profile_vector: delivery.harness_profile_vector.clone(),
            meta_aspects: delivery.meta_aspects.clone().0,
            message_nexus_path: delivery
                .message_nexus_path_option
                .clone()
                .map(|path| path.0)
                .unwrap_or_default(),
        }
    }
}

impl From<&Configuration> for FlowStoreConfiguration {
    fn from(configuration: &Configuration) -> Self {
        Self {
            ordinary_socket_path: signal_flow::OrdinarySocketPath(
                configuration.ordinary_socket_path.clone(),
            ),
            meta_socket_path: signal_flow::MetaSocketPath(configuration.meta_socket_path.clone()),
        }
    }
}

impl EngineRecord for FlowStoreConfiguration {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(CONFIGURATION_KEY)
    }
}

impl EngineRecord for StoredLaunchAttempt {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.launch_attempt.launch_request_id.clone().0)
    }
}

impl MemoryDefinition for StoredLaunchAttempt {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(6)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label("flow-nexus-launch-attempt-v6")
    }
}

// How a launch request settled, and a replacement under way: the record
// types the Memory root declares (`ethos/memory.ethos`).
pub use crate::generated::memory::{LaunchOutcome, Replacement};

pub use crate::generated::starter::{LaunchedRecord, ReplacedRecord};
use crate::generated::starter::{LaunchedRecording, NamesLaunchedRoute};

impl From<&Launched> for LaunchedRecord {
    fn from(launched: &Launched) -> Self {
        Self {
            flow_id: launched.flow_id.clone(),
            session_id: launched.session_id.clone(),
            origin: launched.origin.clone(),
        }
    }
}

impl From<&Replaced> for ReplacedRecord {
    fn from(replaced: &Replaced) -> Self {
        Self {
            flow_id: replaced.flow_id.clone(),
            launched_record: LaunchedRecord::from(&replaced.launched),
        }
    }
}

/// One marker-consistent read of the persisted launch request and its
/// currently recorded Flow, if the attempt identifies one.
pub(crate) struct LaunchInspectionRecords {
    pub(crate) launch_attempt: LaunchAttempt,
    pub(crate) launch_outcome_option: Option<LaunchOutcome>,
    pub(crate) flow_node_option: Option<FlowNode>,
}

pub trait AnswersLaunchOutcome {
    /// The reply the outcome is on the wire, naming each launched flow's
    /// Herdr route as its row holds it now.
    fn response(&self, store: &FlowStore) -> Output;
    /// The outcome as LaunchStatus reports it.
    fn status_outcome(&self, store: &FlowStore) -> signal_flow::LaunchStatusOutcome;
}

/// The obligation replies a pending outcome reads as, from the row that
/// owes it: a reap from its PendingReap, a handover from its
/// PendingHandover. A row no longer standing reads as what its launch's
/// own records still say.
pub(crate) trait NamesPendingReplies {
    fn reap_pending_reply(&self, replaced: &ReplacedRecord) -> signal_flow::ReapPending;
    fn handover_pending_reply(&self, launched: &LaunchedRecord) -> signal_flow::HandoverPending;
    fn handover_superseded_reply(
        &self,
        superseded: &crate::generated::memory::SupersededHandover,
    ) -> signal_flow::HandoverSuperseded;
    /// The Address a launched flow's launch names.
    fn launched_address(&self, flow_id: &str) -> Option<Address>;
}

impl NamesPendingReplies for FlowStore {
    fn reap_pending_reply(&self, replaced: &ReplacedRecord) -> signal_flow::ReapPending {
        use pending_reap::RecordsPendingReaps;
        let row = self.pending_reap(&replaced.flow_id.0).ok().flatten();
        let address = row
            .as_ref()
            .map(|row| row.address.clone())
            .or_else(|| self.launched_address(&replaced.launched_record.flow_id.0))
            .unwrap_or_else(|| Address {
                aspect: flow_ethos::Aspect::Psyche,
                topic: flow_ethos::Topic(String::new()),
                model: signal_flow::Model::Haiku,
            });
        signal_flow::ReapPending {
            address,
            predecessor: signal_flow::Predecessor(replaced.flow_id.clone()),
            launched: self.launched(&replaced.launched_record),
            reap_standing: row
                .map(|row| row.reap_standing)
                .unwrap_or(signal_flow::ReapStanding::Unrecorded),
        }
    }

    fn handover_pending_reply(&self, launched: &LaunchedRecord) -> signal_flow::HandoverPending {
        use pending_handover::RecordsPendingHandovers;
        let row = self.pending_handovers().ok().and_then(|rows| {
            rows.into_iter()
                .find(|row| row.successor.0 == launched.flow_id)
        });
        let address = row
            .as_ref()
            .map(|row| row.address.clone())
            .or_else(|| self.launched_address(&launched.flow_id.0))
            .unwrap_or_else(|| Address {
                aspect: flow_ethos::Aspect::Psyche,
                topic: flow_ethos::Topic(String::new()),
                model: signal_flow::Model::Haiku,
            });
        let (owner, refusal) = match row {
            Some(row) => (row.handover_owner, row.handover_close_refusal),
            None => (
                signal_flow::HandoverOwner(launched.flow_id.clone()),
                signal_flow::HandoverCloseRefusal::PersistenceRefused,
            ),
        };
        signal_flow::HandoverPending {
            address,
            handover_owner: owner,
            launched: self.launched(launched),
            handover_close_refusal: refusal,
        }
    }

    fn handover_superseded_reply(
        &self,
        superseded: &crate::generated::memory::SupersededHandover,
    ) -> signal_flow::HandoverSuperseded {
        signal_flow::HandoverSuperseded {
            address: superseded.address.clone(),
            handover_owner: superseded.handover_owner.clone(),
            launched: self.launched(&superseded.launched_record),
            successor: superseded.successor.clone(),
        }
    }

    fn launched_address(&self, flow_id: &str) -> Option<Address> {
        self.launch_requests_bound_to(flow_id)
            .ok()?
            .into_iter()
            .find_map(|id| self.launch_attempt(&id).ok().flatten())
            .map(|attempt| attempt.launch_profile.address)
    }
}

/// Adds a launch's outcome to a commit, as a new row or over the one it has.
pub(crate) trait WritesLaunchOutcome {
    fn outcome_written(
        &self,
        launch_request_id: &str,
        outcome: LaunchOutcome,
        commit: sema_engine::AtomicCommit,
    ) -> Result<sema_engine::AtomicCommit, StoreError>;
}

impl WritesLaunchOutcome for FlowStore {
    fn outcome_written(
        &self,
        launch_request_id: &str,
        outcome: LaunchOutcome,
        commit: sema_engine::AtomicCommit,
    ) -> Result<sema_engine::AtomicCommit, StoreError> {
        let stored = StoredLaunchOutcome {
            launch_request_id: signal_flow::LaunchRequestId(launch_request_id.to_owned()),
            launch_outcome: outcome,
        };
        Ok(if self.launch_outcome(launch_request_id)?.is_some() {
            commit.mutate(self.launch_outcomes, stored)
        } else {
            commit.assert(self.launch_outcomes, stored)
        })
    }
}

/// A kept launch made a wire `Launched` again, with its flow's route as
/// the flow's row holds it now.
impl NamesLaunchedRoute for FlowStore {
    fn launched<N: LaunchedRecording>(&self, input: N) -> Launched {
        let record = input.launched_record();
        Launched {
            herdr_route_selection: self
                .flow_node(&record.flow_id.0)
                .ok()
                .flatten()
                .map(|node| node.herdr_route_selection)
                .unwrap_or(HerdrRouteSelection::Unavailable),
            flow_id: record.flow_id,
            session_id: record.session_id,
            origin: record.origin,
        }
    }
}

impl AnswersLaunchOutcome for LaunchOutcome {
    fn response(&self, store: &FlowStore) -> Output {
        match self {
            Self::Started(started) => Output::Started(store.launched(started)),
            Self::Replaced(replaced) => Output::Replaced(Replaced {
                flow_id: replaced.flow_id.clone(),
                launched: store.launched(&replaced.launched_record),
            }),
            Self::StartRejected(rejection) => Output::StartRejected(rejection.clone()),
            Self::ReplaceRejected(rejection) => Output::ReplaceRejected(rejection.clone()),
            Self::ReapPending(replaced) => Output::ReapPending(store.reap_pending_reply(replaced)),
            Self::HandoverPending(launched) => {
                Output::HandoverPending(store.handover_pending_reply(launched))
            }
            Self::HandoverSuperseded(superseded) => {
                Output::HandoverSuperseded(store.handover_superseded_reply(superseded))
            }
        }
    }

    fn status_outcome(&self, store: &FlowStore) -> signal_flow::LaunchStatusOutcome {
        match self {
            Self::Started(started) => {
                signal_flow::LaunchStatusOutcome::Started(store.launched(started))
            }
            Self::Replaced(replaced) => signal_flow::LaunchStatusOutcome::Replaced(Replaced {
                flow_id: replaced.flow_id.clone(),
                launched: store.launched(&replaced.launched_record),
            }),
            Self::StartRejected(rejection) => {
                signal_flow::LaunchStatusOutcome::StartRejected(rejection.clone())
            }
            Self::ReplaceRejected(rejection) => {
                signal_flow::LaunchStatusOutcome::ReplaceRejected(rejection.clone())
            }
            Self::ReapPending(replaced) => {
                signal_flow::LaunchStatusOutcome::ReapPending(store.reap_pending_reply(replaced))
            }
            Self::HandoverPending(launched) => signal_flow::LaunchStatusOutcome::HandoverPending(
                store.handover_pending_reply(launched),
            ),
            Self::HandoverSuperseded(superseded) => {
                signal_flow::LaunchStatusOutcome::HandoverSuperseded(
                    store.handover_superseded_reply(superseded),
                )
            }
        }
    }
}

impl EngineRecord for StoredLaunchOutcome {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.launch_request_id.0.clone())
    }
}

impl MemoryDefinition for StoredLaunchOutcome {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(13)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label("flow-nexus-launch-outcome-v13")
    }
}

/// A launch request that replaces a predecessor. Its successor receives
/// from its confirmation on; the reap it owes is a PendingReap.
impl EngineRecord for Replacement {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.launch_request_id.clone().0)
    }
}

/// The store's announcement of launch movement: every change to a launch
/// attempt or outcome, and every flow that ends or resumes, advances the
/// count and wakes whoever waits on it.
/// Nothing re-reads on a timer; a waiter sleeps until a change is announced.
#[derive(Clone, Default)]
pub struct LaunchChanges {
    next_descriptor: Arc<Mutex<Option<Arc<crate::event_wait::Announcement>>>>,
    count: Arc<(Mutex<u64>, Condvar)>,
}

pub trait AnnouncesLaunchChanges {
    fn next_descriptor(&self) -> std::io::Result<Arc<crate::event_wait::Announcement>>;
    fn announce(&self);
    fn current(&self) -> u64;
    /// Blocks until the count moves past `seen` or `deadline` passes.
    /// `true` when a change came, `false` when the deadline did. A caller
    /// that must eventually answer waits this way; one that runs for the
    /// life of the Nexus uses [`Self::after`].
    fn until(&self, seen: u64, deadline: std::time::Instant) -> bool;
    /// Blocks until the count moves past `seen`, then returns the new count.
    fn after(&self, seen: u64) -> u64;
    /// Checks the continuation predicate under the notification mutex and
    /// atomically releases it when waiting, so cancellation cannot be lost.
    fn after_while(&self, seen: u64, continuing: &dyn Fn() -> bool);
    /// Blocks until `holds` answers true, asked now and again at each
    /// announced change, or until `deadline` passes; whether it held.
    fn until_holds(&self, deadline: std::time::Instant, holds: &mut dyn FnMut() -> bool) -> bool {
        loop {
            let seen = self.current();
            if holds() {
                return true;
            }
            if !self.until(seen, deadline) {
                return holds();
            }
        }
    }
}

impl AnnouncesLaunchChanges for LaunchChanges {
    fn next_descriptor(&self) -> std::io::Result<Arc<crate::event_wait::Announcement>> {
        use crate::event_wait::AnnouncesOnce;
        let mut next = self
            .next_descriptor
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if let Some(current) = &*next {
            return Ok(current.clone());
        }
        let fd = Arc::new(crate::event_wait::Announcement::open()?);
        *next = Some(fd.clone());
        Ok(fd)
    }
    fn announce(&self) {
        let (count, changed) = &*self.count;
        *count
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) += 1;
        if let Some(next) = self
            .next_descriptor
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take()
        {
            use crate::event_wait::AnnouncesOnce;
            next.announce();
        }
        changed.notify_all();
    }

    fn current(&self) -> u64 {
        *self
            .count
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn until(&self, seen: u64, deadline: std::time::Instant) -> bool {
        let (count, changed) = &*self.count;
        let mut guard = count
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        while *guard == seen {
            let Some(remaining) = deadline.checked_duration_since(std::time::Instant::now()) else {
                return false;
            };
            let (next, timed_out) = changed
                .wait_timeout(guard, remaining)
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            guard = next;
            if timed_out.timed_out() && *guard == seen {
                return false;
            }
        }
        true
    }

    fn after_while(&self, seen: u64, continuing: &dyn Fn() -> bool) {
        let (count, changed) = &*self.count;
        let guard = count.lock().unwrap_or_else(|error| error.into_inner());
        drop(
            changed
                .wait_while(guard, |current| *current == seen && continuing())
                .unwrap_or_else(|error| error.into_inner()),
        );
    }

    fn after(&self, seen: u64) -> u64 {
        let (count, changed) = &*self.count;
        let guard = count
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *changed
            .wait_while(guard, |current| *current == seen)
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("use the recorded Switch owner to open this Matrix")]
    SwitchAuthorityRequired,
    #[error("this Matrix handoff is not sealed")]
    SwitchNotSealed,
    #[error("the successor has already Taken this sealed Matrix")]
    SwitchTakenAlready,
    #[error("the Matrix does not prove whether Take committed")]
    SwitchTakeUncertain,
    #[error("the Matrix or local socket differs from the recorded Switch place")]
    SwitchPlaceMismatch,
    #[error("the Matrix writer is fenced by Seal")]
    SwitchWriterFenced,
    #[error("Switch Matrix image: {0}")]
    SwitchImage(String),
    #[error("the recorded Switch links have not all moved to the successor")]
    SwitchLinksUnmoved,
    #[error("sema-engine operation failed: {0}")]
    Engine(#[from] sema_engine::Error),
    #[error("Codex binding view: {0}")]
    CodexBindingView(#[source] std::io::Error),
    #[error("flow nexus state record is absent or duplicated")]
    StateInvariant,
    #[error("the flow owns a current handover generation")]
    HandoverOwned,
    #[error("startup validation: {0}")]
    StartupValidation(String),
    #[error("unresolved ownership claim for flow {0}")]
    DisputedFlow(String),
    #[error("Herdr placement must name an absolute configuration root and a named session")]
    HerdrPlacementRefused,
    #[error("launch inspection rows changed while being read")]
    LaunchStatusReadViewChanged,
    #[error("launch inspection rows are inconsistent")]
    LaunchStatusInconsistent,
    #[error("metaflow rows changed while being read")]
    MetaflowReadViewChanged,
    #[error("configuration rows changed while being read")]
    ConfigurationReadViewChanged,
    #[error("a configuration declaration names one key twice")]
    DuplicateConfigurationEntry,
    #[error("effort is not of model {0:?}")]
    EffortModelMismatch(Model),
    #[error("no native model is configured for {0:?}")]
    ModelNotConfigured(Model),
    #[error("handover configuration refused: {0:?}")]
    HandoverConfigurationRefused(meta_signal_flow::HandoverConfigurationRefusal),
    #[error("0.78 delivery-cursor Memory upgrade failed: {0}")]
    DeliveryCursorUpgrade(String),
    #[error("0.79 feature-name Memory upgrade failed: {0}")]
    FeatureNameUpgrade(String),
    #[error("0.86 registration-role Memory upgrade failed: {0}")]
    RegistrationRoleUpgrade(String),
    #[error("0.93 refusal-shape Memory upgrade failed: {0}")]
    RefusalShapeUpgrade(String),
    #[error("0.96 faculty-struct Memory upgrade failed: {0}")]
    FacultyStructUpgrade(String),
    /// The store holds records that 0.80 has no faithful mapping for: the
    /// open is refused before anything is written, and the store is left as
    /// it is. Each record is named by its table and key, with the refusal
    /// kind or the conflicting feature name.
    #[error(
        "store {path} holds records the 0.80 upgrade has no faithful mapping for, and nothing was written: {records}"
    )]
    UpgradeRefused {
        path: String,
        records: feature_name_upgrade::UnfaithfulRecords,
    },
    #[error("heartbeat period must be positive")]
    InvalidHeartbeatPeriod,
    #[error("store path must be an absolute file path")]
    InvalidStorePath,
    #[error("meta configuration is not configured")]
    NotConfigured,
    #[error("a Codex model names both the stable and the next endpoint")]
    CodexModelsOverlap,
    #[error("{0}")]
    CodexServerUnserved(crate::codex::CodexServerUnserved),
    #[error("the feature {0:?} is not declared by the harness its permaflow runs on")]
    UnknownFeature(flow_ethos::FeatureName),
    #[error("no permaflow is declared at {0:?}")]
    UnknownPermaflow(Address),
    #[error("{0:?}")]
    ConfigureRefused(meta_signal_flow::ConfigureRefusal),
    #[error("the module {0:?} is not one Curriculum holds")]
    UnknownModule(signal_flow::ModuleIdentity),
    #[error("the Curriculum Nexus cannot be asked")]
    CurriculumUnavailable,
    #[error("the topic {0} is not an uncapitalized camelCase identifier")]
    TopicRefused(String),
    #[error("the default Minutes is refused: {0:?}")]
    MinutesRefused(signal_flow::MinutesRefusal),
    #[error("the counters are refused: {0:?}")]
    CountersRefused(CountersRefusal),
    #[error("request id draws must be positive")]
    RequestIdDrawsRefused,
    #[error("announcement tries must be positive")]
    AnnouncementTriesRefused,
    #[error("no Nexus is declared")]
    NexusUnconfigured,
    #[error("a negative ended-turn retention is refused")]
    EndedTurnRetentionRefused,
    #[error("a negative wait is refused: {0:?}")]
    WaitRefused(meta_signal_flow::WaitName),
    #[error("a negative ancestry limit is refused")]
    AncestryLimitRefused,
    #[error("a negative readiness line window is refused")]
    ReadinessLinesRefused,
    #[error("context warning configuration refused: {0:?}")]
    ContextWarningConfigurationRefused(meta_signal_flow::ContextWarningConfigurationRefusal),
    #[error("store {path} is held by another open; its lock cannot be acquired")]
    StoreHeld { path: String },
    #[error("the store's open could not be staged: {0}")]
    StagedOpen(String),
    #[error("store {path} is not a recognized Flow Memory v3 store: {reason}")]
    UnrecognizedMemory { path: String, reason: String },
    /// The store is an earlier Flow's, of Flow Memory `version`: this Flow
    /// opens no earlier store, and leaves it as it is.
    #[error("store {path} is an earlier Flow's Memory v{version}; this Flow opens Memory v3 alone")]
    EarlierMemory { path: String, version: u64 },
    /// The store is of another Matrix format than this Flow's: written by
    /// the Flow `writer` names, or, with none, by one whose state names no
    /// version. This Flow converts no such store and leaves it as it is.
    #[error(
        "store {path} was written by Flow {writer:?}, of another Matrix format; this Flow opens its own format alone"
    )]
    OtherMatrixFormat {
        path: String,
        writer: Option<crate::generated::memory::NexusVersion>,
    },
}

pub(crate) struct MetaConfigurationTables {
    context_warnings: ContextWarningConfigurationTables,
    handover: TableReference<handover_configuration::StoredHandoverConfiguration>,
    nexus: TableReference<StoredMetaNexusConfiguration>,
    models: TableReference<StoredMetaModelConfiguration>,
    model_efforts: TableReference<StoredModelEffort>,
    model_effort_choices: TableReference<StoredModelEffortChoices>,
    thresholds: TableReference<StoredMetaThresholdConfiguration>,
    pub(crate) send_servers: TableReference<send_server::StoredMetaSendServerConfiguration>,
    pub(crate) metaflows: TableReference<metaflow_declaration::StoredMetaMetaflowConfiguration>,
    investigation: TableReference<StoredMetaInvestigationConfiguration>,
    default_minutes: TableReference<StoredMetaDefaultMinutesConfiguration>,
    request_policy: TableReference<StoredMetaRequestPolicyConfiguration>,
    harness_flags: TableReference<StoredMetaHarnessFlagsConfiguration>,
    heartbeat: TableReference<StoredMetaHeartbeatConfiguration>,
    protected_addresses: TableReference<StoredMetaProtectedAddressConfiguration>,
    harness_hook: TableReference<StoredMetaHarnessHookConfiguration>,
    socket_links: TableReference<socket_links::StoredSocketLinks>,
    faculties: TableReference<faculties::StoredFaculty>,
    faculty_settings: TableReference<faculties::StoredFacultySettings>,
    harness_features: TableReference<harness_features::StoredHarnessFeatures>,
    codex_endpoint_settings: TableReference<StoredCodexEndpointSetting>,
    codex_reset_endpoint: TableReference<StoredCodexResetEndpoint>,
    plain_send_priority: TableReference<plain_send_priority::StoredPlainSendPriority>,
    turn_retention: TableReference<StoredMetaTurnRetentionConfiguration>,
    waits: TableReference<StoredMetaWaitConfiguration>,
    ancestry: TableReference<StoredMetaAncestryConfiguration>,
    readiness: TableReference<StoredMetaReadinessConfiguration>,
    task_reminder: TableReference<StoredMetaTaskReminderConfiguration>,
}

trait RegistersMetaConfigurationTables: Sized {
    fn register(
        engine: &mut impl RegistersStoreTables,
        origin: HookConfigurationOrigin,
    ) -> Result<Self, StoreError>;
}

impl RegistersMetaConfigurationTables for MetaConfigurationTables {
    fn register(
        engine: &mut impl RegistersStoreTables,
        origin: HookConfigurationOrigin,
    ) -> Result<Self, StoreError> {
        let nexus = engine.register_table(StoredMetaNexusConfiguration::descriptor())?;
        Ok(Self {
            context_warnings: ContextWarningConfigurationTables::register(engine, origin)?,
            handover: engine.register_table(<handover_configuration::StoredHandoverConfiguration as handover_configuration::DescribesHandoverConfiguration>::descriptor())?,
            nexus,
            models: engine.register_table(StoredMetaModelConfiguration::descriptor())?,
            model_efforts: StoredModelEffort::register(engine)?,
            model_effort_choices: StoredModelEffortChoices::register(engine)?,
            thresholds: engine.register_table(StoredMetaThresholdConfiguration::descriptor())?,
            send_servers: engine.register_table(
                <send_server::StoredMetaSendServerConfiguration as send_server::DescribesSendServerTable>::descriptor(),
            )?,
            investigation: engine
                .register_table(StoredMetaInvestigationConfiguration::descriptor())?,
            default_minutes: engine
                .register_table(StoredMetaDefaultMinutesConfiguration::descriptor())?,
            request_policy: engine
                .register_table(StoredMetaRequestPolicyConfiguration::descriptor())?,
            harness_flags: engine
                .register_table(StoredMetaHarnessFlagsConfiguration::descriptor())?,
            heartbeat: engine.register_table(StoredMetaHeartbeatConfiguration::descriptor())?,
            protected_addresses: engine
                .register_table(StoredMetaProtectedAddressConfiguration::descriptor())?,
            harness_hook: engine.register_table(StoredMetaHarnessHookConfiguration::descriptor())?,
            socket_links: engine.register_table(socket_links::StoredSocketLinks::descriptor())?,
            faculties: engine.register_table(<faculties::StoredFaculty as faculties::DescribesFacultyTables>::descriptor())?,
            faculty_settings: engine.register_table(<faculties::StoredFacultySettings as faculties::DescribesFacultyTables>::descriptor())?,
            harness_features: engine.register_table(<harness_features::StoredHarnessFeatures as harness_features::DescribesHarnessFeatureTables>::descriptor())?,
            codex_reset_endpoint: engine.register_table(StoredCodexResetEndpoint::descriptor())?,
            codex_endpoint_settings: engine
               .register_table(StoredCodexEndpointSetting::descriptor())?,
            plain_send_priority: engine.register_table(<plain_send_priority::StoredPlainSendPriority as plain_send_priority::DescribesPlainSendPriorityTable>::descriptor())?,
            turn_retention: engine
                .register_table(StoredMetaTurnRetentionConfiguration::descriptor())?,
            waits: engine.register_table(StoredMetaWaitConfiguration::descriptor())?,
            ancestry: engine.register_table(StoredMetaAncestryConfiguration::descriptor())?,
            readiness: engine.register_table(StoredMetaReadinessConfiguration::descriptor())?,
            task_reminder: engine
                .register_table(StoredMetaTaskReminderConfiguration::descriptor())?,
            metaflows: engine.register_table(
                <metaflow_declaration::StoredMetaMetaflowConfiguration as metaflow_declaration::DescribesMetaflowDeclarationTable>::descriptor(),
            )?,
        })
    }
}

trait ReadsRequestPolicy {
    fn seed_request_policy(&self) -> Result<(), StoreError>;
    fn request_id_draws(&self) -> Result<usize, StoreError>;
}

pub struct FlowStore {
    // The view is withdrawn on drop while the sole Memory writer is still held.
    codex_bindings: Option<Mutex<codex_bindings::CodexBindingView>>,
    disputed_claims: std::collections::BTreeMap<String, Vec<Address>>,
    engine: WritingEngine,
    matrix_file: Option<Arc<MatrixFile>>,
    switch_custody: TableReference<SwitchRecord>,
    native_owner_environment_reader: Arc<dyn ReadsNativeOwnerEnvironment>,
    request_id_drawer: Arc<dyn logical_delivery::DrawsRequestId>,
    flows: TableReference<FlowRecord>,
    native_owner_proofs: TableReference<NativeOwnerProofRecord>,
    codex_responder_authority: TableReference<ResponderAuthority>,
    codex_server_pins: TableReference<CodexServerPin>,
    codex_endpoint_pins: TableReference<CodexEndpointPin>,
    codex_thread_configurations: TableReference<CodexThreadConfigurationRow>,
    state: TableReference<FlowStoreState>,
    metaflows: TableReference<StoredMetaflow>,
    down_permaflows: TableReference<down::DownRecord>,
    exact_owner_recoveries: TableReference<down::ExactOwnerRecovery>,
    implicit_down_starts: TableReference<down::ImplicitDownStart>,
    metaflow_processes: TableReference<StoredMetaflowProcess>,
    metaflow_locks: TableReference<StoredMetaflowLock>,
    configuration: TableReference<FlowStoreConfiguration>,
    runtime_configuration: TableReference<RuntimeConfiguration>,
    herdr_routes: TableReference<FlowHerdrRouteRecord>,
    launch_attempts: TableReference<StoredLaunchAttempt>,
    launch_panes: TableReference<StoredLaunchPane>,
    launch_outcomes: TableReference<StoredLaunchOutcome>,
    pending_reaps: TableReference<crate::generated::memory::PendingReap>,
    pending_handovers: TableReference<crate::generated::memory::PendingHandover>,
    replacements: TableReference<Replacement>,
    roles: TableReference<StoredRole>,
    meta_configuration_tables: MetaConfigurationTables,
    delivery_tables: DeliveryTables,
    event_tables: events::EventTables,
    context_sizes: TableReference<context::FlowContextSize>,
    warning_progress: TableReference<context_warnings::ContextWarningProgress>,
    address_holds: TableReference<address_hold::AddressHold>,
    opened_threads: TableReference<opened_thread::OpenedLaunchThread>,
    send_calls: TableReference<crate::generated::send_tool::SendCall>,
    launch_cleanups: TableReference<launch_cleanup::LaunchCleanup>,
    native_absences: TableReference<native_absence::NativeAbsenceRecord>,
    launches_without_panes: TableReference<launch_no_pane::LaunchNoPaneRecord>,
    launch_reservation_owners: TableReference<launch_reservation_owner::LaunchReservationOwner>,
    launch_claim_attempts: TableReference<launch_reservation_owner::LaunchClaimAttempt>,
    unbegun_launches: TableReference<unbegun_launch::UnbegunLaunch>,
    compactions: TableReference<compaction::Compaction>,
    reminders: TableReference<reminder::Reminder>,
    successor_intents: TableReference<successor::SuccessorIntent>,
    ordered_replacements: TableReference<ordered_replacement::OrderedReplacement>,
    undecodable_frames: TableReference<undecodable_frame::UndecodableRecord>,
    turn_ends: TableReference<turn_end::TurnEndRecord>,
    kept_answers: TableReference<kept_answer::KeptAnswer>,
    caller_only: caller_only::CallerOnlyTables,
    unregistered_seats: TableReference<unregistration::UnregisteredSeat>,
    scheduled_reminders: TableReference<scheduled_reminder::ScheduledReminder>,
    fresh_launch_cohorts: TableReference<crate::generated::memory::FreshLaunchCohort>,
    launch_effect_pins: TableReference<harness_features::StoredLaunchEffectsPin>,
    current_seats: TableReference<crate::generated::memory::CurrentSeat>,
    forced_seats: TableReference<force_assign::ForcedSeat>,
    revoked_launches: TableReference<force_assign::RevokedLaunch>,
    pub(crate) effect_epochs: crate::assignment_authority::EffectEpochs,
    flow_transitions: TableReference<crate::generated::memory::Flow>,
    /// Taken by every write of a flow's transitions (`transitions`).
    // Also held by ordered first-effect admission, after dispatch. Some
    // authoritative seat writers (e.g. native observations) run off dispatch.
    pub(crate) transitions_gate: Mutex<()>,
    hold: TableReference<crate::generated::memory::StoredHold>,
    permaflow_holds: TableReference<crate::generated::memory::StoredPermaflowHold>,
    launch_start_permits: TableReference<crate::generated::memory::StoredLaunchStartPermit>,
    held_launches: TableReference<crate::generated::memory::StoredHeldLaunch>,
    closed_requests: TableReference<closed_request::ClosedRequest>,
    queue_delivery: QueueDeliveryTables,
    attempt_memberships: attempt_membership::AttemptMembershipTables,
    /// How many attempts were read by key, for the counted read tests.
    #[cfg(test)]
    attempt_reads: std::sync::atomic::AtomicUsize,
    send_outcomes: SendOutcomeTables,
    logical_deliveries: LogicalDeliveryTables,
    heartbeat_standings: TableReference<StoredHeartbeatStanding>,
    harness_resets: TableReference<harness_reset::StoredHarnessReset>,
    seat_births: TableReference<crate::generated::memory::SeatBirth>,
    handovers: TableReference<handover::HandoverMemory>,
    pub(crate) handover_reminders: TableReference<handover_reminders::HandoverReminder>,
    pub(crate) handover_write_gate: Mutex<()>,
    pub(crate) handover_observations: crate::handover_observation::HandoverRetirementObservations,
    #[cfg(test)]
    pub(crate) fail_next_handover_removal: Mutex<bool>,
    #[cfg(test)]
    pub(crate) fail_next_closed_handover_read: Mutex<bool>,
    #[cfg(test)]
    pub(crate) fail_next_retirement_completion_read: Mutex<bool>,
    /// The test build's crash and refusal switches.
    #[cfg(test)]
    pub(crate) faults: crate::test_faults::StoreFaults,
    pub launch_changes: LaunchChanges,
    /// Announced at every change a reminder's due time or a handover
    /// warning can follow: a reminder held or closed, a context size
    /// recorded, a handover generation closed, a Configure, and the stop.
    /// The reminding thread waits on it, bounded by the next due time.
    pub reminder_changes: LaunchChanges,
    /// Announced at each commit that changes a metaflow's row or its
    /// declaration, once a metaflow subscriber asked Memory for it, and at
    /// the stop. Metaflow subscribers wait on it.
    pub metaflow_changes: LaunchChanges,
    /// Whether Memory announces `metaflow_changes`: subscribed once, at the
    /// first metaflow subscriber.
    pub(crate) metaflow_watch: Mutex<bool>,
    pub(crate) recipient_retries: Arc<recipient_retries::RecipientRetries>,
    pub(crate) delivery_retirements: Arc<delivery_retirement::DeliveryRetirements>,
}

impl ExportsDatabase for FlowStore {
    fn export(&self, destination: &Path) -> sema_engine::Result<sema_engine::SnapshotIdentifier> {
        self.engine.export(destination)
    }
}

pub(crate) trait ExportsDatabase {
    fn export(&self, destination: &Path) -> sema_engine::Result<sema_engine::SnapshotIdentifier>;
}

impl ReadsRequestPolicy for FlowStore {
    fn seed_request_policy(&self) -> Result<(), StoreError> {
        let rows = self.engine.match_records(QueryPlan::all(
            self.meta_configuration_tables.request_policy,
        ))?;
        match rows.records() {
            [] => self
                .engine
                .assert(Assertion::new(
                    self.meta_configuration_tables.request_policy,
                    StoredMetaRequestPolicyConfiguration {
                        draw_bound: meta_signal_flow::DrawBound(SEEDED_REQUEST_ID_DRAWS),
                        try_bound: meta_signal_flow::TryBound(SEEDED_ANNOUNCEMENT_TRIES),
                    },
                ))
                .map(drop)
                .map_err(StoreError::from),
            [stored]
                if stored.draw_bound >= meta_signal_flow::DrawBound(1)
                    && stored.try_bound >= meta_signal_flow::TryBound(1) =>
            {
                Ok(())
            }
            _ => Err(StoreError::StateInvariant),
        }
    }

    fn request_id_draws(&self) -> Result<usize, StoreError> {
        let rows = self.engine.match_records(QueryPlan::all(
            self.meta_configuration_tables.request_policy,
        ))?;
        match rows.records() {
            [stored] if stored.draw_bound >= meta_signal_flow::DrawBound(1) => {
                usize::try_from(stored.draw_bound.0).map_err(|_| StoreError::StateInvariant)
            }
            _ => Err(StoreError::StateInvariant),
        }
    }
}

/// The waits, the ancestry limit, the readiness line window and the text of a
/// Task's reminder a Memory holds once opened: each row Configure has not
/// declared is written with the value the code held before it was
/// configuration.
trait SeedsLaunchConfiguration {
    /// The one commit that seeds every row the Memory lacks, none when it
    /// holds them all.
    fn launch_seed(
        engine: &Engine,
        tables: &MetaConfigurationTables,
    ) -> Result<Option<sema_engine::AtomicCommit>, StoreError>;
    fn seed_launch_configuration(&self) -> Result<(), StoreError>;
}

impl SeedsLaunchConfiguration for FlowStore {
    fn launch_seed(
        engine: &Engine,
        tables: &MetaConfigurationTables,
    ) -> Result<Option<sema_engine::AtomicCommit>, StoreError> {
        let wait_rows = engine.match_records(QueryPlan::all(tables.waits))?;
        let ancestry_rows = engine.match_records(QueryPlan::all(tables.ancestry))?;
        let mut commit = engine.begin_atomic_commit();
        let readiness_rows = engine.match_records(QueryPlan::all(tables.readiness))?;
        let task_reminder_rows = engine.match_records(QueryPlan::all(tables.task_reminder))?;
        let mut seeded = false;
        for wait_name in <meta_signal_flow::WaitName as NamesWaitRow>::EVERY {
            let milliseconds = wait_name.seeded_milliseconds();
            if !wait_rows
                .records()
                .iter()
                .any(|stored| stored.step_wait.wait_name == wait_name)
            {
                commit = commit.assert(
                    tables.waits,
                    StoredMetaWaitConfiguration {
                        step_wait: meta_signal_flow::StepWait {
                            wait_name,
                            duration: meta_signal_flow::Duration(milliseconds),
                        },
                    },
                );
                seeded = true;
            }
        }
        if ancestry_rows.records().is_empty() {
            commit = commit.assert(
                tables.ancestry,
                StoredMetaAncestryConfiguration {
                    ancestor_bound: meta_signal_flow::AncestorBound(SEEDED_ANCESTRY_LIMIT),
                },
            );
            seeded = true;
        }
        if readiness_rows.records().is_empty() {
            commit = commit.assert(
                tables.readiness,
                StoredMetaReadinessConfiguration {
                    line_bound: meta_signal_flow::LineBound(SEEDED_READINESS_LINES),
                },
            );
            seeded = true;
        }
        if task_reminder_rows.records().is_empty() {
            commit = commit.assert(
                tables.task_reminder,
                StoredMetaTaskReminderConfiguration {
                    task_reminder_text: <meta_signal_flow::TaskReminderText as reminder::SeedsTaskReminderText>::initial(),
                },
            );
            seeded = true;
        }
        Ok(seeded.then_some(commit))
    }

    fn seed_launch_configuration(&self) -> Result<(), StoreError> {
        if let Some(commit) = Self::launch_seed(&self.engine, &self.meta_configuration_tables)? {
            self.engine.commit_atomic(commit)?;
        }
        Ok(())
    }
}

pub(crate) trait TracksHeartbeat {
    fn heartbeat_standings(&self) -> Result<Vec<StoredHeartbeatStanding>, StoreError>;
    fn replace_heartbeat_standings(
        &self,
        standings: Vec<StoredHeartbeatStanding>,
    ) -> Result<(), StoreError>;
}
impl TracksHeartbeat for FlowStore {
    fn heartbeat_standings(&self) -> Result<Vec<StoredHeartbeatStanding>, StoreError> {
        Ok(self
            .engine
            .match_records(QueryPlan::all(self.heartbeat_standings))?
            .records()
            .to_vec())
    }
    fn replace_heartbeat_standings(
        &self,
        standings: Vec<StoredHeartbeatStanding>,
    ) -> Result<(), StoreError> {
        let held = self.heartbeat_standings()?;
        let mut commit = self.engine.begin_atomic_commit();
        for row in &held {
            if !standings
                .iter()
                .any(|next| next.record_key() == row.record_key())
            {
                commit = commit.retract(self.heartbeat_standings, row.record_key());
            }
        }
        for row in standings {
            commit = match held.iter().find(|old| old.record_key() == row.record_key()) {
                Some(old) if old == &row => commit,
                Some(_) => commit.mutate(self.heartbeat_standings, row),
                None => commit.assert(self.heartbeat_standings, row),
            };
        }
        self.engine.commit_atomic(commit)?;
        Ok(())
    }
}

#[cfg(test)]
pub(crate) trait SetsNativeOwnerEnvironmentForTests {
    fn set_native_owner_environment_for_tests(&mut self, environment: NativeOwnerEnvironment);
}

#[cfg(test)]
impl SetsNativeOwnerEnvironmentForTests for FlowStore {
    fn set_native_owner_environment_for_tests(&mut self, environment: NativeOwnerEnvironment) {
        self.native_owner_environment_reader = Arc::new(FixedNativeOwnerEnvironment(environment));
    }
}

#[cfg(test)]
pub(crate) trait SetsRequestIdDrawerForTests {
    fn set_request_id_drawer_for_tests(
        &mut self,
        drawer: Arc<dyn logical_delivery::DrawsRequestId>,
    );
}

#[cfg(test)]
impl SetsRequestIdDrawerForTests for FlowStore {
    fn set_request_id_drawer_for_tests(
        &mut self,
        drawer: Arc<dyn logical_delivery::DrawsRequestId>,
    ) {
        self.request_id_drawer = drawer;
    }
}

/// Every configuration family a store opened for configuration only
/// holds: the Configuration snapshot but for the counters, which only the
/// running store holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfiguredFamilies {
    pub nexus: ConfigureNexus,
    pub models: Vec<ConfigureModel>,
    pub model_efforts: Vec<meta_signal_flow::ModelEffort>,
    pub thresholds: Vec<ConfigureThreshold>,
    pub send_servers: Vec<ConfigureSendServer>,
    pub metaflows: Vec<ConfigureMetaflow>,
    pub investigation: Option<Address>,
    pub default_minutes: i64,
    pub configured_harness_flags: Vec<ConfigureHarnessFlags>,
    pub heartbeat: Option<HeartbeatConfig>,
    pub protected_addresses: Vec<Address>,
    pub harness_hook: meta_signal_flow::HarnessHookConfiguration,
    pub context_warning_policies: Vec<meta_signal_flow::ContextWarningPolicy>,
    pub harness_hook_events: Vec<meta_signal_flow::HarnessHookEvent>,
    pub handover_policies: meta_signal_flow::HandoverPoliciesConfiguration,
    pub handover_archive: meta_signal_flow::HandoverArchiveConfiguration,
    pub handover_count: meta_signal_flow::HandoverCountConfiguration,
    pub publication_deadline: meta_signal_flow::Duration,
    pub successor_recovery_text: meta_signal_flow::SuccessorRecoveryText,
    pub request_id_draws: meta_signal_flow::DrawBound,
    pub announcement_tries: meta_signal_flow::TryBound,
    pub ended_turn_retention: meta_signal_flow::TurnRetentionBound,
    pub waits: Vec<meta_signal_flow::StepWait>,
    pub ancestry_limit: meta_signal_flow::AncestorBound,
    pub readiness_lines: meta_signal_flow::LineBound,
    pub task_reminder_text: meta_signal_flow::TaskReminderText,
    pub codex_endpoints: Vec<meta_signal_flow::CodexEndpointRecord>,
    pub codex_endpoint_selections: Vec<meta_signal_flow::CodexEndpointSelection>,
    pub default_codex_endpoint: Option<meta_signal_flow::CodexEndpointKey>,
}

pub trait CompletesSnapshot {
    /// The Configuration snapshot these families make with the counters.
    fn with_counters(self, counters: ConfigureCounters) -> ConfigurationSnapshot;
}

impl CompletesSnapshot for ConfiguredFamilies {
    fn with_counters(self, counters: ConfigureCounters) -> ConfigurationSnapshot {
        ConfigurationSnapshot {
            successor_recovery_text: self.successor_recovery_text,
            configured_nexus: meta_signal_flow::ConfiguredNexus(self.nexus),
            configured_models: meta_signal_flow::ConfiguredModels(self.models),
            configured_model_efforts: meta_signal_flow::ConfiguredModelEfforts(self.model_efforts),
            configured_thresholds: meta_signal_flow::ConfiguredThresholds(self.thresholds),
            configured_send_servers: meta_signal_flow::ConfiguredSendServers(self.send_servers),
            configured_metaflows: meta_signal_flow::ConfiguredMetaflows(self.metaflows),
            configured_investigation: meta_signal_flow::ConfiguredInvestigation(self.investigation),
            configured_default_minutes: meta_signal_flow::ConfiguredDefaultMinutes(
                flow_ethos::Minutes(self.default_minutes),
            ),
            configured_harness_flags: meta_signal_flow::ConfiguredHarnessFlags(
                self.configured_harness_flags,
            ),
            configured_heartbeat: meta_signal_flow::ConfiguredHeartbeat(self.heartbeat),
            configured_protected_addresses: meta_signal_flow::ConfiguredProtectedAddresses(
                self.protected_addresses,
            ),
            configured_handover_policies: meta_signal_flow::ConfiguredHandoverPolicies(
                self.handover_policies,
            ),
            configured_handover_archive: meta_signal_flow::ConfiguredHandoverArchive(
                self.handover_archive,
            ),
            configured_handover_count: meta_signal_flow::ConfiguredHandoverCount(
                self.handover_count,
            ),
            configured_publication_deadline: meta_signal_flow::ConfiguredPublicationDeadline(
                self.publication_deadline,
            ),
            configured_counters: meta_signal_flow::ConfiguredCounters(counters),
            configured_request_id_draws: meta_signal_flow::ConfiguredRequestIdDraws(
                self.request_id_draws,
            ),
            configured_announcement_tries: meta_signal_flow::ConfiguredAnnouncementTries(
                self.announcement_tries,
            ),
            configured_harness_hook: meta_signal_flow::ConfiguredHarnessHook(self.harness_hook),
            configured_context_warning_policies: meta_signal_flow::ConfiguredContextWarningPolicies(
                self.context_warning_policies,
            ),
            configured_harness_hook_events: meta_signal_flow::ConfiguredHarnessHookEvents(
                self.harness_hook_events,
            ),
            configured_ended_turn_retention: meta_signal_flow::ConfiguredEndedTurnRetention(
                self.ended_turn_retention,
            ),
            configured_waits: meta_signal_flow::ConfiguredWaits(self.waits),
            configured_ancestry_limit: meta_signal_flow::ConfiguredAncestryLimit(
                self.ancestry_limit,
            ),
            configured_readiness_lines: meta_signal_flow::ConfiguredReadinessLines(
                self.readiness_lines,
            ),
            task_reminder_text: self.task_reminder_text,
            configured_codex_endpoints: meta_signal_flow::ConfiguredCodexEndpoints(
                self.codex_endpoints,
            ),
            configured_codex_endpoint_selections:
                meta_signal_flow::ConfiguredCodexEndpointSelections(self.codex_endpoint_selections),
            configured_default_codex_endpoint: meta_signal_flow::ConfiguredDefaultCodexEndpoint(
                self.default_codex_endpoint,
            ),
        }
    }
}

/// The one-request configuration listener's view of the same Sema store.
/// It registers only the rows Configure owns and never seeds the rest of
/// Flow state or settles launches/deliveries.
/// Keeping this Engine alive holds redb's exclusive writer lock while that
/// listener owns the meta socket.
pub struct ConfigurationOnlyStore {
    engine: WritingEngine,
    configuration: TableReference<FlowStoreConfiguration>,
    runtime_configuration: TableReference<RuntimeConfiguration>,
    delivery_configuration: TableReference<DeliveryConfiguration>,
    meta_configuration_tables: MetaConfigurationTables,
}

pub trait ConfiguresOnlyStore: Sized {
    fn open(path: &Path) -> Result<Self, StoreError>;
    /// The open itself, on the store at `path` and in its place.
    fn open_in_place(path: &Path) -> Result<Self, StoreError>;
    fn configuration_snapshot(&self) -> Result<Option<ConfiguredFamilies>, StoreError>;
    fn configure_change(
        &self,
        change: ConfigurationChange,
    ) -> Result<ConfigurationCommit, StoreError>;
    fn configuration(&self, defaults: &DefaultConfiguration) -> Result<Configuration, StoreError>;
    fn configure(&self, configuration: Configuration) -> Result<Configuration, StoreError>;
}

impl ConfiguresOnlyStore for ConfigurationOnlyStore {
    /// Opens the same versioned store as normal startup without invoking its
    /// seeding or settlement path. A store this Flow did not write, an
    /// earlier Flow's among them, is refused before anything is written.
    fn open(path: &Path) -> Result<Self, StoreError> {
        StagedOpen::run_configuration(path, |copy| Self::open_in_place(copy).map(drop))?;
        Self::open_in_place(path)
    }

    fn open_in_place(path: &Path) -> Result<Self, StoreError> {
        let recognized = FlowStore::recognize_flow_memory(path)?;
        let state_descriptor = FlowStoreState::descriptor();
        let configuration_descriptor = TableDescriptor::new(
            FLOW_CONFIGURATION_TABLE_NAME,
            FamilyName::new("flow-nexus-configuration"),
            SchemaHash::for_label("flow-nexus-configuration-v1"),
        );
        let runtime_configuration_descriptor = TableDescriptor::new(
            FLOW_RUNTIME_CONFIGURATION_TABLE_NAME,
            FamilyName::new("flow-nexus-runtime-configuration"),
            SchemaHash::for_label("flow-nexus-runtime-configuration-v1"),
        );
        let delivery_configuration_descriptor = TableDescriptor::<DeliveryConfiguration>::new(
            delivery::DELIVERY_CONFIGURATION_TABLE_NAME,
            FamilyName::new("flow-nexus-delivery-configuration"),
            DeliveryConfiguration::schema_hash(),
        );
        let meta_nexus_descriptor = StoredMetaNexusConfiguration::descriptor();
        let meta_models_descriptor = StoredMetaModelConfiguration::descriptor();
        let meta_thresholds_descriptor = StoredMetaThresholdConfiguration::descriptor();
        let meta_investigation_descriptor = StoredMetaInvestigationConfiguration::descriptor();
        let meta_handover_descriptor = <handover_configuration::StoredHandoverConfiguration as handover_configuration::DescribesHandoverConfiguration>::descriptor();
        let meta_default_minutes_descriptor = StoredMetaDefaultMinutesConfiguration::descriptor();
        let meta_request_policy_descriptor = StoredMetaRequestPolicyConfiguration::descriptor();
        let meta_harness_flags_descriptor = StoredMetaHarnessFlagsConfiguration::descriptor();
        let meta_heartbeat_descriptor = StoredMetaHeartbeatConfiguration::descriptor();
        let meta_protected_addresses_descriptor =
            StoredMetaProtectedAddressConfiguration::descriptor();
        let meta_harness_hook_descriptor = StoredMetaHarnessHookConfiguration::descriptor();
        let socket_link_descriptor = socket_links::StoredSocketLinks::descriptor();
        let faculties_descriptor =
            <faculties::StoredFaculty as faculties::DescribesFacultyTables>::descriptor();
        let faculty_settings_descriptor =
            <faculties::StoredFacultySettings as faculties::DescribesFacultyTables>::descriptor();
        let harness_features_descriptor = <harness_features::StoredHarnessFeatures as harness_features::DescribesHarnessFeatureTables>::descriptor();
        let plain_send_priority_descriptor = <plain_send_priority::StoredPlainSendPriority as plain_send_priority::DescribesPlainSendPriorityTable>::descriptor();
        let meta_turn_retention_descriptor = StoredMetaTurnRetentionConfiguration::descriptor();
        let meta_waits_descriptor = StoredMetaWaitConfiguration::descriptor();
        let meta_ancestry_descriptor = StoredMetaAncestryConfiguration::descriptor();
        let meta_readiness_descriptor = StoredMetaReadinessConfiguration::descriptor();
        let meta_task_reminder_descriptor = StoredMetaTaskReminderConfiguration::descriptor();
        let codex_endpoint_settings_descriptor = StoredCodexEndpointSetting::descriptor();
        let codex_reset_endpoint_descriptor = StoredCodexResetEndpoint::descriptor();
        let meta_send_servers_descriptor = <send_server::StoredMetaSendServerConfiguration as send_server::DescribesSendServerTable>::descriptor();
        let meta_metaflows_descriptor = <metaflow_declaration::StoredMetaMetaflowConfiguration as metaflow_declaration::DescribesMetaflowDeclarationTable>::descriptor();
        // Family identities are part of the open request, so Engine validates
        // them before its first durable write. Existing paths have already
        // passed the read-only Memory identity check above.
        let mut engine = Engine::open(
            EngineOpen::new(path, SchemaVersion::new(FLOW_SCHEMA_VERSION))
                .with_family(&state_descriptor)
                .with_family(&configuration_descriptor)
                .with_family(&runtime_configuration_descriptor)
                .with_family(&delivery_configuration_descriptor)
                .with_family(&meta_nexus_descriptor)
                .with_family(&meta_models_descriptor)
                .with_family(&meta_thresholds_descriptor)
                .with_family(&meta_send_servers_descriptor)
                .with_family(&meta_investigation_descriptor)
                .with_family(&meta_default_minutes_descriptor)
                .with_family(&meta_request_policy_descriptor)
                .with_family(&meta_harness_flags_descriptor)
                .with_family(&meta_heartbeat_descriptor)
                .with_family(&meta_protected_addresses_descriptor)
                .with_family(&meta_harness_hook_descriptor)
                .with_family(&socket_link_descriptor)
                .with_family(&faculties_descriptor)
                .with_family(&faculty_settings_descriptor)
                .with_family(&harness_features_descriptor)
                .with_family(&plain_send_priority_descriptor)
                .with_family(&meta_turn_retention_descriptor)
                .with_family(&meta_waits_descriptor)
                .with_family(&meta_ancestry_descriptor)
                .with_family(&meta_readiness_descriptor)
                .with_family(&meta_task_reminder_descriptor)
                .with_family(&codex_endpoint_settings_descriptor)
                .with_family(&codex_reset_endpoint_descriptor)
                .with_family(&meta_metaflows_descriptor)
                .with_family(&meta_handover_descriptor),
        )?;
        engine.reject_marked()?;
        // A running store 0.78 or 0.79 wrote is upgraded here as it is on the
        // running open: stamped 0.80, it would otherwise be refused at its old
        // identities.
        <FlowStore as feature_name_upgrade::UpgradesBeforeFeatureNames>::upgrade_before_feature_names(
            &mut engine,
        )?;
        <FlowStore as registration_role_upgrade::UpgradesBeforeRegistrationRole>::upgrade_before_registration_role(
            &mut engine,
        )?;
        <FlowStore as refusal_shape_upgrade::UpgradesBeforeRefusalShape>::upgrade_before_refusal_shape(
            &mut engine,
        )?;
        <FlowStore as faculty_struct_upgrade::UpgradesBeforeFacultyStruct>::upgrade_before_faculty_struct(
            &mut engine,
        )?;
        let state = engine.register_table(state_descriptor)?;
        let configuration = engine.register_table(configuration_descriptor)?;
        let runtime_configuration = engine.register_table(runtime_configuration_descriptor)?;
        let delivery_configuration = engine.register_table(delivery_configuration_descriptor)?;
        let nexus = engine.register_table(meta_nexus_descriptor)?;
        let meta_configuration_tables = MetaConfigurationTables {
            context_warnings: ContextWarningConfigurationTables::register(
                &mut engine,
                if recognized {
                    HookConfigurationOrigin::ExistingStore
                } else {
                    HookConfigurationOrigin::NewStore
                },
            )?,
            handover: engine.register_table(meta_handover_descriptor)?,
            nexus,
            models: engine.register_table(meta_models_descriptor)?,
            model_efforts: StoredModelEffort::register(&mut engine)?,
            model_effort_choices: StoredModelEffortChoices::register(&mut engine)?,
            thresholds: engine.register_table(meta_thresholds_descriptor)?,
            send_servers: engine.register_table(meta_send_servers_descriptor)?,
            investigation: engine.register_table(meta_investigation_descriptor)?,
            default_minutes: engine.register_table(meta_default_minutes_descriptor)?,
            request_policy: engine.register_table(meta_request_policy_descriptor)?,
            harness_flags: engine.register_table(meta_harness_flags_descriptor)?,
            heartbeat: engine.register_table(meta_heartbeat_descriptor)?,
            protected_addresses: engine.register_table(meta_protected_addresses_descriptor)?,
            harness_hook: engine.register_table(meta_harness_hook_descriptor)?,
            socket_links: engine.register_table(socket_link_descriptor)?,
            faculties: engine.register_table(faculties_descriptor)?,
            faculty_settings: engine.register_table(faculty_settings_descriptor)?,
            harness_features: engine.register_table(harness_features_descriptor)?,
            plain_send_priority: engine.register_table(plain_send_priority_descriptor)?,
            turn_retention: engine.register_table(meta_turn_retention_descriptor)?,
            waits: engine.register_table(meta_waits_descriptor)?,
            ancestry: engine.register_table(meta_ancestry_descriptor)?,
            readiness: engine.register_table(meta_readiness_descriptor)?,
            task_reminder: engine.register_table(meta_task_reminder_descriptor)?,
            codex_endpoint_settings: engine.register_table(codex_endpoint_settings_descriptor)?,
            codex_reset_endpoint: engine.register_table(codex_reset_endpoint_descriptor)?,
            metaflows: engine.register_table(meta_metaflows_descriptor)?,
        };
        if !recognized {
            engine.assert(Assertion::new(
                state,
                FlowStoreState {
                    next_flow_number: NextFlowNumber(1),
                    nexus_version: FlowStoreState::writer(),
                },
            ))?;
            engine.assert(Assertion::new(
                meta_configuration_tables.handover,
                <handover_configuration::StoredHandoverConfiguration as handover_configuration::DefaultsToUnconfigured>::unconfigured(),
            ))?;
        }
        let policy_rows =
            engine.match_records(QueryPlan::all(meta_configuration_tables.request_policy))?;
        match policy_rows.records() {
            [] => {
                engine.assert(Assertion::new(
                    meta_configuration_tables.request_policy,
                    StoredMetaRequestPolicyConfiguration {
                        draw_bound: meta_signal_flow::DrawBound(SEEDED_REQUEST_ID_DRAWS),
                        try_bound: meta_signal_flow::TryBound(SEEDED_ANNOUNCEMENT_TRIES),
                    },
                ))?;
            }
            [stored]
                if stored.draw_bound >= meta_signal_flow::DrawBound(1)
                    && stored.try_bound >= meta_signal_flow::TryBound(1) => {}
            _ => return Err(StoreError::StateInvariant),
        }
        if let Some(commit) = <FlowStore as SeedsLaunchConfiguration>::launch_seed(
            &engine,
            &meta_configuration_tables,
        )? {
            engine.commit_atomic(commit)?;
        }
        Ok(Self {
            engine: WritingEngine::new(engine, Some(state)),
            configuration,
            runtime_configuration,
            delivery_configuration,
            meta_configuration_tables,
        })
    }

    fn configuration_snapshot(&self) -> Result<Option<ConfiguredFamilies>, StoreError> {
        FlowStore::meta_configuration_snapshot(&self.engine, &self.meta_configuration_tables)
    }

    /// A store opened for configuration only runs no context composer: a
    /// module an Amend adds cannot be resolved there.
    fn configure_change(
        &self,
        change: ConfigurationChange,
    ) -> Result<ConfigurationCommit, StoreError> {
        FlowStore::configure_meta_change(
            &self.engine,
            &self.meta_configuration_tables,
            change,
            &crate::context::NoContextComposer,
        )
    }

    /// Reads either a wholly unconfigured store (using its declared defaults
    /// without writing them) or all three committed configuration records.
    /// A partial or duplicated configuration refuses service.
    fn configuration(&self, defaults: &DefaultConfiguration) -> Result<Configuration, StoreError> {
        let socket = self
            .engine
            .match_records(QueryPlan::all(self.configuration))?
            .records()
            .to_vec();
        let runtime = self
            .engine
            .match_records(QueryPlan::all(self.runtime_configuration))?
            .records()
            .to_vec();
        let delivery = self
            .engine
            .match_records(QueryPlan::all(self.delivery_configuration))?
            .records()
            .to_vec();
        match (socket.as_slice(), runtime.as_slice(), delivery.as_slice()) {
            ([], [], []) => Ok(defaults.configuration()),
            ([socket], [runtime], [delivery])
                if socket.record_key() == defaults.socket_configuration().record_key()
                    && runtime.record_key() == defaults.runtime_configuration().record_key()
                    && delivery.record_key() == defaults.delivery_configuration().record_key() =>
            {
                Ok(socket.clone().with_runtime(runtime, delivery))
            }
            _ => Err(StoreError::StateInvariant),
        }
    }

    /// Commits socket, runtime, and delivery configuration together. Fresh
    /// stores assert the three records; configured stores replace them. A
    /// partial/duplicated prior state is refused before any write.
    fn configure(&self, configuration: Configuration) -> Result<Configuration, StoreError> {
        let socket_rows = self
            .engine
            .match_records(QueryPlan::all(self.configuration))?
            .records()
            .to_vec();
        let runtime_rows = self
            .engine
            .match_records(QueryPlan::all(self.runtime_configuration))?
            .records()
            .to_vec();
        let delivery_rows = self
            .engine
            .match_records(QueryPlan::all(self.delivery_configuration))?
            .records()
            .to_vec();
        let socket = FlowStoreConfiguration::from(&configuration);
        let runtime = RuntimeConfiguration::from(&configuration);
        let delivery = DeliveryConfiguration::from(&configuration);
        let commit =
            if socket_rows.is_empty() && runtime_rows.is_empty() && delivery_rows.is_empty() {
                self.engine
                    .begin_atomic_commit()
                    .assert(self.configuration, socket)
                    .assert(self.runtime_configuration, runtime)
                    .assert(self.delivery_configuration, delivery)
            } else if socket_rows.len() == 1
                && runtime_rows.len() == 1
                && delivery_rows.len() == 1
                && socket_rows[0].record_key() == socket.record_key()
                && runtime_rows[0].record_key() == runtime.record_key()
                && delivery_rows[0].record_key() == delivery.record_key()
            {
                self.engine
                    .begin_atomic_commit()
                    .mutate(self.configuration, socket)
                    .mutate(self.runtime_configuration, runtime)
                    .mutate(self.delivery_configuration, delivery)
            } else {
                return Err(StoreError::StateInvariant);
            };
        self.engine.commit_atomic(commit)?;
        Ok(configuration)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingLaunch {
    pub flow_id: String,
    pub origin: Origin,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FlowRegistration {
    Registered(Box<FlowNode>),
    ConflictingBinding,
}

/// A witnessed existing seat and its Address became one durable binding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ExistingSeatAdoption {
    Bound(Box<FlowNode>),
    Refused(meta_signal_flow::FlowBindingRefusalReason),
}

/// Evidence taken at the new native Claude process, not inferred from a
/// terminal Flow row or from the caller's requested UUID alone.
pub(crate) struct ResumedClaudeSeat {
    pub(crate) process: Process,
    pub(crate) activity: crate::generated::memory::SeatActivity,
}

/// The constructor is a trait operation so the Nexus's storage boundary is
/// part of its ontology rather than an unclassified helper.
pub trait OpensFlowStore {
    /// Opens the store; a new store persists the given defaults and a
    /// populated store resumes what it holds.
    fn open_seeded(path: &Path, defaults: &DefaultConfiguration) -> Result<Self, StoreError>
    where
        Self: Sized;

    /// Opens a recognized Flow Memory store, configured or not yet, without
    /// seeding defaults or settling prior work. A store an earlier Flow
    /// wrote is refused, never upgraded.
    fn open_configured(path: &Path) -> Result<Self, StoreError>
    where
        Self: Sized;

    /// The configured open itself, on the store at `path` and in its place.
    fn open_configured_in_place(path: &Path) -> Result<Self, StoreError>
    where
        Self: Sized;

    fn open(path: &Path) -> Result<Self, StoreError>
    where
        Self: Sized,
    {
        Self::open_seeded(path, &DefaultConfiguration::from_environment())
    }
}

/// The only ordinary-socket operation that reaches durable Flow state.
pub trait AppliesFlowQuery {
    fn apply(&self, query: Input) -> Result<Output, StoreError>;
}

/// Reserves a flow identity before a launcher asks the daemon for a thread.
pub trait ReservesPendingStart {
    fn reserve_pending_start(&self, query: Input) -> Result<Option<PendingLaunch>, StoreError>;
}

/// Records the daemon thread immediately after `thread/start` has accepted it.
pub trait RecordsPendingThread {
    fn record_pending_thread(
        &self,
        pending: &PendingLaunch,
        thread_id: String,
    ) -> Result<bool, StoreError>;
}

/// Marks a known pending launch active only after its first turn was accepted.
pub trait ConfirmsStartedFlow {
    fn confirm_started(&self, flow_id: &str) -> Result<Output, StoreError>;
}

/// Configuration is durable policy and shares the Nexus's sole `.sema` store.
pub trait ConfiguresFlowStore {
    fn configuration(&self) -> Result<Configuration, StoreError>;
    fn configure(&self, configuration: Configuration) -> Result<(), StoreError>;
    fn runtime_configuration(&self) -> Result<RuntimeConfiguration, StoreError>;
    fn configure_runtime(&self, configuration: RuntimeConfiguration) -> Result<(), StoreError>;
}

pub trait RegistersFlowIdentity {
    /// Registers a flow whose role is not known (the meta RegisterFlow).
    fn register_flow(&self, flow_node: FlowNode) -> Result<FlowRegistration, StoreError>;
    /// Registers a launched flow with the role its launch profile named.
    fn register_flow_in_role(
        &self,
        flow_node: FlowNode,
        role: CallerIdentity,
    ) -> Result<FlowRegistration, StoreError>;
}

/// Imports one already-running native flow without claiming a launch receipt.
pub(crate) trait RegistersExistingFlow {
    fn adopt_existing_flow(
        &self,
        flow_node: FlowNode,
        role: CallerIdentity,
        address: Address,
        binding: &meta_signal_flow::FlowBinding,
        resumed_claude: Option<ResumedClaudeSeat>,
        responder_endpoint: Option<signal_flow::EndpointPath>,
    ) -> Result<ExistingSeatAdoption, StoreError>;
}

/// The role each flow was bound or launched in, and the flows a Herdr pane
/// holds: what ResolveCaller reads.
pub trait ReadsFlowRoles {
    fn role(&self, flow_id: &str) -> Result<Option<CallerIdentity>, StoreError>;
    /// The routable flows whose recorded route names this session and pane.
    fn flows_in_pane(
        &self,
        herdr_session_name: &str,
        herdr_pane_id: &str,
    ) -> Result<Vec<FlowNode>, StoreError>;
}

/// Reserves one correlation ID and its exact composed-prompt fingerprint.
pub trait ReservesLaunchAttempt {
    fn reserve_launch_attempt(
        &self,
        launch: &ComposedLaunch,
        origin: Origin,
    ) -> Result<LaunchAttemptReservation, StoreError>;
}

/// Journals the intent to create an external native seat before any pane write.
pub trait RecordsNativeLaunchIntent {
    fn record_native_launch_intent(&self, intent: NativeLaunchIntent) -> Result<bool, StoreError>;
}

/// Journals the exact native/Herdr tuple observed after the external launch.
pub trait RecordsNativeLaunchBinding {
    fn record_native_launch_binding(
        &self,
        binding: NativeLaunchBinding,
    ) -> Result<bool, StoreError>;
}

/// Journals the registration acknowledgement only when it exactly matches the binding.
pub trait RecordsRegistrationAcknowledgement {
    fn record_registration_acknowledgement(
        &self,
        acknowledgement: RegistrationAcknowledgement,
    ) -> Result<bool, StoreError>;
}

/// Persists the one-shot prompt intent before the adapter may write the prompt.
pub trait RecordsPromptDeliveryIntent {
    fn record_prompt_delivery_intent(
        &self,
        intent: PromptDeliveryIntent,
    ) -> Result<bool, StoreError>;
}

/// Persists either the authentic observed receipt or durable ambiguity.
pub trait RecordsPromptDeliveryResult {
    fn record_prompt_delivery_result(
        &self,
        result: PromptDeliveryResult,
    ) -> Result<bool, StoreError>;
}

/// Settles a launch request once; reads its settlement back.
pub trait RecordsLaunchOutcome {
    fn record_launch_outcome(
        &self,
        launch_request_id: &str,
        outcome: LaunchOutcome,
    ) -> Result<(), StoreError>;
    fn launch_outcome(&self, launch_request_id: &str) -> Result<Option<LaunchOutcome>, StoreError>;
}

/// Marks a launch request as the replacement of a predecessor.
pub trait RecordsReplacement {
    fn record_replacement(&self, replacement: Replacement) -> Result<(), StoreError>;
    fn withdraw_replacement(&self, launch_request_id: &str) -> Result<(), StoreError>;
    fn replacement(&self, launch_request_id: &str) -> Result<Option<Replacement>, StoreError>;
}

pub trait ReadsLaunchAttempt {
    fn launch_attempt(&self, launch_request_id: &str) -> Result<Option<LaunchAttempt>, StoreError>;
    /// The profile of a launch, which a later seat can be composed from
    /// again.
    fn composable_launch_profile(
        &self,
        launch_request_id: &str,
    ) -> Result<Option<LaunchProfile>, StoreError>;
    /// The launch requests whose native launch bound this Flow ID.
    fn launch_requests_bound_to(&self, flow_id: &str) -> Result<Vec<String>, StoreError>;
    /// Every attempt whose first prompt is ambiguous and that is unsettled.
    fn ambiguous_launch_attempts(&self) -> Result<Vec<LaunchAttempt>, StoreError>;
    /// Whether an attempt is still in flight: it has no outcome, and the
    /// flow its native launch bound, if any, has not ended. A launch whose
    /// flow was Stopped, Retired or Exited is settled by that end, whatever
    /// its first prompt showed; one not yet bound, or bound to a flow not
    /// yet registered, is in flight.
    fn launch_attempt_unsettled(&self, attempt: &LaunchAttempt) -> Result<bool, StoreError>;
}

/// Reads durable native Flow seat rows for internal lifecycle handling.
pub trait ReadsFlowRows {
    fn flow_node(&self, flow_id: &str) -> Result<Option<FlowNode>, StoreError>;
    fn flow_nodes(&self) -> Result<Vec<FlowNode>, StoreError>;
}

/// Changes lifecycle only after the corresponding Herdr operation succeeds.
pub trait RecordsFlowLifecycle {
    fn record_active(&self, flow_id: &str) -> Result<bool, StoreError>;
    fn record_stopped(&self, flow_id: &str) -> Result<bool, StoreError>;
    /// An owner retires the flow: it leaves Flow's receiving deliberately,
    /// whatever its pane is doing. Its row and its history stay. A flow that
    /// is already ended keeps the state it has — how it went is never
    /// rewritten, and no observation ever produces this one.
    fn record_retired(&self, flow_id: &str) -> Result<bool, StoreError>;
    /// The flow's own pane went away and Flow never closed it. Its row and
    /// its history stay, and it is live no longer. This is what a witnessed
    /// exit records — never Retired, which only authority writes.
    fn record_exited(&self, flow_id: &str) -> Result<bool, StoreError>;
}

/// A flow whose harness goes on in a new native session: Claude's /clear
/// ends one session and starts the next in the same harness. The FlowId
/// stays.
pub trait RebindsNativeSession {
    /// The live flow `flow_id`, bound to the session `previous`, is bound
    /// to `session` now: its row and its owner proof name the new session,
    /// in one write. False, and nothing written, when the flow is not live
    /// or is not bound to `previous`.
    fn rebind_native_session(
        &self,
        flow_id: &str,
        previous: &str,
        session: &str,
    ) -> Result<bool, StoreError>;
}

trait ReadsFlowStore {
    fn state(&self) -> Result<FlowStoreState, StoreError>;
    fn flow(&self, flow_id: &str) -> Result<Option<FlowRecord>, StoreError>;
    fn herdr_route(&self, flow_id: &str) -> Result<Option<FlowHerdrRouteRecord>, StoreError>;
    fn stored_configuration(&self) -> Result<FlowStoreConfiguration, StoreError>;
    fn stored_launch_attempt(
        &self,
        launch_request_id: &str,
    ) -> Result<Option<StoredLaunchAttempt>, StoreError>;
    fn resolve_recipient(&self, flow_id: &str) -> Result<Output, StoreError>;
}

trait WritesFlowStore {
    fn reserve_start(&self, flow_type: String, origin: Origin)
    -> Result<PendingLaunch, StoreError>;
    fn record_thread(&self, pending: &PendingLaunch, thread_id: String)
    -> Result<bool, StoreError>;
    fn confirm_start(&self, flow_id: &str) -> Result<Output, StoreError>;
    /// Writes the attempt's next state, keeping what its row knows of the
    /// context its seat started with.
    fn mutate_launch_attempt(&self, stored: StoredLaunchAttempt) -> Result<(), StoreError>;
}

impl OpensFlowStore for FlowStore {
    /// The first running open of a configuration-only store adds the
    /// running families on a staged copy that replaces the store only once
    /// the whole open has succeeded.
    fn open_configured(path: &Path) -> Result<Self, StoreError> {
        if !FlowStore::recognize_flow_memory(path)? {
            return Err(StoreError::NotConfigured);
        }
        StagedOpen::run(path, |copy| Self::open_configured_in_place(copy).map(drop))?;
        Self::open_configured_in_place(path)
    }

    fn open_configured_in_place(path: &Path) -> Result<Self, StoreError> {
        if !path.is_absolute() || path.file_name().is_none() {
            return Err(StoreError::InvalidStorePath);
        }
        if !path.exists() {
            return Err(StoreError::NotConfigured);
        }
        let file = MatrixFile::open(path)?;
        FlowStore::recognize_flow_memory_era(path)?.ok_or(StoreError::NotConfigured)?;
        file.verify_at(path)?;
        Self::open_running(RunningOpen::Normal(file))
    }

    fn open_seeded(path: &Path, defaults: &DefaultConfiguration) -> Result<Self, StoreError> {
        Self::open_seeded_store(path, defaults)
    }
}

trait OpensRunningMatrix: Sized {
    fn open_running(open: RunningOpen) -> Result<Self, StoreError>;
    fn open_seeded_store(path: &Path, defaults: &DefaultConfiguration) -> Result<Self, StoreError>;
}

impl OpensRunningMatrix for FlowStore {
    fn open_running(open: RunningOpen) -> Result<Self, StoreError> {
        let flows_descriptor = TableDescriptor::<FlowRecord>::new(
            FLOW_TABLE_NAME,
            FamilyName::new("flow-nexus-flow"),
            FlowRecord::schema_hash(),
        );
        let native_owner_proofs_descriptor = NativeOwnerProofRecord::descriptor();
        let responder_authority_descriptor = ResponderAuthority::descriptor();
        let codex_server_pin_descriptor = CodexServerPin::descriptor();
        let codex_endpoint_pin_descriptor = CodexEndpointPin::descriptor();
        let codex_thread_configuration_descriptor = CodexThreadConfigurationRow::descriptor();
        let state_descriptor = FlowStoreState::descriptor();
        let metaflows_descriptor = <FlowStore as DescribesMetaflowTable>::metaflow_descriptor();
        let metaflow_processes_descriptor = TableDescriptor::<StoredMetaflowProcess>::new(
            METAFLOW_PROCESS_TABLE_NAME,
            FamilyName::new("flow-nexus-metaflow-process"),
            StoredMetaflowProcess::schema_hash(),
        );
        let metaflow_locks_descriptor = TableDescriptor::<StoredMetaflowLock>::new(
            METAFLOW_LOCK_TABLE_NAME,
            FamilyName::new("flow-nexus-metaflow-lock"),
            StoredMetaflowLock::schema_hash(),
        );
        let configuration_descriptor = TableDescriptor::<FlowStoreConfiguration>::new(
            FLOW_CONFIGURATION_TABLE_NAME,
            FamilyName::new("flow-nexus-configuration"),
            SchemaHash::for_label("flow-nexus-configuration-v1"),
        );
        let runtime_configuration_descriptor = TableDescriptor::<RuntimeConfiguration>::new(
            FLOW_RUNTIME_CONFIGURATION_TABLE_NAME,
            FamilyName::new("flow-nexus-runtime-configuration"),
            SchemaHash::for_label("flow-nexus-runtime-configuration-v1"),
        );
        let herdr_routes_descriptor = TableDescriptor::<FlowHerdrRouteRecord>::new(
            FLOW_HERDR_ROUTE_TABLE_NAME,
            FamilyName::new("flow-nexus-herdr-route"),
            SchemaHash::for_label("flow-nexus-herdr-route-v1"),
        );
        let launch_attempts_descriptor =
            <StoredLaunchAttempt as feature_name_upgrade::DescribesLaunchAttemptTable>::descriptor(
            );
        let launch_panes_descriptor = TableDescriptor::<StoredLaunchPane>::new(
            FLOW_LAUNCH_PANE_TABLE_NAME,
            FamilyName::new("flow-nexus-launch-pane"),
            SchemaHash::for_label("flow-nexus-launch-pane-v1"),
        );
        let launch_outcomes_descriptor =
            <FlowStore as recovery_upgrade::DescribesLaunchOutcomeTables>::launch_outcome_descriptor();
        // The two obligation families are registered after the open, new or
        // existing.
        let pending_reaps_descriptor =
            <crate::generated::memory::PendingReap as pending_reap::DescribesPendingReapTable>::descriptor();
        let pending_handovers_descriptor =
            <crate::generated::memory::PendingHandover as pending_handover::DescribesPendingHandoverTable>::descriptor();
        let replacements_descriptor = TableDescriptor::<Replacement>::new(
            FLOW_REPLACEMENT_TABLE_NAME,
            FamilyName::new("flow-nexus-replacement"),
            SchemaHash::for_label("flow-nexus-replacement-v1"),
        );
        let roles_descriptor =
            <FlowStore as registration_role_upgrade::DescribesRegistrationRoleTable>::registration_role_descriptor();
        let delivery_descriptor = TableDescriptor::<delivery::StoredDelivery>::new(
            delivery::DELIVERY_TABLE_NAME,
            FamilyName::new("flow-nexus-delivery"),
            SchemaHash::for_label("flow-nexus-delivery-v1"),
        );
        let pane_lease_descriptor = TableDescriptor::<delivery::PaneLease>::new(
            delivery::PANE_LEASE_TABLE_NAME,
            FamilyName::new("flow-nexus-pane-lease"),
            SchemaHash::for_label("flow-nexus-pane-lease-v1"),
        );
        let delivery_configuration_descriptor = TableDescriptor::<DeliveryConfiguration>::new(
            delivery::DELIVERY_CONFIGURATION_TABLE_NAME,
            FamilyName::new("flow-nexus-delivery-configuration"),
            DeliveryConfiguration::schema_hash(),
        );
        let meta_nexus_descriptor = StoredMetaNexusConfiguration::descriptor();
        let meta_models_descriptor = StoredMetaModelConfiguration::descriptor();
        let meta_thresholds_descriptor = StoredMetaThresholdConfiguration::descriptor();
        let meta_investigation_descriptor = StoredMetaInvestigationConfiguration::descriptor();
        let meta_handover_descriptor = <handover_configuration::StoredHandoverConfiguration as handover_configuration::DescribesHandoverConfiguration>::descriptor();
        let compactions_descriptor =
            <compaction::Compaction as compaction::DescribesCompactionTable>::descriptor();
        let reminders_descriptor =
            <reminder::Reminder as reminder::DescribesReminderTable>::descriptor();
        let successor_intents_descriptor =
            <successor::SuccessorIntent as successor::DescribesSuccessorIntentTable>::descriptor();
        let events_descriptor = <events::FlowEvents as events::DescribesEventTable>::descriptor();
        let context_sizes_descriptor =
            <context::FlowContextSize as context::DescribesContextSizeTable>::descriptor();
        let address_holds_descriptor =
            <address_hold::AddressHold as address_hold::DescribesAddressHoldTable>::descriptor();
        let opened_threads_descriptor =
            <opened_thread::OpenedLaunchThread as opened_thread::DescribesOpenedThreadTable>::descriptor(
            );
        let send_calls_descriptor = <crate::generated::send_tool::SendCall as send_call::DescribesSendCallTable>::descriptor();
        let launch_cleanups_descriptor =
            <launch_cleanup::LaunchCleanup as launch_cleanup::DescribesLaunchCleanupTable>::descriptor();
        let queue_delivery_descriptors = QueueDeliveryTables::descriptors();
        let send_outcome_descriptors = SendOutcomeTables::descriptors();
        let logical_delivery_descriptors = LogicalDeliveryTables::descriptors();
        let request_policy_descriptor = StoredMetaRequestPolicyConfiguration::descriptor();
        let heartbeat_standing_descriptor = StoredHeartbeatStanding::descriptor();
        let harness_reset_descriptor =
            <FlowStore as harness_reset::DescribesHarnessResetTables>::harness_reset_descriptor();
        let seat_birth_descriptor =
            <FlowStore as harness_reset::DescribesHarnessResetTables>::seat_birth_descriptor();
        let mut tables = match open {
            RunningOpen::Normal(file) => {
                let mut engine_open = EngineOpen::new(file.pinned_path(), SchemaVersion::new(FLOW_SCHEMA_VERSION))
                .with_family(&state_descriptor)
                .with_family(&flows_descriptor)
                .with_family(&native_owner_proofs_descriptor)
                .with_family(&responder_authority_descriptor)
                .with_family(&codex_server_pin_descriptor)
                .with_family(&codex_endpoint_pin_descriptor)
                .with_family(&codex_thread_configuration_descriptor)
                .with_family(&metaflows_descriptor)
                .with_family(&metaflow_processes_descriptor)
                .with_family(&metaflow_locks_descriptor)
                .with_family(&configuration_descriptor)
                .with_family(&runtime_configuration_descriptor)
                .with_family(&herdr_routes_descriptor)
                .with_family(&launch_attempts_descriptor)
                .with_family(&launch_panes_descriptor)
                .with_family(&launch_outcomes_descriptor)
                .with_family(&replacements_descriptor)
                .with_family(&roles_descriptor)
                .with_family(&delivery_descriptor)
                .with_family(&pane_lease_descriptor)
                .with_family(&delivery_configuration_descriptor)
                .with_family(&meta_nexus_descriptor)
                .with_family(&meta_models_descriptor)
                .with_family(&meta_thresholds_descriptor)
                .with_family(&<send_server::StoredMetaSendServerConfiguration as send_server::DescribesSendServerTable>::descriptor())
                .with_family(&meta_investigation_descriptor)
                .with_family(&StoredMetaDefaultMinutesConfiguration::descriptor())
                .with_family(&StoredMetaHarnessFlagsConfiguration::descriptor())
                .with_family(&StoredMetaHeartbeatConfiguration::descriptor())
                .with_family(&StoredMetaProtectedAddressConfiguration::descriptor())
                .with_family(&StoredCodexEndpointSetting::descriptor())
                .with_family(&meta_handover_descriptor)
                .with_family(&compactions_descriptor)
                .with_family(&reminders_descriptor)
                .with_family(&successor_intents_descriptor)
                .with_family(&<metaflow_declaration::StoredMetaMetaflowConfiguration as metaflow_declaration::DescribesMetaflowDeclarationTable>::descriptor())
                .with_family(&events_descriptor)
                .with_family(&context_sizes_descriptor)
                .with_family(&address_holds_descriptor)
                .with_family(&opened_threads_descriptor)
                .with_family(&send_calls_descriptor)
                .with_family(&launch_cleanups_descriptor)
                .with_family(&queue_delivery_descriptors.0)
                .with_family(&queue_delivery_descriptors.1)
                .with_family(&queue_delivery_descriptors.2)
                .with_family(&send_outcome_descriptors.counter)
                .with_family(&send_outcome_descriptors.outcomes)
                .with_family(&logical_delivery_descriptors.counter)
                .with_family(&logical_delivery_descriptors.current)
                .with_family(&logical_delivery_descriptors.events)
                .with_family(&logical_delivery_descriptors.simplified_replies)
                .with_family(&logical_delivery_descriptors.dry_seats)
                .with_family(&logical_delivery_descriptors.purposes)
                .with_family(&heartbeat_standing_descriptor)
                .with_family(&harness_reset_descriptor)
                .with_family(&seat_birth_descriptor)
                .with_family(&<handover::HandoverMemory as handover::DescribesHandoverTable>::descriptor());
                engine_open = engine_open
                    .with_family(&logical_delivery_descriptors.request_ids)
                    .with_family(&logical_delivery_descriptors.deliver_calls)
                    .with_family(&logical_delivery_descriptors.store_identity)
                    .with_family(&request_policy_descriptor);
                let mut engine = Engine::open(engine_open)?;
                engine.reject_marked()?;
                // What 0.78 and 0.79 stored is upgraded before anything is registered.
                <FlowStore as feature_name_upgrade::UpgradesBeforeFeatureNames>::upgrade_before_feature_names(
            &mut engine,
        )?;
                <FlowStore as registration_role_upgrade::UpgradesBeforeRegistrationRole>::upgrade_before_registration_role(
            &mut engine,
        )?;
                <FlowStore as refusal_shape_upgrade::UpgradesBeforeRefusalShape>::upgrade_before_refusal_shape(
            &mut engine,
        )?;
                <FlowStore as faculty_struct_upgrade::UpgradesBeforeFacultyStruct>::upgrade_before_faculty_struct(
            &mut engine,
        )?;
                RunningTables::Normal {
                    engine: Box::new(engine),
                    file: Arc::new(file),
                }
            }
            RunningOpen::Finalized(finalized) => RunningTables::Finalized(finalized),
        };
        let switch_custody = tables.register_table(SwitchRecord::descriptor())?;
        let flows = tables.register_table(flows_descriptor)?;
        let native_owner_proofs = tables.register_table(native_owner_proofs_descriptor)?;
        let codex_responder_authority = tables.register_table(responder_authority_descriptor)?;
        let codex_server_pins = tables.register_table(codex_server_pin_descriptor)?;
        let codex_endpoint_pins = tables.register_table(codex_endpoint_pin_descriptor)?;
        let codex_thread_configurations =
            tables.register_table(codex_thread_configuration_descriptor)?;
        let state = tables.register_table(state_descriptor)?;
        let metaflows = tables.register_table(metaflows_descriptor)?;
        let metaflow_processes = tables.register_table(metaflow_processes_descriptor)?;
        let metaflow_locks = tables.register_table(metaflow_locks_descriptor)?;
        let configuration = tables.register_table(configuration_descriptor)?;
        let runtime_configuration = tables.register_table(runtime_configuration_descriptor)?;
        let herdr_routes = tables.register_table(herdr_routes_descriptor)?;
        let launch_attempts = tables.register_table(launch_attempts_descriptor)?;
        let launch_panes = tables.register_table(launch_panes_descriptor)?;
        let launch_outcomes = tables.register_table(launch_outcomes_descriptor)?;
        let pending_reaps = tables.register_table(pending_reaps_descriptor)?;
        let pending_handovers = tables.register_table(pending_handovers_descriptor)?;
        let replacements = tables.register_table(replacements_descriptor)?;
        let roles = tables.register_table(roles_descriptor)?;
        let delivery_tables = DeliveryTables::register(&mut tables)?;
        let meta_configuration_tables =
            MetaConfigurationTables::register(&mut tables, HookConfigurationOrigin::ExistingStore)?;
        let event_tables =
            <events::EventTables as events::RegistersEventTables>::register(&mut tables)?;
        let warning_progress =
            tables.register_table(context_warnings::ContextWarningProgress::descriptor())?;
        let context_sizes = tables.register_table(context_sizes_descriptor)?;
        let address_holds = tables.register_table(address_holds_descriptor)?;
        let opened_threads = tables.register_table(opened_threads_descriptor)?;
        let send_calls = tables.register_table(send_calls_descriptor)?;
        let launch_cleanups = tables.register_table(launch_cleanups_descriptor)?;
        let native_absences =
            tables.register_table(native_absence::NativeAbsenceRecord::descriptor())?;
        let launches_without_panes =
            tables.register_table(launch_no_pane::LaunchNoPaneRecord::descriptor())?;
        let launch_reservation_owners = tables
            .register_table(launch_reservation_owner::LaunchReservationOwner::descriptor())?;
        let launch_claim_attempts =
            tables.register_table(launch_reservation_owner::LaunchClaimAttempt::descriptor())?;
        let unbegun_launches = tables.register_table(unbegun_launch::UnbegunLaunch::descriptor())?;
        let compactions = tables.register_table(compactions_descriptor)?;
        let reminders = tables.register_table(reminders_descriptor)?;
        let successor_intents = tables.register_table(successor_intents_descriptor)?;
        let queue_delivery =
            QueueDeliveryTables::register(&mut tables, queue_delivery_descriptors)?;
        let send_outcomes = SendOutcomeTables::register(&mut tables, send_outcome_descriptors)?;
        let logical_deliveries =
            LogicalDeliveryTables::register(&mut tables, logical_delivery_descriptors)?;
        let heartbeat_standings = tables.register_table(heartbeat_standing_descriptor)?;
        let harness_resets = tables.register_table(harness_reset_descriptor)?;
        let seat_births = tables.register_table(seat_birth_descriptor)?;
        let handovers =
            <FlowStore as handover::RegistersHandoverTable>::register_handover_table(&mut tables)?;
        let handover_reminders = tables.register_table(
            <handover_reminders::HandoverReminder as handover_reminders::DescribesHandoverReminderTable>::descriptor(),
        )?;
        let ordered_replacements = tables.register_table(
            <ordered_replacement::OrderedReplacement as ordered_replacement::DescribesOrderedReplacementTable>::descriptor(),
        )?;
        let undecodable_frames = tables.register_table(
            <undecodable_frame::UndecodableRecord as undecodable_frame::DescribesUndecodableFrameTable>::descriptor(),
        )?;
        let turn_ends = tables.register_table(
            <turn_end::TurnEndRecord as turn_end::DescribesTurnEndTable>::descriptor(),
        )?;
        use caller_only::DeclaresCallerOnlyTables;
        let caller_only = caller_only::CallerOnlyTables::register(&mut tables)?;
        use unregistration::DescribesUnregisteredSeats;
        let unregistered_seats =
            tables.register_table(unregistration::UnregisteredSeat::descriptor())?;
        let kept_answers = tables.register_table(
            <kept_answer::KeptAnswer as kept_answer::DescribesKeptAnswerTable>::descriptor(),
        )?;
        let scheduled_reminders = tables.register_table(
            <scheduled_reminder::ScheduledReminder as scheduled_reminder::DescribesScheduledReminderTable>::descriptor(),
        )?;
        let fresh_launch_cohorts = tables.register_table(<crate::generated::memory::FreshLaunchCohort as fresh_launch::DescribesFreshCohorts>::descriptor())?;
        let launch_effect_pins = tables.register_table(<harness_features::StoredLaunchEffectsPin as harness_features::DescribesHarnessFeatureTables>::descriptor())?;
        let current_seats = tables.register_table(<crate::generated::memory::CurrentSeat as current_seat::DescribesCurrentSeats>::descriptor())?;
        let forced_seats = tables.register_table(force_assign::ForcedSeat::descriptor())?;
        let revoked_launches = tables.register_table(force_assign::RevokedLaunch::descriptor())?;
        let down_permaflows =
            tables.register_table(<down::DownRecord as down::DescribesDownTable>::descriptor())?;
        let exact_owner_recoveries = tables.register_table(
            <down::ExactOwnerRecovery as down::DescribesExactOwnerRecovery>::descriptor(),
        )?;
        let implicit_down_starts = tables.register_table(
            <down::ImplicitDownStart as down::DescribesImplicitDownStartTable>::descriptor(),
        )?;
        let flow_transitions = tables.register_table(
            <crate::generated::memory::Flow as crate::generated::overriding::DescribesOverrideTable>::descriptor(),
        )?;
        let hold = tables.register_table(
            <crate::generated::memory::StoredHold as crate::generated::overriding::DescribesOverrideTable>::descriptor(),
        )?;
        let permaflow_holds = tables.register_table(
            <crate::generated::memory::StoredPermaflowHold as crate::generated::overriding::DescribesOverrideTable>::descriptor(),
        )?;
        let launch_start_permits = tables.register_table(
            <crate::generated::memory::StoredLaunchStartPermit as crate::generated::overriding::DescribesOverrideTable>::descriptor(),
        )?;
        let held_launches = tables.register_table(
            <crate::generated::memory::StoredHeldLaunch as crate::generated::overriding::DescribesOverrideTable>::descriptor(),
        )?;
        let closed_requests = tables.register_table(
            <closed_request::ClosedRequest as closed_request::DescribesClosedRequestTable>::descriptor(),
        )?;
        let attempt_memberships = <attempt_membership::AttemptMembershipTables as attempt_membership::DeclaresAttemptMembershipTables>::register(&mut tables)?;
        let OpenedMatrix {
            engine,
            file,
            initialization,
        } = tables.finish()?;
        let mut store = Self {
            codex_bindings: None,
            disputed_claims: Default::default(),
            engine: WritingEngine::new(engine, Some(state)),
            matrix_file: Some(file),
            switch_custody,
            native_owner_environment_reader: Arc::new(SystemNativeOwnerEnvironment),
            request_id_drawer: Arc::new(logical_delivery::SystemRequestIdDrawer),
            flows,
            native_owner_proofs,
            codex_responder_authority,
            codex_server_pins,
            codex_endpoint_pins,
            codex_thread_configurations,
            state,
            metaflows,
            down_permaflows,
            exact_owner_recoveries,
            implicit_down_starts,
            metaflow_processes,
            metaflow_locks,
            configuration,
            runtime_configuration,
            herdr_routes,
            launch_attempts,
            launch_panes,
            launch_outcomes,
            pending_reaps,
            pending_handovers,
            replacements,
            roles,
            meta_configuration_tables,
            delivery_tables,
            event_tables,
            context_sizes,
            warning_progress,
            address_holds,
            opened_threads,
            send_calls,
            launch_cleanups,
            native_absences,
            launches_without_panes,
            launch_reservation_owners,
            launch_claim_attempts,
            unbegun_launches,
            compactions,
            reminders,
            successor_intents,
            ordered_replacements,
            undecodable_frames,
            turn_ends,
            kept_answers,
            caller_only,
            unregistered_seats,
            scheduled_reminders,
            current_seats,
            forced_seats,
            revoked_launches,
            effect_epochs: Default::default(),
            fresh_launch_cohorts,
            launch_effect_pins,
            flow_transitions,
            transitions_gate: Mutex::new(()),
            hold,
            permaflow_holds,
            held_launches,
            launch_start_permits,
            closed_requests,
            attempt_memberships,
            queue_delivery,
            send_outcomes,
            logical_deliveries,
            heartbeat_standings,
            harness_resets,
            seat_births,
            handovers,
            handover_reminders,
            handover_write_gate: Mutex::new(()),
            handover_observations: Default::default(),
            #[cfg(test)]
            fail_next_handover_removal: Mutex::new(false),
            #[cfg(test)]
            fail_next_closed_handover_read: Mutex::new(false),
            #[cfg(test)]
            fail_next_retirement_completion_read: Mutex::new(false),
            #[cfg(test)]
            faults: Default::default(),
            #[cfg(test)]
            attempt_reads: Default::default(),
            launch_changes: LaunchChanges::default(),
            reminder_changes: LaunchChanges::default(),
            metaflow_changes: LaunchChanges::default(),
            metaflow_watch: Mutex::new(false),
            delivery_retirements: Arc::default(),
            recipient_retries: Arc::default(),
        };

        // Recognition already checked the authored Memory identity record. A
        // memory no configuration has reached yet opens as well: the Nexus
        // starts unconfigured and takes its configuration over the meta
        // socket, and each use that needs it is refused until then.
        store.state()?;
        store.validate_startup()?;
        if matches!(
            initialization,
            OpenInitialization::Take | OpenInitialization::Unseal
        ) {
            return Ok(store);
        }
        store.seed_request_policy()?;
        store.seed_launch_configuration()?;
        faculties::SeedsFaculties::seed_faculties(&store)?;
        plain_send_priority::SeedsPlainSendPriority::seed_plain_send_priority(&store)?;
        attempt_membership::KeepsAttemptMemberships::build_attempt_memberships(&store)?;
        store.archive_legacy_queue()?;
        store.align_followed_requests()?;
        store.seed_store_identity()?;
        store.seed_missing_queued_deliveries()?;
        fresh_launch::TracksFreshLaunches::recover_fresh_launches(&store)?;
        logical_delivery::RecordsQueueWrites::recover_queue_writes(&store)?;
        if !store
            .state()?
            .nexus_version
            .shares_format_with(&FlowStoreState::writer())
            && let Some((table, state)) = store.engine.pending_stamp()?
        {
            let commit = store.engine.begin_atomic_commit().mutate(table, state);
            store.engine.commit_counter(commit)?;
        }
        Ok(store)
    }

    fn open_seeded_store(path: &Path, defaults: &DefaultConfiguration) -> Result<Self, StoreError> {
        if path.exists() {
            path.reject_marked()?;
        }
        let origin = if path.exists() {
            HookConfigurationOrigin::ExistingStore
        } else {
            HookConfigurationOrigin::NewStore
        };
        let mut engine = Engine::open(EngineOpen::new(path, SchemaVersion::new(1)))?;
        engine.reject_marked()?;
        let switch_custody = TableReference::new(TableName::new(switch::TABLE));
        let flows = engine.register_table(TableDescriptor::new(
            FLOW_TABLE_NAME,
            FamilyName::new("flow-nexus-flow"),
            FlowRecord::schema_hash(),
        ))?;
        let native_owner_proofs = engine.register_table(NativeOwnerProofRecord::descriptor())?;
        let codex_responder_authority = engine.register_table(ResponderAuthority::descriptor())?;
        let codex_server_pins = engine.register_table(CodexServerPin::descriptor())?;
        let codex_endpoint_pins = engine.register_table(CodexEndpointPin::descriptor())?;
        let codex_thread_configurations =
            engine.register_table(CodexThreadConfigurationRow::descriptor())?;
        let state = engine.register_table(TableDescriptor::new(
            FLOW_STATE_TABLE_NAME,
            FamilyName::new("flow-nexus-state"),
            SchemaHash::for_label("flow-nexus-state-v1"),
        ))?;
        let metaflows = engine.register_table(TableDescriptor::new(
            METAFLOW_TABLE_NAME,
            FamilyName::new("flow-nexus-metaflow"),
            StoredMetaflow::schema_hash(),
        ))?;
        let metaflow_processes =
            engine.register_table(TableDescriptor::<StoredMetaflowProcess>::new(
                METAFLOW_PROCESS_TABLE_NAME,
                FamilyName::new("flow-nexus-metaflow-process"),
                StoredMetaflowProcess::schema_hash(),
            ))?;
        let metaflow_locks = engine.register_table(TableDescriptor::<StoredMetaflowLock>::new(
            METAFLOW_LOCK_TABLE_NAME,
            FamilyName::new("flow-nexus-metaflow-lock"),
            StoredMetaflowLock::schema_hash(),
        ))?;
        let configuration = engine.register_table(TableDescriptor::new(
            FLOW_CONFIGURATION_TABLE_NAME,
            FamilyName::new("flow-nexus-configuration"),
            SchemaHash::for_label("flow-nexus-configuration-v1"),
        ))?;
        let runtime_configuration = engine.register_table(TableDescriptor::new(
            FLOW_RUNTIME_CONFIGURATION_TABLE_NAME,
            FamilyName::new("flow-nexus-runtime-configuration"),
            SchemaHash::for_label("flow-nexus-runtime-configuration-v1"),
        ))?;
        let herdr_routes = engine.register_table(TableDescriptor::new(
            FLOW_HERDR_ROUTE_TABLE_NAME,
            FamilyName::new("flow-nexus-herdr-route"),
            SchemaHash::for_label("flow-nexus-herdr-route-v1"),
        ))?;
        let launch_panes = engine.register_table(TableDescriptor::<StoredLaunchPane>::new(
            FLOW_LAUNCH_PANE_TABLE_NAME,
            FamilyName::new("flow-nexus-launch-pane"),
            SchemaHash::for_label("flow-nexus-launch-pane-v1"),
        ))?;
        let launch_outcomes = engine.register_table(TableDescriptor::new(
            FLOW_LAUNCH_OUTCOME_TABLE_NAME,
            FamilyName::new("flow-nexus-launch-outcome"),
            StoredLaunchOutcome::schema_hash(),
        ))?;
        let pending_reaps = engine.register_table(
            <crate::generated::memory::PendingReap as pending_reap::DescribesPendingReapTable>::descriptor(),
        )?;
        let pending_handovers = engine.register_table(
            <crate::generated::memory::PendingHandover as pending_handover::DescribesPendingHandoverTable>::descriptor(),
        )?;
        let replacements = engine.register_table(TableDescriptor::new(
            FLOW_REPLACEMENT_TABLE_NAME,
            FamilyName::new("flow-nexus-replacement"),
            SchemaHash::for_label("flow-nexus-replacement-v1"),
        ))?;
        let roles = engine.register_table(
            <FlowStore as registration_role_upgrade::DescribesRegistrationRoleTable>::registration_role_descriptor(),
        )?;
        let launch_attempts = engine.register_table(TableDescriptor::new(
            FLOW_LAUNCH_ATTEMPT_TABLE_NAME,
            FamilyName::new("flow-nexus-launch-attempt"),
            StoredLaunchAttempt::schema_hash(),
        ))?;
        let delivery_tables = DeliveryTables::register(&mut engine)?;
        let meta_configuration_tables = MetaConfigurationTables::register(&mut engine, origin)?;
        let event_tables =
            <events::EventTables as events::RegistersEventTables>::register(&mut engine)?;
        let warning_progress =
            engine.register_table(context_warnings::ContextWarningProgress::descriptor())?;
        let context_sizes = engine.register_table(
            <context::FlowContextSize as context::DescribesContextSizeTable>::descriptor(),
        )?;
        let address_holds = engine.register_table(
            <address_hold::AddressHold as address_hold::DescribesAddressHoldTable>::descriptor(),
        )?;
        let opened_threads = engine.register_table(
            <opened_thread::OpenedLaunchThread as opened_thread::DescribesOpenedThreadTable>::descriptor(
            ),
        )?;
        let send_calls = engine.register_table(
            <crate::generated::send_tool::SendCall as send_call::DescribesSendCallTable>::descriptor(),
        )?;
        let launch_cleanups = engine.register_table(
            <launch_cleanup::LaunchCleanup as launch_cleanup::DescribesLaunchCleanupTable>::descriptor(),
        )?;
        let native_absences =
            engine.register_table(native_absence::NativeAbsenceRecord::descriptor())?;
        let launches_without_panes =
            engine.register_table(launch_no_pane::LaunchNoPaneRecord::descriptor())?;
        let launch_reservation_owners = engine
            .register_table(launch_reservation_owner::LaunchReservationOwner::descriptor())?;
        let launch_claim_attempts =
            engine.register_table(launch_reservation_owner::LaunchClaimAttempt::descriptor())?;
        let unbegun_launches = engine.register_table(unbegun_launch::UnbegunLaunch::descriptor())?;
        let compactions = engine.register_table(
            <compaction::Compaction as compaction::DescribesCompactionTable>::descriptor(),
        )?;
        let reminders = engine.register_table(
            <reminder::Reminder as reminder::DescribesReminderTable>::descriptor(),
        )?;
        let successor_intents = engine.register_table(
            <successor::SuccessorIntent as successor::DescribesSuccessorIntentTable>::descriptor(),
        )?;
        let queue_delivery =
            QueueDeliveryTables::register(&mut engine, QueueDeliveryTables::descriptors())?;
        let send_outcomes =
            SendOutcomeTables::register(&mut engine, SendOutcomeTables::descriptors())?;
        let logical_deliveries =
            LogicalDeliveryTables::register(&mut engine, LogicalDeliveryTables::descriptors())?;
        let heartbeat_standings = engine.register_table(StoredHeartbeatStanding::descriptor())?;
        let harness_resets = engine.register_table(
            <FlowStore as harness_reset::DescribesHarnessResetTables>::harness_reset_descriptor(),
        )?;
        let seat_births = engine.register_table(
            <FlowStore as harness_reset::DescribesHarnessResetTables>::seat_birth_descriptor(),
        )?;
        let handovers =
            <FlowStore as handover::RegistersHandoverTable>::register_handover_table(&mut engine)?;
        let handover_reminders = engine.register_table(
            <handover_reminders::HandoverReminder as handover_reminders::DescribesHandoverReminderTable>::descriptor(),
        )?;
        let ordered_replacements = engine.register_table(
            <ordered_replacement::OrderedReplacement as ordered_replacement::DescribesOrderedReplacementTable>::descriptor(),
        )?;
        let undecodable_frames = engine.register_table(
            <undecodable_frame::UndecodableRecord as undecodable_frame::DescribesUndecodableFrameTable>::descriptor(),
        )?;
        let turn_ends = engine.register_table(
            <turn_end::TurnEndRecord as turn_end::DescribesTurnEndTable>::descriptor(),
        )?;
        use caller_only::DeclaresCallerOnlyTables;
        let caller_only = caller_only::CallerOnlyTables::register(&mut engine)?;
        use unregistration::DescribesUnregisteredSeats;
        let unregistered_seats =
            engine.register_table(unregistration::UnregisteredSeat::descriptor())?;
        let kept_answers = engine.register_table(
            <kept_answer::KeptAnswer as kept_answer::DescribesKeptAnswerTable>::descriptor(),
        )?;
        let scheduled_reminders = engine.register_table(
            <scheduled_reminder::ScheduledReminder as scheduled_reminder::DescribesScheduledReminderTable>::descriptor(),
        )?;
        let fresh_launch_cohorts = engine.register_table(<crate::generated::memory::FreshLaunchCohort as fresh_launch::DescribesFreshCohorts>::descriptor())?;
        let launch_effect_pins = engine.register_table(<harness_features::StoredLaunchEffectsPin as harness_features::DescribesHarnessFeatureTables>::descriptor())?;
        let current_seats = engine.register_table(<crate::generated::memory::CurrentSeat as current_seat::DescribesCurrentSeats>::descriptor())?;
        let forced_seats = engine.register_table(force_assign::ForcedSeat::descriptor())?;
        let revoked_launches = engine.register_table(force_assign::RevokedLaunch::descriptor())?;
        let down_permaflows =
            engine.register_table(<down::DownRecord as down::DescribesDownTable>::descriptor())?;
        let exact_owner_recoveries = engine.register_table(
            <down::ExactOwnerRecovery as down::DescribesExactOwnerRecovery>::descriptor(),
        )?;
        let implicit_down_starts = engine.register_table(
            <down::ImplicitDownStart as down::DescribesImplicitDownStartTable>::descriptor(),
        )?;
        let flow_transitions = engine.register_table(
            <crate::generated::memory::Flow as crate::generated::overriding::DescribesOverrideTable>::descriptor(),
        )?;
        let hold = engine.register_table(
            <crate::generated::memory::StoredHold as crate::generated::overriding::DescribesOverrideTable>::descriptor(),
        )?;
        let permaflow_holds = engine.register_table(
            <crate::generated::memory::StoredPermaflowHold as crate::generated::overriding::DescribesOverrideTable>::descriptor(),
        )?;
        let launch_start_permits = engine.register_table(
            <crate::generated::memory::StoredLaunchStartPermit as crate::generated::overriding::DescribesOverrideTable>::descriptor(),
        )?;
        let held_launches = engine.register_table(
            <crate::generated::memory::StoredHeldLaunch as crate::generated::overriding::DescribesOverrideTable>::descriptor(),
        )?;
        let closed_requests = engine.register_table(
            <closed_request::ClosedRequest as closed_request::DescribesClosedRequestTable>::descriptor(),
        )?;
        let attempt_memberships = <attempt_membership::AttemptMembershipTables as attempt_membership::DeclaresAttemptMembershipTables>::register(&mut engine)?;
        let store = Self {
            codex_bindings: None,
            disputed_claims: Default::default(),
            engine: WritingEngine::new(engine, None),
            matrix_file: None,
            switch_custody,
            native_owner_environment_reader: Arc::new(SystemNativeOwnerEnvironment),
            request_id_drawer: Arc::new(logical_delivery::SystemRequestIdDrawer),
            flows,
            native_owner_proofs,
            codex_responder_authority,
            codex_server_pins,
            codex_endpoint_pins,
            codex_thread_configurations,
            state,
            metaflows,
            down_permaflows,
            exact_owner_recoveries,
            implicit_down_starts,
            metaflow_processes,
            metaflow_locks,
            configuration,
            runtime_configuration,
            herdr_routes,
            launch_attempts,
            launch_panes,
            launch_outcomes,
            pending_reaps,
            pending_handovers,
            replacements,
            roles,
            meta_configuration_tables,
            delivery_tables,
            event_tables,
            context_sizes,
            warning_progress,
            address_holds,
            opened_threads,
            send_calls,
            launch_cleanups,
            native_absences,
            launches_without_panes,
            launch_reservation_owners,
            launch_claim_attempts,
            unbegun_launches,
            compactions,
            reminders,
            successor_intents,
            ordered_replacements,
            undecodable_frames,
            turn_ends,
            kept_answers,
            caller_only,
            unregistered_seats,
            scheduled_reminders,
            current_seats,
            forced_seats,
            revoked_launches,
            effect_epochs: Default::default(),
            fresh_launch_cohorts,
            launch_effect_pins,
            flow_transitions,
            transitions_gate: Mutex::new(()),
            hold,
            permaflow_holds,
            held_launches,
            launch_start_permits,
            closed_requests,
            attempt_memberships,
            queue_delivery,
            send_outcomes,
            logical_deliveries,
            heartbeat_standings,
            harness_resets,
            seat_births,
            handovers,
            handover_reminders,
            handover_write_gate: Mutex::new(()),
            handover_observations: Default::default(),
            #[cfg(test)]
            fail_next_handover_removal: Mutex::new(false),
            #[cfg(test)]
            fail_next_closed_handover_read: Mutex::new(false),
            #[cfg(test)]
            fail_next_retirement_completion_read: Mutex::new(false),
            #[cfg(test)]
            faults: Default::default(),
            #[cfg(test)]
            attempt_reads: Default::default(),
            launch_changes: LaunchChanges::default(),
            reminder_changes: LaunchChanges::default(),
            metaflow_changes: LaunchChanges::default(),
            metaflow_watch: Mutex::new(false),
            delivery_retirements: Arc::default(),
            recipient_retries: Arc::default(),
        };
        store.seed_request_policy()?;
        store.seed_launch_configuration()?;
        faculties::SeedsFaculties::seed_faculties(&store)?;
        plain_send_priority::SeedsPlainSendPriority::seed_plain_send_priority(&store)?;
        attempt_membership::KeepsAttemptMemberships::build_attempt_memberships(&store)?;
        store.archive_legacy_queue()?;
        store.align_followed_requests()?;
        store.seed_missing_queued_deliveries()?;
        fresh_launch::TracksFreshLaunches::recover_fresh_launches(&store)?;
        logical_delivery::RecordsQueueWrites::recover_queue_writes(&store)?;
        if store
            .engine
            .match_records(QueryPlan::key(store.state, RecordKey::new(STATE_KEY)))?
            .records()
            .is_empty()
        {
            store.engine.assert(Assertion::new(
                store.state,
                FlowStoreState {
                    next_flow_number: NextFlowNumber(1),
                    nexus_version: FlowStoreState::writer(),
                },
            ))?;
        }
        if store
            .engine
            .match_records(QueryPlan::key(
                store.configuration,
                RecordKey::new(CONFIGURATION_KEY),
            ))?
            .records()
            .is_empty()
        {
            store.engine.assert(Assertion::new(
                store.configuration,
                defaults.socket_configuration(),
            ))?;
        }
        if store
            .engine
            .match_records(QueryPlan::key(
                store.runtime_configuration,
                RecordKey::new(RUNTIME_CONFIGURATION_KEY),
            ))?
            .records()
            .is_empty()
        {
            store.engine.assert(Assertion::new(
                store.runtime_configuration,
                defaults.runtime_configuration(),
            ))?;
        }
        store.seed_delivery_configuration(defaults)?;
        // A delivery a crash left under the lease is settled Uncertain here
        // and never retried: what reached its pane is not known.
        for _delivery in store.settle_interrupted_deliveries()? {
            eprintln!("flow-nexus: a delivery was interrupted under its lease; settled Uncertain");
        }
        // Native queue delivery is not atomic with this store. A durable
        // native receipt is enough to finish the local settlement after a
        // restart; an attempt without one becomes Uncertain, is never
        // submitted again automatically, and is reconciled from native
        // history once the Nexus runs (`ReconcilesQueueDelivery`).
        for attempt in store.recover_outstanding_deliveries()? {
            match attempt.queue_delivery_phase {
                // The store opens before any native history is read: the
                // arrival is folded as in a turn not shown ended.
                QueueDeliveryPhase::ReceiptRecorded(_) => {
                    if !store.settle_recorded_delivery(
                        &attempt.queue_attempt_id.0,
                        crate::generated::transitions::ReceiptTurn::Running,
                    )? {
                        return Err(StoreError::StateInvariant);
                    }
                }
                QueueDeliveryPhase::Uncertain(_) => eprintln!(
                    "flow-nexus: a queued delivery is uncertain; it is reconciled from native history"
                ),
                QueueDeliveryPhase::Prepared
                | QueueDeliveryPhase::Settled(_)
                | QueueDeliveryPhase::Read { .. }
                | QueueDeliveryPhase::Absent(_)
                | QueueDeliveryPhase::Resolved(_)
                | QueueDeliveryPhase::Abandoned(_) => {
                    return Err(StoreError::StateInvariant);
                }
            }
        }
        Ok(store)
    }
}

/// One configuration change the meta socket asks for: a family declared
/// whole or one declaration alone (Configure), or one declaration taken
/// away (Remove).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigurationEdit {
    Declare(Box<ConfigurationChange>),
    Remove(meta_signal_flow::Removal),
}

/// Whether a committed configuration edit wrote anything: one equal to
/// what the store holds writes nothing. The Nexus applies and announces
/// only a written edit; either way the edit is answered by its echo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigurationCommit {
    Written,
    Unchanged,
}

/// The answer to a configuration edit the store took: the edit it was
/// given, echoed whole, whether or not anything was written. A Configure
/// answers Configured with its change, a Remove Removed with its Removal.
pub trait EchoesConfigurationEdit {
    fn echo(&self) -> meta_signal_flow::Output;
}

impl EchoesConfigurationEdit for ConfigurationEdit {
    fn echo(&self) -> meta_signal_flow::Output {
        match self {
            ConfigurationEdit::Declare(change) => {
                meta_signal_flow::Output::Configured(change.as_ref().clone())
            }
            ConfigurationEdit::Remove(removal) => {
                meta_signal_flow::Output::Removed(removal.clone())
            }
        }
    }
}

pub(crate) trait ManagesMetaflowState: Sized {
    fn configured_investigator(&self) -> Result<Option<Address>, StoreError>;
    fn configuration_snapshot(&self) -> Result<Option<ConfigurationSnapshot>, StoreError>;
    /// Replace one configuration family whole with its declaration, or
    /// change one declaration alone, with no context composer: the tests'
    /// declaration. The meta socket declares through `edit_configuration`.
    #[cfg(test)]
    fn configure_change(
        &self,
        change: ConfigurationChange,
    ) -> Result<ConfigurationCommit, StoreError>;
    /// A Configure or a Remove, committed. A module an Amend adds is first
    /// resolved by `modules`, the context composer the Nexus runs with.
    fn edit_configuration(
        &self,
        edit: ConfigurationEdit,
        modules: &dyn crate::context::ResolvesModule,
    ) -> Result<ConfigurationCommit, StoreError>;
    /// Whether ProtectedAddresses names `address`.
    fn protects(&self, address: &Address) -> Result<bool, StoreError>;
    /// The refresh threshold configured for one model, if any.
    fn configured_threshold(
        &self,
        model_name: &str,
    ) -> Result<Option<ConfigureThreshold>, StoreError>;
    /// The leave-outs a permaflow's Start takes when it names none: its
    /// declaration's, as it stands now; none when no permaflow is declared.
    fn declared_leave_outs(&self, address: &Address) -> Result<Vec<LeaveOut>, StoreError>;
    /// Extra native argv configured for this metaflow; empty when absent.
    fn harness_flags(&self, address: &Address) -> Result<String, StoreError>;
    fn stored_metaflow(&self, address: &Address) -> Result<Option<StoredMetaflow>, StoreError>;
    fn stored_metaflow_process(
        &self,
        address: &Address,
    ) -> Result<Option<StoredMetaflowProcess>, StoreError>;
    fn stored_metaflow_lock(
        &self,
        address: &Address,
    ) -> Result<Option<StoredMetaflowLock>, StoreError>;
    fn bound_process(&self, address: &Address) -> Result<Option<Process>, StoreError>;
    fn current_metaflow(&self, address: &Address) -> Result<Output, StoreError>;
    fn list_metaflows(&self) -> Result<Vec<Metaflow>, StoreError>;
    fn identify_process(
        &self,
        process: Process,
        ancestry_limit: usize,
    ) -> Result<Output, StoreError>;
    fn release_metaflow_lock(
        &self,
        lock: Lock,
        now_epoch_seconds: i64,
    ) -> Result<Output, StoreError>;
}

impl ManagesMetaflowState for FlowStore {
    fn configured_investigator(&self) -> Result<Option<Address>, StoreError> {
        let rows = self.engine.match_records(QueryPlan::key(
            self.meta_configuration_tables.investigation,
            RecordKey::new(INVESTIGATION_CONFIGURATION_KEY),
        ))?;
        match rows.records() {
            [] => Ok(None),
            [row] => Ok(Some(row.address.clone())),
            _ => Err(StoreError::StateInvariant),
        }
    }

    /// The committed families with the counters as they stand.
    fn configuration_snapshot(&self) -> Result<Option<ConfigurationSnapshot>, StoreError> {
        use counters::ConfiguresCounters;
        let Some(families) =
            FlowStore::meta_configuration_snapshot(&self.engine, &self.meta_configuration_tables)?
        else {
            return Ok(None);
        };
        Ok(Some(families.with_counters(self.counters()?)))
    }

    /// Declared with no context composer, a module an Amend adds cannot be
    /// resolved: the meta socket declares through `edit_configuration` with
    /// the Nexus's.
    #[cfg(test)]
    fn configure_change(
        &self,
        change: ConfigurationChange,
    ) -> Result<ConfigurationCommit, StoreError> {
        if let ConfigurationChange::Models(models) = change {
            // Fixtures can model transport/routing with synthetic native names.
            // The actual meta dispatch never enters this fixture-only method.
            return FlowStore::replace_configuration_family(
                &self.engine,
                self.meta_configuration_tables.models,
                models
                    .into_iter()
                    .map(|model| StoredMetaModelConfiguration {
                        configure_model: model,
                    })
                    .collect(),
            );
        }
        self.edit_configuration(
            ConfigurationEdit::Declare(Box::new(change)),
            &crate::context::NoContextComposer,
        )
    }

    /// The counters are the running store's; every other family is
    /// declared as a configuration-only store declares it.
    fn edit_configuration(
        &self,
        edit: ConfigurationEdit,
        modules: &dyn crate::context::ResolvesModule,
    ) -> Result<ConfigurationCommit, StoreError> {
        use counters::ConfiguresCounters;
        match edit {
            ConfigurationEdit::Declare(change) => match *change {
                ConfigurationChange::Counters(declared) => self.configure_counters(declared),
                change => {
                    use faculties::{NamesFacultyChange, SeedsFaculties};
                    let declares = change.declarations().is_some();
                    let commit = FlowStore::configure_meta_change(
                        &self.engine,
                        &self.meta_configuration_tables,
                        change,
                        modules,
                    )?;
                    // A declared permaflow is a faculty, under the name its
                    // declaration gives, from its declaration on.
                    if declares && self.seed_faculties()? == ConfigurationCommit::Written {
                        return Ok(ConfigurationCommit::Written);
                    }
                    Ok(commit)
                }
            },
            ConfigurationEdit::Remove(removal) => {
                FlowStore::remove_meta_entry(&self.engine, &self.meta_configuration_tables, removal)
            }
        }
    }

    fn protects(&self, address: &Address) -> Result<bool, StoreError> {
        let rows = self.engine.match_records(QueryPlan::key(
            self.meta_configuration_tables.protected_addresses,
            RecordKey::new(FlowStore::address_record_key(address)),
        ))?;
        match rows.records() {
            [] => Ok(false),
            [stored] if &stored.address == address => Ok(true),
            _ => Err(StoreError::StateInvariant),
        }
    }

    fn configured_threshold(
        &self,
        model_name: &str,
    ) -> Result<Option<ConfigureThreshold>, StoreError> {
        let rows = self.engine.match_records(QueryPlan::key(
            self.meta_configuration_tables.thresholds,
            RecordKey::new(model_name),
        ))?;
        match rows.records() {
            [] => Ok(None),
            [stored] => Ok(Some(stored.configure_threshold.clone())),
            _ => Err(StoreError::StateInvariant),
        }
    }

    fn declared_leave_outs(&self, address: &Address) -> Result<Vec<LeaveOut>, StoreError> {
        use metaflow_declaration::ReadsMetaflowDeclarations;
        Ok(self
            .metaflow_declaration(address)?
            .map(|declaration| declaration.leave_outs.0)
            .unwrap_or_default())
    }

    fn harness_flags(&self, address: &Address) -> Result<String, StoreError> {
        let rows = self.engine.match_records(QueryPlan::key(
            self.meta_configuration_tables.harness_flags,
            RecordKey::new(FlowStore::address_record_key(address)),
        ))?;
        match rows.records() {
            [] => Ok(String::new()),
            [stored] if stored.configure_harness_flags.address == *address => {
                Ok(stored.configure_harness_flags.harness_flag_text.clone().0)
            }
            _ => Err(StoreError::StateInvariant),
        }
    }

    fn stored_metaflow(&self, address: &Address) -> Result<Option<StoredMetaflow>, StoreError> {
        let rows = self
            .engine
            .match_records(QueryPlan::key(
                self.metaflows,
                RecordKey::new(FlowStore::address_record_key(address)),
            ))?
            .records()
            .to_vec();
        match rows.as_slice() {
            [] => Ok(None),
            [metaflow] if metaflow.metaflow.address == *address => Ok(Some(metaflow.clone())),
            _ => Err(StoreError::StateInvariant),
        }
    }

    fn stored_metaflow_process(
        &self,
        address: &Address,
    ) -> Result<Option<StoredMetaflowProcess>, StoreError> {
        let rows = self
            .engine
            .match_records(QueryPlan::key(
                self.metaflow_processes,
                RecordKey::new(FlowStore::address_record_key(address)),
            ))?
            .records()
            .to_vec();
        match rows.as_slice() {
            [] => Ok(None),
            [binding] if binding.address == *address => Ok(Some(binding.clone())),
            _ => Err(StoreError::StateInvariant),
        }
    }

    fn stored_metaflow_lock(
        &self,
        address: &Address,
    ) -> Result<Option<StoredMetaflowLock>, StoreError> {
        let rows = self
            .engine
            .match_records(QueryPlan::key(
                self.metaflow_locks,
                RecordKey::new(FlowStore::address_record_key(address)),
            ))?
            .records()
            .to_vec();
        match rows.as_slice() {
            [] => Ok(None),
            [lock] if lock.lock.second_address == *address => Ok(Some(lock.clone())),
            _ => Err(StoreError::StateInvariant),
        }
    }

    fn bound_process(&self, address: &Address) -> Result<Option<Process>, StoreError> {
        Ok(self
            .stored_metaflow_process(address)?
            .map(|binding| binding.process))
    }

    fn current_metaflow(&self, address: &Address) -> Result<Output, StoreError> {
        let current = match self.stored_metaflow(address)? {
            None => signal_flow::Current_Data::Unknown,
            Some(stored) => match stored.metaflow.state {
                MetaflowState::Awake(flow_id) => signal_flow::Current_Data::Awake(flow_id),
                MetaflowState::Asleep => signal_flow::Current_Data::Asleep,
            },
        };
        Ok(Output::Current(current))
    }

    fn list_metaflows(&self) -> Result<Vec<Metaflow>, StoreError> {
        let rows = self.engine.match_records(QueryPlan::all(self.metaflows))?;
        let marker = rows.database_marker();
        let mut metaflows = rows
            .records()
            .iter()
            .map(|stored| stored.metaflow.clone())
            .collect::<Vec<_>>();
        metaflows.sort_by_key(|metaflow| FlowStore::address_record_key(&metaflow.address));
        if self.engine.current_database_marker()? != marker {
            return Err(StoreError::MetaflowReadViewChanged);
        }
        Ok(metaflows)
    }

    fn identify_process(
        &self,
        process: Process,
        ancestry_limit: usize,
    ) -> Result<Output, StoreError> {
        let lineage = FlowStore::process_lineage(&process, ancestry_limit);
        if lineage.is_empty() {
            return Ok(Output::Refused(
                <signal_flow::Refusal as crate::sending::RefusesUnidentified>::unidentified(
                    process,
                ),
            ));
        }
        for ancestor in lineage {
            let rows = self
                .engine
                .match_records(QueryPlan::all(self.metaflow_processes))?;
            let Some(binding) = rows.records().iter().find(|binding| {
                binding.process == ancestor && FlowStore::process_is_live(&binding.process)
            }) else {
                continue;
            };
            if let Some(flow) = self.disputed_address(&binding.address)? {
                return Err(StoreError::DisputedFlow(flow));
            }
            return Ok(Output::Identified(binding.address.clone()));
        }
        Ok(Output::Refused(
            <signal_flow::Refusal as crate::sending::RefusesUnidentified>::unidentified(process),
        ))
    }

    fn release_metaflow_lock(
        &self,
        lock: Lock,
        now_epoch_seconds: i64,
    ) -> Result<Output, StoreError> {
        let Some(stored) = self.stored_metaflow_lock(&lock.second_address)? else {
            return Ok(Output::Refused(signal_flow::Refusal::Unknown(
                signal_flow::Unknown_Data::Lock(lock),
            )));
        };
        if stored.lock != lock {
            return Ok(Output::Refused(signal_flow::Refusal::Unknown(
                signal_flow::Unknown_Data::Lock(lock),
            )));
        }
        let expired = lock.until <= flow_ethos::generated::library::Until(now_epoch_seconds);
        self.engine.retract(Retraction::new(
            self.metaflow_locks,
            RecordKey::new(FlowStore::address_record_key(&lock.second_address)),
        ))?;
        if expired {
            Ok(Output::Refused(signal_flow::Refusal::Lapsed))
        } else {
            Ok(Output::Released)
        }
    }
}

impl AppliesFlowQuery for FlowStore {
    fn apply(&self, query: Input) -> Result<Output, StoreError> {
        match query {
            // The store alone launches nothing.
            Input::Start(_) | Input::StartWithHandover(_) | Input::StartProfile(_) => Ok(
                Output::StartRejected(StartRejection::LaunchPersistenceRefused),
            ),
            Input::Rehearse(_) => Ok(Output::RehearseRejected(
                StartRejection::LaunchPersistenceRefused,
            )),
            // A refresh closes a pane, which the store alone cannot.
            Input::TakeDown(_) | Input::Refresh(_) => Ok(Output::Refused(
                signal_flow::Refusal::Store("the store alone closes no pane".into()),
            )),
            // A restart closes and opens panes, which the store alone cannot.
            Input::HarnessReset(_) => Ok(Output::Refused(signal_flow::Refusal::Store(
                "the store alone closes no pane".into(),
            ))),
            Input::ResolveRecipient(flow_id) => self.resolve_recipient(&flow_id.0.0),
            Input::Stop(_) => Ok(Output::StopRejected(
                signal_flow::StopRejection::PersistenceRefused,
            )),
            Input::Bind(_)
            | Input::Identify(_)
            | Input::IdentifyThread(_)
            | Input::Lock(_)
            | Input::Deliver(_)
            | Input::Acknowledge(_)
            | Input::ArchiveRequest(_)
            | Input::Release(_)
            | Input::Send(_)
            | Input::SendSeveral(_)
            | Input::Interrupt(_)
            | Input::DeliverAll(_)
            | Input::BindSeat(_)
            | Input::Adopt(_)
            | Input::ObserveSends(_)
            | Input::SnapshotSends(_)
            | Input::ObserveSender(_)
            | Input::ObserveDeliveries(_)
            | Input::Cancel(_)
            | Input::Silence(_)
            | Input::Clear(_)
            | Input::ClearAll
            | Input::Push(_)
            | Input::Queues
            | Input::Hot
            | Input::Remind(_)
            | Input::Answer(_)
            | Input::CloseRequest(_) => Ok(Output::Refused(signal_flow::Refusal::Store(
                "the Nexus answers this query, not its store alone".into(),
            ))),
            Input::Launch(_) => Ok(Output::StartRejected(
                StartRejection::LaunchPersistenceRefused,
            )),
            Input::Keep(_) | Input::Drop(_) | Input::Glance(_) | Input::Read(_) => {
                Ok(Output::Refused(signal_flow::Refusal::Store(
                    "handover requires running Nexus caller".into(),
                )))
            }
            Input::Current(address) => self.current_metaflow(&address),
            Input::Metaflows => {
                use faculties::ListsFaculties;
                self.listed_faculties().map(Output::Listed)
            }
            Input::MetaflowsWithIds => {
                use faculties::ListsFaculties;
                self.listed_with_ids(|_, state| Ok(state))
                    .map(Output::ListedWithIds)
            }
            Input::Replace(_) => Ok(Output::ReplaceRejected(ReplaceRejection::LaunchRefused(
                StartRejection::LaunchPersistenceRefused,
            ))),
            // The caller is read from the socket, which the store never sees.
            Input::ResolveCaller(_) => Ok(Output::CallerResolutionRejected(
                CallerResolutionRejection::CallerUnknown,
            )),
            Input::LaunchStatus(_) | Input::Observe(_) => Ok(Output::LaunchStatusRejected(
                signal_flow::LaunchStatusRejection::PersistenceRefused,
            )),
            Input::Report(report) => {
                use events::{EventRecording, RecordsHarnessEvents};
                match self.record_event(&report.flow_id.0, report.event)? {
                    EventRecording::Recorded => Ok(Output::Reported),
                    EventRecording::UnknownFlow => {
                        Ok(Output::Refused(signal_flow::Refusal::Unknown(
                            signal_flow::Unknown_Data::FlowId(report.flow_id),
                        )))
                    }
                }
            }
        }
    }
}

impl ReservesPendingStart for FlowStore {
    fn reserve_pending_start(&self, query: Input) -> Result<Option<PendingLaunch>, StoreError> {
        match query {
            Input::StartProfile(_) => self
                .reserve_start("legacy-test-start".into(), Origin::Unbound)
                .map(Some),
            Input::Start(_)
            | Input::StartWithHandover(_)
            | Input::TakeDown(_)
            | Input::Refresh(_)
            | Input::Rehearse(_)
            | Input::ResolveRecipient(_)
            | Input::Stop(_)
            | Input::Current(_)
            | Input::Metaflows
            | Input::MetaflowsWithIds
            | Input::Replace(_)
            | Input::LaunchStatus(_)
            | Input::Observe(_)
            | Input::ObserveSends(_)
            | Input::SnapshotSends(_)
            | Input::ObserveSender(_)
            | Input::ObserveDeliveries(_)
            | Input::ResolveCaller(_)
            | Input::Report(_)
            | Input::Bind(_)
            | Input::Identify(_)
            | Input::IdentifyThread(_)
            | Input::Lock(_)
            | Input::Deliver(_)
            | Input::Acknowledge(_)
            | Input::ArchiveRequest(_)
            | Input::Release(_)
            | Input::Send(_)
            | Input::SendSeveral(_)
            | Input::Interrupt(_)
            | Input::DeliverAll(_)
            | Input::Launch(_)
            | Input::BindSeat(_)
            | Input::Adopt(_)
            | Input::HarnessReset(_)
            | Input::Keep(_)
            | Input::Drop(_)
            | Input::Glance(_)
            | Input::Read(_)
            | Input::Cancel(_)
            | Input::Silence(_)
            | Input::Clear(_)
            | Input::ClearAll
            | Input::Push(_)
            | Input::Queues
            | Input::Hot
            | Input::Remind(_)
            | Input::Answer(_)
            | Input::CloseRequest(_) => Ok(None),
        }
    }
}

impl RecordsPendingThread for FlowStore {
    fn record_pending_thread(
        &self,
        pending: &PendingLaunch,
        thread_id: String,
    ) -> Result<bool, StoreError> {
        self.record_thread(pending, thread_id)
    }
}

impl ConfirmsStartedFlow for FlowStore {
    fn confirm_started(&self, flow_id: &str) -> Result<Output, StoreError> {
        self.confirm_start(flow_id)
    }
}

impl ConfiguresFlowStore for FlowStore {
    fn configuration(&self) -> Result<Configuration, StoreError> {
        Ok(self.stored_configuration()?.with_runtime(
            &self.runtime_configuration()?,
            &self.delivery_configuration()?,
        ))
    }

    fn configure(&self, configuration: Configuration) -> Result<(), StoreError> {
        self.engine.commit_atomic(
            self.engine
                .begin_atomic_commit()
                .mutate(
                    self.configuration,
                    FlowStoreConfiguration::from(&configuration),
                )
                .mutate(
                    self.runtime_configuration,
                    RuntimeConfiguration::from(&configuration),
                )
                .mutate(
                    self.delivery_tables.configuration,
                    DeliveryConfiguration::from(&configuration),
                ),
        )?;
        Ok(())
    }

    fn runtime_configuration(&self) -> Result<RuntimeConfiguration, StoreError> {
        if let Some(snapshot) = self.configuration_snapshot()? {
            return Ok(RuntimeConfiguration::from(&snapshot.configured_nexus.0));
        }
        let records = self
            .engine
            .match_records(QueryPlan::key(
                self.runtime_configuration,
                RecordKey::new(RUNTIME_CONFIGURATION_KEY),
            ))?
            .records()
            .to_vec();
        match records.as_slice() {
            [configuration] => Ok(configuration.clone()),
            _ => Err(StoreError::StateInvariant),
        }
    }

    fn configure_runtime(&self, configuration: RuntimeConfiguration) -> Result<(), StoreError> {
        self.engine.mutate_keyed(KeyedMutation::new(
            self.runtime_configuration,
            RecordKey::new(RUNTIME_CONFIGURATION_KEY),
            configuration,
        ))?;
        Ok(())
    }
}

trait RegistersBindings {
    fn register_flow_as(
        &self,
        flow_node: FlowNode,
        flow_type: String,
        role: Option<CallerIdentity>,
    ) -> Result<FlowRegistration, StoreError>;
}

impl RegistersBindings for FlowStore {
    fn register_flow_as(
        &self,
        flow_node: FlowNode,
        flow_type: String,
        role: Option<CallerIdentity>,
    ) -> Result<FlowRegistration, StoreError> {
        let _state = self
            .transitions_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        use unregistration::ParksUnregisteredSeats;
        if self.parked_flow(&flow_node.flow_id)?.is_some()
            || self.parked_native(&flow_node.session_id.0)?.is_some()
            || matches!(&flow_node.herdr_route_selection, HerdrRouteSelection::Available(route)
                if self.parked_route(route)?)
        {
            return Ok(FlowRegistration::ConflictingBinding);
        }
        if role
            .as_ref()
            .is_some_and(|role| role.flow_id != flow_node.flow_id)
        {
            return Ok(FlowRegistration::ConflictingBinding);
        }
        let HerdrRouteSelection::Available(route) = flow_node.herdr_route_selection.clone() else {
            return Ok(FlowRegistration::ConflictingBinding);
        };
        if let Some(flow) = self.flow(&flow_node.flow_id.0)? {
            if flow.session_id_option.as_ref() != Some(&flow_node.session_id)
                || flow.harness_kind != flow_node.harness_kind
            {
                return Ok(FlowRegistration::ConflictingBinding);
            }
            match self.herdr_route(&flow_node.flow_id.0)? {
                Some(existing) if existing.herdr_route != route => {
                    return Ok(FlowRegistration::ConflictingBinding);
                }
                Some(_) => {}
                None => {
                    self.engine.assert(Assertion::new(
                        self.herdr_routes,
                        FlowHerdrRouteRecord {
                            flow_id: flow_node.flow_id.clone(),
                            herdr_route: route,
                        },
                    ))?;
                }
            }
            if let Some(role) = role {
                match self.role(&flow_node.flow_id.0)? {
                    Some(existing) if existing != role => {
                        return Ok(FlowRegistration::ConflictingBinding);
                    }
                    Some(_) => {}
                    None => {
                        self.engine.assert(Assertion::new(
                            self.roles,
                            StoredRole {
                                caller_identity: role,
                                visitor_registration_option: None,
                            },
                        ))?;
                    }
                }
            }
            return Ok(FlowRegistration::Registered(Box::new(flow_node)));
        }
        let lifecycle = flow_node.flow_lifecycle.clone();
        let record = FlowRecord {
            flow_id: flow_node.flow_id.clone(),
            flow_type: signal_flow::FlowType(flow_type),
            origin: flow_node.origin.clone(),
            session_id_option: Some(flow_node.session_id.clone()),
            harness_kind: flow_node.harness_kind.clone(),
            endpoint_selection: flow_node.endpoint_selection.clone(),
            flow_lifecycle: lifecycle,
            generation: Generation(1),
        };
        let commit = self
            .engine
            .begin_atomic_commit()
            .assert(self.flows, record)
            .assert(
                self.herdr_routes,
                FlowHerdrRouteRecord {
                    flow_id: flow_node.flow_id.clone(),
                    herdr_route: route,
                },
            );
        let commit = match role {
            Some(role) => commit.assert(
                self.roles,
                StoredRole {
                    caller_identity: role,
                    visitor_registration_option: None,
                },
            ),
            None => commit,
        };
        self.commit_flow_bindings(commit)?;
        Ok(FlowRegistration::Registered(Box::new(flow_node)))
    }
}

impl RegistersFlowIdentity for FlowStore {
    fn register_flow(&self, flow_node: FlowNode) -> Result<FlowRegistration, StoreError> {
        let flow_type = match flow_node.harness_kind {
            HarnessKind::Codex => "codex-registered".into(),
            HarnessKind::Claude => "claude-registered".into(),
        };
        self.register_flow_as(flow_node, flow_type, None)
    }

    fn register_flow_in_role(
        &self,
        flow_node: FlowNode,
        role: CallerIdentity,
    ) -> Result<FlowRegistration, StoreError> {
        let flow_type = match flow_node.harness_kind {
            HarnessKind::Codex => "codex-registered".into(),
            HarnessKind::Claude => "claude-registered".into(),
        };
        self.register_flow_as(flow_node, flow_type, Some(role))
    }
}

impl RegistersExistingFlow for FlowStore {
    fn adopt_existing_flow(
        &self,
        flow_node: FlowNode,
        role: CallerIdentity,
        address: Address,
        binding: &meta_signal_flow::FlowBinding,
        resumed_claude: Option<ResumedClaudeSeat>,
        responder_endpoint: Option<signal_flow::EndpointPath>,
    ) -> Result<ExistingSeatAdoption, StoreError> {
        use crate::generated::memory::SeatStanding;
        use current_seat::{SeatDecision, SeatEvent};
        use down::RecordsDown;
        use harness_reset::RecordsHarnessResets;
        use meta_signal_flow::FlowBindingRefusalReason as Refusal;
        use successor::OwesSuccessors;
        // A report's CurrentSeat and this adoption cannot interleave.
        let _state = self
            .transitions_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        use unregistration::ParksUnregisteredSeats;
        if self.down(&address)?.is_some()
            || self.parked_owner(&address)?.is_some()
            || self.parked_flow(&flow_node.flow_id)?.is_some()
            || self.parked_native(&flow_node.session_id.0)?.is_some()
            || matches!(&flow_node.herdr_route_selection, HerdrRouteSelection::Available(route)
                if self.parked_route(route)?)
        {
            return Ok(ExistingSeatAdoption::Refused(Refusal::AddressOwnerUnknown));
        }
        if role.flow_id != flow_node.flow_id || role.aspect != address.aspect {
            return Ok(ExistingSeatAdoption::Refused(Refusal::RoleMismatch));
        }
        if !faculties::AdmitsIncarnationModel::admits_native_model(
            self,
            &address,
            &role.flow_id.0,
            &role.model_name.0,
        )? {
            return Ok(ExistingSeatAdoption::Refused(Refusal::RoleMismatch));
        }
        let HerdrRouteSelection::Available(route) = flow_node.herdr_route_selection.clone() else {
            return Ok(ExistingSeatAdoption::Refused(Refusal::AnatomyMismatch));
        };
        let existing_metaflow = self.stored_metaflow(&address)?;
        let existing_flow = self.flow(&flow_node.flow_id.0)?;
        let id = &flow_node.flow_id.0;
        let existing_route = self.herdr_route(id)?;
        let existing_birth = self.seat_birth(id)?;
        let existing_owner_proof = self.native_owner_proof_record(id)?;
        let ended_claude = flow_node.harness_kind == HarnessKind::Claude
            && matches!(
                self.seat_decision(id)?,
                SeatDecision::Observed(SeatStanding::Ended)
            );
        let recovering = if flow_node.harness_kind == HarnessKind::Claude
            && (ended_claude
                || existing_flow
                    .as_ref()
                    .is_some_and(|old| !old.flow_lifecycle.is_live()))
        {
            let Some(resumed) = resumed_claude else {
                return Ok(ExistingSeatAdoption::Refused(Refusal::DeadProcess));
            };
            // Takeover records CurrentSeat Ended independently of the old
            // FlowRecord and the Address. Accept the same owner whether its
            // Address has already been normalized to Asleep or not. Neither
            // a stopped/retired seat, a pending launch, nor an older/different
            // owner can become live here.
            use crate::harness_reset::{ExitProof, ProcFs, ProvesExit};
            if !ended_claude
                || !existing_flow.as_ref().is_some_and(|old| {
                    matches!(
                        old.flow_lifecycle,
                        FlowLifecycle::Active | FlowLifecycle::Exited
                    )
                })
                || !existing_metaflow
                    .as_ref()
                    .is_some_and(|old| match &old.metaflow.state {
                        MetaflowState::Awake(current) => current == &flow_node.flow_id,
                        MetaflowState::Asleep => {
                            old.metaflow.past.0.last() == Some(&flow_node.flow_id)
                        }
                    })
                || !existing_route
                    .as_ref()
                    .is_some_and(|old| old.herdr_route.herdr_terminal_id != route.herdr_terminal_id)
                || existing_birth.as_ref().is_some_and(|old| {
                    old.process == resumed.process
                        || !matches!(old.process.exit_proof(&ProcFs), ExitProof::Exited(_))
                })
                || self.address_hold(id)?.is_some()
                || self.harness_reset_record(id)?.is_some()
                || self.successor_intent(&address)?.is_some()
                || self.down_has_competing_launch(&address)?
            {
                return Ok(ExistingSeatAdoption::Refused(Refusal::AddressOwnerUnknown));
            }
            // If this seat came from Adopt, its last process must be dead,
            // not merely displaced by another process naming the same UUID.
            // Launched seats without an owner proof still require the
            // committed Ended observation and the new native proof.
            if let Some(old) = &existing_owner_proof
                && (old.native_owner_proof.harness_kind != flow_node.harness_kind
                    || old.native_owner_proof.native_session_id.0 != flow_node.session_id.0
                    || old
                        .native_owner_proof
                        .current_process_state(self.native_owner_environment().as_ref())
                        != NativeOwnerState::Dead)
            {
                return Ok(ExistingSeatAdoption::Refused(Refusal::AddressOwnerUnknown));
            }
            if resumed.process.pid.0 != binding.process_identity.process_id.0
                || resumed.process.started.0.to_string()
                    != binding.process_identity.process_start_token.0
            {
                return Ok(ExistingSeatAdoption::Refused(Refusal::ProcessMismatch));
            }
            Some(resumed)
        } else {
            None
        };
        let already_bound_elsewhere = self
            .engine
            .match_records(QueryPlan::all(self.metaflows))?
            .records()
            .iter()
            .any(|stored| {
                stored.metaflow.address != address
                    && matches!(
                        &stored.metaflow.state,
                        MetaflowState::Awake(current) if current == &flow_node.flow_id
                    )
            });
        if already_bound_elsewhere {
            return Ok(ExistingSeatAdoption::Refused(Refusal::DuplicateFlowId));
        }
        let mut metaflow = existing_metaflow
            .as_ref()
            .map(|stored| stored.metaflow.clone())
            .unwrap_or(Metaflow {
                address: address.clone(),
                state: MetaflowState::Asleep,
                past: flow_ethos::generated::library::Past(Vec::new()),
                queue: flow_ethos::generated::library::Queue(Vec::new()),
            });
        let already_current = metaflow.state == MetaflowState::Awake(flow_node.flow_id.clone());
        let previous_flow = match &metaflow.state {
            MetaflowState::Awake(current) if current == &flow_node.flow_id => None,
            MetaflowState::Awake(_) => {
                let MetaflowState::Awake(current) = &metaflow.state else {
                    unreachable!();
                };
                let Some(previous) = self.flow(&current.0)? else {
                    return Ok(ExistingSeatAdoption::Refused(Refusal::AddressOwnerUnknown));
                };
                let Some(proof) = self.native_owner_proof(&current.0)? else {
                    return Ok(ExistingSeatAdoption::Refused(Refusal::AddressOwnerUnknown));
                };
                if proof.harness_kind != previous.harness_kind
                    || previous
                        .session_id_option
                        .as_ref()
                        .map(|session| session.0.as_str())
                        != Some(proof.native_session_id.0.as_str())
                {
                    return Ok(ExistingSeatAdoption::Refused(Refusal::AddressOwnerUnknown));
                }
                match proof.current_process_state(self.native_owner_environment().as_ref()) {
                    NativeOwnerState::Live => {
                        return Ok(ExistingSeatAdoption::Refused(Refusal::AddressOwnerLive));
                    }
                    NativeOwnerState::Unknown => {
                        return Ok(ExistingSeatAdoption::Refused(Refusal::AddressOwnerUnknown));
                    }
                    NativeOwnerState::Dead => Some(current.clone()),
                }
            }
            MetaflowState::Asleep => None,
        };
        if let Some(previous) = &previous_flow {
            metaflow.past.0.push(previous.clone());
        }
        metaflow.past.0.retain(|past| past != &flow_node.flow_id);
        metaflow.state = MetaflowState::Awake(flow_node.flow_id.clone());

        if let Some(existing) = &existing_flow {
            if existing.session_id_option.as_ref() != Some(&flow_node.session_id)
                || existing.harness_kind != flow_node.harness_kind
            {
                return Ok(ExistingSeatAdoption::Refused(
                    Refusal::NativeIdentityMismatch,
                ));
            }
            if self
                .role(&flow_node.flow_id.0)?
                .is_some_and(|stored| stored != role)
            {
                return Ok(ExistingSeatAdoption::Refused(Refusal::RoleMismatch));
            }
        }
        let lifecycle = match flow_node.flow_lifecycle {
            FlowLifecycle::Pending | FlowLifecycle::Active => FlowLifecycle::Active,
            FlowLifecycle::Stopped | FlowLifecycle::Retired | FlowLifecycle::Exited => {
                return Ok(ExistingSeatAdoption::Refused(Refusal::DeadProcess));
            }
        };
        let flow_record = FlowRecord {
            flow_id: flow_node.flow_id.clone(),
            flow_type: signal_flow::FlowType(format!("{:?}:{}", role.aspect, role.model_name.0)),
            origin: flow_node.origin.clone(),
            session_id_option: Some(flow_node.session_id.clone()),
            harness_kind: flow_node.harness_kind.clone(),
            endpoint_selection: flow_node.endpoint_selection.clone(),
            flow_lifecycle: lifecycle,
            generation: existing_flow
                .as_ref()
                .map_or(Generation(1), |flow| flow.generation),
        };
        let Some(environment) = self.native_owner_environment() else {
            return Ok(ExistingSeatAdoption::Refused(Refusal::AddressOwnerUnknown));
        };
        let Some(owner_proof) = NativeOwnerProof::from_binding(binding, &environment) else {
            return Ok(ExistingSeatAdoption::Refused(Refusal::AddressOwnerUnknown));
        };
        let owner_proof = NativeOwnerProofRecord {
            flow_id: flow_node.flow_id.clone(),
            native_owner_proof: owner_proof,
        };
        let existing_role = self.role(id)?;
        if flow_node.harness_kind == HarnessKind::Codex
            && already_current
            && existing_flow.as_ref().is_some_and(|old| {
                old.flow_lifecycle == FlowLifecycle::Active
                    && old.session_id_option == flow_record.session_id_option
                    && old.harness_kind == flow_record.harness_kind
            })
            && existing_route
                .as_ref()
                .is_some_and(|row| row.herdr_route == route)
            && existing_role.as_ref() == Some(&role)
            && existing_owner_proof
                .as_ref()
                .is_none_or(|proof| proof == &owner_proof)
        {
            // Repeating the same binding is not a fresh adoption, and
            // wakes no responder (including an observation-only Register).
            return Ok(ExistingSeatAdoption::Bound(Box::new(flow_node)));
        }
        let mut commit = self.engine.begin_atomic_commit();
        let grant = responder_endpoint
            .filter(|_| flow_node.harness_kind == HarnessKind::Codex && !already_current)
            .map(|endpoint| ResponderAuthority {
                flow_id: flow_node.flow_id.clone(),
                address: address.clone(),
                generation: flow_record.generation,
                route: route.clone(),
                role: role.clone(),
                process: owner_proof.native_owner_proof.clone(),
                endpoint,
            });
        commit = match grant {
            Some(grant) if self.responder_authority(id)?.is_some() => {
                commit.mutate(self.codex_responder_authority, grant)
            }
            Some(grant) => commit.assert(self.codex_responder_authority, grant),
            None => self.stage_authority_revocation(commit, id)?,
        };
        if let Some(resumed) = recovering {
            use crate::binding::ChecksProcessIdentity;
            use transitions::StagesObservationAudit;
            if !binding.process_identity.is_live_process() {
                return Ok(ExistingSeatAdoption::Refused(Refusal::DeadProcess));
            }
            let standing = SeatStanding::Alive(resumed.activity);
            let birth = crate::generated::memory::SeatBirth {
                flow_id: flow_node.flow_id.clone(),
                herdr_route: route.clone(),
                process: resumed.process,
            };
            commit = match existing_birth {
                Some(_) => commit.mutate(self.seat_births, birth),
                None => commit.assert(self.seat_births, birth),
            };
            commit = self.stage_observation_audit(
                commit,
                crate::generated::overriding::Seat {
                    flow_id: flow_node.flow_id.clone(),
                    address: address.clone(),
                },
                &standing,
            )?;
            commit = self.stage_current_event(commit, id, SeatEvent::NewIncarnation(standing))?;
        }
        commit = match existing_flow {
            Some(_) => commit.mutate(self.flows, flow_record),
            None => commit.assert(self.flows, flow_record),
        };
        commit = match existing_route {
            Some(_) => commit.mutate(
                self.herdr_routes,
                FlowHerdrRouteRecord {
                    flow_id: flow_node.flow_id.clone(),
                    herdr_route: route,
                },
            ),
            None => commit.assert(
                self.herdr_routes,
                FlowHerdrRouteRecord {
                    flow_id: flow_node.flow_id.clone(),
                    herdr_route: route,
                },
            ),
        };
        if existing_role.is_none() {
            commit = commit.assert(
                self.roles,
                StoredRole {
                    caller_identity: role,
                    visitor_registration_option: None,
                },
            );
        }
        commit = match existing_owner_proof {
            Some(_) => commit.mutate(self.native_owner_proofs, owner_proof),
            None => commit.assert(self.native_owner_proofs, owner_proof),
        };
        if let Some(previous) = previous_flow.filter(|previous| previous != &flow_node.flow_id) {
            commit = self.stage_authority_revocation(commit, &previous.0)?;
            if let Some(mut old) = self.flow(&previous.0)?
                && old.flow_lifecycle.is_live()
            {
                old.flow_lifecycle = FlowLifecycle::Exited;
                commit = commit.mutate(self.flows, old);
            }
        }
        commit = match existing_metaflow {
            Some(_) => commit.mutate(self.metaflows, StoredMetaflow { metaflow }),
            None => commit.assert(self.metaflows, StoredMetaflow { metaflow }),
        };
        // The adopted flow is the Address's receiving flow from this commit:
        // what the flow it displaced owed there is taken over in it.
        commit = pending_reap::ReassignsPendingReaps::reaps_reassigned(
            self,
            &address,
            Some(&flow_node.flow_id),
            commit,
        )?
        .commit;
        #[cfg(test)]
        {
            use crate::test_faults::{InjectsCrashes, RefusedWrite};
            self.faults.attempted("Adoption");
            if self.faults.refused_now(RefusedWrite::Adoption) {
                return Err(StoreError::StateInvariant);
            }
        }
        self.commit_flow_bindings(commit)?;
        // The Nexus's Codex responder set follows this signal. An adopted
        // seat was committed without announcing it, so no connection ever
        // subscribed to that thread until an unrelated store change. With
        // no thread events, its first rest could not drain durable work.
        self.launch_changes.announce();
        Ok(ExistingSeatAdoption::Bound(Box::new(flow_node)))
    }
}

impl ReadsFlowRoles for FlowStore {
    fn role(&self, flow_id: &str) -> Result<Option<CallerIdentity>, StoreError> {
        let records = self
            .engine
            .match_records(QueryPlan::key(self.roles, RecordKey::new(flow_id)))?
            .records()
            .to_vec();
        match records.as_slice() {
            [] => Ok(None),
            [role] => Ok(Some(role.caller_identity.clone())),
            _ => Err(StoreError::StateInvariant),
        }
    }

    fn flows_in_pane(
        &self,
        herdr_session_name: &str,
        herdr_pane_id: &str,
    ) -> Result<Vec<FlowNode>, StoreError> {
        let mut nodes = Vec::new();
        let successions = metaflow::ReadsSuccession::successions(self)?;
        for node in self.flow_nodes()? {
            let HerdrRouteSelection::Available(route) = &node.herdr_route_selection else {
                continue;
            };
            if route.herdr_session_name.0 != herdr_session_name
                || route.herdr_pane_id.0 != herdr_pane_id
                || !node.flow_lifecycle.is_live()
                || matches!(
                    metaflow::ReadsSuccessionIndex::of(&successions, &node.flow_id.0),
                    metaflow::Succession::Superseded { .. }
                )
            {
                continue;
            }
            nodes.push(node);
        }
        Ok(nodes)
    }
}

/// A zero-part launch is proven at the boundary that still holds the exact
/// composed payload. Once reserved, a launch attempt retains its aggregate
/// hash but not the part vector, so every reservation path must reject a
/// mixture of empty and non-empty prompt-shape markers before persisting it.
pub(crate) trait ChecksEmptyPromptShape {
    fn has_consistent_empty_prompt_shape(&self) -> bool;
}

impl ChecksEmptyPromptShape for ComposedLaunch {
    fn has_consistent_empty_prompt_shape(&self) -> bool {
        use sha2::{Digest, Sha256};
        let empty_hash = format!("{:x}", Sha256::digest([]));
        let body_empty = self.first_prompt_payload.first_prompt_body.0.is_empty();
        let parts_empty = self.first_prompt_payload.prompt_part_vector.is_empty();
        let hash_empty = self.first_prompt_payload.prompt_sha256.0 == empty_hash;
        body_empty == parts_empty && parts_empty == hash_empty
    }
}

impl ReservesLaunchAttempt for FlowStore {
    fn reserve_launch_attempt(
        &self,
        launch: &ComposedLaunch,
        origin: Origin,
    ) -> Result<LaunchAttemptReservation, StoreError> {
        if !launch.has_consistent_empty_prompt_shape() {
            return Ok(LaunchAttemptReservation::Conflict);
        }
        let launch_request_id = launch.launch_profile.launch_request_id.clone();
        if self.launch_revoked(&launch_request_id.0)? {
            return Ok(LaunchAttemptReservation::Conflict);
        }
        let prompt_sha256 = launch.first_prompt_payload.prompt_sha256.clone();
        // The reservation still holds the whole USER body. Check the frozen
        // suffix here, then bind the native intent to the reserved body hash.
        use down::RecordsDown;
        if let Some(crystals) =
            self.down_start_crystals(&launch.launch_profile.address, &launch_request_id)?
        {
            use sha2::{Digest, Sha256};
            let body = &launch.first_prompt_payload.first_prompt_body.0;
            if !body.ends_with(&crystals)
                || prompt_sha256.0 != format!("{:x}", Sha256::digest(body.as_bytes()))
            {
                return Ok(LaunchAttemptReservation::Conflict);
            }
        }
        if let Some(existing) = self.stored_launch_attempt(&launch_request_id.0)? {
            return Ok(
                if existing.launch_attempt.prompt_sha256 == prompt_sha256
                    && existing.launch_attempt.launch_profile == launch.launch_profile
                    && existing.launch_attempt.origin == origin
                {
                    LaunchAttemptReservation::Existing(existing.launch_attempt)
                } else {
                    LaunchAttemptReservation::Conflict
                },
            );
        }
        if self.has_parked_origin(&launch_request_id)? {
            use overriding::DecidesParkedLaunches;
            if !self.start_permitted(&launch_request_id)?
                || !self.start_origin_proven(&launch_request_id)?
                || !self
                    .unbegun_launch(&launch_request_id)?
                    .is_some_and(|proof| {
                        proof.profile == launch.launch_profile && proof.origin == origin
                    })
            {
                return Err(StoreError::StateInvariant);
            }
        }
        use crate::generated::overriding::ParkedLaunch;
        let attempt = crate::generated::operation::LaunchReservation {
            composed_launch: launch.clone(),
            origin,
        }
        .attempt();
        // The server is chosen once, before the attempt exists: a pin with
        // no attempt is never read, an attempt is never without its pin.
        {
            use codex_server_pin::PinsCodexLaunches;
            self.pin_codex_launch(launch)?;
        }
        self.engine.assert(Assertion::new(
            self.launch_attempts,
            StoredLaunchAttempt {
                launch_attempt: attempt.clone(),
            },
        ))?;
        self.launch_changes.announce();
        Ok(LaunchAttemptReservation::Reserved(attempt))
    }
}

/// Both native and prompt intent records must agree on which profiles can
/// legitimately compose no first turn. Explicit empty preserves the shape
/// of historical records; permission for a new native launch is separate.
trait AllowsEmptyComposition {
    fn allows_empty_composition(&self) -> bool;
}
impl AllowsEmptyComposition for signal_flow::LaunchProfile {
    fn allows_empty_composition(&self) -> bool {
        self.flow_kind == signal_flow::FlowKind::Simplified
            && self.instruction_prompt.0.is_empty()
            && match &self.tool_set {
                signal_flow::ToolSet::Default => true,
                signal_flow::ToolSet::Explicit(tools) => tools.is_empty(),
            }
    }
}

impl RecordsNativeLaunchIntent for FlowStore {
    fn record_native_launch_intent(&self, intent: NativeLaunchIntent) -> Result<bool, StoreError> {
        use launch_reservation_owner::{ClaimAttemptPhase, TracksLaunchClaims};
        use overriding::DecidesParkedLaunches;
        use sha2::{Digest, Sha256};
        let Some(mut stored) = self.stored_launch_attempt(&intent.launch_request_id.0)? else {
            return Ok(false);
        };
        use down::RecordsDown;
        let profile = &stored.launch_attempt.launch_profile;
        let frozen = self.down_start_crystals(&profile.address, &intent.launch_request_id)?;
        if frozen.is_none() && self.down(&profile.address)?.is_some() {
            return Ok(false);
        }
        if frozen.is_some()
            && (profile.flow_id_option.is_some()
                || profile.remembering
                    != signal_flow::Remembering::Predecessors(signal_flow::RememberingDepth(0)))
        {
            return Ok(false);
        }
        let empty_start = intent.prompt_sha256_vector.is_empty()
            && (profile.allows_empty_composition()
                || (profile.instruction_prompt.0.is_empty()
                    && frozen.as_ref().is_some_and(String::is_empty)))
            && intent.prompt_sha256.0 == format!("{:x}", Sha256::digest([]));
        if stored.launch_attempt.launch_attempt_phase != LaunchAttemptPhase::Reserved
            || stored.launch_attempt.prompt_sha256 != intent.prompt_sha256
            || stored.launch_attempt.launch_profile.model_name != intent.model_name
            || stored.launch_attempt.launch_profile.effort != intent.effort
            || (intent.prompt_sha256_vector.is_empty() && !empty_start)
            || !intent
                .prompt_sha256_vector
                .iter()
                .map(|hash| hash.0.as_str())
                .chain([intent.system_prompt_sha256.0.as_str()])
                .all(|hash| {
                    hash.len() == 64
                        && hash
                            .bytes()
                            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
                })
            || stored.launch_attempt.native_launch_intent_option.is_some()
        {
            return Ok(false);
        }
        let request = intent.launch_request_id.clone();
        if self.launch_outcome(&request.0)?.is_some() {
            return Ok(false);
        }
        if self.has_parked_origin(&request)?
            && !matches!(self.launch_claim(&request)?, Some(claim)
                if intent.harness_kind == HarnessKind::Claude
                    && matches!(claim.phase, ClaimAttemptPhase::Held(_))
                    && claim.refusal.is_none())
            && (!self.start_permitted(&request)? || !self.start_origin_proven(&request)?)
        {
            return Ok(false);
        }
        stored.launch_attempt.launch_attempt_phase = LaunchAttemptPhase::NativeLaunchIntentRecorded;
        let request_key = RecordKey::new(intent.launch_request_id.0.clone());
        stored.launch_attempt.native_launch_intent_option = Some(intent);
        let commit = self
            .engine
            .begin_atomic_commit()
            .mutate(self.launch_attempts, stored);
        let mut commit = self.stage_forget_unbegun_launch(commit, &request)?;
        if !self
            .engine
            .match_records(QueryPlan::key(
                self.launch_start_permits,
                request_key.clone(),
            ))?
            .records()
            .is_empty()
        {
            commit = commit.retract(self.launch_start_permits, request_key.clone());
        }
        if !self
            .engine
            .match_records(QueryPlan::key(self.held_launches, request_key.clone()))?
            .records()
            .is_empty()
        {
            commit = commit.retract(self.held_launches, request_key);
        }
        self.engine.commit_atomic(commit)?;
        self.launch_changes.announce();
        Ok(true)
    }
}

impl RecordsNativeLaunchBinding for FlowStore {
    fn record_native_launch_binding(
        &self,
        binding: NativeLaunchBinding,
    ) -> Result<bool, StoreError> {
        let Some(mut stored) = self.stored_launch_attempt(&binding.launch_request_id.0)? else {
            return Ok(false);
        };
        let Some(intent) = stored.launch_attempt.native_launch_intent_option.as_ref() else {
            return Ok(false);
        };
        if stored.launch_attempt.launch_attempt_phase
            != LaunchAttemptPhase::NativeLaunchIntentRecorded
            || intent.launch_request_id != binding.launch_request_id
            || intent.harness_kind != binding.harness_kind
            || binding.herdr_pane_binding.launch_request_id != binding.launch_request_id
            || stored.launch_attempt.native_launch_binding_option.is_some()
        {
            return Ok(false);
        }
        #[cfg(test)]
        {
            use test_faults::{InjectsCrashes, RefusedWrite};
            if self.faults.refused_now(RefusedWrite::NativeLaunchBinding) {
                return Ok(false);
            }
        }
        stored.launch_attempt.launch_attempt_phase = LaunchAttemptPhase::NativeBound;
        stored.launch_attempt.native_launch_binding_option = Some(binding);
        self.mutate_launch_attempt(stored)?;
        Ok(true)
    }
}

impl RecordsRegistrationAcknowledgement for FlowStore {
    fn record_registration_acknowledgement(
        &self,
        acknowledgement: RegistrationAcknowledgement,
    ) -> Result<bool, StoreError> {
        let Some(mut stored) = self.stored_launch_attempt(&acknowledgement.launch_request_id.0)?
        else {
            return Ok(false);
        };
        let Some(binding) = stored.launch_attempt.native_launch_binding_option.as_ref() else {
            return Ok(false);
        };
        if stored.launch_attempt.launch_attempt_phase != LaunchAttemptPhase::NativeBound
            || acknowledgement.launch_request_id != binding.launch_request_id
            || acknowledgement.flow_id != binding.flow_id
            || acknowledgement.native_session_id != binding.native_session_id
            || acknowledgement.herdr_pane_binding != binding.herdr_pane_binding
            || stored
                .launch_attempt
                .registration_acknowledgement_option
                .is_some()
        {
            return Ok(false);
        }
        // The seat's binding is witnessed and its flow registered: the
        // launch takes its Address now, before the first prompt, so the
        // seat's first tool call is identified. A refused taking refuses
        // the acknowledgement.
        let flow_id = acknowledgement.flow_id.clone();
        let commit = match self.held(
            &stored.launch_attempt.launch_profile,
            &flow_id.0,
            self.engine.begin_atomic_commit(),
        )? {
            Ok(commit) => commit,
            Err(_) => return Ok(false),
        };
        #[cfg(test)]
        test_faults::PausesAckCommit::await_ack_commit(&self.faults);
        stored.launch_attempt.launch_attempt_phase = LaunchAttemptPhase::RegistrationAcknowledged;
        stored.launch_attempt.registration_acknowledgement_option = Some(acknowledgement);
        self.engine
            .commit_atomic(commit.mutate(self.launch_attempts, stored))?;
        #[cfg(test)]
        test_faults::InjectsCrashes::crash_if_armed(
            &self.faults,
            test_faults::CrashPoint::AfterAcknowledgement,
        );
        self.launch_changes.announce();
        Ok(true)
    }
}

impl RecordsPromptDeliveryIntent for FlowStore {
    fn record_prompt_delivery_intent(
        &self,
        intent: PromptDeliveryIntent,
    ) -> Result<bool, StoreError> {
        use sha2::{Digest, Sha256};
        let Some(mut stored) = self.stored_launch_attempt(&intent.launch_request_id.0)? else {
            return Ok(false);
        };
        let Some(acknowledgement) = stored
            .launch_attempt
            .registration_acknowledgement_option
            .as_ref()
        else {
            return Ok(false);
        };
        let Some(binding) = stored.launch_attempt.native_launch_binding_option.as_ref() else {
            return Ok(false);
        };
        let Some(native_intent) = stored.launch_attempt.native_launch_intent_option.as_ref() else {
            return Ok(false);
        };
        // The first part is the one about to be submitted; no Stop count
        // can be negative.
        use down::RecordsDown;
        let profile = &stored.launch_attempt.launch_profile;
        let frozen = self.down_start_crystals(&profile.address, &intent.launch_request_id)?;
        if frozen.is_none() && self.down(&profile.address)?.is_some() {
            return Ok(false);
        }
        let empty_start = native_intent.prompt_sha256_vector.is_empty()
            && native_intent.prompt_sha256.0 == format!("{:x}", Sha256::digest([]))
            && intent.prompt_sha256 == native_intent.prompt_sha256
            && (profile.allows_empty_composition()
                || (profile.instruction_prompt.0.is_empty()
                    && frozen.as_ref().is_some_and(String::is_empty)));
        let valid_parts = intent.prompt_sha256_vector == native_intent.prompt_sha256_vector
            && if native_intent.prompt_sha256_vector.is_empty() {
                empty_start && intent.parts_submitted == signal_flow::PartsSubmitted(0)
            } else {
                intent.parts_submitted == signal_flow::PartsSubmitted(1)
            }
            && intent.stops_reported >= signal_flow::StopsReported(0);
        let valid_boundary = match &intent.native_transcript_boundary {
            signal_flow::NativeTranscriptBoundary::Existing(cursor) => {
                cursor.native_session_id == intent.native_session_id
                    && cursor.harness_kind == intent.harness_kind
                    && cursor.transcript_byte_offset >= signal_flow::TranscriptByteOffset(0)
                    && !cursor.transcript_device.0.is_empty()
                    && cursor
                        .transcript_device
                        .0
                        .bytes()
                        .all(|byte| byte.is_ascii_digit())
                    && !cursor.transcript_inode.0.is_empty()
                    && cursor
                        .transcript_inode
                        .0
                        .bytes()
                        .all(|byte| byte.is_ascii_digit())
                    && cursor.transcript_prefix_sha256.0.len() == 64
                    && cursor
                        .transcript_prefix_sha256
                        .0
                        .bytes()
                        .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
            }
            signal_flow::NativeTranscriptBoundary::Absent(absence) => {
                absence.native_session_id == intent.native_session_id
                    && absence.harness_kind == intent.harness_kind
                    && !absence.transcript_root_device.0.is_empty()
                    && absence
                        .transcript_root_device
                        .0
                        .bytes()
                        .all(|byte| byte.is_ascii_digit())
                    && !absence.transcript_root_inode.0.is_empty()
                    && absence
                        .transcript_root_inode
                        .0
                        .bytes()
                        .all(|byte| byte.is_ascii_digit())
            }
        };
        if stored.launch_attempt.launch_attempt_phase
            != LaunchAttemptPhase::RegistrationAcknowledged
            || intent.prompt_sha256 != stored.launch_attempt.prompt_sha256
            || intent.launch_request_id != acknowledgement.launch_request_id
            || intent.flow_id != acknowledgement.flow_id
            || intent.native_session_id != acknowledgement.native_session_id
            || intent.harness_kind != binding.harness_kind
            || intent.model_name != native_intent.model_name
            || intent.effort != native_intent.effort
            || !valid_parts
            || intent.herdr_pane_binding != acknowledgement.herdr_pane_binding
            || !valid_boundary
            || stored
                .launch_attempt
                .prompt_delivery_intent_option
                .is_some()
        {
            return Ok(false);
        }
        stored.launch_attempt.launch_attempt_phase = LaunchAttemptPhase::PromptIntentRecorded;
        stored.launch_attempt.prompt_delivery_intent_option = Some(intent);
        self.mutate_launch_attempt(stored)?;
        Ok(true)
    }
}

impl RecordsPromptDeliveryResult for FlowStore {
    fn record_prompt_delivery_result(
        &self,
        result: PromptDeliveryResult,
    ) -> Result<bool, StoreError> {
        let launch_request_id = match &result {
            PromptDeliveryResult::Observed(receipt) => &receipt.launch_request_id,
            PromptDeliveryResult::Ambiguous(intent) => &intent.launch_request_id,
        };
        let Some(mut stored) = self.stored_launch_attempt(&launch_request_id.0)? else {
            return Ok(false);
        };
        let Some(intent) = stored.launch_attempt.prompt_delivery_intent_option.as_ref() else {
            return Ok(false);
        };
        let first_result = stored.launch_attempt.launch_attempt_phase
            == LaunchAttemptPhase::PromptIntentRecorded
            && stored
                .launch_attempt
                .prompt_delivery_result_option
                .is_none();
        let ambiguity_promotion = stored.launch_attempt.launch_attempt_phase
            == LaunchAttemptPhase::PromptAmbiguous
            && matches!(
                stored.launch_attempt.prompt_delivery_result_option,
                Some(PromptDeliveryResult::Ambiguous(_))
            )
            && matches!(&result, PromptDeliveryResult::Observed(_));
        let boundary_advancement = if stored.launch_attempt.launch_attempt_phase
            == LaunchAttemptPhase::PromptAmbiguous
        {
            match (
                stored.launch_attempt.prompt_delivery_result_option.as_ref(),
                &result,
            ) {
                (
                    Some(PromptDeliveryResult::Ambiguous(previous)),
                    PromptDeliveryResult::Ambiguous(updated),
                ) => {
                    previous.launch_request_id == updated.launch_request_id
                        && previous.prompt_sha256 == updated.prompt_sha256
                        && previous.flow_id == updated.flow_id
                        && previous.native_session_id == updated.native_session_id
                        && previous.harness_kind == updated.harness_kind
                        && previous.model_name == updated.model_name
                        && previous.effort == updated.effort
                        && previous.prompt_sha256_vector == updated.prompt_sha256_vector
                        && previous.parts_submitted == updated.parts_submitted
                        && previous.stops_reported == updated.stops_reported
                        && previous.herdr_pane_binding == updated.herdr_pane_binding
                        && matches!(
                        (&previous.native_transcript_boundary, &updated.native_transcript_boundary),
                        (
                            signal_flow::NativeTranscriptBoundary::Absent(absence),
                            signal_flow::NativeTranscriptBoundary::Existing(cursor),
                        ) if absence.native_session_id == cursor.native_session_id
                            && absence.harness_kind == cursor.harness_kind
                            && cursor.transcript_byte_offset >= signal_flow::TranscriptByteOffset(0)
                            && !cursor.transcript_device.0.is_empty()
                            && cursor.transcript_device.0.bytes().all(|byte| byte.is_ascii_digit())
                            && !cursor.transcript_inode.0.is_empty()
                            && cursor.transcript_inode.0.bytes().all(|byte| byte.is_ascii_digit())
                            && cursor.transcript_prefix_sha256.0.len() == 64
                            && cursor.transcript_prefix_sha256.0.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
                        )
                }
                _ => false,
            }
        } else {
            false
        };
        // The next part of a split first message is recorded before it is
        // typed: one more part submitted, the Stop count it waited on, and
        // nothing else changed.
        let part_advancement = stored.launch_attempt.launch_attempt_phase
            == LaunchAttemptPhase::PromptAmbiguous
            && match (
                stored.launch_attempt.prompt_delivery_result_option.as_ref(),
                &result,
            ) {
                (
                    Some(PromptDeliveryResult::Ambiguous(previous)),
                    PromptDeliveryResult::Ambiguous(updated),
                ) => {
                    let mut expected = previous.clone();
                    expected.parts_submitted.0 += 1;
                    expected.stops_reported = updated.stops_reported;
                    &expected == updated
                        && updated.stops_reported >= previous.stops_reported
                        && usize::try_from(updated.parts_submitted.0)
                            .is_ok_and(|parts| parts <= updated.prompt_sha256_vector.len())
                }
                _ => false,
            };
        if !first_result && !ambiguity_promotion && !boundary_advancement && !part_advancement {
            return Ok(false);
        }
        let phase = match &result {
            PromptDeliveryResult::Ambiguous(observed_intent) if observed_intent == intent => {
                LaunchAttemptPhase::PromptAmbiguous
            }
            PromptDeliveryResult::Ambiguous(observed_intent)
                if boundary_advancement || part_advancement =>
            {
                stored.launch_attempt.prompt_delivery_intent_option = Some(observed_intent.clone());
                LaunchAttemptPhase::PromptAmbiguous
            }
            PromptDeliveryResult::Observed(receipt)
                if receipt.launch_request_id == intent.launch_request_id
                    && receipt.prompt_sha256 == intent.prompt_sha256
                    && receipt.flow_id == intent.flow_id
                    && receipt.native_session_id == intent.native_session_id
                    && !receipt.native_turn_id.0.is_empty()
                    && receipt.receipt_sha256.0.len() == 64
                    && receipt
                        .receipt_sha256
                        .0
                        .bytes()
                        .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
                    && receipt.model_name == intent.model_name
                    && receipt.effort == intent.effort
                    && receipt.prompt_sha256_vector == intent.prompt_sha256_vector
                    && usize::try_from(intent.parts_submitted.0)
                        .is_ok_and(|parts| parts == intent.prompt_sha256_vector.len()) =>
            {
                LaunchAttemptPhase::PromptObserved
            }
            PromptDeliveryResult::Observed(_) | PromptDeliveryResult::Ambiguous(_) => {
                return Ok(false);
            }
        };
        stored.launch_attempt.launch_attempt_phase = phase;
        stored.launch_attempt.prompt_delivery_result_option = Some(result);
        self.mutate_launch_attempt(stored)?;
        Ok(true)
    }
}

impl RecordsLaunchOutcome for FlowStore {
    fn record_launch_outcome(
        &self,
        launch_request_id: &str,
        outcome: LaunchOutcome,
    ) -> Result<(), StoreError> {
        // A launch refused before it was confirmed gives back the Address
        // its flow held, in the write that settles it.
        let refused = matches!(
            outcome,
            LaunchOutcome::StartRejected(_)
                | LaunchOutcome::ReplaceRejected(ReplaceRejection::LaunchRefused(_))
        );
        use self::launch_cleanup::KeepsLaunchCleanups;
        use self::opened_thread::RecordsOpenedThreads;
        // Never settle a known opened thread as refused without leaving its
        // exact, independent pane and thread custody for another Nexus.
        let existing = self.launch_outcome(launch_request_id)?;
        use self::launch_no_pane::KeepsLaunchNoPane;
        use self::native_absence::KeepsNativeAbsence;
        let request = signal_flow::LaunchRequestId(launch_request_id.to_owned());
        if self.legacy_parked_unresolved(&request)? {
            return Err(StoreError::StateInvariant);
        }
        if let Some(no_pane) = self.launch_no_pane(&request)? {
            if !no_pane.matches_outcome(&outcome) {
                return Err(StoreError::StateInvariant);
            }
            if let Some(previous) = &existing {
                return if previous == &outcome {
                    Ok(())
                } else {
                    Err(StoreError::StateInvariant)
                };
            }
        }
        if let Some(no_native) = self.native_absence(&request)? {
            if !no_native.matches_outcome(&outcome) {
                return Err(StoreError::StateInvariant);
            }
            if let Some(previous) = &existing {
                return if previous == &outcome {
                    Ok(())
                } else {
                    Err(StoreError::StateInvariant)
                };
            }
            if !no_native.pane_done {
                return Err(StoreError::StateInvariant);
            }
        }
        if let Some(thread) = self.opened_thread(launch_request_id)? {
            if refused {
                self.begin_launch_cleanup(launch_request_id, &thread)?;
            }
            if let Some(
                previous @ (LaunchOutcome::StartRejected(_)
                | LaunchOutcome::ReplaceRejected(ReplaceRejection::LaunchRefused(_))),
            ) = &existing
            {
                return if previous == &outcome {
                    Ok(())
                } else {
                    Err(StoreError::StateInvariant)
                };
            }
        }
        let stored = StoredLaunchOutcome {
            launch_request_id: signal_flow::LaunchRequestId(launch_request_id.to_owned()),
            launch_outcome: outcome,
        };
        let commit =
            self.stage_forget_unbegun_launch(self.engine.begin_atomic_commit(), &request)?;
        let mut commit = if existing.is_some() {
            commit.mutate(self.launch_outcomes, stored)
        } else {
            commit.assert(self.launch_outcomes, stored)
        };
        let marker_key = RecordKey::new(launch_request_id);
        if !self
            .engine
            .match_records(QueryPlan::key(
                self.launch_start_permits,
                marker_key.clone(),
            ))?
            .records()
            .is_empty()
        {
            commit = commit.retract(self.launch_start_permits, marker_key.clone());
        }
        if !self
            .engine
            .match_records(QueryPlan::key(self.held_launches, marker_key.clone()))?
            .records()
            .is_empty()
        {
            commit = commit.retract(self.held_launches, marker_key);
        }
        if refused
            && let Some(binding) = self
                .launch_attempt(launch_request_id)?
                .and_then(|attempt| attempt.native_launch_binding_option)
        {
            commit = self.given_back(&binding.flow_id.0, commit)?;
        }
        self.engine.commit_atomic(commit)?;
        self.launch_changes.announce();
        Ok(())
    }

    fn launch_outcome(&self, launch_request_id: &str) -> Result<Option<LaunchOutcome>, StoreError> {
        let records = self
            .engine
            .match_records(QueryPlan::key(
                self.launch_outcomes,
                RecordKey::new(launch_request_id),
            ))?
            .records()
            .to_vec();
        match records.as_slice() {
            [] => Ok(None),
            [stored] => Ok(Some(stored.launch_outcome.clone())),
            _ => Err(StoreError::StateInvariant),
        }
    }
}

/// Writes a test fixture makes as an older Nexus, an outside event or a
/// crash could leave them.
#[cfg(test)]
pub(crate) trait AltersFlowRowsForTests {
    /// The flow's Herdr route is recorded no more: its row reads
    /// Unavailable.
    fn forget_route(&self, flow_id: &str);
    /// The flow's row records it Exited, as its own pane's going would.
    fn mark_exited(&self, flow_id: &str);
    /// The hold `flow_id` has is given back, W2', in one commit.
    fn give_back_hold(&self, flow_id: &str);
    /// The flow's row records no native session.
    fn forget_session(&self, flow_id: &str);
    /// The flow's harness process was adopted and has since died: a native
    /// owner proof of this host and boot whose process start no longer
    /// matches, for the flow's own harness and session.
    fn prove_owner_dead(&self, flow_id: &str) {
        self.prove_owner_as_test_process(flow_id, false);
    }
    /// The recorded owner of this test seat is still running.
    fn prove_owner_live(&self, flow_id: &str) {
        self.prove_owner_as_test_process(flow_id, true);
    }
    fn prove_owner_as_test_process(&self, flow_id: &str, live: bool);
}

#[cfg(test)]
impl AltersFlowRowsForTests for FlowStore {
    fn forget_route(&self, flow_id: &str) {
        let commit = self
            .engine
            .begin_atomic_commit()
            .retract(self.herdr_routes, RecordKey::new(flow_id));
        self.engine.commit_atomic(commit).expect("route forgotten");
    }

    fn mark_exited(&self, flow_id: &str) {
        let mut flow = self.flow(flow_id).expect("flow read").expect("flow row");
        flow.flow_lifecycle = FlowLifecycle::Exited;
        let commit = self.engine.begin_atomic_commit().mutate(self.flows, flow);
        self.commit_flow_bindings(commit)
            .expect("flow marked Exited");
        self.launch_changes.announce();
    }

    fn give_back_hold(&self, flow_id: &str) {
        let commit = self
            .given_back(flow_id, self.engine.begin_atomic_commit())
            .expect("hold read");
        self.engine.commit_atomic(commit).expect("hold given back");
    }

    fn forget_session(&self, flow_id: &str) {
        let mut flow = self.flow(flow_id).expect("flow read").expect("flow row");
        flow.session_id_option = None;
        let commit = self.engine.begin_atomic_commit().mutate(self.flows, flow);
        self.commit_flow_bindings(commit)
            .expect("flow's session forgotten");
    }

    fn prove_owner_as_test_process(&self, flow_id: &str, live: bool) {
        let flow = self.flow(flow_id).expect("flow read").expect("flow row");
        let environment = self
            .native_owner_environment()
            .expect("the test host and boot");
        let start = if live {
            FlowStore::process_identity_for_pid(std::process::id())
                .expect("the test process is alive")
                .started
                .0
                .to_string()
        } else {
            // A start this process never had: the adopted harness ended.
            "0".into()
        };
        let record = NativeOwnerProofRecord {
            flow_id: flow_ethos::FlowId(flow_id.to_owned()),
            native_owner_proof: NativeOwnerProof {
                process_id: meta_signal_flow::ProcessId(i64::from(std::process::id())),
                process_user_id: meta_signal_flow::ProcessUserId(i64::from(
                    fs::metadata(format!("/proc/{}", std::process::id()))
                        .expect("own process")
                        .uid(),
                )),
                process_start_token: meta_signal_flow::ProcessStartToken(start),
                host_id: crate::generated::memory::HostId(environment.host_id),
                boot_id: crate::generated::memory::BootId(environment.boot_id),
                harness_kind: flow.harness_kind.clone(),
                native_session_id: signal_flow::NativeSessionId(
                    flow.session_id_option
                        .clone()
                        .expect("the flow's session")
                        .0,
                ),
            },
        };
        let commit = match self.native_owner_proof_record(flow_id).expect("proof read") {
            Some(_) => self
                .engine
                .begin_atomic_commit()
                .mutate(self.native_owner_proofs, record),
            None => self
                .engine
                .begin_atomic_commit()
                .assert(self.native_owner_proofs, record),
        };
        self.engine
            .commit_atomic(commit)
            .expect("owner proof written");
    }
}

impl RecordsReplacement for FlowStore {
    fn record_replacement(&self, replacement: Replacement) -> Result<(), StoreError> {
        if self
            .replacement(&replacement.launch_request_id.0)?
            .is_none()
        {
            self.engine
                .assert(Assertion::new(self.replacements, replacement))?;
        }
        Ok(())
    }

    fn withdraw_replacement(&self, launch_request_id: &str) -> Result<(), StoreError> {
        if self.replacement(launch_request_id)?.is_some() {
            self.engine.retract(Retraction::new(
                self.replacements,
                RecordKey::new(launch_request_id),
            ))?;
        }
        Ok(())
    }

    fn replacement(&self, launch_request_id: &str) -> Result<Option<Replacement>, StoreError> {
        let records = self
            .engine
            .match_records(QueryPlan::key(
                self.replacements,
                RecordKey::new(launch_request_id),
            ))?
            .records()
            .to_vec();
        match records.as_slice() {
            [] => Ok(None),
            [replacement] => Ok(Some(replacement.clone())),
            _ => Err(StoreError::StateInvariant),
        }
    }
}

impl ReadsLaunchAttempt for FlowStore {
    fn launch_attempt(&self, launch_request_id: &str) -> Result<Option<LaunchAttempt>, StoreError> {
        if self.launch_revoked(launch_request_id)? {
            return Ok(None);
        }
        Ok(self
            .stored_launch_attempt(launch_request_id)?
            .map(|stored| stored.launch_attempt))
    }

    fn composable_launch_profile(
        &self,
        launch_request_id: &str,
    ) -> Result<Option<LaunchProfile>, StoreError> {
        Ok(self
            .stored_launch_attempt(launch_request_id)?
            .map(|stored| stored.launch_attempt.launch_profile))
    }

    fn launch_requests_bound_to(&self, flow_id: &str) -> Result<Vec<String>, StoreError> {
        let mut requests = Vec::new();
        let rows = self
            .engine
            .match_records(QueryPlan::all(self.launch_attempts))?;
        for stored in rows.records() {
            let attempt = &stored.launch_attempt;
            if attempt
                .native_launch_binding_option
                .as_ref()
                .is_some_and(|binding| binding.flow_id.0 == flow_id)
                && !self.launch_revoked(&attempt.launch_request_id.0)?
            {
                requests.push(attempt.launch_request_id.0.clone());
            }
        }
        Ok(requests)
    }

    fn ambiguous_launch_attempts(&self) -> Result<Vec<LaunchAttempt>, StoreError> {
        let mut ambiguous = Vec::new();
        for stored in self
            .engine
            .match_records(QueryPlan::all(self.launch_attempts))?
            .records()
        {
            if stored.launch_attempt.launch_attempt_phase == LaunchAttemptPhase::PromptAmbiguous
                && self.launch_attempt_unsettled(&stored.launch_attempt)?
            {
                ambiguous.push(stored.launch_attempt.clone());
            }
        }
        Ok(ambiguous)
    }

    fn launch_attempt_unsettled(&self, attempt: &LaunchAttempt) -> Result<bool, StoreError> {
        if self.launch_revoked(&attempt.launch_request_id.0)?
            || self.launch_outcome(&attempt.launch_request_id.0)?.is_some()
        {
            return Ok(false);
        }
        let Some(binding) = attempt.native_launch_binding_option.as_ref() else {
            return Ok(true);
        };
        Ok(self
            .flow(&binding.flow_id.0)?
            .is_none_or(|flow| flow.flow_lifecycle.is_live()))
    }
}

impl ReadsFlowStore for FlowStore {
    fn state(&self) -> Result<FlowStoreState, StoreError> {
        let records = self
            .engine
            .match_records(QueryPlan::key(self.state, RecordKey::new(STATE_KEY)))?
            .records()
            .to_vec();
        match records.as_slice() {
            [state] => Ok(state.clone()),
            _ => Err(StoreError::StateInvariant),
        }
    }

    fn flow(&self, flow_id: &str) -> Result<Option<FlowRecord>, StoreError> {
        if self.disputed_claim(flow_id)? {
            return Ok(None);
        }
        let records = self
            .engine
            .match_records(QueryPlan::key(self.flows, RecordKey::new(flow_id)))?
            .records()
            .to_vec();
        match records.as_slice() {
            [] => Ok(None),
            [flow] => Ok(Some(flow.clone())),
            _ => Err(StoreError::StateInvariant),
        }
    }

    fn herdr_route(&self, flow_id: &str) -> Result<Option<FlowHerdrRouteRecord>, StoreError> {
        let records = self
            .engine
            .match_records(QueryPlan::key(self.herdr_routes, RecordKey::new(flow_id)))?
            .records()
            .to_vec();
        match records.as_slice() {
            [] => Ok(None),
            [route] => Ok(Some(route.clone())),
            _ => Err(StoreError::StateInvariant),
        }
    }

    fn stored_configuration(&self) -> Result<FlowStoreConfiguration, StoreError> {
        let records = self
            .engine
            .match_records(QueryPlan::key(
                self.configuration,
                RecordKey::new(CONFIGURATION_KEY),
            ))?
            .records()
            .to_vec();
        match records.as_slice() {
            [configuration] => Ok(configuration.clone()),
            _ => Err(StoreError::StateInvariant),
        }
    }

    fn stored_launch_attempt(
        &self,
        launch_request_id: &str,
    ) -> Result<Option<StoredLaunchAttempt>, StoreError> {
        let records = self
            .engine
            .match_records(QueryPlan::key(
                self.launch_attempts,
                RecordKey::new(launch_request_id),
            ))?
            .records()
            .to_vec();
        match records.as_slice() {
            [] => Ok(None),
            [attempt] => Ok(Some(attempt.clone())),
            _ => Err(StoreError::StateInvariant),
        }
    }

    fn resolve_recipient(&self, flow_id: &str) -> Result<Output, StoreError> {
        let Some(node) = self.flow_node(flow_id)? else {
            return Ok(Output::RecipientResolutionRejected(
                RecipientResolutionRejection::UnknownFlow,
            ));
        };
        // A flow its Address has moved past, or one whose launch is not yet
        // confirmed, is no recipient: its Address receives as another flow.
        let succeeded = matches!(
            metaflow::ReadsSuccession::succession(self, flow_id)?,
            metaflow::Succession::Superseded { .. } | metaflow::Succession::Unconfirmed
        );
        if node.session_id.0.is_empty() || !node.flow_lifecycle.is_live() || succeeded {
            return Ok(Output::RecipientResolutionRejected(
                RecipientResolutionRejection::FlowUnavailable,
            ));
        }
        Ok(Output::RecipientResolved(node))
    }
}

pub(crate) trait ReadsLaunchInspectionRecords: Sized {
    fn launch_inspection_records(
        &self,
        launch_request_id: &str,
    ) -> Result<Option<LaunchInspectionRecords>, StoreError>;
}

impl ReadsLaunchInspectionRecords for FlowStore {
    /// Reads a launch attempt, its outcome and its recorded Flow from one
    /// unchanged database marker. This is a checked multi-read view, not a
    /// storage transaction.
    fn launch_inspection_records(
        &self,
        launch_request_id: &str,
    ) -> Result<Option<LaunchInspectionRecords>, StoreError> {
        let attempts = self.engine.match_records(QueryPlan::key(
            self.launch_attempts,
            RecordKey::new(launch_request_id),
        ))?;
        let outcomes = self.engine.match_records(QueryPlan::key(
            self.launch_outcomes,
            RecordKey::new(launch_request_id),
        ))?;
        let marker = attempts.database_marker();
        if outcomes.database_marker() != marker {
            return Err(StoreError::LaunchStatusReadViewChanged);
        }

        let attempt_rows = attempts.records();
        let outcome_rows = outcomes.records();
        if attempt_rows.len() > 1 || outcome_rows.len() > 1 {
            if self.engine.current_database_marker()? != marker {
                return Err(StoreError::LaunchStatusReadViewChanged);
            }
            return Err(StoreError::LaunchStatusInconsistent);
        }
        let Some(stored_attempt) = attempt_rows.first() else {
            if self.engine.current_database_marker()? != marker {
                return Err(StoreError::LaunchStatusReadViewChanged);
            }
            return if outcome_rows.is_empty() {
                Ok(None)
            } else {
                Err(StoreError::LaunchStatusInconsistent)
            };
        };

        let launch_attempt = stored_attempt.launch_attempt.clone();
        if launch_attempt.launch_request_id.0 != launch_request_id
            || launch_attempt.launch_profile.launch_request_id.0 != launch_request_id
        {
            if self.engine.current_database_marker()? != marker {
                return Err(StoreError::LaunchStatusReadViewChanged);
            }
            return Err(StoreError::LaunchStatusInconsistent);
        }
        let launch_outcome_option = outcome_rows
            .first()
            .map(|stored| stored.launch_outcome.clone());
        let mut inconsistent = outcome_rows
            .first()
            .is_some_and(|stored| stored.launch_request_id.0 != launch_request_id);
        let flow_id_option = match launch_outcome_option.as_ref() {
            Some(LaunchOutcome::Started(launched)) => {
                let matches_attempt = launch_attempt
                    .native_launch_binding_option
                    .as_ref()
                    .is_some_and(|binding| {
                        binding.launch_request_id.0 == launch_request_id
                            && binding.flow_id == launched.flow_id
                            && binding.native_session_id.0 == launched.session_id.0
                    });
                if matches_attempt {
                    Some(launched.flow_id.clone())
                } else {
                    inconsistent = true;
                    None
                }
            }
            Some(LaunchOutcome::Replaced(replaced)) => {
                let successor = &replaced.launched_record;
                let matches_attempt = launch_attempt
                    .native_launch_binding_option
                    .as_ref()
                    .is_some_and(|binding| {
                        binding.launch_request_id.0 == launch_request_id
                            && binding.flow_id == successor.flow_id
                            && binding.native_session_id.0 == successor.session_id.0
                    });
                if matches_attempt {
                    Some(successor.flow_id.clone())
                } else {
                    inconsistent = true;
                    None
                }
            }
            _ => launch_attempt
                .native_launch_binding_option
                .as_ref()
                .map(|binding| binding.flow_id.clone()),
        };

        let mut flow_node_option = None;
        if let Some(flow_id) = flow_id_option {
            let flows = self.engine.match_records(QueryPlan::key(
                self.flows,
                RecordKey::new(flow_id.0.as_str()),
            ))?;
            if flows.database_marker() != marker {
                return Err(StoreError::LaunchStatusReadViewChanged);
            }
            let flow_rows = flows.records();
            if flow_rows.len() > 1 {
                inconsistent = true;
            } else if let Some(flow) = flow_rows.first() {
                let routes = self.engine.match_records(QueryPlan::key(
                    self.herdr_routes,
                    RecordKey::new(flow_id.0.as_str()),
                ))?;
                if routes.database_marker() != marker {
                    return Err(StoreError::LaunchStatusReadViewChanged);
                }
                let route_rows = routes.records();
                if route_rows.len() > 1 {
                    inconsistent = true;
                } else {
                    flow_node_option = Some(FlowStore::recorded_flow_node(
                        flow.clone(),
                        route_rows.first().cloned(),
                    ));
                }
            }
        }

        if self.engine.current_database_marker()? != marker {
            return Err(StoreError::LaunchStatusReadViewChanged);
        }
        if inconsistent {
            return Err(StoreError::LaunchStatusInconsistent);
        }

        Ok(Some(LaunchInspectionRecords {
            launch_attempt,
            launch_outcome_option,
            flow_node_option,
        }))
    }
}

impl ReadsFlowRows for FlowStore {
    fn flow_node(&self, flow_id: &str) -> Result<Option<FlowNode>, StoreError> {
        let Some(flow) = self.flow(flow_id)? else {
            return Ok(None);
        };
        Ok(Some(FlowStore::recorded_flow_node(
            flow,
            self.herdr_route(flow_id)?,
        )))
    }

    fn flow_nodes(&self) -> Result<Vec<FlowNode>, StoreError> {
        let mut nodes = self
            .engine
            .match_records(QueryPlan::all(self.flows))?
            .records()
            .iter()
            .map(|flow| self.flow_node(&flow.flow_id.0))
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .flatten()
            .collect::<Vec<_>>();
        nodes.sort_by(|left, right| left.flow_id.cmp(&right.flow_id));
        Ok(nodes)
    }
}

impl RecordsFlowLifecycle for FlowStore {
    fn record_active(&self, flow_id: &str) -> Result<bool, StoreError> {
        let _state = self
            .transitions_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let Some(mut flow) = self.flow(flow_id)? else {
            return Ok(false);
        };
        if !flow.flow_lifecycle.is_live() {
            return Ok(false);
        }
        flow.flow_lifecycle = FlowLifecycle::Active;
        self.with_flow_binding_write(|| {
            self.engine.mutate_keyed(KeyedMutation::new(
                self.flows,
                RecordKey::new(flow_id),
                flow,
            ))
        })?;
        Ok(true)
    }

    fn record_stopped(&self, flow_id: &str) -> Result<bool, StoreError> {
        let Some(mut flow) = self.flow(flow_id)? else {
            return Ok(false);
        };
        flow.flow_lifecycle = FlowLifecycle::Stopped;
        // A flow that ends before its launch was confirmed gives back the
        // Address it held; a confirmed one puts its metaflow to sleep, and
        // what it owed there is reassigned in the same commit.
        let commit = self.engine.begin_atomic_commit().mutate(self.flows, flow);
        let commit = self.ended_at_address(flow_id, commit)?;
        self.flow_end_committed(flow_id, commit)?;
        Ok(true)
    }

    fn record_retired(&self, flow_id: &str) -> Result<bool, StoreError> {
        let Some(mut flow) = self.flow(flow_id)? else {
            return Ok(false);
        };
        if !flow.flow_lifecycle.is_live() {
            return Ok(false);
        }
        flow.flow_lifecycle = FlowLifecycle::Retired;
        // A flow that ends before its launch was confirmed gives back the
        // Address it held; a confirmed one puts its metaflow to sleep. A
        // restart record it holds goes in the same write.
        let commit = harness_reset::RecordsHarnessResets::harness_reset_retracted(
            self,
            flow_id,
            self.engine.begin_atomic_commit().mutate(self.flows, flow),
        )?;
        let commit = self.ended_at_address(flow_id, commit)?;
        self.flow_end_committed(flow_id, commit)?;
        Ok(true)
    }

    fn record_exited(&self, flow_id: &str) -> Result<bool, StoreError> {
        let Some(mut flow) = self.flow(flow_id)? else {
            return Ok(false);
        };
        if !flow.flow_lifecycle.is_live() {
            return Ok(false);
        }
        flow.flow_lifecycle = FlowLifecycle::Exited;
        // An exit ends the seat. Recording it never authorizes another
        // native launch, regardless of the declaration's continuity.
        let commit = self.engine.begin_atomic_commit().mutate(self.flows, flow);
        let commit = self.ended_at_address(flow_id, commit)?;
        self.flow_end_committed(flow_id, commit)?;
        Ok(true)
    }
}

/// The one commit every end of a flow lands with, and its announcement.
trait CommitsFlowEnd {
    fn flow_end_committed(
        &self,
        flow_id: &str,
        commit: sema_engine::AtomicCommit,
    ) -> Result<(), StoreError>;
}

impl CommitsFlowEnd for FlowStore {
    fn flow_end_committed(
        &self,
        flow_id: &str,
        commit: sema_engine::AtomicCommit,
    ) -> Result<(), StoreError> {
        let _writer = self
            .transitions_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let commit = self.stage_current_event(commit, flow_id, current_seat::SeatEvent::Ended)?;
        #[cfg(test)]
        {
            use crate::test_faults::{InjectsCrashes, RefusedWrite};
            self.faults.attempted("FlowEnded");
            if self.faults.refused_now(RefusedWrite::FlowEnded) {
                return Err(StoreError::StateInvariant);
            }
        }
        self.commit_flow_bindings(commit)?;
        #[cfg(test)]
        crate::test_faults::InjectsCrashes::crash_if_armed(
            &self.faults,
            crate::test_faults::CrashPoint::AfterFlowEnded,
        );
        self.launch_changes.announce();
        Ok(())
    }
}

impl RebindsNativeSession for FlowStore {
    fn rebind_native_session(
        &self,
        flow_id: &str,
        previous: &str,
        session: &str,
    ) -> Result<bool, StoreError> {
        let Some(mut flow) = self.flow(flow_id)? else {
            return Ok(false);
        };
        if !flow.flow_lifecycle.is_live()
            || flow.session_id_option.as_ref().map(|held| held.0.as_str()) != Some(previous)
        {
            return Ok(false);
        }
        flow.session_id_option = Some(signal_flow::SessionId(session.to_owned()));
        let mut commit = self.engine.begin_atomic_commit().mutate(self.flows, flow);
        if let Some(mut owner_proof) = self.native_owner_proof_record(flow_id)?
            && owner_proof.native_owner_proof.native_session_id.0 == previous
        {
            owner_proof.native_owner_proof.native_session_id =
                signal_flow::NativeSessionId(session.to_owned());
            commit = commit.mutate(self.native_owner_proofs, owner_proof);
        }
        let commit = self.stage_authority_revocation(commit, flow_id)?;
        self.commit_flow_bindings(commit)?;
        Ok(true)
    }
}

impl WritesFlowStore for FlowStore {
    fn mutate_launch_attempt(&self, stored: StoredLaunchAttempt) -> Result<(), StoreError> {
        self.engine.mutate_keyed(KeyedMutation::new(
            self.launch_attempts,
            RecordKey::new(stored.launch_attempt.launch_request_id.clone().0),
            stored,
        ))?;
        self.launch_changes.announce();
        Ok(())
    }

    fn reserve_start(
        &self,
        flow_type: String,
        origin: Origin,
    ) -> Result<PendingLaunch, StoreError> {
        let state = self.state()?;
        let stable_socket = self
            .runtime_configuration()?
            .stable_codex
            .0
            .control_socket_path
            .0;
        let flow_id = format!("flow-{:016x}", state.next_flow_number.0);
        self.engine.commit_counter(
            self.engine
                .begin_atomic_commit()
                .assert(
                    self.flows,
                    FlowRecord {
                        flow_id: flow_ethos::FlowId(flow_id.clone()),
                        flow_type: signal_flow::FlowType(flow_type),
                        origin: origin.clone(),
                        session_id_option: None,
                        harness_kind: HarnessKind::Codex,
                        endpoint_selection: EndpointSelection::Available(
                            signal_flow::Available_Data {
                                endpoint_path: signal_flow::EndpointPath(stable_socket),
                                route_readiness: RouteReadiness::Parked,
                            },
                        ),
                        flow_lifecycle: FlowLifecycle::Pending,
                        generation: Generation(0),
                    },
                )
                .mutate(
                    self.state,
                    FlowStoreState {
                        next_flow_number: NextFlowNumber(state.next_flow_number.0 + 1),
                        nexus_version: FlowStoreState::writer(),
                    },
                ),
        )?;
        Ok(PendingLaunch { flow_id, origin })
    }

    fn record_thread(
        &self,
        pending: &PendingLaunch,
        thread_id: String,
    ) -> Result<bool, StoreError> {
        let Some(mut flow) = self.flow(&pending.flow_id)? else {
            return Ok(false);
        };
        if flow.origin != pending.origin
            || flow.flow_lifecycle != FlowLifecycle::Pending
            || flow.session_id_option.is_some()
        {
            return Ok(false);
        }
        flow.session_id_option = Some(signal_flow::SessionId(thread_id));
        self.with_flow_binding_write(|| {
            self.engine.mutate_keyed(KeyedMutation::new(
                self.flows,
                RecordKey::new(pending.flow_id.clone()),
                flow,
            ))
        })?;
        Ok(true)
    }

    fn confirm_start(&self, flow_id: &str) -> Result<Output, StoreError> {
        use down::{ConfirmsDownStart, RecordsDown};
        let unrecorded = || {
            Output::StartRejected(StartRejection::NativeLaunchRefused(
                signal_flow::NativeLaunchRefusal {
                    native_launch_stage: signal_flow::NativeLaunchStage::Confirm,
                    native_launch_failure: signal_flow::NativeLaunchFailure::SessionUnrecorded,
                },
            ))
        };
        let Some(mut flow) = self.flow(flow_id)? else {
            return Ok(unrecorded());
        };
        if flow.session_id_option.is_none() {
            return Ok(unrecorded());
        }
        let origin = flow.origin.clone();
        let session_id = flow
            .session_id_option
            .clone()
            .expect("checked thread identity");
        // The launch that bound this flow names the Address it takes, in
        // the same write that makes it Active; a launch that held it since
        // its binding keeps it and drops the hold.
        let _delivery_writer = self
            .logical_deliveries
            .write_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let mut confirming_attempt = None;
        let mut taken = None;
        let mut taken_address = None;
        let mut down_dry = false;
        if let Some(launch_request_id) = self.launch_requests_bound_to(flow_id)?.pop()
            && let Some(attempt) = self.launch_attempt(&launch_request_id)?
        {
            let profile = &attempt.launch_profile;
            if self.down(&profile.address)?.is_some() {
                let Some(_) =
                    self.down_start_crystals(&profile.address, &attempt.launch_request_id)?
                else {
                    return Ok(Output::StartRejected(StartRejection::StartRequired));
                };
                // A nonempty first prompt needs its exact receipt. For a dry
                // start the exact zero-part boundary is itself the proof:
                // registration completed and no prompt was authorized.
                down_dry = attempt
                    .native_launch_intent_option
                    .as_ref()
                    .is_some_and(|intent| intent.prompt_sha256_vector.is_empty());
                let confirmed_boundary = if down_dry {
                    attempt.launch_attempt_phase == LaunchAttemptPhase::PromptIntentRecorded
                        && attempt.prompt_delivery_result_option.is_none()
                        && attempt
                            .prompt_delivery_intent_option
                            .as_ref()
                            .is_some_and(|intent| {
                                intent.flow_id.0 == flow_id
                                    && intent.launch_request_id == attempt.launch_request_id
                                    && intent.native_session_id.0 == session_id.0
                                    && intent.prompt_sha256_vector.is_empty()
                                    && intent.parts_submitted == signal_flow::PartsSubmitted(0)
                            })
                } else {
                    attempt.launch_attempt_phase == LaunchAttemptPhase::PromptObserved
                        && matches!(&attempt.prompt_delivery_result_option,
                            Some(signal_flow::PromptDeliveryResult::Observed(receipt))
                                if receipt.flow_id.0 == flow_id
                                    && receipt.launch_request_id == attempt.launch_request_id
                                    && receipt.native_session_id.0 == session_id.0)
                };
                if !confirmed_boundary || !flow.flow_lifecycle.is_live() {
                    return Ok(unrecorded());
                }
            }
            taken_address = Some(profile.address.clone());
            match self.address_taking(
                &profile.address,
                flow_id,
                profile
                    .flow_id_option
                    .as_ref()
                    .map(|value| value.0.as_str()),
                0,
            )? {
                metaflow::AddressTaking::Takes(taking) => taken = Some(taking),
                metaflow::AddressTaking::Refused(rejection) => {
                    return Ok(Output::StartRejected(rejection));
                }
            }
            confirming_attempt = Some(attempt);
        } else if self.taken_down_flow(flow_id)? {
            return Ok(Output::StartRejected(StartRejection::StartRequired));
        }
        let _state_writer = self
            .transitions_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        // A concurrent Forget may have removed the row while this
        // confirmation waited for the store gates. Never revive it.
        let Some(current) = self.flow(flow_id)? else {
            return Ok(unrecorded());
        };
        if current.generation != flow.generation
            || current.session_id_option != flow.session_id_option
            || current.flow_lifecycle != flow.flow_lifecycle
        {
            return Ok(unrecorded());
        }
        flow = current;
        let mut commit = self.engine.begin_atomic_commit();
        let mut written = false;
        if flow.flow_lifecycle == FlowLifecycle::Pending {
            let matching_native_input_seen = events::RecordsHarnessEvents::events(self, flow_id)?
                .unwrap_or_default()
                .iter()
                .any(|event| {
                    matches!(
                        event,
                        events::RecordedHarnessEvent::PromptSubmitted(prompt)
                            if prompt.native_session_id_option.as_ref()
                                == Some(&signal_flow::NativeSessionId(session_id.0.clone()))
                    )
                });
            let dry_attempt = confirming_attempt.as_ref().filter(|attempt| {
                !matching_native_input_seen
                    && (attempt.launch_profile.flow_kind == signal_flow::FlowKind::Simplified
                        || down_dry)
                    && attempt
                        .native_launch_binding_option
                        .as_ref()
                        .is_some_and(|binding| {
                            binding.flow_id.0 == flow_id
                                && binding.native_session_id.0 == session_id.0
                        })
                    && attempt
                        .native_launch_intent_option
                        .as_ref()
                        .is_some_and(|intent| intent.prompt_sha256_vector.is_empty())
                    && attempt
                        .prompt_delivery_intent_option
                        .as_ref()
                        .is_some_and(|intent| {
                            intent.prompt_sha256_vector.is_empty()
                                && intent.parts_submitted == signal_flow::PartsSubmitted(0)
                        })
            });
            if let Some(attempt) = dry_attempt {
                // A native turn, termination or background job may have
                // arrived before confirmation. Never mint new Dry authority
                // over a known seat and let a later unavailable read revive it.
                if self.seat_record(flow_id)?.is_none() {
                    commit = commit.assert(
                        self.logical_deliveries.dry_seats,
                        logical_delivery::DrySeat {
                            flow_id: flow_ethos::FlowId(flow_id.to_owned()),
                            launch_request_id: attempt.launch_request_id.clone(),
                            native_session_id: signal_flow::NativeSessionId(session_id.0.clone()),
                            standing: logical_delivery::DrySeatStanding::Available,
                        },
                    );
                }
            } else {
                commit =
                    self.stage_current_event(commit, flow_id, current_seat::SeatEvent::Started)?;
            }
            flow.flow_lifecycle = FlowLifecycle::Active;
            flow.generation = Generation(1);
            commit = commit.mutate(self.flows, flow);
            written = true;
        }
        if let Some(mut taking) = taken {
            if let Some(attempt) = confirming_attempt.as_ref()
                && fresh_launch::TracksFreshLaunches::fresh_cohort(
                    self,
                    &attempt.launch_profile.address,
                )?
                .is_some()
            {
                use fresh_launch::TracksFreshLaunches;
                commit = self.stage_fresh_confirmation(commit, attempt, &mut taking)?;
                commit = pending_reap::ReassignsPendingReaps::reaps_reassigned(
                    self,
                    &attempt.launch_profile.address,
                    Some(&signal_flow::FlowId(flow_id.to_owned())),
                    commit,
                )?
                .commit;
            }
            commit = taking.written(self, commit);
            written = true;
        }
        if self.address_hold(flow_id)?.is_some() {
            commit = self.kept(flow_id, commit)?;
            written = true;
        } else if let Some(address) = &taken_address
            && written
        {
            // A confirmed flow is the successor its Address was owed, if any.
            commit = successor::OwesSuccessors::successor_given(self, address, commit)?;
        }
        if written {
            if let Some(attempt) = &confirming_attempt {
                commit = self.stage_down_confirmation(
                    &attempt.launch_profile.address,
                    &attempt.launch_request_id,
                    commit,
                )?;
            }
            self.commit_flow_bindings(commit)?;
            #[cfg(test)]
            test_faults::InjectsCrashes::crash_if_armed(
                &self.faults,
                test_faults::CrashPoint::AfterConfirm,
            );
        }
        let herdr_route_selection = self
            .flow_node(flow_id)?
            .map(|node| node.herdr_route_selection)
            .unwrap_or(HerdrRouteSelection::Unavailable);
        Ok(Output::Started(Launched {
            flow_id: signal_flow::FlowId(flow_id.into()),
            session_id,
            herdr_route_selection,
            origin,
        }))
    }
}

/// Store identity, catalogue validation and committed-record operations.
pub(crate) trait ReadsFlowMemory: ConfiguresContextWarnings {
    fn aspect_key(aspect: &Aspect) -> &'static str {
        match aspect {
            Aspect::Psyche => "Psyche",
            Aspect::Mind => "Mind",
            Aspect::Field => "Field",
        }
    }

    /// A configured model's key: its Model.
    fn model_record_key(model: &Model) -> String {
        model.name().to_owned()
    }

    fn address_record_key(address: &Address) -> String {
        format!(
            "{}:{}:{}:{}",
            FlowStore::aspect_key(&address.aspect),
            address.topic.0.len(),
            address.topic.0,
            address.model.name()
        )
    }

    fn process_start(pid: i64) -> Option<(i64, i64)> {
        let pid = u32::try_from(pid).ok()?;
        let stat = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
        let (_, fields) = stat.rsplit_once(") ")?;
        let mut fields = fields.split_whitespace();
        let _state = fields.next()?;
        let parent = fields.next()?.parse::<i64>().ok()?;
        let mut fields = fields.skip(17);
        let started = fields.next()?.parse::<i64>().ok()?;
        Some((parent, started))
    }

    fn process_is_live(process: &Process) -> bool {
        use crate::harness_reset::{ExitProof, ProcFs, ProvesExit};
        matches!(process.exit_proof(&ProcFs), ExitProof::Running)
    }

    fn process_identity_for_pid(pid: u32) -> Option<Process> {
        let pid = i64::from(pid);
        let (_, started) = FlowStore::process_start(pid)?;
        Some(Process {
            pid: flow_ethos::generated::library::Pid(pid),
            started: flow_ethos::generated::library::Started(started),
        })
    }

    fn process_lineage(process: &Process, ancestry_limit: usize) -> Vec<Process> {
        let mut lineage = Vec::new();
        let mut pid = process.pid;
        for depth in 0..ancestry_limit {
            let Some((parent, started)) = FlowStore::process_start(pid.0) else {
                break;
            };
            if depth == 0 && started != process.started.0 {
                return Vec::new();
            }
            lineage.push(Process {
                pid,
                started: flow_ethos::generated::library::Started(started),
            });
            if pid <= flow_ethos::generated::library::Pid(1) || parent <= 1 || parent == pid.0 {
                break;
            }
            pid = flow_ethos::generated::library::Pid(parent);
        }
        lineage
    }

    fn current_flow_family_identity(table_name: &str) -> Option<(&'static str, SchemaHash)> {
        let (family, version) = match table_name {
            switch::TABLE => (switch::FAMILY, switch::SCHEMA),
            effort_configuration::TABLE => {
                (effort_configuration::FAMILY, effort_configuration::SCHEMA)
            }
            context_warnings::POLICY_TABLE => (
                context_warnings::POLICY_FAMILY,
                context_warnings::POLICY_SCHEMA,
            ),
            context_warnings::HOOK_TABLE => {
                (context_warnings::HOOK_FAMILY, context_warnings::HOOK_SCHEMA)
            }
            context_warnings::PROGRESS_TABLE => (
                context_warnings::PROGRESS_FAMILY,
                context_warnings::PROGRESS_SCHEMA,
            ),
            "flow_nexus_flows" => return Some(("flow-nexus-flow", FlowRecord::schema_hash())),
            "flow_nexus_state" => ("flow-nexus-state", CURRENT_STATE),
            "flow_nexus_configuration" => {
                ("flow-nexus-configuration", "flow-nexus-configuration-v1")
            }
            "flow_nexus_herdr_routes" => ("flow-nexus-herdr-route", "flow-nexus-herdr-route-v1"),
            "flow_nexus_launch_panes" => ("flow-nexus-launch-pane", "flow-nexus-launch-pane-v1"),
            "flow_nexus_launch_attempts" => {
                return Some((
                    "flow-nexus-launch-attempt",
                    StoredLaunchAttempt::schema_hash(),
                ));
            }
            "flow_nexus_runtime_configuration" => (
                "flow-nexus-runtime-configuration",
                "flow-nexus-runtime-configuration-v1",
            ),
            "flow_nexus_launch_outcomes" => {
                return Some((
                    "flow-nexus-launch-outcome",
                    StoredLaunchOutcome::schema_hash(),
                ));
            }
            "flow_nexus_replacements" => ("flow-nexus-replacement", "flow-nexus-replacement-v1"),
            "flow_nexus_roles" => (
                registration_role_upgrade::ROLE_FAMILY,
                registration_role_upgrade::ROLE_SCHEMA_V2,
            ),
            "flow_nexus_metaflows" => ("flow-nexus-metaflow", "flow-nexus-metaflow-v9"),
            "flow_nexus_metaflow_processes" => (
                "flow-nexus-metaflow-process",
                "flow-nexus-metaflow-process-v2",
            ),
            "flow_nexus_metaflow_locks" => {
                ("flow-nexus-metaflow-lock", "flow-nexus-metaflow-lock-v2")
            }
            "flow_nexus_deliveries" => ("flow-nexus-delivery", "flow-nexus-delivery-v1"),
            "flow_nexus_pane_leases" => ("flow-nexus-pane-lease", "flow-nexus-pane-lease-v1"),
            "flow_nexus_delivery_configuration" => (
                "flow-nexus-delivery-configuration",
                "flow-nexus-delivery-configuration-v2",
            ),
            "flow_nexus_meta_nexus_configuration" => {
                return Some((
                    nexus_configuration::META_NEXUS_CONFIGURATION_FAMILY,
                    StoredMetaNexusConfiguration::schema_hash(),
                ));
            }
            "flow_nexus_meta_model_configuration" => {
                return Some((
                    "flow-nexus-meta-model-configuration",
                    StoredMetaModelConfiguration::schema_hash(),
                ));
            }
            "flow_nexus_meta_model_threshold_configuration" => (
                META_THRESHOLD_CONFIGURATION_FAMILY,
                META_THRESHOLD_CONFIGURATION_SCHEMA,
            ),
            "flow_nexus_meta_investigation_configuration" => (
                META_INVESTIGATION_CONFIGURATION_FAMILY,
                META_INVESTIGATION_CONFIGURATION_SCHEMA,
            ),
            "flow_nexus_meta_default_minutes_configuration" => (
                META_DEFAULT_MINUTES_CONFIGURATION_FAMILY,
                META_DEFAULT_MINUTES_CONFIGURATION_SCHEMA,
            ),
            "flow_nexus_meta_request_policy_configuration" => (
                META_REQUEST_POLICY_CONFIGURATION_FAMILY,
                META_REQUEST_POLICY_CONFIGURATION_SCHEMA,
            ),
            "flow_nexus_meta_harness_flags_configuration" => (
                META_HARNESS_FLAGS_CONFIGURATION_FAMILY,
                META_HARNESS_FLAGS_CONFIGURATION_SCHEMA,
            ),
            "flow_nexus_meta_heartbeat_configuration" => (
                META_HEARTBEAT_CONFIGURATION_FAMILY,
                META_HEARTBEAT_CONFIGURATION_SCHEMA,
            ),
            "flow_nexus_meta_harness_hook_configuration" => (
                META_HARNESS_HOOK_CONFIGURATION_FAMILY,
                META_HARNESS_HOOK_CONFIGURATION_SCHEMA,
            ),
            "flow_nexus_meta_turn_retention_configuration" => (
                META_TURN_RETENTION_CONFIGURATION_FAMILY,
                META_TURN_RETENTION_CONFIGURATION_SCHEMA,
            ),
            "flow_nexus_meta_wait_configuration" => (
                META_WAIT_CONFIGURATION_FAMILY,
                META_WAIT_CONFIGURATION_SCHEMA,
            ),
            "flow_nexus_meta_ancestry_configuration" => (
                META_ANCESTRY_CONFIGURATION_FAMILY,
                META_ANCESTRY_CONFIGURATION_SCHEMA,
            ),
            "flow_nexus_meta_readiness_configuration" => (
                META_READINESS_CONFIGURATION_FAMILY,
                META_READINESS_CONFIGURATION_SCHEMA,
            ),
            "flow_nexus_meta_task_reminder_configuration" => (
                META_TASK_REMINDER_CONFIGURATION_FAMILY,
                META_TASK_REMINDER_CONFIGURATION_SCHEMA,
            ),
            socket_links::TABLE => (socket_links::FAMILY, socket_links::SCHEMA),
            faculties::TABLE => (faculties::FAMILY, faculties::SCHEMA),
            faculties::SETTINGS_TABLE => (faculties::SETTINGS_FAMILY, faculties::SETTINGS_SCHEMA),
            harness_features::TABLE => (harness_features::FAMILY, harness_features::SCHEMA),
            effort_configuration::CHOICES_TABLE => (
                effort_configuration::CHOICES_FAMILY,
                effort_configuration::CHOICES_SCHEMA,
            ),
            codex_reset_endpoint::TABLE => (
                codex_reset_endpoint::FAMILY,
                codex_reset_endpoint::SCHEMA,
            ),
            codex_endpoint_settings::TABLE => (
                codex_endpoint_settings::FAMILY,
                codex_endpoint_settings::SCHEMA,
            ),
            plain_send_priority::TABLE => (plain_send_priority::FAMILY, plain_send_priority::SCHEMA),
            fresh_launch::TABLE => (fresh_launch::FAMILY, fresh_launch::SCHEMA),
            harness_features::PIN_TABLE => (harness_features::PIN_FAMILY, harness_features::PIN_SCHEMA),
            down::TABLE => (down::FAMILY, down::SCHEMA),
            down::EXACT_RECOVERY_TABLE => (down::EXACT_RECOVERY_FAMILY, down::EXACT_RECOVERY_SCHEMA),
            down::IMPLICIT_START_TABLE => {
                (down::IMPLICIT_START_FAMILY, down::IMPLICIT_START_SCHEMA)
            }
            native_absence::TABLE => (native_absence::FAMILY, native_absence::SCHEMA),
            launch_no_pane::TABLE => (launch_no_pane::FAMILY, launch_no_pane::SCHEMA),
            launch_reservation_owner::TABLE => (
                launch_reservation_owner::FAMILY,
                launch_reservation_owner::SCHEMA,
            ),
            launch_reservation_owner::CLAIM_TABLE => (
                launch_reservation_owner::CLAIM_FAMILY,
                launch_reservation_owner::CLAIM_SCHEMA,
            ),
            unbegun_launch::TABLE => (unbegun_launch::FAMILY, unbegun_launch::SCHEMA),
            current_seat::TABLE => (current_seat::FAMILY, current_seat::SCHEMA),
            force_assign::TABLE => (force_assign::FAMILY, force_assign::SCHEMA),
            force_assign::REVOKED_TABLE => {
                (force_assign::REVOKED_FAMILY, force_assign::REVOKED_SCHEMA)
            }
            "flow_nexus_flow_transitions" => (
                overriding::TRANSITIONS_FAMILY,
                overriding::TRANSITIONS_SCHEMA,
            ),
            "flow_nexus_hold" => (overriding::HOLD_FAMILY, overriding::HOLD_SCHEMA),
            "flow_nexus_permaflow_holds" => (
                overriding::PERMAFLOW_HOLD_FAMILY,
                overriding::PERMAFLOW_HOLD_SCHEMA,
            ),
            logical_delivery::DRY_SEAT_TABLE => (
                logical_delivery::DRY_SEAT_FAMILY,
                logical_delivery::DRY_SEAT_SCHEMA,
            ),
            overriding::LAUNCH_START_PERMIT_TABLE => (
                overriding::LAUNCH_START_PERMIT_FAMILY,
                overriding::LAUNCH_START_PERMIT_SCHEMA,
            ),
            "flow_nexus_held_launches" => (
                overriding::HELD_LAUNCH_FAMILY,
                overriding::HELD_LAUNCH_SCHEMA,
            ),
            "flow_nexus_closed_requests" => (
                closed_request::CLOSED_REQUEST_FAMILY,
                closed_request::CLOSED_REQUEST_SCHEMA,
            ),
            "flow_nexus_queue_attempt_memberships" => (
                attempt_membership::ATTEMPT_MEMBERSHIP_FAMILY,
                attempt_membership::ATTEMPT_MEMBERSHIP_SCHEMA,
            ),
            "flow_nexus_queue_attempt_membership_built" => (
                attempt_membership::ATTEMPT_MEMBERSHIP_BUILT_FAMILY,
                attempt_membership::ATTEMPT_MEMBERSHIP_BUILT_SCHEMA,
            ),
            "flow_nexus_meta_protected_address_configuration" => (
                META_PROTECTED_ADDRESS_CONFIGURATION_FAMILY,
                META_PROTECTED_ADDRESS_CONFIGURATION_SCHEMA,
            ),
            "flow_nexus_send_outcome_counter" => {
                (send_outcome::COUNTER_FAMILY, send_outcome::COUNTER_SCHEMA)
            }
            "flow_nexus_send_outcomes" => {
                (send_outcome::OUTCOME_FAMILY, send_outcome::OUTCOME_SCHEMA)
            }
            "flow_nexus_logical_delivery_counter" => (
                "flow-nexus-logical-delivery-counter",
                "flow-nexus-logical-delivery-counter-v1",
            ),
            "flow_nexus_logical_delivery_current" => (
                "flow-nexus-logical-delivery-current",
                logical_delivery::CURRENT_SCHEMA,
            ),
            "flow_nexus_logical_delivery_events" => (
                "flow-nexus-logical-delivery-event",
                logical_delivery::EVENT_SCHEMA,
            ),
            "flow_nexus_simplified_reply_bindings" => (
                "flow-nexus-simplified-reply-binding",
                "flow-nexus-simplified-reply-binding-v2",
            ),
            "flow_nexus_logical_delivery_purposes" => (
                "flow-nexus-logical-delivery-purpose",
                "flow-nexus-logical-delivery-purpose-v2",
            ),
            "flow_nexus_request_ids" => ("flow-nexus-request-id", "flow-nexus-request-id-v1"),
            "flow_nexus_deliver_calls" => (
                logical_delivery::DELIVER_CALL_FAMILY,
                logical_delivery::DELIVER_CALL_SCHEMA,
            ),
            "flow_nexus_store_identity" => {
                ("flow-nexus-store-identity", "flow-nexus-store-identity-v1")
            }
            "flow_nexus_restarts" => (harness_reset::RESTART_FAMILY, harness_reset::RESTART_SCHEMA),
            "flow_nexus_seat_births" => (harness_reset::SEAT_BIRTH_FAMILY, harness_reset::SEAT_BIRTH_SCHEMA),
            "flow_nexus_heartbeat_standings" => {
                (HEARTBEAT_STANDING_FAMILY, HEARTBEAT_STANDING_SCHEMA)
            }
            "flow_nexus_compactions" => {
                (compaction::COMPACTION_FAMILY, compaction::COMPACTION_SCHEMA)
            }
            "flow_nexus_reminders" => (reminder::REMINDER_FAMILY, reminder::REMINDER_SCHEMA),
            "flow_nexus_successor_intents" => (
                successor::SUCCESSOR_INTENT_FAMILY,
                successor::SUCCESSOR_INTENT_SCHEMA,
            ),
            "flow_nexus_ordered_replacements" => (
                ordered_replacement::ORDERED_REPLACEMENT_FAMILY,
                ordered_replacement::ORDERED_REPLACEMENT_SCHEMA,
            ),
            "flow_nexus_undecodable_frames" => (
                undecodable_frame::UNDECODABLE_FRAME_FAMILY,
                undecodable_frame::UNDECODABLE_FRAME_SCHEMA,
            ),
            "flow_nexus_turn_ends" => (turn_end::TURN_END_FAMILY, turn_end::TURN_END_SCHEMA),
            unregistration::TABLE => (unregistration::FAMILY, unregistration::SCHEMA),
            caller_only::REGISTRATION_TABLE => (caller_only::REGISTRATION_FAMILY, caller_only::REGISTRATION_SCHEMA),
            caller_only::RETURN_TABLE => (caller_only::RETURN_FAMILY, caller_only::RETURN_SCHEMA),
            "flow_nexus_kept_answers" => (
                kept_answer::KEPT_ANSWER_FAMILY,
                kept_answer::KEPT_ANSWER_SCHEMA,
            ),
            "flow_nexus_scheduled_reminders" => (
                scheduled_reminder::SCHEDULED_REMINDER_FAMILY,
                scheduled_reminder::SCHEDULED_REMINDER_SCHEMA,
            ),
            "flow_nexus_pending_reaps" => (
                pending_reap::PENDING_REAP_FAMILY,
                pending_reap::PENDING_REAP_SCHEMA,
            ),
            "flow_nexus_pending_handovers" => (
                pending_handover::PENDING_HANDOVER_FAMILY,
                pending_handover::PENDING_HANDOVER_SCHEMA,
            ),
            // Retired in 0.55.0: a store keeps it, empty, after its upgrade.
            RETIRED_LEAVE_OUT_TABLE => {
                use leave_out_upgrade::NamesRetiredLeaveOutFamily;
                return Some(FlowStore::retired_leave_out_identity());
            }
            // Retired with the harness feature declarations: a store that
            // holds one keeps it, read by nothing.
            retired if <FlowStore as leave_out_upgrade::NamesRetiredCodexToolGroupFamilies>::retired_codex_tool_group_identity(retired).is_some() => {
                return <FlowStore as leave_out_upgrade::NamesRetiredCodexToolGroupFamilies>::retired_codex_tool_group_identity(retired);
            }
            "flow_nexus_meta_send_server_configuration" => (
                send_server::META_SEND_SERVER_CONFIGURATION_FAMILY,
                send_server::META_SEND_SERVER_CONFIGURATION_SCHEMA,
            ),
            "flow_nexus_meta_metaflow_configuration" => (
                metaflow_declaration::META_METAFLOW_CONFIGURATION_FAMILY,
                metaflow_declaration::META_METAFLOW_CONFIGURATION_SCHEMA,
            ),
            "flow_nexus_meta_handover_configuration" => (
                "flow-nexus-handover-configuration",
                "flow-nexus-handover-configuration-v3",
            ),
            "flow_nexus_handovers" => (handover::HANDOVER_FAMILY, handover::HANDOVER_SCHEMA),
            "flow_nexus_handover_reminders" => (
                handover_reminders::HANDOVER_REMINDER_FAMILY,
                handover_reminders::HANDOVER_REMINDER_SCHEMA,
            ),
            "flow_nexus_flow_events" => (events::FLOW_EVENT_FAMILY, events::FLOW_EVENT_SCHEMA),
            "flow_nexus_flow_context_sizes" => (
                context::FLOW_CONTEXT_SIZE_FAMILY,
                context::FLOW_CONTEXT_SIZE_SCHEMA,
            ),
            responder_authority::TABLE => {
                (responder_authority::FAMILY, responder_authority::SCHEMA)
            }
            codex_server_pin::TABLE => (codex_server_pin::FAMILY, codex_server_pin::SCHEMA),
            codex_server_pin::ENDPOINT_PIN_TABLE => (
                codex_server_pin::ENDPOINT_PIN_FAMILY,
                codex_server_pin::ENDPOINT_PIN_SCHEMA,
            ),
            codex_thread_configuration::TABLE => (
                codex_thread_configuration::FAMILY,
                codex_thread_configuration::SCHEMA,
            ),
            "flow_nexus_native_owner_proofs" => (
                "flow-nexus-native-owner-proof",
                "flow-nexus-native-owner-proof-v1",
            ),
            "flow_nexus_address_holds" => (
                address_hold::ADDRESS_HOLD_FAMILY,
                address_hold::ADDRESS_HOLD_SCHEMA,
            ),
            "flow_nexus_launch_opened_threads" => (
                opened_thread::OPENED_THREAD_FAMILY,
                opened_thread::OPENED_THREAD_SCHEMA,
            ),
            "flow_nexus_send_calls" => (send_call::SEND_CALL_FAMILY, send_call::SEND_CALL_SCHEMA),
            "flow_nexus_launch_cleanups" => (
                launch_cleanup::LAUNCH_CLEANUP_FAMILY,
                launch_cleanup::LAUNCH_CLEANUP_SCHEMA,
            ),
            "flow_nexus_queue_delivery_counter" => (
                "flow-nexus-queue-delivery-counter",
                "flow-nexus-queue-delivery-counter-v1",
            ),
            "flow_nexus_queue_delivery_requests" => (
                "flow-nexus-queue-delivery-request",
                "flow-nexus-queue-delivery-request-v9",
            ),
            "flow_nexus_queue_delivery_attempts" => (
                "flow-nexus-queue-delivery-attempt",
                delivery_attempt_upgrade::SCHEMA_V11,
            ),
            _ => return None,
        };
        Some((family, SchemaHash::for_label(version)))
    }

    fn request_id_predecessor_family_identity(
        table_key: &str,
    ) -> Option<(&'static str, SchemaHash)> {
        let changed = match table_key {
            "flow_nexus_logical_delivery_current" => Some((
                "flow-nexus-logical-delivery-current",
                "flow-nexus-logical-delivery-current-v6",
            )),
            "flow_nexus_logical_delivery_events" => Some((
                "flow-nexus-logical-delivery-event",
                "flow-nexus-logical-delivery-event-v6",
            )),
            "flow_nexus_metaflows" => Some(("flow-nexus-metaflow", "flow-nexus-metaflow-v7")),
            // Unchanged from 0.53.2 until 0.54.7 kept pending reaps apart.
            "flow_nexus_launch_outcomes" => Some((
                "flow-nexus-launch-outcome",
                reap_upgrade::LAUNCH_OUTCOME_SCHEMA_V9,
            )),
            // Unchanged from 0.53.2 until 0.80 closed the leave-outs' feature
            // names.
            "flow_nexus_launch_attempts" => Some((
                "flow-nexus-launch-attempt",
                feature_name_upgrade::frozen::LAUNCH_ATTEMPT_SCHEMA_V5,
            )),
            // Unchanged from 0.53.2 until 0.92 let a role hold a visitor
            // registration.
            "flow_nexus_roles" => Some((
                registration_role_upgrade::ROLE_FAMILY,
                registration_role_upgrade::ROLE_SCHEMA_V1,
            )),
            "flow_nexus_address_holds" => {
                Some(("flow-nexus-address-hold", "flow-nexus-address-hold-v6"))
            }
            "flow_nexus_queue_delivery_requests" => Some((
                "flow-nexus-queue-delivery-request",
                "flow-nexus-queue-delivery-request-v7",
            )),
            "flow_nexus_queue_delivery_attempts" => Some((
                "flow-nexus-queue-delivery-attempt",
                "flow-nexus-queue-delivery-attempt-v8",
            )),
            "flow_nexus_send_outcomes" => {
                Some(("flow-nexus-send-outcome", "flow-nexus-send-outcome-v7"))
            }
            "flow_nexus_send_calls" => Some(("flow-nexus-send-call", "flow-nexus-send-call-v7")),
            // Unchanged from 0.53.2 until the successor intent recorded the emergency cause (v4).
            "flow_nexus_successor_intents" => Some((
                "flow-nexus-successor-intent",
                "flow-nexus-successor-intent-v3",
            )),
            // Unchanged from 0.53.2 until a Refresh's caller was recorded.
            "flow_nexus_ordered_replacements" => Some((
                ordered_replacement::ORDERED_REPLACEMENT_FAMILY,
                refresh_caller_upgrade::ORDERED_REPLACEMENT_SCHEMA_V1,
            )),
            // Unchanged from 0.53.2 until 0.54.3 named a Herdr session.
            "flow_nexus_meta_nexus_configuration" => Some((
                "flow-nexus-meta-nexus-configuration",
                "flow-nexus-meta-nexus-configuration-v4",
            )),
            "flow_nexus_flow_events" => {
                Some(("flow-nexus-flow-events", "flow-nexus-flow-events-v4"))
            }
            // Unchanged from 0.53.2 until 0.55.0 gave a permaflow its
            // leave-outs.
            "flow_nexus_meta_metaflow_configuration" => Some((
                metaflow_declaration::META_METAFLOW_CONFIGURATION_FAMILY,
                leave_out_upgrade::META_METAFLOW_CONFIGURATION_SCHEMA_V6,
            )),
            OPTIONAL_REQUEST_ID_TABLE
            | OPTIONAL_DELIVER_CALL_TABLE
            | OPTIONAL_STORE_IDENTITY_TABLE
            | OPTIONAL_REQUEST_POLICY_TABLE => return None,
            _ => None,
        };
        changed
            .map(|(family, schema)| (family, SchemaHash::for_label(schema)))
            .or_else(|| FlowStore::current_flow_family_identity(table_key))
    }

    fn is_request_id_predecessor_registration(
        table_key: &str,
        registration: &TableRegistration,
    ) -> bool {
        let identity = registration.identity();
        FlowStore::request_id_predecessor_family_identity(table_key).is_some_and(
            |(family, schema_hash)| {
                // The handover configuration is `-v2` in 0.53.2 and was `-v1`
                // before it; the current family is `-v3`, and the chain on
                // open takes either to it.
                let predecessor_handover = table_key == OPTIONAL_HANDOVER_TABLE
                    && (identity.schema_hash()
                        == SchemaHash::for_label("flow-nexus-handover-configuration-v1")
                        || identity.schema_hash()
                            == SchemaHash::for_label("flow-nexus-handover-configuration-v2"));
                identity.table_name() == table_key
                    && identity.family().as_str() == family
                    && (identity.schema_hash() == schema_hash || predecessor_handover)
            },
        )
    }

    /// A family registration a Flow store may hold: its current identity,
    /// or the identity an earlier Flow gave it. The catalog walk admits
    /// both, so that the writer named in the state decides the refusal: a
    /// store of another format is refused as one, and a store of this
    /// format holding an earlier identity is refused as unrecognized.
    fn is_current_flow_registration(table_key: &str, registration: &TableRegistration) -> bool {
        FlowStore::is_exact_current_flow_registration(table_key, registration)
            || FlowStore::is_before_registration_role_registration(table_key, registration)
            || FlowStore::is_before_refusal_shape_registration(table_key, registration)
            || FlowStore::is_before_faculty_struct_registration(table_key, registration)
            || FlowStore::is_earlier_flow_registration(table_key, registration)
    }

    /// A family registration under the identity this Flow writes.
    fn is_exact_current_flow_registration(
        table_key: &str,
        registration: &TableRegistration,
    ) -> bool {
        let identity = registration.identity();
        FlowStore::current_flow_family_identity(table_key).is_some_and(|(family, schema_hash)| {
            identity.table_name() == table_key
                && identity.family().as_str() == family
                && identity.schema_hash() == schema_hash
        })
    }

    /// A family registration under the identity 0.78 gave it, with the
    /// acceptance's cursor: 0.79 upgrades it on open.
    fn is_before_no_cursor_registration(table_key: &str, registration: &TableRegistration) -> bool {
        let identity = registration.identity();
        <FlowStore as delivery_cursor_upgrade::NamesIdentityBeforeNoCursor>::identity_before_no_cursor(
            table_key,
        )
        .is_some_and(|(family, schema_hash)| {
            identity.table_name() == table_key
                && identity.family().as_str() == family
                && identity.schema_hash() == schema_hash
        })
    }

    /// A family registration under the identity 0.78 and 0.79 gave it, with
    /// the leave-outs a closed enum: 0.80 upgrades it on open.
    fn is_before_feature_names_registration(
        table_key: &str,
        registration: &TableRegistration,
    ) -> bool {
        let identity = registration.identity();
        <FlowStore as feature_name_upgrade::NamesIdentityBeforeFeatureNames>::identity_before_feature_names(
            table_key,
        )
        .is_some_and(|(family, schema_hash)| {
            identity.table_name() == table_key
                && identity.family().as_str() == family
                && identity.schema_hash() == schema_hash
        })
    }

    /// The role family identity the accepted 0.86-format chain wrote,
    /// before a role could hold an exact visitor registration.
    fn is_before_registration_role_registration(
        table_key: &str,
        registration: &TableRegistration,
    ) -> bool {
        let identity = registration.identity();
        <FlowStore as registration_role_upgrade::NamesIdentityBeforeRegistrationRole>::identity_before_registration_role(
            table_key,
        )
        .is_some_and(|(family, schema_hash)| {
            identity.table_name() == table_key
                && identity.family().as_str() == family
                && identity.schema_hash() == schema_hash
        })
    }

    /// A family registration under the identity 0.92 gave it, with the
    /// refusals one-variant enums: 0.93 upgrades it on open.
    fn is_before_refusal_shape_registration(
        table_key: &str,
        registration: &TableRegistration,
    ) -> bool {
        let identity = registration.identity();
        <FlowStore as refusal_shape_upgrade::NamesIdentityBeforeRefusalShape>::identity_before_refusal_shape(
            table_key,
        )
        .is_some_and(|(family, schema_hash)| {
            identity.table_name() == table_key
                && identity.family().as_str() == family
                && identity.schema_hash() == schema_hash
        })
    }

    /// A family registration under the identity 0.95 gave it, with a
    /// faculty's name a Role carrying its Domain: 0.96 upgrades it on open.
    fn is_before_faculty_struct_registration(
        table_key: &str,
        registration: &TableRegistration,
    ) -> bool {
        let identity = registration.identity();
        <FlowStore as faculty_struct_upgrade::NamesIdentityBeforeFacultyStruct>::identity_before_faculty_struct(
            table_key,
        )
        .is_some_and(|(family, schema_hash)| {
            identity.table_name() == table_key
                && identity.family().as_str() == family
                && identity.schema_hash() == schema_hash
        })
    }

    /// A family registration under an identity an earlier Flow gave it,
    /// from 0.54.2 on. Nothing upgrades it on open, the families 0.78 and
    /// 0.79 wrote aside.
    fn is_earlier_flow_registration(table_key: &str, registration: &TableRegistration) -> bool {
        let identity = registration.identity();
        let before_living =
            <FlowStore as living_upgrade::NamesIdentityBeforeLiving>::identity_before_living(
                table_key,
            )
            .is_some_and(|(family, schema_hash)| {
                identity.table_name() == table_key
                    && identity.family().as_str() == family
                    && identity.schema_hash() == schema_hash
            });
        let before_event_metadata = table_key == "flow_nexus_flow_events"
            && identity.table_name() == table_key
            && identity.family().as_str() == events::FLOW_EVENT_FAMILY
            && identity.schema_hash() == SchemaHash::for_label("flow-nexus-flow-events-v5");
        // The launch outcomes as 0.54.6 wrote them, upgraded on open.
        let before_pending_reaps = table_key == "flow_nexus_launch_outcomes"
            && identity.table_name() == table_key
            && identity.family().as_str() == "flow-nexus-launch-outcome"
            && identity.schema_hash()
                == SchemaHash::for_label(reap_upgrade::LAUNCH_OUTCOME_SCHEMA_V9);
        // The permaflows as 0.54.7 declared them, upgraded on open.
        let before_leave_outs = table_key == "flow_nexus_meta_metaflow_configuration"
            && identity.table_name() == table_key
            && {
                use leave_out_upgrade::NamesMetaflowDeclarationV6;
                let (family, schema_hash) = FlowStore::metaflow_declaration_v6_identity();
                identity.family().as_str() == family && identity.schema_hash() == schema_hash
            };
        // The launch outcomes as 0.54.7 to 0.56.x wrote them, upgraded on
        // open.
        let before_recovery_refusals = table_key == "flow_nexus_launch_outcomes"
            && identity.table_name() == table_key
            && identity.family().as_str() == "flow-nexus-launch-outcome"
            && identity.schema_hash()
                == SchemaHash::for_label(recovery_upgrade::LAUNCH_OUTCOME_SCHEMA_V10);
        let before_recovery_cause = table_key == successor::SUCCESSOR_INTENT_TABLE_NAME.as_str()
            && identity.table_name() == table_key
            && identity.family().as_str() == successor::SUCCESSOR_INTENT_FAMILY
            && identity.schema_hash() == SchemaHash::for_label("flow-nexus-successor-intent-v3");
        // The successor intents as the recovery step wrote them (v4), and
        // the ordered replacements as 0.56.x wrote them (v1), upgraded on
        // open.
        let before_refresh_callers = (table_key == successor::SUCCESSOR_INTENT_TABLE_NAME.as_str()
            && identity.table_name() == table_key
            && identity.family().as_str() == successor::SUCCESSOR_INTENT_FAMILY
            && identity.schema_hash()
                == SchemaHash::for_label(successor_upgrade::SUCCESSOR_INTENT_SCHEMA_V4))
            || (table_key == OPTIONAL_ORDERED_REPLACEMENT_TABLE
                && identity.table_name() == table_key
                && identity.family().as_str() == ordered_replacement::ORDERED_REPLACEMENT_FAMILY
                && identity.schema_hash()
                    == SchemaHash::for_label(
                        refresh_caller_upgrade::ORDERED_REPLACEMENT_SCHEMA_V1,
                    ));
        let before_effort = table_key == "flow_nexus_meta_metaflow_configuration"
            && identity.table_name() == table_key
            && identity.family().as_str()
                == metaflow_declaration::META_METAFLOW_CONFIGURATION_FAMILY
            && matches!(
                identity.schema_hash(),
                schema if schema == SchemaHash::for_label(effort_upgrade::SCHEMA_V7)
                    || schema == SchemaHash::for_label(effort_upgrade::SCHEMA_V8)
            );
        let before_abandonment = table_key == delivery_attempt_upgrade::TABLE
            && identity.table_name() == table_key
            && identity.family().as_str() == delivery_attempt_upgrade::FAMILY
            && identity.schema_hash()
                == SchemaHash::for_label(delivery_attempt_upgrade::SCHEMA_V10);
        FlowStore::is_before_no_cursor_registration(table_key, registration)
            || FlowStore::is_before_feature_names_registration(table_key, registration)
            || before_abandonment
            || before_effort
            || before_refresh_callers
            || before_recovery_cause
            || before_recovery_refusals
            || before_living
            || before_event_metadata
            || before_pending_reaps
            || before_leave_outs
            || (table_key == OPTIONAL_HANDOVER_TABLE
                && FlowStore::current_flow_family_identity(table_key).is_some_and(|(family, _)| {
                    identity.table_name() == table_key
                        && identity.family().as_str() == family
                        && (identity.schema_hash()
                            == SchemaHash::for_label("flow-nexus-handover-configuration-v1")
                            || identity.schema_hash()
                                == SchemaHash::for_label("flow-nexus-handover-configuration-v2"))
                }))
    }

    /// The catalog of a configuration-only store or of a running store,
    /// whole: every table of the one and none other, or, as 0.53.0 wrote
    /// it, every table but the ones 0.53.1 added.
    fn has_expected_flow_catalog(actual: &std::collections::BTreeSet<String>) -> bool {
        let is = |tables: &[&str]| {
            actual.iter().all(|name| {
                name == effort_configuration::TABLE
                    || name == switch::TABLE
                    || tables.contains(&name.as_str())
                    || name == context_warnings::POLICY_TABLE
                    || name == context_warnings::HOOK_TABLE
                    || name == context_warnings::PROGRESS_TABLE
                    || *name == RETIRED_LEAVE_OUT_TABLE
                    || <FlowStore as leave_out_upgrade::NamesRetiredCodexToolGroupFamilies>::retired_codex_tool_group_identity(name).is_some()
                    || *name == OPTIONAL_HANDOVER_TABLE
                    || *name == OPTIONAL_HANDOVER_RUNTIME_TABLE
                    || *name == OPTIONAL_REQUEST_ID_TABLE
                    || *name == OPTIONAL_DELIVER_CALL_TABLE
                    || *name == OPTIONAL_STORE_IDENTITY_TABLE
                    || *name == OPTIONAL_REQUEST_POLICY_TABLE
            }) && tables.iter().all(|name| {
                actual.contains(*name)
                    || name == &switch::TABLE
                    || ADDED_IN_0531.contains(name)
                    || *name == OPTIONAL_HANDOVER_TABLE
                    || *name == OPTIONAL_HANDOVER_RUNTIME_TABLE
                    || *name == OPTIONAL_HANDOVER_REMINDER_TABLE
                    || *name == OPTIONAL_ORDERED_REPLACEMENT_TABLE
                    || *name == OPTIONAL_UNDECODABLE_FRAME_TABLE
                    || *name == OPTIONAL_TURN_END_TABLE
                    || *name == OPTIONAL_KEPT_ANSWER_TABLE
                    || *name == unregistration::TABLE
                    || *name == caller_only::REGISTRATION_TABLE
                    || *name == caller_only::RETURN_TABLE
                    || *name == OPTIONAL_SCHEDULED_REMINDER_TABLE
                    || *name == OPTIONAL_PENDING_REAP_TABLE
                    || *name == OPTIONAL_PENDING_HANDOVER_TABLE
                    || *name == OPTIONAL_HARNESS_HOOK_TABLE
                    || *name == socket_links::TABLE
                    || *name == faculties::TABLE
                    || *name == faculties::SETTINGS_TABLE
                    || *name == harness_features::TABLE
                    || *name == plain_send_priority::TABLE
                    || *name == OPTIONAL_TURN_RETENTION_TABLE
                    || *name == OPTIONAL_WAIT_TABLE
                    || *name == OPTIONAL_ANCESTRY_TABLE
                    || *name == OPTIONAL_READINESS_TABLE
                    || *name == OPTIONAL_TASK_REMINDER_TABLE
                    || *name == codex_endpoint_settings::TABLE
                    || *name == effort_configuration::CHOICES_TABLE
                    || *name == codex_reset_endpoint::TABLE
                    || *name == fresh_launch::TABLE
                    || *name == harness_features::PIN_TABLE
                    || *name == down::TABLE
                    || *name == down::IMPLICIT_START_TABLE
                    || *name == down::EXACT_RECOVERY_TABLE
                    || *name == native_absence::TABLE
                    || *name == launch_no_pane::TABLE
                    || *name == launch_reservation_owner::TABLE
                    || *name == launch_reservation_owner::CLAIM_TABLE
                    || *name == unbegun_launch::TABLE
                    || *name == current_seat::TABLE
                    || *name == responder_authority::TABLE
                    || *name == codex_server_pin::TABLE
                    || *name == codex_server_pin::ENDPOINT_PIN_TABLE
                    || *name == codex_thread_configuration::TABLE
                    || *name == force_assign::TABLE
                    || *name == force_assign::REVOKED_TABLE
                    || *name == OPTIONAL_FLOW_TRANSITIONS_TABLE
                    || *name == OPTIONAL_HOLD_TABLE
                    || *name == OPTIONAL_PERMAFLOW_HOLD_TABLE
                    || *name == OPTIONAL_HELD_LAUNCH_TABLE
                    || *name == OPTIONAL_LAUNCH_START_PERMIT_TABLE
                    || *name == OPTIONAL_DRY_SEAT_TABLE
                    || *name == OPTIONAL_CLOSED_REQUEST_TABLE
                    || *name == OPTIONAL_ATTEMPT_MEMBERSHIP_TABLE
                    || *name == OPTIONAL_ATTEMPT_MEMBERSHIP_BUILT_TABLE
                    || *name == OPTIONAL_REQUEST_ID_TABLE
                    || *name == OPTIONAL_DELIVER_CALL_TABLE
                    || *name == OPTIONAL_STORE_IDENTITY_TABLE
                    || *name == OPTIONAL_REQUEST_POLICY_TABLE
            }) && (actual.contains(OPTIONAL_REQUEST_ID_TABLE)
                == actual.contains(OPTIONAL_STORE_IDENTITY_TABLE))
                && (actual.contains(OPTIONAL_REQUEST_ID_TABLE)
                    == actual.contains(OPTIONAL_DELIVER_CALL_TABLE))
                && (ADDED_IN_0531.iter().all(|name| actual.contains(*name))
                    || ADDED_IN_0531.iter().all(|name| !actual.contains(*name)))
        };
        is(CONFIGURATION_ONLY_TABLES) || is(RUNNING_TABLES)
    }

    fn recognize_flow_memory(path: &Path) -> Result<bool, StoreError> {
        Ok(FlowStore::recognize_flow_memory_era(path)?.is_some())
    }

    fn recognize_flow_memory_era(path: &Path) -> Result<Option<FlowMemoryEra>, StoreError> {
        if !path.is_absolute() || path.file_name().is_none() {
            return Err(StoreError::InvalidStorePath);
        }
        if !path.exists() {
            return Ok(None);
        }

        let reject = |reason: String| StoreError::UnrecognizedMemory {
            path: path.display().to_string(),
            reason,
        };
        let earlier = |version: u64| StoreError::EarlierMemory {
            path: path.display().to_string(),
            version,
        };
        let other_format = |writer: Option<crate::generated::memory::NexusVersion>| {
            StoreError::OtherMatrixFormat {
                path: path.display().to_string(),
                writer,
            }
        };
        let refused =
            |records: feature_name_upgrade::UnfaithfulRecords| StoreError::UpgradeRefused {
                path: path.display().to_string(),
                records,
            };
        // ReadOnlyDatabase refuses an active writer and never runs redb recovery.
        // In particular, do not use Database::open here: Sema's normal writer open
        // can stamp schema/layout metadata before a caller discovers this is an
        // old or foreign occupant.
        match redb::ReadOnlyDatabase::open(path) {
            Ok(database) => FlowStore::recognize_open_memory(
                &database,
                &reject,
                &earlier,
                &other_format,
                &refused,
            )
            .map(Some),
            // A writer that did not close cleanly leaves redb's recovery flag,
            // and a read-only open refuses to repair. The flagged store is
            // recognized through a repaired copy, so the original is written
            // only by the writer open that follows recognition.
            Err(redb::DatabaseError::RepairAborted) => {
                // Generic repair must not authorize itself by discarding a
                // marked checkpoint in favor of an earlier unmarked slot.
                path.reject_marked()?;
                FlowStore::recognize_repaired_copy(path, &reject, &earlier, &other_format, &refused)
            }
            Err(redb::DatabaseError::DatabaseAlreadyOpen) => Err(StoreError::StoreHeld {
                path: path.display().to_string(),
            }),
            Err(error) => Err(reject(error.to_string())),
        }
    }

    fn recognize_repaired_copy(
        path: &Path,
        reject: &dyn Fn(String) -> StoreError,
        earlier: &dyn Fn(u64) -> StoreError,
        other_format: &dyn Fn(Option<crate::generated::memory::NexusVersion>) -> StoreError,
        refused: &dyn Fn(feature_name_upgrade::UnfaithfulRecords) -> StoreError,
    ) -> Result<Option<FlowMemoryEra>, StoreError> {
        /// The repaired copy is removed however recognition ends.
        struct RecognitionCopy(std::path::PathBuf);
        impl Drop for RecognitionCopy {
            fn drop(&mut self) {
                let _ = std::fs::remove_file(&self.0);
            }
        }
        let name = path
            .file_name()
            .ok_or(StoreError::InvalidStorePath)?
            .to_string_lossy();
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|elapsed| elapsed.as_nanos())
            .unwrap_or_default();
        let copy = RecognitionCopy(path.with_file_name(format!(
            ".{name}.recognition-{}-{nanos}",
            std::process::id()
        )));
        std::fs::copy(path, &copy.0).map_err(|error| {
            reject(format!(
                "cannot copy flagged store for recognition: {error}"
            ))
        })?;
        redb::Database::create(&copy.0)
            .map(drop)
            .map_err(|error| reject(format!("flagged store copy cannot be repaired: {error}")))?;
        let database = redb::ReadOnlyDatabase::open(&copy.0)
            .map_err(|error| reject(format!("repaired store copy: {error}")))?;
        let recognized =
            FlowStore::recognize_open_memory(&database, reject, earlier, other_format, refused)
                .map(Some);
        drop(database);
        recognized
    }

    fn recognize_open_memory(
        database: &redb::ReadOnlyDatabase,
        reject: &dyn Fn(String) -> StoreError,
        earlier: &dyn Fn(u64) -> StoreError,
        other_format: &dyn Fn(Option<crate::generated::memory::NexusVersion>) -> StoreError,
        refused: &dyn Fn(feature_name_upgrade::UnfaithfulRecords) -> StoreError,
    ) -> Result<FlowMemoryEra, StoreError> {
        use redb::{
            ReadableDatabase as _, ReadableTable as _, ReadableTableMetadata as _, TableHandle as _,
        };
        let read = database
            .begin_read()
            .map_err(|error| reject(error.to_string()))?;
        read.reject_marked()?;
        let version = {
            let table = read
                .open_table(SEMA_META_TABLE)
                .map_err(|error| reject(error.to_string()))?;
            table
                .get(SEMA_SCHEMA_VERSION_KEY)
                .map_err(|error| reject(error.to_string()))?
                .map(|value| value.value())
        };
        // A store an earlier Flow wrote is refused, never upgraded: Flow
        // Memory v3 begins with 0.52.0.
        match version {
            Some(version) if version == u64::from(FLOW_SCHEMA_VERSION) => {}
            Some(version) if version < u64::from(FLOW_SCHEMA_VERSION) => {
                return Err(earlier(version));
            }
            version => {
                return Err(reject(format!(
                    "Sema schema version is {version:?}, expected {FLOW_SCHEMA_VERSION}"
                )));
            }
        }

        let storage_layout = {
            let counters = read
                .open_table(SEMA_ENGINE_COUNTERS_TABLE)
                .map_err(|error| reject(error.to_string()))?;
            counters
                .get(SEMA_ENGINE_STORAGE_LAYOUT_KEY)
                .map_err(|error| reject(error.to_string()))?
                .map(|value| rkyv::from_bytes::<u64, rkyv::rancor::Error>(value.value()))
                .transpose()
                .map_err(|error| reject(format!("engine storage layout: {error}")))?
        };
        if storage_layout != Some(FLOW_ENGINE_STORAGE_LAYOUT) {
            return Err(reject(format!(
                "Sema Engine storage layout is {storage_layout:?}, expected {FLOW_ENGINE_STORAGE_LAYOUT}"
            )));
        }

        let (
            catalog_era,
            old_state,
            mut earlier_families,
            no_cursor_families,
            feature_name_families,
            registration_role_families,
            refusal_shape_families,
            faculty_struct_families,
            role_table_present,
            recovery_table_present,
            endpoint_tables_present,
        ) = {
            let catalog = read
                .open_table(SEMA_CATALOG_TABLE)
                .map_err(|error| reject(error.to_string()))?;
            let mut registered_tables = std::collections::BTreeSet::new();
            let mut old_state = false;
            let mut all_current = true;
            let mut all_request_id_predecessor = true;
            let mut earlier_families = Vec::new();
            let mut no_cursor_families = Vec::new();
            let mut feature_name_families = Vec::new();
            let mut registration_role_families = Vec::new();
            let mut refusal_shape_families = Vec::new();
            let mut faculty_struct_families = Vec::new();
            for entry in catalog.iter().map_err(|error| reject(error.to_string()))? {
                let (table_key, bytes) = entry.map_err(|error| reject(error.to_string()))?;
                let table_key = table_key.value();
                let registration =
                    rkyv::from_bytes::<TableRegistration, rkyv::rancor::Error>(bytes.value())
                        .map_err(|error| {
                            reject(format!(
                                "Flow family registration {table_key:?} cannot be read: {error}"
                            ))
                        })?;
                if table_key == FLOW_STATE_TABLE_NAME.as_str() {
                    let identity = registration.identity();
                    old_state = identity.table_name() == table_key
                        && identity.family().as_str() == "flow-nexus-state"
                        && identity.schema_hash() == SchemaHash::for_label(OLD_STATE);
                    if old_state {
                        registered_tables.insert(table_key.to_owned());
                        continue;
                    }
                }
                all_current &= FlowStore::is_current_flow_registration(table_key, &registration);
                if FlowStore::is_before_no_cursor_registration(table_key, &registration) {
                    no_cursor_families.push(table_key.to_owned());
                } else if FlowStore::is_before_feature_names_registration(table_key, &registration)
                {
                    feature_name_families.push(table_key.to_owned());
                } else if FlowStore::is_before_registration_role_registration(
                    table_key,
                    &registration,
                ) {
                    registration_role_families.push(table_key.to_owned());
                } else if FlowStore::is_before_refusal_shape_registration(table_key, &registration)
                {
                    refusal_shape_families.push(table_key.to_owned());
                } else if FlowStore::is_before_faculty_struct_registration(table_key, &registration)
                {
                    faculty_struct_families.push(table_key.to_owned());
                } else if FlowStore::is_earlier_flow_registration(table_key, &registration) {
                    earlier_families.push(table_key.to_owned());
                }
                all_request_id_predecessor &=
                    FlowStore::is_request_id_predecessor_registration(table_key, &registration);
                if !all_current && !all_request_id_predecessor {
                    return Err(reject(format!(
                        "family registration {table_key:?} makes a mixed or unauthored Flow Memory v3 identity"
                    )));
                }
                registered_tables.insert(table_key.to_owned());
            }
            const ENGINE_TABLES: &[&str] = &[
                "__sema_meta",
                "__sema_headers",
                "__sema_engine_catalog",
                "__sema_engine_chain_head",
                "__sema_engine_change_receipts",
                "__sema_engine_checkpoint_segments",
                "__sema_engine_checkpoints",
                "__sema_engine_commit_log",
                "__sema_engine_compaction_intent",
                "__sema_engine_counters",
                "__sema_engine_identified_counters",
                "__sema_engine_mirror_cursor",
                "__sema_engine_outbox",
                "__sema_engine_staging_slot",
                "__sema_engine_subscriptions",
                "__sema_engine_versioned_commit_log",
                "__sema_engine_versioning_policy",
            ];
            for physical in read
                .list_tables()
                .map_err(|error| reject(error.to_string()))?
            {
                if !registered_tables.contains(physical.name())
                    && !ENGINE_TABLES.contains(&physical.name())
                {
                    return Err(reject(format!(
                        "unregistered physical table {:?}",
                        physical.name()
                    )));
                }
            }
            if !FlowStore::has_expected_flow_catalog(&registered_tables) {
                return Err(reject(
                    "family catalog is not a complete authored Flow Memory v3 configuration-only or running schema".into(),
                ));
            }
            let era = match (all_current, all_request_id_predecessor) {
                (true, false) | (true, true) => FlowMemoryEra::Current,
                (false, true) => FlowMemoryEra::RequestIdPredecessor,
                (false, false) => unreachable!("rejected during catalog walk"),
            };
            if !old_state && era != FlowMemoryEra::Current {
                return Err(reject(
                    "current writer with predecessor request families".into(),
                ));
            }
            (
                era,
                old_state,
                earlier_families,
                no_cursor_families,
                feature_name_families,
                registration_role_families,
                refusal_shape_families,
                faculty_struct_families,
                registered_tables.contains(FLOW_ROLE_TABLE_NAME.as_str()),
                registered_tables.contains(down::EXACT_RECOVERY_TABLE),
                registered_tables.contains(codex_endpoint_settings::TABLE)
                    || registered_tables.contains(codex_server_pin::ENDPOINT_PIN_TABLE),
            )
        };

        let (state_is_recognized, writer) = {
            let table = read
                .open_table(FLOW_STATE_RAW_TABLE)
                .map_err(|error| reject(error.to_string()))?;
            let bytes = table
                .get(STATE_KEY.to_owned())
                .map_err(|error| reject(error.to_string()))?
                .ok_or_else(|| reject("Flow state identity record is absent".into()))?;
            if table.len().map_err(|error| reject(error.to_string()))? != 1 {
                return Err(reject("Flow state identity has unexpected records".into()));
            }
            if old_state {
                let state = rkyv::from_bytes::<
                    crate::generated::memory::FlowStoreStateV2,
                    rkyv::rancor::Error,
                >(bytes.value())
                .map_err(|error| {
                    reject(format!("old Flow state identity cannot be read: {error}"))
                })?;
                (state.next_flow_number.0 > 0, None)
            } else {
                let state = rkyv::from_bytes::<FlowStoreState, rkyv::rancor::Error>(bytes.value())
                    .map_err(|error| {
                        reject(format!("Flow state identity cannot be read: {error}"))
                    })?;
                (
                    state.next_flow_number.0 > 0 && state.valid_writer(),
                    Some(state.nexus_version),
                )
            }
        };
        if !state_is_recognized {
            return Err(reject("Flow state identity is invalid".into()));
        }
        // A store of another Matrix format is refused here, read-only and
        // before any open writes, and left as it is: this Flow converts no
        // earlier store but 0.78 through 0.80, whose families it upgrades on
        // open. A store of its own format, any revision, reopens.
        let wrote_acceptance_cursor = writer
            .as_ref()
            .is_some_and(delivery_cursor_upgrade::WroteAcceptanceCursor::wrote_acceptance_cursor);
        let wrote_closed_leave_outs = writer
            .as_ref()
            .is_some_and(feature_name_upgrade::WroteClosedLeaveOuts::wrote_closed_leave_outs);
        let wrote_before_caller_only = writer
            .as_ref()
            .is_some_and(|writer| (writer.major.0, writer.subversion.0) == (0, 80));
        let wrote_before_unregistration = writer
            .as_ref()
            .is_some_and(|writer| (writer.major.0, writer.subversion.0) == (0, 81));
        let wrote_before_registration_role = writer.as_ref().is_some_and(
            registration_role_upgrade::WroteBeforeRegistrationRole::wrote_before_registration_role,
        );
        let wrote_before_refusal_shape = writer.as_ref().is_some_and(
            refusal_shape_upgrade::WroteBeforeRefusalShape::wrote_before_refusal_shape,
        );
        let wrote_before_faculty_struct = writer.as_ref().is_some_and(
            faculty_struct_upgrade::WroteBeforeFacultyStruct::wrote_before_faculty_struct,
        );
        // Flow 0.93 wrote every family this one does but the launch waits
        // and the ancestry limit, and Flow 0.94 every one but the readiness
        // line window and six waits; the open registers and seeds them.
        let wrote_before_launch_configuration = writer.as_ref().is_some_and(|writer| {
            matches!((writer.major.0, writer.subversion.0), (0, 93) | (0, 94))
        });
        // Flow 0.96 wrote every family this one does but the text of a Task's
        // reminder; the open registers and seeds it.
        let wrote_before_task_reminder = writer
            .as_ref()
            .is_some_and(|writer| (writer.major.0, writer.subversion.0) == (0, 96));
        // The serving 0.97 lineage is the predecessor of the additive
        // exact-owner fence. Its existing rows retain their schemas.
        let wrote_before_exact_owner_recovery = writer
            .as_ref()
            .is_some_and(|writer| (writer.major.0, writer.subversion.0) == (0, 97));
        if wrote_before_exact_owner_recovery && recovery_table_present {
            return Err(reject(
                "a 0.97 writer cannot hold an exact-owner recovery fence".into(),
            ));
        }
        // Both predecessors use the same legacy row identities. Only the
        // integrated format owns arbitrary endpoint settings and pins.
        let wrote_before_codex_endpoints = wrote_before_exact_owner_recovery
            || writer
                .as_ref()
                .is_some_and(|writer| (writer.major.0, writer.subversion.0) == (0, 101));
        if wrote_before_codex_endpoints && endpoint_tables_present {
            return Err(reject(
                "a legacy writer cannot hold arbitrary Codex endpoint families".into(),
            ));
        }
        let wrote_before_model_effort_choices = writer
            .as_ref()
            .is_some_and(|writer| (writer.major.0, writer.subversion.0) == (0, 102));
        // Flow 0.103 has the same row schemas and no reset override.
        // Opening it adds an empty family; it does not synthesize a target.
        let wrote_before_codex_reset_endpoint = writer
            .as_ref()
            .is_some_and(|writer| (writer.major.0, writer.subversion.0) == (0, 103));
        let wrote_before_switch = writer
            .as_ref()
            .is_some_and(|writer| (writer.major.0, writer.subversion.0) == (0, 104));
        if !wrote_before_switch
            && !wrote_before_codex_reset_endpoint
            && !wrote_before_model_effort_choices
            && !wrote_before_codex_endpoints
            && !wrote_before_registration_role
            && !wrote_before_launch_configuration
            && !wrote_before_task_reminder
            && !wrote_before_unregistration
            && !wrote_before_caller_only
            && !wrote_closed_leave_outs
            && !wrote_before_refusal_shape
            && !wrote_before_faculty_struct
            && !writer
                .as_ref()
                .is_some_and(|writer| writer.shares_format_with(&FlowStoreState::writer()))
        {
            return Err(other_format(writer));
        }
        if !wrote_acceptance_cursor {
            earlier_families.extend(no_cursor_families);
        }
        if !wrote_closed_leave_outs {
            earlier_families.extend(feature_name_families);
        }
        if wrote_before_registration_role {
            // A configuration-only store has no role table. A running store
            // by one of these writers must hold exactly role v1; role v2 under
            // an old stamp is not an authored intermediate format.
            if role_table_present && registration_role_families.is_empty() {
                return Err(reject(
                    "a 0.86-format writer holds the registration role under a non-predecessor identity".into(),
                ));
            }
        } else {
            earlier_families.extend(registration_role_families);
        }
        // A family under the identity 0.92 gave it is upgraded on open for
        // every writer this guard admits but one of this format, whose stamp
        // says every family is current.
        if wrote_before_launch_configuration
            || wrote_before_task_reminder
            || writer
                .as_ref()
                .is_some_and(|writer| writer.shares_format_with(&FlowStoreState::writer()))
        {
            earlier_families.extend(refusal_shape_families);
        }
        // A family under the identity 0.95 gave it is upgraded on open for
        // every writer this guard admits before 0.96: a store of this format
        // holds each under its current identity, and is refused as one.
        if !wrote_before_faculty_struct {
            earlier_families.extend(faculty_struct_families);
        }
        // A store of this format holds every family under its current
        // identity: one under an earlier identity is refused, read-only,
        // since nothing upgrades it on open.
        if !earlier_families.is_empty() {
            return Err(reject(format!(
                "a store of this format holds families under an earlier identity: {earlier_families:?}"
            )));
        }
        // A store 0.78 or 0.79 wrote is upgraded on open, and is read once
        // more here, still read-only, for every record the upgrade has no
        // faithful mapping for: the open is refused before the first write.
        if wrote_closed_leave_outs {
            <FlowStore as feature_name_upgrade::ScansBeforeFeatureNames>::scan_before_feature_names(
                &read,
            )
            .map_err(refused)?;
        }
        Ok(catalog_era)
    }

    /// The configuration is read table by table; a commit anywhere in the
    /// store between those reads changes the view they were made in. The
    /// reads are made again until one view holds them all, so no reader is
    /// refused for a write elsewhere.
    fn meta_configuration_snapshot(
        engine: &Engine,
        tables: &MetaConfigurationTables,
    ) -> Result<Option<ConfiguredFamilies>, StoreError> {
        loop {
            match Self::meta_configuration_view(engine, tables) {
                Err(StoreError::ConfigurationReadViewChanged) => continue,
                read => return read,
            }
        }
    }

    fn meta_configuration_view(
        engine: &Engine,
        tables: &MetaConfigurationTables,
    ) -> Result<Option<ConfiguredFamilies>, StoreError> {
        let policy_rows = engine.match_records(QueryPlan::all(tables.context_warnings.policies))?;
        let hook_event_rows =
            engine.match_records(QueryPlan::all(tables.context_warnings.hooks))?;
        let nexus_rows = engine.match_records(QueryPlan::all(tables.nexus))?;
        let handover_rows = engine.match_records(QueryPlan::all(tables.handover))?;
        let marker = nexus_rows.database_marker();
        let nexus = match nexus_rows.records() {
            [] => None,
            [stored] if stored.record_key() == RecordKey::new("nexus") => {
                Some(stored.configure_nexus.clone())
            }
            _ => return Err(StoreError::StateInvariant),
        };
        let models_rows = engine.match_records(QueryPlan::all(tables.models))?;
        let effort_rows = engine.match_records(QueryPlan::all(tables.model_efforts))?;
        let thresholds_rows = engine.match_records(QueryPlan::all(tables.thresholds))?;
        let send_server_rows = engine.match_records(QueryPlan::all(tables.send_servers))?;
        let investigation_rows = engine.match_records(QueryPlan::all(tables.investigation))?;
        let default_minutes_rows = engine.match_records(QueryPlan::all(tables.default_minutes))?;
        let request_policy_rows = engine.match_records(QueryPlan::all(tables.request_policy))?;
        let harness_flags_rows = engine.match_records(QueryPlan::all(tables.harness_flags))?;
        let heartbeat_rows = engine.match_records(QueryPlan::all(tables.heartbeat))?;
        let protected_address_rows =
            engine.match_records(QueryPlan::all(tables.protected_addresses))?;
        let harness_hook_rows = engine.match_records(QueryPlan::all(tables.harness_hook))?;
        let turn_retention_rows = engine.match_records(QueryPlan::all(tables.turn_retention))?;
        let wait_rows = engine.match_records(QueryPlan::all(tables.waits))?;
        let ancestry_rows = engine.match_records(QueryPlan::all(tables.ancestry))?;
        let readiness_rows = engine.match_records(QueryPlan::all(tables.readiness))?;
        let task_reminder_rows = engine.match_records(QueryPlan::all(tables.task_reminder))?;
        let codex_endpoint_rows =
            engine.match_records(QueryPlan::all(tables.codex_endpoint_settings))?;
        let faculty_rows = engine.match_records(QueryPlan::all(tables.faculties))?;
        let faculty_settings_rows =
            engine.match_records(QueryPlan::all(tables.faculty_settings))?;
        let handover = handover_rows
            .records()
            .first()
            .cloned()
            .unwrap_or_else(<handover_configuration::StoredHandoverConfiguration as handover_configuration::DefaultsToUnconfigured>::unconfigured);
        let metaflow_rows = engine.match_records(QueryPlan::all(tables.metaflows))?;
        if effort_rows.database_marker() != marker
            || models_rows.database_marker() != marker
            || metaflow_rows.database_marker() != marker
            || thresholds_rows.database_marker() != marker
            || send_server_rows.database_marker() != marker
            || investigation_rows.database_marker() != marker
            || default_minutes_rows.database_marker() != marker
            || request_policy_rows.database_marker() != marker
            || harness_flags_rows.database_marker() != marker
            || heartbeat_rows.database_marker() != marker
            || protected_address_rows.database_marker() != marker
            || harness_hook_rows.database_marker() != marker
            || turn_retention_rows.database_marker() != marker
            || wait_rows.database_marker() != marker
            || ancestry_rows.database_marker() != marker
            || readiness_rows.database_marker() != marker
            || task_reminder_rows.database_marker() != marker
            || codex_endpoint_rows.database_marker() != marker
            || faculty_rows.database_marker() != marker
            || faculty_settings_rows.database_marker() != marker
            || policy_rows.database_marker() != marker
            || hook_event_rows.database_marker() != marker
            || engine.current_database_marker()? != marker
        {
            return Err(StoreError::ConfigurationReadViewChanged);
        }
        let Some(nexus) = nexus else {
            return Ok(None);
        };
        let mut models = models_rows
            .records()
            .iter()
            .map(|stored| stored.configure_model.clone())
            .collect::<Vec<_>>();
        models.sort_by_key(|model| FlowStore::model_record_key(&model.model));
        let mut thresholds = thresholds_rows
            .records()
            .iter()
            .map(|stored| stored.configure_threshold.clone())
            .collect::<Vec<_>>();
        thresholds.sort_by(|left, right| left.model_name.cmp(&right.model_name));
        let investigation = match investigation_rows.records() {
            [] => None,
            [stored] => Some(stored.address.clone()),
            _ => return Err(StoreError::StateInvariant),
        };
        // A Memory no EndedTurnRetention was declared in holds the seed.
        let ended_turn_retention = match turn_retention_rows.records() {
            [] => meta_signal_flow::TurnRetentionBound(SEEDED_ENDED_TURN_RETENTION),
            [stored] if stored.turn_retention_bound.0 >= 0 => stored.turn_retention_bound,
            _ => return Err(StoreError::StateInvariant),
        };
        // An opened Memory holds each wait, the ancestry limit and the
        // readiness line window, seeded or declared; one missing or doubled is
        // a fault.
        let mut waits = wait_rows
            .records()
            .iter()
            .map(|stored| stored.step_wait.clone())
            .collect::<Vec<_>>();
        if waits.iter().any(|wait| wait.duration.0 < 0)
            || <meta_signal_flow::WaitName as NamesWaitRow>::EVERY
                .iter()
                .any(|name| waits.iter().filter(|wait| &wait.wait_name == name).count() != 1)
            || waits.len() != <meta_signal_flow::WaitName as NamesWaitRow>::EVERY.len()
        {
            return Err(StoreError::StateInvariant);
        }
        waits.sort_by_key(|wait| {
            <meta_signal_flow::WaitName as NamesWaitRow>::EVERY
                .iter()
                .position(|name| name == &wait.wait_name)
        });
        let ancestry_limit = match ancestry_rows.records() {
            [stored] if stored.ancestor_bound.0 >= 0 => stored.ancestor_bound,
            _ => return Err(StoreError::StateInvariant),
        };
        let readiness_lines = match readiness_rows.records() {
            [stored] if stored.line_bound.0 >= 0 => stored.line_bound,
            _ => return Err(StoreError::StateInvariant),
        };
        // The text a Task's reminder is written from: any text is accepted as
        // written, so only a missing or doubled row is a fault.
        let task_reminder_text = match task_reminder_rows.records() {
            [stored] => stored.task_reminder_text.clone(),
            _ => return Err(StoreError::StateInvariant),
        };
        let harness_hook = match harness_hook_rows.records() {
            [] => meta_signal_flow::HarnessHookConfiguration::Unconfigured,
            [stored] => meta_signal_flow::HarnessHookConfiguration::Configured(stored.path.clone()),
            _ => return Err(StoreError::StateInvariant),
        };
        // A Memory no DefaultMinutes was declared in holds the seed.
        let default_minutes = match default_minutes_rows.records() {
            [] => SEEDED_DEFAULT_MINUTES,
            [stored] => stored.minutes.0,
            _ => return Err(StoreError::StateInvariant),
        };
        let (request_id_draws, announcement_tries) = match request_policy_rows.records() {
            [] => (SEEDED_REQUEST_ID_DRAWS, SEEDED_ANNOUNCEMENT_TRIES),
            [stored] if stored.draw_bound.0 >= 1 && stored.try_bound.0 >= 1 => {
                (stored.draw_bound.0, stored.try_bound.0)
            }
            _ => return Err(StoreError::StateInvariant),
        };
        let heartbeat = match heartbeat_rows.records() {
            [] => None,
            [stored] => Some(stored.heartbeat_config.clone()),
            _ => return Err(StoreError::StateInvariant),
        };
        let mut send_servers = send_server_rows
            .records()
            .iter()
            .map(|stored| stored.configure_send_server.clone())
            .collect::<Vec<_>>();
        send_servers.sort_by(|left, right| {
            left.codex_app_server_binary
                .cmp(&right.codex_app_server_binary)
        });
        let mut metaflows = metaflow_rows
            .records()
            .iter()
            .map(|stored| stored.configure_metaflow.clone())
            .collect::<Vec<_>>();
        metaflows.sort_by_key(|metaflow| FlowStore::address_record_key(&metaflow.address));
        let mut configured_harness_flags = harness_flags_rows
            .records()
            .iter()
            .map(|stored| stored.configure_harness_flags.clone())
            .collect::<Vec<_>>();
        configured_harness_flags
            .sort_by_key(|configured| FlowStore::address_record_key(&configured.address));
        let mut protected_addresses = protected_address_rows
            .records()
            .iter()
            .map(|stored| stored.address.clone())
            .collect::<Vec<_>>();
        protected_addresses.sort_by_key(FlowStore::address_record_key);
        let mut context_warning_policies = policy_rows
            .records()
            .iter()
            .map(ProjectsWarningPolicy::policy)
            .collect::<Vec<_>>();
        context_warning_policies.sort_by(|left, right| left.model_name.cmp(&right.model_name));
        let harness_hook_events = match hook_event_rows.records() {
            [] => Vec::new(),
            [row] => row.0.clone(),
            _ => return Err(StoreError::StateInvariant),
        };
        let mut model_efforts = effort_rows
            .records()
            .iter()
            .map(|row| row.model_effort.clone())
            .collect::<Vec<_>>();
        model_efforts.sort_by_key(|entry| FlowStore::model_record_key(&entry.model));
        let endpoint_settings = codex_endpoint_rows.records();
        let codex_endpoints =
            endpoint_settings.endpoint_records(&RuntimeConfiguration::from(&nexus));
        let codex_endpoint_selections: Vec<_> = faculty_rows
            .records()
            .iter()
            .filter_map(|row| endpoint_settings.faculty_preference(&row.entry))
            .collect();
        let legacy_default = match faculty_settings_rows.records() {
            [] => None,
            [row] => row.default_codex_server.clone(),
            _ => return Err(StoreError::StateInvariant),
        };
        let default_codex_endpoint = endpoint_settings.default_preference(legacy_default);
        Ok(Some(ConfiguredFamilies {
            nexus,
            models,
            model_efforts,
            thresholds,
            send_servers,
            investigation,
            metaflows,
            default_minutes,
            configured_harness_flags,
            heartbeat,
            protected_addresses,
            harness_hook,
            context_warning_policies,
            harness_hook_events,
            handover_policies: handover.handover_policies_configuration,
            handover_archive: handover.handover_archive_configuration,
            handover_count: handover.handover_count_configuration,
            publication_deadline: handover.duration,
            successor_recovery_text: handover.successor_recovery_text,
            request_id_draws: meta_signal_flow::DrawBound(request_id_draws),
            announcement_tries: meta_signal_flow::TryBound(announcement_tries),
            ended_turn_retention,
            waits,
            ancestry_limit,
            readiness_lines,
            task_reminder_text,
            codex_endpoints,
            codex_endpoint_selections,
            default_codex_endpoint,
        }))
    }

    /// Replace one configuration family's committed rows with the declared
    /// rows in one atomic commit: a declared row absent from the store is
    /// asserted, a changed one mutated, a stored row the declaration leaves
    /// out retracted. A declaration naming one key twice is refused before
    /// any write; one equal to the committed rows writes nothing.
    fn replace_configuration_family<T>(
        engine: &WritingEngine,
        table: TableReference<T>,
        declared: Vec<T>,
    ) -> Result<ConfigurationCommit, StoreError>
    where
        T: sema_engine::EngineStoredRecord + PartialEq + Clone + Send + Sync + 'static,
        <T as rkyv::Archive>::Archived: rkyv::Deserialize<T, rkyv::api::high::HighDeserializer<rkyv::rancor::Error>>
            + for<'validation> rkyv::bytecheck::CheckBytes<
                rkyv::rancor::Strategy<
                    rkyv::validation::Validator<
                        rkyv::validation::archive::ArchiveValidator<'validation>,
                        rkyv::validation::shared::SharedValidator,
                    >,
                    rkyv::rancor::Error,
                >,
            >,
    {
        let declared_keys = declared
            .iter()
            .map(EngineRecord::record_key)
            .collect::<Vec<_>>();
        if declared_keys
            .iter()
            .enumerate()
            .any(|(index, key)| declared_keys[..index].contains(key))
        {
            return Err(StoreError::DuplicateConfigurationEntry);
        }
        let committed = engine
            .match_records(QueryPlan::all(table))?
            .records()
            .to_vec();
        let mut commit = engine.begin_atomic_commit();
        let mut changed = false;
        for stored in &committed {
            if !declared_keys.contains(&stored.record_key()) {
                commit = commit.retract(table, stored.record_key());
                changed = true;
            }
        }
        for row in declared {
            match committed
                .iter()
                .find(|stored| stored.record_key() == row.record_key())
            {
                Some(stored) if stored == &row => {}
                Some(_) => {
                    commit = commit.mutate(table, row);
                    changed = true;
                }
                None => {
                    commit = commit.assert(table, row);
                    changed = true;
                }
            }
        }
        if !changed {
            return Ok(ConfigurationCommit::Unchanged);
        }
        engine.commit_atomic(commit)?;
        Ok(ConfigurationCommit::Written)
    }

    /// One declaration added or replaced alone, keyed by its record key, in
    /// one atomic commit; the rest of its family is kept. One equal to the
    /// committed row writes nothing.
    fn declare_configuration_entry<T>(
        engine: &WritingEngine,
        table: TableReference<T>,
        declared: T,
    ) -> Result<ConfigurationCommit, StoreError>
    where
        T: sema_engine::EngineStoredRecord + PartialEq + Clone + Send + Sync + 'static,
        <T as rkyv::Archive>::Archived: rkyv::Deserialize<T, rkyv::api::high::HighDeserializer<rkyv::rancor::Error>>
            + for<'validation> rkyv::bytecheck::CheckBytes<
                rkyv::rancor::Strategy<
                    rkyv::validation::Validator<
                        rkyv::validation::archive::ArchiveValidator<'validation>,
                        rkyv::validation::shared::SharedValidator,
                    >,
                    rkyv::rancor::Error,
                >,
            >,
    {
        let committed = engine
            .match_records(QueryPlan::key(table, declared.record_key()))?
            .records()
            .to_vec();
        let commit = match committed.as_slice() {
            [] => engine.begin_atomic_commit().assert(table, declared),
            [stored] if stored == &declared => return Ok(ConfigurationCommit::Unchanged),
            [_] => engine.begin_atomic_commit().mutate(table, declared),
            _ => return Err(StoreError::StateInvariant),
        };
        engine.commit_atomic(commit)?;
        Ok(ConfigurationCommit::Written)
    }

    /// One declaration taken away by its key; none held under it writes
    /// nothing.
    fn remove_configuration_entry<T>(
        engine: &WritingEngine,
        table: TableReference<T>,
        key: RecordKey,
    ) -> Result<ConfigurationCommit, StoreError>
    where
        T: sema_engine::EngineStoredRecord + PartialEq + Clone + Send + Sync + 'static,
        <T as rkyv::Archive>::Archived: rkyv::Deserialize<T, rkyv::api::high::HighDeserializer<rkyv::rancor::Error>>
            + for<'validation> rkyv::bytecheck::CheckBytes<
                rkyv::rancor::Strategy<
                    rkyv::validation::Validator<
                        rkyv::validation::archive::ArchiveValidator<'validation>,
                        rkyv::validation::shared::SharedValidator,
                    >,
                    rkyv::rancor::Error,
                >,
            >,
    {
        let committed = engine
            .match_records(QueryPlan::key(table, key.clone()))?
            .records()
            .len();
        if committed == 0 {
            return Ok(ConfigurationCommit::Unchanged);
        }
        engine.commit_atomic(engine.begin_atomic_commit().retract(table, key))?;
        Ok(ConfigurationCommit::Written)
    }

    /// The declared Nexus with its harness profiles changed by `change`,
    /// committed as the Nexus family; refused NexusUnconfigured while no
    /// Nexus is declared.
    fn edit_harness_profiles(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        change: impl FnOnce(&mut Vec<flow_ethos::HarnessProfile>),
    ) -> Result<ConfigurationCommit, StoreError> {
        let rows = engine
            .match_records(QueryPlan::all(tables.nexus))?
            .records()
            .to_vec();
        let [
            StoredMetaNexusConfiguration {
                configure_nexus: nexus,
            },
        ] = rows.as_slice()
        else {
            return Err(StoreError::NexusUnconfigured);
        };
        let mut nexus = nexus.clone();
        change(&mut nexus.harness_profiles.0);
        FlowStore::replace_configuration_family(
            engine,
            tables.nexus,
            vec![StoredMetaNexusConfiguration {
                configure_nexus: nexus,
            }],
        )
    }

    /// One declaration taken away from its family, by its key.
    fn remove_meta_entry(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        removal: meta_signal_flow::Removal,
    ) -> Result<ConfigurationCommit, StoreError> {
        match removal {
            meta_signal_flow::Removal::ContextWarning(model) => Self::remove_configuration_entry(
                engine,
                tables.context_warnings.policies,
                RecordKey::new(model.0),
            ),
            meta_signal_flow::Removal::Permaflow(faculty) => {
                use faculties::ConfiguresNamedPermaflows;
                FlowStore::remove_named_permaflow(engine, tables, faculty)
            }
            meta_signal_flow::Removal::PermaflowAtAddress(address) => {
                FlowStore::remove_configuration_entry(
                    engine,
                    tables.metaflows,
                    RecordKey::new(FlowStore::address_record_key(&address)),
                )
            }
            meta_signal_flow::Removal::Harness(name) => {
                use harness_features::ConfiguresHarnessFeatures;
                FlowStore::remove_harness_features(engine, tables, name)
            }
            meta_signal_flow::Removal::Refresh(model_name) => {
                FlowStore::remove_configuration_entry(
                    engine,
                    tables.thresholds,
                    RecordKey::new(model_name.0),
                )
            }
            meta_signal_flow::Removal::HarnessProfile(harness_kind) => {
                FlowStore::edit_harness_profiles(engine, tables, |profiles| {
                    profiles.retain(|profile| profile.harness_kind != harness_kind)
                })
            }
            meta_signal_flow::Removal::CodexEndpoint(key) => {
                StoredCodexEndpointSetting::check_endpoint_key(&key)?;
                FlowStore::declare_configuration_entry(
                    engine,
                    tables.codex_endpoint_settings,
                    StoredCodexEndpointSetting::Endpoint(key, None),
                )
            }
            meta_signal_flow::Removal::Domain(domain) => {
                use faculties::RemovesRegisteredDomain;
                FlowStore::remove_registered_domain(engine, tables, domain)
            }
        }
    }

    /// The harness a permaflow at `address` runs on, derived as a launch
    /// derives it: the native model the Models family names for its Model,
    /// on Codex when one of the declared Nexus's Codex endpoints lists it,
    /// on Claude otherwise. None while no native model is configured for
    /// the Model or no Nexus is declared.
    fn configured_harness(
        engine: &Engine,
        tables: &MetaConfigurationTables,
        model: &Model,
    ) -> Result<Option<HarnessKind>, StoreError> {
        use crate::codex::{BuildsCodexEndpoints, CodexEndpoints};
        use crate::generated::starter::DerivesHarness as _;
        let nexus = engine
            .match_records(QueryPlan::all(tables.nexus))?
            .records()
            .first()
            .map(|stored| stored.configure_nexus.clone());
        let native = engine
            .match_records(QueryPlan::key(
                tables.models,
                RecordKey::new(FlowStore::model_record_key(model)),
            ))?
            .records()
            .first()
            .map(|stored| stored.configure_model.native.0.clone());
        let (Some(nexus), Some(native)) = (nexus, native) else {
            return Ok(None);
        };
        let runtime = RuntimeConfiguration::from(&nexus);
        let settings = engine.match_records(QueryPlan::all(tables.codex_endpoint_settings))?;
        let endpoints = CodexEndpoints::from_records(
            settings.records().endpoint_records(&runtime),
            std::path::PathBuf::from(&runtime.source_root.0),
        );
        Ok(Some(endpoints.harness_for(native.as_str())))
    }

    /// A permaflow's leave-outs are each a feature of the harness its Model
    /// runs on; the first that is not is refused UnknownFeature. While that
    /// harness is not known they are left to the launch to check.
    fn check_leave_outs(
        engine: &Engine,
        tables: &MetaConfigurationTables,
        model: &Model,
        leave_outs: &[LeaveOut],
    ) -> Result<(), StoreError> {
        use harness_features::ChecksLeaveOutsAgainstHarness;
        let Some(harness) = FlowStore::configured_harness(engine, tables, model)? else {
            return Ok(());
        };
        match FlowStore::undeclared_leave_out(engine, tables, &harness, leave_outs)? {
            Some(unknown) => Err(StoreError::UnknownFeature(unknown)),
            None => Ok(()),
        }
    }

    /// One value of one permaflow changed alone: the permaflow is read by
    /// its Address, the one change applied, and the whole written back by
    /// the single-entry commit Permaflow takes, so nothing else in the store
    /// changes. A value the permaflow already holds, an element added that
    /// it holds, or an element removed that it does not, writes nothing. A
    /// module added is resolved by `modules` first, a leave-out added
    /// checked against the permaflow's harness. The read and the write are
    /// one turn of the meta socket, which serves one dispatch at a time.
    fn amend_permaflow(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        amendment: meta_signal_flow::AmendAtAddress_Data,
        model: &Model,
        modules: &dyn crate::context::ResolvesModule,
    ) -> Result<ConfigurationCommit, StoreError> {
        use crate::composition::NamesVersionedModule;
        use crate::context::ModuleStanding;
        use meta_signal_flow::{Change, Element};
        let address = amendment.address;
        let stored = engine
            .match_records(QueryPlan::key(
                tables.metaflows,
                RecordKey::new(FlowStore::address_record_key(&address)),
            ))?
            .records()
            .to_vec();
        let mut metaflow = match stored.as_slice() {
            [] => return Err(StoreError::UnknownPermaflow(address)),
            [stored] => stored.configure_metaflow.clone(),
            _ => return Err(StoreError::StateInvariant),
        };
        let committed = metaflow.clone();
        // A module is held when it names a versioned identity Curriculum
        // resolves.
        let resolved = |identity: &signal_flow::ModuleIdentity| -> Result<(), StoreError> {
            if !identity.0.as_str().is_versioned_module_identity() {
                return Err(StoreError::UnknownModule(identity.clone()));
            }
            match modules.resolve_module(identity) {
                ModuleStanding::Held => Ok(()),
                ModuleStanding::Unknown => Err(StoreError::UnknownModule(identity.clone())),
                ModuleStanding::Unreachable => Err(StoreError::CurriculumUnavailable),
            }
        };
        match amendment.change {
            Change::Model(_) | Change::Name(_) => return Err(StoreError::StateInvariant),
            Change::Workspace(root_option) => metaflow.root_option = root_option,
            Change::Purpose(purpose) => metaflow.purpose = purpose,
            Change::Kind(flow_kind) => metaflow.flow_kind = flow_kind,
            Change::Continuity(continuity) => metaflow.continuity = continuity,
            Change::RefreshMode(refresh_mode) => metaflow.refresh_mode = refresh_mode,
            Change::Effort(effort) => {
                effort.check_model(model)?;
                metaflow.effort = effort;
            }
            Change::Add(Element::SystemModule(identity)) => {
                if !metaflow.system_modules.0.contains(&identity) {
                    resolved(&identity)?;
                    metaflow.system_modules.0.push(identity);
                }
            }
            Change::Add(Element::PromptModule(identity)) => {
                if !metaflow.prompt_modules.0.contains(&identity) {
                    resolved(&identity)?;
                    metaflow.prompt_modules.0.push(identity);
                }
            }
            Change::Add(Element::LeaveOut(leave_out)) => {
                if !metaflow.leave_outs.0.contains(&leave_out) {
                    FlowStore::check_leave_outs(
                        engine,
                        tables,
                        model,
                        std::slice::from_ref(&leave_out),
                    )?;
                    metaflow.leave_outs.0.push(leave_out);
                }
            }
            Change::Remove(Element::SystemModule(identity)) => {
                metaflow.system_modules.0.retain(|held| held != &identity)
            }
            Change::Remove(Element::PromptModule(identity)) => {
                metaflow.prompt_modules.0.retain(|held| held != &identity)
            }
            Change::Remove(Element::LeaveOut(leave_out)) => {
                metaflow.leave_outs.0.retain(|held| held != &leave_out)
            }
        }
        if metaflow == committed {
            return Ok(ConfigurationCommit::Unchanged);
        }
        FlowStore::declare_configuration_entry(
            engine,
            tables.metaflows,
            metaflow_declaration::StoredMetaMetaflowConfiguration {
                configure_metaflow: metaflow,
            },
        )
    }

    /// One declared configuration family replaces the committed family
    /// whole, or one declaration (Permaflow, Harness, Refresh) is added or
    /// replaced alone, or one value of one permaflow is changed (Amend). A
    /// Nexus whose Codex endpoints share a model, and a permaflow naming a
    /// leave-out of another harness than its Model runs on, are refused
    /// before any write.
    fn configure_meta_change(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        change: ConfigurationChange,
        modules: &dyn crate::context::ResolvesModule,
    ) -> Result<ConfigurationCommit, StoreError> {
        use crate::launching::NamesTopic;
        // Every Address a declaration names has a camelCase topic, checked
        // before anything is written.
        let addresses: Vec<&Address> = match &change {
            ConfigurationChange::Metaflows(entries) => {
                entries.iter().map(|entry| &entry.address).collect()
            }
            ConfigurationChange::HarnessFlags(entries) => {
                entries.iter().map(|entry| &entry.address).collect()
            }
            ConfigurationChange::Investigation(address) => vec![address],
            ConfigurationChange::Heartbeat(Some(config)) => {
                config.heartbeat_recipients.0.iter().collect()
            }
            ConfigurationChange::ProtectedAddresses(addresses) => addresses.iter().collect(),
            ConfigurationChange::PermaflowAtAddress(entry) => vec![&entry.address],
            ConfigurationChange::AmendAtAddress(amendment) => vec![&amendment.address],
            _ => Vec::new(),
        };
        if let Some(refused) = addresses
            .into_iter()
            .find(|address| !address.topic.0.as_str().is_camel_case_topic())
        {
            return Err(StoreError::TopicRefused(refused.topic.clone().0));
        }
        // The names a Configure declares are checked whole before anything
        // is written.
        {
            use faculties::{ChecksDeclaredNames, NamesFacultyChange};
            if let Some(declarations) = change.declarations() {
                FlowStore::check_declared_names(engine, tables, declarations)?;
            }
        }
        match change {
            // The faculty directory's own Configures.
            faculty @ (ConfigurationChange::Rename(_)
            | ConfigurationChange::NextModel(_)
            | ConfigurationChange::NextCodexServer(_)
            | ConfigurationChange::DefaultCodexServer(_)
            | ConfigurationChange::NextCodexEndpoint(_)
            | ConfigurationChange::DefaultCodexEndpoint(_)
            | ConfigurationChange::Roles(_)
            | ConfigurationChange::Domains(_)) => {
                use faculties::ConfiguresFaculties;
                FlowStore::configure_faculty(engine, tables, faculty)
            }
            ConfigurationChange::ConsumeResetEndpoint(key) => {
                if let Some(key) = &key {
                    StoredCodexEndpointSetting::check_endpoint_key(key)?;
                }
                FlowStore::declare_configuration_entry(
                    engine,
                    tables.codex_reset_endpoint,
                    StoredCodexResetEndpoint { key },
                )
            }
            ConfigurationChange::CodexEndpoint(record) => {
                StoredCodexEndpointSetting::check_endpoint_key(&record.codex_endpoint_key)?;
                FlowStore::declare_configuration_entry(
                    engine,
                    tables.codex_endpoint_settings,
                    StoredCodexEndpointSetting::Endpoint(
                        record.codex_endpoint_key,
                        Some(record.codex_endpoint),
                    ),
                )
            }
            ConfigurationChange::Harness(harness) => {
                use harness_features::ConfiguresHarnessFeatures;
                FlowStore::configure_harness_features(engine, tables, harness)
            }
            ConfigurationChange::PlainSendPriority(priority) => {
                use plain_send_priority::ConfiguresPlainSendPriority;
                FlowStore::configure_plain_send_priority(engine, tables, priority)
            }
            ConfigurationChange::ContextWarningPolicy(policy) => {
                Self::configure_policy(engine, &tables.context_warnings, policy)
            }
            ConfigurationChange::HarnessHookEvents(events) => {
                Self::configure_hooks(engine, &tables.context_warnings, events)
            }
            ConfigurationChange::SuccessorRecoveryText(text) => {
                let old = engine
                    .match_records(QueryPlan::all(tables.handover))?
                    .records()
                    .first()
                    .cloned()
                    .ok_or(StoreError::StateInvariant)?;
                FlowStore::replace_configuration_family(
                    engine,
                    tables.handover,
                    vec![handover_configuration::StoredHandoverConfiguration {
                        successor_recovery_text: text,
                        ..old
                    }],
                )
            }
            ConfigurationChange::HandoverPolicies(policies) => {
                if policies
                    .iter()
                    .any(|p| !(0..=100).contains(&p.warning_share_left.0))
                {
                    return Err(StoreError::HandoverConfigurationRefused(
                        meta_signal_flow::HandoverConfigurationRefusal::InvalidWarningShareLeft,
                    ));
                }
                if policies
                    .iter()
                    .any(|p| p.every_minutes <= meta_signal_flow::EveryMinutes(0))
                {
                    return Err(StoreError::HandoverConfigurationRefused(
                        meta_signal_flow::HandoverConfigurationRefusal::InvalidEveryMinutes,
                    ));
                }
                if policies
                    .iter()
                    .enumerate()
                    .any(|(i, p)| policies[..i].iter().any(|q| q.model_name == p.model_name))
                {
                    return Err(StoreError::HandoverConfigurationRefused(
                        meta_signal_flow::HandoverConfigurationRefusal::DuplicatePolicy,
                    ));
                }
                let old = engine
                    .match_records(QueryPlan::all(tables.handover))?
                    .records()
                    .first()
                    .cloned()
                    .unwrap_or_else(<handover_configuration::StoredHandoverConfiguration as handover_configuration::DefaultsToUnconfigured>::unconfigured);
                FlowStore::replace_configuration_family(
                    engine,
                    tables.handover,
                    vec![handover_configuration::StoredHandoverConfiguration {
                        handover_policies_configuration:
                            meta_signal_flow::HandoverPoliciesConfiguration::Configured(policies),
                        handover_archive_configuration: old.handover_archive_configuration,
                        handover_count_configuration: old.handover_count_configuration,
                        duration: old.duration,
                        successor_recovery_text: old.successor_recovery_text,
                    }],
                )
            }
            ConfigurationChange::HandoverArchive(path) => {
                let old = engine
                    .match_records(QueryPlan::all(tables.handover))?
                    .records()
                    .first()
                    .cloned()
                    .unwrap_or_else(<handover_configuration::StoredHandoverConfiguration as handover_configuration::DefaultsToUnconfigured>::unconfigured);
                FlowStore::replace_configuration_family(
                    engine,
                    tables.handover,
                    vec![handover_configuration::StoredHandoverConfiguration {
                        handover_policies_configuration: old.handover_policies_configuration,
                        handover_archive_configuration:
                            meta_signal_flow::HandoverArchiveConfiguration::Configured(path),
                        handover_count_configuration: old.handover_count_configuration,
                        duration: old.duration,
                        successor_recovery_text: old.successor_recovery_text,
                    }],
                )
            }
            ConfigurationChange::HandoverCount(count) => {
                if count < 0 {
                    return Err(StoreError::HandoverConfigurationRefused(
                        meta_signal_flow::HandoverConfigurationRefusal::NegativeHandoverCount,
                    ));
                }
                let old = engine
                    .match_records(QueryPlan::all(tables.handover))?
                    .records()
                    .first()
                    .cloned()
                    .unwrap_or_else(<handover_configuration::StoredHandoverConfiguration as handover_configuration::DefaultsToUnconfigured>::unconfigured);
                FlowStore::replace_configuration_family(
                    engine,
                    tables.handover,
                    vec![handover_configuration::StoredHandoverConfiguration {
                        handover_policies_configuration: old.handover_policies_configuration,
                        handover_archive_configuration: old.handover_archive_configuration,
                        handover_count_configuration:
                            meta_signal_flow::HandoverCountConfiguration::Configured(count),
                        duration: old.duration,
                        successor_recovery_text: old.successor_recovery_text,
                    }],
                )
            }
            ConfigurationChange::PublicationDeadline(duration) => {
                if duration <= meta_signal_flow::Duration(0) {
                    return Err(StoreError::HandoverConfigurationRefused(
                        meta_signal_flow::HandoverConfigurationRefusal::InvalidPublicationDeadline,
                    ));
                }
                let old = engine
                    .match_records(QueryPlan::all(tables.handover))?
                    .records()
                    .first()
                    .cloned()
                    .unwrap_or_else(<handover_configuration::StoredHandoverConfiguration as handover_configuration::DefaultsToUnconfigured>::unconfigured);
                FlowStore::replace_configuration_family(
                    engine,
                    tables.handover,
                    vec![handover_configuration::StoredHandoverConfiguration {
                        handover_policies_configuration: old.handover_policies_configuration,
                        handover_archive_configuration: old.handover_archive_configuration,
                        handover_count_configuration: old.handover_count_configuration,
                        duration,
                        successor_recovery_text: old.successor_recovery_text,
                    }],
                )
            }
            ConfigurationChange::Nexus(nexus) => {
                use crate::herdr::DeclaresHerdr;
                if crate::herdr::NamedHerdr::from_nexus(&nexus).is_none() {
                    return Err(StoreError::HerdrPlacementRefused);
                }
                FlowStore::replace_configuration_family(
                    engine,
                    tables.nexus,
                    vec![StoredMetaNexusConfiguration {
                        configure_nexus: nexus,
                    }],
                )
            }
            ConfigurationChange::ModelEffort(model_effort) => {
                model_effort.effort.check_model(&model_effort.model)?;
                FlowStore::declare_configuration_entry(
                    engine,
                    tables.model_efforts,
                    StoredModelEffort { model_effort },
                )
            }
            ConfigurationChange::Models(models) => {
                if models.iter().enumerate().any(|(index, model)| {
                    models[..index].iter().any(|seen| seen.model == model.model)
                }) {
                    return Err(StoreError::DuplicateConfigurationEntry);
                }
                FlowStore::replace_configuration_family(
                    engine,
                    tables.models,
                    models
                        .into_iter()
                        .map(|model| StoredMetaModelConfiguration {
                            configure_model: model,
                        })
                        .collect(),
                )
            }
            ConfigurationChange::ModelWithEfforts(range) =>
                <FlowStore as effort_configuration::ConfiguresModelEffortChoices>::set_model_with_efforts(engine, tables, range),
            ConfigurationChange::Thresholds(thresholds) => FlowStore::replace_configuration_family(
                engine,
                tables.thresholds,
                thresholds
                    .into_iter()
                    .map(|threshold| StoredMetaThresholdConfiguration {
                        configure_threshold: threshold,
                    })
                    .collect(),
            ),
            ConfigurationChange::PermaflowAtAddress(metaflow) => {
                metaflow.effort.check_model(&metaflow.address.model)?;
                FlowStore::check_leave_outs(
                    engine,
                    tables,
                    &metaflow.address.model,
                    &metaflow.leave_outs.0,
                )?;
                FlowStore::declare_configuration_entry(
                    engine,
                    tables.metaflows,
                    metaflow_declaration::StoredMetaMetaflowConfiguration {
                        configure_metaflow: metaflow,
                    },
                )
            }
            ConfigurationChange::Permaflow(definition) => {
                use faculties::ConfiguresNamedPermaflows;
                FlowStore::replace_named_permaflow(engine, tables, definition)
            }
            ConfigurationChange::Amend(amendment) => {
                use faculties::ConfiguresNamedPermaflows;
                FlowStore::amend_named_permaflow(engine, tables, amendment, modules)
            }
            ConfigurationChange::AmendAtAddress(amendment) => {
                let model = amendment.address.model.clone();
                FlowStore::amend_permaflow(engine, tables, amendment, &model, modules)
            }
            ConfigurationChange::Refresh(threshold) => FlowStore::declare_configuration_entry(
                engine,
                tables.thresholds,
                StoredMetaThresholdConfiguration {
                    configure_threshold: threshold,
                },
            ),
            ConfigurationChange::HarnessProfile(declared) => {
                FlowStore::edit_harness_profiles(engine, tables, |profiles| {
                    match profiles
                        .iter_mut()
                        .find(|profile| profile.harness_kind == declared.harness_kind)
                    {
                        Some(profile) => *profile = declared,
                        None => profiles.push(declared),
                    }
                })
            }
            ConfigurationChange::Metaflows(metaflows) => {
                for metaflow in &metaflows {
                    metaflow.effort.check_model(&metaflow.address.model)?;
                    FlowStore::check_leave_outs(
                        engine,
                        tables,
                        &metaflow.address.model,
                        &metaflow.leave_outs.0,
                    )?;
                }
                FlowStore::replace_configuration_family(
                    engine,
                    tables.metaflows,
                    metaflows
                        .into_iter()
                        .map(
                            |metaflow| metaflow_declaration::StoredMetaMetaflowConfiguration {
                                configure_metaflow: metaflow,
                            },
                        )
                        .collect(),
                )
            }
            ConfigurationChange::HarnessFlags(configured) => {
                FlowStore::replace_configuration_family(
                    engine,
                    tables.harness_flags,
                    configured
                        .into_iter()
                        .map(|configured| StoredMetaHarnessFlagsConfiguration {
                            configure_harness_flags: configured,
                        })
                        .collect(),
                )
            }
            ConfigurationChange::SendServers(send_servers) => {
                FlowStore::replace_configuration_family(
                    engine,
                    tables.send_servers,
                    send_servers
                        .into_iter()
                        .map(
                            |send_server| send_server::StoredMetaSendServerConfiguration {
                                configure_send_server: send_server,
                            },
                        )
                        .collect(),
                )
            }
            ConfigurationChange::Investigation(investigation) => {
                FlowStore::replace_configuration_family(
                    engine,
                    tables.investigation,
                    vec![StoredMetaInvestigationConfiguration {
                        address: investigation,
                    }],
                )
            }
            ConfigurationChange::HarnessHook(harness_hook) => {
                FlowStore::replace_configuration_family(
                    engine,
                    tables.harness_hook,
                    vec![StoredMetaHarnessHookConfiguration { path: harness_hook }],
                )
            }
            ConfigurationChange::EndedTurnRetention(bound) => {
                if bound < meta_signal_flow::TurnRetentionBound(0) {
                    return Err(StoreError::EndedTurnRetentionRefused);
                }
                FlowStore::replace_configuration_family(
                    engine,
                    tables.turn_retention,
                    vec![StoredMetaTurnRetentionConfiguration {
                        turn_retention_bound: bound,
                    }],
                )
            }
            ConfigurationChange::Wait(step_wait) => {
                if step_wait.duration.0 < 0 {
                    return Err(StoreError::WaitRefused(step_wait.wait_name));
                }
                FlowStore::declare_configuration_entry(
                    engine,
                    tables.waits,
                    StoredMetaWaitConfiguration { step_wait },
                )
            }
            ConfigurationChange::ReadinessLines(bound) => {
                if bound < meta_signal_flow::LineBound(0) {
                    return Err(StoreError::ReadinessLinesRefused);
                }
                FlowStore::replace_configuration_family(
                    engine,
                    tables.readiness,
                    vec![StoredMetaReadinessConfiguration { line_bound: bound }],
                )
            }
            ConfigurationChange::TaskReminderText(text) => FlowStore::replace_configuration_family(
                engine,
                tables.task_reminder,
                vec![StoredMetaTaskReminderConfiguration {
                    task_reminder_text: text,
                }],
            ),
            ConfigurationChange::AncestryLimit(bound) => {
                if bound < meta_signal_flow::AncestorBound(0) {
                    return Err(StoreError::AncestryLimitRefused);
                }
                FlowStore::replace_configuration_family(
                    engine,
                    tables.ancestry,
                    vec![StoredMetaAncestryConfiguration {
                        ancestor_bound: bound,
                    }],
                )
            }
            // The default Minutes meets the rule a Task's Minutes meets at
            // admission, from now, before anything is written.
            ConfigurationChange::DefaultMinutes(default_minutes) => {
                use crate::reminding::CountsUnixSeconds;
                use crate::store::reminder::RulesMinutes;
                default_minutes
                    .0
                    .ruled_interval(std::time::SystemTime::now().seconds_since_epoch())
                    .map_err(StoreError::MinutesRefused)?;
                FlowStore::replace_configuration_family(
                    engine,
                    tables.default_minutes,
                    vec![StoredMetaDefaultMinutesConfiguration {
                        minutes: default_minutes,
                    }],
                )
            }
            ConfigurationChange::Heartbeat(heartbeat) => {
                if let Some(configured) = heartbeat.as_ref() {
                    if configured.heartbeat_period_seconds
                        <= meta_signal_flow::HeartbeatPeriodSeconds(0)
                    {
                        return Err(StoreError::InvalidHeartbeatPeriod);
                    }
                    if configured.heartbeat_recipients.0.iter().enumerate().any(
                        |(index, address)| {
                            configured.heartbeat_recipients.0[..index].contains(address)
                        },
                    ) {
                        return Err(StoreError::DuplicateConfigurationEntry);
                    }
                }
                FlowStore::replace_configuration_family(
                    engine,
                    tables.heartbeat,
                    heartbeat
                        .into_iter()
                        .map(|heartbeat| StoredMetaHeartbeatConfiguration {
                            heartbeat_config: heartbeat,
                        })
                        .collect(),
                )
            }
            ConfigurationChange::ProtectedAddresses(addresses) => {
                FlowStore::replace_configuration_family(
                    engine,
                    tables.protected_addresses,
                    addresses
                        .into_iter()
                        .map(|address| StoredMetaProtectedAddressConfiguration { address })
                        .collect(),
                )
            }
            // A store opened for configuration only holds no counters; the
            // running store declares them (`counters::ConfiguresCounters`).
            ConfigurationChange::Counters(_) => {
                Err(StoreError::CountersRefused(CountersRefusal::NotRunning))
            }
            ConfigurationChange::RequestIdDraws(value) => {
                if value < meta_signal_flow::DrawBound(1) {
                    return Err(StoreError::RequestIdDrawsRefused);
                }
                let sibling = engine.match_records(QueryPlan::all(tables.request_policy))?;
                let announcement_tries = match sibling.records() {
                    [] => SEEDED_ANNOUNCEMENT_TRIES,
                    [stored] if stored.try_bound >= meta_signal_flow::TryBound(1) => {
                        stored.try_bound.0
                    }
                    _ => return Err(StoreError::StateInvariant),
                };
                FlowStore::replace_configuration_family(
                    engine,
                    tables.request_policy,
                    vec![StoredMetaRequestPolicyConfiguration {
                        draw_bound: value,
                        try_bound: meta_signal_flow::TryBound(announcement_tries),
                    }],
                )
            }
            ConfigurationChange::AnnouncementTries(value) => {
                if value < meta_signal_flow::TryBound(1) {
                    return Err(StoreError::AnnouncementTriesRefused);
                }
                let sibling = engine.match_records(QueryPlan::all(tables.request_policy))?;
                let request_id_draws = match sibling.records() {
                    [] => SEEDED_REQUEST_ID_DRAWS,
                    [stored] if stored.draw_bound >= meta_signal_flow::DrawBound(1) => {
                        stored.draw_bound.0
                    }
                    _ => return Err(StoreError::StateInvariant),
                };
                FlowStore::replace_configuration_family(
                    engine,
                    tables.request_policy,
                    vec![StoredMetaRequestPolicyConfiguration {
                        draw_bound: meta_signal_flow::DrawBound(request_id_draws),
                        try_bound: value,
                    }],
                )
            }
        }
    }

    fn recorded_flow_node(flow: FlowRecord, route: Option<FlowHerdrRouteRecord>) -> FlowNode {
        FlowNode {
            flow_id: flow.flow_id,
            session_id: flow
                .session_id_option
                .unwrap_or_else(|| signal_flow::SessionId(String::new())),
            harness_kind: flow.harness_kind,
            endpoint_selection: flow.endpoint_selection,
            herdr_route_selection: route
                .map(|record| HerdrRouteSelection::Available(record.herdr_route))
                .unwrap_or(HerdrRouteSelection::Unavailable),
            origin: flow.origin,
            flow_lifecycle: flow.flow_lifecycle,
        }
    }
}

impl ReadsFlowMemory for FlowStore {}

#[cfg(test)]
mod tests {
    use super::current_seat::RecordsCurrentSeats;
    use super::delivery_record_key::KeysDeliveryRecord;
    use super::{ReadsCreatedLaunchPane, RecordsCreatedLaunchPane};
    use crate::store::logical_delivery::{RecordsLogicalDeliveries, SimplifiedReplyBinding};
    use crate::store::metaflow::{SeedsMetaflow, SleepsMetaflows};

    use std::fs;
    use std::os::unix::fs::MetadataExt;

    #[test]
    fn down_authority_survives_reopen_and_only_the_exact_start_reads_frozen_crystals() {
        use super::down::{DownPhase, RecordsDown};
        let fixture = StoreFixture::new();
        let store = fixture.store();
        let address = signal_flow::Address {
            aspect: signal_flow::Aspect::Mind,
            topic: flow_ethos::Topic("downFixture".into()),
            model: signal_flow::Model::Sol,
        };
        let request = signal_flow::LaunchRequestId("afterDown".into());
        let rival = signal_flow::LaunchRequestId("rival".into());
        assert!(
            store
                .begin_take_down(&address, None, None, String::new())
                .unwrap()
        );
        assert!(
            !store
                .authorize_down_start(&address, &request, None)
                .unwrap()
        );
        assert!(store.finish_take_down(&address, None).unwrap());
        assert!(
            store
                .authorize_down_start(&address, &request, None)
                .unwrap()
        );
        drop(store);

        let store = fixture.store();
        assert_eq!(
            store.down(&address).unwrap().unwrap().phase,
            DownPhase::Starting(request.clone())
        );
        assert_eq!(
            store.down_start_crystals(&address, &request).unwrap(),
            Some(String::new())
        );
        assert_eq!(store.down_start_crystals(&address, &rival).unwrap(), None);
        assert!(!store.release_down_start(&address, &rival).unwrap());
        assert!(store.release_down_start(&address, &request).unwrap());
        assert_eq!(
            store.down(&address).unwrap().unwrap().phase,
            DownPhase::Down
        );
        assert_eq!(store.down_start_crystals(&address, &request).unwrap(), None);
    }

    #[test]
    fn take_down_keeps_in_flight_work_then_atomically_ends_its_exact_seat_and_queue() {
        use super::down::{DownPhase, RecordsDown};
        use super::logical_delivery::RecordsQueueWrites;
        use super::{ReadsFlowStore, WritesFlowStore};
        use crate::generated::overriding::RemembersOverrides;
        use flow_ethos::Metaflow;
        use signal_flow::StartRejection;
        use signal_flow::{Address, Aspect, DeliveryState, Message, Model, Request, SentBy};
        let fixture = StoreFixture::new();
        let store = fixture.store();
        let address = Address {
            aspect: Aspect::Mind,
            topic: flow_ethos::Topic("downFixture".into()),
            model: Model::Sol,
        };
        let mut node = pane_node("abc123", "w1:p3");
        node.flow_lifecycle = FlowLifecycle::Active;
        let flow_id = node.flow_id.clone();
        store.register_flow(node).unwrap();
        store.seed_metaflow(Metaflow {
            address: address.clone(),
            state: flow_ethos::State::Awake(flow_id.clone()),
            past: flow_ethos::Past(Vec::new()),
            queue: flow_ethos::Queue(Vec::new()),
        });
        let signal_flow::PrivateSendResponse::SendAccepted(accepted) = store
            .accept_logical_delivery(
                &address,
                SentBy::Flow,
                flow_ethos::Delivery::Queue,
                Message::Soft(Request::Notice("queued, not yet submitted".into())),
                None,
            )
            .unwrap()
        else {
            panic!("fixture request must be accepted")
        };
        let queue = store.metaflow(&address).unwrap().unwrap().queue.0;
        assert!(
            store
                .begin_queue_write(&address, &flow_id.0, &queue)
                .unwrap()
        );
        assert!(
            !store
                .begin_take_down(&address, Some("wrong"), None, "wrong".into())
                .unwrap()
        );
        assert!(
            store
                .begin_take_down(&address, Some(&flow_id.0), None, "the crystals".into())
                .unwrap()
        );
        assert!(
            store
                .begin_take_down(&address, Some(&flow_id.0), None, "not the crystals".into())
                .unwrap()
        );
        assert!(!store.finish_take_down(&address, Some(&flow_id.0)).unwrap());
        assert_eq!(
            store.down(&address).unwrap().unwrap().phase,
            DownPhase::TakingDown
        );
        assert_eq!(store.metaflow(&address).unwrap().unwrap().queue.0, queue);
        assert_eq!(
            store.flow(&flow_id.0).unwrap().unwrap().flow_lifecycle,
            FlowLifecycle::Active
        );

        assert!(
            store
                .finish_queue_write(&address, &flow_id.0, &queue, None)
                .unwrap()
        );
        use crate::test_faults::{InjectsCrashes, RefusedWrite};
        store.faults.refuse_next(RefusedWrite::FlowEnded);
        assert!(store.finish_take_down(&address, Some(&flow_id.0)).is_err());
        assert_eq!(
            store.down(&address).unwrap().unwrap().phase,
            DownPhase::TakingDown
        );
        assert_eq!(store.metaflow(&address).unwrap().unwrap().queue.0, queue);
        assert_eq!(
            store
                .logical_delivery_snapshot(&accepted.delivery_id)
                .unwrap()
                .unwrap()
                .delivery_state,
            DeliveryState::Queued
        );
        assert!(store.finish_take_down(&address, Some(&flow_id.0)).unwrap());
        assert_eq!(
            store.down(&address).unwrap().unwrap().crystals,
            "the crystals"
        );
        assert_eq!(
            store.flow(&flow_id.0).unwrap().unwrap().flow_lifecycle,
            FlowLifecycle::Stopped
        );
        let snapshot = store
            .logical_delivery_snapshot(&accepted.delivery_id)
            .unwrap()
            .unwrap();
        assert_eq!(
            snapshot.delivery_state,
            DeliveryState::Failed(signal_flow::Refusal::Asleep)
        );
        assert!(
            store
                .metaflow(&address)
                .unwrap()
                .unwrap()
                .queue
                .0
                .is_empty()
        );
        assert!(store.transitions().unwrap().iter().any(|flow| {
            flow.flow_id == flow_id
                && flow
                    .transition_vector
                    .last()
                    .is_some_and(|transition| transition.state == meta_signal_flow::State::Down)
        }));
        assert_eq!(
            store.confirm_start(&flow_id.0).unwrap(),
            Output::StartRejected(StartRejection::StartRequired)
        );
    }

    #[test]
    fn heartbeat_admission_atomically_advances_and_survives_reopen() {
        use super::{StoredHeartbeatStanding, TracksHeartbeat};
        use crate::heartbeat::DeliveryPurpose;
        use flow_ethos::Metaflow;
        use signal_flow::{Address, Aspect, Message, Model, Request, SentBy};
        let fixture = StoreFixture::new();
        let store = fixture.store();
        let recipient = Address {
            aspect: Aspect::Field,
            topic: flow_ethos::Topic("heartbeatTest".into()),
            model: Model::Sol,
        };
        store.seed_metaflow(Metaflow {
            address: recipient.clone(),
            state: flow_ethos::State::Asleep,
            past: flow_ethos::Past(Vec::new()),
            queue: flow_ethos::Queue(Vec::new()),
        });
        store
            .replace_heartbeat_standings(vec![StoredHeartbeatStanding {
                address: recipient.clone(),
                baseline_awake: crate::generated::memory::BaselineAwake(1),
                baseline_working: crate::generated::memory::BaselineWorking(None),
                baseline_working_complete: crate::generated::memory::BaselineWorkingComplete(false),
                baseline_sent: crate::generated::memory::BaselineSent(2),
                baseline_queue: crate::generated::memory::BaselineQueue(3),
                latest_awake: crate::generated::memory::LatestAwake(4),
                latest_working: crate::generated::memory::LatestWorking(Some(5)),
                latest_working_complete: crate::generated::memory::LatestWorkingComplete(true),
                latest_sent: crate::generated::memory::LatestSent(6),
                latest_queue: crate::generated::memory::LatestQueue(7),
                delivery_id_option: None,
            }])
            .expect("standing persists");
        let signal_flow::PrivateSendResponse::SendAccepted(ordinary) = store
            .accept_logical_delivery(
                &recipient,
                SentBy::Flow,
                flow_ethos::Delivery::Wake,
                Message::Soft(Request::Notice("ordinary".into())),
                None,
            )
            .expect("ordinary admission commits")
        else {
            panic!("ordinary accepted")
        };
        let signal_flow::PrivateSendResponse::SendAccepted(accepted) = store
            .accept_logical_delivery_for(
                &recipient,
                SentBy::Flow,
                flow_ethos::Delivery::Wake,
                Message::Soft(Request::Notice("heartbeat".into())),
                None,
                DeliveryPurpose::Heartbeat,
            )
            .expect("heartbeat admission commits")
        else {
            panic!("heartbeat accepted")
        };
        let standing = store.heartbeat_standings().unwrap().pop().unwrap();
        assert_eq!(
            standing.baseline_awake,
            crate::generated::memory::BaselineAwake(4)
        );
        assert_eq!(
            standing.baseline_working,
            crate::generated::memory::BaselineWorking(Some(5))
        );
        assert_eq!(
            standing.baseline_sent,
            crate::generated::memory::BaselineSent(6)
        );
        assert_eq!(
            standing.baseline_queue,
            crate::generated::memory::BaselineQueue(7)
        );
        assert_eq!(standing.delivery_id_option, Some(accepted.delivery_id));
        assert!(store.delivery_purposes().unwrap().iter().any(|row| {
            row.delivery_id == accepted.delivery_id
                && row.delivery_purpose == DeliveryPurpose::Heartbeat
        }));
        assert!(store.delivery_purposes().unwrap().iter().any(|row| {
            row.delivery_id == ordinary.delivery_id
                && row.delivery_purpose == DeliveryPurpose::Ordinary
        }));
        drop(store);
        let reopened = fixture.store();
        let standing = reopened.heartbeat_standings().unwrap().pop().unwrap();
        assert_eq!(standing.delivery_id_option, Some(accepted.delivery_id));
    }

    #[test]
    fn simplified_reply_requires_consumed_input_and_queues_once_to_its_sender() {
        use flow_ethos::Metaflow;
        use signal_flow::{
            Address, Aspect, DeliveryState, Message, Model, NativeReceipt, Request, SentBy,
        };
        let fixture = StoreFixture::new();
        let store = fixture.store();
        let source = Address {
            aspect: Aspect::Mind,
            topic: flow_ethos::Topic("judgment".into()),
            model: Model::Sol,
        };
        let recipient = Address {
            aspect: Aspect::Psyche,
            topic: flow_ethos::Topic("core".into()),
            model: Model::Opus,
        };
        for address in [&source, &recipient] {
            store.seed_metaflow(Metaflow {
                address: address.clone(),
                state: flow_ethos::State::Asleep,
                past: flow_ethos::Past(Vec::new()),
                queue: flow_ethos::Queue(Vec::new()),
            });
        }
        let signal_flow::PrivateSendResponse::SendAccepted(input) = store
            .accept_logical_delivery(
                &source,
                SentBy::Sender(recipient.clone()),
                flow_ethos::Delivery::Wake,
                Message::Soft(Request::Order("judge this".into())),
                None,
            )
            .unwrap()
        else {
            panic!("input accepted")
        };
        assert_eq!(
            store
                .deliver_simplified_reply(
                    "simplified",
                    &input.delivery_id,
                    "claude-session",
                    "prompt-1",
                    "unsolicited startup Stop"
                )
                .unwrap(),
            None,
            "an unsolicited Stop has no waking request to answer"
        );
        assert_eq!(
            store
                .deliver_simplified_reply(
                    "regular-flow",
                    &input.delivery_id,
                    "claude-session",
                    "prompt-1",
                    "ordinary final message"
                )
                .unwrap(),
            None,
            "regular flows do not acquire a simplified reply binding"
        );
        store
            .bind_simplified_reply(SimplifiedReplyBinding {
                flow_id: flow_ethos::FlowId("simplified".into()),
                input_delivery_id: crate::generated::memory::InputDeliveryId(input.delivery_id),
                source: crate::generated::memory::Source(source.clone()),
                recipient: crate::generated::memory::Recipient(recipient.clone()),
                completed: crate::generated::memory::Completed(false),
            })
            .unwrap();
        assert_eq!(
            store
                .deliver_simplified_reply(
                    "simplified",
                    &input.delivery_id,
                    "claude-session",
                    "prompt-1",
                    "answer"
                )
                .unwrap(),
            None,
            "a Stop before the native input receipt cannot send an unrelated answer"
        );
        store
            .transition_logical_delivery(
                &input.delivery_id,
                DeliveryState::Delivered(NativeReceipt {
                    harness_kind: flow_ethos::HarnessKind::Claude,
                    native_session_id: signal_flow::NativeSessionId("claude-session".into()),
                    native_prompt_id: signal_flow::NativePromptId("prompt-1".into()),
                }),
            )
            .unwrap();
        assert_eq!(
            store
                .deliver_simplified_reply(
                    "simplified",
                    &input.delivery_id,
                    "claude-session",
                    "prompt-1",
                    "answer"
                )
                .unwrap(),
            Some(
                crate::store::logical_delivery::SimplifiedReplyDestination::Queued(
                    recipient.clone()
                )
            )
        );
        assert_eq!(
            store
                .deliver_simplified_reply(
                    "simplified",
                    &input.delivery_id,
                    "claude-session",
                    "prompt-1",
                    "answer"
                )
                .unwrap(),
            None,
            "a repeated Stop must not duplicate its Result"
        );
        let queued = store.metaflow(&recipient).unwrap().unwrap().queue;
        assert_eq!(queued.0.len(), 1);
        assert_eq!(queued.0[0].sent_by, SentBy::Sender(source));
        assert_eq!(
            queued.0[0].message,
            Message::Soft(Request::Result(flow_ethos::ResultPayload::Historical(
                "answer".into()
            )))
        );
        assert_eq!(queued.0[0].delivery, flow_ethos::Delivery::Wake);

        // A completed judgment may subsequently be woken by another sender;
        // its next result must follow that new logical input, not the prior
        // sender retained in the old binding.
        let second_sender = Address {
            aspect: Aspect::Field,
            topic: flow_ethos::Topic("review".into()),
            model: Model::Sol,
        };
        store.seed_metaflow(Metaflow {
            address: second_sender.clone(),
            state: flow_ethos::State::Asleep,
            past: flow_ethos::Past(Vec::new()),
            queue: flow_ethos::Queue(Vec::new()),
        });
        let signal_flow::PrivateSendResponse::SendAccepted(second_input) = store
            .accept_logical_delivery(
                &second_sender,
                SentBy::Sender(recipient.clone()),
                flow_ethos::Delivery::Wake,
                Message::Soft(Request::Question("second judgment".into())),
                None,
            )
            .unwrap()
        else {
            panic!("second input accepted")
        };
        store
            .bind_simplified_reply(SimplifiedReplyBinding {
                flow_id: flow_ethos::FlowId("simplified".into()),
                input_delivery_id: crate::generated::memory::InputDeliveryId(
                    second_input.delivery_id,
                ),
                source: crate::generated::memory::Source(second_sender.clone()),
                recipient: crate::generated::memory::Recipient(recipient.clone()),
                completed: crate::generated::memory::Completed(false),
            })
            .unwrap();
        store
            .transition_logical_delivery(
                &second_input.delivery_id,
                DeliveryState::Delivered(NativeReceipt {
                    harness_kind: flow_ethos::HarnessKind::Claude,
                    native_session_id: signal_flow::NativeSessionId("claude-session".into()),
                    native_prompt_id: signal_flow::NativePromptId("prompt-2".into()),
                }),
            )
            .unwrap();
        assert_eq!(
            store
                .deliver_simplified_reply(
                    "simplified",
                    &second_input.delivery_id,
                    "claude-session",
                    "prompt-2",
                    "second answer"
                )
                .unwrap(),
            Some(
                crate::store::logical_delivery::SimplifiedReplyDestination::Queued(
                    recipient.clone()
                )
            )
        );
        assert_eq!(
            store
                .deliver_simplified_reply(
                    "simplified",
                    &second_input.delivery_id,
                    "claude-session",
                    "prompt-2",
                    "second answer"
                )
                .unwrap(),
            None,
            "duplicate Stop for the next input also queues exactly once"
        );
        let queued = store.metaflow(&recipient).unwrap().unwrap().queue;
        assert_eq!(queued.0.len(), 2);
        assert_eq!(queued.0[1].sent_by, SentBy::Sender(second_sender));
        assert_eq!(
            queued.0[1].message,
            Message::Soft(Request::Result(flow_ethos::ResultPayload::Historical(
                "second answer".into()
            )))
        );
    }

    #[test]
    fn core_presentation_is_queued_as_is_once_and_its_sender_is_sent_nothing() {
        use flow_ethos::Metaflow;
        use signal_flow::{
            Address, Aspect, DeliveryState, Message, Model, NativeReceipt, Request, SentBy,
        };
        let fixture = StoreFixture::new();
        let store = fixture.store();
        let source = Address {
            aspect: Aspect::Psyche,
            topic: flow_ethos::Topic("core".into()),
            model: Model::Fable,
        };
        let sender = Address {
            aspect: Aspect::Psyche,
            topic: flow_ethos::Topic("core".into()),
            model: Model::Opus,
        };
        let book = Address {
            aspect: Aspect::Psyche,
            topic: flow_ethos::Topic("book".into()),
            model: Model::Sonnet,
        };
        for address in [&source, &sender, &book] {
            store.seed_metaflow(Metaflow {
                address: address.clone(),
                state: flow_ethos::State::Asleep,
                past: flow_ethos::Past(Vec::new()),
                queue: flow_ethos::Queue(Vec::new()),
            });
        }
        let signal_flow::PrivateSendResponse::SendAccepted(input) = store
            .accept_logical_delivery(
                &source,
                SentBy::Sender(sender.clone()),
                flow_ethos::Delivery::Wake,
                Message::Soft(Request::Question("review this book source".into())),
                None,
            )
            .unwrap()
        else {
            panic!("core Secondary may wake core Primary")
        };
        store
            .bind_simplified_reply(SimplifiedReplyBinding {
                flow_id: flow_ethos::FlowId("simplified-core-primary".into()),
                input_delivery_id: crate::generated::memory::InputDeliveryId(input.delivery_id),
                source: crate::generated::memory::Source(source.clone()),
                recipient: crate::generated::memory::Recipient(sender.clone()),
                completed: crate::generated::memory::Completed(false),
            })
            .unwrap();
        store
            .transition_logical_delivery(
                &input.delivery_id,
                DeliveryState::Delivered(NativeReceipt {
                    harness_kind: flow_ethos::HarnessKind::Claude,
                    native_session_id: signal_flow::NativeSessionId("claude-core-primary".into()),
                    native_prompt_id: signal_flow::NativePromptId("prompt-core".into()),
                }),
            )
            .unwrap();
        assert_eq!(
            store
                .deliver_simplified_reply(
                    "simplified-core-primary",
                    &input.delivery_id,
                    "claude-core-primary",
                    "prompt-core",
                    "verbatim presentation body",
                )
                .unwrap(),
            Some(crate::store::logical_delivery::SimplifiedReplyDestination::Queued(book.clone()))
        );
        assert_eq!(
            store
                .deliver_simplified_reply(
                    "simplified-core-primary",
                    &input.delivery_id,
                    "claude-core-primary",
                    "prompt-core",
                    "verbatim presentation body",
                )
                .unwrap(),
            None,
            "replayed Stop cannot create another book order"
        );
        let book_queue = store.metaflow(&book).unwrap().unwrap().queue;
        assert_eq!(book_queue.0.len(), 1);
        assert_eq!(book_queue.0[0].sent_by, SentBy::Sender(source.clone()));
        assert_eq!(
            book_queue.0[0].message,
            Message::Soft(Request::Order("verbatim presentation body".into()))
        );
        assert!(
            store.metaflow(&sender).unwrap().unwrap().queue.0.is_empty(),
            "the core Secondary is sent no publication notice"
        );
    }
    #[test]
    fn no_pane_release_requires_affirmative_custody_and_exact_replacement_outcome() {
        use super::down::ChecksDownCustody;
        use super::launch_no_pane::{KeepsLaunchNoPane, NoPaneEvidence};
        use super::{LaunchOutcome, RecordsLaunchOutcome, RecordsReplacement, Replacement};
        use signal_flow::{
            NativeLaunchFailure, NativeLaunchRefusal, NativeLaunchStage, ReplaceRejection,
            StartRejection,
        };

        for positive in [true, false] {
            let fixture = StoreFixture::new();
            let mut launch = fixture.composed_launch("workspace-open-refusal", &"1".repeat(64));
            let request = launch.launch_profile.launch_request_id.clone();
            let predecessor = "7d51aa";
            launch.launch_profile.flow_id_option = Some(flow_ethos::FlowId(predecessor.into()));
            let refusal = StartRejection::NativeLaunchRefused(NativeLaunchRefusal {
                native_launch_stage: NativeLaunchStage::Open,
                native_launch_failure: NativeLaunchFailure::AdapterRefused,
            });
            let outcome =
                LaunchOutcome::ReplaceRejected(ReplaceRejection::LaunchRefused(refusal.clone()));
            let store = fixture.store();
            store
                .record_replacement(Replacement {
                    launch_request_id: request.clone(),
                    predecessor: crate::generated::memory::Predecessor(predecessor.into()),
                })
                .unwrap();
            assert!(matches!(
                store
                    .reserve_launch_attempt(&launch, fixture.origin())
                    .unwrap(),
                LaunchAttemptReservation::Reserved(_)
            ));
            assert!(
                store
                    .record_native_launch_intent(NativeLaunchIntent {
                        launch_request_id: request.clone(),
                        prompt_sha256: launch.first_prompt_payload.prompt_sha256.clone(),
                        harness_kind: launch.harness_kind.clone(),
                        model_name: launch.launch_profile.model_name.clone(),
                        effort: launch.launch_profile.effort.clone(),
                        system_prompt_sha256: launch.system_prompt.system_prompt_sha256.clone(),
                        prompt_sha256_vector: vec![
                            launch.first_prompt_payload.prompt_sha256.clone()
                        ],
                    })
                    .unwrap()
            );
            assert_eq!(store.recorded_launch_pane(&request.0).unwrap(), None);
            if positive {
                store
                    .begin_launch_no_pane(
                        &request,
                        NoPaneEvidence::WorkspaceProcessUnstarted,
                        refusal.clone(),
                    )
                    .unwrap();
                assert!(
                    store
                        .record_launch_outcome(
                            &request.0,
                            LaunchOutcome::StartRejected(refusal.clone()),
                        )
                        .is_err(),
                    "a Start refusal cannot settle the planned Replace"
                );
            }
            assert!(!store.released_start_custody(&request).unwrap());
            drop(store);

            let store = fixture.store();
            assert_eq!(store.recorded_launch_pane(&request.0).unwrap(), None);
            assert_eq!(store.launch_no_pane(&request).unwrap().is_some(), positive);
            assert!(!store.released_start_custody(&request).unwrap());
            store
                .record_launch_outcome(&request.0, outcome.clone())
                .unwrap();
            assert_eq!(store.released_start_custody(&request).unwrap(), positive);
            assert_eq!(store.completed_launch_no_pane(&request).unwrap(), positive);
            assert_eq!(store.launch_outcome(&request.0).unwrap(), Some(outcome));
        }
    }

    #[test]
    fn native_absence_releases_only_the_exact_refusal_with_both_proofs() {
        use super::down::ChecksDownCustody;
        use super::native_absence::{KeepsNativeAbsence, NativeAbsence};
        use super::opened_thread::RecordsOpenedThreads;
        use super::{LaunchOutcome, RecordsLaunchOutcome};
        use signal_flow::{
            NativeLaunchFailure, NativeLaunchRefusal, NativeLaunchStage, StartRejection,
        };

        for known in [true, false] {
            let fixture = StoreFixture::new();
            let launch = fixture.composed_launch("definite-native-absence", &"1".repeat(64));
            let store = fixture.store();
            let request = launch.launch_profile.launch_request_id.clone();
            let pane = fixture.pane(&request.0);
            let refusal = StartRejection::NativeLaunchRefused(NativeLaunchRefusal {
                native_launch_stage: NativeLaunchStage::CodexThread,
                native_launch_failure: NativeLaunchFailure::AdapterRefused,
            });
            assert!(matches!(
                store
                    .reserve_launch_attempt(&launch, fixture.origin())
                    .unwrap(),
                LaunchAttemptReservation::Reserved(_)
            ));
            assert!(
                store
                    .record_native_launch_intent(NativeLaunchIntent {
                        launch_request_id: request.clone(),
                        prompt_sha256: launch.first_prompt_payload.prompt_sha256.clone(),
                        harness_kind: HarnessKind::Codex,
                        model_name: launch.launch_profile.model_name.clone(),
                        effort: launch.launch_profile.effort.clone(),
                        system_prompt_sha256: launch.system_prompt.system_prompt_sha256.clone(),
                        prompt_sha256_vector: vec![
                            launch.first_prompt_payload.prompt_sha256.clone()
                        ],
                    })
                    .unwrap()
            );
            assert!(store.record_created_launch_pane(pane.clone()).unwrap());
            assert_eq!(
                store.request_harness_start(&request.0).unwrap(),
                Some(pane.clone())
            );
            assert!(!store.released_start_custody(&request).unwrap());
            if known {
                let proof = store
                    .begin_native_absence(
                        &request,
                        NativeAbsence::CodexThreadNotOpened,
                        refusal.clone(),
                    )
                    .unwrap();
                assert_eq!(proof.pane, pane);
                assert!(!proof.pane_done);
                assert!(
                    store.finish_native_absence_pane(&request).is_err(),
                    "recording native absence cannot prove pane teardown"
                );
                assert!(
                    store
                        .record_launch_outcome(
                            &request.0,
                            LaunchOutcome::StartRejected(StartRejection::StartRequired),
                        )
                        .is_err(),
                    "a competing refusal must not overwrite the exact result"
                );
            }
            let outcome = LaunchOutcome::StartRejected(refusal.clone());
            let settle = store.record_launch_outcome(&request.0, outcome.clone());
            if known {
                assert!(
                    settle.is_err(),
                    "the exact planned refusal cannot settle before pane proof"
                );
                assert_eq!(store.launch_outcome(&request.0).unwrap(), None);
            } else {
                settle.unwrap();
            }
            assert!(!store.released_start_custody(&request).unwrap());
            assert!(store.orphan_launch_pane(&request.0).unwrap());
            drop(store);

            let store = fixture.store();
            assert_eq!(store.opened_thread(&request.0).unwrap(), None);
            assert!(!store.released_start_custody(&request).unwrap());
            let completed = store.finish_native_absence_pane(&request).unwrap();
            if known {
                let completed = completed.expect("record survived reopen");
                assert_eq!(completed.pane, pane);
                assert_eq!(completed.rejection, refusal);
                assert!(completed.pane_done);
                assert_eq!(
                    store.finish_native_absence_pane(&request).unwrap(),
                    Some(completed),
                );
                assert!(!store.released_start_custody(&request).unwrap());
                store.record_launch_outcome(&request.0, outcome).unwrap();
                assert!(store.released_start_custody(&request).unwrap());
            } else {
                assert_eq!(completed, None);
                assert!(!store.released_start_custody(&request).unwrap());
            }
        }
    }

    #[test]
    fn created_pane_survives_reopen_and_a_second_failed_binding_is_orphaned() {
        let fixture = StoreFixture::new();
        let launch = fixture.composed_launch(
            "created-pane",
            "1111111111111111111111111111111111111111111111111111111111111111",
        );
        let store = fixture.store();
        store
            .reserve_launch_attempt(&launch, fixture.origin())
            .expect("launch reservation");
        assert!(
            store
                .record_native_launch_intent(NativeLaunchIntent {
                    launch_request_id: signal_flow::LaunchRequestId("created-pane".into()),
                    prompt_sha256: launch.first_prompt_payload.prompt_sha256.clone(),
                    harness_kind: HarnessKind::Codex,
                    model_name: launch.launch_profile.model_name.clone(),
                    effort: launch.launch_profile.effort.clone(),
                    system_prompt_sha256: launch.system_prompt.system_prompt_sha256.clone(),
                    prompt_sha256_vector: launch
                        .first_prompt_payload
                        .prompt_part_vector
                        .iter()
                        .map(|part| part.prompt_sha256.clone())
                        .collect(),
                })
                .expect("intent persists")
        );
        let pane = fixture.pane("created-pane");
        assert!(
            store
                .record_created_launch_pane(pane.clone())
                .expect("pane persists")
        );
        assert!(
            !store
                .record_created_launch_pane(pane.clone())
                .expect("pane cannot be replaced")
        );
        assert_eq!(
            store
                .request_harness_start("created-pane")
                .expect("start reservation"),
            Some(pane.clone())
        );
        assert_eq!(
            store
                .request_harness_start("created-pane")
                .expect("second start reservation"),
            None
        );
        drop(store);
        let reopened = fixture.store();
        assert_eq!(
            reopened
                .recoverable_launch_pane("created-pane")
                .expect("recoverable pane"),
            Some(pane)
        );
        assert!(
            reopened
                .orphan_launch_pane("created-pane")
                .expect("orphan persists")
        );
        assert_eq!(
            reopened
                .recoverable_launch_pane("created-pane")
                .expect("orphan is not retried"),
            None
        );
    }

    use super::{
        AppliesFlowQuery, ConfigurationOnlyStore, ConfiguresFlowStore, ConfirmsStartedFlow,
        DerivesNativeOwnerProof, FlowStore, ManagesMetaflowState, NativeOwnerEnvironment,
        NativeOwnerProof, NativeOwnerState, OpensFlowStore, ReadsFlowRoles, ReadsLaunchAttempt,
        RecordsNativeLaunchBinding, RecordsNativeLaunchIntent, RecordsPendingThread,
        RecordsPromptDeliveryIntent, RecordsPromptDeliveryResult,
        RecordsRegistrationAcknowledgement, RegistersExistingFlow, RegistersFlowIdentity,
        ReservesLaunchAttempt, ReservesPendingStart, SetsNativeOwnerEnvironmentForTests,
    };

    #[test]
    fn native_owner_death_requires_same_host_boot_and_pid_start_evidence() {
        let process_id = std::process::id();
        let metadata = fs::metadata(format!("/proc/{process_id}")).expect("current process");
        let stat = fs::read_to_string(format!("/proc/{process_id}/stat")).expect("process stat");
        let (_, fields) = stat.rsplit_once(") ").expect("stat comm boundary");
        let start_token = fields
            .split_whitespace()
            .nth(19)
            .expect("process start token")
            .to_owned();
        let environment = NativeOwnerEnvironment {
            host_id: "test-host".into(),
            boot_id: "test-boot".into(),
        };
        let proof = NativeOwnerProof {
            process_id: meta_signal_flow::ProcessId(i64::from(process_id)),
            process_user_id: meta_signal_flow::ProcessUserId(i64::from(metadata.uid())),
            process_start_token: meta_signal_flow::ProcessStartToken(start_token.clone()),
            host_id: crate::generated::memory::HostId(environment.host_id.clone()),
            boot_id: crate::generated::memory::BootId(environment.boot_id.clone()),
            harness_kind: HarnessKind::Codex,
            native_session_id: signal_flow::NativeSessionId("native-session".into()),
        };
        assert_eq!(
            proof.current_process_state(Some(&environment)),
            NativeOwnerState::Live
        );
        assert_eq!(proof.current_process_state(None), NativeOwnerState::Unknown);
        let mut reused = proof.clone();
        reused.process_start_token =
            meta_signal_flow::ProcessStartToken("not-the-recorded-start".into());
        assert_eq!(
            reused.current_process_state(Some(&environment)),
            NativeOwnerState::Dead
        );
        let mut another_boot = proof.clone();
        another_boot.boot_id = crate::generated::memory::BootId("another-boot".into());
        assert_eq!(
            another_boot.current_process_state(Some(&environment)),
            NativeOwnerState::Unknown
        );
        let mut another_host = proof;
        another_host.host_id = crate::generated::memory::HostId("another-host".into());
        assert_eq!(
            another_host.current_process_state(Some(&environment)),
            NativeOwnerState::Unknown
        );
        // An unavailable process observation is not evidence of death.
        let mut unavailable = another_host;
        unavailable.host_id = crate::generated::memory::HostId(environment.host_id.clone());
        unavailable.boot_id = crate::generated::memory::BootId(environment.boot_id.clone());
        unavailable.process_id = meta_signal_flow::ProcessId(-1);
        assert_eq!(
            unavailable.current_process_state(Some(&environment)),
            NativeOwnerState::Unknown
        );
    }

    #[test]
    fn a_zombie_owner_is_dead_to_the_store_and_to_the_native_owner_proof() {
        use std::process::{Command, Stdio};

        let mut child = Command::new("cat")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .expect("child spawns");
        let pid = child.id();
        let stat_path = format!("/proc/{pid}/stat");
        let stat = fs::read_to_string(&stat_path).expect("child stat");
        let start_token = stat
            .rsplit_once(") ")
            .expect("stat comm boundary")
            .1
            .split_whitespace()
            .nth(19)
            .expect("process start token")
            .to_owned();
        let environment = NativeOwnerEnvironment {
            host_id: "test-host".into(),
            boot_id: "test-boot".into(),
        };
        let proof = NativeOwnerProof {
            process_id: meta_signal_flow::ProcessId(i64::from(pid)),
            process_user_id: meta_signal_flow::ProcessUserId(i64::from(
                fs::metadata(format!("/proc/{pid}"))
                    .expect("child root")
                    .uid(),
            )),
            process_start_token: meta_signal_flow::ProcessStartToken(start_token.clone()),
            host_id: crate::generated::memory::HostId(environment.host_id.clone()),
            boot_id: crate::generated::memory::BootId(environment.boot_id.clone()),
            harness_kind: HarnessKind::Codex,
            native_session_id: signal_flow::NativeSessionId("native-session".into()),
        };
        let process = signal_flow::Process {
            pid: flow_ethos::generated::library::Pid(i64::from(pid)),
            started: flow_ethos::generated::library::Started(
                start_token.parse().expect("numeric start"),
            ),
        };
        assert!(FlowStore::process_is_live(&process));
        assert_eq!(
            proof.current_process_state(Some(&environment)),
            NativeOwnerState::Live
        );
        // The child exits and is not reaped: a zombie, state Z.
        drop(child.stdin.take());
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while !fs::read_to_string(&stat_path).is_ok_and(|stat| stat.contains(") Z")) {
            assert!(std::time::Instant::now() < deadline, "child never exited");
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(!FlowStore::process_is_live(&process));
        assert_eq!(
            proof.current_process_state(Some(&environment)),
            NativeOwnerState::Dead
        );
        child.wait().expect("child is reaped");
    }

    #[test]
    fn adoption_replaces_only_an_exactly_observed_exited_process_owner() {
        use std::process::{Command, Stdio};

        let fixture = StoreFixture::new();
        fixture.configured();
        let mut store = <FlowStore as OpensFlowStore>::open_configured(&fixture.path())
            .expect("configured store opens");
        store.set_native_owner_environment_for_tests(NativeOwnerEnvironment {
            host_id: "isolated-test-host".into(),
            boot_id: "isolated-test-boot".into(),
        });
        store
            .configure_change(meta_signal_flow::ConfigurationChange::Models(vec![
                meta_signal_flow::ConfigureModel {
                    model: Model::Sol,
                    native: meta_signal_flow::Native("gpt-sol".into()),
                },
            ]))
            .expect("owner model configured");
        let mut incumbent_process = Command::new("sleep")
            .arg("30")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("incumbent native process starts");
        let process_id = incumbent_process.id();
        let metadata = fs::metadata(format!("/proc/{process_id}")).expect("process metadata");
        let stat = fs::read_to_string(format!("/proc/{process_id}/stat")).expect("process stat");
        let (_, fields) = stat.rsplit_once(") ").expect("stat comm boundary");
        let start_token = fields
            .split_whitespace()
            .nth(19)
            .expect("process start token")
            .to_owned();
        let address = Address {
            aspect: Aspect::Mind,
            topic: flow_ethos::Topic("core".into()),
            model: Model::Sol,
        };
        let route = |flow_id: &str| signal_flow::FlowNode {
            flow_id: flow_ethos::FlowId(flow_id.into()),
            session_id: signal_flow::SessionId(format!("session-{flow_id}")),
            harness_kind: HarnessKind::Claude,
            endpoint_selection: signal_flow::EndpointSelection::Unavailable,
            herdr_route_selection: signal_flow::HerdrRouteSelection::Available(
                signal_flow::HerdrRoute {
                    herdr_session_name: signal_flow::HerdrSessionName("messaging-build".into()),
                    herdr_agent_name: signal_flow::HerdrAgentName(format!("agent-{flow_id}")),
                    herdr_pane_id: signal_flow::HerdrPaneId(format!("pane-{flow_id}")),
                    herdr_terminal_id: signal_flow::HerdrTerminalId(format!("terminal-{flow_id}")),
                },
            ),
            origin: Origin::Unbound,
            flow_lifecycle: signal_flow::FlowLifecycle::Active,
        };
        let binding =
            |flow_id: &str, pid: i64, uid: i64, start: String| meta_signal_flow::FlowBinding {
                flow_id: flow_ethos::FlowId(flow_id.into()),
                aspect: Aspect::Mind,
                model_name: flow_ethos::ModelName("gpt-sol".into()),
                harness_kind: HarnessKind::Claude,
                native_session_id: signal_flow::NativeSessionId(format!("session-{flow_id}")),
                herdr_workspace_id: signal_flow::HerdrWorkspaceId("workspace".into()),
                herdr_pane_id: signal_flow::HerdrPaneId(format!("pane-{flow_id}")),
                herdr_tab_id: meta_signal_flow::HerdrTabId(format!("tab-{flow_id}")),
                herdr_terminal_id: signal_flow::HerdrTerminalId(format!("terminal-{flow_id}")),
                herdr_agent_name: signal_flow::HerdrAgentName(format!("agent-{flow_id}")),
                process_identity: meta_signal_flow::ProcessIdentity {
                    process_id: meta_signal_flow::ProcessId(pid),
                    process_user_id: meta_signal_flow::ProcessUserId(uid),
                    process_start_token: meta_signal_flow::ProcessStartToken(start),
                },
                working_directory: meta_signal_flow::WorkingDirectory("/tmp".into()),
            };
        let incumbent = binding(
            "incumbent",
            i64::from(process_id),
            i64::from(metadata.uid()),
            start_token,
        );
        let role = |flow_id: &str| CallerIdentity {
            flow_id: flow_ethos::FlowId(flow_id.into()),
            aspect: Aspect::Mind,
            model_name: flow_ethos::ModelName("gpt-sol".into()),
        };
        assert!(matches!(
            store
                .adopt_existing_flow(
                    route("incumbent"),
                    role("incumbent"),
                    address.clone(),
                    &incumbent,
                    None,
                    None,
                )
                .expect("initial live owner imports"),
            super::ExistingSeatAdoption::Bound(_)
        ));
        incumbent_process.kill().expect("incumbent process exits");
        incumbent_process.wait().expect("incumbent process reaped");

        let current = std::process::id();
        let current_metadata = fs::metadata(format!("/proc/{current}")).expect("current process");
        let current_stat =
            fs::read_to_string(format!("/proc/{current}/stat")).expect("current process stat");
        let (_, current_fields) = current_stat.rsplit_once(") ").expect("stat comm boundary");
        let challenger = binding(
            "challenger",
            i64::from(current),
            i64::from(current_metadata.uid()),
            current_fields
                .split_whitespace()
                .nth(19)
                .expect("process start token")
                .to_owned(),
        );
        assert!(matches!(
            store
                .adopt_existing_flow(
                    route("challenger"),
                    role("challenger"),
                    address.clone(),
                    &challenger,
                    None,
                    None,
                )
                .expect("exact dead process owner can be replaced"),
            super::ExistingSeatAdoption::Bound(_)
        ));
        let adopted = store
            .stored_metaflow(&address)
            .expect("metaflow reads")
            .expect("metaflow remains");
        assert_eq!(
            adopted.metaflow.past,
            flow_ethos::Past(vec![flow_ethos::FlowId("incumbent".into())])
        );
        assert_eq!(
            adopted.metaflow.state,
            flow_ethos::State::Awake(flow_ethos::FlowId("challenger".into()))
        );
    }

    use super::{Configuration, ConfiguresOnlyStore, ReadsFlowMemory};

    use super::{LaysOutDefaults, SeedsConfiguration};

    use crate::store::delivery::RecordsDeliveries;
    use crate::store::delivery::{LeaseStep, PaneLease};
    use rkyv::{Archive, Deserialize as RkyvDeserialize, Serialize as RkyvSerialize};
    use sema_engine::{
        Assertion, Engine, EngineOpen, EngineRecord, FamilyName, QueryPlan, SchemaHash,
        SchemaVersion, TableDescriptor, TableName,
    };
    use signal_flow::{
        Address, Aspect, CallerIdentity, ComposedLaunch, EndpointSelection, FirstPromptPayload,
        FlowLifecycle, FlowNode, FlowOrigin, HarnessKind, HerdrPaneBinding, Input,
        LaunchAttemptPhase, LaunchAttemptReservation, LaunchProfile, Model, NativeLaunchBinding,
        NativeLaunchIntent, NativeTargetReceipt, NativeTranscriptAbsence, NativeTranscriptBoundary,
        NativeTranscriptCursor, Origin, Output, PromptDeliveryIntent, PromptDeliveryResult,
        RegistrationAcknowledgement, TargetReceiptRequest,
    };

    #[test]
    fn configured_open_recovers_a_marked_queue_before_returning_the_store() {
        use crate::store::logical_delivery::{RecordsLogicalDeliveries, RecordsQueueWrites};
        use crate::store::metaflow::SeedsMetaflow;
        let mem = StoreFixture::new();
        mem.configured();
        let address = Address {
            aspect: Aspect::Mind,
            topic: flow_ethos::Topic("recoveryTarget".into()),
            model: Model::Sol,
        };
        let flow_id = signal_flow::FlowId("12abcd".into());
        let store = mem.configured_store();
        store.seed_metaflow(flow_ethos::Metaflow {
            address: address.clone(),
            state: flow_ethos::State::Awake(flow_id.clone()),
            past: flow_ethos::Past(vec![]),
            queue: flow_ethos::Queue(vec![]),
        });
        let signal_flow::PrivateSendResponse::SendAccepted(admitted) = store
            .accept_logical_delivery(
                &address,
                signal_flow::SentBy::Unbound,
                flow_ethos::Delivery::Queue,
                signal_flow::Message::Soft(signal_flow::Request::Order("configured reopen".into())),
                None,
            )
            .unwrap()
        else {
            panic!("request admitted")
        };
        let before = store.metaflow(&address).unwrap().unwrap();
        assert!(
            store
                .begin_queue_write(&address, &flow_id.0, &before.queue.0)
                .unwrap()
        );
        drop(store);

        let reopened = mem.configured_store();
        assert!(
            reopened
                .metaflow(&address)
                .unwrap()
                .unwrap()
                .queue
                .0
                .is_empty()
        );
        assert_eq!(
            reopened
                .logical_delivery_snapshot(&admitted.delivery_id)
                .unwrap()
                .unwrap()
                .delivery_state,
            signal_flow::DeliveryState::Uncertain
        );
    }

    #[test]
    fn absent_seat_is_not_an_end_and_history_does_not_recreate_it_on_open() {
        use super::current_seat::CurrentSeatRead;
        use crate::generated::memory::{SeatActivity, SeatStanding};
        let fixture = StoreFixture::new();
        let store = fixture.store();
        let id = "current-state-fixture";
        assert!(matches!(
            store.current_seat(id).unwrap(),
            CurrentSeatRead::NoRecord
        ));
        store
            .record_observation(id, Some(SeatStanding::Alive(SeatActivity::Working)))
            .unwrap();
        store.record_observation(id, None).unwrap();
        drop(store);
        let store = fixture.store();
        assert!(matches!(
            store.current_seat(id).unwrap(),
            CurrentSeatRead::NoRecord
        ));
        store
            .record_observation(id, Some(SeatStanding::Alive(SeatActivity::Resting)))
            .unwrap();
        store
            .record_observation(id, Some(SeatStanding::Ended))
            .unwrap();
        store
            .record_observation(id, Some(SeatStanding::Alive(SeatActivity::Working)))
            .unwrap();
        drop(store);
        let store = fixture.store();
        assert!(
            matches!(store.current_seat(id).unwrap(), CurrentSeatRead::Known(row)
            if row.seat_standing == SeatStanding::Ended)
        );
    }

    struct StoreFixture {
        directory: tempfile::TempDir,
    }

    trait OpensFixtureStore {
        fn store(&self) -> FlowStore;
    }

    impl StoreFixture {
        fn new() -> Self {
            Self {
                directory: tempfile::tempdir().expect("temporary store directory"),
            }
        }

        fn path(&self) -> std::path::PathBuf {
            self.directory.path().join("flow.sema")
        }

        /// A configured current-version store, as a deployment holds one.
        fn configured(&self) {
            let defaults = super::DefaultConfiguration {
                home: self.directory.path().join("home"),
                runtime_directory: self.directory.path().join("runtime"),
            };
            let config = ConfigurationOnlyStore::open(&self.path()).expect("fresh Memory opens");
            let settings = defaults.configuration();
            config
                .configure_change(meta_signal_flow::ConfigurationChange::Nexus(
                    meta_signal_flow::ConfigureNexus {
                        herdr_config_root: meta_signal_flow::HerdrConfigRoot(format!(
                            "{}/herdr-test-config",
                            settings.source_root
                        )),
                        source_root: flow_ethos::SourceRoot(settings.source_root),
                        first_codex_endpoint: settings.stable_codex,
                        second_codex_endpoint: settings.next_codex,
                        harness_profiles: flow_ethos::HarnessProfiles(
                            settings.harness_profile_vector,
                        ),
                        meta_aspects: flow_ethos::MetaAspects(settings.meta_aspects),
                        message_nexus_path_option: Some(flow_ethos::MessageNexusPath(
                            settings.message_nexus_path.clone(),
                        )),
                        message_nexus_binary_option: Some(flow_ethos::MessageNexusBinary(
                            "/fixture/message-nexus".into(),
                        )),

                        curriculum_nexus_path: meta_signal_flow::CurriculumNexusPath(
                            "/fixture/curriculum.sock".into(),
                        ),
                        lease: flow_ethos::Lease(60),
                        presentation_prompt_option: None,
                        herdr_session_name: signal_flow::HerdrSessionName("fixture-herdr".into()),
                    },
                ))
                .expect("configuration commits");
        }

        /// The staged copies beside the store.
        fn staged_copies(&self) -> Vec<String> {
            std::fs::read_dir(self.directory.path())
                .expect("store directory lists")
                .map(|entry| {
                    entry
                        .expect("entry")
                        .file_name()
                        .to_string_lossy()
                        .into_owned()
                })
                .filter(|name| name.starts_with(".flow.sema.open-"))
                .collect()
        }

        fn configured_store(&self) -> FlowStore {
            FlowStore::open_configured(&self.path()).expect("configured store opens")
        }

        fn launch_profile(&self, launch_request_id: &str) -> LaunchProfile {
            LaunchProfile {
                launch_request_id: signal_flow::LaunchRequestId(launch_request_id.into()),
                system_modules: signal_flow::SystemModules(vec![
                    signal_flow::ModuleIdentity("spirit:core:0".into()),
                    signal_flow::ModuleIdentity("intent:flow:0".into()),
                ]),
                prompt_modules: signal_flow::PromptModules(vec![signal_flow::ModuleIdentity(
                    "knowledge:main-flow:0".into(),
                )]),
                address: signal_flow::Address {
                    aspect: Aspect::Field,
                    topic: flow_ethos::Topic("flow".into()),
                    model: signal_flow::Model::Sol,
                },
                model_name: flow_ethos::ModelName("fixture-model".into()),
                effort: signal_flow::Effort("medium".into()),
                flow_id_option: None,
                remembering: signal_flow::Remembering::Predecessors(signal_flow::RememberingDepth(
                    0,
                )),
                herdr_session_name: signal_flow::HerdrSessionName("fixture-session".into()),
                leave_outs_option: None,
                instruction_prompt: signal_flow::InstructionPrompt("fixture instruction".into()),
                flow_kind: signal_flow::FlowKind::Regular,
                tool_set: signal_flow::ToolSet::Default,
            }
        }

        fn composed_launch(&self, launch_request_id: &str, prompt_sha256: &str) -> ComposedLaunch {
            ComposedLaunch {
                harness_kind: HarnessKind::Codex,
                launch_profile: self.launch_profile(launch_request_id),
                system_prompt: signal_flow::SystemPrompt {
                    system_prompt_text: signal_flow::SystemPromptText(
                        "fixture system prompt".into(),
                    ),
                    system_prompt_sha256: signal_flow::SystemPromptSha256("9".repeat(64)),
                },
                first_prompt_payload: FirstPromptPayload {
                    first_prompt_body: signal_flow::FirstPromptBody("fixture prompt".into()),
                    prompt_sha256: signal_flow::PromptSha256(prompt_sha256.into()),
                    prompt_part_vector: vec![signal_flow::PromptPart {
                        prompt_part_text: signal_flow::PromptPartText("fixture prompt".into()),
                        prompt_sha256: signal_flow::PromptSha256(prompt_sha256.into()),
                    }],
                },
                target_receipt_request: TargetReceiptRequest {
                    launch_request_id: signal_flow::LaunchRequestId(launch_request_id.into()),
                    prompt_sha256: signal_flow::PromptSha256(prompt_sha256.into()),
                },
                leave_outs: signal_flow::LeaveOuts(Vec::new()),
            }
        }

        fn origin(&self) -> Origin {
            Origin::Flow(FlowOrigin {
                flow_id: flow_ethos::FlowId("9fc62b".into()),
                session_id: signal_flow::SessionId("caller-session".into()),
            })
        }

        fn pane(&self, launch_request_id: &str) -> HerdrPaneBinding {
            HerdrPaneBinding {
                launch_request_id: signal_flow::LaunchRequestId(launch_request_id.into()),
                herdr_session_name: signal_flow::HerdrSessionName("fixture-session".into()),
                herdr_agent_name: signal_flow::HerdrAgentName("fixture-agent".into()),
                herdr_workspace_id: signal_flow::HerdrWorkspaceId("fixture-workspace".into()),
                herdr_pane_id: signal_flow::HerdrPaneId("w1:p1".into()),
                herdr_terminal_id: signal_flow::HerdrTerminalId("fixture-terminal".into()),
            }
        }
    }

    #[test]
    fn zero_part_intent_requires_a_proven_empty_tool_free_simplified_launch() {
        use sha2::{Digest, Sha256};
        let empty_hash = format!("{:x}", Sha256::digest([]));
        for case in 0..8 {
            let fixture = StoreFixture::new();
            let store = fixture.store();
            let mut launch = fixture.composed_launch("idle-judgment", &empty_hash);
            launch.harness_kind = HarnessKind::Claude;
            launch.launch_profile.flow_kind = signal_flow::FlowKind::Simplified;
            launch.launch_profile.tool_set = signal_flow::ToolSet::Explicit(Vec::new());
            launch.launch_profile.instruction_prompt.0.clear();
            launch.first_prompt_payload.first_prompt_body.0.clear();
            launch.first_prompt_payload.prompt_part_vector.clear();
            match case {
                // A fresh empty Simplified launch uses Default. Explicit([])
                // remains readable here for launch attempts stored before
                // exact Claude catalog enforcement was introduced.
                1 => launch.launch_profile.tool_set = signal_flow::ToolSet::Default,
                2 => launch.launch_profile.flow_kind = signal_flow::FlowKind::Regular,
                3 => {
                    launch.launch_profile.instruction_prompt =
                        signal_flow::InstructionPrompt("Actual request".into())
                }
                4 => {
                    launch.launch_profile.tool_set =
                        signal_flow::ToolSet::Explicit(vec!["Read".into()])
                }
                5 => launch.harness_kind = HarnessKind::Codex,
                6 => {
                    launch.first_prompt_payload.prompt_sha256 =
                        signal_flow::PromptSha256("1".repeat(64))
                }
                7 => launch
                    .first_prompt_payload
                    .prompt_part_vector
                    .push(signal_flow::PromptPart {
                        prompt_part_text: signal_flow::PromptPartText(String::new()),
                        prompt_sha256: signal_flow::PromptSha256(empty_hash.clone()),
                    }),
                _ => {}
            }
            let reservation = store
                .reserve_launch_attempt(&launch, fixture.origin())
                .unwrap();
            if matches!(case, 6 | 7) {
                assert_eq!(reservation, LaunchAttemptReservation::Conflict);
                assert_eq!(store.launch_attempt("idle-judgment").unwrap(), None);
                continue;
            }
            assert!(matches!(reservation, LaunchAttemptReservation::Reserved(_)));
            let intent = NativeLaunchIntent {
                launch_request_id: launch.launch_profile.launch_request_id.clone(),
                prompt_sha256: launch.first_prompt_payload.prompt_sha256.clone(),
                harness_kind: launch.harness_kind.clone(),
                model_name: launch.launch_profile.model_name.clone(),
                effort: launch.launch_profile.effort.clone(),
                system_prompt_sha256: launch.system_prompt.system_prompt_sha256.clone(),
                prompt_sha256_vector: Vec::new(),
            };
            assert_eq!(
                store.record_native_launch_intent(intent).unwrap(),
                matches!(case, 0 | 1 | 5),
                "only a proven empty Simplified startup is admitted, case {case}"
            );
            let attempt = store.launch_attempt("idle-judgment").unwrap().unwrap();
            assert_eq!(
                attempt.launch_attempt_phase,
                if matches!(case, 0 | 1 | 5) {
                    LaunchAttemptPhase::NativeLaunchIntentRecorded
                } else {
                    LaunchAttemptPhase::Reserved
                }
            );
        }
    }

    #[test]
    fn pending_native_input_for_the_bound_session_prevents_new_dry_authority() {
        use crate::store::events::{EventRecording, RecordsHarnessEvents};
        use sha2::{Digest, Sha256};

        for matching_session in [true, false] {
            let fixture = StoreFixture::new();
            let store = fixture.store();
            let suffix = if matching_session {
                "matching"
            } else {
                "prior"
            };
            let request_id = format!("dry-pending-{suffix}");
            let flow_id = format!("dry-flow-{suffix}");
            let native_session_id = format!("dry-session-{suffix}");
            let empty_hash = format!("{:x}", Sha256::digest([]));
            let mut launch = fixture.composed_launch(&request_id, &empty_hash);
            launch.harness_kind = HarnessKind::Claude;
            launch.launch_profile.flow_kind = signal_flow::FlowKind::Simplified;
            launch.launch_profile.tool_set = signal_flow::ToolSet::Default;
            launch.launch_profile.instruction_prompt.0.clear();
            launch.first_prompt_payload.first_prompt_body.0.clear();
            launch.first_prompt_payload.prompt_part_vector.clear();
            assert!(matches!(
                store
                    .reserve_launch_attempt(&launch, fixture.origin())
                    .unwrap(),
                LaunchAttemptReservation::Reserved(_)
            ));
            assert!(
                store
                    .record_native_launch_intent(NativeLaunchIntent {
                        launch_request_id: launch.launch_profile.launch_request_id.clone(),
                        prompt_sha256: launch.first_prompt_payload.prompt_sha256.clone(),
                        harness_kind: HarnessKind::Claude,
                        model_name: launch.launch_profile.model_name.clone(),
                        effort: launch.launch_profile.effort.clone(),
                        system_prompt_sha256: launch.system_prompt.system_prompt_sha256.clone(),
                        prompt_sha256_vector: Vec::new(),
                    })
                    .unwrap()
            );
            let pane = fixture.pane(&request_id);
            assert!(
                store
                    .record_native_launch_binding(NativeLaunchBinding {
                        launch_request_id: launch.launch_profile.launch_request_id.clone(),
                        flow_id: flow_ethos::FlowId(flow_id.clone()),
                        native_session_id: signal_flow::NativeSessionId(native_session_id.clone()),
                        harness_kind: HarnessKind::Claude,
                        herdr_pane_binding: pane.clone(),
                    })
                    .unwrap()
            );
            store
                .register_flow_in_role(
                    FlowNode {
                        flow_id: flow_ethos::FlowId(flow_id.clone()),
                        session_id: signal_flow::SessionId(native_session_id.clone()),
                        harness_kind: HarnessKind::Claude,
                        endpoint_selection: EndpointSelection::Unavailable,
                        herdr_route_selection: signal_flow::HerdrRouteSelection::Available(
                            signal_flow::HerdrRoute {
                                herdr_session_name: pane.herdr_session_name.clone(),
                                herdr_agent_name: pane.herdr_agent_name.clone(),
                                herdr_pane_id: pane.herdr_pane_id.clone(),
                                herdr_terminal_id: pane.herdr_terminal_id.clone(),
                            },
                        ),
                        origin: fixture.origin(),
                        flow_lifecycle: FlowLifecycle::Pending,
                    },
                    signal_flow::CallerIdentity {
                        flow_id: flow_ethos::FlowId(flow_id.clone()),
                        aspect: launch.launch_profile.address.aspect.clone(),
                        model_name: launch.launch_profile.model_name.clone(),
                    },
                )
                .unwrap();
            assert!(
                store
                    .record_registration_acknowledgement(RegistrationAcknowledgement {
                        launch_request_id: launch.launch_profile.launch_request_id.clone(),
                        flow_id: flow_ethos::FlowId(flow_id.clone()),
                        native_session_id: signal_flow::NativeSessionId(native_session_id.clone()),
                        herdr_pane_binding: pane.clone(),
                    })
                    .unwrap()
            );
            assert!(
                store
                    .record_prompt_delivery_intent(PromptDeliveryIntent {
                        launch_request_id: launch.launch_profile.launch_request_id.clone(),
                        prompt_sha256: launch.first_prompt_payload.prompt_sha256.clone(),
                        flow_id: flow_ethos::FlowId(flow_id.clone()),
                        native_session_id: signal_flow::NativeSessionId(native_session_id.clone()),
                        harness_kind: HarnessKind::Claude,
                        model_name: launch.launch_profile.model_name.clone(),
                        effort: launch.launch_profile.effort.clone(),
                        prompt_sha256_vector: Vec::new(),
                        parts_submitted: signal_flow::PartsSubmitted(0),
                        stops_reported: signal_flow::StopsReported(0),
                        leave_outs: signal_flow::LeaveOuts(Vec::new()),
                        herdr_pane_binding: pane,
                        native_transcript_boundary: NativeTranscriptBoundary::Absent(
                            NativeTranscriptAbsence {
                                native_session_id: signal_flow::NativeSessionId(
                                    native_session_id.clone(),
                                ),
                                harness_kind: HarnessKind::Claude,
                                transcript_root_device: signal_flow::TranscriptRootDevice(
                                    "2049".into(),
                                ),
                                transcript_root_inode: signal_flow::TranscriptRootInode(
                                    "99155".into(),
                                ),
                            },
                        ),
                    })
                    .unwrap()
            );
            let observed_session = if matching_session {
                native_session_id.clone()
            } else {
                "dry-prior-generation-session".into()
            };
            assert!(matches!(
                store
                    .record_event(
                        &flow_id,
                        signal_flow::Event::PromptSubmitted(signal_flow::NativePrompt {
                            native_session_id_option: Some(signal_flow::NativeSessionId(
                                observed_session,
                            )),
                            prompt_id_option: None,
                            prompt_sha256: signal_flow::PromptSha256("a".repeat(64)),
                        }),
                    )
                    .unwrap(),
                EventRecording::Recorded
            ));
            assert!(matches!(
                store.confirm_started(&flow_id).unwrap(),
                Output::Started(_)
            ));
            assert_eq!(
                store.dry_available(&flow_id).unwrap(),
                !matching_session,
                "only positive input for this exact native session burns Dry before confirmation"
            );
        }
    }

    #[test]
    fn held_empty_reservations_and_their_replays_recheck_the_exact_composed_shape() {
        use crate::generated::operation::LaunchReservation;
        use crate::generated::overriding::ParksHeldLaunches;
        use sha2::{Digest, Sha256};

        let fixture = StoreFixture::new();
        let store = fixture.store();
        let empty_hash = format!("{:x}", Sha256::digest([]));
        let mut launch = fixture.composed_launch("held-empty", &empty_hash);
        launch.launch_profile.flow_kind = signal_flow::FlowKind::Simplified;
        launch.launch_profile.tool_set = signal_flow::ToolSet::Default;
        launch.launch_profile.instruction_prompt.0.clear();
        launch.first_prompt_payload.first_prompt_body.0.clear();
        launch.first_prompt_payload.prompt_part_vector.clear();
        let origin = fixture.origin();
        assert!(matches!(
            store
                .park_held_launch(LaunchReservation {
                    composed_launch: launch.clone(),
                    origin: origin.clone(),
                })
                .unwrap(),
            LaunchAttemptReservation::Reserved(_)
        ));
        assert!(
            store
                .marked_held_launch(launch.launch_profile.launch_request_id.clone())
                .unwrap()
        );

        let mut forged = launch;
        forged
            .first_prompt_payload
            .prompt_part_vector
            .push(signal_flow::PromptPart {
                prompt_part_text: signal_flow::PromptPartText(String::new()),
                prompt_sha256: signal_flow::PromptSha256(empty_hash),
            });
        assert_eq!(
            store
                .park_held_launch(LaunchReservation {
                    composed_launch: forged,
                    origin,
                })
                .unwrap(),
            LaunchAttemptReservation::Conflict,
            "replay validates the exact shape before returning Existing"
        );
        assert_eq!(store.held_launches().unwrap().len(), 1);
    }

    #[test]
    fn duplicate_launch_request_returns_the_durable_attempt_and_changed_fingerprint_conflicts() {
        let fixture = StoreFixture::new();
        let store = fixture.store();
        let launch = fixture.composed_launch(
            "request-once",
            "1111111111111111111111111111111111111111111111111111111111111111",
        );
        let origin = fixture.origin();
        assert!(matches!(
            store
                .reserve_launch_attempt(&launch, origin.clone())
                .expect("first reservation persists"),
            LaunchAttemptReservation::Reserved(_)
        ));
        let intent = NativeLaunchIntent {
            launch_request_id: signal_flow::LaunchRequestId("request-once".into()),
            prompt_sha256: launch.first_prompt_payload.prompt_sha256.clone(),
            harness_kind: HarnessKind::Codex,
            model_name: launch.launch_profile.model_name.clone(),
            effort: launch.launch_profile.effort.clone(),
            system_prompt_sha256: launch.system_prompt.system_prompt_sha256.clone(),
            prompt_sha256_vector: launch
                .first_prompt_payload
                .prompt_part_vector
                .iter()
                .map(|part| part.prompt_sha256.clone())
                .collect(),
        };
        assert!(
            store
                .record_native_launch_intent(intent.clone())
                .expect("first external intent persists")
        );
        assert!(
            !store
                .record_native_launch_intent(intent)
                .expect("a repeated external intent is refused")
        );
        assert!(matches!(
            store
                .reserve_launch_attempt(&launch, origin.clone())
                .expect("identical duplicate reads"),
            LaunchAttemptReservation::Existing(attempt)
                if attempt.launch_attempt_phase == LaunchAttemptPhase::NativeLaunchIntentRecorded
        ));
        let mut changed_profile = launch.clone();
        changed_profile.launch_profile.effort = signal_flow::Effort("high".into());
        assert_eq!(
            store
                .reserve_launch_attempt(&changed_profile, origin.clone())
                .expect("changed profile evaluates before external work"),
            LaunchAttemptReservation::Conflict
        );
        let changed = fixture.composed_launch(
            "request-once",
            "2222222222222222222222222222222222222222222222222222222222222222",
        );
        assert_eq!(
            store
                .reserve_launch_attempt(&changed, origin)
                .expect("changed duplicate evaluates"),
            LaunchAttemptReservation::Conflict
        );
    }

    #[test]
    fn prompt_intent_requires_exact_registration_and_authenticated_pre_send_boundary() {
        let fixture = StoreFixture::new();
        let store = fixture.store();
        let mut launch = fixture.composed_launch(
            "request-boundary",
            "3333333333333333333333333333333333333333333333333333333333333333",
        );
        launch.harness_kind = HarnessKind::Claude;
        store
            .reserve_launch_attempt(&launch, fixture.origin())
            .expect("reservation persists");
        assert!(
            store
                .record_native_launch_intent(NativeLaunchIntent {
                    launch_request_id: signal_flow::LaunchRequestId("request-boundary".into()),
                    prompt_sha256: launch.first_prompt_payload.prompt_sha256.clone(),
                    harness_kind: HarnessKind::Claude,
                    model_name: launch.launch_profile.model_name.clone(),
                    effort: launch.launch_profile.effort.clone(),
                    system_prompt_sha256: launch.system_prompt.system_prompt_sha256.clone(),
                    prompt_sha256_vector: launch
                        .first_prompt_payload
                        .prompt_part_vector
                        .iter()
                        .map(|part| part.prompt_sha256.clone())
                        .collect(),
                })
                .unwrap()
        );
        let pane = fixture.pane("request-boundary");
        let binding = NativeLaunchBinding {
            launch_request_id: signal_flow::LaunchRequestId("request-boundary".into()),
            flow_id: flow_ethos::FlowId("native-flow".into()),
            native_session_id: signal_flow::NativeSessionId("native-session".into()),
            harness_kind: HarnessKind::Claude,
            herdr_pane_binding: pane.clone(),
        };
        assert!(store.record_native_launch_binding(binding).unwrap());
        assert!(
            store
                .record_registration_acknowledgement(RegistrationAcknowledgement {
                    launch_request_id: signal_flow::LaunchRequestId("request-boundary".into()),
                    flow_id: flow_ethos::FlowId("native-flow".into()),
                    native_session_id: signal_flow::NativeSessionId("native-session".into()),
                    herdr_pane_binding: pane.clone(),
                })
                .unwrap()
        );
        let intent = PromptDeliveryIntent {
            launch_request_id: signal_flow::LaunchRequestId("request-boundary".into()),
            prompt_sha256: launch.first_prompt_payload.prompt_sha256.clone(),
            flow_id: flow_ethos::FlowId("native-flow".into()),
            native_session_id: signal_flow::NativeSessionId("native-session".into()),
            harness_kind: HarnessKind::Claude,
            model_name: launch.launch_profile.model_name.clone(),
            effort: launch.launch_profile.effort.clone(),
            prompt_sha256_vector: vec![signal_flow::PromptSha256(
                "7777777777777777777777777777777777777777777777777777777777777777".into(),
            )],
            parts_submitted: signal_flow::PartsSubmitted(1),
            stops_reported: signal_flow::StopsReported(0),
            leave_outs: signal_flow::LeaveOuts(Vec::new()),
            herdr_pane_binding: pane,
            native_transcript_boundary: NativeTranscriptBoundary::Absent(NativeTranscriptAbsence {
                native_session_id: signal_flow::NativeSessionId("different-session".into()),
                harness_kind: HarnessKind::Claude,
                transcript_root_device: signal_flow::TranscriptRootDevice("2049".into()),
                transcript_root_inode: signal_flow::TranscriptRootInode("99143".into()),
            }),
        };
        assert!(
            !store
                .record_prompt_delivery_intent(intent.clone())
                .expect("part hashes other than the native intent's are refused")
        );
        let mut exact = intent;
        exact.prompt_sha256_vector = vec![launch.first_prompt_payload.prompt_sha256.clone()];
        assert!(
            !store
                .record_prompt_delivery_intent(exact.clone())
                .expect("mismatching boundary is refused")
        );
        let NativeTranscriptBoundary::Absent(absence) = &mut exact.native_transcript_boundary
        else {
            panic!("absence fixture")
        };
        absence.native_session_id = signal_flow::NativeSessionId("native-session".into());
        assert!(
            store
                .record_prompt_delivery_intent(exact.clone())
                .expect("exact pre-send evidence persists")
        );
        assert!(
            !store
                .record_prompt_delivery_intent(exact.clone())
                .expect("one-shot prompt intent cannot be replayed")
        );
        drop(store);
        let reopened = fixture.store();
        assert_eq!(
            reopened
                .launch_attempt("request-boundary")
                .unwrap()
                .expect("journal recovers")
                .prompt_delivery_intent_option,
            Some(exact.clone())
        );
        assert!(
            reopened
                .record_prompt_delivery_result(PromptDeliveryResult::Ambiguous(exact.clone()))
                .unwrap()
        );
        let mut cursor_intent = exact.clone();
        cursor_intent.native_transcript_boundary =
            NativeTranscriptBoundary::Existing(NativeTranscriptCursor {
                native_session_id: signal_flow::NativeSessionId("native-session".into()),
                harness_kind: HarnessKind::Claude,
                transcript_device: signal_flow::TranscriptDevice("2049".into()),
                transcript_inode: signal_flow::TranscriptInode("99144".into()),
                transcript_byte_offset: signal_flow::TranscriptByteOffset(127),
                transcript_prefix_sha256: signal_flow::TranscriptPrefixSha256(
                    "5555555555555555555555555555555555555555555555555555555555555555".into(),
                ),
            });
        assert!(
            reopened
                .record_prompt_delivery_result(PromptDeliveryResult::Ambiguous(
                    cursor_intent.clone(),
                ))
                .expect("fresh transcript advances the durable boundary")
        );
        assert_eq!(
            reopened
                .launch_attempt("request-boundary")
                .unwrap()
                .expect("advanced boundary recovers")
                .prompt_delivery_intent_option,
            Some(cursor_intent.clone())
        );
        assert!(
            !reopened
                .record_prompt_delivery_result(PromptDeliveryResult::Observed(
                    NativeTargetReceipt {
                        launch_request_id: cursor_intent.launch_request_id.clone(),
                        prompt_sha256: cursor_intent.prompt_sha256.clone(),
                        flow_id: cursor_intent.flow_id.clone(),
                        native_session_id: cursor_intent.native_session_id.clone(),
                        native_turn_id: signal_flow::NativeTurnId("native-turn".into()),
                        receipt_sha256: signal_flow::ReceiptSha256(
                            "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"
                                .into(),
                        ),
                        model_name: cursor_intent.model_name.clone(),
                        effort: cursor_intent.effort.clone(),
                        prompt_sha256_vector: cursor_intent.prompt_sha256_vector.clone(),
                    }
                ))
                .expect("caller-shaped receipt is validated before promotion")
        );
        assert!(
            reopened
                .record_prompt_delivery_result(PromptDeliveryResult::Observed(
                    NativeTargetReceipt {
                        launch_request_id: cursor_intent.launch_request_id,
                        prompt_sha256: cursor_intent.prompt_sha256,
                        flow_id: cursor_intent.flow_id,
                        native_session_id: cursor_intent.native_session_id,
                        native_turn_id: signal_flow::NativeTurnId("native-turn".into()),
                        receipt_sha256: signal_flow::ReceiptSha256(
                            "4444444444444444444444444444444444444444444444444444444444444444"
                                .into(),
                        ),
                        model_name: cursor_intent.model_name,
                        effort: cursor_intent.effort,
                        prompt_sha256_vector: cursor_intent.prompt_sha256_vector,
                    }
                ))
                .expect("authentic receipt promotes ambiguity")
        );
    }

    /// A first message sent in parts: each next part is recorded submitted
    /// before it is typed, one at a time, never past the last, and the
    /// receipt is taken only once every part was submitted.
    #[test]
    fn parts_advance_one_at_a_time_and_the_receipt_waits_for_the_last() {
        let fixture = StoreFixture::new();
        let store = fixture.store();
        let mut launch = fixture.composed_launch(
            "request-parts",
            "8888888888888888888888888888888888888888888888888888888888888888",
        );
        launch.first_prompt_payload.prompt_part_vector = vec![
            signal_flow::PromptPart {
                prompt_part_text: signal_flow::PromptPartText("part one".into()),
                prompt_sha256: signal_flow::PromptSha256("a".repeat(64)),
            },
            signal_flow::PromptPart {
                prompt_part_text: signal_flow::PromptPartText("part two".into()),
                prompt_sha256: signal_flow::PromptSha256("b".repeat(64)),
            },
        ];
        store
            .reserve_launch_attempt(&launch, fixture.origin())
            .expect("reservation persists");
        assert!(
            store
                .record_native_launch_intent(NativeLaunchIntent {
                    launch_request_id: signal_flow::LaunchRequestId("request-parts".into()),
                    prompt_sha256: launch.first_prompt_payload.prompt_sha256.clone(),
                    system_prompt_sha256: launch.system_prompt.system_prompt_sha256.clone(),
                    harness_kind: HarnessKind::Codex,
                    model_name: launch.launch_profile.model_name.clone(),
                    effort: launch.launch_profile.effort.clone(),
                    prompt_sha256_vector: vec![
                        signal_flow::PromptSha256("a".repeat(64)),
                        signal_flow::PromptSha256("b".repeat(64))
                    ],
                })
                .unwrap()
        );
        let pane = fixture.pane("request-parts");
        assert!(
            store
                .record_native_launch_binding(NativeLaunchBinding {
                    launch_request_id: signal_flow::LaunchRequestId("request-parts".into()),
                    flow_id: flow_ethos::FlowId("parts-flow".into()),
                    native_session_id: signal_flow::NativeSessionId("parts-session".into()),
                    harness_kind: HarnessKind::Codex,
                    herdr_pane_binding: pane.clone(),
                })
                .unwrap()
        );
        assert!(
            store
                .record_registration_acknowledgement(RegistrationAcknowledgement {
                    launch_request_id: signal_flow::LaunchRequestId("request-parts".into()),
                    flow_id: flow_ethos::FlowId("parts-flow".into()),
                    native_session_id: signal_flow::NativeSessionId("parts-session".into()),
                    herdr_pane_binding: pane.clone(),
                })
                .unwrap()
        );
        let first = PromptDeliveryIntent {
            launch_request_id: signal_flow::LaunchRequestId("request-parts".into()),
            prompt_sha256: launch.first_prompt_payload.prompt_sha256.clone(),
            flow_id: flow_ethos::FlowId("parts-flow".into()),
            native_session_id: signal_flow::NativeSessionId("parts-session".into()),
            harness_kind: HarnessKind::Codex,
            model_name: launch.launch_profile.model_name.clone(),
            effort: launch.launch_profile.effort.clone(),
            prompt_sha256_vector: vec![
                signal_flow::PromptSha256("a".repeat(64)),
                signal_flow::PromptSha256("b".repeat(64)),
            ],
            parts_submitted: signal_flow::PartsSubmitted(1),
            stops_reported: signal_flow::StopsReported(2),
            leave_outs: signal_flow::LeaveOuts(Vec::new()),
            herdr_pane_binding: pane,
            native_transcript_boundary: NativeTranscriptBoundary::Absent(NativeTranscriptAbsence {
                native_session_id: signal_flow::NativeSessionId("parts-session".into()),
                harness_kind: HarnessKind::Codex,
                transcript_root_device: signal_flow::TranscriptRootDevice("2049".into()),
                transcript_root_inode: signal_flow::TranscriptRootInode("99150".into()),
            }),
        };
        assert!(store.record_prompt_delivery_intent(first.clone()).unwrap());
        assert!(
            store
                .record_prompt_delivery_result(PromptDeliveryResult::Ambiguous(first.clone()))
                .unwrap()
        );
        let receipt = |intent: &PromptDeliveryIntent| NativeTargetReceipt {
            launch_request_id: intent.launch_request_id.clone(),
            prompt_sha256: intent.prompt_sha256.clone(),
            flow_id: intent.flow_id.clone(),
            native_session_id: intent.native_session_id.clone(),
            native_turn_id: signal_flow::NativeTurnId("parts-turn".into()),
            receipt_sha256: signal_flow::ReceiptSha256("c".repeat(64)),
            model_name: intent.model_name.clone(),
            effort: intent.effort.clone(),
            prompt_sha256_vector: intent.prompt_sha256_vector.clone(),
        };
        assert!(
            !store
                .record_prompt_delivery_result(PromptDeliveryResult::Observed(receipt(&first)))
                .unwrap(),
            "no receipt before the last part is submitted"
        );
        let mut skipped = first.clone();
        skipped.parts_submitted = signal_flow::PartsSubmitted(3);
        assert!(
            !store
                .record_prompt_delivery_result(PromptDeliveryResult::Ambiguous(skipped))
                .unwrap(),
            "no part past the last"
        );
        let mut fewer_stops = first.clone();
        fewer_stops.parts_submitted = signal_flow::PartsSubmitted(2);
        fewer_stops.stops_reported = signal_flow::StopsReported(1);
        assert!(
            !store
                .record_prompt_delivery_result(PromptDeliveryResult::Ambiguous(fewer_stops))
                .unwrap(),
            "the Stop count never goes back"
        );
        let mut second = first.clone();
        second.parts_submitted = signal_flow::PartsSubmitted(2);
        second.stops_reported = signal_flow::StopsReported(3);
        assert!(
            store
                .record_prompt_delivery_result(PromptDeliveryResult::Ambiguous(second.clone()))
                .unwrap()
        );
        assert_eq!(
            store
                .launch_attempt("request-parts")
                .unwrap()
                .unwrap()
                .prompt_delivery_intent_option,
            Some(second.clone())
        );
        assert!(
            store
                .record_prompt_delivery_result(PromptDeliveryResult::Observed(receipt(&second)))
                .unwrap()
        );
    }

    impl OpensFixtureStore for StoreFixture {
        fn store(&self) -> FlowStore {
            let mut store =
                <FlowStore as OpensFlowStore>::open(&self.directory.path().join("flow.sema"))
                    .expect("store opens");
            store.set_native_owner_environment_for_tests(NativeOwnerEnvironment {
                host_id: "isolated-test-host".into(),
                boot_id: "isolated-test-boot".into(),
            });
            store
        }
    }

    trait StartsFixtureFlow {
        fn start(&self, store: &FlowStore) -> String;
    }

    impl StartsFixtureFlow for StoreFixture {
        fn start(&self, store: &FlowStore) -> String {
            let pending = store
                .reserve_pending_start(Input::StartProfile(self.launch_profile("legacy-start-1")))
                .expect("start reserves")
                .expect("flow type is accepted");
            assert!(matches!(
                store.current_seat(&pending.flow_id).unwrap(),
                super::current_seat::CurrentSeatRead::NoRecord
            ));
            assert!(
                store
                    .record_pending_thread(&pending, "thread-1".into())
                    .expect("thread persists")
            );
            let response = store
                .confirm_started(&pending.flow_id)
                .expect("start confirms");
            let Output::Started(started) = response else {
                panic!("start must be accepted")
            };
            assert!(
                matches!(store.current_seat(&started.flow_id.0).unwrap(), super::current_seat::CurrentSeatRead::Known(row)
                if row.seat_standing == crate::generated::memory::SeatStanding::Alive(crate::generated::memory::SeatActivity::Working))
            );
            started.flow_id.0
        }
    }

    #[test]
    fn new_store_seeds_defaults_from_home_and_runtime_directory() {
        let fixture = StoreFixture::new();
        let defaults = super::DefaultConfiguration {
            home: std::path::PathBuf::from("/home/someone"),
            runtime_directory: std::path::PathBuf::from("/run/user/4242"),
        };
        let path = fixture.directory.path().join("seeded.sema");
        let store = FlowStore::open_seeded(&path, &defaults).expect("store opens");
        let configuration = store.configuration().expect("configuration");
        assert_eq!(configuration, defaults.configuration());
        assert_eq!(
            configuration.ordinary_socket_path,
            "/run/user/4242/flow/flow.sock"
        );
        assert_eq!(
            configuration.meta_socket_path,
            "/run/user/4242/flow/flow-meta.sock"
        );
        assert_eq!(configuration.source_root, "/home/someone/primary");
        assert_eq!(
            configuration.stable_codex.control_socket_path,
            flow_ethos::ControlSocketPath(
                "/home/someone/.codex/app-server-control/app-server-control.sock".into()
            )
        );
        let runtime = store
            .runtime_configuration()
            .expect("runtime configuration");
        assert_eq!(runtime.source_root.0, "/home/someone/primary");
        assert_eq!(
            runtime.stable_codex.0.control_socket_path.0,
            "/home/someone/.codex/app-server-control/app-server-control.sock"
        );
        assert_eq!(runtime.next_codex.0.home.0, "/home/someone/.codex-next");
        assert_eq!(
            defaults.store_path(),
            std::path::Path::new("/home/someone/.local/state/flow/flow.sema")
        );
        drop(store);

        let other = super::DefaultConfiguration {
            home: std::path::PathBuf::from("/elsewhere"),
            runtime_directory: std::path::PathBuf::from("/run/elsewhere"),
        };
        let resumed = FlowStore::open_seeded(&path, &other).expect("store reopens");
        assert_eq!(
            resumed
                .runtime_configuration()
                .expect("resumed")
                .source_root
                .0,
            "/home/someone/primary",
            "a populated store resumes what it holds"
        );
    }

    #[test]
    fn configuration_only_store_defaults_without_seeding_then_commits_all_configuration() {
        let fixture = StoreFixture::new();
        let defaults = super::DefaultConfiguration {
            home: std::path::PathBuf::from("/home/configuration-only"),
            runtime_directory: std::path::PathBuf::from("/run/user/4243"),
        };
        let path = fixture.directory.path().join("configuration-only.sema");
        let store = ConfigurationOnlyStore::open(&path).expect("configuration store opens");
        assert_eq!(
            store
                .engine
                .match_records(QueryPlan::all(store.configuration))
                .expect("socket records read")
                .records()
                .len(),
            0,
            "reading fresh defaults writes no socket configuration"
        );
        assert_eq!(
            store.configuration(&defaults).expect("fresh defaults"),
            defaults.configuration()
        );
        assert_eq!(
            store
                .engine
                .match_records(QueryPlan::all(store.runtime_configuration))
                .expect("runtime records read")
                .records()
                .len(),
            0,
            "reading fresh defaults writes no runtime configuration"
        );
        assert_eq!(
            store
                .engine
                .match_records(QueryPlan::all(store.delivery_configuration))
                .expect("delivery records read")
                .records()
                .len(),
            0,
            "reading fresh defaults writes no delivery configuration"
        );

        let mut configured = defaults.configuration();
        configured.meta_socket_path = "/run/user/4243/flow/custom-meta.sock".into();
        let persisted = store
            .configure(configured.clone())
            .expect("all configuration commits");
        assert_eq!(persisted, configured);
        drop(store);
        assert!(FlowStore::recognize_flow_memory(&path).expect("new Memory recognizes"));

        let reopened = ConfigurationOnlyStore::open(&path).expect("configured store reopens");
        assert_eq!(
            reopened
                .configuration(&defaults)
                .expect("persisted configuration"),
            configured,
            "the next listener reads the committed endpoint instead of defaults"
        );
    }

    #[test]
    fn configuration_only_store_refuses_partial_state_without_filling_it() {
        let fixture = StoreFixture::new();
        let defaults = super::DefaultConfiguration {
            home: std::path::PathBuf::from("/home/configuration-only"),
            runtime_directory: std::path::PathBuf::from("/run/user/4244"),
        };
        let path = fixture.directory.path().join("partial-configuration.sema");
        let store = ConfigurationOnlyStore::open(&path).expect("configuration store opens");
        let initial = defaults.configuration();
        store
            .engine
            .assert(Assertion::new(
                store.configuration,
                super::FlowStoreConfiguration::from(&initial),
            ))
            .expect("one partial row is present");

        assert!(matches!(
            store.configure(defaults.configuration()),
            Err(super::StoreError::StateInvariant)
        ));
        assert_eq!(
            store
                .engine
                .match_records(QueryPlan::all(store.configuration))
                .expect("socket records read")
                .records()
                .len(),
            1
        );
        assert_eq!(
            store
                .engine
                .match_records(QueryPlan::all(store.runtime_configuration))
                .expect("runtime records read")
                .records()
                .len(),
            0,
            "a failed configuration does not partially seed the missing rows"
        );
        assert_eq!(
            store
                .engine
                .match_records(QueryPlan::all(store.delivery_configuration))
                .expect("delivery records read")
                .records()
                .len(),
            0
        );
    }

    #[test]
    fn new_memory_persists_the_publication_deadline_default_before_configuration() {
        let fixture = StoreFixture::new();
        for open in 0..2 {
            let store = ConfigurationOnlyStore::open(&fixture.path()).expect("Memory opens");
            let rows = store
                .engine
                .match_records(QueryPlan::all(store.meta_configuration_tables.handover))
                .expect("handover configuration reads");
            assert_eq!(rows.records().len(), 1, "open {open} has one durable row");
            assert_eq!(
                rows.records()[0].duration,
                meta_signal_flow::Duration(60_000)
            );
            drop(store);
        }
    }

    #[test]
    fn serving_flat_effort_memory_is_refused_without_writing() {
        use super::effort_configuration::{FAMILY, TABLE};
        use super::metaflow_declaration::{
            META_METAFLOW_CONFIGURATION_FAMILY, META_METAFLOW_CONFIGURATION_TABLE_NAME,
        };
        use sema_engine::{FamilyIdentity, FamilyName, SchemaHash, TableName, TableRegistration};

        for (name, family, previous) in [
            (TableName::new(TABLE), FAMILY, "flow-nexus-model-effort-v1"),
            (
                META_METAFLOW_CONFIGURATION_TABLE_NAME,
                META_METAFLOW_CONFIGURATION_FAMILY,
                "flow-nexus-meta-metaflow-configuration-v9",
            ),
        ] {
            let fixture = StoreFixture::new();
            fixture.configured();
            let prior = TableRegistration::new(FamilyIdentity::new(
                FamilyName::new(family),
                SchemaHash::for_label(previous),
                name,
            ));
            let encoded = rkyv::to_bytes::<rkyv::rancor::Error>(&prior).unwrap();
            {
                let database = redb::Database::open(fixture.path()).unwrap();
                let write = database.begin_write().unwrap();
                {
                    let mut catalog = write.open_table(super::SEMA_CATALOG_TABLE).unwrap();
                    catalog.insert(name.as_str(), encoded.as_slice()).unwrap();
                }
                write.commit().unwrap();
            }
            let before = std::fs::read(fixture.path()).unwrap();
            assert!(
                ConfigurationOnlyStore::open(&fixture.path()).is_err(),
                "{previous}"
            );
            assert_eq!(std::fs::read(fixture.path()).unwrap(), before);
            assert!(
                FlowStore::open_configured(&fixture.path()).is_err(),
                "{previous}"
            );
            assert_eq!(std::fs::read(fixture.path()).unwrap(), before);
        }
    }

    #[test]
    fn configured_opener_and_configuration_listener_leave_a_delivery_lease_untouched() {
        let fixture = StoreFixture::new();
        let path = fixture.path();
        let defaults = super::DefaultConfiguration {
            home: fixture.directory.path().join("home"),
            runtime_directory: fixture.directory.path().join("runtime"),
        };
        let config = ConfigurationOnlyStore::open(&path).expect("fresh Memory opens");
        let settings = defaults.configuration();
        config
            .configure_change(meta_signal_flow::ConfigurationChange::Nexus(
                meta_signal_flow::ConfigureNexus {
                    herdr_config_root: meta_signal_flow::HerdrConfigRoot(format!(
                        "{}/herdr-test-config",
                        settings.source_root
                    )),
                    source_root: flow_ethos::SourceRoot(settings.source_root),
                    first_codex_endpoint: settings.stable_codex,
                    second_codex_endpoint: settings.next_codex,
                    harness_profiles: flow_ethos::HarnessProfiles(settings.harness_profile_vector),
                    meta_aspects: flow_ethos::MetaAspects(settings.meta_aspects),
                    message_nexus_path_option: Some(flow_ethos::MessageNexusPath(
                        settings.message_nexus_path.clone(),
                    )),
                    message_nexus_binary_option: Some(flow_ethos::MessageNexusBinary(
                        "/fixture/message-nexus".into(),
                    )),

                    curriculum_nexus_path: meta_signal_flow::CurriculumNexusPath(
                        "/fixture/curriculum.sock".into(),
                    ),
                    lease: flow_ethos::Lease(60),
                    presentation_prompt_option: None,
                    herdr_session_name: signal_flow::HerdrSessionName("fixture-herdr".into()),
                },
            ))
            .expect("configuration commits");
        drop(config);

        let store = FlowStore::open_configured(&path).expect("configured Memory opens");
        store
            .record_lease_step(PaneLease {
                typing_idempotency_key: meta_signal_flow::TypingIdempotencyKey(
                    "interrupted-delivery".into(),
                ),
                flow_id: flow_ethos::FlowId("flow-1".into()),
                herdr_pane_id: signal_flow::HerdrPaneId("pane-1".into()),
                lease_step: LeaseStep::Placed,
            })
            .expect("interrupted delivery lease is present");
        drop(store);

        let config = ConfigurationOnlyStore::open(&path)
            .expect("configuration-only listener reopens recognized Memory");
        assert!(
            config
                .configuration_snapshot()
                .expect("snapshot reads")
                .is_some()
        );
        drop(config);

        let reopened = FlowStore::open_configured(&path).expect("configured Memory resumes");
        let leases = reopened
            .engine
            .match_records(QueryPlan::all(reopened.delivery_tables.pane_leases))
            .expect("pane lease reads")
            .records()
            .to_vec();
        assert_eq!(leases.len(), 1, "either open did not settle the lease");
        assert_eq!(
            leases[0].typing_idempotency_key,
            meta_signal_flow::TypingIdempotencyKey("interrupted-delivery".into())
        );
    }

    /// Sets redb's recovery-required flag, as a writer killed before it
    /// closed leaves it.
    fn flag_recovery_required(path: &std::path::Path) {
        let mut bytes = std::fs::read(path).expect("store bytes read");
        bytes[9] |= 2;
        std::fs::write(path, bytes).expect("flagged store written");
        assert!(matches!(
            redb::ReadOnlyDatabase::open(path),
            Err(redb::DatabaseError::RepairAborted)
        ));
    }

    fn directory_entries(path: &std::path::Path) -> Vec<std::ffi::OsString> {
        let mut names = std::fs::read_dir(path.parent().expect("store directory"))
            .expect("store directory lists")
            .map(|entry| entry.expect("directory entry").file_name())
            .collect::<Vec<_>>();
        names.sort();
        names
    }

    #[test]
    fn a_flagged_flow_memory_is_recognized_through_a_repaired_copy_and_then_opens() {
        let fixture = StoreFixture::new();
        let path = fixture.path();
        drop(ConfigurationOnlyStore::open(&path).expect("fresh Flow Memory opens"));
        flag_recovery_required(&path);
        let before = std::fs::read(&path).expect("flagged bytes read");
        let entries = directory_entries(&path);

        assert!(FlowStore::recognize_flow_memory(&path).expect("flagged Memory recognizes"));
        assert_eq!(
            std::fs::read(&path).expect("flagged bytes reread"),
            before,
            "recognition never writes the original"
        );
        assert_eq!(directory_entries(&path), entries, "the copy is discarded");

        drop(ConfigurationOnlyStore::open(&path).expect("flagged Memory opens and repairs"));
        assert_eq!(std::fs::read(&path).expect("repaired bytes")[9] & 2, 0);
        assert!(FlowStore::recognize_flow_memory(&path).expect("repaired Memory recognizes"));
    }

    #[test]
    fn a_flagged_foreign_store_is_refused_without_changing_it() {
        let fixture = StoreFixture::new();
        let path = fixture.path();
        let mut engine = Engine::open(EngineOpen::new(
            &path,
            SchemaVersion::new(super::FLOW_SCHEMA_VERSION),
        ))
        .expect("foreign schema-v2 store opens");
        engine
            .register_table(TableDescriptor::<super::FlowRecord>::new(
                super::FLOW_TABLE_NAME,
                FamilyName::new("flow-nexus-flow"),
                SchemaHash::for_label("flow-nexus-flow-v5"),
            ))
            .expect("foreign occupant has one unrelated Flow family");
        drop(engine);
        flag_recovery_required(&path);
        let before = std::fs::read(&path).expect("flagged foreign bytes read");
        let entries = directory_entries(&path);

        assert!(matches!(
            ConfigurationOnlyStore::open(&path),
            Err(super::StoreError::UnrecognizedMemory { .. })
        ));
        assert!(matches!(
            FlowStore::open_configured(&path),
            Err(super::StoreError::UnrecognizedMemory { .. })
        ));
        assert_eq!(std::fs::read(&path).expect("foreign bytes reread"), before);
        assert_eq!(directory_entries(&path), entries, "the copy is discarded");
    }

    /// Rewrites a store's Sema schema version, as an earlier Flow left it.
    fn stamp_schema_version(path: &std::path::Path, version: u64) {
        let database = redb::Database::open(path).expect("store opens directly");
        let write = database.begin_write().expect("meta transaction starts");
        {
            let mut meta = write
                .open_table(super::SEMA_META_TABLE)
                .expect("meta table opens");
            meta.insert(super::SEMA_SCHEMA_VERSION_KEY, version)
                .expect("schema version writes");
        }
        write.commit().expect("meta commits");
    }

    /// A store an earlier Flow wrote is Flow Memory v2: no open upgrades it.
    /// Each open refuses it typed, as an earlier Flow's store, and leaves it
    /// byte for byte as it was.
    #[test]
    fn an_earlier_flows_store_is_refused_and_left_byte_for_byte() {
        let fixture = StoreFixture::new();
        fixture.configured();
        drop(fixture.configured_store());
        stamp_schema_version(&fixture.path(), 2);
        let path = fixture.path();
        let before = std::fs::read(&path).expect("earlier store reads");
        let entries = directory_entries(&path);
        let earlier = |error: super::StoreError| match error {
            super::StoreError::EarlierMemory {
                path: refused,
                version,
            } => {
                assert_eq!(refused, path.display().to_string());
                assert_eq!(version, 2);
            }
            other => panic!("an earlier store is refused as one: {other:?}"),
        };
        earlier(ConfigurationOnlyStore::open(&path).err().expect("refused"));
        earlier(FlowStore::open_configured(&path).err().expect("refused"));
        assert_eq!(std::fs::read(&path).expect("earlier store rereads"), before);
        assert_eq!(directory_entries(&path), entries, "no copy is left");
    }

    /// The six stores the published producers 4b813404 and b0331a84 wrote,
    /// byte for byte; their provenance is
    /// `tests/unit/historical-v1-handover/`.
    const OLD_WRITER_STORES: [(&str, &[u8]); 6] = [
        (
            "4b813404/unconfigured",
            include_bytes!(
                "../tests/unit/historical-v1-handover/4b813404/stores/unconfigured.sema"
            ),
        ),
        (
            "4b813404/empty-policy",
            include_bytes!(
                "../tests/unit/historical-v1-handover/4b813404/stores/empty-policy.sema"
            ),
        ),
        (
            "4b813404/nonempty-policy",
            include_bytes!(
                "../tests/unit/historical-v1-handover/4b813404/stores/nonempty-policy.sema"
            ),
        ),
        (
            "b0331a84/unconfigured",
            include_bytes!(
                "../tests/unit/historical-v1-handover/b0331a84/stores/unconfigured.sema"
            ),
        ),
        (
            "b0331a84/empty-policy",
            include_bytes!(
                "../tests/unit/historical-v1-handover/b0331a84/stores/empty-policy.sema"
            ),
        ),
        (
            "b0331a84/nonempty-policy",
            include_bytes!(
                "../tests/unit/historical-v1-handover/b0331a84/stores/nonempty-policy.sema"
            ),
        ),
    ];

    /// A store a real earlier Flow wrote, Sema schema version 1, is refused
    /// by each open as an earlier Flow's store before any write, and is left
    /// byte for byte, with no copy beside it.
    #[test]
    fn a_store_a_real_earlier_writer_wrote_is_refused_and_left_byte_for_byte() {
        for (store, bytes) in OLD_WRITER_STORES {
            let directory = tempfile::tempdir().expect("temporary store directory");
            let path = directory.path().join("flow.sema");
            std::fs::write(&path, bytes).expect("old writer's store copies");
            let entries = directory_entries(&path);
            let earlier = |error: super::StoreError| match error {
                super::StoreError::EarlierMemory {
                    path: refused,
                    version,
                } => {
                    assert_eq!(refused, path.display().to_string(), "{store}");
                    assert_eq!(version, 1, "{store}");
                }
                other => panic!("{store} is refused as an earlier store: {other:?}"),
            };
            earlier(ConfigurationOnlyStore::open(&path).err().expect("refused"));
            earlier(FlowStore::open_configured(&path).err().expect("refused"));
            assert_eq!(
                std::fs::read(&path).expect("old writer's store rereads"),
                bytes,
                "{store}"
            );
            assert_eq!(
                directory_entries(&path),
                entries,
                "{store}: no copy is left"
            );
        }
    }

    /// Every entry of a store's directory, the store and any sidecar beside
    /// it, by name, with its length.
    fn directory_inventory(path: &std::path::Path) -> Vec<(std::ffi::OsString, u64)> {
        let mut entries = std::fs::read_dir(path.parent().expect("store directory"))
            .expect("store directory lists")
            .map(|entry| {
                let entry = entry.expect("directory entry");
                let length = entry.metadata().expect("entry metadata").len();
                (entry.file_name(), length)
            })
            .collect::<Vec<_>>();
        entries.sort();
        entries
    }

    /// The store the real accepted 0.53.2 Flow, revision f7d2336, wrote:
    /// its own process created it and its own FlowStore filled it. Each
    /// open, on a writable private copy of its own, refuses it as a store
    /// of another Matrix format naming no writer, and the copy's bytes and
    /// its directory, sidecars included, are unchanged right after that
    /// refusal. A different outcome fails the test with what it was. The
    /// predecessor-writer check supplies the store and the revision;
    /// without either the test fails, never skips.
    #[test]
    #[ignore = "the predecessor-writer check supplies the real 0.53.2 Flow's store"]
    fn a_store_the_real_predecessor_wrote_is_refused_and_left_byte_for_byte() {
        use std::os::unix::fs::PermissionsExt as _;
        let revision = std::env::var("FLOW_PREDECESSOR_WITNESS_REV")
            .expect("FLOW_PREDECESSOR_WITNESS_REV names the predecessor's revision");
        assert_eq!(
            revision, "f7d2336a7380206728cbd5aef2ebb3656d0cfd87",
            "the witness is the pinned predecessor"
        );
        let witness = std::path::PathBuf::from(
            std::env::var("FLOW_PREDECESSOR_WITNESS_STORE")
                .expect("FLOW_PREDECESSOR_WITNESS_STORE names the predecessor's store directory"),
        )
        .join("flow.sema");
        let written = std::fs::read(&witness).expect("the predecessor's store reads");
        assert!(!written.is_empty(), "the predecessor's store is not empty");
        type Opener = fn(&std::path::Path) -> Option<super::StoreError>;
        let openers: [(&str, Opener); 2] = [
            ("the configuration open", |path| {
                ConfigurationOnlyStore::open(path).err()
            }),
            ("the running open", |path| {
                FlowStore::open_configured(path).err()
            }),
        ];
        for (opener, open) in openers {
            let directory = tempfile::tempdir().expect("temporary store directory");
            let path = directory.path().join("flow.sema");
            std::fs::write(&path, &written).expect("the private copy writes");
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))
                .expect("the copy is writable, so a write would show as a change");
            let inventory = directory_inventory(&path);
            match open(&path).unwrap_or_else(|| panic!("{opener} refuses the predecessor's store"))
            {
                super::StoreError::OtherMatrixFormat {
                    path: refused,
                    writer,
                } => {
                    assert_eq!(refused, path.display().to_string(), "{opener}");
                    assert_eq!(writer, None, "{opener}: the predecessor names no writer");
                }
                other => panic!(
                    "{opener} refuses the predecessor's store as another format, not as {other:?}"
                ),
            }
            assert_eq!(
                std::fs::read(&path).expect("the private copy rereads"),
                written,
                "{opener} wrote nothing"
            );
            assert_eq!(
                directory_inventory(&path),
                inventory,
                "{opener} left no copy or sidecar"
            );
        }
    }

    /// A frozen running store authored by the exact .80.12 source, not a
    /// current store with a rewritten version. The two families are added
    /// and the writer advances; all existing catalog and domain rows stay.
    #[test]
    #[ignore = "FLOW_080_MATRIX names a store written by exact Flow 0.80.12"]
    fn caller_only_081_upgrades_the_frozen_080_running_matrix() {
        use super::VersionsState;
        use redb::{ReadableDatabase as _, ReadableTable as _, TableHandle as _};
        use std::{collections::BTreeMap, path::Path};

        struct Rows {
            catalog: BTreeMap<String, Vec<u8>>,
            families: BTreeMap<String, BTreeMap<String, Vec<u8>>>,
        }

        impl Rows {
            fn at(path: &Path) -> Self {
                let database = redb::ReadOnlyDatabase::open(path).expect("frozen db reads");
                let read = database.begin_read().expect("snapshot reads");
                let catalog: BTreeMap<_, _> = read
                    .open_table(super::SEMA_CATALOG_TABLE)
                    .unwrap()
                    .iter()
                    .unwrap()
                    .map(|entry| {
                        let (key, value) = entry.unwrap();
                        (key.value().to_owned(), value.value().to_vec())
                    })
                    .collect();
                let physical: std::collections::BTreeSet<_> = read
                    .list_tables()
                    .unwrap()
                    .map(|table| table.name().to_owned())
                    .collect();
                let families = catalog
                    .keys()
                    .filter(|name| physical.contains(*name))
                    .map(|name| {
                        let rows = read
                            .open_table(redb::TableDefinition::<String, &[u8]>::new(name))
                            .unwrap()
                            .iter()
                            .unwrap()
                            .map(|entry| {
                                let (key, value) = entry.unwrap();
                                (key.value(), value.value().to_vec())
                            })
                            .collect();
                        (name.clone(), rows)
                    })
                    .collect();
                Self { catalog, families }
            }

            fn state(&mut self) -> super::FlowStoreState {
                let mut table = self.families.remove("flow_nexus_state").unwrap();
                assert_eq!(table.len(), 1);
                rkyv::from_bytes::<super::FlowStoreState, rkyv::rancor::Error>(
                    &table.remove(super::STATE_KEY).unwrap(),
                )
                .unwrap()
            }
        }

        let frozen = std::env::var_os("FLOW_080_MATRIX").expect("frozen test fixture path");
        assert_eq!(
            std::env::var("FLOW_080_MATRIX_REV").unwrap(),
            "ef008daa97fb97409c632f56b7a7afec6afc3a2b"
        );
        let fixture = StoreFixture::new();
        let path = fixture.path();
        std::fs::copy(frozen, &path).expect("copy the frozen test store");
        let mut before = Rows::at(&path);
        let old = before.state();
        assert_eq!(
            (
                old.nexus_version.major.0,
                old.nexus_version.subversion.0,
                old.nexus_version.revision.0
            ),
            (0, 80, 12)
        );
        assert!(!before.families["flow_nexus_metaflows"].is_empty());
        assert!(!before.families[super::OPTIONAL_KEPT_ANSWER_TABLE].is_empty());
        drop(fixture.configured_store());

        let mut after = Rows::at(&path);
        let new = after.state();
        assert_eq!(old.next_flow_number, new.next_flow_number);
        assert_eq!(new.nexus_version, super::FlowStoreState::writer());
        for family in [
            super::caller_only::REGISTRATION_TABLE,
            super::caller_only::RETURN_TABLE,
        ] {
            assert!(!before.catalog.contains_key(family));
            after
                .catalog
                .remove(family)
                .expect("the family was registered");
            assert!(
                after
                    .families
                    .remove(family)
                    .is_none_or(|rows| rows.is_empty())
            );
        }
        assert_eq!(before.catalog, after.catalog);
        assert_eq!(
            before.families.keys().collect::<Vec<_>>(),
            after.families.keys().collect::<Vec<_>>()
        );
        for (family, rows) in before.families {
            assert_eq!(&rows, &after.families[&family], "{family} rows changed");
        }
        drop(fixture.configured_store());
    }

    #[test]
    #[ignore = "FLOW_FORGET_081_MATRIX supplies the exact private 0.81 pre-upgrade Matrix"]
    fn forget_matrix_081_is_additive() {
        use super::{VersionsState, unregistration};
        use redb::{ReadableDatabase as _, ReadableTable as _, TableHandle as _};
        use std::{collections::BTreeMap, path::Path};

        type Rows = BTreeMap<String, Vec<u8>>;
        struct Snapshot {
            state: super::FlowStoreState,
            catalog: Rows,
            families: BTreeMap<String, Rows>,
        }
        impl Snapshot {
            fn read(path: &Path) -> Self {
                let database = redb::ReadOnlyDatabase::open(path).unwrap();
                let read = database.begin_read().unwrap();
                let catalog: Rows = read
                    .open_table(super::SEMA_CATALOG_TABLE)
                    .unwrap()
                    .iter()
                    .unwrap()
                    .map(|entry| {
                        let (key, value) = entry.unwrap();
                        (key.value().to_owned(), value.value().to_vec())
                    })
                    .collect();
                let mut families: BTreeMap<_, Rows> = read
                    .list_tables()
                    .unwrap()
                    .map(|table| table.name().to_owned())
                    .filter(|name| catalog.contains_key(name))
                    .map(|name| {
                        let table = read
                            .open_table(redb::TableDefinition::<String, &[u8]>::new(&name))
                            .unwrap();
                        let rows = table
                            .iter()
                            .unwrap()
                            .map(|entry| {
                                let (key, value) = entry.unwrap();
                                (key.value(), value.value().to_vec())
                            })
                            .collect();
                        (name, rows)
                    })
                    .collect();
                let state = families.remove("flow_nexus_state").unwrap();
                assert_eq!(state.len(), 1);
                let state = rkyv::from_bytes::<super::FlowStoreState, rkyv::rancor::Error>(
                    &state[super::STATE_KEY],
                )
                .unwrap();
                Self {
                    state,
                    catalog,
                    families,
                }
            }
        }

        let input = std::env::var_os("FLOW_FORGET_081_MATRIX").expect("exact .81 Matrix path");
        let fixture = StoreFixture::new();
        let path = fixture.path();
        std::fs::copy(input, &path).unwrap();
        let before = Snapshot::read(&path);
        let version = &before.state.nexus_version;
        assert_eq!(
            (version.major.0, version.subversion.0, version.revision.0),
            (0, 81, 0)
        );
        assert!(!before.families[super::caller_only::REGISTRATION_TABLE].is_empty());
        assert!(!before.catalog.contains_key(unregistration::TABLE));
        drop(fixture.configured_store());
        let mut after = Snapshot::read(&path);
        assert_eq!(after.state.nexus_version, super::FlowStoreState::writer());
        assert_eq!(after.state.next_flow_number, before.state.next_flow_number);
        assert!(after.catalog.remove(unregistration::TABLE).is_some());
        assert!(
            after
                .families
                .remove(unregistration::TABLE)
                .is_none_or(|rows| rows.is_empty())
        );
        assert_eq!(after.catalog, before.catalog);
        assert_eq!(after.families, before.families);
        drop(fixture.configured_store());
    }

    /// Rewrites the Flow version a store's state names as its last writer.
    fn stamp_writer_version(
        path: &std::path::Path,
        stamp: impl FnOnce(&mut crate::generated::memory::NexusVersion),
    ) {
        use redb::ReadableTable as _;
        let database = redb::Database::open(path).expect("store opens directly");
        let write = database.begin_write().expect("state transaction starts");
        {
            let mut table = write
                .open_table(super::FLOW_STATE_RAW_TABLE)
                .expect("state table opens");
            let mut state = rkyv::from_bytes::<super::FlowStoreState, rkyv::rancor::Error>(
                table
                    .get(super::STATE_KEY.to_owned())
                    .expect("state reads")
                    .expect("state is present")
                    .value(),
            )
            .expect("state decodes");
            stamp(&mut state.nexus_version);
            let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&state).expect("state encodes");
            table
                .insert(super::STATE_KEY.to_owned(), bytes.as_slice())
                .expect("state writes");
        }
        write.commit().expect("state commits");
    }

    /// A store the serving Flow 0.72.6 wrote is of another Matrix format:
    /// each open refuses it typed, naming its writer, before any write, and
    /// leaves it byte for byte, with no copy beside it.
    #[test]
    fn a_store_of_an_earlier_format_is_refused_and_left_byte_for_byte() {
        use crate::generated::memory::{Major, NexusVersion, Revision, Subversion};
        let fixture = StoreFixture::new();
        fixture.configured();
        drop(fixture.configured_store());
        let serving = NexusVersion {
            major: Major(0),
            subversion: Subversion(72),
            revision: Revision(6),
        };
        let stamped = serving.clone();
        stamp_writer_version(&fixture.path(), move |version| *version = stamped);
        let path = fixture.path();
        let before = std::fs::read(&path).expect("earlier store reads");
        let entries = directory_entries(&path);
        let other_format = |error: super::StoreError| match error {
            super::StoreError::OtherMatrixFormat {
                path: refused,
                writer,
            } => {
                assert_eq!(refused, path.display().to_string());
                assert_eq!(writer, Some(serving.clone()));
            }
            other => panic!("an earlier format is refused as one: {other:?}"),
        };
        other_format(ConfigurationOnlyStore::open(&path).err().expect("refused"));
        other_format(FlowStore::open_configured(&path).err().expect("refused"));
        assert_eq!(std::fs::read(&path).expect("earlier store rereads"), before);
        assert_eq!(directory_entries(&path), entries, "no copy is left");
    }

    /// A revision leaves the Matrix format as it is: a store another
    /// revision of this Flow's subversion wrote reopens.
    #[test]
    fn a_store_of_this_format_reopens_whatever_its_revision() {
        let fixture = StoreFixture::new();
        fixture.configured();
        drop(fixture.configured_store());
        stamp_writer_version(&fixture.path(), |version| {
            version.revision.0 += 7;
        });
        FlowStore::open_configured(&fixture.path()).expect("its own format reopens");
    }

    /// Drops one family from a Matrix, catalog entry and table.
    fn drop_family(path: &std::path::Path, table: &str) {
        let database = redb::Database::open(path).expect("store opens raw");
        let write = database.begin_write().expect("write starts");
        {
            let mut catalog = write
                .open_table(super::SEMA_CATALOG_TABLE)
                .expect("catalog opens");
            assert!(catalog.remove(table).expect("entry removes").is_some());
        }
        write
            .delete_table(redb::TableDefinition::<String, &[u8]>::new(table))
            .expect("family table drops");
        write.commit().expect("strip commits");
    }

    /// Drops the rows of a family a Matrix holds under the given record keys.
    fn drop_rows(path: &std::path::Path, table: &str, keys: &[&str]) {
        let database = redb::Database::open(path).expect("store opens raw");
        let write = database.begin_write().expect("write starts");
        {
            let mut rows = write
                .open_table(redb::TableDefinition::<String, &[u8]>::new(table))
                .expect("family table opens");
            for key in keys {
                assert!(
                    rows.remove((*key).to_owned())
                        .expect("row removes")
                        .is_some(),
                    "{table} holds {key}"
                );
            }
        }
        write.commit().expect("strip commits");
    }

    /// What a Memory holds once opened: every wait at its seed, the ancestry
    /// limit and the readiness line window at theirs, and the default text of
    /// a Task's reminder.
    fn assert_seeded_launch_configuration(
        waits: Vec<meta_signal_flow::StepWait>,
        limit: meta_signal_flow::AncestorBound,
        lines: meta_signal_flow::LineBound,
        text: meta_signal_flow::TaskReminderText,
    ) {
        use super::NamesWaitRow as _;
        let expected = <meta_signal_flow::WaitName as super::NamesWaitRow>::EVERY
            .into_iter()
            .map(|wait_name| {
                let milliseconds = wait_name.seeded_milliseconds();
                meta_signal_flow::StepWait {
                    wait_name,
                    duration: meta_signal_flow::Duration(milliseconds),
                }
            })
            .collect::<Vec<_>>();
        assert_eq!(waits, expected);
        assert_eq!(
            waits.iter().map(|wait| wait.duration.0).collect::<Vec<_>>(),
            vec![30_000, 5_000, 30_000, 30_000, 10_000, 30_000, 5_000, 1_000]
        );
        assert_eq!(limit, meta_signal_flow::AncestorBound(64));
        assert_eq!(lines, meta_signal_flow::LineBound(50));
        assert_eq!(
            text,
            meta_signal_flow::TaskReminderText(
                "The task to {faculty} has no Done after {minutes} minutes.".into()
            )
        );
    }

    /// A Matrix an earlier Flow wrote, `older` of it made as that Flow left
    /// it, opens running and for configuration only, holds the seeds after
    /// each, and is stamped with this Flow's version.
    fn an_older_matrix_opens_and_holds_the_seeds(older: impl Fn(&std::path::Path), name: &str) {
        use super::VersionsState as _;
        let fixture = StoreFixture::new();
        fixture.configured();
        drop(fixture.configured_store());
        let path = fixture.path();

        older(&path);
        let running = FlowStore::open_configured(&path)
            .unwrap_or_else(|error| panic!("a {name} Matrix opens running: {error}"));
        let snapshot = running
            .configuration_snapshot()
            .expect("snapshot reads")
            .expect("configured");
        assert_seeded_launch_configuration(
            snapshot.configured_waits.0,
            snapshot.configured_ancestry_limit.0,
            snapshot.configured_readiness_lines.0,
            snapshot.task_reminder_text,
        );
        drop(running);
        assert_eq!(
            read_state(&path).nexus_version,
            super::FlowStoreState::writer()
        );

        older(&path);
        let only = ConfigurationOnlyStore::open(&path)
            .unwrap_or_else(|error| panic!("a {name} Matrix opens for configuration: {error}"));
        let families = only
            .configuration_snapshot()
            .expect("snapshot reads")
            .expect("configured");
        assert_seeded_launch_configuration(
            families.waits,
            families.ancestry_limit,
            families.readiness_lines,
            families.task_reminder_text,
        );
        drop(only);
    }

    /// A Matrix Flow 0.93 wrote holds every family this Flow does but the
    /// waits, the ancestry limit and the readiness line window: each open,
    /// running or for configuration only, registers them and writes their
    /// seeds, and stamps the Matrix with this Flow's version.
    #[test]
    fn a_0_93_matrix_without_the_launch_families_opens_and_holds_the_seeds() {
        use crate::generated::memory::{Major, NexusVersion, Revision, Subversion};
        an_older_matrix_opens_and_holds_the_seeds(
            |path| {
                drop_family(path, super::OPTIONAL_WAIT_TABLE);
                drop_family(path, super::OPTIONAL_ANCESTRY_TABLE);
                drop_family(path, super::OPTIONAL_READINESS_TABLE);
                drop_family(path, super::OPTIONAL_TASK_REMINDER_TABLE);
                stamp_writer_version(path, |version| {
                    *version = NexusVersion {
                        major: Major(0),
                        subversion: Subversion(93),
                        revision: Revision(15),
                    };
                });
            },
            "0.93",
        );
    }

    /// A Matrix Flow 0.94 wrote holds the waits of AgentStart and PaneReady
    /// and the ancestry limit, and none of the six later waits nor the
    /// readiness line window: each open, running or for configuration only,
    /// seeds what it lacks, keeps the two waits it holds, and stamps the
    /// Matrix with this Flow's version.
    #[test]
    fn a_0_94_matrix_without_the_later_waits_and_the_readiness_lines_opens_and_holds_the_seeds() {
        use crate::generated::memory::{Major, NexusVersion, Revision, Subversion};
        an_older_matrix_opens_and_holds_the_seeds(
            |path| {
                drop_rows(
                    path,
                    super::OPTIONAL_WAIT_TABLE,
                    &[
                        "herdr-reply",
                        "curriculum-exchange",
                        "pane-title",
                        "agent-rest",
                        "prompt-submission",
                        "pane-render",
                    ],
                );
                drop_family(path, super::OPTIONAL_READINESS_TABLE);
                drop_family(path, super::OPTIONAL_TASK_REMINDER_TABLE);
                stamp_writer_version(path, |version| {
                    *version = NexusVersion {
                        major: Major(0),
                        subversion: Subversion(94),
                        revision: Revision(10),
                    };
                });
            },
            "0.94",
        );
    }

    /// A Matrix Flow 0.96 wrote holds every family this Flow does but the text
    /// of a Task's reminder: each open, running or for configuration only,
    /// registers it and writes its seed, and stamps the Matrix with this
    /// Flow's version.
    #[test]
    fn a_0_96_matrix_without_the_task_reminder_text_opens_and_holds_the_seed() {
        use crate::generated::memory::{Major, NexusVersion, Revision, Subversion};
        an_older_matrix_opens_and_holds_the_seeds(
            |path| {
                drop_family(path, super::OPTIONAL_TASK_REMINDER_TABLE);
                stamp_writer_version(path, |version| {
                    *version = NexusVersion {
                        major: Major(0),
                        subversion: Subversion(96),
                        revision: Revision(1),
                    };
                });
            },
            "0.96",
        );
    }

    /// A Matrix Flow 0.94 wrote that holds a wait Configure declared keeps it
    /// across the open: only the waits it lacks are seeded.
    #[test]
    fn a_0_94_matrix_keeps_the_wait_it_declared() {
        use crate::generated::memory::{Major, NexusVersion, Revision, Subversion};
        let fixture = StoreFixture::new();
        fixture.configured();
        {
            let store = fixture.configured_store();
            store
                .configure_change(meta_signal_flow::ConfigurationChange::Wait(
                    meta_signal_flow::StepWait {
                        wait_name: meta_signal_flow::WaitName::AgentStart,
                        duration: meta_signal_flow::Duration(45_000),
                    },
                ))
                .expect("a wait is declared");
        }
        let path = fixture.path();
        drop_rows(
            &path,
            super::OPTIONAL_WAIT_TABLE,
            &["herdr-reply", "pane-title"],
        );
        drop_family(&path, super::OPTIONAL_READINESS_TABLE);
        drop_family(&path, super::OPTIONAL_TASK_REMINDER_TABLE);
        stamp_writer_version(&path, |version| {
            *version = NexusVersion {
                major: Major(0),
                subversion: Subversion(94),
                revision: Revision(10),
            };
        });
        let running = FlowStore::open_configured(&path).expect("a 0.94 Matrix opens");
        let waits = running
            .configuration_snapshot()
            .expect("snapshot reads")
            .expect("configured")
            .configured_waits
            .0;
        let held = |name: meta_signal_flow::WaitName| {
            waits
                .iter()
                .find(|wait| wait.wait_name == name)
                .map(|wait| wait.duration.0)
        };
        assert_eq!(held(meta_signal_flow::WaitName::AgentStart), Some(45_000));
        assert_eq!(held(meta_signal_flow::WaitName::HerdrReply), Some(30_000));
        assert_eq!(held(meta_signal_flow::WaitName::PaneTitle), Some(10_000));
        assert_eq!(waits.len(), 8);
    }

    fn read_state(path: &std::path::Path) -> super::FlowStoreState {
        use redb::ReadableDatabase as _;
        let database = redb::ReadOnlyDatabase::open(path).expect("store opens read-only");
        let read = database.begin_read().expect("read starts");
        let table = read
            .open_table(super::FLOW_STATE_RAW_TABLE)
            .expect("state table opens");
        let value = table
            .get(super::STATE_KEY.to_owned())
            .expect("state reads")
            .expect("state is present");
        rkyv::from_bytes::<super::FlowStoreState, rkyv::rancor::Error>(value.value())
            .expect("state decodes")
    }

    /// A Memory v3 store holding a family under the identity an earlier
    /// Flow registered it with, the 0.51 metaflow family, is refused before
    /// anything is written: no family is upgraded on open.
    #[test]
    fn a_family_under_an_earlier_identity_is_refused_not_upgraded() {
        let fixture = StoreFixture::new();
        fixture.configured();
        drop(fixture.configured_store());
        let path = fixture.path();
        {
            let database = redb::Database::open(&path).expect("store opens directly");
            let write = database.begin_write().expect("catalog transaction starts");
            {
                let mut catalog = write
                    .open_table(super::SEMA_CATALOG_TABLE)
                    .expect("catalog opens");
                catalog
                    .remove("flow_nexus_metaflows")
                    .expect("metaflow family removes");
            }
            let _ = write.delete_table(redb::TableDefinition::<String, &[u8]>::new(
                "flow_nexus_metaflows",
            ));
            write.commit().expect("catalog commits");
        }
        {
            #[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone)]
            struct EarlierMetaflow {
                key: String,
            }
            impl EngineRecord for EarlierMetaflow {
                fn record_key(&self) -> sema_engine::RecordKey {
                    sema_engine::RecordKey::new(self.key.clone())
                }
            }
            let mut engine = Engine::open(EngineOpen::new(
                &path,
                SchemaVersion::new(super::FLOW_SCHEMA_VERSION),
            ))
            .expect("store opens");
            engine
                .register_table(TableDescriptor::<EarlierMetaflow>::new(
                    TableName::new("flow_nexus_metaflows"),
                    FamilyName::new("flow-nexus-metaflow"),
                    SchemaHash::for_label("flow-nexus-metaflow-v6"),
                ))
                .expect("the earlier metaflow family registers");
        }
        let before = std::fs::read(&path).expect("store reads");
        for refused in [
            ConfigurationOnlyStore::open(&path).err(),
            FlowStore::open_configured(&path).err(),
        ] {
            assert!(
                matches!(
                    &refused,
                    Some(super::StoreError::UnrecognizedMemory { reason, .. })
                        if reason.contains("flow_nexus_metaflows")
                ),
                "{refused:?}"
            );
        }
        assert_eq!(std::fs::read(&path).expect("store rereads"), before);
    }

    /// Every earlier family identity the guard's catalog walk still names,
    /// by table: the identities the removed upgrades once took to current.
    fn earlier_family_identities() -> Vec<(&'static str, &'static str, SchemaHash)> {
        use super::leave_out_upgrade::NamesMetaflowDeclarationV6 as _;
        use super::living_upgrade::NamesIdentityBeforeLiving as _;
        let mut identities = vec![
            (
                "flow_nexus_flow_events",
                super::events::FLOW_EVENT_FAMILY,
                SchemaHash::for_label("flow-nexus-flow-events-v5"),
            ),
            (
                "flow_nexus_launch_outcomes",
                "flow-nexus-launch-outcome",
                SchemaHash::for_label(super::reap_upgrade::LAUNCH_OUTCOME_SCHEMA_V9),
            ),
            (
                "flow_nexus_launch_outcomes",
                "flow-nexus-launch-outcome",
                SchemaHash::for_label(super::recovery_upgrade::LAUNCH_OUTCOME_SCHEMA_V10),
            ),
            (
                super::successor::SUCCESSOR_INTENT_TABLE_NAME.as_str(),
                super::successor::SUCCESSOR_INTENT_FAMILY,
                SchemaHash::for_label("flow-nexus-successor-intent-v3"),
            ),
            (
                super::successor::SUCCESSOR_INTENT_TABLE_NAME.as_str(),
                super::successor::SUCCESSOR_INTENT_FAMILY,
                SchemaHash::for_label(super::successor_upgrade::SUCCESSOR_INTENT_SCHEMA_V4),
            ),
            (
                super::OPTIONAL_ORDERED_REPLACEMENT_TABLE,
                super::ordered_replacement::ORDERED_REPLACEMENT_FAMILY,
                SchemaHash::for_label(super::refresh_caller_upgrade::ORDERED_REPLACEMENT_SCHEMA_V1),
            ),
            (
                "flow_nexus_meta_metaflow_configuration",
                super::metaflow_declaration::META_METAFLOW_CONFIGURATION_FAMILY,
                SchemaHash::for_label(super::effort_upgrade::SCHEMA_V7),
            ),
            (
                "flow_nexus_meta_metaflow_configuration",
                super::metaflow_declaration::META_METAFLOW_CONFIGURATION_FAMILY,
                SchemaHash::for_label(super::effort_upgrade::SCHEMA_V8),
            ),
            {
                let (family, schema_hash) = FlowStore::metaflow_declaration_v6_identity();
                (
                    "flow_nexus_meta_metaflow_configuration",
                    family,
                    schema_hash,
                )
            },
            (
                super::delivery_attempt_upgrade::TABLE,
                super::delivery_attempt_upgrade::FAMILY,
                SchemaHash::for_label(super::delivery_attempt_upgrade::SCHEMA_V10),
            ),
        ];
        let handover_family =
            FlowStore::current_flow_family_identity(super::OPTIONAL_HANDOVER_TABLE)
                .expect("the handover family is current")
                .0;
        for label in [
            "flow-nexus-handover-configuration-v1",
            "flow-nexus-handover-configuration-v2",
        ] {
            identities.push((
                super::OPTIONAL_HANDOVER_TABLE,
                handover_family,
                SchemaHash::for_label(label),
            ));
        }
        for table in [
            "flow_nexus_metaflows",
            "flow_nexus_address_holds",
            "flow_nexus_queue_delivery_requests",
            "flow_nexus_queue_delivery_attempts",
            "flow_nexus_send_calls",
            "flow_nexus_send_outcomes",
            "flow_nexus_meta_nexus_configuration",
        ] {
            let (family, schema_hash) = FlowStore::identity_before_living(table)
                .expect("the walk names this table's 0.54.2 identity");
            identities.push((table, family, schema_hash));
        }
        for table in [
            "flow_nexus_deliver_calls",
            "flow_nexus_send_calls",
            "flow_nexus_send_outcomes",
        ] {
            use super::delivery_cursor_upgrade::NamesIdentityBeforeNoCursor as _;
            let (family, schema_hash) = FlowStore::identity_before_no_cursor(table)
                .expect("the walk names this table's 0.78 identity");
            identities.push((table, family, schema_hash));
        }
        for table in [
            super::metaflow_declaration::META_METAFLOW_CONFIGURATION_TABLE_NAME.as_str(),
            super::FLOW_LAUNCH_ATTEMPT_TABLE_NAME.as_str(),
            super::FLOW_LAUNCH_OUTCOME_TABLE_NAME.as_str(),
            super::ordered_replacement::ORDERED_REPLACEMENT_TABLE_NAME.as_str(),
            super::unbegun_launch::TABLE,
            super::launch_reservation_owner::CLAIM_TABLE,
            super::launch_no_pane::TABLE,
            super::native_absence::TABLE,
        ] {
            use super::feature_name_upgrade::NamesIdentityBeforeFeatureNames as _;
            let (family, schema_hash) = FlowStore::identity_before_feature_names(table)
                .expect("the walk names this table's 0.79 identity");
            identities.push((table, family, schema_hash));
        }
        for table in [
            "flow_nexus_launch_outcomes",
            "flow_nexus_launch_claim_attempts",
            "flow_nexus_launches_without_panes",
            "flow_nexus_native_absences",
            "flow_nexus_deliver_calls",
            "flow_nexus_send_outcomes",
            "flow_nexus_send_calls",
            "flow_nexus_logical_delivery_current",
            "flow_nexus_logical_delivery_events",
        ] {
            use super::refusal_shape_upgrade::NamesIdentityBeforeRefusalShape as _;
            let (family, schema_hash) = FlowStore::identity_before_refusal_shape(table)
                .expect("the walk names this table's 0.92 identity");
            identities.push((table, family, schema_hash));
        }
        for table in [
            super::faculties::TABLE,
            super::metaflow_declaration::META_METAFLOW_CONFIGURATION_TABLE_NAME.as_str(),
        ] {
            use super::faculty_struct_upgrade::NamesIdentityBeforeFacultyStruct as _;
            let (family, schema_hash) = FlowStore::identity_before_faculty_struct(table)
                .expect("the walk names this table's 0.95 identity");
            identities.push((table, family, schema_hash));
        }
        identities
    }

    /// A store this format wrote, holding one family, with a row in it,
    /// under an identity an earlier Flow gave it, is refused by each open
    /// as unrecognized, naming the family, before anything is written: its
    /// bytes and its directory, sidecars included, are unchanged right after
    /// each refusal. The guard reads it with a read-only database alone; no
    /// writable Engine open and no registration is reached, so no
    /// family-identity mismatch inside the Engine is relied on. Nothing
    /// upgrades the family, and the store is not claimed compatible.
    #[test]
    fn a_store_of_this_format_holding_an_earlier_family_identity_is_refused_before_any_write() {
        #[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone)]
        struct EarlierRow {
            key: String,
        }
        impl EngineRecord for EarlierRow {
            fn record_key(&self) -> sema_engine::RecordKey {
                sema_engine::RecordKey::new(self.key.clone())
            }
        }
        for (table, family, schema_hash) in earlier_family_identities() {
            let fixture = StoreFixture::new();
            fixture.configured();
            drop(fixture.configured_store());
            let path = fixture.path();
            {
                let database = redb::Database::open(&path).expect("store opens directly");
                let write = database.begin_write().expect("catalog transaction starts");
                {
                    let mut catalog = write
                        .open_table(super::SEMA_CATALOG_TABLE)
                        .expect("catalog opens");
                    catalog.remove(table).expect("the current family removes");
                }
                let _ = write.delete_table(redb::TableDefinition::<String, &[u8]>::new(table));
                write.commit().expect("catalog commits");
            }
            {
                let mut engine = Engine::open(EngineOpen::new(
                    &path,
                    SchemaVersion::new(super::FLOW_SCHEMA_VERSION),
                ))
                .expect("store opens");
                let earlier = engine
                    .register_table(TableDescriptor::<EarlierRow>::new(
                        TableName::new(table),
                        FamilyName::new(family),
                        schema_hash,
                    ))
                    .expect("the earlier family registers");
                engine
                    .assert(sema_engine::Assertion::new(
                        earlier,
                        EarlierRow {
                            key: "earlier-row".into(),
                        },
                    ))
                    .expect("an earlier row is written");
            }
            let before = std::fs::read(&path).expect("store reads");
            let inventory = directory_inventory(&path);
            type Opener = fn(&std::path::Path) -> Option<super::StoreError>;
            let openers: [(&str, Opener); 2] = [
                ("the configuration open", |path| {
                    ConfigurationOnlyStore::open(path).err()
                }),
                ("the running open", |path| {
                    FlowStore::open_configured(path).err()
                }),
            ];
            for (opener, open) in openers {
                let refused = open(&path);
                assert!(
                    matches!(
                        &refused,
                        Some(super::StoreError::UnrecognizedMemory { reason, .. })
                            if reason.contains(table)
                    ),
                    "{table} {family}: {opener} refuses before writing, not {refused:?}"
                );
                assert_eq!(
                    std::fs::read(&path).expect("store rereads"),
                    before,
                    "{table} {family}: {opener} wrote nothing"
                );
                assert_eq!(
                    directory_inventory(&path),
                    inventory,
                    "{table} {family}: {opener} left no copy or sidecar"
                );
            }
        }
    }

    /// The request policy rows a store holds, read apart from any Flow open.
    fn request_policy_rows(
        path: &std::path::Path,
    ) -> Vec<super::StoredMetaRequestPolicyConfiguration> {
        use super::DescribesRequestPolicyTable as _;
        let descriptor = super::StoredMetaRequestPolicyConfiguration::descriptor();
        let mut engine = Engine::open(
            EngineOpen::new(path, SchemaVersion::new(super::FLOW_SCHEMA_VERSION))
                .with_family(&descriptor),
        )
        .expect("request policy inspection opens");
        let table = engine
            .register_table(descriptor)
            .expect("request policy table registers");
        engine
            .match_records(QueryPlan::all(table))
            .expect("request policy reads")
            .records()
            .to_vec()
    }

    /// The same-format refusal the request-id migration process test ended
    /// with, kept apart from it: a store of this format whose request
    /// policy row is malformed (no draw) fails each open, and the row is
    /// left as it was, with no staged copy beside the store.
    #[test]
    fn a_malformed_request_policy_row_fails_each_open_and_is_left_unchanged() {
        let fixture = StoreFixture::new();
        fixture.configured();
        let malformed = vec![super::StoredMetaRequestPolicyConfiguration {
            draw_bound: meta_signal_flow::DrawBound(0),
            try_bound: meta_signal_flow::TryBound(3),
        }];
        {
            let store = fixture.configured_store();
            FlowStore::replace_configuration_family(
                &store.engine,
                store.meta_configuration_tables.request_policy,
                malformed.clone(),
            )
            .expect("the test seam writes the malformed policy row");
        }
        let path = fixture.path();
        assert_eq!(request_policy_rows(&path), malformed);
        assert!(
            matches!(
                FlowStore::open_configured(&path).err(),
                Some(super::StoreError::StateInvariant)
            ),
            "the running open fails on the malformed policy"
        );
        assert!(
            matches!(
                ConfigurationOnlyStore::open(&path).err(),
                Some(super::StoreError::StateInvariant)
            ),
            "the configuration open fails on the malformed policy"
        );
        assert_eq!(
            request_policy_rows(&path),
            malformed,
            "a failed open leaves the malformed policy row unchanged"
        );
        assert!(fixture.staged_copies().is_empty(), "no staged copy is left");
    }

    #[test]
    fn configuration_only_refuses_corrupt_bytes_without_changing_them() {
        let fixture = StoreFixture::new();
        let path = fixture.path();
        let malformed = b"not a redb Flow Memory";
        std::fs::write(&path, malformed).expect("malformed occupant written");

        assert!(matches!(
            ConfigurationOnlyStore::open(&path),
            Err(super::StoreError::UnrecognizedMemory { .. })
        ));
        assert_eq!(
            std::fs::read(&path).expect("malformed bytes reread"),
            malformed
        );
    }

    #[test]
    fn configuration_only_refuses_a_foreign_schema_v2_store_without_changing_it() {
        let fixture = StoreFixture::new();
        let path = fixture.path();
        let mut engine = Engine::open(EngineOpen::new(
            &path,
            SchemaVersion::new(super::FLOW_SCHEMA_VERSION),
        ))
        .expect("foreign schema-v2 store opens");
        engine
            .register_table(TableDescriptor::<super::FlowRecord>::new(
                super::FLOW_TABLE_NAME,
                FamilyName::new("flow-nexus-flow"),
                SchemaHash::for_label("flow-nexus-flow-v5"),
            ))
            .expect("foreign occupant has one unrelated Flow family");
        drop(engine);
        let before = std::fs::read(&path).expect("foreign store bytes read");

        assert!(matches!(
            ConfigurationOnlyStore::open(&path),
            Err(super::StoreError::UnrecognizedMemory { .. })
        ));
        assert_eq!(std::fs::read(&path).expect("foreign bytes reread"), before);
    }

    #[test]
    fn configuration_only_refuses_an_unrecognized_family_before_engine_open() {
        let fixture = StoreFixture::new();
        let path = fixture.path();
        drop(ConfigurationOnlyStore::open(&path).expect("fresh Flow Memory opens"));

        let mut engine = Engine::open(EngineOpen::new(
            &path,
            SchemaVersion::new(super::FLOW_SCHEMA_VERSION),
        ))
        .expect("recognized Flow Memory reopens for fixture setup");
        engine
            .register_table(TableDescriptor::<super::FlowRecord>::new(
                TableName::new("unrecognized_flows"),
                FamilyName::new("unrecognized-flow"),
                SchemaHash::for_label("unrecognized-flow-v1"),
            ))
            .expect("foreign family is planted");
        drop(engine);
        let before = std::fs::read(&path).expect("foreign family bytes read");

        assert!(matches!(
            ConfigurationOnlyStore::open(&path),
            Err(super::StoreError::UnrecognizedMemory { .. })
        ));
        assert_eq!(
            std::fs::read(&path).expect("foreign family bytes reread"),
            before,
            "unrecognized catalog entries are rejected before Engine stamps the file"
        );
    }

    #[test]
    fn configuration_only_refuses_a_different_engine_layout_without_changing_it() {
        let fixture = StoreFixture::new();
        let path = fixture.path();
        drop(ConfigurationOnlyStore::open(&path).expect("fresh Flow Memory opens"));

        let database = redb::Database::open(&path).expect("recognized fixture opens directly");
        let write = database
            .begin_write()
            .expect("layout fixture transaction starts");
        {
            let mut counters = write
                .open_table(super::SEMA_ENGINE_COUNTERS_TABLE)
                .expect("engine counters open");
            let foreign_layout =
                rkyv::to_bytes::<rkyv::rancor::Error>(&(super::FLOW_ENGINE_STORAGE_LAYOUT + 1))
                    .expect("foreign layout encodes with the engine counter representation");
            counters
                .insert(
                    super::SEMA_ENGINE_STORAGE_LAYOUT_KEY,
                    foreign_layout.as_slice(),
                )
                .expect("foreign layout is planted");
        }
        write.commit().expect("foreign layout commits");
        drop(database);
        let before = std::fs::read(&path).expect("foreign layout bytes read");

        assert!(matches!(
            ConfigurationOnlyStore::open(&path),
            Err(super::StoreError::UnrecognizedMemory { .. })
        ));
        assert_eq!(
            std::fs::read(&path).expect("foreign layout bytes reread"),
            before,
            "a different Sema Engine layout is rejected without repair or restamping"
        );
    }

    #[test]
    fn configured_policy_is_recovered_from_the_same_store() {
        let fixture = StoreFixture::new();
        let store = fixture.store();
        let endpoint = |name: &str| meta_signal_flow::CodexEndpoint {
            client_path: flow_ethos::ClientPath(format!("/opt/{name}-client")),
            home: flow_ethos::Home(format!("/srv/{name}")),
            control_socket_path: flow_ethos::ControlSocketPath(format!("/srv/{name}/control.sock")),
            model_name_vector: vec![flow_ethos::ModelName(format!("{name}-model"))],
        };
        let configuration = Configuration {
            ordinary_socket_path: "/tmp/ordinary-test.sock".into(),
            meta_socket_path: "/tmp/meta-test.sock".into(),
            source_root: "/srv/source".into(),
            stable_codex: endpoint("stable"),
            next_codex: endpoint("next"),
            harness_profile_vector: vec![meta_signal_flow::HarnessProfile {
                harness_kind: signal_flow::HarnessKind::Codex,
                command_sigil_vector: vec![flow_ethos::CommandSigil("/".into())],
                interrupt_keys: flow_ethos::InterruptKeys(vec![flow_ethos::KeyName("esc".into())]),
                submit_keys: flow_ethos::SubmitKeys(Vec::new()),
            }],
            meta_aspects: vec![signal_flow::Aspect::Psyche, signal_flow::Aspect::Mind],
            message_nexus_path: "/opt/message-nexus".into(),
        };
        store
            .configure(configuration.clone())
            .expect("policy persists");
        drop(store);
        let store = fixture.store();
        assert_eq!(
            store.configuration().expect("policy recovers"),
            configuration
        );
        let runtime = store.runtime_configuration().expect("runtime recovers");
        assert_eq!(runtime.source_root.0, "/srv/source");
        assert_eq!(
            runtime.next_codex.0.control_socket_path.0,
            "/srv/next/control.sock"
        );
        assert_eq!(
            runtime.stable_codex.0.model_name_vector,
            vec![flow_ethos::ModelName("stable-model".into())]
        );
    }

    #[test]
    fn active_flow_resolves_to_its_daemon_owned_codex_session() {
        let fixture = StoreFixture::new();
        let store = fixture.store();
        let flow_id = fixture.start(&store);
        let Output::RecipientResolved(node) = store
            .apply(Input::ResolveRecipient(
                signal_flow::RecipientResolutionRequest(flow_ethos::FlowId(flow_id.clone())),
            ))
            .expect("identity resolves")
        else {
            panic!("active flow must resolve")
        };
        assert_eq!(node.flow_id.0, flow_id);
        assert_eq!(node.session_id, signal_flow::SessionId("thread-1".into()));
        assert_eq!(node.harness_kind, signal_flow::HarnessKind::Codex);
        assert!(matches!(
            node.endpoint_selection,
            signal_flow::EndpointSelection::Available(signal_flow::Available_Data {
                route_readiness: signal_flow::RouteReadiness::Parked,
                ..
            })
        ));
        assert_eq!(
            node.herdr_route_selection,
            signal_flow::HerdrRouteSelection::Unavailable
        );
    }

    #[test]
    fn registered_existing_flow_resolves_without_a_new_launch() {
        let fixture = StoreFixture::new();
        let store = fixture.store();
        let node = signal_flow::FlowNode {
            flow_id: flow_ethos::FlowId("da1e3f".into()),
            session_id: signal_flow::SessionId("claude-session".into()),
            harness_kind: signal_flow::HarnessKind::Claude,
            endpoint_selection: signal_flow::EndpointSelection::Unavailable,
            herdr_route_selection: signal_flow::HerdrRouteSelection::Available(
                signal_flow::HerdrRoute {
                    herdr_session_name: signal_flow::HerdrSessionName("messaging-build".into()),
                    herdr_agent_name: signal_flow::HerdrAgentName("recipient".into()),
                    herdr_pane_id: signal_flow::HerdrPaneId("w1:p2".into()),
                    herdr_terminal_id: signal_flow::HerdrTerminalId("term-current".into()),
                },
            ),
            origin: signal_flow::Origin::Flow(signal_flow::FlowOrigin {
                flow_id: flow_ethos::FlowId("da1e3f".into()),
                session_id: signal_flow::SessionId("claude-session".into()),
            }),
            flow_lifecycle: signal_flow::FlowLifecycle::Active,
        };
        store
            .register_flow(node.clone())
            .expect("registration persists");
        drop(store);
        assert_eq!(
            fixture
                .store()
                .apply(Input::ResolveRecipient(
                    signal_flow::RecipientResolutionRequest(flow_ethos::FlowId("da1e3f".into()))
                ))
                .unwrap(),
            Output::RecipientResolved(node)
        );
    }

    fn pane_node(flow_id: &str, pane: &str) -> signal_flow::FlowNode {
        signal_flow::FlowNode {
            flow_id: flow_ethos::FlowId(flow_id.into()),
            session_id: signal_flow::SessionId(format!("{flow_id}-session")),
            harness_kind: signal_flow::HarnessKind::Claude,
            endpoint_selection: signal_flow::EndpointSelection::Unavailable,
            herdr_route_selection: signal_flow::HerdrRouteSelection::Available(
                signal_flow::HerdrRoute {
                    herdr_session_name: signal_flow::HerdrSessionName("messaging-build".into()),
                    herdr_agent_name: signal_flow::HerdrAgentName(format!("agent-{pane}")),
                    herdr_pane_id: signal_flow::HerdrPaneId(pane.into()),
                    herdr_terminal_id: signal_flow::HerdrTerminalId(format!("terminal-{pane}")),
                },
            ),
            origin: signal_flow::Origin::Flow(signal_flow::FlowOrigin {
                flow_id: flow_ethos::FlowId("field-owner".into()),
                session_id: signal_flow::SessionId("messaging-build".into()),
            }),
            flow_lifecycle: signal_flow::FlowLifecycle::Pending,
        }
    }

    #[test]
    fn a_role_is_kept_with_its_binding_and_a_different_one_conflicts() {
        let fixture = StoreFixture::new();
        let store = fixture.store();
        let role = signal_flow::CallerIdentity {
            flow_id: flow_ethos::FlowId("psyche-high".into()),
            aspect: Aspect::Psyche,
            model_name: flow_ethos::ModelName("claude-opus-5-5".into()),
        };
        let node = pane_node("psyche-high", "w1:p3");
        assert!(matches!(
            store
                .register_flow_in_role(node.clone(), role.clone())
                .unwrap(),
            super::FlowRegistration::Registered(_)
        ));
        assert_eq!(store.role("psyche-high").unwrap(), Some(role.clone()));
        assert_eq!(
            store
                .flows_in_pane("messaging-build", "w1:p3")
                .unwrap()
                .into_iter()
                .map(|node| node.flow_id.0)
                .collect::<Vec<_>>(),
            vec!["psyche-high".to_string()]
        );
        let mut other = role;
        other.model_name = flow_ethos::ModelName("claude-sonnet".into());
        assert_eq!(
            store.register_flow_in_role(node, other).unwrap(),
            super::FlowRegistration::ConflictingBinding
        );
    }

    #[test]
    fn conflicting_session_or_route_cannot_replace_a_binding() {
        let fixture = StoreFixture::new();
        let store = fixture.store();
        let node = signal_flow::FlowNode {
            flow_id: flow_ethos::FlowId("da1e3f".into()),
            session_id: signal_flow::SessionId("da1e3f9d-full".into()),
            harness_kind: signal_flow::HarnessKind::Claude,
            endpoint_selection: signal_flow::EndpointSelection::Unavailable,
            herdr_route_selection: signal_flow::HerdrRouteSelection::Available(
                signal_flow::HerdrRoute {
                    herdr_session_name: signal_flow::HerdrSessionName("messaging-build".into()),
                    herdr_agent_name: signal_flow::HerdrAgentName("recipient".into()),
                    herdr_pane_id: signal_flow::HerdrPaneId("w1:p2".into()),
                    herdr_terminal_id: signal_flow::HerdrTerminalId("term-current".into()),
                },
            ),
            origin: signal_flow::Origin::Flow(signal_flow::FlowOrigin {
                flow_id: flow_ethos::FlowId("da1e3f".into()),
                session_id: signal_flow::SessionId("da1e3f9d-full".into()),
            }),
            flow_lifecycle: signal_flow::FlowLifecycle::Active,
        };
        assert!(matches!(
            store.register_flow(node.clone()).unwrap(),
            super::FlowRegistration::Registered(_)
        ));
        let mut conflicting_session = node.clone();
        conflicting_session.session_id = signal_flow::SessionId("da1e3f9d-replaced".into());
        assert_eq!(
            store.register_flow(conflicting_session).unwrap(),
            super::FlowRegistration::ConflictingBinding
        );
        let mut conflicting_route = node;
        let signal_flow::HerdrRouteSelection::Available(route) =
            &mut conflicting_route.herdr_route_selection
        else {
            panic!("fixture route")
        };
        route.herdr_terminal_id = signal_flow::HerdrTerminalId("term-replaced".into());
        assert_eq!(
            store.register_flow(conflicting_route).unwrap(),
            super::FlowRegistration::ConflictingBinding
        );
    }

    #[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
    struct CorruptOutcomeRow {
        launch_request_id: String,
        marker: [u8; 64],
    }

    impl EngineRecord for CorruptOutcomeRow {
        fn record_key(&self) -> sema_engine::RecordKey {
            sema_engine::RecordKey::new(self.launch_request_id.clone())
        }
    }

    /// A crash in the first running open of a configuration-only store,
    /// between two of the families it adds, leaves the configuration-only
    /// store it was; the next open adds every running family and clears
    /// the copy the crash left.
    #[test]
    fn a_crash_between_added_families_leaves_the_configuration_only_store() {
        use super::staged_open::{InterruptsStagedOpen, StagedOpen, StagesOpen};
        let fixture = StoreFixture::new();
        fixture.configured();
        let bytes = std::fs::read(fixture.path()).expect("configuration-only store reads");
        let staged = StagedOpen::begin(&fixture.path())
            .expect("staging starts")
            .expect("a configuration-only store has running families to add");
        {
            let mut engine = Engine::open(EngineOpen::new(
                staged.copy(),
                SchemaVersion::new(super::FLOW_SCHEMA_VERSION),
            ))
            .expect("the copy opens");
            engine
                .register_table(TableDescriptor::<super::FlowRecord>::new(
                    super::FLOW_TABLE_NAME,
                    FamilyName::new("flow-nexus-flow"),
                    <super::FlowRecord as sema_engine::MemoryDefinition>::schema_hash(),
                ))
                .expect("one running family registers on the copy");
        }
        staged.crash();
        assert!(
            std::fs::read(fixture.path()).expect("store reads") == bytes,
            "the store is the configuration-only store it was"
        );
        assert_eq!(fixture.staged_copies().len(), 1, "the crash left its copy");
        drop(fixture.configured_store());
        assert_eq!(fixture.staged_copies(), Vec::<String>::new());
        let tables = {
            use redb::{ReadableDatabase as _, ReadableTable as _};
            let database = redb::ReadOnlyDatabase::open(fixture.path()).expect("store reads");
            let read = database.begin_read().expect("read starts");
            let catalog = read
                .open_table(super::SEMA_CATALOG_TABLE)
                .expect("catalog opens");
            catalog
                .iter()
                .expect("catalog iterates")
                .map(|entry| entry.expect("catalog entry").0.value().to_owned())
                .collect::<std::collections::BTreeSet<_>>()
        };
        assert_eq!(
            tables,
            super::RUNNING_TABLES
                .iter()
                .chain(
                    [
                        super::effort_configuration::TABLE,
                        super::context_warnings::POLICY_TABLE,
                        super::context_warnings::HOOK_TABLE,
                        super::context_warnings::PROGRESS_TABLE,
                        super::OPTIONAL_REQUEST_ID_TABLE,
                        super::OPTIONAL_STORE_IDENTITY_TABLE,
                        super::OPTIONAL_DELIVER_CALL_TABLE,
                        super::OPTIONAL_REQUEST_POLICY_TABLE,
                    ]
                    .iter(),
                )
                .map(|table| (*table).to_owned())
                .collect::<std::collections::BTreeSet<_>>()
        );
    }

    #[test]
    fn a_legacy_configuration_catalog_without_handover_families_upgrades_idempotently() {
        use redb::ReadableDatabase;
        let fixture = StoreFixture::new();
        fixture.configured();
        let before = ConfigurationOnlyStore::open(&fixture.path())
            .expect("current catalog opens")
            .configuration_snapshot()
            .expect("current snapshot")
            .expect("current configuration");
        let database = redb::Database::open(fixture.path()).expect("legacy catalog opens");
        {
            let write = database.begin_write().expect("legacy catalog writes");
            let mut catalog = write
                .open_table(super::SEMA_CATALOG_TABLE)
                .expect("catalog opens");
            catalog
                .remove(super::OPTIONAL_HANDOVER_TABLE)
                .expect("configuration family removes");
            catalog
                .remove(super::OPTIONAL_HANDOVER_RUNTIME_TABLE)
                .expect("runtime family removes");
            drop(catalog);
            for table in [
                super::OPTIONAL_HANDOVER_TABLE,
                super::OPTIONAL_HANDOVER_RUNTIME_TABLE,
            ] {
                write
                    .delete_table(redb::TableDefinition::<String, &[u8]>::new(table))
                    .expect("family table drops");
            }
            write.commit().expect("legacy catalog commits");
        }
        let read = database.begin_read().expect("legacy catalog reads");
        let catalog = read
            .open_table(super::SEMA_CATALOG_TABLE)
            .expect("catalog opens");
        assert!(
            catalog
                .get(super::OPTIONAL_HANDOVER_TABLE)
                .unwrap()
                .is_none()
        );
        assert!(
            catalog
                .get(super::OPTIONAL_HANDOVER_RUNTIME_TABLE)
                .unwrap()
                .is_none()
        );
        drop(read);
        drop(database);
        let configuration = ConfigurationOnlyStore::open(&fixture.path()).expect("legacy opens");
        configuration
            .configure_change(meta_signal_flow::ConfigurationChange::HandoverPolicies(
                vec![meta_signal_flow::HandoverPolicy {
                    model_name: flow_ethos::ModelName("claude-opus-5-5".into()),
                    warning_share_left: meta_signal_flow::WarningShareLeft(15),
                    reminder_text: meta_signal_flow::ReminderText(
                        "Continue every five minutes.".into(),
                    ),
                    every_minutes: meta_signal_flow::EveryMinutes(5),
                }],
            ))
            .expect("policy config commits");
        configuration
            .configure_change(meta_signal_flow::ConfigurationChange::HandoverArchive(
                meta_signal_flow::generated::signal::Path("/srv/legacy".into()),
            ))
            .expect("archive config commits");
        configuration
            .configure_change(meta_signal_flow::ConfigurationChange::HandoverCount(0))
            .expect("count config commits");
        let configured = configuration
            .configuration_snapshot()
            .expect("upgraded snapshot")
            .expect("upgraded configuration");
        assert_eq!(
            configured.handover_policies,
            meta_signal_flow::HandoverPoliciesConfiguration::Configured(vec![
                meta_signal_flow::HandoverPolicy {
                    model_name: flow_ethos::ModelName("claude-opus-5-5".into()),
                    warning_share_left: meta_signal_flow::WarningShareLeft(15),
                    reminder_text: meta_signal_flow::ReminderText(
                        "Continue every five minutes.".into()
                    ),
                    every_minutes: meta_signal_flow::EveryMinutes(5),
                },
            ])
        );
        assert_eq!(
            configured.handover_archive,
            meta_signal_flow::HandoverArchiveConfiguration::Configured(
                meta_signal_flow::generated::signal::Path("/srv/legacy".into())
            )
        );
        assert_eq!(
            configured.handover_count,
            meta_signal_flow::HandoverCountConfiguration::Configured(0)
        );
        let mut normalized = configured.clone();
        normalized.handover_policies = before.handover_policies.clone();
        normalized.handover_archive = before.handover_archive.clone();
        normalized.handover_count = before.handover_count.clone();
        assert_eq!(normalized, before);
        drop(configuration);
        for _ in 0..2 {
            let reopened = ConfigurationOnlyStore::open(&fixture.path()).expect("legacy reopens");
            let snapshot = reopened.configuration_snapshot().unwrap().unwrap();
            assert_eq!(snapshot, configured);
            drop(reopened);
        }
    }

    /// The last running catalog before handover held every authored running
    /// family except the three handover families. A configuration-only open
    /// and then a running open register those new families through their
    /// production descriptors. The old mandatory set remains exact.
    #[test]
    fn a_running_catalog_before_handover_opens_and_registers_only_the_new_families() {
        let strip = |path: &std::path::Path, table: &str| {
            let database = redb::Database::open(path).expect("store opens raw");
            let write = database.begin_write().expect("write starts");
            {
                let mut catalog = write
                    .open_table(super::SEMA_CATALOG_TABLE)
                    .expect("catalog opens");
                assert!(
                    catalog
                        .remove(table)
                        .expect("catalog entry removes")
                        .is_some()
                );
            }
            write
                .delete_table(redb::TableDefinition::<String, &[u8]>::new(table))
                .expect("empty family table drops");
            write.commit().expect("strip commits");
        };
        let fixture = StoreFixture::new();
        fixture.configured();
        drop(fixture.configured_store());
        for table in [
            super::OPTIONAL_HANDOVER_TABLE,
            super::OPTIONAL_HANDOVER_RUNTIME_TABLE,
            super::OPTIONAL_HANDOVER_REMINDER_TABLE,
        ] {
            strip(&fixture.path(), table);
        }

        let old_running = super::RUNNING_TABLES
            .iter()
            .filter(|table| {
                ![
                    super::OPTIONAL_HANDOVER_TABLE,
                    super::OPTIONAL_HANDOVER_RUNTIME_TABLE,
                    super::OPTIONAL_HANDOVER_REMINDER_TABLE,
                ]
                .contains(table)
            })
            .map(|table| (*table).to_owned())
            .collect::<std::collections::BTreeSet<_>>();
        assert!(super::FlowStore::has_expected_flow_catalog(&old_running));
        let mut missing_old = old_running.clone();
        assert!(missing_old.remove("flow_nexus_meta_heartbeat_configuration"));
        assert!(!super::FlowStore::has_expected_flow_catalog(&missing_old));
        let mut foreign = old_running;
        assert!(foreign.insert("foreign_runtime_family".into()));
        assert!(!super::FlowStore::has_expected_flow_catalog(&foreign));

        drop(
            super::ConfigurationOnlyStore::open(&fixture.path())
                .expect("old running catalog opens through configuration"),
        );
        drop(
            super::FlowStore::open_configured(&fixture.path())
                .expect("running open registers handover runtime families"),
        );
        drop(
            super::ConfigurationOnlyStore::open(&fixture.path())
                .expect("completed catalog reopens through configuration"),
        );
        drop(
            super::FlowStore::open_configured(&fixture.path())
                .expect("completed running catalog reopens"),
        );
    }

    /// An optional family is optional only while absent. If present, its
    /// exact current family and schema identity remain mandatory.
    #[test]
    fn a_present_handover_reminder_under_a_wrong_identity_is_refused() {
        let fixture = StoreFixture::new();
        fixture.configured();
        drop(fixture.configured_store());
        let path = fixture.path();
        {
            let database = redb::Database::open(&path).expect("store opens directly");
            let write = database.begin_write().expect("catalog transaction starts");
            {
                let mut catalog = write
                    .open_table(super::SEMA_CATALOG_TABLE)
                    .expect("catalog opens");
                catalog
                    .remove(super::OPTIONAL_HANDOVER_REMINDER_TABLE)
                    .expect("reminder family removes");
            }
            write
                .delete_table(redb::TableDefinition::<String, &[u8]>::new(
                    super::OPTIONAL_HANDOVER_REMINDER_TABLE,
                ))
                .expect("reminder table drops");
            write.commit().expect("catalog commits");
        }
        {
            #[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone)]
            struct WrongReminder {
                key: String,
            }
            impl EngineRecord for WrongReminder {
                fn record_key(&self) -> sema_engine::RecordKey {
                    sema_engine::RecordKey::new(self.key.clone())
                }
            }
            let mut engine = Engine::open(EngineOpen::new(
                &path,
                SchemaVersion::new(super::FLOW_SCHEMA_VERSION),
            ))
            .expect("store opens");
            engine
                .register_table(TableDescriptor::<WrongReminder>::new(
                    TableName::new(super::OPTIONAL_HANDOVER_REMINDER_TABLE),
                    FamilyName::new("flow-nexus-handover-reminder-wrong"),
                    SchemaHash::for_label("flow-nexus-handover-reminder-wrong"),
                ))
                .expect("wrong reminder identity registers in fixture");
        }
        for refused in [
            super::ConfigurationOnlyStore::open(&path).err(),
            super::FlowStore::open_configured(&path).err(),
        ] {
            assert!(
                matches!(refused, Some(super::StoreError::UnrecognizedMemory { .. })),
                "{refused:?}"
            );
        }
    }

    fn strip_empty_implicit_start_family(path: &std::path::Path) {
        let database = redb::Database::open(path).expect("store opens directly");
        let write = database.begin_write().expect("catalog transaction starts");
        {
            let mut catalog = write
                .open_table(super::SEMA_CATALOG_TABLE)
                .expect("catalog opens");
            assert!(
                catalog
                    .remove(super::down::IMPLICIT_START_TABLE)
                    .expect("marker family removes")
                    .is_some()
            );
        }
        write
            .delete_table(redb::TableDefinition::<String, &[u8]>::new(
                super::down::IMPLICIT_START_TABLE,
            ))
            .expect("empty marker table drops");
        write.commit().expect("catalog commits");
    }

    #[test]
    fn a_present_implicit_down_start_under_a_wrong_identity_is_refused() {
        let fixture = StoreFixture::new();
        fixture.configured();
        drop(fixture.configured_store());
        let path = fixture.path();
        strip_empty_implicit_start_family(&path);

        let mut engine = Engine::open(EngineOpen::new(
            &path,
            SchemaVersion::new(super::FLOW_SCHEMA_VERSION),
        ))
        .expect("store opens");
        engine
            .register_table(TableDescriptor::<super::down::ImplicitDownStart>::new(
                TableName::new(super::down::IMPLICIT_START_TABLE),
                FamilyName::new(super::down::IMPLICIT_START_FAMILY),
                SchemaHash::for_label("flow-nexus-implicit-down-start-wrong"),
            ))
            .expect("wrong marker identity registers in fixture");
        drop(engine);

        let before = fs::read(&path).expect("snapshot before refusal");
        for refused in [
            super::ConfigurationOnlyStore::open(&path).err(),
            super::FlowStore::open_configured(&path).err(),
        ] {
            assert!(
                matches!(
                    refused,
                    Some(super::StoreError::UnrecognizedMemory { ref reason, .. })
                        if reason.contains(super::down::IMPLICIT_START_TABLE)
                ),
                "{refused:?}"
            );
        }
        assert_eq!(before, fs::read(&path).expect("snapshot after refusal"));
    }

    #[test]
    fn an_absent_implicit_down_start_family_reopens_through_both_openers() {
        use super::down::RecordsDown;

        let fixture = StoreFixture::new();
        fixture.configured();
        drop(fixture.configured_store());
        let path = fixture.path();
        strip_empty_implicit_start_family(&path);

        let stock_inode = fs::metadata(&path).unwrap().ino();
        drop(super::ConfigurationOnlyStore::open(&path).expect("configuration accepts stock"));
        assert_eq!(stock_inode, fs::metadata(&path).unwrap().ino());
        let running =
            super::FlowStore::open_configured(&path).expect("running open stages addition");
        assert!(running.implicit_down_starts().unwrap().is_empty());
        drop(running);
        let running_inode = fs::metadata(&path).unwrap().ino();
        assert_ne!(
            stock_inode, running_inode,
            "staged open must replace the stock file"
        );

        drop(super::ConfigurationOnlyStore::open(&path).expect("configuration repeat reopen"));
        drop(super::FlowStore::open_configured(&path).expect("running repeat reopen"));
        assert_eq!(running_inode, fs::metadata(&path).unwrap().ino());
    }

    #[test]
    fn a_populated_implicit_down_start_marker_reopens_through_both_openers() {
        use super::down::{DownPhase, ImplicitStartAdmission, RecordsDown};

        let fixture = StoreFixture::new();
        fixture.configured();
        let running = fixture.configured_store();
        let address = signal_flow::Address {
            aspect: signal_flow::Aspect::Mind,
            topic: flow_ethos::Topic("configured-marker".into()),
            model: signal_flow::Model::Sol,
        };
        let request = signal_flow::LaunchRequestId("marker-request".into());
        assert_eq!(
            running
                .begin_implicit_down_start(&address, &request, None, String::new())
                .unwrap(),
            ImplicitStartAdmission::Started
        );
        drop(running);

        let path = fixture.path();
        drop(super::ConfigurationOnlyStore::open(&path).expect("configured populated reopen"));
        let reopened = fixture.configured_store();
        assert!(reopened.implicit_down_start(&address, &request).unwrap());
        assert_eq!(
            reopened.down(&address).unwrap().unwrap().phase,
            DownPhase::Starting(request)
        );
    }

    /// A store 0.53.0 wrote holds every running family but the one 0.53.1
    /// added, ProtectedAddresses: it is opened, that family registered
    /// empty, and nothing is protected. A store missing any other family is
    /// still refused, byte for byte as it was.
    #[test]
    fn a_store_0530_wrote_opens_with_no_address_protected() {
        use super::ManagesMetaflowState;
        let strip = |path: &std::path::Path, table: &str| {
            let database = redb::Database::open(path).expect("store opens raw");
            let write = database.begin_write().expect("write starts");
            {
                let mut catalog = write
                    .open_table(super::SEMA_CATALOG_TABLE)
                    .expect("catalog opens");
                assert!(
                    catalog
                        .remove(table)
                        .expect("catalog entry removed")
                        .is_some()
                );
            }
            // A family no row was written to has no table of its own yet;
            // one that has is dropped with its rows.
            write
                .delete_table(redb::TableDefinition::<String, &[u8]>::new(table))
                .expect("table dropped");
            write.commit().expect("strip commits");
        };
        let fixture = StoreFixture::new();
        fixture.configured();
        drop(fixture.configured_store());
        strip(
            &fixture.path(),
            "flow_nexus_meta_protected_address_configuration",
        );
        let store = fixture.configured_store();
        assert_eq!(
            store
                .configuration_snapshot()
                .expect("snapshot reads")
                .expect("configured")
                .configured_protected_addresses,
            meta_signal_flow::ConfiguredProtectedAddresses(Vec::<signal_flow::Address>::new())
        );
        drop(store);

        let other = StoreFixture::new();
        other.configured();
        drop(other.configured_store());
        strip(&other.path(), "flow_nexus_meta_heartbeat_configuration");
        let before = std::fs::read(other.path()).expect("store reads");
        assert!(matches!(
            FlowStore::open_configured(&other.path()),
            Err(super::StoreError::UnrecognizedMemory { .. })
        ));
        assert_eq!(std::fs::read(other.path()).expect("store rereads"), before);
    }

    /// A crash-left copy goes at the next open, one that adds nothing
    /// included.
    #[test]
    fn a_crash_left_copy_is_removed_by_an_open_that_adds_nothing() {
        use super::ConfiguresOnlyStore;
        let fixture = StoreFixture::new();
        fixture.configured();
        drop(fixture.configured_store());
        let leave = |fixture: &StoreFixture| {
            std::fs::write(fixture.directory.path().join(".flow.sema.open-1-2"), b"x")
                .expect("copy planted");
            assert_eq!(fixture.staged_copies().len(), 1);
        };
        leave(&fixture);
        drop(super::ConfigurationOnlyStore::open(&fixture.path()).expect("configuration open"));
        leave(&fixture);
        drop(fixture.configured_store());
        assert_eq!(fixture.staged_copies(), Vec::<String>::new());
    }

    /// A copy a live staging open holds is not removed, and the open that
    /// meets it is refused as the store held.
    #[test]
    fn a_copy_held_by_a_live_staging_open_stays_and_contention_is_a_lock_refusal() {
        use super::staged_open::{StagedOpen, StagesOpen};
        let fixture = StoreFixture::new();
        fixture.configured();
        let staged = StagedOpen::begin(&fixture.path())
            .expect("staging starts")
            .expect("a configuration-only store has running families to add");
        assert_eq!(fixture.staged_copies().len(), 1);
        let refused = StagedOpen::begin(&fixture.path());
        assert!(
            matches!(refused, Err(super::StoreError::StoreHeld { .. })),
            "contention is a lock refusal"
        );
        assert_eq!(fixture.staged_copies().len(), 1, "the held copy stays");
        drop(staged);
        assert_eq!(fixture.staged_copies(), Vec::<String>::new());
    }

    struct ScriptedRequestIdDrawer {
        draws: std::sync::Mutex<std::collections::VecDeque<flow_ethos::RequestId>>,
    }

    impl ScriptedRequestIdDrawer {
        fn new(draws: impl IntoIterator<Item = &'static str>) -> Self {
            Self {
                draws: std::sync::Mutex::new(
                    draws
                        .into_iter()
                        .map(|draw| flow_ethos::RequestId(draw.to_owned()))
                        .collect(),
                ),
            }
        }
    }

    impl super::logical_delivery::DrawsRequestId for ScriptedRequestIdDrawer {
        fn draw_request_id(&self) -> Result<flow_ethos::RequestId, super::StoreError> {
            self.draws
                .lock()
                .map_err(|_| super::StoreError::StateInvariant)?
                .pop_front()
                .ok_or(super::StoreError::StateInvariant)
        }
    }

    struct FixedRequestIdDrawer;

    impl super::logical_delivery::DrawsRequestId for FixedRequestIdDrawer {
        fn draw_request_id(&self) -> Result<flow_ethos::RequestId, super::StoreError> {
            Ok(flow_ethos::RequestId("abcd".into()))
        }
    }

    struct RefusesRequestIdDraw;

    impl super::logical_delivery::DrawsRequestId for RefusesRequestIdDraw {
        fn draw_request_id(&self) -> Result<flow_ethos::RequestId, super::StoreError> {
            panic!("a full id space is refused before entropy is read")
        }
    }

    #[test]
    fn request_id_collision_redraws_and_stays_four_characters() {
        use super::logical_delivery::{
            MintsRequestIds, RequestBinding, RequestClosure, RequestIdBinding,
        };
        use sema_engine::Assertion;

        let fixture = StoreFixture::new();
        let mut store = fixture.store();
        store
            .engine
            .assert(Assertion::new(
                store.logical_deliveries.request_ids,
                RequestIdBinding {
                    request_id: flow_ethos::RequestId("held".into()),
                    request_binding: RequestBinding::Delivered(flow_ethos::DeliveryId(101)),
                    request_closure: RequestClosure::Open,
                },
            ))
            .expect("held id is stored");
        super::SetsRequestIdDrawerForTests::set_request_id_drawer_for_tests(
            &mut store,
            std::sync::Arc::new(ScriptedRequestIdDrawer::new(["held", "free"])),
        );

        assert_eq!(
            MintsRequestIds::mint_request_id(&store).expect("minting reads Memory"),
            Ok(flow_ethos::RequestId("free".into()))
        );
    }

    #[test]
    fn request_id_is_drawn_independently_of_the_delivery_id() {
        use super::logical_delivery::RecordsLogicalDeliveries;
        use super::metaflow::SeedsMetaflow;
        use flow_ethos::{Delivery, Message, Request, SentBy};
        use signal_flow::PrivateSendResponse;

        let fixture = StoreFixture::new();
        let mut store = fixture.store();
        super::SetsRequestIdDrawerForTests::set_request_id_drawer_for_tests(
            &mut store,
            std::sync::Arc::new(ScriptedRequestIdDrawer::new(["r001", "r002"])),
        );
        let sender = signal_flow::Address {
            aspect: signal_flow::Aspect::Mind,
            topic: flow_ethos::Topic("independentIds".into()),
            model: signal_flow::Model::Sol,
        };
        let recipient = signal_flow::Address {
            aspect: signal_flow::Aspect::Field,
            topic: flow_ethos::Topic("independentIds".into()),
            model: signal_flow::Model::Sol,
        };
        store.seed_metaflow(flow_ethos::Metaflow {
            address: recipient.clone(),
            state: flow_ethos::State::Asleep,
            past: flow_ethos::Past(Vec::new()),
            queue: flow_ethos::Queue(Vec::new()),
        });
        let admit = |words: &str| {
            let PrivateSendResponse::SendAccepted(accepted) = store
                .accept_logical_delivery(
                    &recipient,
                    SentBy::Sender(sender.clone()),
                    Delivery::Queue,
                    Message::Soft(Request::Notice(words.into())),
                    None,
                )
                .expect("Notice admits")
            else {
                panic!("Notice accepted")
            };
            accepted
        };
        let first = admit("first");
        let second = admit("second");
        assert_eq!(first.request_id, flow_ethos::RequestId("r001".into()));
        assert_eq!(second.request_id, flow_ethos::RequestId("r002".into()));
        assert_ne!(first.delivery_id.record_key(), first.request_id.0);
        assert_ne!(second.delivery_id.record_key(), second.request_id.0);
        assert_ne!(first.delivery_id, second.delivery_id);
    }

    #[test]
    fn request_id_draws_collided_refuses_unadmitted_and_writes_nothing() {
        use super::logical_delivery::{
            MintsRequestIds, RequestBinding, RequestClosure, RequestIdBinding,
        };
        use sema_engine::{Assertion, QueryPlan};

        let fixture = StoreFixture::new();
        let mut store = fixture.store();
        store
            .engine
            .assert(Assertion::new(
                store.logical_deliveries.request_ids,
                RequestIdBinding {
                    request_id: flow_ethos::RequestId("held".into()),
                    request_binding: RequestBinding::Delivered(flow_ethos::DeliveryId(101)),
                    request_closure: RequestClosure::Open,
                },
            ))
            .expect("held id is stored");
        super::SetsRequestIdDrawerForTests::set_request_id_drawer_for_tests(
            &mut store,
            std::sync::Arc::new(ScriptedRequestIdDrawer::new(std::iter::repeat_n(
                "held", 64,
            ))),
        );

        assert_eq!(
            MintsRequestIds::mint_request_id(&store).expect("minting reads Memory"),
            Err(signal_flow::Refusal::RequestIdDrawsCollided)
        );
        let bindings = store
            .engine
            .match_records(QueryPlan::all(store.logical_deliveries.request_ids))
            .expect("bindings read");
        assert_eq!(bindings.records().len(), 1, "minting writes no binding");
        assert_eq!(
            bindings.records()[0].request_id,
            flow_ethos::RequestId("held".into())
        );
    }

    #[test]
    fn request_id_drawer_must_return_exact_lower_base36_and_minting_writes_nothing() {
        use super::logical_delivery::MintsRequestIds;
        use sema_engine::QueryPlan;

        for invalid in ["abc", "abcde", "ABC1", "ab-c", "abéc"] {
            let fixture = StoreFixture::new();
            let mut store = fixture.store();
            super::SetsRequestIdDrawerForTests::set_request_id_drawer_for_tests(
                &mut store,
                std::sync::Arc::new(ScriptedRequestIdDrawer::new([invalid])),
            );
            assert!(matches!(
                MintsRequestIds::mint_request_id(&store),
                Err(super::StoreError::StateInvariant)
            ));
            assert!(
                store
                    .engine
                    .match_records(QueryPlan::all(store.logical_deliveries.request_ids))
                    .expect("bindings read")
                    .records()
                    .is_empty(),
                "an invalid entropy value writes nothing"
            );
        }

        let fixture = StoreFixture::new();
        let mut store = fixture.store();
        super::SetsRequestIdDrawerForTests::set_request_id_drawer_for_tests(
            &mut store,
            std::sync::Arc::new(ScriptedRequestIdDrawer::new(["z9a0"])),
        );
        assert_eq!(
            MintsRequestIds::mint_request_id(&store).expect("minting reads Memory"),
            Ok(flow_ethos::RequestId("z9a0".into()))
        );
        assert!(
            store
                .engine
                .match_records(QueryPlan::all(store.logical_deliveries.request_ids))
                .expect("bindings read")
                .records()
                .is_empty(),
            "minting returns a candidate; admission owns the write"
        );
    }

    #[test]
    fn request_id_space_full_of_held_requests_refuses_without_drawing() {
        use super::logical_delivery::MintsRequestIds;

        let fixture = StoreFixture::new();
        let mut store = fixture.store();
        super::SetsRequestIdDrawerForTests::set_request_id_drawer_for_tests(
            &mut store,
            std::sync::Arc::new(RefusesRequestIdDraw),
        );
        assert_eq!(
            MintsRequestIds::mint_request_id_with_held_count(&store, 36usize.pow(4))
                .expect("full-space policy reads"),
            Err(signal_flow::Refusal::RequestIdSpaceFull)
        );
        assert!(matches!(
            MintsRequestIds::mint_request_id_with_held_count(&store, 36usize.pow(4) + 1),
            Err(super::StoreError::StateInvariant)
        ));
    }

    #[test]
    fn archived_request_id_is_drawn_again_only_after_its_binding_is_retracted() {
        use super::logical_delivery::{
            MintsRequestIds, RequestBinding, RequestClosure, RequestIdBinding,
        };
        use sema_engine::{Assertion, RecordKey, Retraction};

        let fixture = StoreFixture::new();
        let mut store = fixture.store();
        store
            .engine
            .assert(Assertion::new(
                store.logical_deliveries.request_ids,
                RequestIdBinding {
                    request_id: flow_ethos::RequestId("same".into()),
                    request_binding: RequestBinding::Delivered(flow_ethos::DeliveryId(102)),
                    request_closure: RequestClosure::Open,
                },
            ))
            .expect("old request holds the id");
        super::SetsRequestIdDrawerForTests::set_request_id_drawer_for_tests(
            &mut store,
            std::sync::Arc::new(ScriptedRequestIdDrawer::new(["same", "next"])),
        );
        assert_eq!(
            MintsRequestIds::mint_request_id(&store).expect("held mint reads"),
            Ok(flow_ethos::RequestId("next".into())),
            "a held id is skipped"
        );

        store
            .engine
            .retract(Retraction::new(
                store.logical_deliveries.request_ids,
                RecordKey::new("same"),
            ))
            .expect("archive's binding retraction is represented");
        super::SetsRequestIdDrawerForTests::set_request_id_drawer_for_tests(
            &mut store,
            std::sync::Arc::new(ScriptedRequestIdDrawer::new(["same"])),
        );
        assert_eq!(
            MintsRequestIds::mint_request_id(&store).expect("released mint reads"),
            Ok(flow_ethos::RequestId("same".into())),
            "only the archive commit frees an id for reuse"
        );
    }

    /// An answer has its own request id while retaining the id it answers.
    /// Once both deliveries are archived, reuse resolves only to the new
    /// request; a delayed duplicate answer therefore witnesses the accepted
    /// reuse risk.  The sender's cursor replay remains a deterministic history
    /// of both spans rather than merging them by request id.
    #[test]
    fn answer_ids_survive_restart_and_reused_ids_resolve_only_to_the_current_request() {
        use super::logical_delivery::{MintsRequestIds, RecordsLogicalDeliveries, RequestClosure};
        use super::metaflow::SeedsMetaflow;
        use flow_ethos::{Delivery, Message, Request, ResultPayload, SentBy};
        use signal_flow::{
            DeliveryState, NativeReceipt, PrivateSendResponse, Refusal, SendableMessage,
            SendableRequest,
        };

        let fixture = StoreFixture::new();
        let mut store = fixture.store();
        store
            .seed_store_identity()
            .expect("the observation identity is seeded before scripted id draws");
        super::SetsRequestIdDrawerForTests::set_request_id_drawer_for_tests(
            &mut store,
            std::sync::Arc::new(ScriptedRequestIdDrawer::new(["ord1", "ans1"])),
        );
        let requester = signal_flow::Address {
            aspect: signal_flow::Aspect::Mind,
            topic: flow_ethos::Topic("answerRequester".into()),
            model: signal_flow::Model::Sol,
        };
        let answerer = signal_flow::Address {
            aspect: signal_flow::Aspect::Field,
            topic: flow_ethos::Topic("answerRecipient".into()),
            model: signal_flow::Model::Sol,
        };
        for address in [&requester, &answerer] {
            store.seed_metaflow(flow_ethos::Metaflow {
                address: address.clone(),
                state: flow_ethos::State::Asleep,
                past: flow_ethos::Past(Vec::new()),
                queue: flow_ethos::Queue(Vec::new()),
            });
        }
        let PrivateSendResponse::SendAccepted(question) = store
            .accept_logical_delivery(
                &answerer,
                SentBy::Sender(requester.clone()),
                Delivery::Queue,
                Message::Soft(Request::Question("Review".into())),
                None,
            )
            .expect("first Question admits")
        else {
            panic!("first Question accepted")
        };
        assert_eq!(question.request_id, flow_ethos::RequestId("ord1".into()));
        let result = |request_id: &str| {
            SendableMessage::Soft(SendableRequest::Result(
                signal_flow::SendableRequest_Result_Data {
                    request_id: flow_ethos::RequestId(request_id.into()),
                    string: "done".into(),
                },
            ))
        };
        let stranger = signal_flow::Address {
            aspect: signal_flow::Aspect::Psyche,
            topic: flow_ethos::Topic("answerStranger".into()),
            model: signal_flow::Model::Opus,
        };
        for (_answering, _requesting, message) in [
            (
                answerer.clone(),
                requester.clone(),
                result(&question.request_id.0),
            ),
            (
                stranger.clone(),
                requester.clone(),
                result(&question.request_id.0),
            ),
            (answerer.clone(), stranger, result(&question.request_id.0)),
            (
                answerer.clone(),
                requester.clone(),
                SendableMessage::Soft(SendableRequest::Done(
                    signal_flow::SendableRequest_Done_Data {
                        request_id: question.request_id.clone(),
                        string: "done".into(),
                    },
                )),
            ),
        ] {
            let wrong_kind = matches!(message, SendableMessage::Soft(SendableRequest::Done(_)));
            assert_eq!(
                store
                    .resolve_sendable_message(message)
                    .expect("answer refusal reads"),
                if wrong_kind {
                    Err(Refusal::WrongAnswer(
                        signal_flow::Refusal_WrongAnswer_Data {
                            request_id: question.request_id.clone(),
                            request_kind: signal_flow::RequestKind::Question,
                        },
                    ))
                } else {
                    Err(Refusal::Unresolved)
                },
                "queued state, foreign party and wrong requester read alike; a wrong kind is named"
            );
        }
        assert_eq!(
            MintsRequestIds::request_binding(&store, &question.request_id)
                .expect("refused answer leaves the binding readable")
                .expect("refused answer leaves the request held")
                .request_closure,
            RequestClosure::Open,
            "every pre-admission answer refusal writes nothing"
        );
        store
            .transition_logical_delivery(
                &question.delivery_id,
                DeliveryState::Delivered(NativeReceipt {
                    harness_kind: signal_flow::HarnessKind::Codex,
                    native_session_id: signal_flow::NativeSessionId(
                        "first-question-session".into(),
                    ),
                    native_prompt_id: signal_flow::NativePromptId("first-question-turn".into()),
                }),
            )
            .expect("first Question delivered");

        let resolved = store
            .resolve_sendable_message(result(&question.request_id.0))
            .expect("first Result resolution reads")
            .expect("first Result resolves");
        let Message::Soft(Request::Result(ResultPayload::Answered(answered))) = &resolved else {
            panic!("resolved Result keeps its typed answered payload")
        };
        assert_eq!(answered.delivery_id, question.delivery_id);
        assert_eq!(answered.request_id, question.request_id);
        let PrivateSendResponse::SendAccepted(answer) = store
            .accept_logical_delivery(
                &requester,
                SentBy::Sender(answerer.clone()),
                Delivery::Queue,
                resolved,
                None,
            )
            .expect("first Result admits")
        else {
            panic!("first Result accepted")
        };
        assert_eq!(answer.request_id, flow_ethos::RequestId("ans1".into()));
        assert_ne!(answer.request_id, question.request_id);
        assert_eq!(
            MintsRequestIds::request_binding(&store, &question.request_id)
                .expect("Question binding reads")
                .expect("Question binding remains")
                .request_closure,
            RequestClosure::Answered(answer.delivery_id)
        );
        let debugged = store
            .debug_delivery(&question.request_id)
            .expect("Question debug reads")
            .expect("Question remains held");
        assert_eq!(
            debugged.receipt,
            meta_signal_flow::Receipt(None),
            "a direct lifecycle transition invents no queue-attempt receipt"
        );
        assert_eq!(
            debugged.read_by,
            meta_signal_flow::ReadBy(Some(answer.delivery_id)),
            "the answer is referenced by its logical id, never its reusable request id"
        );
        assert_eq!(
            store
                .resolve_sendable_message(result(&answer.request_id.0))
                .expect("an answer's own id reads"),
            Err(Refusal::WrongAnswer(
                signal_flow::Refusal_WrongAnswer_Data {
                    request_id: answer.request_id.clone(),
                    request_kind: signal_flow::RequestKind::Result,
                }
            )),
            "a Result cannot answer another Result, and is told what it named"
        );
        assert_eq!(
            store
                .resolve_sendable_message(result(&question.request_id.0))
                .expect("duplicate first Result reads"),
            Err(Refusal::Unresolved),
            "the first Question is already closed"
        );

        drop(store);
        let mut store = fixture.store();
        assert_eq!(
            MintsRequestIds::request_binding(&store, &question.request_id)
                .expect("reopened Question binding reads")
                .expect("reopened Question binding remains")
                .request_closure,
            RequestClosure::Answered(answer.delivery_id)
        );
        let reopened_answer = store
            .logical_delivery_snapshot(&answer.delivery_id)
            .expect("reopened answer snapshot reads")
            .expect("reopened answer remains");
        assert_eq!(reopened_answer.request_id, answer.request_id);
        store
            .transition_logical_delivery(
                &answer.delivery_id,
                DeliveryState::Delivered(NativeReceipt {
                    harness_kind: signal_flow::HarnessKind::Codex,
                    native_session_id: signal_flow::NativeSessionId("first-answer-session".into()),
                    native_prompt_id: signal_flow::NativePromptId("first-answer-turn".into()),
                }),
            )
            .expect("first Result delivered");
        assert_eq!(
            store
                .archive_request(&answer.request_id.0)
                .expect("first Result archive reads"),
            Ok(())
        );
        assert_eq!(
            store
                .archive_request(&question.request_id.0)
                .expect("first Question archive reads"),
            Ok(())
        );
        assert_eq!(
            store
                .debug_delivery(&question.request_id)
                .expect("archived debug reads"),
            None,
            "an archived id is indistinguishable from an unknown id"
        );

        super::SetsRequestIdDrawerForTests::set_request_id_drawer_for_tests(
            &mut store,
            std::sync::Arc::new(ScriptedRequestIdDrawer::new(["ord1", "ans2"])),
        );
        let PrivateSendResponse::SendAccepted(reused) = store
            .accept_logical_delivery(
                &answerer,
                SentBy::Sender(requester.clone()),
                Delivery::Queue,
                Message::Soft(Request::Question("Review".into())),
                None,
            )
            .expect("reused-id Question admits")
        else {
            panic!("reused-id Question accepted")
        };
        assert_eq!(reused.request_id, question.request_id);
        assert_ne!(reused.delivery_id, question.delivery_id);
        assert!(reused.delivery_id > answer.delivery_id);
        store
            .transition_logical_delivery(
                &reused.delivery_id,
                DeliveryState::Delivered(NativeReceipt {
                    harness_kind: signal_flow::HarnessKind::Codex,
                    native_session_id: signal_flow::NativeSessionId(
                        "second-question-session".into(),
                    ),
                    native_prompt_id: signal_flow::NativePromptId("second-question-turn".into()),
                }),
            )
            .expect("reused-id Question delivered");

        let duplicate = store
            .resolve_sendable_message(result(&reused.request_id.0))
            .expect("delayed duplicate resolution reads")
            .expect("the accepted reuse risk resolves to the current Question");
        let PrivateSendResponse::SendAccepted(second_answer) = store
            .accept_logical_delivery(
                &requester,
                SentBy::Sender(answerer.clone()),
                Delivery::Queue,
                duplicate,
                None,
            )
            .expect("delayed duplicate admits as the new answer")
        else {
            panic!("delayed duplicate answer accepted")
        };
        assert_eq!(
            second_answer.request_id,
            flow_ethos::RequestId("ans2".into())
        );
        assert_eq!(
            MintsRequestIds::request_binding(&store, &reused.request_id)
                .expect("reused binding reads")
                .expect("reused binding remains")
                .request_binding,
            crate::generated::memory::RequestBinding::Delivered(reused.delivery_id)
        );

        let first_replay = store
            .read_logical_delivery_snapshots(&requester, Some(0))
            .expect("first full replay reads");
        let second_replay = store
            .read_logical_delivery_snapshots(&requester, Some(0))
            .expect("second full replay reads");
        assert_eq!(first_replay, second_replay);
        let same_id = first_replay
            .delivery_snapshot_vector
            .iter()
            .filter(|snapshot| snapshot.request_id == question.request_id)
            .collect::<Vec<_>>();
        assert!(
            same_id
                .windows(2)
                .all(|pair| pair[0].delivery_cursor < pair[1].delivery_cursor)
        );
        assert!(same_id.iter().any(|snapshot| {
            snapshot.delivery_id == question.delivery_id
                && snapshot.delivery_state == DeliveryState::Archived
        }));
        assert!(same_id.iter().any(|snapshot| {
            snapshot.delivery_id == reused.delivery_id
                && snapshot.delivery_state
                    == DeliveryState::Delivered(NativeReceipt {
                        harness_kind: signal_flow::HarnessKind::Codex,
                        native_session_id: signal_flow::NativeSessionId(
                            "second-question-session".into(),
                        ),
                        native_prompt_id: signal_flow::NativePromptId(
                            "second-question-turn".into(),
                        ),
                    })
        }));
    }

    /// Configure.Counters prepares a distinct empty replacement Memory. It
    /// carries only the three legacy counters: no request binding crosses the
    /// store boundary, and the replacement draws its own store identity.
    #[test]
    fn counter_replacement_holds_no_request_binding_and_draws_a_new_store_identity() {
        use super::counters::ConfiguresCounters;
        use super::logical_delivery::{MintsRequestIds, RecordsLogicalDeliveries};
        use super::metaflow::SeedsMetaflow;
        use flow_ethos::{Delivery, Message, Request, SentBy};
        use signal_flow::PrivateSendResponse;

        let previous = StoreFixture::new();
        let mut previous_store = previous.store();
        super::SetsRequestIdDrawerForTests::set_request_id_drawer_for_tests(
            &mut previous_store,
            std::sync::Arc::new(ScriptedRequestIdDrawer::new([
                "aaaa", "aaaa", "aaaa", "aaaa", "old1",
            ])),
        );
        let previous_identity = previous_store
            .store_identity()
            .expect("previous store identity seeds");
        let sender = signal_flow::Address {
            aspect: signal_flow::Aspect::Mind,
            topic: flow_ethos::Topic("replacementSender".into()),
            model: signal_flow::Model::Sol,
        };
        let recipient = signal_flow::Address {
            aspect: signal_flow::Aspect::Field,
            topic: flow_ethos::Topic("replacementRecipient".into()),
            model: signal_flow::Model::Sol,
        };
        previous_store.seed_metaflow(flow_ethos::Metaflow {
            address: recipient.clone(),
            state: flow_ethos::State::Asleep,
            past: flow_ethos::Past(Vec::new()),
            queue: flow_ethos::Queue(Vec::new()),
        });
        let PrivateSendResponse::SendAccepted(previous_request) = previous_store
            .accept_logical_delivery(
                &recipient,
                SentBy::Sender(sender),
                Delivery::Queue,
                Message::Soft(Request::Notice("previous store".into())),
                None,
            )
            .expect("previous request admits")
        else {
            panic!("previous request accepted")
        };
        assert_eq!(
            previous_request.request_id,
            flow_ethos::RequestId("old1".into())
        );

        let replacement = StoreFixture::new();
        let mut replacement_store = replacement.store();
        super::SetsRequestIdDrawerForTests::set_request_id_drawer_for_tests(
            &mut replacement_store,
            std::sync::Arc::new(ScriptedRequestIdDrawer::new([
                "bbbb", "bbbb", "bbbb", "bbbb",
            ])),
        );
        assert_eq!(
            replacement_store
                .configure_counters(meta_signal_flow::ConfigureCounters {
                    logical_delivery: meta_signal_flow::LogicalDelivery(120),
                    queue_attempt: meta_signal_flow::QueueAttempt(45),
                    send_outcome: meta_signal_flow::SendOutcome(300),
                })
                .expect("replacement counters configure"),
            super::ConfigurationCommit::Written
        );
        assert_eq!(
            MintsRequestIds::request_binding(&replacement_store, &previous_request.request_id)
                .expect("replacement binding lookup reads"),
            None,
            "Configure.Counters carries no request id or binding"
        );
        let replacement_identity = replacement_store
            .store_identity()
            .expect("replacement store identity seeds");
        assert_eq!(
            previous_identity,
            signal_flow::StoreIdentity("aaaaaaaaaaaaaaaa".into())
        );
        assert_eq!(
            replacement_identity,
            signal_flow::StoreIdentity("bbbbbbbbbbbbbbbb".into())
        );
        assert_ne!(replacement_identity, previous_identity);
    }

    #[test]
    fn terminal_and_archived_logical_deliveries_never_transition_again() {
        use super::logical_delivery::{
            RecordsLogicalDeliveries, RequestBinding, RequestClosure, RequestIdBinding,
        };
        use super::metaflow::SeedsMetaflow;
        use flow_ethos::{Delivery, Message, Request, SentBy};
        use signal_flow::{DeliveryState, NativeReceipt, PrivateSendResponse};

        let fixture = StoreFixture::new();
        let store = fixture.store();
        let sender = signal_flow::Address {
            aspect: signal_flow::Aspect::Mind,
            topic: flow_ethos::Topic("terminalSender".into()),
            model: signal_flow::Model::Sol,
        };
        let recipient = signal_flow::Address {
            aspect: signal_flow::Aspect::Field,
            topic: flow_ethos::Topic("terminalRecipient".into()),
            model: signal_flow::Model::Sol,
        };
        store.seed_metaflow(flow_ethos::Metaflow {
            address: recipient.clone(),
            state: flow_ethos::State::Asleep,
            past: flow_ethos::Past(Vec::new()),
            queue: flow_ethos::Queue(Vec::new()),
        });
        let admit = |words: &str| {
            let PrivateSendResponse::SendAccepted(accepted) = store
                .accept_logical_delivery(
                    &recipient,
                    SentBy::Sender(sender.clone()),
                    Delivery::Queue,
                    Message::Soft(Request::Notice(words.into())),
                    None,
                )
                .expect("Notice admits")
            else {
                panic!("Notice accepted")
            };
            accepted
        };
        let unfinished = [
            None,
            Some(DeliveryState::Attempting),
            Some(DeliveryState::Retryable(
                signal_flow::RetryCause::HistoryAbsent,
            )),
            Some(DeliveryState::Uncertain),
        ];
        for (index, state) in unfinished.into_iter().enumerate() {
            let accepted = admit(&format!("unfinished {index}"));
            if let Some(state) = state {
                store
                    .transition_logical_delivery(&accepted.delivery_id, state)
                    .expect("delivery remains unfinished");
            }
            assert_eq!(
                store
                    .archive_request(&accepted.request_id.0)
                    .expect("unfinished archive reads"),
                Err(signal_flow::ArchiveRejection::NotYet(
                    signal_flow::ArchiveHold::DeliveryNotEnded
                ))
            );
        }
        let terminal = [
            DeliveryState::Delivered(NativeReceipt {
                harness_kind: flow_ethos::HarnessKind::Codex,
                native_session_id: signal_flow::NativeSessionId("terminal-session".into()),
                native_prompt_id: signal_flow::NativePromptId("terminal-prompt".into()),
            }),
            DeliveryState::Read,
            DeliveryState::Failed(signal_flow::Refusal::Direct("terminal failure".into())),
            DeliveryState::Withdrawn,
        ];
        for (index, state) in terminal.into_iter().enumerate() {
            let accepted = admit(&format!("terminal {index}"));
            let ended = store
                .transition_logical_delivery(&accepted.delivery_id, state)
                .expect("delivery ends");
            assert!(matches!(
                store.transition_logical_delivery(
                    &accepted.delivery_id,
                    DeliveryState::Retryable(signal_flow::RetryCause::HistoryAbsent)
                ),
                Err(super::StoreError::StateInvariant)
            ));
            assert_eq!(
                store
                    .logical_delivery_snapshot(&accepted.delivery_id)
                    .expect("terminal snapshot reads")
                    .expect("terminal snapshot remains"),
                ended
            );
            assert_eq!(
                store
                    .archive_request(&accepted.request_id.0)
                    .expect("terminal archive reads"),
                Ok(())
            );
        }

        let archived = admit("archived");
        store
            .transition_logical_delivery(
                &archived.delivery_id,
                DeliveryState::Delivered(NativeReceipt {
                    harness_kind: flow_ethos::HarnessKind::Codex,
                    native_session_id: signal_flow::NativeSessionId("archived-session".into()),
                    native_prompt_id: signal_flow::NativePromptId("archived-prompt".into()),
                }),
            )
            .expect("archived request first ends");
        assert_eq!(
            store
                .archive_request(&archived.request_id.0)
                .expect("archive reads"),
            Ok(())
        );
        assert!(matches!(
            store.transition_logical_delivery(
                &archived.delivery_id,
                DeliveryState::Delivered(NativeReceipt {
                    harness_kind: flow_ethos::HarnessKind::Codex,
                    native_session_id: signal_flow::NativeSessionId("later-session".into()),
                    native_prompt_id: signal_flow::NativePromptId("later-prompt".into()),
                })
            ),
            Err(super::StoreError::StateInvariant)
        ));
        store
            .engine
            .assert(sema_engine::Assertion::new(
                store.logical_deliveries.request_ids,
                RequestIdBinding {
                    request_id: archived.request_id.clone(),
                    request_binding: RequestBinding::Delivered(archived.delivery_id),
                    request_closure: RequestClosure::Open,
                },
            ))
            .expect("corrupt binding is planted");
        assert!(matches!(
            store.archive_request(&archived.request_id.0),
            Err(super::StoreError::StateInvariant)
        ));
    }

    #[test]
    fn flow_and_unknown_sent_requests_stay_held_across_commits_and_restart() {
        use super::logical_delivery::{MintsRequestIds, RecordsLogicalDeliveries};
        use super::metaflow::SeedsMetaflow;
        use flow_ethos::{Delivery, Message, Reminder_Data, Request, SentBy};
        use signal_flow::{DeliveryState, NativeReceipt, PrivateSendResponse};

        let fixture = StoreFixture::new();
        let store = fixture.store();
        let address = signal_flow::Address {
            aspect: signal_flow::Aspect::Mind,
            topic: flow_ethos::Topic("flowOwnedRequests".into()),
            model: signal_flow::Model::Sol,
        };
        store.seed_metaflow(flow_ethos::Metaflow {
            address: address.clone(),
            state: flow_ethos::State::Asleep,
            past: flow_ethos::Past(Vec::new()),
            queue: flow_ethos::Queue(Vec::new()),
        });
        let cases = [
            (
                SentBy::Flow,
                Message::Soft(Request::Reminder(Reminder_Data {
                    request_id: flow_ethos::RequestId("task".into()),
                    string: "flow reminder".into(),
                })),
            ),
            (
                SentBy::Flow,
                Message::Soft(Request::Notice("flow announcement".into())),
            ),
            (
                SentBy::Unknown,
                Message::Soft(Request::Notice("unknown sender".into())),
            ),
        ];
        let mut held = Vec::new();
        for (index, (sent_by, message)) in cases.into_iter().enumerate() {
            let PrivateSendResponse::SendAccepted(accepted) = store
                .accept_logical_delivery(&address, sent_by, Delivery::Queue, message, None)
                .expect("internal request admits")
            else {
                panic!("internal request accepted")
            };
            store
                .transition_logical_delivery(
                    &accepted.delivery_id,
                    DeliveryState::Delivered(NativeReceipt {
                        harness_kind: flow_ethos::HarnessKind::Codex,
                        native_session_id: signal_flow::NativeSessionId(format!(
                            "internal-session-{index}"
                        )),
                        native_prompt_id: signal_flow::NativePromptId(format!(
                            "internal-prompt-{index}"
                        )),
                    }),
                )
                .expect("internal request ends");
            held.push((accepted.request_id, accepted.delivery_id));
        }
        drop(store);

        let reopened = fixture.store();
        for (request_id, delivery_id) in held {
            assert_eq!(
                reopened
                    .request_binding(&request_id)
                    .expect("binding reopens")
                    .expect("internal request remains held")
                    .request_binding,
                crate::generated::memory::RequestBinding::Delivered(delivery_id)
            );
            assert!(matches!(
                reopened
                    .logical_delivery_snapshot(&delivery_id)
                    .expect("snapshot reopens")
                    .expect("snapshot remains")
                    .delivery_state,
                DeliveryState::Delivered(_)
            ));
        }
    }

    #[test]
    fn request_id_binding_survives_restart_and_archived_id_is_drawable_again() {
        use super::logical_delivery::{
            MintsRequestIds, RequestBinding, RequestClosure, RequestIdBinding,
        };
        use sema_engine::{Assertion, RecordKey, Retraction};

        let fixture = StoreFixture::new();
        let store = fixture.store();
        store
            .engine
            .assert(Assertion::new(
                store.logical_deliveries.request_ids,
                RequestIdBinding {
                    request_id: flow_ethos::RequestId("same".into()),
                    request_binding: RequestBinding::Delivered(flow_ethos::DeliveryId(103)),
                    request_closure: RequestClosure::Open,
                },
            ))
            .expect("held id is durable");
        drop(store);

        let mut reopened = fixture.store();
        super::SetsRequestIdDrawerForTests::set_request_id_drawer_for_tests(
            &mut reopened,
            std::sync::Arc::new(ScriptedRequestIdDrawer::new(["same", "next"])),
        );
        assert_eq!(
            MintsRequestIds::mint_request_id(&reopened).expect("restarted mint reads"),
            Ok(flow_ethos::RequestId("next".into())),
            "restart preserves the binding independently of its logical id"
        );
        reopened
            .engine
            .retract(Retraction::new(
                reopened.logical_deliveries.request_ids,
                RecordKey::new("same"),
            ))
            .expect("archive releases the binding");
        drop(reopened);

        let mut after_archive = fixture.store();
        super::SetsRequestIdDrawerForTests::set_request_id_drawer_for_tests(
            &mut after_archive,
            std::sync::Arc::new(ScriptedRequestIdDrawer::new(["same"])),
        );
        assert_eq!(
            MintsRequestIds::mint_request_id(&after_archive).expect("released mint reads"),
            Ok(flow_ethos::RequestId("same".into())),
            "the archived id is reusable after another restart"
        );
    }

    #[test]
    fn request_id_entropy_is_an_injected_capability() {
        let fixture = StoreFixture::new();
        let mut store = fixture.store();
        super::SetsRequestIdDrawerForTests::set_request_id_drawer_for_tests(
            &mut store,
            std::sync::Arc::new(FixedRequestIdDrawer),
        );
        assert_eq!(
            store.request_id_drawer.draw_request_id().expect("draws"),
            flow_ethos::RequestId("abcd".into())
        );
    }

    #[test]
    fn message_delivery_observation_is_one_global_private_stream_across_ack_archive_and_restart() {
        use super::logical_delivery::{DeliverCallSpec, VerifiedDeliveryLock};
        use crate::store::metaflow::MutatesMetaflows;
        use flow_ethos::Metaflow;
        use signal_flow::{DeliveryState, Lock_Data, Message, Output, Request, SentBy};

        let fixture = StoreFixture::new();
        fixture.configured();
        let store = fixture.configured_store();
        let at = |topic: &str| Address {
            aspect: Aspect::Mind,
            topic: flow_ethos::Topic(topic.into()),
            model: Model::Sol,
        };
        let first_sender = at("messageSenderOne");
        let second_sender = at("messageSenderTwo");
        let ordinary_sender = at("ordinarySender");
        let recipient = at("messageRecipient");
        for sender in [&first_sender, &second_sender, &ordinary_sender] {
            store.seed_metaflow(Metaflow {
                address: sender.clone(),
                state: flow_ethos::State::Awake(flow_ethos::FlowId(format!(
                    "{}-flow",
                    sender.topic.0
                ))),
                past: flow_ethos::Past(Vec::new()),
                queue: flow_ethos::Queue(Vec::new()),
            });
        }
        store.seed_metaflow(Metaflow {
            address: recipient.clone(),
            state: flow_ethos::State::Asleep,
            past: flow_ethos::Past(Vec::new()),
            queue: flow_ethos::Queue(Vec::new()),
        });
        let key = |counter| signal_flow::DeliverKey {
            namespace: signal_flow::Namespace("messageMemory".into()),
            counter,
        };
        let admit_message = |sender: &Address, counter: i64| {
            let response = store
                .lock_metaflow(
                    Lock_Data {
                        first_address: sender.clone(),
                        second_address: recipient.clone(),
                    },
                    100,
                )
                .expect("Message lock reads");
            let Output::Locked(lock) = response else {
                panic!("Message locks the recipient: {response:?}")
            };
            let signal_flow::PrivateSendResponse::SendAccepted(accepted) = store
                .accept_deliver_call(
                    &recipient,
                    sender.clone(),
                    flow_ethos::Delivery::Queue,
                    Message::Soft(Request::Notice(format!("message {counter}"))),
                    VerifiedDeliveryLock { lock, now: 100 },
                    DeliverCallSpec {
                        key: key(signal_flow::Counter(counter)),
                        sender: sender.clone(),
                        digest: format!("digest-{counter}"),
                    },
                )
                .expect("Message Deliver admits")
            else {
                panic!("Message Deliver has an admission answer")
            };
            accepted
        };
        let first = admit_message(&first_sender, 0);
        let second = admit_message(&second_sender, 1);
        let signal_flow::PrivateSendResponse::SendAccepted(ordinary) = store
            .accept_logical_delivery(
                &recipient,
                SentBy::Sender(ordinary_sender),
                flow_ethos::Delivery::Queue,
                Message::Soft(Request::Notice("ordinary".into())),
                None,
            )
            .expect("ordinary delivery admits")
        else {
            panic!("ordinary delivery has an admission answer")
        };
        let opening = store
            .read_message_delivery_snapshots(None)
            .expect("Message opening reads");
        assert_eq!(
            opening
                .delivery_snapshot_vector
                .iter()
                .map(|snapshot| snapshot.delivery_id)
                .collect::<Vec<_>>(),
            vec![first.delivery_id, second.delivery_id,],
            "one stream spans senders and excludes ordinary admission"
        );

        store
            .acknowledge_deliver_calls(&[
                key(signal_flow::Counter(0)),
                key(signal_flow::Counter(1)),
            ])
            .expect("Message calls acknowledge");
        store
            .transition_logical_delivery(
                &first.delivery_id,
                DeliveryState::Delivered(signal_flow::NativeReceipt {
                    harness_kind: signal_flow::HarnessKind::Codex,
                    native_session_id: signal_flow::NativeSessionId("message-session".into()),
                    native_prompt_id: signal_flow::NativePromptId("message-prompt".into()),
                }),
            )
            .expect("first Message delivery ends");
        assert_eq!(
            store
                .archive_request(&first.request_id.0)
                .expect("first Message delivery archives"),
            Ok(())
        );
        drop(store);

        let reopened = fixture.configured_store();
        let held = reopened
            .read_message_delivery_snapshots(None)
            .expect("Message opening survives restart");
        assert_eq!(held.delivery_snapshot_vector.len(), 1);
        assert_eq!(
            held.delivery_snapshot_vector[0].delivery_id,
            second.delivery_id
        );
        let history = reopened
            .read_message_delivery_snapshots(Some(0))
            .expect("Message history survives restart");
        assert_eq!(history.store_identity, opening.store_identity);
        assert_eq!(history.delivery_cursor, held.delivery_cursor);
        assert!(
            history
                .delivery_snapshot_vector
                .windows(2)
                .all(|pair| pair[0].delivery_cursor < pair[1].delivery_cursor)
        );
        assert!(
            history
                .delivery_snapshot_vector
                .iter()
                .any(|snapshot| snapshot.delivery_id == first.delivery_id
                    && snapshot.delivery_state == DeliveryState::Archived)
        );
        assert!(
            history
                .delivery_snapshot_vector
                .iter()
                .all(|snapshot| snapshot.delivery_id != ordinary.delivery_id)
        );
        assert!(
            reopened
                .read_message_delivery_snapshots(Some(history.delivery_cursor.0))
                .expect("caught-up Message stream reads")
                .delivery_snapshot_vector
                .is_empty()
        );
    }

    /// Sets the Codex server a next launch takes: the Nexus's default, which
    /// a faculty with no server of its own follows.
    fn want_codex_server(
        store: &FlowStore,
        _address: &signal_flow::Address,
        server: Option<flow_ethos::CodexServer>,
    ) {
        store
            .configure_change(meta_signal_flow::ConfigurationChange::DefaultCodexServer(
                server,
            ))
            .expect("the default Codex server configured");
    }

    #[test]
    fn a_codex_launch_is_pinned_to_its_server_and_a_thread_keeps_it_across_a_change() {
        use super::codex_server_pin::{PinsCodexLaunches, ReadsCodexPlacement};
        use crate::codex::CodexPlacement;
        use flow_ethos::CodexServer;
        use meta_signal_flow::CodexEndpointKey;
        let fixture = StoreFixture::new();
        let store = fixture.store();
        // Both servers list the model, so only a chosen server places it.
        let mut runtime = store.runtime_configuration().unwrap();
        for endpoint in [&mut runtime.stable_codex.0, &mut runtime.next_codex.0] {
            endpoint
                .model_name_vector
                .push(flow_ethos::ModelName("gpt-6-luna".into()));
        }
        store.configure_runtime(runtime).unwrap();
        let bound = |request: &str, flow: &str, server: Option<CodexServer>| {
            let mut launch = fixture.composed_launch(request, &"2".repeat(64));
            launch.launch_profile.model_name = flow_ethos::ModelName("gpt-6-luna".into());
            want_codex_server(&store, &launch.launch_profile.address, server);
            assert!(matches!(
                store
                    .reserve_launch_attempt(&launch, fixture.origin())
                    .unwrap(),
                LaunchAttemptReservation::Reserved(_)
            ));
            store
                .record_native_launch_intent(NativeLaunchIntent {
                    launch_request_id: launch.launch_profile.launch_request_id.clone(),
                    prompt_sha256: launch.first_prompt_payload.prompt_sha256.clone(),
                    harness_kind: HarnessKind::Codex,
                    model_name: launch.launch_profile.model_name.clone(),
                    effort: launch.launch_profile.effort.clone(),
                    system_prompt_sha256: launch.system_prompt.system_prompt_sha256.clone(),
                    prompt_sha256_vector: vec![launch.first_prompt_payload.prompt_sha256.clone()],
                })
                .unwrap();
            assert!(
                store
                    .record_native_launch_binding(NativeLaunchBinding {
                        launch_request_id: launch.launch_profile.launch_request_id.clone(),
                        flow_id: flow_ethos::FlowId(flow.into()),
                        native_session_id: signal_flow::NativeSessionId(format!("{flow}-thread")),
                        harness_kind: HarnessKind::Codex,
                        herdr_pane_binding: fixture.pane(request),
                    })
                    .unwrap()
            );
            launch
        };
        let server = |placement: CodexPlacement| match placement {
            CodexPlacement::Pinned(pinned) => Some(pinned.server),
            CodexPlacement::ByModel => None,
        };
        // Across: the thread launched with Second runs on Second.
        let across = bound("codex-across", "a1c055", Some(CodexServer::Second));
        assert_eq!(
            server(store.codex_placement_of_launch("codex-across").unwrap()),
            Some(CodexEndpointKey::Legacy(CodexServer::Second))
        );
        // Back: the faculty's server is changed and its successor launched;
        // the successor runs on First, the predecessor still on Second.
        bound("codex-back", "ba0c4e", Some(CodexServer::First));
        assert_eq!(
            server(store.codex_placement_of_flow("ba0c4e").unwrap()),
            Some(CodexEndpointKey::Legacy(CodexServer::First))
        );
        assert_eq!(
            server(store.codex_placement_of_flow("a1c055").unwrap()),
            Some(CodexEndpointKey::Legacy(CodexServer::Second))
        );
        // A launch already pinned keeps its pin, whatever is chosen since.
        store.pin_codex_launch(&across).unwrap();
        assert_eq!(
            server(store.codex_placement_of_launch("codex-across").unwrap()),
            Some(CodexEndpointKey::Legacy(CodexServer::Second))
        );
        // A thread no pin names, as every thread before pins, is placed by
        // its model.
        assert_eq!(
            store.codex_placement_of_flow("0ld5ea").unwrap(),
            CodexPlacement::ByModel
        );
        // With no server chosen, a model both list is refused before
        // anything is reserved, never guessed onto either server.
        let mut unchosen = fixture.composed_launch("codex-unchosen", &"3".repeat(64));
        unchosen.launch_profile.model_name = flow_ethos::ModelName("gpt-6-luna".into());
        want_codex_server(&store, &unchosen.launch_profile.address, None);
        assert!(matches!(
            store.reserve_launch_attempt(&unchosen, fixture.origin()),
            Err(super::StoreError::CodexServerUnserved(
                crate::codex::CodexServerUnserved::Ambiguous(_)
            ))
        ));
        assert!(store.launch_attempt("codex-unchosen").unwrap().is_none());
    }

    /// A thread pinned to Second, whose slot is then declared with another
    /// app-server: the pin keeps the endpoint it was made with, and the
    /// thread is refused there rather than carried to the new one.
    #[test]
    fn a_pinned_thread_is_refused_after_its_slot_is_declared_with_another_endpoint() {
        use super::codex_server_pin::{PinsCodexLaunches, ReadsCodexPlacement};
        use crate::codex::{
            CodexAdapterUnavailable, CodexEndpoints, CodexPlacement, CodexUnplaced,
            SelectsCodexEndpoint,
        };
        use flow_ethos::CodexServer;
        use meta_signal_flow::CodexEndpointKey;
        let fixture = StoreFixture::new();
        let store = fixture.store();
        let mut launch = fixture.composed_launch("codex-moved", &"5".repeat(64));
        // gpt-6-astra is listed by the second server alone.
        launch.launch_profile.model_name = flow_ethos::ModelName("gpt-6-astra".into());
        launch.harness_kind = HarnessKind::Codex;
        want_codex_server(
            &store,
            &launch.launch_profile.address,
            Some(CodexServer::Second),
        );
        store.pin_codex_launch(&launch).unwrap();
        let CodexPlacement::Pinned(pinned) =
            store.codex_placement_of_launch("codex-moved").unwrap()
        else {
            panic!("the launch is pinned")
        };
        let before = CodexEndpoints::from(&store.runtime_configuration().unwrap());
        assert!(
            before
                .endpoint_for(&CodexPlacement::Pinned(pinned.clone()), "gpt-6-astra")
                .is_ok()
        );
        let mut runtime = store.runtime_configuration().unwrap();
        runtime.next_codex.0.control_socket_path =
            flow_ethos::ControlSocketPath("/run/another-codex.sock".into());
        store.configure_runtime(runtime).unwrap();
        let after = CodexEndpoints::from(&store.runtime_configuration().unwrap());
        assert_eq!(
            store.codex_placement_of_launch("codex-moved").unwrap(),
            CodexPlacement::Pinned(pinned.clone())
        );
        assert!(matches!(
            after.endpoint_for(&CodexPlacement::Pinned(pinned), "gpt-6-astra"),
            Err(CodexAdapterUnavailable::Unplaced(CodexUnplaced::Moved(
                CodexEndpointKey::Legacy(CodexServer::Second)
            )))
        ));
        want_codex_server(&store, &launch.launch_profile.address, None);
    }

    #[test]
    fn a_chosen_codex_server_that_does_not_list_the_model_refuses_the_reservation() {
        use flow_ethos::CodexServer;
        use meta_signal_flow::CodexEndpointKey;
        let fixture = StoreFixture::new();
        let store = fixture.store();
        let mut launch = fixture.composed_launch("codex-unlisted", &"4".repeat(64));
        // gpt-6-astra is listed by the second server alone.
        launch.launch_profile.model_name = flow_ethos::ModelName("gpt-6-astra".into());
        want_codex_server(
            &store,
            &launch.launch_profile.address,
            Some(CodexServer::First),
        );
        let refused = store.reserve_launch_attempt(&launch, fixture.origin());
        want_codex_server(&store, &launch.launch_profile.address, None);
        assert!(matches!(
            refused,
            Err(super::StoreError::CodexServerUnserved(
                crate::codex::CodexServerUnserved::Unlisted(
                    CodexEndpointKey::Legacy(CodexServer::First),
                    _
                )
            ))
        ));
        assert!(store.launch_attempt("codex-unlisted").unwrap().is_none());
    }
}

pub(crate) mod unregistration;
