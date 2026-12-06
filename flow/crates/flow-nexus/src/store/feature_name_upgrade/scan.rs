//! The read-only scan of a store 0.78 or 0.79 wrote, for every record 0.80
//! cannot upgrade faithfully.
//!
//! It runs inside the recognition of the store, which opens it read-only,
//! so that a refused open has written nothing: no 0.78 conversion, no
//! catalog registration, no stamp. It reads each family of the upgrade as
//! the layout it is held in, converts every record as the upgrade will, and
//! draws the plan for what the Codex tool groups become, collecting each
//! record that has no mapping and each that cannot be read.

use super::frozen::{
    BecomesCurrent, KeysOldAddress as _, LaunchClaimAttemptBefore, LaunchNoPaneRecordBefore,
    NativeAbsenceRecordBefore, OrderedReplacementBefore, StoredCodexSettingsPinBefore,
    StoredCodexToolGroupBefore, StoredCodexToolGroupsLeftOutBefore, StoredLaunchAttemptBefore,
    StoredLaunchOutcomeBefore, StoredMetaMetaflowConfigurationBefore, UnbegunLaunchBefore,
};
use super::plan::{
    BecomesSetting as _, CodexToolGroup, CodexToolGroups, DrawsPostPlan as _, PostPlan,
};
use super::{Unfaithful, UnfaithfulRecord, UnfaithfulRecords};
use crate::generated::memory::StoredLaunchAttempt;
use crate::store::{FlowStore, SEMA_CATALOG_TABLE};
use redb::ReadableTable as _;
use rkyv::api::high::{HighDeserializer, HighValidator};
use rkyv::rancor::Error as ArchiveError;
use sema_engine::TableRegistration;

/// The scan of a store the recognition holds open for reading.
pub(crate) trait ScansBeforeFeatureNames {
    /// Every record of the families 0.80 upgrades that has no faithful
    /// mapping, or none. The store is read, never written.
    fn scan_before_feature_names(read: &redb::ReadTransaction) -> Result<(), UnfaithfulRecords>;
}

/// How a family is held: not at all, under its 0.79 identity or under the
/// current one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Held {
    Absent,
    Before,
    Current,
}

struct Scanning<'a> {
    read: &'a redb::ReadTransaction,
    offenders: Vec<UnfaithfulRecord>,
}

