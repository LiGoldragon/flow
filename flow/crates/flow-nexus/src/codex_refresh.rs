//! A Codex thread a restart brings back is given the Flow clients now
//! configured, and keeps its native thread and its FlowId.
//!
//! The thread's configuration, which names its flow-mcp and the PATH of its
//! tool shell, is applied by the app-server only when it loads the thread; a
//! `thread/resume` of a thread it holds loaded with a subscriber is ignored
//! and answers success all the same. A restart therefore composes the
//! configuration anew, replaces the stored one, keeps every subscriber off
//! the Idle thread (the old TUI is closed, the send-tool responder waits for
//! the restart record to go), resumes it once with the new configuration so
//! the app-server loads it cold, and then proves the new clients run: a child
//! of the app-server runs the new flow-mcp bound by the new binding file.

use crate::RunningNexus;
use crate::caller::{CallerProcess, ReadsEnvironmentMark, ReadsProcess};
use crate::codex::{
    CodexAdapter, CodexThreadConfiguration, ColdResumesCodexThread,
    ComposesCodexThreadConfiguration, LocatesFlowDirectory, NamesAppServerProcess,
    NamesCodexThread, PlacesCodexThreads,
};
use crate::herdr::SpansMilliseconds;
use crate::live::HoldsLiveValue;
use crate::performing::{ComposesLaunchSockets, GivesCodexFlowClients, LeavesOutCodexFeatures};
use crate::socket_link::{
    CodexSocketBinding, DeclaresCodexSocketBinding, DeclaresCodexStartConfig, LinksOrdinarySocket,
    NamesShellSocket,
};
use crate::store::codex_pacing::{HoldsCodexValue, StoredCodexChildPoll, StoredCodexColdResumes};
use crate::store::codex_thread_configuration::KeepsCodexThreadConfiguration;
use meta_signal_flow::{ConfigurationSnapshot, RestartFailure, RestartRecord, ResumeBound};
use signal_flow::ComposedLaunch;
use std::{
    fs,
    num::NonZeroU32,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

/// How a restart paces its cold resumes of a Codex thread, as the
/// configuration declares it (CodexColdResumes, CodexChildPoll): how many
/// times the thread is resumed before its configuration is called
/// unapplied, since a resume sent while the stopped responder's connection
/// is not yet seen closed is ignored and a later one is not; and how often
/// the app-server's children are read while the loaded thread's servers
/// start, since the kernel announces no new child of another process. Each
/// resume waits the app-server timeout divided by the resumes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ColdResumePacing {
    resumes: NonZeroU32,
    child_poll: Duration,
}

/// The pacing a new Memory is seeded with, and the pacing a configuration
/// declares.
pub(crate) trait DeclaresColdResumePacing: Sized {
    fn seeded() -> Self;
    fn declared(snapshot: &ConfigurationSnapshot) -> Self;
    fn of(resumes: ResumeBound, child_poll: meta_signal_flow::Duration) -> Self;
}

impl DeclaresColdResumePacing for ColdResumePacing {
    fn seeded() -> Self {
        Self::of(StoredCodexColdResumes::SEED, StoredCodexChildPoll::SEED)
    }

    fn declared(snapshot: &ConfigurationSnapshot) -> Self {
        Self::of(
            snapshot.configured_codex_cold_resumes.0,
            snapshot.configured_codex_child_poll.0,
        )
    }

    /// Configure takes 1 or more resumes, so a count below 1 is 1; a count
    /// past what a u32 holds is as many as it holds.
    fn of(resumes: ResumeBound, child_poll: meta_signal_flow::Duration) -> Self {
        Self {
            resumes: u32::try_from(resumes.0)
                .ok()
                .or((resumes.0 > 0).then_some(u32::MAX))
                .and_then(NonZeroU32::new)
                .unwrap_or(NonZeroU32::MIN),
            child_poll: child_poll.duration(),
        }
    }
}

/// The environment variable by which a flow-mcp learns its binding file.
const BINDING_VARIABLE: &str = "FLOW_MCP_CODEX_BINDINGS";

/// What a restart gives its Codex thread, composed before anything is closed
/// and applied once the old TUI is gone: the configuration whole, and the
/// binding file it names, which is kept once it is applied.
pub(crate) struct CodexRefresh {
    adapter: CodexAdapter,
    configuration: CodexThreadConfiguration,
    binding: Option<CodexSocketBinding>,
}

/// The flow-mcp a configuration gives its thread, and the binding file it
/// is given.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct ExpectedServer {
    pub(crate) command: PathBuf,
    pub(crate) binding: String,
}

pub(crate) trait NamesExpectedServer {
    /// The flow-mcp the configuration gives under `name`, Flow's own
    /// server's, with its binding; none when it gives the thread none
    /// there. A further server stands under its own name, so whatever name
    /// sorts before Flow's is never taken for it.
    fn expected_server(&self, name: &str) -> Option<ExpectedServer>;
}

impl NamesExpectedServer for CodexThreadConfiguration {
    fn expected_server(&self, name: &str) -> Option<ExpectedServer> {
        let server = self.0.get(&format!("mcp_servers.{name}"))?;
        Some(ExpectedServer {
            command: PathBuf::from(server.get("command")?.as_str()?),
            binding: server
                .pointer(&format!("/env/{BINDING_VARIABLE}"))?
                .as_str()?
                .to_owned(),
        })
    }
}

pub(crate) trait ReadsServerChildren {
    /// Whether a direct child of this process runs `expected`: its first
    /// argument is the configured command, or its executable is that
    /// command's target, and its environment names the binding file.
    fn runs_server(&self, expected: &ExpectedServer) -> bool;
}

