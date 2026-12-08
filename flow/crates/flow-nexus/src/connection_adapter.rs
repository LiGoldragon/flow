//! Flow's migration boundary between value-returning domain calls and a
//! socket lifetime. Generated Answerable and direct snapshots stay intact.
//! Each intercepted Input may move independently to a body-yielded answer.

use super::*;
use crate::peer::NamesResolverProcess;
use crate::sending::{
    AdmitsOrdinarySend, AdmitsSeveralSends, AdmitsTargeted, AnswersUnadmitted, AttributesMessages,
    CompletesAdmittedSends, MessageCaller, SendCompletion, SendWay,
};
use crate::store::metaflow::BoundCaller;

/// Kernel process evidence stays kernel-owned. Only the tagged entrance
/// supplies a pre-resolved Flow binding for caller attribution.
struct ConnectionCaller {
    process: Option<Process>,
    peer: Option<CallerProcess>,
    bound: Option<BoundCaller>,
}

trait AttributesConnectionCaller {
    fn message(&self) -> MessageCaller<'_>;
    fn origin(&self, nexus: &RunningNexus) -> Origin;
    fn resolver(&self, nexus: &RunningNexus) -> meta_signal_flow::ResolverIdentity;
}

impl AttributesConnectionCaller for ConnectionCaller {
    fn message(&self) -> MessageCaller<'_> {
        match self.bound.as_ref() {
            Some(bound) => MessageCaller::Flow(&bound.address, self.process.as_ref()),
            None => MessageCaller::Process(self.process.as_ref()),
        }
    }

    fn origin(&self, nexus: &RunningNexus) -> Origin {
        match self.bound.as_ref() {
            Some(bound) => Origin::Flow(bound.origin.clone()),
            None => nexus.origin_of_process(self.process.as_ref()),
        }
    }

    fn resolver(&self, nexus: &RunningNexus) -> meta_signal_flow::ResolverIdentity {
        match self.bound.as_ref() {
            None => nexus.meta_resolver(self.peer),
            Some(bound) => {
                let mut resolver = meta_signal_flow::ResolverIdentity::for_peer(self.peer);
                resolver.flow_id_option = Some(bound.origin.flow_id.clone());
                resolver
            }
        }
    }
}

struct OrdinaryEnvelope {
    input: Input,
    caller: ConnectionCaller,
}

struct MetaEnvelope {
    input: meta_signal_flow::Input,
    caller: ConnectionCaller,
}

struct FlowConnectionAdapter<'a> {
    nexus: &'a RunningNexus,
}

enum ReplyOutput {
    Ordinary(Box<Output>),
    Meta(Box<meta_signal_flow::Output>),
    /// An old Answer's kept message, written as the old contract's Answered.
    AnsweredAsWritten(signal_flow::VisibleNativeInput),
    Unwritten(String),
}

struct Reply {
    output: ReplyOutput,
    completion: Completion,
}

/// This is the observed write contract, including the deliberately different
/// W0/WR, W1 and WD policies of the baseline handler table.
enum Completion {
    OnSuccessfulWrite(PostReplyOperation),
    AfterAnyWrite(PostReplyOperation),
    NoPostReplyWork,
}

// Operation payloads are kept separately so completion policy remains visible
// without borrowing the answer or keeping the peer alive.
enum PostReplyOperation {
    SettleStops,
    AttributedReport {
        flow_id: signal_flow::FlowId,
        event: Box<signal_flow::Event>,
        attribution: crate::reporting::ReportAttribution,
    },
    SendsAdmitted(Vec<SendCompletion>),
    DrainAwake(signal_flow::Address),
    SettleThenBoundExisting(Option<signal_flow::FlowId>),
}

enum Observation {
    Ordinary(ObserveSelection),
    Sends {
        selection: crate::observe_sends::SendSelection,
        cursor: Option<i64>,
    },
    Configuration,
}

enum Serving {
    Reply(Box<Reply>),
    Observation(Observation),
}

trait AdaptsFlowConnection {
    fn ordinary(&self, envelope: OrdinaryEnvelope) -> Serving;
    fn meta(&self, envelope: MetaEnvelope) -> Serving;
}

