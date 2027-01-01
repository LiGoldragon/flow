//! Of each flow, one thing at a time.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use signal_flow::FlowId;

/// Who does this of a flow does so alone, for one comes after the other.
pub struct Alone(Mutex<BTreeMap<String, Arc<Mutex<()>>>>);

impl Alone {
    pub const fn nobody() -> Self {
        Self(Mutex::new(BTreeMap::new()))
    }
}

pub trait Taking {
    /// Does this alone, of this flow.
    fn alone<Done>(&self, flow: &FlowId, does: impl FnOnce() -> Done) -> Done;
}

impl Taking for Alone {
    fn alone<Done>(&self, flow: &FlowId, does: impl FnOnce() -> Done) -> Done {
        let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let one = all.entry(flow.0.clone()).or_default().clone();
        drop(all);
        let _alone = one.lock().unwrap_or_else(PoisonError::into_inner);
        does()
    }
}
