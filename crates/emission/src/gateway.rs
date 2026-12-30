//! The way into Hermes, by its gateway: JSON-RPC on a WebSocket. The words
//! here are Hermes's own: its methods, their parameters, and what it answers.
//!
//! A message is given to its queue, where it is kept, and out of that into the
//! turn that runs: one that comes too late for the turn is back in the queue,
//! and begins the next. Steered at once, it would be lost.

use std::collections::VecDeque;
use std::error::Error;
use std::net::TcpStream;
use std::process::Command;
use std::thread::sleep;
use std::time::{Duration, Instant};

use serde_json::{Value, from_slice, from_str, json};
use signal_flow::{Effort, FlowId, PaneId, Refusal, SessionId, Tokens};
use translator::Worded;
use tungstenite::client::IntoClientRequest;
use tungstenite::{Message, WebSocket, client};

use crate::emit::Harnessing;
use crate::harness::Declaring;
use crate::herdr::Drawing;
use crate::link::Linking;
use crate::tuning::{Effect, Gateway_Data, Harness, Tuning};
use crate::{Open, Opened, Prompt, Put, Reaching, Seat, Still};

/// The name Flow has there: its plugin's, and that of who made a session of a
/// flow, or gave it a message.
const FLOW: &str = "flow";

/// What a session's identifier begins with.
const LOCAL: &str = "local-";

/// A harness reached by this gateway of its own.
pub struct Gated<'tuning> {
    pub tuning: &'tuning Tuning,
    pub harness: &'tuning Harness,
    pub gateway: &'tuning Gateway_Data,
}

impl Harnessing for Gated<'_> {
    fn open(&self, open: &Open) -> Result<Opened, Refusal> {
        let mut line = self.gateway.attached()?;
        let session_id = match &open.current_option {
            Some(current) => {
                line.free(&current.session_id)?;
                current.session_id.clone()
            }
            None => line.create(self.session(open)?, &open.address.word())?,
        };
        let flow_id = session_id.flow();
        let directory = &self.tuning.directory;
        directory.clear(&flow_id);
        let kept = directory
            .keep(&flow_id, &open.system_text)
            .map_err(|error| Refusal::Unmade(error.to_string()));
        let taken = kept.and_then(|()| match line.takes(&session_id)? {
            true => Ok(()),
            false => Err(Refusal::Untaken("the plugin does not find it".to_owned())),
        });
        taken.inspect_err(|_| {
            directory.clear(&flow_id);
            let _ = line.end(&session_id);
        })?;
        Ok(Opened {
            flow_id,
            session_id,
            pane_id: PaneId(String::new()),
        })
    }

    /// Where a crash has cut its turn, or its prompt is not there any more, it
    /// is opened again first. What a new one is told at its start is not kept
    /// before it begins with it, which the hook tells; all else is in the queue.
    fn prompt(&self, prompt: &Prompt, text: String) -> Result<Put, Refusal> {
        let mut line = self.gateway.attached()?;
        let session = &prompt.seat.session_id;
        let there = line.there(session)?;
        if there.cut() || !line.takes(session)? {
            return Ok(Put::Gone);
        }
        let interrupts = prompt.reaching == Reaching::Interrupting;
        if there.works() && interrupts {
            line.stop(session, &there)?;
        }
        let had =
            json!({ "session_id": session.0, "text": text, "submission_id": SessionId::drawn().0 });
        let had = line.ask("prompt.submit", had)?;
        if there.works() && !interrupts {
            let had = json!({ "session_id": session.0, "admission_id": had["admission_id"] });
            line.may("prompt.steer_queued", had)?;
        }
        Ok(match there["message_count"] == 0 {
            true => Put::Submitted,
            false => Put::Received,
        })
    }

    fn rest(&self, seat: &Seat) -> Result<Still, Refusal> {
        let mut line = self.gateway.attached()?;
        let session = &seat.session_id;
        loop {
            let there = match line.there(session) {
                Err(Said::Lost(_)) => return Ok(Still::Gone),
                there => there?,
            };
            if there.cut() {
                return Ok(Still::Gone);
            }
            if !there.works() && there.waiting().next().is_none() {
                let size = there["info"]["usage"]["context_used"].as_i64();
                return Ok(Still::Sized(Tokens(size.unwrap_or_default())));
            }
            match line.stirs(session) {
                Err(Said::Lost(_)) => return Ok(Still::Gone),
                stirs => stirs?,
            }
        }
    }

    /// What he has typed there and it has not begun with yet is left: it fails,
    /// for want of its prompt, and the hook has told the Nexus of it by then.
    fn close(&self, seat: &Seat) -> Result<(), Refusal> {
        let mut line = self.gateway.attached()?;
        self.tuning.directory.clear(&seat.flow_id);
        line.free(&seat.session_id)?;
        Ok(line.end(&seat.session_id)?)
    }
}

