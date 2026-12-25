//! What the Flow Nexus wants done in the world, generated from
//! `ethos/emission.ethos`, and, under `emit`, the call that does each.

#[rustfmt::skip]
#[path = "generated/emission.rs"]
mod generated;
#[cfg(feature = "emit")]
mod harness;
#[cfg(feature = "emit")]
mod herdr;
#[cfg(feature = "emit")]
mod link;

pub use generated::*;
#[cfg(feature = "emit")]
pub use link::{FLOW_ID, FLOW_SOCKET};
