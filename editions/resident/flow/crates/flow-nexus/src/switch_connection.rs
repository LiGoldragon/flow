//! Greeting and request decoding are independent of the serving epoch.
//! The selected contract interprets exactly one application frame. Caller
//! lookup, greeting audit, and dispatch take place only after admission.

use crate::caller::IdentifiesPeer;
use crate::connection_adapter::AdaptsDecodedConnection;
use crate::ordinary_079;
use crate::tagged_entrance::{
    AlternativeEntrance, CarriesEntranceReplies, JournalsEntranceGreetings,
    OffersAlternativeEntrance, PrepareRequest, PreparesOrdinary079, PreparesOrdinary087,
    PreparesOrdinary088, PreparesOrdinary089, PreparesOrdinary090, PreparesRetainedMeta,
    PreparesTaggedEntrance, PreparesTaggedFlow090, PreparesTaggedFlow095, PreparesTaggedFlow096,
    PreparesTaggedMeta140, PreparesTaggedMeta153, SignalEntrance,
};
use crate::undecodable::ReadsOrdinaryFrames;
use crate::{CarriesSignalFrames, Connection, RunningNexus};
use rkyv::rancor::Error;
use signal_flow::{Input, Output};
use std::net::Shutdown;
use std::os::fd::{AsFd, BorrowedFd};

pub(super) type AdmittedDispatch =
    Box<dyn FnOnce(Connection, &RunningNexus) -> Result<(), String> + Send>;

#[derive(Clone, Copy)]
enum SocketKind {
    Ordinary,
    Meta,
}

enum PreparedRequest {
    Dispatch(AdmittedDispatch),
    RefuseUndecodable(AdmittedDispatch),
    DirectMeta(Box<meta_signal_flow::Input>),
    FrameFailed(String),
    GreetingMismatch,
}

pub(crate) struct PreparedConnection {
    connection: Connection,
    socket: SocketKind,
    request: PreparedRequest,
}

pub(crate) trait ServesPreparedConnection {
    fn meta_switch_input(&self) -> Option<&meta_signal_flow::Input>;
    fn serve_admitted(self, nexus: &RunningNexus) -> Result<(), String>;
    fn reply_ordinary(self, output: Output) -> Result<(), String>;
    fn reply_meta(self, output: meta_signal_flow::Output) -> Result<(), String>;
    fn is_ordinary(&self) -> bool;
    fn is_current(&self) -> bool;
    fn peer_descriptor(&self) -> BorrowedFd<'_>;
}

impl ServesPreparedConnection for PreparedConnection {
    fn meta_switch_input(&self) -> Option<&meta_signal_flow::Input> {
        use meta_signal_flow::Input::{Seal, Take, Unseal};
        match &self.request {
            PreparedRequest::DirectMeta(input)
                if matches!(input.as_ref(), Seal(_) | Take(_) | Unseal) =>
            {
                Some(input.as_ref())
            }
            _ => None,
        }
    }

    fn serve_admitted(self, nexus: &RunningNexus) -> Result<(), String> {
        let connection = self.connection;
        match &self.request {
            PreparedRequest::GreetingMismatch => {
                nexus.refused_greeting(connection.process.as_ref(), connection.peer.peer_process());
            }
            _ => nexus.greeted_through(
                connection.entrance,
                connection.process.as_ref(),
                connection.peer.peer_process(),
            ),
        }
        match self.request {
            PreparedRequest::Dispatch(dispatch) | PreparedRequest::RefuseUndecodable(dispatch) => {
                dispatch(connection, nexus)
            }
            PreparedRequest::DirectMeta(input) => {
                connection.serve_decoded_meta(nexus, *input, None)
            }
            PreparedRequest::FrameFailed(error) => Err(error),
            PreparedRequest::GreetingMismatch => Err(match self.socket {
                SocketKind::Ordinary => "ordinary greeting refused".into(),
                SocketKind::Meta => "meta greeting refused".into(),
            }),
        }
    }

    fn reply_ordinary(mut self, output: Output) -> Result<(), String> {
        self.connection
            .entrance
            .ordinary_reply(&mut self.connection.peer, &output)
    }

