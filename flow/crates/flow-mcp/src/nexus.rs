//! The Flow Nexus, as this server reaches it: a request is read from its
//! datom text, wrapped in a FromFlowId with the caller's FlowId, and sent to
//! the paired entrance of its Signal (flow-mcp-signal). The Nexus answers the
//! Signal's Output, or UnknownFlow for a FlowId it has not bound.
//!
//! A thread may still write a request in the form of Flow 0.95, a faculty
//! named as a Role carrying its Domain, `Design.System`. The current form is
//! read first; if it fails, the 0.95 form is read as ordinary 0.88 or meta
//! 0.138 by that contract's own codec, and exchanged at the retained entrance
//! of Flow 0.95's flow-mcp (flow-mcp-signal's `retained_0_95`), where the
//! Nexus journals the name as amiss. Its answer is printed in the current form
//! where it crosses to the current Output by its archive, and in the old
//! contract's own datom where it holds a name and does not.

use crate::identity::FlowId;
use datom_codec::{Actualizing, Budget, Datomizable, Potential};
use protos::{Compactable, Protosizable, ReaderBudget};
use signal::{Contracted, HandshakeReceipt};
use std::{
    io::{Read, Write},
    os::unix::net::UnixStream,
    path::PathBuf,
    time::Duration,
};

const FRAME_CAPACITY: usize = 1024 * 1024;

/// What one call to the Nexus came to.
#[derive(Debug, PartialEq, Eq)]
pub enum Reply {
    /// The Nexus answered; its answer as datom text.
    Answered(String),
    /// Refused before anything of the request reached the Nexus.
    Unsent(String),
    /// Failed after the request may have been written: its effect is
    /// unknown, and it is not to be retried blindly.
    Uncertain(String),
}

/// A request as it was read: in the current form, or in the form of Flow 0.95.
#[derive(Debug, PartialEq)]
pub enum Written<Now, Before> {
    Now(Now),
    Before(Before),
}

/// A Signal this server carries: the regular one or the meta one.
pub trait Contract {
    type Input;
    /// The Input of Flow 0.95's contract, which a thread may still write.
    type Before;
    /// The Input's name, for a refusal.
    const NAME: &'static str;
    /// An input answered by a stream, which one tool call cannot return.
    fn streams(input: &Self::Input) -> bool;
    /// The same, of the Input of Flow 0.95.
    fn streams_before(input: &Self::Before) -> bool;
    /// The current form first; if it fails, the form of Flow 0.95; if both
    /// fail, the current form's error.
    fn read(text: String) -> Result<Written<Self::Input, Self::Before>, String>;
    /// One exchange at the paired entrance, on a connected socket.
    fn exchange(peer: &mut UnixStream, flow_id: FlowId, input: Self::Input) -> Reply;
    /// One exchange at the retained entrance of Flow 0.95's flow-mcp.
    fn exchange_before(peer: &mut UnixStream, flow_id: FlowId, input: Self::Before) -> Reply;
}

pub struct Ordinary;
pub struct Meta;

/// A value of an old contract read as the current one's by its archive: the
/// layouts are equal except where a faculty's name is held, and there the
/// archive does not read as the current type.
pub trait CrossesToCurrent<Now> {
    fn cross(&self) -> Result<Now, String>;
}

impl<Old, Now> CrossesToCurrent<Now> for Old
where
    Old: for<'a> rkyv::Serialize<
            rkyv::api::high::HighSerializer<
                rkyv::util::AlignedVec,
                rkyv::ser::allocator::ArenaHandle<'a>,
                rkyv::rancor::Error,
            >,
        >,
    Now: rkyv::Archive,
    Now::Archived: for<'a> rkyv::bytecheck::CheckBytes<rkyv::api::high::HighValidator<'a, rkyv::rancor::Error>>
        + rkyv::Deserialize<Now, rkyv::api::high::HighDeserializer<rkyv::rancor::Error>>,
{
    fn cross(&self) -> Result<Now, String> {
        let bytes =
            rkyv::to_bytes::<rkyv::rancor::Error>(self).map_err(|error| error.to_string())?;
        rkyv::from_bytes::<Now, rkyv::rancor::Error>(&bytes).map_err(|error| error.to_string())
    }
}

