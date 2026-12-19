//! Answers routed by the Nexus. A Result or a Done goes to the sender of the
//! request it names, whatever Address its Send writes. A request whose
//! sender is no Address (Unbound, Flow, Unknown) has nowhere to be answered
//! to: its answer is kept with it, the request closed in the same commit,
//! and `Answer` reads it by the request's id.

use super::caller_only::RecognizesCallerOnly;
use super::delivery_record_key::KeysDeliveryRecord;
use super::logical_delivery::{MintsRequestIds, NamesDelivery, RequestClosure, RequestIdBinding};
use super::queue_delivery::AccountsQueueDelivery;
use super::writer_version::StampsWrites as _;
use super::{AnnouncesLaunchChanges, FlowStore, StoreError};
pub(crate) use crate::generated::memory::KeptAnswer;
use sema_engine::{
    AtomicCommit, EngineRecord, FamilyName, MemoryDefinition, MemoryVersion, QueryPlan, RecordKey,
    SchemaHash, TableDescriptor, TableName,
};
use signal_flow::{Address, Message, Request, RequestId, SendableMessage, SentBy};

pub(super) const KEPT_ANSWER_TABLE_NAME: TableName = TableName::new("flow_nexus_kept_answers");
pub(super) const KEPT_ANSWER_FAMILY: &str = "flow-nexus-kept-answer";
pub(super) const KEPT_ANSWER_SCHEMA: &str = "flow-nexus-kept-answer-v1";

impl EngineRecord for KeptAnswer {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.request_id.0.clone())
    }
}

impl MemoryDefinition for KeptAnswer {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(KEPT_ANSWER_SCHEMA)
    }
}

pub(super) trait DescribesKeptAnswerTable {
    fn descriptor() -> TableDescriptor<KeptAnswer>;
}

impl DescribesKeptAnswerTable for KeptAnswer {
    fn descriptor() -> TableDescriptor<KeptAnswer> {
        TableDescriptor::new(
            KEPT_ANSWER_TABLE_NAME,
            FamilyName::new(KEPT_ANSWER_FAMILY),
            SchemaHash::for_label(KEPT_ANSWER_SCHEMA),
        )
    }
}

/// Where an answer goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum AnswerRoute {
    /// The message answers no request.
    Unanswering,
    /// The sender of the request it answers.
    To(Address),
    /// The request's sender is no Address: the answer is kept with it.
    Kept(RequestIdBinding),
    /// An attributed caller without a local seat reads this answer by pull.
    PullOnly(RequestIdBinding),
}

pub(crate) trait RoutesAnswers {
    /// Where `message` goes when it answers a request: the sender of that
    /// request, or kept with it. The binding is the request's as it stands.
    fn answer_route(&self, message: &Message) -> Result<AnswerRoute, StoreError>;
    fn answers_pull_only(&self, message: &SendableMessage) -> Result<bool, StoreError>;
    /// Keeps `answer`, sent by `answerer`, with the request `binding`
    /// names, and closes that request, a Task's reminder with it, in one
    /// commit.
    fn keep_answer(
        &self,
        binding: RequestIdBinding,
        answerer: &SentBy,
        answer: &Message,
    ) -> Result<(), StoreError>;
    /// The answer kept with the request `request_id`, if one is.
    fn kept_answer(&self, request_id: &RequestId) -> Result<Option<KeptAnswer>, StoreError>;
}

impl RoutesAnswers for FlowStore {
    fn answers_pull_only(&self, message: &SendableMessage) -> Result<bool, StoreError> {
        use signal_flow::SendableRequest;
        let request = match message {
            SendableMessage::HardAbrupt(request)
            | SendableMessage::MiddleAbrupt(request)
            | SendableMessage::Soft(request) => request,
        };
        let id = match request {
            SendableRequest::Result(answer) => &answer.request_id,
            SendableRequest::Done(answer) => &answer.request_id,
            _ => return Ok(false),
        };
        Ok(self.pull_only_return(id)?.is_some())
    }

    fn answer_route(&self, message: &Message) -> Result<AnswerRoute, StoreError> {
        let request = match message {
            Message::HardAbrupt(request)
            | Message::MiddleAbrupt(request)
            | Message::Soft(request) => request,
        };
        let answered = match request {
            Request::Result(flow_ethos::ResultPayload::Answered(answer)) => &answer.request_id,
            Request::Done(flow_ethos::DonePayload::Answered(answer)) => &answer.request_id,
            _ => return Ok(AnswerRoute::Unanswering),
        };
        let Some(binding) = self.request_binding(answered)? else {
            return Ok(AnswerRoute::Unanswering);
        };
        if self.pull_only_return(answered)?.is_some() {
            return Ok(AnswerRoute::PullOnly(binding));
        }
        let sender = match binding.delivered() {
            Some(delivery_id) => self
                .retained_logical_request(delivery_id)?
                .map(|retained| retained.entry.sent_by),
            None => None,
        };
        Ok(match sender {
            Some(SentBy::Sender(address)) => AnswerRoute::To(address),
            Some(SentBy::Unbound | SentBy::Flow | SentBy::Unknown) => AnswerRoute::Kept(binding),
            None => AnswerRoute::Unanswering,
        })
    }

    fn keep_answer(
        &self,
        binding: RequestIdBinding,
        answerer: &SentBy,
        answer: &Message,
    ) -> Result<(), StoreError> {
        let _guard = self
            .logical_deliveries
            .write_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let commit =
            self.stage_kept_answer(self.engine.begin_atomic_commit(), binding, answerer, answer)?;
        self.engine.commit_atomic(commit)?;
        self.launch_changes.announce();
        Ok(())
    }

    fn kept_answer(&self, request_id: &RequestId) -> Result<Option<KeptAnswer>, StoreError> {
        Ok(self
            .engine
            .match_records(QueryPlan::key(
                self.kept_answers,
                RecordKey::new(request_id.0.clone()),
            ))?
            .records()
            .first()
            .cloned())
    }
}

pub(super) trait StagesKeptAnswers {
    /// Under the logical delivery write gate; other changes in the same
    /// event can be staged with the request closure and its answer.
    fn stage_kept_answer(
        &self,
        commit: AtomicCommit,
        binding: RequestIdBinding,
        answerer: &SentBy,
        answer: &Message,
    ) -> Result<AtomicCommit, StoreError>;
}

impl StagesKeptAnswers for FlowStore {
    fn stage_kept_answer(
        &self,
        commit: AtomicCommit,
        mut binding: RequestIdBinding,
        answerer: &SentBy,
        answer: &Message,
    ) -> Result<AtomicCommit, StoreError> {
        use crate::message_projection::ProjectsAdmittedMessage;
        let request_id = binding.request_id.clone();
        let kept = KeptAnswer {
            request_id: request_id.clone(),
            visible_native_input: answer.admitted_input(&request_id, answerer),
        };
        binding.request_closure = RequestClosure::Kept;
        // A request bound to no delivery has no Task reminder.
        let reminder_key = binding
            .delivered()
            .map(|delivery_id| RecordKey::new(delivery_id.record_key()));
        let task_reminder = match &reminder_key {
            Some(reminder_key) => !self
                .engine
                .match_records(QueryPlan::key(self.reminders, reminder_key.clone()))?
                .records()
                .is_empty(),
            None => false,
        };
        let commit = commit
            .mutate(self.logical_deliveries.request_ids, binding)
            .assert(self.kept_answers, kept);
        let commit = match reminder_key {
            Some(reminder_key) if task_reminder => commit.retract(self.reminders, reminder_key),
            _ => commit,
        };
        Ok(commit)
    }
}
