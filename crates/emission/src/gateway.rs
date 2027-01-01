//! The way into Hermes, by its gateway: JSON-RPC on a WebSocket. The words
//! here are Hermes's own: its methods, their parameters, and what it answers.
//!
//! A message is given to its queue, where it is kept, and out of that into the
//! turn that runs: one that comes too late for the turn is back in the queue,
//! and begins the next. Steered at once, it would be lost.

use std::error::Error;
use std::net::TcpStream;
use std::process::Command;
use std::time::Duration;

use serde_json::{Value, from_slice, json};
use signal_flow::{Delivered, Effort, PaneId, Refusal, SessionId, Tokens};
use translator::Worded;
use tungstenite::client;
use tungstenite::client::IntoClientRequest;

use crate::emit::Harnessing;
use crate::harness::{Declaring, Joining, Jsoned};
use crate::line::{Asking, Attaching, Line, Said, Saying, Timed};
use crate::link::Linking;
use crate::session::{Beginning, Drawing};
use crate::shown::Reading;
use crate::tuning::{Effect, Gateway_Data, Harness, Tuning};
use crate::{Close, Open, Opened, Prompt, Put, Reaching, Seat, Sized_Data, Still, Title, Untaken};

/// The name Flow has there: its plugin's, and that of who made a session of a
/// flow, or gave it a message.
const FLOW: &str = "flow";

/// A harness reached by this gateway of its own.
pub struct Gated<'tuning> {
    pub tuning: &'tuning Tuning,
    pub harness: &'tuning Harness,
    pub gateway: &'tuning Gateway_Data,
}

impl Harnessing for Gated<'_> {
    /// What was there is settled only once the flow's prompt takes: what waits
    /// behind it in the queue begins then.
    fn open(&self, open: &Open) -> Result<Opened, Refusal> {
        let mut line = self.gateway.attached()?;
        let session_id = match &open.current_option {
            Some(current) => current.session_id.clone(),
            None => line.create(self.session(open)?, &open.address.word())?,
        };
        let there = line.there(&session_id)?;
        let flow_id = session_id.flow();
        let directory = &self.tuning.directory;
        directory.clear(&flow_id);
        let kept = directory
            .keep(&flow_id, &open.system_text)
            .map_err(|error| Refusal::Unmade(error.to_string()));
        let taken = kept.and_then(|()| match line.takes(&session_id, &there)? {
            true => Ok(line.free(&session_id)?),
            false => Err(Refusal::Untaken("the plugin does not find it".to_owned())),
        });
        if taken.is_err() && open.current_option.is_none() {
            directory.clear(&flow_id);
            let _ = line.end(&session_id);
        }
        taken?;
        Ok(Opened {
            flow_id,
            session_id,
            pane_id: there.place(),
        })
    }

    /// Where the gateway was started anew since, the flow's prompt is not there
    /// any more, or a request of its last turn passed the plugin by, it is
    /// opened again first. What a new one is told at its start is not kept
    /// before it begins with it, which the hook tells; all else is in the queue.
    fn prompt(&self, prompt: &Prompt, text: String) -> Result<Put, Refusal> {
        let mut line = self.gateway.attached()?;
        let session = &prompt.seat.session_id;
        let there = line.there(session)?;
        if there.outlives(&prompt.seat.pane_id) || !line.takes(session, &there)? {
            return Ok(Put::Gone);
        }
        if !there.works() {
            line.before(session)?;
            if line.passed(&prompt.seat, &there) {
                return Ok(Put::Gone);
            }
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
        match self.gateway.attached()?.rests(seat) {
            Err(Said::Lost(_)) => Ok(Still::Gone),
            still => Ok(still?),
        }
    }

    /// What he typed there and it has not begun with yet, and what he types
    /// there still, fails for want of its prompt. The hook tells the Nexus of
    /// it before, by the flow's link: so that stays.
    ///
    /// One whose opening was not answered has no place here that is known.
    fn close(&self, close: &Close) -> Result<(), Refusal> {
        let seat = &close.seat;
        if seat.pane_id.0.is_empty() {
            return Ok(());
        }
        let mut line = self.gateway.attached()?;
        self.tuning.directory.unprompt(&seat.flow_id);
        line.free(&seat.session_id)?;
        Ok(line.end(&seat.session_id)?)
    }

    /// One that was opened in a life of the gateway before this one is not.
    fn find(&self, seats: &[&Seat]) -> Result<Vec<Seat>, Refusal> {
        let Ok(mut line) = self.gateway.attach() else {
            return Ok(Vec::new());
        };
        let mut is_there = |seat: &&&Seat| {
            let there = line.there(&seat.session_id);
            there.is_ok_and(|there| !there.outlives(&seat.pane_id))
        };
        let there = seats.iter().filter(|seat| is_there(seat));
        Ok(there.map(|seat| Seat::clone(seat)).collect())
    }

    fn title(&self, title: &Title) -> Result<Put, Refusal> {
        let mut line = self.gateway.attached()?;
        let session = &title.seat.session_id;
        let there = line.there(session)?;
        line.title(session, &there, &title.address.word())?;
        Ok(Put::Received)
    }
}

