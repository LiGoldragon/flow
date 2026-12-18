//! Herdr roster validation for durable Flow routes.

use crate::claude::{ProjectsClaudeReadiness, ReadsClaudeSessions};
mod bare_inventory;
pub(crate) mod claude_paste;
pub(crate) mod events;
pub mod launch;
pub mod pane;
pub mod reservation;
pub(crate) mod session_stream;

#[cfg(not(test))]
use crate::codex::BuildsCodexEndpoints;
#[cfg(test)]
use crate::codex::CodexEndpoint;
use crate::codex::CodexEndpoints;
use crate::emission::{AddressesHerdrSession, ReadsProcessReply};
use crate::generated::emission::{
    AgentStatus, AgentWait, Emittable, HerdrCommand, HerdrSessionCommand, Milliseconds,
    ProcessReply,
};
use crate::live::{HoldsLiveValue, Live};
use std::collections::BTreeSet;
use std::{fs, path::PathBuf};

use signal_flow::{
    EndpointSelection, FlowNode, HarnessKind, HerdrPaneBinding, HerdrRoute, HerdrRouteSelection,
    RouteReadiness,
};

/// Reads Herdr's documented session snapshot and validates one complete route.
///
/// A route is keyed on what Herdr binds for the pane's life: the session,
/// the pane id and the terminal id. The agent name is a label the running
/// harness may change (a flow renames itself after launch); it is re-read
/// from the snapshot, never matched.
pub trait ReadsHerdrRoster {
    /// The route as Herdr shows it now, carrying the agent's current name,
    /// or None when the binding is gone or not ready for a prompt.
    fn current_route(&self, node: &FlowNode) -> Option<HerdrRoute>;

    fn route_is_available(&self, node: &FlowNode) -> bool {
        self.current_route(node).is_some()
    }
}

/// What a fresh Herdr snapshot says of a Flow's recorded pane.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanePresence {
    /// The snapshot shows the recorded binding: the pane is there to close.
    Present,
    /// The snapshot shows the recorded pane and terminal with no agent on
    /// it: a pane whose harness never appeared. It is there to close.
    Bare,
    /// The Flow has no recorded pane, or a readable snapshot shows neither
    /// the binding nor its pane: nothing is left to close.
    Absent,
    /// Herdr could not be read, its snapshot carries no agent roster, or the
    /// pane ID is shown under a different binding: the pane's fate is not
    /// known, so it is neither closed nor counted as reaped.
    Unknown,
}

/// Strict observation of a pane recorded for a launch, not a proof of its
/// provider session or of whether a harness start had been submitted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RecordedLaunchPanePresence {
    Present,
    Bare,
    Absent,
    Unknown,
}

pub(crate) trait ReadsRecordedLaunchPane {
    fn recorded_launch_pane_presence(
        &self,
        binding: &HerdrPaneBinding,
        harness: &HarnessKind,
    ) -> RecordedLaunchPanePresence;
}

impl ReadsRecordedLaunchPane for HerdrCli {
    fn recorded_launch_pane_presence(
        &self,
        binding: &HerdrPaneBinding,
        harness: &HarnessKind,
    ) -> RecordedLaunchPanePresence {
        use bare_inventory::{ParsesBareSnapshot, QualifiesRecordedLaunchSnapshot};
        use launch::NamesHerdrHarness;

        if [
            &binding.herdr_session_name.0,
            &binding.herdr_workspace_id.0,
            &binding.herdr_pane_id.0,
            &binding.herdr_terminal_id.0,
            &binding.herdr_agent_name.0,
        ]
        .into_iter()
        .any(|field| field.trim().is_empty())
        {
            return RecordedLaunchPanePresence::Unknown;
        }
        HerdrCommand::in_session(&binding.herdr_session_name, HerdrSessionCommand::Snapshot)
            .emit(self)
            .printed()
            .and_then(serde_json::Value::parse_bare_snapshot)
            .and_then(|snapshot| snapshot.recorded_launch_pane(binding, harness.expected_harness()))
            .unwrap_or(RecordedLaunchPanePresence::Unknown)
    }
}

/// What a fresh Herdr snapshot proves of whether the pane recorded for a
/// Flow is still that Flow's own: the recorded pane and terminal running
/// the recorded native session. A pane is closed only when it is `Owned`
/// or `Bare`; every other answer leaves it as it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaneOwnership {
    /// The agent at the recorded pane and terminal, of the recorded
    /// harness, reports the recorded native session; or, a Codex agent
    /// reporting none, one of the pane's foreground processes runs
    /// `resume <thread>` for the recorded thread.
    Owned,
    /// The recorded pane and terminal show no agent: no native session runs
    /// there.
    Bare,
    /// A readable snapshot shows neither the recorded binding nor its pane.
    Absent,
    /// Another native session runs at the recorded pane: its agent reports
    /// another session, a Codex agent's foreground process resumes another
    /// thread, or an agent of another terminal or harness holds the pane.
    Foreign,
    /// The agent there reports no session and nothing proves the recorded
    /// one runs: a Claude agent, or a Codex agent whose foreground
    /// processes do not show its thread.
    Unproven,
    /// No native session is recorded to prove ownership by.
    Unidentified,
    /// Herdr could not be read, or its snapshot carries no agent roster.
    Unknown,
}

/// Closes one Herdr pane a fresh snapshot shows is the Flow's own
/// (`PaneOwnership::Owned` or `Bare`). Every write into a pane is the pane
/// writer's (see `pane` and `crate::delivery`).
pub trait OperatesHerdrPane {
    fn close(&self, node: &FlowNode) -> bool;
}

/// Names the directory a harness writes its native transcripts under.
pub trait LocatesNativeTranscripts {
    /// A Codex thread's transcripts are under the home of the server it
    /// runs on, found by its FlowId and model.
    fn native_transcript_root(
        &self,
        harness: &HarnessKind,
        flow_id: &str,
        model_name: &str,
    ) -> Result<PathBuf, String>;
}

impl LocatesNativeTranscripts for HerdrCli {
    fn native_transcript_root(
        &self,
        harness: &HarnessKind,
        flow_id: &str,
        model_name: &str,
    ) -> Result<PathBuf, String> {
        use crate::codex::PlacesCodexThreads;
        match harness {
            HarnessKind::Codex => self
                .flow_codex_endpoint(flow_id, model_name)
                .map(|endpoint| endpoint.transcript_root)
                .map_err(|error| error.to_string()),
            HarnessKind::Claude => Ok(self.claude_transcript_root.clone()),
        }
    }
}

/// The Herdr session this Nexus launches into. Flow holds no other Herdr
/// datum: every command is `herdr --session <name> ...` in the Nexus's own
/// environment, and a session's socket is the one Herdr reports for it.
#[derive(Clone, Debug)]
pub(crate) struct NamedHerdr {
    pub(crate) session: String,
}

pub(crate) trait DeclaresHerdr: Sized {
    fn from_nexus(nexus: &meta_signal_flow::ConfigureNexus) -> Option<Self>;
}

impl DeclaresHerdr for NamedHerdr {
    fn from_nexus(nexus: &meta_signal_flow::ConfigureNexus) -> Option<Self> {
        let session = &nexus.herdr_session_name.0;
        if session.is_empty()
            || session.len() > 64
            || matches!(session.as_str(), "." | "..")
            || !session
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
        {
            return None;
        }
        Some(Self {
            session: session.clone(),
        })
    }
}

#[derive(Clone, Debug)]
pub(crate) enum HerdrTarget {
    Unconfigured,
    Named(NamedHerdr),
    #[cfg(test)]
    Fixture,
}

pub(crate) trait PlacesHerdr {
    /// The socket Herdr reports for the configured session, from
    /// `session list --json`: held, and read again when it is missing. Any
    /// other session has none: Flow reaches the configured session alone.
    fn configured_socket(&self, session: &str) -> Option<PathBuf>;
    /// Forgets the held socket of a session whose connection failed.
    fn forget_socket(&self, session: &str);
    fn place_herdr(&self, target: HerdrTarget);
}

impl PlacesHerdr for HerdrCli {
    fn configured_socket(&self, session: &str) -> Option<PathBuf> {
        let target = self.target.current();
        let HerdrTarget::Named(launch) = target.as_ref() else {
            return None;
        };
        if launch.session != session {
            return None;
        }
        if let Some(socket) = self.held_socket(session) {
            return Some(socket);
        }
        let listing = HerdrCommand::ListSessions.emit(self).json().ok()?;
        self.hold_sockets(&listing.sessions_in_listing()?);
        self.held_socket(session)
    }

    fn forget_socket(&self, session: &str) {
        self.session_sockets
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(session);
    }

    fn place_herdr(&self, target: HerdrTarget) {
        self.target.replace(target);
    }
}

/// The sockets Herdr has reported, by session name.
trait HoldsSessionSockets {
    fn held_socket(&self, session: &str) -> Option<PathBuf>;
    fn hold_sockets(&self, sessions: &[crate::caller::HerdrSession]);
}

impl HoldsSessionSockets for HerdrCli {
    fn held_socket(&self, session: &str) -> Option<PathBuf> {
        self.session_sockets
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(session)
            .cloned()
    }

    /// Holds the socket of the configured session alone.
    fn hold_sockets(&self, sessions: &[crate::caller::HerdrSession]) {
        let target = self.target.current();
        let HerdrTarget::Named(launch) = target.as_ref() else {
            return;
        };
        let mut held = self
            .session_sockets
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        held.clear();
        held.extend(
            sessions
                .iter()
                .filter(|session| session.name == launch.session)
                .map(|session| (session.name.clone(), session.socket.clone())),
        );
    }
}

