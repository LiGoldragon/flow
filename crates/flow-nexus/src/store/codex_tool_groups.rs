//! The Codex tool groups: features of the Codex harness held as
//! configuration. A group is its name and the Codex settings that leave it
//! out, set whole by Configure.CodexToolGroup and taken away by
//! Remove.CodexToolGroup. A permaflow names the groups it leaves out, by
//! Amend Add and Remove; each named group's settings become entries of the
//! thread's config at the app-server and `-c` words of its TUI.
//!
//! The six Codex leave-outs of the ordinary contract are retired words:
//! each is read as the group of its name. On the first open of a store with
//! these families, those six groups are written once with the settings the
//! code held before them; from then on they are configuration like any
//! other, changed or removed by Configure.
//!
//! A launch's thread keeps the settings it was first opened with, pinned
//! under its launch request id: a restart or resume takes them again, and a
//! Configure reaches a permaflow at its next fresh launch.
//!
//! Four additive families, none of them re-keying anything: the groups by
//! name, the groups each permaflow leaves out by its Address, one row
//! recording that the retired groups were written, and the pins.

use super::{
    ConfigurationCommit, EngineRecord, FamilyName, FlowStore, MemoryDefinition, MemoryVersion,
    MetaConfigurationTables, QueryPlan, ReadsFlowMemory, RecordKey, SchemaHash, StoreError,
    TableDescriptor, TableName, WritingEngine,
};
use flow_ethos::{CodexSetting, CodexSettingKey, CodexSettingValue, CodexToolGroup, CodexToolGroupName};
use meta_signal_flow::{CodexToolGroupsLeftOut, ConfigureRefusal};
use signal_flow::{Address, HarnessKind, LeaveOut, LeaveOuts};

pub(super) const TABLE: &str = "flow_nexus_meta_codex_tool_groups";
pub(super) const FAMILY: &str = "flow-nexus-meta-codex-tool-groups";
pub(super) const SCHEMA: &str = "flow-nexus-meta-codex-tool-groups-v1";
pub(super) const LEFT_OUT_TABLE: &str = "flow_nexus_meta_codex_tool_groups_left_out";
pub(super) const LEFT_OUT_FAMILY: &str = "flow-nexus-meta-codex-tool-groups-left-out";
pub(super) const LEFT_OUT_SCHEMA: &str = "flow-nexus-meta-codex-tool-groups-left-out-v1";
pub(super) const RETIRED_TABLE: &str = "flow_nexus_meta_codex_tool_groups_retired";
pub(super) const RETIRED_FAMILY: &str = "flow-nexus-meta-codex-tool-groups-retired";
pub(super) const RETIRED_SCHEMA: &str = "flow-nexus-meta-codex-tool-groups-retired-v1";
pub(super) const PIN_TABLE: &str = "flow_nexus_codex_setting_pins";
pub(super) const PIN_FAMILY: &str = "flow-nexus-codex-setting-pins";
pub(super) const PIN_SCHEMA: &str = "flow-nexus-codex-setting-pins-v1";

/// One Codex tool group, under its name.
#[derive(Clone, Debug, PartialEq, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
pub(crate) struct StoredCodexToolGroup {
    pub(crate) group: CodexToolGroup,
}

impl EngineRecord for StoredCodexToolGroup {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.group.codex_tool_group_name.0.as_str())
    }
}

impl MemoryDefinition for StoredCodexToolGroup {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(SCHEMA)
    }
}

/// The groups one permaflow leaves out, under its Address.
#[derive(Clone, Debug, PartialEq, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
pub(crate) struct StoredCodexToolGroupsLeftOut {
    pub(crate) left_out: CodexToolGroupsLeftOut,
}

impl EngineRecord for StoredCodexToolGroupsLeftOut {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(FlowStore::address_record_key(&self.left_out.address))
    }
}

impl MemoryDefinition for StoredCodexToolGroupsLeftOut {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(LEFT_OUT_SCHEMA)
    }
}

/// The one row whose presence records that the retired groups were
/// written, so a group removed by Configure is not written again.
#[derive(Clone, Debug, PartialEq, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
pub(crate) struct StoredRetiredGroupsWritten {
    pub(crate) groups: Vec<CodexToolGroupName>,
}

