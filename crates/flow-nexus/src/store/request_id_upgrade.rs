//! The request-id upgrade's tables: the pre-id deliveries and the task and
//! assignment notices, and the run of the notices.
//!
//! The predecessor records use source-frozen contract crates generated from
//! Flow 85bf0f1, signal-flow 3596923 and meta-signal-flow b36597a.  They are
//! data only: no predecessor behavior is linked into the Nexus.

use super::StoreError;
use super::writer_version::StampsWrites as _;
use rkyv::{Archive, Deserialize as RkyvDeserialize, Serialize as RkyvSerialize};
use sema_engine::{
    Engine, EngineRecord, FamilyName, MemoryDefinition, MemoryVersion, RecordKey, SchemaHash,
    TableDescriptor, TableName, TableReference,
};

use flow_ethos::{Address, LogicalDeliveryId, RequestId};
use flow_ethos_before_request_ids as old_flow;
use meta_signal_flow_before_request_ids as old_meta;
use signal_flow_before_request_ids as old_signal;

const TASK_ANNOUNCEMENT_HEADER: &str = "Your open tasks; close each with Done by its id:";
const ASSIGNMENT_HEADER: &str = "Identical Orders answered before ids; each answer was given to the earliest delivered. If one is wrong, archive the open one or send it again:";

#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct PriorCurrentLogicalDelivery {
    pub(crate) snapshot: old_signal::DeliverySnapshot,
}
impl EngineRecord for PriorCurrentLogicalDelivery {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.snapshot.logical_delivery_id.clone())
    }
}
impl MemoryDefinition for PriorCurrentLogicalDelivery {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(6)
    }
    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label("flow-nexus-logical-delivery-current-v6")
    }
}

#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct PriorLogicalDeliveryEvent {
    pub(crate) snapshot: old_signal::DeliverySnapshot,
}
impl EngineRecord for PriorLogicalDeliveryEvent {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(format!("{:020}", self.snapshot.delivery_cursor))
    }
}
impl MemoryDefinition for PriorLogicalDeliveryEvent {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(6)
    }
    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label("flow-nexus-logical-delivery-event-v6")
    }
}

#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) enum PriorRequestState {
    Queued,
    Settled,
    Unsent,
    Parked,
}

#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct PriorStoredDeliveryRequest {
    pub(crate) request_id: String,
    pub(crate) address: old_flow::Address,
    pub(crate) queue_evidence: old_meta::QueueEvidence,
    pub(crate) state: PriorRequestState,
}
impl EngineRecord for PriorStoredDeliveryRequest {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.request_id.clone())
    }
}
impl MemoryDefinition for PriorStoredDeliveryRequest {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(7)
    }
    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label("flow-nexus-queue-delivery-request-v7")
    }
}

#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct PriorNativeDeliveryReceipt {
    pub(crate) native_request_id: u64,
    pub(crate) thread_id: String,
    pub(crate) turn_id: String,
    pub(crate) native_receipt: String,
}
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct PriorNativeTranscriptCursor {
    pub(crate) device: u64,
    pub(crate) inode: u64,
    pub(crate) offset: u64,
}
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) enum PriorNativeHistoryAnchor {
    ClaudeTranscript(PriorNativeTranscriptCursor),
    CodexTurns(Option<String>),
}
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct PriorAbsenceRecord {
    pub(crate) proof: old_meta::AbsenceProof,
    pub(crate) observation: String,
}
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) enum PriorQueueDeliveryPhase {
    Prepared,
    Uncertain(Option<old_meta::Undecided>),
    ReceiptRecorded(PriorNativeDeliveryReceipt),
    Settled(PriorNativeDeliveryReceipt),
    Absent(PriorAbsenceRecord),
    Resolved(old_meta::QueueResolutionRecord),
}
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct PriorQueueDeliveryAttempt {
    pub(crate) request_id: String,
    pub(crate) attempt_id: String,
    pub(crate) native_request_id: u64,
    pub(crate) flow_id: String,
    pub(crate) thread_id: String,
    pub(crate) harness_kind: old_flow::HarnessKind,
    pub(crate) history_anchor: PriorNativeHistoryAnchor,
    pub(crate) address: old_flow::Address,
    pub(crate) queue_evidence: old_meta::QueueEvidence,
    pub(crate) phase: PriorQueueDeliveryPhase,
}
impl EngineRecord for PriorQueueDeliveryAttempt {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.attempt_id.clone())
    }
}
impl MemoryDefinition for PriorQueueDeliveryAttempt {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(8)
    }
    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label("flow-nexus-queue-delivery-attempt-v8")
    }
}