    fn reply_meta(mut self, output: meta_signal_flow::Output) -> Result<(), String> {
        self.connection
            .entrance
            .meta_reply(&mut self.connection.peer, &output)
    }

    fn is_ordinary(&self) -> bool {
        matches!(self.socket, SocketKind::Ordinary)
    }

    fn is_current(&self) -> bool {
        matches!(
            self.connection.entrance,
            SignalEntrance::Direct | SignalEntrance::Tagged
        ) && matches!(
            self.request,
            PreparedRequest::Dispatch(_) | PreparedRequest::DirectMeta(_)
        )
    }

    fn peer_descriptor(&self) -> BorrowedFd<'_> {
        self.connection.peer.as_fd()
    }
}

pub(crate) trait PreparesConnection: Sized {
    fn prepare_ordinary(self) -> Result<PreparedConnection, String>;
    fn prepare_meta(self) -> Result<PreparedConnection, String>;
}

impl PreparesConnection for Connection {
    fn prepare_ordinary(self) -> Result<PreparedConnection, String> {
        let alternatives = [
            SignalEntrance::Tagged
                .offer::<flow_mcp_signal::ordinary::FromFlowId>(Self::prepare_tagged_ordinary),
            SignalEntrance::Ordinary079.offer::<signal_flow_079::Input>(Self::prepare_direct_079),
            SignalEntrance::TaggedOrdinary079
                .offer::<ordinary_079::FromFlowId>(Self::prepare_tagged_079),
            SignalEntrance::Ordinary087.offer::<signal_flow_087::Input>(Self::prepare_direct_087),
            SignalEntrance::Ordinary088.offer::<signal_flow_088::Input>(Self::prepare_direct_088),
            SignalEntrance::TaggedOrdinary088
                .offer::<flow_mcp_signal::retained_0_95::ordinary::FromFlowId>(
                    Self::prepare_tagged_088,
                ),
            SignalEntrance::Ordinary089.offer::<signal_flow_089::Input>(Self::prepare_direct_089),
            SignalEntrance::TaggedOrdinary089
                .offer::<flow_mcp_signal::retained_0_96::ordinary::FromFlowId>(
                    Self::prepare_tagged_089,
                ),
            SignalEntrance::Ordinary090.offer::<signal_flow_090::Input>(Self::prepare_direct_090),
            SignalEntrance::TaggedOrdinary090
                .offer::<flow_mcp_signal::retained_0_90::ordinary::FromFlowId>(
                    Self::prepare_tagged_090,
                ),
        ];
        self.prepare::<Input>(SocketKind::Ordinary, &alternatives, Self::direct_ordinary)
    }

    fn prepare_meta(self) -> Result<PreparedConnection, String> {
        let alternatives = [
            SignalEntrance::Tagged
                .offer::<flow_mcp_signal::meta::FromFlowId>(Self::prepare_tagged_meta),
            SignalEntrance::Meta138.offer::<::meta_signal_flow_138::Input>(
                Self::prepare_direct_retained_meta::<::meta_signal_flow_138::Input>,
            ),
            SignalEntrance::Meta139.offer::<::meta_signal_flow_139::Input>(
                Self::prepare_direct_retained_meta::<::meta_signal_flow_139::Input>,
            ),
            SignalEntrance::TaggedMeta139
                .offer::<flow_mcp_signal::retained_0_96::meta::FromFlowId>(
                    Self::prepare_tagged_meta_139,
                ),
            SignalEntrance::Meta140.offer::<::meta_signal_flow_140::Input>(
                Self::prepare_direct_retained_meta::<::meta_signal_flow_140::Input>,
            ),
            SignalEntrance::TaggedMeta140
                .offer::<flow_mcp_signal::retained_0_97::meta::FromFlowId>(
                    Self::prepare_tagged_meta_140,
                ),
            SignalEntrance::Meta153.offer::<::meta_signal_flow_153::Input>(
                Self::prepare_direct_retained_meta::<::meta_signal_flow_153::Input>,
            ),
            SignalEntrance::TaggedMeta153
                .offer::<flow_mcp_signal::retained_meta_0_153::meta::FromFlowId>(
                    Self::prepare_tagged_meta_153,
                ),
        ];
        self.prepare::<meta_signal_flow::Input>(SocketKind::Meta, &alternatives, Self::direct_meta)
    }
}