impl EngineRecord for StoredRetiredGroupsWritten {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(RETIRED_FAMILY)
    }
}

impl MemoryDefinition for StoredRetiredGroupsWritten {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(RETIRED_SCHEMA)
    }
}

/// The settings one launch took when its thread was first opened, under
/// its launch request id: a restart or resume of that thread takes them
/// again, and only a fresh launch reads the configuration anew.
#[derive(Clone, Debug, PartialEq, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
pub(crate) struct StoredCodexSettingsPin {
    pub(crate) launch_request_id: String,
    pub(crate) settings: Vec<CodexSetting>,
}

impl EngineRecord for StoredCodexSettingsPin {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.launch_request_id.as_str())
    }
}

impl MemoryDefinition for StoredCodexSettingsPin {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(PIN_SCHEMA)
    }
}

pub(super) trait DescribesCodexToolGroupTables: Sized {
    fn descriptor() -> TableDescriptor<Self>;
}

impl DescribesCodexToolGroupTables for StoredCodexToolGroup {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(TableName::new(TABLE), FamilyName::new(FAMILY), Self::schema_hash())
    }
}

impl DescribesCodexToolGroupTables for StoredCodexToolGroupsLeftOut {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            TableName::new(LEFT_OUT_TABLE),
            FamilyName::new(LEFT_OUT_FAMILY),
            Self::schema_hash(),
        )
    }
}

impl DescribesCodexToolGroupTables for StoredCodexSettingsPin {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            TableName::new(PIN_TABLE),
            FamilyName::new(PIN_FAMILY),
            Self::schema_hash(),
        )
    }
}

impl DescribesCodexToolGroupTables for StoredRetiredGroupsWritten {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            TableName::new(RETIRED_TABLE),
            FamilyName::new(RETIRED_FAMILY),
            Self::schema_hash(),
        )
    }
}

/// A retired Codex leave-out of the ordinary contract, read as the group of
/// its name. The settings are the ones the code held before the groups were
/// configuration, written once into the store and never read from here
/// again.
pub(crate) trait ReadsRetiredCodexLeaveOut {
    fn retired_group_name(&self) -> Option<CodexToolGroupName>;
    fn retired_group(&self) -> Option<CodexToolGroup>;
}

impl ReadsRetiredCodexLeaveOut for LeaveOut {
    fn retired_group_name(&self) -> Option<CodexToolGroupName> {
        self.retired_group().map(|group| group.codex_tool_group_name)
    }

    fn retired_group(&self) -> Option<CodexToolGroup> {
        let off = |key: &str| CodexSetting {
            codex_setting_key: CodexSettingKey(key.into()),
            codex_setting_value: CodexSettingValue::Boolean(false),
        };
        let empty = |key: &str| CodexSetting {
            codex_setting_key: CodexSettingKey(key.into()),
            codex_setting_value: CodexSettingValue::Text(String::new()),
        };
        let (name, settings) = match self {
            LeaveOut::CodexSkillListing => ("SkillListing", vec![off("skills.include_instructions")]),
            LeaveOut::CodexAgentsMd => (
                "AgentsMd",
                vec![CodexSetting {
                    codex_setting_key: CodexSettingKey("project_doc_max_bytes".into()),
                    codex_setting_value: CodexSettingValue::Integer(0),
                }],
            ),
            LeaveOut::CodexCollaborationMode => (
                "CollaborationMode",
                vec![off("include_collaboration_mode_instructions")],
            ),
            LeaveOut::CodexEnvironmentContext => {
                ("EnvironmentContext", vec![off("include_environment_context")])
            }
            LeaveOut::CodexPermissions => {
                ("Permissions", vec![off("include_permissions_instructions")])
            }
            LeaveOut::CodexDeveloperInstructions => (
                "DeveloperInstructions",
                vec![
                    empty("developer_instructions"),
                    empty("features.multi_agent_v2.root_agent_usage_hint_text"),
                    empty("features.multi_agent_v2.multi_agent_mode_hint_text"),
                ],
            ),
            _ => return None,
        };
        Some(CodexToolGroup {
            codex_tool_group_name: CodexToolGroupName(name.into()),
            codex_setting_vector: settings,
        })
    }
}

