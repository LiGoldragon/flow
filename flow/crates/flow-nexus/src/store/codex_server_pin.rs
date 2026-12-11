//! The Codex server a launch was placed on. A fresh launch is pinned when it
//! is reserved, and the pin holds until the thread's next fresh launch; every
//! later use of the thread reads it. A launch with no pin, every launch made
//! before this family, is placed by its model as it was then. This running
//! family starts empty.
use super::codex_endpoint_settings::ReadsCodexEndpointSettings;
use super::*;
use crate::codex::{
    BuildsCodexEndpoints, CodexEndpoints, CodexPlacement, CodexServerUnserved, PinnedCodexEndpoint,
    SelectsCodexEndpoint,
};
use flow_ethos::CodexServer;
use meta_signal_flow::CodexEndpointKey;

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
            server: CodexEndpointKey::Legacy(pin.codex_server.clone()),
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

pub(super) const ENDPOINT_PIN_TABLE: &str = "flow_nexus_codex_endpoint_pin";
pub(super) const ENDPOINT_PIN_FAMILY: &str = "flow-nexus-codex-endpoint-pin";
pub(super) const ENDPOINT_PIN_SCHEMA: &str = "flow-nexus-codex-endpoint-pin-v1";

/// New placements name a configured endpoint key. The old server-pin family
/// remains readable as-is; no archived shape used by existing threads moves.
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq)]
pub(super) struct CodexEndpointPin {
    pub(super) launch_request_id: signal_flow::LaunchRequestId,
    pub(super) key: CodexEndpointKey,
    pub(super) client_path: flow_ethos::ClientPath,
    pub(super) home: flow_ethos::Home,
    pub(super) control_socket_path: flow_ethos::ControlSocketPath,
}

impl From<&CodexEndpointPin> for PinnedCodexEndpoint {
    fn from(pin: &CodexEndpointPin) -> Self {
        Self {
            server: pin.key.clone(),
            client_path: std::path::PathBuf::from(&pin.client_path.0),
            home: std::path::PathBuf::from(&pin.home.0),
            socket: pin.control_socket_path.0.clone(),
        }
    }
}

impl EngineRecord for CodexEndpointPin {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.launch_request_id.0.as_str())
    }
}

pub(super) trait DescribesCodexEndpointPin {
    fn descriptor() -> TableDescriptor<CodexEndpointPin>;
}

