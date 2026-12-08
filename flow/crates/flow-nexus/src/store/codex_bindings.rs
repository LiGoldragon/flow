//! The read-only local handoff to a shared Codex MCP. There is no RPC
//! carrying the native thread ID. The MCP opens the view afresh for each
//! call and matches the full, untouched thread ID.

use super::writer_version::StampsWrites as _;
use super::{FlowStore, NamesLiveFlow, QueryPlan, StoreError};
use sema_engine::AtomicCommit;
use signal_flow::HarnessKind;
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    sync::Mutex,
};

const CODEX_BINDINGS_FILE: &str = "flow-mcp-codex-bindings.json";

pub(super) struct CodexBindingView(PathBuf);

trait MaintainsCodexBindingView {
    fn withdraw(&self) -> io::Result<()>;
    fn publish(&self, store: &FlowStore) -> Result<(), StoreError>;
}

impl MaintainsCodexBindingView for CodexBindingView {
    fn withdraw(&self) -> io::Result<()> {
        match fs::remove_file(&self.0) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error),
        }
    }

    fn publish(&self, store: &FlowStore) -> Result<(), StoreError> {
        let snapshot = store.engine.match_records(QueryPlan::all(store.flows))?;
        let mut eligible = Vec::new();
        for flow in snapshot.records() {
            if !super::ChecksStartup::disputed_claim(store, &flow.flow_id.0)? {
                eligible.push(flow);
            }
        }
        let mut pairs = eligible
            .into_iter()
            .filter(|flow| flow.harness_kind == HarnessKind::Codex && flow.flow_lifecycle.is_live())
            .filter_map(|flow| {
                let native = &flow.session_id_option.as_ref()?.0;
                (!native.is_empty()).then_some((native, &flow.flow_id.0))
            })
            .collect::<Vec<_>>();
        // Keep duplicates: ambiguity must never collapse to first/last wins.
        pairs.sort_unstable();
        let parent = self.0.parent().ok_or(StoreError::InvalidStorePath)?;
        let mut staged =
            tempfile::NamedTempFile::new_in(parent).map_err(StoreError::CodexBindingView)?;
        serde_json::to_writer(&mut staged, &pairs)
            .map_err(|error| StoreError::CodexBindingView(error.into()))?;
        staged.flush().map_err(StoreError::CodexBindingView)?;
        staged
            .persist(&self.0)
            .map_err(|error| StoreError::CodexBindingView(error.error))?;
        Ok(())
    }
}

impl Drop for CodexBindingView {
    fn drop(&mut self) {
        let _ = self.withdraw();
    }
}

pub(crate) trait PublishesCodexBindings: Sized {
    fn with_codex_binding_view(self, runtime: &Path) -> Result<Self, StoreError>;
    fn commit_flow_bindings(&self, commit: AtomicCommit) -> Result<(), StoreError>;
    fn with_flow_binding_write<T>(
        &self,
        write: impl FnOnce() -> Result<T, sema_engine::Error>,
    ) -> Result<T, StoreError>;
}

impl PublishesCodexBindings for FlowStore {
    fn with_codex_binding_view(mut self, runtime: &Path) -> Result<Self, StoreError> {
        let view = CodexBindingView(runtime.join(CODEX_BINDINGS_FILE));
        // We already own the Store writer. Unpublish any view left by a
        // crash before any entrance is served.
        view.withdraw().map_err(StoreError::CodexBindingView)?;
        view.publish(&self)?;
        self.codex_bindings = Some(Mutex::new(view));
        Ok(self)
    }

    fn commit_flow_bindings(&self, commit: AtomicCommit) -> Result<(), StoreError> {
        self.with_flow_binding_write(|| self.engine.commit_atomic(commit))?;
        Ok(())
    }