/// What the scan reads of the store: how a family is held, its rows as the
/// layout they are in, the current record of each, and the Codex tool
/// groups.
trait ReadsHeldFamilies {
    /// How a family is held: not at all, under its 0.79 identity or under
    /// the current one.
    fn held(&mut self, table: &'static str) -> Held;

    /// Every row of a table, as the layout `Row` reads it. A row that does
    /// not read is a record with no faithful mapping.
    fn rows<Row>(&mut self, table: &'static str) -> Vec<(String, Row)>
    where
        Row: rkyv::Archive,
        Row::Archived: rkyv::Deserialize<Row, HighDeserializer<ArchiveError>>
            + for<'a> rkyv::bytecheck::CheckBytes<HighValidator<'a, ArchiveError>>;

    /// The current record of every row a 0.79 family holds that has one.
    fn converted<Before>(&mut self, table: &'static str) -> Vec<Before::Current>
    where
        Before: BecomesCurrent + rkyv::Archive,
        Before::Archived: rkyv::Deserialize<Before, HighDeserializer<ArchiveError>>
            + for<'a> rkyv::bytecheck::CheckBytes<HighValidator<'a, ArchiveError>>;

    fn codex_tool_groups(&mut self) -> CodexToolGroups;
}

impl ReadsHeldFamilies for Scanning<'_> {
    fn held(&mut self, table: &'static str) -> Held {
        let Ok(catalog) = self.read.open_table(SEMA_CATALOG_TABLE) else {
            return Held::Absent;
        };
        let Ok(Some(bytes)) = catalog.get(table) else {
            return Held::Absent;
        };
        let Ok(registration) = rkyv::from_bytes::<TableRegistration, ArchiveError>(bytes.value())
        else {
            return Held::Absent;
        };
        let before =
            <FlowStore as super::NamesIdentityBeforeFeatureNames>::identity_before_feature_names(
                table,
            );
        match before {
            Some((_, schema_hash)) if registration.identity().schema_hash() == schema_hash => {
                Held::Before
            }
            _ => Held::Current,
        }
    }

    fn rows<Row>(&mut self, table: &'static str) -> Vec<(String, Row)>
    where
        Row: rkyv::Archive,
        Row::Archived: rkyv::Deserialize<Row, HighDeserializer<ArchiveError>>
            + for<'a> rkyv::bytecheck::CheckBytes<HighValidator<'a, ArchiveError>>,
    {
        let definition = redb::TableDefinition::<String, &[u8]>::new(table);
        let Ok(rows) = self.read.open_table(definition) else {
            return Vec::new();
        };
        let Ok(iterated) = rows.iter() else {
            return Vec::new();
        };
        let mut read = Vec::new();
        for entry in iterated {
            let Ok((key, bytes)) = entry else { continue };
            let key = key.value();
            match rkyv::from_bytes::<Row, ArchiveError>(bytes.value()) {
                Ok(row) => read.push((key, row)),
                Err(error) => self.offenders.push(UnfaithfulRecord {
                    table: table.to_owned(),
                    key,
                    cause: Unfaithful::Undecodable(error.to_string()),
                }),
            }
        }
        read
    }

    fn converted<Before>(&mut self, table: &'static str) -> Vec<Before::Current>
    where
        Before: BecomesCurrent + rkyv::Archive,
        Before::Archived: rkyv::Deserialize<Before, HighDeserializer<ArchiveError>>
            + for<'a> rkyv::bytecheck::CheckBytes<HighValidator<'a, ArchiveError>>,
    {
        let mut kept = Vec::new();
        for (key, row) in self.rows::<Before>(table) {
            match row.current_record() {
                Ok(current) => kept.push(current),
                Err(cause) => self.offenders.push(UnfaithfulRecord {
                    table: table.to_owned(),
                    key,
                    cause,
                }),
            }
        }
        kept
    }

    fn codex_tool_groups(&mut self) -> CodexToolGroups {
        let mut found = CodexToolGroups::default();
        for (_, row) in self.rows::<StoredCodexToolGroupBefore>("flow_nexus_meta_codex_tool_groups")
        {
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
        for (_, row) in self.rows::<StoredCodexToolGroupsLeftOutBefore>(
            "flow_nexus_meta_codex_tool_groups_left_out",
        ) {
            found.left_out.push((
                row.left_out.address.address_key(),
                row.left_out
                    .codex_tool_group_name_vector
                    .iter()
                    .map(|name| name.0.clone())
                    .collect(),
            ));
        }
        for (_, row) in self.rows::<StoredCodexSettingsPinBefore>("flow_nexus_codex_setting_pins") {
            found.pins.push((
                row.launch_request_id.clone(),
                row.settings
                    .iter()
                    .map(|setting| setting.setting())
                    .collect(),
            ));
        }
        found
    }
}

impl ScansBeforeFeatureNames for FlowStore {
    fn scan_before_feature_names(read: &redb::ReadTransaction) -> Result<(), UnfaithfulRecords> {
        use crate::store::{
            launch_no_pane, launch_reservation_owner, metaflow_declaration, native_absence,
            ordered_replacement, unbegun_launch,
        };
        let mut scanning = Scanning {
            read,
            offenders: Vec::new(),
        };
        let attempts_table = crate::store::FLOW_LAUNCH_ATTEMPT_TABLE_NAME.as_str();
        let attempts = match scanning.held(attempts_table) {
            Held::Absent => Vec::new(),
            Held::Before => scanning
                .converted::<StoredLaunchAttemptBefore>(attempts_table)
                .into_iter()
                .map(|stored| stored.launch_attempt)
                .collect(),
            Held::Current => scanning
                .rows::<StoredLaunchAttempt>(attempts_table)
                .into_iter()
                .map(|(_, stored)| stored.launch_attempt)
                .collect(),
        };
        let metaflows = metaflow_declaration::META_METAFLOW_CONFIGURATION_TABLE_NAME.as_str();
        if scanning.held(metaflows) == Held::Before {
            scanning.converted::<StoredMetaMetaflowConfigurationBefore>(metaflows);
        }
        let outcomes = crate::store::FLOW_LAUNCH_OUTCOME_TABLE_NAME.as_str();
        if scanning.held(outcomes) == Held::Before {
            scanning.converted::<StoredLaunchOutcomeBefore>(outcomes);
        }
        let ordered = ordered_replacement::ORDERED_REPLACEMENT_TABLE_NAME.as_str();
        if scanning.held(ordered) == Held::Before {
            scanning.converted::<OrderedReplacementBefore>(ordered);
        }
        if scanning.held(unbegun_launch::TABLE) == Held::Before {
            scanning.converted::<UnbegunLaunchBefore>(unbegun_launch::TABLE);
        }
        if scanning.held(launch_reservation_owner::CLAIM_TABLE) == Held::Before {
            scanning.converted::<LaunchClaimAttemptBefore>(launch_reservation_owner::CLAIM_TABLE);
        }
        if scanning.held(launch_no_pane::TABLE) == Held::Before {
            scanning.converted::<LaunchNoPaneRecordBefore>(launch_no_pane::TABLE);
        }
        if scanning.held(native_absence::TABLE) == Held::Before {
            scanning.converted::<NativeAbsenceRecordBefore>(native_absence::TABLE);
        }
        let groups = scanning.codex_tool_groups();
        if let Err(offenders) = PostPlan::drawn(&attempts, &groups) {
            scanning.offenders.extend(offenders);
        }
        if scanning.offenders.is_empty() {
            Ok(())
        } else {
            Err(UnfaithfulRecords(scanning.offenders))
        }
    }
}
