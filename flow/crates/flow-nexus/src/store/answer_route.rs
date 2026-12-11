//! Answers routed by the Nexus. A Result or a Done goes to the sender of the
//! request it names, whatever Faculty its Send writes, by the binding of the
//! id it names to the request's delivery and by nothing else: Flow keeps no
//! request open. A request whose sender is no Faculty (Unbound, Flow,
//! Unknown), or a caller that holds no seat here, is reached by no answer.

use super::caller_only::RecognizesCallerOnly;
use super::logical_delivery::{MintsRequestIds, NamesDelivery};
use super::queue_delivery::AccountsQueueDelivery;
use super::{FlowStore, StoreError};
use signal_flow::{Faculty, Message, Request, SendableMessage, SentBy};

/// Where an answer goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum AnswerRoute {
    /// The message answers no request.
    Unanswering,
    /// The sender of the request it answers.
    To(Faculty),
    /// The request's sender is no Faculty, or a caller that holds no seat
    /// here: no answer reaches it.
    Unreachable,
}

pub(crate) trait RoutesAnswers {
    /// Where `message` goes when it answers a request: the sender of that
    /// request, as the request's retained row names it.
    fn answer_route(&self, message: &Message) -> Result<AnswerRoute, StoreError>;
    /// Whether `message` answers a request a caller that holds no seat here
    /// sent.
    fn answers_pull_only(&self, message: &SendableMessage) -> Result<bool, StoreError>;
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
            return Ok(AnswerRoute::Unreachable);
        }
        let sender = self
            .retained_logical_requests()?
            .into_iter()
            .find(|retained| binding.delivered() == Some(&retained.entry.delivery_id))
            .map(|retained| retained.entry.sent_by);
        Ok(match sender {
            Some(SentBy::Sender(faculty)) => AnswerRoute::To(faculty),
            Some(SentBy::Unbound | SentBy::Flow | SentBy::Unknown) => AnswerRoute::Unreachable,
            None => AnswerRoute::Unanswering,
        })
    }
}
