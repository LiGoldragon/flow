//! The translator of Flow's Emission (`ethos/emission.ethos`): the one place
//! that holds the words each emission is spoken in, and that makes each
//! external call and observes its outcome.

use crate::assignment_authority::StewardsAddressAuthority;
use crate::generated::emission::{
    AgentStatus, AgentTarget, AgentWait, ClaudeEnvironment, ClaudeSessionStart, Emittable,
    FlowIdentityClaim, Focus, GitCommand, GitRevision, HarnessCommandLine, HerdrCommand,
    HerdrSessionCommand, HerdrSocketCall, HerdrSocketReply, Milliseconds, OutputSource, Printout,
    ProcessReply, PromptAgentByName, RunReadinessInPane_Data, Stderr, Stdout,
};
use crate::herdr::launch::NamesHerdrHarness;
use crate::herdr::{HerdrCli, SpansMilliseconds as _};
use crate::live::HoldsLiveValue as _;
use crate::observation_lifetime::{ObservationCancellation, ObservationCancellationCause};
use std::process::Command;

/// The words a typed Herdr command is spoken in, after the `herdr`
/// executable.
pub(crate) trait SpeaksHerdr {
    fn herdr_words(&self) -> Vec<String>;
}

impl SpeaksHerdr for HerdrCommand {
    fn herdr_words(&self) -> Vec<String> {
        match self {
            HerdrCommand::ListSessions => vec!["session".into(), "list".into(), "--json".into()],
            HerdrCommand::InSession(addressed) => {
                let mut words = vec![
                    "--session".to_owned(),
                    addressed.herdr_session_name.0.clone(),
                ];
                words.extend(addressed.herdr_session_command.herdr_words());
                words
            }
        }
    }
}

impl SpeaksHerdr for HerdrSessionCommand {
    fn herdr_words(&self) -> Vec<String> {
        match self {
            HerdrSessionCommand::Snapshot => vec!["api".into(), "snapshot".into()],
            HerdrSessionCommand::ClosePane(pane) => {
                vec!["pane".into(), "close".into(), pane.0.clone()]
            }
            HerdrSessionCommand::GetPane(pane) => vec!["pane".into(), "get".into(), pane.0.clone()],
            HerdrSessionCommand::ReadPaneProcesses(pane) => vec![
                "pane".into(),
                "process-info".into(),
                "--pane".into(),
                pane.0.clone(),
            ],
            HerdrSessionCommand::RunInPane(run) => vec![
                "pane".into(),
                "run".into(),
                run.herdr_pane_id.0.clone(),
                run.claude_environment.shell_text(),
            ],
            HerdrSessionCommand::RunReadinessInPane(run) => vec![
                "pane".into(),
                "run".into(),
                run.herdr_pane_id.0.clone(),
                run.shell_text(),
            ],
            HerdrSessionCommand::WaitForPaneOutput(wait) => vec![
                "pane".into(),
                "wait-output".into(),
                wait.herdr_pane_id.0.clone(),
                "--match".into(),
                wait.output_match.0.clone(),
                "--source".into(),
                wait.output_source.herdr_words().concat(),
                "--lines".into(),
                wait.line_count.0.to_string(),
                "--timeout".into(),
                wait.milliseconds.0.to_string(),
            ],
            HerdrSessionCommand::RenamePane(rename) => vec![
                "pane".into(),
                "rename".into(),
                rename.herdr_pane_id.0.clone(),
                rename.label.0.clone(),
            ],
            HerdrSessionCommand::ReportPaneMetadata(report) => {
                let mut words = vec![
                    "pane".to_owned(),
                    "report-metadata".into(),
                    report.herdr_pane_id.0.clone(),
                    "--source".into(),
                    "flow".into(),
                ];
                words.extend(["--display-agent".into(), report.display_agent.0.clone()]);
                words
            }
            HerdrSessionCommand::SendKeys(keys) => {
                let mut words = vec![
                    "pane".to_owned(),
                    "send-keys".into(),
                    keys.herdr_pane_id.0.clone(),
                ];
                words.extend(keys.key_name_vector.iter().map(|key| key.0.clone()));
                words
            }
            HerdrSessionCommand::CreateWorkspace(create) => {
                let mut words = vec![
                    "workspace".to_owned(),
                    "create".into(),
                    "--cwd".into(),
                    create.working_directory.0.clone(),
                    "--env".into(),
                    format!("FLOW_LAUNCH_REQUEST_ID={}", create.launch_request_id.0),
                ];
                words.extend(create.focus.herdr_words());
                words
            }
            HerdrSessionCommand::RenameWorkspace(rename) => vec![
                "workspace".into(),
                "rename".into(),
                rename.herdr_workspace_id.0.clone(),
                rename.label.0.clone(),
            ],
            HerdrSessionCommand::GetWorkspace(workspace) => {
                vec!["workspace".into(), "get".into(), workspace.0.clone()]
            }
            HerdrSessionCommand::StartAgent(start) => {
                let mut words = vec![
                    "agent".to_owned(),
                    "start".into(),
                    start.herdr_agent_name.0.clone(),
                    "--kind".into(),
                    start.harness_kind.expected_harness().into(),
                    "--pane".into(),
                    start.herdr_pane_id.0.clone(),
                    "--timeout".into(),
                    start.milliseconds.0.to_string(),
                ];
                if let Some(executable) = &start.codex_executable_option {
                    words.extend(["--executable".into(), executable.0.clone()]);
                }
                words.push("--".into());
                words.extend(start.harness_command_line.harness_words());
                words
            }
            HerdrSessionCommand::WaitForAgent(wait) => {
                let mut words = vec!["agent".to_owned(), "wait".into()];
                words.extend(wait.agent_target.herdr_words());
                words.extend(wait.agent_wait.herdr_words());
                words
            }
            HerdrSessionCommand::GetAgent(target) => {
                let mut words = vec!["agent".to_owned(), "get".into()];
                words.extend(target.herdr_words());
                words
            }
            HerdrSessionCommand::ReadAgent(read) => {
                let mut words = vec![
                    "agent".to_owned(),
                    "read".into(),
                    read.herdr_pane_id.0.clone(),
                    "--source".into(),
                ];
                words.extend(read.output_source.herdr_words());
                words.extend(["--lines".into(), read.line_count.0.to_string()]);
                words.extend(["--format".into(), "ansi".into()]);
                words
            }
            HerdrSessionCommand::PromptAgent(prompt) => {
                let mut words = vec![
                    "agent".to_owned(),
                    "prompt".into(),
                    prompt.herdr_pane_id.0.clone(),
                    prompt.prompt_text.0.clone(),
                ];
                if let Some(wait) = &prompt.agent_wait_option {
                    words.push("--wait".into());
                    words.extend(wait.herdr_words());
                }
                words
            }
        }
    }
}