/// The production Herdr roster reader.
pub struct HerdrCli {
    pub(crate) session_streams: session_stream::SessionStreams,
    pub(crate) executable: PathBuf,
    pub(crate) target: Live<HerdrTarget>,
    /// The socket Herdr reports for the configured session, read from
    /// `session list --json`.
    session_sockets: std::sync::Mutex<std::collections::BTreeMap<String, PathBuf>>,
    pub(crate) flow_id_executable: PathBuf,
    /// The flows directory under the configured source root.
    pub(crate) flows_root: crate::live::Live<PathBuf>,
    pub(crate) codex_endpoints: crate::live::Live<CodexEndpoints>,
    /// Where each Codex launch was placed: the Nexus's store.
    pub(crate) codex_placements:
        std::sync::Arc<dyn crate::store::codex_server_pin::ReadsCodexPlacement>,
    /// The faculty each Address holds, which titles its flows: the Nexus's
    /// store.
    pub(crate) faculty_names: std::sync::Arc<dyn crate::title::NamesFacultyAt>,
    /// The effects each launch's thread was first opened with: the Nexus's
    /// store.
    pub(crate) launch_effects:
        std::sync::Arc<dyn crate::store::harness_features::ReadsLaunchEffects>,
    claude_transcript_root: PathBuf,
    /// The Claude daemon's records, read for a daemon-owned session's
    /// readiness.
    pub(crate) claude_daemon: crate::claude::ClaudeDaemon,
    /// Claude's own records of the sessions its processes run.
    pub(crate) claude_sessions: crate::claude::ClaudeSessions,
    /// The `flow-hook` Claude Code runs on SessionStart, PostToolUse and
    /// Stop in every Claude flow Flow launches ([`HookChoice`]), as the
    /// configuration's HarnessHook names it.
    pub(crate) harness_hook: crate::live::Live<PathBuf>,
    pub(crate) harness_hook_events: crate::live::Live<Vec<meta_signal_flow::HarnessHookEvent>>,
    /// This Nexus's own ordinary socket, carried in every Claude hook's
    /// typed configuration so its reports return to the launching Nexus.
    pub(crate) ordinary_socket: PathBuf,
    /// The in-memory file of each Claude start's composed system prompt,
    /// by launch request, held from the start until its session has bound.
    pub(crate) held_system_prompts:
        std::sync::Mutex<std::collections::HashMap<String, std::fs::File>>,
    /// The steps the Nexus waits on, as Configure declares them: a launch's
    /// title is waited for (`pane_title`), Herdr's `agent wait` may take
    /// `agent_rest` before a bind or a first prompt, a seat's own word of a
    /// submission is waited for `prompt_submission`, a composer is given
    /// `pane_render` to show keys whose effect no event marks, and Herdr is
    /// given `herdr_reply` to answer one socket request.
    pub(crate) step_waits: Live<StepWaits>,
    /// The ancestors of a calling process read, as Configure declares them.
    pub(crate) ancestry_limit: Live<meta_signal_flow::AncestorBound>,
    /// The recent lines of a launch pane read for its readiness marker, as
    /// Configure declares them.
    pub(crate) readiness_lines: Live<meta_signal_flow::LineBound>,
}

impl Default for HerdrCli {
    fn default() -> Self {
        use crate::store::{LaysOutDefaults, ReadsAnchors};
        let defaults = crate::store::DefaultConfiguration::from_environment();
        let home = defaults.home.clone();
        // The Codex endpoints here are placeholders: the Nexus replaces them
        // with the configured ones (`with_codex_endpoints`).
        #[cfg(test)]
        let codex_home = home.join(".codex");
        let claude_home = std::env::var_os("CLAUDE_CONFIG_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".claude"));
        let workspace_root = defaults.source_root();
        let flows_root = workspace_root.join("flows");
        Self {
            session_streams: Default::default(),
            executable: PathBuf::from("herdr"),
            #[cfg(not(test))]
            target: Live::holding(HerdrTarget::Unconfigured),
            #[cfg(test)]
            target: Live::holding(HerdrTarget::Fixture),
            session_sockets: Default::default(),
            flow_id_executable: PathBuf::from("flow-id"),
            flows_root: Live::holding(flows_root.clone()),
            #[cfg(not(test))]
            codex_endpoints: Live::holding(CodexEndpoints::from_records(
                Vec::new(),
                workspace_root,
            )),
            #[cfg(test)]
            codex_endpoints: Live::holding(CodexEndpoints {
                records: vec![
                    (
                        meta_signal_flow::CodexEndpointKey::Legacy(flow_ethos::CodexServer::First),
                        CodexEndpoint {
                            client_path: PathBuf::from("/fixture/codex"),
                            home: codex_home.clone(),
                            socket: home
                                .join(".codex/app-server-control/app-server-control.sock")
                                .to_string_lossy()
                                .into_owned(),
                            transcript_root: codex_home.join("sessions"),
                            model_names: BTreeSet::from(["gpt-5.6-sol".into()]),
                        },
                    ),
                    (
                        meta_signal_flow::CodexEndpointKey::Legacy(flow_ethos::CodexServer::Second),
                        CodexEndpoint {
                            client_path: PathBuf::from("/fixture/codex-next"),
                            home: home.join(".codex-next"),
                            socket: home
                                .join(".codex-next/app-server-control/app-server-control.sock")
                                .to_string_lossy()
                                .into_owned(),
                            transcript_root: home.join(".codex-next/sessions"),
                            model_names: BTreeSet::from([
                                "gpt-6-astra".into(),
                                "gpt-6-sol".into(),
                                "gpt-6-luna".into(),
                            ]),
                        },
                    ),
                ],
                // The configured timeout replaces the seed when the Nexus opens.
                timeout: <CodexEndpoints as crate::codex::SelectsCodexEndpoint>::APP_SERVER_TIMEOUT,
                workspace_root: workspace_root.clone(),
                nonces: std::sync::Arc::new(crate::codex::RandomNonce),
            }),
            codex_placements: std::sync::Arc::new(
                crate::store::codex_server_pin::UnpinnedCodexLaunches,
            ),
            faculty_names: std::sync::Arc::new(crate::title::NoFaculties),
            launch_effects: std::sync::Arc::new(
                crate::store::harness_features::UnpinnedLaunchEffects,
            ),
            claude_transcript_root: claude_home.join("projects"),
            claude_daemon: crate::claude::ClaudeDaemon::under(&claude_home),
            claude_sessions: crate::claude::ClaudeSessions::under(&claude_home),
            // The configured HarnessHook replaces this when the Nexus opens.
            harness_hook: Live::holding(
                HookChoice {
                    stable: None,
                    executable: std::env::current_exe().ok(),
                }
                .harness_hook(),
            ),
            harness_hook_events: Live::holding(Vec::new()),
            ordinary_socket: defaults.ordinary_socket_path(),
            held_system_prompts: Default::default(),
            // The configured values replace these seeds when the Nexus opens.
            step_waits: Live::holding(StepWaits::seeded()),
            ancestry_limit: Live::holding(meta_signal_flow::AncestorBound(
                crate::store::SEEDED_ANCESTRY_LIMIT,
            )),
            readiness_lines: Live::holding(meta_signal_flow::LineBound(
                crate::store::SEEDED_READINESS_LINES,
            )),
        }
    }
}

/// How long each step the Nexus waits on is waited on, in milliseconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct StepWaits {
    /// Herdr starting the harness in its pane.
    pub(crate) agent_start: Milliseconds,
    /// The launch pane's shell printing its readiness marker.
    pub(crate) pane_ready: Milliseconds,
    /// Herdr answering one socket request.
    pub(crate) herdr_reply: Milliseconds,
    /// One exchange on the Curriculum socket.
    pub(crate) curriculum_exchange: Milliseconds,
    /// A launch's title showing: each change Herdr announces of the pane, or
    /// the session's transcript records, is read until it shows or this
    /// passes.
    pub(crate) pane_title: Milliseconds,
    /// Herdr's `agent wait` before a bind or a first prompt.
    pub(crate) agent_rest: Milliseconds,
    /// A seat's own word of a submission, once Flow typed into its pane.
    pub(crate) prompt_submission: Milliseconds,
    /// A composer showing keys whose effect no event marks.
    pub(crate) pane_render: Milliseconds,
}

pub(crate) trait HoldsStepWaits: Sized {
    /// The waits a new Memory is seeded with.
    fn seeded() -> Self;
    /// The waits the configuration declares; a step it names no wait for
    /// keeps its seed.
    fn declared(waits: &[meta_signal_flow::StepWait]) -> Self;
    /// This wait with `wait_name` set to `milliseconds`.
    fn with_wait(self, wait_name: &meta_signal_flow::WaitName, milliseconds: Milliseconds) -> Self;
}

impl HoldsStepWaits for StepWaits {
    fn seeded() -> Self {
        use crate::store::NamesWaitRow as _;
        let seed =
            |wait_name: meta_signal_flow::WaitName| Milliseconds(wait_name.seeded_milliseconds());
        Self {
            agent_start: seed(meta_signal_flow::WaitName::AgentStart),
            pane_ready: seed(meta_signal_flow::WaitName::PaneReady),
            herdr_reply: seed(meta_signal_flow::WaitName::HerdrReply),
            curriculum_exchange: seed(meta_signal_flow::WaitName::CurriculumExchange),
            pane_title: seed(meta_signal_flow::WaitName::PaneTitle),
            agent_rest: seed(meta_signal_flow::WaitName::AgentRest),
            prompt_submission: seed(meta_signal_flow::WaitName::PromptSubmission),
            pane_render: seed(meta_signal_flow::WaitName::PaneRender),
        }
    }

    fn declared(waits: &[meta_signal_flow::StepWait]) -> Self {
        waits.iter().fold(Self::seeded(), |declared, wait| {
            declared.with_wait(&wait.wait_name, Milliseconds(wait.duration.0))
        })
    }

    fn with_wait(
        mut self,
        wait_name: &meta_signal_flow::WaitName,
        milliseconds: Milliseconds,
    ) -> Self {
        match wait_name {
            meta_signal_flow::WaitName::AgentStart => self.agent_start = milliseconds,
            meta_signal_flow::WaitName::PaneReady => self.pane_ready = milliseconds,
            meta_signal_flow::WaitName::HerdrReply => self.herdr_reply = milliseconds,
            meta_signal_flow::WaitName::CurriculumExchange => {
                self.curriculum_exchange = milliseconds
            }
            meta_signal_flow::WaitName::PaneTitle => self.pane_title = milliseconds,
            meta_signal_flow::WaitName::AgentRest => self.agent_rest = milliseconds,
            meta_signal_flow::WaitName::PromptSubmission => self.prompt_submission = milliseconds,
            meta_signal_flow::WaitName::PaneRender => self.pane_render = milliseconds,
        }
        self
    }
}

/// A span of milliseconds as the standard library's duration, for a timeout
/// or a sleep; a negative span, which Configure refuses, is none.
pub(crate) trait SpansMilliseconds {
    fn duration(&self) -> std::time::Duration;
}

impl SpansMilliseconds for Milliseconds {
    fn duration(&self) -> std::time::Duration {
        std::time::Duration::from_millis(u64::try_from(self.0).unwrap_or(0))
    }
}

/// Where the hook command Flow writes into a Claude flow's settings points.
/// The deployment declares a stable path as the configuration's
/// HarnessHook and repoints it at the `flow-hook` of each Flow it
/// activates, so the hook a running flow was launched with moves with the
/// deployment. Unconfigured, or a relative path, names the `flow-hook`
/// beside the Nexus's own executable.
pub(crate) struct HookChoice {
    pub(crate) stable: Option<PathBuf>,
    pub(crate) executable: Option<PathBuf>,
}

pub(crate) trait ChoosesHarnessHook: Sized {
    /// The choice the configuration's HarnessHook makes, beside this
    /// process's executable.
    fn configured(hook: &meta_signal_flow::HarnessHookConfiguration) -> Self;
    fn harness_hook(&self) -> PathBuf;
}

impl ChoosesHarnessHook for HookChoice {
    fn configured(hook: &meta_signal_flow::HarnessHookConfiguration) -> Self {
        Self {
            stable: match hook {
                meta_signal_flow::HarnessHookConfiguration::Configured(path) => {
                    Some(PathBuf::from(&path.0))
                }
                meta_signal_flow::HarnessHookConfiguration::Unconfigured => None,
            },
            executable: std::env::current_exe().ok(),
        }
    }

