//! Dynamic readiness projection for daemon-owned Claude sessions.

use std::{
    fs,
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
};

use crate::harness_reset::{ExitProof, ProcFs, ProvesExit};
use serde_json::Value;
use signal_flow::{EndpointSelection, FlowNode, HarnessKind, RouteReadiness};

/// The Claude daemon's own records under Claude's home: one `state.json`
/// per job, and the roster of its workers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaudeDaemon {
    pub jobs: PathBuf,
    pub roster: PathBuf,
}

/// Reads whether a daemon-owned Claude session can take a prompt now.
pub trait ProjectsClaudeReadiness: Sized {
    /// The daemon records under this Claude home.
    fn under(claude_home: &Path) -> Self;

    /// The node with its endpoint's readiness read afresh; a node of
    /// another harness is returned as it is.
    fn refreshed(&self, node: FlowNode) -> FlowNode;

    /// The endpoint selection the daemon's records show for this node.
    fn readiness_of(&self, node: &FlowNode) -> EndpointSelection;
}

impl ProjectsClaudeReadiness for ClaudeDaemon {
    fn under(claude_home: &Path) -> Self {
        Self {
            jobs: claude_home.join("jobs"),
            roster: claude_home.join("daemon/roster.json"),
        }
    }

    fn refreshed(&self, mut node: FlowNode) -> FlowNode {
        if node.harness_kind != HarnessKind::Claude {
            return node;
        }
        node.endpoint_selection = self.readiness_of(&node);
        node
    }

    fn readiness_of(&self, node: &FlowNode) -> EndpointSelection {
        let EndpointSelection::Available(endpoint) = &node.endpoint_selection else {
            return EndpointSelection::Unavailable;
        };
        let short = node
            .session_id
            .0
            .split('-')
            .next()
            .unwrap_or(&node.session_id.0);
        let state = self.jobs.join(short).join("state.json").read_json();
        let roster = self.roster.read_json();
        let Some((state, worker)) =
            state.zip(roster.as_ref().and_then(|roster| roster.worker(short)))
        else {
            return endpoint.endpoint_path.clone().0.parked();
        };
        let session_matches = state.string_at("sessionId") == Some(node.session_id.0.as_str())
            && worker.string_at("sessionId") == Some(node.session_id.0.as_str());
        let daemon_owned = state.string_at("backend") == Some("daemon");
        let lifecycle = state
            .string_at("state")
            .unwrap_or_default()
            .to_ascii_lowercase();
        let lifecycle_ready = !matches!(lifecycle.as_str(), "done" | "concluded" | "killed");
        let status_ready = match state.string_at("status") {
            Some(status) => matches!(status.to_ascii_lowercase().as_str(), "idle" | "busy"),
            None => true,
        };
        let permission_ready = ["permissionState", "permission_status", "waitingFor"]
            .into_iter()
            .filter_map(|key| state.string_at(key))
            .all(|value| !value.letters_lowercased().contains("permission"));
        let rendezvous = worker.string_at("rendezvousSock").map(Path::new);
        let live_pid = worker
            .get("replPid")
            .or_else(|| worker.get("pid"))
            .and_then(Value::as_u64)
            .is_some_and(|pid| Path::new("/proc").join(pid.to_string()).exists());
        let endpoint_matches = rendezvous
            .and_then(|path| path.parent()?.parent())
            .map(|daemon| daemon.join("control.sock") == Path::new(&endpoint.endpoint_path.0))
            .unwrap_or(false);
        if session_matches
            && daemon_owned
            && lifecycle_ready
            && status_ready
            && permission_ready
            && live_pid
            && rendezvous.is_some_and(Path::exists)
            && endpoint_matches
            && Path::new(&endpoint.endpoint_path.0).exists()
        {
            EndpointSelection::Available(signal_flow::Available_Data {
                endpoint_path: endpoint.endpoint_path.clone(),
                route_readiness: RouteReadiness::Ready,
            })
        } else {
            endpoint.endpoint_path.clone().0.parked()
        }
    }
}

/// Claude's own record of each interactive session it runs:
/// `sessions/<pid>.json` under Claude's home, naming the process, its start
/// and its session. Where the harness assigns the session id, this is where
/// Flow learns it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaudeSessions {
    pub directory: PathBuf,
}

/// Reads the session a live Claude process runs.
pub trait ReadsClaudeSessions: Sized {
    /// The session records under this Claude home.
    fn under(claude_home: &Path) -> Self;