trait YieldsFlowReply {
    fn reply(self, completion: Completion) -> Serving;
}

/// An admitted Send answers, and its delivery leaves after the reply is
/// written.
trait YieldsAdmittedReply {
    fn admitted_reply(self) -> Serving;
}

impl YieldsAdmittedReply for crate::sending::BatchSend {
    fn admitted_reply(self) -> Serving {
        let output = match self.reached {
            Some(reached) => ReplyOutput::Ordinary(Box::new(Output::SentSeveral(reached))),
            None => ReplyOutput::Unwritten(
                "batch admission returned an observation outside the reply contract".into(),
            ),
        };
        Serving::Reply(Box::new(Reply {
            output,
            completion: Completion::AfterAnyWrite(PostReplyOperation::SendsAdmitted(
                self.completion,
            )),
        }))
    }
}

impl YieldsAdmittedReply for crate::sending::SendAnswer {
    fn admitted_reply(self) -> Serving {
        let completion = match self.pending {
            Some(pending) => {
                Completion::AfterAnyWrite(PostReplyOperation::SendsAdmitted(vec![SendCompletion {
                    pending,
                    pending_answer: self._pending_answer,
                }]))
            }
            None => Completion::NoPostReplyWork,
        };
        self.response.reply(completion)
    }
}

trait CompletesReply {
    /// Returns the original write error even if an always-after-write
    /// operation runs. The caller has already dropped the connection.
    fn complete(
        self,
        written: Result<(), String>,
        perform: impl FnOnce(PostReplyOperation),
    ) -> Result<(), String>;
}

trait PerformsPostReply {
    fn perform(self, nexus: &RunningNexus);
}

trait WritesAdaptedReply {
    fn write_reply(
        self,
        reply: Reply,
        perform: impl FnOnce(PostReplyOperation),
    ) -> Result<(), String>;
}

trait ServesAdaptedConnection {
    fn serve_adapted(self, nexus: &RunningNexus, serving: Serving) -> Result<(), String>;
    fn serve_observation(
        self,
        nexus: &RunningNexus,
        observation: Observation,
    ) -> Result<(), String>;
}

