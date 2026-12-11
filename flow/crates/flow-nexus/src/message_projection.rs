//! Public message projections. Private logical identities stay in Flow's
//! Memory and routing values; a flow receives only typed metaflow identities
//! and the request it can act on.

use flow_ethos::{DonePayload, Message, MessageSender, Request, ResultPayload, SentBy};
use meta_signal_flow::VisibleNativeInput;
use signal_flow::{
    FacultyDeliverySnapshot, FacultySendObservation, Reading, VisibleDonePayload,
    VisibleDonePayload_Answered_Data, VisibleRequest, VisibleResultPayload,
    VisibleResultPayload_Answered_Data,
};

pub(crate) trait ProjectsRefusal {
    fn visible_refusal(&self) -> signal_flow::VisibleRefusal;
}

impl ProjectsRefusal for signal_flow::Refusal {
    fn visible_refusal(&self) -> signal_flow::VisibleRefusal {
        use signal_flow::{Refusal, Unknown_Data, VisibleRefusal, VisibleUnknown};
        match self {
            Refusal::Locked => VisibleRefusal::Locked,
            Refusal::Held(value) => VisibleRefusal::Held(value.clone()),
            Refusal::Awake(_) => VisibleRefusal::Awake,
            Refusal::Asleep => VisibleRefusal::Asleep,
            Refusal::Lapsed => VisibleRefusal::Lapsed,
            Refusal::Unknown(value) => VisibleRefusal::Unknown(match value {
                Unknown_Data::Faculty(value) => VisibleUnknown::Faculty(value.clone()),
                Unknown_Data::Lock(value) => VisibleUnknown::Lock(value.clone()),
                Unknown_Data::FlowId(_) => VisibleUnknown::Flow,
                Unknown_Data::Key(value) => VisibleUnknown::Key(value.clone()),
            }),
            Refusal::NotConfigured => VisibleRefusal::NotConfigured,
            Refusal::NotMessage => VisibleRefusal::NotMessage,
            Refusal::Taken(value) => VisibleRefusal::Taken(value.clone()),
            Refusal::Unidentified(value) => VisibleRefusal::Unidentified(value.clone()),
            Refusal::Store(value) => VisibleRefusal::Store(value.clone()),
            Refusal::NotSendServer(value) => VisibleRefusal::NotSendServer(value.clone()),
            Refusal::Oversized(value) => VisibleRefusal::Oversized(value.clone()),
            Refusal::Direct(value) => VisibleRefusal::Direct(value.clone()),
            Refusal::Unresolved => VisibleRefusal::Unresolved,
            Refusal::RequestIdSpaceFull => VisibleRefusal::RequestIdSpaceFull,
            Refusal::RequestIdDrawsCollided => VisibleRefusal::RequestIdDrawsCollided,
            Refusal::MinutesRefused(value) => VisibleRefusal::MinutesRefused(value.clone()),
            Refusal::PermaflowHeld(value) => VisibleRefusal::PermaflowHeld(value.clone()),
            Refusal::HeldElsewhere(value) => VisibleRefusal::HeldElsewhere(value.clone()),
        }
    }
}

pub(crate) trait ProjectsDeliveryState {
    fn visible_delivery_state(&self) -> signal_flow::VisibleDeliveryState;
}

impl ProjectsDeliveryState for signal_flow::DeliveryState {
    fn visible_delivery_state(&self) -> signal_flow::VisibleDeliveryState {
        use signal_flow::{DeliveryState, VisibleDeliveryState};
        match self {
            DeliveryState::Queued => VisibleDeliveryState::Queued,
            DeliveryState::Attempting => VisibleDeliveryState::Attempting,
            DeliveryState::Retryable(value) => VisibleDeliveryState::Retryable(value.clone()),
            DeliveryState::Uncertain => VisibleDeliveryState::Uncertain,
            DeliveryState::Delivered(_) => VisibleDeliveryState::Delivered,
            DeliveryState::Read => VisibleDeliveryState::Read,
            DeliveryState::Failed(value) => VisibleDeliveryState::Failed(value.visible_refusal()),
            DeliveryState::Withdrawn => VisibleDeliveryState::Withdrawn,
            DeliveryState::Archived => VisibleDeliveryState::Archived,
            DeliveryState::Abandoned => VisibleDeliveryState::Abandoned,
        }
    }
}