/// The print of an old contract's Output: in the current form where it
/// crosses, else in the old contract's own datom.
pub trait Textualizes<Now> {
    fn textualize(&self) -> String;
}

impl<Old, Now> Textualizes<Now> for Old
where
    Old: CrossesToCurrent<Now> + Datomizable,
    Now: Datomizable,
{
    fn textualize(&self) -> String {
        match self.cross() {
            Ok(current) => Datomizable::datomize(&current, vec![])
                .protosize()
                .compact(),
            Err(_) => Datomizable::datomize(self, vec![]).protosize().compact(),
        }
    }
}

fn reading_budget() -> Budget {
    Budget {
        remaining: 65_536,
        reader: ReaderBudget::try_from(65_536).expect("a constant reader budget"),
        depth: 0,
        maximum_depth: 1_024,
    }
}

/// A length-framed Unix socket peer: a 4-byte big-endian length, then the
/// rkyv bytes.
trait Frames {
    fn write_frame(&mut self, bytes: &[u8]) -> std::io::Result<()>;
    fn read_frame(&mut self) -> Result<Vec<u8>, String>;
}

impl Frames for UnixStream {
    fn write_frame(&mut self, bytes: &[u8]) -> std::io::Result<()> {
        self.write_all(&(bytes.len() as u32).to_be_bytes())?;
        self.write_all(bytes)
    }

    fn read_frame(&mut self) -> Result<Vec<u8>, String> {
        let mut length = [0; 4];
        self.read_exact(&mut length)
            .map_err(|error| error.to_string())?;
        let length = u32::from_be_bytes(length) as usize;
        if length > FRAME_CAPACITY {
            return Err("Signal frame exceeds 1 MiB".into());
        }
        let mut frame = vec![0; length];
        self.read_exact(&mut frame)
            .map_err(|error| error.to_string())?;
        Ok(frame)
    }
}

/// Greets the entrance with this contract's Handshake and requires Greeted
/// with its digest; nothing of the request is written before.
fn greet<Entrance: Contracted>(peer: &mut UnixStream) -> Result<(), String> {
    let greeting = rkyv::to_bytes::<rkyv::rancor::Error>(&Entrance::greeting())
        .map_err(|error| error.to_string())?;
    peer.write_frame(&greeting)
        .map_err(|error| error.to_string())?;
    let receipt = rkyv::from_bytes::<HandshakeReceipt, rkyv::rancor::Error>(&peer.read_frame()?)
        .map_err(|error| format!("greeting unreadable: {error}"))?;
    match receipt {
        HandshakeReceipt::Greeted(digest) if digest == Entrance::contract_digest() => Ok(()),
        receipt => Err(format!("greeting refused: {receipt:?}")),
    }
}

/// Sends one archived request and reads one archived answer.
fn send(
    peer: &mut UnixStream,
    request: Result<rkyv::util::AlignedVec, rkyv::rancor::Error>,
) -> Result<Vec<u8>, Reply> {
    let bytes = request.map_err(|error| Reply::Unsent(error.to_string()))?;
    peer.write_frame(&bytes).map_err(|error| {
        Reply::Uncertain(format!(
            "request write failed; its effect is unknown: {error}"
        ))
    })?;
    peer.read_frame().map_err(|error| {
        Reply::Uncertain(format!(
            "reply unread; the request's effect is unknown: {error}"
        ))
    })
}

fn unread(error: rkyv::rancor::Error) -> Reply {
    Reply::Uncertain(format!(
        "reply unreadable; the request's effect is unknown: {error}"
    ))
}

impl Contract for Ordinary {
    type Input = signal_flow::Input;
    type Before = signal_flow_088::Input;
    const NAME: &'static str = "Flow Input";

