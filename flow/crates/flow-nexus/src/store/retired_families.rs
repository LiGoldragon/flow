//! The families a store keeps though no Flow reads or writes them: the
//! leave-out family 0.55.0 retired, the three Codex tool group families the
//! harness feature declarations retired, and the five request tracking
//! families 0.98 retired. A store a 0.97 writer left may still hold them,
//! empty or not, so the recognition names their identities.

use super::FlowStore;
use sema_engine::SchemaHash;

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

/// The request tracking families 0.98 retires with the tracking itself: a
/// Task's reminders, the answers kept for requests, the closed requests,
/// the default minutes of a Task and the text of a Task's reminder. Each is
/// its table, its family and the schema label 0.97 wrote it under. The
/// upgrade from 0.97 drops their rows and leaves each registered, empty,
/// under that identity; nothing reads or writes them after.
const RETIRED_REQUEST_TRACKING_FAMILIES: [(&str, &str, &str); 5] = [
    (
        "flow_nexus_reminders",
        "flow-nexus-reminder",
        "flow-nexus-reminder-v3",
    ),
    (
        "flow_nexus_kept_answers",
        "flow-nexus-kept-answer",
        "flow-nexus-kept-answer-v1",
    ),
    (
        "flow_nexus_closed_requests",
        "flow-nexus-closed-request",
        "flow-nexus-closed-request-v1",
    ),
    (
        "flow_nexus_meta_default_minutes_configuration",
        "flow-nexus-meta-default-minutes-configuration",
        "flow-nexus-meta-default-minutes-configuration-v1",
    ),
    (
        "flow_nexus_meta_task_reminder_configuration",
        "flow-nexus-meta-task-reminder-configuration",
        "flow-nexus-meta-task-reminder-configuration-v1",
    ),
];

/// The identity of a retired request tracking family, by its table: the one
/// 0.97 wrote it under, which it keeps, empty, after the upgrade.
pub(crate) trait NamesRetiredRequestTrackingFamilies {
    fn retired_request_tracking_identity(table_name: &str) -> Option<(&'static str, SchemaHash)>;

    /// Every retired request tracking family's table.
    #[cfg(test)]
    fn retired_request_tracking_tables() -> Vec<&'static str>;
}

impl NamesRetiredRequestTrackingFamilies for FlowStore {
    fn retired_request_tracking_identity(table_name: &str) -> Option<(&'static str, SchemaHash)> {
        RETIRED_REQUEST_TRACKING_FAMILIES
            .iter()
            .find(|(table, _, _)| *table == table_name)
            .map(|(_, family, schema)| (*family, SchemaHash::for_label(schema)))
    }

    #[cfg(test)]
    fn retired_request_tracking_tables() -> Vec<&'static str> {
        RETIRED_REQUEST_TRACKING_FAMILIES
            .iter()
            .map(|(table, _, _)| *table)
            .collect()
    }
}