trait ProjectsSendFailureReason {
    fn visible_send_failure_reason(&self) -> signal_flow::VisibleSendFailureReason;
}

impl ProjectsSendFailureReason for signal_flow::SendFailureReason {
    fn visible_send_failure_reason(&self) -> signal_flow::VisibleSendFailureReason {
        use signal_flow::{SendFailureReason, VisibleSendFailureReason};
        match self {
            SendFailureReason::RecipientUnavailable(value) => {
                VisibleSendFailureReason::RecipientUnavailable(value.clone())
            }
            SendFailureReason::QueueNotPermitted => VisibleSendFailureReason::QueueNotPermitted,
            SendFailureReason::Refused(value) => {
                VisibleSendFailureReason::Refused(value.visible_refusal())
            }
            SendFailureReason::ReceiptUncertain => VisibleSendFailureReason::ReceiptUncertain,
            SendFailureReason::NotSent(value) => VisibleSendFailureReason::NotSent(value.clone()),
        }
    }
}

pub(crate) trait ProjectsSendFailure {
    fn visible_send_failure(&self) -> signal_flow::VisibleSendFailure;
}

impl ProjectsSendFailure for signal_flow::SendFailure {
    fn visible_send_failure(&self) -> signal_flow::VisibleSendFailure {
        use signal_flow::{SendFailure, VisibleSendFailure};
        match self {
            SendFailure::Unadmitted(value) => {
                VisibleSendFailure::Unadmitted(value.visible_send_failure_reason())
            }
            SendFailure::Admitted(value) => {
                VisibleSendFailure::Admitted(signal_flow::VisibleSendFailure_Admitted_Data {
                    request_id: value.request_id.clone(),
                    visible_send_failure_reason: value
                        .send_failure_reason
                        .visible_send_failure_reason(),
                })
            }
        }
    }
}

pub(crate) trait ProjectsSendResponse {
    fn visible_send_response(&self) -> signal_flow::Output;
}

impl ProjectsSendResponse for signal_flow::PrivateSendResponse {
    fn visible_send_response(&self) -> signal_flow::Output {
        use signal_flow::{Output, PrivateSendResponse};
        match self {
            PrivateSendResponse::SendAccepted(value) => {
                Output::SendAccepted(signal_flow::VisibleSendAcceptance {
                    request_id: value.request_id.clone(),
                    delivery_id: value.delivery_id,
                    visible_delivery_state: value.delivery_state.visible_delivery_state(),
                })
            }
            PrivateSendResponse::Refused(value) => Output::SendRefused(value.visible_refusal()),
            PrivateSendResponse::Sent(value) => {
                Output::Sent(signal_flow::VisibleSendReceipt(value.request_id.clone()))
            }
            PrivateSendResponse::Failed(value) => Output::Failed(value.visible_send_failure()),
            PrivateSendResponse::Down(faculty) => Output::Down(faculty.clone()),
        }
    }
}

trait ProjectsRequest {
    fn visible_request(&self) -> VisibleRequest;
}

