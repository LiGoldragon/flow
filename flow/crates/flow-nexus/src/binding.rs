//! What MetaBindExisting checks of a container and each flow it binds
//! before any binding reaches the store.

use crate::emission::CarriedWith as _;
use translator_contract::Emittable as _;
use crate::{
    RunningNexus,
    restarting::{ExitProof, ProcFs, ProvesExit},
    store::{
        ReadsFlowRows,
        faculties::{AdmitsIncarnationModel, ReadsFaculties, ResolvesInDirectory},
    },
};
use meta_signal_flow::{
    FlowBinding, FlowBindingRefusalReason, FlowBindingResult, FlowContainer, ProcessIdentity,
    RefusedFlowBinding,
};
use signal_flow::{
    EndpointSelection, Faculty, FlowLifecycle, FlowNode, HerdrRoute, HerdrRouteSelection, Origin,
};
use std::{
    fs,
    os::unix::fs::{FileTypeExt, MetadataExt},
    path::{Path, PathBuf},
};

/// A process named by its identity, read back from `/proc`.
pub trait ChecksProcessIdentity {
    /// Whether the process still runs as the same user and start.
    fn is_live_process(&self) -> bool;
    /// Whether the process works in the expected absolute directory.
    fn works_in(&self, expected: &str) -> bool;
}

impl ChecksProcessIdentity for ProcessIdentity {
    fn is_live_process(&self) -> bool {
        let Ok(process_id) = u32::try_from(self.process_id.0) else {
            return false;
        };
        let process_root = PathBuf::from(format!("/proc/{process_id}"));
        let Ok(metadata) = fs::metadata(&process_root) else {
            return false;
        };
        if i64::from(metadata.uid()) != self.process_user_id.0 {
            return false;
        }
        let Ok(started) = self.process_start_token.0.parse::<i64>() else {
            return false;
        };
        let process = flow_ethos::generated::library::Process {
            pid: flow_ethos::generated::library::Pid(self.process_id.0),
            started: flow_ethos::generated::library::Started(started),
        };
        matches!(process.exit_proof(&ProcFs), ExitProof::Running)
    }

    fn works_in(&self, expected: &str) -> bool {
        let Ok(process_id) = u32::try_from(self.process_id.0) else {
            return false;
        };
        let expected = Path::new(expected);
        expected.is_absolute()
            && fs::canonicalize(format!("/proc/{process_id}/cwd")).ok()
                == fs::canonicalize(expected).ok()
    }
}

/// A process named by its identity, read from `/proc`.
pub trait ReadsProcessIdentity: Sized {
    /// The identity of the running process, None when it cannot be read.
    fn of(process_id: u32) -> Option<Self>;
}

impl ReadsProcessIdentity for ProcessIdentity {
    fn of(process_id: u32) -> Option<Self> {
        let process_root = PathBuf::from(format!("/proc/{process_id}"));
        let metadata = fs::metadata(&process_root).ok()?;
        let stat = fs::read_to_string(process_root.join("stat")).ok()?;
        let (_, fields) = stat.rsplit_once(") ")?;
        Some(Self {
            process_id: meta_signal_flow::ProcessId(i64::from(process_id)),
            process_user_id: meta_signal_flow::ProcessUserId(i64::from(metadata.uid())),
            process_start_token: meta_signal_flow::ProcessStartToken(
                fields.split_whitespace().nth(19)?.into(),
            ),
        })
    }
}

/// The Herdr container a MetaBindExisting names.
pub trait ChecksFlowContainer {
    fn is_well_formed(&self) -> bool;
    /// Whether the container's Herdr server socket is present as a socket.
    fn socket_is_live(&self) -> bool;
}

impl ChecksFlowContainer for FlowContainer {
    fn is_well_formed(&self) -> bool {
        !self.herdr_session_name.0.is_empty()
            && !self.meta_flow_owner_id.0.0.is_empty()
            && Path::new(&self.herdr_server_socket_path.0).is_absolute()
    }

