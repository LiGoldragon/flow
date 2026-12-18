//! Send, Launch and BindSeat on the ordinary socket, from any caller.
//!
//! A Send carries no sender: the Nexus reads the calling process from its
//! own socket to fill it in. A process in a Herdr pane is the flow bound in
//! that pane; a command a Codex app-server started is the flow of the
//! thread the app-server named in that command's environment; any other
//! caller sends as Unbound and is served.
//!
//! Send admits work only for a running recipient. Launch replaces a
//! running flow using its declaration; Start alone can start a down address.
//! BindSeat binds the
//! seat in the pane it names, with the FlowId its native session is claimed
//! under, as the metaflow's flow; a Codex seat Herdr reports no session for
//! runs the thread its pane resumes in its foreground.

use crate::RunningNexus;
use crate::binding::{ReadsProcessIdentity, VerifiesAdoptedSeat};
use crate::caller::{AuthenticatesProcessAuthority, ProcessAuthority};
use crate::composition::JoinsPurpose;
use crate::generated::operation::{Failed_Data, Operation, Outcome};
use crate::harness_command::{
    HarnessCommandResources, RehearsesHarnessResources, RendersShellCommand,
};
use crate::harness_reset::ReadsHarnessResetCustody;
use crate::herdr::ReadsHerdrPanes;
use crate::herdr::launch::ClaimsNativeIdentity;
use crate::herdr::launch::ConstructsHarnessCommand;
use crate::launching::ReadsHarnessArguments;
use crate::performing::Performs;
use crate::store::address_hold::HoldsLaunchAddress;
use crate::store::delivery_record_key::KeysDeliveryRecord;
use crate::store::effort_configuration::ReadsEffort;
use crate::store::logical_delivery::RecordsLogicalDeliveries;
use crate::store::metaflow::{SleepsMetaflows, TakesLaunchAddress};
use crate::store::metaflow_declaration::ReadsMetaflowDeclarations;
use crate::store::send_outcome::RecordsSendOutcomes;
use crate::store::successor::OwesSuccessors;
use crate::store::{ExistingSeatAdoption, NamesConfiguredModel, RegistersExistingFlow, StoreError};
#[cfg(test)]
use crate::waking::HoldsSoftForIdle;
use crate::waking::{HoldsWakingMetaflows, PerformsWakeAndDrain};
use datom_codec::Datomizable;
use protos::{Compactable, Protosizable};
use signal_flow::{
    Address, CallerIdentity, HarnessKind, HerdrRoute, LaunchProfile, LaunchRequest, Message,
    Output, PrivateSendResponse, Process, Refusal, Request, SendPayloadSize, SendRequest,
    SendableMessage, SendableRequest, SentBy, StartRejection, Target, TargetedRequest,
    Unknown_Data,
};
use std::sync::{
    MutexGuard,
    atomic::{AtomicU64, Ordering},
};

/// How a request was sent: a Send is plain sending, and an Interrupt is
/// Escape, then sending. The sender never writes a priority.
pub use crate::generated::send_tool::SendWay;

/// The priority each way of sending is admitted at: a Send at the plain
/// send priority Configure.PlainSendPriority sets, MiddleAbrupt or Soft, and
/// an Interrupt at HardAbrupt, which no configuration changes.
pub trait AdmitsWays {
    fn sendable_message(
        &self,
        way: &SendWay,
        request: SendableRequest,
    ) -> Result<SendableMessage, StoreError>;
}

impl AdmitsWays for crate::store::FlowStore {
    fn sendable_message(
        &self,
        way: &SendWay,
        request: SendableRequest,
    ) -> Result<SendableMessage, StoreError> {
        use crate::store::plain_send_priority::ReadsPlainSendPriority;
        use meta_signal_flow::PlainPriority;
        Ok(match way {
            SendWay::Send => match self.plain_send_priority()? {
                PlainPriority::MiddleAbrupt => SendableMessage::MiddleAbrupt(request),
                PlainPriority::Soft => SendableMessage::Soft(request),
            },
            SendWay::Interrupt => SendableMessage::HardAbrupt(request),
        })
    }
}

/// Why a written request was not admitted: its Target names no faculty the
/// directory holds, or the store could not be read.
pub enum Unadmitted {
    UnknownFaculty(Target),
    Store(StoreError),
}

/// The answer a request that was not admitted is given.
pub trait AnswersUnadmitted {
    fn output(self) -> Output;
}

impl AnswersUnadmitted for Unadmitted {
    fn output(self) -> Output {
        match self {
            Self::UnknownFaculty(target) => Output::UnknownFaculty(target),
            Self::Store(error) => Output::Refused(Refusal::Store(error.to_string())),
        }
    }
}

/// A request as written to a Target, admitted as the request the Nexus
/// queues: the Target resolved by the faculty directory, the priority by
/// the way it was sent.
pub trait AdmitsTargeted {
    fn admitted(
        &self,
        way: &SendWay,
        store: &crate::store::FlowStore,
    ) -> Result<SendRequest, Unadmitted>;
}

impl AdmitsTargeted for TargetedRequest {
    fn admitted(
        &self,
        way: &SendWay,
        store: &crate::store::FlowStore,
    ) -> Result<SendRequest, Unadmitted> {
        use crate::store::faculties::ReadsFaculties;
        let address = store
            .resolve_target(&self.target)
            .map_err(Unadmitted::Store)?
            .ok_or_else(|| Unadmitted::UnknownFaculty(self.target.clone()))?;
        let sendable_message = store
            .sendable_message(way, self.sendable_request.clone())
            .map_err(Unadmitted::Store)?;
        Ok(SendRequest {
            address,
            sendable_message,
        })
    }
}

/// Flow's maximum UTF-8 byte length for one rendered native Send prompt.
pub const MAX_SEND_PAYLOAD_BYTES: usize = 64 * 1024;

/// What a message is sent as: a sender's Address names itself, and a
/// SentBy is the sender already.
pub trait SendsAs {
    fn sent_by(&self) -> SentBy;
}

impl SendsAs for Address {
    fn sent_by(&self) -> SentBy {
        SentBy::Sender(self.clone())
    }
}

impl SendsAs for SentBy {
    fn sent_by(&self) -> SentBy {
        self.clone()
    }
}

/// Measures a Request as it would appear in the recipient's native prompt.
pub trait MeasuresSendPayload {
    fn native_prompt_bytes(&self, sender: &impl SendsAs) -> usize;
}

impl MeasuresSendPayload for Request {
    fn native_prompt_bytes(&self, sender: &impl SendsAs) -> usize {
        Message::Soft(self.clone()).native_prompt_bytes(sender)
    }
}

impl MeasuresSendPayload for Message {
    fn native_prompt_bytes(&self, sender: &impl SendsAs) -> usize {
        const PLACEHOLDER_REQUEST_ID: &str = "0000";
        let request_id = flow_ethos::RequestId(PLACEHOLDER_REQUEST_ID.to_owned());
        vec![
            crate::message_projection::ProjectsAdmittedMessage::admitted_input(
                self,
                &request_id,
                &sender.sent_by(),
            ),
        ]
        .datomize(Vec::new())
        .protosize()
        .compact()
        .len()
    }
}

/// Refuses a Send whose complete native prompt rendering exceeds Flow's budget.
pub trait AdmitsSendPayload {
    fn oversized_refusal(&self, sender: &impl SendsAs) -> Option<Refusal>;
}

impl AdmitsSendPayload for Request {
    fn oversized_refusal(&self, sender: &impl SendsAs) -> Option<Refusal> {
        let actual_bytes = self.native_prompt_bytes(sender);
        (actual_bytes > MAX_SEND_PAYLOAD_BYTES).then_some(Refusal::Oversized(SendPayloadSize {
            actual_bytes: signal_flow::ActualBytes(i64::try_from(actual_bytes).unwrap_or(i64::MAX)),
            maximum_bytes: signal_flow::MaximumBytes(MAX_SEND_PAYLOAD_BYTES as i64),
        }))
    }
}

impl AdmitsSendPayload for Message {
    fn oversized_refusal(&self, sender: &impl SendsAs) -> Option<Refusal> {
        let actual_bytes = self.native_prompt_bytes(sender);
        (actual_bytes > MAX_SEND_PAYLOAD_BYTES).then_some(Refusal::Oversized(SendPayloadSize {
            actual_bytes: signal_flow::ActualBytes(i64::try_from(actual_bytes).unwrap_or(i64::MAX)),
            maximum_bytes: signal_flow::MaximumBytes(MAX_SEND_PAYLOAD_BYTES as i64),
        }))
    }
}

/// The evidence an entrance has for the sender: either the existing kernel
/// peer or an exact Flow binding already read by the tagged entrance.
#[derive(Clone, Copy)]
pub(crate) enum MessageCaller<'a> {
    Process(Option<&'a Process>),
    Flow(&'a Address, Option<&'a Process>),
    CallerOnly(
        &'a meta_signal_flow::CallerOnlyIdentity,
        Option<&'a Process>,
    ),
}

pub trait IdentifiesSender {
    fn sender_of(&self, peer: &Process) -> Result<SentBy, Box<Output>>;
}

