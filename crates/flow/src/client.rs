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

/// Every ordinary connection greets first: signal-flow's greeting is
/// written and the receipt read before any Input.
pub trait GreetsFlowNexus {
    /// Writes signal-flow's greeting and reads the receipt. Ok on Greeted
    /// with this contract's digest; any other receipt is the call's error
    /// and nothing more is written.
    fn greet_flow(&mut self) -> Result<(), String>;
}

impl GreetsFlowNexus for UnixStream {
    fn greet_flow(&mut self) -> Result<(), String> {
        use signal_flow::Contracted;
        let greeting =
            rkyv::to_bytes::<rkyv::rancor::Error>(&Input::greeting()).map_err(|e| e.to_string())?;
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
            signal_flow::HandshakeReceipt::Greeted(digest)
                if digest == Input::contract_digest() =>
            {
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

pub trait CallsGreetedFlow {
    fn greet_bounded(
        &self,
        socket: &str,
        timeout: std::time::Duration,
    ) -> Result<UnixStream, String>;
    fn call_greeted(
        &self,
        peer: UnixStream,
        query: &Input,
        each: &mut dyn FnMut(Output),
    ) -> Result<(), String>;
    fn query_bounded(
        &self,
        socket: &str,
        timeout: std::time::Duration,
        query: &Input,
    ) -> Result<Output, BoundedCallFailure>;
}

#[derive(Debug)]
pub enum BoundedCallFailure {
    Unsent(String),
    Uncertain(String),
}

impl CallsGreetedFlow for FlowClient {
    fn greet_bounded(
        &self,
        socket: &str,
        timeout: std::time::Duration,
    ) -> Result<UnixStream, String> {
        use rustix::net::{self, AddressFamily, SocketAddrUnix, SocketFlags, SocketType};
        let fd = net::socket_with(
            AddressFamily::UNIX,
            SocketType::STREAM,
            SocketFlags::NONBLOCK | SocketFlags::CLOEXEC,
            None,
        )
        .map_err(|e| e.to_string())?;
        let address = SocketAddrUnix::new(socket).map_err(|e| e.to_string())?;
        // A full Unix listener backlog is refused before any request. Do not
        // wait in connect(), or turn an unreachable new place into a stall.
        net::connect(&fd, &address).map_err(|e| e.to_string())?;
        let mut peer = UnixStream::from(fd);
        peer.set_nonblocking(false).map_err(|e| e.to_string())?;
        peer.set_write_timeout(Some(timeout))
            .map_err(|e| e.to_string())?;
        peer.set_read_timeout(Some(timeout))
            .map_err(|e| e.to_string())?;
        peer.greet_flow()?;
        Ok(peer)
    }

    fn query_bounded(
        &self,
        socket: &str,
        timeout: std::time::Duration,
        query: &Input,
    ) -> Result<Output, BoundedCallFailure> {
        let peer = self
            .greet_bounded(socket, timeout)
            .map_err(BoundedCallFailure::Unsent)?;
        let mut reply = None;
        self.call_greeted(peer, query, &mut |output| reply = Some(output))
            .map_err(BoundedCallFailure::Uncertain)?;
        reply.ok_or_else(|| BoundedCallFailure::Uncertain("no reply".into()))
    }

    fn call_greeted(
        &self,
        mut peer: UnixStream,
        query: &Input,
        each: &mut dyn FnMut(Output),
    ) -> Result<(), String> {
        let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(query).map_err(|e| e.to_string())?;
        peer.write_all(&(bytes.len() as u32).to_be_bytes())
            .map_err(|e| e.to_string())?;
        peer.write_all(&bytes).map_err(|e| e.to_string())?;
        let streams = matches!(
            query,
            Input::Observe(_)
                | Input::ObserveSends(_)
                | Input::ObserveSender(_)
                | Input::ObserveDeliveries(_)
        );
        let retirement_stream = matches!(query, Input::Observe(ObserveSelection::Retirement(_)));
        loop {
            let mut length = [0; 4];
            // EOF is a clean stream boundary only before any byte of the
            // next prefix. read_exact alone cannot distinguish a cut prefix.
            let received = match peer.read(&mut length) {
                Ok(0) if streams && !retirement_stream => return Ok(()),
                Ok(received) => received,
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(error.to_string()),
            };
            match peer.read_exact(&mut length[received..]) {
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
            peer.read_exact(&mut reply).map_err(|e| e.to_string())?;
            let response = rkyv::from_bytes::<Output, rkyv::rancor::Error>(&reply)
                .map_err(|e| e.to_string())?;
            let retirement_failed = matches!(response, Output::RetirementObservationFailed(_));
            each(response);
            if retirement_failed {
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
