//! The additional Signal entrances. A greeting has already selected one
//! of these; neither request is probed as a legacy Input, or vice versa.

use crate::connection_adapter::AdaptsDecodedConnection;
use crate::ordinary_079::{self, ProjectsInput079, ProjectsOutput079};
use crate::ordinary_087::{ProjectsOutput087, ReadsInput087};
use crate::ordinary_088::{ProjectsOutput088, ReadsInput088};
use crate::ordinary_089::{ProjectsOutput089, ReadsInput089};
use crate::ordinary_090::{ProjectsOutput090, ReadsInput090};
use crate::retained_meta_138::{EncodesMeta138Reply, ReadsMeta138Input};
use crate::retained_meta_139::{EncodesMeta139Reply, ProjectsMeta139Output, ReadsMeta139Input};
use crate::retained_meta_140::{EncodesMeta140Reply, ProjectsMeta140Output, ReadsMeta140Input};
use crate::retained_meta_153::{ProjectsMeta153Output, ReadsMeta153Input};
use crate::retained_ordinary::{ProjectsToCurrent, ProjectsToOld, WordsProjectionFailure};
use crate::store::caller_only::RecognizesCallerOnly;
use crate::store::metaflow::BoundCaller;
use crate::store::metaflow::ReadsCallerBinding;
use crate::store::registration::RecordsRegistration;
use crate::switch_connection::{AdmittedDispatch, RefusesUndecodableInput};
use crate::{CarriesSignalFrames, Connection, RunningNexus};
use flow_mcp_signal::{meta, ordinary};
use rkyv::rancor::Error;
use std::collections::HashSet;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum SignalEntrance {
    Direct,
    Tagged,
    Meta138,
    Ordinary079,
    TaggedOrdinary079,
    Ordinary087,
    Ordinary088,
    /// The tagged request Flow 0.95's flow-mcp wrote for the ordinary Signal.
    TaggedOrdinary088,
    Meta139,
    Ordinary089,
    /// The tagged request Flow 0.96's flow-mcp wrote for the ordinary Signal.
    TaggedOrdinary089,
    Ordinary090,
    TaggedOrdinary090,
    /// The tagged request Flow 0.96's flow-mcp wrote for the meta Signal.
    TaggedMeta139,
    Meta140,
    TaggedMeta140,
    Meta153,
    TaggedMeta153,
}

trait RecognizesRetainedEntrance {
    /// An entrance kept for a client of an earlier contract: every one but
    /// the current contract's, direct or tagged.
    fn retained(&self) -> bool;
}

impl RecognizesRetainedEntrance for SignalEntrance {
    fn retained(&self) -> bool {
        !matches!(self, Self::Direct | Self::Tagged)
    }
}

/// Each retained entrance, and each client executable that greeted
/// through it since this Nexus started. The journal says each pair once,
/// with the flow it first came from. A retained entrance absent from the
/// journal since a deploy is unused and can be retired (15ni).
#[derive(Default)]
pub(crate) struct EntranceGreetings(pub(super) std::sync::Mutex<HashSet<EntranceGreeting>>);

/// A retained entrance and the executable that greeted through it, when
/// its path could be read.
pub(super) type EntranceGreeting = (SignalEntrance, Option<PathBuf>);

pub(super) trait JournalsEntranceGreetings {
    /// Journals the first greeting through `entrance` by the executable
    /// of `caller`, when the entrance is retained.
    fn greeted_through(
        &self,
        entrance: SignalEntrance,
        process: Option<&signal_flow::Process>,
        caller: Option<crate::caller::CallerProcess>,
    );
}

impl JournalsEntranceGreetings for RunningNexus {
    fn greeted_through(
        &self,
        entrance: SignalEntrance,
        process: Option<&signal_flow::Process>,
        caller: Option<crate::caller::CallerProcess>,
    ) {
        use crate::undecodable::ReadsRefusedCaller;
        if !entrance.retained() {
            return;
        }
        let executable = caller
            .and_then(|caller| std::fs::read_link(format!("/proc/{}/exe", caller.process_id)).ok());
        let first = self
            .entrance_greetings
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .insert((entrance, executable.clone()));
        if !first {
            return;
        }
        let executable = executable.map_or_else(
            || "an executable not read".to_owned(),
            |path| path.display().to_string(),
        );
        let from = match self.refused_caller(process, caller).flow_id_option {
            Some(flow) => format!("flow {}", flow.0),
            None => match caller {
                Some(caller) => format!("process {}, of no flow found", caller.process_id),
                None => "a process not read".to_owned(),
            },
        };
        eprintln!(
            "flow-nexus: the retained entrance {entrance:?} was greeted by {executable}, first from {from}"
        );
    }
}

pub(super) trait SelectsFacultyDisplay {
    fn reads_faculties(&self) -> bool;
}