impl SpeaksHerdr for OutputSource {
    fn herdr_words(&self) -> Vec<String> {
        vec![
            match self {
                OutputSource::Visible => "visible",
                OutputSource::RecentUnwrapped => "recent-unwrapped",
            }
            .into(),
        ]
    }
}

impl SpeaksHerdr for Focus {
    fn herdr_words(&self) -> Vec<String> {
        match self {
            Focus::Focused => Vec::new(),
            Focus::Unfocused => vec!["--no-focus".into()],
        }
    }
}

impl SpeaksHerdr for AgentTarget {
    fn herdr_words(&self) -> Vec<String> {
        match self {
            AgentTarget::Pane(pane) => vec![pane.0.clone()],
            AgentTarget::Agent(agent) => vec![agent.0.clone()],
        }
    }
}

impl SpeaksHerdr for AgentStatus {
    fn herdr_words(&self) -> Vec<String> {
        vec![
            match self {
                AgentStatus::Working => "working",
                AgentStatus::Idle => "idle",
                AgentStatus::Done => "done",
                AgentStatus::Blocked => "blocked",
            }
            .into(),
        ]
    }
}

impl SpeaksHerdr for AgentWait {
    fn herdr_words(&self) -> Vec<String> {
        let mut words = Vec::new();
        for status in &self.agent_status_vector {
            words.push("--until".to_owned());
            words.extend(status.herdr_words());
        }
        words.extend(["--timeout".into(), self.milliseconds.0.to_string()]);
        words
    }
}

/// The text of a shell line typed into a pane.
pub(crate) trait SpeaksShell {
    fn shell_text(&self) -> String;
}

/// Claude's environment line removes inherited Claude identity and, when
/// Reserve gave the launch a FlowId, exports it as FLOW_ID and how its shell
/// reaches this Nexus, FLOW_SOCKET and the directory of this Nexus's `flow`
/// first on PATH; it exports each
/// variable the lean start sets, then prints its marker. The hook's typed
/// configuration in Claude's flag settings carries the Nexus socket
/// separately.
impl SpeaksShell for ClaudeEnvironment {
    fn shell_text(&self) -> String {
        use crate::generated::starter::RendersLeanStart;
        use crate::herdr::launch::{PreparesClaudePane, QuotesForShell};
        let flow_id = self
            .flow_id_option
            .as_ref()
            .map(|flow_id| format!(" && export FLOW_ID={}", flow_id.0))
            .unwrap_or_default();
        // The shell commands of the thread reach this Nexus whatever else is
        // on its PATH: `flow` reads FLOW_SOCKET, and the directory holding
        // this Nexus's own `flow` goes first, `$PATH` left to the shell.
        let flow_shell = self
            .flow_shell_option
            .as_ref()
            .map(|shell| {
                let directory = shell
                    .flow_cli_directory_option
                    .as_ref()
                    .map(|directory| {
                        format!(" && export PATH={}:\"$PATH\"", directory.0.shell_quoted())
                    })
                    .unwrap_or_default();
                format!(
                    " && export FLOW_SOCKET={}{directory}",
                    shell.flow_socket_path.0.shell_quoted()
                )
            })
            .unwrap_or_default();
        let leave_outs = self
            .lean_start
            .environment()
            .iter()
            .map(|variable| format!(" && export {}", variable.shell_quoted()))
            .collect::<String>();
        format!(
            "unset {}{flow_id}{flow_shell}{leave_outs} && printf 'FLOW_CLAUDE_ENV_READY_%s\\n' {}",
            <HerdrCli as PreparesClaudePane>::CLAUDE_INHERITED_ENVIRONMENT.join(" "),
            self.readiness_marker.0
        )
    }
}

/// The readiness line only prints its marker: the pane's shell took it.
impl SpeaksShell for RunReadinessInPane_Data {
    fn shell_text(&self) -> String {
        use crate::herdr::launch::ProvesPaneReady;
        format!(
            "printf '{}%s\\n' {}",
            <HerdrCli as ProvesPaneReady>::PANE_READY_PREFIX,
            self.readiness_marker.0
        )
    }
}

/// The words of a harness's own command line, as Herdr types them into the
/// pane after the program.
pub(crate) trait SpeaksHarness {
    fn harness_words(&self) -> Vec<String>;
}

impl SpeaksHarness for HarnessCommandLine {
    fn harness_words(&self) -> Vec<String> {
        use crate::generated::starter::RendersLeanStart;
        match self {
            HarnessCommandLine::Claude(claude) => {
                let mut words = vec![
                    "--settings".to_owned(),
                    claude.claude_settings.0.clone(),
                    "--remote-control".into(),
                    claude.session_title.0.clone(),
                    // Claude Code 2.1.294's session name: "Set a display name
                    // for this session (shown in the prompt box, /resume
                    // picker, and terminal title)". A headless probe with
                    // `--disable-slash-commands` recorded it as the same
                    // `custom-title` and `agent-name` transcript records
                    // `/rename` writes.
                    "--name".into(),
                    claude.session_title.0.clone(),
                    "--system-prompt-file".into(),
                    claude.system_prompt_file.0.clone(),
                ];
                words.extend(claude.claude_session_start.harness_words());
                words.extend(["--model".into(), claude.model_name.0.clone()]);
                if !claude.effort.0.is_empty() {
                    words.extend(["--effort".into(), claude.effort.0.clone()]);
                }
                words.extend(claude.lean_start.arguments());
                words.extend(claude.configured_harness_arguments.0.iter().cloned());
                words
            }
            HarnessCommandLine::Codex(codex) => {
                let mut words = vec![
                    "--remote".to_owned(),
                    format!("unix://{}", codex.codex_socket.0),
                    "--model".into(),
                    codex.model_name.0.clone(),
                ];
                if !codex.effort.0.is_empty() {
                    words.extend([
                        "-c".into(),
                        format!("model_reasoning_effort={}", codex.effort.0),
                    ]);
                }
                words.extend([
                    "-c".into(),
                    // The Codex TUI's terminal title items: the thread title
                    // alone. The items codex-tui 0.161.0-alpha.2 accepts in
                    // `[tui].terminal_title` include `project-name`,
                    // `current-dir`, `run-state` and `thread-title`.
                    "tui.terminal_title=[\"thread-title\"]".into(),
                ]);
                words.extend(codex.lean_start.arguments());
                words.extend(codex.configured_harness_arguments.0.iter().cloned());
                if let Some(thread) = &codex.native_session_id_option {
                    words.extend(["resume".into(), thread.0.clone()]);
                }
                words
            }
        }
    }
}

