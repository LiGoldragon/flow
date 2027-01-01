//! A flow's own way to its translator, over the link made for the flow.

use std::env;
use std::io::{self, ErrorKind};
use std::path::PathBuf;

use flow_emission::tuning::Directory;
use flow_emission::{Beginning, FLOW_DIRECTORY, FLOW_SOCKET, Leaving, Linking};
use nexus::Unobserved;
use signal_flow::SessionId;
use translator::Worded;
use translator_contract::{CLASSIC_STOCK_LIMITS, Connection, FirstAnswer};

/// The translator's socket, as this process's environment names it.
pub struct OwnSocket(PathBuf);

pub trait Reaching: Sized {
    fn of_process() -> io::Result<Self>;

    /// That of this session's flow, where it is in a harness with many others.
    fn of_session(session: &SessionId) -> io::Result<Self>;

    /// What a request is answered: Unsubmitted, where nobody was there to be
    /// asked, or whoever was closed without having read it; and Unanswered, where
    /// it ended after that.
    fn answered(&self, request: &str) -> io::Result<String>;

    /// Leaves a request that nobody heard, for when somebody is there again, and gives
    /// where.
    fn leave(&self, request: &str) -> io::Result<PathBuf>;
}

impl Reaching for OwnSocket {
    fn of_process() -> io::Result<Self> {
        env::var(FLOW_SOCKET)
            .map(|path| Self(path.into()))
            .map_err(|error| io::Error::other(format!("{FLOW_SOCKET}: {error}")))
    }

    fn of_session(session: &SessionId) -> io::Result<Self> {
        env::var(FLOW_DIRECTORY)
            .map(|directory| Self(Directory(directory).socket_link(&session.flow())))
            .map_err(|error| io::Error::other(format!("{FLOW_DIRECTORY}: {error}")))
    }

    fn answered(&self, request: &str) -> io::Result<String> {
        let answered = Connection::connect(&self.0, FirstAnswer::Unbounded, CLASSIC_STOCK_LIMITS)
            .and_then(|translator| {
                translator.submit_text(request)?;
                translator.read_text()
            });
        match answered.as_ref().map_err(io::Error::kind) {
            Err(
                ErrorKind::NotFound
                | ErrorKind::ConnectionRefused
                | ErrorKind::BrokenPipe
                | ErrorKind::ConnectionReset,
            ) => Ok(Unobserved::Unsubmitted.word()),
            Err(ErrorKind::UnexpectedEof) => Ok(Unobserved::Unanswered.word()),
            _ => answered,
        }
    }

    fn leave(&self, request: &str) -> io::Result<PathBuf> {
        self.0.leave(request)
    }
}

/// The one argument a program is given.
pub trait Given: Sized {
    fn given() -> io::Result<Self>;
}

impl<Value: Worded> Given for Value {
    fn given() -> io::Result<Self> {
        let datom = env::args().nth(1).unwrap_or_default();
        Self::read(&datom).map_err(|error| io::Error::other(error.word()))
    }
}