    /// The session process `process_id` runs, when Claude's record of it
    /// names that process at the start it runs with now; None otherwise.
    /// Every recorded process of this session was checked against its birth.
    /// Unreadable evidence cannot prove that a process is gone.
    fn session_is_live(&self, session_id: &str) -> Option<bool> {
        self.session_process(session_id).map(|pid| pid.is_some())
    }
    /// A process whose recorded session and birth were verified; None outside
    /// the inner option means the source could not give a complete answer.
    fn session_process(&self, session_id: &str) -> Option<Option<u32>>;
    fn session_of(&self, process_id: u32) -> Option<String>;
}

impl ReadsClaudeSessions for ClaudeSessions {
    fn under(claude_home: &Path) -> Self {
        Self {
            directory: claude_home.join("sessions"),
        }
    }

    fn session_process(&self, session_id: &str) -> Option<Option<u32>> {
        let mut live = None;
        for entry in fs::read_dir(&self.directory).ok()? {
            let path = entry.ok()?.path();
            if path.extension() != Some(std::ffi::OsStr::new("json")) {
                continue;
            }
            let record = path.read_json()?;
            if record.get("sessionId")?.as_str()? != session_id {
                continue;
            }
            let pid = u32::try_from(record.get("pid")?.as_u64()?).ok()?;
            let start = match record.get("procStart")? {
                Value::String(start) => start.clone(),
                Value::Number(start) => start.to_string(),
                _ => return None,
            };
            let Ok(started) = start.parse::<i64>() else {
                continue;
            };
            let process = flow_ethos::generated::library::Process {
                pid: flow_ethos::generated::library::Pid(i64::from(pid)),
                started: flow_ethos::generated::library::Started(started),
            };
            match process.exit_proof(&ProcFs) {
                ExitProof::Running => {
                    if live.replace(pid).is_some() {
                        return None; // Multiple live owners do not identify one seat.
                    }
                }
                ExitProof::Exited(_) => {}
                ExitProof::Unproven(_) => return None,
            }
        }
        Some(live)
    }

    fn session_of(&self, process_id: u32) -> Option<String> {
        let record = self
            .directory
            .join(format!("{process_id}.json"))
            .read_json()?;
        let recorded_start = match record.get("procStart")? {
            Value::String(start) => start.clone(),
            Value::Number(start) => start.to_string(),
            _ => return None,
        };
        let process = flow_ethos::generated::library::Process {
            pid: flow_ethos::generated::library::Pid(i64::from(process_id)),
            started: flow_ethos::generated::library::Started(recorded_start.parse::<i64>().ok()?),
        };
        let names_process =
            record.get("pid").and_then(Value::as_u64) == Some(u64::from(process_id));
        (names_process && matches!(process.exit_proof(&ProcFs), ExitProof::Running))
            .then(|| record.string_at("sessionId").map(str::to_owned))
            .flatten()
            .filter(|session| !session.is_empty())
    }
}

/// Where a Claude session's native transcript is.
pub trait LocatesClaudeTranscript {
    /// Under a Claude transcript root (`projects/`): the one transcript of
    /// this session, `<project>/<session>.jsonl`.
    fn session_transcript(&self, session_id: &str) -> Option<PathBuf>;
}

/// Reads main-turn readiness and answers from Claude's own transcript.
/// Background-agent rows are not main-thread activity.
pub trait ReadsClaudeTurns {
    /// True only when the last main user/assistant activity is an assistant
    /// row that ends its turn: any stop reason but `tool_use` (`end_turn`,
    /// `stop_sequence` as a synthetic API-error or login reply carries,
    /// `max_tokens`). A row with no stop reason is still streaming.
    fn main_turn_ended(&self, session_id: &str) -> bool;
    fn main_turn_activity(
        &self,
        session_id: &str,
    ) -> Option<crate::generated::memory::SeatActivity>;
    fn main_turn_unstarted(&self, session_id: &str) -> bool;
    /// The answer that ended the main turn the input row `native_prompt_id`
    /// opened: the text of that turn's last assistant row, when that row
    /// ends the turn (`end_turn`) and carries text. A tool result continues
    /// the turn; a later prompt closes it, its answer kept. None while the
    /// turn runs, and when the file is unreadable or ends in a partial row.
    fn assistant_answer_after(&self, session_id: &str, native_prompt_id: &str) -> Option<String>;
}