impl DescribesCodexEndpointPin for CodexEndpointPin {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            TableName::new(ENDPOINT_PIN_TABLE),
            FamilyName::new(ENDPOINT_PIN_FAMILY),
            SchemaHash::for_label(ENDPOINT_PIN_SCHEMA),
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
        if self.pinned_endpoint(&launch_request_id.0)?.is_some() {
            return Ok(());
        }
        let configuration = self.runtime_configuration()?;
        let endpoints = CodexEndpoints::from_records(
            self.codex_endpoint_records()?,
            std::path::PathBuf::from(&configuration.source_root.0),
        );
        let wanted = self.selected_codex_endpoint(&launch.launch_profile.faculty)?;
        // Unknown with no choice retains the old unpinned/adapter refusal
        // path. A missing/unlisted explicit choice or overlap refuses now.
        let key = match endpoints
            .server_for_launch(wanted.as_ref(), &launch.launch_profile.model_name.0)
        {
            Ok(key) => key,
            Err(CodexServerUnserved::Unknown(_)) => return Ok(()),
            Err(unserved) => return Err(StoreError::CodexServerUnserved(unserved)),
        };
        let declared = endpoints
            .endpoint_at(&key)
            .ok_or(StoreError::StateInvariant)?;
        let declaration = (&declared.client_path, &declared.home);
        let (Some(client_path), Some(home)) = (declaration.0.to_str(), declaration.1.to_str())
        else {
            return Err(StoreError::StateInvariant);
        };
        self.engine.assert(Assertion::new(
            self.codex_endpoint_pins,
            CodexEndpointPin {
                launch_request_id: launch_request_id.clone(),
                key,
                client_path: flow_ethos::ClientPath(client_path.to_owned()),
                home: flow_ethos::Home(home.to_owned()),
                control_socket_path: flow_ethos::ControlSocketPath(declared.socket.clone()),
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
            .pinned_endpoint(launch_request_id)?
            .map_or(CodexPlacement::ByModel, CodexPlacement::Pinned))
    }

    fn codex_placement_of_flow(&self, flow_id: &str) -> Result<CodexPlacement, StoreError> {
        for launch_request_id in self.launch_requests_bound_to(flow_id)? {
            if let Some(pin) = self.pinned_endpoint(&launch_request_id)? {
                return Ok(CodexPlacement::Pinned(pin));
            }
        }
        Ok(CodexPlacement::ByModel)
    }
}

trait ReadsCodexServerPin {
    fn pinned_endpoint(&self, request: &str) -> Result<Option<PinnedCodexEndpoint>, StoreError>;
}

impl ReadsCodexServerPin for FlowStore {
    fn pinned_endpoint(&self, request: &str) -> Result<Option<PinnedCodexEndpoint>, StoreError> {
        let key = RecordKey::new(request);
        let named = self
            .engine
            .match_records(QueryPlan::key(self.codex_endpoint_pins, key.clone()))?;
        let legacy = self
            .engine
            .match_records(QueryPlan::key(self.codex_server_pins, key))?;
        match (named.records(), legacy.records()) {
            ([], []) => Ok(None),
            ([pin], []) => Ok(Some(pin.into())),
            ([], [pin]) => Ok(Some(pin.into())),
            _ => Err(StoreError::StateInvariant),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codex::{CodexAdapterUnavailable, CodexUnplaced};

    #[test]
    fn old_and_named_endpoint_pins_survive_store_reopen_without_reselection() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("flow.sema");
        let defaults = DefaultConfiguration {
            home: directory.path().join("home"),
            runtime_directory: directory.path().join("run"),
        };
        let store = FlowStore::open_seeded(&path, &defaults).unwrap();
        let key = CodexEndpointKey::Named(meta_signal_flow::CodexEndpointName("third".into()));
        let endpoint = flow_ethos::CodexEndpoint {
            client_path: flow_ethos::ClientPath("/fixture/bin/codex".into()),
            home: flow_ethos::Home("/fixture/home".into()),
            control_socket_path: flow_ethos::ControlSocketPath("/fixture/control.sock".into()),
            model_name_vector: vec![flow_ethos::ModelName("fixture-model".into())],
        };
        store
            .configure_change(meta_signal_flow::ConfigurationChange::CodexEndpoint(
                meta_signal_flow::CodexEndpointRecord {
                    codex_endpoint_key: key.clone(),
                    codex_endpoint: endpoint.clone(),
                },
            ))
            .unwrap();

        // Write exactly the old archived pin shape, and separately a pin
        // the new endpoint reservation can write. Neither is a preference
        // that may be changed by the next launch's config.
        let legacy = CodexServerPin {
            launch_request_id: signal_flow::LaunchRequestId("old-launch".into()),
            codex_server: CodexServer::First,
            client_path: flow_ethos::ClientPath("/old/client".into()),
            home: flow_ethos::Home("/old/home".into()),
            control_socket_path: flow_ethos::ControlSocketPath("/old/socket".into()),
        };
        store
            .engine
            .assert(Assertion::new(store.codex_server_pins, legacy.clone()))
            .unwrap();
        store
            .engine
            .assert(Assertion::new(
                store.codex_endpoint_pins,
                CodexEndpointPin {
                    launch_request_id: signal_flow::LaunchRequestId("named-launch".into()),
                    key: key.clone(),
                    client_path: endpoint.client_path,
                    home: endpoint.home,
                    control_socket_path: endpoint.control_socket_path,
                },
            ))
            .unwrap();
        drop(store);

        let store = FlowStore::open(&path).unwrap();
        assert_eq!(
            store.codex_placement_of_launch("old-launch").unwrap(),
            CodexPlacement::Pinned(PinnedCodexEndpoint::from(&legacy)),
        );
        let named = store.codex_placement_of_launch("named-launch").unwrap();
        assert!(matches!(&named, CodexPlacement::Pinned(pin) if pin.server == key));
        let endpoints = CodexEndpoints::from_records(
            store.codex_endpoint_records().unwrap(),
            directory.path().into(),
        );
        // Pins do not consult the mutable model list on reconnect.
        assert_eq!(
            endpoints
                .endpoint_for(&named, "unlisted-after-launch")
                .unwrap()
                .socket,
            "/fixture/control.sock"
        );
        store
            .configure_change(meta_signal_flow::ConfigurationChange::DefaultCodexEndpoint(
                Some(CodexEndpointKey::Legacy(CodexServer::Second)),
            ))
            .unwrap();
        assert_eq!(
            store.codex_placement_of_launch("named-launch").unwrap(),
            named
        );
        store
            .edit_configuration(
                ConfigurationEdit::Remove(meta_signal_flow::Removal::CodexEndpoint(key.clone())),
                &crate::context::NoContextComposer,
            )
            .unwrap();
        let endpoints = CodexEndpoints::from_records(
            store.codex_endpoint_records().unwrap(),
            directory.path().into(),
        );
        assert!(matches!(endpoints.endpoint_for(&named,"fixture-model"),
            Err(CodexAdapterUnavailable::Unplaced(CodexUnplaced::Moved(missing))) if missing == key));
    }
}