    fn with_flow_binding_write<T>(
        &self,
        write: impl FnOnce() -> Result<T, sema_engine::Error>,
    ) -> Result<T, StoreError> {
        let Some(view) = &self.codex_bindings else {
            return write().map_err(Into::into);
        };
        let view = view.lock().map_err(|_| StoreError::StateInvariant)?;
        // Fail closed, even between commit and publication. A reader that
        // already opened the old file observed the previous snapshot.
        view.withdraw().map_err(StoreError::CodexBindingView)?;
        let result = write();
        // A Store error may come from after commit; rebuild only from the
        // committed records, never from a saved view. A publication error
        // leaves the pathname absent and must not misreport a durable write.
        if let Err(error) = view.publish(self) {
            eprintln!("flow-nexus: {error}");
        }
        result.map_err(Into::into)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{
        OpensFlowStore, ReadsFlowStore, RecordsFlowLifecycle, RegistersFlowIdentity,
    };
    use signal_flow::{
        EndpointSelection, FlowId, FlowLifecycle, FlowNode, HerdrRoute, HerdrRouteSelection,
        Origin, SessionId,
    };

    fn node(id: &str, native: &str) -> FlowNode {
        FlowNode {
            flow_id: FlowId(id.into()),
            session_id: SessionId(native.into()),
            harness_kind: HarnessKind::Codex,
            endpoint_selection: EndpointSelection::Unavailable,
            herdr_route_selection: HerdrRouteSelection::Available(HerdrRoute {
                herdr_session_name: signal_flow::HerdrSessionName("fixture".into()),
                herdr_agent_name: signal_flow::HerdrAgentName("fixture".into()),
                herdr_pane_id: signal_flow::HerdrPaneId(format!("pane-{id}")),
                herdr_terminal_id: signal_flow::HerdrTerminalId(format!("terminal-{id}")),
            }),
            origin: Origin::Unbound,
            flow_lifecycle: FlowLifecycle::Active,
        }
    }

    #[test]
    fn codex_binding_view_is_exact_and_never_publishes_old_rows_after_a_write() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join(CODEX_BINDINGS_FILE);
        let read = || {
            let bytes = fs::read(&path).expect("view published");
            serde_json::from_slice::<Vec<(String, String)>>(&bytes).unwrap()
        };
        let store = FlowStore::open(&directory.path().join("flow.sema"))
            .unwrap()
            .with_codex_binding_view(directory.path())
            .unwrap();
        assert!(read().is_empty());
        let native = "019ad2f1-7c3e-7000-8a1b-c2d3e4f5a6b7";
        let other = "019ad2f1-7c3e-7000-8a1c-c2d3e4f5a6b7";
        store.register_flow(node("d3e4f5", native)).unwrap();
        store.register_flow(node("d3e4f5a", other)).unwrap();
        assert_eq!(
            read(),
            [
                (native.into(), "d3e4f5".into()),
                (other.into(), "d3e4f5a".into())
            ]
        );
        store.register_flow(node("d3e4f5b", native)).unwrap();
        assert_eq!(read().iter().filter(|(id, _)| id == native).count(), 2);
        // Exercise the actual write boundary: nothing can open the previous
        // file while a flow write is in flight; publication waits for a scan.
        store
            .with_flow_binding_write(|| {
                assert_eq!(fs::read(&path).unwrap_err().kind(), io::ErrorKind::NotFound);
                let mut old = store.flow("d3e4f5").unwrap().unwrap();
                old.flow_lifecycle = FlowLifecycle::Exited;
                store
                    .engine
                    .commit_atomic(store.engine.begin_atomic_commit().mutate(store.flows, old))?;
                assert_eq!(fs::read(&path).unwrap_err().kind(), io::ErrorKind::NotFound);
                Ok(())
            })
            .unwrap();
        assert_eq!(
            read(),
            [
                (native.into(), "d3e4f5b".into()),
                (other.into(), "d3e4f5a".into())
            ]
        );
        store.record_stopped("d3e4f5b").unwrap();
        assert_eq!(read(), [(other.into(), "d3e4f5a".into())]);
        drop(store);
        assert!(!path.exists());
    }
}
