//! The Flow Nexus, on its two sockets, in the place it is started in: once
//! its translator is there.

use std::io;
use std::os::unix::net::UnixStream;

use flow_nexus::{Asked, Flows, Placed, Resuming};
use meta_signal_flow::Answerable as _;
use rustix::fs::inotify::{CreateFlags, WatchFlags, add_watch, init};
use signal_flow::{Answerable as _, Call};
use translator_contract::{NEXUS, NEXUS_META, Serving, Socket, Speaking, TRANSLATOR};

fn main() -> io::Result<()> {
    let flows = Flows::open()?;
    let set = flows.clone();
    NEXUS_META.serve(move |mut stream| {
        let input: meta_signal_flow::Input = stream.hear()?;
        stream.say(&input.answer(&set))
    })?;
    TRANSLATOR.wait()?;
    flows
        .resume()
        .map_err(|refusal| io::Error::other(format!("{refusal:?}")))?;
    NEXUS
        .serve(move |mut stream| {
            let call: Call = stream.hear()?;
            let asked = Asked {
                flows: flows.clone(),
                caller: call.flow_id_option,
            };
            stream.say(&call.input.answer(&asked))
        })?
        .join()
        .map_err(|_| io::Error::other("nexus"))
}

trait Awaiting {
    /// Waits until somebody serves here.
    fn wait(&self) -> io::Result<()>;
}

impl Awaiting for Socket {
    fn wait(&self) -> io::Result<()> {
        let created = init(CreateFlags::CLOEXEC)?;
        add_watch(&created, ".", WatchFlags::CREATE)?;
        while UnixStream::connect(self.0).is_err() {
            rustix::io::read(&created, &mut [0; 4096])?;
        }
        Ok(())
    }
}
