//! Read the running seat without opening a harness, writing a claim, or
//! asking a predecessor to participate in its transfer.

use crate::{
    RunningNexus,
    binding::{ReadsProcessIdentity, VerifiesAdoptedSeat},
    caller::KnowsHerdrServers,
    herdr::{FindsExistingClaim, ReadsHerdrPanes},
    sending::{ReadsClaudeSeat, RoutesAgent},
    socket_link::{ExistingSocketLink, ObservesSocketLinks, RetargetsExistingLink},
    store::{
        NamesConfiguredModel, ReadsFlowRows, StoreError, registration::RecordsRegistration,
        socket_links::ConfiguresSocketLinks,
    },
};
use meta_signal_flow::{FlowBinding, ProcessIdentity, Session};
use signal_flow::{Faculty, FlowNode, HarnessKind, HerdrRoute};

pub(crate) struct ObservedRegistration {
    pub(crate) binding: FlowBinding,
    pub(crate) node: FlowNode,
    pub(crate) link: ExistingSocketLink,
}

pub(crate) trait ObservesRegistration {
    fn observe_registration(
        &self,
        faculty: &Faculty,
        session: &Session,
    ) -> Result<ObservedRegistration, String>;

    fn registration_seat(
        &self,
        faculty: &Faculty,
        session: &Session,
        flow_id: signal_flow::FlowId,
        harness: HarnessKind,
    ) -> Result<(FlowBinding, FlowNode), String>;
}

/// Finds the Herdr pane that runs a native session.
pub(crate) trait FindsSessionPane {
    /// The one pane, over every session the configured Herdr holds, whose agent
    /// of `harness` reports `session`; an agent that reports none runs it when
    /// its pane's foreground process does. The pane's label is never read.
    fn session_pane(
        &self,
        session: &Session,
        harness: &HarnessKind,
    ) -> Result<(HerdrRoute, serde_json::Value), String>;
}

/// Whether the foreground of a pane, whose agent reports no session, runs one.
pub(crate) trait RunsSessionInPane {
    fn runs_session_in_pane(
        &self,
        route: &HerdrRoute,
        harness: &HarnessKind,
        session: &Session,
    ) -> bool;
}

impl RunsSessionInPane for RunningNexus {
    fn runs_session_in_pane(
        &self,
        route: &HerdrRoute,
        harness: &HarnessKind,
        session: &Session,
    ) -> bool {
        match harness {
            // A remote-resumed Codex TUI reports no session; its command line
            // names the thread it resumes.
            HarnessKind::Codex => self
                .herdr
                .foreground_processes(route)
                .unwrap_or_default()
                .iter()
                .any(|process| {
                    process
                        .arguments
                        .windows(2)
                        .any(|pair| pair[0] == "resume" && pair[1] == session.0)
                }),
            // A Claude process that Claude keeps a session file for.
            HarnessKind::Claude => self
                .claude_process(route, None)
                .is_some_and(|(_, exact)| exact == session.0),
        }
    }
}

impl FindsSessionPane for RunningNexus {
    fn session_pane(
        &self,
        session: &Session,
        harness: &HarnessKind,
    ) -> Result<(HerdrRoute, serde_json::Value), String> {
        use crate::herdr::launch::NamesHerdrHarness;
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
                if route.herdr_pane_id.0.is_empty() {
                    continue;
                }
                let runs = match agent
                    .pointer("/agent_session/value")
                    .and_then(serde_json::Value::as_str)
                {
                    Some(reported) => reported == session.0,
                    None => self.runs_session_in_pane(&route, harness, session),
                };
                if !runs {
                    continue;
                }
                if shown.is_some() {
                    return Err("the native session runs in more than one Herdr pane".into());
                }
                shown = Some((route, agent.clone()));
            }
        }
        shown.ok_or_else(|| "no Herdr pane runs the native session".into())
    }
}

impl ObservesRegistration for RunningNexus {
    fn observe_registration(
        &self,
        faculty: &Faculty,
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
        let (binding, node) = self.registration_seat(faculty, session, alias, harness)?;
        Ok(ObservedRegistration {
            binding,
            node,
            link,
        })
    }

