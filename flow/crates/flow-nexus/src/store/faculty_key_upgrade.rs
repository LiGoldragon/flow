//! The Matrix 0.97 wrote, upgraded in place to the current writer: the
//! faculty-key crossing introduced at 0.98 and the minted-word crossing
//! introduced at 0.99 are staged in the same transaction.
//!
//! Before 0.98 a faculty was named by an Address, the three fields
//! `{ Aspect Topic Model }`, and every family that held a name was keyed by
//! the Address's text and held the Address in its rows. 0.98 names a faculty
//! by its `Faculty`, `{ Role Domain }`, and keys a faculty's rows by
//! `{role}:{domain}`. So every family keyed by an Address or holding one
//! changes layout, and its identity changes with it.
//!
//! The directory, the faculty directory family, says which faculty each
//! Address named: one to one, because an Address was a faculty's current
//! address. The upgrade reads it first, then converts every family in one
//! atomic evolution of Sema Engine: each family's rows are read with the
//! frozen types of 0.97 (`frozen`), crossed to the 0.98 type of the same
//! declaration, and written under the key the 0.98 row names, the old rows
//! retracted, the family's identity moved, and the store stamped with the running version in the
//! same commit. A crash before the commit leaves the store as 0.97 left it;
//! after it, as the running writer holds it, so the upgrade has no state in between and no
//! resume.
//!
//! A row whose Address no faculty held is dropped, and logged: it names
//! nothing 0.98 can keep. A row that holds a sender no faculty held keeps its
//! row and reads the sender as unknown.
//!
//! 0.98 also tracks no request. A Task is its text alone, so every message a
//! row holds crosses with its Task's minutes dropped; a request id keeps its
//! binding to the delivery that asked it and drops its state; and the five
//! families that tracked requests are retired: their rows are dropped in the
//! same commit, and each stays registered, empty, under the identity 0.97
//! gave it (`retired_families`).
//!
//! The crossings of the types that hold an Address, or a type 0.98
//! reshaped, are generated, by `tools/faculty-key-crossing/generate.py`,
//! from the declarations of 0.97 and 0.98 (`crossing.rs`); those that stand
//! for an Address or are no rename are `manual`, the rows the store modules
//! declare by hand are `rows`.

use self::context::{Context, Crosses, Refusal, cross};
use super::faculties::StoredFaculty;
use super::retired_families::NamesRetiredRequestTrackingFamilies as _;
use super::writer_version::{ReadsStampedWriter as _, VersionsState as _};
use super::{
    FLOW_SCHEMA_VERSION, FlowStore, FlowStoreState, ReadsFlowMemory as _, STATE_KEY, StoreError,
};
use crate::generated::memory::{
    AttemptMembership, CallerOnlyRegistration, Compaction, CurrentLogicalDelivery, DeliverCall,
    DeliveryConfiguration, FacultyHold, Flow, FreshLaunchCohort, HandoverMemory, HandoverReminder,
    LogicalDeliveryEvent, LogicalDeliveryPurpose, OrderedReplacement, PendingHandover, PendingReap,
    PullOnlyReturn, QueueDeliveryAttempt, RequestIdBinding, ScheduledReminder,
    SimplifiedReplyBinding, StoredDeliveryRequest, StoredHeartbeatStanding, StoredLaunchAttempt,
    StoredLaunchOutcome, StoredMetaHarnessFlagsConfiguration, StoredMetaHeartbeatConfiguration,
    StoredMetaInvestigationConfiguration, StoredMetaMetaflowConfiguration,
    StoredMetaNexusConfiguration, StoredMetaProtectedFacultyConfiguration, StoredMetaflow,
    StoredMetaflowLock, StoredMetaflowProcess, StoredPermaflowHold, StoredRestart, StoredRole,
    StoredSendOutcome, SuccessorIntent, TurnEndRecord,
};
use crate::generated::send_tool::SendCall;
use crate::store::{
    down, force_assign, launch_no_pane, launch_reservation_owner, native_absence,
    responder_authority, unbegun_launch, unregistration,
};
use ::predecessor_flow_ethos as old_ethos;
use rkyv::api::high::HighDeserializer;
use rkyv::bytecheck::CheckBytes;
use rkyv::rancor::{self, Strategy};
use rkyv::validation::Validator;
use rkyv::validation::archive::ArchiveValidator;
use rkyv::validation::shared::SharedValidator;
use sema_engine::{
    AtomicCommit, AtomicEvolution, Engine, EngineOpen, EngineRecord, EngineStoredValue, FamilyName,
    MemoryDefinition, MemoryVersion, QueryPlan, RecordKey, SchemaHash, SchemaVersion,
    TableDescriptor, TableName, TableReference,
};
use std::path::Path;

