//! HarnessReset: a live flow's harness is closed and its own native session is
//! resumed in a new pane, the FlowId, session, Model and transcript kept,
//! with its Address's current launch configuration, modules and hooks aimed
//! at this Nexus, and no prompt typed, whoever asks. A Claude flow resting
//! is restarted at once; a working one answers HarnessResetQueued, the restart
//! recorded as an ordered replacement of its Address and carried out at
//! its next idle event, as an ordered refresh is, its background work
//! ended (`harness_reset_at_idle_event`); an Interrupt forces that event. The
//! last flow of an Asleep metaflow has no harness to close: HarnessReset answers
//! Asleep and does nothing. A past flow is Unsupported.
//!
//! The HarnessResetRecord is the restart's lock on the flow's Address, durable
//! in Memory and read by every admission: while it stands, a Send queues,
//! nothing is handed to the seat, no Stop the seat reports settles it, and
//! no end of the flow is recorded. Before Closing is written the resume is
//! composed and validated in full: its launch composed, its root and
//! harness flags read, its title, settings and command line built as the
//! spawn builds them. A refusal there closes nothing and writes nothing:
//! the old harness runs on and its record stays as it was.
//!
//! A harness's exit is proven only positively: `/proc/<pid>` not found, a
//! parsed start time other than its recorded birth, or a parsed state of Z
//! or X. Anything else read, or not read, is unproven, and nothing proceeds
//! on it. A first restart names its old harness before any write: the one
//! the old pane shows, else the birth a restart recorded for that route.
//! None is refused `ExitUnwitnessed`; with the old pane gone, a harness not
//! proven exited is refused `ExitUnproven`. Each phase is
//! written before the effect it names: Closing before the old pane is
//! closed, Closed once the old pane is gone and its harness process proven
//! exited, Opening before the new pane is created, Spawning with that pane
//! before the harness is resumed in it. The resumed seat is bound in one
//! write that names its route and its SeatBirth and removes the record; its
//! queue then goes through the ordinary delivery custody.
//!
//! A running explicit HarnessReset can reopen within that same operation after
//! proving its failed pane and harness gone. A record left by a prior
//! operation authorizes no close, open, discard or resume. Recovery only
//! observes an exact recorded Spawning pane and can bind the resulting
//! seat; other records remain as evidence of what may already have been
//! issued. Fresh Start must not race unresolved native custody.

use crate::RunningNexus;
use crate::assignment_authority::{
    ClosesRevokedSpare, EffectAuthority, OrdersAssignmentEffects, StewardsAddressAuthority,
};
use crate::generated::memory::SeatBirth;
use crate::generated::operation::{Failed_Data, Open_Data, Operation, Outcome, PaneLaunch};
use crate::herdr::launch::{HoldsSystemPrompt, WaitsForPaneRest};
use crate::herdr::{HerdrCli, PaneOwnership, PanePresence, ReadsHerdrPanes};
use crate::performing::Performs;
use crate::store::faculties::AdmitsIncarnationModel;
use crate::store::force_assign::PlacesForcedSeats;
use crate::store::harness_reset::RecordsHarnessResets;
use crate::store::{FlowStore, NamesLiveFlow, ReadsFlowMemory, ReadsFlowRows, StoreError};
use crate::tool_catalog::AuthorizesToolCatalog;
use meta_signal_flow::{
    FlowBinding, FlowBindingRefusalReason, HarnessResetFailure, HarnessResetPhase,
    HarnessResetRecord, OldSeat, ProcessIdentity,
};
use signal_flow::{
    Address, FlowNode, HarnessKind, HarnessResetRefusal, HerdrPaneBinding, HerdrRoute,
    HerdrRouteSelection, Output, Process, Refusal, ResumeRefused_Data, StopRejection,
    ToolCatalogRefusal, ToolCatalogRefused_Data,
};
use std::collections::BTreeSet;
use std::time::Duration;

/// How many runs, beyond its first, a restart makes by itself after a
/// failure: one. A constant, since a configured bound would need a
/// configuration family of its own.
const AUTOMATIC_REOPENS: i64 = 1;

/// How long the harness a failed pane showed is given to exit once its pane
/// is discarded, before the session is opened again.
const SPAWNED_EXIT_WAIT: Duration = Duration::from_secs(3);

/// Why a Failed restart's old seat does not prove its harness exited; its
/// name is the category a refused retry answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MissingExit {
    /// No harness of the seat was ever seen running the session.
    ExitUnwitnessed,
    /// The harness seen there is not proven exited by its birth.
    ExitUnproven,
}

/// A seat in a Herdr session other than the one this Nexus is configured
/// to reach. Herdr is run on the configured session alone, so nothing of
/// that seat's pane is read: a HarnessReset moves the seat into the configured
/// session once its harness is proven exited, and its old pane, in a
/// session no longer served, is neither closed nor waited for.
trait SeesOutOfReachSeats {
    /// A session other than the configured one.
    fn out_of_reach(&self, session: &signal_flow::HerdrSessionName) -> bool;
    /// The moved seat's harness proven exited: the process recorded for it,
    /// if one is, by its birth; for Claude, no live Claude process holding
    /// its session; for Codex, no live process resuming its thread.
    fn moved_exit(
        &self,
        harness_kind: &HarnessKind,
        session: &str,
        recorded: Option<&Process>,
    ) -> Result<(), MissingExit>;
    fn moved_seat_birth(
        &self,
        flow_id: &str,
        route: &HerdrRoute,
    ) -> Result<Option<Process>, StoreError>;
    /// The sole Address naming `flow_id`, if it sleeps with that flow last.
    fn dormant_at(&self, flow_id: &str) -> Result<Option<signal_flow::Address>, StoreError>;
    /// That Address, when the flow's recorded seat is out of reach.
    fn moved_dormant_at(&self, flow_id: &str) -> Result<Option<signal_flow::Address>, StoreError>;
}

impl SeesOutOfReachSeats for RunningNexus {
    fn out_of_reach(&self, session: &signal_flow::HerdrSessionName) -> bool {
        use crate::launching::NamesLaunchSession;
        self.launch_session()
            .is_ok_and(|configured| &configured != session)
    }

    fn moved_dormant_at(&self, flow_id: &str) -> Result<Option<signal_flow::Address>, StoreError> {
        let moving = self.store.flow_node(flow_id)?.is_some_and(|node| {
            matches!(
                &node.herdr_route_selection,
                HerdrRouteSelection::Available(route) if self.out_of_reach(&route.herdr_session_name)
            )
        });
        if !moving {
            return Ok(None);
        }
        self.dormant_at(flow_id)
    }

    fn dormant_at(&self, flow_id: &str) -> Result<Option<signal_flow::Address>, StoreError> {
        use crate::store::ManagesMetaflowState;
        use flow_ethos::State;
        let mut naming = self.store.list_metaflows()?.into_iter().filter(|row| {
            matches!(&row.state, State::Awake(current) if current.0 == flow_id)
                || row.past.0.iter().any(|past| past.0 == flow_id)
        });
        let candidate = naming.next().filter(|row| {
            row.state == State::Asleep && row.past.0.last().is_some_and(|last| last.0 == flow_id)
        });
        // Once no faculty is Awake as this flow, overlapping histories do
        // not say which faculty may reopen its old native session.
        Ok(candidate
            .filter(|_| naming.next().is_none())
            .map(|row| row.address))
    }

    fn moved_exit(
        &self,
        harness_kind: &HarnessKind,
        session: &str,
        recorded: Option<&Process>,
    ) -> Result<(), MissingExit> {
        use crate::claude::ReadsClaudeSessions;
        if let Some(process) = recorded
            && !matches!(process.exit_proof(&ProcFs), ExitProof::Exited(_))
        {
            return Err(MissingExit::ExitUnproven);
        }
        match harness_kind {
            HarnessKind::Claude => match self.herdr.claude_sessions.session_process(session) {
                Some(None) => Ok(()),
                Some(Some(_)) | None => Err(MissingExit::ExitUnproven),
            },
            // No Codex TUI is recorded by its birth: the kernel's whole
            // process list holding none that resumes the thread stands for
            // its exit.
            HarnessKind::Codex => match ProcFs.resumes_thread(session) {
                Some(false) => Ok(()),
                Some(true) | None => Err(MissingExit::ExitUnproven),
            },
        }
    }

    fn moved_seat_birth(
        &self,
        flow_id: &str,
        route: &HerdrRoute,
    ) -> Result<Option<Process>, StoreError> {
        Ok(self
            .store
            .seat_birth(flow_id)?
            .filter(|birth| {
                birth.herdr_route.herdr_session_name == route.herdr_session_name
                    && birth.herdr_route.herdr_pane_id == route.herdr_pane_id
                    && birth.herdr_route.herdr_terminal_id == route.herdr_terminal_id
            })
            .map(|birth| birth.process))
    }
}

/// For a previous route outside the configured Herdr session, require the
/// same independent exit proof as HarnessReset. In-session absence is observed
/// separately through the configured Herdr, never through this check.
pub(crate) trait ProvesPreviousSeatExit {
    fn previous_seat_exit_proven(
        &self,
        node: &FlowNode,
        configured: &signal_flow::HerdrSessionName,
    ) -> Result<bool, StoreError>;
}

impl ProvesPreviousSeatExit for RunningNexus {
    fn previous_seat_exit_proven(
        &self,
        node: &FlowNode,
        configured: &signal_flow::HerdrSessionName,
    ) -> Result<bool, StoreError> {
        let HerdrRouteSelection::Available(route) = &node.herdr_route_selection else {
            return Ok(true);
        };
        if &route.herdr_session_name == configured {
            return Ok(true);
        }
        let recorded = self.moved_seat_birth(&node.flow_id.0, route)?;
        Ok(self
            .moved_exit(&node.harness_kind, &node.session_id.0, recorded.as_ref())
            .is_ok())
    }
}

/// A pre-effect resume refusal. Ordinary restart failures may become durable
/// for recovery; an unenforceable tool catalog is answered directly and is
/// never misrecorded as a failed native resume.
enum ResumeLaunchRefusal {
    HarnessReset(HarnessResetFailure),
    ToolCatalog(ToolCatalogRefusal),
}

impl From<HarnessResetFailure> for ResumeLaunchRefusal {
    fn from(value: HarnessResetFailure) -> Self {
        Self::HarnessReset(value)
    }
}

impl AnswersHarnessResetFailure for ResumeLaunchRefusal {
    fn answer(&self, flow_id: &str) -> Output {
        match self {
            Self::HarnessReset(failure) => failure.answer(flow_id),
            Self::ToolCatalog(tool_catalog_refusal) => Output::HarnessResetRefused(
                HarnessResetRefusal::ToolCatalogRefused(ToolCatalogRefused_Data {
                    flow_id: signal_flow::FlowId(flow_id.to_owned()),
                    tool_catalog_refusal: tool_catalog_refusal.clone(),
                }),
            ),
        }
    }
}

/// The route of a pane a restart created.
pub(crate) trait RoutesCreatedPane {
    fn route(&self) -> HerdrRoute;
    /// An agent title can change; the physical route still names its pane.
    fn matches_route(&self, route: &HerdrRoute) -> bool;
}

impl RoutesCreatedPane for HerdrPaneBinding {
    fn route(&self) -> HerdrRoute {
        HerdrRoute {
            herdr_session_name: self.herdr_session_name.clone(),
            herdr_agent_name: self.herdr_agent_name.clone(),
            herdr_pane_id: self.herdr_pane_id.clone(),
            herdr_terminal_id: self.herdr_terminal_id.clone(),
        }
    }

    fn matches_route(&self, route: &HerdrRoute) -> bool {
        self.herdr_session_name == route.herdr_session_name
            && self.herdr_pane_id == route.herdr_pane_id
            && self.herdr_terminal_id == route.herdr_terminal_id
    }
}

/// What an Observe was opened on: the route the flow ran in, and the birth
/// of the seat a restart bound there, when one did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeatWitness {
    pub session: signal_flow::SessionId,
    pub route: HerdrRoute,
    pub birth: Option<Process>,
    generation: crate::generated::memory::Generation,
}

