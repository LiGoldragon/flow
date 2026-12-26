//! The Flow Nexus, on its two sockets, in the place it is started in.

use std::io;

use flow_nexus::{Asked, Flows, Placed, Reminding};
use meta_signal_flow::Answerable as _;
use signal_flow::{Answerable as _, Call};
use translator_contract::{NEXUS, NEXUS_META, Serving, Speaking};

fn main() -> io::Result<()> {
    let flows = Flows::open()?;
    let set = flows.clone();
    NEXUS_META.serve(move |mut stream| {
        let input: meta_signal_flow::Input = stream.hear()?;
        stream.say(&input.answer(&set))
    })?;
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