impl AdaptsFlowConnection for FlowConnectionAdapter<'_> {
    fn ordinary(&self, envelope: OrdinaryEnvelope) -> Serving {
        let nexus = self.nexus;
        let OrdinaryEnvelope { input, caller } = envelope;
        let response = match input {
            Input::LaunchStatus(id) => nexus.launch_status(&id.0),
            query @ Input::Current(_) => {
                // Current is a passive query of this Nexus only. It
                // neither settles an old Stop nor wakes any deferred work.
                let _turn = nexus
                    .dispatch_gate
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                return nexus
                    .dispatch_from(query, Origin::Unbound)
                    .reply(Completion::NoPostReplyWork);
            }
            Input::Observe(selection) => {
                return Serving::Observation(Observation::Ordinary(selection));
            }
            Input::ObserveSends(cursor) => {
                return Serving::Observation(Observation::Sends {
                    selection: crate::observe_sends::SendSelection::Every,
                    cursor: cursor.map(|value| value.0),
                });
            }
            Input::ObserveSender(forwarded) => {
                let selected = match caller.bound.as_ref() {
                    Some(_) => nexus.message_sender(caller.message()),
                    None => nexus.observation_sender(&forwarded),
                };
                let sender = match selected {
                    Ok(sender) => sender,
                    Err(refusal) => return refusal.reply(Completion::NoPostReplyWork),
                };
                return Serving::Observation(Observation::Sends {
                    selection: crate::observe_sends::SendSelection::Sent(sender),
                    cursor: forwarded.delivery_cursor_option.map(|value| value.0),
                });
            }
            Input::ObserveDeliveries(cursor) => {
                return Serving::Observation(Observation::Sends {
                    selection: crate::observe_sends::SendSelection::Message,
                    cursor: cursor.map(|value| value.0),
                });
            }
            Input::Report(report) => {
                let flow_id = report.flow_id.clone();
                let event = report.event.clone();
                let (response, attribution) = nexus.report_with_attribution(report);
                let operation = PostReplyOperation::AttributedReport {
                    flow_id,
                    event: Box::new(event),
                    attribution,
                };
                let completion = if response == Output::Reported {
                    Completion::OnSuccessfulWrite(operation)
                } else {
                    Completion::NoPostReplyWork
                };
                return response.reply(completion);
            }
            Input::ResolveCaller(claim) => match caller.bound.as_ref() {
                Some(bound) => {
                    use crate::store::ReadsFlowRoles;
                    use signal_flow::CallerResolutionRejection;
                    match nexus.store.role(&bound.origin.flow_id.0) {
                        Ok(Some(identity)) if claim.is_some_and(|id| id != identity.flow_id) => {
                            Output::CallerResolutionRejected(
                                CallerResolutionRejection::CallerMismatch(identity),
                            )
                        }
                        Ok(Some(identity)) => Output::CallerResolved(identity),
                        _ => Output::CallerResolutionRejected(
                            CallerResolutionRejection::CallerUnknown,
                        ),
                    }
                }
                None => nexus.resolve_caller(
                    caller
                        .peer
                        .and_then(|process| process.caller_pane(&nexus.herdr)),
                    claim,
                ),
            },
            query @ (Input::Bind(_)
            | Input::Identify(_)
            | Input::IdentifyThread(_)
            | Input::Lock(_)
            | Input::Release(_)
            | Input::ArchiveRequest(_)
            | Input::Acknowledge(_)) => {
                return nexus
                    .dispatch_metaflow_peer(query, caller.process.as_ref())
                    .response
                    .reply(Completion::NoPostReplyWork);
            }
            Input::Deliver(request) => {
                let address = request.lock.second_address.clone();
                let answer =
                    nexus.dispatch_metaflow_peer(Input::Deliver(request), caller.process.as_ref());
                let completion = if matches!(answer.response, Output::SendAccepted(_)) {
                    Completion::AfterAnyWrite(PostReplyOperation::DrainAwake(address))
                } else {
                    Completion::NoPostReplyWork
                };
                return answer.response.reply(completion);
            }
            Input::SendSeveral(written) => {
                return match nexus.admit_several(written, caller.message()) {
                    Ok(batch) => batch.admitted_reply(),
                    Err(refused) => refused.reply(Completion::NoPostReplyWork),
                };
            }
            Input::Send(written) => {
                return match written.admitted(&SendWay::Send, nexus.store.as_ref()) {
                    Ok(send) => nexus
                        .admit_send_from(send, caller.message())
                        .admitted_reply(),
                    Err(unadmitted) => unadmitted.output().reply(Completion::NoPostReplyWork),
                };
            }
            Input::Interrupt(written) => {
                return match written.admitted(&SendWay::Interrupt, nexus.store.as_ref()) {
                    Ok(send) => nexus
                        .admit_send_from(send, caller.message())
                        .admitted_reply(),
                    Err(unadmitted) => unadmitted.output().reply(Completion::NoPostReplyWork),
                };
            }
            Input::DeliverAll(address) => {
                return nexus
                    .deliver_all(address)
                    .reply(Completion::NoPostReplyWork);
            }
            Input::Remind(remind) => {
                let sent_by = nexus.message_sender(caller.message());
                let response = match sent_by {
                    Ok(sent_by) => nexus.remind(remind, sent_by),
                    Err(refusal) => *refusal,
                };
                return response.reply(Completion::NoPostReplyWork);
            }
            // CloseRequest records the process that closed the request, as
            // the connection showed it.
            Input::CloseRequest(request_id) => {
                use crate::queue_operations::OperatesOnRequestsAndQueues;
                return nexus
                    .close_request_from(&request_id, caller.process.as_ref(), &caller.origin(nexus))
                    .reply(Completion::NoPostReplyWork);
            }
            Input::BindSeat(request) => {
                let address = request.address.clone();
                let response = nexus.bind_seat(request);
                let completion = if matches!(response, Output::SeatBound(_)) {
                    Completion::AfterAnyWrite(PostReplyOperation::DrainAwake(address))
                } else {
                    Completion::NoPostReplyWork
                };
                return response.reply(completion);
            }
            Input::Adopt(request) => {
                let address = request.address.clone();
                let response = nexus.adopt(request);
                let completion = if matches!(response, Output::Adopted(_)) {
                    Completion::AfterAnyWrite(PostReplyOperation::DrainAwake(address))
                } else {
                    Completion::NoPostReplyWork
                };
                return response.reply(completion);
            }
            Input::Launch(launch) => {
                let origin = caller.origin(nexus);
                let declared = {
                    let _turn = nexus
                        .dispatch_gate
                        .lock()
                        .unwrap_or_else(|poisoned| poisoned.into_inner());
                    nexus.declared_launch(launch)
                };
                match declared {
                    Ok(query) => nexus.dispatch_serially(query, origin),
                    Err(refusal) => *refusal,
                }
            }
            query @ (Input::Start(_)
            | Input::StartWithHandover(_)
            | Input::StartProfile(_)
            | Input::Replace(_)) => {
                let origin = caller.origin(nexus);
                nexus.dispatch_serially(query, origin)
            }
            query @ Input::Cancel(_) => {
                let origin = caller.origin(nexus);
                nexus.dispatch_serially(query, origin)
            }
            // A Refresh is bound to its caller: a flow of the Address,
            // still current or not, refreshes only itself.
            Input::Refresh(address) => {
                use crate::caller::ReadsRefreshCaller;
                let refresh_caller = match caller.bound.as_ref() {
                    Some(bound) => {
                        nexus.origin_refresh_caller(Origin::Flow(bound.origin.clone()), &address)
                    }
                    None => nexus.refresh_caller(caller.process.as_ref(), &address),
                };
                nexus.dispatch_refresh(address, refresh_caller)
            }
            query => nexus.dispatch_serially(query, Origin::Unbound),
        };
        response.reply(Completion::OnSuccessfulWrite(
            PostReplyOperation::SettleStops,
        ))
    }

    fn meta(&self, envelope: MetaEnvelope) -> Serving {
        if envelope.input == meta_signal_flow::Input::ObserveConfiguration {
            return Serving::Observation(Observation::Configuration);
        }
        if matches!(
            &envelope.input,
            meta_signal_flow::Input::ConfigureSocketLink(_)
                | meta_signal_flow::Input::SocketLinkConfiguration
                | meta_signal_flow::Input::Register(_)
                | meta_signal_flow::Input::RegisterVisitor(_)
                | meta_signal_flow::Input::ExportDatabase(_)
                | meta_signal_flow::Input::AdmitCallerOnly(_)
                | meta_signal_flow::Input::RemoveCallerOnly(_)
                | meta_signal_flow::Input::Forget(_)
        ) {
            return self
                .nexus
                .dispatch_meta_serially(envelope.input, None)
                .reply(Completion::NoPostReplyWork);
        }
        let resolver = envelope.caller.resolver(self.nexus);
        let response = self
            .nexus
            .dispatch_meta_serially(envelope.input, Some(resolver));
        let bound = match &response {
            meta_signal_flow::Output::BoundExisting(bound) => match &bound.flow_binding_result {
                meta_signal_flow::FlowBindingResult::Bound(binding) => {
                    Some(binding.flow_id.clone())
                }
                _ => None,
            },
            _ => None,
        };
        response.reply(Completion::OnSuccessfulWrite(
            PostReplyOperation::SettleThenBoundExisting(bound),
        ))
    }
}

