//! The way into a harness by its pane in Herdr, each step a request on the
//! socket of its session. The words here are Herdr's own: its methods, their
//! parameters, and what it answers.

use std::fs::read_link;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

use nexus::Unobserved;
use serde_json::{Value, from_str, json};
use signal_flow::{FlowId, PaneId, Refusal};
use translator::Worded;

use crate::emit::Harnessing;
use crate::harness::Starting;
use crate::link::Linking;
use crate::session::Beginning;
use crate::tuning::{Herdr, Key, Keys, Pane_Data, Tuning};
use crate::{Open, Opened, Prompt, Put, Reaching, Seat, Still};

/// What it says of a harness the living is asked something in, or has a menu
/// open in.
const BLOCKED: &str = "agent_blocked";

/// What is said here of one whose pane another program has: he writes his line
/// in his own editor. No key is pressed there.
const LENT: &str = "pane_lent";

/// A harness reached in its pane, by these keys.
pub struct Paned<'tuning> {
    pub tuning: &'tuning Tuning,
    pub keys: &'tuning Pane_Data,
}

impl Harnessing for Paned<'_> {
    /// The pane's shell shows its prompt before the harness is started: a line
    /// typed before that is cut at 4,095 characters.
    fn open(&self, open: &Open) -> Result<Opened, Refusal> {
        let tuning = self.tuning;
        let herdr = &tuning.herdr;
        let (session, nowhere) = (&open.session_id, PaneId(String::new()));
        let (flow, said) = match &open.current_option {
            Some(current) => (current.flow_id.clone(), &current.pane_id),
            None => (session.flow(), &nowhere),
        };
        let start = open.start(tuning, &flow, session)?;
        self.shut(&flow, said)?;
        tuning
            .directory
            .keep(&flow, &open.system_text)
            .map_err(|error| Refusal::Unmade(error.to_string()))?;
        let workspace = json!({
            "cwd": open.root_option.as_ref().unwrap_or(&tuning.root).0,
            "label": open.address.word(),
            "env": start.variables,
        });
        let agent = json!({
            "name": flow.agent(),
            "kind": open.target.word().to_lowercase(),
            "args": start.arguments,
        });
        let pane_id = herdr.pane(workspace)?;
        let placed = tuning.directory.place(&flow, &pane_id);
        placed
            .map_err(|error| Refusal::Unmade(error.to_string()))
            .and_then(|()| Ok(herdr.start(&pane_id, agent)?))
            .inspect_err(|_| {
                let _ = herdr.close(&pane_id);
            })?;
        Ok(Opened {
            flow_id: flow,
            session_id: session.clone(),
            pane_id,
        })
    }

    fn prompt(&self, prompt: &Prompt, text: String) -> Result<Put, Refusal> {
        let (herdr, flow) = (&self.tuning.herdr, &prompt.seat.flow_id);
        let text = json!({ "target": flow.agent(), "text": text });
        let (free, press) = (
            || herdr.free(flow),
            |keys: &Keys| herdr.press(flow, &keys.0),
        );
        let keys = self.keys;
        let [cut, before, after] = [&keys.interrupting.0, &keys.before.0, &keys.after.0];
        let ready = match (&prompt.reaching, free()) {
            (Reaching::Sending, free) => free.and_then(|()| press(before)),
            (_, Err(said)) if !said.is(BLOCKED) => Err(said),
            // Cut before its model has said a word, a harness gives back what
            // it had been given, to be edited: it goes in again with this.
            (_, menu) => menu
                .or_else(|_| press(cut))
                .and_then(|()| press(before))
                .and_then(|()| press(cut))
                .and_then(|()| free()),
        };
        let prompted = ready
            .and_then(|()| herdr.call("agent.prompt", text))
            .and_then(|_| press(after));
        match prompted {
            Ok(()) => Ok(Put::Submitted),
            Err(said) if said.gone() => Ok(Put::Gone),
            Err(said) if said.is(BLOCKED) || said.is(LENT) => Ok(Put::Blocked),
            Err(said) => Err(said.into()),
        }
    }

    /// It rests once it is idle and has been so for a while: Herdr sees the end
    /// of a turn some moments before that of a harness which was killed, and
    /// the beginning of one some moments after it. Of his editor it sees
    /// nothing, and of a turn no more while that is open, nor for a moment
    /// after.
    fn rest(&self, seat: &Seat) -> Result<Still, Refusal> {
        let (herdr, flow) = (&self.tuning.herdr, &seat.flow_id);
        let still = herdr.stillness.0;
        loop {
            let idle = json!({ "target": flow.agent(), "until": ["idle", "done"] });
            let stirs = json!({
                "target": flow.agent(),
                "until": ["working", "blocked", "unknown"],
                "timeout_ms": still,
            });
            let free = || herdr.free(flow).is_ok();
            let mut was_free = false;
            let ended = herdr.waited("agent.wait", idle, i64::MAX).and_then(|_| {
                was_free = free();
                herdr.waited("agent.wait", stirs, still)
            });
            match ended {
                Ok(_) => {}
                Err(said) if said.is("timeout") => {
                    if was_free && free() {
                        return Ok(Still::Resting);
                    }
                }
                Err(said) if said.gone() => return Ok(Still::Gone),
                Err(said) => return Err(said.into()),
            }
        }
    }

    fn close(&self, seat: &Seat) -> Result<(), Refusal> {
        self.shut(&seat.flow_id, &seat.pane_id)
    }
}

