//! What the translator holds of its own: its Tuning, one signal archive, read
//! at each call, and the way it has into each harness by that.

use signal_curriculum_nexus::Target;
use signal_flow::Refusal;
use translator_contract::{PROGRAMS, Resting};

use crate::emit::Harnessing;
use crate::gateway::Gated;
use crate::herdr::Paned;
use crate::tuning::{Harness, Tuning, Way};

pub trait Declared: Sized {
    /// The Tuning, as it is now, where there is one.
    fn held() -> Result<Self, Refusal>;

    fn harness(&self, target: &Target) -> Result<&Harness, Refusal>;

    fn way(&self, target: &Target) -> Result<Box<dyn Harnessing + '_>, Refusal>;
}

impl Declared for Tuning {
    fn held() -> Result<Self, Refusal> {
        PROGRAMS.read().map_err(|_| Refusal::Untuned)
    }

    fn harness(&self, target: &Target) -> Result<&Harness, Refusal> {
        let mut harnesses = self.harness_vector.iter();
        harnesses
            .find(|harness| harness.target == *target)
            .ok_or_else(|| Refusal::UnknownHarness(target.clone()))
    }

    fn way(&self, target: &Target) -> Result<Box<dyn Harnessing + '_>, Refusal> {
        let (tuning, harness) = (self, self.harness(target)?);
        Ok(match &harness.way {
            Way::Pane(keys) => Box::new(Paned { tuning, keys }),
            Way::Gateway(gateway) => Box::new(Gated {
                tuning,
                harness,
                gateway,
            }),
        })
    }
}
