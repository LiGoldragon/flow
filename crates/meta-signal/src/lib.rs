//! The Flow Nexus's meta contract, generated from `ethos/signal.ethos`.

#[rustfmt::skip]
#[path = "generated/signal.rs"]
mod generated;

pub use generated::*;

use translator_contract::Archive;

/// The Settings at rest, in the Nexus's place.
pub const SETTINGS: Archive = Archive("settings.signal");
