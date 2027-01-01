//! The Flow Nexus, on its two sockets, in the place it is started in. What it
//! is asked before all that was there is taken up waits until then.

use std::io;
use std::sync::{Arc, OnceLock};

use flow_nexus::{Asked, Flows, Placed, Resuming};
use meta_signal_flow::Answerable as _;
use signal_flow::{Answerable as _, Call};
use translator_contract::{CLASSIC_STOCK_LIMITS as LIMITS, NEXUS, NEXUS_META, Serving, Speaking};

fn main() -> io::Result<()> {
    let flows = Flows::open()?;
    let set = flows.clone();
    NEXUS_META.with_limits(LIMITS).serve(move |mut stream| {
        let input: meta_signal_flow::Input = stream.hear()?;
        stream.say(&input.answer(&set))
    })?;
    let resumed = Arc::new(OnceLock::new());
    let (up, asked) = (resumed.clone(), flows.clone());
    let served = NEXUS.with_limits(LIMITS).serve(move |mut stream| {
        let call: Call = stream.hear()?;
        up.wait();
        let asked = Asked {
            flows: asked.clone(),
            caller: call.flow_id_option,
            left: call.left_option,
        };
        stream.say(&call.input.answer(&asked))
    })?;
    flows
        .resume()
        .map_err(|refusal| io::Error::other(format!("{refusal:?}")))?;
    resumed.get_or_init(|| ());
    served.join().map_err(|_| io::Error::other("nexus"))
}