impl ProjectsRequest for Request {
    fn visible_request(&self) -> VisibleRequest {
        match self {
            Request::Order(value) => VisibleRequest::Order(value.clone()),
            Request::Question(value) => VisibleRequest::Question(value.clone()),
            Request::Living(value) => {
                VisibleRequest::Living(signal_flow::VisibleRequest_Living_Data {
                    context: value.context.clone(),
                    verbatim: value.verbatim.clone(),
                })
            }
            Request::Result(ResultPayload::Answered(value)) => VisibleRequest::Result(
                VisibleResultPayload::Answered(VisibleResultPayload_Answered_Data {
                    request_id: value.request_id.clone(),
                    string: value.string.clone(),
                }),
            ),
            Request::Result(ResultPayload::Historical(value)) => {
                VisibleRequest::Result(VisibleResultPayload::Historical(value.clone()))
            }
            Request::Notice(value) => VisibleRequest::Notice(value.clone()),
            Request::Task(value) => VisibleRequest::Task(value.clone()),
            Request::Done(DonePayload::Answered(value)) => VisibleRequest::Done(
                VisibleDonePayload::Answered(VisibleDonePayload_Answered_Data {
                    request_id: value.request_id.clone(),
                    string: value.string.clone(),
                }),
            ),
            Request::Done(DonePayload::Historical(value)) => {
                VisibleRequest::Done(VisibleDonePayload::Historical(value.string.clone()))
            }
            Request::Reminder(value) => {
                VisibleRequest::Reminder(signal_flow::VisibleRequest_Reminder_Data {
                    request_id: value.request_id.clone(),
                    string: value.string.clone(),
                })
            }
        }
    }
}

/// A request as the recipient reads it, under the sender it is told of.
trait ReadsRequest {
    fn read_as(&self, request_id: &flow_ethos::RequestId, message_sender: MessageSender)
    -> Reading;
}

impl ReadsRequest for Request {
    fn read_as(
        &self,
        request_id: &flow_ethos::RequestId,
        message_sender: MessageSender,
    ) -> Reading {
        use signal_flow::{
            Notice_Data, Order_Data, PriorDone_Data, PriorResult_Data, Question_Data,
            Reading_Done_Data, Reading_Living_Data, Reading_Reminder_Data, Reading_Result_Data,
            Task_Data,
        };
        match self {
            Request::Order(value) => Reading::Order(Order_Data {
                message_sender,
                request_id: request_id.clone(),
                string: value.clone(),
            }),
            Request::Question(value) => Reading::Question(Question_Data {
                message_sender,
                request_id: request_id.clone(),
                string: value.clone(),
            }),
            Request::Living(value) => Reading::Living(Reading_Living_Data {
                message_sender,
                request_id: request_id.clone(),
                context: value.context.clone(),
                verbatim: value.verbatim.clone(),
            }),
            Request::Result(ResultPayload::Answered(value)) => {
                Reading::Result(Reading_Result_Data {
                    message_sender,
                    request_id: value.request_id.clone(),
                    string: value.string.clone(),
                })
            }
            Request::Result(ResultPayload::Historical(value)) => {
                Reading::PriorResult(PriorResult_Data {
                    message_sender,
                    string: value.clone(),
                })
            }
            Request::Notice(value) => Reading::Notice(Notice_Data {
                message_sender,
                request_id: request_id.clone(),
                string: value.clone(),
            }),
            Request::Task(value) => Reading::Task(Task_Data {
                message_sender,
                request_id: request_id.clone(),
                string: value.clone(),
            }),
            Request::Done(DonePayload::Answered(value)) => Reading::Done(Reading_Done_Data {
                message_sender,
                request_id: value.request_id.clone(),
                string: value.string.clone(),
            }),
            Request::Done(DonePayload::Historical(value)) => Reading::PriorDone(PriorDone_Data {
                message_sender,
                string: value.string.clone(),
            }),
            Request::Reminder(value) => Reading::Reminder(Reading_Reminder_Data {
                request_id: value.request_id.clone(),
                string: value.string.clone(),
            }),
        }
    }
}

/// A queue entry as it stands in the public view of a queue: its priority
/// and what its recipient reads.
pub(crate) trait ProjectsQueueEntry {
    fn visible_input(&self) -> VisibleNativeInput;
}