trait Creating {
    /// What a new session is created with.
    fn session(&self, open: &Open) -> Result<Value, Refusal>;
}

impl Creating for Gated<'_> {
    fn session(&self, open: &Open) -> Result<Value, Refusal> {
        let mut session = json!({
            "request_id": SessionId::drawn().0,
            "client": { "name": FLOW },
            "cwd": open.root_option.as_ref().unwrap_or(&self.tuning.root).0,
            "model": open.model_id.0,
        });
        if let Effort::Native(effort) = &open.effort {
            session["reasoning"] = json!(effort);
        }
        for effect in open.effects(self.harness)? {
            if let Effect::Parameters(text) = effect {
                let members: serde_json::Map<_, _> =
                    from_str(&text.0).map_err(|error| Refusal::Unmade(error.to_string()))?;
                for (name, value) in members {
                    session[name] = value;
                }
            }
        }
        Ok(session)
    }
}

pub trait Beginning {
    /// The FlowId: what the identifier begins with, past the word before it.
    fn flow(&self) -> FlowId;
}

impl Beginning for SessionId {
    fn flow(&self) -> FlowId {
        let digits = self.0.strip_prefix(LOCAL).unwrap_or(&self.0);
        FlowId(digits.chars().take(6).collect())
    }
}

/// Why it does not do what it is asked: it says no, or is there no more.
enum Said {
    No(String),
    Lost(String),
}

impl From<Said> for Refusal {
    fn from(said: Said) -> Self {
        let (Said::No(why) | Said::Lost(why)) = said;
        Self::Gateway(why)
    }
}

/// A connection to the gateway, and what it told of by itself and was not
/// looked at yet.
struct Line {
    socket: WebSocket<TcpStream>,
    within: Duration,
    told: VecDeque<Value>,
}

trait Attaching {
    /// A gateway that is not there yet is waited for, as long as a call may
    /// take.
    fn attached(&self) -> Result<Line, Refusal>;

    /// The program gives an address, and a ticket for one connection to it.
    fn attach(&self) -> Result<Line, Box<dyn Error>>;
}

impl Attaching for Gateway_Data {
    fn attached(&self) -> Result<Line, Refusal> {
        let pause = Duration::from_millis(self.pause.0.unsigned_abs());
        let end = Instant::now() + Duration::from_millis(self.call_timeout.0.unsigned_abs());
        loop {
            match self.attach() {
                Ok(line) => return Ok(line),
                Err(why) if Instant::now() > end => return Err(Refusal::Gateway(why.to_string())),
                Err(_) => sleep(pause),
            }
        }
    }

    fn attach(&self) -> Result<Line, Box<dyn Error>> {
        let mut words = self.attach.0.iter().map(|word| &word.0);
        let mut program = Command::new(words.next().ok_or("no program attaches to it")?);
        let there: Value = from_slice(&program.args(words).output()?.stdout)?;
        let Some(address) = there["url"].as_str() else {
            return Err(there["message"].to_string().into());
        };
        let mut request = address.into_client_request()?;
        let protocols = there["protocols"].as_array().into_iter().flatten();
        let protocols: Vec<&str> = protocols.filter_map(Value::as_str).collect();
        let headers = request.headers_mut();
        headers.insert("Sec-WebSocket-Protocol", protocols.join(", ").parse()?);
        let within = Duration::from_millis(self.call_timeout.0.unsigned_abs());
        let stream = TcpStream::connect(request.uri().authority().ok_or("no host")?.as_str())?;
        stream.set_read_timeout(Some(within))?;
        let (socket, _) = client(request, stream).map_err(|error| error.to_string())?;
        let mut line = Line {
            socket,
            within,
            told: VecDeque::new(),
        };
        let named = json!({ "client": { "name": FLOW }, "server_requests": false });
        let named = line.ask("client.capabilities", named);
        named.map_err(Refusal::from).map_err(|why| why.word())?;
        Ok(line)
    }
}

/// What is asked of a session, and told of one.
trait Asking {
    fn ask(&mut self, method: &str, given: Value) -> Result<Value, Said>;

    /// Asked, where it is as well if it says no.
    fn may(&mut self, method: &str, given: Value) -> Result<(), Said>;

    fn hear(&mut self) -> Result<Value, Said>;

    /// How a session is now. What becomes of it is told from then.
    fn there(&mut self, session: &SessionId) -> Result<Value, Said>;

    /// Waits until a session is told to be otherwise.
    fn stirs(&mut self, session: &SessionId) -> Result<(), Said>;

    /// Makes a session, with a title that no other has.
    fn create(&mut self, given: Value, title: &str) -> Result<SessionId, Said>;

    /// Whether the flow's prompt is there for a session: what is wrong with
    /// the plugin that puts it in is refused.
    fn takes(&mut self, session: &SessionId) -> Result<bool, Refusal>;

    fn stop(&mut self, session: &SessionId, there: &Value) -> Result<(), Said>;

