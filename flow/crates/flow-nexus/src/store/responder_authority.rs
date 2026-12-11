//! An explicit adoption authorizes a responder for this binding, not for
//! every incarnation of its FlowId. This running family starts empty.
use super::{metaflow::SleepsMetaflows, *};
use sema_engine::AtomicCommit;

pub(super) const TABLE: &str = "flow_nexus_codex_responder_authority";
pub(super) const FAMILY: &str = "flow-nexus-codex-responder-authority";
pub(super) const SCHEMA: &str = "flow-nexus-codex-responder-authority-v3";

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq)]
pub(crate) struct ResponderAuthority {
    pub(super) flow_id: signal_flow::FlowId,
    pub(super) faculty: Faculty,
    pub(super) generation: Generation,
    pub(super) role: CallerIdentity,
    pub(super) route: signal_flow::HerdrRoute,
    pub(super) process: NativeOwnerProof,
    pub(super) endpoint: signal_flow::EndpointPath,
}

impl EngineRecord for ResponderAuthority {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.flow_id.0.clone())
    }
}

impl MemoryDefinition for ResponderAuthority {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(3)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(SCHEMA)
    }
}

pub(super) trait DescribesResponderAuthority {
    fn descriptor() -> TableDescriptor<ResponderAuthority>;
}

impl DescribesResponderAuthority for ResponderAuthority {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            TableName::new(TABLE),
            FamilyName::new(FAMILY),
            SchemaHash::for_label(SCHEMA),
        )
    }
}

pub(super) trait StagesResponderAuthority {
    fn responder_authority(&self, id: &str) -> Result<Option<ResponderAuthority>, StoreError>;
    fn stage_authority_revocation(
        &self,
        commit: AtomicCommit,
        id: &str,
    ) -> Result<AtomicCommit, StoreError>;
}

impl StagesResponderAuthority for FlowStore {
    fn responder_authority(&self, id: &str) -> Result<Option<ResponderAuthority>, StoreError> {
        let matches = self.engine.match_records(QueryPlan::key(
            self.codex_responder_authority,
            RecordKey::new(id),
        ))?;
        match matches.records() {
            [] => Ok(None),
            [grant] => Ok(Some(grant.clone())),
            _ => Err(StoreError::StateInvariant),
        }
    }

    fn stage_authority_revocation(
        &self,
        commit: AtomicCommit,
        id: &str,
    ) -> Result<AtomicCommit, StoreError> {
        Ok(if self.responder_authority(id)?.is_some() {
            commit.retract(self.codex_responder_authority, RecordKey::new(id))
        } else {
            commit
        })
    }
}

pub(crate) trait KnowsCodexResponderAuthority {
    fn codex_responder_authorized(
        &self,
        node: &FlowNode,
        endpoint: &signal_flow::EndpointPath,
    ) -> Result<bool, StoreError>;
}

impl KnowsCodexResponderAuthority for FlowStore {
    fn codex_responder_authorized(
        &self,
        node: &FlowNode,
        endpoint: &signal_flow::EndpointPath,
    ) -> Result<bool, StoreError> {
        use super::opened_thread::RecordsOpenedThreads;
        use crate::generated::overriding::RecognizesInterruptedLaunches;

        let id = &node.flow_id.0;
        if node.harness_kind != HarnessKind::Codex
            || !node.flow_lifecycle.is_live()
            || node.session_id.0.is_empty()
            || self.flow_node(id)?.as_ref() != Some(node)
        {
            return Ok(false);
        }

        if let Some(process) = self.native_owner_proof(id)? {
            // An attached seat cannot borrow a historical local launch's
            // authority, even if the exact same thread moved back here.
            let Some(grant) = self.responder_authority(id)? else {
                return Ok(false);
            };
            return Ok(node.flow_lifecycle == FlowLifecycle::Active
                && grant.process == process
                && process.native_session_id.0 == node.session_id.0
                && grant.endpoint == *endpoint
                && self
                    .flow(id)?
                    .is_some_and(|flow| flow.generation == grant.generation)
                && self.role(id)?.as_ref() == Some(&grant.role)
                && self
                    .metaflow_awake_as(id)?
                    .is_some_and(|seat| seat.faculty == grant.faculty)
                && node.herdr_route_selection == HerdrRouteSelection::Available(grant.route)
                && process.current_process_state(self.native_owner_environment().as_ref())
                    == NativeOwnerState::Live);
        }

        // The native launch itself introduced the dynamic tool before the
        // first turn. Preserve its exact existing authority, not arbitrary
        // Active rows or a recycled alias disconnected from that launch.
        let Some(request) = self.thread_launch(&node.session_id.0)? else {
            return Ok(false);
        };
        let Some(attempt) = self.launch_attempt(&request)? else {
            return Ok(false);
        };
        Ok(attempt
            .native_launch_binding_option
            .as_ref()
            .is_some_and(|binding| {
                binding.flow_id == node.flow_id
                    && binding.native_session_id.0 == node.session_id.0
                    && binding.harness_kind == HarnessKind::Codex
            })
            && !self.launch_is_interrupted(attempt)?)
    }
}