#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct PriorStoredSendOutcome {
    pub(crate) record: old_meta::SendOutcomeRecord,
}
impl EngineRecord for PriorStoredSendOutcome {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.record.send_outcome_id.clone())
    }
}
impl MemoryDefinition for PriorStoredSendOutcome {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(7)
    }
    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label("flow-nexus-send-outcome-v7")
    }
}

/// The exact pre-id delivery record moved out of all live indexes by upgrade.
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct PriorDelivery {
    pub(crate) logical_delivery_id: String,
    pub(crate) current: PriorCurrentLogicalDelivery,
    pub(crate) events: Vec<PriorLogicalDeliveryEvent>,
    pub(crate) request: PriorStoredDeliveryRequest,
    pub(crate) attempts: Vec<PriorQueueDeliveryAttempt>,
    pub(crate) outcomes: Vec<PriorStoredSendOutcome>,
}
impl EngineRecord for PriorDelivery {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.logical_delivery_id.clone())
    }
}
impl MemoryDefinition for PriorDelivery {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }
    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label("flow-nexus-delivery-before-ids-v1")
    }
}

pub(crate) const PRIOR_DELIVERY_TABLE_NAME: TableName =
    TableName::new("flow_nexus_deliveries_before_ids");
/// The table each upgrade record family is kept in.
pub(crate) trait DescribesUpgradeTable: Sized {
    fn descriptor() -> TableDescriptor<Self>;
}

impl DescribesUpgradeTable for PriorDelivery {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            PRIOR_DELIVERY_TABLE_NAME,
            FamilyName::new("flow-nexus-delivery-before-ids"),
            PriorDelivery::schema_hash(),
        )
    }
}

/// The word an address key spells a variant with.
pub(crate) trait NamesKeyWord {
    fn key_word(&self) -> &'static str;
}

/// A bounded part of the post-upgrade notice for tasks that were already open.
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct TaskAnnouncement {
    pub(crate) recipient: Address,
    pub(crate) part: u64,
    pub(crate) tasks: Vec<LogicalDeliveryId>,
    pub(crate) tries: u64,
    pub(crate) status: TaskAnnouncementStatus,
}

#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) enum TaskAnnouncementStatus {
    Pending(Option<signal_flow::Refusal>),
    Admitted(String),
    Delivered(String),
    Failed(String),
    Closed,
}

impl EngineRecord for TaskAnnouncement {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.recipient.part_key(self.part))
    }
}
impl MemoryDefinition for TaskAnnouncement {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }
    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label("flow-nexus-task-announcement-v1")
    }
}

#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct AssignedAnswer {
    pub(crate) answer: LogicalDeliveryId,
    pub(crate) order: LogicalDeliveryId,
    pub(crate) order_id: Option<RequestId>,
}

#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct OpenOrder {
    pub(crate) order: LogicalDeliveryId,
    pub(crate) order_id: RequestId,
}

#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct AssignmentDecision {
    pub(crate) recipient: Address,
    pub(crate) assigned: Vec<AssignedAnswer>,
    pub(crate) open: Vec<OpenOrder>,
}

#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct UpgradeAssignment {
    pub(crate) sender: Address,
    pub(crate) part: u64,
    pub(crate) decisions: Vec<AssignmentDecision>,
    pub(crate) tries: u64,
    pub(crate) status: TaskAnnouncementStatus,
}

impl EngineRecord for UpgradeAssignment {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.sender.part_key(self.part))
    }
}
impl MemoryDefinition for UpgradeAssignment {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }
    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label("flow-nexus-upgrade-assignment-v1")
    }
}

pub(crate) const TASK_ANNOUNCEMENT_TABLE_NAME: TableName =
    TableName::new("flow_nexus_task_announcements");
pub(crate) const UPGRADE_ASSIGNMENT_TABLE_NAME: TableName =
    TableName::new("flow_nexus_upgrade_assignments");

