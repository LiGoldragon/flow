//! A line to a harness's own server: JSON-RPC on a WebSocket.

use std::error;
use std::io::{ErrorKind, Read, Write};
use std::net::TcpStream;
use std::os::fd::AsFd;
use std::os::unix::net::UnixStream;
use std::thread::sleep;
use std::time::{Duration, Instant};

use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::io::{Errno, retry_on_intr};
use serde_json::{Value, from_str, json};
use signal_flow::Refusal;
use tungstenite::{Error, Message, WebSocket};

use crate::life::Life;

/// Why it does not do what it is asked: it says no, or is there no more.
pub enum Said {
    No(String),
    Lost(String),
}

pub trait Saying {
    fn why(self) -> String;
}

impl Saying for Said {
    fn why(self) -> String {
        let (Self::No(why) | Self::Lost(why)) = self;
        why
    }
}

impl From<Said> for Refusal {
    fn from(said: Said) -> Self {
        Self::Gateway(said.why())
    }
}

/// What has a server of its own.
pub trait Attaching {
    type Line;

    /// The milliseconds a call may take, and those until one that is not there is tried
    /// again.
    fn patience(&self) -> [&i64; 2];

    fn attach(&self) -> Result<Self::Line, Box<dyn error::Error>>;

    /// One that is not there yet is waited for, as long as a call may take.
    fn attached(&self) -> Result<Self::Line, Refusal> {
        let [within, pause] = self
            .patience()
            .map(|lasts| Duration::from_millis(lasts.unsigned_abs()));
        let end = Instant::now() + within;
        loop {
            match self.attach() {
                Ok(line) => return Ok(line),
                Err(why) if Instant::now() > end => return Err(Refusal::Gateway(why.to_string())),
                Err(_) => sleep(pause),
            }
        }
    }
}

/// What a line goes over.
pub trait Timed: Read + Write + AsFd {
    /// A read ends after so long, or never.
    fn lasts(&self, within: Option<Duration>);
}

impl Timed for TcpStream {
    fn lasts(&self, within: Option<Duration>) {
        let _ = self.set_read_timeout(within);
    }
}

impl Timed for UnixStream {
    fn lasts(&self, within: Option<Duration>) {
        let _ = self.set_read_timeout(within);
    }
}

/// What is held of what it says by itself.
pub type Holds = Box<dyn Fn(&mut Value) -> Option<Value>>;

/// A connection to it, and what it told of by itself and was not looked at yet, as
/// far as that is one of those it Holds.
pub struct Line<Stream> {
    pub socket: WebSocket<Stream>,
    pub within: Duration,
    pub holds: Holds,
    pub told: Vec<Value>,
}

/// What a wait for more came to.
pub enum Heard {
    More,
    Nothing,
    /// The process beside it ended.
    Ended,
}

pub trait Asking {
    fn ask(&mut self, method: &str, given: Value) -> Result<Value, Said>;

    /// Asked, where it is as well if it says no.
    fn may(&mut self, method: &str, given: Value) -> Result<(), Said>;

    /// Waits until it has told of more than so many: no longer than this, or for ever,
    /// and no longer than this process is there.
    fn hears(
        &mut self,
        had: usize,
        within: Option<Duration>,
        beside: Option<&Life>,
    ) -> Result<Heard, Said>;
}

impl<Stream: Timed> Asking for Line<Stream> {
    fn ask(&mut self, method: &str, given: Value) -> Result<Value, Said> {
        let request = json!({ "jsonrpc": "2.0", "id": method, "method": method, "params": given });
        let lost = |error: Error| Said::Lost(error.to_string());
        self.socket
            .send(Message::text(request.to_string()))
            .map_err(lost)?;
        self.socket.get_ref().lasts(Some(self.within));
        loop {
            let mut said = self.hear().map_err(lost)?;
            if said["id"] != method {
                self.told.extend((self.holds)(&mut said));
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

    fn hears(
        &mut self,
        had: usize,
        within: Option<Duration>,
        beside: Option<&Life>,
    ) -> Result<Heard, Said> {
        let end = within.map(|within| Instant::now() + within);
        // What came with the last that was read is not in the socket any more.
        self.socket.get_ref().lasts(Some(Duration::from_millis(1)));
        loop {
            match self.hear() {
                Ok(mut said) => self.told.extend((self.holds)(&mut said)),
                Err(Error::Io(error))
                    if [ErrorKind::WouldBlock, ErrorKind::TimedOut].contains(&error.kind()) =>
                {
                    let left = end.map(|end| end - Instant::now());
                    let left = left.and_then(|left| Timespec::try_from(left).ok());
                    let mut waited = vec![PollFd::new(self.socket.get_ref(), PollFlags::IN)];
                    waited.extend(beside.map(|life| PollFd::new(&life.0, PollFlags::IN)));
                    let lost = |error: Errno| Said::Lost(error.to_string());
                    let more = retry_on_intr(|| poll(&mut waited, left.as_ref())).map_err(lost)?;
                    if more == 0 {
                        return Ok(Heard::Nothing);
                    }
                    if waited.iter().skip(1).any(|life| !life.revents().is_empty()) {
                        return Ok(Heard::Ended);
                    }
                }
                Err(error) => return Err(Said::Lost(error.to_string())),
            }
            if self.told.len() > had {
                return Ok(Heard::More);
            }
        }
    }
}

trait Hearing {
    /// The next it says.
    fn hear(&mut self) -> Result<Value, Error>;
}

impl<Stream: Timed> Hearing for Line<Stream> {
    fn hear(&mut self) -> Result<Value, Error> {
        loop {
            if let Message::Text(text) = self.socket.read()? {
                return from_str(&text).map_err(|error| Error::Io(error.into()));
            }
        }
    }
}
