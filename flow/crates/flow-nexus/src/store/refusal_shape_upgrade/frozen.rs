//! The records of the nine families that hold a start rejection, as Flow 0.92
//! archived them, and what each becomes.
//!
//! Ethos Zero 32.4.0 declares two refusals another way. The leave-out
//! refusal was an enum of one variant, `UnknownFeature`; it is now a struct
//! of the leave-out. The tool-catalog refusal was an enum of one variant,
//! `Unenforceable`, holding the harness and the observation; it is now a
//! struct of those two fields. Each archives one byte narrower, so a record
//! that holds either, at any depth, reads through the wrong layout unless it
//! is read as 0.92 wrote it.
//!
//! A frozen type below repeats the 0.92 declaration of every type on the path
//! from a stored record down to a refusal, and holds the live type wherever
//! the two declare the same bytes. Each frozen record keeps the key and the
//! identity 0.92 gave its family; the live record of the family has moved to
//! the identity after it.

use crate::generated::memory::{
    ArchivedCursor, CurrentLogicalDelivery, DeliverCall, DeliveryAdmission, LogicalDeliveryEvent,
    Replacement, Sender, StoredLaunchOutcome, StoredSendOutcome, SupersededHandover,
};
use crate::generated::send_tool::{
    Archived_Data, ContentSha256, Kept_Data, LegacyUnknown_Data, SendCall, SendOutcome,
    SendRefusal, Target, ToolCallKey,
};
use crate::generated::starter::{LaunchedRecord, ReplacedRecord};
use crate::herdr::launch::NoPaneEvidence;
use crate::store::delivery_record_key::KeysDeliveryRecord as _;
use crate::store::launch_no_pane::LaunchNoPaneRecord;
use crate::store::launch_reservation_owner::{ClaimAttemptPhase, LaunchClaimAttempt};
use crate::store::logical_delivery::KeysDeliverCalls as _;
use crate::store::native_absence::{NativeAbsence, NativeAbsenceRecord};
use crate::store::send_call::KeysToolCall as _;
use rkyv::{Archive, Deserialize as RkyvDeserialize, Serialize as RkyvSerialize};
use sema_engine::{
    Decision, EngineRecord, MemoryDefinition, MemoryVersion, RecordKey, SchemaHash, UpgradeFrom,
};
use signal_flow as current;

pub(crate) const LAUNCH_OUTCOME_SCHEMA_092: &str = "flow-nexus-launch-outcome-v12";
pub(crate) const LAUNCH_CLAIM_ATTEMPT_SCHEMA_092: &str = "flow-nexus-launch-claim-attempt-v2";
pub(crate) const LAUNCH_NO_PANE_SCHEMA_092: &str = "flow-nexus-launch-no-pane-v2";
pub(crate) const NATIVE_ABSENCE_SCHEMA_092: &str = "flow-nexus-native-absence-v2";
pub(crate) const DELIVER_CALL_SCHEMA_092: &str = "flow-nexus-deliver-call-v2";
pub(crate) const SEND_OUTCOME_SCHEMA_092: &str = "flow-nexus-send-outcome-v10";
pub(crate) const SEND_CALL_SCHEMA_092: &str = "flow-nexus-send-call-v10";
pub(crate) const LOGICAL_DELIVERY_CURRENT_SCHEMA_092: &str =
    "flow-nexus-logical-delivery-current-v8";
pub(crate) const LOGICAL_DELIVERY_EVENT_SCHEMA_092: &str = "flow-nexus-logical-delivery-event-v7";

// ---- the refusals, as 0.92 declared them ----

/// The tool-catalog refusal as 0.92 declared it: an enum of one variant.
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) enum ToolCatalogRefusal092 {
    Unenforceable(Unenforceable092),
}

#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct Unenforceable092 {
    pub(crate) harness_kind: flow_ethos::HarnessKind,
    pub(crate) tool_catalog_observation: current::ToolCatalogObservation,
}

