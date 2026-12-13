//! The launch configuration of each Codex thread a launch opened, keyed by
//! the thread: what its `thread/start` gave it, with the thread's FlowId,
//! flow directory and socket, written once the launch has named the thread,
//! and replaced whole at a restart, which composes it anew.
//! Every `thread/resume` Flow sends reads it (`codex::CodexThreadConfiguration`).
//! A thread opened before this family has no row, and its resumes carry no
//! configuration, as they did before. This running family starts empty.
use super::*;
use crate::codex::CodexThreadConfiguration;

pub(super) const TABLE: &str = "flow_nexus_codex_thread_configuration";
pub(super) const FAMILY: &str = "flow-nexus-codex-thread-configuration";
pub(super) const SCHEMA: &str = "flow-nexus-codex-thread-configuration-v1";

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq)]
pub(super) struct CodexThreadConfigurationRow {
    pub(super) native_session_id: signal_flow::NativeSessionId,
    /// Each configuration key the thread is given, in key order.
    pub(super) entries: Vec<CodexConfigurationEntry>,
}

/// One configuration key and its value as JSON text, as Codex takes a
/// `config` entry of `thread/start` or `thread/resume`.
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq)]
pub(super) struct CodexConfigurationEntry {
    pub(super) key: String,
    pub(super) value: String,
}

impl EngineRecord for CodexThreadConfigurationRow {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.native_session_id.0.clone())
    }
}

pub(super) trait DescribesCodexThreadConfiguration {
    fn descriptor() -> TableDescriptor<CodexThreadConfigurationRow>;
}

impl DescribesCodexThreadConfiguration for CodexThreadConfigurationRow {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            TableName::new(TABLE),
            FamilyName::new(FAMILY),
            SchemaHash::for_label(SCHEMA),
        )
    }
}

trait ConvertsCodexThreadConfiguration {
    fn row(native_session_id: &str, configuration: &CodexThreadConfiguration) -> Self;
    fn configuration(&self) -> Result<CodexThreadConfiguration, StoreError>;
}

impl ConvertsCodexThreadConfiguration for CodexThreadConfigurationRow {
    fn row(native_session_id: &str, configuration: &CodexThreadConfiguration) -> Self {
        Self {
            native_session_id: signal_flow::NativeSessionId(native_session_id.to_owned()),
            entries: configuration
                .0
                .iter()
                .map(|(key, value)| CodexConfigurationEntry {
                    key: key.clone(),
                    value: value.to_string(),
                })
                .collect(),
        }
    }

    fn configuration(&self) -> Result<CodexThreadConfiguration, StoreError> {
        self.entries
            .iter()
            .map(|entry| {
                serde_json::from_str(&entry.value)
                    .map(|value| (entry.key.clone(), value))
                    .map_err(|_| StoreError::StateInvariant)
            })
            .collect::<Result<_, _>>()
            .map(CodexThreadConfiguration)
    }
}

pub(crate) trait KeepsCodexThreadConfiguration {
    /// Records the configuration a launch gave its thread: true once it is
    /// held (the same configuration again is left as it is), false when the
    /// thread already holds another.
    fn record_codex_thread_configuration(
        &self,
        native_session_id: &str,
        configuration: &CodexThreadConfiguration,
    ) -> Result<bool, StoreError>;
    /// Replaces the configuration the thread holds, or gives a thread that
    /// holds none this one, in one commit: a restart gives the thread the
    /// configuration its clients' directory now names.
    fn replace_codex_thread_configuration(
        &self,
        native_session_id: &str,
        configuration: &CodexThreadConfiguration,
    ) -> Result<(), StoreError>;
    /// The configuration the thread's launch recorded, when one did.
    fn codex_thread_configuration(
        &self,
        native_session_id: &str,
    ) -> Result<Option<CodexThreadConfiguration>, StoreError>;
}

impl KeepsCodexThreadConfiguration for FlowStore {
    fn record_codex_thread_configuration(
        &self,
        native_session_id: &str,
        configuration: &CodexThreadConfiguration,
    ) -> Result<bool, StoreError> {
        match self.codex_thread_configuration(native_session_id)? {
            Some(held) => Ok(&held == configuration),
            None => {
                self.engine.assert(Assertion::new(
                    self.codex_thread_configurations,
                    CodexThreadConfigurationRow::row(native_session_id, configuration),
                ))?;
                Ok(true)
            }
        }
    }

    fn replace_codex_thread_configuration(
        &self,
        native_session_id: &str,
        configuration: &CodexThreadConfiguration,
    ) -> Result<(), StoreError> {
        let _state = self
            .transitions_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let row = CodexThreadConfigurationRow::row(native_session_id, configuration);
        let commit = self.engine.begin_atomic_commit();
        let commit = match self.codex_thread_configuration(native_session_id)? {
            Some(_) => commit.mutate(self.codex_thread_configurations, row),
            None => commit.assert(self.codex_thread_configurations, row),
        };
        self.engine.commit_atomic(commit)?;
        Ok(())
    }

    fn codex_thread_configuration(
        &self,
        native_session_id: &str,
    ) -> Result<Option<CodexThreadConfiguration>, StoreError> {
        let records = self
            .engine
            .match_records(QueryPlan::key(
                self.codex_thread_configurations,
                RecordKey::new(native_session_id),
            ))?
            .records()
            .to_vec();
        match records.as_slice() {
            [] => Ok(None),
            [row] => row.configuration().map(Some),
            _ => Err(StoreError::StateInvariant),
        }
    }
}