impl SelectsFacultyDisplay for SignalEntrance {
    fn reads_faculties(&self) -> bool {
        matches!(
            self,
            Self::Direct
                | Self::Tagged
                | Self::Ordinary087
                | Self::Ordinary088
                | Self::TaggedOrdinary088
                | Self::Ordinary089
                | Self::TaggedOrdinary089
                | Self::Ordinary090
                | Self::TaggedOrdinary090
        )
    }
}

pub(super) type PrepareRequest = fn(&mut UnixStream) -> Result<AdmittedDispatch, String>;

/// A second contract offered at a socket: the same greeting decision
/// selects both its request handler and its encoding for every reply.
pub(super) struct AlternativeEntrance {
    pub(super) receipt: fn(&signal::Handshake) -> signal::HandshakeReceipt,
    pub(super) replies: SignalEntrance,
    pub(super) prepare: PrepareRequest,
}

pub(super) trait OffersAlternativeEntrance {
    fn offer<C: signal::Contracted>(self, prepare: PrepareRequest) -> AlternativeEntrance;
}

impl OffersAlternativeEntrance for SignalEntrance {
    fn offer<C: signal::Contracted>(self, prepare: PrepareRequest) -> AlternativeEntrance {
        AlternativeEntrance {
            receipt: C::receipt,
            replies: self,
            prepare,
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
    /// The kept message of an old Answer, written as the Answered of the
    /// old contract that asked.
    fn answered_reply(
        self,
        peer: &mut UnixStream,
        input: &signal_flow::VisibleNativeInput,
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
            Self::Meta138
            | Self::Meta139
            | Self::TaggedMeta139
            | Self::Meta140
            | Self::TaggedMeta140
            | Self::Meta153
            | Self::TaggedMeta153 => Err("ordinary output on a meta connection".into()),
            Self::Tagged => peer.write_archive(&ordinary::Reply::Answered(output.clone())),
            Self::Ordinary079 | Self::TaggedOrdinary079 => match output.output_079() {
                Ok(output) => self.write_079(peer, output),
                Err(error) => self.refuse_079(peer, error.worded("ordinary 0.79")),
            },
            Self::Ordinary087 => match output.output_087() {
                Ok(output) => peer.write_archive(&output),
                Err(reason) => peer.refuse_087(reason),
            },
            Self::Ordinary088 | Self::TaggedOrdinary088 => match output.output_088() {
                Ok(output) => self.write_088(peer, output),
                Err(reason) => self.refuse_088(peer, reason),
            },
            Self::Ordinary089 | Self::TaggedOrdinary089 => match output.output_089() {
                Ok(output) => self.write_089(peer, output),
                Err(reason) => self.refuse_089(peer, reason),
            },
            Self::Ordinary090 | Self::TaggedOrdinary090 => match output.output_090() {
                Ok(output) => self.write_090(peer, output),
                Err(reason) => self.refuse_090(peer, reason),
            },
        }
    }

    fn meta_reply(
        self,
        peer: &mut UnixStream,
        output: &meta_signal_flow::Output,
    ) -> Result<(), String> {
        match self {
            Self::Direct => peer.write_meta_response(output),
            Self::Meta138 => peer.write_frame(&output.meta_138_reply()?),
            Self::Meta139 => peer.write_frame(&output.meta_139_reply()?),
            Self::Meta140 => peer.write_frame(&output.meta_140_reply()?),
            Self::Meta153 => peer.write_archive(&output.meta_153_output()?),
            Self::TaggedMeta153 => peer.write_archive(
                &flow_mcp_signal::retained_meta_0_153::meta::Reply::Answered(
                    output.meta_153_output()?,
                ),
            ),
            Self::TaggedMeta140 => peer.write_archive(
                &flow_mcp_signal::retained_0_97::meta::Reply::Answered(output.meta_140_output()?),
            ),
            Self::TaggedMeta139 => peer.write_archive(
                &flow_mcp_signal::retained_0_96::meta::Reply::Answered(output.meta_139_output()?),
            ),
            Self::Tagged => peer.write_archive(&meta::Reply::Answered(output.clone())),
            Self::Ordinary079 | Self::TaggedOrdinary079 => {
                Err("meta output on an ordinary 0.79 connection".into())
            }
            Self::Ordinary087 => Err("meta output on an ordinary 0.87 connection".into()),
            Self::Ordinary088 | Self::TaggedOrdinary088 => {
                Err("meta output on an ordinary 0.88 connection".into())
            }
            Self::Ordinary089 | Self::TaggedOrdinary089 => {
                Err("meta output on an ordinary 0.89 connection".into())
            }
            Self::Ordinary090 | Self::TaggedOrdinary090 => {
                Err("meta output on an ordinary 0.90 connection".into())
            }
        }
    }

    fn answered_reply(
        self,
        peer: &mut UnixStream,
        input: &signal_flow::VisibleNativeInput,
    ) -> Result<(), String> {
        // The kept message names flow-ethos types, which are not the frozen
        // ones the old contracts name: it is projected field by field to the
        // old VisibleNativeInput, never restored from its archive bytes.
        match self {
            // Ordinary 0.87, 0.88 and 0.89 have no kept old Answer: an Answer
            // arrives as the current Input it is, and its reply is projected.
            Self::Direct
            | Self::Tagged
            | Self::Meta138
            | Self::Ordinary087
            | Self::Ordinary088
            | Self::TaggedOrdinary088
            | Self::Ordinary089
            | Self::TaggedOrdinary089
            | Self::Ordinary090
            | Self::TaggedOrdinary090
            | Self::Meta139
            | Self::TaggedMeta139
            | Self::Meta140
            | Self::TaggedMeta140
            | Self::Meta153
            | Self::TaggedMeta153 => Err("an old answer on a contract that has none".into()),
            Self::Ordinary079 | Self::TaggedOrdinary079 => {
                match ProjectsToOld::<signal_flow_079::VisibleNativeInput>::to_old(input) {
                    Ok(visible) => self.write_079(peer, signal_flow_079::Output::Answered(visible)),
                    Err(error) => self.refuse_079(peer, error.worded("ordinary 0.79")),
                }
            }
        }
    }
}

trait WritesOrdinary079 {
    fn write_079(
        self,
        peer: &mut UnixStream,
        output: signal_flow_079::Output,
    ) -> Result<(), String>;
    fn refuse_079(self, peer: &mut UnixStream, reason: String) -> Result<(), String>;
}

impl WritesOrdinary079 for SignalEntrance {
    fn write_079(
        self,
        peer: &mut UnixStream,
        output: signal_flow_079::Output,
    ) -> Result<(), String> {
        match self {
            Self::Ordinary079 => peer.write_archive(&output),
            Self::TaggedOrdinary079 => peer.write_archive(&ordinary_079::Reply::Answered(output)),
            _ => Err("ordinary 0.79 output on a different contract".into()),
        }
    }

