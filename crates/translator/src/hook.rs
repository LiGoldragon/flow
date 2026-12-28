//! What a harness tells its hook, as what it is to the Nexus. The names here
//! are the harness's own.

use flow_emission::Part;
use flow_emission::Shown;
use flow_emission::tuning::{Beginning, Prompted_Data, Told};
use serde_json::Value;
use signal_flow::{Arrived_Data, Event, Report_Data, SessionId, Tokens, Verbatim};
use translator::Worded;

pub trait Telling {
    /// What the Nexus is told.
    fn report(&self, told: &Told) -> Option<Report_Data>;
}

impl Telling for Value {
    fn report(&self, told: &Told) -> Option<Report_Data> {
        let event = match told {
            Told::Prompted(harness) => harness.arrived(self["prompt"].as_str().unwrap_or_default()),
            Told::Rested => {
                let transcript = self["transcript_path"]
                    .as_str()
                    .and_then(|path| std::fs::read_to_string(path).ok())
                    .unwrap_or_default();
                let size = transcript.lines().rev().find_map(Sizing::usage);
                Event::Rested(Tokens(size.unwrap_or_default()))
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
    /// What the living typed: the prompt without the lines the harness puts
    /// around it. Nothing, where it is the harness's own, or whole parts of
    /// what the Nexus prompts with and no more.
    fn arrived(&self, prompt: &str) -> Event;
}

impl Judging for Prompted_Data {
    fn arrived(&self, prompt: &str) -> Event {
        let begins = |text: &str, beginnings: &[Beginning]| {
            let mut beginnings = beginnings.iter();
            beginnings.any(|beginning| text.starts_with(&beginning.0))
        };
        let lines = prompt.lines().filter(|line| !begins(line, &self.around.0));
        let typed = lines.collect::<Vec<_>>().join("\n").trim().to_owned();
        if typed.is_empty() || begins(&typed, &self.own.0) {
            return Event::Prompted(None);
        }
        let parts = Vec::<Shown>::read(&format!("[ {typed} ]"));
        match parts {
            Ok(parts) => Event::Arrived(Arrived_Data {
                verbatim_option: (!parts.is_empty()
                    && parts
                        .iter()
                        .all(|shown| matches!(shown.0, Part::Delivered(_))))
                .then(|| Verbatim(typed.clone())),
                delivered_vector: parts
                    .into_iter()
                    .filter_map(|shown| match shown.0 {
                        Part::Delivered(letter) => Some(letter),
                        _ => None,
                    })
                    .collect(),
            }),
            Err(_) => Event::Prompted(Some(Verbatim(typed))),
        }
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