    fn socket_is_live(&self) -> bool {
        fs::metadata(&self.herdr_server_socket_path.0)
            .map(|metadata| metadata.file_type().is_socket())
            .unwrap_or(false)
    }
}

/// One flow a MetaBindExisting binds.
pub trait ChecksFlowBinding {
    fn is_well_formed(&self) -> bool;
}

impl ChecksFlowBinding for FlowBinding {
    fn is_well_formed(&self) -> bool {
        !self.flow_id.0.is_empty()
            && !self.model_name.0.is_empty()
            && !self.native_session_id.0.is_empty()
            && !self.herdr_workspace_id.0.is_empty()
            && !self.herdr_pane_id.0.is_empty()
            && !self.herdr_tab_id.0.is_empty()
            && !self.herdr_terminal_id.0.is_empty()
            && !self.herdr_agent_name.0.is_empty()
            && Path::new(&self.working_directory.0).is_absolute()
    }
}

/// The node admitted only after native identity, process and Herdr agree.
pub(crate) trait VerifiesAdoptedSeat {
    fn verified_seat_node(
        &self,
        herdr_session_name: &str,
        faculty: &Faculty,
        binding: &FlowBinding,
    ) -> Result<FlowNode, FlowBindingRefusalReason>;
}

impl VerifiesAdoptedSeat for RunningNexus {
    fn verified_seat_node(
        &self,
        herdr_session_name: &str,
        faculty: &Faculty,
        binding: &FlowBinding,
    ) -> Result<FlowNode, FlowBindingRefusalReason> {
        if !binding.is_well_formed() || binding.faculty != *faculty {
            return Err(FlowBindingRefusalReason::RoleMismatch);
        }
        if !binding.process_identity.is_live_process() {
            return Err(FlowBindingRefusalReason::DeadProcess);
        }
        if !binding
            .process_identity
            .works_in(&binding.working_directory.0)
        {
            return Err(FlowBindingRefusalReason::AnatomyMismatch);
        }
        // The faculty is taken as written: one the directory does not hold
        // is refused UnknownFaculty, naming it.
        if self
            .store
            .faculty_directory()
            .map_err(|_| FlowBindingRefusalReason::HerdrUnreadable)?
            .named(faculty)
            .is_none()
        {
            return Err(FlowBindingRefusalReason::UnknownFaculty(faculty.clone()));
        }
        let admitted = self
            .store
            .admits_native_model(faculty, &binding.flow_id.0, &binding.model_name.0)
            .map_err(|_| FlowBindingRefusalReason::HerdrUnreadable)?;
        if !admitted {
            return Err(FlowBindingRefusalReason::RoleMismatch);
        }
        self.herdr
            .verify_existing_binding(herdr_session_name, binding)?;
        // Configuration names an endpoint that may serve this model; it does
        // not witness that a newly imported native flow is connected to it.
        // A verified refresh of the same native session preserves independent
        // endpoint and origin observations already held for that session.
        let previous = self
            .store
            .flow_node(&binding.flow_id.0)
            .map_err(|_| FlowBindingRefusalReason::HerdrUnreadable)?
            .filter(|node| {
                node.session_id.0 == binding.native_session_id.0
                    && node.harness_kind == binding.harness_kind
            });
        let endpoint_selection = previous
            .as_ref()
            .map(|node| node.endpoint_selection.clone())
            .unwrap_or(EndpointSelection::Unavailable);
        let origin = previous.map(|node| node.origin).unwrap_or(Origin::Unbound);
        Ok(FlowNode {
            flow_id: binding.flow_id.clone(),
            session_id: signal_flow::SessionId(binding.native_session_id.0.clone()),
            harness_kind: binding.harness_kind.clone(),
            endpoint_selection,
            herdr_route_selection: HerdrRouteSelection::Available(HerdrRoute {
                herdr_session_name: signal_flow::HerdrSessionName(herdr_session_name.to_owned()),
                herdr_agent_name: binding.herdr_agent_name.clone(),
                herdr_pane_id: binding.herdr_pane_id.clone(),
                herdr_terminal_id: binding.herdr_terminal_id.clone(),
            }),
            origin,
            flow_lifecycle: FlowLifecycle::Active,
        })
    }
}