/// The selected incarnation and a shared address-effect count. It fences
/// Readdress without taking the exclusive wake slot used by admission.
pub(crate) struct SelectedHarnessReset {
    pub(crate) flow_id: signal_flow::FlowId,
    pub(crate) address: Address,
    _address_effect: crate::waking::WakingLease,
}

pub(crate) trait ResetsFacultyHarnesses {
    fn select_harness_reset(
        &self,
        faculty: &flow_ethos::Faculty,
    ) -> Result<SelectedHarnessReset, Output>;
    fn harness_reset_selected(&self, selected: &SelectedHarnessReset) -> Output;
}

impl ResetsFacultyHarnesses for RunningNexus {
    fn select_harness_reset(
        &self,
        faculty: &flow_ethos::Faculty,
    ) -> Result<SelectedHarnessReset, Output> {
        use crate::generated::overriding::SerializesPermaflowEffects;
        use crate::store::faculties::ReadsFaculties;
        use crate::store::metaflow::SleepsMetaflows;
        use flow_ethos::{State, Target};

        let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
        let address = self
            .store
            .resolve_target(&Target::Named(faculty.clone()))
            .map_err(StoreError::refused)?
            .ok_or_else(|| {
                Output::HarnessResetRefused(HarnessResetRefusal::UnknownFaculty(faculty.clone()))
            })?;
        let flow_id = self
            .store
            .metaflow(&address)
            .map_err(StoreError::refused)?
            .and_then(|row| match row.state {
                State::Awake(flow) => Some(flow),
                // The existing reset admission decides whether this prior
                // seat may be moved and resumed. It never starts a new one.
                State::Asleep => row.past.0.last().cloned(),
            })
            .ok_or_else(|| {
                Output::HarnessResetRefused(HarnessResetRefusal::NoSeat(faculty.clone()))
            })?;
        Ok(SelectedHarnessReset {
            flow_id,
            _address_effect: self.waking.effect(address.clone()),
            address,
        })
    }

    fn harness_reset_selected(&self, selected: &SelectedHarnessReset) -> Output {
        self.explicit_harness_reset(&selected.flow_id.0, false, Some(&selected.address))
    }
}

/// HarnessReset as the Nexus serves it.
pub trait ResetsHarnesses {
    /// HarnessResets `flow_id`, whoever asks. Runs off the dispatch gate and
    /// takes it for each step, so a Send arriving meanwhile is admitted and
    /// queues.
    fn harness_reset_flow(&self, flow_id: &str) -> Output;
    /// HarnessResets `flow_id` at its idle event, whatever its seat shows: the
    /// restart a working seat was answered HarnessResetQueued for, its
    /// background work ended by the closing of its harness.
    fn harness_reset_at_idle_event(&self, address: &Address, flow_id: &str) -> Output;
    /// Observes the exact effects an earlier Nexus may have issued.
    fn recover_harness_resets(&self);
    /// The owner's Stop of a flow under a restart record, under the gate:
    /// every pane Herdr shows holding the session is closed, and the
    /// restart's own pane, then the record is Failed.Stopped, the FlowId,
    /// session and queue kept, and an Interrupted spawn's pane, with the
    /// harness Flow saw there, its old seat. A restart step running is
    /// HarnessResetting; an Interrupted spawn not proven quiesced is
    /// SpawnUnproven.
    fn stop_during_harness_reset(&self, record: HarnessResetRecord) -> Output;
}

/// The fence on a flow's harness events.
pub(crate) trait FencesSeatEvents {
    /// The route the flow runs in and the birth of the seat a restart bound.
    fn seat_witness(&self, flow_id: &str) -> Option<SeatWitness>;
    /// Whether a harness event of `flow_id` that names the harness born as
    /// `birth` may act: never while a restart holds the flow; for a seat a
    /// restart bound, only when it names that seat's harness and the flow
    /// still runs in that seat's pane; otherwise as before any restart.
    fn report_acts(&self, flow_id: &str, birth: Option<&Process>) -> bool;
    /// Whether an exit witnessed of `witness` may be recorded: never while a
    /// restart holds the flow, and only while the flow still runs where and
    /// as the witness saw it. A missing witness can act only on a seat
    /// that has never recorded an incarnation birth.
    fn witness_holds(&self, flow_id: &str, witness: Option<&SeatWitness>) -> bool;
}

/// Closes a pane a restart created, known by the pane and terminal Herdr
/// gave it, whatever runs in it, and answers whether Herdr shows it gone.
pub(crate) trait DiscardsCreatedPane {
    fn discard_created(&self, pane: &HerdrPaneBinding) -> bool;
}

/// What Herdr and the kernel show of a seat's harness.
pub(crate) trait FindsSeatProcesses {
    /// The foreground process of the pane that runs `session`: its argv
    /// names it after `--session-id` or `--resume` (Claude) or `resume` (a
    /// Codex TUI attached to its thread), or Claude's own record of the
    /// process names it.
    fn harness_process(&self, route: &HerdrRoute, session: &str) -> Option<Process>;
    /// Every pane of the Herdr session whose agent reports `session`; None
    /// when Herdr cannot be read.
    fn panes_holding(&self, herdr_session_name: &str, session: &str) -> Option<Vec<HerdrRoute>>;
}

/// Whether a live process resumes a Codex thread: its arguments hold
/// `resume <thread>`, as a TUI attached to that thread is run.
pub(crate) trait FindsThreadResumers {
    /// Some(false) only when every process the kernel lists was read and
    /// none resumes the thread; None when one could not be read.
    fn resumes_thread(&self, thread: &str) -> Option<bool>;
}

impl FindsThreadResumers for ProcFs {
    fn resumes_thread(&self, thread: &str) -> Option<bool> {
        for entry in std::fs::read_dir("/proc").ok()? {
            let entry = entry.ok()?;
            let Some(process_id) = entry
                .file_name()
                .to_str()
                .and_then(|name| name.parse::<u32>().ok())
            else {
                continue;
            };
            let arguments = match std::fs::read(format!("/proc/{process_id}/cmdline")) {
                Ok(arguments) => arguments,
                // Ended between the listing and this read.
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                Err(_) => return None,
            };
            let arguments: Vec<&[u8]> = arguments.split(|byte| *byte == 0).collect();
            if arguments
                .windows(2)
                .any(|pair| pair[0] == b"resume" && pair[1] == thread.as_bytes())
            {
                return Some(true);
            }
        }
        Some(false)
    }
}

/// What the kernel shows of a process Flow recorded by its birth. Only
/// `Exited` lets anything proceed on that process's end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ExitProof {
    /// The process is proven ended.
    Exited(ExitEvidence),
    /// Born when the record says and in a live state: running.
    Running,
    /// Nothing read proves the process ended, nor that it runs.
    Unproven(ExitDoubt),
}

/// What proves a recorded process ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ExitEvidence {
    /// `/proc/<pid>` is not found.
    Gone,
    /// The process at its pid was born at another time.
    Reborn,
    /// The process at its pid, born when the record says, is a zombie (Z)
    /// or dead (X).
    Defunct,
}

/// Why what was read proves no exit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ExitDoubt {
    /// The pid is not positive, beyond the kernel's pid_max, or the
    /// pid_max is unread.
    InvalidPid,
    /// The recorded birth is not a start time the kernel gives.
    BirthUnparsed,
    /// `/proc/<pid>/stat` refused for permission.
    PermissionDenied,
    /// `/proc/<pid>/stat` failed otherwise than not found.
    Unreadable,
    /// The stat names no state after its command.
    Malformed,
    /// The stat's start time does not parse.
    StartUnparsed,
}

/// The kernel's view of processes, read through `/proc` in production and
/// fed case by case in tests.
pub(crate) trait ReadsProcessStatus {
    /// `/proc/<pid>/stat` whole, or the error reading it gave.
    fn process_stat(&self, pid: u32) -> std::io::Result<String>;
    /// The kernel's pid_max; None when unread.
    fn pid_max(&self) -> Option<u32>;
}

/// The kernel's `/proc`.
pub(crate) struct ProcFs;

impl ReadsProcessStatus for ProcFs {
    fn process_stat(&self, pid: u32) -> std::io::Result<String> {
        std::fs::read_to_string(format!("/proc/{pid}/stat"))
    }

    fn pid_max(&self) -> Option<u32> {
        std::fs::read_to_string("/proc/sys/kernel/pid_max")
            .ok()?
            .trim()
            .parse()
            .ok()
    }
}

/// Whether a process the kernel knew has ended, proven only positively.
pub(crate) trait ProvesExit {
    /// Exited only when `/proc/<pid>` is not found, its parsed start time
    /// differs from the recorded birth, or its parsed state is Z or X.
    fn exit_proof(&self, kernel: &impl ReadsProcessStatus) -> ExitProof;
    /// The proof now, or, while the process runs, the proof read once its
    /// exit is announced, waited on as its pidfd for at most `wait`.
    fn exit_proof_within(&self, kernel: &impl ReadsProcessStatus, wait: Duration) -> ExitProof;
}

impl ProvesExit for Process {
    fn exit_proof_within(&self, kernel: &impl ReadsProcessStatus, wait: Duration) -> ExitProof {
        use crate::event_wait::{AwaitsDescriptors, OpensExitDescriptor};
        use std::os::fd::AsFd;
        let proof = self.exit_proof(kernel);
        if !matches!(proof, ExitProof::Running) || wait.is_zero() {
            return proof;
        }
        let Ok(pid) = u32::try_from(self.pid.0) else {
            return proof;
        };
        let Ok(exit) = pid.exit_descriptor() else {
            // The pid is gone already, or no pidfd is given: read again.
            return self.exit_proof(kernel);
        };
        // The pidfd names the recorded process only if the proof still
        // reads it running once the pidfd is open.
        let proof = self.exit_proof(kernel);
        if !matches!(proof, ExitProof::Running) {
            return proof;
        }
        let _ = [exit.as_fd()].ready(Some(std::time::Instant::now() + wait));
        self.exit_proof(kernel)
    }

    fn exit_proof(&self, kernel: &impl ReadsProcessStatus) -> ExitProof {
        let Some(pid) = u32::try_from(self.pid.0)
            .ok()
            .filter(|pid| *pid > 0)
            .filter(|pid| kernel.pid_max().is_some_and(|pid_max| *pid <= pid_max))
        else {
            return ExitProof::Unproven(ExitDoubt::InvalidPid);
        };
        if self.started < flow_ethos::generated::library::Started(0) {
            return ExitProof::Unproven(ExitDoubt::BirthUnparsed);
        }
        let stat = match kernel.process_stat(pid) {
            Ok(stat) => stat,
            Err(error) => {
                return match error.kind() {
                    std::io::ErrorKind::NotFound => ExitProof::Exited(ExitEvidence::Gone),
                    std::io::ErrorKind::PermissionDenied => {
                        ExitProof::Unproven(ExitDoubt::PermissionDenied)
                    }
                    _ => ExitProof::Unproven(ExitDoubt::Unreadable),
                };
            }
        };
        let Some((_, fields)) = stat.rsplit_once(") ") else {
            return ExitProof::Unproven(ExitDoubt::Malformed);
        };
        let mut fields = fields.split_whitespace();
        let Some(state) = fields.next().filter(|state| state.chars().count() == 1) else {
            return ExitProof::Unproven(ExitDoubt::Malformed);
        };
        let Some(started) = fields.nth(18).and_then(|field| field.parse::<u64>().ok()) else {
            return ExitProof::Unproven(ExitDoubt::StartUnparsed);
        };
        if i64::try_from(started) != Ok(self.started.0) {
            ExitProof::Exited(ExitEvidence::Reborn)
        } else if matches!(state, "Z" | "X") {
            ExitProof::Exited(ExitEvidence::Defunct)
        } else {
            ExitProof::Running
        }
    }
}