pub(crate) mod context;
mod crossing;
pub(crate) mod frozen;
mod manual;
mod rows;

/// The Flow version whose Matrix this upgrade reads: its major and
/// subversion, which are the Matrix's format.
const FORMER_FORMAT: (i64, i64) = (0, 97);

/// A row the upgrade did not carry, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DroppedRow {
    pub(crate) table: &'static str,
    pub(crate) key: String,
    pub(crate) refusal: Refusal,
}

impl std::fmt::Display for DroppedRow {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "{} row {:?} dropped: {}",
            self.table, self.key, self.refusal
        )
    }
}

/// What one upgrade did: how many rows each family carried, which rows it
/// dropped, and how many rows each retired family held, all dropped.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct FacultyKeyUpgradeReport {
    pub(crate) carried: Vec<(&'static str, usize)>,
    pub(crate) dropped: Vec<DroppedRow>,
    pub(crate) retired: Vec<(&'static str, usize)>,
}

impl FacultyKeyUpgradeReport {
    /// The lines the open logs: every dropped row, every retired family,
    /// then the families carried.
    pub(crate) fn lines(&self) -> Vec<String> {
        let mut lines: Vec<String> = self
            .dropped
            .iter()
            .map(|row| format!("flow-nexus: faculty-key upgrade: {row}"))
            .collect();
        lines.extend(self.retired.iter().map(|(table, rows)| {
            format!("flow-nexus: faculty-key upgrade: {table} retired: {rows} rows dropped")
        }));
        let rows: usize = self.carried.iter().map(|(_, rows)| rows).sum();
        let retired: usize = self.retired.iter().map(|(_, rows)| rows).sum();
        lines.push(format!(
            "flow-nexus: upgraded the 0.97 Matrix to {}: {} families, {rows} rows carried, {} dropped; {} families retired, {retired} rows dropped",
            env!("CARGO_PKG_VERSION"),
            self.carried.len(),
            self.dropped.len(),
            self.retired.len()
        ));
        lines
    }
}

/// One upgraded family's identity before and after.
#[cfg(test)]
pub(crate) struct UpgradedIdentity {
    pub(crate) table: &'static str,
    pub(crate) former_version: u32,
    pub(crate) former_hash: SchemaHash,
    pub(crate) current_version: MemoryVersion,
    pub(crate) current_hash: SchemaHash,
}

/// The families 0.98 upgrades: each by its table, the row 0.97 held (and the
/// version and label it gave the family) and the row 0.98 holds.
macro_rules! families {
    ($($table:literal => $old:ty, $version:literal, $label:literal => $new:ty;)*) => {
        $(
            impl MemoryDefinition for $old {
                fn memory_version() -> MemoryVersion {
                    MemoryVersion::new($version)
                }

                fn schema_hash() -> SchemaHash {
                    SchemaHash::for_label($label)
                }
            }
        )*

        /// What each family's old and new row declare, for the check that
        /// the table above and the store agree.
        #[cfg(test)]
        pub(crate) fn upgraded_identities() -> Vec<UpgradedIdentity> {
            vec![$(UpgradedIdentity {
                table: $table,
                former_version: $version,
                former_hash: <$old as MemoryDefinition>::schema_hash(),
                current_version: <$new as MemoryDefinition>::memory_version(),
                current_hash: <$new as MemoryDefinition>::schema_hash(),
            }),*]
        }

        /// One row of `table` as 0.97 archived it, crossed and archived as
        /// 0.98 holds it; `None` for a table the upgrade does not convert.
        #[cfg(test)]
        pub(crate) fn cross_archived(
            table: &str,
            bytes: &[u8],
            context: &Context,
        ) -> Option<Result<Vec<u8>, Refusal>> {
            match table {
                $($table => Some(tests::cross_archived_row::<$old>(bytes, context)),)*
                _ => None,
            }
        }

        pub(super) fn converts_family(table: &str) -> bool { matches!(table, $( $table )|*) }

        impl FacultyKeyUpgrade<'_> {
            fn convert_families(&mut self) -> Result<(), StoreError> {
                $( self.convert::<$old, $new>($table)?; )*
                Ok(())
            }
        }
    };
}

