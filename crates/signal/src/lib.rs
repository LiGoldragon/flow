//! The Flow Nexus's ordinary contract, generated from `ethos/signal.ethos`,
//! and what its public socket is given, [`Call`], from `ethos/call.ethos`.

extern crate self as signal_flow;

#[rustfmt::skip]
#[path = "generated/call.rs"]
mod call;
#[rustfmt::skip]
#[path = "generated/signal.rs"]
mod generated;
pub mod id;

pub use call::Call;
pub use generated::*;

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
