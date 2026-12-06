//! The identities of the permaflow family as 0.54.7 declared it (v6) and of
//! the leave-out family 0.55.0 retired, which the recognition of a store
//! still names.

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