    fn refuse_079(self, peer: &mut UnixStream, reason: String) -> Result<(), String> {
        self.write_079(
            peer,
            signal_flow_079::Output::Refused(signal_flow_079::Refusal::Direct(reason.clone())),
        )?;
        // The diagnostic reached the peer, not the requested reply.
        Err(reason)
    }
}

trait WritesSignalArchive {
    fn write_archive<T>(&mut self, value: &T) -> Result<(), String>
    where
        T: for<'a> rkyv::Serialize<
                rkyv::api::high::HighSerializer<
                    rkyv::util::AlignedVec,
                    rkyv::ser::allocator::ArenaHandle<'a>,
                    Error,
                >,
            >;
}

impl WritesSignalArchive for UnixStream {
    fn write_archive<T>(&mut self, value: &T) -> Result<(), String>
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

enum TaggedOrdinaryCaller {
    Bound(BoundCaller),
    CallerOnly(meta_signal_flow::CallerOnlyIdentity),
    Unknown,
}

trait ReadsTaggedOrdinaryCaller {
    fn tagged_ordinary_caller(
        &self,
        flow_id: &signal_flow::FlowId,
    ) -> Result<TaggedOrdinaryCaller, crate::store::StoreError>;
}

impl ReadsTaggedOrdinaryCaller for RunningNexus {
    fn tagged_ordinary_caller(
        &self,
        flow_id: &signal_flow::FlowId,
    ) -> Result<TaggedOrdinaryCaller, crate::store::StoreError> {
        if self.store.visitor_registration(&flow_id.0)?.is_some() {
            use crate::registering::{ObservesForeignRegistration, RegistrationPresence};
            if self.registration_presence(flow_id)? != RegistrationPresence::Visitor {
                return Ok(TaggedOrdinaryCaller::Unknown);
            }
        } else if let Some(caller) = self.store.caller_only(flow_id)? {
            return Ok(TaggedOrdinaryCaller::CallerOnly(caller));
        }
        Ok(self
            .store
            .caller_binding(flow_id)?
            .map_or(TaggedOrdinaryCaller::Unknown, TaggedOrdinaryCaller::Bound))
    }
}

pub(super) trait PreparesTaggedEntrance {
    fn prepare_tagged_ordinary(peer: &mut UnixStream) -> Result<AdmittedDispatch, String>;
    fn prepare_tagged_meta(peer: &mut UnixStream) -> Result<AdmittedDispatch, String>;
}

impl PreparesTaggedEntrance for Connection {
    fn prepare_tagged_ordinary(peer: &mut UnixStream) -> Result<AdmittedDispatch, String> {
        let ordinary::FromFlowId { flow_id, input } =
            rkyv::from_bytes::<ordinary::FromFlowId, Error>(&peer.read_frame()?)
                .map_err(|err| err.to_string())?;
        Ok(Box::new(move |mut connection, nexus| {
            match nexus.tagged_ordinary_caller(&flow_id) {
                Ok(TaggedOrdinaryCaller::Bound(origin)) => {
                    connection.serve_decoded_ordinary(nexus, input, Some(origin))
                }
                Ok(TaggedOrdinaryCaller::CallerOnly(caller)) => connection.serve_caller_only(
                    nexus,
                    crate::retained_ordinary::Arrival::Current(Box::new(input)),
                    &caller,
                ),
                Ok(TaggedOrdinaryCaller::Unknown) => connection
                    .peer
                    .write_archive(&ordinary::Reply::UnknownFlow(flow_id)),
                Err(error) => connection.entrance.ordinary_reply(
                    &mut connection.peer,
                    &signal_flow::Output::Refused(signal_flow::Refusal::Store(error.to_string())),
                ),
            }
        }))
    }