    fn harness_hook(&self) -> PathBuf {
        match &self.stable {
            Some(stable) if stable.is_absolute() => stable.clone(),
            _ => self
                .executable
                .as_ref()
                .and_then(|path| path.parent().map(|directory| directory.join("flow-hook")))
                .unwrap_or_else(|| PathBuf::from("flow-hook")),
        }
    }
}

/// Verifies the stable claim minted by `flow-id` for a harness session.
pub trait VerifiesFlowClaim {
    fn identity_is_claimed(&self, node: &FlowNode) -> bool;
}

impl ReadsHerdrRoster for HerdrCli {
    fn current_route(&self, node: &FlowNode) -> Option<HerdrRoute> {
        let HerdrRouteSelection::Available(route) = &node.herdr_route_selection else {
            return None;
        };
        if !self.identity_is_claimed(node) {
            return None;
        }
        let snapshot = self.snapshot(route)?;
        if !snapshot.has_route(route, &node.harness_kind) {
            return None;
        }
        let herdr_agent_name = snapshot.live_agent_name(route, &node.harness_kind)?;
        Some(HerdrRoute {
            herdr_agent_name: signal_flow::HerdrAgentName(herdr_agent_name),
            ..route.clone()
        })
    }
}

impl OperatesHerdrPane for HerdrCli {
    fn close(&self, node: &FlowNode) -> bool {
        let HerdrRouteSelection::Available(route) = &node.herdr_route_selection else {
            return false;
        };
        // A pane is closed when Herdr shows it running the Flow's own native
        // session, or running none, whatever its readiness and whether its
        // FlowId claim was given back: closing needs the pane, not a route a
        // prompt could take. A pane now running another session is never
        // closed, and a Flow with no recorded session closes nothing.
        if !matches!(
            self.pane_ownership(node),
            PaneOwnership::Owned | PaneOwnership::Bare
        ) {
            return false;
        }
        HerdrCommand::in_session(
            &route.herdr_session_name,
            HerdrSessionCommand::ClosePane(route.herdr_pane_id.clone()),
        )
        .emit(self)
        .succeeded()
    }
}

/// Takes down an exact pre-native launch pane without assuming that a
/// missing launch/session mapping makes the pane ours. Require Herdr's
/// complete inventory, the exact terminal, and no agent on the pane.
pub(crate) trait ClosesBareLaunchPane {
    fn close_bare_launch_pane(&self, route: &HerdrRoute) -> bool;
}

impl ClosesBareLaunchPane for HerdrCli {
    fn close_bare_launch_pane(&self, route: &HerdrRoute) -> bool {
        if route.herdr_session_name.0.is_empty()
            || route.herdr_pane_id.0.is_empty()
            || route.herdr_terminal_id.0.is_empty()
        {
            return false;
        }
        fn bare_inventory(herdr: &HerdrCli, route: &HerdrRoute) -> Option<bool> {
            use bare_inventory::{ParsesBareSnapshot, QualifiesBareSnapshot};
            // Qualify CLI stdout before and after Close, not an ordinary
            // view that collapsed duplicate JSON member names.
            let reply =
                HerdrCommand::in_session(&route.herdr_session_name, HerdrSessionCommand::Snapshot)
                    .emit(herdr);
            let snapshot = serde_json::Value::parse_bare_snapshot(reply.printed()?)?;
            snapshot.bare_pane(&route.herdr_pane_id.0, &route.herdr_terminal_id.0)
        }
        match bare_inventory(self, route) {
            Some(false) => true,
            Some(true) => {
                HerdrCommand::in_session(
                    &route.herdr_session_name,
                    HerdrSessionCommand::ClosePane(route.herdr_pane_id.clone()),
                )
                .emit(self)
                .succeeded()
                    && bare_inventory(self, route) == Some(false)
            }
            None => false,
        }
    }
}

/// Herdr's answer to one `agent prompt`, read for what it proves about the
/// bound pane. Herdr prints a success reply on stdout and an error reply on
/// stderr, each one JSON object.
trait ReadsPromptReply {
    /// The wait that observes the recipient react. Herdr 0.9.5 requires an
    /// observed working or blocked state within five seconds of an accepted
    /// prompt to a non-working agent, else `agent_prompt_stalled`; Herdr
    /// 0.8.2 accepted any lifecycle change. A stall may follow typed input,
    /// so it is Uncertain, never a refusal.
    fn observation() -> AgentWait;
    /// Herdr error codes answered before any input is sent to the pane
    /// (`handle_agent_prompt` and the pre-prompt `agent get`). Every other
    /// failure may follow typed input and is Uncertain, `agent_prompt_failed`
    /// among them: Herdr 0.9.5 answers it after the text may be typed.
    const BEFORE_INPUT: [&'static str; 5] = [
        "agent_blocked",
        "agent_not_found",
        "agent_not_ready",
        "agent_target_ambiguous",
        "empty_agent_prompt",
    ];
    fn before_input_refusal(&self) -> Option<&'static str>;
    /// Whether Herdr answered `agent_prompted` for the exact binding the
    /// route names. The reply carries that pane's own AgentInfo, so the pane
    /// and terminal it names are the observation itself. The agent's `name`
    /// is a label the harness need not carry at all, and is never read here.
    fn prompted_binding(&self, route: &HerdrRoute) -> bool;
}

impl ReadsPromptReply for ProcessReply {
    fn observation() -> AgentWait {
        AgentWait {
            agent_status_vector: vec![
                AgentStatus::Working,
                AgentStatus::Idle,
                AgentStatus::Done,
                AgentStatus::Blocked,
            ],
            milliseconds: Milliseconds(10_000),
        }
    }

    fn before_input_refusal(&self) -> Option<&'static str> {
        let ProcessReply::Failed(printout) = self else {
            return None;
        };
        serde_json::from_str::<serde_json::Value>(&printout.stderr.0)
            .ok()
            .and_then(|reply| {
                let code = reply
                    .pointer("/error/code")
                    .and_then(serde_json::Value::as_str)?;
                Self::BEFORE_INPUT.into_iter().find(|known| *known == code)
            })
    }

    fn prompted_binding(&self, route: &HerdrRoute) -> bool {
        self.printed().is_some_and(|printed| {
            serde_json::from_str::<serde_json::Value>(printed).is_ok_and(|reply| {
                reply
                    .pointer("/result/type")
                    .and_then(serde_json::Value::as_str)
                    == Some("agent_prompted")
                    && reply
                        .pointer("/result/agent/pane_id")
                        .and_then(serde_json::Value::as_str)
                        == Some(route.herdr_pane_id.0.as_str())
                    && reply
                        .pointer("/result/agent/terminal_id")
                        .and_then(serde_json::Value::as_str)
                        == Some(route.herdr_terminal_id.0.as_str())
            })
        })
    }
}

pub trait ConfiguresHerdrCli {
    fn with_codex_endpoints(self, codex_endpoints: CodexEndpoints) -> Self;
    fn with_codex_placements(
        self,
        codex_placements: std::sync::Arc<dyn crate::store::codex_server_pin::ReadsCodexPlacement>,
    ) -> Self;
    fn with_faculty_names(
        self,
        faculty_names: std::sync::Arc<dyn crate::title::NamesFacultyAt>,
    ) -> Self;
    fn with_launch_effects(
        self,
        launch_effects: std::sync::Arc<dyn crate::store::harness_features::ReadsLaunchEffects>,
    ) -> Self;
    /// The hook command the configuration names, or the `flow-hook` beside
    /// this executable (`HookChoice`).
    fn with_harness_hook(self, configured: &meta_signal_flow::HarnessHookConfiguration) -> Self;
    fn with_harness_hook_events(self, events: Vec<meta_signal_flow::HarnessHookEvent>) -> Self;
    fn configure_harness_hook_events(&self, events: &[meta_signal_flow::HarnessHookEvent]);
    /// The waits, the ancestry limit and the readiness line window the
    /// configuration declares, held at open; `configure_step_waits`,
    /// `configure_ancestry_limit` and `configure_readiness_lines` replace
    /// them, and each next launch, call or step reads the new value.
    fn with_step_waits(self, waits: &[meta_signal_flow::StepWait]) -> Self;
    fn configure_step_waits(&self, waits: &[meta_signal_flow::StepWait]);
    fn with_ancestry_limit(self, limit: meta_signal_flow::AncestorBound) -> Self;
    fn configure_ancestry_limit(&self, limit: meta_signal_flow::AncestorBound);
    fn with_readiness_lines(self, lines: meta_signal_flow::LineBound) -> Self;
    fn configure_readiness_lines(&self, lines: meta_signal_flow::LineBound);
    /// Takes a changed configuration at once: the Codex endpoints, the
    /// flows directory under the source root and the hook command each
    /// next use reads.
    fn reconfigure(
        &self,
        codex_endpoints: CodexEndpoints,
        source_root: &std::path::Path,
        hook: &meta_signal_flow::HarnessHookConfiguration,
    );
    /// The ordinary socket this Nexus serves, as its store configures it.
    fn with_ordinary_socket(self, ordinary_socket: &std::path::Path) -> Self;
    /// Re-roots the flows directory on the configured source root.
    fn with_source_root(self, source_root: &std::path::Path) -> Self;
    #[cfg(test)]
    fn at(executable: PathBuf, flows_root: PathBuf) -> Self;
}

impl ConfiguresHerdrCli for HerdrCli {
    fn with_harness_hook_events(mut self, events: Vec<meta_signal_flow::HarnessHookEvent>) -> Self {
        self.harness_hook_events = Live::holding(events);
        self
    }

    fn configure_harness_hook_events(&self, events: &[meta_signal_flow::HarnessHookEvent]) {
        self.harness_hook_events.replace(events.to_vec());
    }

    fn with_step_waits(mut self, waits: &[meta_signal_flow::StepWait]) -> Self {
        self.step_waits = Live::holding(StepWaits::declared(waits));
        self
    }

    fn configure_step_waits(&self, waits: &[meta_signal_flow::StepWait]) {
        self.step_waits.replace(StepWaits::declared(waits));
    }

    fn with_ancestry_limit(mut self, limit: meta_signal_flow::AncestorBound) -> Self {
        self.ancestry_limit = Live::holding(limit);
        self
    }

    fn configure_ancestry_limit(&self, limit: meta_signal_flow::AncestorBound) {
        self.ancestry_limit.replace(limit);
    }

    fn with_readiness_lines(mut self, lines: meta_signal_flow::LineBound) -> Self {
        self.readiness_lines = Live::holding(lines);
        self
    }

    fn configure_readiness_lines(&self, lines: meta_signal_flow::LineBound) {
        self.readiness_lines.replace(lines);
    }

    fn with_codex_endpoints(mut self, codex_endpoints: CodexEndpoints) -> Self {
        self.codex_endpoints = Live::holding(codex_endpoints);
        self
    }

    fn with_codex_placements(
        mut self,
        codex_placements: std::sync::Arc<dyn crate::store::codex_server_pin::ReadsCodexPlacement>,
    ) -> Self {
        self.codex_placements = codex_placements;
        self
    }