impl SpeaksHarness for ClaudeSessionStart {
    fn harness_words(&self) -> Vec<String> {
        match self {
            ClaudeSessionStart::Unchosen => Vec::new(),
            ClaudeSessionStart::Chosen(session) => vec!["--session-id".into(), session.0.clone()],
            ClaudeSessionStart::Resumed(session) => vec!["--resume".into(), session.0.clone()],
        }
    }
}

/// One prepared Herdr child, shared by both execution paths and rehearsal:
/// `herdr --session <name> <words>` run in the Nexus's own environment.
struct PreparedHerdrCommand {
    words: Vec<String>,
}

trait PreparesHerdrCommand {
    fn prepare_herdr(&self, command: &HerdrCommand) -> Result<PreparedHerdrCommand, String>;
}

impl PreparesHerdrCommand for HerdrCli {
    fn prepare_herdr(&self, command: &HerdrCommand) -> Result<PreparedHerdrCommand, String> {
        use crate::herdr::HerdrTarget;
        use crate::live::HoldsLiveValue;
        let arguments = command.herdr_words();
        match self.target.current().as_ref() {
            HerdrTarget::Unconfigured => return Err("Herdr placement is unconfigured".into()),
            HerdrTarget::Named(route) => {
                if let HerdrCommand::InSession(addressed) = command {
                    if addressed.herdr_session_name.0 != route.session {
                        return Err("Herdr command names another session".into());
                    }
                    if arguments
                        .iter()
                        .skip(2)
                        .take_while(|word| *word != "--")
                        .any(|word| {
                            matches!(word.as_str(), "--session" | "--remote")
                                || word.starts_with("--session=")
                                || word.starts_with("--remote=")
                        })
                    {
                        return Err("Herdr command carries a second route selector".into());
                    }
                }
            }
            #[cfg(test)]
            HerdrTarget::Fixture => {}
        }
        let words = std::iter::once(self.executable.to_string_lossy().into_owned())
            .chain(arguments)
            .collect();
        Ok(PreparedHerdrCommand { words })
    }
}

trait BuildsHerdrChild {
    fn child(&self) -> Command;
    fn rendered_words(self) -> Vec<String>;
}

impl BuildsHerdrChild for PreparedHerdrCommand {
    fn child(&self) -> Command {
        let mut child = Command::new(&self.words[0]);
        child.args(&self.words[1..]);
        child
    }

    fn rendered_words(self) -> Vec<String> {
        self.words
    }
}

pub(crate) trait WritesHerdrCommandLine {
    fn command_line(&self, command: &HerdrCommand) -> Result<Vec<String>, String>;
}

impl WritesHerdrCommandLine for HerdrCli {
    fn command_line(&self, command: &HerdrCommand) -> Result<Vec<String>, String> {
        self.prepare_herdr(command)
            .map(|prepared| prepared.rendered_words())
    }
}

/// What a finished process is observed to have done: run and succeeded or
/// failed, with what it printed, or not started at all.
trait ObservesFinishedProcess {
    fn process_reply(self) -> ProcessReply;
}

impl ObservesFinishedProcess for std::io::Result<std::process::Output> {
    fn process_reply(self) -> ProcessReply {
        match self {
            Err(error) => ProcessReply::Unstarted(error.to_string()),
            Ok(output) => output.status.process_reply(output.stdout, output.stderr),
        }
    }
}

/// What a process that ran printed, read as text: a successful one's
/// stdout must be UTF-8, since what it printed is its answer; a failed one's
/// is kept as nearly as it reads.
trait ReadsPrintedText {
    fn process_reply(self, stdout: Vec<u8>, stderr: Vec<u8>) -> ProcessReply;
}

impl ReadsPrintedText for std::process::ExitStatus {
    fn process_reply(self, stdout: Vec<u8>, stderr: Vec<u8>) -> ProcessReply {
        let stderr = Stderr(String::from_utf8_lossy(&stderr).into_owned());
        if self.success() {
            match String::from_utf8(stdout) {
                Ok(stdout) => ProcessReply::Succeeded(Printout {
                    stdout: Stdout(stdout),
                    stderr,
                }),
                Err(error) => ProcessReply::Unreadable(error.to_string()),
            }
        } else {
            ProcessReply::Failed(Printout {
                stdout: Stdout(String::from_utf8_lossy(&stdout).into_owned()),
                stderr,
            })
        }
    }
}

/// One `herdr` process: its words, its status and what it printed.
impl Emittable<HerdrCli> for HerdrCommand {
    fn emit(&self, herdr: &HerdrCli) -> ProcessReply {
        self.emit_with_spawner(herdr, crate::assignment_authority::EffectAuthority::spawn)
    }
}

pub(crate) trait EmitsHerdrCommand {
    fn emit_with_spawner(
        &self,
        herdr: &HerdrCli,
        spawn: impl FnOnce(&mut Command) -> std::io::Result<std::process::Child>,
    ) -> ProcessReply;
}