families! {
    "flow_nexus_meta_faculties" => frozen::StoredFaculty, 2, "flow-nexus-meta-faculties-v2" => StoredFaculty;
    "flow_nexus_metaflows" => frozen::StoredMetaflow, 9, "flow-nexus-metaflow-v9" => StoredMetaflow;
    "flow_nexus_metaflow_processes" => frozen::StoredMetaflowProcess, 2, "flow-nexus-metaflow-process-v2" => StoredMetaflowProcess;
    "flow_nexus_metaflow_locks" => frozen::StoredMetaflowLock, 2, "flow-nexus-metaflow-lock-v2" => StoredMetaflowLock;
    "flow_nexus_roles" => frozen::StoredRole, 2, "flow-nexus-role-v2" => StoredRole;
    "flow_nexus_launch_attempts" => frozen::StoredLaunchAttempt, 6, "flow-nexus-launch-attempt-v6" => StoredLaunchAttempt;
    "flow_nexus_launch_outcomes" => frozen::StoredLaunchOutcome, 13, "flow-nexus-launch-outcome-v13" => StoredLaunchOutcome;
    "flow_nexus_meta_nexus_configuration" => frozen::StoredMetaNexusConfiguration, 6, "flow-nexus-meta-nexus-configuration-v6" => StoredMetaNexusConfiguration;
    "flow_nexus_meta_investigation_configuration" => frozen::StoredMetaInvestigationConfiguration, 2, "flow-nexus-meta-investigation-configuration-v2" => StoredMetaInvestigationConfiguration;
    "flow_nexus_meta_harness_flags_configuration" => frozen::StoredMetaHarnessFlagsConfiguration, 2, "flow-nexus-meta-harness-flags-configuration-v2" => StoredMetaHarnessFlagsConfiguration;
    "flow_nexus_meta_heartbeat_configuration" => frozen::StoredMetaHeartbeatConfiguration, 2, "flow-nexus-meta-heartbeat-configuration-v2" => StoredMetaHeartbeatConfiguration;
    "flow_nexus_meta_protected_address_configuration" => frozen::StoredMetaProtectedAddressConfiguration, 1, "flow-nexus-meta-protected-address-configuration-v1" => StoredMetaProtectedFacultyConfiguration;
    "flow_nexus_meta_metaflow_configuration" => frozen::StoredMetaMetaflowConfiguration, 12, "flow-nexus-meta-metaflow-configuration-v12" => StoredMetaMetaflowConfiguration;
    "flow_nexus_heartbeat_standings" => frozen::StoredHeartbeatStanding, 2, "flow-nexus-heartbeat-standing-v2" => StoredHeartbeatStanding;
    "flow_nexus_delivery_configuration" => frozen::DeliveryConfiguration, 2, "flow-nexus-delivery-configuration-v2" => DeliveryConfiguration;
    "flow_nexus_address_holds" => frozen::AddressHold, 8, "flow-nexus-address-hold-v8" => FacultyHold;
    "flow_nexus_queue_attempt_memberships" => frozen::AttemptMembership, 1, "flow-nexus-queue-attempt-membership-v1" => AttemptMembership;
    "flow_nexus_caller_only_registrations" => frozen::CallerOnlyRegistration, 1, "flow-nexus-caller-only-registration-v1" => CallerOnlyRegistration;
    "flow_nexus_pull_only_returns" => frozen::PullOnlyReturn, 1, "flow-nexus-pull-only-return-v1" => PullOnlyReturn;
    "flow_nexus_compactions" => frozen::Compaction, 2, "flow-nexus-compaction-v2" => Compaction;
    "flow_nexus_down_permaflows" => frozen::DownRecord, 1, "flow-nexus-down-permaflow-v1" => down::DownRecord;
    "flow_nexus_implicit_down_starts" => frozen::ImplicitDownStart, 1, "flow-nexus-implicit-down-start-v1" => down::ImplicitDownStart;
    "flow_nexus_forced_seats" => frozen::ForcedSeat, 1, "flow-nexus-forced-seat-v1" => force_assign::ForcedSeat;
    "flow_nexus_fresh_launch_cohorts" => frozen::FreshLaunchCohort, 1, "flow-nexus-fresh-launch-cohort-v1" => FreshLaunchCohort;
    "flow_nexus_handovers" => frozen::HandoverMemory, 2, "flow-nexus-handover-v2" => HandoverMemory;
    "flow_nexus_handover_reminders" => frozen::HandoverReminder, 1, "flow-nexus-handover-reminder-v1" => HandoverReminder;
    "flow_nexus_launches_without_panes" => frozen::LaunchNoPaneRecord, 3, "flow-nexus-launch-no-pane-v3" => launch_no_pane::LaunchNoPaneRecord;
    "flow_nexus_launch_claim_attempts" => frozen::LaunchClaimAttempt, 3, "flow-nexus-launch-claim-attempt-v3" => launch_reservation_owner::LaunchClaimAttempt;
    "flow_nexus_native_absences" => frozen::NativeAbsenceRecord, 3, "flow-nexus-native-absence-v3" => native_absence::NativeAbsenceRecord;
    "flow_nexus_unbegun_launches" => frozen::UnbegunLaunch, 2, "flow-nexus-unbegun-launch-v2" => unbegun_launch::UnbegunLaunch;
    "flow_nexus_logical_delivery_current" => frozen::CurrentLogicalDelivery, 9, "flow-nexus-logical-delivery-current-v9" => CurrentLogicalDelivery;
    "flow_nexus_logical_delivery_events" => frozen::LogicalDeliveryEvent, 8, "flow-nexus-logical-delivery-event-v8" => LogicalDeliveryEvent;
    "flow_nexus_simplified_reply_bindings" => frozen::SimplifiedReplyBinding, 2, "flow-nexus-simplified-reply-binding-v2" => SimplifiedReplyBinding;
    "flow_nexus_logical_delivery_purposes" => frozen::LogicalDeliveryPurpose, 2, "flow-nexus-logical-delivery-purpose-v2" => LogicalDeliveryPurpose;
    "flow_nexus_deliver_calls" => frozen::DeliverCall, 3, "flow-nexus-deliver-call-v3" => DeliverCall;
    "flow_nexus_ordered_replacements" => frozen::OrderedReplacement, 3, "flow-nexus-ordered-replacement-v3" => OrderedReplacement;
    "flow_nexus_flow_transitions" => frozen::Flow, 1, "flow-nexus-flow-transitions-v1" => Flow;
    "flow_nexus_permaflow_holds" => frozen::StoredPermaflowHold, 1, "flow-nexus-permaflow-holds-v1" => StoredPermaflowHold;
    "flow_nexus_pending_handovers" => frozen::PendingHandover, 1, "flow-nexus-pending-handover-v1" => PendingHandover;
    "flow_nexus_pending_reaps" => frozen::PendingReap, 2, "flow-nexus-pending-reap-v2" => PendingReap;
    "flow_nexus_queue_delivery_requests" => frozen::StoredDeliveryRequest, 9, "flow-nexus-queue-delivery-request-v9" => StoredDeliveryRequest;
    "flow_nexus_queue_delivery_attempts" => frozen::QueueDeliveryAttempt, 11, "flow-nexus-queue-delivery-attempt-v11" => QueueDeliveryAttempt;
    "flow_nexus_scheduled_reminders" => frozen::ScheduledReminder, 1, "flow-nexus-scheduled-reminder-v1" => ScheduledReminder;
    "flow_nexus_codex_responder_authority" => frozen::ResponderAuthority, 1, "flow-nexus-codex-responder-authority-v1" => responder_authority::ResponderAuthority;
    "flow_nexus_restarts" => frozen::StoredRestart, 1, "flow-nexus-restart-v1" => StoredRestart;
    "flow_nexus_send_calls" => frozen::send_tool::SendCall, 11, "flow-nexus-send-call-v11" => SendCall;
    "flow_nexus_send_outcomes" => frozen::StoredSendOutcome, 11, "flow-nexus-send-outcome-v11" => StoredSendOutcome;
    "flow_nexus_successor_intents" => frozen::SuccessorIntent, 5, "flow-nexus-successor-intent-v5" => SuccessorIntent;
    "flow_nexus_turn_ends" => frozen::TurnEndRecord, 1, "flow-nexus-turn-end-v1" => TurnEndRecord;
    "flow_nexus_unregistered_seats" => frozen::UnregisteredSeat, 1, "flow-nexus-unregistered-seat-v1" => unregistration::UnregisteredSeat;
    "flow_nexus_request_ids" => frozen::RequestIdBinding, 1, "flow-nexus-request-id-v1" => RequestIdBinding;
}

