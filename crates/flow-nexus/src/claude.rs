//! Dynamic readiness projection for daemon-owned Claude sessions.

use std::{
    fs,
    io::{Read, Seek, SeekFrom},
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
};

use flow_native::ReadsClaudePaste;
use serde_json::Value;
use signal_flow::{EndpointSelection, FlowNode, HarnessKind, RouteReadiness};

/// A person's configured byte budget for one Claude transcript-history read.
/// Zero is a configured fail-closed value; it permits no native file read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClaudeHistoryReadLimitBytes(pub u64);

fn configured_claude_history_read_limit(
    limit: Option<ClaudeHistoryReadLimitBytes>,
) -> Option<usize> {
    let limit = usize::try_from(limit?.0).ok()?;
    (limit > 0).then_some(limit)
}

/// Reads only the configured number of bytes from the end of a transcript.
/// If the tail begins inside a row, that partial first row is discarded.
fn read_claude_history_tail(
    path: &Path,
    limit: Option<ClaudeHistoryReadLimitBytes>,
) -> Option<(Vec<u8>, bool)> {
    let limit = configured_claude_history_read_limit(limit)?;
    let mut file = fs::File::open(path).ok()?;
    let before = file.metadata().ok()?;
    let start = before.len().saturating_sub(u64::try_from(limit).ok()?);
    let length = before.len().checked_sub(start)?;
    let mut tail = Vec::new();
    file.seek(SeekFrom::Start(start)).ok()?;
    // Read at most the snapshotted tail length, never the whole file.
    (&mut file).take(length).read_to_end(&mut tail).ok()?;
    let after = file.metadata().ok()?;
    if before.dev() != after.dev()
        || before.ino() != after.ino()
        || before.len() != after.len()
        || u64::try_from(tail.len()).ok()? != length
    {
        return None;
    }
    Some((tail, start > 0))
}

/// Reads a complete append-only history range from an exact byte boundary.
/// If its size exceeds the configured budget or changes while being read,
/// it returns no evidence.
fn read_claude_history_after(
    path: &Path,
    cursor: &ClaudeTranscriptCursor,
    limit: Option<ClaudeHistoryReadLimitBytes>,
) -> Option<Vec<u8>> {
    let limit = configured_claude_history_read_limit(limit)?;
    let mut file = fs::File::open(path).ok()?;
    let before = file.metadata().ok()?;
    if (!(cursor.device == 0 && cursor.inode == 0 && cursor.offset == 0)
        && (before.dev() != cursor.device || before.ino() != cursor.inode))
    {
        return None;
    }
    let length = before.len().checked_sub(cursor.offset)?;
    if length > u64::try_from(limit).ok()? {
        return None;
    }
    let mut tail = Vec::new();
    file.seek(SeekFrom::Start(cursor.offset)).ok()?;
    (&mut file)
        .take(u64::try_from(limit).ok()?)
        .read_to_end(&mut tail)
        .ok()?;
    let after = file.metadata().ok()?;
    if before.dev() != after.dev()
        || before.ino() != after.ino()
        || before.len() != after.len()
        || tail.len() > limit
        || u64::try_from(tail.len()).ok()? != length
    {
        return None;
    }
    Some(tail)
}

/// Reads complete UTF-8 JSONL rows from a bounded transcript tail.
pub(crate) fn read_complete_claude_history_tail(
    path: &Path,
    limit: Option<ClaudeHistoryReadLimitBytes>,
) -> Option<String> {
    let (mut tail, truncated) = read_claude_history_tail(path, limit)?;
    if truncated {
        let first_complete_row = tail.iter().position(|byte| *byte == b'\n')? + 1;
        tail.drain(..first_complete_row);
    }
    if !tail.is_empty() && !tail.ends_with(b"\n") {
        return None;
    }
    String::from_utf8(tail).ok()
}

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
    fn session_of(&self, process_id: u32) -> Option<String>;
}

impl ReadsClaudeSessions for ClaudeSessions {
    fn under(claude_home: &Path) -> Self {
        Self {
            directory: claude_home.join("sessions"),
        }
    }

