//! The Codex app-server is reached only through `codex app-server proxy`.
//! The proxy is a byte bridge, so this module owns its bounded WebSocket and
//! JSON-RPC conversation; it never falls back to a direct Unix-socket client.

use crate::assignment_authority::StewardsFacultyAuthority;
use crate::generated::send_tool::DeclaresSendTool;
use crate::send_tool::SendTool;
use crate::store::RuntimeConfiguration;
use crate::submission::{NotesAppServerMessage, NothingNoted};
use crate::title::NativeTitle;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use flow_ethos::CodexServer;
use meta_signal_flow::{CodexEndpointKey, CodexEndpointRecord};
use serde_core::de::{DeserializeSeed, MapAccess, Visitor};
use sha1::{Digest, Sha1};
use signal_flow::{ComposedLaunch, HarnessKind, PromptDeliveryIntent, PromptDeliveryResult};
use std::{
    collections::BTreeSet,
    io::{BufRead, BufReader, Read, Write},
    path::{Path, PathBuf},
    process::{Child, ChildStdin, Command, Stdio},
    sync::{
        Arc, Mutex,
        mpsc::{self, Receiver},
    },
    thread,
    time::{Duration, Instant},
};
use thiserror::Error;
use tungstenite::{
    Message,
    protocol::{Role, WebSocket, WebSocketConfig},
};

const MAX_HEADER_BYTES: usize = 16 * 1024;
const MAX_MESSAGE_BYTES: usize = 64 * 1024 * 1024;

/// Preserve the exclusivity of response members on the wire: a plain
/// Value would silently replace duplicate ids, results or error fields.
struct RpcObject {
    envelope: bool,
}

impl<'de> DeserializeSeed<'de> for RpcObject {
    type Value = serde_json::Value;

    fn deserialize<D: serde_core::Deserializer<'de>>(
        self,
        json: D,
    ) -> Result<Self::Value, D::Error> {
        json.deserialize_map(self)
    }
}

impl<'de> Visitor<'de> for RpcObject {
    type Value = serde_json::Value;

    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("a JSON-RPC object with unique members")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut wire: A) -> Result<Self::Value, A::Error> {
        let mut fields = serde_json::Map::new();
        while let Some(key) = wire.next_key::<String>()? {
            if fields.contains_key(&key) {
                return Err(serde_core::de::Error::custom(format!(
                    "duplicate JSON-RPC field {key}"
                )));
            }
            let value = if self.envelope && key == "error" {
                wire.next_value_seed(Self { envelope: false })?
            } else {
                wire.next_value()?
            };
            fields.insert(key, value);
        }
        Ok(serde_json::Value::Object(fields))
    }
}

trait ReadsRpcReply: Sized {
    fn from_rpc_frame(frame: &str) -> Result<Self, serde_json::Error>;
    fn is_server_message(&self) -> bool;
    fn read_correlated_reply(self, method: &str) -> Result<Self, CodexAdapterUnavailable>;
}

impl ReadsRpcReply for serde_json::Value {
    fn from_rpc_frame(frame: &str) -> Result<Self, serde_json::Error> {
        let mut json = serde_json::Deserializer::from_str(frame);
        let message = RpcObject { envelope: true }.deserialize(&mut json)?;
        json.end()?;
        Ok(message)
    }

    fn is_server_message(&self) -> bool {
        self.get("method").is_some() && self.get("result").is_none() && self.get("error").is_none()
    }

    fn read_correlated_reply(self, method: &str) -> Result<Self, CodexAdapterUnavailable> {
        let malformed = || {
            CodexAdapterUnavailable::Protocol(format!("{method} response has an invalid envelope"))
        };
        let mut fields = match self {
            Self::Object(fields) => fields,
            _ => return Err(malformed()),
        };
        fields.remove("id");
        if fields
            .remove("jsonrpc")
            .is_some_and(|version| version.as_str() != Some("2.0"))
        {
            return Err(malformed());
        }
        if fields.len() != 1 {
            return Err(malformed());
        }
        if let Some(result) = fields.remove("result") {
            return Ok(result);
        }
        if let Some(error) = fields.remove("error")
            && error.get("code").and_then(Self::as_i64).is_some()
            && error
                .get("message")
                .and_then(Self::as_str)
                .is_some_and(|text| !text.is_empty())
        {
            return Err(CodexAdapterUnavailable::Refused {
                method: method.into(),
                detail: error.to_string(),
            });
        }
        Err(malformed())
    }
}

/// The nonce of one WebSocket upgrade: sixteen bytes, unique per upgrade.
pub trait ProducesNonce: Send + Sync {
    fn nonce(&self) -> std::io::Result<[u8; 16]>;
}

/// The production nonce: sixteen bytes read from `/dev/urandom`.
pub struct RandomNonce;

impl ProducesNonce for RandomNonce {
    fn nonce(&self) -> std::io::Result<[u8; 16]> {
        let mut nonce = [0; 16];
        std::fs::File::open("/dev/urandom")?.read_exact(&mut nonce)?;
        Ok(nonce)
    }
}

/// A fixed nonce, for fake proxies that answer with the matching accept key.
#[cfg(test)]
pub struct SampleNonce;

#[cfg(test)]
impl ProducesNonce for SampleNonce {
    fn nonce(&self) -> std::io::Result<[u8; 16]> {
        Ok(*b"the sample nonce")
    }
}

#[derive(Clone)]
pub struct CodexAdapter {
    pub nonces: Arc<dyn ProducesNonce>,
    pub executable: PathBuf,
    pub socket: String,
    pub model: String,
    pub timeout: Duration,
    /// Exact cwd whose native Codex skill catalog is valid for this launch.
    pub workspace_root: PathBuf,
    /// The settings the launch's leave-outs compose from the Codex
    /// declaration, each as the harness spells it; none until
    /// `leaving_out` names them.
    pub codex_settings: Vec<flow_ethos::Setting_Data>,
    /// The directory of the Flow clients the thread's shell finds first, the
    /// configured harness hook's (`socket_link::FlowClients`); none leaves
    /// this Nexus's executable's.
    pub flow_clients: Option<PathBuf>,
}

/// A Codex thread's launch configuration: every configuration key its
/// launch gives the thread, with its value. The launch composes it once and
/// `thread/start` sends it; the thread's FlowId, flow directory and socket
/// join it once the launch has named the thread, and it is kept, keyed by
/// the thread (`store::codex_thread_configuration`). Every `thread/resume`
/// Flow sends gives it whole: the app-server applies a resume's
/// configuration only when it loads the thread, after a restart or once an
/// idle thread with no subscriber was unloaded, and its rollout keeps none
/// of the MCP servers or the shell environment, so a resume without it
/// brings the thread back with no flow tool and no way to this Nexus.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CodexThreadConfiguration(pub(crate) serde_json::Map<String, serde_json::Value>);

pub(crate) trait NamesCodexThread {
    /// This configuration with the thread's FlowId, flow directory and
    /// socket set in its shell environment, one key each.
    fn named(self, flow_id: &str, flow_directory: &Path, shell_socket: &Path) -> Self;
    /// `params` with this configuration as its `config`; as they are when
    /// it is empty, the configuration of a thread opened before Flow kept
    /// one.
    fn configuring(&self, params: serde_json::Value) -> serde_json::Value;
}

impl NamesCodexThread for CodexThreadConfiguration {
    fn named(mut self, flow_id: &str, flow_directory: &Path, shell_socket: &Path) -> Self {
        for (name, value) in [
            ("FLOW_ID", flow_id.to_owned()),
            (
                "FLOW_DIRECTORY",
                flow_directory.to_string_lossy().into_owned(),
            ),
            ("FLOW_SOCKET", shell_socket.to_string_lossy().into_owned()),
        ] {
            self.0
                .insert(format!("shell_environment_policy.set.{name}"), value.into());
        }
        self
    }

    fn configuring(&self, mut params: serde_json::Value) -> serde_json::Value {
        if !self.0.is_empty() {
            params["config"] = serde_json::Value::Object(self.0.clone());
        }
        params
    }
}

/// The configuration a thread's launch recorded, for a `thread/resume`.
pub(crate) trait ReadsCodexThreadConfiguration {
    /// Empty for a thread opened before Flow kept one, and, with one line
    /// saying so, when the store cannot be read.
    fn configuration_of(&self, thread: &str) -> CodexThreadConfiguration;
}

impl ReadsCodexThreadConfiguration for crate::store::FlowStore {
    fn configuration_of(&self, thread: &str) -> CodexThreadConfiguration {
        use crate::store::codex_thread_configuration::KeepsCodexThreadConfiguration;
        match self.codex_thread_configuration(thread) {
            Ok(configuration) => configuration.unwrap_or_default(),
            Err(error) => {
                eprintln!(
                    "flow-nexus: the launch configuration of thread {thread} is unread: {error}"
                );
                CodexThreadConfiguration::default()
            }
        }
    }
}

/// What a launch gives its Codex thread, composed once.
pub(crate) trait ComposesCodexThreadConfiguration {
    /// The launch's leave-outs and effort, the Flow MCP servers and the
    /// shell's binding the launch's sockets give (`start`), and the shell
    /// PATH with this Nexus's own directory first.
    fn thread_configuration(
        &self,
        launch: &ComposedLaunch,
        start: crate::socket_link::CodexStartConfig,
    ) -> CodexThreadConfiguration;
}

impl ComposesCodexThreadConfiguration for CodexAdapter {
    fn thread_configuration(
        &self,
        launch: &ComposedLaunch,
        start: crate::socket_link::CodexStartConfig,
    ) -> CodexThreadConfiguration {
        let mut config = self.exclusion_config(launch);
        config.extend(start.0);
        if let Some(path) = self.shell_path() {
            config.insert("shell_environment_policy.set.PATH".into(), path.into());
        }
        CodexThreadConfiguration(config)
    }
}

/// An adapter that opens and configures threads without some features.
pub trait LeavesOutCodexSettings: Sized {
    /// This adapter, opening and configuring threads without the features
    /// whose settings are given.
    fn leaving_out(self, codex_settings: Vec<flow_ethos::Setting_Data>) -> Self;
}

impl LeavesOutCodexSettings for CodexAdapter {
    fn leaving_out(self, codex_settings: Vec<flow_ethos::Setting_Data>) -> Self {
        Self {
            codex_settings,
            ..self
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodexEndpoint {
    pub client_path: PathBuf,
    pub home: PathBuf,
    pub socket: String,
    pub transcript_root: PathBuf,
    pub model_names: BTreeSet<String>,
}

#[derive(Clone)]
pub struct CodexEndpoints {
    pub(crate) records: Vec<(CodexEndpointKey, CodexEndpoint)>,
    pub timeout: Duration,
    pub workspace_root: PathBuf,
    pub nonces: Arc<dyn ProducesNonce>,
}

/// Where a thread runs on Codex: on the endpoint its launch was pinned to,
/// or, for a launch made before pins, on the one server its model selects.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CodexPlacement {
    Pinned(PinnedCodexEndpoint),
    ByModel,
}

/// The endpoint a launch was pinned to, as its server slot held it then: the
/// slot, its home and its control socket, which identify the app-server, and
/// the client binary it was launched with. A thread is reached there or not
/// at all: a slot whose app-server has changed since never carries the thread
/// to another. The client path is only the binary Flow runs as a client; it
/// is read from the configured endpoint wherever it is used, never from the
/// pin, so a new wrapper path for the same app-server moves no thread.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PinnedCodexEndpoint {
    pub server: CodexEndpointKey,
    pub client_path: PathBuf,
    pub home: PathBuf,
    pub socket: String,
}

/// An endpoint pin that tells whether the slot's endpoint is still its own.
pub trait HoldsCodexEndpoint {
    /// Whether the slot's app-server now is the one pinned: its home and its
    /// socket. Its client path and model list are not part of it: a new
    /// wrapper or a model added or removed moves no thread.
    fn holds(&self, endpoint: &CodexEndpoint) -> bool;
}

impl HoldsCodexEndpoint for PinnedCodexEndpoint {
    fn holds(&self, endpoint: &CodexEndpoint) -> bool {
        self.home == endpoint.home && self.socket == endpoint.socket
    }
}

/// Why a fresh launch has no Codex server to run on.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum CodexServerUnserved {
    #[error("the {0:?} Codex server does not list the model {1}")]
    Unlisted(CodexEndpointKey, String),
    #[error("the model {0} is listed by more than one Codex server and no server is chosen")]
    Ambiguous(String),
    #[error("no Codex server lists the model {0}")]
    Unknown(String),
}

/// Why a thread or a launch is not placed on a Codex endpoint.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum CodexUnplaced {
    #[error(transparent)]
    Unserved(#[from] CodexServerUnserved),
    #[error("the {0:?} Codex server's endpoint is no longer the one the thread was pinned to")]
    Moved(CodexEndpointKey),
}

pub trait SelectsCodexEndpoint {
    fn endpoint_at(&self, key: &CodexEndpointKey) -> Option<&CodexEndpoint>;
    /// Whether any configured endpoint lists the model.
    fn serves(&self, model: &str) -> bool;
    /// The server a fresh launch takes: the one wanted, which must list the
    /// model, else the one server that lists it.
    fn server_for_launch(
        &self,
        wanted: Option<&CodexEndpointKey>,
        model: &str,
    ) -> Result<CodexEndpointKey, CodexServerUnserved>;
    fn endpoint_for(
        &self,
        placement: &CodexPlacement,
        model: &str,
    ) -> Result<&CodexEndpoint, CodexAdapterUnavailable>;
    fn adapter_for(
        &self,
        placement: &CodexPlacement,
        model: &str,
    ) -> Result<CodexAdapter, CodexAdapterUnavailable>;
    /// The adapter of one endpoint, for a model.
    fn adapter_of(&self, endpoint: &CodexEndpoint, model: &str) -> CodexAdapter;
}

trait FindsCodexModel {
    fn unique_model(
        &self,
        model: &str,
    ) -> Result<(&CodexEndpointKey, &CodexEndpoint), CodexServerUnserved>;
}

impl FindsCodexModel for CodexEndpoints {
    fn unique_model(
        &self,
        model: &str,
    ) -> Result<(&CodexEndpointKey, &CodexEndpoint), CodexServerUnserved> {
        let mut matches = self
            .records
            .iter()
            .filter(|(_, endpoint)| endpoint.model_names.contains(model));
        match (matches.next(), matches.next()) {
            (Some((key, endpoint)), None) => Ok((key, endpoint)),
            (Some(_), Some(_)) => Err(CodexServerUnserved::Ambiguous(model.to_owned())),
            (None, _) => Err(CodexServerUnserved::Unknown(model.to_owned())),
        }
    }
}

impl SelectsCodexEndpoint for CodexEndpoints {
    fn endpoint_at(&self, key: &CodexEndpointKey) -> Option<&CodexEndpoint> {
        self.records
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, endpoint)| endpoint)
    }

    fn serves(&self, model: &str) -> bool {
        self.records
            .iter()
            .any(|(_, endpoint)| endpoint.model_names.contains(model))
    }

    fn server_for_launch(
        &self,
        wanted: Option<&CodexEndpointKey>,
        model: &str,
    ) -> Result<CodexEndpointKey, CodexServerUnserved> {
        match wanted {
            Some(key)
                if self
                    .endpoint_at(key)
                    .is_some_and(|endpoint| endpoint.model_names.contains(model)) =>
            {
                Ok(key.clone())
            }
            Some(key) => Err(CodexServerUnserved::Unlisted(key.clone(), model.to_owned())),
            None => self.unique_model(model).map(|(key, _)| key.clone()),
        }
    }

    fn endpoint_for(
        &self,
        placement: &CodexPlacement,
        model: &str,
    ) -> Result<&CodexEndpoint, CodexAdapterUnavailable> {
        match placement {
            CodexPlacement::Pinned(pinned) => self
                .endpoint_at(&pinned.server)
                .filter(|endpoint| pinned.holds(endpoint))
                .ok_or_else(|| {
                    CodexAdapterUnavailable::Unplaced(CodexUnplaced::Moved(pinned.server.clone()))
                }),
            CodexPlacement::ByModel => self
                .unique_model(model)
                .map(|(_, endpoint)| endpoint)
                .map_err(|unserved| CodexAdapterUnavailable::Unplaced(unserved.into())),
        }
    }

    fn adapter_for(
        &self,
        placement: &CodexPlacement,
        model: &str,
    ) -> Result<CodexAdapter, CodexAdapterUnavailable> {
        let endpoint = self.endpoint_for(placement, model)?;
        Ok(self.adapter_of(endpoint, model))
    }

    fn adapter_of(&self, endpoint: &CodexEndpoint, model: &str) -> CodexAdapter {
        CodexAdapter {
            executable: endpoint.client_path.clone(),
            socket: endpoint.socket.clone(),
            model: model.to_owned(),
            timeout: self.timeout,
            workspace_root: self.workspace_root.clone(),
            nonces: self.nonces.clone(),
            codex_settings: Vec::new(),
            flow_clients: None,
        }
    }
}

/// Whatever holds the configured Codex endpoints and can read where each
/// launch was placed finds the server of a launch, or of a thread.
pub(crate) trait PlacesCodexThreads {
    fn codex_endpoints_now(&self) -> Arc<CodexEndpoints>;
    fn codex_placements(&self) -> &dyn crate::store::codex_server_pin::ReadsCodexPlacement;

    fn launch_codex_endpoint(
        &self,
        launch_request_id: &str,
        model: &str,
    ) -> Result<CodexEndpoint, CodexAdapterUnavailable> {
        let placement = self
            .codex_placements()
            .codex_placement_of_launch(launch_request_id)
            .map_err(|error| CodexAdapterUnavailable::Protocol(error.to_string()))?;
        self.codex_endpoints_now()
            .endpoint_for(&placement, model)
            .cloned()
    }

    fn launch_codex_adapter(
        &self,
        launch_request_id: &str,
        model: &str,
    ) -> Result<CodexAdapter, CodexAdapterUnavailable> {
        let placement = self
            .codex_placements()
            .codex_placement_of_launch(launch_request_id)
            .map_err(|error| CodexAdapterUnavailable::Protocol(error.to_string()))?;
        self.codex_endpoints_now().adapter_for(&placement, model)
    }

    fn flow_codex_endpoint(
        &self,
        flow_id: &str,
        model: &str,
    ) -> Result<CodexEndpoint, CodexAdapterUnavailable> {
        let placement = self
            .codex_placements()
            .codex_placement_of_flow(flow_id)
            .map_err(|error| CodexAdapterUnavailable::Protocol(error.to_string()))?;
        self.codex_endpoints_now()
            .endpoint_for(&placement, model)
            .cloned()
    }

    fn flow_codex_adapter(
        &self,
        flow_id: &str,
        model: &str,
    ) -> Result<CodexAdapter, CodexAdapterUnavailable> {
        let placement = self
            .codex_placements()
            .codex_placement_of_flow(flow_id)
            .map_err(|error| CodexAdapterUnavailable::Protocol(error.to_string()))?;
        self.codex_endpoints_now().adapter_for(&placement, model)
    }
}

impl PlacesCodexThreads for crate::RunningNexus {
    fn codex_endpoints_now(&self) -> Arc<CodexEndpoints> {
        use crate::live::HoldsLiveValue;
        self.codex_endpoints.current()
    }

    fn codex_placements(&self) -> &dyn crate::store::codex_server_pin::ReadsCodexPlacement {
        &*self.store
    }
}

impl PlacesCodexThreads for crate::herdr::HerdrCli {
    fn codex_endpoints_now(&self) -> Arc<CodexEndpoints> {
        use crate::live::HoldsLiveValue;
        self.codex_endpoints.current()
    }

    fn codex_placements(&self) -> &dyn crate::store::codex_server_pin::ReadsCodexPlacement {
        &*self.codex_placements
    }
}

/// The harness a model runs on: Codex when a configured Codex endpoint
/// serves it, else Claude.
///
/// A launch compares the model its native transcript records with the model
/// it named, string for string, so it names only a model that is exact on
/// its harness. A Codex model is exact by the endpoint that lists it. Claude
/// Code takes an alias for the latest model (`haiku`, `opus`) or a model's
/// full name, and exposes no resolution of an alias; its transcript records
/// the full name the API answered with (`claude-haiku-5-5`), which is
/// `claude-` then lowercase letters, digits and hyphens. A Claude model of
/// any other form, an alias or a name carrying a `[1m]` context suffix, is
/// never launched.
impl crate::generated::starter::DerivesHarness for CodexEndpoints {
    fn harness_for<N: crate::generated::starter::Textual>(&self, input: N) -> HarnessKind {
        match self.serves(&input.text()) {
            true => HarnessKind::Codex,
            false => HarnessKind::Claude,
        }
    }

