//! What a harness tells its hook, as the event it is to the Nexus. The names
//! here are the harness's own.

use serde_json::Value;
use signal_flow::{Event, Tokens};

pub trait Telling {
    /// The event, where what was told is one: a flow rests when it stops with
    /// nothing of its own still running.
    fn event(&self) -> Option<Event>;
}

impl Telling for Value {
    fn event(&self) -> Option<Event> {
        match self["hook_event_name"].as_str()? {
            "Stop"
                if self["background_tasks"]
                    .as_array()
                    .is_none_or(Vec::is_empty) =>
            {
                Some(Event::Rested(self.size()))
            }
            "SessionEnd" => Some(Event::Ended),
            _ => None,
        }
    }
}

/// How large a flow is.
trait Sizing {
    /// By the last usage its transcript tells of.
    fn size(&self) -> Tokens;

    /// By the usage one line of a transcript tells of, if it does.
    fn usage(&self) -> Option<i64>;
}

impl Sizing for Value {
    fn size(&self) -> Tokens {
        let transcript = self["transcript_path"]
            .as_str()
            .and_then(|path| std::fs::read_to_string(path).ok())
            .unwrap_or_default();
        let usage = transcript
            .lines()
            .rev()
            .filter_map(|line| serde_json::from_str::<Self>(line).ok())
            .find_map(|line| line.usage());
        Tokens(usage.unwrap_or_default())
    }

    fn usage(&self) -> Option<i64> {
        let codex = &self["payload"]["info"]["last_token_usage"]["total_tokens"];
        if let Some(total) = codex.as_i64() {
            return Some(total);
        }
        let usage = self["message"]["usage"].as_object()?;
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
        (self["isSidechain"] != true).then_some(counted)
    }
}