    fn session_of(&self, process_id: u32) -> Option<String> {
        let record = self
            .directory
            .join(format!("{process_id}.json"))
            .read_json()?;
        let stat = fs::read_to_string(format!("/proc/{process_id}/stat")).ok()?;
        let (_, fields) = stat.rsplit_once(") ")?;
        let started = fields.split_whitespace().nth(19)?;
        let recorded_start = match record.get("procStart")? {
            Value::String(start) => start.clone(),
            Value::Number(start) => start.to_string(),
            _ => return None,
        };
        let names_process =
            record.get("pid").and_then(Value::as_u64) == Some(u64::from(process_id));
        (names_process && recorded_start == started)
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

/// A stable position in one exact Claude transcript file.  It is recorded
/// before native input: replacement or truncation makes later correlation
/// uncertain rather than allowing a resend.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaudeTranscriptCursor {
    pub device: u64,
    pub inode: u64,
    pub offset: u64,
}

/// The native row which proves that Claude took one queued input: a main
/// user row whose text it is, or the `queued_command` attachment by which
/// Claude Code folded it into a running turn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaudeQueuedReceipt {
    pub turn_id: String,
    pub row: String,
}

/// What the transcript after a cursor shows of one queued input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClaudeQueuedHistory {
    /// Exactly one main row took the text.
    Received(ClaudeQueuedReceipt),
    /// Claude Code holds the text in its input queue (an `enqueue` row) and
    /// no row has taken it yet.
    Pending,
    /// The whole tail after the cursor was read and nothing names the text.
    Unseen,
    /// More than one main row took the text.
    Ambiguous,
    /// The file is missing or unreadable, or its tail ends in a partial row.
    Unreadable,
    /// The file at the path is another file, or shorter than the cursor.
    Replaced,
}

/// Reads main-turn readiness and exact queued-input receipts from Claude's
/// own transcript.  Background-agent rows are not main-thread activity.
pub trait ReadsClaudeTurns {
    /// True only when the last main user/assistant activity is an assistant
    /// row that ends its turn: any stop reason but `tool_use` (`end_turn`,
    /// `stop_sequence` as a synthetic API-error or login reply carries,
    /// `max_tokens`). A row with no stop reason is still streaming.
    fn main_turn_ended(&self, session_id: &str) -> bool;
    fn main_turn_unstarted(&self, session_id: &str) -> bool;
    /// The answer that ended the main turn the input row `native_prompt_id`
    /// opened: the text of that turn's last assistant row, when that row
    /// ends the turn (`end_turn`) and carries text. A tool result continues
    /// the turn; a later prompt closes it, its answer kept. None while the
    /// turn runs, when the file is unreadable or ends in a partial row, or
    /// when the bounded history tail cannot prove the answer.
    fn assistant_answer_after(
        &self,
        session_id: &str,
        native_prompt_id: &str,
        limit: Option<ClaudeHistoryReadLimitBytes>,
    ) -> Option<String>;
    /// The exact file and byte boundary before native submission.
    fn claude_cursor(&self) -> Option<ClaudeTranscriptCursor>;
    /// What the transcript after `cursor` shows of `text` in `session_id`'s
    /// main thread. Only `Received` is a receipt; every other answer keeps
    /// the attempt from being taken as accepted or as absent. An unconfigured
    /// or exceeded byte budget is `Unreadable`.
    fn queued_history_after(
        &self,
        session_id: &str,
        cursor: &ClaudeTranscriptCursor,
        text: &str,
        limit: Option<ClaudeHistoryReadLimitBytes>,
    ) -> ClaudeQueuedHistory;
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