    fn prepare_tagged_meta(peer: &mut UnixStream) -> Result<AdmittedDispatch, String> {
        let meta::FromFlowId { flow_id, input } =
            rkyv::from_bytes::<meta::FromFlowId, Error>(&peer.read_frame()?)
                .map_err(|err| err.to_string())?;
        Ok(Box::new(move |mut connection, nexus| {
            match nexus
                .store
                .visitor_registration(&flow_id.0)
                .and_then(|visitor| {
                    if visitor.is_some() {
                        Ok(None)
                    } else {
                        nexus.store.caller_binding(&flow_id)
                    }
                }) {
                Ok(Some(origin)) => connection.serve_decoded_meta(nexus, input, Some(origin)),
                Ok(None) => connection
                    .peer
                    .write_archive(&meta::Reply::UnknownFlow(flow_id)),
                Err(error) => connection.entrance.meta_reply(
                    &mut connection.peer,
                    &meta_signal_flow::Output::Refused(
                        meta_signal_flow::Refused_Data::StoreRefused(
                            meta_signal_flow::StoreFailure(error.to_string()),
                        ),
                    ),
                ),
            }
        }))
    }
}

pub(super) trait PreparesOrdinary079 {
    fn prepare_direct_079(peer: &mut UnixStream) -> Result<AdmittedDispatch, String>;
    fn prepare_tagged_079(peer: &mut UnixStream) -> Result<AdmittedDispatch, String>;
    fn serve_input_079(
        self,
        nexus: &RunningNexus,
        input: signal_flow_079::Input,
        caller: Option<BoundCaller>,
    ) -> Result<(), String>;
}

impl PreparesOrdinary079 for Connection {
    fn prepare_direct_079(peer: &mut UnixStream) -> Result<AdmittedDispatch, String> {
        let frame = peer.read_frame()?;
        Ok(
            match rkyv::from_bytes::<signal_flow_079::Input, Error>(&frame) {
                Ok(input) => Box::new(move |connection, nexus| {
                    connection.serve_input_079(nexus, input, None)
                }),
                Err(error) => error.refuses_undecodable_input(),
            },
        )
    }

    fn prepare_tagged_079(peer: &mut UnixStream) -> Result<AdmittedDispatch, String> {
        let ordinary_079::FromFlowId { flow_id, input } =
            rkyv::from_bytes::<ordinary_079::FromFlowId, Error>(&peer.read_frame()?)
                .map_err(|error| error.to_string())?;
        Ok(Box::new(move |mut connection, nexus| {
            // The tagged flow id is the frozen flow-ethos's: it is projected to
            // the current one for the binding lookup, and an unbound one is
            // answered as the old id it was written.
            let current_flow_id = match flow_id.to_current() {
                Ok(current_flow_id) => current_flow_id,
                Err(error) => {
                    return connection
                        .entrance
                        .refuse_079(&mut connection.peer, error.worded("ordinary 0.79"));
                }
            };
            match nexus.tagged_ordinary_caller(&current_flow_id) {
                Ok(TaggedOrdinaryCaller::Bound(caller)) => {
                    connection.serve_input_079(nexus, input, Some(caller))
                }
                Ok(TaggedOrdinaryCaller::CallerOnly(caller)) => match input.arrival() {
                    Ok(arrival) => connection.serve_caller_only(nexus, arrival, &caller),
                    Err(error) => connection
                        .entrance
                        .refuse_079(&mut connection.peer, error.worded("ordinary 0.79")),
                },
                Ok(TaggedOrdinaryCaller::Unknown) => connection
                    .peer
                    .write_archive(&ordinary_079::Reply::UnknownFlow(flow_id)),
                Err(error) => connection.entrance.ordinary_reply(
                    &mut connection.peer,
                    &signal_flow::Output::Refused(signal_flow::Refusal::Store(error.to_string())),
                ),
            }
        }))
    }