pub(crate) trait AttributesMessages {
    fn message_sender(&self, caller: MessageCaller<'_>) -> Result<SentBy, Box<Output>>;
}

impl IdentifiesSender for RunningNexus {
    fn sender_of(&self, peer: &Process) -> Result<SentBy, Box<Output>> {
        self.message_sender(MessageCaller::Process(Some(peer)))
    }
}

impl AttributesMessages for RunningNexus {
    fn message_sender(&self, caller: MessageCaller<'_>) -> Result<SentBy, Box<Output>> {
        let refused = |error: crate::store::StoreError| {
            Box::new(Output::Refused(Refusal::Store(error.to_string())))
        };
        let authority = match caller {
            MessageCaller::Process(Some(peer)) => self.process_authority(peer).map_err(refused)?,
            MessageCaller::Process(None) => ProcessAuthority::Unbound,
            MessageCaller::Flow(address, _) => ProcessAuthority::Sending(address.clone()),
            MessageCaller::CallerOnly(caller, _) => {
                return Ok(SentBy::Sender(caller.address.clone()));
            }
        };
        Ok(match authority {
            ProcessAuthority::Bound(origin) => self
                .store
                .metaflow_awake_as(&origin.flow_id.0)
                .map_err(refused)?
                .map_or(SentBy::Unbound, |metaflow| SentBy::Sender(metaflow.address)),
            ProcessAuthority::Sending(address) => SentBy::Sender(address),
            ProcessAuthority::Unbound => SentBy::Unbound,
        })
    }
}

/// One counter for the ids Flow mints for its own sends and launches.
static SENT: AtomicU64 = AtomicU64::new(0);

/// A prefix that mints a unique id under it.
pub trait MintsId {
    fn minted_id(&self) -> String;
}

impl MintsId for str {
    fn minted_id(&self) -> String {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|elapsed| elapsed.as_nanos())
            .unwrap_or_default();
        format!(
            "{self}-{nanos:x}-{:x}",
            SENT.fetch_add(1, Ordering::Relaxed)
        )
    }
}

/// What a Send answers.
pub struct PendingSend {
    pub address: Address,
    pub(crate) pane_input: Option<crate::store::logical_delivery::PendingAnswerHold>,
}

pub struct SendAnswer {
    pub response: Output,
    pub private_response: PrivateSendResponse,
    pub pending: Option<PendingSend>,
    pub(crate) _pending_answer: Option<crate::store::logical_delivery::PendingAnswerHold>,
}

/// The holds that belong to one admitted Send through the response write.
pub(crate) struct SendCompletion {
    pub(crate) pending: PendingSend,
    pub(crate) pending_answer: Option<crate::store::logical_delivery::PendingAnswerHold>,
}

pub(crate) trait CompletesAdmittedSends {
    fn complete_sends(&self, sends: impl IntoIterator<Item = SendCompletion>);
}

impl CompletesAdmittedSends for RunningNexus {
    fn complete_sends(&self, sends: impl IntoIterator<Item = SendCompletion>) {
        use crate::waking::SleepsAndWakesSeats;
        let mut recipients = Vec::new();
        let mut seen = std::collections::HashSet::new();
        {
            // Release all reply holds as one visibility turn. Otherwise a
            // background drain could type a proper prefix of this batch.
            let _turn = self
                .dispatch_gate
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            for SendCompletion {
                pending,
                pending_answer,
            } in sends
            {
                drop(pending_answer);
                drop(pending.pane_input);
                if seen.insert(pending.address.clone()) {
                    recipients.push(pending.address);
                }
            }
        }
        for recipient in recipients {
            self.drain_awake(&recipient);
        }
    }
}

impl From<PrivateSendResponse> for SendAnswer {
    fn from(private_response: PrivateSendResponse) -> Self {
        Self {
            response: crate::message_projection::ProjectsSendResponse::visible_send_response(
                &private_response,
            ),
            private_response,
            pending: None,
            _pending_answer: None,
        }
    }
}

/// Positive completion evidence for a synchronous direct send. `Read` is
/// stronger than native placement: the authenticated answer already named
/// this request. It therefore answers Sent without inventing a native
/// receipt, just as Delivered does.
pub(crate) trait AnswersCompletedDirectSend {
    fn completed_direct_response(
        &self,
        acceptance: &signal_flow::SendAcceptance,
    ) -> Option<PrivateSendResponse>;
}

impl AnswersCompletedDirectSend for signal_flow::DeliveryState {
    fn completed_direct_response(
        &self,
        acceptance: &signal_flow::SendAcceptance,
    ) -> Option<PrivateSendResponse> {
        if matches!(
            self,
            signal_flow::DeliveryState::Delivered(_) | signal_flow::DeliveryState::Read
        ) {
            Some(PrivateSendResponse::Sent(signal_flow::SendReceipt {
                delivery_id: acceptance.delivery_id,
                request_id: acceptance.request_id.clone(),
            }))
        } else {
            None
        }
    }
}

pub trait SendsRequests {
    /// In-process call that can observe delivery before returning.
    #[cfg(test)]
    fn send_request(&self, send: SendRequest, peer: Option<&Process>) -> SendAnswer;
    /// Direct ordinary admission keeps the caller read from its connection.
    fn admit_ordinary_send(&self, send: SendRequest, peer: Option<&Process>) -> SendAnswer;
    /// Delivers every durable request currently queued at `address`,
    /// whoever asks.
    fn deliver_all(&self, address: Address) -> Output;
    /// The flow the metaflow at `address` is Awake as, when it is live.
    fn live_awake_flow(&self, address: &Address) -> Option<String>;
    /// Whether this Address has a confirmed receiving flow. Called under
    /// the dispatch gate when deciding whether an admission may write.
    fn confirmed_running_recipient(
        &self,
        address: &Address,
    ) -> Result<Option<flow_ethos::FlowId>, crate::store::StoreError>;
    /// The recipient policy for an ordinary Send, including an in-flight
    /// Refresh successor whose predecessor still owns admission.
    fn ordinary_send_recipient(
        &self,
        address: &Address,
    ) -> Result<Option<flow_ethos::FlowId>, crate::store::StoreError>;
}

impl SendsRequests for RunningNexus {
    #[cfg(test)]
    fn send_request(&self, send: SendRequest, peer: Option<&Process>) -> SendAnswer {
        let caller = MessageCaller::Process(peer);
        let sender = ObservedSendCaller::new(self, caller);
        self.answer_send(send, &sender, SendResponseBoundary::NativeDelivery, None)
    }

    fn admit_ordinary_send(&self, send: SendRequest, peer: Option<&Process>) -> SendAnswer {
        self.admit_send_from(send, MessageCaller::Process(peer))
    }

    fn ordinary_send_recipient(
        &self,
        address: &Address,
    ) -> Result<Option<flow_ethos::FlowId>, crate::store::StoreError> {
        self.send_recipient(address)
    }

    fn live_awake_flow(&self, address: &Address) -> Option<String> {
        let metaflow = self.store.metaflow(address).ok()??;
        let flow_ethos::State::Awake(flow_id) = metaflow.state else {
            return None;
        };
        (self
            .store
            .flow_is_live(&flow_id.0)
            .ok()
            .filter(|live| *live)
            .map(|_| flow_id))
        .map(|value| value.0)
    }

    fn confirmed_running_recipient(
        &self,
        address: &Address,
    ) -> Result<Option<flow_ethos::FlowId>, crate::store::StoreError> {
        use crate::generated::memory::SeatStanding;
        use crate::store::ReadsFlowRows;
        use crate::store::current_seat::{CurrentSeatRead, RecordsCurrentSeats};
        use signal_flow::FlowLifecycle;

        use crate::store::down::RecordsDown;
        if self.store.down(address)?.is_some() {
            return Ok(None);
        }
        let Some(metaflow) = self.store.metaflow(address)? else {
            return Ok(None);
        };
        let flow_ethos::State::Awake(flow_id) = metaflow.state else {
            return Ok(None);
        };
        let Some(node) = self.store.flow_node(&flow_id.0)? else {
            return Ok(None);
        };
        if node.flow_lifecycle != FlowLifecycle::Active {
            return Ok(None);
        }
        use crate::store::harness_reset::RecordsHarnessResets;
        use crate::waking::HoldsWakingMetaflows;
        if let Some(record) = self.store.harness_reset_record(&flow_id.0)? {
            // An explicitly running HarnessReset holds admission through its
            // native gap. Cold records cannot stand in for that authority.
            if self.harness_reset.is_waking(address) {
                return Ok(Some(flow_id));
            }
            if !self.legacy_harness_reset_recipient(&record) {
                return Ok(None);
            }
        }
        // Active is evidence of a confirmed native Start, adoption or
        // authenticated live delivery. Missing telemetry cannot overturn
        // that evidence; a positively observed end can. The native writer
        // still needs its own current route and turn evidence to submit.
        let ended = matches!(
            self.store.current_seat(&flow_id.0)?,
            CurrentSeatRead::Known(row) if row.seat_standing == SeatStanding::Ended
        );
        Ok((!ended).then_some(flow_id))
    }

    fn deliver_all(&self, address: Address) -> Output {
        let turn = self
            .dispatch_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        match self.confirmed_running_recipient(&address) {
            Ok(Some(_)) => {}
            Ok(None) => return Output::Down(address),
            Err(error) => return Output::Refused(Refusal::Store(error.to_string())),
        }
        drop(turn);
        self.drain_all(address.clone());
        match self.store.metaflow(&address) {
            Ok(Some(metaflow)) if metaflow.queue.0.is_empty() => {
                Output::Drained(signal_flow::VisibleDrainOutcome {
                    address: address.clone(),
                    visible_drain_state: signal_flow::VisibleDrainState::Delivered,
                })
            }
            Ok(Some(_metaflow)) => Output::Drained(signal_flow::VisibleDrainOutcome {
                address: address.clone(),
                visible_drain_state: signal_flow::VisibleDrainState::Held,
            }),
            Ok(None) => Output::Refused(Refusal::Unknown(Unknown_Data::Address(address))),
            Err(error) => Output::Refused(Refusal::Store(error.to_string())),
        }
    }
}

