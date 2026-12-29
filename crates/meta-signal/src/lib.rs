//! The Flow Nexus's meta contract, generated from `logos/signal.logos`.

#[rustfmt::skip]
#[path = "generated/signal.rs"]
mod generated;

pub use generated::*;

use signal_flow::Refusal;
use translator_contract::Archive;

/// The Settings at rest, in the Nexus's place.
pub const SETTINGS: Archive = Archive("settings.signal");

/// The refusals which are also answers of their own.
impl From<Refusal> for Output {
    fn from(refusal: Refusal) -> Self {
        match refusal {
            Refusal::NoHandover => Self::NoHandover,
            Refusal::NoHandoverFile(path) => Self::NoHandoverFile(path),
            refusal => Self::Refused(refusal),
        }
    }
}
