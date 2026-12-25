//! What a harness tells its hook, as what it is to the Nexus. The names here
//! are the harness's own.

use serde_json::Value;
use signal_flow::{Event, Report_Data, SessionId, Tokens, Verbatim};

use crate::generated::Told;

pub trait Telling {
    /// What the Nexus is told: nothing of a turn that goes on, with a prompt
    /// the harness took meanwhile.
    fn report(&self, told: &Told) -> Option<Report_Data>;
}

impl Telling for Value {
    fn report(&self, told: &Told) -> Option<Report_Data> {
        let event = match told {
            Told::Prompted(beginnings) => {
                let prompt = self["prompt"].as_str().unwrap_or_default();
                let sent = beginnings.iter().any(|beginning| {
                    let mut lines = prompt.lines();
                    lines.any(|line| line.starts_with(&beginning.0))
                });
                Event::Prompted((!sent).then(|| Verbatim(prompt.to_owned())))
            }
            Told::Rested => {
                let transcript = self["transcript_path"]
                    .as_str()
                    .and_then(|path| std::fs::read_to_string(path).ok())
                    .unwrap_or_default();
                let mut lines = transcript.lines().rev();
                let queue = lines
                    .clone()
                    .find(|line| line.contains(r#""queue-operation""#));
                if queue.is_some_and(|line| line.contains(r#""enqueue""#)) {
                    return None;
                }
                let size = Tokens(lines.find_map(Sizing::usage).unwrap_or_default());
                match self["background_tasks"].as_array() {
                    Some(running) if !running.is_empty() => Event::Waiting(size),
                    _ => Event::Rested(size),
                }
            }
            Told::Ended => Event::Ended,
            Told::Left => Event::Left,
        };
        Some(Report_Data {
            session_id: SessionId(self["session_id"].as_str()?.to_owned()),
            event,
        })
    }
}

/// A line of a transcript.
trait Sizing {
    /// How large the flow is, where the line tells it.
    fn usage(self) -> Option<i64>;
}

impl Sizing for &str {
    fn usage(self) -> Option<i64> {
        let line: Value = serde_json::from_str(self).ok()?;
        let codex = &line["payload"]["info"]["last_token_usage"]["total_tokens"];
        if let Some(total) = codex.as_i64() {
            return Some(total);
        }
        let usage = line["message"]["usage"].as_object()?;
        let told = [
            "input_tokens",
            "cache_creation_input_tokens",
            "cache_read_input_tokens",
            "output_tokens",
        ];
        let counted = told
            .iter()
            .filter_map(|name| usage.get(*name)?.as_i64())
            .sum();
        (line["isSidechain"] != true).then_some(counted)
    }
}