/// The leave-out refusal as 0.92 declared it: an enum of one variant.
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) enum LeaveOutRefusal092 {
    UnknownFeature(current::LeaveOut),
}

/// The start rejection as 0.92 declared it: the variants of the live one in
/// the same order, the two refusals above in their 0.92 shape.
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) enum StartRejection092 {
    CompositionRefused(current::CompositionRefusal),
    MalformedHarnessFlags(current::HarnessFlagsRefusal),
    LaunchRequestConflict,
    LaunchPersistenceRefused,
    NativeLaunchRefused(current::NativeLaunchRefusal),
    BindingRefused(current::BindingRefusal),
    RegistrationRefused(current::RegistrationRefusal),
    IntentPersistenceRefused,
    OriginUnavailable,
    AddressAwake,
    ContextRefused(current::ContextRefusal),
    LeaveOutRefused(LeaveOutRefusal092),
    HarnessSpawnRefused(current::HarnessSpawnRefusal),
    ModelRefused(current::ModelRefusal),
    Undeclared,
    TopicRefused(flow_ethos::Topic),
    ToolCatalogRefused(ToolCatalogRefusal092),
    ParkedLaunchDropped,
    StartRequired,
}

impl From<ToolCatalogRefusal092> for current::ToolCatalogRefusal {
    fn from(before: ToolCatalogRefusal092) -> Self {
        match before {
            ToolCatalogRefusal092::Unenforceable(refusal) => Self {
                harness_kind: refusal.harness_kind,
                tool_catalog_observation: refusal.tool_catalog_observation,
            },
        }
    }
}

impl From<LeaveOutRefusal092> for current::LeaveOutRefusal {
    fn from(before: LeaveOutRefusal092) -> Self {
        match before {
            LeaveOutRefusal092::UnknownFeature(leave_out) => Self(leave_out),
        }
    }
}

impl From<StartRejection092> for current::StartRejection {
    fn from(before: StartRejection092) -> Self {
        use StartRejection092 as Then;
        use current::StartRejection as Now;
        match before {
            Then::CompositionRefused(refusal) => Now::CompositionRefused(refusal),
            Then::MalformedHarnessFlags(refusal) => Now::MalformedHarnessFlags(refusal),
            Then::LaunchRequestConflict => Now::LaunchRequestConflict,
            Then::LaunchPersistenceRefused => Now::LaunchPersistenceRefused,
            Then::NativeLaunchRefused(refusal) => Now::NativeLaunchRefused(refusal),
            Then::BindingRefused(refusal) => Now::BindingRefused(refusal),
            Then::RegistrationRefused(refusal) => Now::RegistrationRefused(refusal),
            Then::IntentPersistenceRefused => Now::IntentPersistenceRefused,
            Then::OriginUnavailable => Now::OriginUnavailable,
            Then::AddressAwake => Now::AddressAwake,
            Then::ContextRefused(refusal) => Now::ContextRefused(refusal),
            Then::LeaveOutRefused(refusal) => Now::LeaveOutRefused(refusal.into()),
            Then::HarnessSpawnRefused(refusal) => Now::HarnessSpawnRefused(refusal),
            Then::ModelRefused(refusal) => Now::ModelRefused(refusal),
            Then::Undeclared => Now::Undeclared,
            Then::TopicRefused(topic) => Now::TopicRefused(topic),
            Then::ToolCatalogRefused(refusal) => Now::ToolCatalogRefused(refusal.into()),
            Then::ParkedLaunchDropped => Now::ParkedLaunchDropped,
            Then::StartRequired => Now::StartRequired,
        }
    }
}

// ---- what holds a start rejection, as 0.92 declared it ----

#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) enum ReplaceRejection092 {
    PredecessorAbsent,
    UnknownPredecessor,
    PredecessorStopped,
    LaunchRefused(StartRejection092),
    Locked,
}