    fn assistant_answer_after(
        &self,
        session_id: &str,
        native_prompt_id: &str,
        limit: Option<ClaudeHistoryReadLimitBytes>,
    ) -> Option<String> {
        let text = read_complete_claude_history_tail(self, limit)?;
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
        fs::read_to_string(self).ok().is_some_and(|transcript| {
            transcript.lines().fold(None, |state, line| {
                let Ok(row) = serde_json::from_str::<Value>(line) else {
                    return state;
                };
                if row.get("sessionId").and_then(Value::as_str) != Some(session_id)
                    || row.get("isSidechain").and_then(Value::as_bool) == Some(true)
                {
                    return state;
                }
                match row.get("type").and_then(Value::as_str) {
                    Some("user") => Some(false),
                    Some("assistant") => Some(
                        row.pointer("/message/stop_reason")
                            .and_then(Value::as_str)
                            .is_some_and(|reason| reason != "tool_use"),
                    ),
                    _ => state,
                }
            }) == Some(true)
        })
    }

    fn claude_cursor(&self) -> Option<ClaudeTranscriptCursor> {
        let metadata = fs::metadata(self).ok()?;
        Some(ClaudeTranscriptCursor {
            device: metadata.dev(),
            inode: metadata.ino(),
            offset: metadata.len(),
        })
    }

