//! Fable protection: the flow of a Faculty the meta ProtectedFaculties
//! names is kept. It is never refreshed for its model's threshold. Every
//! other act on it is answered as for any Faculty, to any caller.

use crate::store::{FlowStore, ManagesMetaflowState, StoreError};
use signal_flow::Faculty;

/// Which flows a store protects.
pub trait ProtectsFlows {
    /// The protected Faculty `flow_id` is Awake as, or its restart holds;
    /// None when its Faculty is not protected or it has none.
    fn protected_faculty(&self, flow_id: &str) -> Result<Option<Faculty>, StoreError>;
}

impl ProtectsFlows for FlowStore {
    fn protected_faculty(&self, flow_id: &str) -> Result<Option<Faculty>, StoreError> {
        use crate::store::metaflow::SleepsMetaflows;
        use crate::store::restart::RecordsRestarts;
        let faculty = match self.metaflow_awake_as(flow_id)? {
            Some(metaflow) => Some(metaflow.faculty),
            None => self.restart_record(flow_id)?.map(|record| record.faculty),
        };
        Ok(match faculty {
            Some(faculty) if self.protects(&faculty)? => Some(faculty),
            _ => None,
        })
    }
}
