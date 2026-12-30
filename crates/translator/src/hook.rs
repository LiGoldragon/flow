//! What a harness tells its hook, as what it is to the Nexus. The names here
//! are the harness's own.

use flow_emission::Part;
use flow_emission::Shown;
use flow_emission::tuning::{Beginning, Prompted_Data, Told};
use serde_json::Value;
use signal_flow::{Event, Report_Data, SessionId, Tokens, Verbatim, Whose};
use translator::Worded;

pub trait Telling {
    /// What the Nexus is told.
    fn report(&self, told: &Told) -> Option<Report_Data>;
}

impl Telling for Value {
    fn report(&self, told: &Told) -> Option<Report_Data> {
        let event = match told {
            Told::Prompted(harness) => {
                // Hermes tells it among what else it has to tell.
                let prompt = self["prompt"].as_str();
                let prompt = prompt.or_else(|| self["extra"]["user_message"].as_str());
                Event::Prompted(harness.whose(prompt.unwrap_or_default()))
            }
            Told::Stopped => {
                let transcript = self["transcript_path"]
                    .as_str()
                    .and_then(|path| std::fs::read_to_string(path).ok())
                    .unwrap_or_default();
                let size = self["tokens"].as_i64();
                let size = size.or_else(|| transcript.lines().rev().find_map(Sizing::usage));
                Event::Stopped(Tokens(size.unwrap_or_default()))
            }
            Told::Reopened(_) => return None,
        };
        Some(Report_Data {
            session_id: SessionId(self["session_id"].as_str()?.to_owned()),
            event,
        })
    }
}

/// A harness, by the words of its own in a prompt.
trait Judging {
    /// Whose a prompt is: without the lines the harness puts around what is
    /// pasted, the harness's own or the Nexus's, or else what the living typed.
    fn whose(&self, prompt: &str) -> Whose;
}

impl Judging for Prompted_Data {
    fn whose(&self, prompt: &str) -> Whose {
        let begins = |text: &str, beginnings: &[Beginning]| {
            let mut beginnings = beginnings.iter();
            beginnings.any(|beginning| text.starts_with(&beginning.0))
        };
        let lines = prompt.lines().filter(|line| !begins(line, &self.around.0));
        let typed = lines.collect::<Vec<_>>().join("\n").trim().to_owned();
        if typed.is_empty() || begins(&typed, &self.own.0) {
            return Whose::Own;
        }
        let Ok(parts) = Vec::<Shown>::read(&format!("[ {typed} ]")) else {
            return Whose::Typed(Verbatim(typed));
        };
        let letters = parts.into_iter().filter_map(|Shown(part)| match part {
            Part::Delivered(letter) => Some(letter),
            _ => None,
        });
        Whose::Given(letters.collect())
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