    fn queued_history_after(
        &self,
        session_id: &str,
        cursor: &ClaudeTranscriptCursor,
        text: &str,
        limit: Option<ClaudeHistoryReadLimitBytes>,
    ) -> ClaudeQueuedHistory {
        let Ok(mut file) = fs::File::open(self) else {
            return ClaudeQueuedHistory::Unreadable;
        };
        let Ok(metadata) = file.metadata() else {
            return ClaudeQueuedHistory::Unreadable;
        };
        if (!(cursor.device == 0 && cursor.inode == 0 && cursor.offset == 0)
            && (metadata.dev() != cursor.device || metadata.ino() != cursor.inode))
            || metadata.len() < cursor.offset
        {
            return ClaudeQueuedHistory::Replaced;
        }
        drop(file);
        let Some(bytes) = read_claude_history_after(self, cursor, limit) else {
            return ClaudeQueuedHistory::Unreadable;
        };
        let Ok(tail) = String::from_utf8(bytes) else {
            return ClaudeQueuedHistory::Unreadable;
        };
        // A partial native row cannot prove absence or acceptance.
        if !tail.is_empty() && !tail.ends_with('\n') {
            return ClaudeQueuedHistory::Unreadable;
        }
        let mut receipts = Vec::new();
        let mut enqueued = false;
        for line in tail.lines() {
            let Ok(row) = serde_json::from_str::<Value>(line) else {
                return ClaudeQueuedHistory::Unreadable;
            };
            if row.get("sessionId").and_then(Value::as_str) != Some(session_id)
                || row.get("isSidechain").and_then(Value::as_bool) == Some(true)
            {
                continue;
            }
            let taken = match row.get("type").and_then(Value::as_str) {
                Some("user") if row.get("isMeta").and_then(Value::as_bool) != Some(true) => {
                    row.pointer("/message/content").and_then(Value::as_str)
                }
                Some("attachment")
                    if row.pointer("/attachment/type").and_then(Value::as_str)
                        == Some("queued_command") =>
                {
                    row.pointer("/attachment/prompt").and_then(Value::as_str)
                }
                Some("queue-operation")
                    if row.get("operation").and_then(Value::as_str) == Some("enqueue")
                        && row
                            .get("content")
                            .and_then(Value::as_str)
                            .is_some_and(|content| content.submitted_claude_text() == text) =>
                {
                    enqueued = true;
                    None
                }
                _ => None,
            };
            if taken.is_some_and(|taken| taken.submitted_claude_text() == text)
                && let Some(turn_id) = row.get("uuid").and_then(Value::as_str)
            {
                receipts.push(ClaudeQueuedReceipt {
                    turn_id: turn_id.to_owned(),
                    row: line.to_owned(),
                });
            }
        }
        match receipts.len() {
            0 if enqueued => ClaudeQueuedHistory::Pending,
            0 => ClaudeQueuedHistory::Unseen,
            1 => ClaudeQueuedHistory::Received(receipts.remove(0)),
            _ => ClaudeQueuedHistory::Ambiguous,
        }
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
    fn context_tokens(&self, limit: Option<ClaudeHistoryReadLimitBytes>) -> Option<i64>;
}

impl MeasuresClaudeContext for Path {
    fn context_tokens(&self, limit: Option<ClaudeHistoryReadLimitBytes>) -> Option<i64> {
        read_complete_claude_history_tail(self, limit)?.last_context_tokens()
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
        ClaudeDaemon, ClaudeHistoryReadLimitBytes, ClaudeQueuedHistory, LocatesClaudeTranscript,
        MeasuresClaudeContext, ProjectsClaudeReadiness, ReadsClaudeTurns,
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

    fn history_limit() -> Option<ClaudeHistoryReadLimitBytes> {
        Some(ClaudeHistoryReadLimitBytes(1_048_576))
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
    fn a_receipt_is_one_exact_main_user_row_after_the_cursor() {
        let directory = tempdir().unwrap();
        let transcript = directory.path().join("receipt.jsonl");
        fs::write(&transcript, "").unwrap();
        let cursor = transcript.claude_cursor().unwrap();
        let text = "same «verbatim» {words}\nsecond line";
        let pasted =
            format!("\n\n<pasted_content id=\"04ee\">\n{text}\n</pasted_content id=\"04ee\">\n");
        let mut append = fs::OpenOptions::new()
            .append(true)
            .open(&transcript)
            .unwrap();
        append
            .write_all(
                [
                    row(serde_json::json!({"type":"user","sessionId":"s","uuid":"foreign",
                        "isSidechain":true,"message":{"content":pasted}})),
                    row(serde_json::json!({"type":"user","sessionId":"other","uuid":"other",
                        "message":{"content":text}})),
                    row(serde_json::json!({"type":"user","sessionId":"s","uuid":"accepted",
                        "message":{"content":format!("\n\n<pasted_content id=\"04ee\">\n{text}\n</pasted_content id=\"04ee\">\n")}})),
                ]
                .concat()
                .as_bytes(),
            )
            .unwrap();
        let ClaudeQueuedHistory::Received(receipt) =
            transcript.queued_history_after("s", &cursor, text, history_limit())
        else {
            panic!("one exact main row took the text")
        };
        assert_eq!(receipt.turn_id, "accepted");

        append
            .write_all(
                row(
                    serde_json::json!({"type":"user","sessionId":"s","uuid":"duplicate",
                    "message":{"content":text}}),
                )
                .as_bytes(),
            )
            .unwrap();
        assert_eq!(
            transcript.queued_history_after("s", &cursor, text, history_limit()),
            ClaudeQueuedHistory::Ambiguous
        );
    }

    /// Input typed while a main turn runs goes through Claude Code's queue:
    /// an `enqueue` row holds it until a `queued_command` attachment folds
    /// it into the running turn (Claude Code 2.1.294 transcripts). A task
    /// notification that took the turn first is not the queued request.
    #[test]
    fn queued_input_is_pending_until_a_queued_command_takes_it() {
        let directory = tempdir().unwrap();
        let transcript = directory.path().join("queued.jsonl");
        fs::write(&transcript, "").unwrap();
        let cursor = transcript.claude_cursor().unwrap();
        let text = "{ Sender.{ Psyche core Opus } Order.do }";
        let queued = format!("<pasted_content id=\"00df\">\n{text}\n</pasted_content id=\"00df\">");
        let mut append = fs::OpenOptions::new()
            .append(true)
            .open(&transcript)
            .unwrap();
        append
            .write_all(
                [
                    row(
                        serde_json::json!({"type":"user","sessionId":"s","uuid":"notice",
                        "origin":{"kind":"task-notification"},
                        "message":{"content":"<task-notification>done</task-notification>"}}),
                    ),
                    row(
                        serde_json::json!({"type":"queue-operation","operation":"enqueue",
                        "sessionId":"s","content":queued}),
                    ),
                ]
                .concat()
                .as_bytes(),
            )
            .unwrap();
        assert_eq!(
            transcript.queued_history_after("s", &cursor, text, history_limit()),
            ClaudeQueuedHistory::Pending
        );
        append
            .write_all(
                [
                    row(
                        serde_json::json!({"type":"queue-operation","operation":"remove",
                        "sessionId":"s","content":queued}),
                    ),
                    row(
                        serde_json::json!({"type":"attachment","sessionId":"s","uuid":"folded",
                        "attachment":{"type":"queued_command","prompt":queued}}),
                    ),
                ]
                .concat()
                .as_bytes(),
            )
            .unwrap();
        let ClaudeQueuedHistory::Received(receipt) =
            transcript.queued_history_after("s", &cursor, text, history_limit())
        else {
            panic!("the queued_command attachment is the receipt")
        };
        assert_eq!(receipt.turn_id, "folded");
    }

    #[test]
    fn an_unseen_text_a_partial_tail_and_a_replaced_file_are_told_apart() {
        let directory = tempdir().unwrap();
        let transcript = directory.path().join("tail.jsonl");
        fs::write(&transcript, "").unwrap();
        let cursor = transcript.claude_cursor().unwrap();
        fs::write(
            &transcript,
            row(serde_json::json!({"type":"user","sessionId":"s","uuid":"u",
                "message":{"content":"something else"}})),
        )
        .unwrap();
        assert_eq!(
            transcript.queued_history_after("s", &cursor, "mine", history_limit()),
            ClaudeQueuedHistory::Unseen
        );
        fs::OpenOptions::new()
            .append(true)
            .open(&transcript)
            .unwrap()
            .write_all(b"{\"type\":\"user\"")
            .unwrap();
        assert_eq!(
            transcript.queued_history_after("s", &cursor, "mine", history_limit()),
            ClaudeQueuedHistory::Unreadable
        );
        let replacement = directory.path().join("replacement.jsonl");
        fs::write(&replacement, "").unwrap();
        fs::rename(&replacement, &transcript).unwrap();
        assert_eq!(
            transcript.queued_history_after("s", &cursor, "mine", history_limit()),
            ClaudeQueuedHistory::Replaced
        );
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
        assert_eq!(
            transcript.context_tokens(history_limit()),
            Some(2 + 150_385 + 575)
        );
        let empty = directory.path().join("empty.jsonl");
        fs::write(&empty, "{\"type\":\"user\"}\n").unwrap();
        assert_eq!(empty.context_tokens(history_limit()), None);
    }
}

#[cfg(test)]
mod simplified_answer_tests {
    use super::{
        ClaudeHistoryReadLimitBytes, ClaudeQueuedHistory, ClaudeTranscriptCursor, ReadsClaudeTurns,
    };
    fn history_limit() -> Option<ClaudeHistoryReadLimitBytes> {
        Some(ClaudeHistoryReadLimitBytes(1_048_576))
    }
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
        assert_eq!(
            path.assistant_answer_after("session", "prompt-1", history_limit()),
            answered
        );
        assert_eq!(
            path.assistant_answer_after("session", "wrong", history_limit()),
            None
        );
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
        assert_eq!(
            path.assistant_answer_after("session", "prompt-2", history_limit()),
            None
        );
        assert_eq!(
            path.assistant_answer_after("session", "prompt-1", history_limit()),
            answered
        );
        std::fs::write(&path, format!("{}\n{}\n", user("prompt-2"), answer(true))).unwrap();
        assert_eq!(
            path.assistant_answer_after("session", "prompt-2", history_limit()),
            None
        );
        std::fs::write(&path, format!("{}\n{{partial", user("prompt-2"))).unwrap();
        assert_eq!(
            path.assistant_answer_after("session", "prompt-2", history_limit()),
            None
        );
        std::fs::remove_file(&path).unwrap();
        assert_eq!(
            path.assistant_answer_after("session", "prompt-2", history_limit()),
            None
        );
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
            path.assistant_answer_after("session", "prompt-1", history_limit()),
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
            path.assistant_answer_after("session", "prompt-1", history_limit()),
            Some("answer".to_owned())
        );
    }
    #[test]
    fn first_input_can_be_witnessed_from_a_new_transcript() {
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
        assert!(matches!(
            path.queued_history_after(
                "session",
                &ClaudeTranscriptCursor {
                    device: 0,
                    inode: 0,
                    offset: 0
                },
                "question",
                history_limit(),
            ),
            ClaudeQueuedHistory::Received(_)
        ));
    }
}

#[cfg(test)]
mod bounded_history_reader_tests {
    use super::{
        ClaudeHistoryReadLimitBytes, ClaudeQueuedHistory, ClaudeTranscriptCursor,
        MeasuresClaudeContext, ReadsClaudeTurns,
    };
    use std::{fs, io::Write};