impl DescribesUpgradeTable for TaskAnnouncement {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            TASK_ANNOUNCEMENT_TABLE_NAME,
            FamilyName::new("flow-nexus-task-announcement"),
            TaskAnnouncement::schema_hash(),
        )
    }
}

impl DescribesUpgradeTable for UpgradeAssignment {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            UPGRADE_ASSIGNMENT_TABLE_NAME,
            FamilyName::new("flow-nexus-upgrade-assignment"),
            UpgradeAssignment::schema_hash(),
        )
    }
}

/// A current address as the upgrade's notice rows key it.
pub(crate) trait KeysCurrentAddress {
    fn current_address_key(&self) -> String;
    /// The key of one bounded part of a notice to this address.
    fn part_key(&self, part: u64) -> String;
}

impl KeysCurrentAddress for Address {
    fn current_address_key(&self) -> String {
        format!(
            "{}:{}:{}:{}",
            match self.aspect {
                flow_ethos::Aspect::Psyche => "Psyche",
                flow_ethos::Aspect::Mind => "Mind",
                flow_ethos::Aspect::Field => "Field",
            },
            self.topic.0.len(),
            self.topic.0,
            self.model.key_word()
        )
    }

    fn part_key(&self, part: u64) -> String {
        let address = self.current_address_key();
        format!("{}:{address}:{part:020}", address.len())
    }
}

impl NamesKeyWord for flow_ethos::Model {
    fn key_word(&self) -> &'static str {
        match self {
            flow_ethos::Model::Fable => "Fable",
            flow_ethos::Model::Opus => "Opus",
            flow_ethos::Model::Sonnet => "Sonnet",
            flow_ethos::Model::Haiku => "Haiku",
            flow_ethos::Model::Astra => "Astra",
            flow_ethos::Model::Sol => "Sol",
            flow_ethos::Model::Luna => "Luna",
            flow_ethos::Model::Terra => "Terra",
        }
    }
}

pub(crate) struct RequestIdUpgradeDescriptors {
    pub(crate) prior_deliveries: TableDescriptor<PriorDelivery>,
    pub(crate) task_announcements: TableDescriptor<TaskAnnouncement>,
    pub(crate) upgrade_assignments: TableDescriptor<UpgradeAssignment>,
}

pub(crate) struct RequestIdUpgradeTables {
    pub(crate) prior_deliveries: TableReference<PriorDelivery>,
    pub(crate) task_announcements: TableReference<TaskAnnouncement>,
    pub(crate) upgrade_assignments: TableReference<UpgradeAssignment>,
}

#[derive(Clone)]
pub(crate) enum UpgradeNoticeAdmission {
    Task(TaskAnnouncement),
    Assignment(UpgradeAssignment),
}

pub(crate) trait RunsRequestIdAnnouncements {
    fn run_request_id_announcements(&self) -> Result<(), StoreError>;
}