    fn serve_input_079(
        mut self,
        nexus: &RunningNexus,
        input: signal_flow_079::Input,
        caller: Option<BoundCaller>,
    ) -> Result<(), String> {
        match input.arrival() {
            Ok(arrival) => self.serve_arrival(nexus, arrival, caller),
            Err(error) => self
                .entrance
                .refuse_079(&mut self.peer, error.worded("ordinary 0.79")),
        }
    }
}

trait RefusesOrdinary087 {
    /// The reply an ordinary 0.87 peer reads in place of one its contract has
    /// no form for: a direct refusal naming why.
    fn refuse_087(&mut self, reason: String) -> Result<(), String>;
}

impl RefusesOrdinary087 for UnixStream {
    fn refuse_087(&mut self, reason: String) -> Result<(), String> {
        self.write_archive(&signal_flow_087::Output::Refused(
            signal_flow_087::Refusal::Direct(reason.clone()),
        ))?;
        // The diagnostic reached the peer, not the requested reply.
        Err(reason)
    }
}

trait WritesOrdinary088 {
    fn write_088(
        self,
        peer: &mut UnixStream,
        output: signal_flow_088::Output,
    ) -> Result<(), String>;
    /// The reply an ordinary 0.88 peer reads in place of one its contract has
    /// no form for: a direct refusal naming why.
    fn refuse_088(self, peer: &mut UnixStream, reason: String) -> Result<(), String>;
}

impl WritesOrdinary088 for SignalEntrance {
    fn write_088(
        self,
        peer: &mut UnixStream,
        output: signal_flow_088::Output,
    ) -> Result<(), String> {
        match self {
            Self::Ordinary088 => peer.write_archive(&output),
            Self::TaggedOrdinary088 => peer.write_archive(
                &flow_mcp_signal::retained_0_95::ordinary::Reply::Answered(output),
            ),
            _ => Err("ordinary 0.88 output on a different contract".into()),
        }
    }

    fn refuse_088(self, peer: &mut UnixStream, reason: String) -> Result<(), String> {
        self.write_088(
            peer,
            signal_flow_088::Output::Refused(signal_flow_088::Refusal::Direct(reason.clone())),
        )?;
        // The diagnostic reached the peer, not the requested reply.
        Err(reason)
    }
}

trait WritesOrdinary089 {
    fn write_089(
        self,
        peer: &mut UnixStream,
        output: signal_flow_089::Output,
    ) -> Result<(), String>;
    /// The reply an ordinary 0.89 peer reads in place of one its contract has
    /// no form for: a direct refusal naming why.
    fn refuse_089(self, peer: &mut UnixStream, reason: String) -> Result<(), String>;
}

impl WritesOrdinary089 for SignalEntrance {
    fn write_089(
        self,
        peer: &mut UnixStream,
        output: signal_flow_089::Output,
    ) -> Result<(), String> {
        match self {
            Self::Ordinary089 => peer.write_archive(&output),
            Self::TaggedOrdinary089 => peer.write_archive(
                &flow_mcp_signal::retained_0_96::ordinary::Reply::Answered(output),
            ),
            _ => Err("ordinary 0.89 output on a different contract".into()),
        }
    }

    fn refuse_089(self, peer: &mut UnixStream, reason: String) -> Result<(), String> {
        self.write_089(
            peer,
            signal_flow_089::Output::Refused(signal_flow_089::Refusal::Direct(reason.clone())),
        )?;
        // The diagnostic reached the peer, not the requested reply.
        Err(reason)
    }
}

trait WritesOrdinary090 {
    fn write_090(
        self,
        peer: &mut UnixStream,
        output: signal_flow_090::Output,
    ) -> Result<(), String>;
    fn refuse_090(self, peer: &mut UnixStream, reason: String) -> Result<(), String>;
}

impl WritesOrdinary090 for SignalEntrance {
    fn write_090(
        self,
        peer: &mut UnixStream,
        output: signal_flow_090::Output,
    ) -> Result<(), String> {
        match self {
            Self::Ordinary090 => peer.write_archive(&output),
            Self::TaggedOrdinary090 => peer.write_archive(
                &flow_mcp_signal::retained_0_90::ordinary::Reply::Answered(output),
            ),
            _ => Err("ordinary 0.90 output on a different contract".into()),
        }
    }