    fn streams(input: &Self::Input) -> bool {
        use signal_flow::Input;
        matches!(
            input,
            Input::Observe(_)
                | Input::ObserveSends(_)
                | Input::ObserveSender(_)
                | Input::ObserveDeliveries(_)
        )
    }

    fn streams_before(input: &Self::Before) -> bool {
        use signal_flow_088::Input;
        matches!(
            input,
            Input::Observe(_)
                | Input::ObserveSends(_)
                | Input::ObserveSender(_)
                | Input::ObserveDeliveries(_)
        )
    }

    fn read(text: String) -> Result<Written<Self::Input, Self::Before>, String> {
        read_either(text)
    }

    fn exchange_before(peer: &mut UnixStream, flow_id: FlowId, input: Self::Before) -> Reply {
        use flow_mcp_signal::retained_0_95::ordinary::{FromFlowId, Reply as Answer};
        retained_exchange(
            peer,
            FromFlowId {
                flow_id: flow_ethos::FlowId(flow_id.0),
                input,
            },
            |answer| match answer {
                Answer::Answered(output) => {
                    Ok(Textualizes::<signal_flow::Output>::textualize(&output))
                }
                Answer::UnknownFlow(flow_id) => {
                    Err(flow_mcp_signal::ordinary::Reply::UnknownFlow(flow_id)
                        .datomize(vec![])
                        .protosize()
                        .compact())
                }
            },
        )
    }

    fn exchange(peer: &mut UnixStream, flow_id: FlowId, input: Self::Input) -> Reply {
        use flow_mcp_signal::ordinary::{FromFlowId, Reply as Answer};
        if let Err(error) = greet::<FromFlowId>(peer) {
            return Reply::Unsent(error);
        }
        let request = FromFlowId {
            flow_id: flow_ethos::FlowId(flow_id.0),
            input,
        };
        let frame = match send(peer, rkyv::to_bytes::<rkyv::rancor::Error>(&request)) {
            Ok(frame) => frame,
            Err(reply) => return reply,
        };
        match rkyv::from_bytes::<Answer, rkyv::rancor::Error>(&frame) {
            Ok(Answer::Answered(output)) => {
                Reply::Answered(output.datomize(vec![]).protosize().compact())
            }
            Ok(unknown @ Answer::UnknownFlow(_)) => {
                Reply::Answered(unknown.datomize(vec![]).protosize().compact())
            }
            Err(error) => unread(error),
        }
    }
}

impl Contract for Meta {
    type Input = meta_signal_flow::Input;
    type Before = meta_signal_flow_138::Input;
    const NAME: &'static str = "Flow meta Input";

    fn streams(input: &Self::Input) -> bool {
        *input == meta_signal_flow::Input::ObserveConfiguration
    }

    fn streams_before(input: &Self::Before) -> bool {
        *input == meta_signal_flow_138::Input::ObserveConfiguration
    }

    fn read(text: String) -> Result<Written<Self::Input, Self::Before>, String> {
        read_either(text)
    }

    fn exchange_before(peer: &mut UnixStream, flow_id: FlowId, input: Self::Before) -> Reply {
        use flow_mcp_signal::retained_0_95::meta::{FromFlowId, Reply as Answer};
        retained_exchange(
            peer,
            FromFlowId {
                flow_id: flow_ethos::FlowId(flow_id.0),
                input,
            },
            |answer| match answer {
                Answer::Answered(output) => {
                    Ok(Textualizes::<meta_signal_flow::Output>::textualize(&output))
                }
                Answer::UnknownFlow(flow_id) => {
                    Err(flow_mcp_signal::meta::Reply::UnknownFlow(flow_id)
                        .datomize(vec![])
                        .protosize()
                        .compact())
                }
            },
        )
    }

