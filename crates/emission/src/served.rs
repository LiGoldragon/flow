//! The server that holds the threads of a harness whose panes are each a window on
//! one. The words here are Codex's own: its methods, their parameters, and what it
//! answers.

use std::error::Error;
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

use rustix::net::sockopt::socket_peercred;
use serde_json::{Value, json};
use signal_flow::SessionId;
use tungstenite::client;

use crate::Still;
use crate::life::Life;
use crate::line::{Asking, Attaching, Heard, Line, Said, Saying, Timed};
use crate::tuning::Served;

/// The name Flow has there.
const FLOW: &str = "flow";

/// A line to the server. A thread that is opened by it stays as it was opened for as
/// long as the line is there, or a window on it is.
pub struct Threads {
    line: Line<UnixStream>,
    /// How long one that is being closed may be open yet.
    pause: Duration,
    /// Which life of the server this is: its process.
    pub life: String,
}

impl Attaching for Served {
    type Line = Threads;

    fn patience(&self) -> [&i64; 2] {
        [&self.call_timeout.0, &self.pause.0]
    }

    fn attach(&self) -> Result<Threads, Box<dyn Error>> {
        let within = Duration::from_millis(self.call_timeout.0.unsigned_abs());
        let stream = UnixStream::connect(&self.socket_path.0)?;
        stream.lasts(Some(within));
        let life = socket_peercred(&stream)?.pid.as_raw_nonzero().to_string();
        let (socket, _) = client("ws://localhost/", stream).map_err(|error| error.to_string())?;
        let mut line = Line {
            socket,
            within,
            holds: Box::new(|_| None),
            told: Vec::new(),
        };
        let named = json!({ "clientInfo": { "name": FLOW, "version": env!("CARGO_PKG_VERSION") } });
        line.ask("initialize", named).map_err(Said::why)?;
        let pause = Duration::from_millis(self.pause.0.unsigned_abs());
        Ok(Threads { line, pause, life })
    }
}

pub trait Threading {
    /// Opens the thread that this request names, or else a new one, under this name.
    /// Before it has one nothing is written of it, and no window opens on it.
    fn open(&mut self, request: Value, name: &str) -> Result<SessionId, Said>;

    /// Stops the turn of a thread, if any.
    fn stop(&mut self, thread: &SessionId) -> Result<(), Said>;

    /// Waits until a thread is loaded no more: what it was opened with is gone then, its
    /// hooks and its tool, and not before. That of a window which has just been closed
    /// may be open for a moment yet. Whoever has it open elsewhere may keep it: so this
    /// waits no longer than a call may take.
    fn unload(&mut self, thread: &SessionId) -> Result<(), Said>;

    /// Waits until a thread rests, and has for so long, or this window of it ends: it is
    /// Gone then.
    fn rests(
        &mut self,
        thread: &SessionId,
        stillness: Duration,
        window: &Life,
    ) -> Result<Still, Said>;
}

impl Threading for Threads {
    fn open(&mut self, mut request: Value, name: &str) -> Result<SessionId, Said> {
        let is_new = request.get("threadId").is_none();
        let opened = if is_new {
            self.line.ask("thread/start", request)?
        } else {
            request["excludeTurns"] = json!(true);
            self.line.ask("thread/resume", request)?
        };
        let thread = opened["thread"]["id"].as_str().unwrap_or_default();
        if is_new {
            let named = json!({ "threadId": thread, "name": name });
            self.line.ask("thread/name/set", named)?;
        }
        Ok(SessionId(thread.to_owned()))
    }

    fn stop(&mut self, thread: &SessionId) -> Result<(), Said> {
        // That which runs, whichever it is.
        let turn = json!({ "threadId": thread.0, "turnId": "" });
        self.line.may("turn/interrupt", turn)
    }

    fn unload(&mut self, thread: &SessionId) -> Result<(), Said> {
        self.heeds(thread);
        // One that rests, and that nobody has open, is opened anew by another
        // configuration: by this, it is not kept once it is left.
        let anew = json!({
            "threadId": thread.0,
            "excludeTurns": true,
            "config": { "thread_unload_delay_secs": 0 },
        });
        let end = Instant::now() + self.line.within;
        while self.standing(thread)?.is_some() && Instant::now() < end {
            self.line.may("thread/resume", anew.clone())?;
            self.line
                .may("thread/unsubscribe", json!({ "threadId": thread.0 }))?;
            self.line
                .hears(self.line.told.len(), Some(self.pause), None)?;
        }
        Ok(())
    }

    fn rests(
        &mut self,
        thread: &SessionId,
        stillness: Duration,
        window: &Life,
    ) -> Result<Still, Said> {
        self.heeds(thread);
        loop {
            let had = self.line.told.len();
            let Some(standing) = self.standing(thread)? else {
                return Ok(Still::Gone);
            };
            let still = (standing != "active").then_some(stillness);
            match self.line.hears(had, still, Some(window))? {
                Heard::More => {}
                Heard::Nothing => return Ok(Still::Resting),
                Heard::Ended => return Ok(Still::Gone),
            }
        }
    }
}

trait Heeding {
    /// Holds what it is told of this thread, and of no other.
    fn heeds(&mut self, thread: &SessionId);

    /// How a thread is, where it is loaded.
    fn standing(&mut self, thread: &SessionId) -> Result<Option<Value>, Said>;
}

impl Heeding for Threads {
    fn heeds(&mut self, thread: &SessionId) {
        let thread = thread.0.clone();
        self.line.holds = Box::new(move |said| {
            let told = said["params"].take();
            (told["threadId"] == thread).then_some(told)
        });
    }

    fn standing(&mut self, thread: &SessionId) -> Result<Option<Value>, Said> {
        let named = json!({ "threadId": thread.0 });
        match self.line.ask("thread/read", named) {
            Err(Said::No(_)) => Ok(None),
            read => {
                let standing = read?["thread"]["status"]["type"].take();
                Ok((standing != "notLoaded").then_some(standing))
            }
        }
    }
}