impl From<ReplaceRejection092> for current::ReplaceRejection {
    fn from(before: ReplaceRejection092) -> Self {
        match before {
            ReplaceRejection092::PredecessorAbsent => Self::PredecessorAbsent,
            ReplaceRejection092::UnknownPredecessor => Self::UnknownPredecessor,
            ReplaceRejection092::PredecessorStopped => Self::PredecessorStopped,
            ReplaceRejection092::LaunchRefused(rejection) => Self::LaunchRefused(rejection.into()),
            ReplaceRejection092::Locked => Self::Locked,
        }
    }
}

#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) enum RetryCause092 {
    HistoryAbsent,
    HandOverRefused,
    OwnerResolvedAbsent,
    WakeRefused(StartRejection092),
}

impl From<RetryCause092> for current::RetryCause {
    fn from(before: RetryCause092) -> Self {
        match before {
            RetryCause092::HistoryAbsent => Self::HistoryAbsent,
            RetryCause092::HandOverRefused => Self::HandOverRefused,
            RetryCause092::OwnerResolvedAbsent => Self::OwnerResolvedAbsent,
            RetryCause092::WakeRefused(rejection) => Self::WakeRefused(rejection.into()),
        }
    }
}

#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) enum DeliveryState092 {
    Queued,
    Attempting,
    Retryable(RetryCause092),
    Uncertain,
    Delivered(current::NativeReceipt),
    Read,
    Failed(current::Refusal),
    Withdrawn,
    Archived,
    Abandoned,
}

impl From<DeliveryState092> for current::DeliveryState {
    fn from(before: DeliveryState092) -> Self {
        match before {
            DeliveryState092::Queued => Self::Queued,
            DeliveryState092::Attempting => Self::Attempting,
            DeliveryState092::Retryable(cause) => Self::Retryable(cause.into()),
            DeliveryState092::Uncertain => Self::Uncertain,
            DeliveryState092::Delivered(receipt) => Self::Delivered(receipt),
            DeliveryState092::Read => Self::Read,
            DeliveryState092::Failed(refusal) => Self::Failed(refusal),
            DeliveryState092::Withdrawn => Self::Withdrawn,
            DeliveryState092::Archived => Self::Archived,
            DeliveryState092::Abandoned => Self::Abandoned,
        }
    }
}

#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct SendAcceptance092 {
    pub(crate) delivery_id: flow_ethos::DeliveryId,
    pub(crate) request_id: flow_ethos::RequestId,
    pub(crate) delivery_state: DeliveryState092,
}

impl From<SendAcceptance092> for current::SendAcceptance {
    fn from(before: SendAcceptance092) -> Self {
        Self {
            delivery_id: before.delivery_id,
            request_id: before.request_id,
            delivery_state: before.delivery_state.into(),
        }
    }
}

#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct DeliverySnapshot092 {
    pub(crate) delivery_cursor: current::DeliveryCursor,
    pub(crate) delivery_id: flow_ethos::DeliveryId,
    pub(crate) request_id: flow_ethos::RequestId,
    pub(crate) sent_by: flow_ethos::SentBy,
    pub(crate) address: flow_ethos::Address,
    pub(crate) delivery_state: DeliveryState092,
}

impl From<DeliverySnapshot092> for current::DeliverySnapshot {
    fn from(before: DeliverySnapshot092) -> Self {
        Self {
            delivery_cursor: before.delivery_cursor,
            delivery_id: before.delivery_id,
            request_id: before.request_id,
            sent_by: before.sent_by,
            address: before.address,
            delivery_state: before.delivery_state.into(),
        }
    }
}

#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) enum LaunchOutcome092 {
    Started(LaunchedRecord),
    Replaced(ReplacedRecord),
    StartRejected(StartRejection092),
    ReplaceRejected(ReplaceRejection092),
    ReapPending(ReplacedRecord),
    HandoverPending(LaunchedRecord),
    HandoverSuperseded(SupersededHandover),
}

