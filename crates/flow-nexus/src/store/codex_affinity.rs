//! The durable native Codex endpoint a seat or opened-thread cleanup belongs
//! to. A saved endpoint is resolved directly; current model routing is used
//! only to create a new launch snapshot.

use super::{FlowStore, ReadsFlowRows, StoreError, opened_thread::RecordsOpenedThreads};
use crate::codex::{CodexEndpoint, CodexEndpoints};
use crate::generated::memory::{
    CodexAffinityOwner, CodexAffinityState, CodexEndpointAffinity,
    CodexEndpointConfigurationGeneration, CodexEndpointConfigurationRevision,
    CodexEndpointSlot as StoredCodexEndpointSlot,
    CodexEndpointSnapshot as StoredCodexEndpointSnapshot, CodexEndpointSnapshotRevision,
};
use sema_engine::{
    Assertion, EngineRecord, FamilyName, QueryPlan, RecordKey, SchemaHash, TableDescriptor,
    TableName,
};
use std::path::PathBuf;

pub(super) const AFFINITY_TABLE_NAME: TableName =
    TableName::new("flow_nexus_codex_endpoint_affinities");
pub(super) const AFFINITY_FAMILY: &str = "flow-nexus-codex-endpoint-affinity";
pub(super) const AFFINITY_SCHEMA: &str = "flow-nexus-codex-endpoint-affinity-v1";
pub(super) const REVISION_TABLE_NAME: TableName =
    TableName::new("flow_nexus_codex_endpoint_revision");
pub(super) const REVISION_FAMILY: &str = "flow-nexus-codex-endpoint-revision";
pub(super) const REVISION_SCHEMA: &str = "flow-nexus-codex-endpoint-revision-v1";
pub(crate) const AFFINITY_TABLE_KEY: &str = "flow_nexus_codex_endpoint_affinities";
pub(crate) const REVISION_TABLE_KEY: &str = "flow_nexus_codex_endpoint_revision";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CodexEndpointSlot {
    Stable,
    Next,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CodexEndpointSnapshot {
    pub(crate) slot: CodexEndpointSlot,
    pub(crate) endpoint: CodexEndpoint,
    pub(crate) revision: i64,
}

pub(crate) trait DescribesCodexEndpointSnapshot {
    fn stored(&self) -> StoredCodexEndpointSnapshot;
    fn from_stored(stored: &StoredCodexEndpointSnapshot) -> Self
    where
        Self: Sized;
    fn display_name(&self) -> String;
}

impl DescribesCodexEndpointSnapshot for CodexEndpointSnapshot {
    fn stored(&self) -> StoredCodexEndpointSnapshot {
        StoredCodexEndpointSnapshot {
            codex_endpoint_slot: match self.slot {
                CodexEndpointSlot::Stable => StoredCodexEndpointSlot::Stable,
                CodexEndpointSlot::Next => StoredCodexEndpointSlot::Next,
            },
            codex_endpoint: flow_ethos::CodexEndpoint {
                client_path: flow_ethos::ClientPath(
                    self.endpoint.client_path.to_string_lossy().into_owned(),
                ),
                home: flow_ethos::Home(self.endpoint.home.to_string_lossy().into_owned()),
                control_socket_path: flow_ethos::ControlSocketPath(self.endpoint.socket.clone()),
                model_name_vector: self
                    .endpoint
                    .model_names
                    .iter()
                    .cloned()
                    .map(flow_ethos::ModelName)
                    .collect(),
            },
            transcript_root: crate::generated::memory::TranscriptRoot(
                self.endpoint.transcript_root.to_string_lossy().into_owned(),
            ),
            codex_endpoint_snapshot_revision: CodexEndpointSnapshotRevision(self.revision),
        }
    }

    fn from_stored(stored: &StoredCodexEndpointSnapshot) -> Self {
        let configuration = &stored.codex_endpoint;
        let home = PathBuf::from(&configuration.home.0);
        Self {
            slot: match stored.codex_endpoint_slot {
                StoredCodexEndpointSlot::Stable => CodexEndpointSlot::Stable,
                StoredCodexEndpointSlot::Next => CodexEndpointSlot::Next,
            },
            endpoint: CodexEndpoint {
                client_path: PathBuf::from(&configuration.client_path.0),
                home,
                socket: configuration.control_socket_path.0.clone(),
                transcript_root: PathBuf::from(&stored.transcript_root.0),
                model_names: configuration
                    .model_name_vector
                    .iter()
                    .map(|model| model.0.clone())
                    .collect(),
            },
            revision: stored.codex_endpoint_snapshot_revision.0,
        }
    }

    fn display_name(&self) -> String {
        let slot = match self.slot {
            CodexEndpointSlot::Stable => "stable",
            CodexEndpointSlot::Next => "next",
        };
        format!("Codex {slot} endpoint ({})", self.endpoint.socket)
    }
}

impl EngineRecord for CodexEndpointAffinity {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(match &self.codex_affinity_owner {
            CodexAffinityOwner::Flow(flow_id) => format!("flow:{}", flow_id.0),
            CodexAffinityOwner::Launch(launch_request_id) => {
                format!("launch:{}", launch_request_id.0)
            }
        })
    }
}

