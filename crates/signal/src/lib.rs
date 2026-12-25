//! The Flow Nexus's ordinary contract, generated from `ethos/signal.ethos`,
//! and what travels on its public socket, [`call`], from `ethos/call.ethos`.

extern crate self as signal_flow;

#[rustfmt::skip]
#[path = "generated/call.rs"]
pub mod call;
#[rustfmt::skip]
#[path = "generated/signal.rs"]
mod generated;

pub use generated::*;

use nexus_exchange::{ComponentName, ComponentTitle, Named};

/// The Flow Nexus, which its sockets and its Matrix are named after.
pub struct FlowNexus;

impl Named for FlowNexus {
    fn name() -> ComponentName {
        ComponentName("flow".into())
    }

    fn title() -> ComponentTitle {
        ComponentTitle("Flow".into())
    }
}