    fn with_faculty_names(
        mut self,
        faculty_names: std::sync::Arc<dyn crate::title::NamesFacultyAt>,
    ) -> Self {
        self.faculty_names = faculty_names;
        self
    }

    fn with_launch_effects(
        mut self,
        launch_effects: std::sync::Arc<dyn crate::store::harness_features::ReadsLaunchEffects>,
    ) -> Self {
        self.launch_effects = launch_effects;
        self
    }

    fn with_harness_hook(
        mut self,
        configured: &meta_signal_flow::HarnessHookConfiguration,
    ) -> Self {
        self.harness_hook = Live::holding(HookChoice::configured(configured).harness_hook());
        self
    }

    fn reconfigure(
        &self,
        codex_endpoints: CodexEndpoints,
        source_root: &std::path::Path,
        hook: &meta_signal_flow::HarnessHookConfiguration,
    ) {
        self.codex_endpoints.replace(codex_endpoints);
        self.flows_root.replace(source_root.join("flows"));
        self.harness_hook
            .replace(HookChoice::configured(hook).harness_hook());
    }

    fn with_ordinary_socket(mut self, ordinary_socket: &std::path::Path) -> Self {
        self.ordinary_socket = ordinary_socket.to_path_buf();
        self
    }

    fn with_source_root(mut self, source_root: &std::path::Path) -> Self {
        self.flows_root = Live::holding(source_root.join("flows"));
        self
    }

    #[cfg(test)]
    fn at(executable: PathBuf, flows_root: PathBuf) -> Self {
        let fixture_root = flows_root
            .parent()
            .expect("fixture flows root has a parent")
            .join("native-transcripts");
        Self {
            session_streams: Default::default(),
            executable,
            target: Live::holding(HerdrTarget::Fixture),
            session_sockets: Default::default(),
            flow_id_executable: fixture_root.join("flow-id"),
            flows_root: Live::holding(flows_root.clone()),
            codex_endpoints: Live::holding(CodexEndpoints {
                records: vec![
                    (
                        meta_signal_flow::CodexEndpointKey::Legacy(flow_ethos::CodexServer::First),
                        CodexEndpoint {
                            client_path: PathBuf::from("/fixture/codex"),
                            home: fixture_root.join("codex-home"),
                            socket: "/tmp/stable-codex.sock".into(),
                            transcript_root: fixture_root.join("codex"),
                            model_names: BTreeSet::from([
                                "model-current".into(),
                                "fixture-model".into(),
                            ]),
                        },
                    ),
                    (
                        meta_signal_flow::CodexEndpointKey::Legacy(flow_ethos::CodexServer::Second),
                        CodexEndpoint {
                            client_path: PathBuf::from("/fixture/codex-next"),
                            home: fixture_root.join("codex-next-home"),
                            socket: "/tmp/next-codex.sock".into(),
                            transcript_root: fixture_root.join("codex-next"),
                            model_names: BTreeSet::from(["gpt-6-sol".into(), "gpt-6-luna".into()]),
                        },
                    ),
                ],
                timeout: std::time::Duration::from_millis(100),
                workspace_root: flows_root
                    .parent()
                    .expect("fixture flows root has a parent")
                    .to_path_buf(),
                nonces: std::sync::Arc::new(crate::codex::SampleNonce),
            }),
            codex_placements: std::sync::Arc::new(
                crate::store::codex_server_pin::UnpinnedCodexLaunches,
            ),
            faculty_names: std::sync::Arc::new(crate::title::NoFaculties),
            launch_effects: std::sync::Arc::new(
                crate::store::harness_features::UnpinnedLaunchEffects,
            ),
            claude_transcript_root: fixture_root.join("claude"),
            claude_daemon: crate::claude::ClaudeDaemon::under(&fixture_root.join("claude-home")),
            claude_sessions: crate::claude::ClaudeSessions::under(
                &fixture_root.join("claude-home"),
            ),
            harness_hook: Live::holding(PathBuf::from("/fixture/bin/flow-hook")),
            harness_hook_events: Live::holding(vec![
                meta_signal_flow::HarnessHookEvent::SessionStart,
                meta_signal_flow::HarnessHookEvent::PostToolUse,
                meta_signal_flow::HarnessHookEvent::UserPromptSubmit,
                meta_signal_flow::HarnessHookEvent::Stop,
                meta_signal_flow::HarnessHookEvent::SessionEnd,
            ]),
            ordinary_socket: PathBuf::from("/fixture/run/flow-next/flow/flow.sock"),
            held_system_prompts: Default::default(),
            // The fixture's own title, rest, submission and render waits are
            // short, so a test that waits on one ends in seconds.
            step_waits: Live::holding(StepWaits {
                pane_title: Milliseconds(2_000),
                agent_rest: Milliseconds(1_000),
                prompt_submission: Milliseconds(2_000),
                pane_render: Milliseconds(1),
                ..StepWaits::seeded()
            }),
            ancestry_limit: Live::holding(meta_signal_flow::AncestorBound(
                crate::store::SEEDED_ANCESTRY_LIMIT,
            )),
            readiness_lines: Live::holding(meta_signal_flow::LineBound(
                crate::store::SEEDED_READINESS_LINES,
            )),
        }
    }
}

pub trait ReadsHerdrPanes {
    fn validate_registration(&self, node: &FlowNode) -> bool;
    /// Whether the Flow's recorded pane is still in Herdr. An unreadable
    /// Herdr is `Unknown`, never `Absent`.
    fn pane_presence(&self, node: &FlowNode) -> PanePresence;
    /// Whether the Flow's recorded pane still runs its recorded native
    /// session (`PaneOwnership`).
    fn pane_ownership(&self, node: &FlowNode) -> PaneOwnership;
    /// Whether a foreground process of the pane runs `resume <thread>`;
    /// None when Herdr's process information cannot be read.
    fn foreground_resumes(&self, route: &HerdrRoute, thread: &str) -> Option<bool> {
        self.foreground_threads(route)
            .map(|threads| threads.contains(thread))
    }
    /// Every thread a foreground process of the pane resumes, as Herdr
    /// lists the pane's foreground processes and the kernel their
    /// arguments; None when Herdr's process information cannot be read.
    fn foreground_threads(&self, route: &HerdrRoute) -> Option<BTreeSet<String>>;
    /// Foreground processes and their kernel-read command lines for the exact pane.
    fn foreground_processes(&self, route: &HerdrRoute) -> Option<Vec<ForegroundProcess>> {
        let _ = route;
        None
    }
    /// The label Herdr shows for a pane of this Herdr session.
    fn pane_label(&self, herdr_session_name: &str, herdr_pane_id: &str) -> Option<String> {
        let _ = (herdr_session_name, herdr_pane_id);
        None
    }
    fn refresh_route(&self, node: FlowNode) -> FlowNode;
    fn snapshot(&self, route: &HerdrRoute) -> Option<serde_json::Value>;
    /// The snapshot of one Herdr session.
    fn session_snapshot(&self, herdr_session_name: &str) -> Option<serde_json::Value>;
    /// Whether a pane of this Herdr session runs the flow's native session
    /// now; None when Herdr cannot be read. A pane whose agent reports the
    /// session runs it. A remote-resumed Codex TUI reports none: the pane
    /// Flow recorded for the flow, Herdr recognizing a Codex agent in it,
    /// runs the flow's opened thread unless it reports another session.
    fn holds_native_session(&self, herdr_session_name: &str, node: &FlowNode) -> Option<bool>;
    /// What this Herdr session shows in pane `herdr_pane_id` of an agent
    /// of `harness_kind`: its route, its terminal and agent name as Herdr
    /// reports them; that it shows no such agent there; or that it could
    /// not be read.
    fn pane_route(
        &self,
        herdr_session_name: &str,
        herdr_pane_id: &str,
        harness_kind: &HarnessKind,
    ) -> PaneRoute;
}

/// What a Herdr session shows in one pane of an agent of one harness.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PaneRoute {
    /// The agent is there, at this route.
    Shown(HerdrRoute),
    /// A readable snapshot shows no agent of the harness in the pane.
    NotShown,
    /// The session's snapshot could not be read.
    Unreadable,
}

pub(crate) trait ReadsNamedPane {
    /// Read only the named pane's route. ForceAssign takes the native
    /// session on the caller's word, not from any agent or process roster.
    fn named_pane_route(&self, pane: &signal_flow::SeatPane) -> PaneRoute;
}

impl ReadsNamedPane for HerdrCli {
    fn named_pane_route(&self, pane: &signal_flow::SeatPane) -> PaneRoute {
        let Some(snapshot) = self.session_snapshot(&pane.herdr_session_name.0) else {
            return PaneRoute::Unreadable;
        };
        snapshot.route_named_pane(pane)
    }
}

trait RoutesNamedPane {
    fn route_named_pane(&self, pane: &signal_flow::SeatPane) -> PaneRoute;
}