/// Every retired Codex leave-out.
const RETIRED: [LeaveOut; 6] = [
    LeaveOut::CodexSkillListing,
    LeaveOut::CodexAgentsMd,
    LeaveOut::CodexCollaborationMode,
    LeaveOut::CodexEnvironmentContext,
    LeaveOut::CodexPermissions,
    LeaveOut::CodexDeveloperInstructions,
];

/// A setting as the harness takes it: a TOML literal in a TUI `-c` word, a
/// JSON value in the app-server's config map.
pub(crate) trait RendersCodexSetting {
    fn tui_word(&self) -> String;
    fn json_value(&self) -> serde_json::Value;
}

impl RendersCodexSetting for CodexSetting {
    fn tui_word(&self) -> String {
        let value = match &self.codex_setting_value {
            CodexSettingValue::Boolean(value) => value.to_string(),
            CodexSettingValue::Integer(value) => value.to_string(),
            // A TOML basic string: its escapes are JSON's for every
            // character JSON escapes.
            CodexSettingValue::Text(text) => serde_json::Value::String(text.clone()).to_string(),
        };
        format!("{}={value}", self.codex_setting_key.0)
    }

    fn json_value(&self) -> serde_json::Value {
        match &self.codex_setting_value {
            CodexSettingValue::Boolean(value) => serde_json::Value::Bool(*value),
            CodexSettingValue::Integer(value) => serde_json::Value::from(*value),
            CodexSettingValue::Text(text) => serde_json::Value::String(text.clone()),
        }
    }
}

trait ReadsCodexToolGroupRows {
    fn groups(engine: &WritingEngine, tables: &MetaConfigurationTables)
    -> Result<Vec<CodexToolGroup>, StoreError>;
    fn left_out_rows(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
    ) -> Result<Vec<CodexToolGroupsLeftOut>, StoreError>;
    fn left_out_at(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        address: &Address,
    ) -> Result<Vec<CodexToolGroupName>, StoreError>;
}

impl ReadsCodexToolGroupRows for FlowStore {
    fn groups(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
    ) -> Result<Vec<CodexToolGroup>, StoreError> {
        Ok(engine
            .match_records(QueryPlan::all(tables.codex_tool_groups))?
            .records()
            .iter()
            .map(|stored| stored.group.clone())
            .collect())
    }

    fn left_out_rows(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
    ) -> Result<Vec<CodexToolGroupsLeftOut>, StoreError> {
        Ok(engine
            .match_records(QueryPlan::all(tables.codex_tool_groups_left_out))?
            .records()
            .iter()
            .map(|stored| stored.left_out.clone())
            .collect())
    }

    fn left_out_at(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        address: &Address,
    ) -> Result<Vec<CodexToolGroupName>, StoreError> {
        Ok(engine
            .match_records(QueryPlan::key(
                tables.codex_tool_groups_left_out,
                RecordKey::new(FlowStore::address_record_key(address)),
            ))?
            .records()
            .first()
            .map(|stored| stored.left_out.codex_tool_group_name_vector.clone())
            .unwrap_or_default())
    }
}

/// What a launch and the meta socket ask of the groups.
pub(crate) trait ReadsCodexToolGroups {
    /// The settings a Codex thread at `address` with `leave_outs` takes: the
    /// group of each retired leave-out, then each group its permaflow names,
    /// each group once and in that order. A group no configuration holds is
    /// reported and passed over.
    fn codex_settings(
        &self,
        address: &Address,
        leave_outs: &LeaveOuts,
    ) -> Result<Vec<CodexSetting>, StoreError>;
    /// The settings a launch's thread runs with: the ones pinned when it was
    /// first opened, or, at its first opening, `codex_settings` as
    /// configured now, pinned under its launch request id.
    fn launch_codex_settings(
        &self,
        launch: &signal_flow::ComposedLaunch,
    ) -> Result<Vec<CodexSetting>, StoreError>;
    /// The meta answer to CodexToolGroups.
    fn codex_tool_group_answer(
        &self,
    ) -> Result<meta_signal_flow::CodexToolGroupConfiguration, StoreError>;
}