impl FindsSeatProcesses for HerdrCli {
    fn harness_process(&self, route: &HerdrRoute, session: &str) -> Option<Process> {
        use crate::claude::ReadsClaudeSessions;
        let processes = self.foreground_processes(route)?;
        processes
            .iter()
            .find(|process| {
                process.arguments.windows(2).any(|pair| {
                    (pair[0] == "--session-id" || pair[0] == "--resume" || pair[0] == "resume")
                        && pair[1] == session
                }) || self
                    .claude_sessions
                    .session_of(process.process_id)
                    .as_deref()
                    == Some(session)
            })
            .and_then(|process| FlowStore::process_identity_for_pid(process.process_id))
    }

    fn panes_holding(&self, herdr_session_name: &str, session: &str) -> Option<Vec<HerdrRoute>> {
        let snapshot = self.session_snapshot(herdr_session_name)?;
        let agents = snapshot
            .pointer("/result/snapshot/agents")
            .and_then(serde_json::Value::as_array)?;
        let field = |agent: &serde_json::Value, key: &str| {
            agent
                .get(key)
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned)
        };
        Some(
            agents
                .iter()
                .filter(|agent| {
                    agent
                        .pointer("/agent_session/value")
                        .and_then(serde_json::Value::as_str)
                        == Some(session)
                })
                .filter_map(|agent| {
                    Some(HerdrRoute {
                        herdr_session_name: signal_flow::HerdrSessionName(
                            herdr_session_name.to_owned(),
                        ),
                        herdr_agent_name: signal_flow::HerdrAgentName(
                            field(agent, "name").unwrap_or_default(),
                        ),
                        herdr_pane_id: signal_flow::HerdrPaneId(field(agent, "pane_id")?),
                        herdr_terminal_id: signal_flow::HerdrTerminalId(field(
                            agent,
                            "terminal_id",
                        )?),
                    })
                })
                .collect(),
        )
    }
}

/// Whether a readable snapshot shows the pane a restart created, by its pane
/// and terminal; None when Herdr cannot be read.
trait ShowsCreatedPane {
    fn shows_created(&self, pane: &HerdrPaneBinding) -> Option<bool>;
}

impl ShowsCreatedPane for HerdrCli {
    fn shows_created(&self, pane: &HerdrPaneBinding) -> Option<bool> {
        let snapshot = self.session_snapshot(&pane.herdr_session_name.0)?;
        let shown = |list: &str| {
            snapshot
                .pointer(list)
                .and_then(serde_json::Value::as_array)
                .is_some_and(|entries| {
                    entries.iter().any(|entry| {
                        entry.get("pane_id").and_then(serde_json::Value::as_str)
                            == Some(pane.herdr_pane_id.0.as_str())
                            && entry.get("terminal_id").and_then(serde_json::Value::as_str)
                                == Some(pane.herdr_terminal_id.0.as_str())
                    })
                })
        };
        snapshot.pointer("/result/snapshot/agents")?;
        Some(shown("/result/snapshot/agents") || shown("/result/snapshot/panes"))
    }
}

impl DiscardsCreatedPane for HerdrCli {
    fn discard_created(&self, pane: &HerdrPaneBinding) -> bool {
        match self.shows_created(pane) {
            None => return false,
            Some(false) => return true,
            Some(true) => {}
        }
        use crate::emission::{AddressesHerdrSession, ReadsProcessReply};
        use crate::generated::emission::{Emittable, HerdrCommand, HerdrSessionCommand};
        let closed = HerdrCommand::in_session(
            &pane.herdr_session_name,
            HerdrSessionCommand::ClosePane(pane.herdr_pane_id.clone()),
        )
        .emit(self)
        .succeeded();
        closed && self.shows_created(pane) == Some(false)
    }
}

/// What a restart resumes its session with, composed and validated before
/// the old harness is closed. It is held in memory from Closing through
/// Spawning, so the launch validated is the launch resumed; a Nexus that
/// takes up a restart another left composes it again, by the same steps,
/// before it touches the old seat. A reopen after a failure runs the same
/// launch again.
#[derive(Clone)]
struct ResumeLaunch {
    composed_launch: signal_flow::ComposedLaunch,
    root: meta_signal_flow::Root,
    harness_arguments: Vec<String>,
}

/// A restart under way, and the launch it resumes with. A Codex thread's
/// restart carries the configuration its thread is to be given
/// (`codex_refresh`), applied once its old TUI is closed and never again by
/// a reopen, which attaches a TUI to the thread as it then runs.
struct PreparedHarnessReset {
    record: HarnessResetRecord,
    resume_launch: ResumeLaunch,
    codex_refresh: Option<crate::codex_refresh::CodexRefresh>,
}

/// The closed seat and any Codex subscription holding its freshly loaded
/// thread until the replacement TUI has attached.
struct ClosedHarnessReset {
    prepared: PreparedHarnessReset,
    subscription: Option<crate::codex::CodexUserItemSubscription>,
}

/// A run not bound, its pane shown gone, and the record written Failed, its
/// old seat that pane and the harness it showed: the launch it ran and the
/// failure's answer.
struct FailedRun {
    failed: HarnessResetRecord,
    resume_launch: ResumeLaunch,
    response: Output,
}

/// How one run of a resume ended.
enum Resumption {
    /// Bound, Interrupted, or refused: the answer.
    Answered(Box<Output>),
    Failed(Box<FailedRun>),
}

/// What became of a Failed restart's automatic reopen.
enum Reopening {
    /// Closed written with the run counted: the resume runs again.
    Reopened(Box<PreparedHarnessReset>),
    /// Not taken, the record as it was: Stopped, the bound spent, the record
    /// no longer the Failed one, or the seat not proven quiescent.
    Kept,
    /// The resume refused again before any pane: Failed, the run counted.
    Refused(Box<Output>),
}

/// The title a resumed Codex thread is given: the one a launch composes, as
/// its thread's name, which its TUI shows as the tab's title, and as its new
/// workspace's label. A Claude resume is titled by its own command, `--name`
/// and the label shown before its agent runs.
trait TitlesResume {
    fn titled_resume(
        &self,
        record: &HarnessResetRecord,
        launch: &signal_flow::ComposedLaunch,
        pane: &HerdrPaneBinding,
    ) -> Result<(), HarnessResetFailure>;
}

impl TitlesResume for RunningNexus {
    fn titled_resume(
        &self,
        record: &HarnessResetRecord,
        launch: &signal_flow::ComposedLaunch,
        pane: &HerdrPaneBinding,
    ) -> Result<(), HarnessResetFailure> {
        use crate::codex::{NamesBoundCodexThread, PlacesCodexThreads};
        use crate::herdr::launch::TitlesClaudeSession;
        use crate::title::TitlesLaunch;
        if launch.harness_kind != HarnessKind::Codex {
            return Ok(());
        }
        let refused = |reason: String| HarnessResetFailure::ResumeRefused(reason);
        let title = self
            .herdr
            .launch_title(&launch.launch_profile, record.flow_id.clone())
            .map_err(|error| refused(format!("TitleRefused: {error}")))?;
        self.flow_codex_adapter(&record.flow_id.0, &launch.launch_profile.model_name.0)
            .map_err(|error| refused(format!("CodexEndpointAbsent: {error}")))?
            .name_bound_thread(&record.native_session_id.0, &title)
            .map_err(|error| refused(format!("CodexNamingRefused: {error}")))?;
        self.herdr
            .label_herdr_workspace(pane, &title)
            .map_err(|error| refused(format!("WorkspaceLabelRefused: {error}")))
    }
}

/// The steps of one restart, each run under the gate unless it says not.
trait ResetsHarnessInSteps {
    /// The checks, the resume composed and validated, then Closing written;
    /// a retry of a Failed restart is written Closing again, so its old
    /// harness is reconciled first. A refusal writes nothing.
    /// At an idle event the seat is restarted whatever it shows; asked
    /// otherwise, a working seat's restart is ordered for its next idle
    /// event and answered HarnessResetQueued.
    fn begun(
        &self,
        flow_id: &str,
        at_idle_event: bool,
    ) -> Result<PreparedHarnessReset, Box<Output>>;
    /// The checks of a seat out of reach: its harness proven exited, as
    /// nothing of its pane can show it, then Closing written by `closing`.
    fn moved_begun(
        &self,
        flow_id: &str,
        at_idle_event: bool,
        node: FlowNode,
        route: HerdrRoute,
        address: signal_flow::Address,
    ) -> Result<PreparedHarnessReset, Box<Output>>;
    /// The resume composed and validated, then, under the gate, Closing
    /// written for the old seat at `route` and its harness `process_option`.
    fn closing(
        &self,
        flow_id: &str,
        node: FlowNode,
        route: HerdrRoute,
        address: signal_flow::Address,
        process_option: Option<Process>,
    ) -> Result<PreparedHarnessReset, Box<Output>>;
    /// A working seat's restart ordered for its next idle event, answered
    /// HarnessResetQueued; Busy when another replacement is ordered for its
    /// Address.
    fn queue_harness_reset(&self, address: &signal_flow::Address, flow_id: &str) -> Output;
    /// The rest of a restart once its old harness is closed, or its
    /// refusal: the seat resumed, and its waiting queue handed over.
    fn restarted_after(
        &self,
        flow_id: &str,
        closed: Result<ClosedHarnessReset, Box<Output>>,
    ) -> Output;
    /// The old pane closed, or found gone, and its harness proven exited:
    /// Closed written. Anything else is Failed.
    fn closed_old(&self, prepared: PreparedHarnessReset)
    -> Result<ClosedHarnessReset, Box<Output>>;
    /// Closed written for an old seat proven gone, then a Codex thread
    /// loaded again with the clients now configured.
    fn closed_and_refreshed(
        &self,
        record: HarnessResetRecord,
        resume_launch: ResumeLaunch,
        codex_refresh: Option<crate::codex_refresh::CodexRefresh>,
    ) -> Result<ClosedHarnessReset, Box<Output>>;
    /// From Closed: each run resumed, and reopened by itself after a
    /// failure while the bound and the seat allow.
    fn resumed(&self, closed: ClosedHarnessReset) -> Output;
    /// One run from Closed: Opening written, the pane opened and recorded
    /// Spawning, the harness resumed with the prepared launch and bound off
    /// the gate, then bound or abandoned under it.
    fn resumed_once(&self, prepared: PreparedHarnessReset) -> Resumption;
    /// A Failed restart opened again by itself: under the bound, its old
    /// seat's harness recorded and exited within `patience`, the record
    /// unchanged and the seat proven quiescent, Closed written with the run
    /// counted, reusing the launch composed for this explicit operation.
    fn reopened(
        &self,
        failed: HarnessResetRecord,
        resume_launch: ResumeLaunch,
        patience: Duration,
    ) -> Reopening;
    /// Whether the old seat's harness is recorded and, by its birth, exited
    /// now or within `patience`. Reads only.
    fn exit_witness(
        &self,
        record: &HarnessResetRecord,
        patience: Duration,
    ) -> Result<(), MissingExit>;
    /// Whether, as Herdr and the kernel show it now, nothing holds the
    /// session: the old seat's harness recorded and exited, its pane gone,
    /// and no pane of the old seat's, the flow's or `herdr_session_name`
    /// Herdr session holding the session; for an old seat out of reach, its
    /// harness proven exited and no pane of a session in reach holding the
    /// session. Reads only.
    fn proven_quiescent(&self, record: &HarnessResetRecord, herdr_session_name: &str) -> bool;
    /// The Herdr sessions a pane holding the session is looked for in: the
    /// old seat's, and the flow's own route's, each one in reach.
    fn seat_sessions(&self, record: &HarnessResetRecord) -> BTreeSet<String>;
    /// The Herdr session a resume opens its pane in: the configured one,
    /// as every launch's.
    fn resume_session_name(&self, record: &HarnessResetRecord) -> String;
    /// The launch a resume runs: the current declaration's modules, the
    /// flow's own Model, this Nexus's hooks; no brief. Composed, its root
    /// and harness flags read, and its command line rehearsed; nothing is
    /// written and no pane is touched.
    fn resume_launch(
        &self,
        record: &HarnessResetRecord,
    ) -> Result<ResumeLaunch, ResumeLaunchRefusal>;
    /// The resume's command line built as the spawn builds it, with its
    /// title, its settings and its session, and checked as the spawn checks
    /// it; only the pane, which does not exist yet, is a placeholder.
    fn rehearsed(
        &self,
        record: &HarnessResetRecord,
        launch: &signal_flow::ComposedLaunch,
        effects: &crate::generated::starter::ComposedEffects,
        harness_arguments: &[String],
    ) -> Result<(), HarnessResetFailure>;
    /// Off the gate: the pane holds the same FlowId, session and Model,
    /// verified as an adopted seat is, with the birth of its harness.
    fn verified_resume(
        &self,
        record: &HarnessResetRecord,
        pane: &HerdrPaneBinding,
        model: &str,
    ) -> Result<SeatBirth, HarnessResetFailure>;
    /// The resumed seat bound in one write; then its queue is handed to it,
    /// off the gate.
    fn bound(&self, record: &HarnessResetRecord, birth: SeatBirth) -> Output;
    /// A resume that did not bind: its old seat rewritten to its pane and
    /// `spawned`, the harness that pane showed, then the pane discarded and
    /// the record Failed, or, the pane not shown gone, Interrupted.
    fn abandoned(
        &self,
        record: HarnessResetRecord,
        pane: HerdrPaneBinding,
        failure: HarnessResetFailure,
        resume_launch: ResumeLaunch,
        spawned: Option<Process>,
    ) -> Resumption;
    fn written(&self, record: &HarnessResetRecord) -> bool;
    fn failed(&self, record: HarnessResetRecord, failure: HarnessResetFailure) -> Output;
    fn interrupted(&self, record: HarnessResetRecord, pane: Option<HerdrPaneBinding>) -> Output;
    /// The native model the flow runs: its role's, else its launch's.
    fn actual_model(&self, flow_id: &str) -> Option<String>;
    /// The flow's latest launch profile.
    fn last_profile(&self, flow_id: &str) -> Option<signal_flow::LaunchProfile>;
    /// Every pane Herdr shows holding the session closed, and `pane`
    /// discarded; whether Herdr then shows the session held nowhere.
    fn quiesced(&self, record: &HarnessResetRecord, pane: Option<&HerdrPaneBinding>) -> bool;
    /// The flow's row as the restart sees it, at `route`.
    fn seat_node(&self, record: &HarnessResetRecord, route: HerdrRoute) -> Option<FlowNode>;
}

