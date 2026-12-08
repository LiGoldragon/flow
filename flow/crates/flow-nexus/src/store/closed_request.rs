//! A request closed by CloseRequest: archived with no answer and no one
//! told, the process that closed it recorded beside it. The family is new
//! in 0.60.0: a store written before holds none and is opened with it
//! registered empty.

use super::FlowStore;
#[cfg(test)]
use super::StoreError;
use super::delivery_record_key::KeysClosedRequest;
use super::logical_delivery::RequestClosure;
pub(crate) use crate::generated::memory::{ClosedRequest, Closer, RequestBinding};
#[cfg(test)]
use sema_engine::QueryPlan;
use sema_engine::{
    AtomicCommit, EngineRecord, FamilyName, MemoryDefinition, MemoryVersion, RecordKey, SchemaHash,
    TableDescriptor, TableName,
};
use signal_flow::RequestId;

pub(super) const CLOSED_REQUEST_TABLE: &str = "flow_nexus_closed_requests";
pub(super) const CLOSED_REQUEST_FAMILY: &str = "flow-nexus-closed-request";
pub(super) const CLOSED_REQUEST_SCHEMA: &str = "flow-nexus-closed-request-v1";

impl EngineRecord for ClosedRequest {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.request_binding.closed_request_key(&self.request_id))
    }
}

impl MemoryDefinition for ClosedRequest {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(CLOSED_REQUEST_SCHEMA)
    }
}

pub(super) trait DescribesClosedRequestTable {
    fn descriptor() -> TableDescriptor<ClosedRequest>;
}

impl DescribesClosedRequestTable for ClosedRequest {
    fn descriptor() -> TableDescriptor<ClosedRequest> {
        TableDescriptor::new(
            TableName::new(CLOSED_REQUEST_TABLE),
            FamilyName::new(CLOSED_REQUEST_FAMILY),
            SchemaHash::for_label(CLOSED_REQUEST_SCHEMA),
        )
    }
}

/// How an open request is ended with no answer: Cancel can tell the
/// distinct receiver of reached work; CloseRequest records its caller
/// without sending a prompt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum RequestEnding {
    Cancelled,
    Closed(Closer),
}

pub(crate) trait ClosesReminders {
    /// How a reminder not yet sent is closed when this ending ends it.
    fn reminder_closure(&self) -> RequestClosure;
}

impl ClosesReminders for RequestEnding {
    fn reminder_closure(&self) -> RequestClosure {
        match self {
            RequestEnding::Cancelled => RequestClosure::Cancelled,
            RequestEnding::Closed(_) => RequestClosure::Closed,
        }
    }
}

pub(crate) trait RecordsClosedRequests {
    /// The commit an ending of the request bound to `request_binding`
    /// begins with: a closed request's record of who closed it, nothing
    /// for a cancelled one.
    fn ending_commit(
        &self,
        ending: &RequestEnding,
        request_binding: &RequestBinding,
        request_id: &RequestId,
    ) -> AtomicCommit;
    /// The record of the request bound to `request_binding`, when
    /// CloseRequest closed it.
    #[cfg(test)]
    fn closed_request(
        &self,
        request_binding: &RequestBinding,
        request_id: &RequestId,
    ) -> Result<Option<ClosedRequest>, StoreError>;
}

impl RecordsClosedRequests for FlowStore {
    fn ending_commit(
        &self,
        ending: &RequestEnding,
        request_binding: &RequestBinding,
        request_id: &RequestId,
    ) -> AtomicCommit {
        let commit = self.engine.begin_atomic_commit();
        match ending {
            RequestEnding::Cancelled => commit,
            RequestEnding::Closed(closer) => commit.assert(
                self.closed_requests,
                ClosedRequest {
                    request_binding: request_binding.clone(),
                    request_id: request_id.clone(),
                    closer: closer.clone(),
                },
            ),
        }
    }

    #[cfg(test)]
    fn closed_request(
        &self,
        request_binding: &RequestBinding,
        request_id: &RequestId,
    ) -> Result<Option<ClosedRequest>, StoreError> {
        Ok(self
            .engine
            .match_records(QueryPlan::key(
                self.closed_requests,
                RecordKey::new(request_binding.closed_request_key(request_id)),
            ))?
            .records()
            .first()
            .cloned())
    }
}