impl EmitsHerdrCommand for HerdrCommand {
    fn emit_with_spawner(
        &self,
        herdr: &HerdrCli,
        spawn: impl FnOnce(&mut Command) -> std::io::Result<std::process::Child>,
    ) -> ProcessReply {
        let prepared = match herdr.prepare_herdr(self) {
            Ok(prepared) => prepared,
            Err(error) => return ProcessReply::Unstarted(error),
        };
        let child = match spawn(
            prepared
                .child()
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped()),
        ) {
            Ok(child) => child,
            Err(error) => return ProcessReply::Unstarted(error.to_string()),
        };
        // Herdr answers within the configured Herdr reply wait, beyond any
        // wait the command names itself. A `herdr` still running then is
        // killed and reaped: a wedged Herdr never holds its caller, nor the
        // dispatch gate a caller may hold, for ever. After spawn the command
        // might already have taken effect, so a timeout, like a collection
        // or wait error, is not an affirmative non-submission.
        let answer_wait = herdr.step_waits.current().herdr_reply.duration()
            + Milliseconds(self.carried_wait()).duration();
        child.collected_by(std::time::Instant::now() + answer_wait)
    }
}

/// How long a Herdr command waits by its own words (its `--timeout`)
/// before it answers; zero for one that answers at once.
trait CarriesHerdrWait {
    fn carried_wait(&self) -> i64;
}

impl CarriesHerdrWait for HerdrCommand {
    fn carried_wait(&self) -> i64 {
        let HerdrCommand::InSession(addressed) = self else {
            return 0;
        };
        match &addressed.herdr_session_command {
            HerdrSessionCommand::WaitForPaneOutput(wait) => wait.milliseconds.0,
            HerdrSessionCommand::StartAgent(start) => start.milliseconds.0,
            HerdrSessionCommand::WaitForAgent(wait) => wait.agent_wait.milliseconds.0,
            HerdrSessionCommand::PromptAgent(prompt) => prompt
                .agent_wait_option
                .as_ref()
                .map_or(0, |wait| wait.milliseconds.0),
            HerdrSessionCommand::Snapshot
            | HerdrSessionCommand::ClosePane(_)
            | HerdrSessionCommand::GetPane(_)
            | HerdrSessionCommand::ReadPaneProcesses(_)
            | HerdrSessionCommand::RunInPane(_)
            | HerdrSessionCommand::RunReadinessInPane(_)
            | HerdrSessionCommand::RenamePane(_)
            | HerdrSessionCommand::ReportPaneMetadata(_)
            | HerdrSessionCommand::SendKeys(_)
            | HerdrSessionCommand::CreateWorkspace(_)
            | HerdrSessionCommand::RenameWorkspace(_)
            | HerdrSessionCommand::GetWorkspace(_)
            | HerdrSessionCommand::GetAgent(_)
            | HerdrSessionCommand::ReadAgent(_) => 0,
        }
    }
}

/// A spawned child, collected against a deadline: what it printed on stdout
/// and stderr and how it exited, or TimedOut once the deadline passes, with
/// the child killed and reaped either way.
trait CollectsChildBy {
    fn collected_by(self, deadline: std::time::Instant) -> ProcessReply;
}

impl CollectsChildBy for std::process::Child {
    fn collected_by(mut self, deadline: std::time::Instant) -> ProcessReply {
        use crate::event_wait::{AwaitsDescriptors, OpensExitDescriptor};
        use std::os::fd::AsFd;
        let given_up = |child: &mut std::process::Child, reply: ProcessReply| {
            let _ = child.kill();
            let _ = child.wait();
            reply
        };
        let mut stdout = self.stdout.take();
        let mut stderr = self.stderr.take();
        let (mut printed, mut complained) = (Vec::new(), Vec::new());
        while stdout.is_some() || stderr.is_some() {
            let open = [stdout.is_some(), stderr.is_some()];
            let ready = stdout
                .as_ref()
                .map(AsFd::as_fd)
                .into_iter()
                .chain(stderr.as_ref().map(AsFd::as_fd))
                .collect::<Vec<_>>()
                .ready(Some(deadline));
            let ready = match ready {
                Ok(ready) if ready.contains(&true) => ready,
                Ok(_) => return given_up(&mut self, ProcessReply::TimedOut),
                Err(error) => {
                    return given_up(&mut self, ProcessReply::Unreadable(error.to_string()));
                }
            };
            let mut ready = ready.into_iter();
            let read = if open[0] && ready.next().unwrap_or(false) {
                stdout.read_available(&mut printed)
            } else {
                Ok(())
            }
            .and_then(|()| {
                if open[1] && ready.next().unwrap_or(false) {
                    stderr.read_available(&mut complained)
                } else {
                    Ok(())
                }
            });
            if let Err(error) = read {
                return given_up(&mut self, ProcessReply::Unreadable(error.to_string()));
            }
        }
        // Both pipes are closed; the exit is awaited by the same deadline.
        if let Ok(exited) = self.id().exit_descriptor()
            && !matches!([exited.as_fd()].ready(Some(deadline)), Ok(ready) if ready[0])
        {
            return given_up(&mut self, ProcessReply::TimedOut);
        }
        match self.wait() {
            Ok(status) => status.process_reply(printed, complained),
            Err(error) => ProcessReply::Unreadable(error.to_string()),
        }
    }
}

/// A child's pipe read as far as it holds now: its bytes are kept, and the
/// pipe is let go at its end.
trait ReadsAvailable {
    fn read_available(&mut self, sink: &mut Vec<u8>) -> std::io::Result<()>;
}

impl<Pipe: std::io::Read> ReadsAvailable for Option<Pipe> {
    fn read_available(&mut self, sink: &mut Vec<u8>) -> std::io::Result<()> {
        let Some(pipe) = self else {
            return Ok(());
        };
        let mut buffer = [0_u8; 8192];
        match pipe.read(&mut buffer) {
            Ok(0) => {
                *self = None;
                Ok(())
            }
            Ok(count) => {
                sink.extend_from_slice(&buffer[..count]);
                Ok(())
            }
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => Ok(()),
            Err(error) => Err(error),
        }
    }
}

/// Herdr spoken on behalf of an observation that may be cancelled: the
/// process's stdout is waited on beside the cancellation, and a cancelled
/// call's child is killed and reaped before the call answers.
pub(crate) struct CancellableHerdr<'observation> {
    pub(crate) herdr: &'observation HerdrCli,
    pub(crate) cancellation: &'observation ObservationCancellation,
}