impl ProjectsQueueEntry for flow_ethos::QueueEntry {
    fn visible_input(&self) -> VisibleNativeInput {
        self.message.admitted_input(&self.request_id, &self.sent_by)
    }
}

pub(crate) trait ProjectsAdmittedMessage {
    fn admitted_input(
        &self,
        request_id: &flow_ethos::RequestId,
        sent_by: &SentBy,
    ) -> VisibleNativeInput;
}

/// Projects one admitted message into the exact public form typed to its
/// recipient. Admission uses this before minting with a four-character
/// placeholder, so its byte budget and delivery use one projection.
impl ProjectsAdmittedMessage for Message {
    fn admitted_input(
        &self,
        request_id: &flow_ethos::RequestId,
        sent_by: &SentBy,
    ) -> VisibleNativeInput {
        let reading = self.request().read_as(request_id, sent_by.message_sender());
        match self {
            Message::HardAbrupt(_) => VisibleNativeInput::HardAbrupt(reading),
            Message::MiddleAbrupt(_) => VisibleNativeInput::MiddleAbrupt(reading),
            Message::Soft(_) => VisibleNativeInput::Soft(reading),
        }
    }
}

/// A stored sender as its reader sees it: a faculty reads as its name, the
/// three origins as themselves.
pub trait ReadsAsSender {
    fn message_sender(&self) -> MessageSender;
}

impl ReadsAsSender for SentBy {
    fn message_sender(&self) -> MessageSender {
        match self {
            SentBy::Sender(faculty) => MessageSender::Named(faculty.clone()),
            SentBy::Flow => MessageSender::Flow,
            SentBy::Unbound => MessageSender::Unbound,
            SentBy::Unknown => MessageSender::Unknown,
        }
    }
}

/// What a recipient reads for one message: the kind first, then who it is
/// from, then the id, then the body. The priority it arrived at is not shown.
pub trait ProjectsReading {
    fn reading(&self) -> Reading;
}

impl ProjectsReading for flow_ethos::QueueEntry {
    fn reading(&self) -> Reading {
        self.message
            .request()
            .read_as(&self.request_id, self.sent_by.message_sender())
    }
}

impl ProjectsReading for VisibleNativeInput {
    fn reading(&self) -> Reading {
        match self {
            VisibleNativeInput::HardAbrupt(reading)
            | VisibleNativeInput::MiddleAbrupt(reading)
            | VisibleNativeInput::Soft(reading) => reading.clone(),
        }
    }
}

/// The request a message carries, whatever priority it is under.
pub trait CarriesRequest {
    fn request(&self) -> &Request;
}

impl CarriesRequest for Message {
    fn request(&self) -> &Request {
        match self {
            Message::HardAbrupt(request)
            | Message::MiddleAbrupt(request)
            | Message::Soft(request) => request,
        }
    }
}

pub(crate) trait ProjectsDeliverySnapshot {
    fn visible_delivery_snapshot(&self) -> FacultyDeliverySnapshot;
}

impl ProjectsDeliverySnapshot for signal_flow::DeliverySnapshot {
    fn visible_delivery_snapshot(&self) -> FacultyDeliverySnapshot {
        FacultyDeliverySnapshot {
            delivery_cursor: self.delivery_cursor,
            delivery_id: self.delivery_id,
            request_id: self.request_id.clone(),
            message_sender: self.sent_by.message_sender(),
            faculty: self.faculty.clone(),
            visible_delivery_state: self.delivery_state.visible_delivery_state(),
        }
    }
}

pub(crate) trait ProjectsSendObservation {
    fn visible_send_observation(&self) -> FacultySendObservation;
}

impl ProjectsSendObservation for signal_flow::SendObservation {
    fn visible_send_observation(&self) -> FacultySendObservation {
        FacultySendObservation {
            store_identity: self.store_identity.clone(),
            delivery_cursor: self.delivery_cursor,
            faculty_delivery_snapshot_vector: self
                .delivery_snapshot_vector
                .iter()
                .map(ProjectsDeliverySnapshot::visible_delivery_snapshot)
                .collect(),
        }
    }
}