impl RunsRequestIdAnnouncements for super::FlowStore {
    fn run_request_id_announcements(&self) -> Result<(), StoreError> {
        use super::logical_delivery::RequestClosure;
        use super::queue_delivery::AccountsQueueDelivery;
        use sema_engine::{KeyedMutation, QueryPlan};

        let policy = self.engine.match_records(QueryPlan::all(
            self.meta_configuration_tables.request_policy,
        ))?;
        let [policy] = policy.records() else {
            return Err(StoreError::StateInvariant);
        };
        let retained = self.retained_logical_requests()?;
        let prior = self
            .engine
            .match_records(QueryPlan::all(self.request_id_upgrade.prior_deliveries))?;
        let bindings = self
            .engine
            .match_records(QueryPlan::all(self.logical_deliveries.request_ids))?;
        let currents = self
            .engine
            .match_records(QueryPlan::all(self.logical_deliveries.current))?;
        let open = |logical_id: &str| {
            bindings.records().iter().any(|binding| {
                binding.logical_delivery_id.0 == logical_id
                    && binding.request_closure == RequestClosure::Open
            }) && currents.records().iter().any(|current| {
                current.delivery_snapshot.logical_delivery_id.0 == logical_id
                    && current.archived_cursor.0.is_none()
            })
        };
        let request_id = |logical_id: &str| {
            bindings
                .records()
                .iter()
                .find(|binding| binding.logical_delivery_id.0 == logical_id)
                .map(|binding| binding.request_id.clone())
        };
        let task_words = |logical_id: &str| {
            retained.iter().find_map(|value| {
                if value.entry.logical_delivery_id.0 != logical_id {
                    return None;
                }
                match &value.entry.message {
                    flow_ethos::Message::HardAbrupt(flow_ethos::Request::Task(task))
                    | flow_ethos::Message::MiddleAbrupt(flow_ethos::Request::Task(task))
                    | flow_ethos::Message::Soft(flow_ethos::Request::Task(task)) => {
                        Some(task.string.clone())
                    }
                    _ => None,
                }
            })
        };
        let order_words = |logical_id: &str| {
            retained
                .iter()
                .find_map(|value| {
                    if value.entry.logical_delivery_id.0 != logical_id {
                        return None;
                    }
                    match &value.entry.message {
                        flow_ethos::Message::HardAbrupt(flow_ethos::Request::Order(words))
                        | flow_ethos::Message::MiddleAbrupt(flow_ethos::Request::Order(words))
                        | flow_ethos::Message::Soft(flow_ethos::Request::Order(words)) => {
                            Some(words.clone())
                        }
                        _ => None,
                    }
                })
                .or_else(|| {
                    prior.records().iter().find_map(|value| {
                        (value.logical_delivery_id == logical_id)
                            .then(|| value.request.prior_order_words())
                            .flatten()
                    })
                })
        };

        let task_rows = self
            .engine
            .match_records(QueryPlan::all(self.request_id_upgrade.task_announcements))?;
        for mut row in task_rows.records().to_vec() {
            if self.settle_notice_status(&mut row.status, row.tries, policy.try_bound.0)? {
                self.engine.mutate_keyed(KeyedMutation::new(
                    self.request_id_upgrade.task_announcements,
                    row.record_key(),
                    row,
                ))?;
                continue;
            }
            if !matches!(row.status, TaskAnnouncementStatus::Pending(_)) {
                continue;
            }
            let mut lines = Vec::new();
            for logical_id in &row.tasks {
                if open(&logical_id.0) {
                    let id = request_id(&logical_id.0).ok_or(StoreError::StateInvariant)?;
                    let words = task_words(&logical_id.0).ok_or(StoreError::StateInvariant)?;
                    lines.push(
                        TASK_ANNOUNCEMENT_HEADER
                            .render_bounded_line(&format!("{id} ", id = id.0), &words),
                    );
                }
            }
            if lines.is_empty() {
                row.status = TaskAnnouncementStatus::Closed;
                self.engine.mutate_keyed(KeyedMutation::new(
                    self.request_id_upgrade.task_announcements,
                    row.record_key(),
                    row,
                ))?;
                continue;
            }
            let text = format!("{TASK_ANNOUNCEMENT_HEADER}\n{}", lines.join("\n"));
            self.admit_upgrade_notice(
                row.recipient.clone(),
                text,
                UpgradeNoticeAdmission::Task(row),
            )?;
        }

        let assignment_rows = self
            .engine
            .match_records(QueryPlan::all(self.request_id_upgrade.upgrade_assignments))?;
        for mut row in assignment_rows.records().to_vec() {
            if self.settle_notice_status(&mut row.status, row.tries, policy.try_bound.0)? {
                self.engine.mutate_keyed(KeyedMutation::new(
                    self.request_id_upgrade.upgrade_assignments,
                    row.record_key(),
                    row,
                ))?;
                continue;
            }
            if !matches!(row.status, TaskAnnouncementStatus::Pending(_)) {
                continue;
            }
            let has_open = row.decisions.iter().any(|decision| {
                decision
                    .assigned
                    .iter()
                    .any(|assigned| open(&assigned.order.0))
                    || decision.open.iter().any(|order| open(&order.order.0))
            });
            if !has_open {
                row.status = TaskAnnouncementStatus::Closed;
                self.engine.mutate_keyed(KeyedMutation::new(
                    self.request_id_upgrade.upgrade_assignments,
                    row.record_key(),
                    row,
                ))?;
                continue;
            }
            let mut lines = Vec::new();
            for decision in &row.decisions {
                for assigned in &decision.assigned {
                    let id = request_id(&assigned.order.0)
                        .map(|id| id.0)
                        .unwrap_or_else(|| "archived".into());
                    let words = order_words(&assigned.order.0).ok_or(StoreError::StateInvariant)?;
                    lines.push(
                        ASSIGNMENT_HEADER.render_bounded_line(&format!("{id} answered "), &words),
                    );
                }
                for order in &decision.open {
                    let id = request_id(&order.order.0)
                        .map(|id| id.0)
                        .unwrap_or_else(|| "archived".into());
                    let words = order_words(&order.order.0).ok_or(StoreError::StateInvariant)?;
                    lines.push(
                        ASSIGNMENT_HEADER.render_bounded_line(&format!("{id} open "), &words),
                    );
                }
            }
            let text = format!("{ASSIGNMENT_HEADER}\n{}", lines.join("\n"));
            self.admit_upgrade_notice(
                row.sender.clone(),
                text,
                UpgradeNoticeAdmission::Assignment(row),
            )?;
        }
        Ok(())
    }
}

