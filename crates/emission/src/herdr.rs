//! The emissions made on Herdr, each a request on the socket of its session.
//! The words here are Herdr's own: its methods, their parameters, and what it
//! answers.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

use nexus::Unobserved;
use serde_json::{Value, json};
use signal_flow::{FlowId, PaneId, Refusal, SessionId};
use translator::Worded;

use crate::emit::Making;
use crate::harness::Starting;
use crate::link::Linking;
use crate::tuned::Declared;
use crate::tuning::{Herdr, Key, Tuning};
use crate::{Close, Ending, Listen, Open, Opened, Presence, Prompt, Reaching};

/// The pane's shell shows its prompt before the harness is started: a line
/// typed before that is cut at 4,095 characters.
impl Making for Open {
    type Made = Opened;

    fn make(&self) -> Result<Opened, Refusal> {
        let tuning = Tuning::held()?;
        let herdr = &tuning.herdr;
        let (flow, session) = match &self.current_option {
            Some(current) => (current.flow_id.clone(), current.session_id.clone()),
            None => {
                let session = SessionId::drawn();
                (FlowId(session.0[..6].to_owned()), session)
            }
        };
        let start = self.start(&tuning, &flow, &session)?;
        if let Some(current) = &self.current_option {
            Close {
                pane_id: current.pane_id.clone(),
                flow_id: current.flow_id.clone(),
            }
            .make()?;
        }
        tuning
            .directory
            .keep(&flow, &self.system_text)
            .map_err(|error| Refusal::Unmade(error.to_string()))?;
        let workspace = json!({
            "cwd": self.root_option.as_ref().unwrap_or(&tuning.root).0,
            "label": self.address.word(),
            "env": start.variables,
        });
        let created = herdr.call("workspace.create", workspace, 0);
        let Ok(Some(answer)) = created else {
            tuning.directory.clear(&flow);
            return Err(created.err().unwrap_or(Refusal::Down(self.address.clone())));
        };
        let pane = answer["result"]["root_pane"]["pane_id"].as_str();
        let pane = pane.ok_or(Refusal::Unobserved(Unobserved::Unanswered))?;
        let wait = herdr.start_timeout.0;
        let shown = json!({
            "pane_id": pane,
            "source": "visible",
            "match": { "type": "regex", "value": r"\S" },
            "timeout_ms": wait,
        });
        let agent = json!({
            "name": format!("flow-{}", flow.0),
            "kind": self.target.word().to_lowercase(),
            "pane_id": pane,
            "timeout_ms": wait,
            "args": start.arguments,
        });
        let up = json!({ "target": pane, "timeout_ms": wait });
        let opened = Opened {
            flow_id: flow,
            session_id: session,
            pane_id: PaneId(pane.to_owned()),
        };
        for (method, parameters) in [
            ("pane.wait_for_output", shown),
            ("agent.start", agent),
            ("agent.wait", up),
        ] {
            let called = herdr.call(method, parameters, wait);
            if !matches!(called, Ok(Some(_))) {
                let _ = Close {
                    pane_id: opened.pane_id,
                    flow_id: opened.flow_id,
                }
                .make();
                let gone = Refusal::Herdr(format!("{method}: the harness is gone"));
                return Err(called.err().unwrap_or(gone));
            }
        }
        Ok(opened)
    }
}

impl Making for Prompt {
    type Made = Ending;

    fn make(&self) -> Result<Ending, Refusal> {
        let tuning = Tuning::held()?;
        let (herdr, harness) = (&tuning.herdr, tuning.harness(&self.target)?);
        if matches!(self.reaching, Reaching::Sending) {
            match herdr
                .presence(&self.pane_id)
                .map_err(Refusal::before_prompt)?
            {
                Presence::Blocked => return Err(Refusal::Unobserved(Unobserved::Unsubmitted)),
                Presence::Absent => return Ok(Ending::Gone),
                _ => {}
            }
        }
        let interrupting = match self.reaching {
            Reaching::Sending => &[][..],
            Reaching::Interrupting => &harness.interrupting.0.0,
        };
        let parts = self.part_vector.iter().map(|part| Ok(part.make()?.word()));
        let parts: Vec<String> = parts.collect::<Result<_, Refusal>>()?;
        let begun = harness.agent_status_option.as_ref();
        let prompt = json!({
            "target": self.pane_id.0,
            "text": parts.join("\n\n"),
            "wait": begun.map(|begun| json!({ "until": [begun.0] })),
        });
        let before = [interrupting, &harness.before.0.0].concat();
        if herdr
            .press(&self.pane_id, &before)
            .map_err(Refusal::before_prompt)?
            .is_none()
        {
            return Ok(Ending::Gone);
        }
        let prompted = herdr.call("agent.prompt", prompt, 0);
        if let Err(refusal) = herdr.press(&self.pane_id, &harness.after.0.0) {
            eprintln!("{} {}", self.pane_id.0, refusal.word());
        }
        Ok(prompted?.map_or(Ending::Gone, |_| Ending::Made))
    }
}

