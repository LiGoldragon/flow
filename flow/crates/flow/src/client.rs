//! The client that speaks Signal to a Flow Nexus's ordinary socket: one
//! query out, its reply frames back. The `flow` CLI and
//! `flow-hook` both call through it, each with the socket it was given.

use crate::Invocation;
use datom_codec::Datomizable;
use protos::{Compactable, Protosizable};
use signal_flow::{Input, ObserveSelection, Output};
use std::{
    io::{Read, Write},
    os::unix::net::UnixStream,
};

pub struct FlowClient;

pub trait CallsFlowNexus {
    /// Sends one query and hands each reply frame on. Every query answers
    /// with one frame except Observe, whose frames run until the Nexus ends
    /// the exchange after the outcome.
    fn call(&self, invocation: &Invocation, each: &mut dyn FnMut(Output)) -> Result<(), String>;
}

/// Every ordinary connection greets first: its contract's greeting is
/// written and the receipt read before any Input.
pub trait GreetsFlowNexus {
    /// Writes signal-flow's greeting and reads the receipt. Ok on Greeted
    /// with this contract's digest; any other receipt is the call's error
    /// and nothing more is written.
    fn greet_flow(&mut self) -> Result<(), String>;
    /// The same, in the contract `C`.
    fn greet_as<C: signal_flow::Contracted>(&mut self) -> Result<(), String>;
}

impl GreetsFlowNexus for UnixStream {
    fn greet_flow(&mut self) -> Result<(), String> {
        self.greet_as::<Input>()
    }

    fn greet_as<C: signal_flow::Contracted>(&mut self) -> Result<(), String> {
        let greeting =
            rkyv::to_bytes::<rkyv::rancor::Error>(&C::greeting()).map_err(|e| e.to_string())?;
        self.write_all(&(greeting.len() as u32).to_be_bytes())
            .map_err(|e| e.to_string())?;
        self.write_all(&greeting).map_err(|e| e.to_string())?;
        let mut length = [0; 4];
        self.read_exact(&mut length).map_err(|e| e.to_string())?;
        let length = u32::from_be_bytes(length) as usize;
        if length > 1024 * 1024 {
            return Err("Signal frame exceeds 1 MiB".into());
        }
        let mut frame = vec![0; length];
        self.read_exact(&mut frame).map_err(|e| e.to_string())?;
        let receipt =
            rkyv::from_bytes::<signal_flow::HandshakeReceipt, rkyv::rancor::Error>(&frame)
                .map_err(|error| format!("ordinary greeting unreadable: {error}"))?;
        match receipt {
            signal_flow::HandshakeReceipt::Greeted(digest) if digest == C::contract_digest() => {
                Ok(())
            }
            receipt => Err(format!("ordinary greeting refused: {receipt:?}")),
        }
    }
}

pub trait TextualizesFlowReply {
    fn textualize_reply(&self, reply: &Output) -> String;
}

impl CallsFlowNexus for FlowClient {
    fn call(&self, invocation: &Invocation, each: &mut dyn FnMut(Output)) -> Result<(), String> {
        let mut peer = UnixStream::connect(&invocation.ordinary_socket_path.0)
            .map_err(|error| error.to_string())?;
        peer.greet_flow()?;
        self.call_greeted(peer, &invocation.input, each)
    }
}

trait CallsGreetedFlow {
    fn call_greeted(
        &self,
        peer: UnixStream,
        query: &Input,
        each: &mut dyn FnMut(Output),
    ) -> Result<(), String>;
}

impl CallsGreetedFlow for FlowClient {
    fn call_greeted(
        &self,
        peer: UnixStream,
        query: &Input,
        each: &mut dyn FnMut(Output),
    ) -> Result<(), String> {
        let streams = matches!(
            query,
            Input::Observe(_)
                | Input::ObserveSends(_)
                | Input::ObserveSender(_)
                | Input::ObserveDeliveries(_)
        );
        let retirement_stream = matches!(query, Input::Observe(ObserveSelection::Retirement(_)));
        peer.exchange_frames(
            query,
            Streaming {
                streams,
                retirement_stream,
            },
            |response: &Output| matches!(response, Output::RetirementObservationFailed(_)),
            each,
        )
    }
}