trait Shutting {
    /// Closes the pane that is kept for this flow, or else the one it is said to
    /// be in, if any, and takes away what it had.
    fn shut(&self, flow: &FlowId, said: &PaneId) -> Result<(), Refusal>;
}

impl Shutting for Paned<'_> {
    fn shut(&self, flow: &FlowId, said: &PaneId) -> Result<(), Refusal> {
        let (herdr, directory) = (&self.tuning.herdr, &self.tuning.directory);
        let pane = directory.pane(flow).unwrap_or_else(|| said.clone());
        if !pane.0.is_empty() {
            herdr.close(&pane)?;
        }
        directory.clear(flow);
        Ok(())
    }
}

/// The name Herdr has for a flow's harness, as long as that is there.
trait Named {
    fn agent(&self) -> String;
}

impl Named for FlowId {
    fn agent(&self) -> String {
        format!("flow-{}", self.0)
    }
}

/// What Herdr says where it does not do what it is asked.
enum Said {
    No { code: String, message: String },
    Unobserved(Unobserved),
}

trait Judged {
    fn is(&self, code: &str) -> bool;

    /// There is no such harness, or no such pane.
    fn gone(&self) -> bool;
}

impl Judged for Said {
    fn is(&self, code: &str) -> bool {
        matches!(self, Self::No { code: said, .. } if said == code)
    }

    fn gone(&self) -> bool {
        ["agent_not_running", "agent_not_found", "pane_not_found"]
            .iter()
            .any(|code| self.is(code))
    }
}

impl From<Said> for Refusal {
    fn from(said: Said) -> Self {
        match said {
            Said::No { message, .. } => Self::Herdr(message),
            Said::Unobserved(unobserved) => Self::Unobserved(unobserved),
        }
    }
}

/// One request: a line of JSON, answered with a line.
trait Calling {
    fn call(&self, method: &str, given: Value) -> Result<Value, Said>;

    /// It may take this many milliseconds past those of every call.
    fn waited(&self, method: &str, given: Value, further: i64) -> Result<Value, Said>;

    /// The pane of a new workspace.
    fn pane(&self, workspace: Value) -> Result<PaneId, Said>;

    /// Starts this agent in that pane, and waits until it is up.
    fn start(&self, pane: &PaneId, agent: Value) -> Result<(), Said>;

    fn press(&self, flow: &FlowId, keys: &[Key]) -> Result<(), Said>;

    /// Whether a prompt can be typed there.
    fn free(&self, flow: &FlowId) -> Result<(), Said>;

    /// Whether another program than the harness reads this pane's terminal.
    fn lent(&self, pane: &Value) -> Result<bool, Said>;

    /// Closes a pane, where it is still there.
    fn close(&self, pane: &PaneId) -> Result<(), Said>;
}