trait Creating {
    /// What a new session is created with.
    fn session(&self, open: &Open) -> Result<Value, Refusal>;
}

impl Creating for Gated<'_> {
    fn session(&self, open: &Open) -> Result<Value, Refusal> {
        let mut session = json!({
            "request_id": open.session_id.0,
            "client": { "name": FLOW },
            "cwd": open.root_option.as_ref().unwrap_or(&self.tuning.root).0,
            "model": open.model_id.0,
        });
        if let Effort::Native(effort) = &open.effort {
            session["reasoning"] = json!(effort);
        }
        for effect in open.effects(self.harness)? {
            if let Effect::Parameters(text) = effect {
                session.join(text.held()?);
            }
        }
        Ok(session)
    }
}

impl Attaching for Gateway_Data {
    type Line = Line<TcpStream>;

    fn patience(&self) -> [&i64; 2] {
        [&self.call_timeout.0, &self.pause.0]
    }

    /// The program gives an address, and a ticket for one connection to it.
    fn attach(&self) -> Result<Line<TcpStream>, Box<dyn Error>> {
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
        stream.lasts(Some(within));
        let (socket, _) = client(request, stream).map_err(|error| error.to_string())?;
        let mut line = Line {
            socket,
            within,
            // What says what becomes of a turn.
            holds: Box::new(|said| {
                let told = said["params"].take();
                told.turns().then_some(told)
            }),
            told: Vec::new(),
        };
        let named = json!({ "client": { "name": FLOW }, "server_requests": false });
        let named = line.ask("client.capabilities", named);
        named.map_err(Said::why)?;
        Ok(line)
    }
}

/// What is asked of a session, and told of one.
trait Hosting {
    /// How a session is now. What becomes of it is told from then.
    fn there(&mut self, session: &SessionId) -> Result<Value, Said>;

    /// Has what was told of a session before, as far as the gateway keeps that:
    /// asked for more, it gives none.
    fn before(&mut self, session: &SessionId) -> Result<(), Said>;

    /// Waits until a flow's session rests, in the life it was opened in.
    fn rests(&mut self, seat: &Seat) -> Result<Still, Said>;

    /// How each turn of a session ended, as far as that was told.
    fn ends(&self, session: &SessionId) -> impl DoubleEndedIterator<Item = &Value>;

    /// Whether a request of a flow's last turn passed the plugin by, and it was
    /// not opened again since.
    fn passed(&self, seat: &Seat, there: &Value) -> bool;

    /// How a flow that rests now came to: by what was told of its turns.
    fn rested(&self, seat: &Seat, there: &Value) -> Still;

    /// Makes a session, with this title.
    fn create(&mut self, given: Value, title: &str) -> Result<SessionId, Said>;

    /// Gives a session that is so this title, and behind it what no other has.
    fn title(&mut self, session: &SessionId, there: &Value, title: &str) -> Result<(), Said>;

    /// Whether the flow's prompt is there for a session. One that will not take
    /// is Untaken; the gateway refuses it where the plugin is not there.
    fn takes(&mut self, session: &SessionId, there: &Value) -> Result<bool, Refusal>;

    fn stop(&mut self, session: &SessionId, there: &Value) -> Result<(), Said>;

    /// Takes back what Flow gave and is not begun with, stops the turn that
    /// runs, and settles one that a crash has cut: that holds all else.
    fn free(&mut self, session: &SessionId) -> Result<(), Said>;

    /// Nobody goes on with this session.
    fn end(&mut self, session: &SessionId) -> Result<(), Said>;
}

impl Hosting for Line<TcpStream> {
    fn there(&mut self, session: &SessionId) -> Result<Value, Said> {
        let session = json!({ "session_id": session.0, "omit_messages": true });
        self.ask("session.resume", session)
    }

    fn before(&mut self, session: &SessionId) -> Result<(), Said> {
        let there = self.there(session)?;
        let last = there["last_sequence"].as_i64().unwrap_or_default();
        let mut back = last;
        loop {
            let mut told = self.ask(
                "session.events.since",
                json!({
                    "session_id": session.0,
                    "replay_epoch": there["replay_epoch"],
                    "last_sequence": last - back,
                }),
            )?;
            if told["truncated"] != true || back == 0 {
                if let Value::Array(events) = told["events"].take() {
                    self.told
                        .splice(0..0, events.into_iter().filter(Turning::turns));
                }
                return Ok(());
            }
            back /= 2;
        }
    }

    fn rests(&mut self, seat: &Seat) -> Result<Still, Said> {
        let session = &seat.session_id;
        self.before(session)?;
        loop {
            let had = self.told.len();
            let there = self.there(session)?;
            if there.outlives(&seat.pane_id) {
                return Ok(Still::Cut);
            }
            if !there.works() && there.waiting().next().is_none() {
                return Ok(self.rested(seat, &there));
            }
            self.hears(had, None, None)?;
        }
    }

    fn ends(&self, session: &SessionId) -> impl DoubleEndedIterator<Item = &Value> {
        let told = self.told.iter();
        told.filter(|told| told["session_id"] == session.0 && told.ends())
    }