/// The request tracking families 0.98 retires: each by its table and the row
/// 0.97 held in it, read to be dropped. Their identities are named in
/// `retired_families`.
macro_rules! retired {
    ($($table:literal => $old:ty;)*) => {
        /// Every family the upgrade retires, for the check that the table
        /// above and the store's retired identities agree.
        #[cfg(test)]
        pub(crate) fn retired_tables() -> Vec<&'static str> {
            vec![$($table),*]
        }

        impl FacultyKeyUpgrade<'_> {
            fn retire_families<Writes: RetractsRows>(
                &mut self,
                mut writes: Writes,
            ) -> Result<Writes, StoreError> {
                $( writes = self.retire::<$old, Writes>($table, writes)?; )*
                Ok(writes)
            }
        }
    };
}

retired! {
    "flow_nexus_reminders" => frozen::Reminder;
    "flow_nexus_kept_answers" => frozen::KeptAnswer;
    "flow_nexus_closed_requests" => frozen::ClosedRequest;
    "flow_nexus_meta_default_minutes_configuration" => frozen::StoredMetaDefaultMinutesConfiguration;
    "flow_nexus_meta_task_reminder_configuration" => frozen::StoredMetaTaskReminderConfiguration;
}

/// What the upgrade commits in: the evolution when a family moves, a plain
/// commit when none does. Either retracts the rows of a retired family.
trait RetractsRows: Sized {
    fn retract_row<Row>(self, table: TableReference<Row>, key: RecordKey) -> Self
    where
        Row: EngineStoredValue + Send + Sync + 'static,
        <Row as rkyv::Archive>::Archived: rkyv::Deserialize<Row, HighDeserializer<rancor::Error>>
            + for<'validation> CheckBytes<
                Strategy<Validator<ArchiveValidator<'validation>, SharedValidator>, rancor::Error>,
            >;
}