    fn exchange(peer: &mut UnixStream, flow_id: FlowId, input: Self::Input) -> Reply {
        use flow_mcp_signal::meta::{FromFlowId, Reply as Answer};
        if let Err(error) = greet::<FromFlowId>(peer) {
            return Reply::Unsent(error);
        }
        let request = FromFlowId {
            flow_id: flow_ethos::FlowId(flow_id.0),
            input,
        };
        let frame = match send(peer, rkyv::to_bytes::<rkyv::rancor::Error>(&request)) {
            Ok(frame) => frame,
            Err(reply) => return reply,
        };
        match rkyv::from_bytes::<Answer, rkyv::rancor::Error>(&frame) {
            Ok(Answer::Answered(output)) => {
                Reply::Answered(output.datomize(vec![]).protosize().compact())
            }
            Ok(unknown @ Answer::UnknownFlow(_)) => {
                Reply::Answered(unknown.datomize(vec![]).protosize().compact())
            }
            Err(error) => unread(error),
        }
    }
}

/// A request's text read in the current form, or else in the form of Flow
/// 0.95; both failing, the current form's error.
fn read_either<Now, Before>(text: String) -> Result<Written<Now, Before>, String>
where
    Now: datom_codec::Composing,
    Before: datom_codec::Composing,
{
    match Potential::<Now>::from(text.clone()).actualize(&mut reading_budget()) {
        Ok(input) => Ok(Written::Now(input)),
        Err(current) => Potential::<Before>::from(text)
            .actualize(&mut reading_budget())
            .map(Written::Before)
            .map_err(|_| format!("{current:?}")),
    }
}

/// Greets the retained entrance, sends the tagged request and reads its
/// answer. `printed` is the text of the answer, or of the one the Nexus
/// answers for a FlowId it has not bound.
fn retained_exchange<Request, Answer>(
    peer: &mut UnixStream,
    request: Request,
    printed: impl FnOnce(Answer) -> Result<String, String>,
) -> Reply
where
    Request: Contracted
        + for<'a> rkyv::Serialize<
            rkyv::api::high::HighSerializer<
                rkyv::util::AlignedVec,
                rkyv::ser::allocator::ArenaHandle<'a>,
                rkyv::rancor::Error,
            >,
        >,
    Answer: rkyv::Archive,
    Answer::Archived: for<'a> rkyv::bytecheck::CheckBytes<rkyv::api::high::HighValidator<'a, rkyv::rancor::Error>>
        + rkyv::Deserialize<Answer, rkyv::api::high::HighDeserializer<rkyv::rancor::Error>>,
{
    if let Err(error) = greet::<Request>(peer) {
        return Reply::Unsent(error);
    }
    let frame = match send(peer, rkyv::to_bytes::<rkyv::rancor::Error>(&request)) {
        Ok(frame) => frame,
        Err(reply) => return reply,
    };
    match rkyv::from_bytes::<Answer, rkyv::rancor::Error>(&frame) {
        Ok(answer) => Reply::Answered(printed(answer).unwrap_or_else(|text| text)),
        Err(error) => unread(error),
    }
}

/// The way a request reaches the Nexus and its reply comes back.
pub trait Ingress<C: Contract> {
    fn carry(&self, flow_id: FlowId, input: Written<C::Input, C::Before>) -> Reply;
}

/// The Nexus socket a Signal's paired entrance is served on.
pub enum Socket {
    Fixed(PathBuf),
    FlowLinks(PathBuf),
}