impl ReadsCodexToolGroups for FlowStore {
    fn codex_settings(
        &self,
        address: &Address,
        leave_outs: &LeaveOuts,
    ) -> Result<Vec<CodexSetting>, StoreError> {
        let tables = &self.meta_configuration_tables;
        let mut names: Vec<CodexToolGroupName> = Vec::new();
        let named = leave_outs
            .0
            .iter()
            .filter_map(ReadsRetiredCodexLeaveOut::retired_group_name)
            .chain(Self::left_out_at(&self.engine, tables, address)?);
        for name in named {
            if !names.contains(&name) {
                names.push(name);
            }
        }
        let groups = Self::groups(&self.engine, tables)?;
        let mut settings = Vec::new();
        for name in names {
            match groups.iter().find(|group| group.codex_tool_group_name == name) {
                Some(group) => settings.extend(group.codex_setting_vector.iter().cloned()),
                None => eprintln!(
                    "flow-nexus: {:?}",
                    ConfigureRefusal::UnknownCodexToolGroup(name)
                ),
            }
        }
        Ok(settings)
    }

    fn launch_codex_settings(
        &self,
        launch: &signal_flow::ComposedLaunch,
    ) -> Result<Vec<CodexSetting>, StoreError> {
        let launch_request_id = launch.launch_profile.launch_request_id.0.clone();
        if let Some(pin) = self
            .engine
            .match_records(QueryPlan::key(
                self.codex_setting_pins,
                RecordKey::new(launch_request_id.as_str()),
            ))?
            .records()
            .first()
        {
            return Ok(pin.settings.clone());
        }
        let settings = self.codex_settings(&launch.launch_profile.address, &launch.leave_outs)?;
        self.engine.commit_atomic(self.engine.begin_atomic_commit().assert(
            self.codex_setting_pins,
            StoredCodexSettingsPin {
                launch_request_id,
                settings: settings.clone(),
            },
        ))?;
        Ok(settings)
    }

    fn codex_tool_group_answer(
        &self,
    ) -> Result<meta_signal_flow::CodexToolGroupConfiguration, StoreError> {
        let tables = &self.meta_configuration_tables;
        Ok(meta_signal_flow::CodexToolGroupConfiguration {
            groups: meta_signal_flow::Groups(Self::groups(&self.engine, tables)?),
            left_out: meta_signal_flow::LeftOut(Self::left_out_rows(&self.engine, tables)?),
        })
    }
}

/// The retired groups, written once: on the first open of a store that
/// has never had them, each group a retired leave-out reads as is written
/// with the settings the code held. One atomic commit.
pub(crate) trait SeedsRetiredCodexToolGroups {
    fn seed_retired_codex_tool_groups(&self) -> Result<ConfigurationCommit, StoreError>;
}

impl SeedsRetiredCodexToolGroups for FlowStore {
    fn seed_retired_codex_tool_groups(&self) -> Result<ConfigurationCommit, StoreError> {
        let tables = &self.meta_configuration_tables;
        if !self
            .engine
            .match_records(QueryPlan::all(tables.codex_tool_groups_retired))?
            .records()
            .is_empty()
        {
            return Ok(ConfigurationCommit::Unchanged);
        }
        let held = Self::groups(&self.engine, tables)?;
        let retired: Vec<CodexToolGroup> = RETIRED
            .iter()
            .filter_map(ReadsRetiredCodexLeaveOut::retired_group)
            .collect();
        let mut commit = self.engine.begin_atomic_commit().assert(
            tables.codex_tool_groups_retired,
            StoredRetiredGroupsWritten {
                groups: retired
                    .iter()
                    .map(|group| group.codex_tool_group_name.clone())
                    .collect(),
            },
        );
        for group in retired {
            if held
                .iter()
                .any(|known| known.codex_tool_group_name == group.codex_tool_group_name)
            {
                continue;
            }
            commit = commit.assert(tables.codex_tool_groups, StoredCodexToolGroup { group });
        }
        self.engine.commit_atomic(commit)?;
        Ok(ConfigurationCommit::Written)
    }
}