/// The recipient that can admit a new Send, including an in-flight replacement.
trait FindsSendRecipient {
    fn send_recipient(
        &self,
        address: &Address,
    ) -> Result<Option<flow_ethos::FlowId>, crate::store::StoreError>;
}

impl FindsSendRecipient for RunningNexus {
    fn send_recipient(
        &self,
        address: &Address,
    ) -> Result<Option<flow_ethos::FlowId>, crate::store::StoreError> {
        use crate::registering::ObservesForeignRegistration;
        use crate::registering::RegistrationPresence::{Local, Visitor};
        use crate::send_tool::KeepsLaunchEffects;
        use crate::store::RecordsLaunchOutcome;
        use crate::store::down::RecordsDown;
        use crate::store::successor::SuccessionCause;
        use crate::waking::HoldsWakingMetaflows;
        if !matches!(self.address_registration(address)?, Local | Visitor)
            || self.store.down(address)?.is_some()
        {
            return Ok(None);
        }
        let running = self.confirmed_running_recipient(address)?;
        if running.is_some() {
            return Ok(running);
        }
        // Never infer an in-flight replacement from a durable intent alone:
        // an old attempt can still own these rows after its invoker is gone.
        let Some(intent) = self.store.successor_intent(address)? else {
            return Ok(None);
        };
        if intent.address != *address
            || intent.launch_request_id.0.is_empty()
            || intent.succession_cause == SuccessionCause::Exit
            || self
                .store
                .launch_outcome(&intent.launch_request_id.0)?
                .is_some()
        {
            return Ok(None);
        }
        let Some(metaflow) = self.store.metaflow(address)? else {
            return Ok(None);
        };
        let is_predecessor = |id: &flow_ethos::FlowId| id.0 == intent.predecessor.0;
        match metaflow.state {
            // A Refresh can have a native gap before the successor
            // reserves or acknowledges: only its live address owner
            // may borrow the exact predecessor as admission recipient.
            flow_ethos::State::Asleep if self.refreshing.is_waking(address) => Ok(metaflow
                .past
                .0
                .last()
                .filter(|id| is_predecessor(id))
                .cloned()),
            flow_ethos::State::Asleep => Ok(None),
            flow_ethos::State::Awake(id) if is_predecessor(&id) => {
                Ok(self.refreshing.is_waking(address).then_some(id))
            }
            flow_ethos::State::Awake(id) => {
                use crate::store::{ReadsFlowRows, ReadsLaunchAttempt, RecordsReplacement};
                // Ack may already have taken the Address for the Pending
                // successor while native submission/receipt is still in
                // flight: Refresh, Replace and Launch-as-Replace all use
                // the same live request lease and exact binding and hold.
                let request = &intent.launch_request_id;
                if !self.launch_calls.replacement_is_active(&request.0)
                    || !self
                        .store
                        .replacement(&request.0)?
                        .is_some_and(|replacement| {
                            replacement.launch_request_id == *request
                                && replacement.predecessor == intent.predecessor
                        })
                {
                    return Ok(None);
                }
                let Some(attempt) = self.store.launch_attempt(&request.0)? else {
                    return Ok(None);
                };
                if attempt.launch_request_id != *request
                    || attempt.launch_profile.launch_request_id != *request
                    || attempt.launch_profile.address != *address
                    || !attempt
                        .launch_profile
                        .flow_id_option
                        .as_ref()
                        .is_some_and(is_predecessor)
                {
                    return Ok(None);
                }
                let (Some(binding), Some(ack)) = (
                    attempt.native_launch_binding_option,
                    attempt.registration_acknowledgement_option,
                ) else {
                    return Ok(None);
                };
                if binding.launch_request_id != *request
                    || binding.flow_id != id
                    || binding.herdr_pane_binding.launch_request_id != *request
                    || !attempt.native_launch_intent_option.is_some_and(|native| {
                        native.launch_request_id == *request
                            && native.harness_kind == binding.harness_kind
                    })
                    || ack.launch_request_id != *request
                    || ack.flow_id != id
                    || ack.native_session_id != binding.native_session_id
                    || ack.herdr_pane_binding != binding.herdr_pane_binding
                {
                    return Ok(None);
                }
                let Some(successor) = self.store.flow_node(&id.0)? else {
                    return Ok(None);
                };
                let pane = &binding.herdr_pane_binding;
                if successor.flow_lifecycle != signal_flow::FlowLifecycle::Pending
                    || successor.session_id.0 != binding.native_session_id.0
                    || successor.harness_kind != binding.harness_kind
                    || !matches!(&successor.herdr_route_selection, signal_flow::HerdrRouteSelection::Available(route)
                        if route.herdr_session_name == pane.herdr_session_name
                            && route.herdr_agent_name == pane.herdr_agent_name
                            && route.herdr_pane_id == pane.herdr_pane_id
                            && route.herdr_terminal_id == pane.herdr_terminal_id)
                {
                    return Ok(None);
                }
                let Some(hold) = self.store.address_hold(&id.0)? else {
                    return Ok(None);
                };
                if hold.flow_id != id || hold.address != *address {
                    return Ok(None);
                }
                Ok(hold
                    .metaflow_option
                    .filter(|prior| {
                        prior.address == *address
                            && match &prior.state {
                                flow_ethos::State::Awake(previous) => is_predecessor(previous),
                                flow_ethos::State::Asleep => {
                                    prior.past.0.last().is_some_and(is_predecessor)
                                }
                            }
                    })
                    .map(|_| id))
            }
        }
    }
}

/// Durable admission is shared by both ordinary entrances. The reply's
/// completion owns wake/drain, not the caller's wait.
pub(crate) trait AdmitsOrdinarySend {
    fn admit_send_from(&self, send: SendRequest, caller: MessageCaller<'_>) -> SendAnswer;
    fn admit_sends_from(
        &self,
        sends: impl IntoIterator<Item = SendRequest>,
        caller: MessageCaller<'_>,
    ) -> Vec<SendAnswer>;
}

impl AdmitsOrdinarySend for RunningNexus {
    fn admit_send_from(&self, send: SendRequest, caller: MessageCaller<'_>) -> SendAnswer {
        let sender = ObservedSendCaller::new(self, caller);
        self.answer_send(send, &sender, SendResponseBoundary::Admission, None)
    }

    fn admit_sends_from(
        &self,
        sends: impl IntoIterator<Item = SendRequest>,
        caller: MessageCaller<'_>,
    ) -> Vec<SendAnswer> {
        let sender = ObservedSendCaller::new(self, caller);
        // The batch has a single admission turn, not a single outcome.
        // Each Send still takes its usual path, but neither a drain nor
        // another Send can insert a queue boundary between its items.
        let turn = self
            .dispatch_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        sends
            .into_iter()
            .map(|send| {
                self.answer_send(send, &sender, SendResponseBoundary::Admission, Some(&turn))
            })
            .collect()
    }
}

/// A whole ordinary reply and the admitted work that leaves after its
/// write. An unrepresentable observation suppresses the reply, not the work.
pub(crate) struct BatchSend {
    pub(crate) reached: Option<Vec<signal_flow::Reached>>,
    pub(crate) completion: Vec<SendCompletion>,
}

pub(crate) trait AdmitsSeveralSends {
    fn admit_several(
        &self,
        written: Vec<signal_flow::Sending>,
        caller: MessageCaller<'_>,
    ) -> Result<BatchSend, Output>;
    /// Requests already under their priorities, one per address in the
    /// order written, admitted in one turn: a SendSeveral written in a form
    /// older than the message that names no priority keeps each item's.
    fn admit_several_as_written(
        &self,
        sends: Vec<SendRequest>,
        caller: MessageCaller<'_>,
    ) -> BatchSend;
}

impl AdmitsSeveralSends for RunningNexus {
    fn admit_several(
        &self,
        written: Vec<signal_flow::Sending>,
        caller: MessageCaller<'_>,
    ) -> Result<BatchSend, Output> {
        use signal_flow::Sending;
        let store = self.store.as_ref();
        // Every Target is resolved before any is admitted: one that names
        // no faculty refuses the whole SendSeveral, and nothing is sent.
        let sends = written
            .into_iter()
            .flat_map(|sending| match sending {
                Sending::ToOne(send) => vec![send],
                Sending::ToSeveral(sending) => sending
                    .target_vector
                    .into_iter()
                    .map(|target| TargetedRequest {
                        target,
                        sendable_request: sending.sendable_request.clone(),
                    })
                    .collect(),
            })
            .map(|send| send.admitted(&SendWay::Send, store))
            .collect::<Result<Vec<_>, _>>()
            .map_err(AnswersUnadmitted::output)?;
        Ok(self.admit_several_as_written(sends, caller))
    }

