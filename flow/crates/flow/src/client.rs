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

impl TextualizesFlowReply for FlowClient {
    fn textualize_reply(&self, reply: &Output) -> String {
        reply.datomize(vec![]).protosize().compact()
    }
}