/// One upgrade notice row's delivery: settled from the delivery it was
/// admitted as, or admitted as a new one.
pub(crate) trait SettlesUpgradeNotices {
    fn settle_notice_status(
        &self,
        status: &mut TaskAnnouncementStatus,
        tries: u64,
        bound: i64,
    ) -> Result<bool, StoreError>;
    fn admit_upgrade_notice(
        &self,
        address: Address,
        text: String,
        transition: UpgradeNoticeAdmission,
    ) -> Result<(), StoreError>;
}

impl SettlesUpgradeNotices for super::FlowStore {
    fn settle_notice_status(
        &self,
        status: &mut TaskAnnouncementStatus,
        tries: u64,
        bound: i64,
    ) -> Result<bool, StoreError> {
        use super::logical_delivery::RecordsLogicalDeliveries;
        let TaskAnnouncementStatus::Admitted(logical_id) = status else {
            return Ok(false);
        };
        let Some(snapshot) =
            self.logical_delivery_snapshot(&flow_ethos::LogicalDeliveryId(logical_id.clone()))?
        else {
            return Err(StoreError::StateInvariant);
        };
        match snapshot.delivery_state {
            signal_flow::DeliveryState::Delivered(_) | signal_flow::DeliveryState::Read => {
                *status = TaskAnnouncementStatus::Delivered(logical_id.clone());
                Ok(true)
            }
            signal_flow::DeliveryState::Failed(_) | signal_flow::DeliveryState::Withdrawn => {
                *status = if i64::try_from(tries).map_err(|_| StoreError::StateInvariant)? < bound {
                    TaskAnnouncementStatus::Pending(None)
                } else {
                    TaskAnnouncementStatus::Failed(logical_id.clone())
                };
                Ok(true)
            }
            signal_flow::DeliveryState::Queued
            | signal_flow::DeliveryState::Attempting
            | signal_flow::DeliveryState::Retryable(_)
            | signal_flow::DeliveryState::Uncertain
            | signal_flow::DeliveryState::Abandoned
            | signal_flow::DeliveryState::Archived => Ok(false),
        }
    }

    fn admit_upgrade_notice(
        &self,
        address: Address,
        text: String,
        transition: UpgradeNoticeAdmission,
    ) -> Result<(), StoreError> {
        use super::logical_delivery::{LogicalDeliveryTransition, RecordsLogicalDeliveries};
        use sema_engine::KeyedMutation;
        let response = self.accept_logical_delivery_for_with_transition(
            &address,
            flow_ethos::SentBy::Flow,
            flow_ethos::Delivery::Queue,
            flow_ethos::Message::Soft(flow_ethos::Request::Notice(text)),
            None,
            LogicalDeliveryTransition {
                purpose: crate::heartbeat::DeliveryPurpose::Ordinary,
                handover_reminder: None,
                deliver_call: None,
                upgrade_notice: Some(transition.clone()),
                context_warning: None,
            },
        )?;
        if let signal_flow::PrivateSendResponse::Refused(refusal) = response {
            match transition {
                UpgradeNoticeAdmission::Task(mut row) => {
                    if row.status != TaskAnnouncementStatus::Pending(Some(refusal.clone())) {
                        row.status = TaskAnnouncementStatus::Pending(Some(refusal));
                        self.engine.mutate_keyed(KeyedMutation::new(
                            self.request_id_upgrade.task_announcements,
                            row.record_key(),
                            row,
                        ))?;
                    }
                }
                UpgradeNoticeAdmission::Assignment(mut row) => {
                    if row.status != TaskAnnouncementStatus::Pending(Some(refusal.clone())) {
                        row.status = TaskAnnouncementStatus::Pending(Some(refusal));
                        self.engine.mutate_keyed(KeyedMutation::new(
                            self.request_id_upgrade.upgrade_assignments,
                            row.record_key(),
                            row,
                        ))?;
                    }
                }
            }
        }
        Ok(())
    }
}