impl<C: Contract> Ingress<C> for Socket {
    fn carry(&self, flow_id: FlowId, input: Written<C::Input, C::Before>) -> Reply {
        use flow_ethos::socket_link::NamesSocketLink;
        let path = match self {
            Self::Fixed(path) => path.clone(),
            Self::FlowLinks(directory) => {
                let Some(path) = flow_ethos::FlowId(flow_id.0.clone()).socket_link_in(directory)
                else {
                    return Reply::Unsent("invalid FlowId or socket link directory".into());
                };
                path
            }
        };
        let mut peer = match UnixStream::connect(&path) {
            Ok(peer) => peer,
            Err(error) => {
                return Reply::Unsent(format!(
                    "Flow Nexus unreachable at {}: {error}",
                    path.display()
                ));
            }
        };
        let limits = peer
            .set_read_timeout(Some(Duration::from_secs(60)))
            .and_then(|()| peer.set_write_timeout(Some(Duration::from_secs(10))));
        if let Err(error) = limits {
            return Reply::Unsent(error.to_string());
        }
        match input {
            Written::Now(input) => C::exchange(&mut peer, flow_id, input),
            Written::Before(input) => C::exchange_before(&mut peer, flow_id, input),
        }
    }
}

/// One Nexus Signal, reached through one ingress.
pub struct Nexus<'a, C: Contract> {
    pub ingress: &'a dyn Ingress<C>,
}

/// A Nexus as the server calls it: a request's text, from one FlowId.
pub trait NexusCall {
    fn call(&self, flow_id: FlowId, request: String) -> Reply;
}