impl YieldsFlowReply for Output {
    fn reply(self, completion: Completion) -> Serving {
        Serving::Reply(Box::new(Reply {
            output: ReplyOutput::Ordinary(Box::new(self)),
            completion,
        }))
    }
}

impl YieldsFlowReply for meta_signal_flow::Output {
    fn reply(self, completion: Completion) -> Serving {
        Serving::Reply(Box::new(Reply {
            output: ReplyOutput::Meta(Box::new(self)),
            completion,
        }))
    }
}

impl CompletesReply for Completion {
    fn complete(
        self,
        written: Result<(), String>,
        perform: impl FnOnce(PostReplyOperation),
    ) -> Result<(), String> {
        match self {
            Self::OnSuccessfulWrite(operation) if written.is_ok() => perform(operation),
            Self::AfterAnyWrite(operation) => perform(operation),
            Self::OnSuccessfulWrite(_) | Self::NoPostReplyWork => {}
        }
        written
    }
}

impl PerformsPostReply for PostReplyOperation {
    fn perform(self, nexus: &RunningNexus) {
        match self {
            Self::SettleStops => nexus.settle_stops_at_confirmation(),
            Self::AttributedReport {
                flow_id,
                event,
                attribution,
            } => {
                if let crate::reporting::ReportAttribution::Attributed(seat) = attribution {
                    nexus.after_attributed_report(&flow_id, &event, seat.as_ref());
                } else {
                    eprintln!(
                        "flow-nexus: a report for flow {flow_id} is not its bound seat's; it acts on nothing",
                        flow_id = flow_id.0
                    );
                }
            }
            Self::SendsAdmitted(sends) => nexus.complete_sends(sends),
            Self::DrainAwake(address) => nexus.drain_awake(&address),
            Self::SettleThenBoundExisting(bound) => {
                nexus.settle_stops_at_confirmation();
                if let Some(flow_id) = bound
                    && let Ok(Some(metaflow)) =
                        crate::store::metaflow::SleepsMetaflows::metaflow_awake_as(
                            &*nexus.store,
                            &flow_id.0,
                        )
                {
                    nexus.drain_awake(&metaflow.address);
                }
            }
        }
    }
}