impl EngineRecord for CodexEndpointConfigurationRevision {
    fn record_key(&self) -> RecordKey {
        RecordKey::new("codex-endpoints")
    }
}

pub(crate) trait DescribesCodexAffinityTable {
    fn descriptor() -> TableDescriptor<CodexEndpointAffinity>;
}

impl DescribesCodexAffinityTable for CodexEndpointAffinity {
    fn descriptor() -> TableDescriptor<CodexEndpointAffinity> {
        TableDescriptor::new(
            AFFINITY_TABLE_NAME,
            FamilyName::new(AFFINITY_FAMILY),
            SchemaHash::for_label(AFFINITY_SCHEMA),
        )
    }
}

pub(crate) trait DescribesCodexEndpointRevisionTable {
    fn descriptor() -> TableDescriptor<CodexEndpointConfigurationRevision>;
}

impl DescribesCodexEndpointRevisionTable for CodexEndpointConfigurationRevision {
    fn descriptor() -> TableDescriptor<CodexEndpointConfigurationRevision> {
        TableDescriptor::new(
            REVISION_TABLE_NAME,
            FamilyName::new(REVISION_FAMILY),
            SchemaHash::for_label(REVISION_SCHEMA),
        )
    }
}

pub(crate) trait WitnessesCodexEndpoint {
    fn witness_endpoint(&self, thread: &str, revision: i64) -> Option<CodexEndpointSnapshot>;
}

impl WitnessesCodexEndpoint for CodexEndpoints {
    /// The rollout root is the witness of the endpoint's native thread.
    /// Candidate filenames only narrow the scan; session metadata confirms it.
    fn witness_endpoint(&self, thread: &str, revision: i64) -> Option<CodexEndpointSnapshot> {
        use crate::herdr::launch::{NamesCodexThread, ReadsLaunchFiles};
        use std::io::BufRead;

        if thread.is_empty() {
            return None;
        }
        let mut matches = Vec::new();
        for (slot, endpoint) in [
            (CodexEndpointSlot::Stable, &self.stable),
            (CodexEndpointSlot::Next, &self.next),
        ] {
            let root = endpoint.transcript_root.canonicalize().ok()?;
            if !root.is_dir() {
                return None;
            }
            let mut candidates = Vec::new();
            root.as_path()
                .collect_native_transcripts(
                    thread,
                    &signal_flow::HarnessKind::Codex,
                    0,
                    &mut candidates,
                )
                .ok()?;
            let mut authenticated = 0;
            for path in candidates {
                let mut first = String::new();
                let bytes = std::fs::File::open(path)
                    .map(std::io::BufReader::new)
                    .and_then(|mut reader| reader.read_line(&mut first))
                    .ok()?;
                if bytes == 0 {
                    return None;
                }
                let row = serde_json::from_str::<serde_json::Value>(&first).ok()?;
                if row.names_thread(thread) {
                    authenticated += 1;
                }
            }
            if authenticated > 1 {
                return None;
            }
            if authenticated == 1 {
                matches.push(CodexEndpointSnapshot {
                    slot,
                    endpoint: endpoint.clone(),
                    revision,
                });
            }
        }
        match matches.as_slice() {
            [snapshot] => Some(snapshot.clone()),
            _ => None,
        }
    }
}