    fn passed(&self, seat: &Seat, there: &Value) -> bool {
        let end = self.ends(&seat.session_id).next_back();
        there.place() != seat.pane_id && end.is_some_and(Turning::passed)
    }

    fn rested(&self, seat: &Seat, there: &Value) -> Still {
        let ends = || self.ends(&seat.session_id);
        if ends().next_back().is_some_and(Turning::cut) {
            return Still::Gone;
        }
        if self.passed(seat, there) {
            return Still::Cut;
        }
        let untaken = ends().filter(|end| end.refused()).map(|end| {
            // A turn begins with all that is queued then.
            let told = self.told.iter();
            let turn = told.filter(|told| told["admission_id"] == end["admission_id"]);
            let given = turn.flat_map(|told| told["payload"].waiting());
            let given = given.filter(|one| one["status"] == "started" && one["steering"] == false);
            let given = given.filter_map(|one| Vec::<Delivered>::shown(one["text"].as_str()?));
            let why = end["payload"]["text"].as_str().unwrap_or_default();
            Untaken {
                delivered_vector: given.flatten().collect(),
                refusal: Refusal::Gateway(why.to_owned()),
            }
        });
        let size = there["info"]["usage"]["context_used"].as_i64();
        Still::Sized(Sized_Data {
            tokens: Tokens(size.unwrap_or_default()),
            untaken_vector: untaken.collect(),
        })
    }

    fn create(&mut self, given: Value, title: &str) -> Result<SessionId, Said> {
        let made = self.ask("session.create", given)?;
        let session = SessionId(made["session_id"].as_str().unwrap_or_default().to_owned());
        self.title(&session, &made, title)?;
        Ok(session)
    }

    fn title(&mut self, session: &SessionId, there: &Value, title: &str) -> Result<(), Said> {
        let title = format!("{title} {}", session.flow().0);
        let named = json!({
            "session_id": session.0,
            "request_id": SessionId::drawn().0,
            "expected_revision": there["revision"],
            "operation": "rename",
            "payload": { "title": title },
        });
        self.ask("session.mutate", named).map(drop)
    }

    fn takes(&mut self, session: &SessionId, there: &Value) -> Result<bool, Refusal> {
        let method = format!("plugin.{FLOW}.takes");
        let model = &there["info"]["model"];
        match self.ask(&method, json!({ "session_id": session.0, "model": model }))? {
            Value::String(why) => Err(Refusal::Untaken(why)),
            takes => Ok(takes == true),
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

    /// Where it is come to: in which life of the gateway, each start being
    /// another, and at which of its turns.
    fn place(&self) -> PaneId;

    /// Whether the gateway was started anew since it was there.
    fn outlives(&self, place: &PaneId) -> bool;
}

impl Standing for Value {
    fn works(&self) -> bool {
        self["running"] == true
    }

    fn waiting(&self) -> impl Iterator<Item = &Value> {
        self["pending"].as_array().into_iter().flatten()
    }

    fn place(&self) -> PaneId {
        let (life, turn) = (&self["authority_epoch"], &self["execution_generation"]);
        PaneId(format!("{life}.{turn}"))
    }

    fn outlives(&self, place: &PaneId) -> bool {
        let life = self["authority_epoch"].to_string();
        place.0.split('.').next() != Some(&life)
    }
}

/// What is told of a turn.
trait Turning {
    /// It is of a turn: what that began with, or how it ended.
    fn turns(&self) -> bool;

    /// It ended, and was a turn of its own: not taken into the one that ran, nor
    /// taken back from the queue, as all in it is where that one is cut.
    fn ends(&self) -> bool;

    /// The gateway was stopped, and has cut it: it warns whoever began it.
    fn cut(&self) -> bool;

    /// A request of it passed the plugin by, as that was loaded anew: the
    /// provider was asked for the name that the session has for its model, and
    /// says it knows none.
    fn passed(&self) -> bool;

    /// It would not take what it was given, and its model was not asked: what
    /// it says is why.
    fn refused(&self) -> bool;
}

impl Turning for Value {
    fn turns(&self) -> bool {
        self["type"] == "session.info" || self["type"] == "message.complete"
    }

    fn ends(&self) -> bool {
        let own = |outcome| self["payload"]["outcome"] == outcome;
        self["type"] == "message.complete" && !own("steered") && !own("cancelled")
    }

    fn cut(&self) -> bool {
        let end = &self["payload"];
        end["status"] == "interrupted" && !end["warning"].is_null()
    }

    fn passed(&self) -> bool {
        let end = &self["payload"];
        let said = end["text"].as_str().unwrap_or_default();
        let said = said.rsplit("Provider said:").next();
        let model = end["usage"]["model"].as_str();
        end["status"] == "error"
            && said
                .zip(model)
                .is_some_and(|(said, model)| said.contains(model))
    }

    fn refused(&self) -> bool {
        let end = &self["payload"];
        end["status"] == "complete" && end["usage"].is_null() && end["persisted_turn"].is_null()
    }
}
