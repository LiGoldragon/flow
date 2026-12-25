//! The emissions made on Herdr, each a request on the socket of its session.
//! The words here are Herdr's own: its methods, their parameters, and what it
//! answers.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::Duration;

use meta_signal_flow::{Herdr, Keys};
use nexus::Unobserved;
use serde_json::{Value, json};
use signal_flow::{FlowId, PaneId, Refusal, SessionId};
use translator_contract::Emittable;

use crate::harness::Starting;
use crate::link::Linking;
use crate::{Attend, Close, Ending, Open, Opened, Part, Prompt, Written};

/// An Open, and the translator's own socket, where the flow's link leads.
pub struct Opener<'emission> {
    pub open: &'emission Open,
    pub socket: &'emission Path,
}

/// The pane's shell shows its prompt before the harness is started: a line
/// typed before that is cut at 4,095 characters.
impl Emittable for Opener<'_> {
    type Outcome = Result<Opened, Refusal>;

    fn emit(&self) -> Result<Self::Outcome, Unobserved> {
        let Open { herdr, address, .. } = self.open;
        let (flow, session) = match &self.open.current_option {
            Some(current) => (current.flow_id.clone(), current.session_id.clone()),
            None => {
                let session = SessionId::drawn();
                (FlowId(session.0[..6].to_owned()), session)
            }
        };
        let start = match self.open.start(&flow, &session, self.socket) {
            Ok(start) => start,
            Err(refusal) => return Ok(Err(refusal)),
        };
        let workspace = json!({
            "cwd": self.open.root.0,
            "label": address.written(),
            "env": start.variables,
        });
        let refused = |called| match called {
            Called::Refused(said) => Err(Refusal::Herdr(said)),
            _ => Err(Refusal::Down(address.clone())),
        };
        let created = herdr.call("workspace.create", workspace, 0);
        let Ok(Called::Made(answer)) = &created else {
            self.open.directory.clear(&flow);
            return created.map(refused);
        };
        let pane = answer["result"]["root_pane"]["pane_id"].as_str();
        let opened = Opened {
            flow_id: flow,
            session_id: session,
            pane_id: PaneId(pane.ok_or(Unobserved::Unanswered)?.to_owned()),
        };
        let (pane, wait) = (&opened.pane_id.0, herdr.start_timeout.0);
        let shown = json!({
            "pane_id": pane,
            "source": "visible",
            "match": { "type": "regex", "value": r"\S" },
            "timeout_ms": wait,
        });
        let agent = json!({
            "name": format!("flow-{}", opened.flow_id.0),
            "kind": self.open.harness.target.written().to_lowercase(),
            "pane_id": pane,
            "timeout_ms": wait,
            "args": start.arguments,
        });
        let up = json!({ "target": pane, "timeout_ms": wait });
        let started = [
            ("pane.wait_for_output", shown),
            ("agent.start", agent),
            ("agent.wait", up),
        ]
        .into_iter()
        .map(|(method, parameters)| herdr.call(method, parameters, wait))
        .find(|called| !matches!(called, Ok(Called::Made(_))));
        let Some(ended) = started else {
            return Ok(Ok(opened));
        };
        let close = Close {
            herdr: herdr.clone(),
            pane_id: opened.pane_id,
            directory: self.open.directory.clone(),
            flow_id: opened.flow_id,
        };
        let _ = close.emit();
        ended.map(refused)
    }
}

/// Made for as long as the harness is there: Herdr waits for one status of it,
/// then for any other, and says so when it ends.
impl Emittable for Attend {
    type Outcome = Result<Ending, Refusal>;

    fn emit(&self) -> Result<Self::Outcome, Unobserved> {
        let statuses = [
            json!(["blocked"]),
            json!(["idle", "working", "done", "unknown"]),
        ];
        for until in statuses.iter().cycle() {
            let other = json!({ "target": self.pane_id.0, "until": until });
            let ended = self.herdr.call("agent.wait", other, i64::MAX)?;
            if !matches!(ended, Called::Made(_)) {
                return Ok(ended.into());
            }
        }
        Ok(Ok(Ending::Gone))
    }
}