impl<C: Contract> NexusCall for Nexus<'_, C> {
    fn call(&self, flow_id: FlowId, request: String) -> Reply {
        let input = match C::read(request) {
            Ok(input) => input,
            Err(error) => return Reply::Unsent(format!("invalid {}: {error}", C::NAME)),
        };
        let streams = match &input {
            Written::Now(input) => C::streams(input),
            Written::Before(input) => C::streams_before(input),
        };
        if streams {
            return Reply::Unsent("a stream is not served by this tool; nothing was sent".into());
        }
        self.ingress.carry(flow_id, input)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct Recording(RefCell<Vec<(FlowId, Written<signal_flow::Input, signal_flow_088::Input>)>>);

    impl Ingress<Ordinary> for Recording {
        fn carry(
            &self,
            flow_id: FlowId,
            input: Written<signal_flow::Input, signal_flow_088::Input>,
        ) -> Reply {
            self.0.borrow_mut().push((flow_id, input));
            Reply::Answered("Sent.k7ph".into())
        }
    }

    #[test]
    fn a_request_is_carried_with_its_flow_id() {
        let ingress = Recording(RefCell::new(vec![]));
        let nexus = Nexus::<Ordinary> { ingress: &ingress };
        let reply = nexus.call(
            FlowId("33b43c".into()),
            "Send.{ { Psyche direction Opus } Notice.«The fix is landed.» }".into(),
        );
        assert_eq!(reply, Reply::Answered("Sent.k7ph".into()));
        let carried = ingress.0.into_inner();
        assert_eq!(carried.len(), 1);
        assert_eq!(carried[0].0, FlowId("33b43c".into()));
        assert!(matches!(
            carried[0].1,
            Written::Now(signal_flow::Input::Send(_))
        ));
    }

    #[test]
    fn an_unreadable_request_is_not_carried() {
        let ingress = Recording(RefCell::new(vec![]));
        let nexus = Nexus::<Ordinary> { ingress: &ingress };
        assert!(matches!(
            nexus.call(FlowId("33b43c".into()), "Send.{".into()),
            Reply::Unsent(_)
        ));
        assert!(ingress.0.into_inner().is_empty());
    }

    #[test]
    fn the_form_of_flow_0_95_is_read_as_the_frozen_input_and_carried_as_before() {
        let ingress = Recording(RefCell::new(vec![]));
        let nexus = Nexus::<Ordinary> { ingress: &ingress };
        let old_text = "Send.{ Design.System Notice.Landed }";
        let reply = nexus.call(FlowId("33b43c".into()), old_text.into());
        assert_eq!(reply, Reply::Answered("Sent.k7ph".into()));
        let carried = ingress.0.into_inner();
        assert_eq!(carried.len(), 1);
        let Written::Before(input) = &carried[0].1 else {
            panic!("the old form is read as ordinary 0.88");
        };
        assert!(matches!(
            input,
            signal_flow_088::Input::Send(signal_flow_088::TargetedRequest {
                target: signal_flow_088::Target::Named(_),
                ..
            })
        ));
        assert_eq!(input.datomize(vec![]).protosize().compact(), old_text);
        // The same call in the current form is carried the current way.
        let ingress = Recording(RefCell::new(vec![]));
        Nexus::<Ordinary> { ingress: &ingress }.call(
            FlowId("33b43c".into()),
            "Send.{ { Design System } Notice.«The fix is landed.» }".into(),
        );
        assert!(matches!(ingress.0.into_inner()[0].1, Written::Now(_)));
    }

    #[test]
    fn a_text_in_neither_form_reports_the_current_forms_error() {
        let text = "Send.{ Design.System Soft.Notice.«a» }";
        let current = Potential::<signal_flow::Input>::from(text.to_owned())
            .actualize(&mut reading_budget())
            .expect_err("the current form does not read it");
        let ingress = Recording(RefCell::new(vec![]));
        let nexus = Nexus::<Ordinary> { ingress: &ingress };
        assert_eq!(
            nexus.call(FlowId("33b43c".into()), text.into()),
            Reply::Unsent(format!("invalid Flow Input: {current:?}"))
        );
        assert!(ingress.0.into_inner().is_empty());
        // The meta form of Flow 0.95 is read as meta 0.138, and a stream of it
        // is not served either.
        assert!(matches!(
            Meta::read("Configure.Amend.{ Code.FlowZero Add.LeaveOut.GitInstructions }".into()),
            Ok(Written::Before(_))
        ));
        assert!(matches!(
            Meta::read("ObserveConfiguration".into()),
            Ok(Written::Now(_))
        ));
        assert!(Meta::read("Nonsense".into()).is_err());
    }

    #[test]
    fn a_name_free_old_output_prints_as_the_current_codec_prints_it() {
        let old = signal_flow_088::Output::SendAccepted(signal_flow_088::VisibleSendAcceptance {
            request_id: signal_flow_088::RequestId("k7ph".into()),
            delivery_id: signal_flow_088::DeliveryId(9584),
            visible_delivery_state: signal_flow_088::VisibleDeliveryState::Queued,
        });
        let current = signal_flow::Output::SendAccepted(signal_flow::VisibleSendAcceptance {
            request_id: flow_ethos::RequestId("k7ph".into()),
            delivery_id: flow_ethos::DeliveryId(9584),
            visible_delivery_state: signal_flow::VisibleDeliveryState::Queued,
        });
        assert_eq!(
            Textualizes::<signal_flow::Output>::textualize(&old),
            current.datomize(vec![]).protosize().compact()
        );
        assert_eq!(
            Textualizes::<meta_signal_flow::Output>::textualize(
                &meta_signal_flow_138::Output::Held
            ),
            meta_signal_flow::Output::Held
                .datomize(vec![])
                .protosize()
                .compact()
        );
    }

    /// One exchange against a fixture Nexus that greets as `Request` and
    /// answers with `answer`: the request it read, and the reply.
    fn exchange_at_retained<Request, Answer>(
        exchange: impl FnOnce(&mut UnixStream) -> Reply,
        answer: Answer,
    ) -> (Request, Reply)
    where
        Request: Contracted + rkyv::Archive + Send + 'static,
        Request::Archived: for<'a> rkyv::bytecheck::CheckBytes<
                rkyv::api::high::HighValidator<'a, rkyv::rancor::Error>,
            > + rkyv::Deserialize<Request, rkyv::api::high::HighDeserializer<rkyv::rancor::Error>>,
        Answer: for<'a> rkyv::Serialize<
                rkyv::api::high::HighSerializer<
                    rkyv::util::AlignedVec,
                    rkyv::ser::allocator::ArenaHandle<'a>,
                    rkyv::rancor::Error,
                >,
            > + Send
            + 'static,
    {
        let (server, mut client) = UnixStream::pair().unwrap();
        let served = std::thread::spawn(move || {
            let mut peer = server;
            let greeting = rkyv::from_bytes::<signal::Handshake, rkyv::rancor::Error>(
                &peer.read_frame().unwrap(),
            )
            .unwrap();
            let receipt = Request::receipt(&greeting);
            peer.write_frame(&rkyv::to_bytes::<rkyv::rancor::Error>(&receipt).unwrap())
                .unwrap();
            let request =
                rkyv::from_bytes::<Request, rkyv::rancor::Error>(&peer.read_frame().unwrap())
                    .unwrap();
            peer.write_frame(&rkyv::to_bytes::<rkyv::rancor::Error>(&answer).unwrap())
                .unwrap();
            request
        });
        let reply = exchange(&mut client);
        (served.join().unwrap(), reply)
    }

    #[test]
    fn a_request_of_flow_0_95_greets_and_is_framed_as_flow_0_95s_flow_mcp() {
        use flow_mcp_signal::retained_0_95::{meta, ordinary};
        let accepted =
            signal_flow_088::Output::SendAccepted(signal_flow_088::VisibleSendAcceptance {
                request_id: signal_flow_088::RequestId("k7ph".into()),
                delivery_id: signal_flow_088::DeliveryId(9584),
                visible_delivery_state: signal_flow_088::VisibleDeliveryState::Queued,
            });
        let (request, reply) = exchange_at_retained::<ordinary::FromFlowId, _>(
            |peer| {
                Ordinary::exchange_before(
                    peer,
                    FlowId("33b43c".into()),
                    signal_flow_088::Input::Metaflows,
                )
            },
            ordinary::Reply::Answered(accepted),
        );
        assert_eq!(request.flow_id, flow_ethos::FlowId("33b43c".into()));
        assert_eq!(request.input, signal_flow_088::Input::Metaflows);
        assert_eq!(
            reply,
            Reply::Answered(
                signal_flow::Output::SendAccepted(signal_flow::VisibleSendAcceptance {
                    request_id: flow_ethos::RequestId("k7ph".into()),
                    delivery_id: flow_ethos::DeliveryId(9584),
                    visible_delivery_state: signal_flow::VisibleDeliveryState::Queued,
                })
                .datomize(vec![])
                .protosize()
                .compact()
            )
        );
        // A FlowId the Nexus has not bound is answered as the current form
        // answers it.
        let (_, reply) = exchange_at_retained::<ordinary::FromFlowId, _>(
            |peer| {
                Ordinary::exchange_before(
                    peer,
                    FlowId("33b43c".into()),
                    signal_flow_088::Input::Metaflows,
                )
            },
            ordinary::Reply::UnknownFlow(flow_ethos::FlowId("33b43c".into())),
        );
        assert_eq!(
            reply,
            Reply::Answered(
                flow_mcp_signal::ordinary::Reply::UnknownFlow(flow_ethos::FlowId("33b43c".into()))
                    .datomize(vec![])
                    .protosize()
                    .compact()
            )
        );
        let (request, reply) = exchange_at_retained::<meta::FromFlowId, _>(
            |peer| {
                Meta::exchange_before(
                    peer,
                    FlowId("33b43c".into()),
                    meta_signal_flow_138::Input::Hold,
                )
            },
            meta::Reply::Answered(meta_signal_flow_138::Output::Held),
        );
        assert_eq!(request.input, meta_signal_flow_138::Input::Hold);
        assert_eq!(
            reply,
            Reply::Answered(
                meta_signal_flow::Output::Held
                    .datomize(vec![])
                    .protosize()
                    .compact()
            )
        );
    }

    #[test]
    fn an_absent_nexus_is_unsent() {
        let socket = Socket::Fixed(PathBuf::from("/nonexistent/flow-mcp/flow.sock"));
        let nexus = Nexus::<Meta> { ingress: &socket };
        assert!(matches!(
            nexus.call(FlowId("33b43c".into()), "Configuration".into()),
            Reply::Unsent(_)
        ));
    }
}
