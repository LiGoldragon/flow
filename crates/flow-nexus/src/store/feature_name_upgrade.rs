//! The Memory 0.78 and 0.79 wrote, read and upgraded in place by 0.80.
//!
//! 0.80 names a leave-out by the feature a harness declares, where 0.79 had a
//! closed enum of 26 variants, and drops the Codex tool groups for the same
//! declarations. Eight stored families change layout: the permaflow
//! declarations, the launch attempts, the launch outcomes, the ordered
//! replacements, the unbegun launches, the launch claim attempts, the
//! launches without panes and the native absences. Each declares its 0.79
//! identity as a predecessor and is upgraded on open, row by row, before
//! anything is registered. A store 0.78 wrote has the same eight families, so
//! its open takes the 0.78 step first and this one after it.
//!
//! The Codex tool group families are converted into what replaces them and
//! left as they are, retired. Every record without a faithful mapping
//! refuses the open before the first write: the refusal names each record.
//! The store is stamped 0.80 once, after every step.

pub(super) mod frozen;
mod plan;
mod scan;
mod table;
#[cfg(test)]
pub(in crate::store) mod fixtures;
#[cfg(test)]
mod tests;

use self::frozen::{
    LAUNCH_ATTEMPT_SCHEMA_V5, LAUNCH_CLAIM_ATTEMPT_SCHEMA_V1, LAUNCH_NO_PANE_SCHEMA_V1,
    LAUNCH_OUTCOME_SCHEMA_V11, METAFLOW_CONFIGURATION_SCHEMA_V10, NATIVE_ABSENCE_SCHEMA_V1,
    ORDERED_REPLACEMENT_SCHEMA_V2, UNBEGUN_LAUNCH_SCHEMA_V1,
    LaunchClaimAttemptBefore, LaunchNoPaneRecordBefore, NativeAbsenceRecordBefore,
    OrderedReplacementBefore, StoredCodexSettingsPinBefore, StoredCodexToolGroupBefore,
    StoredCodexToolGroupsLeftOutBefore, StoredLaunchAttemptBefore, StoredLaunchOutcomeBefore,
    StoredMetaMetaflowConfigurationBefore, UnbegunLaunchBefore,
};
use self::plan::{BecomesSetting as _, CodexToolGroup, CodexToolGroups, PostPlan};
use super::delivery_cursor_upgrade::{HoldsFamilyBefore as _, UpgradesBeforeNoCursor};
use super::harness_features::{DescribesHarnessFeatureTables as _, StoredHarnessFeatures};
use super::ReadsFlowMemory as _;
use super::writer_version::VersionsState as _;
use super::{FlowStore, FlowStoreState, STATE_KEY, StoreError};
use crate::generated::memory::{NexusVersion, StoredLaunchAttempt};
use rkyv::api::high::{HighDeserializer, HighSerializer, HighValidator};
use rkyv::rancor::Error as ArchiveError;
use rkyv::ser::allocator::ArenaHandle;
use rkyv::util::AlignedVec;
use sema_engine::{
    Engine, MemoryUpgrades, QueryPlan, RecordKey, SchemaHash, UpgradeOutcome,
};
use signal_flow::LeaveOut;
use std::fmt;

pub(crate) use self::scan::ScansBeforeFeatureNames;

/// Why a 0.79 record has no faithful mapping, or cannot be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unfaithful {
    /// A launch refused for naming a leave-out 0.79 held indispensable:
    /// 0.80 refuses no leave-out as indispensable. The old leave-out's name.
    Indispensable(String),
    /// A launch refused for naming a leave-out 0.79 held to need another:
    /// 0.80 holds no such rule. The old leave-out's name.
    NeedsWorkflowLeftOut(String),
    /// A Codex tool group named as a feature of the Codex harness the
    /// upgrade restores, with other settings. The shared name.
    CollidingCodexToolGroup(String),
    /// A Codex tool group a permaflow left out that no configuration held:
    /// 0.79 passed it over. The group's name.
    UndefinedCodexToolGroup(String),
    /// A leave-out no restored declaration holds a feature for.
    UndeclaredFeature(String),
    /// A record that cannot be read as the layout 0.79 wrote.
    Undecodable(String),
}

