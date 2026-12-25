//! What a harness tells its hook, as what it is to the Nexus. The names here
//! are the harness's own.

use flow_emission::Part;
use meta_signal_flow::Told;
use serde_json::Value;
use signal_flow::{Delivered, Event, Report_Data, SessionId, Tokens, Verbatim};

use crate::read::Read;

pub trait Telling {
    /// What the Nexus is told: nothing of a turn that goes on, with a prompt
    /// the harness took meanwhile.
    fn report(&self, told: &Told) -> Option<Report_Data>;
}

impl Telling for Value {
    fn report(&self, told: &Told) -> Option<Report_Data> {
        let event = match told {
            Told::Prompted => {
                let prompt = self["prompt"].as_str().unwrap_or_default().unmarked();
                Event::Prompted((!prompt.sent()).then_some(Verbatim(prompt)))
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
            Told::Reopened(_) => return None,
        };
        Some(Report_Data {
            session_id: SessionId(self["session_id"].as_str()?.to_owned()),
            event,
        })
    }
}

/// What the lines begin with that a harness puts around what was pasted.
const PASTED: [&str; 2] = ["<pasted_content ", "</pasted_content "];

/// A prompt.
trait Judging {
    /// It without what the harness puts around it.
    fn unmarked(&self) -> String;

    /// Whether it is not of the living's own words: it ends with a whole part
    /// of what the Nexus prompts with, or is the harness's own.
    fn sent(&self) -> bool;
}

impl Judging for str {
    fn unmarked(&self) -> String {
        let marked = |line: &&str| PASTED.iter().any(|mark| line.starts_with(mark));
        let lines: Vec<&str> = self.lines().filter(|line| !marked(line)).collect();
        lines.join("\n").trim().to_owned()
    }

    fn sent(&self) -> bool {
        let lines = self.rmatch_indices('\n').map(|(end, _)| end + 1);
        let mut last = lines.chain([0]).map(|start| &self[start..]);
        self.starts_with("<task-notification>")
            || last.any(|text| Delivered::read(text).is_ok() || Part::read(text).is_ok())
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