pub(crate) trait DeclaresRequestIdUpgradeTables: Sized {
    fn descriptors() -> RequestIdUpgradeDescriptors;
    fn register(
        engine: &mut Engine,
        descriptors: RequestIdUpgradeDescriptors,
    ) -> Result<Self, StoreError>;
}

impl DeclaresRequestIdUpgradeTables for RequestIdUpgradeTables {
    fn descriptors() -> RequestIdUpgradeDescriptors {
        RequestIdUpgradeDescriptors {
            prior_deliveries: PriorDelivery::descriptor(),
            task_announcements: TaskAnnouncement::descriptor(),
            upgrade_assignments: UpgradeAssignment::descriptor(),
        }
    }

    fn register(
        engine: &mut Engine,
        descriptors: RequestIdUpgradeDescriptors,
    ) -> Result<Self, StoreError> {
        Ok(Self {
            prior_deliveries: engine.register_table(descriptors.prior_deliveries)?,
            task_announcements: engine.register_table(descriptors.task_announcements)?,
            upgrade_assignments: engine.register_table(descriptors.upgrade_assignments)?,
        })
    }
}

/// A notice header, and the lines and parts a notice under it is bounded to,
/// so each part fits one prompt.
pub(crate) trait BoundsNoticeParts {
    fn render_bounded_line(&self, prefix: &str, words: &str) -> String;
    fn partition_rows<T: Clone>(&self, rows: impl IntoIterator<Item = (T, String)>) -> Vec<Vec<T>>;
}

impl BoundsNoticeParts for str {
    fn render_bounded_line(&self, prefix: &str, words: &str) -> String {
        let maximum = crate::sending::MAX_SEND_PAYLOAD_BYTES;
        let fixed = self.len().saturating_add(1).saturating_add(prefix.len());
        let available = maximum.saturating_sub(fixed);
        if words.len() <= available {
            return format!("{prefix}{words}");
        }
        const ELLIPSIS: &str = "…";
        let keep = available.saturating_sub(ELLIPSIS.len());
        let mut boundary = keep.min(words.len());
        while boundary > 0 && !words.is_char_boundary(boundary) {
            boundary -= 1;
        }
        format!("{prefix}{}{ELLIPSIS}", &words[..boundary])
    }

    fn partition_rows<T: Clone>(&self, rows: impl IntoIterator<Item = (T, String)>) -> Vec<Vec<T>> {
        let mut parts = Vec::new();
        let mut current = Vec::new();
        let mut bytes = self.len();
        for (item, line) in rows {
            let addition = 1usize.saturating_add(line.len());
            if !current.is_empty()
                && bytes.saturating_add(addition) > crate::sending::MAX_SEND_PAYLOAD_BYTES
            {
                parts.push(std::mem::take(&mut current));
                bytes = self.len();
            }
            bytes = bytes.saturating_add(addition);
            current.push(item);
        }
        if !current.is_empty() {
            parts.push(current);
        }
        parts
    }
}

/// What a predecessor delivery request asked: the words of its Order, which
/// the announcement of an open request still quotes.
pub(crate) trait ReadsPriorRequest {
    fn prior_request(&self) -> Option<&old_flow::Request>;
    fn prior_order_words(&self) -> Option<String>;
}

impl ReadsPriorRequest for PriorStoredDeliveryRequest {
    fn prior_request(&self) -> Option<&old_flow::Request> {
        match &self.queue_evidence {
            old_meta::QueueEvidence::Logical(entry) => Some(match &entry.message {
                old_flow::Message::HardAbrupt(request)
                | old_flow::Message::MiddleAbrupt(request)
                | old_flow::Message::Soft(request) => request,
            }),
            old_meta::QueueEvidence::Legacy(value) => Some(&value.request),
        }
    }

    fn prior_order_words(&self) -> Option<String> {
        match self.prior_request() {
            Some(old_flow::Request::Order(words)) => Some(words.clone()),
            _ => None,
        }
    }
}
