//! A flow's own way to its translator, over the link made for the flow.

use std::env;
use std::io::{self, Read, Write};
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;

use flow_emission::tuning::Directory;
use flow_emission::{Beginning, FLOW_DIRECTORY, FLOW_SOCKET, Linking};
use signal_flow::SessionId;
use translator::Worded;

/// The translator's socket, as this process's environment names it.
pub struct OwnSocket(PathBuf);

pub trait Reaching: Sized {
    fn of_process() -> io::Result<Self>;

    /// That of this session's flow, where it is in a harness with many others.
    fn of_session(session: &SessionId) -> io::Result<Self>;

    /// What a request is answered.
    fn answered(&self, request: &str) -> io::Result<String>;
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
        let mut stream = UnixStream::connect(&self.0)?;
        stream.write_all(request.as_bytes())?;
        stream.shutdown(Shutdown::Write)?;
        let mut answer = String::new();
        match stream.read_to_string(&mut answer)? {
            0 => Err(io::Error::other("no answer came")),
            _ => Ok(answer),
        }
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
