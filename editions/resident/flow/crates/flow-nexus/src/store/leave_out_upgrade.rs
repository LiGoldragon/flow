//! The identities of the permaflow family as 0.54.7 declared it (v6), of
//! the leave-out family 0.55.0 retired, and of the three Codex tool group
//! families the harness feature declarations retired, which the recognition
//! of a store still names.

use super::FlowStore;
use super::metaflow_declaration::META_METAFLOW_CONFIGURATION_FAMILY;
use sema_engine::SchemaHash;

/// The permaflow family's schema label in 0.54.7.
pub(crate) const META_METAFLOW_CONFIGURATION_SCHEMA_V6: &str =
    "flow-nexus-meta-metaflow-configuration-v6";
/// The retired leave-out family's schema label, from 0.52.0 to 0.54.7.
pub(crate) const META_LEAVE_OUT_CONFIGURATION_SCHEMA_V3: &str =
    "flow-nexus-meta-leave-out-configuration-v3";
pub(crate) const META_LEAVE_OUT_CONFIGURATION_FAMILY: &str =
    "flow-nexus-meta-leave-out-configuration";

/// The retired family's identity, which a 0.55.0 store may still hold,
/// empty, after its upgrade.
pub(crate) trait NamesRetiredLeaveOutFamily {
    fn retired_leave_out_identity() -> (&'static str, SchemaHash);
}

impl NamesRetiredLeaveOutFamily for FlowStore {
    fn retired_leave_out_identity() -> (&'static str, SchemaHash) {
        (
            META_LEAVE_OUT_CONFIGURATION_FAMILY,
            SchemaHash::for_label(META_LEAVE_OUT_CONFIGURATION_SCHEMA_V3),
        )
    }
}

/// The permaflow family's 0.54.7 identity, which a store not yet upgraded
/// holds.
pub(crate) trait NamesMetaflowDeclarationV6 {
    fn metaflow_declaration_v6_identity() -> (&'static str, SchemaHash);
}

impl NamesMetaflowDeclarationV6 for FlowStore {
    fn metaflow_declaration_v6_identity() -> (&'static str, SchemaHash) {
        (
            META_METAFLOW_CONFIGURATION_FAMILY,
            SchemaHash::for_label(META_METAFLOW_CONFIGURATION_SCHEMA_V6),
        )
    }
}

/// The Codex tool group families the harness feature declarations retire:
/// a store that holds them keeps them, read by nothing and written by
/// nothing. Each is its table, its family and its schema label.
const RETIRED_CODEX_TOOL_GROUP_FAMILIES: [(&str, &str, &str); 3] = [
    (
        "flow_nexus_meta_codex_tool_groups",
        "flow-nexus-meta-codex-tool-groups",
        "flow-nexus-meta-codex-tool-groups-v1",
    ),
    (
        "flow_nexus_meta_codex_tool_groups_left_out",
        "flow-nexus-meta-codex-tool-groups-left-out",
        "flow-nexus-meta-codex-tool-groups-left-out-v1",
    ),
    (
        "flow_nexus_codex_setting_pins",
        "flow-nexus-codex-setting-pins",
        "flow-nexus-codex-setting-pins-v1",
    ),
];

/// The identity of a retired Codex tool group family, by its table.
pub(crate) trait NamesRetiredCodexToolGroupFamilies {
    fn retired_codex_tool_group_identity(table_name: &str) -> Option<(&'static str, SchemaHash)>;
}

impl NamesRetiredCodexToolGroupFamilies for FlowStore {
    fn retired_codex_tool_group_identity(table_name: &str) -> Option<(&'static str, SchemaHash)> {
        RETIRED_CODEX_TOOL_GROUP_FAMILIES
            .iter()
            .find(|(table, _, _)| *table == table_name)
            .map(|(_, family, schema)| (*family, SchemaHash::for_label(schema)))
    }
}
