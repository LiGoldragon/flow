//! What the translator holds of its own: its Tuning, one signal archive, read
//! at each call, and the socket its flows reach it on.

use std::path::PathBuf;
use std::sync::OnceLock;
use std::{fs, io};

use signal::{ByteViewable, Restorable, Signal, Signalizable};
use signal_curriculum_nexus::Target;
use signal_flow::Refusal;

use crate::tuning::{Answering, Harness, Output, Tuning};

/// Set once, as the translator starts.
pub static OWN: OnceLock<Own> = OnceLock::new();

#[derive(Debug)]
pub struct Own {
    pub tuning: PathBuf,
    pub socket: PathBuf,
}

pub trait Tuned {
    /// The Tuning, as it is now.
    fn tuning(&self) -> Result<Tuning, Refusal>;
}

impl Tuned for OnceLock<Own> {
    fn tuning(&self) -> Result<Tuning, Refusal> {
        let own = self.get().ok_or(Refusal::Untuned)?;
        own.read_tuning().map_err(|_| Refusal::Untuned)
    }
}

impl Answering for Own {
    /// Written whole beside the one before, then put in its place.
    fn tune(&self, tuning: &Tuning) -> Result<(), Output> {
        let next = self.tuning.with_extension("next");
        tuning
            .signalize()
            .map_err(io::Error::other)
            .and_then(|archive| fs::write(&next, archive.bytes()))
            .and_then(|()| fs::rename(&next, &self.tuning))
            .map_err(|error| Output::Unkept(error.to_string()))
    }

    fn read_tuning(&self) -> Result<Tuning, Output> {
        let archive = fs::read(&self.tuning).map_err(|_| Output::Untuned)?;
        Signal::from(archive).restore().map_err(|_| Output::Untuned)
    }
}

pub trait Declared {
    fn harness(&self, target: &Target) -> Result<&Harness, Refusal>;
}

impl Declared for Tuning {
    fn harness(&self, target: &Target) -> Result<&Harness, Refusal> {
        let mut harnesses = self.harness_vector.iter();
        harnesses
            .find(|harness| harness.target == *target)
            .ok_or_else(|| Refusal::UnknownHarness(target.clone()))
    }
}