    fn admit_several_as_written(
        &self,
        sends: Vec<SendRequest>,
        caller: MessageCaller<'_>,
    ) -> BatchSend {
        let appended = self.admit_sends_from(sends, caller);
        let mut reached = Some(Vec::with_capacity(appended.len()));
        let mut completion = Vec::new();
        for answer in appended {
            if let Some(projected) = answer.private_response.reached() {
                if let Some(reached) = &mut reached {
                    reached.push(projected);
                }
            } else {
                reached = None;
            }
            if let Some(pending) = answer.pending {
                completion.push(SendCompletion {
                    pending,
                    pending_answer: answer._pending_answer,
                });
            }
        }
        BatchSend {
            reached,
            completion,
        }
    }
}

trait ProjectsBatchAdmission {
    fn reached(&self) -> Option<signal_flow::Reached>;
}

impl ProjectsBatchAdmission for PrivateSendResponse {
    fn reached(&self) -> Option<signal_flow::Reached> {
        use crate::message_projection::ProjectsRefusal;
        use signal_flow::{Reached, SendFailure, SendFailureReason};
        Some(match self {
            Self::SendAccepted(accepted) => Reached::Sent(accepted.request_id.clone()),
            Self::Sent(kept) => Reached::Sent(kept.request_id.clone()),
            Self::Kept(request_id) => Reached::Sent(request_id.clone()),
            Self::Down(address) => Reached::Down(address.clone()),
            Self::Refused(refusal)
            | Self::Failed(SendFailure::Unadmitted(SendFailureReason::Refused(refusal))) => {
                Reached::Refused(refusal.visible_refusal())
            }
            // The ordinary admission path does not await a native attempt.
            // Should it ever yield other evidence, neither a fabricated
            // Down nor a per-address refusal is a faithful reply.
            Self::Failed(_) => return None,
        })
    }
}

struct ObservedSendCaller<'a> {
    caller: MessageCaller<'a>,
    sender: Result<SentBy, Box<Output>>,
}

trait ObservesSendCaller<'a> {
    fn new(nexus: &RunningNexus, caller: MessageCaller<'a>) -> Self;
}

impl<'a> ObservesSendCaller<'a> for ObservedSendCaller<'a> {
    fn new(nexus: &RunningNexus, caller: MessageCaller<'a>) -> Self {
        // Read the sender before admission, including when a held refresh
        // can commit a successor while this call waits for its turn.
        Self {
            caller,
            sender: nexus.message_sender(caller),
        }
    }
}

enum SendResponseBoundary {
    Admission,
    #[cfg(test)]
    NativeDelivery,
}

trait AnswersSend {
    fn answer_send(
        &self,
        send: SendRequest,
        sender: &ObservedSendCaller<'_>,
        boundary: SendResponseBoundary,
        batch_turn: Option<&MutexGuard<'_, ()>>,
    ) -> SendAnswer;
}

impl AnswersSend for RunningNexus {
    fn answer_send(
        &self,
        send: SendRequest,
        sender: &ObservedSendCaller<'_>,
        boundary: SendResponseBoundary,
        batch_turn: Option<&MutexGuard<'_, ()>>,
    ) -> SendAnswer {
        let abrupt = !matches!(&send.sendable_message, SendableMessage::Soft(_));
        let observed_sender = &sender.sender;
        // The sender the outcome is recorded with: Unknown when it could
        // not be read.
        let recorded_sender = observed_sender.clone().unwrap_or(SentBy::Unknown);
        let mut recipient = Some(send.address.clone());
        let mut pending_answer = None;
        let mut answer = (|| -> SendAnswer {
            let _turn = batch_turn.is_none().then(|| {
                self.dispatch_gate
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner())
            });
            // The recipient's topic is input, checked before anything else:
            // an uncapitalized camelCase identifier, kept as written.
            {
                use crate::launching::NamesTopic;
                if !send.address.topic.0.as_str().is_camel_case_topic() {
                    return PrivateSendResponse::Refused(Refusal::TopicRefused(
                        send.address.topic.clone(),
                    ))
                    .into();
                }
            }
            use crate::store::{
                caller_only::RecognizesCallerOnly,
                kept_answer::{AnswerRoute, RoutesAnswers},
            };
            let pull_only_answer = match self.store.answers_pull_only(&send.sendable_message) {
                Ok(answer) => answer,
                Err(error) => {
                    return PrivateSendResponse::Refused(Refusal::Store(error.to_string())).into();
                }
            };
            let caller_only = match sender.caller {
                MessageCaller::CallerOnly(caller, _) => {
                    let request = match &send.sendable_message {
                        SendableMessage::HardAbrupt(request)
                        | SendableMessage::MiddleAbrupt(request)
                        | SendableMessage::Soft(request) => request,
                    };
                    if matches!(
                        request,
                        SendableRequest::Result(_) | SendableRequest::Done(_)
                    ) {
                        return PrivateSendResponse::Refused(Refusal::Unresolved).into();
                    }
                    match self.store.caller_only(&caller.flow_id) {
                        Ok(Some(admitted)) if &admitted == caller => Some(admitted),
                        Ok(_) => return PrivateSendResponse::Refused(Refusal::Unresolved).into(),
                        Err(error) => {
                            return PrivateSendResponse::Refused(Refusal::Store(error.to_string()))
                                .into();
                        }
                    }
                }
                _ => None,
            };
            // An answer owed by pull never needs a seat. For other sends,
            // keep the existing check on the written recipient.
            let running = if pull_only_answer {
                None
            } else {
                match self.send_recipient(&send.address) {
                    Ok(Some(flow_id)) => Some(flow_id),
                    Ok(None) => return PrivateSendResponse::Down(send.address.clone()).into(),
                    Err(error) => {
                        return PrivateSendResponse::Refused(Refusal::Store(error.to_string()))
                            .into();
                    }
                }
            };
            let Some(_now) = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .ok()
                .and_then(|elapsed| i64::try_from(elapsed.as_secs()).ok())
            else {
                return PrivateSendResponse::Refused(Refusal::Store(
                    "clock is outside the lease range".into(),
                ))
                .into();
            };
            let sender = match observed_sender.as_ref() {
                Ok(sender) => sender.clone(),
                Err(refusal) => match refusal.as_ref() {
                    Output::Refused(reason) => {
                        return PrivateSendResponse::Refused(reason.clone()).into();
                    }
                    response => {
                        return PrivateSendResponse::Refused(Refusal::Store(format!(
                            "sender identification returned {response:?}"
                        )))
                        .into();
                    }
                },
            };
            let message = match self
                .store
                .resolve_sendable_message(send.sendable_message.clone())
            {
                Ok(Ok(message)) => message,
                Ok(Err(refusal)) => return PrivateSendResponse::Refused(refusal).into(),
                Err(error) => {
                    return PrivateSendResponse::Refused(Refusal::Store(error.to_string())).into();
                }
            };
            if let Some(refusal) = message.oversized_refusal(&sender) {
                return PrivateSendResponse::Refused(refusal).into();
            }
            // A Result or Done goes to the sender of the request it names.
            // A running addressed flow does not authorize a write to a down
            // effective recipient. An unaddressed caller still has its
            // answer kept with the request.
            let recipient = {
                match self.store.answer_route(&message) {
                    Ok(AnswerRoute::Unanswering) => send.address.clone(),
                    Ok(AnswerRoute::To(address)) => {
                        recipient = Some(address.clone());
                        address
                    }
                    Ok(AnswerRoute::Kept(binding) | AnswerRoute::PullOnly(binding)) => {
                        recipient = None;
                        let request_id = binding.request_id.clone();
                        return match self.store.keep_answer(binding, &sender, &message) {
                            Ok(()) => PrivateSendResponse::Kept(request_id).into(),
                            Err(error) => {
                                PrivateSendResponse::Refused(Refusal::Store(error.to_string()))
                                    .into()
                            }
                        };
                    }
                    Err(error) => {
                        return PrivateSendResponse::Refused(Refusal::Store(error.to_string()))
                            .into();
                    }
                }
            };
            let _running = if let Some(running) = running.filter(|_| recipient == send.address) {
                running
            } else {
                match self.send_recipient(&recipient) {
                    Ok(Some(flow_id)) => flow_id,
                    Ok(None) => return PrivateSendResponse::Down(recipient).into(),
                    Err(error) => {
                        return PrivateSendResponse::Refused(Refusal::Store(error.to_string()))
                            .into();
                    }
                }
            };
            // Own the address until the direct call has a receipt or a
            // durable non-retryable failure. Background drain/wake may not
            // submit this same request independently. A metaflow another
            // holds takes the request into its queue instead. A Soft request
            // to a seat in its turn is queued for the seat's idle event.
            // A held Nexus delivers nothing on its own: the request is
            // queued, and handed over once it resumes.
            let direct_lease = match boundary {
                SendResponseBoundary::Admission => None::<crate::waking::WakingLease>,
                #[cfg(test)]
                SendResponseBoundary::NativeDelivery => {
                    let requested = !crate::generated::overriding::HeedsOverrides::permaflow_held(
                        self,
                        recipient.clone(),
                    ) && !crate::generated::overriding::HeedsOverrides::held(self)
                        && (abrupt || self.due_now(std::slice::from_ref(&message), &_running.0));
                    if requested {
                        match self.direct_send_lease(&recipient) {
                            Ok(lease) => lease,
                            Err(refusal) => return (*refusal).into(),
                        }
                    } else {
                        None
                    }
                }
            };
            let admitted_at = std::time::SystemTime::now();
            let admitted = self.store.accept_logical_delivery_for_with_transition(
                &recipient,
                sender,
                flow_ethos::Delivery::Queue,
                message.clone(),
                None,
                crate::store::logical_delivery::LogicalDeliveryTransition {
                    purpose: crate::heartbeat::DeliveryPurpose::Ordinary,
                    handover_reminder: None,
                    deliver_call: None,
                    context_warning: None,
                    caller_only,
                },
            );
            // Each admission is logged with its kind, and a Task's
            // Minutes with the deadline its first reminder is due at.
            let mut pane_input = None;
            if let Ok(PrivateSendResponse::SendAccepted(acceptance)) = &admitted {
                use crate::store::logical_delivery::HoldsAdmissionAnswers;
                pending_answer = Some(self.store.hold_admission_answer(&acceptance.request_id));
                if matches!(boundary, SendResponseBoundary::Admission) {
                    pane_input = Some(
                        self.store
                            .reserve_pane_input_until_reply(&acceptance.request_id),
                    );
                }
                use crate::admission::{Admission, LogsAdmission};
                use crate::store::reminder::RecordsReminders;
                let (Message::HardAbrupt(request)
                | Message::MiddleAbrupt(request)
                | Message::Soft(request)) = &message;
                let deadline = matches!(request, Request::Task(_))
                    .then(|| self.store.reminder(&acceptance.delivery_id.record_key()))
                    .and_then(Result::ok)
                    .flatten()
                    .and_then(|reminder| reminder.due_option.map(|due| due.0));
                eprintln!(
                    "{}",
                    Admission {
                        request,
                        deadline,
                        at: admitted_at,
                    }
                    .log_line()
                );
            }
            drop(_turn);
            match (admitted, direct_lease, boundary) {
                #[cfg(test)]
                (
                    Ok(PrivateSendResponse::SendAccepted(acceptance)),
                    Some(lease),
                    SendResponseBoundary::NativeDelivery,
                ) => self.complete_direct_send(&recipient, acceptance, &lease),
                (Ok(private_response), _, _) => {
                    let pending = matches!(private_response, PrivateSendResponse::SendAccepted(_))
                        .then(|| PendingSend {
                            address: recipient,
                            pane_input,
                        });
                    let response =
                        crate::message_projection::ProjectsSendResponse::visible_send_response(
                            &private_response,
                        );
                    SendAnswer {
                        response,
                        private_response,
                        pending,
                        _pending_answer: None,
                    }
                }
                (Err(error), _, _) => {
                    PrivateSendResponse::Refused(Refusal::Store(error.to_string())).into()
                }
            }
        })();
        if matches!(answer.private_response, PrivateSendResponse::Down(_)) {
            return answer;
        }
        answer._pending_answer = pending_answer;
        if abrupt && let PrivateSendResponse::Refused(refusal) = &answer.private_response {
            answer.private_response =
                PrivateSendResponse::Failed(signal_flow::SendFailure::Unadmitted(
                    signal_flow::SendFailureReason::Refused(refusal.clone()),
                ));
            answer.response =
                crate::message_projection::ProjectsSendResponse::visible_send_response(
                    &answer.private_response,
                );
        }
        use sha2::{Digest, Sha256};
        let digest_text = send.datomize(Vec::new()).protosize().compact();
        let request_digest = format!("{:x}", Sha256::digest(digest_text.as_bytes()));
        let peer = match sender.caller {
            MessageCaller::Process(peer)
            | MessageCaller::Flow(_, peer)
            | MessageCaller::CallerOnly(_, peer) => peer,
        };
        match self.store.record_send_outcome(
            peer.cloned(),
            recorded_sender,
            recipient,
            request_digest,
            answer.private_response.clone(),
        ) {
            Ok(_) => answer,
            Err(error) => {
                eprintln!("send outcome journal failed: {error}");
                // The logical acceptance/event is already durable. Do not
                // turn an admitted request into a false admission refusal.
                answer
            }
        }
    }
}

