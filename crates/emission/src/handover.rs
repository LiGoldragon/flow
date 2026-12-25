use nexus::Unobserved;
use signal_flow::{Refusal, Text};
use translator_contract::Emittable;

use crate::ReadHandover;

impl Emittable for ReadHandover {
    type Outcome = Result<Text, Refusal>;

    fn emit(&self) -> Result<Self::Outcome, Unobserved> {
        Ok(std::fs::read_to_string(&self.path.0)
            .map(Text)
            .map_err(|_| Refusal::NoHandoverFile(self.path.clone())))
    }
}