impl RoutesNamedPane for serde_json::Value {
    fn route_named_pane(&self, pane: &signal_flow::SeatPane) -> PaneRoute {
        let snapshot = self;
        let Some(panes) = snapshot
            .pointer("/result/snapshot/panes")
            .and_then(serde_json::Value::as_array)
        else {
            return PaneRoute::Unreadable;
        };
        let Some(row) = panes.iter().find(|row| {
            row.get("pane_id").and_then(serde_json::Value::as_str) == Some(&pane.herdr_pane_id.0)
        }) else {
            return PaneRoute::NotShown;
        };
        let Some(terminal) = row
            .get("terminal_id")
            .and_then(serde_json::Value::as_str)
            .filter(|terminal| !terminal.is_empty())
        else {
            return PaneRoute::Unreadable;
        };
        let name = snapshot
            .pointer("/result/snapshot/agents")
            .and_then(serde_json::Value::as_array)
            .into_iter()
            .flatten()
            .find(|agent| {
                agent.get("pane_id").and_then(serde_json::Value::as_str)
                    == Some(&pane.herdr_pane_id.0)
                    && agent.get("terminal_id").and_then(serde_json::Value::as_str)
                        == Some(terminal)
            })
            .and_then(|agent| agent.get("name").and_then(serde_json::Value::as_str))
            .unwrap_or_default();
        PaneRoute::Shown(HerdrRoute {
            herdr_session_name: pane.herdr_session_name.clone(),
            herdr_agent_name: signal_flow::HerdrAgentName(name.into()),
            herdr_pane_id: pane.herdr_pane_id.clone(),
            herdr_terminal_id: signal_flow::HerdrTerminalId(terminal.into()),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForegroundProcess {
    pub process_id: u32,
    pub arguments: Vec<String>,
}

impl ReadsHerdrPanes for HerdrCli {
    fn validate_registration(&self, node: &FlowNode) -> bool {
        let HerdrRouteSelection::Available(route) = &node.herdr_route_selection else {
            return false;
        };
        self.identity_is_claimed(node)
            && self
                .snapshot(route)
                .is_some_and(|snapshot| snapshot.has_binding(route, &node.harness_kind))
    }

    fn pane_presence(&self, node: &FlowNode) -> PanePresence {
        let HerdrRouteSelection::Available(route) = &node.herdr_route_selection else {
            return PanePresence::Absent;
        };
        let Some(snapshot) = self.snapshot(route) else {
            return PanePresence::Unknown;
        };
        let Some(agents) = snapshot
            .pointer("/result/snapshot/agents")
            .and_then(serde_json::Value::as_array)
        else {
            return PanePresence::Unknown;
        };
        if agents
            .iter()
            .any(|agent| agent.matches_binding(route, &node.harness_kind))
        {
            return PanePresence::Present;
        }
        if agents.iter().any(|agent| {
            agent.get("pane_id").and_then(serde_json::Value::as_str)
                == Some(route.herdr_pane_id.0.as_str())
        }) {
            return PanePresence::Unknown;
        }
        // Gone is judged only from a snapshot that lists its panes: one
        // without a pane list proves nothing of the pane.
        match snapshot.shows_pane(route) {
            Some(true) => PanePresence::Bare,
            Some(false) => PanePresence::Absent,
            None => PanePresence::Unknown,
        }
    }

    fn pane_ownership(&self, node: &FlowNode) -> PaneOwnership {
        let HerdrRouteSelection::Available(route) = &node.herdr_route_selection else {
            return PaneOwnership::Absent;
        };
        if node.session_id.0.is_empty() {
            return PaneOwnership::Unidentified;
        }
        let Some(snapshot) = self.snapshot(route) else {
            return PaneOwnership::Unknown;
        };
        let judged: Result<PaneOwnership, std::convert::Infallible> =
            snapshot.ownership_in(node, route, &mut |route| Ok(self.foreground_threads(route)));
        match judged {
            Ok(ownership) => ownership,
            Err(never) => match never {},
        }
    }

    fn foreground_threads(&self, route: &HerdrRoute) -> Option<BTreeSet<String>> {
        self.foreground_processes(route).map(|processes| {
            processes
                .into_iter()
                .flat_map(|process| {
                    process
                        .arguments
                        .windows(2)
                        .filter(|pair| pair[0] == "resume" && !pair[1].is_empty())
                        .map(|pair| pair[1].clone())
                        .collect::<Vec<_>>()
                })
                .collect()
        })
    }

    fn pane_label(&self, herdr_session_name: &str, herdr_pane_id: &str) -> Option<String> {
        HerdrCommand::in_session(
            &signal_flow::HerdrSessionName(herdr_session_name.to_owned()),
            HerdrSessionCommand::GetPane(signal_flow::HerdrPaneId(herdr_pane_id.to_owned())),
        )
        .emit(self)
        .json()
        .ok()?
        .pointer("/result/pane/label")
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned)
    }

    fn foreground_processes(&self, route: &HerdrRoute) -> Option<Vec<ForegroundProcess>> {
        HerdrCommand::in_session(
            &route.herdr_session_name,
            HerdrSessionCommand::ReadPaneProcesses(route.herdr_pane_id.clone()),
        )
        .emit(self)
        .json()
        .ok()?
        .foreground_processes_of(route)
    }

    fn refresh_route(&self, mut node: FlowNode) -> FlowNode {
        let had_persisted_route = matches!(
            node.herdr_route_selection,
            HerdrRouteSelection::Available(_)
        );
        if !had_persisted_route {
            return node;
        }
        match self.current_route(&node) {
            // The agent's current name is reported; the binding is the ids.
            Some(route) => node.herdr_route_selection = HerdrRouteSelection::Available(route),
            None => {
                node.herdr_route_selection = HerdrRouteSelection::Unavailable;
                if let EndpointSelection::Available(endpoint) = &mut node.endpoint_selection {
                    endpoint.route_readiness = RouteReadiness::Parked;
                }
            }
        }
        node
    }

    fn snapshot(&self, route: &HerdrRoute) -> Option<serde_json::Value> {
        self.session_snapshot(&route.herdr_session_name.0)
    }

    fn holds_native_session(&self, herdr_session_name: &str, node: &FlowNode) -> Option<bool> {
        let snapshot = self.session_snapshot(herdr_session_name)?;
        let agents = snapshot
            .pointer("/result/snapshot/agents")
            .and_then(serde_json::Value::as_array)?;
        // The pane Flow recorded for a Codex flow that opened its thread, in
        // this Herdr session.
        let recorded = match (&node.harness_kind, &node.herdr_route_selection) {
            (HarnessKind::Codex, HerdrRouteSelection::Available(route))
                if route.herdr_session_name.0 == herdr_session_name
                    && !node.session_id.0.is_empty() =>
            {
                Some(route)
            }
            _ => None,
        };
        Some(agents.iter().any(|agent| {
            match agent
                .pointer("/agent_session/value")
                .and_then(serde_json::Value::as_str)
            {
                Some(session) => session == node.session_id.0,
                None => {
                    recorded.is_some_and(|route| agent.matches_binding(route, &node.harness_kind))
                }
            }
        }))
    }

    fn pane_route(
        &self,
        herdr_session_name: &str,
        herdr_pane_id: &str,
        harness_kind: &HarnessKind,
    ) -> PaneRoute {
        let expected_harness = match harness_kind {
            HarnessKind::Codex => "codex",
            HarnessKind::Claude => "claude",
        };
        let Some(snapshot) = self.session_snapshot(herdr_session_name) else {
            return PaneRoute::Unreadable;
        };
        let Some(agents) = snapshot
            .pointer("/result/snapshot/agents")
            .and_then(serde_json::Value::as_array)
        else {
            return PaneRoute::Unreadable;
        };
        let Some(agent) = agents.iter().find(|agent| {
            agent.get("pane_id").and_then(serde_json::Value::as_str) == Some(herdr_pane_id)
                && agent.get("agent").and_then(serde_json::Value::as_str) == Some(expected_harness)
        }) else {
            return PaneRoute::NotShown;
        };
        let Some(herdr_terminal_id) = agent
            .get("terminal_id")
            .and_then(serde_json::Value::as_str)
            .filter(|terminal| !terminal.is_empty())
        else {
            return PaneRoute::NotShown;
        };
        PaneRoute::Shown(HerdrRoute {
            herdr_session_name: signal_flow::HerdrSessionName(herdr_session_name.to_owned()),
            herdr_agent_name: signal_flow::HerdrAgentName(
                agent
                    .get("name")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
            ),
            herdr_pane_id: signal_flow::HerdrPaneId(herdr_pane_id.to_owned()),
            herdr_terminal_id: signal_flow::HerdrTerminalId(herdr_terminal_id.to_owned()),
        })
    }

    fn session_snapshot(&self, herdr_session_name: &str) -> Option<serde_json::Value> {
        HerdrCommand::in_session(
            &signal_flow::HerdrSessionName(herdr_session_name.to_owned()),
            HerdrSessionCommand::Snapshot,
        )
        .emit(self)
        .json()
        .ok()
    }
}

impl crate::caller::KnowsHerdrServers for HerdrCli {
    /// `herdr session list --json` names each session with its socket.
    fn herdr_sessions(&self) -> Option<Vec<crate::caller::HerdrSession>> {
        let target = self.target.current();
        let listing = HerdrCommand::ListSessions.emit(self).json().ok()?;
        let mut sessions = listing.sessions_in_listing()?;
        match target.as_ref() {
            HerdrTarget::Named(launch) => {
                self.hold_sockets(&sessions);
                // Flow serves the configured session alone: Herdr's other
                // sessions hold no flow of ours.
                sessions.retain(|item| item.name == launch.session);
                (sessions.len() == 1).then_some(sessions)
            }
            HerdrTarget::Unconfigured => None,
            #[cfg(test)]
            HerdrTarget::Fixture => Some(sessions),
        }
    }

    fn ancestry_limit(&self) -> usize {
        usize::try_from(self.ancestry_limit.current().0).unwrap_or(usize::MAX)
    }
}

/// A Herdr `pane snapshot` reply, read for the agents it shows.
pub trait ReadsHerdrSnapshot {
    /// Whether the snapshot shows the bound agent able to take a prompt.
    fn has_route(&self, route: &HerdrRoute, harness_kind: &HarnessKind) -> bool;
    /// Whether the snapshot shows the bound agent at all.
    fn has_binding(&self, route: &HerdrRoute, harness_kind: &HarnessKind) -> bool;
    /// The name the bound agent carries now.
    fn live_agent_name(&self, route: &HerdrRoute, harness_kind: &HarnessKind) -> Option<String>;
}

impl ReadsHerdrSnapshot for serde_json::Value {
    fn has_route(&self, route: &HerdrRoute, harness_kind: &HarnessKind) -> bool {
        self.pointer("/result/snapshot/agents")
            .and_then(serde_json::Value::as_array)
            .is_some_and(|agents| {
                agents.iter().any(|agent| {
                    agent.matches_binding(route, harness_kind)
                        && matches!(
                            agent
                                .get("agent_status")
                                .and_then(serde_json::Value::as_str),
                            Some("idle" | "done" | "working")
                        )
                        && agent.permits_prompt()
                })
            })
    }

    fn has_binding(&self, route: &HerdrRoute, harness_kind: &HarnessKind) -> bool {
        self.pointer("/result/snapshot/agents")
            .and_then(serde_json::Value::as_array)
            .is_some_and(|agents| {
                agents
                    .iter()
                    .any(|agent| agent.matches_binding(route, harness_kind))
            })
    }

    fn live_agent_name(&self, route: &HerdrRoute, harness_kind: &HarnessKind) -> Option<String> {
        self.pointer("/result/snapshot/agents")
            .and_then(serde_json::Value::as_array)?
            .iter()
            .find(|agent| agent.matches_binding(route, harness_kind))?
            .get("name")
            .and_then(serde_json::Value::as_str)
            .filter(|name| !name.is_empty())
            .map(str::to_owned)
    }
}

/// One agent of a Herdr snapshot.
pub trait ReadsHerdrAgent {
    /// The binding is the pane id and terminal id Herdr assigned (the
    /// session is the snapshot's own) and the harness kind; the agent name
    /// is not part of it, since a running flow may rename its agent.
    fn matches_binding(&self, route: &HerdrRoute, harness_kind: &HarnessKind) -> bool;
    /// Herdr 0.8.2 reports a harness at rest after a turn as `done`, the
    /// same prompt-accepting state as `idle`, and omits `interactive_ready`
    /// for many live panes (every rested Codex pane observed, some Claude
    /// panes). The flag therefore gates a prompt only when Herdr reports it:
    /// absent permits, `true` permits, anything else refuses.
    fn permits_prompt(&self) -> bool;
}

impl ReadsHerdrAgent for serde_json::Value {
    fn matches_binding(&self, route: &HerdrRoute, harness_kind: &HarnessKind) -> bool {
        let expected_harness = match harness_kind {
            HarnessKind::Codex => "codex",
            HarnessKind::Claude => "claude",
        };
        self.get("pane_id").and_then(serde_json::Value::as_str)
            == Some(route.herdr_pane_id.0.as_str())
            && self.get("terminal_id").and_then(serde_json::Value::as_str)
                == Some(route.herdr_terminal_id.0.as_str())
            && self.get("agent").and_then(serde_json::Value::as_str) == Some(expected_harness)
    }

    fn permits_prompt(&self) -> bool {
        match self.get("interactive_ready") {
            None | Some(serde_json::Value::Null) => true,
            Some(reported) => reported.as_bool() == Some(true),
        }
    }
}

impl VerifiesFlowClaim for HerdrCli {
    fn identity_is_claimed(&self, node: &FlowNode) -> bool {
        if node.flow_id.0.is_empty()
            || !node
                .flow_id
                .0
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
        {
            return false;
        }
        let marker_path = self
            .flows_root
            .current()
            .join(format!(".{}.flow-id", node.flow_id.0));
        let Ok(metadata) = fs::symlink_metadata(&marker_path) else {
            return false;
        };
        if metadata.file_type().is_symlink() || !metadata.is_file() {
            return false;
        }
        let Ok(marker) = fs::read_to_string(&marker_path) else {
            return false;
        };
        FlowClaim::decode(&marker).is_some_and(|claim| {
            claim.alias == node.flow_id.0 && claim.harness_kind == node.harness_kind
        })
    }
}

/// Look up an already claimed alias from the full native session. Unlike
/// launch and Adopt, this does not run the claim helper or allocate an id.
pub(crate) trait FindsExistingClaim {
    fn existing_claim(
        &self,
        native_session: &str,
    ) -> std::io::Result<Option<(signal_flow::FlowId, HarnessKind)>>;
}

impl FindsExistingClaim for HerdrCli {
    fn existing_claim(
        &self,
        native_session: &str,
    ) -> std::io::Result<Option<(signal_flow::FlowId, HarnessKind)>> {
        use crate::herdr::launch::ClaimsNativeIdentity;
        use std::io::{Error, ErrorKind};
        let identity = Self::canonical_native_identity(native_session);
        if identity.len() != 32 || !identity.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                "not a full native session",
            ));
        }
        let mut found = None;
        for entry in fs::read_dir(self.flows_root.current().as_ref())? {
            let entry = entry?;
            let name = entry.file_name();
            let Some(alias) = name
                .to_str()
                .and_then(|name| name.strip_prefix('.'))
                .and_then(|name| name.strip_suffix(".flow-id"))
            else {
                continue;
            };
            if !entry.file_type()?.is_file() {
                continue;
            }
            let marker = fs::read_to_string(entry.path())?;
            let Some(claim) = FlowClaim::decode(&marker) else {
                continue;
            };
            if claim.identity != identity || claim.alias != alias {
                continue;
            }
            if found.is_some() {
                return Err(Error::new(
                    ErrorKind::InvalidData,
                    "native session has multiple aliases",
                ));
            }
            found = Some((signal_flow::FlowId(claim.alias), claim.harness_kind));
        }
        Ok(found)
    }
}

