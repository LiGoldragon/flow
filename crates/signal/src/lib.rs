//! The Flow Nexus's ordinary contract, generated from `ethos/signal.ethos`,
//! and what travels on its public socket, [`call`], from `ethos/call.ethos`.

extern crate self as signal_flow;

#[allow(clippy::wrong_self_convention)]
#[rustfmt::skip]
#[path = "generated/call.rs"]
pub mod call;
#[rustfmt::skip]
#[path = "generated/signal.rs"]
mod generated;
pub mod id;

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

/// The refusals which are also answers of their own.
impl From<Refusal> for Output {
    fn from(refusal: Refusal) -> Self {
        match refusal {
            Refusal::Down(address) => Self::Down(address),
            Refusal::NoHandover => Self::NoHandover,
            Refusal::NoHandoverFile(path) => Self::NoHandoverFile(path),
            refusal => Self::Refused(refusal),
        }
    }
}

impl From<Refusal> for Reached {
    fn from(refusal: Refusal) -> Self {
        match refusal {
            Refusal::Down(address) => Self::Down(address),
            refusal => Self::Refused(refusal),
        }
    }
}