impl ServesAdaptedConnection for Connection {
    fn serve_adapted(self, nexus: &RunningNexus, serving: Serving) -> Result<(), String> {
        match serving {
            Serving::Reply(mut reply) => {
                use crate::message_projection::ProjectsFacultyReply;
                use crate::tagged_entrance::SelectsFacultyDisplay;
                if self.entrance.reads_faculties()
                    && let ReplyOutput::Ordinary(output) = &mut reply.output
                    && let Some(named) = output.faculty_reply(&nexus.store)
                {
                    **output = named;
                }
                self.write_reply(*reply, |operation| operation.perform(nexus))
            }
            Serving::Observation(observation) => self.serve_observation(nexus, observation),
        }
    }

    fn serve_observation(
        mut self,
        nexus: &RunningNexus,
        observation: Observation,
    ) -> Result<(), String> {
        match observation {
            Observation::Ordinary(ObserveSelection::Launch(id)) => {
                use crate::observation_lifetime::ServesCancellableObservation;
                let entrance = self.entrance;
                self.serve_cancellable_observation(nexus, &mut |cancellation, peer| {
                    nexus.observe_launch(&id.0, cancellation, &mut |response| {
                        entrance.ordinary_reply(peer, response)
                    })
                })
            }
            Observation::Ordinary(ObserveSelection::Agent(id)) => {
                use crate::observation_lifetime::ServesCancellableObservation;
                let entrance = self.entrance;
                self.serve_cancellable_observation(nexus, &mut |cancellation, peer| {
                    nexus.observe_agent(&id.0, cancellation, &mut |response| {
                        entrance.ordinary_reply(peer, response)
                    })
                })
            }
            Observation::Ordinary(ObserveSelection::Undecodable) => self.serve_undecodable(nexus),
            Observation::Ordinary(ObserveSelection::TurnEnds) => self.serve_turn_ends(nexus),
            Observation::Ordinary(ObserveSelection::Metaflows) => self.serve_metaflows(nexus),
            Observation::Ordinary(ObserveSelection::Retirement(address)) => {
                use crate::store::handover::HoldsHandovers;
                let subscription = match nexus.store.observe_handover_retirement(&address) {
                    Ok(subscription) => subscription,
                    Err(error) => {
                        return self.entrance.ordinary_reply(
                            &mut self.peer,
                            &Output::RetirementObservationFailed(
                                signal_flow::RetirementObservationFailure::MissingEvidence(
                                    error.to_string(),
                                ),
                            ),
                        );
                    }
                };
                self.serve_retirement(nexus, subscription)
            }
            Observation::Sends { selection, cursor } => self.serve_sends(nexus, &selection, cursor),
            Observation::Configuration => self.serve_configuration(nexus),
        }
    }
}