    fn refuse_090(self, peer: &mut UnixStream, reason: String) -> Result<(), String> {
        self.write_090(
            peer,
            signal_flow_090::Output::Refused(signal_flow_090::Refusal::Direct(reason.clone())),
        )?;
        Err(reason)
    }
}

pub(super) trait PreparesOrdinary087 {
    fn prepare_direct_087(peer: &mut UnixStream) -> Result<AdmittedDispatch, String>;
}

impl PreparesOrdinary087 for Connection {
    fn prepare_direct_087(peer: &mut UnixStream) -> Result<AdmittedDispatch, String> {
        let frame = peer.read_frame()?;
        Ok(
            match rkyv::from_bytes::<signal_flow_087::Input, Error>(&frame) {
                Ok(input) => Box::new(move |mut connection, nexus| match input.current_input() {
                    Ok(input) => connection.serve_decoded_ordinary(nexus, input, None),
                    Err(reason) => connection.peer.refuse_087(reason),
                }),
                Err(error) => error.refuses_undecodable_input(),
            },
        )
    }
}

pub(super) trait PreparesOrdinary088 {
    fn prepare_direct_088(peer: &mut UnixStream) -> Result<AdmittedDispatch, String>;
}

impl PreparesOrdinary088 for Connection {
    fn prepare_direct_088(peer: &mut UnixStream) -> Result<AdmittedDispatch, String> {
        let frame = peer.read_frame()?;
        Ok(
            match rkyv::from_bytes::<signal_flow_088::Input, Error>(&frame) {
                Ok(input) => Box::new(move |mut connection, nexus| match input.current_input() {
                    Ok(input) => connection.serve_decoded_ordinary(nexus, input, None),
                    Err(reason) => connection.entrance.refuse_088(&mut connection.peer, reason),
                }),
                Err(error) => error.refuses_undecodable_input(),
            },
        )
    }
}

pub(super) trait PreparesOrdinary089 {
    fn prepare_direct_089(peer: &mut UnixStream) -> Result<AdmittedDispatch, String>;
}

pub(super) trait PreparesOrdinary090 {
    fn prepare_direct_090(peer: &mut UnixStream) -> Result<AdmittedDispatch, String>;
}

impl PreparesOrdinary090 for Connection {
    fn prepare_direct_090(peer: &mut UnixStream) -> Result<AdmittedDispatch, String> {
        let frame = peer.read_frame()?;
        Ok(
            match rkyv::from_bytes::<signal_flow_090::Input, Error>(&frame) {
                Ok(input) => Box::new(move |mut connection, nexus| match input.current_input() {
                    Ok(input) => connection.serve_decoded_ordinary(nexus, input, None),
                    Err(reason) => connection.entrance.refuse_090(&mut connection.peer, reason),
                }),
                Err(error) => error.refuses_undecodable_input(),
            },
        )
    }
}

impl PreparesOrdinary089 for Connection {
    fn prepare_direct_089(peer: &mut UnixStream) -> Result<AdmittedDispatch, String> {
        let frame = peer.read_frame()?;
        Ok(
            match rkyv::from_bytes::<signal_flow_089::Input, Error>(&frame) {
                Ok(input) => Box::new(move |mut connection, nexus| match input.current_input() {
                    Ok(input) => connection.serve_decoded_ordinary(nexus, input, None),
                    Err(reason) => connection.entrance.refuse_089(&mut connection.peer, reason),
                }),
                Err(error) => error.refuses_undecodable_input(),
            },
        )
    }
}

pub(super) trait PreparesTaggedFlow095 {
    fn prepare_tagged_088(peer: &mut UnixStream) -> Result<AdmittedDispatch, String>;
}

impl PreparesTaggedFlow095 for Connection {
    /// The ordinary request Flow 0.95's flow-mcp wrote: the FlowId, which is
    /// the same bytes in the frozen flow-ethos, and a 0.88 Input whose names
    /// are read as the current Faculty.
    fn prepare_tagged_088(peer: &mut UnixStream) -> Result<AdmittedDispatch, String> {
        use flow_mcp_signal::retained_0_95::ordinary::{FromFlowId, Reply};
        let FromFlowId { flow_id, input } =
            rkyv::from_bytes::<FromFlowId, Error>(&peer.read_frame()?)
                .map_err(|error| error.to_string())?;
        Ok(Box::new(move |mut connection, nexus| {
            match nexus.tagged_ordinary_caller(&flow_id) {
                Ok(TaggedOrdinaryCaller::Bound(caller)) => match input.current_input() {
                    Ok(input) => connection.serve_decoded_ordinary(nexus, input, Some(caller)),
                    Err(reason) => connection.entrance.refuse_088(&mut connection.peer, reason),
                },
                Ok(TaggedOrdinaryCaller::CallerOnly(caller)) => match input.current_input() {
                    Ok(input) => connection.serve_caller_only(
                        nexus,
                        crate::retained_ordinary::Arrival::Current(Box::new(input)),
                        &caller,
                    ),
                    Err(reason) => connection.entrance.refuse_088(&mut connection.peer, reason),
                },
                Ok(TaggedOrdinaryCaller::Unknown) => {
                    connection.peer.write_archive(&Reply::UnknownFlow(flow_id))
                }
                Err(error) => connection.entrance.ordinary_reply(
                    &mut connection.peer,
                    &signal_flow::Output::Refused(signal_flow::Refusal::Store(error.to_string())),
                ),
            }
        }))
    }
}

pub(super) trait PreparesTaggedFlow096 {
    fn prepare_tagged_089(peer: &mut UnixStream) -> Result<AdmittedDispatch, String>;
    fn prepare_tagged_meta_139(peer: &mut UnixStream) -> Result<AdmittedDispatch, String>;
}

pub(super) trait PreparesTaggedFlow090 {
    fn prepare_tagged_090(peer: &mut UnixStream) -> Result<AdmittedDispatch, String>;
}

impl PreparesTaggedFlow090 for Connection {
    fn prepare_tagged_090(peer: &mut UnixStream) -> Result<AdmittedDispatch, String> {
        use flow_mcp_signal::retained_0_90::ordinary::{FromFlowId, Reply};
        let FromFlowId { flow_id, input } =
            rkyv::from_bytes::<FromFlowId, Error>(&peer.read_frame()?)
                .map_err(|error| error.to_string())?;
        Ok(Box::new(move |mut connection, nexus| {
            match nexus.tagged_ordinary_caller(&flow_id) {
                Ok(TaggedOrdinaryCaller::Bound(caller)) => match input.current_input() {
                    Ok(input) => connection.serve_decoded_ordinary(nexus, input, Some(caller)),
                    Err(reason) => connection.entrance.refuse_090(&mut connection.peer, reason),
                },
                Ok(TaggedOrdinaryCaller::CallerOnly(caller)) => match input.current_input() {
                    Ok(input) => connection.serve_caller_only(
                        nexus,
                        crate::retained_ordinary::Arrival::Current(Box::new(input)),
                        &caller,
                    ),
                    Err(reason) => connection.entrance.refuse_090(&mut connection.peer, reason),
                },
                Ok(TaggedOrdinaryCaller::Unknown) => {
                    connection.peer.write_archive(&Reply::UnknownFlow(flow_id))
                }
                Err(error) => connection.entrance.ordinary_reply(
                    &mut connection.peer,
                    &signal_flow::Output::Refused(signal_flow::Refusal::Store(error.to_string())),
                ),
            }
        }))
    }
}

impl PreparesTaggedFlow096 for Connection {
    /// The ordinary request Flow 0.96's flow-mcp wrote: the FlowId and a 0.89
    /// Input, which is a current request.
    fn prepare_tagged_089(peer: &mut UnixStream) -> Result<AdmittedDispatch, String> {
        use flow_mcp_signal::retained_0_96::ordinary::{FromFlowId, Reply};
        let FromFlowId { flow_id, input } =
            rkyv::from_bytes::<FromFlowId, Error>(&peer.read_frame()?)
                .map_err(|error| error.to_string())?;
        Ok(Box::new(move |mut connection, nexus| {
            match nexus.tagged_ordinary_caller(&flow_id) {
                Ok(TaggedOrdinaryCaller::Bound(caller)) => match input.current_input() {
                    Ok(input) => connection.serve_decoded_ordinary(nexus, input, Some(caller)),
                    Err(reason) => connection.entrance.refuse_089(&mut connection.peer, reason),
                },
                Ok(TaggedOrdinaryCaller::CallerOnly(caller)) => match input.current_input() {
                    Ok(input) => connection.serve_caller_only(
                        nexus,
                        crate::retained_ordinary::Arrival::Current(Box::new(input)),
                        &caller,
                    ),
                    Err(reason) => connection.entrance.refuse_089(&mut connection.peer, reason),
                },
                Ok(TaggedOrdinaryCaller::Unknown) => {
                    connection.peer.write_archive(&Reply::UnknownFlow(flow_id))
                }
                Err(error) => connection.entrance.ordinary_reply(
                    &mut connection.peer,
                    &signal_flow::Output::Refused(signal_flow::Refusal::Store(error.to_string())),
                ),
            }
        }))
    }