    fn launches_exactly<N: crate::generated::starter::Textual>(&self, input: N) -> bool {
        let model = input.text();
        match crate::generated::starter::DerivesHarness::harness_for(self, model.as_str()) {
            HarnessKind::Codex => true,
            HarnessKind::Claude => model.strip_prefix("claude-").is_some_and(|name| {
                !name.is_empty()
                    && name.bytes().all(|byte| {
                        byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-'
                    })
            }),
        }
    }
}

impl From<&flow_ethos::CodexEndpoint> for CodexEndpoint {
    fn from(configuration: &flow_ethos::CodexEndpoint) -> Self {
        let home = PathBuf::from(&configuration.home.0);
        Self {
            client_path: PathBuf::from(&configuration.client_path.0),
            transcript_root: home.join("sessions"),
            home,
            socket: configuration.control_socket_path.0.clone(),
            model_names: configuration
                .model_name_vector
                .iter()
                .map(|name| name.0.clone())
                .collect(),
        }
    }
}

/// Only the compatibility projection knows about the old positional pair.
pub(crate) trait BuildsCodexEndpoints {
    fn legacy_records(configuration: &RuntimeConfiguration) -> Vec<CodexEndpointRecord>;
    fn from_records(records: Vec<CodexEndpointRecord>, workspace_root: PathBuf) -> Self;
}

impl BuildsCodexEndpoints for CodexEndpoints {
    fn legacy_records(configuration: &RuntimeConfiguration) -> Vec<CodexEndpointRecord> {
        [
            (CodexServer::First, &configuration.stable_codex.0),
            (CodexServer::Second, &configuration.next_codex.0),
        ]
        .into_iter()
        .map(|(server, endpoint)| CodexEndpointRecord {
            codex_endpoint_key: CodexEndpointKey::Legacy(server),
            codex_endpoint: endpoint.clone(),
        })
        .collect()
    }

    fn from_records(records: Vec<CodexEndpointRecord>, workspace_root: PathBuf) -> Self {
        use crate::herdr::SpansMilliseconds;
        use crate::store::codex_pacing::{HoldsCodexValue, StoredCodexAppServerTimeout};
        Self {
            records: records
                .into_iter()
                .map(|record| {
                    (
                        record.codex_endpoint_key,
                        CodexEndpoint::from(&record.codex_endpoint),
                    )
                })
                .collect(),
            timeout: StoredCodexAppServerTimeout::SEED.duration(),
            workspace_root,
            nonces: Arc::new(RandomNonce),
        }
    }
}

/// Fixtures declaring only the compatibility pair exercise the same runtime list.
#[cfg(test)]
impl From<&RuntimeConfiguration> for CodexEndpoints {
    fn from(configuration: &RuntimeConfiguration) -> Self {
        Self::from_records(
            Self::legacy_records(configuration),
            PathBuf::from(&configuration.source_root.0),
        )
    }
}

#[cfg(test)]
pub(crate) trait FixturesCodexEndpoints {
    fn legacy(&self, server: CodexServer) -> &CodexEndpoint;
    fn legacy_mut(&mut self, server: CodexServer) -> &mut CodexEndpoint;
}

#[cfg(test)]
impl FixturesCodexEndpoints for CodexEndpoints {
    fn legacy(&self, server: CodexServer) -> &CodexEndpoint {
        self.endpoint_at(&CodexEndpointKey::Legacy(server))
            .expect("fixture legacy endpoint")
    }

    fn legacy_mut(&mut self, server: CodexServer) -> &mut CodexEndpoint {
        self.records
            .iter_mut()
            .find(|(key, _)| *key == CodexEndpointKey::Legacy(server.clone()))
            .map(|(_, endpoint)| endpoint)
            .expect("fixture legacy endpoint")
    }
}

#[derive(Debug, Error)]
pub enum CodexAdapterUnavailable {
    #[error(transparent)]
    Unplaced(CodexUnplaced),
    #[error("Codex proxy could not start: {0}")]
    Proxy(String),
    #[error("Codex proxy did not upgrade to WebSocket: {0}")]
    Upgrade(String),
    #[error("Codex app-server did not reply before the configured timeout")]
    TimedOut,
    #[error("Codex app-server closed its proxy connection")]
    Closed,
    #[error("Codex app-server refused {method}: {detail}")]
    Refused { method: String, detail: String },
    #[error("Codex app-server protocol error: {0}")]
    Protocol(String),
    /// The deployed app-server was not shown to accept a thread's dynamic
    /// tools behind the experimental API, so no thread is opened without
    /// Flow's send tool.
    #[error("Codex app-server does not support the send tool: {0}")]
    SendToolUnsupported(String),
}

pub trait ConsumesResetCredit {
    fn consume_reset_credit(
        &self,
        request: &meta_signal_flow::ResetRequest,
    ) -> Result<meta_signal_flow::ResetOutcome, CodexAdapterUnavailable>;
}

/// Submits the part of the first USER message the durable intent last
/// counted as submitted, as one native turn of one text item, after
/// applying the launch's base instructions and exclusions to the attached
/// thread again and reading them back. The first part is the thread's
/// first turn, started only once the TUI attached to the idle thread and
/// the pane bound; a later part follows the turn the transcript showed
/// completed. Durable one-shot gating belongs to the caller; this never
/// creates or replaces the Herdr-attached thread.
pub trait SubmitsBoundCodexPart {
    /// `configuration` is the thread's, as its launch recorded it.
    fn submit_bound_codex_part(
        &self,
        launch: &ComposedLaunch,
        durable_intent: &PromptDeliveryIntent,
        configuration: &CodexThreadConfiguration,
    ) -> Result<BoundPartSubmission, CodexAdapterUnavailable>;
}

/// What submitting one bound part came to: its delivery result, and the
/// turn the app-server's `turn/start` answer names in progress, the part's
/// own turn, which the thread's ledger opens before any of its events.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundPartSubmission {
    pub prompt_delivery_result: PromptDeliveryResult,
    pub opened_turn: Option<crate::generated::turn_ledger::CodexTurnId>,
}

/// The app-server receipt for one queued request submitted as a new turn.
/// The JSON-RPC id is chosen by the durable delivery attempt; the returned
/// turn id is the native fact that the app-server accepted that attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueuedTurnReceipt {
    pub native_request_id: u64,
    pub thread_id: String,
    pub turn_id: String,
    pub native_receipt: String,
}

/// Submits queued work to an existing Codex thread through the supported
/// app-server protocol. This never types into the attached terminal pane.
pub trait SubmitsQueuedCodexTurn {
    fn submit_queued_turn(
        &self,
        thread_id: &str,
        attempt_id: &str,
        native_request_id: u64,
        text: &str,
    ) -> Result<QueuedTurnReceipt, CodexAdapterUnavailable>;
}

/// Reads a thread's newest turn from its app-server.
pub trait ReadsCodexTurnHistory {
    /// The thread's newest turn, None when it has none.
    fn newest_turn(&self, thread_id: &str) -> Result<Option<String>, CodexAdapterUnavailable>;
}

/// One app-server connection subscribed to the exact Herdr-bound thread
/// before a pane placement.  Codex's installed protocol publishes a
/// `userMessage` as `item/started` and `item/completed`; the subscription's
/// `thread/resume` answer is the atomic cut before the placement, so a
/// matching notification read afterwards is a fresh native receipt.
pub struct CodexUserItemSubscription {
    session: ProxySession,
    thread_id: String,
    timeout: Duration,
}

pub trait SubscribesCodexUserItems {
    /// Resumes the thread with `configuration`, the thread's as its launch
    /// recorded it.
    fn subscribe_user_items(
        &self,
        thread_id: &str,
        configuration: &CodexThreadConfiguration,
    ) -> Result<CodexUserItemSubscription, CodexAdapterUnavailable>;
}

pub trait WaitsForCodexUserItem {
    /// Waits on the subscribed socket, never polling the thread and never
    /// submitting or retrying input.  Only this thread's exact one-part
    /// user message is a receipt.
    fn wait_for(self, text: &str) -> Result<bool, CodexAdapterUnavailable>;
}

impl WaitsForCodexUserItem for CodexUserItemSubscription {
    fn wait_for(self, text: &str) -> Result<bool, CodexAdapterUnavailable> {
        use crate::codex_turns::ReadsThreadItem;
        use crate::generated::turn_ledger::CodexTurnId;

        let this = self;
        let deadline = Instant::now() + this.timeout;
        loop {
            let remaining = deadline
                .checked_duration_since(Instant::now())
                .ok_or(CodexAdapterUnavailable::TimedOut)?;
            match this
                .session
                .replies
                .recv_timeout(remaining)
                .map_err(|_| CodexAdapterUnavailable::TimedOut)?
            {
                ProxyEvent::Reply(Ok(message)) => {
                    // `item/completed` can follow the cut for an item that
                    // began before it, so only the item's start is fresh.
                    if message.get("method").and_then(serde_json::Value::as_str)
                        != Some("item/started")
                        || message
                            .pointer("/params/threadId")
                            .and_then(serde_json::Value::as_str)
                            != Some(this.thread_id.as_str())
                    {
                        continue;
                    }
                    let Some(turn) = message
                        .pointer("/params/turnId")
                        .and_then(serde_json::Value::as_str)
                        .filter(|turn| !turn.is_empty())
                    else {
                        continue;
                    };
                    if message
                        .pointer("/params/item")
                        .and_then(|item| item.seen_letter(&CodexTurnId(turn.to_owned())))
                        .is_some_and(|seen| seen.payload_text.0 == text)
                    {
                        return Ok(true);
                    }
                }
                ProxyEvent::Reply(Err(error)) => return Err(error),
                ProxyEvent::Ping(_) => {}
                ProxyEvent::Upgraded => {
                    return Err(CodexAdapterUnavailable::Protocol(
                        "duplicate WebSocket upgrade".into(),
                    ));
                }
            }
        }
    }
}

impl Drop for CodexUserItemSubscription {
    fn drop(&mut self) {
        self.session.stop_proxy();
    }
}

/// Opens a launch's Codex thread through the app-server before any TUI
/// attaches to it: the thread starts with the composed system prompt as its
/// base instructions and the launch's exclusions in its config, and what the
/// app-server answers is read back against them. The answer is the thread's
/// id and the connection that opened it.
///
/// `title_for` is given the thread once it exists, for what must hold before
/// anything runs on it (the thread recorded as this launch's, its FlowId
/// claimed), and answers the thread's title. The thread is named with that
/// title and the name read back before the TUI attaches: a thread has no
/// stored rollout until something is written to it, and the TUI's
/// `resume <thread>` of a thread with none is refused (codex 0.161.0-alpha.2:
/// "no rollout found"); the name is that write. When `title_for` or the
/// naming refuses, the thread is archived.
///
/// No turn is started here. Herdr's `agent start` returns only once a Codex
/// pane is at rest, which it is not while a turn runs, so the first turn is
/// started after the TUI attached and the pane bound
/// (`SubmitsBoundCodexPart`). The connection that opened the thread stays
/// subscribed to its server requests and is kept as the launch's responder
/// until the launch ends.
pub(crate) trait OpensCodexThread {
    #[cfg(test)]
    fn open_thread(
        &self,
        launch: &ComposedLaunch,
        title_for: &mut dyn FnMut(&str) -> Result<NativeTitle, CodexAdapterUnavailable>,
    ) -> Result<(String, ThreadConnection), CodexAdapterUnavailable>;
    #[cfg(test)]
    fn open_thread_in(
        &self,
        launch: &ComposedLaunch,
        root: &Path,
        title_for: &mut dyn FnMut(&str) -> Result<NativeTitle, CodexAdapterUnavailable>,
    ) -> Result<(String, ThreadConnection), CodexAdapterUnavailable> {
        self.open_thread_with_progress(
            launch,
            root,
            &Default::default(),
            title_for,
            &mut ThreadOpenProgress::NoThread,
        )
    }

    /// Opens the thread with `configuration`, as the launch composed it.
    fn open_thread_with_progress(
        &self,
        launch: &ComposedLaunch,
        root: &Path,
        configuration: &CodexThreadConfiguration,
        title_for: &mut dyn FnMut(&str) -> Result<NativeTitle, CodexAdapterUnavailable>,
        progress: &mut ThreadOpenProgress,
    ) -> Result<(String, ThreadConnection), CodexAdapterUnavailable>;
}

/// The native-effect boundary, independent of the adapter error's wording.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ThreadOpenProgress {
    /// No call was sent, or an exact protocol gate rejected it before dispatch.
    NoThread,
    MayHaveOpened,
}

/// A connection subscribed to one thread's server requests, with the
/// channel its events arrive on; closed when dropped.
pub(crate) struct ThreadConnection {
    pub(crate) subscription: ThreadSubscription,
    /// Kept so the connection's reader always has a sink.
    pub(crate) _signals: mpsc::Sender<ResponderSignal>,
    pub(crate) inbox: Receiver<ResponderSignal>,
}

impl Drop for ThreadConnection {
    fn drop(&mut self) {
        self.subscription.close();
    }
}

/// Shows that the deployed app-server accepts a thread's dynamic tools only
/// behind the experimental API: on a connection initialized without it, a
/// `thread/start` declaring the send tool must be refused for that reason,
/// before any thread exists. Only then does Flow open a connection with the
/// experimental API. An app-server that answers otherwise, or starts the
/// (ephemeral) thread, does not support the tool: `SendToolUnsupported`; a
/// thread it started is archived at once, before the refusal.
pub trait ProbesSendTool {
    fn probe_send_tool(&self) -> Result<(), CodexAdapterUnavailable>;
}

/// Names the exact Herdr-bound thread through the app-server and reads the
/// name back from the same thread.
pub trait NamesBoundCodexThread {
    fn name_bound_thread(
        &self,
        native_session_id: &str,
        title: &NativeTitle,
    ) -> Result<(), CodexAdapterUnavailable>;
}

struct ProxySession {
    child: Child,
    input: Arc<Mutex<ChildStdin>>,
    replies: Receiver<ProxyEvent>,
}

/// One running `codex app-server proxy` whose WebSocket upgrade was sent;
/// its reader thread hands each event to the sink it was spawned with.
pub(crate) struct ProxyChild {
    pub(crate) child: Child,
    pub(crate) input: Arc<Mutex<ChildStdin>>,
}

struct ProxyWebSocketIo<R> {
    reader: R,
    input: Arc<Mutex<ChildStdin>>,
}

impl<R: Read> Read for ProxyWebSocketIo<R> {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        self.reader.read(buffer)
    }
}

impl<R> Write for ProxyWebSocketIo<R> {
    fn write(&mut self, buffer: &[u8]) -> std::io::Result<usize> {
        let mut input = self
            .input
            .lock()
            .map_err(|_| std::io::Error::other("Codex proxy input lock poisoned"))?;
        input.write_all(buffer)?;
        Ok(buffer.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.input
            .lock()
            .map_err(|_| std::io::Error::other("Codex proxy input lock poisoned"))?
            .flush()
    }
}

pub(crate) enum ProxyEvent {
    Upgraded,
    #[allow(dead_code)] // WebSocket control frame retained for protocol vocabulary.
    Ping(Vec<u8>),
    Reply(Result<serde_json::Value, CodexAdapterUnavailable>),
}

trait OpensCodexProxy {
    fn open_proxy(&self) -> Result<ProxySession, CodexAdapterUnavailable>;
}

/// Starts the proxy and sends its WebSocket upgrade; the reader thread
/// hands the upgrade, then every frame, to `sink` until the sink refuses,
/// the proxy closes, or a read fails. A failed read is final: the socket
/// fails every later read at once, so the failure is handed on once.
pub(crate) trait SpawnsCodexProxy {
    fn spawn_proxy(
        &self,
        sink: impl FnMut(ProxyEvent) -> bool + Send + 'static,
    ) -> Result<ProxyChild, CodexAdapterUnavailable>;
}

trait ExchangesCodexRpc {
    fn notify(
        &mut self,
        method: &str,
        params: serde_json::Value,
    ) -> Result<(), CodexAdapterUnavailable>;
    fn request(
        &mut self,
        id: u64,
        method: &str,
        params: serde_json::Value,
        timeout: Duration,
    ) -> Result<serde_json::Value, CodexAdapterUnavailable>;
}

trait StopsCodexProxy {
    fn stop_proxy(&mut self);
}

impl SpawnsCodexProxy for CodexAdapter {
    fn spawn_proxy(
        &self,
        mut sink: impl FnMut(ProxyEvent) -> bool + Send + 'static,
    ) -> Result<ProxyChild, CodexAdapterUnavailable> {
        let mut child = crate::assignment_authority::EffectAuthority::spawn(
            Command::new(&self.executable)
                .args(["app-server", "proxy", "--sock", &self.socket])
                .stdin(Stdio::piped())
                .stdout(Stdio::piped()),
        )
        .map_err(|error| CodexAdapterUnavailable::Proxy(error.to_string()))?;
        let input = Arc::new(Mutex::new(child.stdin.take().ok_or_else(|| {
            CodexAdapterUnavailable::Proxy("proxy stdin was unavailable".into())
        })?));
        let output = child
            .stdout
            .take()
            .ok_or_else(|| CodexAdapterUnavailable::Proxy("proxy stdout was unavailable".into()))?;
        let nonce = self
            .nonces
            .nonce()
            .map_err(|error| CodexAdapterUnavailable::Proxy(error.to_string()))?;
        let key = STANDARD.encode(nonce);
        let mut digest = Sha1::new();
        digest.update(key.as_bytes());
        digest.update(b"258EAFA5-E914-47DA-95CA-C5AB0DC85B11");
        let accept = STANDARD.encode(digest.finalize());
        let upgrade = format!(
            "GET / HTTP/1.1\r\nHost: flow-nexus\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\n\r\n"
        );
        let upgrade_write = match input.lock() {
            Ok(mut input) if crate::assignment_authority::EffectAuthority::admit() => input
                .write_all(upgrade.as_bytes())
                .and_then(|_| input.flush()),
            Ok(_) => Err(std::io::Error::other("faculty authority superseded")),
            Err(_) => {
                return Err(CodexAdapterUnavailable::Proxy(
                    "Codex proxy input lock poisoned".into(),
                ));
            }
        };
        if let Err(error) = upgrade_write {
            let _ = child.kill();
            let _ = child.wait();
            return Err(CodexAdapterUnavailable::Proxy(error.to_string()));
        }
        let reader_input = Arc::clone(&input);
        thread::spawn(move || {
            let mut output = BufReader::new(output);
            let outcome = ProxySessionReader {
                output: &mut output,
            }
            .read_upgrade(&accept);
            if let Err(error) = outcome {
                let _ = sink(ProxyEvent::Reply(Err(error)));
                return;
            }
            if !sink(ProxyEvent::Upgraded) {
                return;
            }
            let mut config = WebSocketConfig::default();
            config.max_message_size = Some(MAX_MESSAGE_BYTES);
            config.max_frame_size = Some(MAX_MESSAGE_BYTES);
            let mut socket = WebSocket::from_raw_socket(
                ProxyWebSocketIo {
                    reader: output,
                    input: reader_input,
                },
                Role::Client,
                Some(config),
            );
            loop {
                let event = match socket.read() {
                    Ok(Message::Text(message)) => {
                        match serde_json::Value::from_rpc_frame(message.as_ref()) {
                            Ok(message) => ProxyEvent::Reply(Ok(message)),
                            Err(error) => ProxyEvent::Reply(Err(
                                CodexAdapterUnavailable::Protocol(error.to_string()),
                            )),
                        }
                    }
                    Ok(Message::Ping(_)) => match socket.flush() {
                        Ok(()) => continue,
                        Err(error) => ProxyEvent::Reply(Err(CodexAdapterUnavailable::Protocol(
                            error.to_string(),
                        ))),
                    },
                    Ok(Message::Pong(_)) => continue,
                    Ok(Message::Close(_)) => {
                        ProxyEvent::Reply(Err(CodexAdapterUnavailable::Closed))
                    }
                    Ok(Message::Binary(_)) => ProxyEvent::Reply(Err(
                        CodexAdapterUnavailable::Protocol("non-text WebSocket message".into()),
                    )),
                    Ok(Message::Frame(_)) => continue,
                    Err(error) => {
                        let _ = sink(ProxyEvent::Reply(Err(CodexAdapterUnavailable::Protocol(
                            error.to_string(),
                        ))));
                        return;
                    }
                };
                let closed = matches!(
                    event,
                    ProxyEvent::Reply(Err(CodexAdapterUnavailable::Closed))
                );
                if !sink(event) || closed {
                    return;
                }
            }
        });
        Ok(ProxyChild { child, input })
    }
}

impl OpensCodexProxy for CodexAdapter {
    fn open_proxy(&self) -> Result<ProxySession, CodexAdapterUnavailable> {
        let (sender, replies) = mpsc::channel();
        let ProxyChild { child, input } =
            self.spawn_proxy(move |event| sender.send(event).is_ok())?;
        let mut session = ProxySession {
            child,
            input: Arc::clone(&input),
            replies,
        };
        match session.replies.recv_timeout(self.timeout) {
            Ok(ProxyEvent::Reply(Err(error))) => {
                session.stop_proxy();
                Err(error)
            }
            Ok(ProxyEvent::Reply(Ok(_)) | ProxyEvent::Ping(_)) => {
                session.stop_proxy();
                Err(CodexAdapterUnavailable::Protocol(
                    "proxy sent a WebSocket message before completing its upgrade".into(),
                ))
            }
            Ok(ProxyEvent::Upgraded) => Ok(session),
            Err(_) => {
                session.stop_proxy();
                Err(CodexAdapterUnavailable::TimedOut)
            }
        }
    }
}

struct ProxySessionReader<'a, R: BufRead> {
    output: &'a mut R,
}

