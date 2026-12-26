//! What the translator holds of its own: its Tuning, one signal archive, read
//! at each call.

use signal_curriculum_nexus::Target;
use signal_flow::Refusal;
use translator_contract::{PROGRAMS, Resting};

use crate::tuning::{Harness, Tuning};

pub trait Declared: Sized {
    /// The Tuning, as it is now.
    fn held() -> Result<Self, Refusal>;

    fn harness(&self, target: &Target) -> Result<&Harness, Refusal>;
}

impl Declared for Tuning {
    fn held() -> Result<Self, Refusal> {
        PROGRAMS
            .read()
            .map_err(|error| Refusal::Unmade(error.to_string()))
    }

    fn harness(&self, target: &Target) -> Result<&Harness, Refusal> {
        let mut harnesses = self.harness_vector.iter();
        harnesses
            .find(|harness| harness.target == *target)
            .ok_or_else(|| Refusal::UnknownHarness(target.clone()))
    }
}