pub(crate) trait ProjectsDelivery {
    fn visible_delivery(&self) -> meta_signal_flow::VisibleDelivery;
}

impl ProjectsDelivery for meta_signal_flow::Delivery {
    fn visible_delivery(&self) -> meta_signal_flow::VisibleDelivery {
        let value = self;
        meta_signal_flow::VisibleDelivery {
            interrupt_witness: value.interrupt_witness.clone(),
            delivery_grade: value.delivery_grade.clone(),
        }
    }
}

trait ProjectsQueueResolutionRecord {
    fn visible_queue_resolution_record(&self) -> meta_signal_flow::VisibleQueueResolutionRecord;
}

impl ProjectsQueueResolutionRecord for meta_signal_flow::QueueResolutionRecord {
    fn visible_queue_resolution_record(&self) -> meta_signal_flow::VisibleQueueResolutionRecord {
        let value = self;
        meta_signal_flow::VisibleQueueResolutionRecord {
            queue_resolution_outcome: value.queue_resolution_outcome.clone(),
            process_identity: value.resolver_identity.process_identity.clone(),
            queue_resolution_reason: value.queue_resolution_reason.clone(),
            unix_seconds: value.unix_seconds,
        }
    }
}

pub(crate) trait ProjectsQueueResolution {
    fn visible_queue_resolution(&self) -> meta_signal_flow::VisibleQueueDeliveryResolution;
}

impl ProjectsQueueResolution for meta_signal_flow::QueueDeliveryResolution {
    fn visible_queue_resolution(&self) -> meta_signal_flow::VisibleQueueDeliveryResolution {
        let value = self;
        meta_signal_flow::VisibleQueueDeliveryResolution {
            queue_resolution_outcome: value.queue_resolution_outcome.clone(),
            queue_resolution_reason: value.queue_resolution_reason.clone(),
        }
    }
}

pub(crate) trait ProjectsQueueRejection {
    fn visible_queue_rejection(self) -> meta_signal_flow::VisibleResolveQueueDeliveryRejected;
}

impl ProjectsQueueRejection for meta_signal_flow::ResolveQueueDeliveryRejection {
    fn visible_queue_rejection(self) -> meta_signal_flow::VisibleResolveQueueDeliveryRejected {
        use meta_signal_flow::{
            ResolveQueueDeliveryRejection as Private,
            VisibleResolveQueueDeliveryRejected as Visible,
        };
        match self {
            Private::UnknownAttempt => Visible::UnknownAttempt,
            Private::NotUncertain => Visible::NotUncertain,
            Private::NotOldest => Visible::NotOldest,
            Private::EmptyReason => Visible::EmptyReason,
            Private::StoreRefused => Visible::StoreRefused,
            Private::NativeReceiptRequired => Visible::NativeReceiptRequired,
            Private::LegacyUncorrelated => Visible::LegacyUncorrelated,
            Private::AlreadyResolved(value) => {
                Visible::AlreadyResolved(value.visible_queue_resolution_record())
            }
            Private::AlreadyDelivered => Visible::AlreadyDelivered,
            Private::AlreadyRead => Visible::AlreadyRead,
        }
    }
}

trait ProjectsQueueStanding {
    fn visible_queue_standing(&self) -> meta_signal_flow::VisibleQueueDeliveryStanding;
}