/// A refusal reason refuses the binding of one flow.
pub trait RefusesBinding {
    fn refusal_of(self, flow_id: String) -> FlowBindingResult;
}

impl RefusesBinding for FlowBindingRefusalReason {
    fn refusal_of(self, flow_id: String) -> FlowBindingResult {
        FlowBindingResult::Refused(RefusedFlowBinding {
            flow_id: signal_flow::FlowId(flow_id),
            flow_binding_refusal_reason: self,
        })
    }
}

/// What Herdr, and for a Codex pane its rollout, shows of one binding:
/// the pane is in the container's Herdr session with an agent of the
/// binding's harness at its workspace, pane and terminal; the pane's
/// foreground processes include the binding's process; and its native
/// session is the binding's. A Claude pane that reports no session is proven
/// by Claude's session file for the binding's process; a Codex pane that
/// reports none is proven by a rollout whose `session_meta` names the
/// session.
pub trait VerifiesExistingBinding {
    fn verify_existing_binding(
        &self,
        herdr_session_name: &str,
        binding: &FlowBinding,
    ) -> Result<(), FlowBindingRefusalReason>;
}

impl VerifiesExistingBinding for crate::herdr::HerdrCli {
    fn verify_existing_binding(
        &self,
        herdr_session_name: &str,
        binding: &FlowBinding,
    ) -> Result<(), FlowBindingRefusalReason> {
        use crate::emission::{AddressesHerdrSession, ReadsProcessReply};
        use crate::generated::emission::{HerdrCommand, HerdrSessionCommand};
        use crate::herdr::launch::{
            ClaimsNativeIdentity, NamesCodexThread, NamesHerdrHarness, ReadsLaunchFiles,
        };
        use crate::herdr::{LocatesNativeTranscripts, ReadsHerdrPanes};
        use signal_flow::HarnessKind;
        use std::io::BufRead;
        let expected = binding.harness_kind.expected_harness();
        let snapshot = self
            .session_snapshot(herdr_session_name)
            .ok_or(FlowBindingRefusalReason::HerdrUnreadable)?;
        let agents = snapshot
            .pointer("/result/snapshot/agents")
            .and_then(serde_json::Value::as_array)
            .ok_or(FlowBindingRefusalReason::HerdrUnreadable)?;
        let field = |agent: &serde_json::Value, key: &str| {
            agent
                .get(key)
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned)
        };
        let mut matching_agents = agents.iter().filter(|agent| {
            field(agent, "workspace_id").as_deref() == Some(binding.herdr_workspace_id.0.as_str())
                && field(agent, "pane_id").as_deref() == Some(binding.herdr_pane_id.0.as_str())
                && field(agent, "terminal_id").as_deref()
                    == Some(binding.herdr_terminal_id.0.as_str())
                && field(agent, "agent").as_deref() == Some(expected)
        });
        let agent = matching_agents
            .next()
            .ok_or(FlowBindingRefusalReason::PaneAbsent)?;
        if matching_agents.next().is_some() {
            return Err(FlowBindingRefusalReason::AmbiguousPane);
        }
        let claimed_native_identity = self
            .claimed_native_identity(&binding.flow_id.0, &binding.harness_kind)
            .map_err(|_| FlowBindingRefusalReason::NativeIdentityMismatch)?;
        if claimed_native_identity != Self::canonical_native_identity(&binding.native_session_id.0)
        {
            return Err(FlowBindingRefusalReason::NativeIdentityMismatch);
        }
        let processes = HerdrCommand::in_session(
            &signal_flow::HerdrSessionName(herdr_session_name.into()),
            HerdrSessionCommand::ReadPaneProcesses(binding.herdr_pane_id.clone()),
        )
        .carried_with(self).emit()
        .json()
        .map_err(|_| FlowBindingRefusalReason::HerdrUnreadable)?;
        let information = processes
            .pointer("/result/process_info")
            .ok_or(FlowBindingRefusalReason::HerdrUnreadable)?;
        let runs_process = field(information, "pane_id").as_deref()
            == Some(binding.herdr_pane_id.0.as_str())
            && information
                .get("foreground_processes")
                .and_then(serde_json::Value::as_array)
                .is_some_and(|foreground| {
                    foreground.iter().any(|process| {
                        process.get("pid").and_then(serde_json::Value::as_i64)
                            == Some(binding.process_identity.process_id.0)
                    })
                });
        if !runs_process {
            return Err(FlowBindingRefusalReason::ProcessMismatch);
        }
        match (
            agent
                .pointer("/agent_session/value")
                .and_then(serde_json::Value::as_str),
            &binding.harness_kind,
        ) {
            (Some(session), _) if session == binding.native_session_id.0 => Ok(()),
            (Some(_), _) => Err(FlowBindingRefusalReason::SessionMismatch),
            // Where the harness assigned the session, Claude's own record of
            // the bound process names it.
            (None, HarnessKind::Claude) => {
                use crate::claude::ReadsClaudeSessions;
                match u32::try_from(binding.process_identity.process_id.0)
                    .ok()
                    .and_then(|process_id| self.claude_sessions.session_of(process_id))
                {
                    Some(session) if session == binding.native_session_id.0 => Ok(()),
                    Some(_) => Err(FlowBindingRefusalReason::SessionMismatch),
                    None => Err(FlowBindingRefusalReason::SessionUnreported),
                }
            }
            (None, HarnessKind::Codex) => {
                let proven = self
                    .native_transcript_root(
                        &HarnessKind::Codex,
                        &binding.flow_id.0,
                        &binding.model_name.0,
                    )
                    .ok()
                    .and_then(|root| root.canonicalize().ok())
                    .is_some_and(|root| {
                        let mut found = Vec::new();
                        root.collect_native_transcripts(
                            &binding.native_session_id.0,
                            &HarnessKind::Codex,
                            0,
                            &mut found,
                        )
                        .is_ok()
                            && found.iter().any(|rollout| {
                                let mut first = String::new();
                                fs::File::open(rollout)
                                    .map(std::io::BufReader::new)
                                    .and_then(|mut reader| reader.read_line(&mut first))
                                    .is_ok()
                                    && serde_json::from_str::<serde_json::Value>(&first).is_ok_and(
                                        |row| row.names_thread(&binding.native_session_id.0),
                                    )
                            })
                    });
                if proven {
                    Ok(())
                } else {
                    Err(FlowBindingRefusalReason::SessionUnproven)
                }
            }
        }
    }
}