impl From<LaunchOutcome092> for crate::generated::memory::LaunchOutcome {
    fn from(before: LaunchOutcome092) -> Self {
        match before {
            LaunchOutcome092::Started(record) => Self::Started(record),
            LaunchOutcome092::Replaced(record) => Self::Replaced(record),
            LaunchOutcome092::StartRejected(rejection) => Self::StartRejected(rejection.into()),
            LaunchOutcome092::ReplaceRejected(rejection) => Self::ReplaceRejected(rejection.into()),
            LaunchOutcome092::ReapPending(record) => Self::ReapPending(record),
            LaunchOutcome092::HandoverPending(record) => Self::HandoverPending(record),
            LaunchOutcome092::HandoverSuperseded(superseded) => {
                Self::HandoverSuperseded(superseded)
            }
        }
    }
}

#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) enum OrdinarySendOutcome092 {
    Accepted(SendAcceptance092),
    Refused(current::Refusal),
    PriorAdmission(meta_signal_flow::PriorSendOutcome),
    Sent(current::SendReceipt),
    Failed(current::SendFailure),
    Kept(flow_ethos::RequestId),
}

impl From<OrdinarySendOutcome092> for meta_signal_flow::OrdinarySendOutcome {
    fn from(before: OrdinarySendOutcome092) -> Self {
        match before {
            OrdinarySendOutcome092::Accepted(acceptance) => Self::Accepted(acceptance.into()),
            OrdinarySendOutcome092::Refused(refusal) => Self::Refused(refusal),
            OrdinarySendOutcome092::PriorAdmission(prior) => Self::PriorAdmission(prior),
            OrdinarySendOutcome092::Sent(receipt) => Self::Sent(receipt),
            OrdinarySendOutcome092::Failed(failure) => Self::Failed(failure),
            OrdinarySendOutcome092::Kept(request_id) => Self::Kept(request_id),
        }
    }
}

#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct SendOutcomeRecord092 {
    pub(crate) send_outcome_id: meta_signal_flow::SendOutcomeId,
    pub(crate) process_option: Option<current::Process>,
    pub(crate) sent_by: current::SentBy,
    pub(crate) address_option: Option<current::Address>,
    pub(crate) request_digest: meta_signal_flow::RequestDigest,
    pub(crate) ordinary_send_outcome: OrdinarySendOutcome092,
}

impl From<SendOutcomeRecord092> for meta_signal_flow::SendOutcomeRecord {
    fn from(before: SendOutcomeRecord092) -> Self {
        Self {
            send_outcome_id: before.send_outcome_id,
            process_option: before.process_option,
            sent_by: before.sent_by,
            address_option: before.address_option,
            request_digest: before.request_digest,
            ordinary_send_outcome: before.ordinary_send_outcome.into(),
        }
    }
}

#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct Accepted092 {
    pub(crate) sent_by: current::SentBy,
    pub(crate) target: Target,
    pub(crate) send_acceptance: SendAcceptance092,
}

#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) enum SendOutcome092 {
    Accepted(Accepted092),
    LegacyUnknown(LegacyUnknown_Data),
    Archived(Archived_Data),
    Refused(SendRefusal),
    Kept(Kept_Data),
    Down(Target),
}

impl From<SendOutcome092> for SendOutcome {
    fn from(before: SendOutcome092) -> Self {
        match before {
            SendOutcome092::Accepted(accepted) => {
                Self::Accepted(crate::generated::send_tool::Accepted_Data {
                    sent_by: accepted.sent_by,
                    target: accepted.target,
                    send_acceptance: accepted.send_acceptance.into(),
                })
            }
            SendOutcome092::LegacyUnknown(legacy) => Self::LegacyUnknown(legacy),
            SendOutcome092::Archived(archived) => Self::Archived(archived),
            SendOutcome092::Refused(refusal) => Self::Refused(refusal),
            SendOutcome092::Kept(kept) => Self::Kept(kept),
            SendOutcome092::Down(target) => Self::Down(target),
        }
    }
}