trait NamesRunningCommand {
    fn runs_command(&self, command: &Path) -> bool;
}

impl NamesRunningCommand for CallerProcess {
    fn runs_command(&self, command: &Path) -> bool {
        let named = fs::read(format!("/proc/{}/cmdline", self.process_id))
            .ok()
            .is_some_and(|arguments| {
                arguments
                    .split(|byte| *byte == 0)
                    .next()
                    .is_some_and(|first| first == command.as_os_str().as_encoded_bytes())
            });
        named
            || fs::canonicalize(command)
                .ok()
                .is_some_and(|target| self.executable().as_ref() == Some(&target))
    }
}

impl ReadsServerChildren for CallerProcess {
    fn runs_server(&self, expected: &ExpectedServer) -> bool {
        let Ok(entries) = fs::read_dir("/proc") else {
            return false;
        };
        entries
            .filter_map(|entry| entry.ok()?.file_name().to_str()?.parse::<u32>().ok())
            .map(|process_id| CallerProcess { process_id })
            .filter(|child| child.parent().as_ref() == Some(self))
            .any(|child| {
                child.runs_command(&expected.command)
                    && child.environment_mark(BINDING_VARIABLE).as_deref()
                        == Some(expected.binding.as_str())
            })
    }
}

pub(crate) trait RefreshesCodexThread {
    /// The configuration a restart of the flow gives its thread, composed
    /// as a launch composes it from the configuration now, with its binding
    /// file made and not yet bound. A refusal leaves nothing behind.
    fn composed_codex_refresh(
        &self,
        record: &RestartRecord,
        launch: &ComposedLaunch,
    ) -> Result<CodexRefresh, RestartFailure>;
    /// The binding written, the stored configuration replaced, and the
    /// thread resumed with it until the app-server runs the new clients, or
    /// refused naming the configuration it did not apply. The thread has no
    /// subscriber: the caller has closed its TUI.
    fn applied_codex_refresh(
        &self,
        record: &RestartRecord,
        refresh: CodexRefresh,
    ) -> Result<(), RestartFailure>;
}

impl RefreshesCodexThread for RunningNexus {
    fn composed_codex_refresh(
        &self,
        record: &RestartRecord,
        launch: &ComposedLaunch,
    ) -> Result<CodexRefresh, RestartFailure> {
        let refused = |category: String| RestartFailure::ResumeRefused(category);
        let flow_id = &record.flow_id.0;
        let adapter = self
            .flow_codex_adapter(flow_id, &launch.launch_profile.model_name.0)
            .map_err(|error| refused(format!("CodexEndpointAbsent: {error}")))?;
        let adapter = self
            .leaving_out_codex_features(adapter, launch)
            .map(|adapter| self.giving_flow_clients(adapter))
            .map_err(|_| refused("StoreRefused".into()))?;
        let sockets = self
            .launch_sockets_now()
            .map_err(|_| refused("StoreRefused".into()))?;
        let binding = sockets
            .prepare_codex_binding()
            .map_err(|error| refused(format!("BindingRefused: {error}")))?;
        let start = sockets
            .codex_start_config(binding.as_ref())
            .map_err(|error| refused(format!("BindingRefused: {error}")))?;
        let shell_socket = sockets.shell_socket(&record.flow_id, &self.herdr.ordinary_socket);
        let configuration = adapter.thread_configuration(launch, start).named(
            flow_id,
            &adapter.flow_directory(flow_id),
            &shell_socket,
        );
        Ok(CodexRefresh {
            adapter,
            configuration,
            binding,
        })
    }

    fn applied_codex_refresh(
        &self,
        record: &RestartRecord,
        refresh: CodexRefresh,
    ) -> Result<(), RestartFailure> {
        let refused = |reason: String| RestartFailure::ResumeRefused(reason);
        // The pacing as it stands when the refresh begins; a Configure after
        // reaches the next refresh.
        let pacing = *self.cold_resume_pacing.current();
        let CodexRefresh {
            adapter,
            configuration,
            binding,
        } = refresh;
        let thread = record.native_session_id.0.as_str();
        // Flow's own server is looked up by the name its binding gives it;
        // a thread given no flow tool has none.
        let flow_server = binding
            .as_ref()
            .and_then(|binding| binding.flow_server_name().map(str::to_owned));
        if let Some(binding) = binding {
            binding
                .bind(thread, &record.flow_id)
                .map_err(|error| refused(format!("BindingRefused: {error}")))?;
        }
        {
            let _turn = self
                .dispatch_gate
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            self.store
                .replace_codex_thread_configuration(thread, &configuration)
                .map_err(|_| refused("StoreRefused".into()))?;
        }
        let expected = flow_server.and_then(|name| configuration.expected_server(&name));
        let patience = adapter.timeout / pacing.resumes.get();
        for _ in 0..pacing.resumes.get() {
            adapter
                .cold_resume_thread(thread, &configuration)
                .map_err(|error| refused(format!("ConfigNotApplied: thread/resume: {error}")))?;
            // A thread given no flow tool has no server to see.
            let Some(expected) = &expected else {
                return Ok(());
            };
            let app_server = adapter.app_server_process().ok_or_else(|| {
                refused("ConfigNotApplied: the app-server process is unreadable".into())
            })?;
            let deadline = Instant::now() + patience;
            loop {
                if app_server.runs_server(expected) {
                    return Ok(());
                }
                if Instant::now() >= deadline {
                    break;
                }
                std::thread::sleep(pacing.child_poll);
            }
        }
        let expected = expected.expect("a verified resume names its server");
        Err(refused(format!(
            "ConfigNotApplied: no child of the app-server runs {} bound by {}",
            expected.command.display(),
            expected.binding
        )))
    }
}