impl ProjectsQueueStanding for meta_signal_flow::QueueDeliveryStanding {
    fn visible_queue_standing(&self) -> meta_signal_flow::VisibleQueueDeliveryStanding {
        use meta_signal_flow::{
            QueueDeliveryStanding as Private, VisibleQueueDeliveryStanding as Visible,
        };
        match self {
            Private::Prepared => Visible::Prepared,
            Private::Uncertain(value) => Visible::Uncertain(value.clone()),
            Private::ReceiptRecorded => Visible::ReceiptRecorded,
            Private::Absent(value) => Visible::Absent(value.clone()),
            Private::Resolved(value) => Visible::Resolved(value.visible_queue_resolution_record()),
            Private::Abandoned(value) => {
                use meta_signal_flow::{
                    AbandonmentCause, VisibleAbandonmentCause, VisibleAbandonmentRecord,
                };
                let cause = match &value.abandonment_cause {
                    AbandonmentCause::Owner(owner) => {
                        VisibleAbandonmentCause::Owner(owner.process_identity.clone())
                    }
                    AbandonmentCause::FlowRetired(_) => VisibleAbandonmentCause::FlowRetired,
                    AbandonmentCause::RequestEnded(id) => {
                        VisibleAbandonmentCause::RequestEnded(id.clone())
                    }
                };
                Visible::Abandoned(VisibleAbandonmentRecord {
                    visible_abandonment_cause: cause,
                    queue_resolution_reason: value.queue_resolution_reason.clone(),
                    unix_seconds: value.unix_seconds,
                })
            }
        }
    }
}

pub(crate) trait ProjectsQueueEvidence {
    fn visible_queue_evidence(&self) -> meta_signal_flow::VisibleQueueEvidence;
}

impl ProjectsQueueEvidence for meta_signal_flow::QueueEvidence {
    fn visible_queue_evidence(&self) -> meta_signal_flow::VisibleQueueEvidence {
        match self {
            meta_signal_flow::QueueEvidence::Logical(entry) => {
                meta_signal_flow::VisibleQueueEvidence::Logical(entry.visible_input())
            }
            meta_signal_flow::QueueEvidence::Legacy(value) => {
                meta_signal_flow::VisibleQueueEvidence::Legacy(
                    meta_signal_flow::VisibleQueueEvidence_Legacy_Data {
                        message_sender: value.sent_by.message_sender(),
                        visible_request: value.request.visible_request(),
                    },
                )
            }
        }
    }
}

pub(crate) trait ProjectsQueueDelivery {
    fn visible_queue_delivery(&self) -> meta_signal_flow::VisibleQueueDelivery;
}

impl ProjectsQueueDelivery for meta_signal_flow::QueueDelivery {
    fn visible_queue_delivery(&self) -> meta_signal_flow::VisibleQueueDelivery {
        let value = self;
        meta_signal_flow::VisibleQueueDelivery {
            native_session_id: value.native_session_id.clone(),
            harness_kind: value.harness_kind.clone(),
            visible_queue_evidence: value.queue_evidence.visible_queue_evidence(),
            visible_queue_delivery_standing: value.queue_delivery_standing.visible_queue_standing(),
        }
    }
}

trait ProjectsMetaflow {
    fn visible_metaflow(&self) -> meta_signal_flow::VisibleMetaflow;
}

impl ProjectsMetaflow for flow_ethos::Metaflow {
    fn visible_metaflow(&self) -> meta_signal_flow::VisibleMetaflow {
        let value = self;
        meta_signal_flow::VisibleMetaflow {
            faculty: value.faculty.clone(),
            metaflow_state: value.state.clone(),
            flow_id_vector: value.past.clone().0,
            visible_native_input_vector: value
                .queue
                .0
                .iter()
                .map(|entry| entry.visible_input())
                .collect(),
        }
    }
}

pub(crate) trait ProjectsInspection {
    fn visible_inspection(self) -> meta_signal_flow::Inspected_Data;
}

