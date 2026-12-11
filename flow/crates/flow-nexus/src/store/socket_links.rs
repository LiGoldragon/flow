//! SocketLink settings are an additive Memory family. An earlier store has
//! no row; in that state neither setting is configured.
use super::{
    EngineRecord, FamilyName, FlowStore, MemoryDefinition, MemoryVersion, QueryPlan,
    ReadsFlowMemory, RecordKey, SchemaHash, StoreError, TableDescriptor, TableName,
};
use crate::socket_link::LaunchSockets;
use meta_signal_flow::{
    OrdinaryMcpExecutable, SocketLinkChange, SocketLinkDirectory,
    SocketLinkRefused_Data as Refusal, SocketLinkSettings,
};
use std::path::{Path, PathBuf};

pub(super) const TABLE: &str = "flow_nexus_meta_socket_link_configuration";
pub(super) const FAMILY: &str = "flow-nexus-meta-socket-link-configuration";
pub(super) const SCHEMA: &str = "flow-nexus-meta-socket-link-configuration-v1";

#[derive(Clone, Debug, Default, PartialEq, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
pub(super) struct StoredSocketLinks {
    directory: Option<String>,
    ordinary_mcp: Option<String>,
}

impl EngineRecord for StoredSocketLinks {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(FAMILY)
    }
}

impl MemoryDefinition for StoredSocketLinks {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(SCHEMA)
    }
}

pub(super) trait DescribesSocketLinkSettings {
    fn descriptor() -> TableDescriptor<StoredSocketLinks>;
}

impl DescribesSocketLinkSettings for StoredSocketLinks {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            TableName::new(TABLE),
            FamilyName::new(FAMILY),
            Self::schema_hash(),
        )
    }
}

pub(crate) trait ConfiguresSocketLinks {
    fn socket_link_settings(&self) -> Result<SocketLinkSettings, StoreError>;
    fn launch_sockets(&self) -> Result<LaunchSockets, StoreError>;
    fn configure_socket_link(&self, change: &SocketLinkChange) -> Result<(), Refusal>;
}

trait ReadsStoredSocketLinks {
    fn stored_socket_links(&self) -> Result<StoredSocketLinks, StoreError>;
}

impl ReadsStoredSocketLinks for FlowStore {
    fn stored_socket_links(&self) -> Result<StoredSocketLinks, StoreError> {
        let rows = self
            .engine
            .match_records(QueryPlan::all(self.meta_configuration_tables.socket_links))?;
        match rows.records() {
            [] => Ok(StoredSocketLinks::default()),
            [settings] => Ok(settings.clone()),
            _ => Err(StoreError::StateInvariant),
        }
    }
}

impl ConfiguresSocketLinks for FlowStore {
    fn socket_link_settings(&self) -> Result<SocketLinkSettings, StoreError> {
        let settings = self.stored_socket_links()?;
        Ok(SocketLinkSettings {
            socket_link_directory_option: settings.directory.map(SocketLinkDirectory),
            ordinary_mcp_executable_option: settings.ordinary_mcp.map(OrdinaryMcpExecutable),
        })
    }

    fn launch_sockets(&self) -> Result<LaunchSockets, StoreError> {
        use super::mcp_servers::ReadsMcpServers;
        use crate::socket_link::{NamesFlowTool, NexusExecutable};
        let settings = self.stored_socket_links()?;
        Ok(LaunchSockets {
            directory: settings.directory.map(PathBuf::from),
            // OrdinaryMcp says whether threads get a flow tool; the tool is
            // the one beside this Nexus, whatever path is stored.
            mcp: settings
                .ordinary_mcp
                .and_then(|_| NexusExecutable.flow_tool()),
            fixed_mcp: None,
            // The further servers stand apart from OrdinaryMcp: a thread is
            // given them with or without a flow tool.
            configured_mcp: self.configured_mcp_servers()?,
            // Flow's own server stands under the name configured now.
            flow_server_name: {
                use super::flow_mcp_server_name::ReadsFlowMcpServerName;
                self.flow_mcp_server_name()?
            },
        })
    }

    fn configure_socket_link(&self, change: &SocketLinkChange) -> Result<(), Refusal> {
        let store = |error: StoreError| {
            Refusal::StoreRefused(meta_signal_flow::StoreFailure(error.to_string()))
        };
        let path = |value: Option<&str>| {
            value
                .map(|value| {
                    if Path::new(value).is_absolute() && !value.contains('\0') {
                        Ok(value.to_owned())
                    } else {
                        Err(Refusal::NotAbsolute(
                            meta_signal_flow::generated::signal::Path(value.to_owned()),
                        ))
                    }
                })
                .transpose()
        };
        let mut settings = self.stored_socket_links().map_err(store)?;
        match change {
            SocketLinkChange::Directory(directory) => {
                settings.directory =
                    path(directory.as_ref().map(|directory| directory.0.as_str()))?;
            }
            SocketLinkChange::OrdinaryMcp(executable) => {
                settings.ordinary_mcp =
                    path(executable.as_ref().map(|executable| executable.0.as_str()))?;
            }
        }
        if settings.ordinary_mcp.is_some() && settings.directory.is_none() {
            return Err(Refusal::MissingDirectory);
        }
        Self::replace_configuration_family(
            &self.engine,
            self.meta_configuration_tables.socket_links,
            vec![settings],
        )
        .map_err(store)?;
        Ok(())
    }
}