/// A refusal of a restart, naming its flow.
trait AnswersHarnessResetFailure {
    fn answer(&self, flow_id: &str) -> Output;
}

impl AnswersHarnessResetFailure for HarnessResetFailure {
    fn answer(&self, flow_id: &str) -> Output {
        let flow_id = flow_id.to_owned();
        Output::HarnessResetRefused(match self {
            HarnessResetFailure::CloseRefused | HarnessResetFailure::CloseUnproven => {
                HarnessResetRefusal::CloseRefused(signal_flow::FlowId(flow_id))
            }
            HarnessResetFailure::ResumeRefused(category) => {
                HarnessResetRefusal::ResumeRefused(ResumeRefused_Data {
                    flow_id: signal_flow::FlowId(flow_id),
                    string: category.clone(),
                })
            }
            HarnessResetFailure::BindMismatch => {
                HarnessResetRefusal::ResumeRefused(ResumeRefused_Data {
                    flow_id: signal_flow::FlowId(flow_id),
                    string: "BindMismatch".into(),
                })
            }
            HarnessResetFailure::Stopped => HarnessResetRefusal::Busy(signal_flow::FlowId(flow_id)),
        })
    }
}

/// A store that could not be written or read, as a restart answers it.
trait RefusesStoreForHarnessReset {
    fn refused(self) -> Output;
}

impl RefusesStoreForHarnessReset for StoreError {
    fn refused(self) -> Output {
        Output::Refused(Refusal::Store(self.to_string()))
    }
}

impl ResetsHarnessInSteps for RunningNexus {
    fn queue_harness_reset(&self, address: &signal_flow::Address, flow_id: &str) -> Output {
        use crate::store::metaflow::SleepsMetaflows;
        use crate::store::ordered_replacement::{
            OrderedReplacement, OrdersReplacements, ReplacementOrder,
        };
        let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
        if !EffectAuthority::owns(address)
            || !matches!(self.store.metaflow_awake_as(flow_id), Ok(Some(row)) if row.address == *address)
        {
            return Output::HarnessResetRefused(HarnessResetRefusal::Busy(signal_flow::FlowId(
                flow_id.into(),
            )));
        }
        let flow = signal_flow::FlowId(flow_id.to_owned());
        match self.store.ordered_replacement(address) {
            Ok(Some(order))
                if order.predecessor.0 == flow_id
                    && order.replacement_order == ReplacementOrder::HarnessReset =>
            {
                return Output::HarnessResetQueued(flow);
            }
            Ok(Some(_)) => return Output::HarnessResetRefused(HarnessResetRefusal::Busy(flow)),
            Ok(None) => {}
            Err(error) => return error.refused(),
        }
        if let Err(error) = self.store.order_replacement(OrderedReplacement {
            address: address.clone(),
            predecessor: crate::generated::memory::Predecessor(flow_id.to_owned()),
            replacement_order: ReplacementOrder::HarnessReset,
        }) {
            return error.refused();
        }
        eprintln!("flow-nexus: flow {flow_id} works; its restart waits for its idle event");
        Output::HarnessResetQueued(flow)
    }

    fn restarted_after(
        &self,
        flow_id: &str,
        closed: Result<ClosedHarnessReset, Box<Output>>,
    ) -> Output {
        let response = match closed {
            Ok(closed) => self.resumed(closed),
            Err(response) => return *response,
        };
        // The queue that waited goes through the ordinary delivery custody.
        if let Output::HarnessResetCompleted(_) = &response
            && !EffectAuthority::revoked()
            && let Ok(Some(metaflow)) =
                crate::store::metaflow::SleepsMetaflows::metaflow_awake_as(&*self.store, flow_id)
        {
            crate::waking::SleepsAndWakesSeats::drain_awake(self, &metaflow.address);
        }
        response
    }

    fn begun(
        &self,
        flow_id: &str,
        at_idle_event: bool,
    ) -> Result<PreparedHarnessReset, Box<Output>> {
        use crate::store::address_hold::HoldsLaunchAddress;
        use crate::store::metaflow::SleepsMetaflows;
        use crate::waking::{HoldsWakingMetaflows, ReadsClaudeDelivery};
        let refused = |refusal: fn(signal_flow::FlowId) -> HarnessResetRefusal| {
            Err(Box::new(Output::HarnessResetRefused(refusal(
                signal_flow::FlowId(flow_id.to_owned()),
            ))))
        };
        let node = match self.store.flow_node(flow_id) {
            Ok(Some(node)) => node,
            Ok(None) => return refused(HarnessResetRefusal::UnknownFlow),
            Err(error) => return Err(Box::new(error.refused())),
        };
        match self.store.harness_reset_record(flow_id) {
            Ok(None) => {}
            Ok(Some(record)) => {
                return match record.harness_reset_phase {
                    HarnessResetPhase::Failed(_) | HarnessResetPhase::Closed => {
                        refused(HarnessResetRefusal::Asleep)
                    }
                    HarnessResetPhase::Interrupted(_) => refused(HarnessResetRefusal::Interrupted),
                    _ => refused(HarnessResetRefusal::Busy),
                };
            }
            Err(error) => return Err(Box::new(error.refused())),
        }
        let dormant_at = match self.dormant_at(flow_id) {
            Ok(address) => address,
            Err(error) => return Err(Box::new(error.refused())),
        };
        // A seat in a session this Nexus does not reach is moved into the
        // configured one; an exit witnessed there left it Exited, or its
        // seat Ended, and its Address Asleep with it as the last flow.
        let moving = matches!(
            &node.herdr_route_selection,
            HerdrRouteSelection::Available(route) if self.out_of_reach(&route.herdr_session_name)
        );
        // The last flow of an Asleep metaflow has no harness to close.
        if !node.flow_lifecycle.is_live()
            && !(moving
                && node.flow_lifecycle == signal_flow::FlowLifecycle::Exited
                && dormant_at.is_some())
        {
            return if dormant_at.is_some() {
                refused(HarnessResetRefusal::Asleep)
            } else {
                refused(HarnessResetRefusal::Unsupported)
            };
        }
        if node.session_id.0.is_empty() {
            return refused(HarnessResetRefusal::NoHeldSession);
        }
        let HerdrRouteSelection::Available(route) = node.herdr_route_selection.clone() else {
            return refused(HarnessResetRefusal::Unsupported);
        };
        let address = match self.store.metaflow_awake_as(flow_id) {
            Ok(Some(metaflow)) => metaflow.address,
            Ok(None) => match dormant_at.filter(|_| moving) {
                Some(address) => address,
                None => return refused(HarnessResetRefusal::Unsupported),
            },
            Err(error) => return Err(Box::new(error.refused())),
        };
        use crate::store::down::RecordsDown;
        match self.store.down(&address) {
            Ok(None) => {}
            Ok(Some(_)) => return refused(HarnessResetRefusal::Asleep),
            Err(error) => return Err(Box::new(error.refused())),
        }
        if self.waking.is_waking(&address) || !matches!(self.store.address_hold(flow_id), Ok(None))
        {
            return refused(HarnessResetRefusal::Busy);
        }
        // A Claude session resumes from its transcript; a Codex thread is
        // kept by its app-server.
        if node.harness_kind == HarnessKind::Claude && self.claude_transcript(&node).is_none() {
            return refused(HarnessResetRefusal::TranscriptAbsent);
        }
        // The thread resumes on the model it runs; a NextModel waits for its
        // next fresh thread and does not refuse this one.
        match self.actual_model(flow_id) {
            Some(actual)
                if matches!(
                    self.store.admits_native_model(&address, flow_id, &actual),
                    Ok(true)
                ) => {}
            _ => {
                return Err(Box::new(Output::HarnessResetRefused(
                    HarnessResetRefusal::ResumeRefused(ResumeRefused_Data {
                        flow_id: signal_flow::FlowId(flow_id.to_owned()),
                        string: "ModelDiffers".into(),
                    }),
                )));
            }
        }
        use crate::store::current_seat::{CurrentSeatRead, RecordsCurrentSeats};
        match self.store.current_seat(flow_id) {
            Ok(CurrentSeatRead::Known(row)) => {
                if row.seat_standing == crate::generated::memory::SeatStanding::Ended {
                    if !moving {
                        return refused(HarnessResetRefusal::Asleep);
                    }
                } else if !row.background_work.0.is_empty() {
                    return Err(Box::new(self.queue_harness_reset(&address, flow_id)));
                }
            }
            Ok(CurrentSeatRead::NoRecord) => {}
            Err(error) => return Err(Box::new(error.refused())),
        }
        if moving {
            return self.moved_begun(flow_id, at_idle_event, node, route, address);
        }
        let presence = self.herdr.pane_presence(&node);
        match presence {
            PanePresence::Unknown => return refused(HarnessResetRefusal::CloseRefused),
            // A working seat is restarted at its next idle event: asked
            // now, the restart is ordered for it and answered HarnessResetQueued.
            PanePresence::Present if !at_idle_event => {
                use crate::generated::memory::{SeatActivity, SeatStanding};
                use crate::store::current_seat::SeatDecision;
                let resting = match self.store.seat_decision(flow_id) {
                    Ok(SeatDecision::Observed(SeatStanding::Alive(activity))) => {
                        activity == SeatActivity::Resting
                    }
                    _ => return refused(HarnessResetRefusal::Busy),
                };
                if !resting {
                    return Err(Box::new(self.queue_harness_reset(&address, flow_id)));
                }
            }
            PanePresence::Present => {}
            PanePresence::Bare | PanePresence::Absent => {}
        }
        // The harness the old pane shows running the session, else the
        // birth a restart recorded for the seat at this route. None proves
        // no exit; nor does a pane's absence: a harness can outlive its
        // pane. Refused here, nothing is written and the old state stands.
        let shown = match presence {
            PanePresence::Present | PanePresence::Bare => {
                self.herdr.harness_process(&route, &node.session_id.0)
            }
            PanePresence::Absent | PanePresence::Unknown => None,
        };
        let recorded = match self.moved_seat_birth(flow_id, &route) {
            Ok(birth) => birth,
            Err(error) => return Err(Box::new(error.refused())),
        };
        let Some(process) = shown.or(recorded) else {
            eprintln!(
                "flow-nexus: restart of flow {flow_id} refused: {:?}: no harness of pane {} is seen or recorded",
                MissingExit::ExitUnwitnessed,
                route.herdr_pane_id.0
            );
            return Err(Box::new(
                HarnessResetFailure::ResumeRefused(format!("{:?}", MissingExit::ExitUnwitnessed))
                    .answer(flow_id),
            ));
        };
        // A fresh HarnessReset needs a genuinely live seat. A birth token
        // alone cannot authorize a resume from a missing or bare pane.
        let proof = process.exit_proof(&ProcFs);
        if matches!(proof, ExitProof::Exited(_)) {
            return refused(HarnessResetRefusal::Asleep);
        }
        if presence != PanePresence::Present || proof != ExitProof::Running {
            eprintln!(
                "flow-nexus: restart of flow {flow_id} refused: {:?}: pane {:?}, harness pid {} started {}, {proof:?}",
                MissingExit::ExitUnproven,
                presence,
                process.pid.0,
                process.started.0
            );
            return Err(Box::new(
                HarnessResetFailure::ResumeRefused(format!("{:?}", MissingExit::ExitUnproven))
                    .answer(flow_id),
            ));
        }
        self.closing(flow_id, node, route, address, Some(process))
    }