trait ReadsCodexProxy {
    fn read_upgrade(&mut self, accept: &str) -> Result<(), CodexAdapterUnavailable>;
}

impl<R: BufRead> ReadsCodexProxy for ProxySessionReader<'_, R> {
    fn read_upgrade(&mut self, accept: &str) -> Result<(), CodexAdapterUnavailable> {
        let mut header = Vec::new();
        loop {
            let mut line = Vec::new();
            let read = self
                .output
                .read_until(b'\n', &mut line)
                .map_err(|error| CodexAdapterUnavailable::Upgrade(error.to_string()))?;
            if read == 0 {
                return Err(CodexAdapterUnavailable::Closed);
            }
            header.extend_from_slice(&line);
            if header.len() > MAX_HEADER_BYTES {
                return Err(CodexAdapterUnavailable::Upgrade(
                    "response headers exceed limit".into(),
                ));
            }
            if header.ends_with(b"\r\n\r\n") {
                break;
            }
        }
        let text = String::from_utf8(header)
            .map_err(|error| CodexAdapterUnavailable::Upgrade(error.to_string()))?;
        let status = text.lines().next().unwrap_or_default();
        if !status.contains(" 101 ") {
            return Err(CodexAdapterUnavailable::Upgrade(status.into()));
        }
        if !text
            .lines()
            .any(|line| line.eq_ignore_ascii_case("upgrade: websocket"))
        {
            return Err(CodexAdapterUnavailable::Upgrade(
                "missing Upgrade: websocket".into(),
            ));
        }
        if !text
            .lines()
            .any(|line| line.eq_ignore_ascii_case("connection: upgrade"))
            || !text.lines().any(|line| {
                line.trim()
                    .eq_ignore_ascii_case(&format!("sec-websocket-accept: {accept}"))
            })
        {
            return Err(CodexAdapterUnavailable::Upgrade(
                "invalid WebSocket upgrade authentication".into(),
            ));
        }
        Ok(())
    }
}

impl ExchangesCodexRpc for ProxySession {
    fn notify(
        &mut self,
        method: &str,
        params: serde_json::Value,
    ) -> Result<(), CodexAdapterUnavailable> {
        self.write_json(serde_json::json!({ "method": method, "params": params }))
    }

    fn request(
        &mut self,
        id: u64,
        method: &str,
        params: serde_json::Value,
        timeout: Duration,
    ) -> Result<serde_json::Value, CodexAdapterUnavailable> {
        self.write_json(serde_json::json!({ "id": id, "method": method, "params": params }))?;
        let deadline = Instant::now() + timeout;
        loop {
            let remaining = deadline
                .checked_duration_since(Instant::now())
                .ok_or(CodexAdapterUnavailable::TimedOut)?;
            let reply = match self
                .replies
                .recv_timeout(remaining)
                .map_err(|_| CodexAdapterUnavailable::TimedOut)?
            {
                ProxyEvent::Reply(reply) => reply?,
                ProxyEvent::Ping(_) => continue,
                ProxyEvent::Upgraded => {
                    return Err(CodexAdapterUnavailable::Protocol(
                        "duplicate WebSocket upgrade".into(),
                    ));
                }
            };
            // A server request or notification is no reply, whatever its
            // id: the app-server numbers its own requests apart from ours.
            if reply.is_server_message()
                || reply.get("id").and_then(serde_json::Value::as_u64) != Some(id)
            {
                continue;
            }
            return reply.read_correlated_reply(method);
        }
    }
}

pub(crate) trait WritesCodexProxy {
    /// The masked payload length of a client WebSocket frame (RFC 6455
    /// 5.2): seven bits, else 126 and sixteen bits, else 127 and sixty-four
    /// bits, so one text frame carries a whole part.
    fn masked_length(length: usize) -> Vec<u8> {
        if length < 126 {
            vec![0x80 | length as u8]
        } else if let Ok(short) = u16::try_from(length) {
            let mut bytes = vec![0x80 | 126];
            bytes.extend_from_slice(&short.to_be_bytes());
            bytes
        } else {
            let mut bytes = vec![0x80 | 127];
            bytes.extend_from_slice(&(length as u64).to_be_bytes());
            bytes
        }
    }
    /// One masked client frame: `head` is its first byte (FIN and opcode).
    fn write_frame(&mut self, head: u8, payload: &[u8]) -> Result<(), CodexAdapterUnavailable>;
    fn write_json(&mut self, value: serde_json::Value) -> Result<(), CodexAdapterUnavailable> {
        let payload = serde_json::to_vec(&value)
            .map_err(|error| CodexAdapterUnavailable::Protocol(error.to_string()))?;
        self.write_frame(0x81, &payload)
    }
}

impl WritesCodexProxy for ChildStdin {
    fn write_frame(&mut self, head: u8, payload: &[u8]) -> Result<(), CodexAdapterUnavailable> {
        let mut frame = vec![head];
        frame.extend(Self::masked_length(payload.len()));
        let mut mask = [0; 4];
        std::fs::File::open("/dev/urandom")
            .and_then(|mut source| source.read_exact(&mut mask))
            .map_err(|error| CodexAdapterUnavailable::Proxy(error.to_string()))?;
        frame.extend_from_slice(&mask);
        frame.extend(
            payload
                .iter()
                .enumerate()
                .map(|(index, byte)| byte ^ mask[index % mask.len()]),
        );
        if !crate::assignment_authority::EffectAuthority::admit() {
            return Err(CodexAdapterUnavailable::Proxy(
                "faculty authority superseded".into(),
            ));
        }
        self.write_all(&frame)
            .and_then(|_| self.flush())
            .map_err(|error| CodexAdapterUnavailable::Proxy(error.to_string()))
    }
}

impl WritesCodexProxy for Arc<Mutex<ChildStdin>> {
    fn write_frame(&mut self, head: u8, payload: &[u8]) -> Result<(), CodexAdapterUnavailable> {
        self.lock()
            .map_err(|_| CodexAdapterUnavailable::Proxy("Codex proxy input lock poisoned".into()))?
            .write_frame(head, payload)
    }
}

impl WritesCodexProxy for ProxySession {
    fn write_frame(&mut self, head: u8, payload: &[u8]) -> Result<(), CodexAdapterUnavailable> {
        self.input
            .lock()
            .map_err(|_| CodexAdapterUnavailable::Proxy("Codex proxy input lock poisoned".into()))?
            .write_frame(head, payload)
    }
}