impl fmt::Display for Unfaithful {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Indispensable(leave_out) => {
                write!(formatter, "LeaveOutRefusal::Indispensable({leave_out})")
            }
            Self::NeedsWorkflowLeftOut(leave_out) => {
                write!(formatter, "LeaveOutRefusal::NeedsWorkflowLeftOut({leave_out})")
            }
            Self::CollidingCodexToolGroup(feature) => write!(
                formatter,
                "the Codex tool group {feature} is a feature of the Codex harness with other settings"
            ),
            Self::UndefinedCodexToolGroup(group) => write!(
                formatter,
                "the left-out Codex tool group {group} is held by no configuration"
            ),
            Self::UndeclaredFeature(feature) => {
                write!(formatter, "no declaration holds the feature {feature}")
            }
            Self::Undecodable(reason) => write!(formatter, "it cannot be read: {reason}"),
        }
    }
}

/// One record of a store that 0.80 cannot upgrade faithfully: its table, its
/// key and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnfaithfulRecord {
    pub table: String,
    pub key: String,
    pub cause: Unfaithful,
}

/// Every record of a store that 0.80 cannot upgrade faithfully.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnfaithfulRecords(pub Vec<UnfaithfulRecord>);

impl fmt::Display for UnfaithfulRecords {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (at, record) in self.0.iter().enumerate() {
            if at > 0 {
                formatter.write_str("; ")?;
            }
            write!(
                formatter,
                "{} record {:?}: {}",
                record.table, record.key, record.cause
            )?;
        }
        Ok(())
    }
}

/// A value carried to the type of the same declaration by its archive. The
/// retained crates and the current ones declare a type identically, and an
/// archive is the layout of the declaration alone.
pub(crate) fn cross<Old, New>(value: &Old) -> Result<New, Unfaithful>
where
    Old: for<'a> rkyv::Serialize<HighSerializer<AlignedVec, ArenaHandle<'a>, ArchiveError>>,
    New: rkyv::Archive,
    New::Archived: rkyv::Deserialize<New, HighDeserializer<ArchiveError>>
        + for<'a> rkyv::bytecheck::CheckBytes<HighValidator<'a, ArchiveError>>,
{
    let bytes = rkyv::to_bytes::<ArchiveError>(value)
        .map_err(|error| Unfaithful::Undecodable(error.to_string()))?;
    rkyv::from_bytes::<New, ArchiveError>(&bytes)
        .map_err(|error| Unfaithful::Undecodable(error.to_string()))
}