    fn cursor() -> ClaudeTranscriptCursor {
        ClaudeTranscriptCursor {
            device: 0,
            inode: 0,
            offset: 0,
        }
    }

    #[test]
    fn unconfigured_and_zero_budgets_prove_nothing() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("history.jsonl");
        fs::write(
            &path,
            concat!(
                "{\"type\":\"user\",\"sessionId\":\"s\",\"uuid\":\"p\",\"message\":{\"content\":\"q\"}}\n",
                "{\"type\":\"assistant\",\"sessionId\":\"s\",\"message\":{\"stop_reason\":\"end_turn\",\"content\":[{\"type\":\"text\",\"text\":\"answer\"}]}}\n"
            ),
        )
        .unwrap();
        for limit in [None, Some(ClaudeHistoryReadLimitBytes(0))] {
            assert_eq!(
                path.queued_history_after("s", &cursor(), "q", limit),
                ClaudeQueuedHistory::Unreadable
            );
            assert_eq!(path.assistant_answer_after("s", "p", limit), None);
            assert_eq!(path.context_tokens(limit), None);
        }
    }

    #[test]
    fn queued_history_accepts_the_exact_budget_and_refuses_one_byte_less() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("history.jsonl");
        let row = "{\"type\":\"user\",\"sessionId\":\"s\",\"uuid\":\"p\",\"message\":{\"content\":\"q\"}}\n";
        fs::write(&path, row).unwrap();
        assert!(matches!(
            path.queued_history_after(
                "s",
                &cursor(),
                "q",
                Some(ClaudeHistoryReadLimitBytes(row.len() as u64)),
            ),
            ClaudeQueuedHistory::Received(_)
        ));
        assert_eq!(
            path.queued_history_after(
                "s",
                &cursor(),
                "q",
                Some(ClaudeHistoryReadLimitBytes((row.len() - 1) as u64)),
            ),
            ClaudeQueuedHistory::Unreadable
        );
    }

    #[test]
    fn answer_lookup_does_not_fall_back_when_its_prompt_is_before_the_tail() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("history.jsonl");
        let prompt = "{\"type\":\"user\",\"sessionId\":\"s\",\"uuid\":\"p\",\"message\":{\"content\":\"q\"}}\n";
        let answer = "{\"type\":\"assistant\",\"sessionId\":\"s\",\"message\":{\"stop_reason\":\"end_turn\",\"content\":[{\"type\":\"text\",\"text\":\"answer\"}]}}\n";
        fs::write(&path, format!("{prompt}{answer}")).unwrap();
        assert_eq!(
            path.assistant_answer_after(
                "s",
                "p",
                Some(ClaudeHistoryReadLimitBytes(answer.len() as u64)),
            ),
            None
        );
    }

    #[test]
    fn context_usage_reads_a_bounded_tail_without_a_whole_file_fallback() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("history.jsonl");
        let usage = "{\"type\":\"assistant\",\"message\":{\"usage\":{\"input_tokens\":3}}}\n";
        let mut file = fs::File::create(&path).unwrap();
        file.write_all(usage.as_bytes()).unwrap();
        file.write_all(format!("{{\"noise\":\"{}\"}}\n", "x".repeat(512)).as_bytes())
            .unwrap();
        assert_eq!(
            path.context_tokens(Some(ClaudeHistoryReadLimitBytes(64))),
            None,
            "the older usage is outside the configured tail"
        );
    }
}