impl ReadsClaudeTurns for Path {
    fn main_turn_unstarted(&self, session_id: &str) -> bool {
        fs::read_to_string(self).ok().is_some_and(|text| {
            text.lines().all(|line| {
                serde_json::from_str::<Value>(line).ok().is_some_and(|row| {
                    row.get("sessionId").and_then(Value::as_str) != Some(session_id)
                        || row.get("isSidechain").and_then(Value::as_bool) == Some(true)
                        || !matches!(
                            row.get("type").and_then(Value::as_str),
                            Some("user" | "assistant")
                        )
                })
            })
        })
    }

    fn assistant_answer_after(&self, session_id: &str, native_prompt_id: &str) -> Option<String> {
        let text = fs::read_to_string(self).ok()?;
        if !text.ends_with('\n') {
            return None;
        }
        let mut turn: Option<Option<String>> = None;
        let mut closed = false;
        for line in text.lines() {
            let row = serde_json::from_str::<Value>(line).ok()?;
            if row.get("sessionId").and_then(Value::as_str) != Some(session_id)
                || row.get("isSidechain").and_then(Value::as_bool) == Some(true)
            {
                continue;
            }
            if row.get("uuid").and_then(Value::as_str) == Some(native_prompt_id) {
                turn = Some(None);
                closed = false;
                continue;
            }
            if closed {
                continue;
            }
            let Some(answer) = turn.as_mut() else {
                continue;
            };
            match row.get("type").and_then(Value::as_str) {
                Some("user") if row.get("isMeta").and_then(Value::as_bool) == Some(true) => {}
                Some("user") if row.carries_tool_result() => *answer = None,
                Some("user") => closed = true,
                Some("assistant") => {
                    let content = row
                        .pointer("/message/content")
                        .and_then(Value::as_array)
                        .map(|parts| {
                            parts
                                .iter()
                                .filter_map(|part| {
                                    (part.get("type").and_then(Value::as_str) == Some("text"))
                                        .then(|| part.get("text").and_then(Value::as_str))
                                        .flatten()
                                })
                                .collect::<Vec<_>>()
                                .join("\n")
                        })
                        .filter(|content| !content.is_empty());
                    *answer = content.filter(|_| {
                        row.pointer("/message/stop_reason").and_then(Value::as_str)
                            == Some("end_turn")
                    });
                }
                _ => {}
            }
        }
        turn.flatten()
    }

    fn main_turn_ended(&self, session_id: &str) -> bool {
        self.main_turn_activity(session_id) == Some(crate::generated::memory::SeatActivity::Resting)
    }

    fn main_turn_activity(
        &self,
        session_id: &str,
    ) -> Option<crate::generated::memory::SeatActivity> {
        // The last main user or assistant row decides, so the transcript is
        // read from its end, as its context is: a long session's whole file
        // is not parsed again at every row it gains.
        let mut file = fs::File::open(self).ok()?;
        let length = file.metadata().ok()?.len();
        let start = length.saturating_sub(CONTEXT_TAIL_BYTES);
        let mut tail = Vec::new();
        file.seek(SeekFrom::Start(start)).ok()?;
        file.read_to_end(&mut tail).ok()?;
        if !tail.ends_with(b"\n") {
            return None; // An incomplete JSONL record is not a turn boundary.
        }
        match String::from_utf8_lossy(&tail).last_turn_activity(session_id) {
            Some(activity) => Some(activity),
            None if start > 0 => {
                let whole = fs::read(self).ok()?;
                if !whole.ends_with(b"\n") {
                    return None;
                }
                String::from_utf8_lossy(&whole).last_turn_activity(session_id)
            }
            None => None,
        }
    }
}

/// Transcript lines, read from the last for the main turn's activity.
trait ReadsTurnLines {
    /// The activity the last main user or assistant row of `session_id`
    /// shows. A line that is not a whole record (the first of a tail cut
    /// mid-row, or one broken row) says nothing of the turn and is passed
    /// over; it does not make the rows after it unreadable.
    fn last_turn_activity(
        &self,
        session_id: &str,
    ) -> Option<crate::generated::memory::SeatActivity>;
}