pub(crate) trait StoresCodexAffinities {
    fn bound_snapshot(affinity: &CodexEndpointAffinity) -> Option<CodexEndpointSnapshot>;
    fn affinity_record(
        &self,
        owner: &CodexAffinityOwner,
    ) -> Result<Option<CodexEndpointAffinity>, StoreError>;
    fn record_affinity(
        &self,
        owner: CodexAffinityOwner,
        snapshot: Option<&CodexEndpointSnapshot>,
    ) -> Result<bool, StoreError>;
    fn ensure_registered_codex_affinity(
        &self,
        node: &signal_flow::FlowNode,
    ) -> Result<(), StoreError>;
    fn codex_endpoint_revision(&self) -> Result<i64, StoreError>;
    fn set_codex_endpoint_revision(&self, revision: i64) -> Result<(), StoreError>;
    fn codex_affinity_for_flow(
        &self,
        flow_id: &str,
    ) -> Result<Option<CodexEndpointAffinity>, StoreError>;
    fn codex_affinity_for_launch(
        &self,
        launch_request_id: &str,
    ) -> Result<Option<CodexEndpointAffinity>, StoreError>;
    fn codex_snapshot_for_flow(
        &self,
        flow_id: &str,
    ) -> Result<Option<CodexEndpointSnapshot>, StoreError>;
    fn codex_snapshot_for_launch(
        &self,
        launch_request_id: &str,
    ) -> Result<Option<CodexEndpointSnapshot>, StoreError>;
    fn record_flow_codex_affinity(
        &self,
        flow_id: &str,
        snapshot: Option<&CodexEndpointSnapshot>,
    ) -> Result<bool, StoreError>;
    fn record_launch_codex_affinity(
        &self,
        launch_request_id: &str,
        snapshot: Option<&CodexEndpointSnapshot>,
    ) -> Result<bool, StoreError>;
    fn migrate_codex_affinities(
        &self,
        endpoints: Option<&CodexEndpoints>,
    ) -> Result<(), StoreError>;
}

impl StoresCodexAffinities for FlowStore {
    fn bound_snapshot(affinity: &CodexEndpointAffinity) -> Option<CodexEndpointSnapshot> {
        match &affinity.codex_affinity_state {
            CodexAffinityState::Bound(snapshot) => {
                Some(CodexEndpointSnapshot::from_stored(snapshot))
            }
            CodexAffinityState::Unbound => None,
        }
    }

    fn affinity_record(
        &self,
        owner: &CodexAffinityOwner,
    ) -> Result<Option<CodexEndpointAffinity>, StoreError> {
        let key = match owner {
            CodexAffinityOwner::Flow(flow) => format!("flow:{}", flow.0),
            CodexAffinityOwner::Launch(launch) => format!("launch:{}", launch.0),
        };
        let records = self
            .engine
            .match_records(QueryPlan::key(self.codex_affinities, RecordKey::new(key)))?
            .records()
            .to_vec();
        match records.as_slice() {
            [] => Ok(None),
            [affinity] => Ok(Some(affinity.clone())),
            _ => Err(StoreError::StateInvariant),
        }
    }

    fn record_affinity(
        &self,
        owner: CodexAffinityOwner,
        snapshot: Option<&CodexEndpointSnapshot>,
    ) -> Result<bool, StoreError> {
        let state = snapshot.map_or(CodexAffinityState::Unbound, |snapshot| {
            CodexAffinityState::Bound(snapshot.stored())
        });
        let declared = CodexEndpointAffinity {
            codex_affinity_owner: owner,
            codex_affinity_state: state,
        };
        let existing = self.affinity_record(&declared.codex_affinity_owner)?;
        match existing {
            Some(held) => Ok(held == declared),
            None => {
                self.engine
                    .assert(Assertion::new(self.codex_affinities, declared))?;
                Ok(true)
            }
        }
    }

    fn ensure_registered_codex_affinity(
        &self,
        node: &signal_flow::FlowNode,
    ) -> Result<(), StoreError> {
        if node.harness_kind != signal_flow::HarnessKind::Codex
            || self.codex_affinity_for_flow(&node.flow_id.0)?.is_some()
        {
            return Ok(());
        }
        let inherited = self
            .thread_launch(&node.session_id.0)?
            .map(|launch| self.codex_affinity_for_launch(&launch))
            .transpose()?
            .flatten();
        let snapshot = inherited.as_ref().and_then(Self::bound_snapshot);
        if !self.record_flow_codex_affinity(&node.flow_id.0, snapshot.as_ref())? {
            return Err(StoreError::StateInvariant);
        }
        Ok(())
    }