    fn moved_begun(
        &self,
        flow_id: &str,
        at_idle_event: bool,
        node: FlowNode,
        route: HerdrRoute,
        address: signal_flow::Address,
    ) -> Result<PreparedHarnessReset, Box<Output>> {
        use crate::generated::memory::{SeatActivity, SeatStanding};
        use crate::store::current_seat::{RecordsCurrentSeats, SeatDecision};
        // A seat still at work, as its native harness reports it, is
        // restarted at its next idle event, as any working seat is.
        if !at_idle_event
            && matches!(
                self.store.seat_decision(flow_id),
                Ok(SeatDecision::Observed(SeatStanding::Alive(activity)))
                    if activity != SeatActivity::Resting
            )
        {
            return Err(Box::new(self.queue_harness_reset(&address, flow_id)));
        }
        let recorded = match self.store.seat_birth(flow_id) {
            Ok(birth) => birth
                .filter(|birth| {
                    birth.herdr_route.herdr_session_name == route.herdr_session_name
                        && birth.herdr_route.herdr_pane_id == route.herdr_pane_id
                        && birth.herdr_route.herdr_terminal_id == route.herdr_terminal_id
                })
                .map(|birth| birth.process),
            Err(error) => return Err(Box::new(error.refused())),
        };
        if let Err(missing) =
            self.moved_exit(&node.harness_kind, &node.session_id.0, recorded.as_ref())
        {
            eprintln!(
                "flow-nexus: restart of flow {flow_id} refused: {missing:?}: its seat, pane {} of Herdr session {}, is out of reach and its harness is not proven exited",
                route.herdr_pane_id.0, route.herdr_session_name.0
            );
            return Err(Box::new(
                HarnessResetFailure::ResumeRefused(format!("{missing:?}")).answer(flow_id),
            ));
        }
        self.closing(flow_id, node, route, address, recorded)
    }

    fn closing(
        &self,
        flow_id: &str,
        node: FlowNode,
        route: HerdrRoute,
        address: signal_flow::Address,
        process_option: Option<Process>,
    ) -> Result<PreparedHarnessReset, Box<Output>> {
        use crate::store::address_hold::HoldsLaunchAddress;
        use crate::store::down::RecordsDown;
        use crate::store::metaflow::SleepsMetaflows;
        use crate::waking::HoldsWakingMetaflows;
        let refused = |refusal: fn(signal_flow::FlowId) -> HarnessResetRefusal| {
            Err(Box::new(Output::HarnessResetRefused(refusal(
                signal_flow::FlowId(flow_id.to_owned()),
            ))))
        };
        let moving = self.out_of_reach(&route.herdr_session_name);
        let record = HarnessResetRecord {
            flow_id: signal_flow::FlowId(flow_id.to_owned()),
            native_session_id: signal_flow::NativeSessionId(node.session_id.0.clone()),
            address,
            old_seat: OldSeat {
                herdr_route: route,
                process_option,
            },
            harness_reset_phase: HarnessResetPhase::Closing,
            attempts: meta_signal_flow::Attempts(1),
        };
        // Refused here, nothing is written and the old harness runs on.
        let resume_launch = self
            .resume_launch(&record)
            .map_err(|failure| Box::new(failure.answer(flow_id)))?;
        // A Codex thread is given the clients now configured: its
        // configuration composed here, where a refusal closes nothing.
        let codex_refresh = match node.harness_kind {
            HarnessKind::Codex => {
                use crate::codex_refresh::RefreshesCodexThread;
                Some(
                    self.composed_codex_refresh(&record, &resume_launch.composed_launch)
                        .map_err(|failure| Box::new(failure.answer(flow_id)))?,
                )
            }
            HarnessKind::Claude => None,
        };
        let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
        if !EffectAuthority::owns(&record.address)
            || !matches!(self.store.flow_node(flow_id), Ok(Some(current)) if current == node)
            || !(matches!(self.store.metaflow_awake_as(flow_id), Ok(Some(current)) if current.address == record.address)
                || moving
                    && matches!(self.dormant_at(flow_id), Ok(Some(current)) if current == record.address))
            || !matches!(self.store.down(&record.address), Ok(None))
            || !matches!(self.store.harness_reset_record(flow_id), Ok(None))
            || !matches!(self.store.address_hold(flow_id), Ok(None))
            || self.waking.is_waking(&record.address)
        {
            return refused(HarnessResetRefusal::Busy);
        }
        if !self.written(&record) {
            return Err(Box::new(StoreError::StateInvariant.refused()));
        }
        Ok(PreparedHarnessReset {
            record,
            resume_launch,
            codex_refresh,
        })
    }

    fn closed_old(
        &self,
        prepared: PreparedHarnessReset,
    ) -> Result<ClosedHarnessReset, Box<Output>> {
        use crate::delivery::lease::LeasesPanes;
        let PreparedHarnessReset {
            record,
            resume_launch,
            codex_refresh,
        } = prepared;
        if EffectAuthority::revoked() {
            return Err(Box::new(StoreError::StateInvariant.refused()));
        }
        let Some(old) = self.seat_node(&record, record.old_seat.herdr_route.clone()) else {
            return Err(Box::new(
                self.failed(record, HarnessResetFailure::CloseUnproven),
            ));
        };
        if self.out_of_reach(&record.old_seat.herdr_route.herdr_session_name) {
            // The old pane is in a session this Nexus does not reach and no
            // longer serves: its close, owed there, is settled as done, and
            // this line is its record.
            let route = &record.old_seat.herdr_route;
            eprintln!(
                "flow-nexus: restart of flow {flow_id} moves it out of Herdr session {session}: its pane {pane} there is not closed; the close owed to that session, no longer served, is settled",
                flow_id = record.flow_id.0,
                session = route.herdr_session_name.0,
                pane = route.herdr_pane_id.0
            );
            if !self.proven_quiescent(&record, &self.resume_session_name(&record)) {
                return Err(Box::new(
                    self.failed(record, HarnessResetFailure::CloseUnproven),
                ));
            }
            return self.closed_and_refreshed(record, resume_launch, codex_refresh);
        }
        match self.herdr.pane_ownership(&old) {
            PaneOwnership::Owned | PaneOwnership::Bare => {
                let closed = {
                    let _lease = self.pane_leases.hold(&record.old_seat.herdr_route);
                    self.perform(Operation::Close(old.clone()))
                };
                if closed != Outcome::Closed {
                    return Err(Box::new(
                        self.failed(record, HarnessResetFailure::CloseRefused),
                    ));
                }
            }
            PaneOwnership::Absent => {}
            PaneOwnership::Unknown => {
                return Err(Box::new(
                    self.failed(record, HarnessResetFailure::CloseRefused),
                ));
            }
            PaneOwnership::Foreign | PaneOwnership::Unproven | PaneOwnership::Unidentified => {
                return Err(Box::new(
                    self.failed(record, HarnessResetFailure::CloseUnproven),
                ));
            }
        }
        // Closed only by positive identity: the pane gone, no pane holding
        // the session, and the recorded harness proven exited by its birth;
        // a seat with no harness recorded is never Closed.
        let gone = self.herdr.pane_presence(&old) == PanePresence::Absent
            && self
                .seat_sessions(&record)
                .iter()
                .all(|herdr_session_name| {
                    self.herdr.holds_native_session(herdr_session_name, &old) == Some(false)
                })
            && record
                .old_seat
                .process_option
                .as_ref()
                .is_some_and(|process| matches!(process.exit_proof(&ProcFs), ExitProof::Exited(_)));
        if !gone {
            return Err(Box::new(
                self.failed(record, HarnessResetFailure::CloseUnproven),
            ));
        }
        self.closed_and_refreshed(record, resume_launch, codex_refresh)
    }

    fn closed_and_refreshed(
        &self,
        record: HarnessResetRecord,
        resume_launch: ResumeLaunch,
        codex_refresh: Option<crate::codex_refresh::CodexRefresh>,
    ) -> Result<ClosedHarnessReset, Box<Output>> {
        let closed = HarnessResetRecord {
            harness_reset_phase: HarnessResetPhase::Closed,
            ..record
        };
        if !self.written(&closed) {
            return Err(Box::new(StoreError::StateInvariant.refused()));
        }
        // No TUI and no responder is subscribed to the Idle thread now: it
        // is loaded again with the configuration of the clients now
        // configured, before a TUI attaches to it.
        let subscription = if let Some(refresh) = codex_refresh {
            use crate::codex_refresh::RefreshesCodexThread;
            match self.applied_codex_refresh(&closed, refresh) {
                Ok(subscription) => Some(subscription),
                Err(failure) => {
                    eprintln!(
                        "flow-nexus: restart of flow {flow_id} did not give its thread the clients now configured: {failure:?}",
                        flow_id = closed.flow_id.0
                    );
                    return Err(Box::new(self.failed(closed, failure)));
                }
            }
        } else {
            None
        };
        Ok(ClosedHarnessReset {
            prepared: PreparedHarnessReset {
                record: closed,
                resume_launch,
                codex_refresh: None,
            },
            subscription,
        })
    }

    fn resumed(&self, closed: ClosedHarnessReset) -> Output {
        let ClosedHarnessReset {
            mut prepared,
            subscription: _subscription,
        } = closed;
        loop {
            let run = match self.resumed_once(prepared) {
                Resumption::Answered(response) => return *response,
                Resumption::Failed(run) => *run,
            };
            match self.reopened(run.failed, run.resume_launch, SPAWNED_EXIT_WAIT) {
                Reopening::Reopened(reopened) => prepared = *reopened,
                Reopening::Kept => return run.response,
                Reopening::Refused(refused) => return *refused,
            }
        }
    }