impl ReadsTurnLines for str {
    fn last_turn_activity(
        &self,
        session_id: &str,
    ) -> Option<crate::generated::memory::SeatActivity> {
        use crate::generated::memory::SeatActivity::{Resting, Working};
        self.lines().rev().find_map(|line| {
            let row = serde_json::from_str::<Value>(line).ok()?;
            if row.get("sessionId").and_then(Value::as_str) != Some(session_id)
                || row.get("isSidechain").and_then(Value::as_bool) == Some(true)
            {
                return None;
            }
            match row.get("type").and_then(Value::as_str) {
                Some("user") => Some(Working),
                Some("assistant") => Some(
                    if row
                        .pointer("/message/stop_reason")
                        .and_then(Value::as_str)
                        .is_some_and(|reason| reason != "tool_use")
                    {
                        Resting
                    } else {
                        Working
                    },
                ),
                _ => None,
            }
        })
    }
}

impl LocatesClaudeTranscript for Path {
    fn session_transcript(&self, session_id: &str) -> Option<PathBuf> {
        if session_id.is_empty() || session_id.contains('/') {
            return None;
        }
        let name = format!("{session_id}.jsonl");
        let mut found = fs::read_dir(self)
            .ok()?
            .filter_map(Result::ok)
            .map(|project| project.path().join(&name))
            .filter(|path| path.is_file());
        let transcript = found.next()?;
        found.next().is_none().then_some(transcript)
    }
}

/// A Claude session's native transcript, read for the size of the context
/// its last turn carried: the last main-thread usage entry's input tokens,
/// cache reads and cache writes together. Read once, when the flow's hook
/// reports `Stopped`; nothing watches the file.
pub trait MeasuresClaudeContext {
    /// In a transcript: the tokens of the context its last turn carried.
    fn context_tokens(&self) -> Option<i64>;
}

/// How much of a transcript's end is read first for its last usage entry.
const CONTEXT_TAIL_BYTES: u64 = 4 * 1024 * 1024;

impl MeasuresClaudeContext for Path {
    fn context_tokens(&self) -> Option<i64> {
        let mut file = fs::File::open(self).ok()?;
        let length = file.metadata().ok()?.len();
        let start = length.saturating_sub(CONTEXT_TAIL_BYTES);
        let mut tail = Vec::new();
        file.seek(SeekFrom::Start(start)).ok()?;
        file.read_to_end(&mut tail).ok()?;
        match String::from_utf8_lossy(&tail).last_context_tokens() {
            Some(tokens) => Some(tokens),
            None if start > 0 => {
                String::from_utf8_lossy(&fs::read(self).ok()?).last_context_tokens()
            }
            None => None,
        }
    }
}

/// Transcript lines, read from the last for a main-thread usage entry.
trait ReadsUsageLines {
    fn last_context_tokens(&self) -> Option<i64>;
}

impl ReadsUsageLines for str {
    fn last_context_tokens(&self) -> Option<i64> {
        self.lines().rev().find_map(|line| {
            let entry: Value = serde_json::from_str(line).ok()?;
            if entry.get("isSidechain").and_then(Value::as_bool) == Some(true) {
                return None;
            }
            if entry.get("type").and_then(Value::as_str) != Some("assistant") {
                return None;
            }
            let usage = entry.get("message")?.get("usage")?;
            let input = usage.get("input_tokens")?.as_i64()?;
            let cache_read = match usage.get("cache_read_input_tokens") {
                None => 0,
                Some(value) => value.as_i64()?,
            };
            let cache_creation = match usage.get("cache_creation_input_tokens") {
                None => 0,
                Some(value) => value.as_i64()?,
            };
            if input < 0 || cache_read < 0 || cache_creation < 0 {
                return None;
            }
            input.checked_add(cache_read)?.checked_add(cache_creation)
        })
    }
}

/// A transcript row read for what it carries.
trait ReadsTranscriptRow {
    /// A user row that hands a tool's result back: it continues its turn.
    fn carries_tool_result(&self) -> bool;
}

impl ReadsTranscriptRow for Value {
    fn carries_tool_result(&self) -> bool {
        self.pointer("/message/content")
            .and_then(Value::as_array)
            .is_some_and(|parts| {
                parts
                    .iter()
                    .any(|part| part.get("type").and_then(Value::as_str) == Some("tool_result"))
            })
    }
}

/// An endpoint path offered but not ready for a prompt.
trait ParksEndpoint {
    fn parked(self) -> EndpointSelection;
}

impl ParksEndpoint for String {
    fn parked(self) -> EndpointSelection {
        EndpointSelection::Available(signal_flow::Available_Data {
            endpoint_path: signal_flow::EndpointPath(self),
            route_readiness: RouteReadiness::Parked,
        })
    }
}