impl Emittable<CancellableHerdr<'_>> for HerdrCommand {
    fn emit(&self, translator: &CancellableHerdr<'_>) -> ProcessReply {
        use crate::event_wait::{AwaitsDescriptors, OpensExitDescriptor};
        use crate::observation_lifetime::CancelsObservation;
        use std::io::Read;
        use std::os::fd::AsFd;
        let cancellation = translator.cancellation;
        if cancellation.cause().is_some() {
            return ProcessReply::Cancelled;
        }
        let prepared = match translator.herdr.prepare_herdr(self) {
            Ok(prepared) => prepared,
            Err(error) => return ProcessReply::Unstarted(error),
        };
        let mut child = match crate::assignment_authority::EffectAuthority::spawn(
            prepared
                .child()
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::null()),
        ) {
            Ok(child) => child,
            Err(error) => return ProcessReply::Unstarted(error.to_string()),
        };
        let exited = child.id().exit_descriptor().ok();
        let cancelled = |child: &mut std::process::Child| {
            let _ = child.kill();
            if let Some(exited) = &exited {
                let _ = [exited.as_fd()].ready(None);
            }
            let _ = child.wait();
            ProcessReply::Cancelled
        };
        let mut output = Vec::new();
        if let Some(mut stdout) = child.stdout.take() {
            let mut buffer = [0_u8; 8192];
            while let Ok(ready) = [stdout.as_fd(), cancellation.descriptor()].ready(None) {
                if ready[1] || cancellation.cause().is_some() {
                    return cancelled(&mut child);
                }
                match stdout.read(&mut buffer) {
                    Ok(0) => break,
                    Ok(count) => output.extend_from_slice(&buffer[..count]),
                    Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
                    Err(_) => break,
                }
            }
        }
        // The child closed its stdout; its exit is awaited with the
        // cancellation, so a child that lingers is still killed and reaped.
        if let Some(exited) = &exited
            && let Ok(ready) = [exited.as_fd(), cancellation.descriptor()].ready(None)
            && ready[1]
            && !ready[0]
        {
            return cancelled(&mut child);
        }
        match child.wait() {
            Ok(status) => status.process_reply(output, Vec::new()),
            Err(error) => ProcessReply::Unreadable(error.to_string()),
        }
    }
}

/// What a process reply says, read the ways Flow reads Herdr's.
pub(crate) trait ReadsProcessReply {
    /// Whether the process ran and succeeded.
    fn succeeded(&self) -> bool;
    /// The JSON object a successful process printed.
    fn json(&self) -> Result<serde_json::Value, String>;
    /// That the process ran and succeeded, or why not.
    fn status(&self) -> Result<(), String>;
    /// What a successful process printed; None for any other reply.
    fn printed(&self) -> Option<&str>;
    /// A cancellable reply as its observation reads it: what a successful
    /// process printed, None for one that did not run or failed, and the
    /// cancellation's cause for a cancelled one.
    fn observed(
        &self,
        cancellation: &ObservationCancellation,
    ) -> Result<Option<&str>, ObservationCancellationCause>;
}

impl ReadsProcessReply for ProcessReply {
    fn succeeded(&self) -> bool {
        matches!(self, ProcessReply::Succeeded(_))
    }

    fn json(&self) -> Result<serde_json::Value, String> {
        self.status()?;
        serde_json::from_str(self.printed().unwrap_or_default())
            .map_err(|error| format!("Herdr returned unreadable JSON: {error}"))
    }

    fn status(&self) -> Result<(), String> {
        match self {
            ProcessReply::Succeeded(_) => Ok(()),
            ProcessReply::Unstarted(error) => {
                Err(format!("Herdr command could not start: {error}"))
            }
            ProcessReply::Failed(printout) => Err(format!(
                "Herdr command refused the launch stage: {}",
                printout.stderr.0.trim()
            )),
            ProcessReply::Unreadable(error) => {
                Err(format!("Herdr returned unreadable output: {error}"))
            }
            ProcessReply::Cancelled => Err("Herdr command was cancelled".into()),
            ProcessReply::TimedOut => Err("Herdr command timed out".into()),
        }
    }

    fn printed(&self) -> Option<&str> {
        match self {
            ProcessReply::Succeeded(printout) => Some(printout.stdout.0.as_str()),
            ProcessReply::Unstarted(_)
            | ProcessReply::Failed(_)
            | ProcessReply::Unreadable(_)
            | ProcessReply::Cancelled
            | ProcessReply::TimedOut => None,
        }
    }

    fn observed(
        &self,
        cancellation: &ObservationCancellation,
    ) -> Result<Option<&str>, ObservationCancellationCause> {
        use crate::observation_lifetime::CancelsObservation;
        match self {
            ProcessReply::Cancelled => Err(cancellation
                .cause()
                .unwrap_or(ObservationCancellationCause::NexusStopped)),
            _ => Ok(self.printed()),
        }
    }
}

/// A Herdr command addressed to one Herdr session.
pub(crate) trait AddressesHerdrSession {
    fn in_session(
        herdr_session_name: &signal_flow::HerdrSessionName,
        herdr_session_command: HerdrSessionCommand,
    ) -> Self;
}

impl AddressesHerdrSession for HerdrCommand {
    fn in_session(
        herdr_session_name: &signal_flow::HerdrSessionName,
        herdr_session_command: HerdrSessionCommand,
    ) -> Self {
        HerdrCommand::InSession(crate::generated::emission::InSession_Data {
            herdr_session_name: herdr_session_name.clone(),
            herdr_session_command,
        })
    }
}

/// The largest Curriculum answer frame read: generous for two texts.
pub(crate) const CURRICULUM_ANSWER_FRAME_LIMIT: usize = 64 * 1024 * 1024;

/// The stock Curriculum fixtures still speak their old ungreeted contract.
#[cfg(test)]
pub(crate) enum CurriculumExchange {
    Answered(crate::CurriculumOutcome),
    Unexchanged(String),
}