/// The 0.79 identity of a family 0.80 changes, by its table.
pub(crate) trait NamesIdentityBeforeFeatureNames {
    fn identity_before_feature_names(table_key: &str) -> Option<(&'static str, SchemaHash)>;
}

impl NamesIdentityBeforeFeatureNames for FlowStore {
    fn identity_before_feature_names(table_key: &str) -> Option<(&'static str, SchemaHash)> {
        use super::{
            launch_no_pane, launch_reservation_owner, metaflow_declaration, native_absence,
            ordered_replacement, unbegun_launch,
        };
        let (family, label) = if table_key == metaflow_declaration::META_METAFLOW_CONFIGURATION_TABLE_NAME.as_str() {
            (
                metaflow_declaration::META_METAFLOW_CONFIGURATION_FAMILY,
                METAFLOW_CONFIGURATION_SCHEMA_V10,
            )
        } else if table_key == super::FLOW_LAUNCH_ATTEMPT_TABLE_NAME.as_str() {
            ("flow-nexus-launch-attempt", LAUNCH_ATTEMPT_SCHEMA_V5)
        } else if table_key == super::FLOW_LAUNCH_OUTCOME_TABLE_NAME.as_str() {
            ("flow-nexus-launch-outcome", LAUNCH_OUTCOME_SCHEMA_V11)
        } else if table_key == ordered_replacement::ORDERED_REPLACEMENT_TABLE_NAME.as_str() {
            (
                ordered_replacement::ORDERED_REPLACEMENT_FAMILY,
                ORDERED_REPLACEMENT_SCHEMA_V2,
            )
        } else if table_key == unbegun_launch::TABLE {
            (unbegun_launch::FAMILY, UNBEGUN_LAUNCH_SCHEMA_V1)
        } else if table_key == launch_reservation_owner::CLAIM_TABLE {
            (
                launch_reservation_owner::CLAIM_FAMILY,
                LAUNCH_CLAIM_ATTEMPT_SCHEMA_V1,
            )
        } else if table_key == launch_no_pane::TABLE {
            (launch_no_pane::FAMILY, LAUNCH_NO_PANE_SCHEMA_V1)
        } else if table_key == native_absence::TABLE {
            (native_absence::FAMILY, NATIVE_ABSENCE_SCHEMA_V1)
        } else {
            return None;
        };
        Some((family, SchemaHash::for_label(label)))
    }
}

/// Whether a Flow version wrote the format whose leave-outs are the closed
/// enum: 0.78 and 0.79, the last two.
pub(crate) trait WroteClosedLeaveOuts {
    fn wrote_closed_leave_outs(&self) -> bool;
}

impl WroteClosedLeaveOuts for NexusVersion {
    fn wrote_closed_leave_outs(&self) -> bool {
        matches!((self.major.0, self.subversion.0), (0, 78) | (0, 79))
    }
}

/// The launch attempts' family, with its 0.79 predecessor.
pub(crate) trait DescribesLaunchAttemptTable {
    fn descriptor() -> sema_engine::TableDescriptor<StoredLaunchAttempt>;
}

impl DescribesLaunchAttemptTable for StoredLaunchAttempt {
    fn descriptor() -> sema_engine::TableDescriptor<StoredLaunchAttempt> {
        use sema_engine::MemoryDefinition as _;
        sema_engine::TableDescriptor::<StoredLaunchAttempt>::new(
            super::FLOW_LAUNCH_ATTEMPT_TABLE_NAME,
            sema_engine::FamilyName::new("flow-nexus-launch-attempt"),
            StoredLaunchAttempt::schema_hash(),
        )
        .with_predecessor::<StoredLaunchAttemptBefore>()
    }
}


/// What one family's upgrade came to: whether rows were upgraded.
trait SettlesFeatureNameUpgrade {
    fn settled(self, family: &str) -> Result<bool, StoreError>;
}

impl<Current, Refusal: fmt::Debug> SettlesFeatureNameUpgrade for UpgradeOutcome<Current, Refusal> {
    fn settled(self, family: &str) -> Result<bool, StoreError> {
        match self {
            UpgradeOutcome::Upgraded(_) => Ok(true),
            UpgradeOutcome::AlreadyCurrent(_) => Ok(false),
            UpgradeOutcome::Refused(refusal) => Err(StoreError::FeatureNameUpgrade(format!(
                "{family} refused: {refusal:?}"
            ))),
            UpgradeOutcome::Failed(failure) => Err(StoreError::FeatureNameUpgrade(format!(
                "{family} failed: {failure:?}"
            ))),
        }
    }
}

/// Upgrades the store of 0.78 or 0.79 to 0.80: the 0.78 families first, then
/// every family this step changes that the store holds at its 0.79
/// identity, then what the Codex tool groups become, and the stamp, once.
pub(crate) trait UpgradesBeforeFeatureNames {
    fn upgrade_before_feature_names(engine: &mut Engine) -> Result<(), StoreError>;
}

/// The rows a store holds of the Codex tool group families.
trait ReadsCodexToolGroupFamilies {
    fn codex_tool_groups(engine: &mut Engine) -> Result<CodexToolGroups, StoreError>;
}

/// Whether the store holds a table under the identity `Before` declares.
fn holds_before<Before: sema_engine::MemoryDefinition>(engine: &Engine) -> bool {
    engine.holds_family_before::<Before>()
}

impl ReadsCodexToolGroupFamilies for FlowStore {
    fn codex_tool_groups(engine: &mut Engine) -> Result<CodexToolGroups, StoreError> {
        use super::leave_out_upgrade::NamesRetiredCodexToolGroupFamilies as _;
        use sema_engine::{FamilyName, MemoryDefinition as _, TableDescriptor, TableName};
        let mut found = CodexToolGroups::default();
        if holds_before::<StoredCodexToolGroupBefore>(engine) {
            let (family, _) = Self::retired_codex_tool_group_identity(
                "flow_nexus_meta_codex_tool_groups",
            )
            .ok_or(StoreError::StateInvariant)?;
            let table = engine.register_table(TableDescriptor::<StoredCodexToolGroupBefore>::new(
                TableName::new("flow_nexus_meta_codex_tool_groups"),
                FamilyName::new(family),
                StoredCodexToolGroupBefore::schema_hash(),
            ))?;
            for row in engine.match_records(QueryPlan::all(table))?.records() {
                found.groups.push(CodexToolGroup {
                    name: row.group.codex_tool_group_name.0.clone(),
                    settings: row
                        .group
                        .codex_setting_vector
                        .iter()
                        .map(|setting| setting.setting())
                        .collect(),
                });
            }
        }
        if holds_before::<StoredCodexToolGroupsLeftOutBefore>(engine) {
            let (family, _) = Self::retired_codex_tool_group_identity(
                "flow_nexus_meta_codex_tool_groups_left_out",
            )
            .ok_or(StoreError::StateInvariant)?;
            let table = engine.register_table(
                TableDescriptor::<StoredCodexToolGroupsLeftOutBefore>::new(
                    TableName::new("flow_nexus_meta_codex_tool_groups_left_out"),
                    FamilyName::new(family),
                    StoredCodexToolGroupsLeftOutBefore::schema_hash(),
                ),
            )?;
            for row in engine.match_records(QueryPlan::all(table))?.records() {
                found.left_out.push((
                    frozen::address_key(&row.left_out.address),
                    row.left_out
                        .codex_tool_group_name_vector
                        .iter()
                        .map(|name| name.0.clone())
                        .collect(),
                ));
            }
        }
        if holds_before::<StoredCodexSettingsPinBefore>(engine) {
            let (family, _) =
                Self::retired_codex_tool_group_identity("flow_nexus_codex_setting_pins")
                    .ok_or(StoreError::StateInvariant)?;
            let table = engine.register_table(TableDescriptor::<StoredCodexSettingsPinBefore>::new(
                TableName::new("flow_nexus_codex_setting_pins"),
                FamilyName::new(family),
                StoredCodexSettingsPinBefore::schema_hash(),
            ))?;
            for row in engine.match_records(QueryPlan::all(table))?.records() {
                found.pins.push((
                    row.launch_request_id.clone(),
                    row.settings.iter().map(|setting| setting.setting()).collect(),
                ));
            }
        }
        Ok(found)
    }
}

impl UpgradesBeforeFeatureNames for FlowStore {
    fn upgrade_before_feature_names(engine: &mut Engine) -> Result<(), StoreError> {
        use super::launch_no_pane::{DescribesLaunchNoPaneTable, LaunchNoPaneRecord};
        use super::launch_reservation_owner::{
            DescribesLaunchClaimAttemptTable, LaunchClaimAttempt,
        };
        use super::metaflow_declaration::StoredMetaMetaflowConfiguration;
        use super::native_absence::{DescribesNativeAbsenceTable, NativeAbsenceRecord};
        use super::ordered_replacement::{DescribesOrderedReplacementTable, OrderedReplacement};
        use super::recovery_upgrade::DescribesLaunchOutcomeTables as _;
        use super::unbegun_launch::{DescribesUnbegunLaunchTable, UnbegunLaunch};
        use crate::generated::memory::StoredLaunchOutcome;

        let state = engine.register_table(FlowStoreState::descriptor())?;
        let rows = engine.match_records(QueryPlan::key(state, RecordKey::new(STATE_KEY)))?;
        let held = match rows.records() {
            // A store being created holds no state yet.
            [] => return Ok(()),
            [held] => held,
            _ => return Err(StoreError::StateInvariant),
        };
        if !held.nexus_version.wrote_closed_leave_outs() {
            return Ok(());
        }
        let next_flow_number = held.next_flow_number;

        // What the Codex families hold is read before any write: a colliding
        // group refuses the open, as the scan before the open refuses it.
        let groups = Self::codex_tool_groups(engine)?;
        PostPlan::declarations(&groups)
            .map_err(|records| StoreError::UpgradeRefused {
                path: String::new(),
                records: UnfaithfulRecords(records),
            })?;

        <FlowStore as UpgradesBeforeNoCursor>::upgrade_before_no_cursor(engine)?;

        if holds_before::<StoredMetaMetaflowConfigurationBefore>(engine) {
            engine
                .upgrade_table::<StoredMetaMetaflowConfigurationBefore, StoredMetaMetaflowConfiguration>(
                    <StoredMetaMetaflowConfiguration as super::metaflow_declaration::DescribesMetaflowDeclarationTable>::descriptor(),
                )
                .settled("the permaflow declarations")?;
        }
        if holds_before::<StoredLaunchAttemptBefore>(engine) {
            engine
                .upgrade_table::<StoredLaunchAttemptBefore, StoredLaunchAttempt>(
                    <StoredLaunchAttempt as DescribesLaunchAttemptTable>::descriptor(),
                )
                .settled("the launch attempts")?;
        }
        if holds_before::<StoredLaunchOutcomeBefore>(engine) {
            engine
                .upgrade_table::<StoredLaunchOutcomeBefore, StoredLaunchOutcome>(
                    FlowStore::launch_outcome_descriptor(),
                )
                .settled("the launch outcomes")?;
        }
        if holds_before::<OrderedReplacementBefore>(engine) {
            engine
                .upgrade_table::<OrderedReplacementBefore, OrderedReplacement>(
                    <OrderedReplacement as DescribesOrderedReplacementTable>::descriptor(),
                )
                .settled("the ordered replacements")?;
        }
        if holds_before::<UnbegunLaunchBefore>(engine) {
            engine
                .upgrade_table::<UnbegunLaunchBefore, UnbegunLaunch>(
                    <UnbegunLaunch as DescribesUnbegunLaunchTable>::descriptor(),
                )
                .settled("the unbegun launches")?;
        }
        if holds_before::<LaunchClaimAttemptBefore>(engine) {
            engine
                .upgrade_table::<LaunchClaimAttemptBefore, LaunchClaimAttempt>(
                    <LaunchClaimAttempt as DescribesLaunchClaimAttemptTable>::descriptor(),
                )
                .settled("the launch claim attempts")?;
        }
        if holds_before::<LaunchNoPaneRecordBefore>(engine) {
            engine
                .upgrade_table::<LaunchNoPaneRecordBefore, LaunchNoPaneRecord>(
                    <LaunchNoPaneRecord as DescribesLaunchNoPaneTable>::descriptor(),
                )
                .settled("the launches without panes")?;
        }
        if holds_before::<NativeAbsenceRecordBefore>(engine) {
            engine
                .upgrade_table::<NativeAbsenceRecordBefore, NativeAbsenceRecord>(
                    <NativeAbsenceRecord as DescribesNativeAbsenceTable>::descriptor(),
                )
                .settled("the native absences")?;
        }

        // The launches in flight, and the permaflows, as the upgraded
        // families now hold them.
        let attempts: Vec<signal_flow::LaunchAttempt> = if engine
            .list_tables()
            .iter()
            .any(|table| table.identity().table_name() == super::FLOW_LAUNCH_ATTEMPT_TABLE_NAME.as_str())
        {
            let table =
                engine.register_table(<StoredLaunchAttempt as DescribesLaunchAttemptTable>::descriptor())?;
            engine
                .match_records(QueryPlan::all(table))?
                .records()
                .iter()
                .map(|stored| stored.launch_attempt.clone())
                .collect()
        } else {
            Vec::new()
        };
        let plan = PostPlan::drawn(&attempts, &groups).map_err(|records| {
            StoreError::UpgradeRefused {
                path: String::new(),
                records: UnfaithfulRecords(records),
            }
        })?;

        let harness_features = engine.register_table(StoredHarnessFeatures::descriptor())?;
        let mut commit = engine
            .begin_atomic_commit()
            .assert(
                harness_features,
                StoredHarnessFeatures {
                    harness: plan.claude.clone(),
                },
            )
            .assert(
                harness_features,
                StoredHarnessFeatures {
                    harness: plan.codex.clone(),
                },
            );
        if !plan.leave_outs.is_empty() {
            let metaflows = engine.register_table(
                <StoredMetaMetaflowConfiguration as super::metaflow_declaration::DescribesMetaflowDeclarationTable>::descriptor(),
            )?;
            for stored in engine.match_records(QueryPlan::all(metaflows))?.records() {
                let key = FlowStore::address_record_key(&stored.configure_metaflow.address);
                let Some((_, added)) = plan.leave_outs.iter().find(|(address, _)| address == &key)
                else {
                    continue;
                };
                let mut declared = stored.clone();
                for feature in added {
                    if !declared
                        .configure_metaflow
                        .leave_outs
                        .0
                        .iter()
                        .any(|held| &held.0 == feature)
                    {
                        declared
                            .configure_metaflow
                            .leave_outs
                            .0
                            .push(LeaveOut(feature.clone()));
                    }
                }
                commit = commit.mutate(metaflows, declared);
            }
        }
        if !plan.pins.is_empty() {
            let pins = engine.register_table(
                <super::harness_features::StoredLaunchEffectsPin as super::harness_features::DescribesHarnessFeatureTables>::descriptor(),
            )?;
            for pin in &plan.pins {
                commit = commit.assert(pins, pin.clone());
            }
        }
        commit = commit.mutate(
            state,
            FlowStoreState {
                next_flow_number,
                nexus_version: FlowStoreState::writer(),
            },
        );
        engine.commit_atomic(commit)?;
        Ok(())
    }
}