/// The serving entry point receives decoded values and owns all reply I/O.
pub(super) trait AdaptsDecodedConnection {
    fn serve_caller_only(
        self,
        nexus: &RunningNexus,
        arrival: crate::retained_ordinary::Arrival,
        caller: &meta_signal_flow::CallerOnlyIdentity,
    ) -> Result<(), String>;
    fn serve_decoded_ordinary(
        self,
        nexus: &RunningNexus,
        input: Input,
        bound: Option<BoundCaller>,
    ) -> Result<(), String>;
    fn serve_decoded_meta(
        self,
        nexus: &RunningNexus,
        input: meta_signal_flow::Input,
        bound: Option<BoundCaller>,
    ) -> Result<(), String>;
    /// An input in a retained form: the current Input it projects to, or a
    /// Send or SendSeveral written under priorities, in a form older than
    /// the message that names none, each request admitted at the priority
    /// it wrote, or an Answer, answered with the kept message in the form
    /// written before.
    fn serve_arrival(
        self,
        nexus: &RunningNexus,
        arrival: crate::retained_ordinary::Arrival,
        bound: Option<BoundCaller>,
    ) -> Result<(), String>;
}

trait LimitsVisitorToTaggedSend {
    fn visitor_send_refusal(
        &self,
        nexus: &RunningNexus,
        caller: Option<&BoundCaller>,
        sends: bool,
    ) -> Option<Output>;
}

impl LimitsVisitorToTaggedSend for Connection {
    fn visitor_send_refusal(
        &self,
        nexus: &RunningNexus,
        caller: Option<&BoundCaller>,
        sends: bool,
    ) -> Option<Output> {
        if sends {
            return None;
        }
        use crate::store::registration::RecordsRegistration;
        let caller = caller?;
        match nexus.store.visitor_registration(&caller.origin.flow_id.0) {
            Ok(Some(_)) => Some(Output::Refused(signal_flow::Refusal::Unresolved)),
            Ok(None) => None,
            Err(error) => Some(Output::Refused(signal_flow::Refusal::Store(
                error.to_string(),
            ))),
        }
    }
}