struct FlowClaim {
    harness_kind: HarnessKind,
    identity: String,
    alias: String,
}

trait DecodesFlowClaim {
    fn decode(marker: &str) -> Option<Self>
    where
        Self: Sized;
}

impl DecodesFlowClaim for FlowClaim {
    fn decode(marker: &str) -> Option<Self> {
        let mut lines = marker.lines();
        if lines.next()? != "version=1" {
            return None;
        }
        let harness_kind = match lines.next()? {
            "harness=codex" => HarnessKind::Codex,
            "harness=claude" => HarnessKind::Claude,
            _ => return None,
        };
        let identity = lines.next()?.strip_prefix("identity=")?.to_owned();
        let alias = lines.next()?.strip_prefix("alias=")?.to_owned();
        let optional_version = lines.next();
        let claude_version_is_valid =
            match optional_version {
                None | Some("uuid-version=uuid-v4") => identity.as_bytes().get(12) == Some(&b'4'),
                Some("uuid-version=uuid-v5") => identity.as_bytes().get(12) == Some(&b'5'),
                Some(_) => false,
            } && matches!(identity.as_bytes().get(16), Some(b'8' | b'9' | b'a' | b'b'));
        if lines.next().is_some()
            || identity.len() != 32
            || !identity
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
            || alias.is_empty()
            || !alias
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
            || !matches!(
                (&harness_kind, optional_version),
                (HarnessKind::Codex, None) | (HarnessKind::Claude, _)
            )
            || matches!(harness_kind, HarnessKind::Claude) && !claude_version_is_valid
        {
            return None;
        }
        Some(Self {
            harness_kind,
            identity,
            alias,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{
        ChoosesHarnessHook, HerdrCli, HookChoice, PaneRoute, RoutesNamedPane, VerifiesFlowClaim,
    };
    use crate::herdr::ConfiguresHerdrCli;
    use crate::herdr::ReadsHerdrPanes;
    use crate::herdr::ReadsHerdrSnapshot;
    use crate::herdr::pane::ReadsAgentStatus;
    use signal_flow::{
        EndpointSelection, FlowLifecycle, FlowNode, FlowOrigin, HarnessKind, HerdrRoute,
        HerdrRouteSelection, Origin,
    };
    use std::path::PathBuf;

    /// Whether the snapshot's one agent is at rest, as the writer reads it.
    fn idle(snapshot: &serde_json::Value) -> bool {
        matches!(
            snapshot
                .pointer("/result/snapshot/agents/0/agent_status")
                .and_then(serde_json::Value::as_str)
                .agent_state(),
            signal_flow::AgentState::Idle | signal_flow::AgentState::Done
        )
    }

    fn route() -> HerdrRoute {
        HerdrRoute {
            herdr_session_name: signal_flow::HerdrSessionName("messaging-build".into()),
            herdr_agent_name: signal_flow::HerdrAgentName("recipient".into()),
            herdr_pane_id: signal_flow::HerdrPaneId("w1:p2".into()),
            herdr_terminal_id: signal_flow::HerdrTerminalId("term-current".into()),
        }
    }

    #[test]
    fn a_named_pane_route_needs_no_agent_or_native_session_proof() {
        let expected = route();
        let pane = signal_flow::SeatPane {
            herdr_session_name: expected.herdr_session_name.clone(),
            herdr_pane_id: expected.herdr_pane_id.clone(),
        };
        let mut snapshot = serde_json::json!({"result":{"snapshot":{
            "panes":[{"pane_id":"w1:p2","terminal_id":"term-current"}],
            "agents":[{"pane_id":"w1:p2","terminal_id":"term-current",
                       "name":"recipient","agent":"other","session_id":"not-the-caller-session"}]
        }}});
        assert_eq!(
            snapshot.route_named_pane(&pane),
            PaneRoute::Shown(expected.clone())
        );
        snapshot["result"]["snapshot"]["agents"] = serde_json::Value::Null;
        assert_eq!(
            snapshot.route_named_pane(&pane),
            PaneRoute::Shown(HerdrRoute {
                herdr_agent_name: signal_flow::HerdrAgentName(String::new()),
                ..expected
            })
        );
        snapshot["result"]["snapshot"]["panes"][0]["terminal_id"] = serde_json::Value::Null;
        assert_eq!(snapshot.route_named_pane(&pane), PaneRoute::Unreadable);
        snapshot["result"]["snapshot"]["panes"] = serde_json::json!([]);
        assert_eq!(snapshot.route_named_pane(&pane), PaneRoute::NotShown);
        snapshot["result"]["snapshot"]["panes"] = serde_json::Value::Null;
        assert_eq!(snapshot.route_named_pane(&pane), PaneRoute::Unreadable);
    }

    #[test]
    fn current_idle_blank_agent_binding_is_available() {
        let snapshot = serde_json::json!({"result":{"snapshot":{"agents":[{
            "agent":"claude", "agent_status":"idle", "interactive_ready":true,
            "name":"recipient", "pane_id":"w1:p2", "terminal_id":"term-current"
        }]}}});
        assert!(snapshot.has_route(&route(), &HarnessKind::Claude));
    }

    #[test]
    fn working_interactive_agent_binding_remains_available_to_message() {
        let snapshot = serde_json::json!({"result":{"snapshot":{"agents":[{
            "agent":"claude", "agent_status":"working", "interactive_ready":true,
            "name":"recipient", "pane_id":"w1:p2", "terminal_id":"term-current"
        }]}}});
        assert!(snapshot.has_binding(&route(), &HarnessKind::Claude));
        assert!(snapshot.has_route(&route(), &HarnessKind::Claude));
    }

    #[test]
    fn replaced_waiting_or_noninteractive_agent_binding_is_unavailable() {
        for snapshot in [
            serde_json::json!({"result":{"snapshot":{"agents":[{
                "agent":"claude", "agent_status":"idle", "interactive_ready":true,
                "name":"recipient", "pane_id":"w1:p2", "terminal_id":"term-replaced"
            }]}}}),
            serde_json::json!({"result":{"snapshot":{"agents":[{
                "agent":"claude", "agent_status":"idle", "interactive_ready":false,
                "name":"recipient", "pane_id":"w1:p2", "terminal_id":"term-current"
            }]}}}),
            serde_json::json!({"result":{"snapshot":{"agents":[{
                "agent":"claude", "agent_status":"waiting", "interactive_ready":true,
                "name":"recipient", "pane_id":"w1:p2", "terminal_id":"term-current"
            }]}}}),
        ] {
            assert!(!snapshot.has_route(&route(), &HarnessKind::Claude));
        }
    }

    fn codex_route() -> HerdrRoute {
        HerdrRoute {
            herdr_session_name: signal_flow::HerdrSessionName("messaging-build".into()),
            herdr_agent_name: signal_flow::HerdrAgentName("field-sol-b7da5d".into()),
            herdr_pane_id: signal_flow::HerdrPaneId("wQ:pT".into()),
            herdr_terminal_id: signal_flow::HerdrTerminalId("term_65c41aac961f978".into()),
        }
    }

    /// The shape Herdr 0.8.2 `api snapshot` reported for a rested Codex
    /// pane on 2026-09-25: status `done`, no `interactive_ready` key.
    fn done_codex_snapshot(interactive_ready: Option<bool>) -> serde_json::Value {
        let mut agent = serde_json::json!({
            "agent":"codex", "agent_status":"done",
            "name":"field-sol-b7da5d", "pane_id":"wQ:pT", "workspace_id":"wQ",
            "tab_id":"wQ:tP", "terminal_id":"term_65c41aac961f978",
            "cwd":"/home/li/primary", "foreground_cwd":"/home/li/primary"
        });
        if let Some(ready) = interactive_ready {
            agent["interactive_ready"] = ready.into();
        }
        serde_json::json!({"result":{"snapshot":{"agents":[agent]}}})
    }

    #[test]
    fn done_codex_pane_without_readiness_flag_is_available() {
        let snapshot = done_codex_snapshot(None);
        assert!(snapshot.has_route(&codex_route(), &HarnessKind::Codex));
        assert!(idle(&snapshot));
    }

    #[test]
    fn done_codex_pane_with_reported_readiness_follows_the_flag() {
        assert!(done_codex_snapshot(Some(true)).has_route(&codex_route(), &HarnessKind::Codex));
        assert!(!done_codex_snapshot(Some(false)).has_route(&codex_route(), &HarnessKind::Codex));
    }

    #[test]
    fn missing_codex_agent_is_unavailable() {
        let snapshot = serde_json::json!({"result":{"snapshot":{"agents":[{
            "agent":"codex", "agent_status":"done",
            "name":"field-luna-e71dab", "pane_id":"wQ:pV", "terminal_id":"term_65c41cd7bd31479"
        }]}}});
        assert!(!snapshot.has_route(&codex_route(), &HarnessKind::Codex));
        let empty = serde_json::json!({"result":{"snapshot":{"agents":[]}}});
        assert!(!empty.has_route(&codex_route(), &HarnessKind::Codex));
    }

    #[test]
    fn working_pane_is_routable_but_not_idle() {
        let snapshot = serde_json::json!({"result":{"snapshot":{"agents":[{
            "agent":"codex", "agent_status":"working",
            "name":"field-sol-b7da5d", "pane_id":"wQ:pT", "terminal_id":"term_65c41aac961f978"
        }]}}});
        assert!(snapshot.has_route(&codex_route(), &HarnessKind::Codex));
        assert!(!idle(&snapshot));
    }

    #[test]
    fn claude_idle_ready_snapshot_is_unchanged() {
        let snapshot = serde_json::json!({"result":{"snapshot":{"agents":[{
            "agent":"claude", "agent_status":"idle", "interactive_ready":true,
            "name":"recipient", "pane_id":"w1:p2", "terminal_id":"term-current"
        }]}}});
        assert!(snapshot.has_route(&route(), &HarnessKind::Claude));
        assert!(idle(&snapshot));
    }

    #[test]
    fn registration_reads_a_lengthened_exact_claim_without_allocating_an_alias() {
        use super::FindsExistingClaim;
        use std::fs;

        let root = tempfile::tempdir().unwrap();
        let herdr = HerdrCli::at(root.path().join("not-executed"), root.path().to_owned());
        let native = "019ad2f1-7c3e-7000-8a1b-c2d3e4f5a6b7";
        let alias = "019ad2f";
        let marker = root.path().join(format!(".{alias}.flow-id"));
        assert_eq!(herdr.existing_claim(native).unwrap(), None);
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 0);
        fs::write(
            &marker,
            format!(
                "version=1\nharness=codex\nidentity={}\nalias={alias}\n",
                native.replace('-', "")
            ),
        )
        .unwrap();
        assert_eq!(
            herdr.existing_claim(native).unwrap(),
            Some((signal_flow::FlowId(alias.to_owned()), HarnessKind::Codex))
        );
        assert!(herdr.existing_claim("019ad2").is_err());
        let duplicate = "019ad2f1";
        fs::write(
            root.path().join(format!(".{duplicate}.flow-id")),
            format!(
                "version=1\nharness=codex\nidentity={}\nalias={duplicate}\n",
                native.replace('-', "")
            ),
        )
        .unwrap();
        assert!(herdr.existing_claim(native).is_err());
    }

    #[test]
    fn imported_native_session_uses_the_existing_harness_claim_marker() {
        let flows = tempfile::tempdir().expect("temporary flows root");
        let mut node = FlowNode {
            flow_id: flow_ethos::FlowId("1ac573".into()),
            session_id: signal_flow::SessionId("f52d95a1-857f-49ab-8c6f-3aa0a9db826b".into()),
            harness_kind: HarnessKind::Claude,
            endpoint_selection: EndpointSelection::Unavailable,
            herdr_route_selection: HerdrRouteSelection::Available(route()),
            origin: Origin::Flow(FlowOrigin {
                flow_id: flow_ethos::FlowId("1ac573".into()),
                session_id: signal_flow::SessionId("f52d95a1-857f-49ab-8c6f-3aa0a9db826b".into()),
            }),
            flow_lifecycle: FlowLifecycle::Active,
        };
        std::fs::write(
            flows.path().join(".1ac573.flow-id"),
            "version=1\nharness=claude\nidentity=1ac573e8952240aba04c317ab1790728\nalias=1ac573\nuuid-version=uuid-v4\n",
        )
        .expect("claim marker");
        let herdr = HerdrCli::at(PathBuf::from("herdr"), flows.path().into());
        assert!(herdr.identity_is_claimed(&node));
        node.flow_id = flow_ethos::FlowId("unknown".into());
        assert!(!herdr.identity_is_claimed(&node));
    }

    #[test]
    fn stale_persisted_route_parks_native_fallback_but_native_only_rows_are_unchanged() {
        let herdr = HerdrCli::at(
            PathBuf::from("missing-herdr-fixture"),
            PathBuf::from("/missing-flows-fixture"),
        );
        let mut node = FlowNode {
            flow_id: flow_ethos::FlowId("1ac573".into()),
            session_id: signal_flow::SessionId("f52d95a1-857f-49ab-8c6f-3aa0a9db826b".into()),
            harness_kind: HarnessKind::Claude,
            endpoint_selection: EndpointSelection::Available(signal_flow::Available_Data {
                endpoint_path: signal_flow::EndpointPath("/tmp/native-fallback.sock".into()),
                route_readiness: signal_flow::RouteReadiness::Ready,
            }),
            herdr_route_selection: HerdrRouteSelection::Available(route()),
            origin: Origin::Flow(FlowOrigin {
                flow_id: flow_ethos::FlowId("1ac573".into()),
                session_id: signal_flow::SessionId("f52d95a1-857f-49ab-8c6f-3aa0a9db826b".into()),
            }),
            flow_lifecycle: FlowLifecycle::Active,
        };
        let stale = herdr.refresh_route(node.clone());
        assert_eq!(
            stale.herdr_route_selection,
            HerdrRouteSelection::Unavailable
        );
        assert!(matches!(
            stale.endpoint_selection,
            EndpointSelection::Available(signal_flow::Available_Data {
                route_readiness: signal_flow::RouteReadiness::Parked,
                ..
            })
        ));

        node.herdr_route_selection = HerdrRouteSelection::Unavailable;
        assert!(matches!(
            herdr.refresh_route(node).endpoint_selection,
            EndpointSelection::Available(signal_flow::Available_Data {
                route_readiness: signal_flow::RouteReadiness::Ready,
                ..
            })
        ));
    }

    /// The hook a Claude flow is launched with is the stable path the
    /// deployment names, so it moves with the next deployment; with none,
    /// or a relative one, it is the flow-hook beside the Nexus.
    #[test]
    fn the_hook_command_is_the_stable_path_the_deployment_names() {
        let executable = Some(PathBuf::from(
            "/nix/store/abc-flow-configured/bin/flow-nexus-daemon",
        ));
        assert_eq!(
            HookChoice {
                stable: Some(PathBuf::from("/home/li/.local/bin/flow-hook")),
                executable: executable.clone(),
            }
            .harness_hook(),
            PathBuf::from("/home/li/.local/bin/flow-hook")
        );
        for stable in [None, Some(PathBuf::from("flow-hook"))] {
            assert_eq!(
                HookChoice {
                    stable,
                    executable: executable.clone(),
                }
                .harness_hook(),
                PathBuf::from("/nix/store/abc-flow-configured/bin/flow-hook")
            );
        }
    }
}

/// What one cancellable `pane close` came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PaneClose {
    Closed,
    Refused(String),
}

/// The read of the threads a pane's foreground processes resume: None when
/// Herdr's process information cannot be read; its error is the reader's
/// own (a cancellation, for the reap worker).
pub(crate) type ForegroundThreadsRead<'read, E> =
    dyn FnMut(&HerdrRoute) -> Result<Option<BTreeSet<String>>, E> + 'read;

/// Judges, from one Herdr snapshot, whether a Flow's recorded pane is
/// still that Flow's own (`PaneOwnership`). The one judgment every close
/// of a Flow's pane takes: `HerdrCli::pane_ownership` under the gate, and
/// the reap worker's cancellable read outside it.
pub(crate) trait JudgesPaneOwnership {
    /// Whether the snapshot lists the recorded pane and terminal among its
    /// panes; None when it carries no pane list.
    fn shows_pane(&self, route: &HerdrRoute) -> Option<bool>;
    /// The ownership of `node`'s pane at `route`, its native session
    /// recorded. `foreground` reads the threads the pane's foreground
    /// processes resume, only for a binding agent that reports no session
    /// (a Codex TUI resumed remotely reports none); its None is Herdr
    /// unread. Bare and Absent are judged from this same snapshot, and a
    /// snapshot without its agent roster or its pane list is Unknown.
    fn ownership_in<E>(
        &self,
        node: &FlowNode,
        route: &HerdrRoute,
        foreground: &mut ForegroundThreadsRead<'_, E>,
    ) -> Result<PaneOwnership, E>;
}

impl JudgesPaneOwnership for serde_json::Value {
    fn shows_pane(&self, route: &HerdrRoute) -> Option<bool> {
        self.pointer("/result/snapshot/panes")
            .and_then(serde_json::Value::as_array)
            .map(|panes| {
                panes.iter().any(|pane| {
                    pane.get("pane_id").and_then(serde_json::Value::as_str)
                        == Some(route.herdr_pane_id.0.as_str())
                        && pane.get("terminal_id").and_then(serde_json::Value::as_str)
                            == Some(route.herdr_terminal_id.0.as_str())
                })
            })
    }