    fn codex_endpoint_revision(&self) -> Result<i64, StoreError> {
        let records = self
            .engine
            .match_records(QueryPlan::key(
                self.meta_configuration_tables.codex_endpoint_revision,
                RecordKey::new("codex-endpoints"),
            ))?
            .records()
            .to_vec();
        match records.as_slice() {
            [] => Ok(1),
            [revision] if revision.codex_endpoint_configuration_generation.0 > 0 => {
                Ok(revision.codex_endpoint_configuration_generation.0)
            }
            _ => Err(StoreError::StateInvariant),
        }
    }

    fn set_codex_endpoint_revision(&self, revision: i64) -> Result<(), StoreError> {
        if revision <= 0 {
            return Err(StoreError::StateInvariant);
        }
        let current = self
            .engine
            .match_records(QueryPlan::key(
                self.meta_configuration_tables.codex_endpoint_revision,
                RecordKey::new("codex-endpoints"),
            ))?
            .records()
            .to_vec();
        let value = CodexEndpointConfigurationRevision {
            codex_endpoint_configuration_generation: CodexEndpointConfigurationGeneration(revision),
        };
        match current.as_slice() {
            [] => {
                self.engine.assert(Assertion::new(
                    self.meta_configuration_tables.codex_endpoint_revision,
                    value,
                ))?;
            }
            [held] if held.codex_endpoint_configuration_generation.0 == revision => return Ok(()),
            [_] => {
                self.engine.mutate_keyed(sema_engine::KeyedMutation::new(
                    self.meta_configuration_tables.codex_endpoint_revision,
                    RecordKey::new("codex-endpoints"),
                    value,
                ))?;
            }
            _ => return Err(StoreError::StateInvariant),
        }
        Ok(())
    }

    fn codex_affinity_for_flow(
        &self,
        flow_id: &str,
    ) -> Result<Option<CodexEndpointAffinity>, StoreError> {
        self.affinity_record(&CodexAffinityOwner::Flow(flow_ethos::FlowId(
            flow_id.to_owned(),
        )))
    }

    fn codex_affinity_for_launch(
        &self,
        launch_request_id: &str,
    ) -> Result<Option<CodexEndpointAffinity>, StoreError> {
        self.affinity_record(&CodexAffinityOwner::Launch(signal_flow::LaunchRequestId(
            launch_request_id.to_owned(),
        )))
    }

    fn codex_snapshot_for_flow(
        &self,
        flow_id: &str,
    ) -> Result<Option<CodexEndpointSnapshot>, StoreError> {
        Ok(self
            .codex_affinity_for_flow(flow_id)?
            .as_ref()
            .and_then(Self::bound_snapshot))
    }

    fn codex_snapshot_for_launch(
        &self,
        launch_request_id: &str,
    ) -> Result<Option<CodexEndpointSnapshot>, StoreError> {
        Ok(self
            .codex_affinity_for_launch(launch_request_id)?
            .as_ref()
            .and_then(Self::bound_snapshot))
    }

    fn record_flow_codex_affinity(
        &self,
        flow_id: &str,
        snapshot: Option<&CodexEndpointSnapshot>,
    ) -> Result<bool, StoreError> {
        self.record_affinity(
            CodexAffinityOwner::Flow(flow_ethos::FlowId(flow_id.to_owned())),
            snapshot,
        )
    }

    fn record_launch_codex_affinity(
        &self,
        launch_request_id: &str,
        snapshot: Option<&CodexEndpointSnapshot>,
    ) -> Result<bool, StoreError> {
        self.record_affinity(
            CodexAffinityOwner::Launch(signal_flow::LaunchRequestId(launch_request_id.to_owned())),
            snapshot,
        )
    }

