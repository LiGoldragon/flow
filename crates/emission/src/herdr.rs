//! The emissions, each a request on the socket of Herdr's session. The words
//! here are Herdr's own: its methods, their parameters, and what it answers.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

use meta_signal_flow::{Effect, Herdr, Keys};
use nexus::Unobserved;
use serde_json::{Map, Value, json};
use signal_flow::{FlowId, PaneId, SessionId};
use translator_contract::Emittable;

use crate::harness::Worded;
use crate::link::{FLOW_ID, FLOW_SOCKET, Linking};
use crate::{
    Attend, Close, Emission, Ending, Launch, Open, Opened, Opening, Outcome, Part, Prompt, Written,
};

impl Emittable for Emission {
    type Outcome = Outcome;

    fn emit(&self) -> Result<Outcome, Unobserved> {
        match self {
            Self::Open(open) => open.emit().map(Outcome::Opening),
            Self::Launch(launch) => launch.emit().map(Outcome::Launching),
            Self::Attend(attend) => attend.emit().map(Outcome::Attending),
            Self::Prompt(prompt) => prompt.emit().map(Outcome::Prompting),
            Self::Close(close) => close.emit().map(Outcome::Closing),
        }
    }
}

impl Emittable for Open {
    type Outcome = Opening;

    fn emit(&self) -> Result<Opening, Unobserved> {
        let (flow, session) = match &self.current_option {
            Some(current) => (current.flow_id.clone(), current.session_id.clone()),
            None => {
                let session = SessionId::drawn();
                (FlowId(session.0[..6].to_owned()), session)
            }
        };
        if let Err(error) = self.directory.link(&flow, &self.socket_path) {
            return Ok(Opening::Refused(error.to_string()));
        }
        let mut variables = Map::new();
        variables.insert(FLOW_ID.to_owned(), json!(flow.0));
        variables.insert(
            FLOW_SOCKET.to_owned(),
            json!(self.directory.socket_link(&flow)),
        );
        for effect in &self.effect_vector {
            if let Effect::Environment(variable) = effect {
                variables.insert(
                    variable.variable_name.0.clone(),
                    json!(variable.variable_value.0),
                );
            }
        }
        let workspace = json!({
            "cwd": self.root.0,
            "label": self.address.written(),
            "env": variables,
        });
        let answer = match self.herdr.call("workspace.create", workspace, 0)? {
            Called::Made(answer) => answer,
            Called::Gone(said) | Called::Busy(said) | Called::Refused(said) => {
                self.directory.clear(&flow);
                return Ok(Opening::Refused(said));
            }
        };
        let pane = answer["result"]["root_pane"]["pane_id"].as_str();
        Ok(Opening::Opened(Opened {
            flow_id: flow,
            session_id: session,
            pane_id: PaneId(pane.ok_or(Unobserved::Unanswered)?.to_owned()),
        }))
    }
}

/// Made once the harness is up and ready to be prompted. Where the pane's shell
/// is not at its prompt yet, the start is asked for again, each time after as
/// long as has passed.
impl Emittable for Launch {
    type Outcome = Ending;

    fn emit(&self) -> Result<Ending, Unobserved> {
        let flow = &self.flow_id;
        if let Err(error) = self.directory.write_prompt(flow, &self.system_text) {
            return Ok(Ending::Refused(error.to_string()));
        }
        let arguments = match self.words(&self.directory.system_prompt(flow)) {
            Ok(arguments) => arguments,
            Err(error) => return Ok(Ending::Refused(error.to_string())),
        };
        let start = self.herdr.start_timeout.0;
        let agent = json!({
            "name": format!("flow-{}", flow.0),
            "kind": self.harness_name.0,
            "pane_id": self.pane_id.0,
            "timeout_ms": start,
            "args": arguments,
        });
        let began = Instant::now();
        let started = loop {
            let started = self.herdr.call("agent.start", agent.clone(), 0)?;
            let waited = began.elapsed();
            let busy = matches!(started, Called::Busy(_));
            if !busy || waited > Duration::from_millis(start as u64) {
                break started;
            }
            std::thread::sleep(waited);
        };
        match started {
            Called::Made(_) => {
                let up = json!({ "target": self.pane_id.0, "timeout_ms": start });
                self.herdr.call("agent.wait", up, start).map(Ending::from)
            }
            unmade => Ok(unmade.into()),
        }
    }
}

/// Made for as long as the harness is there: Herdr waits for one status of it,
/// then for any other, and says so when it ends.
impl Emittable for Attend {
    type Outcome = Ending;

    fn emit(&self) -> Result<Ending, Unobserved> {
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
        Ok(Ending::Gone)
    }
}

impl Emittable for Prompt {
    type Outcome = Ending;

    fn emit(&self) -> Result<Ending, Unobserved> {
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
    type Outcome = Ending;

    fn emit(&self) -> Result<Ending, Unobserved> {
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

/// How Herdr answered: what it said of a call it made, or why it made none.
enum Called {
    Made(Value),
    Gone(String),
    Busy(String),
    Refused(String),
}

impl From<Called> for Ending {
    fn from(called: Called) -> Self {
        match called {
            Called::Made(_) => Self::Made,
            Called::Gone(_) => Self::Gone,
            Called::Busy(said) | Called::Refused(said) => Self::Refused(said),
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
        let said = error["message"].as_str().unwrap_or_default().to_owned();
        let code = error["code"].as_str().unwrap_or_default();
        Ok(match code {
            "agent_pane_busy" => Called::Busy(said),
            "agent_not_running" => Called::Gone(said),
            code if code.ends_with("_not_found") => Called::Gone(said),
            _ => Called::Refused(said),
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