// ---- the nine records ----

/// Declares one 0.92 record: its key and its identity.
macro_rules! frozen_record {
    ($record:ident, $version:expr, $label:expr, |$row:ident| $key:expr) => {
        impl EngineRecord for $record {
            fn record_key(&self) -> RecordKey {
                let $row = self;
                RecordKey::new($key)
            }
        }
        impl MemoryDefinition for $record {
            fn memory_version() -> MemoryVersion {
                MemoryVersion::new($version)
            }
            fn schema_hash() -> SchemaHash {
                SchemaHash::for_label($label)
            }
        }
    };
}

/// The conversion the engine runs on each row of a family it upgrades. A
/// row of 0.92 always becomes a row: no refusal exists.
macro_rules! upgrades_infallibly {
    ($before:ident => $current:ty, |$row:ident| $build:expr) => {
        impl UpgradeFrom<$before> for $current {
            type Refusal = std::convert::Infallible;
            fn upgrade_from($row: $before) -> Decision<Self, Self::Refusal> {
                Decision::Ready($build)
            }
        }
    };
}

/// A launch outcome as 0.92 stored it (v12).
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct StoredLaunchOutcome092 {
    pub(crate) launch_request_id: current::LaunchRequestId,
    pub(crate) launch_outcome: LaunchOutcome092,
}
frozen_record!(
    StoredLaunchOutcome092,
    12,
    LAUNCH_OUTCOME_SCHEMA_092,
    |row| row.launch_request_id.0.clone()
);
upgrades_infallibly!(StoredLaunchOutcome092 => StoredLaunchOutcome, |before| StoredLaunchOutcome {
    launch_request_id: before.launch_request_id,
    launch_outcome: before.launch_outcome.into(),
});

/// A launch claim attempt as 0.92 stored it (v2).
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct LaunchClaimAttempt092 {
    pub(crate) request: current::LaunchRequestId,
    pub(crate) native_session_id: current::NativeSessionId,
    pub(crate) flows_root: String,
    pub(crate) phase: ClaimAttemptPhase,
    pub(crate) refusal: Option<StartRejection092>,
}
frozen_record!(
    LaunchClaimAttempt092,
    2,
    LAUNCH_CLAIM_ATTEMPT_SCHEMA_092,
    |row| row.request.0.clone()
);
upgrades_infallibly!(LaunchClaimAttempt092 => LaunchClaimAttempt, |before| LaunchClaimAttempt {
    request: before.request,
    native_session_id: before.native_session_id,
    flows_root: before.flows_root,
    phase: before.phase,
    refusal: before.refusal.map(Into::into),
});

/// A launch without a pane as 0.92 stored it (v2).
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct LaunchNoPaneRecord092 {
    pub(crate) request: current::LaunchRequestId,
    pub(crate) evidence: NoPaneEvidence,
    pub(crate) intent: current::NativeLaunchIntent,
    pub(crate) replacement: Option<Replacement>,
    pub(crate) rejection: StartRejection092,
}
frozen_record!(
    LaunchNoPaneRecord092,
    2,
    LAUNCH_NO_PANE_SCHEMA_092,
    |row| row.request.0.clone()
);
upgrades_infallibly!(LaunchNoPaneRecord092 => LaunchNoPaneRecord, |before| LaunchNoPaneRecord {
    request: before.request,
    evidence: before.evidence,
    intent: before.intent,
    replacement: before.replacement,
    rejection: before.rejection.into(),
});