    fn registration_seat(
        &self,
        faculty: &Faculty,
        session: &Session,
        flow_id: signal_flow::FlowId,
        harness: HarnessKind,
    ) -> Result<(FlowBinding, FlowNode), String> {
        let model = self
            .store
            .configured_model(faculty)
            .map_err(|error| error.to_string())?
            .ok_or("the faculty's native model is not configured")?;
        let (route, agent) = self.session_pane(session, &harness)?;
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
                let configured =
                    crate::codex::PlacesCodexThreads::flow_codex_endpoint(self, &flow_id.0, &model)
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
            faculty: faculty.clone(),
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
            .verified_seat_node(&route.herdr_session_name.0, faculty, &binding)
            .map_err(|refusal| {
                format!("the exact native pane could not be verified: {refusal:?}")
            })?;
        node.endpoint_selection = endpoint;
        Ok((binding, node))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum RegistrationKind {
    Owner,
    Visitor,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum RegistrationPresence {
    Local,
    Visitor,
    Foreign,
    Unverified,
}

pub(crate) trait ObservesForeignRegistration {
    fn registration_presence(
        &self,
        id: &signal_flow::FlowId,
    ) -> Result<RegistrationPresence, StoreError>;
    fn faculty_registration(&self, faculty: &Faculty) -> Result<RegistrationPresence, StoreError>;

    fn observes_foreign_registration(&self, faculty: &Faculty) -> Result<bool, StoreError> {
        Ok(self.faculty_registration(faculty)? != RegistrationPresence::Local)
    }

    fn observes_foreign_flow(
        &self,
        faculty: &Faculty,
        id: &signal_flow::FlowId,
    ) -> Result<bool, StoreError>;

    /// Whether the flow's link reaches this Nexus's own socket, through
    /// whatever aliases its target is: an old Nexus's socket path made a
    /// link to this one names no other Nexus.
    fn link_reaches_this_nexus(&self, id: &signal_flow::FlowId) -> bool;
}

impl ObservesForeignRegistration for RunningNexus {
    fn registration_presence(
        &self,
        id: &signal_flow::FlowId,
    ) -> Result<RegistrationPresence, StoreError> {
        let sockets = self.store.launch_sockets()?;
        let link = sockets.existing_link(id);
        let Some(visitor) = self.store.visitor_registration(&id.0)? else {
            return Ok(
                if link.is_ok_and(|link| link.target() != self.herdr.ordinary_socket) {
                    RegistrationPresence::Foreign
                } else {
                    RegistrationPresence::Local
                },
            );
        };
        match self.store.visitor_process_present(&visitor) {
            Some(false) => return Ok(RegistrationPresence::Foreign),
            None => return Ok(RegistrationPresence::Unverified),
            Some(true) => {}
        }
        let Some(node) = self.store.flow_node(&id.0)? else {
            return Ok(RegistrationPresence::Unverified);
        };
        let proof = &visitor.native_owner_proof;
        let exact_link = link.is_ok_and(|link| {
            link.target() != self.herdr.ordinary_socket
                && link.visitor_stamp().is_ok_and(|(target, device, inode)| {
                    target == visitor.visitor_link_target.0
                        && device == visitor.visitor_link_device.0
                        && inode == visitor.visitor_link_inode.0
                })
        });
        let exact = node.flow_lifecycle == signal_flow::FlowLifecycle::Active
            && node.session_id.0 == proof.native_session_id.0
            && node.harness_kind == proof.harness_kind
            && exact_link
            && self
                .herdr
                .existing_claim(&node.session_id.0)
                .is_ok_and(|claim| {
                    claim == Some((node.flow_id.clone(), node.harness_kind.clone()))
                });
        Ok(if exact {
            RegistrationPresence::Visitor
        } else {
            RegistrationPresence::Unverified
        })
    }

    fn faculty_registration(&self, faculty: &Faculty) -> Result<RegistrationPresence, StoreError> {
        use crate::store::registration::WithdrawsLocalRegistration;
        self.store
            .withdraw_if_foreign(faculty, |id| self.registration_presence(id))
    }

    fn observes_foreign_flow(
        &self,
        faculty: &Faculty,
        id: &signal_flow::FlowId,
    ) -> Result<bool, StoreError> {
        use crate::store::registration::WithdrawsLocalRegistration;
        let presence = self.registration_presence(id)?;
        if presence == RegistrationPresence::Foreign {
            // A historical reap never displaces its unrelated successor.
            self.store.withdraw_if_foreign(faculty, |current| {
                Ok(if current == id {
                    presence
                } else {
                    RegistrationPresence::Local
                })
            })?;
        }
        Ok(presence != RegistrationPresence::Local)
    }

    fn link_reaches_this_nexus(&self, id: &signal_flow::FlowId) -> bool {
        let Ok(link) = self
            .store
            .launch_sockets()
            .map_err(|error| error.to_string())
            .and_then(|sockets| sockets.existing_link(id).map_err(|error| error.to_string()))
        else {
            return false;
        };
        match (
            std::fs::canonicalize(link.target()),
            std::fs::canonicalize(&self.herdr.ordinary_socket),
        ) {
            (Ok(reached), Ok(own)) => reached == own,
            _ => false,
        }
    }
}

pub(crate) trait RegistersRunningSession {
    fn register_running_session(
        &self,
        faculty: &Faculty,
        session: &Session,
        kind: RegistrationKind,
    ) -> meta_signal_flow::Output;
}

impl RegistersRunningSession for RunningNexus {
    fn register_running_session(
        &self,
        faculty: &Faculty,
        session: &Session,
        kind: RegistrationKind,
    ) -> meta_signal_flow::Output {
        use crate::store::faculties::{ReadsFaculties, ResolvesInDirectory};
        use meta_signal_flow::{Output, Refused_Data, StoreFailure};
        // The faculty is taken as written: one the directory does not hold
        // is refused UnknownFaculty before anything is observed.
        match self.store.faculty_directory() {
            Ok(directory) if directory.named(faculty).is_none() => {
                return Output::Refused(Refused_Data::UnknownFaculty(faculty.clone()));
            }
            Ok(_) => {}
            Err(error) => {
                return Output::Refused(Refused_Data::StoreRefused(StoreFailure(
                    error.to_string(),
                )));
            }
        }
        let registered = (|| {
            let mut observed = self.observe_registration(faculty, session)?;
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
            if kind == RegistrationKind::Visitor {
                // An explicitly admitted successor may occupy the same faculty
                // only after the earlier registration's process is known gone.
                self.faculty_registration(faculty)
                    .map_err(|error| error.to_string())?;
            }
            self.store.record_running_registration(
                faculty,
                observed,
                &self.herdr.ordinary_socket,
                kind,
            )
        })();
        match registered {
            Ok(id) if kind == RegistrationKind::Visitor => Output::VisitorRegistered(id),
            Ok(id) => Output::Registered(id),
            Err(error) => Output::Refused(Refused_Data::StoreRefused(StoreFailure(error))),
        }
    }
}