pub trait LaunchesDeclared {
    /// The Replace of the declared address's running flow. A down address
    /// must use Start; a Launch never starts an absent flow.
    fn declared_launch(&self, launch: LaunchRequest) -> Result<signal_flow::Input, Box<Output>>;
    /// The profile and predecessor state one declared request reads, in the
    /// configured Herdr session. A rehearsal uses semantic identities and
    /// performs no Herdr read.
    fn declared_profile(
        &self,
        launch: LaunchRequest,
        rehearsal: bool,
    ) -> Result<(LaunchProfile, Option<String>), Box<Output>>;
}

impl LaunchesDeclared for RunningNexus {
    fn declared_launch(&self, launch: LaunchRequest) -> Result<signal_flow::Input, Box<Output>> {
        let (profile, predecessor) = self.declared_profile(launch, false)?;
        match predecessor {
            Some(_) => Ok(signal_flow::Input::Replace(profile)),
            None => Err(Box::new(Output::StartRejected(
                StartRejection::StartRequired,
            ))),
        }
    }

    fn declared_profile(
        &self,
        launch: LaunchRequest,
        rehearsal: bool,
    ) -> Result<(LaunchProfile, Option<String>), Box<Output>> {
        let store_refused = |error: crate::store::StoreError| {
            Box::new(Output::Refused(Refusal::Store(error.to_string())))
        };
        let address = launch.address;
        // The topic is input: checked before the declaration is looked up.
        {
            use crate::launching::NamesTopic;
            if !address.topic.0.as_str().is_camel_case_topic() {
                return Err(Box::new(Output::StartRejected(
                    StartRejection::TopicRefused(address.topic.clone()),
                )));
            }
        }
        let Some(declaration) = self
            .store
            .metaflow_declaration(&address)
            .map_err(store_refused)?
        else {
            return Err(Box::new(Output::StartRejected(StartRejection::Undeclared)));
        };
        let Some(model_name) = self
            .store
            .configured_model(&address)
            .map_err(store_refused)?
        else {
            return Err(Box::new(Output::Refused(Refusal::NotConfigured)));
        };
        // A Launch addressed to an Awake metaflow refreshes it: the flow it
        // is Awake as is replaced by the launch, never typed into.
        let predecessor = self
            .confirmed_running_recipient(&address)
            .map_err(store_refused)?
            .map(|flow_id| flow_id.0);
        // Every launch opens in the one configured session, whoever asks; a
        // rehearsal shows that session, as the launch would name it.
        let herdr_session_name = {
            use crate::launching::NamesLaunchSession;
            self.launch_session().map_err(store_refused)?.0
        };
        let profile = LaunchProfile {
            launch_request_id: if rehearsal {
                signal_flow::LaunchRequestId("rehearse-launch".into())
            } else {
                signal_flow::LaunchRequestId("launch".minted_id())
            },
            system_modules: declaration.system_modules,
            prompt_modules: declaration.prompt_modules,
            address: address.clone(),
            model_name: signal_flow::ModelName(model_name),
            effort: signal_flow::Effort(
                self.store
                    .configured_effort(&address)
                    .map_err(store_refused)?,
            ),
            flow_id_option: predecessor.clone().map(flow_ethos::FlowId),
            remembering: launch.remembering,
            herdr_session_name: signal_flow::HerdrSessionName(herdr_session_name),
            leave_outs_option: None,
            flow_kind: declaration.flow_kind,
            tool_set: declaration.tool_set,
            // The declaration's purpose is composed ahead of the brief.
            instruction_prompt: signal_flow::InstructionPrompt(
                launch
                    .instruction_prompt
                    .0
                    .with_purpose(&declaration.purpose.0),
            ),
        };
        Ok((profile, predecessor))
    }
}

/// Renders one declared launch's final native invocation without creating
/// any resource or writing any state.
pub(crate) trait RehearsesDeclared {
    fn rehearse_declared(&self, launch: LaunchRequest) -> Output;
}

impl RehearsesDeclared for RunningNexus {
    fn rehearse_declared(&self, launch: LaunchRequest) -> Output {
        let rejected = |response: Output| match response {
            Output::StartRejected(rejection) => Output::RehearseRejected(rejection),
            Output::Refused(_) => {
                Output::RehearseRejected(StartRejection::LaunchPersistenceRefused)
            }
            _ => Output::RehearseRejected(StartRejection::LaunchPersistenceRefused),
        };
        let (profile, _) = match self.declared_profile(launch, true) {
            Ok(profile) => profile,
            Err(response) => return rejected(*response),
        };
        let harness_arguments = match self.harness_arguments(&profile.address) {
            Ok(arguments) => arguments,
            Err(rejection) => return Output::RehearseRejected(rejection),
        };
        let herdr_session = profile.herdr_session_name.0.clone();
        let composed = match self.perform(Operation::Compose(profile)) {
            Outcome::Composed(composed) => composed,
            Outcome::Failed(Failed_Data::ContextRefused(refusal)) => {
                return Output::RehearseRejected(StartRejection::ContextRefused(refusal));
            }
            Outcome::Failed(Failed_Data::LeaveOutRefused(refusal)) => {
                return Output::RehearseRejected(StartRejection::LeaveOutRefused(refusal));
            }
            Outcome::Failed(Failed_Data::CompositionRefused(refusal)) => {
                return Output::RehearseRejected(StartRejection::CompositionRefused(refusal));
            }
            _ => {
                return Output::RehearseRejected(StartRejection::LaunchPersistenceRefused);
            }
        };
        let mut resources = HarnessCommandResources::rehearsal(&composed.harness_kind);
        resources.herdr_session = herdr_session;
        // A rehearsal pins nothing: it shows the effects as the declaration
        // stands now.
        resources.composed_effects = {
            use crate::store::harness_features::ReadsHarnessFeatures;
            match self
                .store
                .composed_launch_effects(&composed.harness_kind, &composed.leave_outs.0)
            {
                Ok(effects) => effects,
                Err(crate::store::StoreError::UnknownFeature(name)) => {
                    return Output::RehearseRejected(StartRejection::LeaveOutRefused(
                        signal_flow::LeaveOutRefusal(signal_flow::LeaveOut(name)),
                    ));
                }
                Err(_) => {
                    return Output::RehearseRejected(StartRejection::LaunchPersistenceRefused);
                }
            }
        };
        match self
            .herdr
            .harness_command(&composed, resources, &harness_arguments)
        {
            Ok(command) => {
                use crate::emission::WritesHerdrCommandLine;
                match self.herdr.command_line(&command) {
                    Ok(words) => Output::Rehearsed(signal_flow::Command(words.shell_command())),
                    Err(_) => Output::RehearseRejected(StartRejection::CompositionRefused(
                        signal_flow::CompositionRefusal::InvalidHerdrSessionName,
                    )),
                }
            }
            Err(failure) => {
                let cause = match failure {
                    crate::herdr::launch::SpawnFailure::Refused(cause)
                    | crate::herdr::launch::SpawnFailure::RefusedBeforeSubmit(cause) => cause,
                    crate::herdr::launch::SpawnFailure::Unattempted(_)
                    | crate::herdr::launch::SpawnFailure::NotSubmitted(_) => {
                        signal_flow::SpawnRefusalCause::CommandTooLong
                    }
                };
                Output::RehearseRejected(StartRejection::HarnessSpawnRefused(
                    signal_flow::HarnessSpawnRefusal {
                        spawn_refusal_cause: cause,
                        opened_thread_option: None,
                    },
                ))
            }
        }
    }
}