impl RetractsRows for AtomicEvolution {
    fn retract_row<Row>(self, table: TableReference<Row>, key: RecordKey) -> Self
    where
        Row: EngineStoredValue + Send + Sync + 'static,
        <Row as rkyv::Archive>::Archived: rkyv::Deserialize<Row, HighDeserializer<rancor::Error>>
            + for<'validation> CheckBytes<
                Strategy<Validator<ArchiveValidator<'validation>, SharedValidator>, rancor::Error>,
            >,
    {
        self.retract(table, key)
    }
}

impl RetractsRows for AtomicCommit {
    fn retract_row<Row>(self, table: TableReference<Row>, key: RecordKey) -> Self
    where
        Row: EngineStoredValue + Send + Sync + 'static,
        <Row as rkyv::Archive>::Archived: rkyv::Deserialize<Row, HighDeserializer<rancor::Error>>
            + for<'validation> CheckBytes<
                Strategy<Validator<ArchiveValidator<'validation>, SharedValidator>, rancor::Error>,
            >,
    {
        self.retract(table, key)
    }
}

/// The crossing of the directory's own rows: an entry keeps everything but
/// its Address.
impl Crosses for frozen::StoredFaculty {
    type Current = StoredFaculty;

    fn crosses(&self, context: &Context) -> Result<Self::Current, Refusal> {
        Ok(StoredFaculty {
            entry: self.entry.crosses(context)?,
        })
    }
}

/// The one evolution the upgrade commits, built family by family.
struct FacultyKeyUpgrade<'engine> {
    engine: &'engine mut Engine,
    context: Context,
    /// The tables the store holds, by name, with the schema hash each is
    /// registered under.
    registered: Vec<(String, SchemaHash)>,
    evolution: Option<AtomicEvolution>,
    /// How many families the evolution converts.
    evolved: usize,
    report: FacultyKeyUpgradeReport,
}