impl Making for Listen {
    type Made = Presence;

    fn make(&self) -> Result<Presence, Refusal> {
        Tuning::held()?.herdr.presence(&self.0)
    }
}

impl Making for Close {
    type Made = Ending;

    fn make(&self) -> Result<Ending, Refusal> {
        let tuning = Tuning::held()?;
        let pane = json!({ "pane_id": self.pane_id.0 });
        let closed = tuning.herdr.call("pane.close", pane, 0)?;
        tuning.directory.clear(&self.flow_id);
        Ok(closed.map_or(Ending::Gone, |_| Ending::Made))
    }
}

/// One request: a line of JSON, answered with a line; none, where there is no
/// such harness. It may take this many milliseconds past those of every call.
trait Calling {
    fn call(&self, method: &str, given: Value, further: i64) -> Result<Option<Value>, Refusal>;

    fn press(&self, pane: &PaneId, keys: &[Key]) -> Result<Option<Value>, Refusal>;

    fn presence(&self, pane: &PaneId) -> Result<Presence, Refusal>;
}

trait Unsubmitted {
    fn before_prompt(self) -> Self;
}

impl Unsubmitted for Refusal {
    fn before_prompt(self) -> Self {
        match self {
            Self::Unobserved(_) => Self::Unobserved(Unobserved::Unsubmitted),
            refusal => refusal,
        }
    }
}

impl Calling for Herdr {
    fn presence(&self, pane: &PaneId) -> Result<Presence, Refusal> {
        let Some(answer) = self.call("agent.get", json!({ "target": pane.0 }), 0)? else {
            return Ok(Presence::Absent);
        };
        let agent = &answer["result"]["agent"];
        Ok(match agent["agent_status"].as_str() {
            Some("idle" | "done") => Presence::Ready,
            Some("working") => Presence::Busy,
            Some("blocked") => Presence::Blocked,
            _ => Presence::Unknown,
        })
    }

    fn call(&self, method: &str, given: Value, further: i64) -> Result<Option<Value>, Refusal> {
        let unanswered = || Refusal::Unobserved(Unobserved::Unanswered);
        let mut stream = UnixStream::connect(&self.socket_path.0)
            .map_err(|_| Refusal::Unobserved(Unobserved::Unsubmitted))?;
        let request = json!({ "id": "flow", "method": method, "params": given });
        let wait = u64::try_from(self.call_timeout.0.saturating_add(further));
        let wait = Duration::from_millis(wait.unwrap_or_default());
        let mut said = String::new();
        stream
            .set_read_timeout(Some(wait))
            .and_then(|()| stream.set_write_timeout(Some(wait)))
            .and_then(|()| stream.write_all(format!("{request}\n").as_bytes()))
            .and_then(|()| BufReader::new(stream).read_line(&mut said))
            .map_err(|_| unanswered())?;
        let answer: Value = serde_json::from_str(&said).map_err(|_| unanswered())?;
        let Some(error) = answer.get("error") else {
            return Ok(Some(answer));
        };
        match error["code"].as_str().unwrap_or_default() {
            "agent_not_running" => Ok(None),
            "agent_prompt_stalled" => Err(Refusal::Unbegun),
            "agent_blocked" if method == "agent.prompt" => {
                Err(Refusal::Unobserved(Unobserved::Unsubmitted))
            }
            code if code.ends_with("_not_found") => Ok(None),
            _ => Err(Refusal::Herdr(
                error["message"].as_str().unwrap_or_default().to_owned(),
            )),
        }
    }

    fn press(&self, pane: &PaneId, keys: &[Key]) -> Result<Option<Value>, Refusal> {
        if keys.is_empty() {
            return Ok(Some(Value::Null));
        }
        let keys: Vec<&str> = keys.iter().map(|key| &*key.0).collect();
        let keys = json!({ "target": pane.0, "keys": keys });
        self.call("agent.send_keys", keys, 0)
    }
}

/// A session's identifier: a version 4 UUID, whose beginning is the FlowId.
trait Drawing {
    fn drawn() -> Self;
}

impl Drawing for SessionId {
    fn drawn() -> Self {
        let mut bytes = [0u8; 16];
        rustix::rand::getrandom(&mut bytes, rustix::rand::GetRandomFlags::empty())
            .expect("the kernel gives sixteen bytes at random");
        bytes[6] = bytes[6] & 0x0f | 0x40;
        bytes[8] = bytes[8] & 0x3f | 0x80;
        let digits: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
        let groups = [0..8, 8..12, 12..16, 16..20, 20..32].map(|group| &digits[group]);
        Self(groups.join("-"))
    }
}