impl AdaptsDecodedConnection for Connection {
    fn serve_caller_only(
        self,
        nexus: &RunningNexus,
        arrival: crate::retained_ordinary::Arrival,
        caller: &meta_signal_flow::CallerOnlyIdentity,
    ) -> Result<(), String> {
        use crate::message_projection::ProjectsReading;
        use crate::queue_operations::OperatesOnRequestsAndQueues;
        use crate::retained_ordinary::Arrival;
        let sender = MessageCaller::CallerOnly(caller, self.process.as_ref());
        let serving = match arrival {
            Arrival::AsWritten(send) => nexus.admit_send_from(send, sender).admitted_reply(),
            Arrival::AsWrittenSeveral(sends) => nexus
                .admit_several_as_written(sends, sender)
                .admitted_reply(),
            Arrival::AnswerAsWritten(request_id) => {
                match nexus.kept_answer_for(&request_id, Some(caller)) {
                    Ok(input) => Serving::Reply(Box::new(Reply {
                        output: ReplyOutput::AnsweredAsWritten(input),
                        completion: Completion::NoPostReplyWork,
                    })),
                    Err(output) => output.reply(Completion::NoPostReplyWork),
                }
            }
            Arrival::Current(input) => match *input {
                Input::Send(written) => {
                    match written.admitted(&SendWay::Send, nexus.store.as_ref()) {
                        Ok(send) => nexus.admit_send_from(send, sender).admitted_reply(),
                        Err(unadmitted) => unadmitted.output().reply(Completion::NoPostReplyWork),
                    }
                }
                Input::SendSeveral(written) => match nexus.admit_several(written, sender) {
                    Ok(batch) => batch.admitted_reply(),
                    Err(refused) => refused.reply(Completion::NoPostReplyWork),
                },
                Input::Interrupt(written) => {
                    match written.admitted(&SendWay::Interrupt, nexus.store.as_ref()) {
                        Ok(send) => nexus.admit_send_from(send, sender).admitted_reply(),
                        Err(unadmitted) => unadmitted.output().reply(Completion::NoPostReplyWork),
                    }
                }
                Input::Answer(request_id) => {
                    match nexus.kept_answer_for(&request_id, Some(caller)) {
                        Ok(input) => Output::Answered(input.reading(nexus.store.as_ref()))
                            .reply(Completion::NoPostReplyWork),
                        Err(output) => output.reply(Completion::NoPostReplyWork),
                    }
                }
                // Only observations that do not confer any ownership. Do not
                // send through the generic dispatcher with this caller as Origin.
                query @ (Input::Current(_)
                | Input::Metaflows
                | Input::MetaflowsWithIds
                | Input::Hot
                | Input::Queues
                | Input::ResolveRecipient(_)
                | Input::LaunchStatus(_)) => {
                    let _turn = nexus
                        .dispatch_gate
                        .lock()
                        .unwrap_or_else(|e| e.into_inner());
                    nexus
                        .dispatch_from(query, Origin::Unbound)
                        .reply(Completion::NoPostReplyWork)
                }
                _ => Output::Refused(signal_flow::Refusal::Unresolved)
                    .reply(Completion::NoPostReplyWork),
            },
        };
        self.serve_adapted(nexus, serving)
    }
    fn serve_decoded_ordinary(
        self,
        nexus: &RunningNexus,
        input: Input,
        bound: Option<BoundCaller>,
    ) -> Result<(), String> {
        if let Some(refusal) = self.visitor_send_refusal(
            nexus,
            bound.as_ref(),
            matches!(&input, Input::Send(_) | Input::SendSeveral(_)),
        ) {
            return self.serve_adapted(nexus, refusal.reply(Completion::NoPostReplyWork));
        }
        let caller = ConnectionCaller {
            process: self.process.clone(),
            peer: self.peer.peer_process(),
            bound,
        };
        let serving = FlowConnectionAdapter { nexus }.ordinary(OrdinaryEnvelope { input, caller });
        self.serve_adapted(nexus, serving)
    }

    fn serve_decoded_meta(
        self,
        nexus: &RunningNexus,
        input: meta_signal_flow::Input,
        bound: Option<BoundCaller>,
    ) -> Result<(), String> {
        let caller = ConnectionCaller {
            process: self.process.clone(),
            peer: self.peer.peer_process(),
            bound,
        };
        let serving = FlowConnectionAdapter { nexus }.meta(MetaEnvelope { input, caller });
        self.serve_adapted(nexus, serving)
    }

    fn serve_arrival(
        self,
        nexus: &RunningNexus,
        arrival: crate::retained_ordinary::Arrival,
        bound: Option<BoundCaller>,
    ) -> Result<(), String> {
        use crate::retained_ordinary::Arrival;
        if let Some(refusal) = self.visitor_send_refusal(
            nexus,
            bound.as_ref(),
            match &arrival {
                Arrival::AsWritten(_) | Arrival::AsWrittenSeveral(_) => true,
                Arrival::Current(input) => {
                    matches!(**input, Input::Send(_) | Input::SendSeveral(_))
                }
                Arrival::AnswerAsWritten(_) => false,
            },
        ) {
            return self.serve_adapted(nexus, refusal.reply(Completion::NoPostReplyWork));
        }
        let caller = ConnectionCaller {
            process: self.process.clone(),
            peer: self.peer.peer_process(),
            bound,
        };
        let serving = match arrival {
            Arrival::Current(input) => FlowConnectionAdapter { nexus }.ordinary(OrdinaryEnvelope {
                input: *input,
                caller,
            }),
            Arrival::AsWritten(send) => nexus
                .admit_send_from(send, caller.message())
                .admitted_reply(),
            Arrival::AsWrittenSeveral(sends) => nexus
                .admit_several_as_written(sends, caller.message())
                .admitted_reply(),
            Arrival::AnswerAsWritten(request_id) => {
                use crate::queue_operations::OperatesOnRequestsAndQueues;
                match nexus.kept_answer_input(&request_id) {
                    Ok(input) => Serving::Reply(Box::new(Reply {
                        output: ReplyOutput::AnsweredAsWritten(input),
                        completion: Completion::NoPostReplyWork,
                    })),
                    Err(output) => output.reply(Completion::NoPostReplyWork),
                }
            }
        };
        self.serve_adapted(nexus, serving)
    }
}