/// One Herdr agent, as a session snapshot shows it.
pub(crate) struct SeenSeat {
    herdr_session_name: String,
    agent: serde_json::Value,
}

/// What the caller's pane showed when no seat could be named in it: raw
/// evidence, never an identity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SeatEvidence {
    /// The caller's pane; None when the caller is in no pane Flow reads.
    pub(crate) pane: Option<crate::caller::CallerPane>,
    /// The label Herdr shows for that pane.
    pub(crate) pane_label: Option<String>,
    /// The native session the pane's agent runs, as far as it was read.
    pub(crate) native_session: Option<String>,
    /// When it was read, in seconds since the Unix epoch.
    pub(crate) observed_at: u64,
}

/// What a refusal of an unnamed caller holds: the evidence and the process,
/// never an identity.
pub(crate) trait RefusesUnidentified {
    /// A caller no pane or seat was read for: its process, observed now.
    fn unidentified(process: Process) -> Self;
    /// A caller whose pane showed `evidence`.
    fn unidentified_with(process: Process, evidence: SeatEvidence) -> Self;
}

impl RefusesUnidentified for Refusal {
    fn unidentified(process: Process) -> Self {
        Self::unidentified_with(
            process,
            SeatEvidence {
                pane: None,
                pane_label: None,
                native_session: None,
                observed_at: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|elapsed| elapsed.as_secs())
                    .unwrap_or_default(),
            },
        )
    }

    fn unidentified_with(process: Process, evidence: SeatEvidence) -> Self {
        Self::Unidentified(evidence.typed(process))
    }
}

/// Seat evidence in the contract's words, with the process it was read for.
pub(crate) trait TypesSeatEvidence {
    fn typed(self, process: Process) -> signal_flow::SeatEvidence;
}

impl TypesSeatEvidence for SeatEvidence {
    fn typed(self, process: Process) -> signal_flow::SeatEvidence {
        signal_flow::SeatEvidence {
            seat_pane_option: self.pane.map(|pane| signal_flow::SeatPane {
                herdr_session_name: signal_flow::HerdrSessionName(pane.herdr_session_name),
                herdr_pane_id: signal_flow::HerdrPaneId(pane.herdr_pane_id),
            }),
            pane_label_option: self.pane_label.map(signal_flow::PaneLabel),
            native_session_id_option: self.native_session.map(signal_flow::NativeSessionId),
            observed_at: signal_flow::ObservedAt(
                i64::try_from(self.observed_at).unwrap_or(i64::MAX),
            ),
            process,
        }
    }
}

pub(crate) trait FindsSeat {
    /// The agent Herdr shows in `pane`, with the native session it runs:
    /// the session Herdr reports, else, for a Codex agent, the one thread
    /// its pane's foreground resumes.
    fn seat_of(&self, pane: &crate::caller::CallerPane)
    -> Result<(SeenSeat, String), SeatEvidence>;
}

/// A Codex agent's thread, when Herdr reports no session for it.
trait ReadsUnreportedThread {
    /// The one thread a Codex agent's pane resumes in its foreground, when
    /// the agent reports no session; None otherwise.
    fn unreported_thread(
        &self,
        herdr_session_name: &str,
        agent: &serde_json::Value,
    ) -> Option<String>;
}

impl ReadsUnreportedThread for RunningNexus {
    fn unreported_thread(
        &self,
        herdr_session_name: &str,
        agent: &serde_json::Value,
    ) -> Option<String> {
        let text = |key: &str| agent.get(key).and_then(serde_json::Value::as_str);
        if text("agent") != Some("codex") || agent.pointer("/agent_session/value").is_some() {
            return None;
        }
        let route = HerdrRoute {
            herdr_session_name: signal_flow::HerdrSessionName(herdr_session_name.to_owned()),
            herdr_agent_name: signal_flow::HerdrAgentName(
                text("name").unwrap_or_default().to_owned(),
            ),
            herdr_pane_id: signal_flow::HerdrPaneId(text("pane_id")?.to_owned()),
            herdr_terminal_id: signal_flow::HerdrTerminalId(text("terminal_id")?.to_owned()),
        };
        let threads = self.herdr.foreground_threads(&route)?;
        let mut threads = threads.into_iter();
        match (threads.next(), threads.next()) {
            (Some(thread), None) => Some(thread),
            _ => None,
        }
    }
}

/// Raw evidence of what a pane showed, read now.
pub(crate) trait GathersSeatEvidence {
    /// The pane, the label Herdr shows for it, the native session read
    /// there, and the time.
    fn seat_evidence(
        &self,
        pane: Option<crate::caller::CallerPane>,
        native_session: Option<String>,
    ) -> SeatEvidence;
}

impl GathersSeatEvidence for RunningNexus {
    fn seat_evidence(
        &self,
        pane: Option<crate::caller::CallerPane>,
        native_session: Option<String>,
    ) -> SeatEvidence {
        SeatEvidence {
            pane_label: pane.as_ref().and_then(|pane| {
                self.herdr
                    .pane_label(&pane.herdr_session_name, &pane.herdr_pane_id)
            }),
            pane,
            native_session,
            observed_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|elapsed| elapsed.as_secs())
                .unwrap_or_default(),
        }
    }
}

/// The Claude process a pane's agent runs, read from its foreground.
pub(crate) trait ReadsClaudeSeat {
    /// The one foreground process of `route` Claude keeps a session file
    /// for, with that session, which agrees with the session Herdr reports
    /// when it reports one; else, with no such file, the one foreground
    /// process, with the session Herdr reports. None otherwise.
    fn claude_process(&self, route: &HerdrRoute, reported: Option<&str>) -> Option<(u32, String)>;
}

/// The route of the agent a session snapshot shows.
pub(crate) trait RoutesAgent {
    fn agent_route(&self, herdr_session_name: &str) -> HerdrRoute;
}

impl RoutesAgent for serde_json::Value {
    fn agent_route(&self, herdr_session_name: &str) -> HerdrRoute {
        let text = |key: &str| {
            self.get(key)
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
                .to_owned()
        };
        HerdrRoute {
            herdr_session_name: signal_flow::HerdrSessionName(herdr_session_name.to_owned()),
            herdr_agent_name: signal_flow::HerdrAgentName(text("name")),
            herdr_pane_id: signal_flow::HerdrPaneId(text("pane_id")),
            herdr_terminal_id: signal_flow::HerdrTerminalId(text("terminal_id")),
        }
    }
}

impl ReadsClaudeSeat for RunningNexus {
    fn claude_process(&self, route: &HerdrRoute, reported: Option<&str>) -> Option<(u32, String)> {
        use crate::claude::ReadsClaudeSessions;
        let foreground = self.herdr.foreground_processes(route).unwrap_or_default();
        let recorded = foreground
            .iter()
            .filter_map(|process| {
                self.herdr
                    .claude_sessions
                    .session_of(process.process_id)
                    .map(|session| (process.process_id, session))
            })
            .collect::<Vec<_>>();
        match (recorded.as_slice(), foreground.as_slice(), reported) {
            ([(process_id, session)], _, Some(reported)) if session == reported => {
                Some((*process_id, session.clone()))
            }
            ([(process_id, session)], _, None) => Some((*process_id, session.clone())),
            ([], [only], Some(reported)) => Some((only.process_id, reported.to_owned())),
            _ => None,
        }
    }
}