/// A file holding one JSON document.
trait ReadsJsonFile {
    fn read_json(&self) -> Option<Value>;
}

impl ReadsJsonFile for Path {
    fn read_json(&self) -> Option<Value> {
        serde_json::from_slice(&fs::read(self).ok()?).ok()
    }
}

/// The daemon's JSON records, read by field.
trait ReadsDaemonRecord {
    fn string_at(&self, key: &str) -> Option<&str>;
    /// The roster's worker for a session's short form.
    fn worker(&self, short: &str) -> Option<&Value>;
}

impl ReadsDaemonRecord for Value {
    fn string_at(&self, key: &str) -> Option<&str> {
        self.get(key)?.as_str()
    }

    fn worker(&self, short: &str) -> Option<&Value> {
        self.get("workers")?.get(short)
    }
}

/// A state value compared by its letters alone.
trait NormalizesState {
    fn letters_lowercased(&self) -> String;
}

impl NormalizesState for str {
    fn letters_lowercased(&self) -> String {
        self.chars()
            .filter(char::is_ascii_alphabetic)
            .collect::<String>()
            .to_ascii_lowercase()
    }
}

#[cfg(test)]
mod tests {
    use super::{
        ClaudeDaemon, LocatesClaudeTranscript, MeasuresClaudeContext, ProjectsClaudeReadiness,
        ReadsClaudeTurns,
    };
    use signal_flow::{
        Available_Data, EndpointSelection, FlowLifecycle, FlowNode, FlowOrigin, HarnessKind,
        Origin, RouteReadiness,
    };
    use std::{fs, io::Write};
    use tempfile::tempdir;

    fn row(value: serde_json::Value) -> String {
        format!("{value}\n")
    }

    #[test]
    fn a_main_end_turn_is_ready_while_sidechain_work_continues() {
        let directory = tempdir().unwrap();
        let transcript = directory.path().join("turn.jsonl");
        fs::write(
            &transcript,
            [
                row(serde_json::json!({"type":"user","sessionId":"s","uuid":"u",
                    "message":{"content":"work"}})),
                row(serde_json::json!({"type":"assistant","sessionId":"s","uuid":"a",
                    "message":{"stop_reason":"end_turn","content":[{"type":"text","text":"done"}]}})),
                row(serde_json::json!({"type":"assistant","sessionId":"s","uuid":"side",
                    "isSidechain":true,"message":{"stop_reason":"tool_use"}})),
            ]
            .concat(),
        )
        .unwrap();
        assert!(transcript.main_turn_ended("s"));

        fs::OpenOptions::new()
            .append(true)
            .open(&transcript)
            .unwrap()
            .write_all(
                row(
                    serde_json::json!({"type":"user","sessionId":"s","uuid":"next",
                    "message":{"content":"active"}}),
                )
                .as_bytes(),
            )
            .unwrap();
        assert!(!transcript.main_turn_ended("s"));
    }

    /// A synthetic reply (an API error, an expired login) ends its turn
    /// with `stop_sequence`, and a reply cut at its token limit with
    /// `max_tokens`: the seat rests. A `tool_use` row is mid-turn.
    #[test]
    fn any_stop_reason_but_tool_use_ends_the_main_turn() {
        let directory = tempdir().unwrap();
        for (reason, ended) in [
            ("stop_sequence", true),
            ("max_tokens", true),
            ("end_turn", true),
            ("tool_use", false),
        ] {
            let transcript = directory.path().join(format!("{reason}.jsonl"));
            fs::write(
                &transcript,
                [
                    row(serde_json::json!({"type":"user","sessionId":"s","uuid":"u",
                        "message":{"content":"work"}})),
                    row(
                        serde_json::json!({"type":"assistant","sessionId":"s","uuid":"a",
                        "isApiErrorMessage":reason == "stop_sequence",
                        "message":{"stop_reason":reason,
                            "content":[{"type":"text","text":"Login expired"}]}}),
                    ),
                ]
                .concat(),
            )
            .unwrap();
            assert_eq!(transcript.main_turn_ended("s"), ended, "{reason}");
        }
        let streaming = directory.path().join("streaming.jsonl");
        fs::write(
            &streaming,
            row(
                serde_json::json!({"type":"assistant","sessionId":"s","uuid":"a",
                "message":{"stop_reason":null}}),
            ),
        )
        .unwrap();
        assert!(!streaming.main_turn_ended("s"));
    }