/// The Configures of the groups, each one atomic commit.
pub(crate) trait ConfiguresCodexToolGroups {
    /// A group, whole, added or replaced.
    fn configure_codex_tool_group(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        group: CodexToolGroup,
    ) -> Result<ConfigurationCommit, StoreError>;
    /// A group taken away; refused while a permaflow names it, by name or
    /// by a retired leave-out read as it.
    fn remove_codex_tool_group(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        name: CodexToolGroupName,
    ) -> Result<ConfigurationCommit, StoreError>;
    /// A group a permaflow leaves out, named or no longer named. Adding
    /// refuses a group no configuration holds and a permaflow whose harness
    /// is known and is not Codex; removing one it does not name writes
    /// nothing.
    fn amend_codex_tool_groups_left_out(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        address: &Address,
        name: CodexToolGroupName,
        naming: Naming,
    ) -> Result<ConfigurationCommit, StoreError>;
    /// A permaflow removed takes the groups it named with it.
    fn forget_codex_tool_groups_left_out(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        address: &Address,
    ) -> Result<ConfigurationCommit, StoreError>;
}

/// Whether an Amend names a group or stops naming it.
pub(crate) enum Naming {
    Add,
    Remove,
}

impl ConfiguresCodexToolGroups for FlowStore {
    fn configure_codex_tool_group(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        group: CodexToolGroup,
    ) -> Result<ConfigurationCommit, StoreError> {
        Self::declare_configuration_entry(engine, tables.codex_tool_groups, StoredCodexToolGroup {
            group,
        })
    }

    fn remove_codex_tool_group(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        name: CodexToolGroupName,
    ) -> Result<ConfigurationCommit, StoreError> {
        let named_by_row = Self::left_out_rows(engine, tables)?
            .iter()
            .any(|row| row.codex_tool_group_name_vector.contains(&name));
        let named_by_retired = engine
            .match_records(QueryPlan::all(tables.metaflows))?
            .records()
            .iter()
            .flat_map(|stored| stored.configure_metaflow.leave_outs.0.iter())
            .any(|leave_out| leave_out.retired_group_name().as_ref() == Some(&name));
        if named_by_row || named_by_retired {
            return Err(StoreError::ConfigureRefused(ConfigureRefusal::CodexToolGroupNamed(
                name,
            )));
        }
        Self::remove_configuration_entry(engine, tables.codex_tool_groups, RecordKey::new(name.0))
    }

    fn amend_codex_tool_groups_left_out(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        address: &Address,
        name: CodexToolGroupName,
        naming: Naming,
    ) -> Result<ConfigurationCommit, StoreError> {
        let mut names = Self::left_out_at(engine, tables, address)?;
        match naming {
            Naming::Add => {
                if names.contains(&name) {
                    return Ok(ConfigurationCommit::Unchanged);
                }
                if !Self::groups(engine, tables)?
                    .iter()
                    .any(|group| group.codex_tool_group_name == name)
                {
                    return Err(StoreError::ConfigureRefused(
                        ConfigureRefusal::UnknownCodexToolGroup(name),
                    ));
                }
                if matches!(
                    FlowStore::configured_harness(engine, tables, address)?,
                    Some(HarnessKind::Claude)
                ) {
                    return Err(StoreError::ConfigureRefused(
                        ConfigureRefusal::CodexToolGroupNotForHarness(name),
                    ));
                }
                names.push(name);
            }
            Naming::Remove => {
                if !names.contains(&name) {
                    return Ok(ConfigurationCommit::Unchanged);
                }
                names.retain(|held| held != &name);
            }
        }
        if names.is_empty() {
            return Self::forget_codex_tool_groups_left_out(engine, tables, address);
        }
        Self::declare_configuration_entry(
            engine,
            tables.codex_tool_groups_left_out,
            StoredCodexToolGroupsLeftOut {
                left_out: CodexToolGroupsLeftOut {
                    address: address.clone(),
                    codex_tool_group_name_vector: names,
                },
            },
        )
    }

    fn forget_codex_tool_groups_left_out(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        address: &Address,
    ) -> Result<ConfigurationCommit, StoreError> {
        Self::remove_configuration_entry(
            engine,
            tables.codex_tool_groups_left_out,
            RecordKey::new(FlowStore::address_record_key(address)),
        )
    }
}