    fn migrate_codex_affinities(
        &self,
        endpoints: Option<&CodexEndpoints>,
    ) -> Result<(), StoreError> {
        let revision = self.codex_endpoint_revision()?;
        for node in self.flow_nodes()? {
            if node.harness_kind != signal_flow::HarnessKind::Codex
                || self.codex_affinity_for_flow(&node.flow_id.0)?.is_some()
            {
                continue;
            }
            let inherited = self
                .thread_launch(&node.session_id.0)?
                .map(|launch| self.codex_affinity_for_launch(&launch))
                .transpose()?
                .flatten();
            if let Some(affinity) = inherited {
                let snapshot = Self::bound_snapshot(&affinity);
                self.record_flow_codex_affinity(&node.flow_id.0, snapshot.as_ref())?;
            } else {
                let snapshot = endpoints
                    .and_then(|endpoints| endpoints.witness_endpoint(&node.session_id.0, revision));
                self.record_flow_codex_affinity(&node.flow_id.0, snapshot.as_ref())?;
            }
        }
        for opened in self.opened_threads()? {
            let launch = opened.launch_request_id.0;
            if self.codex_affinity_for_launch(&launch)?.is_some() {
                continue;
            }
            let snapshot = endpoints.and_then(|endpoints| {
                endpoints.witness_endpoint(&opened.native_session_id.0, revision)
            });
            self.record_launch_codex_affinity(&launch, snapshot.as_ref())?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{CodexEndpointSlot, WitnessesCodexEndpoint};
    use crate::codex::{CodexEndpoint, CodexEndpoints, RandomNonce};
    use std::{collections::BTreeSet, path::Path, sync::Arc, time::Duration};

    const THREAD: &str = "01a0b22c-e24f-7452-9940-64490878680f";

    fn endpoints(stable_root: &Path, next_root: &Path) -> CodexEndpoints {
        let endpoint = |root: &Path, client: &str, model: &str| CodexEndpoint {
            client_path: client.into(),
            home: root.parent().expect("home parent").into(),
            socket: root
                .parent()
                .expect("home parent")
                .join("app-server-control/app-server-control.sock")
                .to_string_lossy()
                .into_owned(),
            transcript_root: root.into(),
            model_names: BTreeSet::from([model.into()]),
        };
        CodexEndpoints {
            stable: endpoint(stable_root, "/stable/codex", "stable-model"),
            next: endpoint(next_root, "/next/codex", "next-model"),
            timeout: Duration::from_secs(1),
            workspace_root: "/workspace".into(),
            nonces: Arc::new(RandomNonce),
        }
    }

    fn rollout(root: &Path, file_id: &str, metadata_id: &str) {
        std::fs::write(
            root.join(format!("rollout-{file_id}.jsonl")),
            format!("{{\"type\":\"session_meta\",\"payload\":{{\"id\":\"{metadata_id}\"}}}}\n"),
        )
        .expect("write test rollout");
    }

    #[test]
    fn affinity_witness_requires_unique_authenticated_rollout_root() {
        let roots = tempfile::tempdir().expect("roots");
        let stable = roots.path().join("stable/sessions");
        let next = roots.path().join("next/sessions");
        std::fs::create_dir_all(&stable).expect("stable root");
        std::fs::create_dir_all(&next).expect("next root");
        rollout(&stable, THREAD, THREAD);

        let snapshot = endpoints(&stable, &next)
            .witness_endpoint(THREAD, 9)
            .expect("unique authenticated witness");
        assert_eq!(snapshot.slot, CodexEndpointSlot::Stable);
        assert_eq!(snapshot.revision, 9);
        assert_eq!(snapshot.endpoint.transcript_root, stable);
    }

    #[test]
    fn affinity_witness_rejects_filename_only_identity_and_missing_roots() {
        let roots = tempfile::tempdir().expect("roots");
        let stable = roots.path().join("stable/sessions");
        let next = roots.path().join("next/sessions");
        std::fs::create_dir_all(&stable).expect("stable root");
        std::fs::create_dir_all(&next).expect("next root");
        rollout(&stable, THREAD, "another-thread");
        assert!(
            endpoints(&stable, &next)
                .witness_endpoint(THREAD, 1)
                .is_none()
        );

        std::fs::remove_file(stable.join(format!("rollout-{THREAD}.jsonl")))
            .expect("remove candidate");
        assert!(
            endpoints(&stable, &next)
                .witness_endpoint(THREAD, 1)
                .is_none()
        );
    }

    #[test]
    fn affinity_witness_rejects_ambiguous_rollout_roots() {
        let roots = tempfile::tempdir().expect("roots");
        let stable = roots.path().join("stable/sessions");
        let next = roots.path().join("next/sessions");
        std::fs::create_dir_all(&stable).expect("stable root");
        std::fs::create_dir_all(&next).expect("next root");
        rollout(&stable, THREAD, THREAD);
        rollout(&next, THREAD, THREAD);

        assert!(
            endpoints(&stable, &next)
                .witness_endpoint(THREAD, 1)
                .is_none()
        );
    }
}