    #[test]
    fn permission_wait_parks_an_otherwise_live_daemon_session() {
        let directory = tempdir().unwrap();
        let jobs = directory.path().join("jobs");
        let daemon = directory.path().join("daemon");
        let short = "da1e3f9d";
        fs::create_dir_all(jobs.join(short)).unwrap();
        fs::create_dir_all(daemon.join("rv")).unwrap();
        fs::write(daemon.join("control.sock"), "fixture").unwrap();
        fs::write(daemon.join("rv").join(format!("{short}.sock")), "fixture").unwrap();
        fs::write(
            jobs.join(short).join("state.json"),
            r#"{"sessionId":"da1e3f9d-full","backend":"daemon","state":"blocked","waitingFor":"permission prompt"}"#,
        ).unwrap();
        fs::write(
            daemon.join("roster.json"),
            format!(r#"{{"workers":{{"{short}":{{"sessionId":"da1e3f9d-full","rendezvousSock":"{}","replPid":{}}}}}}}"#, daemon.join("rv").join(format!("{short}.sock")).display(), std::process::id()),
        ).unwrap();
        let node = FlowNode {
            flow_id: flow_ethos::FlowId("da1e3f".into()),
            session_id: signal_flow::SessionId("da1e3f9d-full".into()),
            harness_kind: HarnessKind::Claude,
            endpoint_selection: EndpointSelection::Available(Available_Data {
                endpoint_path: signal_flow::EndpointPath(
                    daemon.join("control.sock").display().to_string(),
                ),
                route_readiness: RouteReadiness::Ready,
            }),
            herdr_route_selection: signal_flow::HerdrRouteSelection::Unavailable,
            origin: Origin::Flow(FlowOrigin {
                flow_id: flow_ethos::FlowId("da1e3f".into()),
                session_id: signal_flow::SessionId("da1e3f9d-full".into()),
            }),
            flow_lifecycle: FlowLifecycle::Active,
        };
        assert!(matches!(
            ClaudeDaemon {
                jobs: jobs.clone(),
                roster: daemon.join("roster.json"),
            }
            .readiness_of(&node),
            EndpointSelection::Available(Available_Data {
                route_readiness: RouteReadiness::Parked,
                ..
            })
        ));
    }

    #[test]
    fn persisted_context_ignores_incomplete_invalid_and_sidechain_usage() {
        use super::ReadsUsageLines;
        let last = r#"{"type":"assistant","message":{"usage":{"input_tokens":12,"cache_read_input_tokens":30,"cache_creation_input_tokens":8}}}"#;
        assert_eq!(last.last_context_tokens(), Some(50));
        for pending in [
            r#"{"type":"assistant","message":{"usage":{"input_tokens":90"#,
            r#"{"type":"assistant","message":{"usage":{"input_tokens":"unknown"}}}"#,
            r#"{"type":"assistant","message":{"usage":{"input_tokens":-1}}}"#,
            r#"{"type":"assistant","message":{"usage":{"input_tokens":9223372036854775807,"cache_read_input_tokens":1}}}"#,
            r#"{"type":"assistant","isSidechain":true,"message":{"usage":{"input_tokens":90}}}"#,
            r#"{"type":"user","message":{"usage":{"input_tokens":90}}}"#,
        ] {
            assert_eq!(pending.last_context_tokens(), None);
            assert_eq!(format!("{last}\n{pending}").last_context_tokens(), Some(50));
        }
        let completed = r#"{"type":"assistant","message":{"usage":{"input_tokens":90}}}"#;
        assert_eq!(
            format!("{last}\n{completed}").last_context_tokens(),
            Some(90)
        );
    }

    /// A session's transcript is found under its project, by its session
    /// id alone.
    #[test]
    fn a_session_transcript_is_found_under_its_project() {
        let directory = tempdir().unwrap();
        let project = directory.path().join("-home-li-primary");
        fs::create_dir_all(&project).unwrap();
        let transcript = project.join("da1e3f9d-full.jsonl");
        fs::write(&transcript, "{\"type\":\"user\"}\n").unwrap();
        assert_eq!(
            directory.path().session_transcript("da1e3f9d-full"),
            Some(transcript)
        );
        assert_eq!(directory.path().session_transcript("absent"), None);
        assert_eq!(directory.path().session_transcript("../escape"), None);
    }

    /// The context is the last main-thread turn's input, cache reads and
    /// cache writes; a subagent's turn and a line without usage are passed
    /// over.
    #[test]
    fn the_context_size_is_the_last_main_thread_usage_of_the_session_transcript() {
        let directory = tempdir().unwrap();
        let transcript = directory.path().join("da1e3f9d-full.jsonl");
        fs::write(
            &transcript,
            concat!(
                r#"{"type":"assistant","message":{"usage":{"input_tokens":5,"cache_read_input_tokens":1000,"cache_creation_input_tokens":20,"output_tokens":9}}}"#,
                "\n",
                r#"{"type":"assistant","message":{"usage":{"input_tokens":2,"cache_read_input_tokens":150385,"cache_creation_input_tokens":575,"output_tokens":116}}}"#,
                "\n",
                r#"{"type":"assistant","isSidechain":true,"message":{"usage":{"input_tokens":1,"cache_read_input_tokens":7,"cache_creation_input_tokens":0}}}"#,
                "\n",
                r#"{"type":"user","message":{"content":"thanks"}}"#,
                "\n",
            ),
        )
        .unwrap();
        assert_eq!(transcript.context_tokens(), Some(2 + 150_385 + 575));
        let empty = directory.path().join("empty.jsonl");
        fs::write(&empty, "{\"type\":\"user\"}\n").unwrap();
        assert_eq!(empty.context_tokens(), None);
    }
}

#[cfg(test)]
mod simplified_answer_tests {
    use super::ReadsClaudeTurns;
    #[test]
    fn answer_is_witnessed_only_after_exact_native_input() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("session.jsonl");
        let user = |id| {
            serde_json::json!({"type":"user", "sessionId":"session", "uuid":id,
            "message":{"content":"question"}})
            .to_string()
        };
        let answer = |side| {
            serde_json::json!({"type":"assistant", "sessionId":"session", "isSidechain":side,
            "message":{"stop_reason":"end_turn", "content":[{"type":"text","text":"answer"}]}})
            .to_string()
        };
        let answered = Some("answer".to_owned());
        std::fs::write(&path, format!("{}\n{}\n", user("prompt-1"), answer(false))).unwrap();
        assert_eq!(path.assistant_answer_after("session", "prompt-1"), answered);
        assert_eq!(path.assistant_answer_after("session", "wrong"), None);
        // A later prompt closes the turn and keeps its answer; the later
        // prompt's own turn has none yet.
        std::fs::write(
            &path,
            format!(
                "{}\n{}\n{}\n",
                user("prompt-1"),
                answer(false),
                user("prompt-2")
            ),
        )
        .unwrap();
        assert_eq!(path.assistant_answer_after("session", "prompt-2"), None);
        assert_eq!(path.assistant_answer_after("session", "prompt-1"), answered);
        std::fs::write(&path, format!("{}\n{}\n", user("prompt-2"), answer(true))).unwrap();
        assert_eq!(path.assistant_answer_after("session", "prompt-2"), None);
        std::fs::write(&path, format!("{}\n{{partial", user("prompt-2"))).unwrap();
        assert_eq!(path.assistant_answer_after("session", "prompt-2"), None);
        std::fs::remove_file(&path).unwrap();
        assert_eq!(path.assistant_answer_after("session", "prompt-2"), None);
    }
    /// A turn that used a tool is answered by its last row: the tool's
    /// result, a user row, continues the turn rather than closing it.
    #[test]
    fn an_answer_after_a_tool_result_ends_the_same_turn() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("session.jsonl");
        let rows = [
            serde_json::json!({"type":"user", "sessionId":"session", "uuid":"prompt-1",
                "message":{"content":"question"}}),
            serde_json::json!({"type":"assistant", "sessionId":"session", "uuid":"a1",
                "message":{"stop_reason":"tool_use", "content":[{"type":"text","text":"looking"},
                    {"type":"tool_use","id":"t1","name":"Read","input":{}}]}}),
            serde_json::json!({"type":"user", "sessionId":"session", "uuid":"r1",
                "message":{"content":[{"type":"tool_result","tool_use_id":"t1","content":"x"}]}}),
        ];
        let text = |rows: &[serde_json::Value]| {
            rows.iter()
                .map(|row| format!("{row}\n"))
                .collect::<String>()
        };
        std::fs::write(&path, text(&rows)).unwrap();
        assert_eq!(
            path.assistant_answer_after("session", "prompt-1"),
            None,
            "a turn waiting on its tool has no answer"
        );
        let mut ended = rows.to_vec();
        ended.push(
            serde_json::json!({"type":"assistant", "sessionId":"session", "uuid":"a2",
            "message":{"stop_reason":"end_turn", "content":[{"type":"text","text":"answer"}]}}),
        );
        std::fs::write(&path, text(&ended)).unwrap();
        assert_eq!(
            path.assistant_answer_after("session", "prompt-1"),
            Some("answer".to_owned())
        );
    }
    #[test]
    fn a_new_transcript_is_unstarted_until_its_first_input() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("session.jsonl");
        std::fs::write(&path, "").unwrap();
        assert!(path.main_turn_unstarted("session"));
        std::fs::write(
            &path,
            serde_json::json!({"type":"user", "sessionId":"session", "uuid":"prompt-1",
            "message":{"content":"question"}})
            .to_string()
                + "\n",
        )
        .unwrap();
        assert!(!path.main_turn_unstarted("session"));
    }
}

