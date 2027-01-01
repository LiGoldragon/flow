//! What a harness tells its hook, as what it is to the Nexus. The names here
//! are the harness's own.

use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};

use flow_emission::tuning::{Beginning, Prompted_Data, Told};
use flow_emission::{Drawing, Reading};
use serde_json::Value;
use signal_flow::id::Id;
use signal_flow::{
    Delivered, Event, Report_Data, RequestId, SessionId, Tokens, Typed_Data, Verbatim,
};

/// Why a turn of Hermes ended that its hook forbade.
const FORBIDDEN: &str = "blocked_by_plugin_pre_llm_call";

pub trait Reporting {
    /// What the Nexus is told.
    fn report(&self, told: &Told) -> Option<Report_Data>;
}

impl Reporting for Value {
    fn report(&self, told: &Told) -> Option<Report_Data> {
        let event = match told {
            Told::Prompted(harness) => {
                // Hermes tells it among what else it has to tell.
                let prompt = self["prompt"].as_str();
                let prompt = prompt.or_else(|| self["extra"]["user_message"].as_str());
                let id = self["inbox_id"].as_str().map_or_else(Id::drawn, Id::of);
                let given = harness.given(prompt.unwrap_or_default(), RequestId(id));
                // OpenCode takes out what had waited in it, as it is opened again.
                match self["is_taken_out"] == true {
                    true => Event::Returned(given),
                    false => Event::Prompted(given),
                }
            }
            // Hermes tells it so also where its gateway was stopped, or a request
            // failed: that turn may be cut, and not over. Which it is, the gateway says.
            // And of a turn that the hook before it forbade: no model had that one.
            Told::Stopped if self["extra"]["interrupted"] == true => return None,
            Told::Stopped if self["extra"]["failed"] == true => return None,
            Told::Stopped if self["extra"]["turn_exit_reason"] == FORBIDDEN => return None,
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
    /// What a prompt gives, without the lines the harness puts around what is
    /// pasted: nothing where it is the harness's own, what is delivered in one of
    /// the Nexus's, or else what the living typed, by this id.
    fn given(&self, prompt: &str, id: RequestId) -> Vec<Delivered>;
}

impl Judging for Prompted_Data {
    fn given(&self, prompt: &str, id: RequestId) -> Vec<Delivered> {
        let begins = |text: &str, beginnings: &[Beginning]| {
            let mut beginnings = beginnings.iter();
            beginnings.any(|beginning| text.starts_with(&beginning.0))
        };
        let lines = prompt.lines().filter(|line| !begins(line, &self.around.0));
        let typed = lines.collect::<Vec<_>>().join("\n").trim().to_owned();
        if typed.is_empty() || begins(&typed, &self.own.0) {
            return Vec::new();
        }
        Vec::shown(&typed).unwrap_or_else(|| {
            vec![Delivered::Typed(Typed_Data {
                request_id: id,
                verbatim: Verbatim(typed),
            })]
        })
    }
}

/// An id for what its harness names.
trait Naming {
    /// That of this name, the same each time.
    fn of(name: &str) -> Self;
}

impl Naming for Id {
    fn of(name: &str) -> Self {
        let hash = BuildHasherDefault::<DefaultHasher>::new().hash_one(name);
        Self((hash % u64::from(Self::COUNT)) as u32)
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