#[cfg(test)]
pub(crate) trait EmitsLegacyCurriculum {
    fn emit(&self, composer: &crate::context::CurriculumComposer) -> CurriculumExchange;
}

#[cfg(test)]
impl EmitsLegacyCurriculum for crate::CurriculumQuery {
    fn emit(&self, composer: &crate::context::CurriculumComposer) -> CurriculumExchange {
        // How long one exchange may take on the Curriculum socket, as
        // Configure declares it now.
        let exchange_wait = composer.exchange_wait.current().duration();
        match self.framed_exchange(&composer.socket, exchange_wait) {
            Ok(outcome) => CurriculumExchange::Answered(outcome),
            Err(error) => CurriculumExchange::Unexchanged(error),
        }
    }
}

/// The frames of one Curriculum exchange, written and read on the socket;
/// the error is the transport's own account of the step that failed.
#[cfg(test)]
trait ExchangesCurriculumFrame {
    fn framed_exchange(
        &self,
        socket: &std::path::Path,
        exchange_wait: std::time::Duration,
    ) -> Result<crate::CurriculumOutcome, String>;
}

#[cfg(test)]
impl ExchangesCurriculumFrame for crate::CurriculumQuery {
    fn framed_exchange(
        &self,
        socket: &std::path::Path,
        exchange_wait: std::time::Duration,
    ) -> Result<crate::CurriculumOutcome, String> {
        use std::io::{Read, Write};
        let request = rkyv::to_bytes::<rkyv::rancor::Error>(self)
            .map_err(|error| format!("query not archived: {error}"))?;
        let length = u32::try_from(request.len()).map_err(|_| "query frame too large")?;
        let mut stream = std::os::unix::net::UnixStream::connect(socket)
            .map_err(|error| format!("Curriculum socket unreachable: {error}"))?;
        stream
            .set_read_timeout(Some(exchange_wait))
            .and_then(|_| stream.set_write_timeout(Some(exchange_wait)))
            .map_err(|error| error.to_string())?;
        stream
            .write_all(&length.to_be_bytes())
            .and_then(|_| stream.write_all(&request))
            .and_then(|_| stream.flush())
            .map_err(|error| format!("query not written: {error}"))?;
        let mut prefix = [0_u8; 4];
        stream
            .read_exact(&mut prefix)
            .map_err(|error| format!("answer not read: {error}"))?;
        let length = u32::from_be_bytes(prefix) as usize;
        if length > CURRICULUM_ANSWER_FRAME_LIMIT {
            return Err("answer frame exceeds its limit".into());
        }
        let mut frame = vec![0_u8; length];
        stream
            .read_exact(&mut frame)
            .map_err(|error| format!("answer not read: {error}"))?;
        rkyv::from_bytes::<crate::CurriculumOutcome, rkyv::rancor::Error>(&frame)
            .map_err(|error| format!("answer unreadable: {error}"))
    }
}

/// The flow-id helper, run once for one claim: the harness name, the flows
/// directory, and the native session, as an argument for Claude and in the
/// environment for Codex.
impl Emittable<HerdrCli> for FlowIdentityClaim {
    fn emit(&self, herdr: &HerdrCli) -> ProcessReply {
        let mut command = Command::new(&herdr.flow_id_executable);
        command
            .arg(self.harness_kind.expected_harness())
            .arg("--flows-root")
            .arg(&self.flows_root.0);
        match self.harness_kind {
            signal_flow::HarnessKind::Codex => {
                command.env("CODEX_SESSION_ID", &self.native_session_id.0);
            }
            signal_flow::HarnessKind::Claude => {
                command
                    .arg("--parent-session")
                    .arg(&self.native_session_id.0);
            }
        }
        let child = match crate::assignment_authority::EffectAuthority::spawn(
            command
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped()),
        ) {
            Ok(child) => child,
            Err(error) => return ProcessReply::Unstarted(error.to_string()),
        };
        // Once the helper begins, inability to collect its result cannot
        // establish that the external claim was not installed.
        match child.wait_with_output() {
            Ok(output) => output.status.process_reply(output.stdout, output.stderr),
            Err(error) => ProcessReply::Unreadable(error.to_string()),
        }
    }
}

/// Git spoken in the handover archive's work tree, by whatever runner the
/// archive holds, bounded by one publication's deadline.
pub(crate) struct ArchiveGit<'archive> {
    pub(crate) runner: &'archive dyn crate::handover_archive::RunsGitCommand,
    pub(crate) repository: &'archive std::path::Path,
    pub(crate) deadline: std::time::Instant,
}

/// The words a Git command is spoken in, after `git -C <work tree>`.
trait SpeaksGit {
    fn git_words(&self) -> Vec<String>;
}

impl SpeaksGit for GitCommand {
    fn git_words(&self) -> Vec<String> {
        match self {
            GitCommand::ShowsWorkTree => vec!["rev-parse".into(), "--is-inside-work-tree".into()],
            GitCommand::ResolveRevision(GitRevision::Head) => {
                vec!["rev-parse".into(), "HEAD".into()]
            }
            GitCommand::ResolveRevision(GitRevision::ArchivedAt(archived)) => vec![
                "rev-parse".into(),
                format!("{}:{}", archived.git_commit.0, archived.archive_path.0),
            ],
            GitCommand::ShowBlob(blob) => vec!["cat-file".into(), "blob".into(), blob.0.clone()],
            GitCommand::ListTracked(path) => vec![
                "ls-files".into(),
                "--error-unmatch".into(),
                "--".into(),
                path.0.clone(),
            ],
            GitCommand::ShortStatus(path) => vec![
                "status".into(),
                "--porcelain".into(),
                "--".into(),
                path.0.clone(),
            ],
            GitCommand::Add(path) => vec!["add".into(), "--".into(), path.0.clone()],
            GitCommand::CommitOnly(path) => vec![
                "commit".into(),
                "--only".into(),
                "-m".into(),
                "Archive handover".into(),
                "--".into(),
                path.0.clone(),
            ],
        }
    }
}