    fn ownership_in<E>(
        &self,
        node: &FlowNode,
        route: &HerdrRoute,
        foreground: &mut ForegroundThreadsRead<'_, E>,
    ) -> Result<PaneOwnership, E> {
        let Some(agents) = self
            .pointer("/result/snapshot/agents")
            .and_then(serde_json::Value::as_array)
        else {
            return Ok(PaneOwnership::Unknown);
        };
        if let Some(agent) = agents
            .iter()
            .find(|agent| agent.matches_binding(route, &node.harness_kind))
        {
            if node.session_id.0.is_empty() {
                return Ok(PaneOwnership::Unidentified);
            }
            return Ok(
                match (
                    agent
                        .pointer("/agent_session/value")
                        .and_then(serde_json::Value::as_str),
                    &node.harness_kind,
                ) {
                    (Some(session), _) if session == node.session_id.0 => PaneOwnership::Owned,
                    (Some(_), _) => PaneOwnership::Foreign,
                    // A Codex TUI resumed remotely reports no session: its
                    // foreground `resume <thread>` is the proof.
                    (None, HarnessKind::Codex) => match foreground(route)? {
                        None => PaneOwnership::Unknown,
                        Some(threads) if threads.contains(&node.session_id.0) => {
                            PaneOwnership::Owned
                        }
                        Some(threads) if !threads.is_empty() => PaneOwnership::Foreign,
                        Some(_) => PaneOwnership::Unproven,
                    },
                    // A Claude agent that reports no session may be a new
                    // `claude` started in the shell after the Flow's own
                    // exited, before its hook reported.
                    (None, HarnessKind::Claude) => PaneOwnership::Unproven,
                },
            );
        }
        if agents.iter().any(|agent| {
            agent.get("pane_id").and_then(serde_json::Value::as_str)
                == Some(route.herdr_pane_id.0.as_str())
        }) {
            return Ok(PaneOwnership::Foreign);
        }
        Ok(match self.shows_pane(route) {
            None => PaneOwnership::Unknown,
            Some(true) => PaneOwnership::Bare,
            Some(false) => PaneOwnership::Absent,
        })
    }
}

/// Reads Herdr's `pane process-info` answer for one pane.
pub(crate) trait ReadsForegroundProcesses {
    /// The pane's foreground processes and their kernel-read command
    /// lines; None when the answer is not this pane's.
    fn foreground_processes_of(&self, route: &HerdrRoute) -> Option<Vec<ForegroundProcess>>;
    /// Every thread a foreground process of the pane resumes.
    fn foreground_threads_of(&self, route: &HerdrRoute) -> Option<BTreeSet<String>>;
}

impl ReadsForegroundProcesses for serde_json::Value {
    fn foreground_processes_of(&self, route: &HerdrRoute) -> Option<Vec<ForegroundProcess>> {
        let information = self.pointer("/result/process_info")?;
        if information
            .get("pane_id")
            .and_then(serde_json::Value::as_str)
            != Some(route.herdr_pane_id.0.as_str())
        {
            return None;
        }
        let foreground = information
            .get("foreground_processes")
            .and_then(serde_json::Value::as_array)?;
        foreground
            .iter()
            .map(|process| {
                let process_id = u32::try_from(process.get("pid")?.as_u64()?).ok()?;
                let cmdline = fs::read(format!("/proc/{process_id}/cmdline")).ok()?;
                let arguments = cmdline
                    .split(|byte| *byte == 0)
                    .filter(|argument| !argument.is_empty())
                    .map(|argument| String::from_utf8_lossy(argument).into_owned())
                    .collect();
                Some(ForegroundProcess {
                    process_id,
                    arguments,
                })
            })
            .collect()
    }