/// How many frames answer one query.
#[derive(Clone, Copy)]
struct Streaming {
    /// Frames run until the Nexus ends the exchange.
    streams: bool,
    /// The stream is a retirement observation, whose end is always a terminal
    /// failure, never a clean close.
    retirement_stream: bool,
}

/// One query written and its reply frames read, in whichever contract's
/// types the call was made.
trait ExchangesFrames {
    fn exchange_frames<Query, Reply>(
        self,
        query: &Query,
        streaming: Streaming,
        retirement_failed: impl Fn(&Reply) -> bool,
        each: &mut dyn FnMut(Reply),
    ) -> Result<(), String>
    where
        Query: for<'a> rkyv::Serialize<
                rkyv::api::high::HighSerializer<
                    rkyv::util::AlignedVec,
                    rkyv::ser::allocator::ArenaHandle<'a>,
                    rkyv::rancor::Error,
                >,
            >,
        Reply: rkyv::Archive,
        Reply::Archived: for<'a> rkyv::bytecheck::CheckBytes<
                rkyv::api::high::HighValidator<'a, rkyv::rancor::Error>,
            > + rkyv::Deserialize<Reply, rkyv::api::high::HighDeserializer<rkyv::rancor::Error>>;
}

impl ExchangesFrames for UnixStream {
    fn exchange_frames<Query, Reply>(
        mut self,
        query: &Query,
        streaming: Streaming,
        retirement_failed: impl Fn(&Reply) -> bool,
        each: &mut dyn FnMut(Reply),
    ) -> Result<(), String>
    where
        Query: for<'a> rkyv::Serialize<
                rkyv::api::high::HighSerializer<
                    rkyv::util::AlignedVec,
                    rkyv::ser::allocator::ArenaHandle<'a>,
                    rkyv::rancor::Error,
                >,
            >,
        Reply: rkyv::Archive,
        Reply::Archived: for<'a> rkyv::bytecheck::CheckBytes<
                rkyv::api::high::HighValidator<'a, rkyv::rancor::Error>,
            > + rkyv::Deserialize<Reply, rkyv::api::high::HighDeserializer<rkyv::rancor::Error>>,
    {
        let Streaming {
            streams,
            retirement_stream,
        } = streaming;
        let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(query).map_err(|e| e.to_string())?;
        self.write_all(&(bytes.len() as u32).to_be_bytes())
            .map_err(|e| e.to_string())?;
        self.write_all(&bytes).map_err(|e| e.to_string())?;
        loop {
            let mut length = [0; 4];
            // EOF is a clean stream boundary only before any byte of the
            // next prefix. read_exact alone cannot distinguish a cut prefix.
            let received = match self.read(&mut length) {
                Ok(0) if streams && !retirement_stream => return Ok(()),
                Ok(received) => received,
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(error.to_string()),
            };
            match self.read_exact(&mut length[received..]) {
                Ok(()) => {}
                Err(error)
                    if retirement_stream && error.kind() == std::io::ErrorKind::UnexpectedEof =>
                {
                    return Err("retirement observation ended without a terminal failure; its evidence is incomplete".into());
                }
                Err(error) => return Err(error.to_string()),
            }
            let length = u32::from_be_bytes(length) as usize;
            if length > 1024 * 1024 {
                return Err("Signal frame exceeds 1 MiB".into());
            }
            let mut reply = vec![0; length];
            self.read_exact(&mut reply).map_err(|e| e.to_string())?;
            let response = rkyv::from_bytes::<Reply, rkyv::rancor::Error>(&reply)
                .map_err(|e| e.to_string())?;
            let failed = retirement_failed(&response);
            each(response);
            if failed {
                return Err("retirement observation failed; its evidence is incomplete".into());
            }
            if !streams {
                return Ok(());
            }
        }
    }
}

/// A call written with a faculty's name in its form before Flow 0.96, made
/// in ordinary 0.88 at the Nexus's retained entrance of that form. The
/// Nexus journals the name as amiss and reads it as the current Faculty.
pub trait CallsOrdinary088 {
    /// Each reply is handed on as the text to print: in the current form
    /// where the reply crosses to the current Output by its archive, and in
    /// 0.88's own datom where it holds a name and does not cross.
    fn call_ordinary_088(
        &self,
        invocation: &crate::written_before::Invocation088,
        each: &mut dyn FnMut(String),
    ) -> Result<(), String>;
}