impl FindsSeat for RunningNexus {
    fn seat_of(
        &self,
        pane: &crate::caller::CallerPane,
    ) -> Result<(SeenSeat, String), SeatEvidence> {
        let Some(agent) = self
            .herdr
            .session_snapshot(&pane.herdr_session_name)
            .and_then(|snapshot| {
                snapshot
                    .pointer("/result/snapshot/agents")
                    .and_then(serde_json::Value::as_array)
                    .cloned()
            })
            .unwrap_or_default()
            .into_iter()
            .find(|agent| {
                agent.get("pane_id").and_then(serde_json::Value::as_str)
                    == Some(pane.herdr_pane_id.as_str())
            })
        else {
            return Err(self.seat_evidence(Some(pane.clone()), None));
        };
        let reported = agent
            .pointer("/agent_session/value")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned);
        let session = match agent.get("agent").and_then(serde_json::Value::as_str) {
            Some("claude") => self
                .claude_process(
                    &agent.agent_route(&pane.herdr_session_name),
                    reported.as_deref(),
                )
                .map(|(_, session)| session),
            Some("codex") => reported
                .clone()
                .or_else(|| self.unreported_thread(&pane.herdr_session_name, &agent)),
            _ => None,
        };
        match session {
            Some(session) => Ok((
                SeenSeat {
                    herdr_session_name: pane.herdr_session_name.clone(),
                    agent,
                },
                session,
            )),
            None => Err(self.seat_evidence(Some(pane.clone()), reported)),
        }
    }
}

pub trait BindsSeats {
    /// Binds the seat in the named pane as the metaflow at `address`, from
    /// any caller.
    fn bind_seat(&self, request: signal_flow::BindSeat_Data) -> Output;
    /// Adopts that seat only when the native session it runs is the one
    /// named.
    fn adopt(&self, request: signal_flow::Adopt_Data) -> Output;
}

impl BindsSeats for RunningNexus {
    fn bind_seat(&self, request: signal_flow::BindSeat_Data) -> Output {
        match self.adopt_seat(request.address, &request.seat_pane, None) {
            Output::Bound(flow_id) => Output::SeatBound(flow_id),
            response => response,
        }
    }

    fn adopt(&self, request: signal_flow::Adopt_Data) -> Output {
        match self.adopt_seat(
            request.address,
            &request.seat_pane,
            Some(request.native_session_id.0.as_str()),
        ) {
            Output::Bound(flow_id) => Output::Adopted(flow_id),
            response => response,
        }
    }
}

/// A refusal's process when no process is named: the seat's evidence
/// stands for the seat, whoever asked.
trait NamesNoProcess {
    fn none() -> Self;
}

impl NamesNoProcess for Process {
    fn none() -> Self {
        Process {
            pid: flow_ethos::generated::library::Pid(0),
            started: flow_ethos::generated::library::Started(0),
        }
    }
}

/// Reads the native proof for a same-UUID Claude process already resumed by
/// the caller. A Herdr session label alone, or a fresh `--session-id`, is not
/// enough to reopen an ended Flow incarnation.
trait WitnessesClaudeResume {
    fn witnessed_claude_resume(
        &self,
        node: &signal_flow::FlowNode,
        binding: &meta_signal_flow::FlowBinding,
    ) -> Option<crate::store::ResumedClaudeSeat>;
}
impl WitnessesClaudeResume for RunningNexus {
    fn witnessed_claude_resume(
        &self,
        node: &signal_flow::FlowNode,
        binding: &meta_signal_flow::FlowBinding,
    ) -> Option<crate::store::ResumedClaudeSeat> {
        use crate::binding::ChecksProcessIdentity;
        use crate::claude::ReadsClaudeSessions;
        use crate::generated::memory::SeatStanding;
        use crate::seat_observation::ReadsNativeStanding;
        use crate::store::{FlowStore, ReadsFlowMemory};
        let signal_flow::HerdrRouteSelection::Available(route) = &node.herdr_route_selection else {
            return None;
        };
        let pid = u32::try_from(binding.process_identity.process_id.0).ok()?;
        let session = node.session_id.0.as_str();
        let foreground = self.herdr.foreground_processes(route)?;
        let process = foreground
            .iter()
            .find(|process| process.process_id == pid)?;
        let mut resumes = process
            .arguments
            .windows(2)
            .filter(|pair| pair[0] == "--resume");
        if resumes.next().map(|pair| pair[1].as_str()) != Some(session)
            || resumes.next().is_some()
            || process
                .arguments
                .iter()
                .any(|arg| arg == "--fork-session" || arg == "--session-id")
            || self.herdr.claude_sessions.session_of(pid).as_deref() != Some(session)
            || self.herdr.claude_sessions.session_process(session) != Some(Some(pid))
        {
            return None;
        }
        let SeatStanding::Alive(activity) = self.read_native_standing(node)? else {
            return None;
        };
        let process = FlowStore::process_identity_for_pid(pid)?;
        binding
            .process_identity
            .is_live_process()
            .then_some(crate::store::ResumedClaudeSeat { process, activity })
    }
}

/// Binds the seat of a named pane to its Address, idempotently for a seat
/// Flow already knows.
trait AdoptsSeat {
    fn adopt_seat(
        &self,
        address: Address,
        pane: &signal_flow::SeatPane,
        expected_session: Option<&str>,
    ) -> Output;
}

impl AdoptsSeat for RunningNexus {
    fn adopt_seat(
        &self,
        address: Address,
        pane: &signal_flow::SeatPane,
        expected_session: Option<&str>,
    ) -> Output {
        let _turn = self
            .dispatch_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        // A restart holds the Address: no seat binds to it meanwhile.
        use crate::store::down::RecordsDown;
        match self.store.down(&address) {
            Ok(None) => {}
            Ok(Some(_)) => return Output::Down(address),
            Err(error) => return Output::Refused(Refusal::Store(error.to_string())),
        }
        if !matches!(self.unresolved_harness_reset_at(&address), Ok(false)) {
            return Output::Refused(Refusal::Locked);
        }
        let pane = crate::caller::CallerPane {
            herdr_session_name: pane.herdr_session_name.0.clone(),
            herdr_pane_id: pane.herdr_pane_id.0.clone(),
        };
        use crate::generated::memory::SeatStanding;
        use crate::store::ReadsFlowRows;
        use crate::store::current_seat::{RecordsCurrentSeats, SeatDecision};
        // The flow the Address is Awake as, still shown in this pane, binds
        // idempotently. At takeover an ended Claude seat can still have an
        // Active historical row and an unnormalized Awake address.
        if expected_session.is_none()
            && let Some(flow_id) = self.live_awake_flow(&address)
            && let Ok(Some(node)) = self.store.flow_node(&flow_id)
            && (node.harness_kind != HarnessKind::Claude
                || matches!(self.store.seat_decision(&flow_id), Ok(decision)
                    if !matches!(decision, SeatDecision::Observed(SeatStanding::Ended))))
            && let signal_flow::HerdrRouteSelection::Available(route) = &node.herdr_route_selection
            && route.herdr_session_name.0 == pane.herdr_session_name
            && route.herdr_pane_id.0 == pane.herdr_pane_id
            && self.herdr.pane_presence(&node) == crate::herdr::PanePresence::Present
        {
            return Output::Bound(signal_flow::FlowId(flow_id));
        }
        // A pane no seat is named in is refused, and what it showed is
        // logged as it was read, never made into an identity.
        let refused = |evidence: SeatEvidence| {
            eprintln!(
                "flow-nexus: BindSeat {address:?} names no seat in pane {:?}: label {:?}, session {:?}, at {}",
                evidence.pane, evidence.pane_label, evidence.native_session, evidence.observed_at
            );
            Output::Refused(Refusal::unidentified_with(Process::none(), evidence))
        };
        let (seat, native_session_id) = match self.seat_of(&pane) {
            Ok(found) => found,
            Err(evidence) => return refused(evidence),
        };
        let unidentified =
            || refused(self.seat_evidence(Some(pane.clone()), Some(native_session_id.clone())));
        if expected_session.is_some_and(|expected| expected != native_session_id) {
            return unidentified();
        }
        let text = |pointer: &str| {
            seat.agent
                .pointer(pointer)
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned)
        };
        let harness_kind = match text("/agent").as_deref() {
            Some("claude") => HarnessKind::Claude,
            Some("codex") => HarnessKind::Codex,
            _ => return unidentified(),
        };
        let (
            Some(herdr_workspace_id),
            Some(herdr_pane_id),
            Some(herdr_terminal_id),
            Some(herdr_tab_id),
        ) = (
            text("/workspace_id"),
            text("/pane_id"),
            text("/terminal_id"),
            text("/tab_id"),
        )
        else {
            return unidentified();
        };
        let herdr_agent_name = text("/name").unwrap_or_default();
        let model_name = self
            .store
            .configured_model(&address)
            .ok()
            .flatten()
            .unwrap_or_default();
        if model_name.is_empty() {
            return unidentified();
        }
        let route = HerdrRoute {
            herdr_session_name: signal_flow::HerdrSessionName(seat.herdr_session_name.clone()),
            herdr_agent_name: signal_flow::HerdrAgentName(herdr_agent_name.clone()),
            herdr_pane_id: signal_flow::HerdrPaneId(herdr_pane_id.clone()),
            herdr_terminal_id: signal_flow::HerdrTerminalId(herdr_terminal_id.clone()),
        };
        // A Codex seat's process resumes its thread; a Claude seat's is the
        // one Claude process of the pane's foreground.
        let seat_process = match harness_kind {
            HarnessKind::Codex => {
                let Some(foreground) = self.herdr.foreground_processes(&route) else {
                    return unidentified();
                };
                let resuming = foreground
                    .iter()
                    .filter(|process| {
                        process
                            .arguments
                            .windows(2)
                            .any(|pair| pair[0] == "resume" && pair[1] == native_session_id)
                    })
                    .collect::<Vec<_>>();
                let [process] = resuming.as_slice() else {
                    return unidentified();
                };
                process.process_id
            }
            HarnessKind::Claude => {
                let reported = text("/agent_session/value");
                match self.claude_process(&route, reported.as_deref()) {
                    Some((process_id, _)) => process_id,
                    None => return unidentified(),
                }
            }
        };
        let Some(process_identity) = meta_signal_flow::ProcessIdentity::of(seat_process) else {
            return unidentified();
        };
        let Ok(working_directory) = std::fs::canonicalize(format!("/proc/{seat_process}/cwd"))
        else {
            return unidentified();
        };
        let Ok(flow_id) = self
            .herdr
            .claim_flow_identity(&harness_kind, &native_session_id)
        else {
            return unidentified();
        };
        // The historical launch row is not the seat's current standing.
        // For Claude, a committed Ended must enter witnessed recovery, even
        // when the Address still says Awake and the historical row is Active.
        let ended_claude = if harness_kind == HarnessKind::Claude {
            match self.store.seat_decision(&flow_id) {
                Ok(decision) => matches!(decision, SeatDecision::Observed(SeatStanding::Ended)),
                Err(error) => return Output::Refused(Refusal::Store(error.to_string())),
            }
        } else {
            false
        };
        if !ended_claude && self.live_awake_flow(&address).as_deref() == Some(flow_id.as_str()) {
            if harness_kind == HarnessKind::Claude {
                match self.store.flow_node(&flow_id) {
                    Ok(Some(old))
                        if matches!(&old.herdr_route_selection,
                            signal_flow::HerdrRouteSelection::Available(old_route)
                            if old_route.herdr_session_name == route.herdr_session_name
                                && old_route.herdr_pane_id == route.herdr_pane_id
                                && old_route.herdr_terminal_id == route.herdr_terminal_id) => {}
                    Ok(_) => return Output::Refused(Refusal::Taken(address)),
                    Err(error) => return Output::Refused(Refusal::Store(error.to_string())),
                }
            }
            return Output::Bound(signal_flow::FlowId(flow_id));
        }
        let binding = meta_signal_flow::FlowBinding {
            flow_id: signal_flow::FlowId(flow_id.clone()),
            aspect: address.aspect.clone(),
            model_name: signal_flow::ModelName(model_name.clone()),
            harness_kind: harness_kind.clone(),
            native_session_id: signal_flow::NativeSessionId(native_session_id.clone()),
            herdr_workspace_id: signal_flow::HerdrWorkspaceId(herdr_workspace_id),
            herdr_pane_id: signal_flow::HerdrPaneId(herdr_pane_id.clone()),
            herdr_tab_id: meta_signal_flow::HerdrTabId(herdr_tab_id),
            herdr_terminal_id: signal_flow::HerdrTerminalId(herdr_terminal_id.clone()),
            herdr_agent_name: signal_flow::HerdrAgentName(herdr_agent_name.clone()),
            process_identity,
            working_directory: meta_signal_flow::WorkingDirectory(
                working_directory.to_string_lossy().into_owned(),
            ),
        };
        let role = CallerIdentity {
            flow_id: flow_ethos::FlowId(flow_id.clone()),
            aspect: address.aspect.clone(),
            model_name: flow_ethos::ModelName(model_name),
        };
        match self.verified_seat_node(&seat.herdr_session_name, &address, &binding) {
            Err(reason) => {
                eprintln!(
                    "flow-nexus: BindSeat {address:?}: the seat's binding is refused: {reason:?}"
                );
                unidentified()
            }
            Ok(node) => {
                let mut recovery_admission = None;
                let resumed = if expected_session.is_some() && ended_claude {
                    if self.refreshing.is_waking(&address) {
                        return Output::Refused(Refusal::Locked);
                    }
                    recovery_admission = self.waking.hold(&address);
                    if recovery_admission.is_none() {
                        return Output::Refused(Refusal::Locked);
                    }
                    match self.witnessed_claude_resume(&node, &binding) {
                        Some(evidence) => Some(evidence),
                        None => return unidentified(),
                    }
                } else {
                    None
                };
                use crate::codex_authority::ReadsCodexAuthority;
                let responder = self.adoption_codex_endpoint(&node, &role.model_name.0);
                let adopted = self.store.adopt_existing_flow(
                    node,
                    role,
                    address.clone(),
                    &binding,
                    resumed,
                    responder,
                );
                drop(recovery_admission);
                match adopted {
                    Ok(ExistingSeatAdoption::Bound(_)) => {
                        Output::Bound(signal_flow::FlowId(flow_id))
                    }
                    Ok(ExistingSeatAdoption::Refused(_)) => {
                        Output::Refused(Refusal::Taken(address))
                    }
                    Err(error) => Output::Refused(Refusal::Store(error.to_string())),
                }
            }
        }
    }
}

