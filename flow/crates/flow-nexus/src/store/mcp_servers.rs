//! The further MCP servers every thread is given beside Flow's own, one per
//! name: its command, its arguments and the environment variables it is
//! given by name (crate::socket_link composes them into each launch). Each
//! is set whole by Configure.McpServer and taken away by Remove.McpServer,
//! and the configuration snapshot shows them all.
//!
//! One family of its own, added in 0.98.1 and re-keying nothing. A fresh
//! store holds no server, and a store an earlier Flow wrote is opened with
//! the family empty: a thread is given Flow's own server alone until one is
//! configured.

use super::{
    ConfigurationCommit, EngineRecord, FamilyName, FlowStore, MemoryDefinition, MemoryVersion,
    MetaConfigurationTables, QueryPlan, ReadsFlowMemory, RecordKey, SchemaHash, StoreError,
    TableDescriptor, TableName, WritingEngine,
};
use crate::socket_link::ChecksMcpServer;
use meta_signal_flow::{ConfigureRefusal, McpServer, McpServerName};

pub(super) const TABLE: &str = "flow_nexus_meta_mcp_server_configuration";
pub(super) const FAMILY: &str = "flow-nexus-meta-mcp-server-configuration";
pub(super) const SCHEMA: &str = "flow-nexus-meta-mcp-server-configuration-v1";

/// One further MCP server, under its name.
#[derive(Clone, Debug, PartialEq, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
pub(crate) struct StoredMcpServer {
    pub(crate) mcp_server: McpServer,
}

impl EngineRecord for StoredMcpServer {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.mcp_server.mcp_server_name.0.clone())
    }
}

impl MemoryDefinition for StoredMcpServer {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(SCHEMA)
    }
}

pub(crate) trait DescribesMcpServerTable: Sized {
    fn descriptor() -> TableDescriptor<Self>;
}

impl DescribesMcpServerTable for StoredMcpServer {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            TableName::new(TABLE),
            FamilyName::new(FAMILY),
            Self::schema_hash(),
        )
    }
}

/// What a launch reads of the servers.
pub(crate) trait ReadsMcpServers {
    /// Every server, in the order of its name.
    fn configured_mcp_servers(&self) -> Result<Vec<McpServer>, StoreError>;
}

impl ReadsMcpServers for FlowStore {
    fn configured_mcp_servers(&self) -> Result<Vec<McpServer>, StoreError> {
        Ok(Self::ordered_mcp_servers(
            self.engine
                .match_records(QueryPlan::all(self.meta_configuration_tables.mcp_servers))?
                .records(),
        ))
    }
}

/// Every server as one Configure reads it, inside its turn of the meta
/// socket.
pub(super) trait ReadsMcpServerRows {
    fn mcp_server_rows(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
    ) -> Result<Vec<McpServer>, StoreError>;
}

impl ReadsMcpServerRows for FlowStore {
    fn mcp_server_rows(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
    ) -> Result<Vec<McpServer>, StoreError> {
        Ok(Self::ordered_mcp_servers(
            engine
                .match_records(QueryPlan::all(tables.mcp_servers))?
                .records(),
        ))
    }
}

/// Every server, in the order of its name, as a launch and the
/// configuration snapshot read them.
pub(super) trait OrdersMcpServers {
    fn ordered_mcp_servers(stored: &[StoredMcpServer]) -> Vec<McpServer>;
}

impl OrdersMcpServers for FlowStore {
    fn ordered_mcp_servers(stored: &[StoredMcpServer]) -> Vec<McpServer> {
        let mut servers = stored
            .iter()
            .map(|row| row.mcp_server.clone())
            .collect::<Vec<_>>();
        servers.sort_by(|left, right| left.mcp_server_name.cmp(&right.mcp_server_name));
        servers
    }
}

/// The Configure and the Remove of a server, each one atomic commit.
pub(super) trait ConfiguresMcpServers {
    /// One server, whole, added or replaced under its name; one that could
    /// not be given to a thread as it stands, its name the one Flow's own
    /// server stands under as configured now among them, is refused
    /// McpServerRefused.
    fn configure_mcp_server(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        declared: McpServer,
    ) -> Result<ConfigurationCommit, StoreError>;
    /// One server taken away, by its name.
    fn remove_mcp_server(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        name: McpServerName,
    ) -> Result<ConfigurationCommit, StoreError>;
}

impl ConfiguresMcpServers for FlowStore {
    fn configure_mcp_server(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        declared: McpServer,
    ) -> Result<ConfigurationCommit, StoreError> {
        use super::flow_mcp_server_name::{HoldsFlowMcpServerName, StoredFlowMcpServerName};
        let flow_server_name = StoredFlowMcpServerName::held(
            engine
                .match_records(QueryPlan::all(tables.flow_mcp_server_name))?
                .records(),
        )?;
        if let Some(fault) = declared.mcp_server_fault(&flow_server_name) {
            return Err(StoreError::ConfigureRefused(
                ConfigureRefusal::McpServerRefused(fault),
            ));
        }
        Self::declare_configuration_entry(
            engine,
            tables.mcp_servers,
            StoredMcpServer {
                mcp_server: declared,
            },
        )
    }

    fn remove_mcp_server(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        name: McpServerName,
    ) -> Result<ConfigurationCommit, StoreError> {
        Self::remove_configuration_entry(engine, tables.mcp_servers, RecordKey::new(name.0))
    }
}
