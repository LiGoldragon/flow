//! Archived formats no open reads any more, kept as test fixtures alone.
//!
//! The queue delivery attempt as v10 stored it, the ordered replacement as
//! v1, and the successor intent as v3 and v4. The memory-bytes pins prove
//! each archives as the frozen hand type of its era did. The guard tests
//! write real rows of them into a store this format wrote, and prove that
//! store is refused before any write. Nothing upgrades a store from them.

use super::ReadsFlowMemory as _;
use super::ordered_replacement::OrderedLaunch;
use crate::generated::memory::{
    AbsenceRecord, EmergencyRefreshWithoutHandover_Data, NativeDeliveryReceipt,
    NativeHistoryAnchor, NativeRequestId, Predecessor, Read_Data, ThreadId,
};
use meta_signal_flow::{
    QueueAttemptId, QueueEvidence, QueueRequestId, QueueResolutionRecord, Undecided,
};
use rkyv::{Archive, Deserialize, Serialize};
use sema_engine::{EngineRecord, FamilyName, RecordKey, SchemaHash, TableDescriptor};
use signal_flow::{Address, FlowId, HarnessKind, LaunchRequestId};

#[derive(Archive, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub(crate) enum QueueDeliveryPhaseV10 {
    Prepared,
    Uncertain(Option<Undecided>),
    ReceiptRecorded(NativeDeliveryReceipt),
    Settled(NativeDeliveryReceipt),
    Read(Read_Data),
    Absent(AbsenceRecord),
    Resolved(QueueResolutionRecord),
}

#[derive(Archive, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub(crate) struct QueueDeliveryAttemptV10 {
    pub(crate) queue_request_id: QueueRequestId,
    pub(crate) queue_attempt_id: QueueAttemptId,
    pub(crate) native_request_id: NativeRequestId,
    pub(crate) flow_id: FlowId,
    pub(crate) thread_id: ThreadId,
    pub(crate) harness_kind: HarnessKind,
    pub(crate) native_history_anchor: NativeHistoryAnchor,
    pub(crate) address: Address,
    pub(crate) queue_evidence: QueueEvidence,
    pub(crate) queue_delivery_phase: QueueDeliveryPhaseV10,
}

/// `ReplacementOrder` as v1 stored it: a Refresh names no caller.
#[derive(Archive, Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) enum ReplacementOrderV1 {
    Refresh,
    Launch(Box<OrderedLaunch>),
    Restart,
}

/// One replacement ordered at an Address, as v1 stored it.
#[derive(Archive, Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct OrderedReplacementV1 {
    pub(crate) address: Address,
    pub(crate) predecessor: Predecessor,
    pub(crate) replacement_order: ReplacementOrderV1,
}

impl EngineRecord for OrderedReplacementV1 {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(super::FlowStore::address_record_key(&self.address))
    }
}

/// `SuccessionCause` as v3 stored it.
#[derive(Archive, Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) enum SuccessionCauseV3 {
    Refresh,
    Exit,
    Ordered,
    Replace,
}

#[derive(Archive, Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct SuccessorIntentV3 {
    pub(crate) address: Address,
    pub(crate) predecessor: Predecessor,
    pub(crate) succession_cause: SuccessionCauseV3,
    pub(crate) launch_request_id: LaunchRequestId,
}

impl EngineRecord for SuccessorIntentV3 {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(super::FlowStore::address_record_key(&self.address))
    }
}

/// `SuccessionCause` as v4 stored it: `Ordered` names no caller.
#[derive(Archive, Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) enum SuccessionCauseV4 {
    Refresh,
    Exit,
    Ordered,
    Replace,
    EmergencyRefreshWithoutHandover(EmergencyRefreshWithoutHandover_Data),
}

#[derive(Archive, Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct SuccessorIntentV4 {
    pub(crate) address: Address,
    pub(crate) predecessor: Predecessor,
    pub(crate) succession_cause: SuccessionCauseV4,
    pub(crate) launch_request_id: LaunchRequestId,
}

impl EngineRecord for SuccessorIntentV4 {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(super::FlowStore::address_record_key(&self.address))
    }
}

/// The table an archived record's family stands under, as the earlier
/// writer registered it.
pub(crate) trait DescribesArchivedTable: EngineRecord + Sized {
    fn descriptor() -> TableDescriptor<Self>;
}

/// The ordered-replacement family under the identity 0.56.x gave it.
impl DescribesArchivedTable for OrderedReplacementV1 {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            super::ordered_replacement::ORDERED_REPLACEMENT_TABLE_NAME,
            FamilyName::new(super::ordered_replacement::ORDERED_REPLACEMENT_FAMILY),
            SchemaHash::for_label(super::refresh_caller_upgrade::ORDERED_REPLACEMENT_SCHEMA_V1),
        )
    }
}

/// The successor-intent family under the identity 0.53.2 gave it.
impl DescribesArchivedTable for SuccessorIntentV3 {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            super::successor::SUCCESSOR_INTENT_TABLE_NAME,
            FamilyName::new(super::successor::SUCCESSOR_INTENT_FAMILY),
            SchemaHash::for_label("flow-nexus-successor-intent-v3"),
        )
    }
}

/// The successor-intent family under the identity the recovery step gave it.
impl DescribesArchivedTable for SuccessorIntentV4 {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            super::successor::SUCCESSOR_INTENT_TABLE_NAME,
            FamilyName::new(super::successor::SUCCESSOR_INTENT_FAMILY),
            SchemaHash::for_label(super::successor_upgrade::SUCCESSOR_INTENT_SCHEMA_V4),
        )
    }
}