enum Greeting {
    Direct,
    Alternative(PrepareRequest),
    Mismatch,
}

trait ReadsAfterGreeting: Sized {
    fn prepare<C: signal::Contracted>(
        self,
        socket: SocketKind,
        alternatives: &[AlternativeEntrance],
        direct: fn(&mut Self) -> Result<PreparedRequest, String>,
    ) -> Result<PreparedConnection, String>;
    fn direct_ordinary(&mut self) -> Result<PreparedRequest, String>;
    fn direct_meta(&mut self) -> Result<PreparedRequest, String>;
    fn greet<C: signal::Contracted>(
        &mut self,
        alternatives: &[AlternativeEntrance],
    ) -> Result<Greeting, String>;
}

impl ReadsAfterGreeting for Connection {
    fn prepare<C: signal::Contracted>(
        mut self,
        socket: SocketKind,
        alternatives: &[AlternativeEntrance],
        direct: fn(&mut Self) -> Result<PreparedRequest, String>,
    ) -> Result<PreparedConnection, String> {
        let request = match self.greet::<C>(alternatives)? {
            Greeting::Direct => direct(&mut self).unwrap_or_else(PreparedRequest::FrameFailed),
            Greeting::Alternative(prepare) => match prepare(&mut self.peer) {
                Ok(dispatch) => PreparedRequest::Dispatch(dispatch),
                Err(error) => PreparedRequest::FrameFailed(error),
            },
            Greeting::Mismatch => PreparedRequest::GreetingMismatch,
        };
        Ok(PreparedConnection {
            connection: self,
            socket,
            request,
        })
    }

    fn direct_ordinary(&mut self) -> Result<PreparedRequest, String> {
        let frame = self.peer.read_frame()?;
        Ok(match rkyv::from_bytes::<Input, Error>(&frame) {
            Ok(input) => PreparedRequest::Dispatch(Box::new(move |connection, nexus| {
                connection.serve_decoded_ordinary(nexus, input, None)
            })),
            Err(error) => PreparedRequest::RefuseUndecodable(error.refuses_undecodable_input()),
        })
    }

    fn direct_meta(&mut self) -> Result<PreparedRequest, String> {
        self.peer
            .read_meta_query()
            .map(|input| PreparedRequest::DirectMeta(Box::new(input)))
    }

    fn greet<C: signal::Contracted>(
        &mut self,
        alternatives: &[AlternativeEntrance],
    ) -> Result<Greeting, String> {
        let frame = self.peer.read_frame()?;
        let (receipt, alternative) = match rkyv::from_bytes::<signal::Handshake, Error>(&frame) {
            Ok(greeting) => alternatives
                .iter()
                .find_map(|entrance| {
                    let receipt = (entrance.receipt)(&greeting);
                    matches!(receipt, signal::HandshakeReceipt::Greeted(_))
                        .then_some((receipt, Some(entrance)))
                })
                .unwrap_or_else(|| (C::receipt(&greeting), None)),
            Err(_) => (
                signal::HandshakeReceipt::ContractMismatch(C::contract_digest()),
                None,
            ),
        };
        let bytes = rkyv::to_bytes::<Error>(&receipt).map_err(|error| error.to_string())?;
        self.peer.write_frame(&bytes)?;
        match receipt {
            signal::HandshakeReceipt::Greeted(_) => {
                self.entrance = alternative.map_or(SignalEntrance::Direct, |offer| offer.replies);
                Ok(alternative.map_or(Greeting::Direct, |offer| {
                    Greeting::Alternative(offer.prepare)
                }))
            }
            signal::HandshakeReceipt::ContractMismatch(_) => {
                let _ = self.peer.shutdown(Shutdown::Both);
                Ok(Greeting::Mismatch)
            }
        }
    }
}

pub(super) trait RefusesUndecodableInput {
    fn refuses_undecodable_input(self) -> AdmittedDispatch;
}