impl StopsCodexProxy for ProxySession {
    fn stop_proxy(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// The app-server this adapter's socket reaches, as the kernel names it.
pub(crate) trait NamesAppServerProcess {
    /// The process listening on the adapter's socket; none when it cannot be
    /// reached or named.
    fn app_server_process(&self) -> Option<crate::caller::CallerProcess>;
}

impl NamesAppServerProcess for CodexAdapter {
    fn app_server_process(&self) -> Option<crate::caller::CallerProcess> {
        use crate::caller::IdentifiesPeer;
        std::os::unix::net::UnixStream::connect(&self.socket)
            .ok()?
            .peer_process()
    }
}

/// A thread given its configuration anew, once it is loaded no more.
pub(crate) trait ColdResumesCodexThread {
    /// Sends one `thread/resume` carrying `configuration` on a short
    /// connection of its own, and closes the connection. The app-server
    /// applies a resume's configuration only when it loads the thread: it
    /// ignores it, and still answers success, for a thread it holds loaded
    /// with a subscriber, and cold-loads an Idle thread no connection is
    /// subscribed to, so the caller proves the configuration applied.
    fn cold_resume_thread(
        &self,
        thread: &str,
        configuration: &CodexThreadConfiguration,
    ) -> Result<(), CodexAdapterUnavailable>;
}

impl ColdResumesCodexThread for CodexAdapter {
    fn cold_resume_thread(
        &self,
        thread: &str,
        configuration: &CodexThreadConfiguration,
    ) -> Result<(), CodexAdapterUnavailable> {
        // The connection ends with the subscription.
        drop(self.subscribe_user_items(thread, configuration)?);
        Ok(())
    }
}

pub trait LocatesFlowDirectory {
    /// The flow's directory under the configured source root.
    fn flow_directory(&self, flow_id: &str) -> PathBuf;
}

impl LocatesFlowDirectory for CodexAdapter {
    fn flow_directory(&self, flow_id: &str) -> PathBuf {
        self.workspace_root.join("flows").join(flow_id)
    }
}

/// What the shell commands of a thread are given so that `flow` there
/// reaches this Nexus: the shared app-server runs them, so the thread's own
/// `shell_environment_policy.set` is the one place that carries it.
trait NamesShellReach {
    /// The PATH of the process listening on this adapter's socket, the
    /// app-server, as it started; none when that process or its environment
    /// cannot be read.
    fn app_server_path(&self) -> Option<String>;
    /// The directory of this Nexus's own executable followed by the
    /// app-server's PATH; none, and one line saying so, when either is
    /// unknown.
    fn shell_path(&self) -> Option<String>;
}

impl NamesShellReach for CodexAdapter {
    fn app_server_path(&self) -> Option<String> {
        use crate::caller::ReadsEnvironmentMark;
        self.app_server_process()?.environment_mark("PATH")
    }

    fn shell_path(&self) -> Option<String> {
        use crate::socket_link::{NamesFlowCliDirectory, NexusExecutable};
        let directory = self
            .flow_clients
            .clone()
            .or_else(|| NexusExecutable.flow_cli_directory());
        match (directory, self.app_server_path()) {
            (Some(directory), Some(path)) => {
                Some(format!("{}:{path}", directory.to_string_lossy()))
            }
            (directory, path) => {
                eprintln!(
                    "flow-nexus: the shell PATH of a Codex thread is left as it is: \
                 the Nexus's executable directory is {}, the app-server's PATH is {}",
                    if directory.is_some() {
                        "known"
                    } else {
                        "unknown"
                    },
                    if path.is_some() {
                        "known"
                    } else {
                        "unreadable"
                    },
                );
                None
            }
        }
    }
}

trait OpensBoundCodexSession {
    fn initialize_bound_session(&self) -> Result<ProxySession, CodexAdapterUnavailable> {
        self.initialize_session(serde_json::Value::Null)
    }
    /// Initializes a connection declaring `capabilities`.
    fn initialize_session(
        &self,
        capabilities: serde_json::Value,
    ) -> Result<ProxySession, CodexAdapterUnavailable>;
    /// The `turn/start` of the part the intent last counted as submitted:
    /// its text as the one input item.
    fn bound_turn_params(
        launch: &ComposedLaunch,
        intent: &PromptDeliveryIntent,
    ) -> Option<serde_json::Value>;
    /// The thread config a launch's Codex tool groups and effort make: each
    /// setting of a group it leaves out, as configured, and its effort.
    fn exclusion_config(
        &self,
        launch: &ComposedLaunch,
    ) -> serde_json::Map<String, serde_json::Value>;
    /// Reads back what `thread/start` or `thread/resume` answered for the
    /// thread: its id, model and reasoning effort are the launch's, and no
    /// instruction source (AGENTS.md) is loaded when the launch left
    /// project instructions out. The answer schema (codex app-server v2,
    /// ThreadStartResponse and ThreadResumeResponse) names no field for the
    /// skill listing or the other exclusions; their witness is the receipt,
    /// which refuses a request that carried one.
    fn read_back_thread(
        launch: &ComposedLaunch,
        thread_id: &str,
        method: &str,
        response: &serde_json::Value,
    ) -> Result<(), CodexAdapterUnavailable>;
    /// Reads back what `thread/read` answered after `thread/name/set`: the
    /// thread is the one named, and its name is the title set.
    fn read_back_name(
        thread_id: &str,
        name: &str,
        read: &serde_json::Value,
    ) -> Result<(), CodexAdapterUnavailable>;
    /// Resumes the thread with the launch's base instructions and its
    /// launch configuration once Herdr's TUI has attached to it, and reads
    /// its model and effort back.
    fn configure_bound_thread(
        &self,
        session: &mut ProxySession,
        request_id: u64,
        launch: &ComposedLaunch,
        intent: &PromptDeliveryIntent,
        configuration: &CodexThreadConfiguration,
    ) -> Result<(), CodexAdapterUnavailable>;
}

impl OpensBoundCodexSession for CodexAdapter {
    fn initialize_session(
        &self,
        capabilities: serde_json::Value,
    ) -> Result<ProxySession, CodexAdapterUnavailable> {
        let mut session = self.open_proxy()?;
        let mut params = serde_json::json!({
            "clientInfo": {
                "name": "flow-nexus",
                "version": env!("CARGO_PKG_VERSION")
            }
        });
        if !capabilities.is_null() {
            params["capabilities"] = capabilities;
        }
        if let Err(error) = (|| {
            session.request(1, "initialize", params, self.timeout)?;
            session.notify("initialized", serde_json::Value::Null)
        })() {
            session.stop_proxy();
            return Err(error);
        }
        Ok(session)
    }

    fn bound_turn_params(
        launch: &ComposedLaunch,
        intent: &PromptDeliveryIntent,
    ) -> Option<serde_json::Value> {
        let index = usize::try_from(intent.parts_submitted.0.checked_sub(1)?).ok()?;
        let part = launch.first_prompt_payload.prompt_part_vector.get(index)?;
        let mut params = serde_json::json!({
            "threadId": intent.native_session_id.0,
            "model": intent.model_name.0,
            "input": [{
                "type": "text",
                "text": part.prompt_part_text.0,
                "text_elements": []
            }],
            "turnTrigger": "flow-nexus"
        });
        if !intent.effort.0.is_empty() {
            params["effort"] = serde_json::json!(intent.effort.0);
        }
        Some(params)
    }

    fn exclusion_config(
        &self,
        launch: &ComposedLaunch,
    ) -> serde_json::Map<String, serde_json::Value> {
        let mut config = serde_json::Map::new();
        // Each setting is the literal the declaration wrote, as Codex reads
        // a `-c` value: a JSON literal is that value, any other text is the
        // string it is.
        for setting in &self.codex_settings {
            config.insert(
                setting.setting_name.0.clone(),
                serde_json::from_str(&setting.setting_value.0)
                    .unwrap_or_else(|_| serde_json::Value::String(setting.setting_value.0.clone())),
            );
        }
        if !launch.launch_profile.effort.0.is_empty() {
            config.insert(
                "model_reasoning_effort".into(),
                serde_json::json!(launch.launch_profile.effort.0),
            );
        }
        config
    }

    fn read_back_name(
        thread_id: &str,
        name: &str,
        read: &serde_json::Value,
    ) -> Result<(), CodexAdapterUnavailable> {
        let thread = read.get("thread").unwrap_or(read);
        if thread.get("id").and_then(serde_json::Value::as_str) != Some(thread_id)
            || thread.get("name").and_then(serde_json::Value::as_str) != Some(name)
        {
            return Err(CodexAdapterUnavailable::Protocol(
                "Codex thread name readback differs from the set title".into(),
            ));
        }
        Ok(())
    }

    fn read_back_thread(
        launch: &ComposedLaunch,
        thread_id: &str,
        method: &str,
        response: &serde_json::Value,
    ) -> Result<(), CodexAdapterUnavailable> {
        if response
            .pointer("/thread/id")
            .and_then(serde_json::Value::as_str)
            != Some(thread_id)
        {
            return Err(CodexAdapterUnavailable::Protocol(format!(
                "{method} did not return the launch's thread"
            )));
        }
        if response.get("model").and_then(serde_json::Value::as_str)
            != Some(launch.launch_profile.model_name.0.as_str())
            || (!launch.launch_profile.effort.0.is_empty()
                && response
                    .get("reasoningEffort")
                    .and_then(serde_json::Value::as_str)
                    != Some(launch.launch_profile.effort.0.as_str()))
        {
            return Err(CodexAdapterUnavailable::Protocol(format!(
                "{method} readback differs from the launch's model or effort"
            )));
        }
        Ok(())
    }

    fn configure_bound_thread(
        &self,
        session: &mut ProxySession,
        request_id: u64,
        launch: &ComposedLaunch,
        intent: &PromptDeliveryIntent,
        configuration: &CodexThreadConfiguration,
    ) -> Result<(), CodexAdapterUnavailable> {
        let response = session.request(
            request_id,
            "thread/resume",
            configuration.configuring(serde_json::json!({
                "threadId": intent.native_session_id.0,
                "model": intent.model_name.0,
                "baseInstructions": launch.system_prompt.system_prompt_text.0
            })),
            self.timeout,
        )?;
        Self::read_back_thread(
            launch,
            &intent.native_session_id.0,
            "thread/resume",
            &response,
        )
    }
}

impl OpensCodexThread for CodexAdapter {
    #[cfg(test)]
    fn open_thread(
        &self,
        launch: &ComposedLaunch,
        title_for: &mut dyn FnMut(&str) -> Result<NativeTitle, CodexAdapterUnavailable>,
    ) -> Result<(String, ThreadConnection), CodexAdapterUnavailable> {
        let root = self.workspace_root.clone();
        self.open_thread_in(launch, &root, title_for)
    }

    fn open_thread_with_progress(
        &self,
        launch: &ComposedLaunch,
        root: &Path,
        configuration: &CodexThreadConfiguration,
        title_for: &mut dyn FnMut(&str) -> Result<NativeTitle, CodexAdapterUnavailable>,
        progress: &mut ThreadOpenProgress,
    ) -> Result<(String, ThreadConnection), CodexAdapterUnavailable> {
        if launch.harness_kind != HarnessKind::Codex {
            return Err(CodexAdapterUnavailable::Protocol(
                "the composed launch is no Codex launch this endpoint serves".into(),
            ));
        }
        if !root.is_absolute() || !root.is_dir() {
            return Err(CodexAdapterUnavailable::Protocol(
                "configured metaflow root is not an absolute directory".into(),
            ));
        }
        // The send tool is declared behind the experimental API, which is
        // opened only once the app-server is shown to gate the tool on it.
        self.probe_send_tool_with_progress(progress)?;
        let (signals, inbox) = mpsc::channel();
        // The launch submits its first turn itself: no writer waits on this
        // connection for a submission.
        let nothing: Arc<dyn NotesAppServerMessage> = Arc::new(NothingNoted);
        let subscription = self
            .connect_experimental(1, &signals, &inbox, &nothing)
            .map_err(<CodexAdapterUnavailable as EndsSubscription>::ended)?;
        let mut connection = ThreadConnection {
            subscription,
            _signals: signals,
            inbox,
        };
        let ThreadConnection {
            subscription,
            inbox,
            ..
        } = &mut connection;
        let mut ask = |id: u64, method: &str, params: serde_json::Value| {
            subscription
                .exchange(inbox, id, method, params)
                .map_err(<CodexAdapterUnavailable as EndsSubscription>::ended)
        };
        // Even a transport failure or malformed reply from here can
        // conceal a real thread. Do not derive absence from its error.
        *progress = ThreadOpenProgress::MayHaveOpened;
        // The endpoint's runtime settings supply permissions. Top-level
        // approvalPolicy/sandbox here would override both that default and
        // the seat's explicit settings in config.
        let started = ask(
            2,
            "thread/start",
            serde_json::json!({
                "model": launch.launch_profile.model_name.0,
                "cwd": root,
                "baseInstructions": launch.system_prompt.system_prompt_text.0,
                "ephemeral": false,
                "config": configuration.0,
                "dynamicTools": [SendTool::tool_spec()]
            }),
        )
        .inspect_err(|error| {
            if error.proves_no_thread() {
                *progress = ThreadOpenProgress::NoThread;
            }
        })
        .map_err(<CodexAdapterUnavailable as SendToolRefusal>::named)?;
        let thread = started
            .pointer("/thread/id")
            .and_then(serde_json::Value::as_str)
            .filter(|thread| !thread.is_empty())
            .ok_or_else(|| {
                CodexAdapterUnavailable::Protocol("thread/start returned no thread id".into())
            })?
            .to_owned();
        Self::read_back_thread(launch, &thread, "thread/start", &started)?;
        connection.subscription.thread = Some(thread.clone());
        let ThreadConnection {
            subscription,
            inbox,
            ..
        } = &mut connection;
        let mut ask = |id: u64, method: &str, params: serde_json::Value| {
            subscription
                .exchange(inbox, id, method, params)
                .map_err(<CodexAdapterUnavailable as EndsSubscription>::ended)
        };
        let named = title_for(&thread).and_then(|title| {
            let title = title.text().to_owned();
            ask(
                3,
                "thread/name/set",
                serde_json::json!({ "threadId": thread, "name": title }),
            )?;
            let read = ask(
                4,
                "thread/read",
                serde_json::json!({ "threadId": thread, "includeTurns": false }),
            )?;
            Self::read_back_name(&thread, &title, &read)?;
            // codex 0.161.0-alpha.2 writes a thread's rollout at its first
            // turn; a TUI's `resume` of a thread with no rollout fails
            // "missing source rollout". Moving the thread out of any section
            // materializes its rollout with no turn.
            ask(
                5,
                "thread/section/move",
                serde_json::json!({ "threadId": thread, "sectionId": null }),
            )?;
            Ok(())
        });
        if let Err(refusal) = named {
            let _ = ask(
                6,
                "thread/archive",
                serde_json::json!({ "threadId": thread }),
            );
            return Err(refusal);
        }
        Ok((thread, connection))
    }
}

/// A connection's end, as the adapter's error.
trait EndsSubscription {
    fn ended(end: SubscriptionEnd) -> CodexAdapterUnavailable;
}

impl EndsSubscription for CodexAdapterUnavailable {
    fn ended(end: SubscriptionEnd) -> CodexAdapterUnavailable {
        match end {
            SubscriptionEnd::Failed(error) => error,
            SubscriptionEnd::Stopped | SubscriptionEnd::WorkEnded => {
                CodexAdapterUnavailable::Closed
            }
        }
    }
}

impl SubmitsBoundCodexPart for CodexAdapter {
    fn submit_bound_codex_part(
        &self,
        launch: &ComposedLaunch,
        intent: &PromptDeliveryIntent,
        configuration: &CodexThreadConfiguration,
    ) -> Result<BoundPartSubmission, CodexAdapterUnavailable> {
        use crate::codex_turns::ReadsTurnReport;
        let params = Self::bound_turn_params(launch, intent);
        if launch.harness_kind != HarnessKind::Codex
            || intent.harness_kind != HarnessKind::Codex
            || intent.launch_request_id != launch.launch_profile.launch_request_id
        {
            return Err(CodexAdapterUnavailable::Protocol(
                "Codex part intent does not match the composed launch".into(),
            ));
        }
        let Some(params) = params else {
            return Err(CodexAdapterUnavailable::Protocol(
                "no part is counted as submitted".into(),
            ));
        };
        let mut session = self.initialize_bound_session()?;
        let result = (|| {
            // The thread is resumed with its launch configuration, which
            // the app-server applies if it loads the thread again, and its
            // model and effort are read back before anything more is sent.
            self.configure_bound_thread(&mut session, 2, launch, intent, configuration)?;
            // The seat is told the FlowId Bind claimed before its first
            // model call: one developer item in the thread's history, no
            // turn, the first USER message untouched.
            session.request(
                3,
                "thread/inject_items",
                serde_json::json!({
                    "threadId": intent.native_session_id.0,
                    "items": [{
                        "type": "message",
                        "role": "developer",
                        "content": [{
                            "type": "input_text",
                            "text": format!("Flow: {}", intent.flow_id.0)
                        }]
                    }]
                }),
                self.timeout,
            )?;
            // The first part is the thread's first turn, started on the idle
            // thread the TUI attached to; a later part follows the turn the
            // transcript showed completed.
            let started = session.request(4, "turn/start", params, self.timeout)?;
            let opened_turn = started
                .get("turn")
                .and_then(ReadsTurnReport::turn_report)
                .filter(|report| {
                    report.codex_turn_status
                        == crate::generated::turn_ledger::CodexTurnStatus::InProgress
                })
                .map(|report| report.codex_turn_id);
            Ok(BoundPartSubmission {
                prompt_delivery_result: PromptDeliveryResult::Ambiguous(intent.clone()),
                opened_turn,
            })
        })();
        session.stop_proxy();
        result
    }
}

impl SubmitsQueuedCodexTurn for CodexAdapter {
    fn submit_queued_turn(
        &self,
        thread_id: &str,
        attempt_id: &str,
        native_request_id: u64,
        text: &str,
    ) -> Result<QueuedTurnReceipt, CodexAdapterUnavailable> {
        if thread_id.is_empty() || attempt_id.is_empty() || native_request_id < 3 {
            return Err(CodexAdapterUnavailable::Protocol(
                "queued turn identity is incomplete".into(),
            ));
        }
        let mut session = self.initialize_bound_session()?;
        let result = (|| {
            let resumed = session.request(
                2,
                "thread/resume",
                serde_json::json!({ "threadId": thread_id }),
                self.timeout,
            )?;
            if resumed
                .pointer("/thread/id")
                .and_then(serde_json::Value::as_str)
                != Some(thread_id)
            {
                return Err(CodexAdapterUnavailable::Protocol(
                    "thread/resume returned another thread".into(),
                ));
            }
            let accepted = session.request(
                native_request_id,
                "turn/start",
                serde_json::json!({
                    "threadId": thread_id,
                    "input": [{
                        "type": "text",
                        "text": text,
                        "text_elements": []
                    }],
                    "turnTrigger": format!("flow-nexus:{attempt_id}")
                }),
                self.timeout,
            )?;
            let turn_id = accepted
                .pointer("/turn/id")
                .and_then(serde_json::Value::as_str)
                .filter(|turn| !turn.is_empty())
                .ok_or_else(|| {
                    CodexAdapterUnavailable::Protocol("turn/start returned no turn id".into())
                })?
                .to_owned();
            Ok(QueuedTurnReceipt {
                native_request_id,
                thread_id: thread_id.to_owned(),
                turn_id,
                native_receipt: accepted.to_string(),
            })
        })();
        session.stop_proxy();
        result
    }
}

/// The thread's newest turn, read on one connection with `thread/turns/list`,
/// and interrupted with `turn/interrupt` while it is in progress: the
/// app-server answers the interrupt once the turn has stopped. A thread
/// with no turn, or whose newest turn has ended, rests.
impl crate::generated::overriding::InterruptsCodexThreads for CodexAdapter {
    fn interrupt_thread(
        &self,
        thread: crate::generated::overriding::CodexThread,
    ) -> Result<crate::generated::overriding::TurnInterruption, CodexAdapterUnavailable> {
        use crate::codex_turns::ReadsTurnReport;
        use crate::generated::overriding::TurnInterruption;
        use crate::generated::turn_ledger::CodexTurnStatus;
        let mut session = self.initialize_bound_session()?;
        let result = (|| {
            let listed = session.request(
                2,
                "thread/turns/list",
                serde_json::json!({
                    "threadId": thread.0,
                    "limit": 1,
                    "sortDirection": "desc",
                    "itemsView": "notLoaded"
                }),
                self.timeout,
            )?;
            let newest = listed
                .get("data")
                .and_then(serde_json::Value::as_array)
                .ok_or_else(|| {
                    CodexAdapterUnavailable::Protocol("thread/turns/list has no data".into())
                })?
                .first()
                .map(|turn| {
                    turn.turn_report().ok_or_else(|| {
                        CodexAdapterUnavailable::Protocol(
                            "a listed turn has no id or status".into(),
                        )
                    })
                })
                .transpose()?;
            match newest {
                Some(report) if report.codex_turn_status == CodexTurnStatus::InProgress => {
                    session.request(
                        3,
                        "turn/interrupt",
                        serde_json::json!({
                            "threadId": thread.0,
                            "turnId": report.codex_turn_id.0
                        }),
                        self.timeout,
                    )?;
                    Ok(TurnInterruption::Interrupted)
                }
                Some(_) | None => Ok(TurnInterruption::Rested),
            }
        })();
        session.stop_proxy();
        result
    }
}

/// The server's loaded threads form a forest via parentThreadId. A child can
/// be active after its parent's turn has ended.
trait ReadsFamilyStanding {
    fn standing_for(
        &self,
        id: &str,
    ) -> Result<crate::generated::memory::SeatStanding, CodexAdapterUnavailable>;
}

impl ReadsFamilyStanding for std::collections::BTreeMap<String, (Option<String>, String)> {
    fn standing_for(
        &self,
        id: &str,
    ) -> Result<crate::generated::memory::SeatStanding, CodexAdapterUnavailable> {
        use crate::generated::memory::{SeatActivity, SeatStanding};
        let mut pending = vec![id];
        let mut visited = std::collections::BTreeSet::new();
        let mut unknown = false;
        while let Some(member) = pending.pop() {
            if !visited.insert(member) {
                return Err(CodexAdapterUnavailable::Protocol(
                    "cycle in thread family".into(),
                ));
            }
            match self.get(member).map(|(_, status)| status.as_str()) {
                Some("active") => return Ok(SeatStanding::Alive(SeatActivity::Working)),
                Some("idle") => {}
                Some("notLoaded") if member == id => return Ok(SeatStanding::Ended),
                Some("notLoaded") => {}
                _ => unknown = true,
            }
            pending.extend(
                self.iter()
                    .filter(|(_, (parent, _))| parent.as_deref() == Some(member))
                    .map(|(id, _)| id.as_str()),
            );
        }
        if unknown {
            Err(CodexAdapterUnavailable::Protocol(
                "thread status unavailable".into(),
            ))
        } else {
            Ok(SeatStanding::Alive(SeatActivity::Resting))
        }
    }
}

pub(crate) trait ReadsThreadStanding {
    fn thread_standing(
        &self,
        id: &str,
    ) -> Result<crate::generated::memory::SeatStanding, CodexAdapterUnavailable>;
}
impl ReadsThreadStanding for CodexAdapter {
    fn thread_standing(
        &self,
        id: &str,
    ) -> Result<crate::generated::memory::SeatStanding, CodexAdapterUnavailable> {
        use crate::generated::memory::SeatStanding;
        let mut session = self.initialize_bound_session()?;
        let result = (|| {
            // Only live server membership counts. A saved thread may have
            // history on disk even after it was closed on the server.
            let mut cursor: Option<String> = None;
            let mut seen = std::collections::BTreeSet::new();
            let mut ids = std::collections::BTreeSet::new();
            loop {
                let page = session.request(
                    2,
                    "thread/loaded/list",
                    serde_json::json!({"cursor":cursor}),
                    self.timeout,
                )?;
                let entries = page["data"].as_array().ok_or_else(|| {
                    CodexAdapterUnavailable::Protocol("invalid loaded thread list".into())
                })?;
                for entry in entries {
                    ids.insert(
                        entry
                            .as_str()
                            .ok_or_else(|| {
                                CodexAdapterUnavailable::Protocol("invalid loaded thread id".into())
                            })?
                            .to_owned(),
                    );
                }
                match page.get("nextCursor") {
                    Some(serde_json::Value::Null) => break,
                    Some(serde_json::Value::String(next)) if seen.insert(next.clone()) => {
                        cursor = Some(next.clone());
                    }
                    _ => {
                        return Err(CodexAdapterUnavailable::Protocol(
                            "invalid loaded thread cursor".into(),
                        ));
                    }
                }
            }
            if !ids.contains(id) {
                return Ok(SeatStanding::Ended);
            }
            let mut family = std::collections::BTreeMap::new();
            for (index, loaded) in ids.iter().enumerate() {
                let reply = session.request(
                    3 + index as u64,
                    "thread/read",
                    serde_json::json!({"threadId":loaded,"includeTurns":false}),
                    self.timeout,
                )?;
                let record = &reply["thread"];
                if record["id"].as_str() != Some(loaded) {
                    return Err(CodexAdapterUnavailable::Protocol(
                        "thread/read returned another thread".into(),
                    ));
                }
                let parent = match &record["parentThreadId"] {
                    serde_json::Value::Null => None,
                    serde_json::Value::String(parent) => Some(parent.to_owned()),
                    _ => {
                        return Err(CodexAdapterUnavailable::Protocol(
                            "invalid thread parent".into(),
                        ));
                    }
                };
                family.insert(
                    loaded.clone(),
                    (
                        parent,
                        record["status"]["type"]
                            .as_str()
                            .unwrap_or_default()
                            .to_owned(),
                    ),
                );
            }
            family.standing_for(id)
        })();
        session.stop_proxy();
        result
    }
}

impl ReadsCodexTurnHistory for CodexAdapter {
    fn newest_turn(&self, thread_id: &str) -> Result<Option<String>, CodexAdapterUnavailable> {
        let mut session = self.initialize_bound_session()?;
        let result = session
            .request(
                2,
                "thread/turns/list",
                serde_json::json!({
                    "threadId": thread_id,
                    "limit": 1,
                    "sortDirection": "desc",
                    "itemsView": "notLoaded"
                }),
                self.timeout,
            )
            .and_then(|listed| {
                let turns = listed
                    .get("data")
                    .and_then(serde_json::Value::as_array)
                    .ok_or_else(|| {
                        CodexAdapterUnavailable::Protocol("thread/turns/list has no data".into())
                    })?;
                match turns.first() {
                    None => Ok(None),
                    Some(turn) => turn
                        .get("id")
                        .and_then(serde_json::Value::as_str)
                        .filter(|turn| !turn.is_empty())
                        .map(|turn| Some(turn.to_owned()))
                        .ok_or_else(|| {
                            CodexAdapterUnavailable::Protocol("a listed turn has no id".into())
                        }),
                }
            });
        session.stop_proxy();
        result
    }
}

impl SubscribesCodexUserItems for CodexAdapter {
    fn subscribe_user_items(
        &self,
        thread_id: &str,
        configuration: &CodexThreadConfiguration,
    ) -> Result<CodexUserItemSubscription, CodexAdapterUnavailable> {
        let mut session = self.initialize_bound_session()?;
        let resumed = match session.request(
            2,
            "thread/resume",
            configuration.configuring(serde_json::json!({
                "threadId": thread_id,
                "excludeTurns": true
            })),
            self.timeout,
        ) {
            Ok(resumed) => resumed,
            Err(error) => {
                session.stop_proxy();
                return Err(error);
            }
        };
        if resumed
            .pointer("/thread/id")
            .and_then(serde_json::Value::as_str)
            != Some(thread_id)
        {
            session.stop_proxy();
            return Err(CodexAdapterUnavailable::Protocol(
                "thread/resume returned another thread".into(),
            ));
        }
        Ok(CodexUserItemSubscription {
            session,
            thread_id: thread_id.to_owned(),
            timeout: self.timeout,
        })
    }
}

/// Reads an app-server refusal of a `thread/start` that declared the send
/// tool: the refusal codex 0.161.0-alpha.2 gives a connection without the
/// experimental API (JSON-RPC -32600, "thread/start.dynamicTools requires
/// experimentalApi capability") is the gate the probe looks for; any
/// refusal naming the dynamic tools is the tool unsupported.
trait SendToolRefusal {
    const GATE_CODE: i64 = -32600;
    const GATE_MESSAGE: &str = "thread/start.dynamicTools requires experimentalApi capability";
    /// Whether a refusal's detail is the experimental-API gate on the tool.
    fn is_tool_gate(detail: &str) -> bool;
    /// Only the exact pre-dispatch protocol refusals of thread/start.
    fn proves_no_thread(&self) -> bool;
    /// A refusal naming the dynamic tools, as `SendToolUnsupported`.
    fn named(error: CodexAdapterUnavailable) -> CodexAdapterUnavailable;
}

impl SendToolRefusal for CodexAdapterUnavailable {
    fn is_tool_gate(detail: &str) -> bool {
        serde_json::from_str::<serde_json::Value>(detail).is_ok_and(|error| {
            error.as_object().is_some_and(|fields| fields.len() == 2)
                && error.get("code").and_then(serde_json::Value::as_i64) == Some(Self::GATE_CODE)
                && error.get("message").and_then(serde_json::Value::as_str)
                    == Some(Self::GATE_MESSAGE)
        })
    }

    fn proves_no_thread(&self) -> bool {
        let Self::Refused { method, detail } = self else {
            return false;
        };
        // The app-server can map UnsupportedOperation to -32601 even
        // after calling create_thread. It is not a pre-dispatch witness.
        method == "thread/start" && Self::is_tool_gate(detail)
    }

    fn named(error: CodexAdapterUnavailable) -> CodexAdapterUnavailable {
        match error {
            CodexAdapterUnavailable::Refused { method, detail }
                if detail.contains("dynamicTools") =>
            {
                CodexAdapterUnavailable::SendToolUnsupported(format!("{method}: {detail}"))
            }
            error => error,
        }
    }
}

impl ProbesSendTool for CodexAdapter {
    fn probe_send_tool(&self) -> Result<(), CodexAdapterUnavailable> {
        self.probe_send_tool_with_progress(&mut ThreadOpenProgress::NoThread)
    }
}

trait ProbesSendToolWithProgress {
    fn probe_send_tool_with_progress(
        &self,
        progress: &mut ThreadOpenProgress,
    ) -> Result<(), CodexAdapterUnavailable>;
}

impl ProbesSendToolWithProgress for CodexAdapter {
    fn probe_send_tool_with_progress(
        &self,
        progress: &mut ThreadOpenProgress,
    ) -> Result<(), CodexAdapterUnavailable> {
        let mut session = self.initialize_bound_session()?;
        // Even the probe uses thread/start. A lost probe reply cannot
        // attest that it made no native thread.
        *progress = ThreadOpenProgress::MayHaveOpened;
        let probed = session.request(
            2,
            "thread/start",
            serde_json::json!({
                "cwd": self.workspace_root,
                "ephemeral": true,
                "dynamicTools": [SendTool::tool_spec()]
            }),
            self.timeout,
        );
        // An app-server that started the probe's thread is archived of it at
        // once, on the same connection, before the refusal.
        let archived = match &probed {
            Ok(started) => started
                .pointer("/thread/id")
                .and_then(serde_json::Value::as_str)
                .map(|thread| {
                    session
                        .request(
                            3,
                            "thread/archive",
                            serde_json::json!({ "threadId": thread }),
                            self.timeout,
                        )
                        .is_ok()
                }),
            Err(_) => None,
        };
        session.stop_proxy();
        if probed
            .as_ref()
            .err()
            .is_some_and(CodexAdapterUnavailable::proves_no_thread)
        {
            *progress = ThreadOpenProgress::NoThread;
        }
        match probed {
            Err(error) if error.proves_no_thread() => Ok(()),
            Err(CodexAdapterUnavailable::Refused { method, detail }) => Err(
                CodexAdapterUnavailable::SendToolUnsupported(format!("{method}: {detail}")),
            ),
            Ok(_) => Err(CodexAdapterUnavailable::SendToolUnsupported(format!(
                "thread/start accepted dynamic tools without the experimental API; its thread {}",
                match archived {
                    Some(true) => "was archived",
                    Some(false) => "was not archived",
                    None => "named no id",
                }
            ))),
            Err(error) => Err(error),
        }
    }
}

impl NamesBoundCodexThread for CodexAdapter {
    fn name_bound_thread(
        &self,
        native_session_id: &str,
        title: &NativeTitle,
    ) -> Result<(), CodexAdapterUnavailable> {
        let name = title.text().to_owned();
        let mut session = self.initialize_bound_session()?;
        let result = (|| {
            session.request(
                2,
                "thread/name/set",
                serde_json::json!({ "threadId": native_session_id, "name": name }),
                self.timeout,
            )?;
            let read = session.request(
                3,
                "thread/read",
                serde_json::json!({ "threadId": native_session_id, "includeTurns": false }),
                self.timeout,
            )?;
            Self::read_back_name(native_session_id, &name, &read)
        })();
        session.stop_proxy();
        result
    }
}

/// What reaches a send-tool responder: an event of one of its connections,
/// named by the connection's generation, the order to stop, for a launch's
/// responder alone the end of the launch's work it serves beside, or the
/// app-server's socket appearing at its name, named by the generation of
/// the attempt whose watch saw it.
pub(crate) enum ResponderSignal {
    Proxy(u64, ProxyEvent),
    Stop,
    WorkEnded,
    SocketAppeared(u64),
}

/// Why a responder's connection ended, or its wait.
pub(crate) enum SubscriptionEnd {
    /// The responder was told to stop.
    Stopped,
    Failed(CodexAdapterUnavailable),
    /// The launch work served beside the connection ended; the connection
    /// itself stays open.
    WorkEnded,
}

/// One connection subscribed to one thread: initialized with the
/// experimental API once the app-server was shown to gate the send tool on
/// it, then `thread/resume`d, which subscribes it to the thread's server
/// requests, a call left pending replayed to it. It starts no turn and
/// carries no model content. `early` holds the server requests and
/// notifications that arrived while a request of its own was answered.
/// `thread` is the one thread it is subscribed to, once known; `resumed`
/// is the app-server's `thread/resume` answer with the thread's newest
/// turn, the cut its turn ledger is established by.
pub(crate) struct ThreadSubscription {
    pub(crate) proxy: ProxyChild,
    pub(crate) generation: u64,
    pub(crate) early: Vec<serde_json::Value>,
    pub(crate) thread: Option<String>,
    pub(crate) resumed: Option<serde_json::Value>,
    timeout: Duration,
}

pub(crate) trait SubscribesThread {
    /// A connection initialized with the experimental API, its events sent
    /// to `signals` under `generation`, subscribed to no thread yet. Each
    /// message is shown to `notes` on the connection's reader as it is
    /// read, before it is queued.
    fn connect_experimental(
        &self,
        generation: u64,
        signals: &mpsc::Sender<ResponderSignal>,
        inbox: &Receiver<ResponderSignal>,
        notes: &Arc<dyn NotesAppServerMessage>,
    ) -> Result<ThreadSubscription, SubscriptionEnd>;
    /// Resumes `thread` on a new connection with `configuration`, the
    /// thread's as its launch recorded it.
    fn subscribe_thread(
        &self,
        thread: &str,
        configuration: &CodexThreadConfiguration,
        generation: u64,
        signals: &mpsc::Sender<ResponderSignal>,
        inbox: &Receiver<ResponderSignal>,
        notes: &Arc<dyn NotesAppServerMessage>,
    ) -> Result<ThreadSubscription, SubscriptionEnd>;
}

/// An initialized app-server connection that never enrolls a thread and
/// never answers a request. Its only domain output is a status cue.
pub(crate) struct CodexStatusConnection {
    connection: ThreadSubscription,
    early: std::collections::VecDeque<serde_json::Value>,
}

pub(crate) trait OpensCodexStatusConnection {
    fn open_status_connection(
        &self,
        generation: u64,
        signals: &mpsc::Sender<ResponderSignal>,
        inbox: &Receiver<ResponderSignal>,
    ) -> Result<CodexStatusConnection, SubscriptionEnd>;
}

impl OpensCodexStatusConnection for CodexAdapter {
    fn open_status_connection(
        &self,
        generation: u64,
        signals: &mpsc::Sender<ResponderSignal>,
        inbox: &Receiver<ResponderSignal>,
    ) -> Result<CodexStatusConnection, SubscriptionEnd> {
        let notes: Arc<dyn NotesAppServerMessage> = Arc::new(crate::submission::NothingNoted);
        let mut connection = self.connect_experimental(generation, signals, inbox, &notes)?;
        let early = std::mem::take(&mut connection.early).into();
        Ok(CodexStatusConnection { connection, early })
    }
}

pub(crate) trait ReceivesCodexStatusCues {
    fn next_status_cue(
        &mut self,
        inbox: &Receiver<ResponderSignal>,
    ) -> Result<String, SubscriptionEnd>;
}

impl ReceivesCodexStatusCues for CodexStatusConnection {
    fn next_status_cue(
        &mut self,
        inbox: &Receiver<ResponderSignal>,
    ) -> Result<String, SubscriptionEnd> {
        loop {
            let message = if let Some(message) = self.early.pop_front() {
                message
            } else {
                match self.connection.next_event(inbox, None)? {
                    ProxyEvent::Reply(Ok(message)) => message,
                    ProxyEvent::Reply(Err(error)) => return Err(SubscriptionEnd::Failed(error)),
                    ProxyEvent::Upgraded | ProxyEvent::Ping(_) => continue,
                }
            };
            // The cue never proves standing on its own. A server request,
            // another notification, or a reply neither names a cue nor gets
            // an answer from this connection.
            if message.get("id").is_none()
                && message["method"].as_str() == Some("thread/status/changed")
                && message["params"]["status"]["type"].as_str().is_some()
                && let Some(thread) = message["params"]["threadId"].as_str()
                && !thread.is_empty()
            {
                return Ok(thread.to_owned());
            }
        }
    }
}

impl Drop for CodexStatusConnection {
    fn drop(&mut self) {
        self.connection.close();
    }
}

pub(crate) trait ExchangesOnSubscription {
    /// The next event of this connection; a ping is answered and skipped,
    /// another generation's event dropped. `deadline` bounds the wait.
    fn next_event(
        &mut self,
        inbox: &Receiver<ResponderSignal>,
        deadline: Option<Instant>,
    ) -> Result<ProxyEvent, SubscriptionEnd>;
    /// One request and its answer; a server request or a notification met
    /// meanwhile is kept in `early`, in the order it came.
    fn exchange(
        &mut self,
        inbox: &Receiver<ResponderSignal>,
        id: u64,
        method: &str,
        params: serde_json::Value,
    ) -> Result<serde_json::Value, SubscriptionEnd>;
    /// Answers one server request.
    fn answer(
        &mut self,
        id: serde_json::Value,
        result: serde_json::Value,
    ) -> Result<(), CodexAdapterUnavailable>;
    fn close(&mut self);
}

impl ExchangesOnSubscription for ThreadSubscription {
    fn next_event(
        &mut self,
        inbox: &Receiver<ResponderSignal>,
        deadline: Option<Instant>,
    ) -> Result<ProxyEvent, SubscriptionEnd> {
        loop {
            let signal = match deadline {
                None => inbox.recv().map_err(|_| SubscriptionEnd::Stopped)?,
                Some(deadline) => {
                    // A deadline already passed still takes what has
                    // arrived, and waits for nothing more.
                    let remaining = deadline.saturating_duration_since(Instant::now());
                    match inbox.recv_timeout(remaining) {
                        Ok(signal) => signal,
                        Err(mpsc::RecvTimeoutError::Timeout) => {
                            return Err(SubscriptionEnd::Failed(CodexAdapterUnavailable::TimedOut));
                        }
                        Err(mpsc::RecvTimeoutError::Disconnected) => {
                            return Err(SubscriptionEnd::Stopped);
                        }
                    }
                }
            };
            match signal {
                ResponderSignal::Stop => return Err(SubscriptionEnd::Stopped),
                ResponderSignal::WorkEnded => return Err(SubscriptionEnd::WorkEnded),
                // A connection that is open needs no cue to connect.
                ResponderSignal::SocketAppeared(_) => {}
                ResponderSignal::Proxy(generation, _) if generation != self.generation => {}
                ResponderSignal::Proxy(_, ProxyEvent::Ping(payload)) => self
                    .proxy
                    .input
                    .write_frame(0x8a, &payload)
                    .map_err(SubscriptionEnd::Failed)?,
                ResponderSignal::Proxy(_, event) => return Ok(event),
            }
        }
    }

    fn exchange(
        &mut self,
        inbox: &Receiver<ResponderSignal>,
        id: u64,
        method: &str,
        params: serde_json::Value,
    ) -> Result<serde_json::Value, SubscriptionEnd> {
        self.proxy
            .input
            .write_json(serde_json::json!({ "id": id, "method": method, "params": params }))
            .map_err(SubscriptionEnd::Failed)?;
        let deadline = Instant::now() + self.timeout;
        loop {
            let message = match self.next_event(inbox, Some(deadline))? {
                ProxyEvent::Reply(Ok(message)) => message,
                ProxyEvent::Reply(Err(error)) => return Err(SubscriptionEnd::Failed(error)),
                ProxyEvent::Upgraded | ProxyEvent::Ping(_) => continue,
            };
            if message.is_server_message() {
                self.early.push(message);
                continue;
            }
            if message.get("id").and_then(serde_json::Value::as_u64) != Some(id) {
                continue;
            }
            return message
                .read_correlated_reply(method)
                .map_err(SubscriptionEnd::Failed);
        }
    }

    fn answer(
        &mut self,
        id: serde_json::Value,
        result: serde_json::Value,
    ) -> Result<(), CodexAdapterUnavailable> {
        self.proxy
            .input
            .write_json(serde_json::json!({ "id": id, "result": result }))
    }

    fn close(&mut self) {
        let _ = self.proxy.child.kill();
        let _ = self.proxy.child.wait();
    }
}

impl SubscribesThread for CodexAdapter {
    fn connect_experimental(
        &self,
        generation: u64,
        signals: &mpsc::Sender<ResponderSignal>,
        inbox: &Receiver<ResponderSignal>,
        notes: &Arc<dyn NotesAppServerMessage>,
    ) -> Result<ThreadSubscription, SubscriptionEnd> {
        let sink = signals.clone();
        let notes = Arc::clone(notes);
        let proxy = self
            .spawn_proxy(move |event| {
                if let ProxyEvent::Reply(Ok(message)) = &event {
                    notes.noted(message);
                }
                sink.send(ResponderSignal::Proxy(generation, event)).is_ok()
            })
            .map_err(SubscriptionEnd::Failed)?;
        let mut subscription = ThreadSubscription {
            proxy,
            generation,
            early: Vec::new(),
            thread: None,
            resumed: None,
            timeout: self.timeout,
        };
        let connected = (|| {
            match subscription.next_event(inbox, Some(Instant::now() + self.timeout))? {
                ProxyEvent::Upgraded => {}
                ProxyEvent::Reply(Err(error)) => return Err(SubscriptionEnd::Failed(error)),
                ProxyEvent::Reply(Ok(_)) | ProxyEvent::Ping(_) => {
                    return Err(SubscriptionEnd::Failed(CodexAdapterUnavailable::Protocol(
                        "proxy sent a WebSocket message before completing its upgrade".into(),
                    )));
                }
            }
            subscription.exchange(
                inbox,
                1,
                "initialize",
                serde_json::json!({
                    "clientInfo": { "name": "flow-nexus", "version": env!("CARGO_PKG_VERSION") },
                    "capabilities": { "experimentalApi": true }
                }),
            )?;
            subscription
                .proxy
                .input
                .write_json(serde_json::json!({ "method": "initialized", "params": null }))
                .map_err(SubscriptionEnd::Failed)
        })();
        match connected {
            Ok(()) => Ok(subscription),
            Err(end) => {
                subscription.close();
                Err(end)
            }
        }
    }

    fn subscribe_thread(
        &self,
        thread: &str,
        configuration: &CodexThreadConfiguration,
        generation: u64,
        signals: &mpsc::Sender<ResponderSignal>,
        inbox: &Receiver<ResponderSignal>,
        notes: &Arc<dyn NotesAppServerMessage>,
    ) -> Result<ThreadSubscription, SubscriptionEnd> {
        self.probe_send_tool().map_err(SubscriptionEnd::Failed)?;
        let mut subscription = self.connect_experimental(generation, signals, inbox, notes)?;
        // The answer is the thread as its listener holds it when it
        // subscribes this connection, with its newest turn whole: the cut.
        match subscription.exchange(
            inbox,
            2,
            "thread/resume",
            configuration.configuring(serde_json::json!({
                "threadId": thread,
                "excludeTurns": true,
                "initialTurnsPage": { "limit": 1, "sortDirection": "desc", "itemsView": "full" }
            })),
        ) {
            Ok(resumed) => {
                subscription.thread = Some(thread.to_owned());
                subscription.resumed = Some(resumed);
                Ok(subscription)
            }
            Err(end) => {
                subscription.close();
                Err(end)
            }
        }
    }
}

/// Accounts for a thread Flow opened for a launch that ends refused: what
/// its first turn had come to, read once (a thread whose harness start was
/// refused has none), and its archiving through the app-server. The account is given whatever the app-server answers.
pub trait AccountsOpenedThread {
    fn account_opened_thread(&self, thread: &str) -> signal_flow::OpenedThread;
}

impl AccountsOpenedThread for CodexAdapter {
    fn account_opened_thread(&self, thread: &str) -> signal_flow::OpenedThread {
        let unread = signal_flow::OpenedThread {
            native_session_id: signal_flow::NativeSessionId(thread.to_owned()),
            first_turn: signal_flow::FirstTurn::Unread,
            thread_archive: signal_flow::ThreadArchive::ArchiveRefused,
        };
        let Ok(mut session) = self.initialize_bound_session() else {
            return unread;
        };
        let first_turn = session
            .request(
                2,
                "thread/turns/list",
                serde_json::json!({ "threadId": thread, "limit": 1, "sortDirection": "asc" }),
                self.timeout,
            )
            .ok()
            .and_then(|turns| {
                turns
                    .pointer("/data/0/status")
                    .and_then(serde_json::Value::as_str)
                    .map(|status| match status {
                        "completed" => signal_flow::FirstTurn::Answered,
                        "inProgress" => signal_flow::FirstTurn::InProgress,
                        _ => signal_flow::FirstTurn::Unanswered,
                    })
            })
            .unwrap_or(signal_flow::FirstTurn::Unread);
        let thread_archive = match session.request(
            3,
            "thread/archive",
            serde_json::json!({ "threadId": thread }),
            self.timeout,
        ) {
            Ok(_) => signal_flow::ThreadArchive::Archived,
            Err(_) => signal_flow::ThreadArchive::ArchiveRefused,
        };
        session.stop_proxy();
        signal_flow::OpenedThread {
            first_turn,
            thread_archive,
            ..unread
        }
    }
}

/// Archives a thread through the app-server by its id: the thread of a
/// superseded flow, which no flow runs any more.
pub trait ArchivesThread {
    fn archive_thread(&self, thread: &str) -> Result<(), CodexAdapterUnavailable>;
}

impl ArchivesThread for CodexAdapter {
    fn archive_thread(&self, thread: &str) -> Result<(), CodexAdapterUnavailable> {
        let mut session = self.initialize_bound_session()?;
        let archived = session.request(
            2,
            "thread/archive",
            serde_json::json!({ "threadId": thread }),
            self.timeout,
        );
        session.stop_proxy();
        archived.map(|_| ())
    }
}

/// Removes a thread that was archived and never ran a turn: Flow opened it
/// for a launch that was refused or abandoned before its first prompt, so it
/// holds nothing and its archived row is only clutter on the app-server. The
/// app-server's `thread/delete` takes the thread id and answers empty.
pub trait DeletesUnrunThread {
    fn delete_unrun_thread(&self, thread: &str) -> Result<(), CodexAdapterUnavailable>;
}

impl DeletesUnrunThread for CodexAdapter {
    fn delete_unrun_thread(&self, thread: &str) -> Result<(), CodexAdapterUnavailable> {
        let mut session = self.initialize_bound_session()?;
        let deleted = session.request(
            2,
            "thread/delete",
            serde_json::json!({ "threadId": thread }),
            self.timeout,
        );
        session.stop_proxy();
        deleted.map(|_| ())
    }
}

impl ConsumesResetCredit for CodexAdapter {
    fn consume_reset_credit(
        &self,
        request: &meta_signal_flow::ResetRequest,
    ) -> Result<meta_signal_flow::ResetOutcome, CodexAdapterUnavailable> {
        let mut session = self.open_proxy()?;
        let result = (|| {
            session.request(
                1,
                "initialize",
                serde_json::json!({
                    "clientInfo": { "name": "flow-nexus", "version": env!("CARGO_PKG_VERSION") }
                }),
                self.timeout,
            )?;
            session.notify("initialized", serde_json::Value::Null)?;
            let credit_id = match &request.credit_selection {
                meta_signal_flow::CreditSelection::Next => serde_json::Value::Null,
                meta_signal_flow::CreditSelection::Specific(value) => {
                    serde_json::Value::String(value.clone().0)
                }
            };
            let response = session.request(
                2,
                "account/rateLimitResetCredit/consume",
                serde_json::json!({
                    "idempotencyKey": request.idempotency_key.0,
                    "creditId": credit_id,
                }),
                self.timeout,
            )?;
            match response.get("outcome").and_then(serde_json::Value::as_str) {
                Some("reset") => Ok(meta_signal_flow::ResetOutcome::Reset),
                Some("nothingToReset") => Ok(meta_signal_flow::ResetOutcome::NothingToReset),
                Some("noCredit") => Ok(meta_signal_flow::ResetOutcome::NoCredit),
                Some("alreadyRedeemed") => Ok(meta_signal_flow::ResetOutcome::AlreadyRedeemed),
                _ => Err(CodexAdapterUnavailable::Protocol(
                    "reset-credit response has an unknown outcome".into(),
                )),
            }
        })();
        session.stop_proxy();
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixture_executable::{FixtureExecutable, InstallsScript};
    use std::sync::Mutex;

    static FAKE_PROXY_LOCK: Mutex<()> = Mutex::new(());

    struct FakeProxy;

    trait BuildsFakeProxy {
        fn websocket_frame(&self, json: &str) -> String;
        fn executable(&self, frames: &[String]) -> String;
    }

    impl BuildsFakeProxy for FakeProxy {
        fn websocket_frame(&self, json: &str) -> String {
            let mut bytes = vec![0x81];
            match u8::try_from(json.len()) {
                Ok(short) if short < 126 => bytes.push(short),
                _ => {
                    bytes.push(126);
                    bytes.extend_from_slice(&(json.len() as u16).to_be_bytes());
                }
            }
            bytes.extend_from_slice(json.as_bytes());
            bytes.iter().map(|byte| format!("\\{:03o}", byte)).collect()
        }

        fn executable(&self, frames: &[String]) -> String {
            format!(
                "#!/bin/sh\nwhile IFS= read -r line; do line=$(printf '%s' \"$line\" | tr -d '\\r'); [ -z \"$line\" ] && break; done\nprintf '%b' 'HTTP/1.1 101 Switching Protocols\\r\\nUpgrade: websocket\\r\\nConnection: Upgrade\\r\\nSec-WebSocket-Accept: s3pPLMBiTxaQ9kYGzzhZRbK+xOo=\\r\\n\\r\\n'\nprintf '%b' '{}'\nsleep 2\n",
                frames.join("")
            )
        }
    }

    /// A fake app-server that also keeps every frame the client sent, so a
    /// test reads back the requests a launch made, in order.
    struct RecordingFakeProxy;

    trait InstallsRecordingFakeProxy {
        fn install(&self, frames: &[String]) -> (tempfile::TempDir, PathBuf, PathBuf);
        /// A fake app-server whose first connection is the send-tool probe,
        /// answered as codex 0.161.0-alpha.2 answers it; every later
        /// connection answers `frames` and is recorded.
        fn install_probed(&self, frames: &[String]) -> (tempfile::TempDir, PathBuf, PathBuf);
    }

    impl InstallsRecordingFakeProxy for RecordingFakeProxy {
        fn install(&self, frames: &[String]) -> (tempfile::TempDir, PathBuf, PathBuf) {
            let directory = tempfile::tempdir().unwrap();
            let executable = directory.path().join("codex");
            let record = directory.path().join("requests");
            let script = FakeProxy.executable(frames).replacen(
                "\nprintf '%b' 'HTTP/1.1",
                &format!(
                    "\nexec 3<&0\ncat <&3 > '{}' &\nprintf '%b' 'HTTP/1.1",
                    record.display()
                ),
                1,
            );
            FixtureExecutable {
                path: executable.clone(),
            }
            .install(&script);
            (directory, executable, record)
        }

        fn install_probed(&self, frames: &[String]) -> (tempfile::TempDir, PathBuf, PathBuf) {
            let directory = tempfile::tempdir().unwrap();
            let executable = directory.path().join("codex");
            let record = directory.path().join("requests");
            let counter = directory.path().join("connections");
            let probe = [
                FakeProxy.websocket_frame(r#"{"id":1,"result":{}}"#),
                FakeProxy.websocket_frame(
                    r#"{"id":2,"error":{"code":-32600,"message":"thread/start.dynamicTools requires experimentalApi capability"}}"#,
                ),
            ]
            .concat();
            FixtureExecutable {
                path: executable.clone(),
            }
            .install(&format!(
                "#!/bin/sh\nn=$(cat '{counter}' 2>/dev/null || printf 0); n=$((n + 1)); printf '%s' \"$n\" > '{counter}'\nwhile IFS= read -r line; do line=$(printf '%s' \"$line\" | tr -d '\\r'); [ -z \"$line\" ] && break; done\nif [ \"$n\" -gt 1 ]; then exec 3<&0; cat <&3 > '{record}' & fi\nprintf '%b' 'HTTP/1.1 101 Switching Protocols\\r\\nUpgrade: websocket\\r\\nConnection: Upgrade\\r\\nSec-WebSocket-Accept: s3pPLMBiTxaQ9kYGzzhZRbK+xOo=\\r\\n\\r\\n'\nif [ \"$n\" -eq 1 ]; then printf '%b' '{probe}'; else printf '%b' '{frames}'; fi\nsleep 2\n",
                counter = counter.display(),
                record = record.display(),
                frames = frames.join(""),
            ));
            (directory, executable, record)
        }
    }

    /// The JSON messages a recorded client stream holds: each masked client
    /// frame unmasked (RFC 6455 5.3), waiting until `count` have arrived.
    trait ReadsRecordedRequests {
        fn requests(&self, count: usize) -> Vec<serde_json::Value>;
    }

    impl ReadsRecordedRequests for std::path::Path {
        fn requests(&self, count: usize) -> Vec<serde_json::Value> {
            use crate::event_wait::AwaitsDirectory;
            // Read again at each change in the record's directory: each
            // frame the fake proxy records is a write there.
            let deadline = Instant::now() + Duration::from_secs(5);
            let directory = self.parent().expect("the record's directory");
            let mut read = Vec::new();
            directory.until_holds(deadline, &mut || {
                read = self.recorded_requests();
                read.len() >= count
            });
            read
        }
    }

    /// The JSON messages a recorded client stream holds now.
    trait ParsesRecordedRequests {
        fn recorded_requests(&self) -> Vec<serde_json::Value>;
    }

    impl ParsesRecordedRequests for std::path::Path {
        fn recorded_requests(&self) -> Vec<serde_json::Value> {
            {
                let bytes = std::fs::read(self).unwrap_or_default();
                let mut messages = Vec::new();
                let mut at = 0;
                while at + 2 <= bytes.len() {
                    let (length, header) = match bytes[at + 1] & 0x7f {
                        126 if at + 4 <= bytes.len() => (
                            u16::from_be_bytes([bytes[at + 2], bytes[at + 3]]) as usize,
                            4,
                        ),
                        127 if at + 10 <= bytes.len() => (
                            u64::from_be_bytes(bytes[at + 2..at + 10].try_into().unwrap()) as usize,
                            10,
                        ),
                        short if short < 126 => (short as usize, 2),
                        _ => break,
                    };
                    let start = at + header + 4;
                    if start + length > bytes.len() {
                        break;
                    }
                    let mask = &bytes[at + header..start];
                    let payload = bytes[start..start + length]
                        .iter()
                        .enumerate()
                        .map(|(index, byte)| byte ^ mask[index % 4])
                        .collect::<Vec<_>>();
                    messages.push(serde_json::from_slice(&payload).expect("a JSON request"));
                    at = start + length;
                }
                messages
            }
        }
    }

    trait InstallsFakeProxy {
        fn install(&self, frames: &[String]) -> (tempfile::TempDir, PathBuf);
    }

    impl InstallsFakeProxy for FakeProxy {
        fn install(&self, frames: &[String]) -> (tempfile::TempDir, PathBuf) {
            let directory = tempfile::tempdir().unwrap();
            let executable = directory.path().join("codex");
            FixtureExecutable {
                path: executable.clone(),
            }
            .install(&self.executable(frames));
            (directory, executable)
        }
    }

    fn adapter() -> CodexAdapter {
        CodexAdapter {
            executable: PathBuf::from("/fixture/codex-wrapper"),
            socket: "/tmp/fake-codex.sock".into(),
            model: "gpt-5.6".into(),
            timeout: Duration::from_millis(100),
            workspace_root: std::env::current_dir().unwrap(),
            nonces: Arc::new(SampleNonce),
            codex_settings: Vec::new(),
            flow_clients: None,
        }
    }

    /// A fake-proxy adapter. Its replies arrive at once, so the wide
    /// timeout costs nothing and keeps a loaded test machine from turning a
    /// slow `sh` start into a false `TimedOut`.
    fn adapter_at(executable: PathBuf) -> CodexAdapter {
        CodexAdapter {
            executable,
            timeout: Duration::from_secs(5),
            ..adapter()
        }
    }

    #[test]
    fn a_subscribed_user_item_is_an_exact_native_receipt_without_starting_a_turn() {
        let _guard = FAKE_PROXY_LOCK.lock().unwrap();
        let fake = FakeProxy;
        let frames = [
            fake.websocket_frame(r#"{"id":1,"result":{}}"#),
            fake.websocket_frame(r#"{"id":2,"result":{"thread":{"id":"thread-bound"},"initialTurnsPage":{"data":[]}}}"#),
            fake.websocket_frame(r#"{"method":"item/started","params":{"threadId":"thread-bound","turnId":"turn-2","item":{"type":"userMessage","id":"item-new","content":[{"type":"text","text":"new"}]}}}"#),
        ];
        let (_directory, executable) = fake.install(&frames);
        let adapter = adapter_at(executable);
        let subscription = adapter
            .subscribe_user_items("thread-bound", &Default::default())
            .unwrap();
        assert!(subscription.wait_for("new").unwrap());
    }

    fn endpoints() -> CodexEndpoints {
        CodexEndpoints {
            records: vec![
                (
                    meta_signal_flow::CodexEndpointKey::Legacy(flow_ethos::CodexServer::First),
                    CodexEndpoint {
                        client_path: PathBuf::from("/profile/bin/codex"),
                        home: PathBuf::from("/home/test/.codex"),
                        socket: "/home/test/.codex/app-server-control/app-server-control.sock"
                            .into(),
                        transcript_root: PathBuf::from("/home/test/.codex/sessions"),
                        model_names: BTreeSet::from(["gpt-5.6-sol".into()]),
                    },
                ),
                (
                    meta_signal_flow::CodexEndpointKey::Legacy(flow_ethos::CodexServer::Second),
                    CodexEndpoint {
                        client_path: PathBuf::from("/profile/bin/codex-next"),
                        home: PathBuf::from("/home/test/.codex-next"),
                        socket: "/home/test/.codex-next/app-server-control/app-server-control.sock"
                            .into(),
                        transcript_root: PathBuf::from("/home/test/.codex-next/sessions"),
                        model_names: BTreeSet::from([
                            "gpt-6-astra".into(),
                            "gpt-6-sol".into(),
                            "gpt-6-luna".into(),
                        ]),
                    },
                ),
            ],
            timeout: Duration::from_secs(10),
            workspace_root: PathBuf::from("/home/test/primary"),
            nonces: Arc::new(SampleNonce),
        }
    }

    #[test]
    fn exact_models_select_one_immutable_codex_endpoint() {
        let endpoints = endpoints();
        assert_eq!(
            endpoints
                .endpoint_for(&CodexPlacement::ByModel, "gpt-6-sol")
                .unwrap()
                .client_path,
            PathBuf::from("/profile/bin/codex-next")
        );
        assert_eq!(
            endpoints
                .endpoint_for(&CodexPlacement::ByModel, "gpt-5.6-sol")
                .unwrap()
                .client_path,
            PathBuf::from("/profile/bin/codex")
        );
        assert!(
            endpoints
                .endpoint_for(&CodexPlacement::ByModel, "gpt-6-invented")
                .is_err()
        );
    }

    #[test]
    fn a_model_both_servers_list_is_placed_only_by_a_chosen_server() {
        let mut endpoints = endpoints();
        endpoints
            .legacy_mut(CodexServer::First)
            .model_names
            .insert("gpt-6-luna".into());
        // An unpinned thread of that model, as every thread before pins,
        // is refused rather than guessed onto either server.
        assert!(matches!(
            endpoints.endpoint_for(&CodexPlacement::ByModel, "gpt-6-luna"),
            Err(CodexAdapterUnavailable::Unplaced(CodexUnplaced::Unserved(
                CodexServerUnserved::Ambiguous(_)
            )))
        ));
        assert_eq!(
            endpoints.server_for_launch(None, "gpt-6-luna"),
            Err(CodexServerUnserved::Ambiguous("gpt-6-luna".into()))
        );
        assert_eq!(
            endpoints.server_for_launch(
                Some(&CodexEndpointKey::Legacy(CodexServer::First)),
                "gpt-6-luna"
            ),
            Ok(CodexEndpointKey::Legacy(CodexServer::First))
        );
        assert_eq!(
            endpoints.server_for_launch(
                Some(&CodexEndpointKey::Legacy(CodexServer::Second)),
                "gpt-6-luna"
            ),
            Ok(CodexEndpointKey::Legacy(CodexServer::Second))
        );
        assert_eq!(
            crate::generated::starter::DerivesHarness::harness_for(&endpoints, "gpt-6-luna"),
            HarnessKind::Codex
        );
    }

    #[test]
    fn a_chosen_server_must_list_the_model() {
        assert_eq!(
            endpoints().server_for_launch(
                Some(&CodexEndpointKey::Legacy(CodexServer::First)),
                "gpt-6-luna"
            ),
            Err(CodexServerUnserved::Unlisted(
                CodexEndpointKey::Legacy(CodexServer::First),
                "gpt-6-luna".into()
            ))
        );
    }

    fn pinned_to(endpoints: &CodexEndpoints, server: CodexServer) -> CodexPlacement {
        let endpoint = endpoints.legacy(server.clone());
        CodexPlacement::Pinned(PinnedCodexEndpoint {
            server: CodexEndpointKey::Legacy(server),
            client_path: endpoint.client_path.clone(),
            home: endpoint.home.clone(),
            socket: endpoint.socket.clone(),
        })
    }

    #[test]
    fn a_pinned_thread_stays_on_its_server_whatever_the_model_lists_say() {
        let mut endpoints = endpoints();
        let pinned = pinned_to(&endpoints, CodexServer::Second);
        endpoints
            .legacy_mut(CodexServer::Second)
            .model_names
            .clear();
        let endpoint = endpoints.endpoint_for(&pinned, "gpt-6-luna").unwrap();
        assert_eq!(
            endpoint.client_path,
            PathBuf::from("/profile/bin/codex-next")
        );
    }

    /// The slot a thread was pinned to now names another app-server: the
    /// thread is refused, never carried to the new one.
    #[test]
    fn a_pinned_thread_is_refused_when_its_slot_names_another_endpoint() {
        let moves: [fn(&mut CodexEndpoint); 2] = [
            |endpoint: &mut CodexEndpoint| endpoint.socket = "/run/other-codex.sock".into(),
            |endpoint: &mut CodexEndpoint| endpoint.home = PathBuf::from("/other/codex-home"),
        ];
        for moved in moves {
            let mut endpoints = endpoints();
            let pinned = pinned_to(&endpoints, CodexServer::Second);
            moved(endpoints.legacy_mut(CodexServer::Second));
            assert!(matches!(
                endpoints.endpoint_for(&pinned, "gpt-6-luna"),
                Err(CodexAdapterUnavailable::Unplaced(CodexUnplaced::Moved(
                    CodexEndpointKey::Legacy(CodexServer::Second)
                )))
            ));
            assert!(matches!(
                endpoints.adapter_for(&pinned, "gpt-6-luna"),
                Err(CodexAdapterUnavailable::Unplaced(CodexUnplaced::Moved(
                    CodexEndpointKey::Legacy(CodexServer::Second)
                )))
            ));
        }
    }

    /// A new wrapper store path for the same app-server moves no thread, and
    /// the adapter runs the configured client, not the pinned one.
    #[test]
    fn a_pin_differing_only_in_client_path_holds() {
        let mut endpoints = endpoints();
        let pinned = pinned_to(&endpoints, CodexServer::Second);
        endpoints.legacy_mut(CodexServer::Second).client_path =
            PathBuf::from("/profile/bin/other-codex");
        let CodexPlacement::Pinned(pin) = &pinned else {
            unreachable!()
        };
        assert!(pin.holds(endpoints.legacy(CodexServer::Second)));
        assert_eq!(
            endpoints
                .endpoint_for(&pinned, "gpt-6-luna")
                .unwrap()
                .client_path,
            PathBuf::from("/profile/bin/other-codex")
        );
        assert_eq!(
            endpoints
                .adapter_for(&pinned, "gpt-6-luna")
                .unwrap()
                .executable,
            PathBuf::from("/profile/bin/other-codex")
        );
        let mut elsewhere = endpoints.legacy(CodexServer::Second).clone();
        elsewhere.socket = "/run/other-codex.sock".into();
        assert!(!pin.holds(&elsewhere));
        let mut elsewhere = endpoints.legacy(CodexServer::Second).clone();
        elsewhere.home = PathBuf::from("/other/codex-home");
        assert!(!pin.holds(&elsewhere));
    }

    #[test]
    fn adapter_uses_the_configured_wrapper_without_path_resolution() {
        let adapter = endpoints()
            .adapter_for(&CodexPlacement::ByModel, "gpt-6-astra")
            .unwrap();
        assert_eq!(adapter.executable, PathBuf::from("/profile/bin/codex-next"));
        assert!(matches!(
            adapter.open_proxy(),
            Err(CodexAdapterUnavailable::Proxy(_))
        ));
    }

    fn malformed_bound_launch() -> (ComposedLaunch, PromptDeliveryIntent) {
        let pane = signal_flow::HerdrPaneBinding {
            launch_request_id: signal_flow::LaunchRequestId("launch-malformed".into()),
            herdr_session_name: signal_flow::HerdrSessionName("session".into()),
            herdr_agent_name: signal_flow::HerdrAgentName("codex-agent".into()),
            herdr_workspace_id: signal_flow::HerdrWorkspaceId("workspace".into()),
            herdr_pane_id: signal_flow::HerdrPaneId("pane".into()),
            herdr_terminal_id: signal_flow::HerdrTerminalId("terminal".into()),
        };
        let prompt_sha256 = "230d8358dc8e8890b4c58deeb62912ee2f20357ae92a5cc861b98e68fe31acb5";
        let launch = ComposedLaunch {
            harness_kind: HarnessKind::Codex,
            launch_profile: signal_flow::LaunchProfile {
                launch_request_id: signal_flow::LaunchRequestId("launch-malformed".into()),
                system_modules: signal_flow::SystemModules(vec![
                    signal_flow::ModuleIdentity("spirit:core:0".into()),
                    signal_flow::ModuleIdentity("intent:flow:0".into()),
                ]),
                prompt_modules: signal_flow::PromptModules(vec![]),
                faculty: signal_flow::Faculty {
                    role: flow_ethos::Role::Code,
                    domain: flow_ethos::Domain::System,
                },
                model_name: flow_ethos::ModelName("gpt-5.6".into()),
                effort: signal_flow::Effort("medium".into()),
                flow_id_option: None,
                remembering: signal_flow::Remembering::Predecessors(signal_flow::RememberingDepth(
                    0,
                )),
                herdr_session_name: signal_flow::HerdrSessionName("session".into()),
                leave_outs_option: None,
                flow_kind: signal_flow::FlowKind::Regular,
                tool_set: signal_flow::ToolSet::Default,
                instruction_prompt: signal_flow::InstructionPrompt("body".into()),
            },
            system_prompt: signal_flow::SystemPrompt {
                system_prompt_text: signal_flow::SystemPromptText(String::new()),
                system_prompt_sha256: signal_flow::SystemPromptSha256(
                    "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855".into(),
                ),
            },
            first_prompt_payload: signal_flow::FirstPromptPayload {
                first_prompt_body: signal_flow::FirstPromptBody("body".into()),
                prompt_sha256: signal_flow::PromptSha256(prompt_sha256.into()),
                prompt_part_vector: vec![signal_flow::PromptPart {
                    prompt_part_text: signal_flow::PromptPartText(
                        "body with a malformed footer".into(),
                    ),
                    prompt_sha256: signal_flow::PromptSha256(prompt_sha256.into()),
                }],
            },
            target_receipt_request: signal_flow::TargetReceiptRequest {
                launch_request_id: signal_flow::LaunchRequestId("launch-malformed".into()),
                prompt_sha256: signal_flow::PromptSha256(prompt_sha256.into()),
            },
            leave_outs: signal_flow::LeaveOuts(Vec::new()),
        };
        let intent = PromptDeliveryIntent {
            launch_request_id: signal_flow::LaunchRequestId("launch-malformed".into()),
            prompt_sha256: signal_flow::PromptSha256(prompt_sha256.into()),
            flow_id: flow_ethos::FlowId("123456".into()),
            native_session_id: signal_flow::NativeSessionId("native-thread".into()),
            harness_kind: HarnessKind::Codex,
            model_name: flow_ethos::ModelName("gpt-5.6".into()),
            effort: signal_flow::Effort("medium".into()),
            prompt_sha256_vector: vec![signal_flow::PromptSha256(prompt_sha256.into())],
            parts_submitted: signal_flow::PartsSubmitted(1),
            stops_reported: signal_flow::StopsReported(0),
            leave_outs: signal_flow::LeaveOuts(Vec::new()),
            herdr_pane_binding: pane,
            native_transcript_boundary: signal_flow::NativeTranscriptBoundary::Absent(
                signal_flow::NativeTranscriptAbsence {
                    native_session_id: signal_flow::NativeSessionId("native-thread".into()),
                    harness_kind: HarnessKind::Codex,
                    transcript_root_device: signal_flow::TranscriptRootDevice("1".into()),
                    transcript_root_inode: signal_flow::TranscriptRootInode("2".into()),
                },
            ),
        };
        (launch, intent)
    }

    #[test]
    fn a_codex_part_is_one_text_item_and_nothing_else() {
        use crate::composition::ComposesLaunch;
        use crate::composition::tests::{fixture_composer, fixture_profile};
        let profile = fixture_profile();
        let launch = fixture_composer()
            .compose(
                crate::composition::HarnessedProfile {
                    remembered_flows: crate::generated::starter::RememberedFlows(Vec::new()),
                    harness_kind: HarnessKind::Codex,
                    launch_profile: profile.clone(),
                },
                Vec::<signal_flow::LeaveOut>::new(),
            )
            .unwrap();
        let (_, mut intent) = malformed_bound_launch();
        intent.prompt_sha256 = launch.first_prompt_payload.prompt_sha256.clone();
        intent.prompt_sha256_vector = vec![
            launch.first_prompt_payload.prompt_part_vector[0]
                .prompt_sha256
                .clone(),
        ];
        let params = CodexAdapter::bound_turn_params(&launch, &intent).unwrap();
        let input = params["input"].as_array().unwrap();
        assert_eq!(input.len(), 1);
        assert_eq!(input[0]["type"], "text");
        assert_eq!(
            input[0]["text"],
            launch.first_prompt_payload.prompt_part_vector[0]
                .prompt_part_text
                .0
        );
        let text = input[0]["text"].as_str().unwrap();
        assert!(text.starts_with("These are your skills, given here; do not reload them."));
        assert!(
            !text.contains("Spirit body."),
            "system text stays out of the USER turn"
        );
        assert!(!input.iter().any(|item| item["type"] == "skill"));
        intent.parts_submitted = signal_flow::PartsSubmitted(0);
        assert!(CodexAdapter::bound_turn_params(&launch, &intent).is_none());
    }

    #[test]
    fn an_outbound_frame_past_sixty_five_kilobytes_takes_the_sixty_four_bit_length() {
        assert_eq!(ProxySession::masked_length(125), vec![0x80 | 125]);
        assert_eq!(ProxySession::masked_length(126), vec![0x80 | 126, 0, 126]);
        assert_eq!(
            ProxySession::masked_length(65_535),
            vec![0x80 | 126, 0xff, 0xff]
        );
        let long = ProxySession::masked_length(1_048_576);
        assert_eq!(long[0], 0x80 | 127);
        assert_eq!(
            u64::from_be_bytes(long[1..9].try_into().unwrap()),
            1_048_576
        );
        assert_eq!(long.len(), 9);
    }

    /// A proxy that exits after its WebSocket upgrade, as one whose
    /// app-server refused its thread and was closed: the reader hands on
    /// the upgrade and one failed read, then ends, so its channel
    /// disconnects instead of filling without bound.
    #[test]
    fn a_proxy_exiting_after_its_upgrade_ends_its_reader_after_one_error() {
        let _guard = FAKE_PROXY_LOCK.lock().expect("fake proxy test lock");
        let directory = tempfile::tempdir().unwrap();
        let executable = directory.path().join("codex");
        FixtureExecutable {
            path: executable.clone(),
        }
        .install(
            "#!/bin/sh\nwhile IFS= read -r line; do line=$(printf '%s' \"$line\" | tr -d '\\r'); [ -z \"$line\" ] && break; done\nprintf '%b' 'HTTP/1.1 101 Switching Protocols\\r\\nUpgrade: websocket\\r\\nConnection: Upgrade\\r\\nSec-WebSocket-Accept: s3pPLMBiTxaQ9kYGzzhZRbK+xOo=\\r\\n\\r\\n'\nexit 0\n",
        );
        let (sender, events) = mpsc::channel();
        let ProxyChild { mut child, .. } = adapter_at(executable)
            .spawn_proxy(move |event| sender.send(event).is_ok())
            .expect("the proxy starts");
        let wait = Duration::from_secs(5);
        assert!(matches!(
            events.recv_timeout(wait),
            Ok(ProxyEvent::Upgraded)
        ));
        assert!(matches!(
            events.recv_timeout(wait),
            Ok(ProxyEvent::Reply(Err(CodexAdapterUnavailable::Protocol(_))))
        ));
        assert!(matches!(
            events.recv_timeout(wait),
            Err(mpsc::RecvTimeoutError::Disconnected)
        ));
        let _ = child.wait();
    }

    #[test]
    fn idle_parent_remains_working_until_last_active_descendant_rests() {
        use crate::generated::memory::{SeatActivity, SeatStanding};
        let mut family = std::collections::BTreeMap::from([
            ("parent".into(), (None, "idle".into())),
            ("child".into(), (Some("parent".into()), "idle".into())),
            ("worker".into(), (Some("child".into()), "active".into())),
            ("unrelated".into(), (None, "active".into())),
        ]);
        assert_eq!(
            family.standing_for("parent").unwrap(),
            SeatStanding::Alive(SeatActivity::Working)
        );
        family.get_mut("worker").unwrap().1 = "idle".into();
        assert_eq!(
            family.standing_for("parent").unwrap(),
            SeatStanding::Alive(SeatActivity::Resting)
        );
    }

    #[test]
    fn authoritative_thread_reads_follow_child_links_across_loaded_pages() {
        use crate::generated::memory::{SeatActivity, SeatStanding};
        let _guard = FAKE_PROXY_LOCK.lock().unwrap();
        let fake = FakeProxy;
        for (status, expected) in [
            ("active", SeatActivity::Working),
            ("idle", SeatActivity::Resting),
        ] {
            let frames = [
                fake.websocket_frame(r#"{"id":1,"result":{}}"#),
                fake.websocket_frame(r#"{"id":2,"result":{"data":["parent"],"nextCursor":"page2"}}"#),
                fake.websocket_frame(r#"{"id":2,"result":{"data":["child"],"nextCursor":null}}"#),
                fake.websocket_frame(&serde_json::json!({"id":3,"result":{"thread":{"id":"child","parentThreadId":"parent","status":{"type":status}}}}).to_string()),
                fake.websocket_frame(r#"{"id":4,"result":{"thread":{"id":"parent","parentThreadId":null,"status":{"type":"idle"}}}}"#),
            ];
            let (_directory, executable) = fake.install(&frames);
            assert_eq!(
                adapter_at(executable).thread_standing("parent").unwrap(),
                SeatStanding::Alive(expected)
            );
        }
    }

    #[test]
    fn takeover_distinguishes_missing_loaded_thread_from_unavailable_and_idle() {
        use crate::generated::memory::{SeatActivity, SeatStanding};
        let _guard = FAKE_PROXY_LOCK.lock().expect("fake proxy test lock");
        let fake = FakeProxy;
        let initialize = fake.websocket_frame(r#"{"id":1,"result":{}}"#);
        let absent = [
            initialize.clone(),
            fake.websocket_frame(r#"{"id":2,"result":{"data":[],"nextCursor":null}}"#),
        ];
        let (_directory, executable) = fake.install(&absent);
        assert_eq!(
            adapter_at(executable).thread_standing("thread-1").unwrap(),
            SeatStanding::Ended
        );
        let unreadable = [
            initialize.clone(),
            fake.websocket_frame(
                r#"{"id":2,"error":{"code":-32000,"message":"temporarily unavailable"}}"#,
            ),
        ];
        let (_directory, executable) = fake.install(&unreadable);
        assert!(adapter_at(executable).thread_standing("thread-1").is_err());
        let idle = [
            initialize,
            fake.websocket_frame(r#"{"id":2,"result":{"data":["thread-1"],"nextCursor":null}}"#),
            fake.websocket_frame(
                r#"{"id":3,"result":{"thread":{"id":"thread-1","status":{"type":"idle"}}}}"#,
            ),
        ];
        let (_directory, executable) = fake.install(&idle);
        assert_eq!(
            adapter_at(executable).thread_standing("thread-1").unwrap(),
            SeatStanding::Alive(SeatActivity::Resting)
        );
    }

    const BOUND_TITLE: &str = "{ Code System }";

    fn bound_title() -> NativeTitle {
        use crate::title::TitlesFlow;
        crate::composition::tests::fixture_profile()
            .native_title(signal_flow::FlowId("123456a".into()))
            .unwrap()
    }

    #[test]
    fn fake_proxy_names_the_bound_thread_and_reads_the_name_back() {
        let _guard = FAKE_PROXY_LOCK.lock().expect("fake proxy test lock");
        let fake = FakeProxy;
        let frames = [
            fake.websocket_frame(r#"{"id":1,"result":{}}"#),
            fake.websocket_frame(r#"{"id":2,"result":{}}"#),
            fake.websocket_frame(
                &serde_json::json!({"id":3,"result":{"thread":{"id":"thread-1","name":BOUND_TITLE}}})
                    .to_string(),
            ),
        ];
        let (_directory, executable, record) = RecordingFakeProxy.install(&frames);
        adapter_at(executable)
            .name_bound_thread("thread-1", &bound_title())
            .expect("readback equals the set title");
        let requests = record.requests(4);
        assert_eq!(requests[2]["method"], "thread/name/set");
        assert_eq!(requests[2]["params"]["threadId"], "thread-1");
        assert_eq!(requests[2]["params"]["name"], BOUND_TITLE);
        assert_eq!(requests[3]["method"], "thread/read");
        assert_eq!(requests[3]["params"]["threadId"], "thread-1");
    }

    #[test]
    fn fake_proxy_thread_name_readback_mismatch_is_refused() {
        let _guard = FAKE_PROXY_LOCK.lock().expect("fake proxy test lock");
        let fake = FakeProxy;
        for (thread, name) in [
            ("thread-1", "{ Code  System }"),
            ("foreign-thread", BOUND_TITLE),
        ] {
            let frames = [
                fake.websocket_frame(r#"{"id":1,"result":{}}"#),
                fake.websocket_frame(r#"{"id":2,"result":{}}"#),
                fake.websocket_frame(
                    &serde_json::json!({"id":3,"result":{"thread":{"id":thread,"name":name}}})
                        .to_string(),
                ),
            ];
            let (_directory, executable) = fake.install(&frames);
            assert!(matches!(
                adapter_at(executable).name_bound_thread("thread-1", &bound_title()),
                Err(CodexAdapterUnavailable::Protocol(detail)) if detail.contains("readback differs")
            ));
        }
    }

    #[test]
    fn fake_proxy_consumes_a_reset_credit_as_a_typed_outcome() {
        let _guard = FAKE_PROXY_LOCK.lock().expect("fake proxy test lock");
        let fake = FakeProxy;
        let frames = [
            fake.websocket_frame(r#"{"id":1,"result":{}}"#),
            fake.websocket_frame(r#"{"id":2,"result":{"outcome":"nothingToReset"}}"#),
        ];
        let (_directory, executable) = fake.install(&frames);
        assert_eq!(
            adapter_at(executable)
                .consume_reset_credit(&meta_signal_flow::ResetRequest {
                    idempotency_key: meta_signal_flow::IdempotencyKey("attempt-1".into()),
                    credit_selection: meta_signal_flow::CreditSelection::Next,
                })
                .unwrap(),
            meta_signal_flow::ResetOutcome::NothingToReset
        );
    }

    fn server_frame(fin: bool, opcode: u8, payload: &[u8]) -> Vec<u8> {
        let mut frame = vec![(if fin { 0x80 } else { 0 }) | opcode];
        if payload.len() < 126 {
            frame.push(payload.len() as u8);
        } else if let Ok(length) = u16::try_from(payload.len()) {
            frame.push(126);
            frame.extend_from_slice(&length.to_be_bytes());
        } else {
            frame.push(127);
            frame.extend_from_slice(&(payload.len() as u64).to_be_bytes());
        }
        frame.extend_from_slice(payload);
        frame
    }

    #[test]
    fn websocket_parser_accepts_json_above_one_megabyte() {
        use std::io::Cursor;

        let json = format!(r#"{{"data":"{}"}}"#, "x".repeat(1024 * 1024));
        let frame = server_frame(true, 1, json.as_bytes());
        let mut config = WebSocketConfig::default();
        config.max_message_size = Some(MAX_MESSAGE_BYTES);
        config.max_frame_size = Some(MAX_MESSAGE_BYTES);
        let mut socket = WebSocket::from_raw_socket(Cursor::new(frame), Role::Client, Some(config));
        let Message::Text(message) = socket.read().unwrap() else {
            panic!("expected text message")
        };
        let value: serde_json::Value = serde_json::from_str(message.as_ref()).unwrap();
        assert_eq!(value["data"].as_str().unwrap().len(), 1024 * 1024);
    }

    #[test]
    fn websocket_parser_reassembles_fragmented_json() {
        use std::io::Cursor;

        let json = br#"{"data":"fragmented"}"#;
        let split = json.len() / 2;
        let mut frames = server_frame(false, 1, &json[..split]);
        frames.extend(server_frame(true, 0, &json[split..]));
        let mut config = WebSocketConfig::default();
        config.max_message_size = Some(MAX_MESSAGE_BYTES);
        config.max_frame_size = Some(MAX_MESSAGE_BYTES);
        let mut socket =
            WebSocket::from_raw_socket(Cursor::new(frames), Role::Client, Some(config));
        let Message::Text(message) = socket.read().unwrap() else {
            panic!("expected reassembled text message")
        };
        let value: serde_json::Value = serde_json::from_str(message.as_ref()).unwrap();
        assert_eq!(value["data"], "fragmented");
    }

    /// A Codex launch the fake app-server serves: the fixture's composed
    /// context, leaving the AGENTS.md body and the skill listing out.
    fn lean_codex_launch() -> ComposedLaunch {
        use crate::composition::ComposesLaunch;
        use crate::composition::tests::{fixture_composer, fixture_profile};
        fixture_composer()
            .compose(
                crate::composition::HarnessedProfile {
                    remembered_flows: crate::generated::starter::RememberedFlows(Vec::new()),
                    harness_kind: HarnessKind::Codex,
                    launch_profile: fixture_profile(),
                },
                vec![
                    signal_flow::LeaveOut(flow_ethos::FeatureName("AgentsMd".into())),
                    signal_flow::LeaveOut(flow_ethos::FeatureName("SkillListing".into())),
                    signal_flow::LeaveOut(flow_ethos::FeatureName("DeveloperInstructions".into())),
                ],
            )
            .unwrap()
    }

    #[test]
    fn configured_effort_controls_thread_and_turn_settings() {
        for effort in ["", "high", "medium", "low", "xhigh", "max"] {
            let mut launch = lean_codex_launch();
            launch.launch_profile.effort = signal_flow::Effort(effort.into());
            let config = adapter().exclusion_config(&launch);
            assert_eq!(
                config
                    .get("model_reasoning_effort")
                    .and_then(serde_json::Value::as_str),
                if effort.is_empty() {
                    None
                } else {
                    Some(effort)
                }
            );
            let intent = attached_intent(&launch, 1);
            let params = CodexAdapter::bound_turn_params(&launch, &intent).unwrap();
            assert_eq!(
                params.get("effort").and_then(serde_json::Value::as_str),
                if effort.is_empty() {
                    None
                } else {
                    Some(effort)
                }
            );
        }
    }

    /// The settings the capsule seed's Codex declaration composes for the
    /// features `lean_codex_launch` leaves out, which a launch pins and the
    /// adapter then opens its threads with.
    fn lean_codex_settings() -> Vec<flow_ethos::Setting_Data> {
        use crate::store::harness_features::seeded::{CapsuleSeed, ComposesSeededEffects};
        CapsuleSeed::seeded_effects(
            "Codex",
            &["AgentsMd", "SkillListing", "DeveloperInstructions"],
        )
        .0
        .into_iter()
        .filter_map(|effect| match effect {
            flow_ethos::Effect::Setting(setting) => Some(setting),
            _ => None,
        })
        .collect()
    }

    fn lean_adapter_at(executable: PathBuf, launch: &ComposedLaunch) -> CodexAdapter {
        CodexAdapter {
            model: launch.launch_profile.model_name.clone().0,
            codex_settings: lean_codex_settings(),
            ..adapter_at(executable)
        }
    }

    /// The title a test's opened thread is named with.
    const OPENED_TITLE: &str = "{ Code System }";

    fn opened_title() -> NativeTitle {
        use crate::title::TitlesFlow;
        crate::composition::tests::fixture_profile()
            .native_title(signal_flow::FlowId("123456".into()))
            .unwrap()
    }

    /// The thread is opened lean through the app-server, its readback
    /// checked, and it is named with its title and the name read back, with
    /// no turn: the requests are initialize, thread/start with the system
    /// prompt and the exclusions, thread/name/set and thread/read, and
    /// never turn/start, so the TUI attaches to an idle thread.
    #[test]
    fn a_codex_thread_is_opened_lean_and_named_with_no_turn_before_attach() {
        use crate::socket_link::{
            DeclaresCodexSocketBinding, LaunchSockets, LinksOrdinarySocket,
            NamesFixtureFixedMcpPair,
        };
        let _guard = FAKE_PROXY_LOCK.lock().expect("fake proxy test lock");
        let launch = lean_codex_launch();
        let fake = FakeProxy;
        let frames = [
            fake.websocket_frame(r#"{"id":1,"result":{}}"#),
            fake.websocket_frame(
                r#"{"id":2,"result":{"thread":{"id":"thread-lean"},"model":"gpt-6-astra","reasoningEffort":"medium","instructionSources":[]}}"#,
            ),
            fake.websocket_frame(r#"{"id":3,"result":{}}"#),
            fake.websocket_frame(
                &serde_json::json!({"id":4,"result":{"thread":{"id":"thread-lean","name":OPENED_TITLE}}})
                    .to_string(),
            ),
            fake.websocket_frame(r#"{"id":5,"result":{}}"#),
        ];
        let (_directory, executable, record) = RecordingFakeProxy.install_probed(&frames);
        let workspace = tempfile::tempdir().expect("metaflow workspace");
        // This process listens: it is the app-server whose PATH the
        // thread's shell keeps after this Nexus's own directory.
        let served = workspace.path().join("app-server.sock");
        let _listener = std::os::unix::net::UnixListener::bind(&served).expect("listener binds");
        let mut adapter = CodexAdapter {
            socket: served.to_string_lossy().into_owned(),
            ..lean_adapter_at(executable, &launch)
        };
        adapter.codex_settings.extend(
            [
                ("approval_policy", "on-request"),
                ("sandbox_mode", "read-only"),
                ("features.shell_tool", "false"),
            ]
            .map(|(name, value)| flow_ethos::Setting_Data {
                setting_name: flow_ethos::SettingName(name.into()),
                setting_value: flow_ethos::SettingValue(value.into()),
            }),
        );
        let mut given = Vec::new();
        let executable = workspace.path().join("flow-mcp");
        let binding = LaunchSockets {
            directory: Some(workspace.path().to_owned()),
            mcp: Some(executable.clone()),
            fixed_mcp: Some(workspace.path().fixed_mcp_fixture()),
            configured_mcp: Vec::new(),
            ..LaunchSockets::default()
        }
        .prepare_codex_binding()
        .unwrap()
        .unwrap();
        let configuration = adapter.thread_configuration(&launch, binding.start_config().unwrap());
        assert_eq!(
            adapter
                .open_thread_with_progress(
                    &launch,
                    workspace.path(),
                    &configuration,
                    &mut |thread| {
                        given.push(thread.to_owned());
                        Ok(opened_title())
                    },
                    &mut ThreadOpenProgress::NoThread
                )
                .map(|(thread, _)| thread)
                .unwrap(),
            "thread-lean"
        );
        assert_eq!(given, ["thread-lean"]);
        let requests = record.requests(6);
        let methods = requests
            .iter()
            .map(|request| request["method"].as_str().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(
            methods,
            [
                "initialize",
                "initialized",
                "thread/start",
                "thread/name/set",
                "thread/read",
                "thread/section/move"
            ]
        );
        let start = &requests[2]["params"];
        // The thread starts with its launch configuration as composed.
        assert_eq!(
            start["config"],
            serde_json::Value::Object(configuration.0.clone())
        );
        assert!(start.get("approvalPolicy").is_none());
        assert!(start.get("sandbox").is_none());
        assert_eq!(start["config"]["approval_policy"], "on-request");
        assert_eq!(start["config"]["sandbox_mode"], "read-only");
        assert_eq!(start["config"]["features.shell_tool"], false);
        assert_eq!(start["cwd"], workspace.path().to_string_lossy().as_ref());
        assert_eq!(
            start["baseInstructions"],
            launch.system_prompt.system_prompt_text.0
        );
        assert!(start["baseInstructions"].as_str().unwrap().contains(
            "Metaflow: { Code System }\nModel: gpt-6-astra\nEffort: medium\nFlow ID: pending\nNative binding: pending\n"
        ));
        let current = &start["config"]["mcp_servers.flow"];
        let next = &start["config"]["mcp_servers.flow-next"];
        assert_eq!(current["command"], executable.to_str().unwrap());
        assert_eq!(next["command"], current["command"]);
        assert_eq!(
            current["args"],
            serde_json::json!([workspace.path().join("current.sock")])
        );
        assert_eq!(
            next["args"],
            serde_json::json!([workspace.path().join("next.sock")])
        );
        assert_eq!(current["env"], next["env"]);
        let view = current["env"]["FLOW_MCP_CODEX_BINDINGS"].as_str().unwrap();
        // The thread's own start configuration carries how its shell reaches
        // this Nexus, one key each: this Nexus's `flow` first on PATH, and
        // the binding and link directory that name its link.
        {
            use crate::socket_link::{NamesFlowCliDirectory, NexusExecutable};
            let own_path = std::fs::read("/proc/self/environ")
                .expect("own environment")
                .split(|byte| *byte == 0)
                .find_map(|entry| entry.strip_prefix(b"PATH=".as_slice()))
                .map(|path| String::from_utf8(path.to_vec()).expect("UTF-8 PATH"))
                .expect("the test process has a PATH");
            let directory = NexusExecutable
                .flow_cli_directory()
                .expect("the test executable's directory");
            assert_eq!(
                start["config"]["shell_environment_policy.set.PATH"],
                format!("{}:{own_path}", directory.display()).as_str()
            );
            assert_eq!(
                start["config"]["shell_environment_policy.set.FLOW_CODEX_BINDING"],
                view
            );
            assert_eq!(
                start["config"]["shell_environment_policy.set.FLOW_SOCKET_LINKS"],
                workspace.path().to_string_lossy().as_ref()
            );
            assert!(start["config"]["shell_environment_policy"].is_null());
        }
        binding
            .bind("thread-lean", &signal_flow::FlowId("123456".into()))
            .unwrap();
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&std::fs::read(view).unwrap()).unwrap(),
            serde_json::json!([["thread-lean", "123456"]])
        );
        assert_eq!(start["config"]["project_doc_max_bytes"], 0);
        assert_eq!(start["config"]["skills.include_instructions"], false);
        // The developer-instructions leave-out empties the developer
        // instructions and both multi-agent hints.
        assert_eq!(start["config"]["developer_instructions"], "");
        assert_eq!(
            start["config"]["features.multi_agent_v2.root_agent_usage_hint_text"],
            ""
        );
        assert_eq!(
            start["config"]["features.multi_agent_v2.multi_agent_mode_hint_text"],
            ""
        );
        assert_eq!(start["config"]["model_reasoning_effort"], "medium");
        assert_eq!(start["model"], "gpt-6-astra");
        // The thread declares the send tool, on a connection opened with
        // the experimental API once the probe showed the app-server gates
        // the tool on it.
        assert_eq!(
            start["dynamicTools"],
            serde_json::json!([SendTool::tool_spec()])
        );
        assert_eq!(
            requests[0]["params"]["capabilities"]["experimentalApi"],
            true
        );
        let named = &requests[3]["params"];
        assert_eq!(named["threadId"], "thread-lean");
        assert_eq!(named["name"], OPENED_TITLE);
        assert_eq!(requests[4]["params"]["threadId"], "thread-lean");
    }

    /// A name read back other than the title set refuses the opening, and
    /// the thread is archived; no turn is started.
    #[test]
    fn an_opened_thread_whose_name_reads_back_otherwise_is_archived() {
        let _guard = FAKE_PROXY_LOCK.lock().expect("fake proxy test lock");
        let launch = lean_codex_launch();
        let fake = FakeProxy;
        for (thread, name) in [
            ("thread-lean", "{ Code  System }"),
            ("foreign-thread", OPENED_TITLE),
        ] {
            let frames = [
                fake.websocket_frame(r#"{"id":1,"result":{}}"#),
                fake.websocket_frame(
                    r#"{"id":2,"result":{"thread":{"id":"thread-lean"},"model":"gpt-6-astra","reasoningEffort":"medium","instructionSources":[]}}"#,
                ),
                fake.websocket_frame(r#"{"id":3,"result":{}}"#),
                fake.websocket_frame(
                    &serde_json::json!({"id":4,"result":{"thread":{"id":thread,"name":name}}})
                        .to_string(),
                ),
                fake.websocket_frame(r#"{"id":6,"result":{}}"#),
            ];
            let (_directory, executable, record) = RecordingFakeProxy.install_probed(&frames);
            assert!(matches!(
                lean_adapter_at(executable, &launch)
                    .open_thread(&launch, &mut |_| Ok(opened_title()))
                    .map(|(thread, _)| thread),
                Err(CodexAdapterUnavailable::Protocol(detail))
                    if detail.contains("name readback differs")
            ));
            let requests = record.requests(6);
            let methods = requests
                .iter()
                .map(|request| request["method"].as_str().unwrap())
                .collect::<Vec<_>>();
            assert_eq!(
                methods,
                [
                    "initialize",
                    "initialized",
                    "thread/start",
                    "thread/name/set",
                    "thread/read",
                    "thread/archive"
                ]
            );
            let start = &requests[2]["params"];
            assert!(start.get("approvalPolicy").is_none());
            assert!(start.get("sandbox").is_none());
            assert!(start["config"].get("approval_policy").is_none());
            assert!(start["config"].get("sandbox_mode").is_none());
            assert_eq!(requests[5]["params"]["threadId"], "thread-lean");
        }
    }

    /// An app-server that does not refuse the send tool without the
    /// experimental API, by starting the probe's thread or by another
    /// refusal, is not shown to support it: no connection with the
    /// experimental API is opened and no thread is started for the launch.
    #[test]
    fn an_app_server_that_does_not_gate_the_send_tool_opens_no_thread() {
        let _guard = FAKE_PROXY_LOCK.lock().expect("fake proxy test lock");
        let launch = lean_codex_launch();
        let fake = FakeProxy;
        for (probe_answer, archives) in [
            (
                r#"{"id":2,"result":{"thread":{"id":"probe-thread"}}}"#,
                true,
            ),
            (
                r#"{"id":2,"error":{"code":-32602,"message":"unknown field `dynamicTools`"}}"#,
                false,
            ),
        ] {
            let frames = [
                fake.websocket_frame(r#"{"id":1,"result":{}}"#),
                fake.websocket_frame(probe_answer),
                fake.websocket_frame(r#"{"id":3,"result":{}}"#),
            ];
            let (_directory, executable, record) = RecordingFakeProxy.install(&frames);
            assert!(matches!(
                lean_adapter_at(executable, &launch)
                    .open_thread(&launch, &mut |_| Ok(opened_title()))
                    .map(|(thread, _)| thread),
                Err(CodexAdapterUnavailable::SendToolUnsupported(_))
            ));
            let requests = record.requests(if archives { 4 } else { 3 });
            let methods = requests
                .iter()
                .map(|request| request["method"].as_str().unwrap())
                .collect::<Vec<_>>();
            // A started probe thread is archived at once; nothing else is sent.
            if archives {
                assert_eq!(
                    methods,
                    [
                        "initialize",
                        "initialized",
                        "thread/start",
                        "thread/archive"
                    ]
                );
                assert_eq!(requests[3]["params"]["threadId"], "probe-thread");
            } else {
                assert_eq!(methods, ["initialize", "initialized", "thread/start"]);
            }
            assert!(requests[0]["params"].get("capabilities").is_none());
            assert_eq!(requests[2]["params"]["ephemeral"], true);
            assert_eq!(
                requests[2]["params"]["dynamicTools"],
                serde_json::json!([SendTool::tool_spec()])
            );
        }
    }

    /// The whole Codex start against a fake app-server and a fake Herdr that
    /// reports no agent session for the remote-resumed TUI, as Herdr does:
    /// Flow opens the thread and names it, the TUI attaches to it, and the
    /// pane binds to the thread Flow opened once Herdr
    /// recognizes the pane's Codex agent.
    #[test]
    fn a_remote_resumed_tui_binds_to_the_thread_the_app_server_opened() {
        use crate::herdr::ConfiguresHerdrCli;
        use crate::herdr::launch::{
            ChecksComposedLaunch, CreatesHerdrLaunchPane, ObservesNativeLaunchBinding,
            StartsNativeHerdrHarness,
        };
        let _guard = FAKE_PROXY_LOCK.lock().expect("fake proxy test lock");
        let thread = "12345678-1234-4abc-8def-123456789abc";
        let launch = lean_codex_launch();
        let fake = FakeProxy;
        let frames = [
            fake.websocket_frame(r#"{"id":1,"result":{}}"#),
            fake.websocket_frame(&format!(
                r#"{{"id":2,"result":{{"thread":{{"id":"{thread}"}},"model":"gpt-6-astra","reasoningEffort":"medium","instructionSources":[]}}}}"#
            )),
            fake.websocket_frame(r#"{"id":3,"result":{}}"#),
            fake.websocket_frame(
                &serde_json::json!({"id":4,"result":{"thread":{"id":thread,"name":OPENED_TITLE}}})
                    .to_string(),
            ),
            fake.websocket_frame(r#"{"id":5,"result":{}}"#),
        ];
        let (_proxy, executable, record) = RecordingFakeProxy.install_probed(&frames);
        let mut codex_endpoints = endpoints();
        codex_endpoints.legacy_mut(CodexServer::Second).client_path = executable;
        codex_endpoints.legacy_mut(CodexServer::Second).socket = "/tmp/fake-codex-next.sock".into();
        codex_endpoints.timeout = Duration::from_secs(5);
        codex_endpoints.workspace_root = std::env::current_dir().unwrap();
        let opened = codex_endpoints
            .adapter_for(
                &CodexPlacement::ByModel,
                &launch.launch_profile.model_name.0,
            )
            .unwrap()
            .open_thread(&launch, &mut |_| Ok(opened_title()))
            .map(|(thread, _)| thread)
            .expect("the app-server opens the thread");
        assert_eq!(opened, thread);
        let methods = record
            .requests(6)
            .iter()
            .map(|request| request["method"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>();
        assert_eq!(
            methods,
            [
                "initialize",
                "initialized",
                "thread/start",
                "thread/name/set",
                "thread/read",
                "thread/section/move"
            ]
        );

        let (root, herdr) = crate::herdr::launch::tests::fixture_herdr(
            "codex",
            thread,
            "1234567812344abc8def123456789abc",
            &launch.launch_agent_name(),
        );
        let herdr = herdr.with_codex_endpoints(codex_endpoints);
        let herdr = herdr.with_launch_effects(std::sync::Arc::new(
            crate::herdr::launch::tests::PinnedEffects(
                <crate::store::harness_features::seeded::CapsuleSeed as crate::store::harness_features::seeded::ComposesSeededEffects>::seeded_effects(
                    "Codex",
                    &["AgentsMd", "SkillListing", "DeveloperInstructions"],
                ),
            ),
        ));
        std::fs::write(root.path().join("never-agent-session"), "absent").unwrap();
        let pane = herdr.create_launch_pane(&launch).expect("created pane");
        herdr
            .attach_codex_harness(&launch, &pane, &opened)
            .expect("the TUI attaches to the opened thread");
        let binding = herdr
            .observe_attached_codex_binding(&launch, &pane, &opened)
            .expect("the pane binds to the opened thread");
        assert_eq!(binding.native_session_id.0, thread);
        assert_eq!(binding.flow_id, flow_ethos::FlowId("123456".into()));
        assert_eq!(binding.herdr_pane_binding, pane);
    }

    /// A superseded flow's thread is archived through the app-server by its
    /// id.
    #[test]
    fn a_superseded_thread_is_archived_through_the_app_server() {
        let _guard = FAKE_PROXY_LOCK.lock().expect("fake proxy test lock");
        let launch = lean_codex_launch();
        let fake = FakeProxy;
        let frames = [
            fake.websocket_frame(r#"{"id":1,"result":{}}"#),
            fake.websocket_frame(r#"{"id":2,"result":{}}"#),
        ];
        let (_directory, executable, record) = RecordingFakeProxy.install(&frames);
        lean_adapter_at(executable, &launch)
            .archive_thread("thread-superseded")
            .expect("the app-server archives the thread");
        let requests = record.requests(3);
        let methods = requests
            .iter()
            .map(|request| request["method"].as_str().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(methods, ["initialize", "initialized", "thread/archive"]);
        assert_eq!(requests[2]["params"]["threadId"], "thread-superseded");
    }

    /// A thread archived without ever running a turn is deleted through the
    /// app-server by its id.
    #[test]
    fn an_unrun_thread_is_deleted_through_the_app_server() {
        let _guard = FAKE_PROXY_LOCK.lock().expect("fake proxy test lock");
        let launch = lean_codex_launch();
        let fake = FakeProxy;
        let frames = [
            fake.websocket_frame(r#"{"id":1,"result":{}}"#),
            fake.websocket_frame(r#"{"id":2,"result":{}}"#),
        ];
        let (_directory, executable, record) = RecordingFakeProxy.install(&frames);
        lean_adapter_at(executable, &launch)
            .delete_unrun_thread("thread-opened")
            .expect("the app-server deletes the thread");
        let requests = record.requests(3);
        let methods = requests
            .iter()
            .map(|request| request["method"].as_str().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(methods, ["initialize", "initialized", "thread/delete"]);
        assert_eq!(requests[2]["params"]["threadId"], "thread-opened");
    }

    /// A thread opened before a refused harness start is accounted for: its
    /// first turn read once, then archived through the app-server.
    #[test]
    fn an_opened_thread_is_accounted_for_and_archived() {
        let _guard = FAKE_PROXY_LOCK.lock().expect("fake proxy test lock");
        let launch = lean_codex_launch();
        let fake = FakeProxy;
        let frames = [
            fake.websocket_frame(r#"{"id":1,"result":{}}"#),
            fake.websocket_frame(
                r#"{"id":2,"result":{"data":[{"id":"turn-1","status":"completed","items":[]}],"nextCursor":null}}"#,
            ),
            fake.websocket_frame(r#"{"id":3,"result":{}}"#),
        ];
        let (_directory, executable, record) = RecordingFakeProxy.install(&frames);
        assert_eq!(
            lean_adapter_at(executable, &launch).account_opened_thread("thread-opened"),
            signal_flow::OpenedThread {
                native_session_id: signal_flow::NativeSessionId("thread-opened".into()),
                first_turn: signal_flow::FirstTurn::Answered,
                thread_archive: signal_flow::ThreadArchive::Archived,
            }
        );
        let requests = record.requests(4);
        let methods = requests
            .iter()
            .map(|request| request["method"].as_str().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(
            methods,
            [
                "initialize",
                "initialized",
                "thread/turns/list",
                "thread/archive"
            ]
        );
        assert_eq!(requests[2]["params"]["threadId"], "thread-opened");
        assert_eq!(requests[2]["params"]["sortDirection"], "asc");
        assert_eq!(requests[3]["params"]["threadId"], "thread-opened");
    }

    fn attached_intent(launch: &ComposedLaunch, parts_submitted: i64) -> PromptDeliveryIntent {
        let (_, mut intent) = malformed_bound_launch();
        intent.launch_request_id = launch.launch_profile.launch_request_id.clone();
        intent.prompt_sha256 = launch.first_prompt_payload.prompt_sha256.clone();
        intent.prompt_sha256_vector = launch
            .first_prompt_payload
            .prompt_part_vector
            .iter()
            .map(|part| part.prompt_sha256.clone())
            .collect();
        intent.model_name = launch.launch_profile.model_name.clone();
        intent.effort = launch.launch_profile.effort.clone();
        intent.native_session_id = signal_flow::NativeSessionId("thread-lean".into());
        intent.leave_outs = launch.leave_outs.clone();
        intent.parts_submitted = signal_flow::PartsSubmitted(parts_submitted);
        intent
    }

    /// Once the TUI has attached, the thread is resumed with the base
    /// instructions and its launch configuration, whole, and read back; only
    /// then is the seat told its FlowId and the first part started as the
    /// thread's first turn.
    #[test]
    fn after_attach_the_thread_is_resumed_with_its_launch_configuration() {
        let _guard = FAKE_PROXY_LOCK.lock().expect("fake proxy test lock");
        let launch = lean_codex_launch();
        let intent = attached_intent(&launch, 1);
        let fake = FakeProxy;
        let frames = [
            fake.websocket_frame(r#"{"id":1,"result":{}}"#),
            fake.websocket_frame(
                r#"{"id":2,"result":{"thread":{"id":"thread-lean"},"model":"gpt-6-astra","reasoningEffort":"medium","instructionSources":[]}}"#,
            ),
            fake.websocket_frame(r#"{"id":3,"result":{}}"#),
            fake.websocket_frame(
                r#"{"id":4,"result":{"turn":{"id":"turn-1","status":"inProgress"}}}"#,
            ),
        ];
        let (_directory, executable, record) = RecordingFakeProxy.install(&frames);
        let adapter = lean_adapter_at(executable, &launch);
        let configuration = adapter
            .thread_configuration(&launch, Default::default())
            .named(
                &intent.flow_id.0,
                Path::new("/workspace/flows/123456"),
                Path::new("/links/123456.sock"),
            );
        // The part's turn, as turn/start answers it, is the submission's
        // own: the ledger opens it before any of its events arrive.
        assert_eq!(
            adapter
                .submit_bound_codex_part(&launch, &intent, &configuration)
                .unwrap(),
            BoundPartSubmission {
                prompt_delivery_result: PromptDeliveryResult::Ambiguous(intent.clone()),
                opened_turn: Some(crate::generated::turn_ledger::CodexTurnId("turn-1".into())),
            }
        );
        let requests = record.requests(5);
        let methods = requests
            .iter()
            .map(|request| request["method"].as_str().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(
            methods,
            [
                "initialize",
                "initialized",
                "thread/resume",
                "thread/inject_items",
                "turn/start"
            ]
        );
        let told = &requests[3]["params"];
        assert_eq!(told["threadId"], "thread-lean");
        assert_eq!(told["items"][0]["role"], "developer");
        assert_eq!(
            told["items"][0]["content"][0]["text"],
            format!("Flow: {}", intent.flow_id.0)
        );
        let turn = &requests[4]["params"];
        assert_eq!(turn["threadId"], "thread-lean");
        assert_eq!(
            turn["input"][0]["text"],
            launch.first_prompt_payload.prompt_part_vector[0]
                .prompt_part_text
                .0
        );
        assert_eq!(turn["input"].as_array().unwrap().len(), 1);
        let resume = &requests[2]["params"];
        assert_eq!(resume["threadId"], "thread-lean");
        assert_eq!(
            resume["baseInstructions"],
            launch.system_prompt.system_prompt_text.0
        );
        assert_eq!(
            resume["config"],
            serde_json::Value::Object(configuration.0.clone())
        );
        assert_eq!(resume["config"]["project_doc_max_bytes"], 0);
        assert_eq!(
            resume["config"]["shell_environment_policy.set.FLOW_ID"],
            intent.flow_id.0
        );
    }

    /// The shell commands of a Codex thread are run by the shared
    /// app-server, so the thread's own launch configuration carries how they
    /// reach this Nexus, one key each: `PATH` as the directory of this
    /// Nexus's executable followed by the PATH of the process listening on
    /// the endpoint's socket, read from that process, and, once the thread
    /// is named, its FlowId, directory and `FLOW_SOCKET`. With that process
    /// unreadable the PATH is left out and the rest stays.
    #[test]
    fn a_codex_thread_configuration_carries_how_its_shell_reaches_this_nexus() {
        use crate::socket_link::{NamesFlowCliDirectory, NexusExecutable};
        let launch = lean_codex_launch();
        let sockets = tempfile::tempdir().expect("socket directory");
        // This process listens: it is the app-server the adapter reads.
        let served = sockets.path().join("app-server.sock");
        let _listener = std::os::unix::net::UnixListener::bind(&served).expect("listener binds");
        let own_path = std::fs::read("/proc/self/environ")
            .expect("own environment")
            .split(|byte| *byte == 0)
            .find_map(|entry| entry.strip_prefix(b"PATH=".as_slice()))
            .map(|path| String::from_utf8(path.to_vec()).expect("UTF-8 PATH"))
            .expect("the test process has a PATH");
        let directory = NexusExecutable
            .flow_cli_directory()
            .expect("the test executable's directory");
        let link = sockets.path().join("123456.sock");
        let flows = sockets.path().join("flows/123456");
        for (socket, expected_path) in [
            (
                served.to_string_lossy().into_owned(),
                Some(format!("{}:{own_path}", directory.display())),
            ),
            (
                sockets
                    .path()
                    .join("no-app-server.sock")
                    .to_string_lossy()
                    .into_owned(),
                None,
            ),
        ] {
            let adapter = CodexAdapter {
                socket,
                ..lean_adapter_at(PathBuf::from("/nonexistent/codex"), &launch)
            };
            let configuration = adapter.thread_configuration(&launch, Default::default());
            assert!(
                configuration
                    .0
                    .get("shell_environment_policy.set.FLOW_ID")
                    .is_none()
            );
            let named = configuration.named("123456", &flows, &link).0;
            let set = |name: &str| named[&format!("shell_environment_policy.set.{name}")].clone();
            assert_eq!(set("FLOW_ID"), "123456");
            assert_eq!(set("FLOW_DIRECTORY"), flows.to_string_lossy().as_ref());
            assert_eq!(set("FLOW_SOCKET"), link.to_string_lossy().as_ref());
            assert!(named.get("shell_environment_policy").is_none());
            match expected_path {
                Some(path) => assert_eq!(set("PATH"), path.as_str()),
                None => assert!(
                    named.get("shell_environment_policy.set.PATH").is_none(),
                    "{named:?}"
                ),
            }
        }
    }

    /// A resume carries the thread's launch configuration as `config`, and
    /// no `config` for a thread whose launch recorded none.
    #[test]
    fn a_resume_carries_the_recorded_configuration_and_none_without_one() {
        let _guard = FAKE_PROXY_LOCK.lock().expect("fake proxy test lock");
        let fake = FakeProxy;
        let frames = [
            fake.websocket_frame(r#"{"id":1,"result":{}}"#),
            fake.websocket_frame(r#"{"id":2,"result":{"thread":{"id":"thread-bound"},"initialTurnsPage":{"data":[]}}}"#),
        ];
        let recorded = CodexThreadConfiguration(
            serde_json::json!({
                "mcp_servers.flow": { "command": "/bin/flow-mcp", "args": ["--socket-links", "/links"] },
                "shell_environment_policy.set.PATH": "/nexus/bin:/bin"
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        for (configuration, expected) in [
            (
                recorded.clone(),
                serde_json::Value::Object(recorded.0.clone()),
            ),
            (CodexThreadConfiguration::default(), serde_json::Value::Null),
        ] {
            let (_directory, executable, record) = RecordingFakeProxy.install(&frames);
            let _subscription = adapter_at(executable)
                .subscribe_user_items("thread-bound", &configuration)
                .unwrap();
            let requests = record.requests(3);
            assert_eq!(requests[2]["method"], "thread/resume");
            assert_eq!(requests[2]["params"]["threadId"], "thread-bound");
            assert_eq!(requests[2]["params"]["config"], expected);
        }
    }

    /// A readback after attach that differs from the launch refuses the
    /// part: the attached thread runs another model.
    #[test]
    fn an_attached_thread_whose_readback_differs_is_refused() {
        let _guard = FAKE_PROXY_LOCK.lock().expect("fake proxy test lock");
        let launch = lean_codex_launch();
        let intent = attached_intent(&launch, 1);
        let fake = FakeProxy;
        {
            let (answer, refusal) = (
                r#"{"id":2,"result":{"thread":{"id":"thread-lean"},"model":"gpt-6-sol","reasoningEffort":"medium","instructionSources":[]}}"#,
                "model or effort",
            );
            let frames = [
                fake.websocket_frame(r#"{"id":1,"result":{}}"#),
                fake.websocket_frame(answer),
            ];
            let (_directory, executable, _record) = RecordingFakeProxy.install(&frames);
            assert!(matches!(
                lean_adapter_at(executable, &launch).submit_bound_codex_part(
                    &launch,
                    &intent,
                    &Default::default()
                ),
                Err(CodexAdapterUnavailable::Protocol(detail)) if detail.contains(refusal)
            ));
        }
    }
}
