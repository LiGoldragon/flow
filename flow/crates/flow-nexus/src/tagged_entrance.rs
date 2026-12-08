//! The additional Signal entrances. A greeting has already selected one
//! of these; neither request is probed as a legacy Input, or vice versa.

use crate::caller::IdentifiesPeer;
use crate::connection_adapter::AdaptsDecodedConnection;
use crate::incumbent_meta::EncodesIncumbentReply;
use crate::ordinary_076::{self, ProjectsOldInput, ProjectsOldOutput};
use crate::ordinary_079::{self, ProjectsInput079, ProjectsOutput079};
use crate::ordinary_081::{self, ProjectsOutput081, ReadsInput081};
use crate::ordinary_087::{ProjectsOutput087, ReadsInput087};
use crate::ordinary_088::{ProjectsOutput088, ReadsInput088};
use crate::retained_meta_118::EncodesMeta118Reply;
use crate::retained_meta_138::{EncodesMeta138Reply, ProjectsMeta138Output, ReadsMeta138Input};
use crate::retained_ordinary::{ProjectsToCurrent, ProjectsToOld, WordsProjectionFailure};
use crate::store::caller_only::RecognizesCallerOnly;
use crate::store::metaflow::BoundCaller;
use crate::store::metaflow::ReadsCallerBinding;
use crate::store::registration::RecordsRegistration;
use crate::undecodable::ReadsOrdinaryFrames;
use crate::{CarriesSignalFrames, Connection, RunningNexus};
use flow_mcp_signal::{meta, ordinary};
use rkyv::rancor::Error;
use signal_flow_076 as old;
use std::collections::HashSet;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum SignalEntrance {
    Direct,
    Tagged,
    IncumbentMeta,
    Meta118,
    Meta138,
    Ordinary076,
    TaggedOrdinary076,
    Ordinary079,
    TaggedOrdinary079,
    Ordinary081,
    TaggedOrdinary081,
    Ordinary087,
    Ordinary088,
    /// The tagged request Flow 0.95's flow-mcp wrote for the ordinary Signal.
    TaggedOrdinary088,
    /// The tagged request Flow 0.95's flow-mcp wrote for the meta Signal.
    TaggedMeta138,
}