impl ProjectsInspection for crate::store::repair::Inspection {
    fn visible_inspection(self) -> meta_signal_flow::Inspected_Data {
        let value = self;
        meta_signal_flow::Inspected_Data {
            visible_metaflow: value.metaflow.visible_metaflow(),
            binding: value.binding,
            lock_vector: value.lock_vector,
            visible_attempt_vector: value
                .attempt_vector
                .into_iter()
                .map(|attempt| match attempt {
                    meta_signal_flow::Attempt::Queued(delivery) => {
                        meta_signal_flow::VisibleAttempt::Queued(delivery.visible_queue_delivery())
                    }
                    meta_signal_flow::Attempt::Launch(launch) => {
                        meta_signal_flow::VisibleAttempt::Launch(launch)
                    }
                    meta_signal_flow::Attempt::Reap(reap) => {
                        meta_signal_flow::VisibleAttempt::Reap(reap)
                    }
                    meta_signal_flow::Attempt::Handover(handover) => {
                        meta_signal_flow::VisibleAttempt::Handover(handover)
                    }
                })
                .collect(),
            restart_record_option: value.restart_record_option,
            permaflow_hold: value.permaflow_hold,
        }
    }
}

pub(crate) trait ProjectsLegacyArchiveEntry {
    fn visible_legacy_archive_entry(&self) -> meta_signal_flow::VisibleLegacyArchiveEntry;
}

impl ProjectsLegacyArchiveEntry for meta_signal_flow::LegacyArchiveEntry {
    fn visible_legacy_archive_entry(&self) -> meta_signal_flow::VisibleLegacyArchiveEntry {
        let value = self;
        meta_signal_flow::VisibleLegacyArchiveEntry {
            faculty: value.faculty.clone(),
            visible_queue_evidence: value.queue_evidence.visible_queue_evidence(),
        }
    }
}

pub(crate) trait ProjectsSendOutcomeRecord {
    fn visible_send_outcome_record(&self) -> meta_signal_flow::VisibleSendOutcomeRecord;
}

