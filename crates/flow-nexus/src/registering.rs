//! Read the running seat without opening a harness, writing a claim, or
//! asking a predecessor to participate in its transfer.

use crate::{
    RunningNexus,
    binding::{ReadsProcessIdentity, VerifiesAdoptedSeat},
    caller::KnowsHerdrServers,
    codex::SelectsCodexEndpoint,
    herdr::{FindsExistingClaim, ReadsHerdrPanes},
    live::HoldsLiveValue,
    sending::{ReadsClaudeSeat, RoutesAgent},
    socket_link::{ExistingSocketLink, ObservesSocketLinks, RetargetsExistingLink},
    store::{NamesConfiguredModel, socket_links::ConfiguresSocketLinks},
    title::{ShowsNativeTitle, TitlesFlow},
};
use meta_signal_flow::{FlowBinding, ProcessIdentity, Session};
use signal_flow::{Address, FlowNode, HarnessKind};

pub(crate) struct ObservedRegistration {
    pub(crate) binding: FlowBinding,
    pub(crate) node: FlowNode,
    pub(crate) link: ExistingSocketLink,
}

pub(crate) trait ObservesRegistration {
    fn observe_registration(
        &self,
        address: &Address,
        session: &Session,
    ) -> Result<ObservedRegistration, String>;

    fn registration_seat(
        &self,
        address: &Address,
        session: &Session,
        flow_id: signal_flow::FlowId,
        harness: HarnessKind,
    ) -> Result<(FlowBinding, FlowNode), String>;
}

impl ObservesRegistration for RunningNexus {
    fn observe_registration(
        &self,
        address: &Address,
        session: &Session,
    ) -> Result<ObservedRegistration, String> {
        let (alias, harness) = self
            .herdr
            .existing_claim(&session.0)
            .map_err(|error| error.to_string())?
            .ok_or("no existing FlowId claim for the exact native session")?;
        let link = self
            .store
            .launch_sockets()
            .map_err(|error| error.to_string())?
            .existing_link(&alias)
            .map_err(|error| format!("the claimed flow has no readable socket link: {error}"))?;
        let (binding, node) = self.registration_seat(address, session, alias, harness)?;
        Ok(ObservedRegistration {
            binding,
            node,
            link,
        })
    }

    fn registration_seat(
        &self,
        address: &Address,
        session: &Session,
        flow_id: signal_flow::FlowId,
        harness: HarnessKind,
    ) -> Result<(FlowBinding, FlowNode), String> {
        use crate::herdr::launch::NamesHerdrHarness;
        let model = self
            .store
            .configured_model(address)
            .map_err(|error| error.to_string())?
            .ok_or("the address's native model is not configured")?;
        let title = address
            .native_title(&flow_id.0)
            .map_err(|error| error.to_string())?;
        let servers = self
            .herdr
            .herdr_sessions()
            .ok_or("configured Herdr is unreadable")?;
        let mut shown = None;
        for server in servers {
            let snapshot = self
                .herdr
                .session_snapshot(&server.name)
                .ok_or("Herdr snapshot is unreadable")?;
            let agents = snapshot
                .pointer("/result/snapshot/agents")
                .and_then(serde_json::Value::as_array)
                .ok_or("Herdr snapshot does not name its agents")?;
            for agent in agents {
                if agent.get("agent").and_then(serde_json::Value::as_str)
                    != Some(harness.expected_harness())
                {
                    continue;
                }
                let route = agent.agent_route(&server.name);
                if route.herdr_pane_id.0.is_empty()
                    || self
                        .herdr
                        .pane_label(&server.name, &route.herdr_pane_id.0)
                        .as_deref()
                        != Some(title.as_str())
                {
                    continue;
                }
                if shown.is_some() {
                    return Err("the address and alias name more than one Herdr pane".into());
                }
                shown = Some((route, agent.clone()));
            }
        }
        let (route, agent) = shown.ok_or("no Herdr pane corroborates the address and alias")?;
        let text = |field: &str| {
            agent
                .get(field)
                .and_then(serde_json::Value::as_str)
                .filter(|value| !value.is_empty())
                .ok_or_else(|| format!("Herdr pane has no {field}"))
        };
        let reported = agent
            .pointer("/agent_session/value")
            .and_then(serde_json::Value::as_str);
        if reported.is_some_and(|reported| reported != session.0) {
            return Err("Herdr pane reports a different native session".into());
        }
        let mut endpoint = signal_flow::EndpointSelection::Unavailable;
        let pid = match &harness {
            HarnessKind::Claude => {
                let (pid, exact) = self
                    .claude_process(&route, reported)
                    .ok_or("no exact live Claude process in the pane")?;
                if exact != session.0 {
                    return Err("the live Claude process has a different native session".into());
                }
                pid
            }
            HarnessKind::Codex => {
                let foreground = self
                    .herdr
                    .foreground_processes(&route)
                    .ok_or("pane foreground is unreadable")?;
                let mut matching = foreground.iter().filter(|process| {
                    process
                        .arguments
                        .windows(2)
                        .any(|pair| pair[0] == "resume" && pair[1] == session.0)
                });
                let process = matching
                    .next()
                    .ok_or("no Codex foreground process resumes the exact thread")?;
                if matching.next().is_some() {
                    return Err("more than one foreground process resumes the exact thread".into());
                }
                let endpoints = self.codex_endpoints.current();
                let configured = endpoints
                    .endpoint_for(&model)
                    .map_err(|error| error.to_string())?;
                let remote = format!("unix://{}", configured.socket);
                let mut selected = process
                    .arguments
                    .windows(2)
                    .filter(|pair| pair[0] == "--remote");
                if selected.next().is_none_or(|pair| pair[1] != remote) || selected.next().is_some()
                {
                    return Err("the exact Codex pane does not name the configured endpoint".into());
                }
                endpoint = signal_flow::EndpointSelection::Available(signal_flow::Available_Data {
                    endpoint_path: signal_flow::EndpointPath(configured.socket.clone()),
                    route_readiness: signal_flow::RouteReadiness::Ready,
                });
                process.process_id
            }
        };
        let process_identity =
            ProcessIdentity::of(pid).ok_or("the pane process identity is unreadable")?;
        let directory =
            std::fs::canonicalize(format!("/proc/{pid}/cwd")).map_err(|error| error.to_string())?;
        let directory = directory
            .to_str()
            .ok_or("the pane process directory is not UTF-8")?;
        let binding = FlowBinding {
            flow_id,
            aspect: address.aspect.clone(),
            model_name: signal_flow::ModelName(model),
            harness_kind: harness,
            native_session_id: signal_flow::NativeSessionId(session.0.clone()),
            herdr_workspace_id: signal_flow::HerdrWorkspaceId(text("workspace_id")?.into()),
            herdr_pane_id: route.herdr_pane_id,
            herdr_tab_id: meta_signal_flow::HerdrTabId(text("tab_id")?.into()),
            herdr_terminal_id: route.herdr_terminal_id,
            herdr_agent_name: route.herdr_agent_name,
            process_identity,
            working_directory: meta_signal_flow::WorkingDirectory(directory.into()),
        };
        let mut node = self
            .verified_seat_node(&route.herdr_session_name.0, address, &binding)
            .map_err(|refusal| {
                format!("the exact native pane could not be verified: {refusal:?}")
            })?;
        node.endpoint_selection = endpoint;
        Ok((binding, node))
    }
}