impl Calling for Herdr {
    fn call(&self, method: &str, given: Value) -> Result<Value, Said> {
        self.waited(method, given, 0)
    }

    fn waited(&self, method: &str, given: Value, further: i64) -> Result<Value, Said> {
        let mut stream = UnixStream::connect(&self.socket_path.0)
            .map_err(|_| Said::Unobserved(Unobserved::Unsubmitted))?;
        let request = json!({ "id": "flow", "method": method, "params": given });
        let within = self.call_timeout.0.saturating_add(further);
        let within = Duration::from_millis(within.unsigned_abs());
        let mut said = String::new();
        let answered = stream
            .set_read_timeout(Some(within))
            .and_then(|()| stream.write_all(format!("{request}\n").as_bytes()))
            .and_then(|()| BufReader::new(stream).read_line(&mut said));
        let answer = answered.ok().and_then(|_| from_str::<Value>(&said).ok());
        let mut answer = answer.ok_or(Said::Unobserved(Unobserved::Unanswered))?;
        let Some(error) = answer.get("error") else {
            return Ok(answer["result"].take());
        };
        let word = |name: &str| error[name].as_str().unwrap_or_default().to_owned();
        Err(Said::No {
            code: word("code"),
            message: word("message"),
        })
    }

    fn pane(&self, workspace: Value) -> Result<PaneId, Said> {
        let made = self.call("workspace.create", workspace)?;
        let pane = made["root_pane"]["pane_id"].as_str();
        Ok(PaneId(pane.unwrap_or_default().to_owned()))
    }

    fn start(&self, pane: &PaneId, mut agent: Value) -> Result<(), Said> {
        let wait = self.start_timeout.0;
        let shown = json!({
            "pane_id": pane.0,
            "source": "visible",
            "match": { "type": "regex", "value": r"\S" },
            "timeout_ms": wait,
        });
        agent["pane_id"] = json!(pane.0);
        agent["timeout_ms"] = wait.into();
        let up = json!({ "target": pane.0, "timeout_ms": wait });
        self.waited("pane.wait_for_output", shown, wait)
            .and_then(|_| self.waited("agent.start", agent, wait))
            .and_then(|_| self.waited("agent.wait", up, wait))
            .map(drop)
    }

    fn press(&self, flow: &FlowId, keys: &[Key]) -> Result<(), Said> {
        if keys.is_empty() {
            return Ok(());
        }
        let keys: Vec<&str> = keys.iter().map(|key| &*key.0).collect();
        let keys = json!({ "target": flow.agent(), "keys": keys });
        self.call("agent.send_keys", keys).map(drop)
    }

    fn free(&self, flow: &FlowId) -> Result<(), Said> {
        let there = self.call("agent.get", json!({ "target": flow.agent() }))?;
        let agent = &there["agent"];
        let said = |code: &str, message: &str| {
            Err(Said::No {
                code: code.to_owned(),
                message: message.to_owned(),
            })
        };
        if self.lent(&agent["pane_id"])? {
            said(LENT, "another program has the pane")
        } else if agent["agent_status"] == "blocked" {
            said(BLOCKED, "the harness is blocked")
        } else {
            Ok(())
        }
    }

    fn lent(&self, pane: &Value) -> Result<bool, Said> {
        let there = self.call("pane.process_info", json!({ "pane_id": pane }))?;
        let there = &there["process_info"];
        let reads = |process: &Value| read_link(format!("/proc/{process}/fd/0")).ok();
        let harness = &there["foreground_process_group_id"];
        let terminal = reads(harness);
        let mut processes = there["foreground_processes"]
            .as_array()
            .into_iter()
            .flatten();
        Ok(terminal.is_some()
            && processes.any(|process| {
                let process = &process["pid"];
                process != harness && reads(process) == terminal
            }))
    }

    fn close(&self, pane: &PaneId) -> Result<(), Said> {
        match self.call("pane.close", json!({ "pane_id": pane.0 })) {
            Err(said) if !said.gone() => Err(said),
            _ => Ok(()),
        }
    }
}