/// One Git process through the archive's runner: what it printed, or that
/// the publication's deadline passed first.
impl Emittable<ArchiveGit<'_>> for GitCommand {
    fn emit(&self, git: &ArchiveGit<'_>) -> ProcessReply {
        use crate::handover_archive::HandoverArchiveRefusal;
        let words = self.git_words();
        let arguments = words.iter().map(String::as_str).collect::<Vec<_>>();
        match git.runner.run(git.repository, &arguments, git.deadline) {
            Ok(output) => Ok(output).process_reply(),
            Err(HandoverArchiveRefusal::PublicationTimedOut) => ProcessReply::TimedOut,
            Err(HandoverArchiveRefusal::Git(error)) => ProcessReply::Unstarted(error),
            Err(refusal) => ProcessReply::Unstarted(refusal.to_string()),
        }
    }
}

/// Herdr's socket API, spoken directly: one JSON request line out, one JSON
/// reply line back, on the socket `herdr session list` names for the
/// session. Herdr 0.8.2 reads a request line up to 1 MiB.
impl Emittable<HerdrCli> for HerdrSocketCall {
    fn emit(&self, herdr: &HerdrCli) -> HerdrSocketReply {
        self.exchanged_line(herdr)
            .unwrap_or_else(HerdrSocketReply::Unexchanged)
    }
}

/// The request line written and the reply line read; the error is the
/// account of the step that failed before Herdr answered.
trait ExchangesHerdrSocketLine {
    fn exchanged_line(&self, herdr: &HerdrCli) -> Result<HerdrSocketReply, String>;
}

impl ExchangesHerdrSocketLine for HerdrSocketCall {
    fn exchanged_line(&self, herdr: &HerdrCli) -> Result<HerdrSocketReply, String> {
        use crate::generated::starter::PromptsThroughHerdrSocket;
        use std::io::{BufRead, Write};
        let mut line = serde_json::to_string(&self.prompt_agent_by_name.request_body())
            .map_err(|error| format!("Herdr prompt request not encoded: {error}"))?;
        line.push('\n');
        if line.len() > crate::composition::HERDR_REQUEST_LINE_LIMIT {
            return Err("Herdr prompt request exceeds its line limit".into());
        }
        use crate::herdr::PlacesHerdr;
        let socket = herdr.herdr_session_socket(&self.herdr_session_name.0)?;
        let mut stream = match std::os::unix::net::UnixStream::connect(&socket) {
            Ok(stream) => stream,
            Err(_) => {
                // The held socket may be stale: Herdr is asked for it again.
                herdr.forget_socket(&self.herdr_session_name.0);
                let socket = herdr.herdr_session_socket(&self.herdr_session_name.0)?;
                std::os::unix::net::UnixStream::connect(&socket)
                    .map_err(|error| format!("Herdr socket unreachable: {error}"))?
            }
        };
        // How long Herdr is given to answer one socket request, as Configure
        // declares it now.
        let reply_wait = herdr.step_waits.current().herdr_reply.duration();
        stream
            .set_read_timeout(Some(reply_wait))
            .and_then(|_| stream.set_write_timeout(Some(reply_wait)))
            .map_err(|error| error.to_string())?;
        // A later startup part cannot enter Herdr after ForceAssign.
        // Like an app-server frame, an admitted exchange may finish.
        if !crate::assignment_authority::EffectAuthority::admit() {
            return Err("address authority superseded".into());
        }
        stream
            .write_all(line.as_bytes())
            .and_then(|_| stream.flush())
            .map_err(|error| format!("Herdr prompt request not written: {error}"))?;
        let mut reply = String::new();
        std::io::BufReader::new(&stream)
            .read_line(&mut reply)
            .map_err(|error| format!("Herdr prompt reply not read: {error}"))?;
        let read: serde_json::Value = serde_json::from_str(reply.trim())
            .map_err(|error| format!("Herdr returned unreadable JSON: {error}"))?;
        if let Some(error) = read.get("error") {
            return Ok(HerdrSocketReply::Refused(error.to_string()));
        }
        if read.get("result").is_none() {
            return Err("Herdr prompt reply carries no result".into());
        }
        Ok(HerdrSocketReply::Answered(reply.trim().to_owned()))
    }
}

/// The JSON request body a Herdr socket request is written as.
trait SpeaksHerdrSocket {
    fn request_body(&self) -> serde_json::Value;
}

impl SpeaksHerdrSocket for PromptAgentByName {
    fn request_body(&self) -> serde_json::Value {
        // Herdr's `agent.prompt` for the named agent types the text, then
        // Enter.
        serde_json::json!({
            "id": format!("flow:prompt:{}", self.launch_request_id.0),
            "method": "agent.prompt",
            "params": {
                "target": self.herdr_agent_name.0,
                "text": self.prompt_text.0,
            }
        })
    }
}