impl<'engine> FacultyKeyUpgrade<'engine> {
    fn new(engine: &'engine mut Engine) -> Result<Self, StoreError> {
        let registered: Vec<(String, SchemaHash)> = engine
            .list_tables()
            .iter()
            .map(|registration| {
                let identity = registration.identity();
                (identity.table_name().to_owned(), identity.schema_hash())
            })
            .collect();
        let context = Self::read_context(engine, &registered)?;
        let evolution = engine.begin_atomic_evolution();
        Ok(Self {
            engine,
            context,
            registered,
            evolution: Some(evolution),
            evolved: 0,
            report: FacultyKeyUpgradeReport::default(),
        })
    }

    /// The identity 0.98 gives the family in `table`, as a descriptor that
    /// names the family 0.97 held in it as its predecessor.
    fn descriptor<Old, New>(table: &'static str) -> Result<TableDescriptor<New>, StoreError>
    where
        Old: MemoryDefinition,
        New: MemoryDefinition,
    {
        let (family, schema_hash) = FlowStore::current_flow_family_identity(table)
            .ok_or_else(|| StoreError::FacultyKeyUpgrade(format!("{table} has no identity")))?;
        Ok(
            TableDescriptor::<New>::new(
                TableName::new(table),
                FamilyName::new(family),
                schema_hash,
            )
            .with_predecessor::<Old>(),
        )
    }

    /// Whether the store holds `table`, under the identity 0.97 gave it. A
    /// table held under any other identity refuses the upgrade before
    /// anything is written: a 0.97 writer leaves every family it holds
    /// under its own identity, so another one is no Matrix 0.97 wrote, and
    /// a family the upgrade passed over would leave a Matrix stamped 0.98
    /// that no open recognizes.
    fn holds_former<Old>(
        registered: &[(String, SchemaHash)],
        table: &str,
    ) -> Result<bool, StoreError>
    where
        Old: MemoryDefinition,
    {
        match registered.iter().find(|(name, _)| name == table) {
            None => Ok(false),
            Some((_, hash)) if hash == &Old::schema_hash() => Ok(true),
            Some(_) => Err(StoreError::FacultyKeyUpgrade(format!(
                "{table} is held under an identity 0.97 does not write"
            ))),
        }
    }

    /// The directory of Addresses and the flows that ran as them, read
    /// before any row crosses.
    fn read_context(
        engine: &Engine,
        registered: &[(String, SchemaHash)],
    ) -> Result<Context, StoreError> {
        let refused = |what: &str, refusal: Refusal| {
            StoreError::FacultyKeyUpgrade(format!("the {what} does not cross: {refusal}"))
        };
        let mut entries = Vec::new();
        if Self::holds_former::<frozen::StoredFaculty>(registered, "flow_nexus_meta_faculties")? {
            let descriptor = Self::descriptor::<frozen::StoredFaculty, StoredFaculty>(
                "flow_nexus_meta_faculties",
            )?;
            let inventory =
                engine.inspect_predecessor::<frozen::StoredFaculty, StoredFaculty>(&descriptor)?;
            for (_, row) in inventory.rows() {
                let faculty = cross(&row.entry.faculty)
                    .map_err(|refusal| refused("directory's faculty", refusal))?;
                entries.push((row.entry.address.clone(), faculty));
            }
        }
        let mut context = Context::from_directory(entries);
        if Self::holds_former::<frozen::StoredMetaflow>(registered, "flow_nexus_metaflows")? {
            let descriptor =
                Self::descriptor::<frozen::StoredMetaflow, StoredMetaflow>("flow_nexus_metaflows")?;
            let inventory = engine
                .inspect_predecessor::<frozen::StoredMetaflow, StoredMetaflow>(&descriptor)?;
            for (_, row) in inventory.rows() {
                let Ok(faculty) = context.faculty_of(&row.metaflow.address) else {
                    continue;
                };
                let flows = std::iter::once(&row.metaflow.state)
                    .filter_map(|state| match state {
                        old_ethos::State::Awake(flow) => Some(flow),
                        old_ethos::State::Asleep => None,
                    })
                    .chain(row.metaflow.past.0.iter());
                for flow in flows.collect::<Vec<_>>() {
                    context.remember_flow(&flow.0, faculty.clone());
                }
            }
        }
        if Self::holds_former::<frozen::ResponderAuthority>(
            registered,
            "flow_nexus_codex_responder_authority",
        )? {
            let descriptor = Self::descriptor::<
                frozen::ResponderAuthority,
                responder_authority::ResponderAuthority,
            >("flow_nexus_codex_responder_authority")?;
            let inventory = engine.inspect_predecessor::<
                frozen::ResponderAuthority,
                responder_authority::ResponderAuthority,
            >(&descriptor)?;
            for (_, row) in inventory.rows() {
                if let Ok(faculty) = context.faculty_of(&row.address) {
                    context.remember_flow(&row.flow_id.0, faculty);
                }
            }
        }
        if Self::holds_former::<frozen::UnregisteredSeat>(
            registered,
            "flow_nexus_unregistered_seats",
        )? {
            let descriptor = Self::descriptor::<
                frozen::UnregisteredSeat,
                unregistration::UnregisteredSeat,
            >("flow_nexus_unregistered_seats")?;
            let inventory = engine
                .inspect_predecessor::<frozen::UnregisteredSeat, unregistration::UnregisteredSeat>(
                    &descriptor,
                )?;
            for (_, row) in inventory.rows() {
                if let Ok(faculty) = context.faculty_of(&row.address) {
                    context.remember_flow(&row.flow_id.0, faculty);
                }
            }
        }
        Ok(context)
    }

    /// One family: its 0.97 rows read, crossed and put into the evolution
    /// under the keys 0.98 names. A family the store does not hold stays
    /// as it is.
    fn convert<Old, New>(&mut self, table: &'static str) -> Result<(), StoreError>
    where
        Old: Crosses<Current = New> + MemoryDefinition + EngineStoredValue + Send + Sync + 'static,
        <Old as rkyv::Archive>::Archived: rkyv::Deserialize<Old, HighDeserializer<rancor::Error>>
            + for<'validation> CheckBytes<
                Strategy<Validator<ArchiveValidator<'validation>, SharedValidator>, rancor::Error>,
            >,
        New: MemoryDefinition + EngineRecord + EngineStoredValue + Send + Sync + 'static,
        <New as rkyv::Archive>::Archived: rkyv::Deserialize<New, HighDeserializer<rancor::Error>>
            + for<'validation> CheckBytes<
                Strategy<Validator<ArchiveValidator<'validation>, SharedValidator>, rancor::Error>,
            >,
    {
        if !Self::holds_former::<Old>(&self.registered, table)? {
            return Ok(());
        }
        let descriptor = Self::descriptor::<Old, New>(table)?;
        let inventory = self.engine.inspect_predecessor::<Old, New>(&descriptor)?;
        let mut rows = Vec::with_capacity(inventory.rows().len());
        for (key, old) in inventory.rows() {
            match old.crosses(&self.context) {
                Ok(new) => rows.push(new),
                Err(refusal) if refusal.drops_the_row() => self.report.dropped.push(DroppedRow {
                    table,
                    key: key.to_owned_string(),
                    refusal,
                }),
                Err(refusal) => {
                    return Err(StoreError::FacultyKeyUpgrade(format!(
                        "{table} row {:?} refused: {refusal}",
                        key.to_owned_string()
                    )));
                }
            }
        }
        self.report.carried.push((table, rows.len()));
        let evolution = self
            .evolution
            .take()
            .expect("the evolution is held between families");
        self.evolution = Some(evolution.evolve(inventory, descriptor, rows));
        self.evolved += 1;
        Ok(())
    }

    /// A family 0.98 retires: its rows, read as 0.97 held them, retracted
    /// in `writes`, and its registration left as 0.97 gave it, empty. A
    /// family the store does not hold stays absent; one held under another
    /// identity refuses the upgrade, as `holds_former` does.
    fn retire<Old, Writes>(
        &mut self,
        table: &'static str,
        writes: Writes,
    ) -> Result<Writes, StoreError>
    where
        Old: EngineStoredValue + Send + Sync + 'static,
        <Old as rkyv::Archive>::Archived: rkyv::Deserialize<Old, HighDeserializer<rancor::Error>>
            + for<'validation> CheckBytes<
                Strategy<Validator<ArchiveValidator<'validation>, SharedValidator>, rancor::Error>,
            >,
        Writes: RetractsRows,
    {
        let (family, schema_hash) = FlowStore::retired_request_tracking_identity(table)
            .ok_or_else(|| {
                StoreError::FacultyKeyUpgrade(format!("{table} is no retired family"))
            })?;
        match self.registered.iter().find(|(name, _)| name == table) {
            None => return Ok(writes),
            Some((_, hash)) if *hash == schema_hash => {}
            Some(_) => {
                return Err(StoreError::FacultyKeyUpgrade(format!(
                    "{table} is held under an identity 0.97 does not write"
                )));
            }
        }
        let reference = self.engine.register_table(TableDescriptor::<Old>::new(
            TableName::new(table),
            FamilyName::new(family),
            schema_hash,
        ))?;
        let rows = self
            .engine
            .storage_reader()
            .read(|read| reference.sema_table().iter(read))
            .map_err(|error| {
                StoreError::FacultyKeyUpgrade(format!("{table} cannot be read: {error}"))
            })?;
        self.report.retired.push((table, rows.len()));
        Ok(rows.into_iter().fold(writes, |writes, (key, _)| {
            writes.retract_row(reference, RecordKey::new(key))
        }))
    }

    /// The upgrade, committed: every family, the retired families' rows and
    /// the state's stamp, in one storage transaction.
    fn commit(mut self) -> Result<FacultyKeyUpgradeReport, StoreError> {
        self.convert_families()?;
        let state_table = self.engine.register_table(FlowStoreState::descriptor())?;
        let held = self
            .engine
            .match_records(QueryPlan::key(state_table, RecordKey::new(STATE_KEY)))?;
        let [state] = held.records() else {
            return Err(StoreError::StateInvariant);
        };
        let stamped = FlowStoreState {
            next_flow_number: state.next_flow_number,
            nexus_version: FlowStoreState::writer(),
        };
        let evolution = self
            .evolution
            .take()
            .expect("the evolution is held after the families");
        // Some 0.97 families already held a Faculty (not an Address) and
        // needed no rekey in 0.98. Normalize those in this same transaction.
        // Families converted above already have current keys and words.
        use super::minted_word_upgrade::StagesMintedWords as _;
        let (evolution, renamed) =
            self.engine
                .stage_minted_words(&self.registered, evolution, true)?;
        if self.evolved + renamed == 0 {
            // A Matrix that holds none of the families: only the stamp moves,
            // and the retired families' rows leave.
            let commit = self
                .engine
                .begin_atomic_commit()
                .mutate(state_table, stamped);
            let commit = self.retire_families(commit)?;
            self.engine.commit_atomic(commit)?;
        } else {
            let evolution = self.retire_families(evolution)?;
            self.engine
                .commit_atomic_evolution(evolution.mutate(state_table, stamped))?;
        }
        Ok(self.report)
    }
}

/// Upgrades a Matrix a 0.97 writer last wrote to the format of 0.98, on open.
pub(crate) trait UpgradesBeforeFacultyKey {
    /// Reads the writer the state row of the Matrix at `path` names, without
    /// writing. A Matrix last written by 0.97 is upgraded whole, in one
    /// commit, and `Some` names what the upgrade did; any other Matrix, or
    /// none, is left as it is and `None` is answered: the open that follows
    /// recognizes a Matrix of this format and refuses any other.
    fn upgrade_before_faculty_key(
        path: &Path,
    ) -> Result<Option<FacultyKeyUpgradeReport>, StoreError>;
}

impl UpgradesBeforeFacultyKey for FlowStore {
    fn upgrade_before_faculty_key(
        path: &Path,
    ) -> Result<Option<FacultyKeyUpgradeReport>, StoreError> {
        let Some(writer) = FlowStore::stamped_writer(path)? else {
            return Ok(None);
        };
        if (writer.major.0, writer.subversion.0) != FORMER_FORMAT {
            return Ok(None);
        }
        let report = {
            let mut engine = Engine::open(EngineOpen::new(
                path,
                SchemaVersion::new(FLOW_SCHEMA_VERSION),
            ))?;
            FacultyKeyUpgrade::new(&mut engine)?.commit()?
        };
        for line in report.lines() {
            eprintln!("{line}");
        }
        Ok(Some(report))
    }
}

#[cfg(test)]
pub(crate) mod tests;