/// A native absence as 0.92 stored it (v2).
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct NativeAbsenceRecord092 {
    pub(crate) request: current::LaunchRequestId,
    pub(crate) proof: NativeAbsence,
    pub(crate) intent: current::NativeLaunchIntent,
    pub(crate) pane: current::HerdrPaneBinding,
    pub(crate) pane_done: bool,
    pub(crate) rejection: StartRejection092,
}
frozen_record!(
    NativeAbsenceRecord092,
    2,
    NATIVE_ABSENCE_SCHEMA_092,
    |row| row.request.0.clone()
);
upgrades_infallibly!(NativeAbsenceRecord092 => NativeAbsenceRecord, |before| NativeAbsenceRecord {
    request: before.request,
    proof: before.proof,
    intent: before.intent,
    pane: before.pane,
    pane_done: before.pane_done,
    rejection: before.rejection.into(),
});

/// A Deliver call as 0.92 stored it (v2).
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct DeliverCall092 {
    pub(crate) deliver_key: current::DeliverKey,
    pub(crate) sender: Sender,
    pub(crate) request_digest: meta_signal_flow::RequestDigest,
    pub(crate) send_acceptance: SendAcceptance092,
}
frozen_record!(DeliverCall092, 2, DELIVER_CALL_SCHEMA_092, |row| row
    .deliver_key
    .deliver_call_record_key()
    .to_owned_string());
upgrades_infallibly!(DeliverCall092 => DeliverCall, |before| DeliverCall {
    deliver_key: before.deliver_key,
    sender: before.sender,
    request_digest: before.request_digest,
    send_acceptance: before.send_acceptance.into(),
});

/// An ordinary Send's outcome row as 0.92 stored it (v10).
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct StoredSendOutcome092 {
    pub(crate) send_outcome_record: SendOutcomeRecord092,
}
frozen_record!(
    StoredSendOutcome092,
    10,
    SEND_OUTCOME_SCHEMA_092,
    |row| row.send_outcome_record.send_outcome_id.0.clone()
);
upgrades_infallibly!(StoredSendOutcome092 => StoredSendOutcome, |before| StoredSendOutcome {
    send_outcome_record: before.send_outcome_record.into(),
});

/// A send tool call as 0.92 stored it (v10).
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct SendCall092 {
    pub(crate) tool_call_key: ToolCallKey,
    pub(crate) content_sha256: ContentSha256,
    pub(crate) send_outcome: SendOutcome092,
}
frozen_record!(SendCall092, 10, SEND_CALL_SCHEMA_092, |row| row
    .tool_call_key
    .record_key_text());
upgrades_infallibly!(SendCall092 => SendCall, |before| SendCall {
    tool_call_key: before.tool_call_key,
    content_sha256: before.content_sha256,
    send_outcome: before.send_outcome.into(),
});

/// A logical delivery's current row as 0.92 stored it (v8).
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct CurrentLogicalDelivery092 {
    pub(crate) delivery_snapshot: DeliverySnapshot092,
    pub(crate) archived_cursor: ArchivedCursor,
    pub(crate) delivery_admission: DeliveryAdmission,
}
frozen_record!(
    CurrentLogicalDelivery092,
    8,
    LOGICAL_DELIVERY_CURRENT_SCHEMA_092,
    |row| row.delivery_snapshot.delivery_id.record_key()
);
upgrades_infallibly!(CurrentLogicalDelivery092 => CurrentLogicalDelivery, |before| CurrentLogicalDelivery {
    delivery_snapshot: before.delivery_snapshot.into(),
    archived_cursor: before.archived_cursor,
    delivery_admission: before.delivery_admission,
});

/// A logical delivery's event row as 0.92 stored it (v7).
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct LogicalDeliveryEvent092 {
    pub(crate) delivery_snapshot: DeliverySnapshot092,
}
frozen_record!(
    LogicalDeliveryEvent092,
    7,
    LOGICAL_DELIVERY_EVENT_SCHEMA_092,
    |row| format!("{:020}", row.delivery_snapshot.delivery_cursor.0)
);
upgrades_infallibly!(LogicalDeliveryEvent092 => LogicalDeliveryEvent, |before| LogicalDeliveryEvent {
    delivery_snapshot: before.delivery_snapshot.into(),
});