    fn resumed_once(&self, prepared: PreparedHarnessReset) -> Resumption {
        let PreparedHarnessReset {
            record,
            resume_launch,
            codex_refresh: _,
        } = prepared;
        let ResumeLaunch {
            composed_launch: launch,
            root,
            harness_arguments,
        } = resume_launch.clone();
        let flow_id = record.flow_id.clone();
        let opening = HarnessResetRecord {
            harness_reset_phase: HarnessResetPhase::Opening,
            ..record
        };
        // Durable intent, then release control to the actual native step.
        if !self.written(&opening) {
            return Resumption::Answered(Box::new(StoreError::StateInvariant.refused()));
        }
        let pane = match self.perform(Operation::Open(Open_Data {
            composed_launch: launch.clone(),
            root: root.clone(),
        })) {
            Outcome::Opened(pane) => pane,
            // Herdr may have made the pane before it refused: unproven.
            _ => return Resumption::Answered(Box::new(self.interrupted(opening, None))),
        };
        let spawning = HarnessResetRecord {
            harness_reset_phase: HarnessResetPhase::Spawning(pane.clone()),
            ..opening.clone()
        };
        let turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
        if !EffectAuthority::revoked() {
            match self
                .store
                .pane_assigned_elsewhere(&opening.address, &pane.route())
            {
                Ok(true) => {
                    return Resumption::Answered(Box::new(self.failed(
                        opening,
                        HarnessResetFailure::ResumeRefused("OpenPaneAssignedElsewhere".into()),
                    )));
                }
                Ok(false) => {}
                Err(error) => return Resumption::Answered(Box::new(error.refused())),
            }
        }
        let written = self.written(&spawning);
        drop(turn);
        if !written {
            self.close_revoked_spare(&pane);
            return Resumption::Answered(Box::new(StoreError::StateInvariant.refused()));
        }
        // A Codex thread is named with the title a launch composes before its
        // TUI attaches, so the tab shows it; refused, the pane is abandoned
        // as a resume that did not bind.
        if let Err(failure) = self.titled_resume(&spawning, &launch, &pane) {
            return self.abandoned(spawning, pane, failure, resume_launch, None);
        }
        let model = launch.launch_profile.model_name.clone();
        let request = launch.launch_profile.launch_request_id.clone();
        let verified = match self.perform(Operation::Resume(PaneLaunch {
            composed_launch: launch,
            root,
            herdr_pane_binding: pane.clone(),
            flow_id_option: Some(flow_id.clone()),
            native_session_id_option: Some(spawning.native_session_id.clone()),
            harness_arguments: crate::generated::operation::HarnessArguments(harness_arguments),
        })) {
            Outcome::Spawned(_) if !EffectAuthority::revoked() => {
                self.verified_resume(&spawning, &pane, &model.0)
            }
            Outcome::Failed(Failed_Data::SpawnRefused(_)) => {
                Err(HarnessResetFailure::ResumeRefused("SpawnRefused".into()))
            }
            _ => Err(HarnessResetFailure::ResumeRefused("Spawn".into())),
        };
        // The harness the pane shows running the session, seen before the
        // pane is discarded, so its exit is proven before any reopen.
        let spawned = match verified {
            Err(_) if !EffectAuthority::revoked() => self
                .herdr
                .harness_process(&pane.route(), &spawning.native_session_id.0),
            _ => None,
        };
        self.herdr.release_system_prompt(&request.0);
        if EffectAuthority::revoked()
            || !matches!(self.store.harness_reset_record(&flow_id.0), Ok(Some(current)) if current == spawning)
        {
            self.close_revoked_spare(&pane);
            return Resumption::Answered(Box::new(Output::HarnessResetRefused(
                HarnessResetRefusal::Busy(flow_id),
            )));
        }
        match verified {
            Ok(birth) => {
                let response = self.bound(&spawning, birth);
                self.close_revoked_spare(&pane);
                Resumption::Answered(Box::new(response))
            }
            Err(failure) => self.abandoned(spawning, pane, failure, resume_launch, spawned),
        }
    }

    fn reopened(
        &self,
        failed: HarnessResetRecord,
        resume_launch: ResumeLaunch,
        patience: Duration,
    ) -> Reopening {
        let flow_id = failed.flow_id.clone();
        let reopens = matches!(
            &failed.harness_reset_phase,
            HarnessResetPhase::Failed(failure) if *failure != HarnessResetFailure::Stopped
        ) && failed.attempts <= meta_signal_flow::Attempts(AUTOMATIC_REOPENS);
        if !reopens {
            return Reopening::Kept;
        }
        // Off the gate: the old seat's harness, as recorded, given its
        // moment to exit; never seen, nothing proves it gone.
        if let Err(missing) = self.exit_witness(&failed, patience) {
            let pane = &failed.old_seat.herdr_route.herdr_pane_id;
            match &failed.old_seat.process_option {
                Some(process) => eprintln!(
                    "flow-nexus: restart of flow {flow_id} stays Failed: {missing:?}: the harness of pane {pane}, pid {} started {}, is not proven exited",
                    process.pid.0,
                    process.started.0,
                    flow_id = flow_id.0,
                    pane = pane.0
                ),
                None => eprintln!(
                    "flow-nexus: restart of flow {flow_id} stays Failed: {missing:?}: no harness of pane {pane} was seen running the session",
                    flow_id = flow_id.0,
                    pane = pane.0
                ),
            }
            return Reopening::Kept;
        }
        let herdr_session_name = &resume_launch
            .composed_launch
            .launch_profile
            .herdr_session_name;
        if !self.proven_quiescent(&failed, &herdr_session_name.0) {
            eprintln!(
                "flow-nexus: restart of flow {flow_id} stays Failed: its session is not proven held nowhere",
                flow_id = flow_id.0
            );
            return Reopening::Kept;
        }
        let _turn = self
            .dispatch_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        // A Stop or a retry may have acted meanwhile.
        if EffectAuthority::revoked()
            || !matches!(self.store.harness_reset_record(&flow_id.0), Ok(Some(current)) if current == failed)
        {
            return Reopening::Kept;
        }
        let reopening = HarnessResetRecord {
            harness_reset_phase: HarnessResetPhase::Closed,
            attempts: meta_signal_flow::Attempts(failed.attempts.0 + 1),
            ..failed
        };
        if !self.written(&reopening) {
            return Reopening::Refused(Box::new(StoreError::StateInvariant.refused()));
        }
        eprintln!(
            "flow-nexus: restart of flow {flow_id} reopens its session by itself, run {}",
            reopening.attempts.0,
            flow_id = flow_id.0
        );
        Reopening::Reopened(Box::new(PreparedHarnessReset {
            record: reopening,
            resume_launch,
            codex_refresh: None,
        }))
    }

    fn exit_witness(
        &self,
        record: &HarnessResetRecord,
        patience: Duration,
    ) -> Result<(), MissingExit> {
        if self.out_of_reach(&record.old_seat.herdr_route.herdr_session_name) {
            let harness_kind = self
                .store
                .flow_node(&record.flow_id.0)
                .ok()
                .flatten()
                .map(|node| node.harness_kind)
                .ok_or(MissingExit::ExitUnwitnessed)?;
            return self.moved_exit(
                &harness_kind,
                &record.native_session_id.0,
                record.old_seat.process_option.as_ref(),
            );
        }
        match &record.old_seat.process_option {
            None => Err(MissingExit::ExitUnwitnessed),
            Some(process) => match process.exit_proof_within(&ProcFs, patience) {
                ExitProof::Exited(_) => Ok(()),
                ExitProof::Running | ExitProof::Unproven(_) => Err(MissingExit::ExitUnproven),
            },
        }
    }

    fn proven_quiescent(&self, record: &HarnessResetRecord, herdr_session_name: &str) -> bool {
        let Some(old) = self.seat_node(record, record.old_seat.herdr_route.clone()) else {
            return false;
        };
        let mut sessions = self.seat_sessions(record);
        sessions.insert(herdr_session_name.to_owned());
        // A pane out of reach is never read; its harness proven exited
        // stands for it.
        let moved = self.out_of_reach(&record.old_seat.herdr_route.herdr_session_name);
        self.exit_witness(record, Duration::ZERO).is_ok()
            && (moved || self.herdr.pane_presence(&old) == PanePresence::Absent)
            && sessions.iter().all(|herdr_session_name| {
                self.herdr.holds_native_session(herdr_session_name, &old) == Some(false)
            })
    }

    fn seat_sessions(&self, record: &HarnessResetRecord) -> BTreeSet<String> {
        let flows = self
            .store
            .flow_node(&record.flow_id.0)
            .ok()
            .flatten()
            .and_then(|node| match node.herdr_route_selection {
                HerdrRouteSelection::Available(route) => Some(route.herdr_session_name),
                HerdrRouteSelection::Unavailable => None,
            });
        std::iter::once(record.old_seat.herdr_route.herdr_session_name.clone())
            .chain(flows)
            .filter(|name| !self.out_of_reach(name))
            .map(|name| name.0)
            .collect()
    }

    fn resume_session_name(&self, record: &HarnessResetRecord) -> String {
        // The resumed seat opens in the one configured session, as every
        // launch does; the old seat's own when none can be read.
        use crate::launching::NamesLaunchSession;
        self.launch_session()
            .unwrap_or_else(|_| record.old_seat.herdr_route.herdr_session_name.clone())
            .0
    }