    /// The meta request Flow 0.96's flow-mcp wrote: the FlowId and a 0.139
    /// Input.
    fn prepare_tagged_meta_139(peer: &mut UnixStream) -> Result<AdmittedDispatch, String> {
        use flow_mcp_signal::retained_0_96::meta::{FromFlowId, Reply};
        let FromFlowId { flow_id, input } =
            rkyv::from_bytes::<FromFlowId, Error>(&peer.read_frame()?)
                .map_err(|error| error.to_string())?;
        Ok(Box::new(move |mut connection, nexus| {
            match nexus
                .store
                .visitor_registration(&flow_id.0)
                .and_then(|visitor| {
                    if visitor.is_some() {
                        Ok(None)
                    } else {
                        nexus.store.caller_binding(&flow_id)
                    }
                }) {
                Ok(Some(origin)) => connection.serve_retained_meta(nexus, input, Some(origin)),
                Ok(None) => connection.peer.write_archive(&Reply::UnknownFlow(flow_id)),
                Err(error) => connection.entrance.meta_reply(
                    &mut connection.peer,
                    &meta_signal_flow::Output::Refused(
                        meta_signal_flow::Refused_Data::StoreRefused(
                            meta_signal_flow::StoreFailure(error.to_string()),
                        ),
                    ),
                ),
            }
        }))
    }
}

pub(super) trait PreparesTaggedMeta140 {
    fn prepare_tagged_meta_140(peer: &mut UnixStream) -> Result<AdmittedDispatch, String>;
}

impl PreparesTaggedMeta140 for Connection {
    /// The meta request Flow 0.97's flow-mcp wrote: the FlowId and a 0.140
    /// Input.
    fn prepare_tagged_meta_140(peer: &mut UnixStream) -> Result<AdmittedDispatch, String> {
        use flow_mcp_signal::retained_0_97::meta::{FromFlowId, Reply};
        let FromFlowId { flow_id, input } =
            rkyv::from_bytes::<FromFlowId, Error>(&peer.read_frame()?)
                .map_err(|error| error.to_string())?;
        Ok(Box::new(move |mut connection, nexus| {
            match nexus
                .store
                .visitor_registration(&flow_id.0)
                .and_then(|visitor| {
                    if visitor.is_some() {
                        Ok(None)
                    } else {
                        nexus.store.caller_binding(&flow_id)
                    }
                }) {
                Ok(Some(origin)) => connection.serve_retained_meta(nexus, input, Some(origin)),
                Ok(None) => connection.peer.write_archive(&Reply::UnknownFlow(flow_id)),
                Err(error) => connection.entrance.meta_reply(
                    &mut connection.peer,
                    &meta_signal_flow::Output::Refused(
                        meta_signal_flow::Refused_Data::StoreRefused(
                            meta_signal_flow::StoreFailure(error.to_string()),
                        ),
                    ),
                ),
            }
        }))
    }
}

pub(super) trait ReadsRetainedMeta: Sized {
    fn read_retained(frame: &[u8]) -> Result<Self, String>;
    fn is_retired_reset(&self) -> bool;
    fn project_retained(&self) -> Result<meta_signal_flow::Input, String>;
}

macro_rules! retained_meta_input {
    ($input:ty) => {
        impl ReadsRetainedMeta for $input {
            fn read_retained(frame: &[u8]) -> Result<Self, String> {
                rkyv::from_bytes::<Self, Error>(frame).map_err(|error| error.to_string())
            }
            fn is_retired_reset(&self) -> bool {
                matches!(self, Self::Restart(_))
            }
            fn project_retained(&self) -> Result<meta_signal_flow::Input, String> {
                self.current_input()
            }
        }
    };
}

retained_meta_input!(meta_signal_flow_138::Input);
retained_meta_input!(meta_signal_flow_139::Input);
retained_meta_input!(meta_signal_flow_140::Input);
retained_meta_input!(meta_signal_flow_153::Input);

pub(super) trait PreparesRetainedMeta {
    fn prepare_direct_retained_meta<T: ReadsRetainedMeta + Send + 'static>(
        peer: &mut UnixStream,
    ) -> Result<AdmittedDispatch, String>;
    fn serve_retained_meta(
        self,
        nexus: &RunningNexus,
        input: impl ReadsRetainedMeta,
        origin: Option<BoundCaller>,
    ) -> Result<(), String>;
}

impl PreparesRetainedMeta for Connection {
    fn prepare_direct_retained_meta<T: ReadsRetainedMeta + Send + 'static>(
        peer: &mut UnixStream,
    ) -> Result<AdmittedDispatch, String> {
        let input = T::read_retained(&peer.read_frame()?)?;
        Ok(Box::new(move |connection, nexus| {
            connection.serve_retained_meta(nexus, input, None)
        }))
    }