/// A direct reply is based on native receipt evidence, never admission,
/// placement, an interrupt, or a successful bridge submission.
pub(crate) trait CompletesDirectSends {
    /// The caller holds the dispatch gate until admission completes. None
    /// while the metaflow is held, by a refresh, a threshold refresh
    /// starting its successor: the request is then queued on
    /// the metaflow for the flow the holder leaves Awake, never typed into
    /// an ending or starting pane.
    fn direct_send_lease(
        &self,
        address: &Address,
    ) -> Result<Option<crate::waking::WakingLease>, Box<PrivateSendResponse>>;
    /// Hands the admitted request over to its running recipient and
    /// answers what the hand-over recorded: Sent once it is
    /// Delivered, accepted Uncertain when the pane writer could not tell,
    /// accepted and pending while it stays queued for its seat.
    fn complete_direct_send(
        &self,
        address: &Address,
        acceptance: signal_flow::SendAcceptance,
        lease: &crate::waking::WakingLease,
    ) -> SendAnswer;
}

impl CompletesDirectSends for RunningNexus {
    fn direct_send_lease(
        &self,
        address: &Address,
    ) -> Result<Option<crate::waking::WakingLease>, Box<PrivateSendResponse>> {
        use signal_flow::{SendFailure, SendFailureReason};
        let failed =
            |reason| Box::new(PrivateSendResponse::Failed(SendFailure::Unadmitted(reason)));
        let Some(lease) = self.waking.hold(address) else {
            return Ok(None);
        };
        if crate::generated::overriding::HeedsOverrides::permaflow_held(self, address.clone()) {
            return Ok(None);
        }
        let flow_id = self.confirmed_running_recipient(address).map_err(|error| {
            failed(SendFailureReason::Refused(Refusal::Store(
                error.to_string(),
            )))
        })?;
        let Some(flow_id) = flow_id.as_ref().map(|id| &id.0) else {
            return Ok(None);
        };
        // A restart holds the Address: the request queues for the resumed seat.
        if !matches!(self.store.address_hold(flow_id), Ok(None))
            || !matches!(
                crate::store::harness_reset::RecordsHarnessResets::harness_reset_record(
                    &*self.store,
                    flow_id
                ),
                Ok(None)
            )
        {
            return Ok(None);
        }
        Ok(Some(lease))
    }
    fn complete_direct_send(
        &self,
        address: &Address,
        acceptance: signal_flow::SendAcceptance,
        lease: &crate::waking::WakingLease,
    ) -> SendAnswer {
        use signal_flow::{DeliveryState, SendFailure, SendFailureReason};
        let logical_id = acceptance.delivery_id;
        let outcome = crate::waking::DrainsHeldSeats::drain_all_held(self, address.clone(), lease);
        let state = match self.store.logical_delivery_snapshot(&logical_id) {
            Ok(Some(snapshot)) => snapshot.delivery_state,
            Ok(None) => {
                return PrivateSendResponse::Refused(Refusal::Store(
                    "the admitted request has no delivery record".into(),
                ))
                .into();
            }
            Err(error) => {
                return PrivateSendResponse::Refused(Refusal::Store(error.to_string())).into();
            }
        };
        if let Some(response) = state.completed_direct_response(&acceptance) {
            return response.into();
        }
        let failed = |send_failure_reason| -> SendAnswer {
            PrivateSendResponse::Failed(SendFailure::Admitted(
                signal_flow::SendFailure_Admitted_Data {
                    delivery_id: logical_id,
                    request_id: acceptance.request_id.clone(),
                    send_failure_reason,
                },
            ))
            .into()
        };
        match state {
            DeliveryState::Uncertain => {
                PrivateSendResponse::SendAccepted(signal_flow::SendAcceptance {
                    delivery_state: DeliveryState::Uncertain,
                    ..acceptance
                })
                .into()
            }
            // Still queued for a seat that is Awake: it is handed over at the
            // seat's next due event, as any queued request is.
            DeliveryState::Queued | DeliveryState::Retryable(_)
                if self.live_awake_flow(address).is_some() =>
            {
                let private_response = PrivateSendResponse::SendAccepted(acceptance);
                SendAnswer {
                    response:
                        crate::message_projection::ProjectsSendResponse::visible_send_response(
                            &private_response,
                        ),
                    private_response,
                    pending: Some(PendingSend {
                        address: address.clone(),
                        pane_input: None,
                    }),
                    _pending_answer: None,
                }
            }
            // If a previously running recipient stopped after admission,
            // retain the truthful receipt without starting a replacement.
            // A write still in flight is answered as it stands, and is never
            // handed over a second time.
            DeliveryState::Queued | DeliveryState::Retryable(_) | DeliveryState::Attempting => {
                PrivateSendResponse::SendAccepted(signal_flow::SendAcceptance {
                    delivery_state: state,
                    ..acceptance
                })
                .into()
            }
            _ => failed(SendFailureReason::NotSent(format!("{outcome:?}"))),
        }
    }
}