impl SignalEntrance {
    /// An entrance kept for a client of an earlier contract: every one but
    /// the current contract's, direct or tagged.
    pub(super) fn retained(&self) -> bool {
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
        )
    }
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
            Self::IncumbentMeta | Self::Meta118 | Self::Meta138 | Self::TaggedMeta138 => {
                Err("ordinary output on a meta connection".into())
            }
            Self::Tagged => peer.write_archive(&ordinary::Reply::Answered(output.clone())),
            Self::Ordinary076 | Self::TaggedOrdinary076 => match output.old_output() {
                Ok(output) => self.write_076(peer, output),
                Err(error) => self.refuse_076(peer, error.worded("ordinary 0.76")),
            },
            Self::Ordinary079 | Self::TaggedOrdinary079 => match output.output_079() {
                Ok(output) => self.write_079(peer, output),
                Err(error) => self.refuse_079(peer, error.worded("ordinary 0.79")),
            },
            Self::Ordinary081 | Self::TaggedOrdinary081 => match output.output_081() {
                Ok(output) => self.write_081(peer, output),
                Err(reason) => self.refuse_081(peer, reason),
            },
            Self::Ordinary087 => match output.output_087() {
                Ok(output) => peer.write_archive(&output),
                Err(reason) => refuse_087(peer, reason),
            },
            Self::Ordinary088 | Self::TaggedOrdinary088 => match output.output_088() {
                Ok(output) => self.write_088(peer, output),
                Err(reason) => self.refuse_088(peer, reason),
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
            Self::IncumbentMeta => peer.write_frame(&output.incumbent_reply()?),
            Self::Meta118 => peer.write_frame(&output.meta_118_reply()?),
            Self::Meta138 => peer.write_frame(&output.meta_138_reply()?),
            Self::TaggedMeta138 => peer.write_archive(
                &flow_mcp_signal::retained_0_95::meta::Reply::Answered(output.meta_138_output()?),
            ),
            Self::Tagged => peer.write_archive(&meta::Reply::Answered(output.clone())),
            Self::Ordinary076 | Self::TaggedOrdinary076 => {
                Err("meta output on an ordinary 0.76 connection".into())
            }
            Self::Ordinary079 | Self::TaggedOrdinary079 => {
                Err("meta output on an ordinary 0.79 connection".into())
            }
            Self::Ordinary081 | Self::TaggedOrdinary081 => {
                Err("meta output on an ordinary 0.81 connection".into())
            }
            Self::Ordinary087 => Err("meta output on an ordinary 0.87 connection".into()),
            Self::Ordinary088 | Self::TaggedOrdinary088 => {
                Err("meta output on an ordinary 0.88 connection".into())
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
            // Ordinary 0.81, 0.87 and 0.88 have no kept old Answer: an Answer
            // arrives as the current Input it is, and its reply is projected.
            Self::Direct
            | Self::Tagged
            | Self::IncumbentMeta
            | Self::Meta118
            | Self::Meta138
            | Self::Ordinary081
            | Self::TaggedOrdinary081
            | Self::Ordinary087
            | Self::Ordinary088
            | Self::TaggedOrdinary088
            | Self::TaggedMeta138 => Err("an old answer on a contract that has none".into()),
            Self::Ordinary076 | Self::TaggedOrdinary076 => {
                match ProjectsToOld::<old::VisibleNativeInput>::to_old(input) {
                    Ok(visible) => self.write_076(peer, old::Output::Answered(visible)),
                    Err(error) => self.refuse_076(peer, error.worded("ordinary 0.76")),
                }
            }
            Self::Ordinary079 | Self::TaggedOrdinary079 => {
                match ProjectsToOld::<signal_flow_079::VisibleNativeInput>::to_old(input) {
                    Ok(visible) => self.write_079(peer, signal_flow_079::Output::Answered(visible)),
                    Err(error) => self.refuse_079(peer, error.worded("ordinary 0.79")),
                }
            }
        }
    }
}

trait WritesOrdinary076 {
    fn write_076(self, peer: &mut UnixStream, output: old::Output) -> Result<(), String>;
    fn refuse_076(self, peer: &mut UnixStream, reason: String) -> Result<(), String>;
}

impl WritesOrdinary076 for SignalEntrance {
    fn write_076(self, peer: &mut UnixStream, output: old::Output) -> Result<(), String> {
        match self {
            Self::Ordinary076 => peer.write_archive(&output),
            Self::TaggedOrdinary076 => peer.write_archive(&ordinary_076::Reply::Answered(output)),
            _ => Err("ordinary 0.76 output on a different contract".into()),
        }
    }