#[cfg(test)]
mod named_herdr_tests {
    use super::*;
    use crate::herdr::ReadsHerdrUntilCancelled;
    use crate::herdr::{ConfiguresHerdrCli, HerdrTarget, NamedHerdr, PlacesHerdr};
    use crate::observation_lifetime::CancelsObservation;
    use crate::observe_agent::LocatesHerdrSession;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};

    /// A `herdr` that counts each call and lists two sessions.
    fn listing_herdr(directory: &Path) -> PathBuf {
        let executable = directory.join("herdr");
        std::fs::write(
            &executable,
            format!(
                "#!/bin/sh\necho x >> {count}\nprintf '%s' '{listing}'\n",
                count = directory.join("listed").display(),
                listing = r#"{"sessions":[{"name":"default","default":true,"running":true,"socket_path":"/herdr/herdr.sock","session_dir":"/herdr"},{"name":"old","default":false,"running":true,"socket_path":"/herdr/sessions/old/herdr.sock","session_dir":"/herdr/sessions/old"}]}"#
            ),
        )
        .unwrap();
        std::fs::set_permissions(&executable, std::fs::Permissions::from_mode(0o755)).unwrap();
        executable
    }

    fn configured(client: &HerdrCli, session: &str) {
        client.place_herdr(HerdrTarget::Named(NamedHerdr {
            session: session.into(),
        }));
    }

    #[test]
    fn herdr_runs_plain_in_the_nexus_environment_for_the_configured_session() {
        let fixture = tempfile::tempdir().unwrap();
        let client = HerdrCli::at("/fixture/bin/herdr".into(), fixture.path().join("flows"));
        configured(&client, "default");
        let launch = signal_flow::HerdrSessionName("default".into());
        let snapshot = HerdrCommand::in_session(&launch, HerdrSessionCommand::Snapshot);
        assert_eq!(
            client.command_line(&snapshot).unwrap(),
            [
                "/fixture/bin/herdr",
                "--session",
                "default",
                "api",
                "snapshot"
            ]
        );
        assert_eq!(
            client.command_line(&HerdrCommand::ListSessions).unwrap(),
            ["/fixture/bin/herdr", "session", "list", "--json"]
        );
        for command in [&snapshot, &HerdrCommand::ListSessions] {
            let child = client.prepare_herdr(command).unwrap().child();
            assert_eq!(
                child.get_envs().count(),
                0,
                "the child's environment is the Nexus's own"
            );
            let words = client.command_line(command).unwrap();
            assert!(
                words.iter().all(|word| word != "env"
                    && !word.contains("XDG_CONFIG_HOME")
                    && !word.contains("HERDR_")),
                "{words:?}"
            );
        }
        let rename = HerdrSessionCommand::RenamePane(crate::generated::emission::RenamePane_Data {
            herdr_pane_id: signal_flow::HerdrPaneId("pane".into()),
            label: crate::generated::emission::Label("--session=old".into()),
        });
        assert!(
            client
                .prepare_herdr(&HerdrCommand::in_session(&launch, rename))
                .is_err(),
            "a second route selector is refused"
        );
        assert_eq!(client.executable, Path::new("/fixture/bin/herdr"));
    }

    #[test]
    fn a_herdr_that_never_answers_is_killed_at_its_reply_wait() {
        let fixture = tempfile::tempdir().unwrap();
        let executable = fixture.path().join("herdr");
        std::fs::write(
            &executable,
            format!(
                "#!/bin/sh\necho $$ > {pid}\nexec sleep 60\n",
                pid = fixture.path().join("pid").display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&executable, std::fs::Permissions::from_mode(0o755)).unwrap();
        let client = HerdrCli::at(executable, fixture.path().join("flows"));
        configured(&client, "default");
        client.configure_step_waits(&[meta_signal_flow::StepWait {
            wait_name: meta_signal_flow::WaitName::HerdrReply,
            duration: meta_signal_flow::Duration(300),
        }]);
        let session = signal_flow::HerdrSessionName("default".into());
        let snapshot = HerdrCommand::in_session(&session, HerdrSessionCommand::Snapshot);
        let began = std::time::Instant::now();
        assert_eq!(snapshot.emit(&client), ProcessReply::TimedOut);
        assert!(
            began.elapsed() < std::time::Duration::from_secs(20),
            "the call ended near its wait, not when Herdr would have"
        );
        let pid = std::fs::read_to_string(fixture.path().join("pid")).unwrap();
        assert!(
            !Path::new(&format!("/proc/{}", pid.trim())).exists(),
            "the hung herdr was killed and reaped"
        );
    }

    #[test]
    fn a_herdr_wait_is_given_its_own_timeout_beyond_the_reply_wait() {
        let session = signal_flow::HerdrSessionName("default".into());
        let wait = HerdrCommand::in_session(
            &session,
            HerdrSessionCommand::WaitForAgent(crate::generated::emission::WaitForAgent_Data {
                agent_target: AgentTarget::Pane(signal_flow::HerdrPaneId("pane".into())),
                agent_wait: AgentWait {
                    agent_status_vector: Vec::new(),
                    milliseconds: Milliseconds(5_000),
                },
            }),
        );
        assert_eq!(wait.carried_wait(), 5_000);
        assert_eq!(
            HerdrCommand::in_session(&session, HerdrSessionCommand::Snapshot).carried_wait(),
            0
        );
    }

    #[test]
    fn a_command_about_another_session_is_refused_and_nothing_is_run() {
        let fixture = tempfile::tempdir().unwrap();
        let client = HerdrCli::at(listing_herdr(fixture.path()), fixture.path().join("flows"));
        configured(&client, "default");
        let old = signal_flow::HerdrSessionName("old".into());
        let snapshot = HerdrCommand::in_session(&old, HerdrSessionCommand::Snapshot);
        assert!(client.command_line(&snapshot).is_err());
        assert!(matches!(snapshot.emit(&client), ProcessReply::Unstarted(_)));
        assert!(
            !fixture.path().join("listed").exists(),
            "no Herdr call was made"
        );
    }

    #[test]
    fn the_configured_sessions_socket_is_the_one_herdr_lists_held_until_missing() {
        let fixture = tempfile::tempdir().unwrap();
        let client = HerdrCli::at(listing_herdr(fixture.path()), fixture.path().join("flows"));
        configured(&client, "default");
        let counted = || {
            std::fs::read_to_string(fixture.path().join("listed"))
                .map(|text| text.lines().count())
                .unwrap_or(0)
        };
        assert_eq!(
            client.configured_socket("default"),
            Some(PathBuf::from("/herdr/herdr.sock"))
        );
        assert_eq!(counted(), 1);
        assert_eq!(
            client.configured_socket("default"),
            Some(PathBuf::from("/herdr/herdr.sock"))
        );
        assert_eq!(counted(), 1, "the held socket is not asked for again");
        assert_eq!(
            client.configured_socket("old"),
            None,
            "a session other than the configured one has no socket"
        );
        assert_eq!(counted(), 1);
        client.forget_socket("default");
        assert!(client.configured_socket("default").is_some());
        assert_eq!(counted(), 2);
        let stop =
            crate::observation_lifetime::ObservationCancellation::open(Default::default()).unwrap();
        assert_eq!(
            client.session_socket_until("default", &stop).unwrap(),
            Some(PathBuf::from("/herdr/herdr.sock"))
        );
        assert_eq!(client.session_socket_until("old", &stop).unwrap(), None);
        assert_eq!(
            client.session_socket("default"),
            Some(PathBuf::from("/herdr/herdr.sock"))
        );
        assert_eq!(client.session_socket("old"), None);
        assert_eq!(counted(), 2);
        assert!(stop.cause().is_none());
    }
}