impl WritesAdaptedReply for Connection {
    fn write_reply(
        self,
        reply: Reply,
        perform: impl FnOnce(PostReplyOperation),
    ) -> Result<(), String> {
        let mut connection = self;
        let written = match reply.output {
            ReplyOutput::Ordinary(output) => connection
                .entrance
                .ordinary_reply(&mut connection.peer, &output),
            ReplyOutput::Meta(output) => connection
                .entrance
                .meta_reply(&mut connection.peer, &output),
            ReplyOutput::AnsweredAsWritten(input) => connection
                .entrance
                .answered_reply(&mut connection.peer, &input),
            ReplyOutput::Unwritten(error) => Err(error),
        };
        drop(connection);
        reply.completion.complete(written, perform)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn successful_write_policy_skips_work_and_preserves_failure() {
        let called = Cell::new(false);
        let error = "original write failure".to_owned();
        let result = Completion::OnSuccessfulWrite(PostReplyOperation::SettleStops)
            .complete(Err(error.clone()), |_| called.set(true));
        assert_eq!(result, Err(error));
        assert!(!called.get());
    }

    #[test]
    fn always_policy_runs_work_and_preserves_failure() {
        let called = Cell::new(false);
        let error = "original write failure".to_owned();
        let result = Completion::AfterAnyWrite(PostReplyOperation::SettleStops)
            .complete(Err(error.clone()), |_| called.set(true));
        assert_eq!(result, Err(error));
        assert!(called.get());
    }

    #[test]
    fn both_work_policies_run_once_after_success() {
        for completion in [
            Completion::OnSuccessfulWrite(PostReplyOperation::SettleStops),
            Completion::AfterAnyWrite(PostReplyOperation::SettleStops),
        ] {
            let count = Cell::new(0);
            assert_eq!(
                completion.complete(Ok(()), |_| count.set(count.get() + 1)),
                Ok(())
            );
            assert_eq!(count.get(), 1);
        }
    }

    #[test]
    fn direct_write_has_no_tail_on_either_outcome() {
        for written in [Ok(()), Err("write failed".to_owned())] {
            let expected = written.clone();
            assert_eq!(
                Completion::NoPostReplyWork.complete(written, |_| panic!("unexpected tail")),
                expected
            );
        }
    }

    #[test]
    fn serving_writes_real_reply_and_closes_before_operation() {
        let (peer, mut reader) = UnixStream::pair().unwrap();
        reader
            .set_read_timeout(Some(Duration::from_secs(1)))
            .unwrap();
        let connection = Connection {
            peer,
            process: None,
            entrance: SignalEntrance::Direct,
        };
        let result = connection.write_reply(
            Reply {
                output: ReplyOutput::Ordinary(Box::new(Output::Reported)),
                completion: Completion::OnSuccessfulWrite(PostReplyOperation::SettleStops),
            },
            |_| {
                use crate::CarriesSignalFrames;
                assert_eq!(reader.read_response().unwrap(), Output::Reported);
                let mut byte = [0];
                assert_eq!(reader.read(&mut byte).unwrap(), 0);
            },
        );
        assert_eq!(result, Ok(()));
    }

    #[test]
    fn serving_failed_write_runs_always_operation_after_close() {
        let (peer, reader) = UnixStream::pair().unwrap();
        drop(reader);
        let called = Cell::new(false);
        let connection = Connection {
            peer,
            process: None,
            entrance: SignalEntrance::Direct,
        };
        let result = connection.write_reply(
            Reply {
                output: ReplyOutput::Ordinary(Box::new(Output::Reported)),
                completion: Completion::AfterAnyWrite(PostReplyOperation::SettleStops),
            },
            |_| {
                called.set(true);
            },
        );
        assert!(result.is_err());
        assert!(called.get());
    }
}
