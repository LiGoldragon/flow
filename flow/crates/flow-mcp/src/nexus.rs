//! The Flow Nexus, as this server reaches it: a request is read from its
//! datom text, wrapped in a FromFlowId with the caller's FlowId, and sent to
//! the paired entrance of its Signal (flow-mcp-signal). The Nexus answers the
//! Signal's Output, or UnknownFlow for a FlowId it has not bound.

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

/// A Signal this server carries: the regular one or the meta one.
pub trait Contract {
    type Input;
    /// The Input's name, for a refusal.
    const NAME: &'static str;
    /// An input answered by a stream, which one tool call cannot return.
    fn streams(input: &Self::Input) -> bool;
    /// A request's text read as the Input.
    fn read(text: String) -> Result<Self::Input, String>;
    /// One exchange at the paired entrance, on a connected socket.
    fn exchange(peer: &mut UnixStream, flow_id: FlowId, input: Self::Input) -> Reply;
}

pub struct Ordinary;
pub struct Meta;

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

    fn read(text: String) -> Result<Self::Input, String> {
        Potential::<Self::Input>::from(text)
            .actualize(&mut reading_budget())
            .map_err(|error| format!("{error:?}"))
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
    const NAME: &'static str = "Flow meta Input";

    fn streams(input: &Self::Input) -> bool {
        *input == meta_signal_flow::Input::ObserveConfiguration
    }

    fn read(text: String) -> Result<Self::Input, String> {
        Potential::<Self::Input>::from(text)
            .actualize(&mut reading_budget())
            .map_err(|error| format!("{error:?}"))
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

/// The way a request reaches the Nexus and its reply comes back.
pub trait Ingress<C: Contract> {
    fn carry(&self, flow_id: FlowId, input: C::Input) -> Reply;
}

/// The Nexus socket a Signal's paired entrance is served on.
pub enum Socket {
    Fixed(PathBuf),
    FlowLinks(PathBuf),
}

impl<C: Contract> Ingress<C> for Socket {
    fn carry(&self, flow_id: FlowId, input: C::Input) -> Reply {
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
        C::exchange(&mut peer, flow_id, input)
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
        if C::streams(&input) {
            return Reply::Unsent("a stream is not served by this tool; nothing was sent".into());
        }
        self.ingress.carry(flow_id, input)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct Recording(RefCell<Vec<(FlowId, signal_flow::Input)>>);

    impl Ingress<Ordinary> for Recording {
        fn carry(&self, flow_id: FlowId, input: signal_flow::Input) -> Reply {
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
            "Send.{ { Direction System } Notice.«The fix is landed.» }".into(),
        );
        assert_eq!(reply, Reply::Answered("Sent.k7ph".into()));
        let carried = ingress.0.into_inner();
        assert_eq!(carried.len(), 1);
        assert_eq!(carried[0].0, FlowId("33b43c".into()));
        assert!(matches!(carried[0].1, signal_flow::Input::Send(_)));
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
    fn a_text_the_current_form_does_not_read_is_refused_with_its_error() {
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
        // A meta request of Flow 0.95 is refused as unreadable text.
        let old_meta = "Configure.Amend.{ Code.FlowZero Add.LeaveOut.GitInstructions }";
        let current = Potential::<meta_signal_flow::Input>::from(old_meta.to_owned())
            .actualize(&mut reading_budget())
            .expect_err("the current form does not read it");
        assert_eq!(Meta::read(old_meta.into()), Err(format!("{current:?}")));
        assert!(Meta::read("ObserveConfiguration".into()).is_ok());
        assert!(Meta::read("Nonsense".into()).is_err());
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
