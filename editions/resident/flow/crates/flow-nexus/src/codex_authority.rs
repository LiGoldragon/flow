//! Native responder authority and read-only observation are independent.
use crate::{
    RunningNexus,
    socket_link::{ObservesSocketLinks, RetargetsExistingLink},
    store::{
        ReadsFlowRoles, StoreError, responder_authority::KnowsCodexResponderAuthority,
        socket_links::ConfiguresSocketLinks,
    },
};
use signal_flow::{EndpointPath, FlowId, FlowNode, HarnessKind};

pub(crate) trait ReadsCodexAuthority {
    fn may_resume_codex(&self, node: &FlowNode) -> Result<bool, StoreError>;
    fn may_resume_codex_at(&self, node: &FlowNode, socket: &str) -> Result<bool, StoreError>;
    fn adoption_codex_endpoint(&self, node: &FlowNode, model: &str) -> Option<EndpointPath>;
    fn codex_link_allows_local(&self, id: &FlowId) -> Result<bool, StoreError>;
}

impl ReadsCodexAuthority for RunningNexus {
    fn codex_link_allows_local(&self, id: &FlowId) -> Result<bool, StoreError> {
        let sockets = self.store.launch_sockets()?;
        if sockets.directory.is_none() {
            return Ok(true);
        }
        Ok(match sockets.existing_link(id) {
            Ok(link) => link.target() == self.herdr.ordinary_socket,
            // Legacy direct seats have no link. Its absence is not itself
            // authority; the exact launch or adoption supplies that.
            Err(error) => error.kind() == std::io::ErrorKind::NotFound,
        })
    }

    fn adoption_codex_endpoint(&self, node: &FlowNode, model: &str) -> Option<EndpointPath> {
        if node.harness_kind != HarnessKind::Codex
            || self.codex_link_allows_local(&node.flow_id).ok() != Some(true)
        {
            return None;
        }
        crate::codex::PlacesCodexThreads::flow_codex_adapter(self, &node.flow_id.0, model)
            .ok()
            .map(|adapter| EndpointPath(adapter.socket))
    }

    fn may_resume_codex(&self, node: &FlowNode) -> Result<bool, StoreError> {
        if !self.codex_link_allows_local(&node.flow_id)? {
            return Ok(false);
        }
        let Some(role) = self.store.role(&node.flow_id.0)? else {
            return Ok(false);
        };
        let Ok(adapter) = crate::codex::PlacesCodexThreads::flow_codex_adapter(
            self,
            &node.flow_id.0,
            &role.model_name.0,
        ) else {
            return Ok(false);
        };
        self.store
            .codex_responder_authorized(node, &EndpointPath(adapter.socket))
    }

    fn may_resume_codex_at(&self, node: &FlowNode, socket: &str) -> Result<bool, StoreError> {
        let Some(role) = self.store.role(&node.flow_id.0)? else {
            return Ok(false);
        };
        if !crate::codex::PlacesCodexThreads::flow_codex_adapter(
            self,
            &node.flow_id.0,
            &role.model_name.0,
        )
        .is_ok_and(|adapter| adapter.socket == socket)
        {
            return Ok(false);
        }
        if !self.codex_link_allows_local(&node.flow_id)? {
            return Ok(false);
        }
        self.store
            .codex_responder_authorized(node, &EndpointPath(socket.to_owned()))
    }
}
