//! The additional Signal entrances. A greeting has already selected one
//! of these; neither request is probed as a legacy Input, or vice versa.

use crate::connection_adapter::AdaptsDecodedConnection;
use crate::incumbent_meta::EncodesIncumbentReply;
use crate::store::metaflow::ReadsCallerBinding;
use crate::{CarriesSignalFrames, Connection, RunningNexus};
use flow_mcp_signal::{meta, ordinary};
use rkyv::rancor::Error;
use std::os::unix::net::UnixStream;

#[derive(Clone, Copy)]
pub(super) enum SignalEntrance {
    Direct,
    Tagged,
    IncumbentMeta,
}

pub(super) type ServeRequest = fn(Connection, &RunningNexus) -> Result<(), String>;

/// A second contract offered at a socket: the same greeting decision
/// selects both its request handler and its encoding for every reply.
pub(super) struct AlternativeEntrance {
    pub(super) receipt: fn(&signal::Handshake) -> signal::HandshakeReceipt,
    pub(super) replies: SignalEntrance,
    pub(super) serve: ServeRequest,
}

pub(super) trait OffersAlternativeEntrance {
    fn offer<C: signal::Contracted>(self, serve: ServeRequest) -> AlternativeEntrance;
}

impl OffersAlternativeEntrance for SignalEntrance {
    fn offer<C: signal::Contracted>(self, serve: ServeRequest) -> AlternativeEntrance {
        AlternativeEntrance {
            receipt: C::receipt,
            replies: self,
            serve,
        }
    }
}

pub(super) trait CarriesEntranceReplies {
    fn ordinary_reply(
        self,
        peer: &mut UnixStream,
        output: &signal_flow::Output,
    ) -> Result<(), String>;
    fn meta_reply(
        self,
        peer: &mut UnixStream,
        output: &meta_signal_flow::Output,
    ) -> Result<(), String>;
}

impl CarriesEntranceReplies for SignalEntrance {
    fn ordinary_reply(
        self,
        peer: &mut UnixStream,
        output: &signal_flow::Output,
    ) -> Result<(), String> {
        match self {
            Self::Direct => peer.write_response(output),
            Self::IncumbentMeta => Err("ordinary output on a meta connection".into()),
            Self::Tagged => peer.write_tagged(&ordinary::Reply::Answered(output.clone())),
        }
    }

    fn meta_reply(
        self,
        peer: &mut UnixStream,
        output: &meta_signal_flow::Output,
    ) -> Result<(), String> {
        match self {
            Self::Direct => peer.write_meta_response(output),
            Self::IncumbentMeta => peer.write_frame(&output.incumbent_reply()?),
            Self::Tagged => peer.write_tagged(&meta::Reply::Answered(output.clone())),
        }
    }
}

trait WritesTagged {
    fn write_tagged<T>(&mut self, value: &T) -> Result<(), String>
    where
        T: for<'a> rkyv::Serialize<
                rkyv::api::high::HighSerializer<
                    rkyv::util::AlignedVec,
                    rkyv::ser::allocator::ArenaHandle<'a>,
                    Error,
                >,
            >;
}

impl WritesTagged for UnixStream {
    fn write_tagged<T>(&mut self, value: &T) -> Result<(), String>
    where
        T: for<'a> rkyv::Serialize<
                rkyv::api::high::HighSerializer<
                    rkyv::util::AlignedVec,
                    rkyv::ser::allocator::ArenaHandle<'a>,
                    Error,
                >,
            >,
    {
        let bytes = rkyv::to_bytes::<Error>(value).map_err(|err| err.to_string())?;
        self.write_frame(&bytes)
    }
}

pub(super) trait ServesTaggedEntrance {
    fn serve_tagged_ordinary(self, nexus: &RunningNexus) -> Result<(), String>;
    fn serve_tagged_meta(self, nexus: &RunningNexus) -> Result<(), String>;
}

impl ServesTaggedEntrance for Connection {
    fn serve_tagged_ordinary(mut self, nexus: &RunningNexus) -> Result<(), String> {
        let ordinary::FromFlowId { flow_id, input } =
            rkyv::from_bytes::<ordinary::FromFlowId, Error>(&self.peer.read_frame()?)
                .map_err(|err| err.to_string())?;
        match nexus.store.caller_binding(&flow_id) {
            Ok(Some(origin)) => self.serve_decoded_ordinary(nexus, input, Some(origin)),
            Ok(None) => self
                .peer
                .write_tagged(&ordinary::Reply::UnknownFlow(flow_id)),
            Err(error) => self.entrance.ordinary_reply(
                &mut self.peer,
                &signal_flow::Output::Refused(signal_flow::Refusal::Store(error.to_string())),
            ),
        }
    }

    fn serve_tagged_meta(mut self, nexus: &RunningNexus) -> Result<(), String> {
        let meta::FromFlowId { flow_id, input } =
            rkyv::from_bytes::<meta::FromFlowId, Error>(&self.peer.read_frame()?)
                .map_err(|err| err.to_string())?;
        match nexus.store.caller_binding(&flow_id) {
            Ok(Some(origin)) => self.serve_decoded_meta(nexus, input, Some(origin)),
            Ok(None) => self.peer.write_tagged(&meta::Reply::UnknownFlow(flow_id)),
            Err(error) => self.entrance.meta_reply(
                &mut self.peer,
                &meta_signal_flow::Output::Refused(meta_signal_flow::Refused_Data::StoreRefused(
                    meta_signal_flow::StoreFailure(error.to_string()),
                )),
            ),
        }
    }
}