    fn resume_launch(
        &self,
        record: &HarnessResetRecord,
    ) -> Result<ResumeLaunch, ResumeLaunchRefusal> {
        use crate::launching::{ReadsHarnessArguments, ResolvesLaunchRoot};
        use crate::store::metaflow_declaration::ReadsMetaflowDeclarations;
        let refused = |category: &str| {
            ResumeLaunchRefusal::HarnessReset(HarnessResetFailure::ResumeRefused(category.into()))
        };
        let last = self.last_profile(&record.flow_id.0);
        let declared = self
            .store
            .metaflow_declaration(&record.address)
            .map_err(|_| refused("StoreRefused"))?;
        let herdr_session_name = self.resume_session_name(record);
        let (system_modules, prompt_modules, flow_kind, tool_set, leave_outs_option) =
            match (declared, last) {
                (Some(declared), _) => (
                    declared.system_modules,
                    declared.prompt_modules,
                    declared.flow_kind,
                    declared.tool_set,
                    None,
                ),
                (None, Some(profile)) => (
                    profile.system_modules,
                    profile.prompt_modules,
                    profile.flow_kind,
                    profile.tool_set,
                    profile.leave_outs_option,
                ),
                (None, None) => return Err(refused("Undeclared")),
            };
        let model_name = self
            .actual_model(&record.flow_id.0)
            .ok_or_else(|| refused("ModelUnknown"))?;
        let effort = self
            .store
            .incarnation_effort(&record.address, &model_name)
            .map_err(|_| refused("StoreRefused"))?;
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|elapsed| elapsed.as_nanos())
            .unwrap_or_default();
        let profile = signal_flow::LaunchProfile {
            launch_request_id: signal_flow::LaunchRequestId(format!(
                "restart-{}-{}-{nanos}",
                record.flow_id.0, record.attempts.0
            )),
            system_modules,
            prompt_modules,
            remembering: signal_flow::Remembering::Predecessors(signal_flow::RememberingDepth(0)),
            address: record.address.clone(),
            model_name: signal_flow::ModelName(model_name),
            effort: signal_flow::Effort(effort),
            flow_id_option: None,
            herdr_session_name: signal_flow::HerdrSessionName(herdr_session_name),
            leave_outs_option,
            flow_kind,
            tool_set,
            instruction_prompt: signal_flow::InstructionPrompt(String::new()),
        };
        let composed_launch = match self.perform(Operation::Compose(profile)) {
            Outcome::Composed(launch) => launch,
            _ => return Err(refused("NotComposed")),
        };
        Self::authorize_tool_catalog(
            &composed_launch.harness_kind,
            &composed_launch.launch_profile.tool_set,
        )
        .map_err(ResumeLaunchRefusal::ToolCatalog)?;
        let root = self
            .launch_root(&record.address)
            .map_err(|_| refused("RootRefused"))?;
        let harness_arguments = self
            .harness_arguments(&record.address)
            .map_err(|_| refused("MalformedHarnessFlags"))?;
        let effects = {
            use crate::store::harness_features::ReadsHarnessFeatures;
            self.store
                .launch_effects(&composed_launch)
                .map_err(|_| refused("StoreRefused"))?
        };
        self.rehearsed(record, &composed_launch, &effects, &harness_arguments)
            .map_err(ResumeLaunchRefusal::HarnessReset)?;
        Ok(ResumeLaunch {
            composed_launch,
            root,
            harness_arguments,
        })
    }

    fn rehearsed(
        &self,
        record: &HarnessResetRecord,
        launch: &signal_flow::ComposedLaunch,
        effects: &crate::generated::starter::ComposedEffects,
        harness_arguments: &[String],
    ) -> Result<(), HarnessResetFailure> {
        use crate::harness_command::{ClaudeCommandTitle, HarnessCommandResources};
        use crate::herdr::launch::{
            ChecksComposedLaunch, ConstructsHarnessCommand, NamesHerdrHarness, PreparesClaudePane,
            SpawnFailure,
        };
        use crate::title::TitlesLaunch;
        let refused = |category: String| HarnessResetFailure::ResumeRefused(category);
        let resources = match launch.harness_kind {
            HarnessKind::Claude => {
                let title = self
                    .herdr
                    .launch_title(&launch.launch_profile, record.flow_id.clone())
                    .map_err(|_| refused("TitleRefused".into()))?;
                HarnessCommandResources {
                    herdr_session: launch.launch_profile.herdr_session_name.clone().0,
                    agent: launch.launch_agent_name(),
                    // The pane is made only once the old harness is closed.
                    pane: "<pane>".into(),
                    program: launch.harness_kind.expected_harness().to_owned(),
                    codex_socket: None,
                    claude_settings: Some(
                        self.herdr
                            .claude_flag_settings(&launch.lean_start(effects.clone()))
                            .map_err(|error| refused(format!("Claude hooks setting: {error}")))?,
                    ),
                    claude_title: Some(ClaudeCommandTitle::Native(title)),
                    // The longest path a held system prompt is read by.
                    prompt_fd: Some(format!("/proc/{}/fd/{}", std::process::id(), i32::MAX)),
                    claude_session: None,
                    claude_resume: Some(record.native_session_id.clone().0),
                    thread: None,
                    composed_effects: effects.clone(),
                }
            }
            // A Codex TUI attaches to the thread its app-server keeps.
            HarnessKind::Codex => {
                // A restarted thread stays on the server it runs on.
                let endpoint = crate::codex::PlacesCodexThreads::flow_codex_endpoint(
                    self,
                    &record.flow_id.0,
                    &launch.launch_profile.model_name.0,
                )
                .map_err(|_| refused("CodexEndpointAbsent".into()))?;
                HarnessCommandResources {
                    herdr_session: launch.launch_profile.herdr_session_name.clone().0,
                    agent: launch.launch_agent_name(),
                    pane: "<pane>".into(),
                    program: endpoint.client_path.to_string_lossy().into_owned(),
                    codex_socket: Some(endpoint.socket.clone()),
                    claude_settings: None,
                    claude_title: None,
                    prompt_fd: None,
                    claude_session: None,
                    claude_resume: None,
                    thread: Some(record.native_session_id.clone().0),
                    composed_effects: effects.clone(),
                }
            }
        };
        self.herdr
            .harness_command(launch, resources, harness_arguments)
            .map(|_| ())
            .map_err(|failure| match failure {
                SpawnFailure::Refused(cause) | SpawnFailure::RefusedBeforeSubmit(cause) => {
                    refused(format!("{cause:?}"))
                }
                SpawnFailure::Unattempted(_) | SpawnFailure::NotSubmitted(_) => {
                    refused("CommandUnformed".into())
                }
            })
    }

    fn verified_resume(
        &self,
        record: &HarnessResetRecord,
        pane: &HerdrPaneBinding,
        model: &str,
    ) -> Result<SeatBirth, HarnessResetFailure> {
        use crate::binding::{ReadsProcessIdentity, VerifiesAdoptedSeat};
        use crate::herdr::launch::NamesHerdrHarness;
        let refused = |category: &str| HarnessResetFailure::ResumeRefused(category.into());
        // The harness the flow ran, and runs again: Claude, or a Codex TUI.
        let harness_kind = self
            .store
            .flow_node(&record.flow_id.0)
            .ok()
            .flatten()
            .map(|node| node.harness_kind)
            .ok_or_else(|| refused("UnknownFlow"))?;
        self.herdr
            .await_pane_rest(pane)
            .map_err(|_| refused("NotReady"))?;
        let snapshot = self
            .herdr
            .session_snapshot(&pane.herdr_session_name.0)
            .ok_or_else(|| refused("HerdrUnreadable"))?;
        let field = |agent: &serde_json::Value, key: &str| {
            agent
                .get(key)
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned)
        };
        let agent = snapshot
            .pointer("/result/snapshot/agents")
            .and_then(serde_json::Value::as_array)
            .and_then(|agents| {
                agents.iter().find(|agent| {
                    field(agent, "pane_id").as_deref() == Some(pane.herdr_pane_id.0.as_str())
                        && field(agent, "terminal_id").as_deref()
                            == Some(pane.herdr_terminal_id.0.as_str())
                        && field(agent, "agent").as_deref() == Some(harness_kind.expected_harness())
                })
            })
            .cloned()
            .ok_or_else(|| refused("PaneAbsent"))?;
        if agent
            .pointer("/agent_session/value")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|reported| reported != record.native_session_id.0)
        {
            return Err(HarnessResetFailure::BindMismatch);
        }
        let route = HerdrRoute {
            herdr_session_name: pane.herdr_session_name.clone(),
            herdr_agent_name: signal_flow::HerdrAgentName(
                field(&agent, "name").unwrap_or_else(|| pane.herdr_agent_name.clone().0),
            ),
            herdr_pane_id: pane.herdr_pane_id.clone(),
            herdr_terminal_id: pane.herdr_terminal_id.clone(),
        };
        let process = self
            .herdr
            .harness_process(&route, &record.native_session_id.0)
            .ok_or_else(|| refused("ProcessUnidentified"))?;
        let process_id =
            u32::try_from(process.pid.0).map_err(|_| refused("ProcessUnidentified"))?;
        let process_identity =
            ProcessIdentity::of(process_id).ok_or_else(|| refused("ProcessUnidentified"))?;
        let working_directory = std::fs::canonicalize(format!("/proc/{process_id}/cwd"))
            .ok()
            .and_then(|directory| directory.to_str().map(str::to_owned))
            .ok_or_else(|| refused("ProcessUnidentified"))?;
        let binding = FlowBinding {
            flow_id: record.flow_id.clone(),
            aspect: record.address.aspect.clone(),
            model_name: signal_flow::ModelName(model.to_owned()),
            harness_kind,
            native_session_id: record.native_session_id.clone(),
            herdr_workspace_id: pane.herdr_workspace_id.clone(),
            herdr_pane_id: pane.herdr_pane_id.clone(),
            herdr_tab_id: meta_signal_flow::HerdrTabId(field(&agent, "tab_id").unwrap_or_default()),
            herdr_terminal_id: pane.herdr_terminal_id.clone(),
            herdr_agent_name: route.herdr_agent_name.clone(),
            process_identity,
            working_directory: meta_signal_flow::WorkingDirectory(working_directory),
        };
        let node = self
            .verified_seat_node(&pane.herdr_session_name.0, &record.address, &binding)
            .map_err(|reason| match reason {
                FlowBindingRefusalReason::SessionMismatch
                | FlowBindingRefusalReason::NativeIdentityMismatch => {
                    HarnessResetFailure::BindMismatch
                }
                other => HarnessResetFailure::ResumeRefused(format!("{other:?}")),
            })?;
        let HerdrRouteSelection::Available(herdr_route) = node.herdr_route_selection else {
            return Err(refused("RouteUnavailable"));
        };
        Ok(SeatBirth {
            flow_id: record.flow_id.clone(),
            herdr_route,
            process,
        })
    }

    fn bound(&self, record: &HarnessResetRecord, birth: SeatBirth) -> Output {
        use crate::generated::operation::Record_Data;
        let flow_id = record.flow_id.clone();
        if self.perform(Operation::Record(Record_Data::Rebound(birth))) != Outcome::Recorded {
            // The record stays Spawning: the next start binds by observation.
            return StoreError::StateInvariant.refused();
        }
        eprintln!(
            "flow-nexus: flow {flow_id} restarted as its own session",
            flow_id = flow_id.0
        );
        Output::HarnessResetCompleted(flow_id)
    }

    fn abandoned(
        &self,
        record: HarnessResetRecord,
        pane: HerdrPaneBinding,
        failure: HarnessResetFailure,
        resume_launch: ResumeLaunch,
        spawned: Option<Process>,
    ) -> Resumption {
        let flow_id = record.flow_id.clone();
        eprintln!(
            "flow-nexus: restart of flow {flow_id} did not bind: {failure:?}",
            flow_id = flow_id.0
        );
        // The seat to reconcile is now this pane and the harness it showed:
        // the old one was proven exited before Closed was written.
        let record = HarnessResetRecord {
            old_seat: OldSeat {
                herdr_route: pane.route(),
                process_option: spawned,
            },
            ..record
        };
        if self.perform(Operation::Discard(pane.clone())) != Outcome::Closed {
            self.close_revoked_spare(&pane);
            return Resumption::Answered(Box::new(self.interrupted(record, Some(pane))));
        }
        let failed = HarnessResetRecord {
            harness_reset_phase: HarnessResetPhase::Failed(failure.clone()),
            ..record
        };
        if !self.written(&failed) {
            return Resumption::Answered(Box::new(StoreError::StateInvariant.refused()));
        }
        Resumption::Failed(Box::new(FailedRun {
            failed,
            resume_launch,
            response: failure.answer(&flow_id.0),
        }))
    }

    fn written(&self, record: &HarnessResetRecord) -> bool {
        use crate::generated::operation::Record_Data;
        self.perform(Operation::Record(Record_Data::HarnessReset(record.clone())))
            == Outcome::Recorded
    }

    fn failed(&self, record: HarnessResetRecord, failure: HarnessResetFailure) -> Output {
        let flow_id = record.flow_id.clone();
        let failed = HarnessResetRecord {
            harness_reset_phase: HarnessResetPhase::Failed(failure.clone()),
            ..record
        };
        if !self.written(&failed) {
            return StoreError::StateInvariant.refused();
        }
        failure.answer(&flow_id.0)
    }

    fn interrupted(&self, record: HarnessResetRecord, pane: Option<HerdrPaneBinding>) -> Output {
        let flow_id = record.flow_id.clone();
        eprintln!(
            "flow-nexus: restart of flow {flow_id} is interrupted; only a Stop clears it",
            flow_id = flow_id.0
        );
        let interrupted = HarnessResetRecord {
            harness_reset_phase: HarnessResetPhase::Interrupted(pane),
            ..record
        };
        if !self.written(&interrupted) {
            return StoreError::StateInvariant.refused();
        }
        Output::HarnessResetRefused(HarnessResetRefusal::Interrupted(flow_id))
    }

    fn actual_model(&self, flow_id: &str) -> Option<String> {
        use crate::store::ReadsFlowRoles;
        match self.store.role(flow_id) {
            Ok(Some(role)) => Some(role.model_name.0),
            _ => self
                .last_profile(flow_id)
                .map(|profile| profile.model_name.0),
        }
    }

    fn last_profile(&self, flow_id: &str) -> Option<signal_flow::LaunchProfile> {
        use crate::store::ReadsLaunchAttempt;
        let launch_request_id = self.store.launch_requests_bound_to(flow_id).ok()?.pop()?;
        self.store
            .composable_launch_profile(&launch_request_id)
            .ok()
            .flatten()
    }

    fn quiesced(&self, record: &HarnessResetRecord, pane: Option<&HerdrPaneBinding>) -> bool {
        use crate::delivery::lease::LeasesPanes;
        let Some(node) = self.seat_node(record, record.old_seat.herdr_route.clone()) else {
            return false;
        };
        let mut sessions = self.seat_sessions(record);
        sessions.extend(pane.map(|pane| pane.herdr_session_name.0.clone()));
        for herdr_session_name in &sessions {
            let Some(holding) = self
                .herdr
                .panes_holding(herdr_session_name, &record.native_session_id.0)
            else {
                return false;
            };
            for route in holding {
                let Some(held) = self.seat_node(record, route.clone()) else {
                    return false;
                };
                let closed = {
                    let _lease = self.pane_leases.hold(&route);
                    self.perform(Operation::Close(held))
                };
                if closed != Outcome::Closed {
                    return false;
                }
            }
        }
        if let Some(pane) = pane
            && self.perform(Operation::Discard(pane.clone())) != Outcome::Closed
        {
            return false;
        }
        sessions.iter().all(|herdr_session_name| {
            self.herdr.holds_native_session(herdr_session_name, &node) == Some(false)
        })
    }

    fn seat_node(&self, record: &HarnessResetRecord, route: HerdrRoute) -> Option<FlowNode> {
        let node = self.store.flow_node(&record.flow_id.0).ok()??;
        Some(FlowNode {
            session_id: signal_flow::SessionId(record.native_session_id.0.clone()),
            herdr_route_selection: HerdrRouteSelection::Available(route),
            ..node
        })
    }
}