pub(crate) trait RegistersRunningSession {
    fn register_running_session(
        &self,
        address: &Address,
        session: &Session,
    ) -> meta_signal_flow::Output;
}

impl RegistersRunningSession for RunningNexus {
    fn register_running_session(
        &self,
        address: &Address,
        session: &Session,
    ) -> meta_signal_flow::Output {
        use crate::store::registration::RecordsRegistration;
        use meta_signal_flow::{Output, Refused_Data, StoreFailure};
        let registered = (|| {
            let mut observed = self.observe_registration(address, session)?;
            let _turn = self
                .dispatch_gate
                .lock()
                .unwrap_or_else(|error| error.into_inner());
            let current = self
                .store
                .launch_sockets()
                .map_err(|error| error.to_string())?
                .existing_link(&observed.node.flow_id)
                .map_err(|error| error.to_string())?;
            if current != observed.link {
                return Err("the exact socket link changed during native observation".into());
            }
            observed.link = current;
            self.store
                .record_and_retarget(address, observed, &self.herdr.ordinary_socket)
        })();
        match registered {
            Ok(id) => Output::Registered(id),
            Err(error) => Output::Refused(Refused_Data::StoreRefused(StoreFailure(error))),
        }
    }
}

pub(crate) trait ObservesForeignRegistration {
    /// A foreign target is custody evidence for a local binding, not a
    /// request to stop a harness or to wait on the effect already using it.
    fn observes_foreign_registration(
        &self,
        address: &Address,
    ) -> Result<bool, crate::store::StoreError>;
    /// A native effect naming a specific historical flow (a reap) needs
    /// that flow's link, not the current recipient's link.
    fn observes_foreign_flow(
        &self,
        address: &Address,
        flow_id: &signal_flow::FlowId,
    ) -> Result<bool, crate::store::StoreError>;
}

impl ObservesForeignRegistration for RunningNexus {
    fn observes_foreign_registration(
        &self,
        address: &Address,
    ) -> Result<bool, crate::store::StoreError> {
        use crate::store::registration::WithdrawsLocalRegistration;
        let sockets = self.store.launch_sockets()?;
        if sockets.directory.is_none() {
            return Ok(false);
        }
        self.store.withdraw_if_foreign(address, |flow_id| {
            sockets
                .existing_link(flow_id)
                .is_ok_and(|link| link.target() != self.herdr.ordinary_socket)
        })
    }

    fn observes_foreign_flow(
        &self,
        address: &Address,
        flow_id: &signal_flow::FlowId,
    ) -> Result<bool, crate::store::StoreError> {
        use crate::store::registration::WithdrawsLocalRegistration;
        let sockets = self.store.launch_sockets()?;
        let foreign = sockets
            .existing_link(flow_id)
            .is_ok_and(|link| link.target() != self.herdr.ordinary_socket);
        if foreign {
            // Withdraw the receiving record only if it is this exact flow.
            // A historical reap never displaces its unrelated successor.
            self.store.withdraw_if_foreign(address, |id| id == flow_id)?;
        }
        Ok(foreign)
    }
}
