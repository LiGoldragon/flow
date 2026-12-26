//! What the Flow Nexus wants done in the world, generated from
//! `ethos/emission.ethos`, and, under `emit`, the call that does each, and
//! what the translator is tuned with, from `ethos/tuning.ethos`.

#[rustfmt::skip]
#[path = "generated/emission.rs"]
mod generated;
#[cfg(feature = "emit")]
mod handover;
#[cfg(feature = "emit")]
mod harness;
#[cfg(feature = "emit")]
mod herdr;
#[cfg(feature = "emit")]
mod link;
#[cfg(feature = "emit")]
mod tuned;
#[cfg(feature = "emit")]
#[rustfmt::skip]
#[path = "generated/tuning.rs"]
pub mod tuning;
#[cfg(feature = "emit")]
mod written;

pub use generated::*;
#[cfg(feature = "emit")]
pub use link::{FLOW_ID, FLOW_SOCKET};
#[cfg(feature = "emit")]
pub use tuned::{OWN, Own, Tuned};
#[cfg(feature = "emit")]
pub use written::{Shown, Written};