    fn refuse_076(self, peer: &mut UnixStream, reason: String) -> Result<(), String> {
        self.write_076(
            peer,
            old::Output::Refused(old::Refusal::Direct(reason.clone())),
        )?;
        // The diagnostic reached the peer, not the requested reply. In
        // particular it cannot admit Report's after-successful-write work.
        Err(reason)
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

trait WritesOrdinary081 {
    fn write_081(
        self,
        peer: &mut UnixStream,
        output: signal_flow_081::Output,
    ) -> Result<(), String>;
    fn refuse_081(self, peer: &mut UnixStream, reason: String) -> Result<(), String>;
}

impl WritesOrdinary081 for SignalEntrance {
    fn write_081(
        self,
        peer: &mut UnixStream,
        output: signal_flow_081::Output,
    ) -> Result<(), String> {
        match self {
            Self::Ordinary081 => peer.write_archive(&output),
            Self::TaggedOrdinary081 => peer.write_archive(&ordinary_081::Reply::Answered(output)),
            _ => Err("ordinary 0.81 output on a different contract".into()),
        }
    }

    fn refuse_081(self, peer: &mut UnixStream, reason: String) -> Result<(), String> {
        self.write_081(
            peer,
            signal_flow_081::Output::Refused(signal_flow_081::Refusal::Direct(reason.clone())),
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

pub(super) trait ServesTaggedEntrance {
    fn serve_tagged_ordinary(self, nexus: &RunningNexus) -> Result<(), String>;
    fn serve_tagged_meta(self, nexus: &RunningNexus) -> Result<(), String>;
}

impl ServesTaggedEntrance for Connection {
    fn serve_tagged_ordinary(mut self, nexus: &RunningNexus) -> Result<(), String> {
        let ordinary::FromFlowId { flow_id, input } =
            rkyv::from_bytes::<ordinary::FromFlowId, Error>(&self.peer.read_frame()?)
                .map_err(|err| err.to_string())?;
        match nexus.tagged_ordinary_caller(&flow_id) {
            Ok(TaggedOrdinaryCaller::Bound(origin)) => {
                self.serve_decoded_ordinary(nexus, input, Some(origin))
            }
            Ok(TaggedOrdinaryCaller::CallerOnly(caller)) => self.serve_caller_only(
                nexus,
                crate::retained_ordinary::Arrival::Current(Box::new(input)),
                &caller,
            ),
            Ok(TaggedOrdinaryCaller::Unknown) => self
                .peer
                .write_archive(&ordinary::Reply::UnknownFlow(flow_id)),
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
            Ok(Some(origin)) => self.serve_decoded_meta(nexus, input, Some(origin)),
            Ok(None) => self.peer.write_archive(&meta::Reply::UnknownFlow(flow_id)),
            Err(error) => self.entrance.meta_reply(
                &mut self.peer,
                &meta_signal_flow::Output::Refused(meta_signal_flow::Refused_Data::StoreRefused(
                    meta_signal_flow::StoreFailure(error.to_string()),
                )),
            ),
        }
    }
}

pub(super) trait ServesOrdinary076 {
    fn serve_direct_076(self, nexus: &RunningNexus) -> Result<(), String>;
    fn serve_tagged_076(self, nexus: &RunningNexus) -> Result<(), String>;
    fn serve_input_076(
        self,
        nexus: &RunningNexus,
        input: old::Input,
        caller: Option<BoundCaller>,
    ) -> Result<(), String>;
}

impl ServesOrdinary076 for Connection {
    fn serve_direct_076(mut self, nexus: &RunningNexus) -> Result<(), String> {
        let frame = self.peer.read_frame()?;
        match rkyv::from_bytes::<old::Input, Error>(&frame) {
            Ok(input) => self.serve_input_076(nexus, input, None),
            Err(error) => {
                let refusal =
                    nexus.refused_input(error, self.process.as_ref(), self.peer.peer_process());
                self.entrance.ordinary_reply(&mut self.peer, &refusal)
            }
        }
    }

    fn serve_tagged_076(mut self, nexus: &RunningNexus) -> Result<(), String> {
        let ordinary_076::FromFlowId { flow_id, input } =
            rkyv::from_bytes::<ordinary_076::FromFlowId, Error>(&self.peer.read_frame()?)
                .map_err(|error| error.to_string())?;
        // The tagged flow id is the frozen flow-ethos's: it is projected to
        // the current one for the binding lookup, and an unbound one is
        // answered as the old id it was written.
        let current_flow_id = match flow_id.to_current() {
            Ok(current_flow_id) => current_flow_id,
            Err(error) => {
                return self
                    .entrance
                    .refuse_076(&mut self.peer, error.worded("ordinary 0.76"));
            }
        };
        match nexus.tagged_ordinary_caller(&current_flow_id) {
            Ok(TaggedOrdinaryCaller::Bound(caller)) => {
                self.serve_input_076(nexus, input, Some(caller))
            }
            Ok(TaggedOrdinaryCaller::CallerOnly(caller)) => match input.arrival() {
                Ok(arrival) => self.serve_caller_only(nexus, arrival, &caller),
                Err(error) => self
                    .entrance
                    .refuse_076(&mut self.peer, error.worded("ordinary 0.76")),
            },
            Ok(TaggedOrdinaryCaller::Unknown) => self
                .peer
                .write_archive(&ordinary_076::Reply::UnknownFlow(flow_id)),
            Err(error) => self.entrance.ordinary_reply(
                &mut self.peer,
                &signal_flow::Output::Refused(signal_flow::Refusal::Store(error.to_string())),
            ),
        }
    }

    fn serve_input_076(
        mut self,
        nexus: &RunningNexus,
        input: old::Input,
        caller: Option<BoundCaller>,
    ) -> Result<(), String> {
        match input.arrival() {
            Ok(arrival) => self.serve_arrival(nexus, arrival, caller),
            Err(error) => self
                .entrance
                .refuse_076(&mut self.peer, error.worded("ordinary 0.76")),
        }
    }
}

pub(super) trait ServesOrdinary079 {
    fn serve_direct_079(self, nexus: &RunningNexus) -> Result<(), String>;
    fn serve_tagged_079(self, nexus: &RunningNexus) -> Result<(), String>;
    fn serve_input_079(
        self,
        nexus: &RunningNexus,
        input: signal_flow_079::Input,
        caller: Option<BoundCaller>,
    ) -> Result<(), String>;
}

impl ServesOrdinary079 for Connection {
    fn serve_direct_079(mut self, nexus: &RunningNexus) -> Result<(), String> {
        let frame = self.peer.read_frame()?;
        match rkyv::from_bytes::<signal_flow_079::Input, Error>(&frame) {
            Ok(input) => self.serve_input_079(nexus, input, None),
            Err(error) => {
                let refusal =
                    nexus.refused_input(error, self.process.as_ref(), self.peer.peer_process());
                self.entrance.ordinary_reply(&mut self.peer, &refusal)
            }
        }
    }

    fn serve_tagged_079(mut self, nexus: &RunningNexus) -> Result<(), String> {
        let ordinary_079::FromFlowId { flow_id, input } =
            rkyv::from_bytes::<ordinary_079::FromFlowId, Error>(&self.peer.read_frame()?)
                .map_err(|error| error.to_string())?;
        // The tagged flow id is the frozen flow-ethos's: it is projected to
        // the current one for the binding lookup, and an unbound one is
        // answered as the old id it was written.
        let current_flow_id = match flow_id.to_current() {
            Ok(current_flow_id) => current_flow_id,
            Err(error) => {
                return self
                    .entrance
                    .refuse_079(&mut self.peer, error.worded("ordinary 0.79"));
            }
        };
        match nexus.tagged_ordinary_caller(&current_flow_id) {
            Ok(TaggedOrdinaryCaller::Bound(caller)) => {
                self.serve_input_079(nexus, input, Some(caller))
            }
            Ok(TaggedOrdinaryCaller::CallerOnly(caller)) => match input.arrival() {
                Ok(arrival) => self.serve_caller_only(nexus, arrival, &caller),
                Err(error) => self
                    .entrance
                    .refuse_079(&mut self.peer, error.worded("ordinary 0.79")),
            },
            Ok(TaggedOrdinaryCaller::Unknown) => self
                .peer
                .write_archive(&ordinary_079::Reply::UnknownFlow(flow_id)),
            Err(error) => self.entrance.ordinary_reply(
                &mut self.peer,
                &signal_flow::Output::Refused(signal_flow::Refusal::Store(error.to_string())),
            ),
        }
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

pub(super) trait ServesOrdinary081 {
    fn serve_direct_081(self, nexus: &RunningNexus) -> Result<(), String>;
    fn serve_tagged_081(self, nexus: &RunningNexus) -> Result<(), String>;
    fn serve_input_081(
        self,
        nexus: &RunningNexus,
        input: signal_flow_081::Input,
        caller: Option<BoundCaller>,
    ) -> Result<(), String>;
}

impl ServesOrdinary081 for Connection {
    fn serve_direct_081(mut self, nexus: &RunningNexus) -> Result<(), String> {
        let frame = self.peer.read_frame()?;
        match rkyv::from_bytes::<signal_flow_081::Input, Error>(&frame) {
            Ok(input) => self.serve_input_081(nexus, input, None),
            Err(error) => {
                let refusal =
                    nexus.refused_input(error, self.process.as_ref(), self.peer.peer_process());
                self.entrance.ordinary_reply(&mut self.peer, &refusal)
            }
        }
    }

    fn serve_tagged_081(mut self, nexus: &RunningNexus) -> Result<(), String> {
        // The tagged flow id is this Nexus's flow-ethos FlowId: it is looked
        // up as it was written.
        let ordinary_081::FromFlowId { flow_id, input } =
            rkyv::from_bytes::<ordinary_081::FromFlowId, Error>(&self.peer.read_frame()?)
                .map_err(|error| error.to_string())?;
        match nexus.tagged_ordinary_caller(&flow_id) {
            Ok(TaggedOrdinaryCaller::Bound(caller)) => {
                self.serve_input_081(nexus, input, Some(caller))
            }
            Ok(TaggedOrdinaryCaller::CallerOnly(caller)) => match input.current_input() {
                Ok(input) => self.serve_caller_only(
                    nexus,
                    crate::retained_ordinary::Arrival::Current(Box::new(input)),
                    &caller,
                ),
                Err(reason) => self.entrance.refuse_081(&mut self.peer, reason),
            },
            Ok(TaggedOrdinaryCaller::Unknown) => self
                .peer
                .write_archive(&ordinary_081::Reply::UnknownFlow(flow_id)),
            Err(error) => self.entrance.ordinary_reply(
                &mut self.peer,
                &signal_flow::Output::Refused(signal_flow::Refusal::Store(error.to_string())),
            ),
        }
    }

    fn serve_input_081(
        mut self,
        nexus: &RunningNexus,
        input: signal_flow_081::Input,
        caller: Option<BoundCaller>,
    ) -> Result<(), String> {
        match input.current_input() {
            Ok(input) => self.serve_decoded_ordinary(nexus, input, caller),
            Err(reason) => self.entrance.refuse_081(&mut self.peer, reason),
        }
    }
}

/// The reply an ordinary 0.87 peer reads in place of one its contract has no
/// form for: a direct refusal naming why.
fn refuse_087(peer: &mut UnixStream, reason: String) -> Result<(), String> {
    peer.write_archive(&signal_flow_087::Output::Refused(
        signal_flow_087::Refusal::Direct(reason.clone()),
    ))?;
    // The diagnostic reached the peer, not the requested reply.
    Err(reason)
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

pub(super) trait ServesOrdinary087 {
    fn serve_direct_087(self, nexus: &RunningNexus) -> Result<(), String>;
}

impl ServesOrdinary087 for Connection {
    fn serve_direct_087(mut self, nexus: &RunningNexus) -> Result<(), String> {
        let frame = self.peer.read_frame()?;
        match rkyv::from_bytes::<signal_flow_087::Input, Error>(&frame) {
            Ok(input) => match input.current_input() {
                Ok(input) => self.serve_decoded_ordinary(nexus, input, None),
                Err(reason) => refuse_087(&mut self.peer, reason),
            },
            Err(error) => {
                let refusal =
                    nexus.refused_input(error, self.process.as_ref(), self.peer.peer_process());
                self.entrance.ordinary_reply(&mut self.peer, &refusal)
            }
        }
    }
}

pub(super) trait ServesOrdinary088 {
    fn serve_direct_088(self, nexus: &RunningNexus) -> Result<(), String>;
}

impl ServesOrdinary088 for Connection {
    fn serve_direct_088(mut self, nexus: &RunningNexus) -> Result<(), String> {
        let frame = self.peer.read_frame()?;
        match rkyv::from_bytes::<signal_flow_088::Input, Error>(&frame) {
            Ok(input) => match input.current_input() {
                Ok(input) => self.serve_decoded_ordinary(nexus, input, None),
                Err(reason) => self.entrance.refuse_088(&mut self.peer, reason),
            },
            Err(error) => {
                let refusal =
                    nexus.refused_input(error, self.process.as_ref(), self.peer.peer_process());
                self.entrance.ordinary_reply(&mut self.peer, &refusal)
            }
        }
    }
}

pub(super) trait ServesTaggedFlow095 {
    fn serve_tagged_088(self, nexus: &RunningNexus) -> Result<(), String>;
    fn serve_tagged_meta_138(self, nexus: &RunningNexus) -> Result<(), String>;
}

impl ServesTaggedFlow095 for Connection {
    /// The ordinary request Flow 0.95's flow-mcp wrote: the FlowId, which is
    /// the same bytes in the frozen flow-ethos, and a 0.88 Input whose names
    /// are read as the current Faculty.
    fn serve_tagged_088(mut self, nexus: &RunningNexus) -> Result<(), String> {
        use flow_mcp_signal::retained_0_95::ordinary::{FromFlowId, Reply};
        let FromFlowId { flow_id, input } =
            rkyv::from_bytes::<FromFlowId, Error>(&self.peer.read_frame()?)
                .map_err(|error| error.to_string())?;
        match nexus.tagged_ordinary_caller(&flow_id) {
            Ok(TaggedOrdinaryCaller::Bound(caller)) => match input.current_input() {
                Ok(input) => self.serve_decoded_ordinary(nexus, input, Some(caller)),
                Err(reason) => self.entrance.refuse_088(&mut self.peer, reason),
            },
            Ok(TaggedOrdinaryCaller::CallerOnly(caller)) => match input.current_input() {
                Ok(input) => self.serve_caller_only(
                    nexus,
                    crate::retained_ordinary::Arrival::Current(Box::new(input)),
                    &caller,
                ),
                Err(reason) => self.entrance.refuse_088(&mut self.peer, reason),
            },
            Ok(TaggedOrdinaryCaller::Unknown) => {
                self.peer.write_archive(&Reply::UnknownFlow(flow_id))
            }
            Err(error) => self.entrance.ordinary_reply(
                &mut self.peer,
                &signal_flow::Output::Refused(signal_flow::Refusal::Store(error.to_string())),
            ),
        }
    }

    /// The meta request Flow 0.95's flow-mcp wrote: the FlowId and a 0.138
    /// Input, whose names are read as the current Faculty.
    fn serve_tagged_meta_138(mut self, nexus: &RunningNexus) -> Result<(), String> {
        use flow_mcp_signal::retained_0_95::meta::{FromFlowId, Reply};
        let FromFlowId { flow_id, input } =
            rkyv::from_bytes::<FromFlowId, Error>(&self.peer.read_frame()?)
                .map_err(|error| error.to_string())?;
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
            Ok(Some(origin)) => {
                self.serve_decoded_meta(nexus, input.current_input()?, Some(origin))
            }
            Ok(None) => self.peer.write_archive(&Reply::UnknownFlow(flow_id)),
            Err(error) => self.entrance.meta_reply(
                &mut self.peer,
                &meta_signal_flow::Output::Refused(meta_signal_flow::Refused_Data::StoreRefused(
                    meta_signal_flow::StoreFailure(error.to_string()),
                )),
            ),
        }
    }
}

#[cfg(test)]
mod ordinary_076_tests {
    use super::*;

    #[test]
    fn an_unrepresentable_old_reply_writes_a_refusal_but_does_not_report_success() {
        for entrance in [
            SignalEntrance::Ordinary076,
            SignalEntrance::TaggedOrdinary076,
        ] {
            let (mut server, mut client) = UnixStream::pair().unwrap();
            let failed = entrance
                .ordinary_reply(&mut server, &signal_flow::Output::SentSeveral(Vec::new()))
                .unwrap_err();
            let frame = client.read_frame().unwrap();
            let response = match entrance {
                SignalEntrance::Ordinary076 => {
                    rkyv::from_bytes::<old::Output, Error>(&frame).unwrap()
                }
                SignalEntrance::TaggedOrdinary076 => {
                    let ordinary_076::Reply::Answered(output) =
                        rkyv::from_bytes::<ordinary_076::Reply, Error>(&frame).unwrap()
                    else {
                        panic!("expected the old nested refusal");
                    };
                    output
                }
                _ => unreachable!(),
            };
            assert_eq!(response, old::Output::Refused(old::Refusal::Direct(failed)));
        }
    }
}