impl RefusesUndecodableInput for Error {
    fn refuses_undecodable_input(self) -> AdmittedDispatch {
        Box::new(move |mut connection, nexus| {
            let refusal = nexus.refused_input(
                self,
                connection.process.as_ref(),
                connection.peer.peer_process(),
            );
            connection
                .entrance
                .ordinary_reply(&mut connection.peer, &refusal)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ServesConnection;
    use flow_mcp_signal::{meta, ordinary};
    use signal::Contracted;
    use std::os::unix::net::UnixStream;
    use std::time::Duration;

    fn pair() -> (Connection, UnixStream) {
        let (peer, client) = UnixStream::pair().unwrap();
        client
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        (Connection::accepted(peer).unwrap(), client)
    }

    fn write_request<C>(client: &mut UnixStream, input: &C)
    where
        C: Contracted
            + for<'a> rkyv::Serialize<
                rkyv::api::high::HighSerializer<
                    rkyv::util::AlignedVec,
                    rkyv::ser::allocator::ArenaHandle<'a>,
                    Error,
                >,
            >,
    {
        client
            .write_frame(&rkyv::to_bytes::<Error>(&C::greeting()).unwrap())
            .unwrap();
        client
            .write_frame(&rkyv::to_bytes::<Error>(input).unwrap())
            .unwrap();
    }

    fn read_greeted<C: Contracted>(client: &mut UnixStream) {
        let receipt =
            rkyv::from_bytes::<signal::HandshakeReceipt, Error>(&client.read_frame().unwrap())
                .unwrap();
        assert_eq!(
            receipt,
            signal::HandshakeReceipt::Greeted(C::contract_digest())
        );
    }

    #[test]
    fn only_current_direct_meta_exposes_switch_inputs() {
        use meta_signal_flow::Input as MetaInput;
        for input in [
            MetaInput::Seal(meta_signal_flow::SocketPath("target".into())),
            MetaInput::Take(meta_signal_flow::MatrixPath("matrix".into())),
            MetaInput::Unseal,
        ] {
            let (peer, mut client) = pair();
            write_request(&mut client, &input);
            let prepared = peer.prepare_meta().unwrap();
            read_greeted::<MetaInput>(&mut client);
            assert!(prepared.is_current());
            assert!(!prepared.is_ordinary());
            assert_eq!(prepared.meta_switch_input(), Some(&input));

            let (peer, mut client) = pair();
            write_request(
                &mut client,
                &meta::FromFlowId {
                    flow_id: signal_flow::FlowId("unbound".into()),
                    input,
                },
            );
            let prepared = peer.prepare_meta().unwrap();
            read_greeted::<meta::FromFlowId>(&mut client);
            assert!(prepared.is_current());
            assert!(prepared.meta_switch_input().is_none());
            let moved =
                meta_signal_flow::Output::Moved(meta_signal_flow::SocketPath("target".into()));
            prepared.reply_meta(moved.clone()).unwrap();
            let output =
                rkyv::from_bytes::<meta::Reply, Error>(&client.read_frame().unwrap()).unwrap();
            assert!(matches!(output, meta::Reply::Answered(output) if output == moved));
        }
    }

    #[test]
    fn unbound_current_tagged_ordinary_accepts_a_moved_reply_before_lookup() {
        let (peer, mut client) = pair();
        write_request(
            &mut client,
            &ordinary::FromFlowId {
                flow_id: signal_flow::FlowId("unbound".into()),
                input: Input::Metaflows,
            },
        );
        let prepared = peer.prepare_ordinary().unwrap();
        read_greeted::<ordinary::FromFlowId>(&mut client);
        assert!(prepared.is_current());
        assert!(prepared.is_ordinary());
        assert!(prepared.meta_switch_input().is_none());
        let moved = Output::Moved(signal_flow::SocketPath("target".into()));
        prepared.reply_ordinary(moved.clone()).unwrap();
        let output =
            rkyv::from_bytes::<ordinary::Reply, Error>(&client.read_frame().unwrap()).unwrap();
        assert!(matches!(output, ordinary::Reply::Answered(output) if output == moved));
    }
}
