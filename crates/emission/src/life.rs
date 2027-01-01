//! A process that others wait for, by what it holds.

use std::io;
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;

use rustix::event::{PollFd, PollFlags, poll};
use rustix::io::retry_on_intr;
use rustix::net::sockopt::socket_peercred;
use rustix::process::{Pid, PidfdFlags, pidfd_open};

use crate::tuning::SocketPath;

/// A process, for as long as it is there.
pub struct Life(pub OwnedFd);

pub trait Living: Sized {
    /// That of who serves this socket, where there is one.
    fn of(socket: &SocketPath) -> io::Result<Self>;

    fn of_process(process: Pid) -> io::Result<Self>;

    /// Waits for its end.
    fn ends(&self) -> io::Result<()>;
}

impl Living for Life {
    fn of(socket: &SocketPath) -> io::Result<Self> {
        let stream = UnixStream::connect(&socket.0)?;
        Self::of_process(socket_peercred(&stream)?.pid)
    }

    fn of_process(process: Pid) -> io::Result<Self> {
        Ok(Self(pidfd_open(process, PidfdFlags::empty())?))
    }

    fn ends(&self) -> io::Result<()> {
        let mut ended = [PollFd::new(&self.0, PollFlags::IN)];
        Ok(retry_on_intr(|| poll(&mut ended, None)).map(drop)?)
    }
}