impl CallsOrdinary088 for FlowClient {
    fn call_ordinary_088(
        &self,
        invocation: &crate::written_before::Invocation088,
        each: &mut dyn FnMut(String),
    ) -> Result<(), String> {
        use signal_flow_088 as old;
        let mut peer = UnixStream::connect(&invocation.ordinary_socket_path.0)
            .map_err(|error| error.to_string())?;
        peer.greet_as::<old::Input>()?;
        let query = &invocation.input;
        let streams = matches!(
            query,
            old::Input::Observe(_)
                | old::Input::ObserveSends(_)
                | old::Input::ObserveSender(_)
                | old::Input::ObserveDeliveries(_)
        );
        let retirement_stream = matches!(
            query,
            old::Input::Observe(old::ObserveSelection::Retirement(_))
        );
        peer.exchange_frames(
            query,
            Streaming {
                streams,
                retirement_stream,
            },
            |response: &old::Output| {
                matches!(response, old::Output::RetirementObservationFailed(_))
            },
            &mut |response: old::Output| each(self.textualize_ordinary_088(&response)),
        )
    }
}

/// The print of an ordinary 0.88 reply: crossed to the current Output by its
/// archive, so it is printed as the current codec prints it. A reply that
/// holds a faculty's name does not cross, since a name has another layout in
/// the current flow-ethos, and is printed in 0.88's own codec.
pub trait TextualizesOrdinary088Reply {
    fn textualize_ordinary_088(&self, reply: &signal_flow_088::Output) -> String;
}

impl TextualizesOrdinary088Reply for FlowClient {
    fn textualize_ordinary_088(&self, reply: &signal_flow_088::Output) -> String {
        match rkyv::to_bytes::<rkyv::rancor::Error>(reply)
            .map_err(|error| error.to_string())
            .and_then(|bytes| {
                rkyv::from_bytes::<Output, rkyv::rancor::Error>(&bytes)
                    .map_err(|error| error.to_string())
            }) {
            Ok(current) => self.textualize_reply(&current),
            Err(_) => reply.datomize(vec![]).protosize().compact(),
        }
    }
}

/// A call written before a message named no priority, made in ordinary
/// 0.79 on the same socket: one request, one 0.79 reply, printed in 0.79's
/// own datom.
pub trait CallsWrittenBefore {
    fn call_written_before(
        &self,
        invocation: &crate::written_before::InvocationWrittenBefore,
    ) -> Result<String, String>;
}

impl CallsWrittenBefore for FlowClient {
    fn call_written_before(
        &self,
        invocation: &crate::written_before::InvocationWrittenBefore,
    ) -> Result<String, String> {
        let mut peer = UnixStream::connect(&invocation.ordinary_socket_path.0)
            .map_err(|error| error.to_string())?;
        peer.greet_as::<signal_flow_079::Input>()?;
        let bytes =
            rkyv::to_bytes::<rkyv::rancor::Error>(&invocation.input).map_err(|e| e.to_string())?;
        peer.write_all(&(bytes.len() as u32).to_be_bytes())
            .map_err(|e| e.to_string())?;
        peer.write_all(&bytes).map_err(|e| e.to_string())?;
        let mut length = [0; 4];
        peer.read_exact(&mut length).map_err(|e| e.to_string())?;
        let length = u32::from_be_bytes(length) as usize;
        if length > 1024 * 1024 {
            return Err("Signal frame exceeds 1 MiB".into());
        }
        let mut reply = vec![0; length];
        peer.read_exact(&mut reply).map_err(|e| e.to_string())?;
        let response = rkyv::from_bytes::<signal_flow_079::Output, rkyv::rancor::Error>(&reply)
            .map_err(|e| e.to_string())?;
        Ok(response.datomize(vec![]).protosize().compact())
    }
}

impl TextualizesFlowReply for FlowClient {
    fn textualize_reply(&self, reply: &Output) -> String {
        reply.datomize(vec![]).protosize().compact()
    }
}