impl ResetsHarnesses for RunningNexus {
    fn harness_reset_flow(&self, flow_id: &str) -> Output {
        self.explicit_harness_reset(flow_id, false, None)
    }

    fn harness_reset_at_idle_event(&self, address: &Address, flow_id: &str) -> Output {
        self.explicit_harness_reset(flow_id, true, Some(address))
    }

    fn recover_harness_resets(&self) {
        use crate::generated::overriding::RecoversRecordedHarnessResets;
        let records = {
            let _turn = self
                .dispatch_gate
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            self.store.harness_reset_records().unwrap_or_default()
        };
        for record in records {
            self.recover_harness_reset(record);
        }
    }

    fn stop_during_harness_reset(&self, record: HarnessResetRecord) -> Output {
        let pane = match &record.harness_reset_phase {
            HarnessResetPhase::Failed(_) => None,
            HarnessResetPhase::Interrupted(Some(pane)) => Some(pane.clone()),
            HarnessResetPhase::Interrupted(None) => {
                return Output::StopRejected(StopRejection::SpawnUnproven);
            }
            HarnessResetPhase::Closing
            | HarnessResetPhase::Closed
            | HarnessResetPhase::Opening
            | HarnessResetPhase::Spawning(_) => {
                return Output::StopRejected(StopRejection::HarnessResetting);
            }
        };
        // An interrupted spawn's pane is the seat a later retry reconciles:
        // the harness it shows now, else the one recorded for it.
        let record = match &pane {
            Some(pane) => {
                let route = pane.route();
                let recorded = Some(&record.old_seat)
                    .filter(|old_seat| old_seat.herdr_route == route)
                    .and_then(|old_seat| old_seat.process_option.clone());
                let process_option = self
                    .herdr
                    .harness_process(&route, &record.native_session_id.0)
                    .or(recorded);
                HarnessResetRecord {
                    old_seat: OldSeat {
                        herdr_route: route,
                        process_option,
                    },
                    ..record
                }
            }
            None => record,
        };
        if !self.quiesced(&record, pane.as_ref()) {
            return Output::StopRejected(match pane {
                Some(_) => StopRejection::SpawnUnproven,
                None => StopRejection::CloseRefused,
            });
        }
        let flow_id = record.flow_id.clone();
        let stopped = HarnessResetRecord {
            harness_reset_phase: HarnessResetPhase::Failed(HarnessResetFailure::Stopped),
            ..record
        };
        if !self.written(&stopped) {
            return Output::StopRejected(StopRejection::PersistenceRefused);
        }
        Output::Stopped(flow_id)
    }
}

impl FencesSeatEvents for RunningNexus {
    fn seat_witness(&self, flow_id: &str) -> Option<SeatWitness> {
        let generation = self.store.seat_generation(flow_id).ok()??;
        let node = self.store.flow_node(flow_id).ok()??;
        let HerdrRouteSelection::Available(route) = node.herdr_route_selection else {
            return None;
        };
        let birth = self.store.seat_birth(flow_id).ok()?;
        Some(SeatWitness {
            session: node.session_id,
            route,
            birth: birth.map(|birth| birth.process),
            generation,
        })
    }

    fn report_acts(&self, flow_id: &str, birth: Option<&Process>) -> bool {
        if !matches!(self.store.harness_reset_record(flow_id), Ok(None)) {
            return false;
        }
        let seat = match self.store.seat_birth(flow_id) {
            Ok(None) => return true,
            Ok(Some(seat)) => seat,
            Err(_) => return false,
        };
        let route = &seat.herdr_route;
        // The birth names the seat only while the flow still runs there.
        let current = self.seat_witness(flow_id).is_some_and(|witness| {
            witness.route.herdr_session_name == route.herdr_session_name
                && witness.route.herdr_pane_id == route.herdr_pane_id
                && witness.route.herdr_terminal_id == route.herdr_terminal_id
        });
        current && birth == Some(&seat.process)
    }

    fn witness_holds(&self, flow_id: &str, witness: Option<&SeatWitness>) -> bool {
        if !matches!(self.store.harness_reset_record(flow_id), Ok(None)) {
            return false;
        }
        match witness {
            Some(witness) => self.seat_witness(flow_id).as_ref() == Some(witness),
            None => matches!(self.store.seat_birth(flow_id), Ok(None)),
        }
    }
}

impl crate::generated::overriding::RecoverableHarnessReset for HarnessResetRecord {
    fn record(&self) -> HarnessResetRecord {
        self.clone()
    }
}

impl crate::generated::overriding::RecoversRecordedHarnessResets for RunningNexus {
    fn recover_harness_reset<N: crate::generated::overriding::RecoverableHarnessReset>(
        &self,
        input: N,
    ) -> bool {
        let record = input.record();
        let _authority = self.store.effect_epochs.enter(&record.address);
        if !matches!(self.store.harness_reset_record(&record.flow_id.0), Ok(Some(current)) if current == record)
        {
            return false;
        }
        use crate::generated::overriding::{AdmitsPermaflowControl, Subject};
        let _effect = match self.ordinary_control(Subject::Named(record.flow_id.clone())) {
            Ok(effect) => effect,
            Err(_) => return false,
        };
        // Only a durable exact pane can prove an already-issued resume.
        // Opening (and Interrupted(None)) cannot name a pane. An absent
        // or unreadable Spawning observation does not prove there was no
        // effect; keep the exact record and observe it again on a later pass.
        let pane = match &record.harness_reset_phase {
            HarnessResetPhase::Spawning(pane) => pane,
            // Earlier binaries turned a failed Spawning observation into
            // Interrupted(Some) without replacing the old-seat identity.
            // That still names the exact pane to observe. A pane already
            // abandoned by the explicit operation is not a rebind target.
            HarnessResetPhase::Interrupted(Some(pane))
                if !pane.matches_route(&record.old_seat.herdr_route) =>
            {
                pane
            }
            _ => return false,
        };
        let flow_id = &record.flow_id.0;
        let Ok(birth) = self
            .actual_model(flow_id)
            .ok_or(HarnessResetFailure::ResumeRefused("ModelUnknown".into()))
            .and_then(|model| self.verified_resume(&record, pane, &model))
        else {
            return false;
        };
        if EffectAuthority::revoked()
            || !matches!(self.store.harness_reset_record(flow_id), Ok(Some(current)) if current == record)
        {
            return false;
        }
        matches!(self.bound(&record, birth), Output::HarnessResetCompleted(_))
    }
}

trait RunsExplicitHarnessReset {
    fn explicit_harness_reset(
        &self,
        flow_id: &str,
        at_idle_event: bool,
        selected_address: Option<&Address>,
    ) -> Output;
}

impl RunsExplicitHarnessReset for RunningNexus {
    fn explicit_harness_reset(
        &self,
        flow_id: &str,
        at_idle_event: bool,
        selected_address: Option<&Address>,
    ) -> Output {
        use crate::generated::overriding::{AdmitsPermaflowControl, Subject};
        use crate::waking::HoldsWakingMetaflows;
        let subject = match selected_address {
            Some(address) => Subject::Permaflow(address.clone()),
            None => Subject::Named(signal_flow::FlowId(flow_id.to_owned())),
        };
        let _effect = match self.ordinary_control(subject) {
            Ok(effect) => effect,
            Err(answer) => return answer,
        };
        let (authority, in_flight, address) = {
            use crate::store::metaflow::SleepsMetaflows;
            let _turn = self
                .dispatch_gate
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            // A seat out of reach whose exit left its Address Asleep is
            // restarted at that Address.
            let held_at = self
                .store
                .metaflow_awake_as(flow_id)
                .and_then(|row| match row {
                    Some(row) => Ok(Some(row.address)),
                    None => self.moved_dormant_at(flow_id),
                });
            match held_at {
                Ok(Some(address)) => {
                    // ForceAssign can leave the flow in one faculty's history
                    // while making it live under another. A named reset has
                    // authority only for the faculty it selected.
                    if selected_address.is_some_and(|selected| selected != &address) {
                        return Output::HarnessResetRefused(HarnessResetRefusal::Unsupported(
                            signal_flow::FlowId(flow_id.into()),
                        ));
                    }
                    let authority = self.store.effect_epochs.enter(&address);
                    let Some(in_flight) = self.harness_reset.hold(&address) else {
                        return Output::HarnessResetRefused(HarnessResetRefusal::Busy(
                            signal_flow::FlowId(flow_id.into()),
                        ));
                    };
                    (Some(authority), Some(in_flight), Some(address))
                }
                Ok(None) => (None, None, None),
                Err(error) => return error.refused(),
            }
        };
        let closed = self
            .begun(flow_id, at_idle_event)
            .and_then(|prepared| self.closed_old(prepared));
        let result = self.restarted_after(flow_id, closed);
        let _turn = self
            .dispatch_gate
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        drop(in_flight);
        if !EffectAuthority::revoked()
            && !matches!(result, Output::HarnessResetCompleted(_))
            && let Some(address) = address
        {
            use crate::waking::RestsEndedAwake;
            self.rest_ended_awake(&address);
        }
        drop(authority);
        result
    }
}

pub(crate) trait ReadsHarnessResetCustody {
    /// A cold record is not a replacement in progress. Only exact
    /// observation of the original harness can prove it still receives.
    fn legacy_harness_reset_recipient(&self, record: &HarnessResetRecord) -> bool;
    fn unresolved_harness_reset_at(
        &self,
        address: &signal_flow::Address,
    ) -> Result<bool, StoreError>;
    fn harness_reset_custody_clear(&self, record: &HarnessResetRecord) -> bool;
}

impl ReadsHarnessResetCustody for RunningNexus {
    /// A historical record is not an in-process replacement. Only a
    /// positively witnessed old harness can still be the running recipient.
    fn legacy_harness_reset_recipient(&self, record: &HarnessResetRecord) -> bool {
        if !matches!(
            record.harness_reset_phase,
            HarnessResetPhase::Closing | HarnessResetPhase::Failed(_)
        ) {
            return false;
        }
        let route = &record.old_seat.herdr_route;
        let Ok(Some(old)) = self.store.flow_node(&record.flow_id.0) else {
            return false;
        };
        if !matches!(&old.herdr_route_selection, HerdrRouteSelection::Available(current) if current == route)
            || old.session_id.0 != record.native_session_id.0
        {
            return false;
        }
        self.herdr.pane_presence(&old) == PanePresence::Present
            && record
                .old_seat
                .process_option
                .as_ref()
                .is_some_and(|birth| {
                    self.herdr
                        .harness_process(route, &record.native_session_id.0)
                        .as_ref()
                        == Some(birth)
                })
    }

    fn unresolved_harness_reset_at(
        &self,
        address: &signal_flow::Address,
    ) -> Result<bool, StoreError> {
        use crate::waking::HoldsWakingMetaflows;
        Ok(self.harness_reset.is_waking(address)
            || self.store.harness_reset_records()?.iter().any(|record| {
                &record.address == address && !self.harness_reset_custody_clear(record)
            }))
    }

    fn harness_reset_custody_clear(&self, record: &HarnessResetRecord) -> bool {
        match &record.harness_reset_phase {
            HarnessResetPhase::Closed => true,
            HarnessResetPhase::Closing | HarnessResetPhase::Failed(_) => {
                self.proven_quiescent(record, &self.resume_session_name(record))
            }
            HarnessResetPhase::Interrupted(Some(pane))
                if pane.matches_route(&record.old_seat.herdr_route) =>
            {
                self.proven_quiescent(record, &pane.herdr_session_name.0)
            }
            HarnessResetPhase::Opening
            | HarnessResetPhase::Spawning(_)
            | HarnessResetPhase::Interrupted(_) => false,
        }
    }
}