    /// Takes back what Flow gave and is not begun with, stops the turn that
    /// runs, and settles one that a crash has cut: that holds all else.
    fn free(&mut self, session: &SessionId) -> Result<(), Said>;

    /// Nobody goes on with this session.
    fn end(&mut self, session: &SessionId) -> Result<(), Said>;
}

impl Asking for Line {
    fn ask(&mut self, method: &str, given: Value) -> Result<Value, Said> {
        let request = json!({ "jsonrpc": "2.0", "id": method, "method": method, "params": given });
        let lost = |error: tungstenite::Error| Said::Lost(error.to_string());
        let _ = self.socket.get_ref().set_read_timeout(Some(self.within));
        self.socket
            .send(Message::text(request.to_string()))
            .map_err(lost)?;
        loop {
            let mut said = self.hear()?;
            if said["id"] != method {
                self.told.push_back(said);
            } else if said.get("error").is_some() {
                return Err(Said::No(said["error"].to_string()));
            } else {
                return Ok(said["result"].take());
            }
        }
    }

    fn may(&mut self, method: &str, given: Value) -> Result<(), Said> {
        match self.ask(method, given) {
            Err(Said::Lost(why)) => Err(Said::Lost(why)),
            _ => Ok(()),
        }
    }

    fn hear(&mut self) -> Result<Value, Said> {
        loop {
            match self.socket.read() {
                Ok(Message::Text(text)) => {
                    return from_str(&text).map_err(|error| Said::Lost(error.to_string()));
                }
                Ok(_) => {}
                Err(error) => return Err(Said::Lost(error.to_string())),
            }
        }
    }

    fn there(&mut self, session: &SessionId) -> Result<Value, Said> {
        self.told.clear();
        let session = json!({ "session_id": session.0, "omit_messages": true });
        self.ask("session.resume", session)
    }

    fn stirs(&mut self, session: &SessionId) -> Result<(), Said> {
        let _ = self.socket.get_ref().set_read_timeout(None);
        loop {
            let said = match self.told.pop_front() {
                Some(said) => said,
                None => self.hear()?,
            };
            let told = &said["params"];
            let kind = &told["type"];
            if told["session_id"] == session.0
                && (kind == "session.info" || kind == "message.complete")
            {
                return Ok(());
            }
        }
    }

    fn create(&mut self, given: Value, title: &str) -> Result<SessionId, Said> {
        let made = self.ask("session.create", given)?;
        let session = SessionId(made["session_id"].as_str().unwrap_or_default().to_owned());
        let title = format!("{title} {}", session.flow().0);
        let named = json!({
            "session_id": session.0,
            "request_id": SessionId::drawn().0,
            "expected_revision": made["revision"],
            "operation": "rename",
            "payload": { "title": title },
        });
        self.ask("session.mutate", named)?;
        Ok(session)
    }

    fn takes(&mut self, session: &SessionId) -> Result<bool, Refusal> {
        let method = format!("plugin.{FLOW}.takes");
        match self.ask(&method, json!({ "session_id": session.0 })) {
            Ok(takes) => Ok(takes == true),
            Err(Said::No(why)) => Err(Refusal::Untaken(why)),
            Err(lost) => Err(lost.into()),
        }
    }

    fn stop(&mut self, session: &SessionId, there: &Value) -> Result<(), Said> {
        let turn = &there["execution_generation"];
        let turn = json!({ "session_id": session.0, "execution_generation": turn });
        self.may("session.interrupt", turn)
    }

    fn free(&mut self, session: &SessionId) -> Result<(), Said> {
        let there = self.there(session)?;
        for given in there.waiting() {
            let mut one = json!({ "session_id": session.0, "admission_id": given["admission_id"] });
            if given["status"] == "unknown" {
                one["execution_generation"] = given["execution_generation"].clone();
                self.ask("prompt.resolve_unknown", one)?;
            } else if given["client"]["name"] == FLOW {
                self.may("prompt.cancel", one)?;
            }
        }
        match there.works() {
            true => self.stop(session, &there),
            false => Ok(()),
        }
    }

    fn end(&mut self, session: &SessionId) -> Result<(), Said> {
        let there = self.there(session)?;
        let left = json!({
            "session_id": session.0,
            "subscription_id": there["subscription_id"],
            "end_reason": FLOW,
        });
        self.ask("session.detach", left).map(drop)
    }
}

/// How a session is.
trait Standing {
    fn works(&self) -> bool;

    /// What is before it: queued, begun with, or cut by a crash.
    fn waiting(&self) -> impl Iterator<Item = &Value>;

    fn cut(&self) -> bool;
}

impl Standing for Value {
    fn works(&self) -> bool {
        self["running"] == true
    }

    fn waiting(&self) -> impl Iterator<Item = &Value> {
        self["pending"].as_array().into_iter().flatten()
    }

    fn cut(&self) -> bool {
        self.waiting().any(|given| given["status"] == "unknown")
    }
}