    fn serve_retained_meta(
        mut self,
        nexus: &RunningNexus,
        input: impl ReadsRetainedMeta,
        origin: Option<BoundCaller>,
    ) -> Result<(), String> {
        if input.is_retired_reset() {
            return self.entrance.meta_reply(
                &mut self.peer,
                &meta_signal_flow::Output::OrdinaryRefused(signal_flow::Refusal::Direct(
                    "Restart is retired; use HarnessReset".into(),
                )),
            );
        }
        self.serve_decoded_meta(nexus, input.project_retained()?, origin)
    }
}

pub(super) trait PreparesTaggedMeta153 {
    fn prepare_tagged_meta_153(peer: &mut UnixStream) -> Result<AdmittedDispatch, String>;
}

impl PreparesTaggedMeta153 for Connection {
    fn prepare_tagged_meta_153(peer: &mut UnixStream) -> Result<AdmittedDispatch, String> {
        use flow_mcp_signal::retained_meta_0_153::meta::{FromFlowId, Reply};
        let FromFlowId { flow_id, input } =
            rkyv::from_bytes::<FromFlowId, Error>(&peer.read_frame()?)
                .map_err(|error| error.to_string())?;
        Ok(Box::new(move |mut connection, nexus| {
            match nexus
                .store
                .visitor_registration(&flow_id.0)
                .and_then(|visitor| {
                    if visitor.is_some() {
                        Ok(None)
                    } else {
                        nexus.store.caller_binding(&flow_id)
                    }
                }) {
                Ok(Some(origin)) => connection.serve_retained_meta(nexus, input, Some(origin)),
                Ok(None) => connection.peer.write_archive(&Reply::UnknownFlow(flow_id)),
                Err(error) => connection.entrance.meta_reply(
                    &mut connection.peer,
                    &meta_signal_flow::Output::Refused(
                        meta_signal_flow::Refused_Data::StoreRefused(
                            meta_signal_flow::StoreFailure(error.to_string()),
                        ),
                    ),
                ),
            }
        }))
    }
}