impl Emittable for Prompt {
    type Outcome = Result<Ending, Refusal>;

    fn emit(&self) -> Result<Self::Outcome, Unobserved> {
        let pressed = self.herdr.press(&self.pane_id, &self.before.0)?;
        if !matches!(pressed, Called::Made(_)) {
            return Ok(pressed.into());
        }
        let parts: Vec<String> = self.part_vector.iter().map(Rendering::text).collect();
        let prompt = json!({ "target": self.pane_id.0, "text": parts.join("\n\n") });
        let prompted = self.herdr.call("agent.prompt", prompt, 0)?;
        if let Called::Made(_) = prompted {
            let _ = self.herdr.press(&self.pane_id, &self.after.0);
        }
        Ok(prompted.into())
    }
}

impl Emittable for Close {
    type Outcome = Result<Ending, Refusal>;

    fn emit(&self) -> Result<Self::Outcome, Unobserved> {
        let pane = json!({ "pane_id": self.pane_id.0 });
        let closed = self.herdr.call("pane.close", pane, 0)?;
        self.directory.clear(&self.flow_id);
        Ok(closed.into())
    }
}

/// What a flow reads of a part.
trait Rendering {
    fn text(&self) -> String;
}

impl Rendering for Part {
    fn text(&self) -> String {
        match self {
            Self::UserText(text) => text.0.clone(),
            Self::Delivered(delivered) => delivered.written(),
            part => part.written(),
        }
    }
}

/// How Herdr answered: what it said of a call it made, that there is no such
/// harness, or why it made none.
enum Called {
    Made(Value),
    Gone,
    Refused(String),
}

impl From<Called> for Result<Ending, Refusal> {
    fn from(called: Called) -> Self {
        match called {
            Called::Made(_) => Ok(Ending::Made),
            Called::Gone => Ok(Ending::Gone),
            Called::Refused(said) => Err(Refusal::Herdr(said)),
        }
    }
}

/// One request: a line of JSON, answered with a line. It may take this many
/// milliseconds past those of every call.
trait Calling {
    fn call(&self, method: &str, parameters: Value, further: i64) -> Result<Called, Unobserved>;

    fn press(&self, pane: &PaneId, keys: &Keys) -> Result<Called, Unobserved>;
}

impl Calling for Herdr {
    fn call(&self, method: &str, parameters: Value, further: i64) -> Result<Called, Unobserved> {
        let mut stream = match UnixStream::connect(&self.socket_path.0) {
            Ok(stream) => stream,
            Err(error) => {
                return Ok(Called::Refused(format!("{}: {error}", self.socket_path.0)));
            }
        };
        let request = json!({ "id": "flow", "method": method, "params": parameters });
        let wait = Duration::from_millis(self.call_timeout.0.saturating_add(further) as u64);
        let mut said = String::new();
        stream
            .set_read_timeout(Some(wait))
            .and_then(|()| stream.set_write_timeout(Some(wait)))
            .and_then(|()| stream.write_all(format!("{request}\n").as_bytes()))
            .and_then(|()| BufReader::new(stream).read_line(&mut said))
            .map_err(|_| Unobserved::Unanswered)?;
        let answer: Value = serde_json::from_str(&said).map_err(|_| Unobserved::Unanswered)?;
        let Some(error) = answer.get("error") else {
            return Ok(Called::Made(answer));
        };
        let said = error["message"].as_str().unwrap_or_default();
        Ok(match error["code"].as_str().unwrap_or_default() {
            "agent_not_running" => Called::Gone,
            code if code.ends_with("_not_found") => Called::Gone,
            _ => Called::Refused(said.to_owned()),
        })
    }

    fn press(&self, pane: &PaneId, keys: &Keys) -> Result<Called, Unobserved> {
        let keys: Vec<&str> = keys.0.iter().map(|key| &*key.0).collect();
        if keys.is_empty() {
            return Ok(Called::Made(Value::Null));
        }
        self.call(
            "agent.send_keys",
            json!({ "target": pane.0, "keys": keys }),
            0,
        )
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
