//! The Codex server a launch was placed on. A fresh launch is pinned when it
//! is reserved, and the pin holds until the thread's next fresh launch; every
//! later use of the thread reads it. A launch with no pin, every launch made
//! before this family, is placed by its model as it was then. This running
//! family starts empty.
use super::faculties::ReadsFaculties;
use super::*;
use crate::codex::{
    CodexEndpoints, CodexPlacement, CodexServerUnserved, PinnedCodexEndpoint, SelectsCodexEndpoint,
};
use flow_ethos::CodexServer;

pub(super) const TABLE: &str = "flow_nexus_codex_server_pin";
pub(super) const FAMILY: &str = "flow-nexus-codex-server-pin";
pub(super) const SCHEMA: &str = "flow-nexus-codex-server-pin-v1";

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq)]
pub(super) struct CodexServerPin {
    pub(super) launch_request_id: signal_flow::LaunchRequestId,
    pub(super) codex_server: CodexServer,
    /// The server's endpoint when the launch was pinned.
    pub(super) client_path: flow_ethos::ClientPath,
    pub(super) home: flow_ethos::Home,
    pub(super) control_socket_path: flow_ethos::ControlSocketPath,
}

impl From<&CodexServerPin> for PinnedCodexEndpoint {
    fn from(pin: &CodexServerPin) -> Self {
        Self {
            server: pin.codex_server.clone(),
            client_path: std::path::PathBuf::from(&pin.client_path.0),
            home: std::path::PathBuf::from(&pin.home.0),
            socket: pin.control_socket_path.0.clone(),
        }
    }
}

impl EngineRecord for CodexServerPin {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.launch_request_id.0.clone())
    }
}

pub(super) trait DescribesCodexServerPin {
    fn descriptor() -> TableDescriptor<CodexServerPin>;
}

impl DescribesCodexServerPin for CodexServerPin {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            TableName::new(TABLE),
            FamilyName::new(FAMILY),
            SchemaHash::for_label(SCHEMA),
        )
    }
}

/// Where a launch or a thread runs on Codex.
pub trait ReadsCodexPlacement: Send + Sync {
    fn codex_placement_of_launch(
        &self,
        launch_request_id: &str,
    ) -> Result<CodexPlacement, StoreError>;
    /// A thread is where the launch that bound it was pinned.
    fn codex_placement_of_flow(&self, flow_id: &str) -> Result<CodexPlacement, StoreError>;
}

pub(crate) trait PinsCodexLaunches {
    /// Pins a fresh Codex launch to the server it is to run on, once: the
    /// faculty's own server, else the default, else the one server that
    /// lists its model. A launch already pinned keeps its pin.
    fn pin_codex_launch(&self, launch: &ComposedLaunch) -> Result<(), StoreError>;
}

/// The placements of a reader that holds no pins: every launch is placed by
/// its model.
pub(crate) struct UnpinnedCodexLaunches;

impl ReadsCodexPlacement for UnpinnedCodexLaunches {
    fn codex_placement_of_launch(&self, _: &str) -> Result<CodexPlacement, StoreError> {
        Ok(CodexPlacement::ByModel)
    }

    fn codex_placement_of_flow(&self, _: &str) -> Result<CodexPlacement, StoreError> {
        Ok(CodexPlacement::ByModel)
    }
}

impl PinsCodexLaunches for FlowStore {
    fn pin_codex_launch(&self, launch: &ComposedLaunch) -> Result<(), StoreError> {
        if launch.harness_kind != HarnessKind::Codex {
            return Ok(());
        }
        let launch_request_id = &launch.launch_profile.launch_request_id;
        if self
            .stored_codex_server_pin(&launch_request_id.0)?
            .is_some()
        {
            return Ok(());
        }
        let configuration = self.runtime_configuration()?;
        let endpoints = CodexEndpoints::from(&configuration);
        let wanted = self.next_codex_server(&launch.launch_profile.address)?;
        // A model no server lists, with no server chosen, stays unpinned and
        // is placed by its model as before. A chosen server that does not
        // list the model, or a model both list with none chosen, refuses
        // the launch before anything is started.
        let codex_server = match endpoints
            .server_for_launch(wanted.as_ref(), &launch.launch_profile.model_name.0)
        {
            Ok(codex_server) => codex_server,
            Err(CodexServerUnserved::Unknown(_)) => return Ok(()),
            Err(unserved) => return Err(StoreError::CodexServerUnserved(unserved)),
        };
        let declared = match codex_server {
            CodexServer::First => &configuration.stable_codex.0,
            CodexServer::Second => &configuration.next_codex.0,
        };
        self.engine.assert(Assertion::new(
            self.codex_server_pins,
            CodexServerPin {
                launch_request_id: launch_request_id.clone(),
                codex_server,
                client_path: declared.client_path.clone(),
                home: declared.home.clone(),
                control_socket_path: declared.control_socket_path.clone(),
            },
        ))?;
        Ok(())
    }
}

impl ReadsCodexPlacement for FlowStore {
    fn codex_placement_of_launch(
        &self,
        launch_request_id: &str,
    ) -> Result<CodexPlacement, StoreError> {
        Ok(self
            .stored_codex_server_pin(launch_request_id)?
            .map_or(CodexPlacement::ByModel, |pin| {
                CodexPlacement::Pinned(PinnedCodexEndpoint::from(&pin))
            }))
    }

    fn codex_placement_of_flow(&self, flow_id: &str) -> Result<CodexPlacement, StoreError> {
        for launch_request_id in self.launch_requests_bound_to(flow_id)? {
            if let Some(pin) = self.stored_codex_server_pin(&launch_request_id)? {
                return Ok(CodexPlacement::Pinned(PinnedCodexEndpoint::from(&pin)));
            }
        }
        Ok(CodexPlacement::ByModel)
    }
}

trait ReadsCodexServerPin {
    fn stored_codex_server_pin(
        &self,
        launch_request_id: &str,
    ) -> Result<Option<CodexServerPin>, StoreError>;
}

impl ReadsCodexServerPin for FlowStore {
    fn stored_codex_server_pin(
        &self,
        launch_request_id: &str,
    ) -> Result<Option<CodexServerPin>, StoreError> {
        let matches = self.engine.match_records(QueryPlan::key(
            self.codex_server_pins,
            RecordKey::new(launch_request_id),
        ))?;
        match matches.records() {
            [] => Ok(None),
            [pin] => Ok(Some(pin.clone())),
            _ => Err(StoreError::StateInvariant),
        }
    }
}