impl ProjectsSendOutcomeRecord for meta_signal_flow::SendOutcomeRecord {
    fn visible_send_outcome_record(&self) -> meta_signal_flow::VisibleSendOutcomeRecord {
        let value = self;
        use meta_signal_flow::{
            OrdinarySendOutcome as Private, VisibleOrdinarySendOutcome as Visible,
        };
        let visible_ordinary_send_outcome = match &value.ordinary_send_outcome {
            Private::Accepted(value) => Visible::Accepted(signal_flow::VisibleSendAcceptance {
                request_id: value.request_id.clone(),
                delivery_id: value.delivery_id,
                visible_delivery_state: value.delivery_state.visible_delivery_state(),
            }),
            Private::Refused(value) => Visible::Refused(value.visible_refusal()),
            Private::PriorAdmission(value) => Visible::PriorAdmission(value.clone()),
            Private::Sent(value) => {
                Visible::Sent(signal_flow::VisibleSendReceipt(value.request_id.clone()))
            }
            Private::Failed(value) => Visible::Failed(value.visible_send_failure()),
            Private::Kept(request_id) => {
                Visible::Sent(signal_flow::VisibleSendReceipt(request_id.clone()))
            }
        };
        meta_signal_flow::VisibleSendOutcomeRecord {
            process_option: value.process_option.clone(),
            sent_by: value.sent_by.clone(),
            faculty_option: value.faculty_option.clone(),
            request_digest: value.request_digest.clone(),
            visible_ordinary_send_outcome,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ProjectsDeliveryState;
    use signal_flow::{DeliveryState, HarnessKind, NativeReceipt, VisibleDeliveryState};

    #[test]
    fn visible_delivered_state_omits_native_receipt() {
        let private = DeliveryState::Delivered(NativeReceipt {
            harness_kind: HarnessKind::Codex,
            native_session_id: signal_flow::NativeSessionId("private-session".into()),
            native_prompt_id: signal_flow::NativePromptId("private-prompt".into()),
        });
        assert_eq!(
            private.visible_delivery_state(),
            VisibleDeliveryState::Delivered
        );
    }

    /// The form a thread reads, kind first, as design's notion of a
    /// message writes it, one line per kind.
    #[test]
    fn a_message_reads_kind_first_then_its_sender_then_its_id() {
        use super::ProjectsReading;
        use datom_codec::Datomizable;
        use flow_ethos::{
            Delivery, DeliveryId, Domain, Faculty, Message, QueueEntry, Request, RequestId, Role,
            SentBy,
        };
        use protos::{Compactable, Protosizable};
        let direction = Faculty {
            role: Role::Direction,
            domain: Domain::System,
        };
        let minted = std::cell::Cell::new(0_i64);
        let entry = |id: &str, sent_by: SentBy, message: Message| {
            minted.set(minted.get() + 1);
            QueueEntry {
                delivery_id: DeliveryId(minted.get()),
                request_id: RequestId(id.into()),
                sent_by,
                delivery: Delivery::Queue,
                message,
            }
        };
        let from_direction = SentBy::Sender(direction.clone());
        let read = |entry: QueueEntry| entry.reading().datomize(Vec::new()).protosize().compact();
        for (entry, text) in [
            (
                entry(
                    "r123",
                    from_direction.clone(),
                    Message::MiddleAbrupt(Request::Notice("It's landed.".into())),
                ),
                "Notice.{ { Direction System } r123 «It's landed.» }",
            ),
            (
                entry(
                    "m2x9",
                    from_direction.clone(),
                    Message::Soft(Request::Task("Review the fix.".into())),
                ),
                "Task.{ { Direction System } m2x9 «Review the fix.» }",
            ),
            (
                entry(
                    "q4ta",
                    from_direction.clone(),
                    Message::HardAbrupt(Request::Order("Stop the deploy.".into())),
                ),
                "Order.{ { Direction System } q4ta «Stop the deploy.» }",
            ),
            (
                entry(
                    "x0x0",
                    from_direction.clone(),
                    Message::MiddleAbrupt(Request::Result(flow_ethos::ResultPayload::Answered(
                        flow_ethos::ResultPayload_Answered_Data {
                            delivery_id: DeliveryId(101),
                            request_id: RequestId("czm2".into()),
                            string: "Agreed.".into(),
                        },
                    ))),
                ),
                "Result.{ { Direction System } czm2 Agreed. }",
            ),
            (
                entry(
                    "518l",
                    from_direction.clone(),
                    Message::MiddleAbrupt(Request::Living(flow_ethos::Living_Data {
                        context: flow_ethos::Context("The form a message has.".into()),
                        verbatim: flow_ethos::Verbatim(
                            "So it should just say result first, dot.".into(),
                        ),
                    })),
                ),
                "Living.{ { Direction System } 518l «The form a message has.» «So it should just say result first, dot.» }",
            ),
            (
                entry(
                    "zom7",
                    SentBy::Flow,
                    Message::Soft(Request::Reminder(flow_ethos::Reminder_Data {
                        request_id: RequestId("zom7".into()),
                        string: "No Done after 20 minutes.".into(),
                    })),
                ),
                "Reminder.{ zom7 «No Done after 20 minutes.» }",
            ),
            (
                entry(
                    "h3rt",
                    SentBy::Flow,
                    Message::Soft(Request::Notice("Two threads rest cold.".into())),
                ),
                "Notice.{ Flow h3rt «Two threads rest cold.» }",
            ),
            (
                entry(
                    "sh3l",
                    SentBy::Unbound,
                    Message::MiddleAbrupt(Request::Question("Green?".into())),
                ),
                "Question.{ Unbound sh3l Green? }",
            ),
            (
                entry(
                    "0ld0",
                    SentBy::Unknown,
                    Message::Soft(Request::Notice("kept".into())),
                ),
                "Notice.{ Unknown 0ld0 kept }",
            ),
        ] {
            assert_eq!(read(entry), text);
        }
    }
}