#[cfg(test)]
mod process_witness_tests {
    use super::{ClaudeSessions, ReadsClaudeSessions};
    use crate::event_wait::{AwaitsDescriptors, OpensExitDescriptor};
    use std::{
        fs,
        os::fd::AsFd,
        process::{Command, Stdio},
        time::{Duration, Instant},
    };
    #[test]
    fn a_zombie_session_process_is_not_live() {
        let root = tempfile::tempdir().unwrap();
        let registry = ClaudeSessions::under(root.path());
        fs::create_dir(&registry.directory).unwrap();
        let mut agent = Command::new("cat")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let pid = agent.id();
        let stat_path = format!("/proc/{pid}/stat");
        let stat = fs::read_to_string(&stat_path).unwrap();
        let birth = stat
            .rsplit_once(") ")
            .unwrap()
            .1
            .split_whitespace()
            .nth(19)
            .unwrap()
            .to_owned();
        fs::write(
            registry.directory.join(format!("{pid}.json")),
            serde_json::json!({"pid":pid,"sessionId":"synthetic","procStart":birth}).to_string(),
        )
        .unwrap();
        assert_eq!(registry.session_process("synthetic"), Some(Some(pid)));
        assert_eq!(registry.session_of(pid).as_deref(), Some("synthetic"));
        // The child exits and is not reaped: a zombie, state Z.
        drop(agent.stdin.take());
        let deadline = Instant::now() + Duration::from_secs(10);
        while !fs::read_to_string(&stat_path).is_ok_and(|stat| stat.contains(") Z")) {
            assert!(Instant::now() < deadline, "child never exited");
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(registry.session_process("synthetic"), Some(None));
        assert_eq!(registry.session_of(pid), None);
        agent.wait().unwrap();
    }

    #[test]
    fn native_exit_is_visible_while_the_shell_transport_remains_open() {
        let root = tempfile::tempdir().unwrap();
        let registry = ClaudeSessions::under(root.path());
        fs::create_dir(&registry.directory).unwrap();
        let (pane, _peer) = std::os::unix::net::UnixStream::pair().unwrap();
        // The child's lifetime is bounded by the parent's stdin pipe even if an assertion fails.
        let mut agent = Command::new("cat")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let pid = agent.id();
        let stat = fs::read_to_string(format!("/proc/{pid}/stat")).unwrap();
        let birth = stat
            .rsplit_once(") ")
            .unwrap()
            .1
            .split_whitespace()
            .nth(19)
            .unwrap();
        let record = registry.directory.join(format!("{pid}.json"));
        let set = |birth: &str| {
            fs::write(
                &record,
                serde_json::json!({"pid":pid,"sessionId":"synthetic","procStart":birth})
                    .to_string(),
            )
            .unwrap()
        };
        set("different birth");
        assert_eq!(registry.session_process("synthetic"), Some(None));
        set(birth);
        assert_eq!(registry.session_process("synthetic"), Some(Some(pid)));
        let native = pid.exit_descriptor().unwrap();
        assert_eq!(registry.session_of(pid).as_deref(), Some("synthetic"));
        drop(agent.stdin.take());
        assert_eq!(
            [native.as_fd(), pane.as_fd()]
                .ready(Some(Instant::now() + Duration::from_secs(3)))
                .unwrap(),
            [true, false]
        );
        agent.wait().unwrap();
        assert_eq!(registry.session_process("synthetic"), Some(None));
        fs::write(&record, "unreadable record").unwrap();
        assert_eq!(registry.session_process("synthetic"), None);
    }
}
