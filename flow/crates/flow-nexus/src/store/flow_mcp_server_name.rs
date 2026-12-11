//! The name Flow's own MCP server stands under in a thread's MCP
//! configuration (Claude's --mcp-config key, Codex's mcp_servers.<name>),
//! unless a fixed pair names its two. Configure declares it; every launch
//! and every restart composes the name as it stands then, and a further MCP
//! server is refused NameIsFlows when it would take it.
//!
//! A family of its own, one row, added in 0.98.4 and re-keying nothing. It
//! is optional in the store catalog, so a store an earlier Flow wrote opens
//! as it stands: the open registers the family and seeds it with the name
//! the code held (`SeedsLaunchConfiguration`), and a family that holds no
//! row reads as that seed.

use super::{
    EngineRecord, FamilyName, FlowStore, MemoryDefinition, MemoryVersion, QueryPlan, RecordKey,
    SchemaHash, StoreError, TableDescriptor, TableName,
};
use meta_signal_flow::{ConfigureRefusal, FlowMcpServerNameFault, McpServer, McpServerName};

pub(super) const TABLE: &str = "flow_nexus_meta_flow_mcp_server_name_configuration";
pub(super) const FAMILY: &str = "flow-nexus-meta-flow-mcp-server-name-configuration";
pub(super) const SCHEMA: &str = "flow-nexus-meta-flow-mcp-server-name-configuration-v1";

/// The key of the family's one row.
const KEY: &str = "flow-mcp-server-name";

/// The name the code held before it was configuration: a new Memory is
/// seeded with it, and a family that holds no row reads as it.
const SEED: &str = "flow";

/// The name Flow's own MCP server stands under, one row.
#[derive(Clone, Debug, PartialEq, Eq, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
pub(crate) struct StoredFlowMcpServerName {
    pub(crate) mcp_server_name: McpServerName,
}

pub(crate) trait HoldsFlowMcpServerName: Sized {
    fn descriptor() -> TableDescriptor<Self>;
    /// The name a new Memory is seeded with.
    fn seed() -> McpServerName;
    /// The row a new Memory is seeded with.
    fn seeded() -> Self;
    /// The row a Configure of `name` writes beside the further servers
    /// configured now: an empty name is refused Empty, and one a further
    /// server holds HeldByFurtherServer; nothing is written.
    fn declared(name: McpServerName, further: &[McpServer]) -> Result<Self, StoreError>;
    /// The name the family's rows hold: the seed while it holds none, and
    /// a fault when it holds more than one or an empty one.
    fn held(rows: &[Self]) -> Result<McpServerName, StoreError>;
}

impl HoldsFlowMcpServerName for StoredFlowMcpServerName {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            TableName::new(TABLE),
            FamilyName::new(FAMILY),
            SchemaHash::for_label(SCHEMA),
        )
    }

    fn seed() -> McpServerName {
        McpServerName(SEED.to_owned())
    }

    fn seeded() -> Self {
        Self {
            mcp_server_name: Self::seed(),
        }
    }

    fn declared(name: McpServerName, further: &[McpServer]) -> Result<Self, StoreError> {
        let refused = |fault| {
            Err(StoreError::ConfigureRefused(
                ConfigureRefusal::FlowMcpServerNameRefused(fault),
            ))
        };
        if name.0.is_empty() {
            return refused(FlowMcpServerNameFault::Empty);
        }
        if further.iter().any(|server| server.mcp_server_name == name) {
            return refused(FlowMcpServerNameFault::HeldByFurtherServer);
        }
        Ok(Self {
            mcp_server_name: name,
        })
    }

    fn held(rows: &[Self]) -> Result<McpServerName, StoreError> {
        match rows {
            [] => Ok(Self::seed()),
            [stored] if !stored.mcp_server_name.0.is_empty() => Ok(stored.mcp_server_name.clone()),
            _ => Err(StoreError::StateInvariant),
        }
    }
}

/// What a launch reads of the name: the name as it stands now.
pub(crate) trait ReadsFlowMcpServerName {
    fn flow_mcp_server_name(&self) -> Result<McpServerName, StoreError>;
}

impl ReadsFlowMcpServerName for FlowStore {
    fn flow_mcp_server_name(&self) -> Result<McpServerName, StoreError> {
        StoredFlowMcpServerName::held(
            self.engine
                .match_records(QueryPlan::all(
                    self.meta_configuration_tables.flow_mcp_server_name,
                ))?
                .records(),
        )
    }
}

impl EngineRecord for StoredFlowMcpServerName {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(KEY)
    }
}

impl MemoryDefinition for StoredFlowMcpServerName {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(SCHEMA)
    }
}

#[cfg(test)]
mod tests {
    use super::{HoldsFlowMcpServerName, StoredFlowMcpServerName};
    use crate::store::StoreError;
    use meta_signal_flow::{
        ConfigureRefusal, FlowMcpServerNameFault, McpServer, McpServerArguments, McpServerCommand,
        McpServerEnvironment, McpServerName,
    };

    fn named(name: &str) -> StoredFlowMcpServerName {
        StoredFlowMcpServerName {
            mcp_server_name: McpServerName(name.into()),
        }
    }

    fn further(name: &str) -> McpServer {
        McpServer {
            mcp_server_name: McpServerName(name.into()),
            mcp_server_command: McpServerCommand("/opt/further/bin/further-mcp".into()),
            mcp_server_arguments: McpServerArguments(vec![]),
            mcp_server_environment: McpServerEnvironment(vec![]),
        }
    }

    /// A family that holds no row reads as `flow`, the name the code held;
    /// one row reads as its name; an empty row, or two, is a fault.
    #[test]
    fn the_family_reads_as_its_row_or_as_the_seed_while_it_holds_none() {
        assert_eq!(
            StoredFlowMcpServerName::held(&[]).unwrap(),
            McpServerName("flow".into())
        );
        assert_eq!(
            StoredFlowMcpServerName::held(&[StoredFlowMcpServerName::seeded()]).unwrap(),
            McpServerName("flow".into())
        );
        assert_eq!(
            StoredFlowMcpServerName::held(&[named("flowNexus")]).unwrap(),
            McpServerName("flowNexus".into())
        );
        assert!(matches!(
            StoredFlowMcpServerName::held(&[named("")]),
            Err(StoreError::StateInvariant)
        ));
        assert!(matches!(
            StoredFlowMcpServerName::held(&[named("flow"), named("other")]),
            Err(StoreError::StateInvariant)
        ));
    }

    /// An empty name is refused Empty, a name a further server holds
    /// HeldByFurtherServer; any other is taken.
    #[test]
    fn an_empty_or_held_name_is_refused() {
        let servers = [further("communication")];
        assert!(matches!(
            StoredFlowMcpServerName::declared(McpServerName(String::new()), &servers),
            Err(StoreError::ConfigureRefused(
                ConfigureRefusal::FlowMcpServerNameRefused(FlowMcpServerNameFault::Empty)
            ))
        ));
        assert!(matches!(
            StoredFlowMcpServerName::declared(McpServerName("communication".into()), &servers),
            Err(StoreError::ConfigureRefused(
                ConfigureRefusal::FlowMcpServerNameRefused(
                    FlowMcpServerNameFault::HeldByFurtherServer
                )
            ))
        ));
        assert_eq!(
            StoredFlowMcpServerName::declared(McpServerName("flowNexus".into()), &servers).unwrap(),
            named("flowNexus")
        );
    }
}