    fn foreground_threads_of(&self, route: &HerdrRoute) -> Option<BTreeSet<String>> {
        self.foreground_processes_of(route).map(|processes| {
            processes
                .into_iter()
                .flat_map(|process| {
                    process
                        .arguments
                        .windows(2)
                        .filter(|pair| pair[0] == "resume" && !pair[1].is_empty())
                        .map(|pair| pair[1].clone())
                        .collect::<Vec<_>>()
                })
                .collect()
        })
    }
}

/// Reads Herdr's session listing.
pub(crate) trait ReadsHerdrListing {
    fn sessions_in_listing(&self) -> Option<Vec<crate::caller::HerdrSession>>;
}

impl ReadsHerdrListing for serde_json::Value {
    fn sessions_in_listing(&self) -> Option<Vec<crate::caller::HerdrSession>> {
        self.get("sessions")?
            .as_array()?
            .iter()
            .map(|session| {
                Some(crate::caller::HerdrSession {
                    name: session.get("name")?.as_str()?.to_owned(),
                    socket: PathBuf::from(session.get("socket_path")?.as_str()?),
                })
            })
            .collect()
    }
}

/// The Herdr calls the reap worker makes, outside the dispatch gate, each
/// waited on together with the worker's cancellation. A cancelled call's
/// child is killed and reaped before the call answers.
pub(crate) trait ReadsHerdrUntilCancelled {
    /// The command emitted through `CancellableHerdr`: what it printed,
    /// Ok(None) when Herdr could not be run or answered a failure, and the
    /// cancellation's cause when it was cancelled.
    fn output_until(
        &self,
        command: &HerdrCommand,
        cancellation: &crate::observation_lifetime::ObservationCancellation,
    ) -> Result<Option<Vec<u8>>, crate::observation_lifetime::ObservationCancellationCause>;
    fn session_socket_until(
        &self,
        session: &str,
        cancellation: &crate::observation_lifetime::ObservationCancellation,
    ) -> Result<Option<PathBuf>, crate::observation_lifetime::ObservationCancellationCause>;
    /// `PaneOwnership` of the predecessor's recorded pane, from one
    /// cancellable snapshot judged by `ownership_in`; its foreground read,
    /// made only for a binding agent reporting no session, is a cancellable
    /// `pane process-info`. A route not recorded, or a Herdr unread, is
    /// Unknown.
    fn pane_ownership_until(
        &self,
        node: &FlowNode,
        cancellation: &crate::observation_lifetime::ObservationCancellation,
    ) -> Result<PaneOwnership, crate::observation_lifetime::ObservationCancellationCause>;
    /// The threads the pane's foreground processes resume, read through
    /// `output_until`; Ok(None) when Herdr's process information cannot be
    /// read.
    fn foreground_threads_until(
        &self,
        route: &HerdrRoute,
        cancellation: &crate::observation_lifetime::ObservationCancellation,
    ) -> Result<Option<BTreeSet<String>>, crate::observation_lifetime::ObservationCancellationCause>;
    /// The close the gated reap made in 0.54.6, run through `output_until`.
    fn close_pane_until(
        &self,
        route: &HerdrRoute,
        cancellation: &crate::observation_lifetime::ObservationCancellation,
    ) -> Result<PaneClose, crate::observation_lifetime::ObservationCancellationCause>;
}

#[cfg(test)]
trait ReadsFixtureSessionUntil {
    fn fixture_session_socket_until(
        &self,
        session: &str,
        cancellation: &crate::observation_lifetime::ObservationCancellation,
    ) -> Result<Option<PathBuf>, crate::observation_lifetime::ObservationCancellationCause>;
}

#[cfg(test)]
impl ReadsFixtureSessionUntil for HerdrCli {
    fn fixture_session_socket_until(
        &self,
        session: &str,
        cancellation: &crate::observation_lifetime::ObservationCancellation,
    ) -> Result<Option<PathBuf>, crate::observation_lifetime::ObservationCancellationCause> {
        let Some(output) = self.output_until(&HerdrCommand::ListSessions, cancellation)? else {
            return Ok(None);
        };
        Ok(serde_json::from_slice::<serde_json::Value>(&output)
            .ok()
            .and_then(|listing| listing.sessions_in_listing())
            .and_then(|sessions| {
                sessions
                    .into_iter()
                    .find(|listed| listed.name == session)
                    .map(|listed| listed.socket)
            }))
    }
}

impl ReadsHerdrUntilCancelled for HerdrCli {
    fn output_until(
        &self,
        command: &HerdrCommand,
        cancellation: &crate::observation_lifetime::ObservationCancellation,
    ) -> Result<Option<Vec<u8>>, crate::observation_lifetime::ObservationCancellationCause> {
        let reply = command.emit(&crate::emission::CancellableHerdr {
            herdr: self,
            cancellation,
        });
        reply
            .observed(cancellation)
            .map(|printed| printed.map(|printed| printed.as_bytes().to_vec()))
    }

    fn session_socket_until(
        &self,
        session: &str,
        cancellation: &crate::observation_lifetime::ObservationCancellation,
    ) -> Result<Option<PathBuf>, crate::observation_lifetime::ObservationCancellationCause> {
        use crate::observation_lifetime::CancelsObservation;
        if let Some(cause) = cancellation.cause() {
            return Err(cause);
        }
        #[cfg(test)]
        if matches!(self.target.current().as_ref(), HerdrTarget::Fixture) {
            return self.fixture_session_socket_until(session, cancellation);
        }
        let target = self.target.current();
        let HerdrTarget::Named(launch) = target.as_ref() else {
            return Ok(None);
        };
        if launch.session != session {
            return Ok(None);
        }
        if let Some(socket) = self.held_socket(session) {
            return Ok(Some(socket));
        }
        let Some(output) = self.output_until(&HerdrCommand::ListSessions, cancellation)? else {
            return Ok(None);
        };
        let Some(sessions) = serde_json::from_slice::<serde_json::Value>(&output)
            .ok()
            .and_then(|listing| listing.sessions_in_listing())
        else {
            return Ok(None);
        };
        self.hold_sockets(&sessions);
        Ok(self.held_socket(session))
    }

    fn pane_ownership_until(
        &self,
        node: &FlowNode,
        cancellation: &crate::observation_lifetime::ObservationCancellation,
    ) -> Result<PaneOwnership, crate::observation_lifetime::ObservationCancellationCause> {
        let HerdrRouteSelection::Available(route) = &node.herdr_route_selection else {
            return Ok(PaneOwnership::Unknown);
        };
        let Some(output) = self.output_until(
            &HerdrCommand::in_session(&route.herdr_session_name, HerdrSessionCommand::Snapshot),
            cancellation,
        )?
        else {
            return Ok(PaneOwnership::Unknown);
        };
        let Ok(snapshot) = serde_json::from_slice::<serde_json::Value>(&output) else {
            return Ok(PaneOwnership::Unknown);
        };
        if node.session_id.0.is_empty() {
            // No session is recorded to prove ownership by; a pane gone is
            // still told from one present.
            return Ok(
                match snapshot.ownership_in(node, route, &mut |_| Ok(None))? {
                    PaneOwnership::Absent => PaneOwnership::Absent,
                    PaneOwnership::Unknown => PaneOwnership::Unknown,
                    _ => PaneOwnership::Unidentified,
                },
            );
        }
        snapshot.ownership_in(node, route, &mut |route| {
            self.foreground_threads_until(route, cancellation)
        })
    }

    fn foreground_threads_until(
        &self,
        route: &HerdrRoute,
        cancellation: &crate::observation_lifetime::ObservationCancellation,
    ) -> Result<Option<BTreeSet<String>>, crate::observation_lifetime::ObservationCancellationCause>
    {
        let Some(output) = self.output_until(
            &HerdrCommand::in_session(
                &route.herdr_session_name,
                HerdrSessionCommand::ReadPaneProcesses(route.herdr_pane_id.clone()),
            ),
            cancellation,
        )?
        else {
            return Ok(None);
        };
        let Ok(processes) = serde_json::from_slice::<serde_json::Value>(&output) else {
            return Ok(None);
        };
        Ok(processes.foreground_threads_of(route))
    }

    fn close_pane_until(
        &self,
        route: &HerdrRoute,
        cancellation: &crate::observation_lifetime::ObservationCancellation,
    ) -> Result<PaneClose, crate::observation_lifetime::ObservationCancellationCause> {
        Ok(
            match self.output_until(
                &HerdrCommand::in_session(
                    &route.herdr_session_name,
                    HerdrSessionCommand::ClosePane(route.herdr_pane_id.clone()),
                ),
                cancellation,
            )? {
                Some(_) => PaneClose::Closed,
                None => PaneClose::Refused(format!(
                    "Herdr refused to close pane {} of {}",
                    route.herdr_pane_id.0, route.herdr_session_name.0
                )),
            },
        )
    }
}