#[cfg(test)]
mod zombie_tests {
    use super::ChecksProcessIdentity;
    use meta_signal_flow::{ProcessId, ProcessIdentity, ProcessStartToken, ProcessUserId};
    use std::{
        fs,
        os::unix::fs::MetadataExt,
        process::{Command, Stdio},
        time::{Duration, Instant},
    };

    #[test]
    fn a_zombie_process_identity_is_not_live() {
        let mut child = Command::new("cat")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let pid = child.id();
        let stat_path = format!("/proc/{pid}/stat");
        let stat = fs::read_to_string(&stat_path).unwrap();
        let token = stat
            .rsplit_once(") ")
            .unwrap()
            .1
            .split_whitespace()
            .nth(19)
            .unwrap()
            .to_owned();
        let identity = ProcessIdentity {
            process_id: ProcessId(i64::from(pid)),
            process_user_id: ProcessUserId(i64::from(
                fs::metadata(format!("/proc/{pid}")).unwrap().uid(),
            )),
            process_start_token: ProcessStartToken(token),
        };
        assert!(identity.is_live_process());
        // The child exits and is not reaped: a zombie, state Z.
        drop(child.stdin.take());
        let deadline = Instant::now() + Duration::from_secs(10);
        while !fs::read_to_string(&stat_path).is_ok_and(|stat| stat.contains(") Z")) {
            assert!(Instant::now() < deadline, "child never exited");
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(!identity.is_live_process());
        child.wait().unwrap();
    }
}
