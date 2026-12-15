//! Flow Nexus dispatches typed ordinary and privileged Signal requests.
// signal-flow 64's CompositionRefusal carries RecoveryPredecessorMismatch
// whole, two Addresses and three FlowIds, as the contract spells it: every
// error that holds a CompositionRefusal (CompositionError, an operation's
// Failed) is that wide, and is returned as it is.
#![allow(clippy::result_large_err)]

use crate::assignment_authority::OrdersAssignmentEffects;
use crate::store::ManagesMetaflowState;
use crate::store::ReadsFlowMemory;
use crate::store::context::RecordsContextSize;
use crate::store::current_seat::RecordsCurrentSeats;
use crate::store::force_assign::PlacesForcedSeats;
use crate::store::send_outcome::RecordsSendOutcomes;
// The generated roots name this crate's types by its name: Operation names
// the Memory root's `flow_nexus::LaunchOutcome`, and Memory the starter's
// `flow_nexus::LaunchedRecord`.
extern crate self as flow_nexus;
use crate::claude::ProjectsClaudeReadiness;
use crate::codex::{BuildsCodexEndpoints, SelectsCodexEndpoint};
// Curriculum's wire, named as the starter's Ethos names it.
pub use crate::generated::memory::{
    LaunchOutcome, PendingHandover, PendingReap, Replacement, SeatBirth, SupersededHandover,
};
pub use crate::generated::operation::Outcome as OperationOutcome;
pub use crate::generated::overriding::{Holding, Seat, Subject, Transitioned};
pub use crate::generated::starter::{LaunchedRecord, ReplacedRecord};
pub use crate::generated::transitions::Caused;
pub use signal_curriculum_nexus::{
    ContextProvenance, Input as CurriculumQuery, Output as CurriculumOutcome, StartupComposition,
    StartupSelection,
};
// The Memory root names the hand-kept transcript cursor by the crate's name.
use crate::herdr::ConfiguresHerdrCli;
use crate::herdr::HoldsStepWaits as _;
use crate::herdr::ReadsHerdrPanes;
use crate::live::{HoldsLiveValue, Live};
use crate::store::AnnouncesLaunchChanges;
pub use caller::CallerProcess;
pub use composition::CompositionError;
pub use context::VerifiedContext;
pub use store::StoreError;
pub(crate) mod admission;
mod assignment_authority;
pub mod binding;
pub mod caller;
pub mod claude;
pub mod codex;
mod codex_authority;
pub mod codex_observation;
pub(crate) mod codex_refresh;
pub mod codex_turns;
pub mod compacting;
pub mod composition;
mod connection_adapter;
pub mod context;
pub(crate) mod context_warnings;
pub mod delivery;
pub(crate) mod emission;
pub mod event_wait;
pub mod harness_reset;
pub mod lean;
pub mod live;
pub(crate) mod message_projection;
mod metaflow;
pub mod model;
pub mod observation_lifetime;
pub mod protecting;
pub mod queue_operations;
pub mod recovery;
pub mod reminding;
pub mod repairing;
use metaflow::DispatchesMetaflowPeer;
mod claude_changes;
#[cfg(test)]
mod exec_witness;
mod faculty_crossing;
#[cfg(test)]
mod fixture_executable;
mod flow_text;
/// Generated from the operation and startup Ethos roots; `build.rs` keeps
/// both outputs fresh. The `datom` feature enables their textual CLI surface.
#[allow(unexpected_cfgs, clippy::large_enum_variant)]
pub mod generated;
pub mod handover;
pub mod handover_archive;
mod handover_observation;
pub mod handover_reminding;
pub(crate) mod harness_command;
pub mod heartbeat;
pub mod herdr;
pub mod launching;
pub mod observe_agent;
pub mod observe_configuration;
pub mod observe_metaflows;
pub mod observe_sends;
mod ordinary_079;
mod ordinary_087;
mod ordinary_088;
mod ordinary_089;
mod ordinary_090;
pub mod overriding;
pub mod peer;
pub mod performing;
pub mod place;
pub mod placed_socket;
mod readdressing;
pub mod reaping;
mod registering;
pub mod reporting;
pub mod request_waking;
pub mod rest_watching;
mod retained_meta_138;
mod retained_meta_139;
mod retained_meta_140;
mod retained_meta_153;
mod retained_meta_types;
mod retained_ordinary;
mod retained_signal_types;
pub mod seat_observation;
pub mod seat_routes;
pub mod send_tool;
pub mod sending;
mod socket_link;
mod startup_carry;
pub mod store;
pub mod store_backup;
pub mod store_check;
pub mod submission;
mod tagged_entrance;
mod taking_down;
#[cfg(test)]
mod test_faults;
pub mod title;
mod tool_catalog;
pub mod transitions;
pub mod turn_ends;
pub mod undecodable;
pub mod values;
pub mod waking;

use crate::generated::operation::{Operation, Outcome, Record_Data};
use binding::{ChecksFlowContainer, ChecksProcessIdentity, VerifiesAdoptedSeat};
use caller::{IdentifiesPeer, LocatesCallerPane, RecordsOriginOfProcess, ResolvesCaller};
use codex::{CodexEndpoints, ConsumesResetCredit};
use composition::{LaunchComposer, OpensLaunchComposer};
use delivery::{DeliversMessages, lease::LeasesPanes};
use handover_observation::{
    ObservesHandoverRetirement, ReadsRetirementSubscription, RetirementSubscription,
};
#[cfg(test)]
use launching::ReadsHarnessArguments;
use launching::{AdmitsLaunch, LaunchesFlows, ObservesLaunch};
use observe_agent::ObservesAgent;
use observe_sends::ObservesLogicalSends;
use peer::{NamesMetaPeer, ResolvesPeer};
use performing::Performs;
use queue_operations::OperatesOnRequestsAndQueues;
use reporting::RecordsReports;
use send_tool::ServesLaunchCalls;
use sending::{BindsSeats, LaunchesDeclared, RehearsesDeclared, SendsRequests};
use signal_flow::{
    EndpointSelection, FlowLifecycle, FlowNode, HerdrRouteSelection, Input, ObserveSelection,
    Origin, Output, Process, StartRejection,
};
use std::{
    fs,
    io::{Read, Write},
    net::Shutdown,
    os::unix::net::{UnixListener, UnixStream},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};
use store::ConfiguresOnlyStore;
use store::logical_delivery::RecordsLogicalDeliveries;
use store::{
    AppliesFlowQuery, FlowStore, NamesLiveFlow, OpensFlowStore, ReadsFlowRows,
    RegistersExistingFlow, RegistersFlowIdentity,
};
use tagged_entrance::{
    AlternativeEntrance, CarriesEntranceReplies, OffersAlternativeEntrance, ServeRequest,
    ServesTaggedEntrance, SignalEntrance,
};
use waking::SettlesStopsAtConfirmation;
use waking::SleepsAndWakesSeats;

pub struct RunningNexus {
    pub store: Arc<FlowStore>,
    /// The Codex endpoints as the configuration names them; a Configure
    /// replaces them at once ([`AppliesConfiguration`]).
    pub codex_endpoints: Live<CodexEndpoints>,
    pub herdr: herdr::HerdrCli,
    pub(crate) native_prompt_receipt_wait: std::time::Duration,
    pub(crate) fixed_mcp_pair: Option<generated::emission::FixedMcpPair>,
    pub(crate) exact_recovery_grant: Option<taking_down::ExactRecoveryGrant>,
    /// Composes through the Curriculum socket and presentation prompt the
    /// configuration names; a Configure replaces it at once.
    pub composer: Live<LaunchComposer>,
    /// How long one exchange on the Curriculum socket may take, as Configure
    /// declares it; each composer holds this same value, so a Configure
    /// reaches the composer already built.
    pub(crate) curriculum_exchange_wait: Arc<Live<generated::emission::Milliseconds>>,
    /// Serializes dispatch; see `dispatch_serially`.
    pub dispatch_gate: Mutex<()>,
    /// The exclusive hold on each pane Flow is writing; see
    /// `delivery::lease`.
    pub pane_leases: delivery::lease::PaneLeases,
    /// The metaflows a wake is running for; see `waking`.
    pub waking: waking::WakingMetaflows,
    /// Explicit HarnessResets in this Nexus, never reconstructed from Memory.
    pub(crate) harness_reset: waking::WakingMetaflows,
    /// Live refresh operation, not an authority inferred from legacy rows.
    pub(crate) refreshing: waking::WakingMetaflows,
    /// Flows confirmed after their Stop, awaiting settlement; see `waking`.
    pub stopped_at_confirmation: waking::StoppedAtConfirmation,
    /// Flows kept because their successor was refused; see `waking`.
    pub refresh_refusals: waking::RefreshRefusals,
    pub(crate) pending_rests: rest_watching::PendingRests,
    /// Predecessors whose reap worker a bearing event asked to arm again;
    /// the reap supervisor takes them (`reaping`).
    pub(crate) pane_watch_rearms: reaping::PaneWatchRearms,
    /// The test build's pane-watch race hooks.
    #[cfg(test)]
    pub(crate) pane_watch_hooks: reaping::PaneWatchHooks,
    /// Set once the Nexus is told to stop; see [`StopsNexus`].
    pub stopping: Stopping,
    /// Exact live launch effects and their Codex send responders; see
    /// `send_tool::ServesLaunchCalls`.
    pub launch_calls: send_tool::LaunchCalls,
    /// Whether each Codex thread is in a turn, as its app-server's events
    /// show it; see `codex_turns`.
    pub codex_turns: codex_turns::CodexTurns,
    /// The open `Observe.TurnEnds` subscriptions; see `turn_ends`.
    pub turn_ends: turn_ends::TurnEndSubscribers,
    /// How far each flow's compactions have been read; see `compacting`.
    pub compactions: compacting::CompactionWatch,
    /// The submissions each seat reported taking; see `submission`.
    pub seat_submissions: Arc<submission::SeatSubmissions>,
    /// Announced each time a Configure replaces a family, and at a stop;
    /// see `observe_configuration`.
    pub configuration_changes: store::LaunchChanges,
    /// The retained entrances greeted since this Nexus started, and by
    /// what; see `tagged_entrance::EntranceGreetings`.
    pub(crate) entrance_greetings: tagged_entrance::EntranceGreetings,
}

/// The handover source for fresh successors: the predecessor's sections in
/// the running Memory, or, when Memory holds none, the file the handover
/// warning names, `flows/<predecessor>/handover.md` under the launch root
/// ([`crate::handover::HandoverFile`]). With no root resolved only Memory is
/// read.
#[derive(Clone)]
struct MemoryHandoverSource(Arc<FlowStore>);

impl std::fmt::Debug for MemoryHandoverSource {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("MemoryHandoverSource")
    }
}

impl crate::handover::YieldsHandover for MemoryHandoverSource {
    fn requires_launch_root(&self) -> bool {
        false
    }

    fn handover(
        &self,
        address: &signal_flow::Address,
        predecessor: &str,
        launch_root: &Path,
    ) -> crate::handover::Handover {
        match self.store_handover(address, predecessor) {
            Ok(Some(sections)) if !sections.is_empty() => crate::handover::Handover::Text(
                sections
                    .into_iter()
                    .map(|section| {
                        format!(
                            "## {}\n{}\n{}",
                            section.title.0, section.description.0, section.body.0
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n\n"),
            ),
            Ok(_) if launch_root.as_os_str().is_empty() => crate::handover::Handover::Absent,
            Ok(_) => crate::handover::HandoverFile.handover(address, predecessor, launch_root),
            Err(error) => crate::handover::Handover::Unreadable(
                signal_flow::HandoverFault::Unreadable(error.to_string()),
            ),
        }
    }
}

impl crate::composition::ReadsSuccessorRecovery for MemoryHandoverSource {
    fn successor_intent(
        &self,
        address: &signal_flow::Address,
    ) -> Result<Option<crate::generated::memory::SuccessorIntent>, StoreError> {
        use crate::store::successor::OwesSuccessors;
        self.0.successor_intent(address)
    }
    fn successor_recovery_text(
        &self,
    ) -> Result<meta_signal_flow::SuccessorRecoveryText, StoreError> {
        use crate::store::handover_configuration::ReadsHandoverConfiguration;
        self.0.successor_recovery_text()
    }
}

trait ReadsMemoryHandoverSource {
    fn store_handover(
        &self,
        address: &signal_flow::Address,
        predecessor: &str,
    ) -> Result<Option<Vec<signal_flow::Section>>, StoreError>;
}

impl ReadsMemoryHandoverSource for MemoryHandoverSource {
    fn store_handover(
        &self,
        address: &signal_flow::Address,
        predecessor: &str,
    ) -> Result<Option<Vec<signal_flow::Section>>, StoreError> {
        use crate::store::handover::HoldsHandovers;
        self.0.handover_for_flow(address, predecessor)
    }
}

/// A query's typed answer is independent of its caller. The caller's origin
/// is recorded on its launches, binds Refresh to its own flow, and keeps
/// Cancel from notifying the cancelling flow.
pub trait Dispatches {
    /// A query no calling process stands behind: its origin is Unbound.
    fn dispatch(&self, query: Input) -> Output {
        self.dispatch_from(query, Origin::Unbound)
    }
    /// A query from `origin`, the calling process as the Nexus derived it,
    /// which a launch records.
    fn dispatch_from(&self, query: Input, origin: Origin) -> Output;
    /// The flow whose handover an Address's Keep or Drop writes: the flow
    /// the Address is Awake as.
    fn handover_writer(
        &self,
        address: &signal_flow::Address,
    ) -> Result<crate::store::handover::HandoverWriter, signal_flow::HandoverRefusal>;
    fn keep_handover(&self, request: signal_flow::Keep_Data) -> Output;
    fn drop_handover(&self, request: signal_flow::Drop_Data) -> Output;
    fn glance_handover(&self, address: signal_flow::Address) -> Output;
    fn read_handover(&self, address: signal_flow::Address) -> Output;
    /// A meta query with no peer behind it: one that records who asked
    /// records process 0.
    fn dispatch_meta(&self, query: meta_signal_flow::Input) -> meta_signal_flow::Output {
        self.dispatch_meta_from(query, None)
    }
    /// A meta query from `resolver`, the meta peer as the Nexus read it.
    fn dispatch_meta_from(
        &self,
        query: meta_signal_flow::Input,
        resolver: Option<meta_signal_flow::ResolverIdentity>,
    ) -> meta_signal_flow::Output;
}

trait MeasuresHandoverTouch {
    /// The touch a write to `flow_id`'s handover leaves: that flow's
    /// context now.
    fn handover_touch(
        &self,
        flow_id: &str,
    ) -> Result<signal_flow::Touch, signal_flow::HandoverRefusal>;
}

impl MeasuresHandoverTouch for RunningNexus {
    fn handover_touch(
        &self,
        flow_id: &str,
    ) -> Result<signal_flow::Touch, signal_flow::HandoverRefusal> {
        use crate::reminding::CountsUnixSeconds;
        let tokens = self
            .store
            .context_size(flow_id)
            .map_err(|error| signal_flow::HandoverRefusal::Store(error.to_string()))?;
        let Some(tokens) = tokens else {
            return Ok(signal_flow::Touch::Unknown);
        };
        let timestamp = std::time::SystemTime::now().seconds_since_epoch();
        Ok(signal_flow::Touch::Known(signal_flow::Known_Data {
            flow_id: signal_flow::FlowId(flow_id.to_owned()),
            tokens: signal_flow::Tokens(tokens),
            timestamp: signal_flow::Timestamp(timestamp),
        }))
    }
}

impl Dispatches for RunningNexus {
    /// A query no calling process stands behind, taken as a connection
    /// takes it.
    fn dispatch(&self, query: Input) -> Output {
        match query {
            // Low-level launch fixtures exercise the archived profile code,
            // not the ordinary connection's address-start authority.
            #[cfg(test)]
            Input::StartProfile(profile) => {
                if let Err(rejection) = self.harness_arguments(&profile.address) {
                    return Output::StartRejected(rejection);
                }
                OrdinaryCall {
                    nexus: self,
                    origin: Origin::Unbound,
                }
                .answer_start_profile(&profile, true)
                .map(Output::Started)
                .unwrap_or_else(|answer| answer)
            }
            #[cfg(not(test))]
            query @ Input::StartProfile(_) => self.dispatch_serially(query, Origin::Unbound),
            Input::Launch(launch) => match self.declared_launch(launch) {
                Ok(query) => self.dispatch(query),
                Err(refusal) => *refusal,
            },
            Input::Rehearse(launch) => self.rehearse_declared(launch),
            query => self.dispatch_from(query, Origin::Unbound),
        }
    }

    fn dispatch_from(&self, query: Input, origin: Origin) -> Output {
        use signal_flow::Answerable;
        query.answer(&OrdinaryCall {
            nexus: self,
            origin,
        })
    }

    fn handover_writer(
        &self,
        address: &signal_flow::Address,
    ) -> Result<crate::store::handover::HandoverWriter, signal_flow::HandoverRefusal> {
        use crate::store::handover::HoldsHandovers;
        self.store.handover_writer(address)
    }

    fn keep_handover(&self, request: signal_flow::Keep_Data) -> Output {
        use crate::store::handover::HoldsHandovers;
        let writer = match self.handover_writer(&request.address) {
            Ok(writer) => writer,
            Err(error) => return Output::KeepRefused(error),
        };
        // [PSYCHE-3] (a): the receiving flow's own handover write takes up
        // the handover owed it first, once, in its own commit.
        crate::reaping::TakesUpObligations::take_up_at_handover_write(
            self,
            &writer.address,
            &writer.flow_id,
        );
        let title = request.section.title.clone();
        let touch = match self.handover_touch(&writer.flow_id) {
            Ok(touch) => touch,
            Err(error) => return Output::KeepRefused(error),
        };
        match self
            .store
            .keep_handover_for_flow(&writer, request.section, touch)
        {
            Ok(touch) => Output::Kept(signal_flow::Kept_Data {
                address: request.address,
                title,
                touch,
            }),
            Err(error) => Output::KeepRefused(error),
        }
    }

    fn drop_handover(&self, request: signal_flow::Drop_Data) -> Output {
        use crate::store::handover::HoldsHandovers;
        let writer = match self.handover_writer(&request.address) {
            Ok(writer) => writer,
            Err(error) => return Output::DropRefused(error),
        };
        // [PSYCHE-3] (a): the receiving flow's own handover write takes up
        // the handover owed it first, once, in its own commit.
        crate::reaping::TakesUpObligations::take_up_at_handover_write(
            self,
            &writer.address,
            &writer.flow_id,
        );
        let title = request.title.clone();
        let touch = match self.handover_touch(&writer.flow_id) {
            Ok(touch) => touch,
            Err(error) => return Output::DropRefused(error),
        };
        match self.store.drop_handover_for_flow(&writer, title, touch) {
            Ok(touch) => Output::Dropped(signal_flow::Dropped_Data {
                address: request.address,
                title: request.title,
                touch,
            }),
            Err(error) => Output::DropRefused(error),
        }
    }

    fn glance_handover(&self, address: signal_flow::Address) -> Output {
        use crate::store::handover::HoldsHandovers;
        match self.store.handover_headings(&address) {
            Ok(value) => Output::Glanced(value),
            Err(error) => {
                Output::GlanceRefused(signal_flow::HandoverRefusal::Store(error.to_string()))
            }
        }
    }

    fn read_handover(&self, address: signal_flow::Address) -> Output {
        use crate::store::handover::HoldsHandovers;
        match self.store.handover(&address) {
            Ok(value) => Output::Handover(value),
            Err(error) => {
                Output::ReadRefused(signal_flow::HandoverRefusal::Store(error.to_string()))
            }
        }
    }

    fn dispatch_meta_from(
        &self,
        query: meta_signal_flow::Input,
        resolver: Option<meta_signal_flow::ResolverIdentity>,
    ) -> meta_signal_flow::Output {
        use meta_signal_flow::Answerable;
        query.answer(&MetaCall {
            nexus: self,
            resolver,
        })
    }
}

/// A running Nexus answering one ordinary input, from the caller whose
/// origin a Start, a Replace or a Launch records. The generated
/// `Answerable` dispatch calls one capability per input; each yields the
/// output at its input's position, and any other answer as its error arm.
struct OrdinaryCall<'nexus> {
    nexus: &'nexus RunningNexus,
    origin: Origin,
}

trait ChecksChangingOwner {
    fn owner_changing(&self, address: &signal_flow::Address) -> bool;
}

impl ChecksChangingOwner for OrdinaryCall<'_> {
    fn owner_changing(&self, address: &signal_flow::Address) -> bool {
        use crate::waking::HoldsWakingMetaflows;
        self.nexus.harness_reset.is_waking(address) || self.nexus.refreshing.is_waking(address)
    }
}

trait AnswersStartProfile {
    fn answer_start_profile(
        &self,
        launch_profile: &signal_flow::LaunchProfile,
        fixture: bool,
    ) -> Result<signal_flow::Launched, Output>;
}

impl AnswersStartProfile for OrdinaryCall<'_> {
    fn answer_start_profile(
        &self,
        launch_profile: &signal_flow::LaunchProfile,
        fixture: bool,
    ) -> Result<signal_flow::Launched, Output> {
        use crate::store::ReadsLaunchAttempt;
        use crate::store::down::{DownPhase, RecordsDown};
        use crate::store::fresh_launch::ChecksUnissuedLaunch;
        let nexus = self.nexus;
        let turn = nexus
            .dispatch_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let down = match nexus.store.down(&launch_profile.address) {
            Ok(down) => down,
            Err(_) => {
                return Err(Output::StartRejected(
                    StartRejection::LaunchPersistenceRefused,
                ));
            }
        };
        let request = &launch_profile.launch_request_id;
        let owns_down = down
            .as_ref()
            .is_some_and(|row| matches!(&row.phase, DownPhase::Starting(id) if id == request));
        if down.is_none() || owns_down {
            use crate::launching::AnswersLegacyParkedLaunch;
            if let Ok(Some(response)) = nexus.legacy_parked_reply(launch_profile) {
                return Err(response);
            }
        }
        if (down.is_none() || owns_down)
            && let Ok(Some(attempt)) = nexus.store.launch_attempt(&request.0)
            && attempt.launch_profile == *launch_profile
            && attempt.launch_attempt_phase == signal_flow::LaunchAttemptPhase::Reserved
        {
            // This is a replay of an external claim already begun, not an
            // authorization to open a pane. The launch owner's exact lease
            // distinguishes live work from a historical attempt to return.
            match nexus.store.has_external_claim(request) {
                Ok(false) => {}
                Ok(true) => {
                    drop(turn);
                    return match nexus.start(launch_profile.clone(), self.origin.clone()) {
                        Output::Started(launched) => Ok(launched),
                        answer => Err(answer),
                    };
                }
                Err(_) => return Err(Output::LaunchPending(attempt)),
            }
        }
        if owns_down
            && let Ok(Some(attempt)) = nexus.store.launch_attempt(&request.0)
            && attempt.launch_profile == *launch_profile
        {
            use crate::store::RecordsLaunchOutcome;
            use crate::store::native_absence::KeepsNativeAbsence;
            if !matches!(nexus.store.native_absence(request), Ok(None))
                && !matches!(nexus.store.launch_outcome(&request.0), Ok(Some(_)))
            {
                return Err(Output::LaunchPending(attempt));
            }
        }
        let settled = nexus.settled(launch_profile);
        if down.is_some() {
            // Exact replay observes a prior refusal but cannot lift
            // Down or resume an issued launch at this Address.
            if let Some(answer @ Output::StartRejected(_)) = settled
                && matches!(
                    nexus.store.launch_attempt(&launch_profile.launch_request_id.0),
                    Ok(Some(attempt)) if attempt.launch_profile == *launch_profile
                )
            {
                return Err(answer);
            }
            return Err(Output::StartRejected(StartRejection::StartRequired));
        }
        let answered = match settled {
            Some(settled) => settled,
            None => {
                // A caller's new launch is admitted before anything of it
                // is written: a camelCase topic.
                match nexus.admission_refusal(launch_profile) {
                    Ok(None) => {}
                    Ok(Some(rejection)) => return Err(Output::StartRejected(rejection)),
                    Err(_) => {
                        return Err(Output::StartRejected(
                            StartRejection::LaunchPersistenceRefused,
                        ));
                    }
                }
                if !fixture {
                    use crate::store::fresh_launch::ProvesPreNative;
                    let request = &launch_profile.launch_request_id.0;
                    match nexus.store.launch_attempt(request) {
                        // An exact recorded attempt may reconcile what was
                        // already issued, never issue a first native effect
                        // on an absent address. start() checks profile identity.
                        Ok(Some(attempt)) if !attempt.proves_pre_native() => {}
                        Ok(Some(attempt)) if &attempt.launch_profile != launch_profile => {
                            return Err(Output::StartRejected(
                                StartRejection::LaunchRequestConflict,
                            ));
                        }
                        Ok(Some(_)) => {
                            use crate::store::RecordsReplacement;
                            match nexus.store.replacement(request) {
                                // start() also requires the stored predecessor
                                // still running before a replacement can begin.
                                Ok(Some(_)) => {}
                                Ok(None) => {
                                    return Err(Output::StartRejected(
                                        StartRejection::StartRequired,
                                    ));
                                }
                                Err(_) => {
                                    return Err(Output::StartRejected(
                                        StartRejection::LaunchPersistenceRefused,
                                    ));
                                }
                            }
                        }
                        Ok(None) => {
                            return Err(Output::StartRejected(StartRejection::StartRequired));
                        }
                        Err(_) => {
                            return Err(Output::StartRejected(
                                StartRejection::LaunchPersistenceRefused,
                            ));
                        }
                    }
                }
                drop(turn);
                let response = nexus.start(launch_profile.clone(), self.origin.clone());
                let _turn = nexus
                    .dispatch_gate
                    .lock()
                    .unwrap_or_else(|e| e.into_inner());
                nexus.settle_guarded(&launch_profile.launch_request_id.0, response, &_turn)
            }
        };
        match answered {
            Output::Started(launched) => Ok(launched),
            answer => Err(answer),
        }
    }
}

impl signal_flow::Answering for OrdinaryCall<'_> {
    fn start_profile(
        &self,
        launch_profile: &signal_flow::LaunchProfile,
    ) -> Result<signal_flow::Launched, Output> {
        self.answer_start_profile(launch_profile, false)
    }

    // New requests are appended without moving the old wire ordinals.
    // Their public result is selected explicitly, not by ordinal pairing.
    fn start(
        &self,
        address: &signal_flow::Address,
    ) -> Result<signal_flow::PromptDeliveryIntent, Output> {
        use crate::taking_down::ControlsDownAddresses;
        Err(self.nexus.start_address(address, self.origin.clone(), None))
    }

    fn start_with_handover(
        &self,
        start: &signal_flow::StartWithHandover_Data,
    ) -> Result<signal_flow::StopRejection, Output> {
        use crate::handover::ReadsHandoverFile;
        use crate::taking_down::ControlsDownAddresses;
        // The file is read once, here, before any lock or custody write.
        let text = match start.handover_path.handover_text() {
            Ok(text) => text,
            Err(refusal) => {
                return Err(Output::HandoverFileRefused(
                    signal_flow::HandoverFileRefused_Data {
                        handover_path: start.handover_path.clone(),
                        handover_file_refusal: refusal,
                    },
                ));
            }
        };
        Err(self
            .nexus
            .start_address(&start.address, self.origin.clone(), Some(text)))
    }

    fn take_down(&self, address: &signal_flow::Address) -> Result<StartRejection, Output> {
        use crate::taking_down::ControlsDownAddresses;
        Err(self.nexus.take_down_address(address))
    }

    // Off the gate: the refresh takes it for each of its steps.
    fn refresh(&self, address: &signal_flow::Address) -> Result<signal_flow::Refreshed, Output> {
        use crate::caller::ReadsRefreshCaller;
        use crate::waking::RefreshesMetaflows;
        let caller = self
            .nexus
            .origin_refresh_caller(self.origin.clone(), address);
        match self.nexus.refresh(address, &caller) {
            Output::Refreshed(refreshed) => Ok(refreshed),
            other => Err(other),
        }
    }

    fn resolve_recipient(
        &self,
        recipient_resolution_request: &signal_flow::RecipientResolutionRequest,
    ) -> Result<FlowNode, Output> {
        let nexus = self.nexus;
        match nexus.store.apply(Input::ResolveRecipient(
            recipient_resolution_request.clone(),
        )) {
            Ok(Output::RecipientResolved(node)) => Ok(nexus
                .herdr
                .refresh_route(nexus.herdr.claude_daemon.refreshed(node))),
            Ok(response) => Err(response),
            Err(error) => Err(Output::Refused(signal_flow::Refusal::Store(
                error.to_string(),
            ))),
        }
    }

    fn stop(&self, flow_id: &signal_flow::FlowId) -> Result<signal_flow::FlowId, Output> {
        use crate::generated::overriding::{AdmitsPermaflowControl, Subject};
        let _effect = self
            .nexus
            .ordinary_control(Subject::Named(flow_id.clone()))?;

        let nexus = self.nexus;
        let node = match nexus.store.flow_node(&flow_id.0) {
            Ok(Some(node)) => node,
            Ok(None) => {
                return Err(Output::StopRejected(
                    signal_flow::StopRejection::UnknownFlow,
                ));
            }
            Err(error) => {
                return Err(Output::Refused(signal_flow::Refusal::Store(
                    error.to_string(),
                )));
            }
        };
        // A flow under a restart record is stopped as its restart stands:
        // its FlowId, session and queue are kept.
        {
            use crate::harness_reset::ResetsHarnesses;
            use crate::store::harness_reset::RecordsHarnessResets;
            match nexus.store.harness_reset_record(&flow_id.0) {
                Ok(None) => {}
                Ok(Some(record)) => {
                    return match nexus.stop_during_harness_reset(record) {
                        Output::Stopped(stopped) => Ok(stopped),
                        other => Err(other),
                    };
                }
                Err(error) => {
                    return Err(Output::Refused(signal_flow::Refusal::Store(
                        error.to_string(),
                    )));
                }
            }
        }
        // A Retired seat is gone already, so there is nothing left for Stop
        // to close: AlreadyStopped is what it answers.
        if !node.flow_lifecycle.is_live() {
            return Err(Output::StopRejected(
                signal_flow::StopRejection::AlreadyStopped,
            ));
        }
        // The route is the flow's recorded Herdr pane: a Pending flow whose
        // launch was refused, or a seat not ready for a prompt, is stopped
        // when Herdr still shows its binding there.
        let HerdrRouteSelection::Available(route) = &node.herdr_route_selection else {
            return Err(Output::StopRejected(
                signal_flow::StopRejection::RouteUnavailable,
            ));
        };
        match nexus.herdr.pane_presence(&node) {
            herdr::PanePresence::Present | herdr::PanePresence::Bare => {
                // A write holds its pane through settlement. Refuse a
                // competing close rather than wait under dispatch.
                let closed = {
                    let Some(_lease) = nexus.pane_leases.try_hold(route) else {
                        return Err(Output::StopRejected(
                            signal_flow::StopRejection::CloseRefused,
                        ));
                    };
                    nexus.perform(Operation::Close(node.clone()))
                };
                if closed != Outcome::Closed {
                    return Err(Output::StopRejected(
                        signal_flow::StopRejection::CloseRefused,
                    ));
                }
            }
            // Positively gone: the route is recorded and a readable
            // snapshot, with its roster and its pane list, shows neither the
            // binding nor the pane. The flow is recorded Stopped with no
            // close, so a Stop retried after its record was refused re-runs
            // the end and what it owes.
            herdr::PanePresence::Absent => {}
            herdr::PanePresence::Unknown => {
                return Err(Output::StopRejected(
                    signal_flow::StopRejection::RouteUnavailable,
                ));
            }
        }
        if nexus.perform(Operation::Record(Record_Data::Stopped(flow_id.clone())))
            != Outcome::Recorded
        {
            return Err(Output::StopRejected(
                signal_flow::StopRejection::PersistenceRefused,
            ));
        }
        Ok(flow_id.clone())
    }

    // Off the gate: the replacement takes it under the metaflow's lock.
    fn replace(
        &self,
        launch_profile: &signal_flow::LaunchProfile,
    ) -> Result<signal_flow::Replaced, Output> {
        let nexus = self.nexus;
        let answered = match nexus.admission_refusal(launch_profile) {
            Ok(None) => {
                use crate::waking::RefreshesMetaflows;
                nexus.replace_held(launch_profile.clone(), self.origin.clone())
            }
            Ok(Some(rejection)) => {
                Output::ReplaceRejected(signal_flow::ReplaceRejection::LaunchRefused(rejection))
            }
            Err(_) => Output::ReplaceRejected(signal_flow::ReplaceRejection::LaunchRefused(
                StartRejection::LaunchPersistenceRefused,
            )),
        };
        match answered {
            Output::Replaced(replaced) => Ok(replaced),
            other => Err(other),
        }
    }

    fn launch_status(
        &self,
        launch_request_id: &signal_flow::LaunchRequestId,
    ) -> Result<signal_flow::LaunchInspection, Output> {
        match self.nexus.launch_status(&launch_request_id.0) {
            Output::LaunchInspected(inspection) => Ok(inspection),
            other => Err(other),
        }
    }

    // Over a connection Observe streams; a direct dispatch answers the
    // subscription's opening frame. Observe.Agent's is the output at
    // Observe's position; every other selection's is its own output.
    fn observe(
        &self,
        observe_selection: &ObserveSelection,
    ) -> Result<signal_flow::AgentObservation, Output> {
        let nexus = self.nexus;
        let opening = match observe_selection {
            ObserveSelection::Launch(launch_request_id) => {
                nexus.launch_status(&launch_request_id.0)
            }
            ObserveSelection::Agent(flow_id) => nexus.agent_observation(&flow_id.0),
            ObserveSelection::Undecodable => {
                use crate::store::undecodable_frame::RecordsUndecodableFrames;
                match nexus.store.undecodable_frames() {
                    Ok(frames) => Output::UndecodableObserved(frames),
                    Err(error) => Output::Refused(signal_flow::Refusal::Store(error.to_string())),
                }
            }
            ObserveSelection::TurnEnds => {
                use crate::store::turn_end::RecordsTurnEnds;
                match nexus.store.last_turn_ends() {
                    Ok(turn_ends) => Output::TurnEndsObserved(turn_ends),
                    Err(error) => Output::Refused(signal_flow::Refusal::Store(error.to_string())),
                }
            }
            ObserveSelection::Metaflows => {
                use crate::store::metaflow_watch::WatchesMetaflows;
                match nexus.store.available_metaflows() {
                    Ok(metaflows) => Output::MetaflowsObserved(metaflows),
                    Err(error) => Output::Refused(signal_flow::Refusal::Store(error.to_string())),
                }
            }
            ObserveSelection::Retirement(address) => {
                use crate::store::handover::HoldsHandovers;
                match nexus.store.observe_handover_retirement(address) {
                    Ok(subscription) => {
                        let response = Output::RetirementObserved(subscription.snapshot.clone());
                        nexus.store.handover_observations.detach(&subscription);
                        response
                    }
                    Err(error) => Output::RetirementObservationFailed(
                        signal_flow::RetirementObservationFailure::MissingEvidence(
                            error.to_string(),
                        ),
                    ),
                }
            }
        };
        match opening {
            Output::AgentObserved(observation) => Ok(observation),
            other => Err(other),
        }
    }

    // A dispatch without a connection has no peer to read.
    fn resolve_caller(
        &self,
        flow_id_option: &Option<signal_flow::FlowId>,
    ) -> Result<signal_flow::CallerIdentity, Output> {
        match self.nexus.resolve_caller(None, flow_id_option.clone()) {
            Output::CallerResolved(caller) => Ok(caller),
            other => Err(other),
        }
    }

    fn report(&self, report: &signal_flow::Report_Data) -> Result<(), Output> {
        match self.nexus.report(report.clone()) {
            Output::Reported => Ok(()),
            other => Err(other),
        }
    }

    fn lock(&self, lock: &signal_flow::Lock_Data) -> Result<signal_flow::Lock, Output> {
        match self
            .nexus
            .dispatch_metaflow_peer(Input::Lock(lock.clone()), None)
            .response
        {
            Output::Locked(held) => Ok(held),
            other => Err(other),
        }
    }

    fn bind(&self, bind: &signal_flow::Bind_Data) -> Result<signal_flow::FlowId, Output> {
        match self
            .nexus
            .dispatch_metaflow_peer(Input::Bind(bind.clone()), None)
            .response
        {
            Output::Bound(flow_id) => Ok(flow_id),
            other => Err(other),
        }
    }

    fn identify(&self, process: &Process) -> Result<signal_flow::Address, Output> {
        match self
            .nexus
            .dispatch_metaflow_peer(Input::Identify(process.clone()), None)
            .response
        {
            Output::Identified(address) => Ok(address),
            other => Err(other),
        }
    }

    fn deliver(
        &self,
        deliver: &signal_flow::Deliver_Data,
    ) -> Result<signal_flow::VisibleSendAcceptance, Output> {
        match self
            .nexus
            .dispatch_metaflow_peer(Input::Deliver(deliver.clone()), None)
            .response
        {
            Output::SendAccepted(acceptance) => Ok(acceptance),
            other => Err(other),
        }
    }

    fn acknowledge(&self, deliver_key_vector: &Vec<signal_flow::DeliverKey>) -> Result<(), Output> {
        use crate::store::logical_delivery::RecordsLogicalDeliveries;
        self.nexus
            .store
            .acknowledge_deliver_calls(deliver_key_vector)
            .map_err(|error| Output::Refused(signal_flow::Refusal::Store(error.to_string())))
    }

    fn archive_request(
        &self,
        request_id: &signal_flow::RequestId,
    ) -> Result<signal_flow::RequestId, Output> {
        use crate::store::RecordsLogicalDeliveries;
        match self.nexus.store.archive_request(&request_id.0) {
            Ok(Ok(())) => Ok(request_id.clone()),
            Ok(Err(rejection)) => Err(Output::ArchiveRejected(rejection)),
            Err(_) => Err(Output::ArchiveRejected(
                signal_flow::ArchiveRejection::StoreRefused,
            )),
        }
    }

    fn release(&self, lock: &signal_flow::Lock) -> Result<(), Output> {
        match self
            .nexus
            .dispatch_metaflow_peer(Input::Release(lock.clone()), None)
            .response
        {
            Output::Released => Ok(()),
            other => Err(other),
        }
    }

    fn current(&self, address: &signal_flow::Address) -> Result<signal_flow::Current_Data, Output> {
        use crate::store::ChecksStartup;
        use crate::store::down::{DownPhase, RecordsDown};
        use crate::store::metaflow::{ReadsSuccession, ReceivingStanding};
        use signal_flow::Current_Data;

        let nexus = self.nexus;
        let refused = |error: crate::store::StoreError| {
            Output::Refused(signal_flow::Refusal::Store(error.to_string()))
        };
        let uncertain = || {
            Output::Refused(signal_flow::Refusal::Store(
                "Current owner at this place is unresolved".into(),
            ))
        };
        use crate::registering::ObservesForeignRegistration;
        use crate::registering::RegistrationPresence;
        match nexus.address_registration(address).map_err(refused)? {
            RegistrationPresence::Local => {}
            RegistrationPresence::Foreign => return Ok(Current_Data::Down),
            // A visitor counts as registered here: Current names it.
            RegistrationPresence::Visitor => {
                return match nexus.store.current_metaflow(address).map_err(refused)? {
                    Output::Current(Current_Data::Awake(flow)) => Ok(Current_Data::Awake(flow)),
                    _ => Err(uncertain()),
                };
            }
            RegistrationPresence::Unverified => return Ok(Current_Data::Unknown),
        }

        if nexus
            .store
            .disputed_address(address)
            .map_err(refused)?
            .is_some()
        {
            return Err(uncertain());
        }
        let local = nexus.store.current_metaflow(address).map_err(refused)?;
        if let Some(record) = nexus.store.down(address).map_err(refused)? {
            // Only a completed fence with no local owner is a definite
            // non-holder. Do not expose transitional custody as Down.
            return match (&record.phase, &local) {
                (
                    DownPhase::Down,
                    Output::Current(Current_Data::Unknown | Current_Data::Asleep),
                ) => Ok(Current_Data::Down),
                _ => Err(uncertain()),
            };
        }
        match local {
            Output::Current(Current_Data::Awake(_)) => {
                // The acknowledged successor does not own the Address until
                // confirmation. A launch with no receiving predecessor is
                // unresolved; answer the actual custody uncertainty.
                match nexus.store.receiving_standing(address).map_err(refused)? {
                    // Project a known end; never normalize a row or spend
                    // work as a side effect of reading Current.
                    Some(ReceivingStanding::Ended) if !self.owner_changing(address) => {
                        Ok(Current_Data::Asleep)
                    }
                    Some(ReceivingStanding::Awake(flow)) => Ok(Current_Data::Awake(flow)),
                    _ => Err(uncertain()),
                }
            }
            Output::Current(current) => Ok(current),
            other => Err(other),
        }
    }

    fn metaflows(&self) -> Result<Vec<signal_flow::Faculty>, Output> {
        use crate::store::faculties::ListsFaculties;
        self.nexus
            .store
            .listed_faculties()
            .map_err(|error| Output::Refused(signal_flow::Refusal::Store(error.to_string())))
    }

    // MetaflowsWithIds is appended without moving a wire ordinal; its answer
    // is selected explicitly, never by its ordinal pair.
    fn metaflows_with_ids(&self) -> Result<signal_flow::RecipientResolutionRejection, Output> {
        use crate::store::faculties::ListsFaculties;
        use crate::store::metaflow::{ReadsSuccession, ReceivingStanding};
        let store = &self.nexus.store;
        Err(
            match store.listed_with_ids(|address, state| {
                if !matches!(state, flow_ethos::State::Awake(_)) {
                    return Ok(state);
                }
                Ok(match store.receiving_standing(address)? {
                    Some(ReceivingStanding::Awake(flow)) => flow_ethos::State::Awake(flow),
                    Some(ReceivingStanding::Ended) if !self.owner_changing(address) => {
                        flow_ethos::State::Asleep
                    }
                    // Unlike Current, this listing has no unresolved-owner variant.
                    _ => state,
                })
            }) {
                Ok(metaflows) => Output::ListedWithIds(metaflows),
                Err(error) => Output::Refused(signal_flow::Refusal::Store(error.to_string())),
            },
        )
    }

    fn identify_thread(
        &self,
        identify_thread: &signal_flow::IdentifyThread_Data,
    ) -> Result<signal_flow::Address, Output> {
        match self
            .nexus
            .dispatch_metaflow_peer(Input::IdentifyThread(identify_thread.clone()), None)
            .response
        {
            Output::ThreadIdentified(address) => Ok(address),
            other => Err(other),
        }
    }

    // An accepted Send answers SendAccepted, the output at Deliver's
    // position; Sent is the one at Send's.
    fn send(
        &self,
        targeted_request: &signal_flow::TargetedRequest,
    ) -> Result<signal_flow::VisibleSendReceipt, Output> {
        use crate::sending::{AdmitsTargeted, AnswersUnadmitted, SendWay};
        let send = targeted_request
            .admitted(&SendWay::Send, self.nexus.store.as_ref())
            .map_err(AnswersUnadmitted::output)?;
        match self.nexus.admit_ordinary_send(send, None).response {
            Output::Sent(receipt) => Ok(receipt),
            other => Err(other),
        }
    }

    // Interrupt is appended last; its answer is Send's, passed through whole.
    fn interrupt(
        &self,
        targeted_request: &signal_flow::TargetedRequest,
    ) -> Result<signal_flow::RefreshRejection, Output> {
        use crate::sending::{AdmitsTargeted, AnswersUnadmitted, SendWay};
        let send = targeted_request
            .admitted(&SendWay::Interrupt, self.nexus.store.as_ref())
            .map_err(AnswersUnadmitted::output)?;
        Err(self.nexus.admit_ordinary_send(send, None).response)
    }

    fn send_several(
        &self,
        _sending_vector: &Vec<signal_flow::Sending>,
    ) -> Result<StartRejection, Output> {
        // The ordinary connection owns caller attribution and the holds
        // through the reply write. A value-only dispatch cannot admit it.
        Err(Output::Refused(signal_flow::Refusal::Store(
            "SendSeveral requires the ordinary connection".into(),
        )))
    }

    // An observation streams over a connection; a direct dispatch answers
    // its opening frame once, as a read.
    fn observe_sends(
        &self,
        delivery_cursor_option: &Option<signal_flow::DeliveryCursor>,
    ) -> Result<signal_flow::VisibleSendObservation, Output> {
        self.snapshot_sends(delivery_cursor_option)
    }

    // A bounded read of the same durable, public projection as ObserveSends.
    // Unlike ObserveSends the connection adapter does not intercept this
    // input, so the ordinary one-reply connection closes after this frame.
    fn snapshot_sends(
        &self,
        delivery_cursor_option: &Option<signal_flow::DeliveryCursor>,
    ) -> Result<signal_flow::VisibleSendObservation, Output> {
        use crate::store::logical_delivery::RecordsLogicalDeliveries;
        self.nexus
            .store
            .read_every_delivery_snapshot(delivery_cursor_option.as_ref().map(|cursor| cursor.0))
            .map(|observation| {
                crate::message_projection::ProjectsSendObservation::visible_send_observation(
                    &observation,
                )
            })
            .map_err(|error| Output::Refused(signal_flow::Refusal::Store(error.to_string())))
    }

    // ObserveSender's opening frame is SendsObserved, the output at
    // ObserveSends's position; SendChanged, at its own, follows over a
    // connection only, so a direct dispatch answers the error arm.
    fn observe_sender(
        &self,
        observe_sender: &signal_flow::ObserveSender_Data,
    ) -> Result<signal_flow::VisibleDeliverySnapshot, Output> {
        use crate::observe_sends::ObservesLogicalSends;
        use crate::store::logical_delivery::RecordsLogicalDeliveries;
        let nexus = self.nexus;
        let observed = nexus.observation_sender(observe_sender).and_then(|sender| {
            nexus
                .store
                .read_logical_delivery_snapshots(&sender, None)
                .map_err(|error| {
                    Box::new(Output::Refused(signal_flow::Refusal::Store(
                        error.to_string(),
                    )))
                })
        });
        Err(match observed {
            Ok(observation) => Output::SendsObservedAtAddresses(
                crate::message_projection::ProjectsSendObservation::visible_send_observation(
                    &observation,
                ),
            ),
            Err(refusal) => *refusal,
        })
    }

    // An observation streams over a connection; a direct dispatch answers
    // its opening frame once, as a read.
    fn observe_deliveries(
        &self,
        _delivery_cursor_option: &Option<signal_flow::DeliveryCursor>,
    ) -> Result<signal_flow::VisibleSendObservation, Output> {
        use crate::store::logical_delivery::RecordsLogicalDeliveries;
        self.nexus
            .store
            .read_message_delivery_snapshots(None)
            .map(|observation| {
                crate::message_projection::ProjectsSendObservation::visible_send_observation(
                    &observation,
                )
            })
            .map_err(|error| Output::Refused(signal_flow::Refusal::Store(error.to_string())))
    }

    fn deliver_all(
        &self,
        address: &signal_flow::Address,
    ) -> Result<signal_flow::VisibleDrainOutcome, Output> {
        match self.nexus.deliver_all(address.clone()) {
            Output::Drained(drained) => Ok(drained),
            other => Err(other),
        }
    }

    // A Launch is the Start or the Replace its declaration names, answered
    // as that input is. A Launch that starts answers Started, the output at
    // Start's position; LaunchPending is the one at Launch's.
    fn launch(
        &self,
        launch_request: &signal_flow::LaunchRequest,
    ) -> Result<signal_flow::LaunchAttempt, Output> {
        use signal_flow::Answerable;
        let answered = match self.nexus.declared_launch(launch_request.clone()) {
            Ok(declared) => declared.answer(self),
            Err(refusal) => *refusal,
        };
        match answered {
            Output::LaunchPending(attempt) => Ok(attempt),
            other => Err(other),
        }
    }

    fn rehearse(
        &self,
        launch_request: &signal_flow::LaunchRequest,
    ) -> Result<signal_flow::Command, Output> {
        match self.nexus.rehearse_declared(launch_request.clone()) {
            Output::Rehearsed(command) => Ok(command),
            other => Err(other),
        }
    }

    fn bind_seat(
        &self,
        bind_seat: &signal_flow::BindSeat_Data,
    ) -> Result<signal_flow::FlowId, Output> {
        match self.nexus.bind_seat(bind_seat.clone()) {
            Output::SeatBound(flow_id) => Ok(flow_id),
            other => Err(other),
        }
    }

    fn adopt(&self, adopt: &signal_flow::Adopt_Data) -> Result<signal_flow::FlowId, Output> {
        match self.nexus.adopt(adopt.clone()) {
            Output::Adopted(flow_id) => Ok(flow_id),
            other => Err(other),
        }
    }

    // Off the gate: the restart takes it for each of its steps.
    fn harness_reset(&self, faculty: &flow_ethos::Faculty) -> Result<signal_flow::FlowId, Output> {
        use crate::harness_reset::ResetsFacultyHarnesses;
        let selected = self.nexus.select_harness_reset(faculty)?;
        match self.nexus.harness_reset_selected(&selected) {
            Output::HarnessResetCompleted(flow_id) => Ok(flow_id),
            other => Err(other),
        }
    }

    fn keep(&self, keep: &signal_flow::Keep_Data) -> Result<signal_flow::Kept_Data, Output> {
        match self.nexus.keep_handover(keep.clone()) {
            Output::Kept(kept) => Ok(kept),
            other => Err(other),
        }
    }

    fn drop(&self, drop: &signal_flow::Drop_Data) -> Result<signal_flow::Dropped_Data, Output> {
        match self.nexus.drop_handover(drop.clone()) {
            Output::Dropped(dropped) => Ok(dropped),
            other => Err(other),
        }
    }

    fn glance(&self, address: &signal_flow::Address) -> Result<Vec<signal_flow::Heading>, Output> {
        match self.nexus.glance_handover(address.clone()) {
            Output::Glanced(headings) => Ok(headings),
            other => Err(other),
        }
    }

    fn read(&self, address: &signal_flow::Address) -> Result<Vec<signal_flow::Section>, Output> {
        match self.nexus.read_handover(address.clone()) {
            Output::Handover(sections) => Ok(sections),
            other => Err(other),
        }
    }

    fn cancel(
        &self,
        request_id: &signal_flow::RequestId,
    ) -> Result<signal_flow::RequestId, Output> {
        match self.nexus.cancel(request_id, &self.origin) {
            Output::Cancelled(cancelled) => Ok(cancelled),
            other => Err(other),
        }
    }

    fn silence(
        &self,
        request_id: &signal_flow::RequestId,
    ) -> Result<signal_flow::RequestId, Output> {
        match self.nexus.silence(request_id) {
            Output::Silenced(silenced) => Ok(silenced),
            other => Err(other),
        }
    }

    fn clear(&self, address: &signal_flow::Address) -> Result<Vec<signal_flow::RequestId>, Output> {
        match self.nexus.clear(address) {
            Output::Cleared(cleared) => Ok(cleared),
            other => Err(other),
        }
    }

    fn clear_all(&self) -> Result<Vec<signal_flow::RequestId>, Output> {
        match self.nexus.clear_all() {
            Output::AllCleared(cleared) => Ok(cleared),
            other => Err(other),
        }
    }

    fn push(&self, push: &signal_flow::Push_Data) -> Result<Vec<signal_flow::RequestId>, Output> {
        match self.nexus.push(&push.address, &push.priority) {
            Output::Pushed(pushed) => Ok(pushed),
            other => Err(other),
        }
    }

    fn queues(&self) -> Result<Vec<signal_flow::Queue>, Output> {
        match self.nexus.queues() {
            Output::QueuesAtAddresses(queues) => Ok(queues),
            other => Err(other),
        }
    }

    fn hot(&self) -> Result<Vec<signal_flow::Warmth>, Output> {
        match self.nexus.hot() {
            Output::Hot(warmth) => Ok(warmth),
            other => Err(other),
        }
    }

    // No calling process stands behind it: Unbound asks.
    fn remind(&self, remind: &signal_flow::Remind_Data) -> Result<signal_flow::RequestId, Output> {
        match self
            .nexus
            .remind(remind.clone(), signal_flow::SentBy::Unbound)
        {
            Output::Reminded(reminded) => Ok(reminded),
            other => Err(other),
        }
    }

    fn answer(&self, request_id: &signal_flow::RequestId) -> Result<signal_flow::Reading, Output> {
        match OperatesOnRequestsAndQueues::answer(self.nexus, request_id) {
            Output::Answered(answer) => Ok(answer),
            other => Err(other),
        }
    }

    // No calling process stands behind it: the closer is recorded as None.
    // A CloseRequest from a connection is answered with the process the
    // connection showed (connection_adapter).
    fn close_request(
        &self,
        request_id: &signal_flow::RequestId,
    ) -> Result<signal_flow::RequestId, Output> {
        match self
            .nexus
            .close_request_from(request_id, None, &self.origin)
        {
            Output::RequestClosed(closed) => Ok(closed),
            other => Err(other),
        }
    }
}

/// A running Nexus answering one meta input, from the meta peer as the
/// Nexus read it: whoever resolves a queue delivery is recorded. The
/// generated `Answerable` dispatch calls one capability per input; each
/// yields the output at its input's position, and any other answer as its
/// error arm.
struct MetaCall<'nexus> {
    nexus: &'nexus RunningNexus,
    resolver: Option<meta_signal_flow::ResolverIdentity>,
}

impl meta_signal_flow::Answering for MetaCall<'_> {
    fn admit_caller_only(
        &self,
        caller: &meta_signal_flow::CallerOnlyIdentity,
    ) -> Result<signal_flow::HarnessResetRefusal, meta_signal_flow::Output> {
        use crate::store::caller_only::RecognizesCallerOnly;
        use meta_signal_flow::Output;
        Err(match self.nexus.store.admit_caller_only(caller) {
            Ok(()) => Output::CallerOnlyAdmitted(caller.clone()),
            Err(rejected) => Output::CallerOnlyRejected(rejected),
        })
    }

    fn remove_caller_only(
        &self,
        flow_id: &signal_flow::FlowId,
    ) -> Result<signal_flow::Refusal, meta_signal_flow::Output> {
        use crate::store::caller_only::RecognizesCallerOnly;
        use meta_signal_flow::Output;
        Err(match self.nexus.store.remove_caller_only(flow_id) {
            Ok(()) => Output::CallerOnlyRemoved(flow_id.clone()),
            Err(rejected) => Output::CallerOnlyRejected(rejected),
        })
    }

    fn register(
        &self,
        register: &meta_signal_flow::Register_Data,
    ) -> Result<signal_flow::FlowId, meta_signal_flow::Output> {
        use crate::registering::{RegistersRunningSession, RegistrationKind};
        match self.nexus.register_running_session(
            &register.address,
            &register.session,
            RegistrationKind::Owner,
        ) {
            meta_signal_flow::Output::Registered(id) => Ok(id),
            refusal => Err(refusal),
        }
    }

    fn register_visitor(
        &self,
        register: &meta_signal_flow::RegisterVisitor_Data,
    ) -> Result<meta_signal_flow::DeliveryRejection, meta_signal_flow::Output> {
        use crate::registering::{RegistersRunningSession, RegistrationKind};
        Err(self.nexus.register_running_session(
            &register.address,
            &register.session,
            RegistrationKind::Visitor,
        ))
    }

    fn export_database(
        &self,
        path: &meta_signal_flow::generated::signal::Path,
    ) -> Result<meta_signal_flow::DatabaseExported_Data, meta_signal_flow::Output> {
        use crate::store::ExportsDatabase;
        let refused = |detail| {
            meta_signal_flow::Output::DatabaseExportRefused(meta_signal_flow::StoreFailure(detail))
        };
        let destination = std::path::Path::new(&path.0);
        if !destination.is_absolute() {
            return Err(refused("destination must be absolute".into()));
        }
        let snapshot = self
            .nexus
            .store
            .export(destination)
            .map_err(|error| refused(error.to_string()))?;
        let snapshot =
            i64::try_from(snapshot.value()).map_err(|error| refused(error.to_string()))?;
        Ok(meta_signal_flow::DatabaseExported_Data {
            destination: meta_signal_flow::generated::signal::Destination(path.clone()),
            snapshot: meta_signal_flow::Snapshot(snapshot),
        })
    }

    fn configure_socket_link(
        &self,
        change: &meta_signal_flow::SocketLinkChange,
    ) -> Result<meta_signal_flow::SocketLinkChange, meta_signal_flow::Output> {
        use store::socket_links::ConfiguresSocketLinks;
        let _turn = self
            .nexus
            .dispatch_gate
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        self.nexus
            .store
            .configure_socket_link(change)
            .map_err(meta_signal_flow::Output::SocketLinkRefused)?;
        if let meta_signal_flow::SocketLinkChange::OrdinaryMcp(Some(stored)) = change {
            use socket_link::NamesFlowTool;
            socket_link::NexusExecutable.report_ignored(&stored.0);
        }
        Ok(change.clone())
    }

    // Faculties is appended without moving a wire ordinal; its answer is
    // selected explicitly, never by its ordinal pair.
    fn faculties(&self) -> Result<meta_signal_flow::ConfigureRefusal, meta_signal_flow::Output> {
        use store::faculties::ReadsFaculties;
        Err(match self.nexus.store.faculties_answer() {
            Ok(directory) => meta_signal_flow::Output::FacultyDirectory(directory),
            Err(error) => {
                meta_signal_flow::Output::Refused(meta_signal_flow::Refused_Data::StoreRefused(
                    meta_signal_flow::StoreFailure(error.to_string()),
                ))
            }
        })
    }

    fn permaflow_definitions(
        &self,
    ) -> Result<meta_signal_flow::FlowRegistrationRejection, meta_signal_flow::Output> {
        use store::faculties::ReadsFaculties;
        Err(match self.nexus.store.permaflow_definitions() {
            Ok(definitions) => meta_signal_flow::Output::PermaflowDefinitions(definitions),
            Err(error) => {
                meta_signal_flow::Output::Refused(meta_signal_flow::Refused_Data::StoreRefused(
                    meta_signal_flow::StoreFailure(error.to_string()),
                ))
            }
        })
    }

    // Harnesses is appended like Faculties: its answer is selected
    // explicitly, never by its ordinal pair.
    fn harnesses(&self) -> Result<meta_signal_flow::ResetRejection, meta_signal_flow::Output> {
        use store::harness_features::ReadsHarnessFeatures;
        Err(match self.nexus.store.harness_declarations_answer() {
            Ok(declarations) => meta_signal_flow::Output::HarnessDeclarations(declarations),
            Err(error) => {
                meta_signal_flow::Output::Refused(meta_signal_flow::Refused_Data::StoreRefused(
                    meta_signal_flow::StoreFailure(error.to_string()),
                ))
            }
        })
    }

    fn socket_link_configuration(
        &self,
    ) -> Result<meta_signal_flow::SocketLinkSettings, meta_signal_flow::Output> {
        use store::socket_links::ConfiguresSocketLinks;
        self.nexus.store.socket_link_settings().map_err(|error| {
            meta_signal_flow::Output::SocketLinkRefused(
                meta_signal_flow::SocketLinkRefused_Data::StoreRefused(
                    meta_signal_flow::StoreFailure(error.to_string()),
                ),
            )
        })
    }

    // A direct dispatch of the subscription answers its first frame; a meta
    // connection streams the rest (`serve_meta`).
    fn configuration(
        &self,
    ) -> Result<meta_signal_flow::ConfigurationSnapshot, meta_signal_flow::Output> {
        use observe_configuration::ObservesConfiguration;
        match self.nexus.configuration_response() {
            meta_signal_flow::Output::Configuration(snapshot) => Ok(snapshot),
            other => Err(other),
        }
    }

    fn inspect_model_effort(
        &self,
        model: &flow_ethos::Model,
    ) -> Result<meta_signal_flow::ModelEffortRange, meta_signal_flow::Output> {
        use store::effort_configuration::ReadsEffort;
        self.nexus.store.model_effort_range(model).map_err(|error| {
            meta_signal_flow::Output::Refused(meta_signal_flow::Refused_Data::StoreRefused(
                meta_signal_flow::StoreFailure(error.to_string()),
            ))
        })
    }

    // A declared family replaces the committed family whole, and this Nexus
    // takes the changed configuration at once.
    fn configure(
        &self,
        configuration_change: &meta_signal_flow::ConfigurationChange,
    ) -> Result<meta_signal_flow::ConfigurationChange, meta_signal_flow::Output> {
        match self
            .nexus
            .configure_meta(store::ConfigurationEdit::Declare(Box::new(
                configuration_change.clone(),
            ))) {
            meta_signal_flow::Output::Configured(change) => Ok(change),
            other => Err(other),
        }
    }

    fn inspect_consume_reset_endpoint(
        &self,
    ) -> Result<meta_signal_flow::ConsumeResetEndpointSelection, meta_signal_flow::Output> {
        use store::codex_reset_endpoint::SelectsCodexReset;
        let selection = self.nexus.store.codex_reset_selection().map_err(|error| {
            meta_signal_flow::Output::Refused(meta_signal_flow::Refused_Data::StoreRefused(
                meta_signal_flow::StoreFailure(error.to_string()),
            ))
        })?;
        Ok(meta_signal_flow::ConsumeResetEndpointSelection {
            reset_endpoint_override: meta_signal_flow::ResetEndpointOverride(selection.explicit),
            selected_reset_endpoint: meta_signal_flow::SelectedResetEndpoint(
                selection.endpoint.map(|record| record.codex_endpoint_key),
            ),
        })
    }

    fn consume_reset(
        &self,
        reset_request: &meta_signal_flow::ResetRequest,
    ) -> Result<meta_signal_flow::ResetOutcome, meta_signal_flow::Output> {
        use store::codex_reset_endpoint::SelectsCodexReset;
        let unavailable = || {
            meta_signal_flow::Output::ResetRejected(
                meta_signal_flow::ResetRejection::AdapterUnavailable,
            )
        };
        let record = self
            .nexus
            .store
            .codex_reset_selection()
            .map_err(|_| unavailable())?
            .endpoint
            .ok_or_else(unavailable)?;
        let endpoint = crate::codex::CodexEndpoint::from(&record.codex_endpoint);
        // This is an account RPC. It never starts a thread or sends a model.
        self.nexus
            .codex_endpoints
            .current()
            .adapter_of(&endpoint, "")
            .consume_reset_credit(reset_request)
            .map_err(|_| unavailable())
    }

    fn register_flow(&self, flow_node: &FlowNode) -> Result<FlowNode, meta_signal_flow::Output> {
        let nexus = self.nexus;
        if !nexus.herdr.validate_registration(flow_node) {
            return Err(meta_signal_flow::Output::FlowRegistrationRejected(
                meta_signal_flow::FlowRegistrationRejection::UnknownOrUnclaimedIdentity,
            ));
        }
        match nexus.store.register_flow(flow_node.clone()) {
            Ok(store::FlowRegistration::Registered(node)) => Ok(*node),
            Ok(store::FlowRegistration::ConflictingBinding) => {
                Err(meta_signal_flow::Output::FlowRegistrationRejected(
                    meta_signal_flow::FlowRegistrationRejection::ConflictingBinding,
                ))
            }
            Err(_) => Err(meta_signal_flow::Output::FlowRegistrationRejected(
                meta_signal_flow::FlowRegistrationRejection::StoreRefused,
            )),
        }
    }

    fn meta_bind_existing(
        &self,
        meta_bind_existing: &meta_signal_flow::MetaBindExisting,
    ) -> Result<meta_signal_flow::BoundExisting, meta_signal_flow::Output> {
        let nexus = self.nexus;
        let request = meta_bind_existing.clone();
        let container = request.flow_container;
        if !container.is_well_formed() || !container.socket_is_live() {
            return Err(meta_signal_flow::Output::BindExistingRejected(
                meta_signal_flow::BindExistingRejection::ContainerUnavailable,
            ));
        }
        if !container.process_identity.is_live_process() {
            return Err(meta_signal_flow::Output::BindExistingRejected(
                meta_signal_flow::BindExistingRejection::ContainerIdentityMismatch,
            ));
        }

        let binding = request.flow_binding;
        let flow_id = binding.flow_id.clone();
        let refusal = |reason| {
            meta_signal_flow::FlowBindingResult::Refused(meta_signal_flow::RefusedFlowBinding {
                flow_id: flow_id.clone(),
                flow_binding_refusal_reason: reason,
            })
        };
        let result = match nexus.verified_seat_node(
            &container.herdr_session_name.0,
            &request.address,
            &binding,
        ) {
            Err(reason) => refusal(reason),
            Ok(node) => {
                let role = signal_flow::CallerIdentity {
                    flow_id: flow_id.clone(),
                    aspect: binding.aspect.clone(),
                    model_name: binding.model_name.clone(),
                };
                use crate::codex_authority::ReadsCodexAuthority;
                let responder = nexus.adoption_codex_endpoint(&node, &role.model_name.0);
                match nexus.store.adopt_existing_flow(
                    node,
                    role,
                    request.address,
                    &binding,
                    None,
                    responder,
                ) {
                    Ok(store::ExistingSeatAdoption::Bound(_)) => {
                        meta_signal_flow::FlowBindingResult::Bound(
                            meta_signal_flow::BoundFlowBinding {
                                flow_id,
                                flow_lifecycle: meta_signal_flow::FlowLifecycle::AdoptedActive,
                            },
                        )
                    }
                    Ok(store::ExistingSeatAdoption::Refused(reason)) => refusal(reason),
                    Err(_) => {
                        return Err(meta_signal_flow::Output::BindExistingRejected(
                            meta_signal_flow::BindExistingRejection::StoreRefused,
                        ));
                    }
                }
            }
        };
        Ok(meta_signal_flow::BoundExisting {
            flow_container: container,
            flow_binding_result: result,
        })
    }

    // The meta surface resets the harness as the ordinary socket does, off the gate,
    // taking it for its steps.
    fn harness_reset(
        &self,
        faculty: &flow_ethos::Faculty,
    ) -> Result<signal_flow::FlowId, meta_signal_flow::Output> {
        use crate::generated::overriding::{AdmitsPermaflowControl, Subject};
        use crate::harness_reset::ResetsFacultyHarnesses;
        let selected = self
            .nexus
            .select_harness_reset(faculty)
            .map_err(AnswersOnMeta::into_meta)?;
        let _effect = self
            .nexus
            .machine_control(Subject::Permaflow(selected.address.clone()))?;
        match self.nexus.harness_reset_selected(&selected).into_meta() {
            meta_signal_flow::Output::HarnessResetCompleted(flow_id) => Ok(flow_id),
            other => Err(other),
        }
    }

    fn type_message(
        &self,
        delivery_request: &meta_signal_flow::DeliveryRequest,
    ) -> Result<meta_signal_flow::VisibleDelivery, meta_signal_flow::Output> {
        use crate::generated::overriding::AdmitsPermaflowControl;
        let _effect = self
            .nexus
            .machine_control(crate::generated::overriding::Subject::Named(
                delivery_request.flow_id.clone(),
            ))?;
        match DeliversMessages::deliver(self.nexus, delivery_request.clone()) {
            meta_signal_flow::Output::MessageTyped(delivery) => Ok(delivery),
            other => Err(other),
        }
    }

    fn vet(
        &self,
        delivery_request: &meta_signal_flow::DeliveryRequest,
    ) -> Result<(), meta_signal_flow::Output> {
        match self.nexus.vet(delivery_request) {
            meta_signal_flow::Output::Vetted => Ok(()),
            other => Err(other),
        }
    }

    fn command(
        &self,
        command_request: &meta_signal_flow::CommandRequest,
    ) -> Result<meta_signal_flow::CommandOutcome, meta_signal_flow::Output> {
        use crate::generated::overriding::AdmitsPermaflowControl;
        let _effect = self
            .nexus
            .machine_control(crate::generated::overriding::Subject::Named(
                command_request.flow_id.clone(),
            ))?;
        use crate::delivery::DeliversOwnerCommands;
        match self.nexus.owner_command(command_request.clone()) {
            meta_signal_flow::Output::Commanded(outcome) => Ok(outcome),
            other => Err(other),
        }
    }

    fn resolve_peer(
        &self,
        process_identity: &meta_signal_flow::ProcessIdentity,
    ) -> Result<signal_flow::CallerIdentity, meta_signal_flow::Output> {
        match self.nexus.resolve_peer(process_identity) {
            meta_signal_flow::Output::PeerResolved(caller) => Ok(caller),
            other => Err(other),
        }
    }

    fn read_events(
        &self,
        flow_id: &signal_flow::FlowId,
    ) -> Result<meta_signal_flow::EventsRead_Data, meta_signal_flow::Output> {
        match self.nexus.read_events(flow_id.clone()) {
            meta_signal_flow::Output::EventsRead(events) => Ok(events),
            other => Err(other),
        }
    }

    fn read_queue_deliveries(
        &self,
        address: &signal_flow::Address,
    ) -> Result<meta_signal_flow::QueueDeliveriesRead_Data, meta_signal_flow::Output> {
        match self.nexus.read_queue_deliveries(address.clone()) {
            meta_signal_flow::Output::QueueDeliveriesRead(deliveries) => Ok(deliveries),
            other => Err(other),
        }
    }

    fn read_send_outcomes(
        &self,
    ) -> Result<Vec<meta_signal_flow::VisibleSendOutcomeRecord>, meta_signal_flow::Output> {
        self.nexus
            .store
            .read_send_outcomes()
            .map(|records| {
                records
                    .iter()
                    .map(crate::message_projection::ProjectsSendOutcomeRecord::visible_send_outcome_record)
                    .collect()
            })
            .map_err(|_| {
                meta_signal_flow::Output::ReadSendOutcomesRejected
            })
    }

    fn observe_legacy_archive(
        &self,
    ) -> Result<Vec<meta_signal_flow::VisibleLegacyArchiveEntry>, meta_signal_flow::Output> {
        use store::queue_delivery::AccountsQueueDelivery;
        self.nexus
            .store
            .observe_legacy_archive()
            .map(|archive| {
                archive
                    .iter()
                    .map(crate::message_projection::ProjectsLegacyArchiveEntry::visible_legacy_archive_entry)
                    .collect()
            })
            .map_err(|error| {
                meta_signal_flow::Output::ObserveLegacyArchiveRejected(
                    meta_signal_flow::StoreFailure(error.to_string()),
                )
            })
    }

    fn debug(
        &self,
        address: &signal_flow::Address,
    ) -> Result<meta_signal_flow::DebugSnapshot, meta_signal_flow::Output> {
        self.nexus.store.debug_snapshot(address).map_err(|error| {
            meta_signal_flow::Output::Refused(meta_signal_flow::Refused_Data::StoreRefused(
                meta_signal_flow::StoreFailure(error.to_string()),
            ))
        })
    }

    // Whoever resolves it is recorded; a peer that could not be read is
    // process 0.
    fn resolve_queue_delivery(
        &self,
        queue_delivery_resolution: &meta_signal_flow::QueueDeliveryResolution,
    ) -> Result<meta_signal_flow::QueueDeliveryResolved_Data, meta_signal_flow::Output> {
        use crate::peer::NamesMetaPeer;
        let nexus = self.nexus;
        let resolver = self
            .resolver
            .clone()
            .unwrap_or_else(|| nexus.meta_resolver(None));
        match nexus.resolve_queue_delivery(queue_delivery_resolution.clone(), resolver) {
            meta_signal_flow::Output::QueueDeliveryResolved(resolved) => Ok(resolved),
            other => Err(other),
        }
    }

    fn abandon_queue_delivery(
        &self,
        request: &meta_signal_flow::AbandonQueueDelivery_Data,
    ) -> Result<meta_signal_flow::QueueDeliveryAbandoned_Data, meta_signal_flow::Output> {
        use crate::peer::NamesMetaPeer;
        use crate::reminding::CountsUnixSeconds;
        use crate::store::queue_delivery::AccountsQueueDelivery;
        use meta_signal_flow::{
            AbandonmentCause, AbandonmentRecord, Output, QueueDeliveryAbandoned_Data, UnixSeconds,
        };
        let nexus = self.nexus;
        let resolver = self
            .resolver
            .clone()
            .unwrap_or_else(|| nexus.meta_resolver(None));
        let record = AbandonmentRecord {
            abandonment_cause: AbandonmentCause::Owner(resolver),
            queue_resolution_reason: request.queue_resolution_reason.clone(),
            unix_seconds: UnixSeconds(std::time::SystemTime::now().seconds_since_epoch()),
        };
        match nexus
            .store
            .abandon_queue_delivery(&request.queue_attempt_id.0, record.clone())
        {
            Ok(Ok(address)) => Ok(QueueDeliveryAbandoned_Data {
                address,
                abandonment_record: record,
            }),
            Ok(Err(refusal)) => Err(Output::AbandonQueueDeliveryRejected(refusal)),
            Err(error) => Err(Output::Refused(
                meta_signal_flow::Refused_Data::StoreRefused(meta_signal_flow::StoreFailure(
                    error.to_string(),
                )),
            )),
        }
    }

    fn inspect(
        &self,
        address: &signal_flow::Address,
    ) -> Result<meta_signal_flow::Inspected_Data, meta_signal_flow::Output> {
        use crate::repairing::RepairsFromMeta;
        match self.nexus.inspect(address.clone()) {
            meta_signal_flow::Output::Inspected(inspected) => Ok(inspected),
            other => Err(other),
        }
    }

    fn debug_delivery(
        &self,
        request_id: &signal_flow::RequestId,
    ) -> Result<meta_signal_flow::DeliveryDebugged_Data, meta_signal_flow::Output> {
        use crate::store::logical_delivery::RecordsLogicalDeliveries;
        match self.nexus.store.debug_delivery(request_id) {
            Ok(Some(delivery)) => Ok(delivery),
            Ok(None) => Err(meta_signal_flow::Output::DebugDeliveryRejected(
                meta_signal_flow::DebugDeliveryRejected_Data::UnknownRequest,
            )),
            Err(_) => Err(meta_signal_flow::Output::DebugDeliveryRejected(
                meta_signal_flow::DebugDeliveryRejected_Data::StoreRefused,
            )),
        }
    }

    fn rebind(
        &self,
        rebind: &meta_signal_flow::Rebind_Data,
    ) -> Result<signal_flow::Address, meta_signal_flow::Output> {
        use crate::repairing::RepairsFromMeta;
        match self.nexus.rebind(rebind.clone()) {
            meta_signal_flow::Output::Rebound(address) => Ok(address),
            other => Err(other),
        }
    }

    fn withdraw(
        &self,
        withdraw: &meta_signal_flow::Withdraw_Data,
    ) -> Result<(), meta_signal_flow::Output> {
        use crate::repairing::RepairsFromMeta;
        match self.nexus.withdraw(withdraw.clone()) {
            meta_signal_flow::Output::Withdrawn => Ok(()),
            other => Err(other),
        }
    }

    // ObserveConfiguration answers Configuration, the output at
    // Configuration's position; Unconfigured is the one at its own.
    fn observe_configuration(&self) -> Result<(), meta_signal_flow::Output> {
        use observe_configuration::ObservesConfiguration;
        match self.nexus.configuration_response() {
            meta_signal_flow::Output::Unconfigured => Ok(()),
            other => Err(other),
        }
    }

    fn remove(
        &self,
        removal: &meta_signal_flow::Removal,
    ) -> Result<meta_signal_flow::Removal, meta_signal_flow::Output> {
        match self
            .nexus
            .configure_meta(store::ConfigurationEdit::Remove(removal.clone()))
        {
            meta_signal_flow::Output::Removed(removed) => Ok(removed),
            other => Err(other),
        }
    }

    // The replies are appended, not paired by ordinal with existing replies.
    fn inspect_missing_handover(
        &self,
        address: &signal_flow::Address,
    ) -> Result<signal_flow::CallerResolutionRejection, meta_signal_flow::Output> {
        use crate::store::pending_handover::RepairsMissingHandover;
        use meta_signal_flow::Output;
        Err(match self.nexus.store.inspect_missing_handover(address) {
            Ok(exact) => Output::MissingHandoverInspected(exact),
            Err(refusal) => Output::MissingHandoverRefused(refusal),
        })
    }

    fn settle_missing_handover(
        &self,
        expected: &meta_signal_flow::MissingHandover,
    ) -> Result<meta_signal_flow::Refused_Data, meta_signal_flow::Output> {
        use crate::store::pending_handover::RepairsMissingHandover;
        use meta_signal_flow::Output;
        Err(match self.nexus.store.settle_missing_handover(expected) {
            Ok(exact) => Output::MissingHandoverSettled(exact),
            Err(refusal) => Output::MissingHandoverRefused(refusal),
        })
    }

    fn settle_retired_claude_start(
        &self,
        expected: &meta_signal_flow::RetiredClaudeStart,
    ) -> Result<meta_signal_flow::ReadEventsRejected_Data, meta_signal_flow::Output> {
        use crate::launching::SettlesAttestedClaudeStart;
        use meta_signal_flow::Output;
        // The typed replies are appended; the positional answer is unused.
        Err(match self.nexus.settle_attested_claude_start(expected) {
            Ok(()) => Output::RetiredClaudeStartSettled(expected.clone()),
            Err(refusal) => Output::RetiredClaudeStartRefused(refusal),
        })
    }

    fn force_assign(
        &self,
        input: &meta_signal_flow::ForceAssign_Data,
    ) -> Result<meta_signal_flow::ForceAssigned_Data, meta_signal_flow::Output> {
        use crate::generated::starter::DerivesHarness;
        use crate::herdr::ReadsNamedPane;
        use crate::herdr::launch::ClaimsNativeIdentity;
        use crate::store::NamesConfiguredModel;
        use crate::store::metaflow_declaration::ReadsMetaflowDeclarations;
        use meta_signal_flow::{ForceAssignRejected_Data, Output, Refused_Data, StoreFailure};

        let nexus = self.nexus;
        let _configuration = nexus.store.effect_epochs.configuring();
        let refusal =
            |detail: String| Output::Refused(Refused_Data::StoreRefused(StoreFailure(detail)));
        let refused = |error: crate::store::StoreError| refusal(error.to_string());
        if nexus
            .store
            .metaflow_declaration(&input.address)
            .map_err(refused)?
            .is_none()
        {
            return Err(Output::ForceAssignRejected(
                ForceAssignRejected_Data::UnknownAddress,
            ));
        }
        let model_unconfigured =
            || Output::ForceAssignRejected(ForceAssignRejected_Data::ModelUnconfigured);
        let model = nexus
            .store
            .configured_model(&input.address)
            .map_err(refused)?
            .ok_or_else(model_unconfigured)?;
        // Read the named pane only. In particular, neither a reported model
        // nor a native-session witness can disprove the caller's placement.
        let route = match nexus.herdr.named_pane_route(&input.seat_pane) {
            herdr::PaneRoute::Shown(route) => route,
            herdr::PaneRoute::NotShown => {
                return Err(Output::ForceAssignRejected(
                    ForceAssignRejected_Data::PaneAbsent,
                ));
            }
            herdr::PaneRoute::Unreadable => {
                return Err(Output::ForceAssignRejected(
                    ForceAssignRejected_Data::HerdrUnavailable,
                ));
            }
        };
        let harness = nexus.codex_endpoints.current().harness_for(model.as_str());
        let id = signal_flow::FlowId(
            nexus
                .herdr
                .claim_flow_identity(&harness, &input.native_session_id.0)
                .map_err(refusal)?,
        );
        let _turn = nexus
            .dispatch_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        // Model and declaration edits on the meta service cannot cross
        // the held configuration turn. The native read held no dispatch.
        let caller = self
            .resolver
            .clone()
            .unwrap_or_else(|| nexus.meta_resolver(None));
        nexus
            .store
            .effect_epochs
            .assign(&input.address, || {
                nexus.store.force_assign(store::force_assign::Assignment {
                    address: &input.address,
                    flow_id: id,
                    native_session: &input.native_session_id,
                    route,
                    model: signal_flow::ModelName(model),
                    harness_kind: harness,
                    caller,
                })
            })
            .map_err(refused)
    }

    fn readdress(
        &self,
        readdress: &meta_signal_flow::Readdress_Data,
    ) -> Result<meta_signal_flow::CommandRejection, meta_signal_flow::Output> {
        use crate::readdressing::ReaddressesPermaflows;
        Err(match self.nexus.readdress_permaflow(readdress) {
            Ok(moved) => meta_signal_flow::Output::Readdressed(moved),
            Err(refusal) => meta_signal_flow::Output::ReaddressRefused(refusal),
        })
    }

    // The override panel, at the root of the meta Signal: each override is
    // recorded as a transition of the flow it acts on, the cause Overridden
    // (`overriding`).
    fn set_state(
        &self,
        set_state: &meta_signal_flow::SetState_Data,
    ) -> Result<meta_signal_flow::StateSet_Data, meta_signal_flow::Output> {
        use crate::generated::overriding::{
            EntersByOverride, HeedsOverrides, Subject, Transitioned,
        };
        let nexus = self.nexus;
        let _turn = nexus
            .dispatch_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let seat = nexus.seat_named(Subject::Named(set_state.flow_id.clone()))?;
        use crate::store::down::RecordsDown;
        if set_state.state == meta_signal_flow::State::Down
            || !matches!(nexus.store.down(&seat.address), Ok(None))
        {
            return Err(meta_signal_flow::Output::Refused(
                meta_signal_flow::Refused_Data::StoreRefused(meta_signal_flow::StoreFailure(
                    "Use TakeDown or Start at the address.".into(),
                )),
            ));
        }
        let applied = nexus
            .store
            .set_forced_activity(&seat, &set_state.state)
            .map_err(|error| {
                meta_signal_flow::Output::Refused(meta_signal_flow::Refused_Data::StoreRefused(
                    meta_signal_flow::StoreFailure(error.to_string()),
                ))
            })?;
        if !applied {
            nexus.record_override(Transitioned {
                seat,
                transition: set_state.state.overridden(),
            })?;
        }
        Ok(meta_signal_flow::StateSet_Data {
            flow_id: set_state.flow_id.clone(),
            state: set_state.state.clone(),
        })
    }

    // The flow is sent its handover warning now, whatever its context: the
    // words its model's handover policy configures, then the path its
    // crystallization is written at, as a MiddleAbrupt Notice from Flow,
    // reaching it at its next tool boundary.
    fn crystallize_now(
        &self,
        flow_id: &signal_flow::FlowId,
    ) -> Result<signal_flow::FlowId, meta_signal_flow::Output> {
        use crate::generated::overriding::AdmitsPermaflowControl;
        let _effect = self
            .nexus
            .machine_control(crate::generated::overriding::Subject::Named(
                flow_id.clone(),
            ))?;
        use crate::generated::overriding::{
            EntersByOverride, HeedsOverrides, Subject, Transitioned,
        };
        use crate::handover_reminding::{HandoverReminderNotice, RendersHandoverWarning};
        use crate::store::ReadsFlowRows;
        use crate::store::context::NamesFlowModel;
        use crate::store::handover_configuration::ReadsHandoverConfiguration;
        use crate::store::logical_delivery::RecordsLogicalDeliveries;
        use crate::store::metaflow::SleepsMetaflows;
        use crate::waking::SleepsAndWakesSeats;
        use meta_signal_flow::{Output, Refused_Data, State, StoreFailure};
        let nexus = self.nexus;
        let address = {
            let _turn = nexus
                .dispatch_gate
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            let seat = nexus.seat_named(Subject::Named(flow_id.clone()))?;
            // A flow with no harness, ended or no longer its metaflow's,
            // has nobody to ask.
            let live = matches!(
                nexus.store.flow_node(&flow_id.0),
                Ok(Some(node)) if node.flow_lifecycle.is_live()
            );
            let awake = matches!(
                nexus.store.metaflow_awake_as(&flow_id.0),
                Ok(Some(metaflow)) if metaflow.address == seat.address
            );
            if !(live && awake) {
                return Err(Output::Refused(Refused_Data::Unharnessed(flow_id.clone())));
            }
            let model = nexus.store.flow_model(&flow_id.0).ok().flatten();
            let words = match nexus.store.handover_policies() {
                Ok(meta_signal_flow::HandoverPoliciesConfiguration::Configured(policies)) => {
                    policies
                        .into_iter()
                        .find(|policy| Some(&policy.model_name.0) == model.as_ref())
                        .map(|policy| policy.reminder_text.0)
                        .unwrap_or_default()
                }
                Ok(meta_signal_flow::HandoverPoliciesConfiguration::Unconfigured) => String::new(),
                Err(error) => {
                    return Err(Output::Refused(Refused_Data::StoreRefused(StoreFailure(
                        error.to_string(),
                    ))));
                }
            };
            let warning = HandoverReminderNotice {
                address: seat.address.clone(),
                text: words,
                generation: 0,
            }
            .notice_text(&flow_id.0);
            use crate::request_waking::WakesSleepingPermaflow;
            let message = signal_flow::Message::MiddleAbrupt(signal_flow::Request::Notice(
                warning.trim_start().to_owned(),
            ));
            match nexus.store.accept_logical_delivery(
                &seat.address,
                signal_flow::SentBy::Flow,
                message.queued_delivery(),
                message,
                None,
            ) {
                Ok(signal_flow::PrivateSendResponse::SendAccepted(_)) => {}
                Ok(refused) => {
                    return Err(Output::Refused(Refused_Data::StoreRefused(StoreFailure(
                        format!("{refused:?}"),
                    ))));
                }
                Err(error) => {
                    return Err(Output::Refused(Refused_Data::StoreRefused(StoreFailure(
                        error.to_string(),
                    ))));
                }
            }
            nexus.record_override(Transitioned {
                seat: seat.clone(),
                transition: State::Crystallizing.overridden(),
            })?;
            seat.address
        };
        // Handed over off the gate, as any queued MiddleAbrupt request is; a
        // held Nexus keeps it queued.
        nexus.drain_awake(&address);
        Ok(flow_id.clone())
    }

    // The fresh flow is started from the permaflow's crystallization and
    // confirmed first; its Started is the event the rest answers: the old
    // flow's running turn is interrupted and its harness closed, so no turn
    // of it runs on against tool calls refused FlowEnded. The reap owed at
    // that Started finds the pane gone and settles.
    fn renew(
        &self,
        address: &signal_flow::Address,
    ) -> Result<signal_flow::FlowId, meta_signal_flow::Output> {
        use crate::generated::overriding::AdmitsPermaflowControl;
        let _effect =
            self.nexus
                .machine_control(crate::generated::overriding::Subject::Permaflow(
                    address.clone(),
                ))?;
        use crate::delivery::lease::LeasesPanes;
        use crate::generated::memory::RefreshCaller;
        use crate::generated::operation::Operation;
        use crate::generated::overriding::{
            EntersByOverride, HeedsOverrides, InterruptsRunningTurns, Seat, Transitioned,
        };
        use crate::herdr::{PanePresence, ReadsHerdrPanes};
        use crate::performing::Performs;
        use crate::store::ReadsFlowRows;
        use crate::store::address_hold::HoldsLaunchAddress;
        use crate::store::harness_reset::RecordsHarnessResets;
        use crate::store::metaflow::SleepsMetaflows;
        use crate::store::successor::SuccessionCause;
        use crate::waking::{
            AtStop, HoldsWakingMetaflows, KeptAtStop, RestsEndedAwake, SleepsAndWakesSeats,
            WakesInParts,
        };
        use meta_signal_flow::{Output, Refused_Data, State, StoreFailure};
        use signal_flow::{HerdrRouteSelection, RefreshRejection};
        let nexus = self.nexus;
        let unrenewed = |rejection| Err(Output::Refused(Refused_Data::Unrenewed(rejection)));
        let turn = nexus
            .dispatch_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        use crate::store::down::RecordsDown;
        match nexus.store.down(address) {
            Ok(None) => {}
            Ok(Some(_)) => return unrenewed(RefreshRejection::NotAwake),
            Err(error) => {
                return Err(Output::Refused(Refused_Data::StoreRefused(StoreFailure(
                    error.to_string(),
                ))));
            }
        }
        let Some(lock) = nexus.waking.hold(address) else {
            return unrenewed(RefreshRejection::Locked);
        };
        nexus.rest_ended_awake(address);
        let metaflow = match nexus.store.metaflow(address) {
            Ok(Some(metaflow)) => metaflow,
            Ok(None) => {
                return Err(Output::Refused(Refused_Data::UnknownAddress(
                    address.clone(),
                )));
            }
            Err(error) => {
                return Err(Output::Refused(Refused_Data::StoreRefused(StoreFailure(
                    error.to_string(),
                ))));
            }
        };
        let flow_ethos::State::Awake(flow_id) = metaflow.state.clone() else {
            return unrenewed(RefreshRejection::NotAwake);
        };
        if !matches!(nexus.store.harness_reset_record(&flow_id.0), Ok(None)) {
            return Err(Output::Refused(Refused_Data::HarnessResetting(flow_id)));
        }
        match nexus.store.address_hold(&flow_id.0) {
            Ok(None) => {}
            Ok(Some(_)) => return unrenewed(RefreshRejection::SuccessorUnconfirmed),
            Err(error) => {
                return Err(Output::Refused(Refused_Data::StoreRefused(StoreFailure(
                    error.to_string(),
                ))));
            }
        }
        let node = match nexus.store.flow_node(&flow_id.0) {
            Ok(Some(node)) => node,
            Ok(None) => return Err(Output::Refused(Refused_Data::UnknownFlow(flow_id))),
            Err(error) => {
                return Err(Output::Refused(Refused_Data::StoreRefused(StoreFailure(
                    error.to_string(),
                ))));
            }
        };
        use crate::generated::memory::SeatStanding;
        use crate::store::current_seat::SeatDecision;
        match nexus.store.seat_decision(&flow_id.0) {
            Ok(SeatDecision::Observed(SeatStanding::Alive(_))) => {}
            Ok(SeatDecision::Observed(SeatStanding::Ended)) => {
                return unrenewed(RefreshRejection::NotAwake);
            }
            Ok(SeatDecision::NoRecord) => return unrenewed(RefreshRejection::SuccessorUnconfirmed),
            Err(error) => {
                return Err(Output::Refused(Refused_Data::StoreRefused(StoreFailure(
                    error.to_string(),
                ))));
            }
        }
        // The successor is started and confirmed first, then the old flow
        // is reaped, whatever the metaflow's continuity and whether or not
        // the old flow rests; the lock keeps any wake, drain or delivery of
        // the metaflow out meanwhile.
        drop(turn);
        let renewed = nexus.refresh_successor_first(
            &flow_id.0,
            &metaflow,
            SuccessionCause::Ordered(RefreshCaller::Elsewhere(signal_flow::Origin::Unbound)),
        );
        drop(lock);
        crate::send_tool::ServesLaunchCalls::wake_deferred(nexus);
        let successor = match renewed {
            AtStop::ReapPending(pending) => pending.launched.flow_id,
            AtStop::Refreshed(_) => match nexus.store.metaflow(address) {
                Ok(Some(metaflow)) => match metaflow.state {
                    flow_ethos::State::Awake(successor) => successor,
                    flow_ethos::State::Asleep => {
                        return unrenewed(RefreshRejection::PersistenceRefused);
                    }
                },
                Ok(None) => {
                    return Err(Output::Refused(Refused_Data::UnknownAddress(
                        address.clone(),
                    )));
                }
                Err(error) => {
                    return Err(Output::Refused(Refused_Data::StoreRefused(StoreFailure(
                        error.to_string(),
                    ))));
                }
            },
            AtStop::Kept(KeptAtStop::RefreshLaunchRefused(response)) => {
                return unrenewed(match *response {
                    signal_flow::Output::ReplaceRejected(rejection) => {
                        RefreshRejection::SuccessorRefused(rejection)
                    }
                    signal_flow::Output::StartRejected(rejection) => {
                        RefreshRejection::SuccessorRefused(
                            signal_flow::ReplaceRejection::LaunchRefused(rejection),
                        )
                    }
                    signal_flow::Output::LaunchPending(_)
                    | signal_flow::Output::StartAmbiguous(_) => {
                        RefreshRejection::SuccessorUnconfirmed
                    }
                    _ => RefreshRejection::PersistenceRefused,
                });
            }
            AtStop::Kept(KeptAtStop::RefreshUnplaceable) => {
                return unrenewed(RefreshRejection::Undeclared);
            }
            _ => return unrenewed(RefreshRejection::PersistenceRefused),
        };
        // The fresh flow reported Started: the old flow's running turn is
        // interrupted, then its pane, still there, closed under its lease.
        let seat = Seat {
            flow_id,
            address: address.clone(),
        };
        let interruption = nexus.interrupt_running_turn(seat.clone());
        let closing = match &node.herdr_route_selection {
            HerdrRouteSelection::Available(route)
                if matches!(
                    nexus.herdr.pane_presence(&node),
                    PanePresence::Present | PanePresence::Bare
                ) =>
            {
                let _lease = nexus.pane_leases.hold(route);
                Some(nexus.perform(Operation::Close(node.clone())))
            }
            _ => None,
        };
        eprintln!(
            "flow-nexus: renewed as {}; the old flow {}: its turn {interruption:?}, its pane {closing:?}",
            successor.0, seat.flow_id.0
        );
        {
            let _turn = nexus
                .dispatch_gate
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            nexus.record_override(Transitioned {
                seat,
                transition: State::Asleep.overridden(),
            })?;
        }
        // What queued while the lock stood is handed to the fresh flow,
        // oldest first; a held Nexus keeps it queued.
        nexus.wake_due(address.clone());
        Ok(successor)
    }

    // Retire's act, on the owner's word: the flow's pane, still there
    // running its own session or none, is closed under its lease and the
    // flow recorded Retired; a flow already ended is closed already. A
    // restart that may still start a harness holds the flow.
    fn close(
        &self,
        flow_id: &signal_flow::FlowId,
    ) -> Result<signal_flow::FlowId, meta_signal_flow::Output> {
        use crate::generated::overriding::AdmitsPermaflowControl;
        let _effect = self
            .nexus
            .machine_control(crate::generated::overriding::Subject::Named(
                flow_id.clone(),
            ))?;
        use crate::delivery::lease::LeasesPanes;
        use crate::generated::operation::{Operation, Outcome, Record_Data};
        use crate::generated::overriding::{
            EntersByOverride, HeedsOverrides, Subject, Transitioned,
        };
        use crate::harness_reset::ReadsHarnessResetCustody;
        use crate::herdr::{PanePresence, ReadsHerdrPanes};
        use crate::performing::Performs;
        use crate::store::ReadsFlowRows;
        use crate::store::harness_reset::RecordsHarnessResets;
        use meta_signal_flow::{Output, Refused_Data, State, StoreFailure};
        use signal_flow::HerdrRouteSelection;
        let nexus = self.nexus;
        let _turn = nexus
            .dispatch_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let seat = nexus.seat_named(Subject::Named(flow_id.clone()))?;
        {
            use crate::store::down::RecordsDown;
            if !matches!(nexus.store.down(&seat.address), Ok(None)) {
                return Err(Output::Refused(Refused_Data::HarnessResetting(
                    flow_id.clone(),
                )));
            }
        }
        let node = match nexus.store.flow_node(&flow_id.0) {
            Ok(Some(node)) => node,
            Ok(None) => return Err(Output::Refused(Refused_Data::UnknownFlow(flow_id.clone()))),
            Err(error) => {
                return Err(Output::Refused(Refused_Data::StoreRefused(StoreFailure(
                    error.to_string(),
                ))));
            }
        };
        if node.flow_lifecycle.is_live() {
            match nexus.store.harness_reset_record(&flow_id.0) {
                Ok(None) => {}
                Ok(Some(record))
                    if matches!(
                        nexus.unresolved_harness_reset_at(&record.address),
                        Ok(false)
                    ) => {}
                Ok(Some(_)) => {
                    return Err(Output::Refused(Refused_Data::HarnessResetting(
                        flow_id.clone(),
                    )));
                }
                Err(error) => {
                    return Err(Output::Refused(Refused_Data::StoreRefused(StoreFailure(
                        error.to_string(),
                    ))));
                }
            }
            if let HerdrRouteSelection::Available(route) = &node.herdr_route_selection
                && matches!(
                    nexus.herdr.pane_presence(&node),
                    PanePresence::Present | PanePresence::Bare
                )
            {
                let closed = {
                    let Some(_lease) = nexus.pane_leases.try_hold(route) else {
                        return Err(Output::Refused(Refused_Data::CapsuleRefused(
                            flow_id.clone(),
                        )));
                    };
                    nexus.perform(Operation::Close(node.clone()))
                };
                if closed != Outcome::Closed {
                    return Err(Output::Refused(Refused_Data::CapsuleRefused(
                        flow_id.clone(),
                    )));
                }
            }
            match nexus.perform(Operation::Record(Record_Data::Retired(flow_id.clone()))) {
                Outcome::Recorded => {}
                refused => {
                    return Err(Output::Refused(Refused_Data::StoreRefused(StoreFailure(
                        format!("{refused:?}"),
                    ))));
                }
            }
        }
        nexus.record_override(Transitioned {
            seat,
            transition: State::Asleep.overridden(),
        })?;
        Ok(flow_id.clone())
    }

    fn deliver(
        &self,
        faculty: &flow_ethos::Faculty,
    ) -> Result<meta_signal_flow::BindExistingRejection, meta_signal_flow::Output> {
        use crate::store::faculties::{ReadsFaculties, ResolvesInDirectory};
        use meta_signal_flow::{Output, Refused_Data, StoreFailure};

        let directory = self.nexus.store.faculty_directory().map_err(|error| {
            Output::Refused(Refused_Data::StoreRefused(StoreFailure(error.to_string())))
        })?;
        let entry = directory
            .holder_of(faculty)
            .ok_or_else(|| Output::DeliveryFacultyUnknown(faculty.clone()))?;
        match self.deliver_at_address(&entry.address) {
            Ok(_) => Err(Output::Delivered(entry.faculty.clone())),
            Err(Output::Refused(Refused_Data::UnknownAddress(_))) => {
                Err(Output::DeliveryFacultyUnknown(faculty.clone()))
            }
            Err(refusal) => Err(refusal),
        }
    }

    // An explicit drain hands queued work only to a running seat.
    fn deliver_at_address(
        &self,
        address: &signal_flow::Address,
    ) -> Result<signal_flow::Address, meta_signal_flow::Output> {
        use crate::generated::overriding::AdmitsPermaflowControl;
        let _effect =
            self.nexus
                .machine_control(crate::generated::overriding::Subject::Permaflow(
                    address.clone(),
                ))?;
        use crate::generated::overriding::{HeedsOverrides, Subject};
        use crate::sending::SendsRequests;
        use meta_signal_flow::{Output, Refused_Data, StoreFailure};
        let nexus = self.nexus;
        match nexus.deliver_all(address.clone()) {
            signal_flow::Output::Drained(_) => {}
            signal_flow::Output::Down(_) => {
                use crate::store::metaflow::SleepsMetaflows;
                use crate::store::metaflow_declaration::ReadsMetaflowDeclarations;
                let known = nexus.store.metaflow(address).and_then(|row| {
                    if row.is_some() {
                        Ok(true)
                    } else {
                        nexus
                            .store
                            .metaflow_declaration(address)
                            .map(|row| row.is_some())
                    }
                });
                return Err(match known {
                    Ok(true) => Output::OrdinaryRefused(signal_flow::Refusal::Asleep),
                    Ok(false) => Output::Refused(Refused_Data::UnknownAddress(address.clone())),
                    Err(error) => {
                        Output::Refused(Refused_Data::StoreRefused(StoreFailure(error.to_string())))
                    }
                });
            }
            refused => {
                return Err(Output::Refused(Refused_Data::StoreRefused(StoreFailure(
                    format!("{refused:?}"),
                ))));
            }
        }
        let _turn = nexus
            .dispatch_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        nexus.record_named(Subject::Permaflow(address.clone()))?;
        Ok(address.clone())
    }

    // The sender lock a permaflow holds as a recipient is taken away,
    // whoever holds it and whether or not it has lapsed.
    fn unlock(
        &self,
        address: &signal_flow::Address,
    ) -> Result<signal_flow::Address, meta_signal_flow::Output> {
        use crate::generated::overriding::{HeedsOverrides, Subject};
        use crate::reminding::CountsUnixSeconds;
        use crate::store::ManagesMetaflowState;
        use crate::store::metaflow::SleepsMetaflows;
        use meta_signal_flow::{Output, Refused_Data, StoreFailure};
        let nexus = self.nexus;
        let _turn = nexus
            .dispatch_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        match nexus.store.metaflow(address) {
            Ok(Some(_)) => {}
            Ok(None) => {
                return Err(Output::Refused(Refused_Data::UnknownAddress(
                    address.clone(),
                )));
            }
            Err(error) => {
                return Err(Output::Refused(Refused_Data::StoreRefused(StoreFailure(
                    error.to_string(),
                ))));
            }
        }
        match nexus.store.stored_metaflow_lock(address) {
            Ok(Some(stored)) => {
                let now = std::time::SystemTime::now().seconds_since_epoch();
                if let Err(error) = nexus.store.release_metaflow_lock(stored.lock, now) {
                    return Err(Output::Refused(Refused_Data::StoreRefused(StoreFailure(
                        error.to_string(),
                    ))));
                }
            }
            Ok(None) => {}
            Err(error) => {
                return Err(Output::Refused(Refused_Data::StoreRefused(StoreFailure(
                    error.to_string(),
                ))));
            }
        }
        nexus.record_named(Subject::Permaflow(address.clone()))?;
        Ok(address.clone())
    }

    // Forget removes the exact binding and parks its work without asking
    // the harness. A historical, detached flow keeps the existing deletion.
    fn forget(
        &self,
        flow_id: &signal_flow::FlowId,
    ) -> Result<signal_flow::FlowId, meta_signal_flow::Output> {
        use crate::generated::operation::{Failed_Data, Operation, Outcome, Record_Data};
        use crate::generated::overriding::{
            EntersByOverride, HeedsOverrides, Subject, Transitioned,
        };
        use crate::performing::Performs;
        use crate::store::ReadsFlowRows;
        use crate::store::address_hold::HoldsLaunchAddress;
        use crate::store::harness_reset::RecordsHarnessResets;
        use crate::store::metaflow::SleepsMetaflows;
        use crate::waking::ParksForgetBinding;
        use meta_signal_flow::{Output, Refused_Data, State, StoreFailure};
        let nexus = self.nexus;
        let _turn = nexus
            .dispatch_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let seat = nexus.seat_named(Subject::Named(flow_id.clone()))?;
        let node = match nexus.store.flow_node(&flow_id.0) {
            Ok(Some(node)) => node,
            Ok(None) => return Err(Output::Refused(Refused_Data::UnknownFlow(flow_id.clone()))),
            Err(error) => {
                return Err(Output::Refused(Refused_Data::StoreRefused(StoreFailure(
                    error.to_string(),
                ))));
            }
        };
        let store_refused = |error: crate::store::StoreError| {
            Output::Refused(Refused_Data::StoreRefused(StoreFailure(error.to_string())))
        };
        if nexus
            .store
            .harness_reset_record(&flow_id.0)
            .map_err(store_refused)?
            .is_some()
        {
            return Err(Output::Refused(Refused_Data::HarnessResetting(
                flow_id.clone(),
            )));
        }
        if let Some(awake) = nexus
            .store
            .metaflow_awake_as(&flow_id.0)
            .map_err(store_refused)?
        {
            return nexus.park_forget_binding(&awake.address, flow_id);
        }
        if node.flow_lifecycle.is_live()
            || nexus
                .store
                .address_hold(&flow_id.0)
                .map_err(store_refused)?
                .is_some()
        {
            return Err(Output::Refused(Refused_Data::Harnessed(flow_id.clone())));
        }
        match nexus.perform(Operation::Record(Record_Data::Forgotten(Transitioned {
            seat,
            transition: State::Asleep.overridden(),
        }))) {
            Outcome::Recorded => Ok(flow_id.clone()),
            Outcome::Failed(Failed_Data::HandoverOwned) => {
                Err(Output::ForgetHandoverOwner(flow_id.clone()))
            }
            Outcome::Failed(Failed_Data::UnknownFlow) => {
                Err(Output::Refused(Refused_Data::UnknownFlow(flow_id.clone())))
            }
            refused => Err(Output::Refused(Refused_Data::StoreRefused(StoreFailure(
                format!("{refused:?}"),
            )))),
        }
    }

    // The switch is set and every live seat's state recorded as it stands,
    // the cause Overridden.
    fn hold(&self) -> Result<(), meta_signal_flow::Output> {
        use crate::generated::memory::Moment;
        use crate::generated::overriding::RemembersOverrides;
        use crate::generated::overriding::{HeedsOverrides, Holding};
        use crate::reminding::CountsUnixSeconds;
        use meta_signal_flow::{Output, Refused_Data, StoreFailure};
        let nexus = self.nexus;
        // Every pane write runs under the dispatch gate: once the gate is
        // taken, none is in flight, and none starts after the switch.
        let _turn = nexus
            .dispatch_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let moment = Moment(std::time::SystemTime::now().seconds_since_epoch());
        nexus.store.switch(Holding::Held(moment)).map_err(|error| {
            Output::Refused(Refused_Data::StoreRefused(StoreFailure(error.to_string())))
        })?;
        eprintln!("flow-nexus: held by the owner; the Nexus takes no act of its own");
        nexus.record_every_seat().map(|_| ())
    }

    // The switch is moved back, every live seat's state recorded, and what
    // the Nexus owes is taken up now, as at its start: a restart, a
    // successor, a queue, a wake.
    fn resume(&self) -> Result<(), meta_signal_flow::Output> {
        use crate::generated::operation::{Operation, Outcome, Record_Data};
        use crate::generated::overriding::{HeedsOverrides, Holding};
        use crate::performing::Performs;
        use crate::waking::SleepsAndWakesSeats;
        use meta_signal_flow::{Output, Refused_Data, StoreFailure};
        let nexus = self.nexus;
        {
            let _turn = nexus
                .dispatch_gate
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            nexus.record_every_seat()?;
            match nexus.perform(Operation::Record(Record_Data::Switched(Holding::Acting))) {
                Outcome::Recorded => {}
                refused => {
                    return Err(Output::Refused(Refused_Data::StoreRefused(StoreFailure(
                        format!("{refused:?}"),
                    ))));
                }
            }
            eprintln!("flow-nexus: resumed by the owner; the Nexus acts on its own again");
        }
        crate::launching::ReconcilesInterruptedLaunches::reconcile_interrupted_launches(nexus);
        nexus.recover_wakes();
        Ok(())
    }
    fn hold_permaflow(
        &self,
        address: &signal_flow::Address,
    ) -> Result<signal_flow::Address, meta_signal_flow::Output> {
        use crate::generated::overriding::SerializesPermaflowHolds;
        self.nexus
            .establish_permaflow_hold(address.clone())
            .map_err(|error| {
                meta_signal_flow::Output::Refused(meta_signal_flow::Refused_Data::StoreRefused(
                    meta_signal_flow::StoreFailure(error.to_string()),
                ))
            })?;
        Ok(address.clone())
    }

    fn release_permaflow(
        &self,
        address: &signal_flow::Address,
    ) -> Result<signal_flow::Address, meta_signal_flow::Output> {
        use crate::waking::ReleasesParkedLaunches;
        self.nexus.release_parked_launches(address, None)?;
        Ok(address.clone())
    }
    fn release_parked_launches(
        &self,
        release: &meta_signal_flow::ParkedLaunchRelease,
    ) -> Result<meta_signal_flow::ParkedLaunchRelease, meta_signal_flow::Output> {
        use crate::waking::ReleasesParkedLaunches;
        self.nexus
            .release_parked_launches(&release.address, Some(release))?;
        Ok(release.clone())
    }
}

pub trait OpensRunningNexus {
    /// Opens the Nexus in its place: the memory in State, the socket its
    /// flows report to in Runtime. Durable runner values come from the
    /// committed Meta configuration snapshot. A new memory is made empty and
    /// the Nexus starts unconfigured: the executable holds no configuration,
    /// and the configuration reaches it over the meta socket, a release
    /// replaying it there, and is applied as it commits.
    #[cfg(test)]
    fn open(place: &place::Place) -> Result<Self, store::StoreError>
    where
        Self: Sized,
    {
        Self::open_with_receipt_wait(place, std::time::Duration::ZERO)
    }

    fn open_with_receipt_wait(
        place: &place::Place,
        native_prompt_receipt_wait: std::time::Duration,
    ) -> Result<Self, store::StoreError>
    where
        Self: Sized;

    /// Opens a daemon in its placed Runtime, including the Codex MCP view.
    fn open_serving(
        place: &place::Place,
        native_prompt_receipt_wait: std::time::Duration,
        fixed_mcp_pair: Option<generated::emission::FixedMcpPair>,
    ) -> Result<Self, store::StoreError>
    where
        Self: Sized;
}

impl OpensRunningNexus for RunningNexus {
    fn open_with_receipt_wait(
        place: &place::Place,
        native_prompt_receipt_wait: std::time::Duration,
    ) -> Result<Self, store::StoreError> {
        Self::open_placed(place, native_prompt_receipt_wait, None)
    }

    fn open_serving(
        place: &place::Place,
        native_prompt_receipt_wait: std::time::Duration,
        fixed_mcp_pair: Option<generated::emission::FixedMcpPair>,
    ) -> Result<Self, store::StoreError> {
        use place::LaysOutPlace;
        let mut nexus = Self::open_placed(
            place,
            native_prompt_receipt_wait,
            Some(place.runtime_directory()),
        )?;
        nexus.fixed_mcp_pair = fixed_mcp_pair;
        Ok(nexus)
    }
}

trait OpensPlacedNexus: Sized {
    fn open_placed(
        place: &place::Place,
        native_prompt_receipt_wait: std::time::Duration,
        binding_view_runtime: Option<&Path>,
    ) -> Result<Self, store::StoreError>;
}

impl OpensPlacedNexus for RunningNexus {
    fn open_placed(
        place: &place::Place,
        native_prompt_receipt_wait: std::time::Duration,
        binding_view_runtime: Option<&Path>,
    ) -> Result<Self, store::StoreError> {
        use herdr::PlacesHerdr;
        use place::LaysOutPlace;
        use taking_down::{CorrelatesRecoveryGrant, ReadsExactRecoveryGrant};
        let exact_recovery_grant = taking_down::ExactRecoveryGrant::recovery_grant()?;
        let ordinary_socket = place.ordinary_socket();
        let store_path = place.store();
        let store_path = store_path.as_path();
        // A new memory is made empty, holding no configuration.
        if !store_path.exists() {
            drop(store::ConfigurationOnlyStore::open(store_path)?);
        }
        // The configured opener checks the typed store path read-only first,
        // reads the committed snapshot, and only then registers runtime tables.
        // It never seeds defaults or settles work, and refuses a store an
        // earlier Flow wrote.
        use crate::store::codex_bindings::PublishesCodexBindings;
        let store = FlowStore::open_configured(store_path)?;
        use crate::store::down::KeepsExactOwnerRecovery;
        if let Some(fence) = store.outstanding_exact_recovery()?
            && !exact_recovery_grant
                .as_ref()
                .is_some_and(|grant| grant.names(&fence))
        {
            return Err(store::StoreError::StartupValidation(
                "exact-owner recovery requires its original grant".into(),
            ));
        }
        let snapshot = store.configuration_snapshot()?;
        let store = Arc::new(match binding_view_runtime {
            Some(runtime) => store.with_codex_binding_view(runtime)?,
            None => store,
        });
        let configured = snapshot
            .as_ref()
            .map_or_else(ConfiguredRunner::unconfigured, ConfiguredRunner::from);
        let harness_hook = snapshot.as_ref().map_or(
            meta_signal_flow::HarnessHookConfiguration::Unconfigured,
            |snapshot| snapshot.configured_harness_hook.0.clone(),
        );
        let harness_hook_events = snapshot.as_ref().map_or_else(Vec::new, |snapshot| {
            snapshot.configured_harness_hook_events.0.clone()
        });
        let step_waits = snapshot
            .as_ref()
            .map_or_else(Vec::new, |snapshot| snapshot.configured_waits.0.clone());
        let ancestry_limit = snapshot.as_ref().map_or(
            meta_signal_flow::AncestorBound(store::SEEDED_ANCESTRY_LIMIT),
            |snapshot| snapshot.configured_ancestry_limit.0,
        );
        let readiness_lines = snapshot.as_ref().map_or(
            meta_signal_flow::LineBound(store::SEEDED_READINESS_LINES),
            |snapshot| snapshot.configured_readiness_lines.0,
        );
        let curriculum_exchange_wait = Arc::new(Live::holding(
            herdr::StepWaits::declared(&step_waits).curriculum_exchange,
        ));
        // The socket this Nexus serves is its place's, never the store's.
        let herdr = herdr::HerdrCli::default()
            .with_source_root(&configured.source_root)
            .with_codex_endpoints(configured.codex_endpoints.clone())
            .with_codex_placements(store.clone())
            .with_faculty_names(store.clone())
            .with_launch_effects(store.clone())
            .with_harness_hook(&harness_hook)
            .with_harness_hook_events(harness_hook_events)
            .with_step_waits(&step_waits)
            .with_ancestry_limit(ancestry_limit)
            .with_readiness_lines(readiness_lines)
            .with_ordinary_socket(&ordinary_socket);
        herdr.place_herdr(configured.herdr_target.clone());
        Ok(Self {
            store: store.clone(),
            codex_endpoints: Live::holding(configured.codex_endpoints.clone()),
            herdr,
            native_prompt_receipt_wait,
            fixed_mcp_pair: None,
            exact_recovery_grant,
            // A launch's context is composed by the Curriculum Nexus at the
            // socket the configuration names.
            composer: Live::holding(
                configured.composer(store.clone(), curriculum_exchange_wait.clone()),
            ),
            curriculum_exchange_wait,
            dispatch_gate: Mutex::new(()),
            pane_leases: delivery::lease::PaneLeases::default(),
            waking: waking::WakingMetaflows::default(),
            harness_reset: waking::WakingMetaflows::default(),
            refreshing: waking::WakingMetaflows::default(),
            stopped_at_confirmation: waking::StoppedAtConfirmation::default(),
            refresh_refusals: waking::RefreshRefusals::default(),
            pane_watch_rearms: Default::default(),
            entrance_greetings: Default::default(),
            pending_rests: Default::default(),
            #[cfg(test)]
            pane_watch_hooks: Default::default(),
            stopping: Stopping::default(),
            launch_calls: send_tool::LaunchCalls::default(),
            codex_turns: codex_turns::CodexTurns::default(),
            turn_ends: turn_ends::TurnEndSubscribers::default(),
            compactions: compacting::CompactionWatch::default(),
            seat_submissions: Arc::default(),
            configuration_changes: store::LaunchChanges::default(),
        })
    }
}

/// Claims are reported only by a serving Nexus after startup validation.
pub trait ReportsDisputedClaims {
    fn report_disputed_claims(&self);
}

impl ReportsDisputedClaims for RunningNexus {
    fn report_disputed_claims(&self) {
        use crate::store::logical_delivery::RecordsLogicalDeliveries;
        use crate::store::{ChecksStartup, ManagesMetaflowState};
        for (flow, addresses) in self.store.disputed_claims() {
            let claimants = addresses
                .iter()
                .map(|address| {
                    format!(
                        "{{ {:?} {} {:?} }}",
                        address.aspect, address.topic.0, address.model
                    )
                })
                .collect::<Vec<_>>()
                .join(", ");
            let words = format!(
                "Flow {flow} has unresolved ownership claims: {claimants}. Neither is the owner; use the manual bind-to-address override to settle it.",
            );
            eprintln!("flow-nexus: {words}");
            if let Ok(Some(address)) = self.store.configured_investigator()
                && crate::sending::SendsRequests::confirmed_running_recipient(self, &address)
                    .is_ok_and(|id| id.is_some())
            {
                match self.store.accept_logical_delivery(
                    &address,
                    signal_flow::SentBy::Flow,
                    flow_ethos::Delivery::Wake,
                    signal_flow::Message::Soft(signal_flow::Request::Notice(words)),
                    None,
                ) {
                    Ok(signal_flow::PrivateSendResponse::SendAccepted(_)) => {
                        self.defer_wake(address);
                        self.wake_deferred();
                    }
                    other => {
                        eprintln!("flow-nexus: Investigator notice was not accepted: {other:?}")
                    }
                }
            }
        }
    }
}

/// What a running Nexus derives from its committed configuration and
/// holds between uses: the Codex endpoints, the source root its flows
/// directory lies under, and the composer's Curriculum socket and
/// presentation prompt.
struct ConfiguredRunner {
    codex_endpoints: CodexEndpoints,
    source_root: PathBuf,
    curriculum_nexus_path: String,
    herdr_target: herdr::HerdrTarget,
    presentation_prompt_option: Option<String>,
}

impl From<&meta_signal_flow::ConfigurationSnapshot> for ConfiguredRunner {
    fn from(snapshot: &meta_signal_flow::ConfigurationSnapshot) -> Self {
        use herdr::DeclaresHerdr;
        let source_root = PathBuf::from(&snapshot.configured_nexus.0.source_root.0);
        let codex_endpoints = CodexEndpoints::from_records(
            snapshot.configured_codex_endpoints.0.clone(),
            source_root.clone(),
        );
        Self {
            codex_endpoints,
            source_root,
            curriculum_nexus_path: snapshot.configured_nexus.0.curriculum_nexus_path.clone().0,
            herdr_target: herdr::NamedHerdr::from_nexus(&snapshot.configured_nexus.0)
                .map_or(herdr::HerdrTarget::Unconfigured, herdr::HerdrTarget::Named),
            presentation_prompt_option: snapshot
                .configured_nexus
                .0
                .presentation_prompt_option
                .clone()
                .map(|value| value.0),
        }
    }
}

/// The runner of a Nexus no configuration has reached yet: no Codex
/// endpoint, no source root and no Curriculum socket, so a launch is refused
/// Unconfigured until the meta socket configures the Nexus.
trait StartsUnconfigured {
    fn unconfigured() -> Self;
}

impl StartsUnconfigured for ConfiguredRunner {
    fn unconfigured() -> Self {
        Self {
            codex_endpoints: CodexEndpoints::from_records(Vec::new(), PathBuf::new()),
            source_root: PathBuf::new(),
            curriculum_nexus_path: String::new(),
            herdr_target: herdr::HerdrTarget::Unconfigured,
            presentation_prompt_option: None,
        }
    }
}

trait ComposesFromConfiguration {
    fn composer(
        &self,
        store: Arc<FlowStore>,
        exchange_wait: Arc<Live<generated::emission::Milliseconds>>,
    ) -> LaunchComposer;
}

impl ComposesFromConfiguration for ConfiguredRunner {
    fn composer(
        &self,
        store: Arc<FlowStore>,
        exchange_wait: Arc<Live<generated::emission::Milliseconds>>,
    ) -> LaunchComposer {
        use context::pair::OpensPairedCurriculum as _;
        let handover_source = Arc::new(MemoryHandoverSource(store.clone()));
        LaunchComposer::with_presentation_prompt(
            context::ContextComposer(std::sync::Arc::new(context::pair::PairedCurriculum::at(
                &self.curriculum_nexus_path,
                store,
                exchange_wait,
            ))),
            self.presentation_prompt_option.clone(),
            handover_source.clone(),
        )
        .with_handover_source(handover_source)
    }
}

/// The running Nexus takes its committed configuration as it changes: a
/// Configure that replaces a family is applied before it is answered, so
/// the next launch, delivery or hook it writes reads the new value. Every
/// other family is read from the store at each use already.
pub trait AppliesConfiguration {
    /// Applies what changed between `before` (none: everything) and the
    /// committed configuration now.
    fn apply_configuration(
        &self,
        before: Option<&meta_signal_flow::ConfigurationSnapshot>,
    ) -> Result<(), store::StoreError>;
}

impl AppliesConfiguration for RunningNexus {
    fn apply_configuration(
        &self,
        before: Option<&meta_signal_flow::ConfigurationSnapshot>,
    ) -> Result<(), store::StoreError> {
        let now = self
            .store
            .configuration_snapshot()?
            .ok_or(store::StoreError::NotConfigured)?;
        let configured = ConfiguredRunner::from(&now);
        let launching_changed = before.is_none_or(|before| {
            before.configured_nexus.0.source_root != now.configured_nexus.0.source_root
                || before.configured_codex_endpoints != now.configured_codex_endpoints
                || before.configured_harness_hook != now.configured_harness_hook
        });
        let composing_changed = before.is_none_or(|before| {
            before.configured_nexus.0.curriculum_nexus_path
                != now.configured_nexus.0.curriculum_nexus_path
                || before.configured_nexus.0.presentation_prompt_option
                    != now.configured_nexus.0.presentation_prompt_option
        });
        if launching_changed {
            self.herdr.reconfigure(
                configured.codex_endpoints.clone(),
                &configured.source_root,
                &now.configured_harness_hook.0,
            );
            self.codex_endpoints
                .replace(configured.codex_endpoints.clone());
        }
        if before.is_none_or(|before| {
            before.configured_harness_hook_events != now.configured_harness_hook_events
        }) {
            self.herdr
                .configure_harness_hook_events(&now.configured_harness_hook_events.0);
        }
        // The next step waits the configured time, the next call walks the
        // configured ancestors, and the next readiness check reads the
        // configured lines.
        if before.is_none_or(|before| before.configured_waits != now.configured_waits) {
            self.herdr.configure_step_waits(&now.configured_waits.0);
            self.curriculum_exchange_wait
                .replace(herdr::StepWaits::declared(&now.configured_waits.0).curriculum_exchange);
        }
        if before
            .is_none_or(|before| before.configured_ancestry_limit != now.configured_ancestry_limit)
        {
            self.herdr
                .configure_ancestry_limit(now.configured_ancestry_limit.0);
        }
        if before.is_none_or(|before| {
            before.configured_readiness_lines != now.configured_readiness_lines
        }) {
            self.herdr
                .configure_readiness_lines(now.configured_readiness_lines.0);
        }
        if before.is_none_or(|before| {
            before.configured_nexus.0.herdr_session_name
                != now.configured_nexus.0.herdr_session_name
        }) {
            use herdr::PlacesHerdr;
            self.herdr.place_herdr(configured.herdr_target.clone());
        }
        if composing_changed {
            self.composer.replace(
                configured.composer(self.store.clone(), self.curriculum_exchange_wait.clone()),
            );
        }
        // Every Codex thread's ledger keeps the configured retention from
        // now on.
        if before.is_none_or(|before| {
            before.configured_ended_turn_retention != now.configured_ended_turn_retention
        }) {
            use crate::codex_turns::TracksCodexTurns;
            self.codex_turns
                .retain(now.configured_ended_turn_retention.0);
        }
        Ok(())
    }
}

/// One accepted connection: read one frame, answer it, close — except
/// Observe, which keeps the connection as its subscription until the
/// outcome frame. A malformed frame, an idle peer past the read timeout, or
/// a failed write drops only this connection.
pub struct Connection {
    peer: UnixStream,
    /// PID and kernel start token captured when this socket was accepted.
    /// Privileged ordinary operations recheck both before using the peer.
    process: Option<Process>,
    entrance: SignalEntrance,
}

pub trait ServesConnection: Sized {
    const READ_TIMEOUT: Duration = Duration::from_secs(5);
    const WRITE_TIMEOUT: Duration = Duration::from_secs(5);
    fn accepted(peer: UnixStream) -> Result<Self, String>;
    /// ObserveSends, ObserveSender and ObserveDeliveries: the selected
    /// sends on open, then each change, until the peer goes.
    fn serve_sends(
        &mut self,
        nexus: &RunningNexus,
        selection: &crate::observe_sends::SendSelection,
        cursor: Option<i64>,
    ) -> Result<(), String>;
    fn serve_retirement(
        &mut self,
        nexus: &RunningNexus,
        subscription: RetirementSubscription,
    ) -> Result<(), String>;
    /// Observe.Undecodable: every recorded undecodable frame, then each new
    /// one, until the peer goes.
    fn serve_undecodable(&mut self, nexus: &RunningNexus) -> Result<(), String>;
    /// Observe.TurnEnds: the last turn end of each harness, then each
    /// turn end, until the peer goes.
    fn serve_turn_ends(&mut self, nexus: &RunningNexus) -> Result<(), String>;
    /// Observe.Metaflows: the metaflows, then each change, until the peer
    /// goes.
    fn serve_metaflows(&mut self, nexus: &RunningNexus) -> Result<(), String>;
    /// ObserveConfiguration on the meta socket: the configuration, then
    /// again at each change, until the peer goes.
    fn serve_configuration(&mut self, nexus: &RunningNexus) -> Result<(), String>;
    fn serve_ordinary(self, nexus: &RunningNexus) -> Result<(), String>;
    fn serve_meta(self, nexus: &RunningNexus) -> Result<(), String>;
}

trait ServesAttachedRetirement {
    fn serve_attached_retirement(
        &mut self,
        subscription: &RetirementSubscription,
    ) -> Result<(), String>;
}

impl ServesConnection for Connection {
    fn accepted(peer: UnixStream) -> Result<Self, String> {
        peer.set_read_timeout(Some(Self::READ_TIMEOUT))
            .and_then(|_| peer.set_write_timeout(Some(Self::WRITE_TIMEOUT)))
            .map_err(|error| error.to_string())?;
        let process = peer
            .peer_process()
            .and_then(|peer| FlowStore::process_identity_for_pid(peer.process_id));
        Ok(Self {
            peer,
            process,
            entrance: SignalEntrance::Direct,
        })
    }

    fn serve_sends(
        &mut self,
        nexus: &RunningNexus,
        selection: &crate::observe_sends::SendSelection,
        cursor: Option<i64>,
    ) -> Result<(), String> {
        let mut reader = self.peer.try_clone().map_err(|error| error.to_string())?;
        reader
            .set_read_timeout(None)
            .map_err(|error| error.to_string())?;
        let disconnected = Arc::new(AtomicBool::new(false));
        let watch_disconnected = Arc::clone(&disconnected);
        let changes = nexus.store.launch_changes.clone();
        let watcher = std::thread::Builder::new()
            .name("flow-send-observer-peer".into())
            .spawn(move || {
                let mut bytes = [0_u8; 256];
                loop {
                    match reader.read(&mut bytes) {
                        Ok(0) | Err(_) => break,
                        Ok(_) => {}
                    }
                }
                watch_disconnected.store(true, Ordering::Release);
                changes.announce();
            })
            .map_err(|error| error.to_string())?;

        let result =
            nexus.observe_delivery_changes(selection, cursor, &disconnected, &mut |response| {
                use crate::message_projection::ProjectsFacultyReply;
                use crate::tagged_entrance::SelectsFacultyDisplay;
                let named = self
                    .entrance
                    .reads_faculties()
                    .then(|| response.faculty_reply(&nexus.store))
                    .flatten();
                self.entrance
                    .ordinary_reply(&mut self.peer, named.as_ref().unwrap_or(response))
            });
        let _ = self.peer.shutdown(Shutdown::Both);
        let watcher_result = watcher
            .join()
            .map_err(|_| "peer-disconnect watcher panicked".to_owned());
        result.and(watcher_result)
    }

    fn serve_undecodable(&mut self, nexus: &RunningNexus) -> Result<(), String> {
        use crate::undecodable::ObservesUndecodableFrames;
        let mut reader = self.peer.try_clone().map_err(|error| error.to_string())?;
        reader
            .set_read_timeout(None)
            .map_err(|error| error.to_string())?;
        let disconnected = Arc::new(AtomicBool::new(false));
        let watch_disconnected = Arc::clone(&disconnected);
        let changes = nexus.store.launch_changes.clone();
        let watcher = std::thread::Builder::new()
            .name("flow-undecodable-observer-peer".into())
            .spawn(move || {
                let mut bytes = [0_u8; 256];
                loop {
                    match reader.read(&mut bytes) {
                        Ok(0) | Err(_) => break,
                        Ok(_) => {}
                    }
                }
                watch_disconnected.store(true, Ordering::Release);
                changes.announce();
            })
            .map_err(|error| error.to_string())?;
        let result = nexus.observe_undecodable(&disconnected, &mut |response| {
            self.entrance.ordinary_reply(&mut self.peer, response)
        });
        let _ = self.peer.shutdown(Shutdown::Both);
        let watcher_result = watcher
            .join()
            .map_err(|_| "peer-disconnect watcher panicked".to_owned());
        result.and(watcher_result)
    }

    fn serve_turn_ends(&mut self, nexus: &RunningNexus) -> Result<(), String> {
        use crate::turn_ends::ObservesTurnEnds;
        let mut reader = self.peer.try_clone().map_err(|error| error.to_string())?;
        reader
            .set_read_timeout(None)
            .map_err(|error| error.to_string())?;
        let disconnected = Arc::new(AtomicBool::new(false));
        let watch_disconnected = Arc::clone(&disconnected);
        let changes = nexus.store.launch_changes.clone();
        let watcher = std::thread::Builder::new()
            .name("flow-turn-end-observer-peer".into())
            .spawn(move || {
                let mut bytes = [0_u8; 256];
                loop {
                    match reader.read(&mut bytes) {
                        Ok(0) | Err(_) => break,
                        Ok(_) => {}
                    }
                }
                watch_disconnected.store(true, Ordering::Release);
                changes.announce();
            })
            .map_err(|error| error.to_string())?;
        let result = nexus.observe_turn_ends(&disconnected, &mut |response| {
            self.entrance.ordinary_reply(&mut self.peer, response)
        });
        let _ = self.peer.shutdown(Shutdown::Both);
        let watcher_result = watcher
            .join()
            .map_err(|_| "peer-disconnect watcher panicked".to_owned());
        result.and(watcher_result)
    }

    fn serve_metaflows(&mut self, nexus: &RunningNexus) -> Result<(), String> {
        use crate::observe_metaflows::ObservesMetaflows;
        let mut reader = self.peer.try_clone().map_err(|error| error.to_string())?;
        reader
            .set_read_timeout(None)
            .map_err(|error| error.to_string())?;
        let disconnected = Arc::new(AtomicBool::new(false));
        let watch_disconnected = Arc::clone(&disconnected);
        let changes = nexus.store.metaflow_changes.clone();
        let watcher = std::thread::Builder::new()
            .name("flow-metaflow-observer-peer".into())
            .spawn(move || {
                let mut bytes = [0_u8; 256];
                loop {
                    match reader.read(&mut bytes) {
                        Ok(0) | Err(_) => break,
                        Ok(_) => {}
                    }
                }
                watch_disconnected.store(true, Ordering::Release);
                changes.announce();
            })
            .map_err(|error| error.to_string())?;
        let result = nexus.observe_metaflows(&disconnected, &mut |response| {
            self.entrance.ordinary_reply(&mut self.peer, response)
        });
        let _ = self.peer.shutdown(Shutdown::Both);
        let watcher_result = watcher
            .join()
            .map_err(|_| "peer-disconnect watcher panicked".to_owned());
        result.and(watcher_result)
    }

    fn serve_configuration(&mut self, nexus: &RunningNexus) -> Result<(), String> {
        use crate::observe_configuration::ObservesConfiguration;
        let mut reader = self.peer.try_clone().map_err(|error| error.to_string())?;
        reader
            .set_read_timeout(None)
            .map_err(|error| error.to_string())?;
        let disconnected = Arc::new(AtomicBool::new(false));
        let watch_disconnected = Arc::clone(&disconnected);
        let changes = nexus.configuration_changes.clone();
        let watcher = std::thread::Builder::new()
            .name("flow-configuration-observer-peer".into())
            .spawn(move || {
                let mut bytes = [0_u8; 256];
                loop {
                    match reader.read(&mut bytes) {
                        Ok(0) | Err(_) => break,
                        Ok(_) => {}
                    }
                }
                watch_disconnected.store(true, Ordering::Release);
                changes.announce();
            })
            .map_err(|error| error.to_string())?;
        let result = nexus.observe_configuration(&disconnected, &mut |response| {
            self.entrance.meta_reply(&mut self.peer, response)
        });
        let _ = self.peer.shutdown(Shutdown::Both);
        let watcher_result = watcher
            .join()
            .map_err(|_| "peer-disconnect watcher panicked".to_owned());
        result.and(watcher_result)
    }

    fn serve_retirement(
        &mut self,
        nexus: &RunningNexus,
        subscription: RetirementSubscription,
    ) -> Result<(), String> {
        let result = self.serve_attached_retirement(&subscription);
        nexus.store.handover_observations.detach(&subscription);
        result
    }

    fn serve_ordinary(mut self, nexus: &RunningNexus) -> Result<(), String> {
        use crate::tagged_entrance::{
            ServesOrdinary079, ServesOrdinary087, ServesOrdinary088, ServesOrdinary089,
            ServesOrdinary090, ServesTaggedFlow090, ServesTaggedFlow095, ServesTaggedFlow096,
        };
        use crate::undecodable::ReadsOrdinaryFrames;
        // The greeting selects the exact request and reply types on this
        // connection, never another socket or a second decoder.
        let alternatives = [
            SignalEntrance::Tagged
                .offer::<flow_mcp_signal::ordinary::FromFlowId>(Self::serve_tagged_ordinary),
            SignalEntrance::Ordinary079.offer::<signal_flow_079::Input>(Self::serve_direct_079),
            SignalEntrance::TaggedOrdinary079
                .offer::<ordinary_079::FromFlowId>(Self::serve_tagged_079),
            SignalEntrance::Ordinary087.offer::<signal_flow_087::Input>(Self::serve_direct_087),
            SignalEntrance::Ordinary088.offer::<signal_flow_088::Input>(Self::serve_direct_088),
            SignalEntrance::TaggedOrdinary088
                .offer::<flow_mcp_signal::retained_0_95::ordinary::FromFlowId>(
                    Self::serve_tagged_088,
                ),
            SignalEntrance::Ordinary089.offer::<signal_flow_089::Input>(Self::serve_direct_089),
            SignalEntrance::TaggedOrdinary089
                .offer::<flow_mcp_signal::retained_0_96::ordinary::FromFlowId>(
                    Self::serve_tagged_089,
                ),
            SignalEntrance::Ordinary090.offer::<signal_flow_090::Input>(Self::serve_direct_090),
            SignalEntrance::TaggedOrdinary090
                .offer::<flow_mcp_signal::retained_0_90::ordinary::FromFlowId>(
                    Self::serve_tagged_090,
                ),
        ];
        match self.greet::<Input>(nexus, &alternatives) {
            Ok(Some(serve)) => return serve(self, nexus),
            Ok(None) => {}
            Err(GreetingEnd::Refused) => return Err("ordinary greeting refused".into()),
            Err(GreetingEnd::Transport(error)) => return Err(error),
        }
        let frame = self.peer.read_frame()?;
        // A frame that decodes as no Input, an earlier hook's Report among
        // them, is refused in this contract's words and recorded.
        let query =
            match nexus.ordinary_query(&frame, self.process.as_ref(), self.peer.peer_process()) {
                Ok(query) => query,
                Err(refused) => return self.peer.write_response(&refused),
            };
        use connection_adapter::AdaptsDecodedConnection;
        self.serve_decoded_ordinary(nexus, query, None)
    }

    fn serve_meta(mut self, nexus: &RunningNexus) -> Result<(), String> {
        use crate::tagged_entrance::{
            ServesRetainedMeta, ServesTaggedFlow096, ServesTaggedMeta140, ServesTaggedMeta153,
        };
        let alternatives = [
            SignalEntrance::Tagged
                .offer::<flow_mcp_signal::meta::FromFlowId>(Self::serve_tagged_meta),
            SignalEntrance::Meta138.offer::<::meta_signal_flow_138::Input>(
                Self::serve_direct_retained_meta::<::meta_signal_flow_138::Input>,
            ),
            SignalEntrance::Meta139.offer::<::meta_signal_flow_139::Input>(
                Self::serve_direct_retained_meta::<::meta_signal_flow_139::Input>,
            ),
            SignalEntrance::TaggedMeta139
                .offer::<flow_mcp_signal::retained_0_96::meta::FromFlowId>(
                    Self::serve_tagged_meta_139,
                ),
            SignalEntrance::Meta140.offer::<::meta_signal_flow_140::Input>(
                Self::serve_direct_retained_meta::<::meta_signal_flow_140::Input>,
            ),
            SignalEntrance::TaggedMeta140
                .offer::<flow_mcp_signal::retained_0_97::meta::FromFlowId>(
                    Self::serve_tagged_meta_140,
                ),
            SignalEntrance::Meta153.offer::<::meta_signal_flow_153::Input>(
                Self::serve_direct_retained_meta::<::meta_signal_flow_153::Input>,
            ),
            SignalEntrance::TaggedMeta153
                .offer::<flow_mcp_signal::retained_meta_0_153::meta::FromFlowId>(
                    Self::serve_tagged_meta_153,
                ),
        ];
        match self.greet::<meta_signal_flow::Input>(nexus, &alternatives) {
            Ok(Some(serve)) => return serve(self, nexus),
            Ok(None) => {}
            Err(GreetingEnd::Refused) => return Err("meta greeting refused".into()),
            Err(GreetingEnd::Transport(error)) => return Err(error),
        }
        let query = self.peer.read_meta_query()?;
        use connection_adapter::AdaptsDecodedConnection;
        self.serve_decoded_meta(nexus, query, None)
    }
}

impl ServesAttachedRetirement for Connection {
    fn serve_attached_retirement(
        &mut self,
        subscription: &RetirementSubscription,
    ) -> Result<(), String> {
        self.entrance.ordinary_reply(
            &mut self.peer,
            &Output::RetirementObserved(subscription.snapshot.clone()),
        )?;
        let mut reader = self.peer.try_clone().map_err(|error| error.to_string())?;
        reader
            .set_read_timeout(None)
            .map_err(|error| error.to_string())?;
        let watched = subscription.clone();
        let watcher = std::thread::Builder::new()
            .name("flow-handover-retirement-observer-peer".into())
            .spawn(move || {
                let mut bytes = [0_u8; 256];
                loop {
                    match reader.read(&mut bytes) {
                        Ok(0) | Err(_) => break,
                        Ok(_) => {}
                    }
                }
                watched.disconnect();
            })
            .map_err(|error| error.to_string())?;
        let result = loop {
            match subscription.next_response() {
                Ok(response @ Output::RetirementObservationFailed(_)) => {
                    break self.entrance.ordinary_reply(&mut self.peer, &response);
                }
                Ok(response) => {
                    if let Err(error) = self.entrance.ordinary_reply(&mut self.peer, &response) {
                        break Err(error);
                    }
                }
                Err(error) => break Err(error),
            }
        };
        let _ = self.peer.shutdown(Shutdown::Both);
        let watcher_result = watcher
            .join()
            .map_err(|_| "retirement peer-disconnect watcher panicked".to_owned());
        result.and(watcher_result)
    }
}

/// A configuration change, one family whole or one declaration alone,
/// committed and applied.
pub trait ConfiguresFromMeta {
    fn configure_meta(&self, edit: store::ConfigurationEdit) -> meta_signal_flow::Output;
}

impl ConfiguresFromMeta for RunningNexus {
    fn configure_meta(&self, edit: store::ConfigurationEdit) -> meta_signal_flow::Output {
        use store::EchoesConfigurationEdit;
        let before = self.store.configuration_snapshot().ok().flatten();
        // A taken edit is answered by its echo, whether or not it wrote.
        let echo = edit.echo();
        // A module an Amend adds is resolved by the composer this Nexus
        // launches with, through its configured Curriculum socket.
        let composer = self.composer.current();
        match self.store.edit_configuration(edit, &*composer) {
            Ok(commit) => {
                if commit == store::ConfigurationCommit::Written {
                    if let Err(error) = self.apply_configuration(before.as_ref()) {
                        eprintln!("flow-nexus: a committed configuration was not applied: {error}");
                    }
                    self.configuration_changes.announce();
                    self.store.reminder_changes.announce();
                }
                echo
            }
            Err(store::StoreError::ContextWarningConfigurationRefused(reason)) => {
                meta_signal_flow::Output::ConfigureRefused(
                    meta_signal_flow::ConfigureRefusal::ContextWarningConfigurationRefused(reason),
                )
            }
            Err(store::StoreError::HandoverConfigurationRefused(reason)) => {
                meta_signal_flow::Output::ConfigureRefused(
                    meta_signal_flow::ConfigureRefusal::HandoverConfigurationRefused(reason),
                )
            }
            Err(store::StoreError::DuplicateConfigurationEntry) => {
                meta_signal_flow::Output::ConfigureRefused(
                    meta_signal_flow::ConfigureRefusal::DuplicateEntry,
                )
            }
            Err(store::StoreError::EffortModelMismatch(model)) => {
                meta_signal_flow::Output::ConfigureRefused(
                    meta_signal_flow::ConfigureRefusal::EffortModelMismatch(model),
                )
            }
            Err(store::StoreError::CodexModelsOverlap) => {
                meta_signal_flow::Output::ConfigureRefused(
                    meta_signal_flow::ConfigureRefusal::CodexModelsOverlap,
                )
            }
            Err(store::StoreError::UnknownFeature(leave_out)) => {
                meta_signal_flow::Output::ConfigureRefused(
                    meta_signal_flow::ConfigureRefusal::UnknownFeature(leave_out),
                )
            }
            Err(store::StoreError::UnknownPermaflow(address)) => {
                meta_signal_flow::Output::ConfigureRefused(
                    meta_signal_flow::ConfigureRefusal::UnknownPermaflowAtAddress(address),
                )
            }
            Err(store::StoreError::ConfigureRefused(refusal)) => {
                meta_signal_flow::Output::ConfigureRefused(refusal)
            }
            Err(store::StoreError::UnknownModule(identity)) => {
                meta_signal_flow::Output::ConfigureRefused(
                    meta_signal_flow::ConfigureRefusal::UnknownModule(identity),
                )
            }
            Err(store::StoreError::CurriculumUnavailable) => {
                meta_signal_flow::Output::ConfigureRefused(
                    meta_signal_flow::ConfigureRefusal::CurriculumUnavailable,
                )
            }
            Err(store::StoreError::TopicRefused(topic)) => {
                meta_signal_flow::Output::ConfigureRefused(
                    meta_signal_flow::ConfigureRefusal::TopicRefused(flow_ethos::Topic(topic)),
                )
            }
            Err(store::StoreError::MinutesRefused(refusal)) => {
                meta_signal_flow::Output::ConfigureRefused(
                    meta_signal_flow::ConfigureRefusal::MinutesRefused(refusal),
                )
            }
            Err(store::StoreError::CountersRefused(refusal)) => {
                meta_signal_flow::Output::ConfigureRefused(
                    meta_signal_flow::ConfigureRefusal::CountersRefused(refusal),
                )
            }
            Err(store::StoreError::RequestIdDrawsRefused) => {
                meta_signal_flow::Output::ConfigureRefused(
                    meta_signal_flow::ConfigureRefusal::RequestIdDrawsRefused,
                )
            }
            Err(store::StoreError::EndedTurnRetentionRefused) => {
                meta_signal_flow::Output::ConfigureRefused(
                    meta_signal_flow::ConfigureRefusal::EndedTurnRetentionRefused,
                )
            }
            Err(store::StoreError::WaitRefused(wait_name)) => {
                meta_signal_flow::Output::ConfigureRefused(
                    meta_signal_flow::ConfigureRefusal::WaitRefused(wait_name),
                )
            }
            Err(store::StoreError::AncestryLimitRefused) => {
                meta_signal_flow::Output::ConfigureRefused(
                    meta_signal_flow::ConfigureRefusal::AncestryLimitRefused,
                )
            }
            Err(store::StoreError::ReadinessLinesRefused) => {
                meta_signal_flow::Output::ConfigureRefused(
                    meta_signal_flow::ConfigureRefusal::ReadinessLinesRefused,
                )
            }
            Err(store::StoreError::AnnouncementTriesRefused) => {
                meta_signal_flow::Output::ConfigureRefused(
                    meta_signal_flow::ConfigureRefusal::AnnouncementTriesRefused,
                )
            }
            Err(store::StoreError::NexusUnconfigured) => meta_signal_flow::Output::Unconfigured,
            Err(
                store::StoreError::InvalidHeartbeatPeriod
                | store::StoreError::HerdrPlacementRefused,
            ) => meta_signal_flow::Output::ConfigureRefused(
                meta_signal_flow::ConfigureRefusal::StoreRefused,
            ),
            Err(error) => {
                meta_signal_flow::Output::Refused(meta_signal_flow::Refused_Data::StoreRefused(
                    meta_signal_flow::StoreFailure(error.to_string()),
                ))
            }
        }
    }
}

/// Binds a socket and serves each connection on its own thread.
pub trait ListensOnSocket {
    fn listen(
        &self,
        socket: &Path,
        surface: &str,
        serve: fn(Connection, &Self) -> Result<(), String>,
    ) -> Result<(), String>
    where
        Self: Sync + Sized,
    {
        use placed_socket::{PlacedSocket, PlacesSocket};
        self.listen_on(PlacedSocket::at(socket)?.claim()?, socket, surface, serve)
    }

    /// Serves `listener`, already bound at `socket`, each connection on its
    /// own thread, until a stop; then removes the socket.
    fn listen_on(
        &self,
        listener: UnixListener,
        socket: &Path,
        surface: &str,
        serve: fn(Connection, &Self) -> Result<(), String>,
    ) -> Result<(), String>
    where
        Self: Sync + Sized,
    {
        std::thread::scope(|scope| {
            // A stop requested before serving began found no accept to wake.
            let incoming = listener
                .incoming()
                .take(if self.stopping() { 0 } else { usize::MAX });
            for peer in incoming {
                // A stop wakes this accept with its own connection; whatever
                // was accepted with it is closed unanswered.
                if self.stopping() {
                    break;
                }
                let connection = match peer
                    .map_err(|error| error.to_string())
                    .and_then(Connection::accepted)
                {
                    Ok(connection) => connection,
                    Err(error) => {
                        eprintln!("flow-nexus: {surface} accept failed: {error}");
                        continue;
                    }
                };
                scope.spawn(move || {
                    if let Err(error) = serve(connection, self) {
                        eprintln!("flow-nexus: {surface} connection dropped: {error}");
                    }
                });
            }
        });
        // Every accepted connection has finished: the scope joined them.
        let _ = fs::remove_file(socket);
        if self.stopping() {
            Ok(())
        } else {
            Err(format!("{surface} listener closed"))
        }
    }

    /// Whether the Nexus has been told to stop.
    fn stopping(&self) -> bool;
}

impl ListensOnSocket for RunningNexus {
    fn stopping(&self) -> bool {
        self.stopping.requested()
    }
}

/// The Nexus's stop request: once set it stays set, and its announcement
/// is a descriptor that becomes readable, so a thread blocked on its own
/// descriptors wakes on the stop with them.
pub struct Stopping {
    requested: AtomicBool,
    announced: event_wait::Announcement,
}

impl Default for Stopping {
    fn default() -> Self {
        use event_wait::AnnouncesOnce;
        Self {
            requested: AtomicBool::new(false),
            announced: event_wait::Announcement::open()
                .expect("the kernel opens an eventfd for the stop request"),
        }
    }
}

/// What a stop request can say: whether it was made, making it, and the
/// descriptor that is readable once it is made.
pub trait HoldsStopRequest {
    fn requested(&self) -> bool;
    fn request(&self);
    fn descriptor(&self) -> std::os::fd::BorrowedFd<'_>;
}

impl HoldsStopRequest for Stopping {
    fn requested(&self) -> bool {
        self.requested.load(Ordering::SeqCst)
    }

    fn request(&self) {
        use event_wait::AnnouncesOnce;
        self.requested.store(true, Ordering::SeqCst);
        self.announced.announce();
    }

    fn descriptor(&self) -> std::os::fd::BorrowedFd<'_> {
        use event_wait::AnnouncesOnce;
        self.announced.descriptor()
    }
}

/// Stops a running Nexus so that every thread borrowing it returns and the
/// store closes cleanly: the accept loops stop taking connections and join
/// the ones in flight, the launch promoter and launch observers return, and
/// agent observers wake on the stop's descriptor and end.
pub trait StopsNexus {
    fn stop(&self, sockets: &[&Path]);
}

impl StopsNexus for RunningNexus {
    fn stop(&self, sockets: &[&Path]) {
        self.stopping.request();
        {
            let _gate = self
                .store
                .handover_write_gate
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            self.store.handover_observations.fail_all(
                signal_flow::RetirementObservationFailure::MissingEvidence(
                    "the Nexus stopped; the retirement observation is incomplete".into(),
                ),
            );
        }
        self.store.launch_changes.announce();
        self.pending_rests.changes.announce();
        self.store.reminder_changes.announce();
        self.store.metaflow_changes.announce();
        self.store.delivery_retirements.changes.announce();
        self.configuration_changes.announce();
        // Each accept loop is blocked in accept; a connection wakes it. A
        // listener not yet bound sees the request once it binds.
        for socket in sockets {
            let _ = UnixStream::connect(socket);
        }
    }
}

/// SIGTERM and SIGINT, taken by one watching thread instead of killing the
/// process, so a stop closes the store. The signals are blocked before any
/// thread starts, so every thread inherits the block, and are read from a
/// signalfd; a spawned child process starts with an empty mask.
pub struct TerminationSignals {
    signals: std::os::fd::OwnedFd,
}

/// Blocks the termination signals, then watches for them.
pub trait WatchesTerminationSignals: Sized {
    /// Blocks SIGTERM and SIGINT in the calling thread and opens the
    /// signalfd they are read from; call before any other thread starts.
    fn block() -> Self;

    /// Blocks until SIGTERM or SIGINT arrives, true, or until `stopping`
    /// is requested by another path, false. Both are events: the
    /// signalfd and the stop's descriptor are waited on together.
    fn watch(&self, stopping: &Stopping) -> bool;
}

impl WatchesTerminationSignals for TerminationSignals {
    fn block() -> Self {
        use std::os::fd::FromRawFd;
        // SAFETY: the set is initialized by sigemptyset before use;
        // pthread_sigmask and signalfd only read it, and the descriptor
        // signalfd returns is owned by nothing else.
        unsafe {
            let mut set = std::mem::zeroed::<libc::sigset_t>();
            libc::sigemptyset(&mut set);
            libc::sigaddset(&mut set, libc::SIGTERM);
            libc::sigaddset(&mut set, libc::SIGINT);
            libc::pthread_sigmask(libc::SIG_BLOCK, &set, std::ptr::null_mut());
            let descriptor = libc::signalfd(-1, &set, libc::SFD_CLOEXEC | libc::SFD_NONBLOCK);
            assert!(
                descriptor >= 0,
                "the kernel opens a signalfd for the termination signals"
            );
            Self {
                signals: std::os::fd::OwnedFd::from_raw_fd(descriptor),
            }
        }
    }

    fn watch(&self, stopping: &Stopping) -> bool {
        use event_wait::AwaitsDescriptors;
        use std::os::fd::{AsFd, AsRawFd};
        loop {
            let ready = match [self.signals.as_fd(), stopping.descriptor()].ready(None) {
                Ok(ready) => ready,
                Err(error) => {
                    eprintln!("flow-nexus: termination signals unwatchable: {error}");
                    return false;
                }
            };
            if ready[0] {
                // SAFETY: signalfd_siginfo is plain integers, valid zeroed.
                let mut information = unsafe { std::mem::zeroed::<libc::signalfd_siginfo>() };
                // SAFETY: the buffer is one signalfd_siginfo, the unit a
                // signalfd read returns, borrowed for the call.
                let read = unsafe {
                    libc::read(
                        self.signals.as_raw_fd(),
                        (&raw mut information).cast::<libc::c_void>(),
                        std::mem::size_of::<libc::signalfd_siginfo>(),
                    )
                };
                let signal = information.ssi_signo as i32;
                if read > 0 && (signal == libc::SIGTERM || signal == libc::SIGINT) {
                    return true;
                }
            }
            if ready[1] || stopping.requested() {
                return false;
            }
        }
    }
}

/// A read-only listing projects harness standing from the current record and
/// transport availability from Herdr. Neither fact substitutes for the other.
/// Without a current record the lifecycle field retains its registered value;
/// decisions still receive NoRecord. Listing never creates a current record.
pub trait ReconcilesListedFlows {
    fn reconciled(&self, nodes: Vec<FlowNode>) -> Vec<FlowNode>;
    fn reconciled_node(&self, node: FlowNode) -> FlowNode;
}

impl ReconcilesListedFlows for RunningNexus {
    fn reconciled(&self, nodes: Vec<FlowNode>) -> Vec<FlowNode> {
        nodes
            .into_iter()
            .map(|node| self.reconciled_node(node))
            .collect()
    }

    fn reconciled_node(&self, node: FlowNode) -> FlowNode {
        if !node.flow_lifecycle.is_live() {
            return node;
        }
        use crate::generated::memory::SeatStanding;
        use crate::store::current_seat::SeatDecision;
        let mut node = node;
        match self.store.seat_decision(&node.flow_id.0) {
            Ok(SeatDecision::Observed(SeatStanding::Alive(_))) => {
                node.flow_lifecycle = FlowLifecycle::Active
            }
            Ok(SeatDecision::Observed(SeatStanding::Ended)) => {
                return FlowNode {
                    endpoint_selection: EndpointSelection::Unavailable,
                    herdr_route_selection: HerdrRouteSelection::Unavailable,
                    flow_lifecycle: FlowLifecycle::Exited,
                    ..node
                };
            }
            _ => {}
        }
        match self.herdr.pane_presence(&node) {
            herdr::PanePresence::Present => self.herdr.refresh_route(node),
            herdr::PanePresence::Unknown => node,
            herdr::PanePresence::Absent | herdr::PanePresence::Bare => FlowNode {
                endpoint_selection: EndpointSelection::Unavailable,
                herdr_route_selection: HerdrRouteSelection::Unavailable,
                ..node
            },
        }
    }
}

/// An ordinary HarnessReset's answer as the meta surface gives it.
trait AnswersOnMeta {
    fn into_meta(self) -> meta_signal_flow::Output;
}

impl AnswersOnMeta for Output {
    fn into_meta(self) -> meta_signal_flow::Output {
        match self {
            Output::HarnessResetCompleted(flow_id) => {
                meta_signal_flow::Output::HarnessResetCompleted(flow_id)
            }
            Output::HarnessResetQueued(flow_id) => {
                meta_signal_flow::Output::HarnessResetQueued(flow_id)
            }
            Output::HarnessResetRefused(refusal) => {
                meta_signal_flow::Output::HarnessResetRefused(refusal)
            }
            Output::Refused(refusal) => meta_signal_flow::Output::OrdinaryRefused(refusal),
            // It answers nothing else.
            other => {
                meta_signal_flow::Output::Refused(meta_signal_flow::Refused_Data::StoreRefused(
                    meta_signal_flow::StoreFailure(format!("unexpected answer {other:?}")),
                ))
            }
        }
    }
}

trait DispatchesSerially {
    /// Store transitions are read-modify-write; one dispatch runs at a time
    /// across both sockets while frames are read concurrently. A query
    /// that takes the gate for its own steps (a Refresh, a Replace, a
    /// HarnessReset, a bind, a delivery, a Cancel, a CloseRequest, a Clear, a
    /// Push) runs off it, as a wake does.
    fn dispatch_serially(&self, query: Input, origin: Origin) -> Output;
    /// A Refresh from the caller read off its connection, off the gate as
    /// any Refresh is dispatched.
    fn dispatch_refresh(
        &self,
        address: signal_flow::Address,
        caller: crate::generated::memory::RefreshCaller,
    ) -> Output;
    fn dispatch_meta_serially(
        &self,
        query: meta_signal_flow::Input,
        resolver: Option<meta_signal_flow::ResolverIdentity>,
    ) -> meta_signal_flow::Output;
}

impl DispatchesSerially for RunningNexus {
    fn dispatch_refresh(
        &self,
        address: signal_flow::Address,
        caller: crate::generated::memory::RefreshCaller,
    ) -> Output {
        use crate::waking::RefreshesMetaflows;
        self.refresh(&address, &caller)
    }

    fn dispatch_serially(&self, query: Input, origin: Origin) -> Output {
        if let Input::Start(_)
        | Input::StartWithHandover(_)
        | Input::StartProfile(_)
        | Input::Launch(_)
        | Input::TakeDown(_)
        | Input::Refresh(_)
        | Input::Replace(_)
        | Input::HarnessReset(_)
        | Input::DeliverAll(_)
        | Input::BindSeat(_)
        | Input::Adopt(_)
        | Input::Bind(_)
        | Input::Identify(_)
        | Input::IdentifyThread(_)
        | Input::Lock(_)
        | Input::Deliver(_)
        | Input::Release(_)
        | Input::Cancel(_)
        | Input::CloseRequest(_)
        | Input::Remind(_)
        | Input::Clear(_)
        | Input::ClearAll
        | Input::Push(_) = &query
        {
            let launch = matches!(
                query,
                Input::Start(_) | Input::StartWithHandover(_) | Input::StartProfile(_)
            );
            let response = self.dispatch_from(query, origin);
            if launch {
                self.wake_deferred();
            }
            return response;
        }
        let response = {
            let _turn = self
                .dispatch_gate
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            self.dispatch_from(query, origin)
        };
        self.wake_deferred();
        response
    }

    fn dispatch_meta_serially(
        &self,
        query: meta_signal_flow::Input,
        resolver: Option<meta_signal_flow::ResolverIdentity>,
    ) -> meta_signal_flow::Output {
        // ForceAssign and Forget answer their commits without running
        // deferred delivery or waiting for a superseded owner.
        // Readdress takes configuration and waking control before it
        // takes the dispatch gate itself.
        if matches!(
            &query,
            meta_signal_flow::Input::ForceAssign(_)
                | meta_signal_flow::Input::ConfigureSocketLink(_)
                | meta_signal_flow::Input::SocketLinkConfiguration
                | meta_signal_flow::Input::Register(_)
                | meta_signal_flow::Input::RegisterVisitor(_)
                | meta_signal_flow::Input::ExportDatabase(_)
                | meta_signal_flow::Input::Forget(_)
                | meta_signal_flow::Input::Readdress(_)
                | meta_signal_flow::Input::SettleRetiredClaudeStart(_)
        ) {
            return self.dispatch_meta_from(query, resolver);
        }
        // A HarnessReset and every override run off the gate, each taking it for
        // its own steps: a Renew, a Deliver and a Resume launch or deliver
        // as a wake does.
        if let meta_signal_flow::Input::HarnessReset(_)
        | meta_signal_flow::Input::SetState(_)
        | meta_signal_flow::Input::CrystallizeNow(_)
        | meta_signal_flow::Input::Renew(_)
        | meta_signal_flow::Input::Close(_)
        | meta_signal_flow::Input::Command(_)
        | meta_signal_flow::Input::DeliverAtAddress(_)
        | meta_signal_flow::Input::Deliver(_)
        | meta_signal_flow::Input::Unlock(_)
        | meta_signal_flow::Input::Hold
        | meta_signal_flow::Input::Resume
        | meta_signal_flow::Input::HoldPermaflow(_)
        | meta_signal_flow::Input::ReleasePermaflow(_)
        | meta_signal_flow::Input::ReleaseParkedLaunches(_) = &query
        {
            let response = self.dispatch_meta_from(query, resolver);
            self.wake_deferred();
            return response;
        }
        let configuration = matches!(
            &query,
            meta_signal_flow::Input::Configure(_) | meta_signal_flow::Input::Remove(_)
        )
        .then(|| self.store.effect_epochs.configuring());
        let withdrawing = match &query {
            meta_signal_flow::Input::Withdraw(withdraw) => Some(withdraw.address.clone()),
            _ => None,
        };
        let response = {
            let _turn = self
                .dispatch_gate
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            self.dispatch_meta_from(query, resolver)
        };
        drop(configuration);
        // A resolution that committed leaves the oldest request queued (Absent)
        // or the next one oldest (Delivered), and a withdrawal may leave
        // another oldest: a seat already resting gets no turn end, so it is
        // handed that request now, the gate given back.
        match (&response, withdrawing) {
            (meta_signal_flow::Output::QueueDeliveryResolved(resolved), _) => {
                self.drain_awake(&resolved.address);
            }
            (meta_signal_flow::Output::Withdrawn, Some(address)) => {
                self.drain_awake(&address);
            }
            _ => {}
        }
        response
    }
}

pub trait ServesOrdinary {
    fn serve_ordinary(&self, socket: &Path) -> Result<(), String>;
    /// Serves the ordinary socket already bound at `socket`.
    fn serve_ordinary_on(&self, listener: UnixListener, socket: &Path) -> Result<(), String>;
}

impl ServesOrdinary for RunningNexus {
    fn serve_ordinary(&self, socket: &Path) -> Result<(), String> {
        self.listen(socket, "ordinary", Connection::serve_ordinary)
    }

    fn serve_ordinary_on(&self, listener: UnixListener, socket: &Path) -> Result<(), String> {
        self.listen_on(listener, socket, "ordinary", Connection::serve_ordinary)
    }
}

pub trait ServesMeta {
    fn serve_meta(&self, socket: &Path) -> Result<(), String>;
    /// Serves the meta socket already bound at `socket`.
    fn serve_meta_on(&self, listener: UnixListener, socket: &Path) -> Result<(), String>;
}

impl ServesMeta for RunningNexus {
    fn serve_meta(&self, socket: &Path) -> Result<(), String> {
        self.listen(socket, "meta", Connection::serve_meta)
    }

    fn serve_meta_on(&self, listener: UnixListener, socket: &Path) -> Result<(), String> {
        self.listen_on(listener, socket, "meta", Connection::serve_meta)
    }
}

/// systemd's readiness protocol: a unit of Type=notify has started once its
/// main process sends `READY=1` to the datagram socket `NOTIFY_SOCKET`
/// names, a path or, after `@`, an abstract name.
pub struct Readiness;

/// Announces that the Nexus serves.
pub trait AnnouncesReadiness {
    /// Sends `READY=1` to `$NOTIFY_SOCKET` when it is set; does nothing
    /// when it is not.
    fn announce_ready() -> Result<(), String>;
}

impl AnnouncesReadiness for Readiness {
    fn announce_ready() -> Result<(), String> {
        use std::os::linux::net::SocketAddrExt;
        use std::os::unix::net::{SocketAddr, UnixDatagram};
        let Some(target) = std::env::var_os("NOTIFY_SOCKET") else {
            return Ok(());
        };
        let address = match target.as_encoded_bytes().strip_prefix(b"@") {
            Some(name) => SocketAddr::from_abstract_name(name),
            None => SocketAddr::from_pathname(Path::new(&target)),
        }
        .map_err(|error| format!("NOTIFY_SOCKET {}: {error}", target.display()))?;
        UnixDatagram::unbound()
            .and_then(|socket| socket.send_to_addr(b"READY=1", &address))
            .map(|_| ())
            .map_err(|error| format!("NOTIFY_SOCKET {}: {error}", target.display()))
    }
}

/// How a greeting that did not settle the contract ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GreetingEnd {
    /// A typed `ContractMismatch` was written and the refusal recorded,
    /// metadata alone.
    Refused,
    /// The peer went or the frame could not be read; nothing was written.
    Transport(String),
}

/// A greeting selects one exact contract for this socket, before any
/// request is decoded. An unrecognized digest is refused as before.
trait GreetsPeers {
    fn greet<C: signal::Contracted>(
        &mut self,
        nexus: &RunningNexus,
        alternatives: &[AlternativeEntrance],
    ) -> Result<Option<ServeRequest>, GreetingEnd>;
}

impl GreetsPeers for Connection {
    fn greet<C: signal::Contracted>(
        &mut self,
        nexus: &RunningNexus,
        alternatives: &[AlternativeEntrance],
    ) -> Result<Option<ServeRequest>, GreetingEnd> {
        use crate::undecodable::ReadsOrdinaryFrames;
        let frame = self.peer.read_frame().map_err(GreetingEnd::Transport)?;
        let (receipt, alternative) =
            match rkyv::from_bytes::<signal::Handshake, rkyv::rancor::Error>(&frame) {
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
        let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&receipt)
            .map_err(|error| GreetingEnd::Transport(error.to_string()))?;
        self.peer
            .write_frame(&bytes)
            .map_err(GreetingEnd::Transport)?;
        match receipt {
            signal::HandshakeReceipt::Greeted(_) => {
                self.entrance = alternative.map_or(SignalEntrance::Direct, |offer| offer.replies);
                {
                    use crate::tagged_entrance::JournalsEntranceGreetings;
                    nexus.greeted_through(
                        self.entrance,
                        self.process.as_ref(),
                        self.peer.peer_process(),
                    );
                }
                Ok(alternative.map(|offer| offer.serve))
            }
            signal::HandshakeReceipt::ContractMismatch(_) => {
                nexus.refused_greeting(self.process.as_ref(), self.peer.peer_process());
                let _ = self.peer.shutdown(Shutdown::Both);
                Err(GreetingEnd::Refused)
            }
        }
    }
}

/// A Unix stream carries Signal as length-prefixed rkyv frames of at most
/// 1 MiB.
pub trait CarriesSignalFrames {
    const FRAME_LIMIT: usize = 1024 * 1024;

    fn write_frame(&mut self, bytes: &[u8]) -> Result<(), String>;
    fn read_frame(&mut self) -> Result<Vec<u8>, String>;
    fn write_query(&mut self, value: &Input) -> Result<(), String>;
    fn read_query(&mut self) -> Result<Input, String>;
    fn write_response(&mut self, value: &Output) -> Result<(), String>;
    fn read_response(&mut self) -> Result<Output, String>;
    fn read_meta_query(&mut self) -> Result<meta_signal_flow::Input, String>;
    fn write_meta_response(&mut self, value: &meta_signal_flow::Output) -> Result<(), String>;
}

impl CarriesSignalFrames for UnixStream {
    fn write_frame(&mut self, bytes: &[u8]) -> Result<(), String> {
        self.write_all(&(bytes.len() as u32).to_be_bytes())
            .map_err(|e| e.to_string())?;
        self.write_all(bytes).map_err(|e| e.to_string())
    }

    fn read_frame(&mut self) -> Result<Vec<u8>, String> {
        let mut length = [0; 4];
        self.read_exact(&mut length).map_err(|e| e.to_string())?;
        let length = u32::from_be_bytes(length) as usize;
        if length > Self::FRAME_LIMIT {
            return Err("Signal frame exceeds 1 MiB".into());
        }
        let mut bytes = vec![0; length];
        self.read_exact(&mut bytes).map_err(|e| e.to_string())?;
        Ok(bytes)
    }

    fn write_query(&mut self, value: &Input) -> Result<(), String> {
        self.write_frame(&rkyv::to_bytes::<rkyv::rancor::Error>(value).map_err(|e| e.to_string())?)
    }

    fn read_query(&mut self) -> Result<Input, String> {
        rkyv::from_bytes::<Input, rkyv::rancor::Error>(&self.read_frame()?)
            .map_err(|e| e.to_string())
    }

    fn write_response(&mut self, value: &Output) -> Result<(), String> {
        self.write_frame(&rkyv::to_bytes::<rkyv::rancor::Error>(value).map_err(|e| e.to_string())?)
    }

    fn read_response(&mut self) -> Result<Output, String> {
        rkyv::from_bytes::<Output, rkyv::rancor::Error>(&self.read_frame()?)
            .map_err(|e| e.to_string())
    }

    fn read_meta_query(&mut self) -> Result<meta_signal_flow::Input, String> {
        rkyv::from_bytes::<meta_signal_flow::Input, rkyv::rancor::Error>(&self.read_frame()?)
            .map_err(|e| e.to_string())
    }

    fn write_meta_response(&mut self, value: &meta_signal_flow::Output) -> Result<(), String> {
        self.write_frame(&rkyv::to_bytes::<rkyv::rancor::Error>(value).map_err(|e| e.to_string())?)
    }
}

// The unit tests live under tests/unit, which the library's build never
// reads, so an edit to one rebuilds the test build alone.
#[cfg(test)]
#[path = "../tests/unit"]
mod tests {
    use crate::herdr::ConfiguresHerdrCli;
    use crate::herdr::ReadsHerdrPanes;
    use crate::live::{HoldsLiveValue, Live};
    mod admission;
    mod codex_refresh;
    pub(crate) mod codex_turns;
    pub(crate) mod configuring;
    mod counters;
    mod curriculum;
    mod delivery;
    mod down_admission;
    mod ending;
    mod faculty_struct_upgrade;
    pub(crate) mod feature_name_upgrade;
    mod handover;
    mod handover_archive;
    pub(crate) mod handover_configuration;
    mod handover_memory;
    mod handover_reminding;
    mod harness_reset;
    mod heartbeat_production;
    mod implicit_start_recovery;
    mod launching_nexus;
    mod model;
    mod observe_metaflows;
    mod open_requests;
    mod overriding;
    mod queue_drain;
    mod queue_operations;
    mod readdress;
    mod reap_takeover;
    pub(crate) mod reaping;
    mod recovery;
    mod refresh_and_compaction;
    mod refreshing;
    mod refusal_shape_upgrade;
    mod registering;
    mod rehearsing;
    mod reminding;
    mod repairing;
    mod reservation;
    mod seat_binding;
    mod send_admission;
    mod send_tool;
    mod snapshot_sends;
    mod start_admission;
    mod submission;
    mod tagged_entrances;
    mod taking_down;
    mod transitions;
    mod turn_ends;
    mod waking;

    pub(crate) fn sendable_message(message: signal_flow::Message) -> signal_flow::SendableMessage {
        let request = |request| match request {
            signal_flow::Request::Order(value) => signal_flow::SendableRequest::Order(value),
            signal_flow::Request::Question(value) => signal_flow::SendableRequest::Question(value),
            signal_flow::Request::Living(value) => {
                signal_flow::SendableRequest::Living(signal_flow::SendableRequest_Living_Data {
                    context: value.context,
                    verbatim: value.verbatim,
                })
            }
            signal_flow::Request::Notice(value) => signal_flow::SendableRequest::Notice(value),
            signal_flow::Request::Task(value) => signal_flow::SendableRequest::Task(value),
            signal_flow::Request::Result(flow_ethos::ResultPayload::Answered(value)) => {
                signal_flow::SendableRequest::Result(signal_flow::SendableRequest_Result_Data {
                    request_id: value.request_id,
                    string: value.string,
                })
            }
            signal_flow::Request::Done(flow_ethos::DonePayload::Answered(value)) => {
                signal_flow::SendableRequest::Done(signal_flow::SendableRequest_Done_Data {
                    request_id: value.request_id,
                    string: value.string,
                })
            }
            _ => panic!("the test request is not externally sendable"),
        };
        match message {
            signal_flow::Message::HardAbrupt(value) => {
                signal_flow::SendableMessage::HardAbrupt(request(value))
            }
            signal_flow::Message::MiddleAbrupt(value) => {
                signal_flow::SendableMessage::MiddleAbrupt(request(value))
            }
            signal_flow::Message::Soft(value) => signal_flow::SendableMessage::Soft(request(value)),
        }
    }

    /// The ordinary input a sender writes: it names no priority, so an
    /// Interrupt is what the test's HardAbrupt message becomes, and a plain
    /// Send is what every other one becomes.
    pub(crate) fn send_input(
        address: &signal_flow::Address,
        message: signal_flow::SendableMessage,
    ) -> signal_flow::Input {
        let targeted = |sendable_request| signal_flow::TargetedRequest {
            target: signal_flow::Target::Addressed(address.clone()),
            sendable_request,
        };
        match message {
            signal_flow::SendableMessage::HardAbrupt(request) => {
                signal_flow::Input::Interrupt(targeted(request))
            }
            signal_flow::SendableMessage::MiddleAbrupt(request)
            | signal_flow::SendableMessage::Soft(request) => {
                signal_flow::Input::Send(targeted(request))
            }
        }
    }

    /// The text a recipient is typed for these queued requests: their
    /// readings, one message alone or a vector.
    pub(crate) fn prompt_of(entries: &[flow_ethos::QueueEntry]) -> String {
        use crate::composition::RendersQueuedWork;
        use crate::message_projection::{NameDirectory, ProjectsReading};
        entries
            .iter()
            .map(|entry| entry.reading(&NameDirectory(Vec::new())))
            .collect::<Vec<_>>()
            .prompt_text()
    }

    pub(crate) fn deliver_key(counter: i64) -> signal_flow::DeliverKey {
        signal_flow::DeliverKey {
            namespace: signal_flow::Namespace("testMessageMemory".into()),
            counter: signal_flow::Counter(counter),
        }
    }

    /// The answer is `Unidentified` for exactly this process: the refusal
    /// carries the process beside the evidence read, never an identity.
    pub(crate) fn assert_unidentified(
        response: signal_flow::Output,
        process: &signal_flow::Process,
    ) {
        let signal_flow::Output::Refused(signal_flow::Refusal::Unidentified(evidence)) = response
        else {
            panic!("expected Refused.Unidentified, found {response:?}");
        };
        assert_eq!(&evidence.process, process);
    }

    use super::{
        Arc, CarriesSignalFrames, Connection, Dispatches, ReconcilesListedFlows, RunningNexus,
        ServesConnection, UnixStream,
    };
    use crate::caller::{
        CallerPane, CallerProcess, IdentifiesPeer, LocatesCallerPane, ReadsProcess, ResolvesCaller,
    };
    use crate::fixture_executable::{FixtureExecutable, InstallsScript};
    use crate::{
        codex::{CodexEndpoint, CodexEndpoints},
        composition::{ComposesLaunch, LaunchComposer, OpensLaunchComposer},
        context::FixtureComposer,
        herdr::HerdrCli,
        store::{
            ConfiguresFlowStore, FlowStore, LaunchOutcome, OpensFlowStore, RecordsFlowLifecycle,
            RecordsLaunchOutcome, RecordsNativeLaunchBinding, RecordsNativeLaunchIntent,
            RecordsPromptDeliveryIntent, RecordsPromptDeliveryResult,
            RecordsRegistrationAcknowledgement, RegistersFlowIdentity, ReservesLaunchAttempt,
        },
    };
    use signal_flow::{
        Aspect, CallerIdentity, EndpointSelection, FlowLifecycle, FlowNode, FlowOrigin,
        HarnessKind, HerdrPaneBinding, HerdrRoute, HerdrRouteSelection, Input, LaunchAttemptPhase,
        LaunchProfile, LaunchStatusOutcome, Model, NativeLaunchBinding, NativeLaunchIntent,
        NativeTranscriptAbsence, NativeTranscriptBoundary, Origin, Output, PromptDeliveryIntent,
        PromptDeliveryResult, RegistrationAcknowledgement, StartRejection,
    };
    use std::{
        collections::BTreeSet,
        fs,
        os::unix::fs::MetadataExt,
        os::unix::net::UnixListener,
        path::{Path, PathBuf},
        time::Duration,
    };

    struct NexusFixture {
        directory: tempfile::TempDir,
        nexus: RunningNexus,
        snapshot_program: PathBuf,
        /// The fixture Herdr server's socket for the session
        /// `messaging-build`: the test process listens on it, standing as
        /// that server, and every marked fixture process descends from it.
        _herdr_server: UnixListener,
    }

    fn declared_assignment_fixture(fixture: &NexusFixture, addresses: &[signal_flow::Address]) {
        use crate::store::ManagesMetaflowState;
        use crate::store::faculty_fixture::{NamesFixtureFaculty, RegistersFixtureNames};
        configure_existing_binding_model(fixture);
        let declarations: Vec<meta_signal_flow::ConfigureMetaflow> = addresses
            .iter()
            .cloned()
            .map(|address| meta_signal_flow::ConfigureMetaflow {
                faculty: address.fixture_faculty(),
                address,
                root_option: None,
                leave_outs: signal_flow::LeaveOuts(vec![]),
                system_modules: signal_flow::SystemModules(vec![]),
                prompt_modules: signal_flow::PromptModules(vec![]),
                flow_kind: signal_flow::FlowKind::Regular,
                tool_set: signal_flow::ToolSet::Default,
                continuity: meta_signal_flow::Continuity::Maintained,
                refresh_mode: meta_signal_flow::RefreshMode::Automatic,
                purpose: meta_signal_flow::Purpose("Test hand placement".into()),
                records: meta_signal_flow::Records(vec![]),
                effort: meta_signal_flow::Effort::Default,
            })
            .collect();
        fixture
            .nexus
            .store
            .configure_change(declarations.fixture_domains())
            .unwrap();
        fixture
            .nexus
            .store
            .configure_change(meta_signal_flow::ConfigurationChange::Metaflows(
                declarations,
            ))
            .unwrap();
    }

    fn assignment_address(topic: &str) -> signal_flow::Address {
        signal_flow::Address {
            aspect: Aspect::Mind,
            topic: flow_ethos::Topic(topic.into()),
            model: Model::Sol,
        }
    }

    fn assignment_call(
        address: &signal_flow::Address,
        pane: &str,
        session: &str,
    ) -> meta_signal_flow::Input {
        meta_signal_flow::Input::ForceAssign(meta_signal_flow::ForceAssign_Data {
            address: address.clone(),
            seat_pane: signal_flow::SeatPane {
                herdr_session_name: signal_flow::HerdrSessionName("messaging-build".into()),
                herdr_pane_id: signal_flow::HerdrPaneId(pane.into()),
            },
            native_session_id: signal_flow::NativeSessionId(session.into()),
        })
    }

    #[test]
    fn force_assign_moves_thread_and_pane_without_moving_other_addresses() {
        use super::DispatchesSerially;
        use crate::generated::overriding::RemembersOverrides;
        use crate::generated::transitions::{AskedFlow, RecordsTransitions};
        use crate::harness_reset::FencesSeatEvents;
        use crate::store::down::RecordsDown;
        use crate::store::metaflow::{MutatesMetaflows, SeedsMetaflow, SleepsMetaflows};
        use crate::store::metaflow_declaration::ReadsMetaflowDeclarations;
        use crate::store::{ReadsFlowRoles, ReadsFlowRows};
        use meta_signal_flow::{ForceAssignRejected_Data, Output, State};

        let mut fixture = NexusFixture::new();
        let target = assignment_address("assigned");
        let thread_owner = assignment_address("oldThread");
        let pane_owner = assignment_address("oldPane");
        let unrelated = assignment_address("unrelated");
        let unconfigured = signal_flow::Address {
            model: Model::Terra,
            ..assignment_address("unconfigured")
        };
        declared_assignment_fixture(
            &fixture,
            &[
                target.clone(),
                thread_owner.clone(),
                pane_owner.clone(),
                unrelated.clone(),
                unconfigured.clone(),
            ],
        );
        let assigned_addresses = [&target, &thread_owner, &pane_owner];
        for (index, address) in assigned_addresses.into_iter().enumerate() {
            fixture.nexus.store.seed_metaflow(flow_ethos::Metaflow {
                address: address.clone(),
                state: flow_ethos::State::Asleep,
                past: flow_ethos::Past(vec![]),
                queue: flow_ethos::Queue(vec![signal_flow::QueueEntry {
                    delivery_id: flow_ethos::DeliveryId(index as i64 + 1),
                    request_id: flow_ethos::RequestId("test".into()),
                    sent_by: signal_flow::SentBy::Sender(unrelated.clone()),
                    delivery: flow_ethos::Delivery::Queue,
                    message: flow_ethos::Message::Soft(signal_flow::Request::Order(
                        "leave queued".into(),
                    )),
                }]),
            });
        }
        let capabilities = signal_flow::Lock_Data {
            first_address: target.clone(),
            second_address: pane_owner.clone(),
        };
        let signal_flow::Output::Locked(lock) = fixture
            .nexus
            .store
            .lock_metaflow(capabilities.clone(), 100)
            .unwrap()
        else {
            panic!("lock not taken");
        };
        let before = assigned_addresses.map(|address| {
            (
                fixture
                    .nexus
                    .store
                    .metaflow(address)
                    .unwrap()
                    .unwrap()
                    .queue,
                fixture.nexus.store.metaflow_declaration(address).unwrap(),
            )
        });
        let snapshot = serde_json::json!({"result":{"snapshot":{"panes":[
            {"pane_id":"p1","terminal_id":"t1"},
            {"pane_id":"p2","terminal_id":"t2"},
            {"pane_id":"p3","terminal_id":"t3"},
            {"pane_id":"p4","terminal_id":"t4"}
        ],"agents":[]}}});
        FixtureExecutable {
            path: fixture.snapshot_program.clone(),
        }
        .install(&format!(
            r#"#!/bin/sh
{}
case "$3 $4" in
  'api snapshot') printf '%s\n' '{}' ;;
  *) exit 64 ;;
esac
"#,
            fixture.session_listing(),
            snapshot
        ));
        let identity = fixture.directory.path().join("force-claim");
        FixtureExecutable {
            path: identity.clone(),
        }
        .install(
            r#"#!/bin/sh
printf '%s\n' "$CODEX_SESSION_ID"
"#,
        );
        fixture.nexus.herdr.flow_id_executable = identity;
        let assign = |address, pane, thread| {
            fixture.nexus.dispatch_meta_serially(
                assignment_call(address, pane, thread),
                Some(adoption_resolver()),
            )
        };
        let undeclared = assignment_address("undeclared");
        assert_eq!(
            assign(&undeclared, "p1", "aaaaaa"),
            Output::ForceAssignRejected(ForceAssignRejected_Data::UnknownAddress)
        );
        assert_eq!(
            assign(&unconfigured, "missing", "aaaaaa"),
            Output::ForceAssignRejected(ForceAssignRejected_Data::ModelUnconfigured)
        );
        assert!(
            fixture
                .nexus
                .store
                .metaflow(&unconfigured)
                .unwrap()
                .is_none()
        );
        assert_eq!(
            assign(&target, "missing", "aaaaaa"),
            Output::ForceAssignRejected(ForceAssignRejected_Data::PaneAbsent)
        );
        assert!(matches!(
            assign(&target, "p1", "aaaaaa"),
            Output::ForceAssigned(_)
        ));
        assert!(matches!(
            assign(&thread_owner, "p2", "bbbbbb"),
            Output::ForceAssigned(_)
        ));
        assert!(matches!(
            assign(&pane_owner, "p3", "cccccc"),
            Output::ForceAssigned(_)
        ));
        assert!(matches!(
            assign(&unrelated, "p4", "dddddd"),
            Output::ForceAssigned(_)
        ));
        let incumbent = fixture.nexus.store.flow_node("aaaaaa").unwrap().unwrap();
        let untouched = fixture.nexus.store.metaflow(&unrelated).unwrap().unwrap();
        let old = fixture.nexus.seat_witness("bbbbbb").unwrap();
        fixture
            .nexus
            .store
            .hold_permaflow(pane_owner.clone())
            .unwrap();
        let Output::ForceAssigned(receipt) = assign(&target, "p3", "bbbbbb") else {
            panic!("the claimed thread and named pane could not be assigned");
        };
        assert_eq!(receipt.flow_id.0, "bbbbbb");
        assert_eq!(receipt.displaced.0.unwrap().0, "aaaaaa");
        assert_eq!(receipt.vacated.0.len(), 2);
        assert_eq!(
            fixture
                .nexus
                .store
                .lock_metaflow(capabilities, 101)
                .unwrap(),
            signal_flow::Output::Refused(signal_flow::Refusal::Held(lock))
        );
        for (address, (queue, declaration)) in assigned_addresses.into_iter().zip(before) {
            assert_eq!(
                fixture
                    .nexus
                    .store
                    .metaflow(address)
                    .unwrap()
                    .unwrap()
                    .queue,
                queue
            );
            assert_eq!(
                fixture.nexus.store.metaflow_declaration(address).unwrap(),
                declaration
            );
        }
        assert!(receipt.vacated.0.contains(&thread_owner));
        assert!(receipt.vacated.0.contains(&pane_owner));
        assert_eq!(
            fixture.nexus.store.metaflow(&unrelated).unwrap().unwrap(),
            untouched
        );
        assert_eq!(
            fixture.nexus.store.flow_node("aaaaaa").unwrap().unwrap(),
            incumbent
        );
        for (address, id) in [(&thread_owner, "bbbbbb"), (&pane_owner, "cccccc")] {
            let row = fixture.nexus.store.metaflow(address).unwrap().unwrap();
            assert_eq!(row.state, flow_ethos::State::Asleep);
            assert_eq!(row.past.0.last().unwrap().0, id);
        }
        assert!(
            fixture
                .nexus
                .store
                .permaflow_held(pane_owner.clone())
                .unwrap()
        );
        assert_eq!(
            fixture
                .nexus
                .store
                .flow_node("cccccc")
                .unwrap()
                .unwrap()
                .herdr_route_selection,
            HerdrRouteSelection::Unavailable
        );
        assert!(!fixture.nexus.witness_holds("bbbbbb", Some(&old)));
        let assigned = fixture.nexus.store.flow_node("bbbbbb").unwrap().unwrap();
        assert_eq!(assigned.session_id.0, "bbbbbb");
        assert_eq!(
            fixture
                .nexus
                .store
                .role("bbbbbb")
                .unwrap()
                .unwrap()
                .model_name
                .0,
            "gpt-sol"
        );
        let id = receipt.flow_id;
        assert_eq!(
            fixture.nexus.store.state_of(AskedFlow(id.clone())).unwrap(),
            Some(State::Acting)
        );
        assert!(matches!(
            fixture
                .nexus
                .dispatch_meta(meta_signal_flow::Input::SetState(
                    meta_signal_flow::SetState_Data {
                        flow_id: id.clone(),
                        state: State::Resting
                    }
                )),
            Output::StateSet(_)
        ));
        assert_eq!(
            fixture.nexus.store.state_of(AskedFlow(id.clone())).unwrap(),
            Some(State::Resting)
        );
        assert!(
            fixture
                .nexus
                .store
                .begin_take_down(&target, Some(&id.0), None, String::new())
                .unwrap()
        );
        assert!(
            fixture
                .nexus
                .store
                .finish_take_down(&target, Some(&id.0))
                .unwrap()
        );
        assert_eq!(
            fixture.nexus.store.state_of(AskedFlow(id.clone())).unwrap(),
            Some(State::Down)
        );
        assert!(matches!(
            assign(&target, "p3", "bbbbbb"),
            Output::ForceAssigned(_)
        ));
        assert_eq!(
            fixture.nexus.store.state_of(AskedFlow(id.clone())).unwrap(),
            Some(State::Acting)
        );
        assert!(
            fixture
                .nexus
                .store
                .transitions()
                .unwrap()
                .iter()
                .any(|flow| flow.flow_id == id
                    && flow
                        .transition_vector
                        .iter()
                        .any(|transition| transition.state == State::Down))
        );
        assert!(
            fixture
                .nexus
                .store
                .begin_take_down(&target, Some(&id.0), None, String::new())
                .unwrap()
        );
        assert!(
            fixture
                .nexus
                .store
                .finish_take_down(&target, Some(&id.0))
                .unwrap()
        );
        assert_eq!(
            fixture.nexus.store.state_of(AskedFlow(id.clone())).unwrap(),
            Some(State::Down)
        );
        fixture.restarted();
        assert_eq!(
            fixture.nexus.store.state_of(AskedFlow(id)).unwrap(),
            Some(State::Down)
        );
    }

    #[test]
    fn force_assign_answers_during_open_and_closes_only_the_unused_spare() {
        use super::DispatchesSerially;
        use crate::assignment_authority::OrdersAssignmentEffects;
        use crate::launching::LaunchesFlows;
        use crate::store::ReadsCreatedLaunchPane;
        use crate::store::force_assign::PlacesForcedSeats;
        use crate::store::metaflow::SleepsMetaflows;
        use crate::store::{ReadsLaunchAttempt, RecordsLaunchOutcome};
        use crate::waking::HoldsWakingMetaflows;

        for (assigned_pane, third_address) in
            [("kept", false), ("old-open", false), ("old-open", true)]
        {
            let mut fixture = NexusFixture::new();
            let launch = fixture.staged_launch("oldOpen", None);
            let assign_at = if third_address {
                assignment_address("otherAddress")
            } else {
                launch.profile.address.clone()
            };
            let mut declarations = vec![launch.profile.address.clone()];
            if third_address {
                declarations.push(assign_at.clone());
            }
            declared_assignment_fixture(&fixture, &declarations);
            let third_before = fixture
                .nexus
                .store
                .metaflow(&launch.profile.address)
                .unwrap();
            launch.reserve(&fixture.nexus);
            let root = fixture.directory.path();
            let log = root.join("effects.log");
            let issued = root.join("open-issued");
            let finish = root.join("finish-open");
            let snapshot = serde_json::json!({"result":{"snapshot":{"panes":[
                {"pane_id":"kept","terminal_id":"assigned-term"},
                {"pane_id":"old-open","terminal_id":"old-term"}
            ],"agents":[]}}});
            let pane = serde_json::json!({"result":{
                "workspace":{"workspace_id":"old-workspace"},
                "root_pane":{"pane_id":"old-open","terminal_id":"old-term"}
            }});
            FixtureExecutable {
                path: fixture.snapshot_program.clone(),
            }
            .install(&format!(
                r#"#!/bin/sh
printf '%s\n' "$*" >> '{log}'
{listing}
case "$*" in
  *" workspace create "*) : > '{issued}'; while [ ! -e '{finish}' ]; do sleep .01; done
    printf '%s\n' '{pane}' ;;
  *" api snapshot") printf '%s\n' '{snapshot}' ;;
  *" pane close old-open") printf '%s\n' '{{"result":{{}}}}' ;;
  *) exit 64 ;;
esac
"#,
                log = log.display(),
                listing = fixture.session_listing(),
                issued = issued.display(),
                finish = finish.display(),
            ));
            let identity = root.join("force-claim");
            FixtureExecutable {
                path: identity.clone(),
            }
            .install(
                "#!/bin/sh
printf 'cccccc\n'
",
            );
            fixture.nexus.herdr.flow_id_executable = identity;
            let nexus = &fixture.nexus;
            let address = &launch.profile.address;
            let request = &launch.profile.launch_request_id;
            std::thread::scope(|scope| {
                let old = scope.spawn(|| {
                    let _authority = nexus.store.effect_epochs.enter(address);
                    let _old_lease = nexus.waking.hold(address).unwrap();
                    nexus.launch_reserved(
                        launch.composed.clone(),
                        launch.origin.clone(),
                        None,
                        meta_signal_flow::Root(root.display().to_string()),
                        vec![],
                        None,
                    )
                });
                let limit = std::time::Instant::now() + Duration::from_secs(4);
                while !issued.exists() && std::time::Instant::now() < limit && !old.is_finished() {
                    std::thread::sleep(Duration::from_millis(5));
                }
                if !issued.exists() {
                    fs::write(&finish, "").unwrap();
                    panic!("Open not issued: {:?}", old.join().unwrap());
                }
                let (tx, rx) = std::sync::mpsc::channel();
                let mut call = assignment_call(&assign_at, assigned_pane, "caller-session");
                let meta_signal_flow::Input::ForceAssign(input) = &mut call else {
                    unreachable!()
                };
                input.seat_pane.herdr_session_name = launch.profile.herdr_session_name.clone();
                scope.spawn(move || {
                    tx.send(nexus.dispatch_meta_serially(call, Some(adoption_resolver())))
                        .unwrap()
                });
                let answer = rx.recv_timeout(Duration::from_secs(3));
                let new_lease = if !third_address
                    && matches!(answer, Ok(meta_signal_flow::Output::ForceAssigned(_)))
                {
                    // Retiring the old lease must not take a new lease away.
                    nexus.waking.hold(address)
                } else {
                    None
                };
                fs::write(&finish, "").unwrap();
                let reply = old.join().unwrap();
                assert!(
                    matches!(&answer, Ok(meta_signal_flow::Output::ForceAssigned(assigned)) if assigned.vacated.0.is_empty()),
                    "{answer:?}"
                );
                assert!(matches!(reply, Output::StartRejected(_)), "{reply:?}");
                if third_address {
                    assert!(new_lease.is_none());
                } else {
                    assert!(new_lease.is_some() && nexus.waking.is_waking(address));
                }
            });
            let calls = fs::read_to_string(&log).unwrap();
            assert!(!calls.contains("agent start"), "{calls}");
            assert_eq!(
                calls.contains("pane close old-open"),
                assigned_pane == "kept",
                "{calls}"
            );
            assert_eq!(
                nexus.store.launch_revoked(&request.0).unwrap(),
                !third_address
            );
            if third_address {
                assert_eq!(nexus.store.metaflow(address).unwrap(), third_before);
                assert!(matches!(nexus.store.launch_outcome(&request.0).unwrap(),
                    Some(LaunchOutcome::StartRejected(StartRejection::NativeLaunchRefused(refused)))
                    if refused.native_launch_stage == signal_flow::NativeLaunchStage::Open));
            } else {
                assert!(nexus.store.launch_attempt(&request.0).unwrap().is_none());
            }
            assert!(
                nexus
                    .store
                    .recorded_launch_pane(&request.0)
                    .unwrap()
                    .is_none()
            );
            assert!(
                matches!(nexus.store.metaflow(&assign_at).unwrap().unwrap().state, flow_ethos::State::Awake(id) if id.0 == "cccccc")
            );
        }
    }

    #[test]
    fn force_assign_and_configure_commit_in_order_without_model_conflict() {
        use super::DispatchesSerially;
        use crate::generated::starter::DerivesHarness;
        use crate::herdr::launch::NamesHerdrHarness;
        use crate::live::HoldsLiveValue;
        use crate::store::ReadsFlowRoles;
        use meta_signal_flow::{ConfigurationChange, ConfigureModel, Input, Output};
        use std::sync::mpsc;

        let mut fixture = NexusFixture::new();
        let address = assignment_address("configRace");
        declared_assignment_fixture(&fixture, std::slice::from_ref(&address));
        let root = fixture.directory.path();
        let issued = root.join("claim-issued");
        let finish = root.join("finish-claim");
        let log = root.join("claim-harnesses");
        let snapshot = serde_json::json!({"result":{"snapshot":{
            "panes":[{"pane_id":"hand","terminal_id":"terminal"}],"agents":[]
        }}});
        FixtureExecutable {path: fixture.snapshot_program.clone()}.install(&format!(
            "#!/bin/sh\n{}\ncase \"$*\" in *\" api snapshot\") printf '%s\\n' '{}' ;; *) exit 64 ;; esac\n",
            fixture.session_listing(), snapshot
        ));
        let identity = root.join("force-claim");
        FixtureExecutable {
            path: identity.clone(),
        }
        .install(&format!(
            r#"#!/bin/sh
printf '%s\n' "$1" >> '{log}'
: > '{issued}'
while [ ! -e '{finish}' ]; do sleep .01; done
printf 'cccccc\n'
"#,
            log = log.display(),
            issued = issued.display(),
            finish = finish.display()
        ));
        fixture.nexus.herdr.flow_id_executable = identity;
        let nexus = &fixture.nexus;
        let call = assignment_call(&address, "hand", "fixture-session");
        let next_model = meta_signal_flow::Native("gpt-6.2-sol".into());
        assert_ne!(next_model.0, "gpt-sol");
        let edit = Input::Configure(ConfigurationChange::Models(vec![ConfigureModel {
            model: Model::Sol,
            native: next_model.clone(),
        }]));
        std::thread::scope(|scope| {
            let first = scope
                .spawn(|| nexus.dispatch_meta_serially(call.clone(), Some(adoption_resolver())));
            let limit = std::time::Instant::now() + Duration::from_secs(4);
            while !issued.exists() && std::time::Instant::now() < limit && !first.is_finished() {
                std::thread::sleep(Duration::from_millis(5));
            }
            if !issued.exists() {
                fs::write(&finish, "").unwrap();
                panic!("claim not issued: {:?}", first.join().unwrap());
            }
            let (entered, entry) = mpsc::channel();
            let (answered, answer) = mpsc::channel();
            scope.spawn(move || {
                entered.send(()).unwrap();
                answered
                    .send(nexus.dispatch_meta_serially(edit, Some(adoption_resolver())))
                    .unwrap();
            });
            let entered = entry.recv_timeout(Duration::from_secs(3));
            let early = answer.recv_timeout(Duration::from_millis(120));
            fs::write(&finish, "").unwrap();
            assert!(entered.is_ok());
            assert!(
                matches!(early, Err(mpsc::RecvTimeoutError::Timeout)),
                "{early:?}"
            );
            let first_answer = first.join().unwrap();
            assert!(
                matches!(first_answer, Output::ForceAssigned(_)),
                "{first_answer:?}"
            );
            let edit_answer = answer.recv_timeout(Duration::from_secs(3)).unwrap();
            assert!(
                matches!(edit_answer, Output::Configured(_)),
                "{edit_answer:?}"
            );
        });
        let role = || nexus.store.role("cccccc").unwrap().unwrap().model_name.0;
        assert_eq!(role(), "gpt-sol");
        let second = nexus.dispatch_meta_serially(call, Some(adoption_resolver()));
        assert!(matches!(second, Output::ForceAssigned(_)), "{second:?}");
        assert_eq!(role(), next_model.0);
        let next_harness = nexus
            .codex_endpoints
            .current()
            .harness_for(next_model.0.as_str());
        assert_eq!(
            fs::read_to_string(log).unwrap(),
            format!("codex\n{}\n", next_harness.expected_harness())
        );
    }

    #[test]
    fn a_metaflow_with_no_declaration_is_in_neither_listing() {
        use crate::store::ManagesMetaflowState;
        use crate::store::metaflow::SeedsMetaflow;
        let fixture = NexusFixture::new();
        let address = signal_flow::Address {
            aspect: Aspect::Psyche,
            topic: flow_ethos::Topic("retiredTest".into()),
            model: signal_flow::Model::Haiku,
        };
        let history = flow_ethos::Metaflow {
            address: address.clone(),
            state: flow_ethos::State::Asleep,
            past: flow_ethos::Past(vec![flow_ethos::FlowId("abcdef".into())]),
            queue: flow_ethos::Queue(vec![]),
        };
        let listings = |fixture: &NexusFixture| {
            let Output::Listed(listed) = fixture.nexus.dispatch(Input::Metaflows) else {
                panic!("faculties must be listed");
            };
            let Output::ListedWithIds(with_ids) = fixture.nexus.dispatch(Input::MetaflowsWithIds)
            else {
                panic!("faculties must be listed with their states");
            };
            (listed, with_ids)
        };
        fixture.nexus.store.seed_metaflow(history.clone());
        assert_eq!(listings(&fixture), (vec![], vec![]));
        assert_eq!(
            fixture.nexus.store.list_metaflows().unwrap(),
            vec![history.clone()]
        );
        fixture.nexus.store.seed_metaflow(flow_ethos::Metaflow {
            state: flow_ethos::State::Awake(flow_ethos::FlowId("123abc".into())),
            ..history
        });
        assert_eq!(listings(&fixture), (vec![], vec![]));
    }

    #[test]
    fn forget_parks_work_without_writing_the_native_seat() {
        use crate::DispatchesSerially;
        use crate::binding::{ChecksProcessIdentity, ReadsProcessIdentity};
        use crate::queue_operations::OperatesOnRequestsAndQueues;
        use crate::registering::ObservedRegistration;
        use crate::socket_link::{LaunchSockets, LinksOrdinarySocket, ObservesSocketLinks};
        use crate::store::logical_delivery::{MintsRequestIds, RequestClosure};
        use crate::store::metaflow::{SeedsMetaflow, SleepsMetaflows};
        use crate::store::registration::RecordsRegistration;
        use crate::store::unregistration::ParksUnregisteredSeats;
        use crate::store::{ReadsFlowRows, RecordsLogicalDeliveries};
        use crate::waking::{HoldsWakingMetaflows, SleepsAndWakesSeats};
        use meta_signal_flow::{Input as Meta, Output as Answer, Refused_Data};
        use signal_flow::{
            Current_Data, DeliveryState, FlowId, Message, Origin, PrivateSendResponse, Request,
            SentBy,
        };

        let mut fixture = NexusFixture::new();
        let address = assignment_address("parkedOwner");
        let sender = assignment_address("originalSender");
        let unrelated = assignment_address("unrelatedOwner");
        declared_assignment_fixture(&fixture, std::slice::from_ref(&address));
        let node = fixture.node();
        let id = node.flow_id.clone();
        let target_process = MarkedProcess::spawn("sleep", &["60"], "w1:p3");
        let other_process = MarkedProcess::spawn("sleep", &["60"], "w1:p4");
        let mut binding = existing_binding(&id.0, "w1:p3");
        binding.native_session_id = signal_flow::NativeSessionId(node.session_id.0.clone());
        binding.process_identity =
            meta_signal_flow::ProcessIdentity::of(target_process.0.id()).unwrap();
        let process = binding.process_identity.clone();
        let other = meta_signal_flow::ProcessIdentity::of(other_process.0.id()).unwrap();

        let links = tempfile::tempdir_in(fixture.directory.path()).unwrap();
        let target = fixture.directory.path().join("b.sock");
        let before_target = fixture.directory.path().join("prior.sock");
        let _listeners = [
            UnixListener::bind(&target).unwrap(),
            UnixListener::bind(&before_target).unwrap(),
        ];
        let link_settings = LaunchSockets {
            directory: Some(links.path().to_owned()),
            mcp: None,
            fixed_mcp: None,
        };
        let link = link_settings.publish_link(&id, &before_target).unwrap();
        let observe = || ObservedRegistration {
            binding: binding.clone(),
            node: node.clone(),
            link: link_settings.existing_link(&id).unwrap(),
        };
        fixture
            .nexus
            .store
            .record_and_retarget(&address, observe(), &target)
            .unwrap();

        let sender_id = FlowId("5e1de2".into());
        let other_id = FlowId("f0e000".into());
        for (address, id) in [(&sender, &sender_id), (&unrelated, &other_id)] {
            fixture.nexus.store.seed_metaflow(flow_ethos::Metaflow {
                address: address.clone(),
                state: flow_ethos::State::Awake(id.clone()),
                past: flow_ethos::Past(vec![]),
                queue: flow_ethos::Queue(vec![]),
            });
        }
        let origin = |flow_id: FlowId| {
            Origin::Flow(signal_flow::FlowOrigin {
                flow_id,
                session_id: signal_flow::SessionId("fixture-sender".into()),
            })
        };
        let caller = origin(sender_id);
        let stranger = origin(other_id);
        let accept = |work: &str| {
            let PrivateSendResponse::SendAccepted(receipt) = fixture
                .nexus
                .store
                .accept_logical_delivery(
                    &address,
                    SentBy::Sender(sender.clone()),
                    flow_ethos::Delivery::Queue,
                    Message::Soft(Request::Question(work.into())),
                    None,
                )
                .unwrap()
            else {
                panic!("fixture request was not admitted")
            };
            receipt
        };
        let delivered = accept("delivered open to close");
        let still_open = accept("delivered open to retain");
        for receipt in [&delivered, &still_open] {
            let first = fixture
                .nexus
                .store
                .metaflow(&address)
                .unwrap()
                .unwrap()
                .queue
                .0[0]
                .clone();
            fixture
                .nexus
                .store
                .transition_logical_delivery(&receipt.delivery_id, DeliveryState::Read)
                .unwrap();
            assert!(
                fixture
                    .nexus
                    .store
                    .remove_oldest_queued(&address, &first)
                    .unwrap()
            );
        }
        let cancelled = accept("old queue entry to cancel");
        let carried = accept("old queue entry to carry");
        let closed = accept("already closed work");
        assert_eq!(
            fixture
                .nexus
                .close_request_from(&closed.request_id, None, &caller),
            Output::RequestClosed(closed.request_id.clone())
        );
        let snapshot = fixture
            .nexus
            .store
            .metaflow(&address)
            .unwrap()
            .unwrap()
            .queue;
        let unrelated_snapshot = fixture.nexus.store.metaflow(&unrelated).unwrap();
        let stale = FlowId("51a1e5".into());
        assert_eq!(
            fixture
                .nexus
                .dispatch_meta_serially(Meta::Forget(stale.clone()), None),
            Answer::Refused(Refused_Data::UnknownFlow(stale))
        );
        assert_eq!(
            fixture
                .nexus
                .store
                .metaflow(&address)
                .unwrap()
                .unwrap()
                .queue,
            snapshot
        );

        // This lease admits a workflow that can still issue new steps.
        let effect = fixture.nexus.waking.hold(&address).unwrap();
        assert_eq!(
            fixture
                .nexus
                .dispatch_meta_serially(Meta::Forget(id.clone()), None),
            Answer::Refused(Refused_Data::Harnessed(id.clone()))
        );
        drop(effect);
        assert_eq!(
            fixture
                .nexus
                .dispatch_meta_serially(Meta::Forget(id.clone()), None),
            Answer::Forgotten(id.clone())
        );
        assert_eq!(fs::read_link(&link).unwrap(), target);
        assert!(process.is_live_process() && other.is_live_process());
        assert!(fixture.typed().is_none());
        assert_eq!(
            fixture
                .nexus
                .store
                .metaflow(&address)
                .unwrap()
                .unwrap()
                .queue,
            snapshot
        );
        assert_eq!(
            fixture.nexus.store.metaflow(&unrelated).unwrap(),
            unrelated_snapshot
        );
        assert!(fixture.nexus.store.flow_node(&id.0).unwrap().is_none());
        use crate::generated::overriding::RemembersOverrides;
        assert!(
            fixture
                .nexus
                .store
                .transitions()
                .unwrap()
                .iter()
                .any(|flow| {
                    flow.flow_id == id
                        && flow.transition_vector.last().is_some_and(|transition| {
                            transition.cause == crate::generated::memory::Cause::Overridden
                                && transition.state == meta_signal_flow::State::Asleep
                        })
                })
        );
        assert_eq!(
            fixture
                .nexus
                .dispatch_meta_serially(Meta::Forget(id.clone()), None),
            Answer::Refused(Refused_Data::UnknownFlow(id.clone()))
        );

        fixture.restarted();
        fixture.nexus.recover_wakes();
        assert_eq!(
            fixture.nexus.dispatch(Input::Current(address.clone())),
            Output::Current(Current_Data::Asleep)
        );
        assert!(
            fixture
                .nexus
                .store
                .parked_owner(&address)
                .unwrap()
                .is_some()
        );
        assert_eq!(
            fixture
                .nexus
                .store
                .metaflow(&address)
                .unwrap()
                .unwrap()
                .queue,
            snapshot
        );
        assert!(matches!(
            fixture.nexus.dispatch(send_input(
                &address, signal_flow::SendableMessage::Soft(signal_flow::SendableRequest::Notice("not admitted".into()))
            )),
            Output::Down(refused) if refused == address
        ));
        assert_eq!(
            fixture.nexus.cancel(&cancelled.request_id, &stranger),
            Output::CancelRejected(signal_flow::RequestRejection::UnknownRequest)
        );
        assert_eq!(
            fixture
                .nexus
                .close_request_from(&delivered.request_id, None, &stranger),
            Output::CloseRequestRejected(signal_flow::RequestRejection::UnknownRequest)
        );
        assert_eq!(
            fixture.nexus.cancel(&cancelled.request_id, &caller),
            Output::Cancelled(cancelled.request_id.clone())
        );
        assert_eq!(
            fixture
                .nexus
                .close_request_from(&delivered.request_id, None, &caller),
            Output::RequestClosed(delivered.request_id.clone())
        );

        assert_eq!(
            fixture
                .nexus
                .store
                .record_and_retarget(&address, observe(), &target)
                .unwrap(),
            id
        );
        assert!(
            fixture
                .nexus
                .store
                .parked_owner(&address)
                .unwrap()
                .is_none()
        );
        let now = fixture.nexus.store.metaflow(&address).unwrap().unwrap();
        assert_eq!(now.state, flow_ethos::State::Awake(id));
        assert_eq!(now.queue.0.len(), 1);
        assert_eq!(now.queue.0[0].request_id, carried.request_id);
        assert_eq!(
            fixture
                .nexus
                .store
                .request_binding(&still_open.request_id)
                .unwrap()
                .unwrap()
                .request_closure,
            RequestClosure::Open
        );
        assert_eq!(
            fixture
                .nexus
                .store
                .logical_delivery_snapshot(&still_open.delivery_id)
                .unwrap()
                .unwrap()
                .delivery_state,
            DeliveryState::Read
        );
        for (request, state) in [
            (cancelled, DeliveryState::Withdrawn),
            (delivered, DeliveryState::Read),
            (closed, DeliveryState::Withdrawn),
        ] {
            let terminal = fixture
                .nexus
                .store
                .logical_delivery_snapshot(&request.delivery_id)
                .unwrap()
                .unwrap();
            assert_eq!(terminal.request_id, request.request_id);
            assert_eq!(terminal.delivery_state, state);
            assert!(
                fixture
                    .nexus
                    .store
                    .request_binding(&request.request_id)
                    .unwrap()
                    .is_none_or(|binding| binding.request_closure != RequestClosure::Open)
            );
        }
        assert_eq!(fs::read_link(&link).unwrap(), target);
        assert!(process.is_live_process() && other.is_live_process());
        assert!(fixture.typed().is_none());
    }

    #[test]
    fn ordinary_send_outcomes_are_observable_except_down() {
        use crate::store::send_outcome::RecordsSendOutcomes;
        use meta_signal_flow::OrdinarySendOutcome;
        let fixture = NexusFixture::new();
        fixture.set_agents(vec![fixture.current_agent()]);
        fixture.register_with(FlowLifecycle::Active);
        let address = signal_flow::Address {
            aspect: Aspect::Psyche,
            topic: flow_ethos::Topic("core".into()),
            model: signal_flow::Model::Opus,
        };
        let send = send_input(
            &address,
            signal_flow::SendableMessage::Soft(signal_flow::SendableRequest::Notice(
                "ledger witness".into(),
            )),
        );
        // Before Start/binding, Down allocates and journals no outcome.
        assert_eq!(
            fixture.nexus.dispatch(send.clone()),
            Output::Down(address.clone())
        );
        assert!(fixture.nexus.store.read_send_outcomes().unwrap().is_empty());
        // Once the target is live, a Send no process stands behind is
        // admitted as Unbound and is observable.
        {
            use crate::store::metaflow::SeedsMetaflow;
            fixture.nexus.store.seed_metaflow(flow_ethos::Metaflow {
                address: address.clone(),
                state: flow_ethos::State::Awake(fixture.node().flow_id),
                past: flow_ethos::Past(vec![]),
                queue: flow_ethos::Queue(vec![]),
            });
        }
        let response = fixture.nexus.dispatch(send);
        assert!(matches!(response, Output::SendAccepted(_)), "{response:?}");
        for response in [
            signal_flow::PrivateSendResponse::SendAccepted(signal_flow::SendAcceptance {
                delivery_id: flow_ethos::DeliveryId(1),
                request_id: flow_ethos::RequestId("req1".into()),
                delivery_state: signal_flow::DeliveryState::Queued,
            }),
            signal_flow::PrivateSendResponse::SendAccepted(signal_flow::SendAcceptance {
                delivery_id: flow_ethos::DeliveryId(2),
                request_id: flow_ethos::RequestId("req2".into()),
                delivery_state: signal_flow::DeliveryState::Attempting,
            }),
        ] {
            fixture
                .nexus
                .store
                .record_send_outcome(
                    None,
                    signal_flow::SentBy::Unknown,
                    None,
                    "digest".into(),
                    response,
                )
                .unwrap();
        }
        let records = fixture.nexus.store.read_send_outcomes().unwrap();
        assert_eq!(records.len(), 3);
        assert_eq!(
            records
                .iter()
                .filter(|record| matches!(
                    record.ordinary_send_outcome,
                    OrdinarySendOutcome::Refused(_)
                ))
                .count(),
            0
        );
        assert_eq!(
            records
                .iter()
                .filter(|record| matches!(
                    record.ordinary_send_outcome,
                    OrdinarySendOutcome::Accepted(_)
                ))
                .count(),
            3
        );
        assert_eq!(
            records
                .iter()
                .filter(|record| matches!(
                    &record.ordinary_send_outcome,
                    OrdinarySendOutcome::Accepted(acceptance)
                        if matches!(acceptance.delivery_state, signal_flow::DeliveryState::Queued)
                ))
                .count(),
            2
        );
        assert_eq!(
            fixture
                .nexus
                .dispatch_meta(meta_signal_flow::Input::ReadSendOutcomes),
            meta_signal_flow::Output::SendOutcomesRead(
                records
                    .iter()
                    .map(crate::message_projection::ProjectsSendOutcomeRecord::visible_send_outcome_record)
                    .collect()
            )
        );
    }

    fn inspected(response: Output, launch_request_id: &str) -> signal_flow::LaunchInspection {
        let Output::LaunchInspected(inspection) = response else {
            panic!("expected a launch inspection, got {response:?}")
        };
        assert_eq!(
            inspection.launch_attempt.launch_profile.launch_request_id.0,
            launch_request_id
        );
        inspection
    }

    fn assert_inspection_outcome(
        response: Output,
        launch_request_id: &str,
        expected_outcome: LaunchStatusOutcome,
        expected_flow_id: Option<&str>,
    ) {
        let inspection = inspected(response, launch_request_id);
        assert_eq!(
            inspection.launch_status_outcome_option,
            Some(expected_outcome)
        );
        assert_eq!(
            inspection
                .flow_node_option
                .as_ref()
                .map(|node| node.flow_id.0.as_str()),
            expected_flow_id
        );
    }

    /// How the fixture Herdr answers `agent prompt`, shaped as Herdr 0.8.2
    /// answers: a success reply on stdout, an error reply on stderr.
    #[derive(Clone, Copy)]
    enum PromptFixture<'a> {
        /// The text is typed and the reply is `agent_prompted` for this pane.
        Prompted(&'a str),
        /// Blocks in the writer until the test releases it.
        Stalled(&'a str, &'a Path),
        /// As Prompted, but a Claude seat's transcript records nothing yet:
        /// its receipt comes later, from its hook or its transcript.
        PromptedUnrecorded(&'a str),
        /// This error code is answered before any text is typed.
        RefusedBeforeInput(&'a str),
        /// The text is typed, then this error code is answered.
        FailedAfterInput(&'a str),
    }

    impl PromptFixture<'_> {
        fn shell(
            &self,
            typed: &std::path::Path,
            agents: &[serde_json::Value],
            claude_receipt: Option<(&std::path::Path, &str)>,
        ) -> String {
            let mut typing = format!("printf '%s' \"$6\" >> '{}'", typed.display());
            if let Some((transcript, session)) = claude_receipt
                && !matches!(self, Self::PromptedUnrecorded(_))
            {
                typing.push_str(&format!(
                    "; escaped=$(printf '%s' \"$6\" | sed ':a;N;$!ba;s/\\\\/\\\\\\\\/g;s/\"/\\\\\"/g;s/\\n/\\\\n/g'); printf '{{\"type\":\"user\",\"sessionId\":\"{session}\",\"uuid\":\"fixture-receipt\",\"message\":{{\"content\":\"%s\"}}}}\\n' \"$escaped\" >> '{}'",
                    transcript.display()
                ));
            }
            let error = |code: &str| {
                format!(
                    "printf '%s\\n' '{{\"id\":\"cli:agent:prompt\",\"error\":{{\"code\":\"{code}\",\"message\":\"fixture\"}}}}' >&2; exit 1"
                )
            };
            match self {
                Self::Stalled(pane, release) => format!(
                    "touch '{}'; while [ ! -f '{}' ]; do sleep 0.01; done; {}",
                    release.with_extension("entered").display(),
                    release.display(),
                    PromptFixture::Prompted(pane).shell(typed, agents, claude_receipt),
                ),
                Self::Prompted(pane) | Self::PromptedUnrecorded(pane) => {
                    // Herdr answers with the prompted pane's own AgentInfo,
                    // which the roster already holds; a pane the roster does
                    // not know is answered with its id alone, as a reply
                    // naming another pane is.
                    let agent = agents
                        .iter()
                        .find(|agent| {
                            agent.get("pane_id").and_then(serde_json::Value::as_str) == Some(pane)
                        })
                        .cloned()
                        .unwrap_or_else(|| serde_json::json!({ "pane_id": pane }));
                    let reply = serde_json::json!({
                        "id":"cli:agent:prompt",
                        "result":{ "type":"agent_prompted", "agent":agent }
                    });
                    format!("{typing}; submitted \"$5\" \"$6\"; printf '%s\\n' '{reply}'")
                }
                Self::RefusedBeforeInput(code) => error(code),
                // The text was typed and the fixture's composer shows it
                // gone: the harness took it, whatever Herdr answered.
                Self::FailedAfterInput(code) => {
                    format!("{typing}; submitted \"$5\" \"$6\"; {}", error(code))
                }
            }
        }
    }

    trait ControlsHerdrSnapshot {
        fn set_agents(&self, agents: Vec<serde_json::Value>);
        fn accept_pane_operations(
            &self,
            agents: Vec<serde_json::Value>,
            prompt: PromptFixture,
        ) -> PathBuf;
        /// The bytes the fixture Herdr typed into the pane, in order.
        fn typed(&self) -> Option<String>;
    }

    /// The answer to a launch whose pane Herdr did not open.
    fn pane_unopened() -> StartRejection {
        StartRejection::NativeLaunchRefused(signal_flow::NativeLaunchRefusal {
            native_launch_stage: signal_flow::NativeLaunchStage::Open,
            native_launch_failure: signal_flow::NativeLaunchFailure::AdapterRefused,
        })
    }

    /// The answer to a launch whose claimed flow was not ready for its title.
    fn title_not_ready() -> StartRejection {
        StartRejection::NativeLaunchRefused(signal_flow::NativeLaunchRefusal {
            native_launch_stage: signal_flow::NativeLaunchStage::Naming,
            native_launch_failure: signal_flow::NativeLaunchFailure::NotReady,
        })
    }

    fn current_process_identity() -> meta_signal_flow::ProcessIdentity {
        let process_id = i64::from(std::process::id());
        let metadata = fs::metadata(format!("/proc/{process_id}")).expect("current process");
        let stat = fs::read_to_string(format!("/proc/{process_id}/stat")).expect("process stat");
        let (_, fields) = stat.rsplit_once(") ").expect("process comm boundary");
        meta_signal_flow::ProcessIdentity {
            process_id: meta_signal_flow::ProcessId(process_id),
            process_user_id: meta_signal_flow::ProcessUserId(i64::from(metadata.uid())),
            process_start_token: meta_signal_flow::ProcessStartToken(
                fields
                    .split_whitespace()
                    .nth(19)
                    .expect("process start token")
                    .into(),
            ),
        }
    }

    fn existing_binding(flow_id: &str, pane: &str) -> meta_signal_flow::FlowBinding {
        meta_signal_flow::FlowBinding {
            flow_id: flow_ethos::FlowId(flow_id.into()),
            aspect: Aspect::Mind,
            model_name: flow_ethos::ModelName("gpt-sol".into()),
            harness_kind: HarnessKind::Codex,
            native_session_id: signal_flow::NativeSessionId(
                "01a0b22ce24f7452994064490878680f".into(),
            ),
            herdr_workspace_id: signal_flow::HerdrWorkspaceId("workspace".into()),
            herdr_pane_id: signal_flow::HerdrPaneId(pane.into()),
            herdr_tab_id: meta_signal_flow::HerdrTabId("tab".into()),
            herdr_terminal_id: signal_flow::HerdrTerminalId(format!("terminal-{pane}")),
            herdr_agent_name: signal_flow::HerdrAgentName(format!("agent-{pane}")),
            process_identity: current_process_identity(),
            working_directory: meta_signal_flow::WorkingDirectory(
                fs::read_link("/proc/self/cwd")
                    .expect("current cwd")
                    .to_string_lossy()
                    .into_owned(),
            ),
        }
    }

    fn configure_existing_binding_model(fixture: &NexusFixture) {
        use crate::store::ManagesMetaflowState;
        fixture
            .nexus
            .store
            .configure_change(meta_signal_flow::ConfigurationChange::Models(vec![
                meta_signal_flow::ConfigureModel {
                    model: Model::Sol,
                    native: meta_signal_flow::Native("gpt-sol".into()),
                },
            ]))
            .expect("existing binding model declared");
    }

    fn write_native_identity_claim(
        fixture: &NexusFixture,
        binding: &meta_signal_flow::FlowBinding,
    ) {
        use crate::herdr::launch::{ClaimsNativeIdentity, NamesHerdrHarness};
        let harness = binding.harness_kind.expected_harness();
        let identity = <crate::herdr::HerdrCli as ClaimsNativeIdentity>::canonical_native_identity(
            &binding.native_session_id.0,
        );
        let version = if binding.harness_kind == HarnessKind::Claude {
            "uuid-version=uuid-v4\n"
        } else {
            ""
        };
        fs::write(
            fixture
                .directory
                .path()
                .join("flows")
                .join(format!(".{}.flow-id", binding.flow_id.0)),
            format!(
                "version=1\nharness={}\nidentity={}\nalias={}\n{}",
                harness, identity, binding.flow_id.0, version
            ),
        )
        .expect("native identity claim written");
    }

    /// Herdr and the Codex rollouts as they show `bindings` live, for the
    /// one MetaBindExisting `run` performs: the pane in the snapshot with
    /// its harness, this test process in its foreground, and a Codex session
    /// named by a rollout's session_meta. The fixture's own Herdr returns
    /// after it.
    fn with_bound_world<T>(
        fixture: &NexusFixture,
        bindings: &[&meta_signal_flow::FlowBinding],
        run: impl FnOnce() -> T,
    ) -> T {
        use crate::herdr::launch::NamesHerdrHarness;
        configure_existing_binding_model(fixture);
        let agents = bindings
            .iter()
            .map(|binding| {
                let harness = binding.harness_kind.expected_harness();
                write_native_identity_claim(fixture, binding);
                let mut agent = serde_json::json!({
                    "agent": harness,
                    "agent_status": "idle",
                    "interactive_ready": true,
                    "name": binding.herdr_agent_name.0,
                    "pane_id": binding.herdr_pane_id.0,
                    "terminal_id": binding.herdr_terminal_id.0,
                    "workspace_id": binding.herdr_workspace_id.0,
                });
                // A Claude pane reports its session; a Codex one reports
                // none, and its rollout below proves it.
                if binding.harness_kind == HarnessKind::Claude {
                    agent["agent_session"] = serde_json::json!({
                        "source": format!("herdr:{harness}"),
                        "agent": harness,
                        "kind": "id",
                        "value": binding.native_session_id.0,
                    });
                }
                agent
            })
            .collect::<Vec<_>>();
        let rollouts = fixture.directory.path().join("native-transcripts/codex");
        fs::create_dir_all(&rollouts).expect("rollout root");
        for binding in bindings
            .iter()
            .filter(|binding| binding.harness_kind == HarnessKind::Codex)
        {
            fs::write(
                rollouts.join(format!("rollout-{}.jsonl", binding.native_session_id.0)),
                format!(
                    "{}\n",
                    serde_json::json!({"type":"session_meta","payload":{"id":binding.native_session_id.0}})
                ),
            )
            .expect("rollout written");
        }
        let previous = fs::read_to_string(&fixture.snapshot_program).ok();
        herdr_world(fixture, agents, std::process::id());
        let result = run();
        // Restored as every fixture script is installed, never written from
        // this process (fixture_executable).
        match previous {
            Some(body) => FixtureExecutable {
                path: fixture.snapshot_program.clone(),
            }
            .install(&body),
            None => {
                let _ = fs::remove_file(&fixture.snapshot_program);
            }
        }
        result
    }

    /// A Herdr whose session snapshot shows `agents` and whose every pane
    /// runs `pid` in its foreground.
    fn herdr_world(fixture: &NexusFixture, agents: Vec<serde_json::Value>, pid: u32) {
        let snapshot = serde_json::json!({
            "id":"cli:api:snapshot",
            "result":{"snapshot":{"agents":agents,"protocol":22,"version":"0.9.5"},
            "type":"session_snapshot"}
        });
        FixtureExecutable {
            path: fixture.snapshot_program.clone(),
        }
        .install(&format!(
            "#!/bin/sh\n{}\ncase \"$3 $4\" in\n  \"api snapshot\") printf '%s\\n' '{}' ;;\n  \"pane process-info\") printf '{{\"result\":{{\"process_info\":{{\"pane_id\":\"%s\",\"foreground_processes\":[{{\"pid\":{}}}]}}}}}}\\n' \"$6\" ;;\n  *) exit 64 ;;\nesac\n",
            fixture.session_listing(),
            snapshot,
            pid,
        ));
    }

    /// One binding's MetaBindExisting result against the fixture's Herdr.
    fn bound_once(
        fixture: &NexusFixture,
        binding: meta_signal_flow::FlowBinding,
    ) -> meta_signal_flow::FlowBindingResult {
        configure_existing_binding_model(fixture);
        write_native_identity_claim(fixture, &binding);
        let socket_path = fixture.directory.path().join("herdr-verify.sock");
        let _ = fs::remove_file(&socket_path);
        let _listener = UnixListener::bind(&socket_path).expect("live Herdr fixture socket");
        let address = signal_flow::Address {
            aspect: binding.aspect.clone(),
            topic: flow_ethos::Topic("core".into()),
            model: signal_flow::Model::Sol,
        };
        let meta_signal_flow::Output::BoundExisting(bound) = fixture.nexus.dispatch_meta_from(
            meta_signal_flow::Input::MetaBindExisting(meta_signal_flow::MetaBindExisting {
                flow_container: flow_container(&socket_path),
                address,
                flow_binding: binding,
            }),
            Some(adoption_resolver()),
        ) else {
            panic!("a live container answers per binding")
        };
        bound.flow_binding_result
    }

    fn refused_for(
        result: &meta_signal_flow::FlowBindingResult,
    ) -> Option<meta_signal_flow::FlowBindingRefusalReason> {
        match result {
            meta_signal_flow::FlowBindingResult::Refused(refused) => {
                Some(refused.flow_binding_refusal_reason.clone())
            }
            meta_signal_flow::FlowBindingResult::Bound(_) => None,
        }
    }

    /// MetaBindExisting takes no pane or session as given: the pane must be
    /// in the container's Herdr session with the binding's harness, run the
    /// binding's process, and run its session, as Herdr reports it for
    /// Claude and as a rollout's session_meta proves it for a Codex pane
    /// that reports none. Each failure is refused with its reason and
    /// nothing is stored.
    #[test]
    fn meta_bind_existing_verifies_the_pane_process_and_session_with_herdr() {
        use meta_signal_flow::FlowBindingRefusalReason as Reason;
        let fixture = NexusFixture::new();
        let shown = |binding: &meta_signal_flow::FlowBinding| {
            serde_json::json!({
                "agent": if binding.harness_kind == HarnessKind::Claude { "claude" } else { "codex" },
                "agent_status": "idle",
                "pane_id": binding.herdr_pane_id.0,
                "terminal_id": binding.herdr_terminal_id.0,
                "workspace_id": binding.herdr_workspace_id.0,
            })
        };
        let me = std::process::id();

        // Herdr unreadable.
        FixtureExecutable {
            path: fixture.snapshot_program.clone(),
        }
        .install("#!/bin/sh\nexit 64\n");
        let codex = existing_binding("b001", "pane-1");
        assert_eq!(
            refused_for(&bound_once(&fixture, codex)),
            Some(Reason::HerdrUnreadable)
        );

        // The pane is not in the session, or another harness runs in it.
        let absent = existing_binding("b002", "pane-2");
        let mut elsewhere = shown(&absent);
        elsewhere["pane_id"] = serde_json::Value::String("pane-9".into());
        herdr_world(&fixture, vec![elsewhere], me);
        assert_eq!(
            refused_for(&bound_once(&fixture, absent.clone())),
            Some(Reason::PaneAbsent)
        );
        let mut claude_there = shown(&absent);
        claude_there["agent"] = serde_json::Value::String("claude".into());
        herdr_world(&fixture, vec![claude_there], me);
        assert_eq!(
            refused_for(&bound_once(&fixture, absent)),
            Some(Reason::PaneAbsent)
        );

        // The pane runs another process.
        let other_process = existing_binding("b003", "pane-3");
        herdr_world(&fixture, vec![shown(&other_process)], 1);
        assert_eq!(
            refused_for(&bound_once(&fixture, other_process)),
            Some(Reason::ProcessMismatch)
        );

        // Herdr reports another session.
        let mismatched = existing_binding("b004", "pane-4");
        let mut reporting = shown(&mismatched);
        reporting["agent_session"] = serde_json::json!({
            "source":"herdr:codex","agent":"codex","kind":"id","value":"native-someone-else"
        });
        herdr_world(&fixture, vec![reporting], me);
        assert_eq!(
            refused_for(&bound_once(&fixture, mismatched)),
            Some(Reason::SessionMismatch)
        );

        // A Codex pane reporting no session, and no rollout names it.
        let unproven = existing_binding("b005", "pane-5");
        herdr_world(&fixture, vec![shown(&unproven)], me);
        assert_eq!(
            refused_for(&bound_once(&fixture, unproven.clone())),
            Some(Reason::SessionUnproven)
        );
        // A rollout under that name whose session_meta names another thread
        // proves nothing either.
        let rollouts = fixture.directory.path().join("native-transcripts/codex");
        fs::create_dir_all(&rollouts).unwrap();
        fs::write(
            rollouts.join(format!("rollout-{}.jsonl", unproven.native_session_id.0)),
            "{\"type\":\"session_meta\",\"payload\":{\"id\":\"another-thread\"}}\n",
        )
        .unwrap();
        assert_eq!(
            refused_for(&bound_once(&fixture, unproven.clone())),
            Some(Reason::SessionUnproven)
        );
        // The rollout naming it proves it.
        fs::write(
            rollouts.join(format!("rollout-{}.jsonl", unproven.native_session_id.0)),
            format!(
                "{{\"type\":\"session_meta\",\"payload\":{{\"id\":\"{}\"}}}}\n",
                unproven.native_session_id.0
            ),
        )
        .unwrap();
        assert_eq!(refused_for(&bound_once(&fixture, unproven)), None);

        // A Claude pane with no session file for the process must report
        // its session, and that session.
        // The successful b005 adoption owns its cell; use a separate fixture
        // to verify Claude session evidence without colliding with that owner.
        let claude_fixture = NexusFixture::new();
        let mut claude = existing_binding("b006", "pane-6");
        claude.harness_kind = HarnessKind::Claude;
        claude.native_session_id =
            signal_flow::NativeSessionId("01a0b22ce24f4452994064490878680f".into());
        herdr_world(&claude_fixture, vec![shown(&claude)], me);
        assert_eq!(
            refused_for(&bound_once(&claude_fixture, claude.clone())),
            Some(Reason::SessionUnreported)
        );
        let mut reporting = shown(&claude);
        reporting["agent_session"] = serde_json::json!({
            "source":"herdr:claude","agent":"claude","kind":"id","value":claude.native_session_id.0
        });
        herdr_world(&claude_fixture, vec![reporting], me);
        assert_eq!(refused_for(&bound_once(&claude_fixture, claude)), None);

        // Nothing refused was stored.
        for refused in ["b001", "b002", "b003", "b004"] {
            assert!(matches!(
                fixture.nexus.dispatch(Input::ResolveRecipient(
                    signal_flow::RecipientResolutionRequest(flow_ethos::FlowId(refused.into()))
                )),
                Output::RecipientResolutionRejected(
                    signal_flow::RecipientResolutionRejection::UnknownFlow
                )
            ));
        }
    }

    fn flow_container(socket: &Path) -> meta_signal_flow::FlowContainer {
        meta_signal_flow::FlowContainer {
            herdr_session_name: signal_flow::HerdrSessionName("messaging-build".into()),
            herdr_server_socket_path: meta_signal_flow::HerdrServerSocketPath(
                socket.to_string_lossy().into_owned(),
            ),
            process_identity: current_process_identity(),
            meta_flow_owner_id: meta_signal_flow::MetaFlowOwnerId(flow_ethos::FlowId(
                "field-owner".into(),
            )),
        }
    }

    fn adoption_resolver() -> meta_signal_flow::ResolverIdentity {
        meta_signal_flow::ResolverIdentity {
            process_identity: current_process_identity(),
            flow_id_option: Some(flow_ethos::FlowId("field-owner".into())),
        }
    }

    /// Stands for each seat's own word of a submission: every file the
    /// fixture Herdr's `submitted` renames into `directory` names a pane
    /// and the text its harness took, and is reported as that pane's live
    /// flow's harness would report it (Claude Code's UserPromptSubmit
    /// digest, a Codex turn started), until the directory is gone. The
    /// store is held only while a file is read, so the fixture's store is
    /// never held open past the fixture.
    fn report_fixture_submissions(
        directory: PathBuf,
        store: std::sync::Weak<FlowStore>,
        submissions: std::sync::Arc<crate::submission::SeatSubmissions>,
    ) {
        std::thread::spawn(move || {
            use crate::event_wait::AwaitsDirectory;
            use crate::store::{NamesLiveFlow, ReadsFlowRows};
            use crate::submission::{SeatSubmission, WitnessesSubmissions};
            use flow_native::DigestsPrompt;
            let watched = directory.clone();
            watched.holds_by(None, &mut || {
                let Ok(entries) = fs::read_dir(&directory) else {
                    return true;
                };
                for path in entries.flatten().map(|entry| entry.path()) {
                    let named = path
                        .file_name()
                        .and_then(|name| name.to_str())
                        .is_some_and(|name| name.starts_with("sub-"));
                    let Some(body) = named.then(|| fs::read_to_string(&path).ok()).flatten() else {
                        continue;
                    };
                    let _ = fs::remove_file(&path);
                    let (pane, text) = body.split_once('\n').unwrap_or((body.as_str(), ""));
                    let Some(nodes) = store.upgrade().and_then(|store| store.flow_nodes().ok())
                    else {
                        continue;
                    };
                    for node in nodes {
                        let in_pane = matches!(
                            &node.herdr_route_selection,
                            HerdrRouteSelection::Available(route) if route.herdr_pane_id.0 == pane
                        );
                        if !in_pane || !node.flow_lifecycle.is_live() {
                            continue;
                        }
                        let submission = match node.harness_kind {
                            HarnessKind::Claude => SeatSubmission::Prompt(text.prompt_sha256()),
                            HarnessKind::Codex => SeatSubmission::TurnStarted,
                        };
                        submissions.witness(&node.session_id.0, submission);
                    }
                }
                false
            });
        });
    }

    impl NexusFixture {
        fn new() -> Self {
            Self::with_store(|_| {})
        }

        /// A fixture whose store at `flow.sema` is first prepared by `seed`.
        fn with_store(seed: impl FnOnce(&Path)) -> Self {
            use crate::store::SetsNativeOwnerEnvironmentForTests;
            let directory = tempfile::tempdir().expect("temporary nexus fixture");
            seed(&directory.path().join("flow.sema"));
            let flows_root = directory.path().join("flows");
            fs::create_dir(&flows_root).expect("fixture flows root");
            fs::write(
                flows_root.join(".908786.flow-id"),
                "version=1\nharness=codex\nidentity=01a0b22ce24f7452994064490878680f\nalias=908786\n",
            )
            .expect("fixture flow claim");
            let snapshot_program = directory.path().join("herdr-fixture");
            let codex_endpoints = CodexEndpoints {
                records: vec![
                    (
                        meta_signal_flow::CodexEndpointKey::Legacy(flow_ethos::CodexServer::First),
                        CodexEndpoint {
                            client_path: PathBuf::from("/fixture/codex"),
                            home: directory.path().join("codex-home"),
                            socket: "unused".into(),
                            transcript_root: directory.path().join("native-transcripts/codex"),
                            model_names: BTreeSet::from([
                                "unused".into(),
                                "fixture-model".into(),
                                "gpt-sol".into(),
                            ]),
                        },
                    ),
                    (
                        meta_signal_flow::CodexEndpointKey::Legacy(flow_ethos::CodexServer::Second),
                        CodexEndpoint {
                            client_path: PathBuf::from("/fixture/codex-next"),
                            home: directory.path().join("codex-next-home"),
                            socket: "unused-next".into(),
                            transcript_root: directory.path().join("native-transcripts/codex-next"),
                            model_names: BTreeSet::from(["gpt-6-sol".into(), "gpt-6-luna".into()]),
                        },
                    ),
                ],
                timeout: Duration::from_secs(1),
                workspace_root: directory.path().to_path_buf(),
                nonces: std::sync::Arc::new(crate::codex::SampleNonce),
            };
            let mut store =
                FlowStore::open(&directory.path().join("flow.sema")).expect("fixture store");
            let mut runtime = store
                .runtime_configuration()
                .expect("fixture runtime configuration");
            runtime.source_root =
                flow_ethos::SourceRoot(directory.path().to_string_lossy().into_owned());
            store
                .configure_runtime(runtime)
                .expect("fixture source root configuration");
            store.set_native_owner_environment_for_tests(crate::store::NativeOwnerEnvironment {
                host_id: "isolated-test-host".into(),
                boot_id: "isolated-test-boot".into(),
            });
            let store = Arc::new(store);
            let nexus = RunningNexus {
                native_prompt_receipt_wait: std::time::Duration::from_secs(1),
                fixed_mcp_pair: None,
                exact_recovery_grant: None,
                store: store.clone(),
                codex_endpoints: Live::holding(codex_endpoints.clone()),
                herdr: HerdrCli::at(snapshot_program.clone(), flows_root)
                    .with_codex_endpoints(codex_endpoints),
                composer: Live::holding(LaunchComposer::with_context(
                    crate::context::ContextComposer(std::sync::Arc::new(FixtureComposer::from(
                        &[
                            ("spirit:core:0", "Spirit body."),
                            ("intent:flow:0", "Intent body."),
                            ("knowledge:main-flow:0", "Main flow body."),
                            ("knowledge:flow:0", "Knowledge body."),
                        ][..],
                    ))),
                    Arc::new(crate::composition::FixtureSuccessorRecovery::default()),
                )),
                curriculum_exchange_wait: Arc::new(Live::holding(
                    crate::generated::emission::Milliseconds(
                        crate::store::SEEDED_CURRICULUM_EXCHANGE_WAIT,
                    ),
                )),
                dispatch_gate: std::sync::Mutex::new(()),
                pane_leases: crate::delivery::lease::PaneLeases::default(),
                waking: crate::waking::WakingMetaflows::default(),
                harness_reset: crate::waking::WakingMetaflows::default(),
                refreshing: crate::waking::WakingMetaflows::default(),
                stopped_at_confirmation: crate::waking::StoppedAtConfirmation::default(),
                refresh_refusals: crate::waking::RefreshRefusals::default(),
                pane_watch_rearms: Default::default(),
                entrance_greetings: Default::default(),
                pending_rests: Default::default(),
                pane_watch_hooks: Default::default(),
                stopping: crate::Stopping::default(),
                launch_calls: crate::send_tool::LaunchCalls::default(),
                codex_turns: crate::codex_turns::CodexTurns::default(),
                turn_ends: crate::turn_ends::TurnEndSubscribers::default(),
                compactions: crate::compacting::CompactionWatch::default(),
                seat_submissions: std::sync::Arc::default(),
                configuration_changes: Default::default(),
            };
            let herdr_config = directory.path().join("herdr-config");
            let session_socket = herdr_config.join("sessions/messaging-build/herdr.sock");
            fs::create_dir_all(session_socket.parent().expect("session directory"))
                .expect("fixture Herdr session directory");
            let herdr_server =
                UnixListener::bind(&session_socket).expect("fixture Herdr server socket");
            let submissions = directory.path().join("seat-submissions");
            fs::create_dir(&submissions).expect("fixture seat submissions");
            report_fixture_submissions(
                submissions,
                std::sync::Arc::downgrade(&nexus.store),
                nexus.seat_submissions.clone(),
            );
            let fixture = Self {
                directory,
                nexus,
                snapshot_program,
                _herdr_server: herdr_server,
            };
            // The default session is listed, stopped, as Herdr lists it.
            fixture.list_herdr_sessions(&[
                ("default", herdr_config.join("herdr.sock")),
                ("messaging-build", session_socket),
            ]);
            fixture
        }

        /// The crash and restart of safeguards-0547.md S1: every in-memory
        /// state is lost (the gate, the reap workers and their rearm set,
        /// each Codex thread's turn, any answer not yet written) and only
        /// the store is durable. The store is closed, its logical state read
        /// while no Nexus holds it, and a new Nexus opened over the same
        /// path and the same Herdr fixture. The caller then runs its start:
        /// `recover_wakes`, and the reap supervisor where it runs one.
        fn restarted(&mut self) -> crate::tests::reaping::LogicalState {
            use crate::store::SetsNativeOwnerEnvironmentForTests;
            let path = self.directory.path().join("flow.sema");
            let scratch = self.directory.path().join("restart-scratch");
            let _ = fs::remove_dir_all(&scratch);
            fs::create_dir(&scratch).expect("restart scratch directory");
            let placeholder =
                FlowStore::open(&scratch.join("placeholder.sema")).expect("placeholder store");
            let closed = std::mem::replace(&mut self.nexus.store, placeholder.into());
            assert_eq!(
                std::sync::Arc::strong_count(&closed),
                1,
                "nothing else holds the crashed Nexus's store"
            );
            drop(closed);
            let state = crate::tests::reaping::LogicalState::read(&path);
            let mut store = FlowStore::open(&path).expect("the store reopens after the crash");
            store.set_native_owner_environment_for_tests(crate::store::NativeOwnerEnvironment {
                host_id: "isolated-test-host".into(),
                boot_id: "isolated-test-boot".into(),
            });
            self.nexus.store = store.into();
            self.nexus.dispatch_gate = std::sync::Mutex::new(());
            self.nexus.waking = crate::waking::WakingMetaflows::default();
            self.nexus.stopped_at_confirmation = crate::waking::StoppedAtConfirmation::default();
            self.nexus.refresh_refusals = crate::waking::RefreshRefusals::default();
            // Standing session subscriptions belong to the dead Nexus, not
            // the replacement or its new store's change source.
            self.nexus.herdr.session_streams = Default::default();
            self.nexus.pane_watch_rearms = Default::default();
            self.nexus.pane_watch_hooks = Default::default();
            self.nexus.stopping = crate::Stopping::default();
            self.nexus.codex_turns = crate::codex_turns::CodexTurns::default();
            state
        }

        /// The fixture Herdr's shell function `submitted PANE TEXT`: a
        /// harness's own word that it took TEXT in PANE, as its hook or its
        /// app-server would give it, written whole into `seat-submissions/`
        /// for `report_fixture_submissions` to report.
        fn submission_report(&self) -> String {
            format!(
                "submitted() {{ d='{}'; t=\"$d/.part-$$\"; printf '%s\\n%s' \"$1\" \"$2\" > \"$t\" && mv \"$t\" \"$d/sub-$$-$(date +%s%N)\"; }}",
                self.directory.path().join("seat-submissions").display()
            )
        }

        /// What the fixture Herdr's `session list --json` answers. The last
        /// session listed is the live one: every launch opens there.
        fn list_herdr_sessions(&self, sessions: &[(&str, PathBuf)]) {
            if let Some((live, _)) = sessions.last() {
                self.declare_launch_session(live);
            }
            let sessions: Vec<serde_json::Value> = sessions
                .iter()
                .map(|(name, socket)| serde_json::json!({"name": name, "socket_path": socket}))
                .collect();
            fs::write(
                self.directory.path().join("herdr-sessions.json"),
                serde_json::json!({"sessions": sessions}).to_string(),
            )
            .expect("fixture Herdr session list");
        }

        /// Declares `session` the one Herdr session every launch opens in:
        /// the declared Nexus with that session, or, where none is declared,
        /// one declared from the fixture store's own runtime and delivery
        /// configuration.
        fn declare_launch_session(&self, session: &str) {
            use crate::store::delivery::RecordsDeliveries;
            use crate::store::{ConfiguresFlowStore, ManagesMetaflowState};
            let herdr_session_name = signal_flow::HerdrSessionName(session.into());
            let nexus = match self
                .nexus
                .store
                .configuration_snapshot()
                .expect("fixture configuration")
            {
                Some(snapshot) => meta_signal_flow::ConfigureNexus {
                    herdr_session_name,
                    ..snapshot.configured_nexus.0
                },
                None => {
                    let runtime = self
                        .nexus
                        .store
                        .runtime_configuration()
                        .expect("fixture runtime configuration");
                    let delivery = self
                        .nexus
                        .store
                        .delivery_configuration()
                        .expect("fixture delivery configuration");
                    meta_signal_flow::ConfigureNexus {
                        source_root: runtime.source_root,
                        first_codex_endpoint: runtime.stable_codex.0,
                        second_codex_endpoint: runtime.next_codex.0,
                        harness_profiles: flow_ethos::HarnessProfiles(
                            delivery.harness_profile_vector,
                        ),
                        meta_aspects: delivery.meta_aspects,
                        message_nexus_path_option: delivery.message_nexus_path_option,
                        message_nexus_binary_option: None,
                        curriculum_nexus_path: meta_signal_flow::CurriculumNexusPath(
                            "/fixture/curriculum.sock".into(),
                        ),
                        lease: flow_ethos::Lease(60),
                        presentation_prompt_option: None,
                        herdr_session_name,
                        herdr_config_root: meta_signal_flow::HerdrConfigRoot(
                            self.directory
                                .path()
                                .join("herdr-config")
                                .display()
                                .to_string(),
                        ),
                    }
                }
            };
            self.nexus
                .store
                .configure_change(meta_signal_flow::ConfigurationChange::Nexus(nexus))
                .expect("fixture launch session declared");
        }

        /// The fixture Herdr's first line after its shebang: it answers
        /// `session list --json` from the listing the fixture keeps.
        fn session_listing(&self) -> String {
            format!(
                "[ \"$1 $2 $3\" = \"session list --json\" ] && {{ cat '{}'; exit 0; }}",
                self.directory.path().join("herdr-sessions.json").display()
            )
        }

        fn node(&self) -> FlowNode {
            FlowNode {
                flow_id: flow_ethos::FlowId("908786".into()),
                session_id: signal_flow::SessionId("01a0b22c-e24f-7452-9940-64490878680f".into()),
                harness_kind: HarnessKind::Codex,
                endpoint_selection: EndpointSelection::Available(signal_flow::Available_Data {
                    endpoint_path: signal_flow::EndpointPath("/tmp/native-fallback.sock".into()),
                    route_readiness: signal_flow::RouteReadiness::Ready,
                }),
                herdr_route_selection: HerdrRouteSelection::Available(HerdrRoute {
                    herdr_session_name: signal_flow::HerdrSessionName("messaging-build".into()),
                    herdr_agent_name: signal_flow::HerdrAgentName("psyche-mind-astra".into()),
                    herdr_pane_id: signal_flow::HerdrPaneId("w1:p3".into()),
                    herdr_terminal_id: signal_flow::HerdrTerminalId("term_65bb7f87270cb3".into()),
                }),
                origin: Origin::Flow(FlowOrigin {
                    flow_id: flow_ethos::FlowId("908786".into()),
                    session_id: signal_flow::SessionId(
                        "01a0b22c-e24f-7452-9940-64490878680f".into(),
                    ),
                }),
                flow_lifecycle: FlowLifecycle::Active,
            }
        }

        fn current_agent(&self) -> serde_json::Value {
            serde_json::json!({
                "agent":"codex",
                "agent_status":"working",
                "cwd":"/home/li/primary",
                "focused":false,
                "foreground_cwd":"/home/li/primary",
                "interactive_ready":true,
                "name":"psyche-mind-astra",
                "pane_id":"w1:p3",
                "revision":4,
                "state_change_seq":85,
                "tab_id":"w1:t1",
                "terminal_id":"term_65bb7f87270cb3",
                "terminal_title":"primary",
                "terminal_title_stripped":"primary",
                "workspace_id":"w1",
                "agent_session":{
                    "source":"herdr:codex","agent":"codex","kind":"id",
                    "value":"01a0b22c-e24f-7452-9940-64490878680f"
                }
            })
        }
    }

    /// The pane list a Herdr snapshot carries beside `agents`: every pane
    /// an agent is shown in, as Herdr lists each pane it holds.
    fn panes_of(agents: &[serde_json::Value]) -> Vec<serde_json::Value> {
        agents
            .iter()
            .filter_map(|agent| {
                Some(serde_json::json!({
                    "pane_id": agent.get("pane_id")?,
                    "terminal_id": agent.get("terminal_id")?,
                }))
            })
            .collect()
    }

    impl ControlsHerdrSnapshot for NexusFixture {
        fn set_agents(&self, agents: Vec<serde_json::Value>) {
            let panes = panes_of(&agents);
            let snapshot = serde_json::json!({
                "id":"cli:api:snapshot",
                "result":{
                    "snapshot":{
                        "agents":agents,
                        "panes":panes,
                        "protocol":22,
                        "version":"0.9.5"
                    },
                    "type":"session_snapshot"
                }
            });
            let body = format!(
                "#!/bin/sh\n{}\n[ \"$1\" = \"--session\" ] && [ \"$3\" = \"api\" ] && [ \"$4\" = \"snapshot\" ] || exit 64\nprintf '%s\\n' '{}'\n",
                self.session_listing(),
                snapshot
            );
            FixtureExecutable {
                path: self.snapshot_program.clone(),
            }
            .install(&body);
        }

        fn accept_pane_operations(
            &self,
            agents: Vec<serde_json::Value>,
            prompt: PromptFixture,
        ) -> PathBuf {
            let snapshot = serde_json::json!({
                "id":"cli:api:snapshot",
                "result":{"snapshot":{"agents":agents.clone(),"protocol":22,"version":"0.9.5"},
                "type":"session_snapshot"}
            });
            let log = self.directory.path().join("herdr-operations.log");
            let typed = self.directory.path().join("pane-typed.txt");
            let claude_session = agents.iter().find_map(|agent| {
                let session = agent.pointer("/agent_session/value")?.as_str()?;
                (agent.pointer("/agent_session/agent")?.as_str()? == "claude").then_some(session)
            });
            let claude_transcript = claude_session.map(|session| {
                self.directory
                    .path()
                    .join("native-transcripts/claude/-home-li-primary")
                    .join(format!("{session}.jsonl"))
            });
            let body = format!(
                "#!/bin/sh\n{}\n{}\ncase \"$3 $4\" in\n  \"api snapshot\") printf '%s\\n' '{}' ;;\n  \"agent prompt\") printf '%s\\n' \"$*\" >> '{}'; {} ;;\n  \"pane close\"|\"pane send-keys\"|\"agent wait\") printf '%s\\n' \"$*\" >> '{}' ;;\n  \"agent read\") printf '%s\\n' '❯ ' '› ' ;;\n  *) exit 64 ;;\nesac\n",
                self.session_listing(),
                self.submission_report(),
                snapshot,
                log.display(),
                prompt.shell(
                    &typed,
                    &agents,
                    claude_transcript.as_deref().zip(claude_session),
                ),
                log.display(),
            );
            FixtureExecutable {
                path: self.snapshot_program.clone(),
            }
            .install(&body);
            log
        }

        fn typed(&self) -> Option<String> {
            fs::read_to_string(self.directory.path().join("pane-typed.txt")).ok()
        }
    }

    /// A malformed frame is answered FrameRefused on its own connection;
    /// an idle peer and the next caller are untouched.
    #[test]
    fn a_malformed_frame_is_refused_on_its_own_connection_alone() {
        use super::{CarriesSignalFrames, ServesOrdinary};
        use std::{io::Write, os::unix::net::UnixStream};
        let fixture: &'static NexusFixture = Box::leak(Box::new(NexusFixture::new()));
        let socket = fixture.directory.path().join("ordinary.sock");
        let served = socket.clone();
        std::thread::spawn(move || fixture.nexus.serve_ordinary(&served));
        // The name is moved in only once the socket listens.
        assert!(
            crate::event_wait::AwaitsPath::appeared_by(
                socket.as_path(),
                std::time::Instant::now() + Duration::from_secs(2)
            ),
            "ordinary socket never listened"
        );
        let connect = || {
            let peer = UnixStream::connect(&socket).expect("the ordinary socket listens");
            peer.set_read_timeout(Some(Duration::from_secs(2)))
                .expect("test peer timeout");
            peer
        };

        let mut idle = connect();
        // Garbage as the first frame is no greeting: the typed refusal.
        let mut garbage = connect();
        garbage
            .write_all(&16u32.to_be_bytes())
            .and_then(|_| garbage.write_all(&[0xff; 16]))
            .expect("garbage frame written");
        assert_eq!(garbage.receipt(), refused_ordinary_greeting());
        assert!(
            garbage.read_frame().is_err(),
            "the refusal ends the connection"
        );
        // Garbage after a greeting is an Input refused in this contract's
        // words.
        let mut greeted_garbage = connect();
        greeted_garbage.greet_ordinary();
        greeted_garbage
            .write_all(&16u32.to_be_bytes())
            .and_then(|_| greeted_garbage.write_all(&[0xff; 16]))
            .expect("garbage frame written");
        assert!(matches!(
            greeted_garbage.read_response(),
            Ok(Output::FrameRefused(refused)) if refused.flow_id_option.is_none()
        ));

        let mut peer = connect();
        peer.greet_ordinary();
        peer.write_query(&Input::Metaflows)
            .expect("metaflows query written");
        assert!(matches!(
            peer.read_response().expect("list answered"),
            Output::Listed(_)
        ));
        idle.write_all(&[0]).expect("idle peer still open");
    }

    /// O1: an ordinary connection is greeted before its Input is decoded,
    /// and an Observe stream greets once and then streams.
    #[test]
    fn an_ordinary_connection_is_greeted_before_its_query_is_decoded() {
        use super::{CarriesSignalFrames, Connection, ServesConnection};
        use crate::store::AnnouncesLaunchChanges;
        use std::net::Shutdown;
        let fixture = NexusFixture::new();
        let (peer, mut client) = UnixStream::pair().unwrap();
        client
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        std::thread::scope(|scope| {
            let server = scope.spawn(|| {
                Connection::accepted(peer)
                    .unwrap()
                    .serve_ordinary(&fixture.nexus)
            });
            client.greet_ordinary();
            client.write_query(&Input::Metaflows).unwrap();
            assert!(matches!(client.read_response().unwrap(), Output::Listed(_)));
            assert!(server.join().unwrap().is_ok());
        });
        // An Observe stream greets once, then streams.
        let (peer, mut client) = UnixStream::pair().unwrap();
        client
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        std::thread::scope(|scope| {
            let server = scope.spawn(|| {
                Connection::accepted(peer)
                    .unwrap()
                    .serve_ordinary(&fixture.nexus)
            });
            client.greet_ordinary();
            client
                .write_query(&Input::Observe(signal_flow::ObserveSelection::Undecodable))
                .unwrap();
            assert!(matches!(
                client.read_response().unwrap(),
                Output::UndecodableObserved(_)
            ));
            client.shutdown(Shutdown::Both).unwrap();
            fixture.nexus.store.launch_changes.announce();
            let _ = server.join();
        });
    }

    /// O2 and O3: a signal-flow 60 peer, its greeting, its raw Report and its
    /// raw Bind, and a first frame too short for a greeting, are each refused
    /// typed before any Input is decoded; nothing takes effect; each leaves
    /// one record, metadata alone.
    #[test]
    fn a_signal_flow_60_peer_is_refused_typed_before_any_query_is_decoded() {
        use super::{CarriesSignalFrames, Connection, ServesConnection};
        use crate::store::ManagesMetaflowState;
        use crate::store::undecodable_frame::RecordsUndecodableFrames;
        use signal::Contracted;
        use signal_flow_60::Process;
        let fixture = NexusFixture::new();
        let marker = "REFUSED-FRAME-BODY-MARKER";
        let report = signal_flow_60::Query::Report(signal_flow_60::Report_Data {
            flow_id: signal_flow_60::FlowId("abcdef".into()),
            process_option: None,
            event: signal_flow_60::Event::ToolUsed(marker.into()),
        });
        let address = signal_flow_60::Address {
            aspect: signal_flow_60::Aspect::Field,
            topic: signal_flow_60::Topic("bindRefused".into()),
            model: signal_flow_60::Model::Sol,
        };
        let bind = signal_flow_60::Query::Bind(signal_flow_60::Bind_Data {
            address: address.clone(),
            process: Process {
                pid: retained_flow_ethos::Pid(1),
                started: retained_flow_ethos::Started(1),
            },
        });
        let frames: Vec<Vec<u8>> = vec![
            rkyv::to_bytes::<rkyv::rancor::Error>(&signal_flow_60::Query::greeting())
                .unwrap()
                .to_vec(),
            rkyv::to_bytes::<rkyv::rancor::Error>(&report)
                .unwrap()
                .to_vec(),
            rkyv::to_bytes::<rkyv::rancor::Error>(&bind)
                .unwrap()
                .to_vec(),
            vec![1, 2, 3, 4],
        ];
        assert_ne!(
            signal_flow_60::Query::contract_digest(),
            signal_flow::Input::contract_digest()
        );
        let metaflows = fixture.nexus.store.list_metaflows().unwrap();
        for (index, frame) in frames.into_iter().enumerate() {
            let (peer, mut client) = UnixStream::pair().unwrap();
            client
                .set_read_timeout(Some(Duration::from_secs(3)))
                .unwrap();
            std::thread::scope(|scope| {
                let server = scope.spawn(|| {
                    Connection::accepted(peer)
                        .unwrap()
                        .serve_ordinary(&fixture.nexus)
                });
                client.write_frame(&frame).unwrap();
                assert_eq!(
                    client.receipt(),
                    refused_ordinary_greeting(),
                    "frame {index}"
                );
                assert!(
                    client.read_frame().is_err(),
                    "frame {index}: the connection ends"
                );
                assert!(server.join().unwrap().is_err());
            });
            let records = fixture.nexus.store.undecodable_frames().unwrap();
            assert_eq!(records.len(), index + 1, "one record per refusal");
            let record = rkyv::to_bytes::<rkyv::rancor::Error>(records.last().unwrap()).unwrap();
            assert!(
                !record
                    .windows(marker.len())
                    .any(|part| part == marker.as_bytes()),
                "the record keeps nothing of the frame"
            );
        }
        assert_eq!(
            fixture.nexus.store.list_metaflows().unwrap(),
            metaflows,
            "the raw Bind took no effect"
        );
    }

    /// O6: the empty connection a stop wakes the ordinary accept loop with
    /// ends at the greeting read, and the loop returns.
    #[test]
    fn a_stop_wakes_the_ordinary_accept_loop_through_the_greeting_read() {
        use super::{ServesOrdinary, StopsNexus};
        let fixture = NexusFixture::new();
        let socket = fixture.directory.path().join("ordinary-stop.sock");
        std::thread::scope(|scope| {
            let serving = scope.spawn(|| fixture.nexus.serve_ordinary(&socket));
            assert!(crate::event_wait::AwaitsPath::appeared_by(
                socket.as_path(),
                std::time::Instant::now() + Duration::from_secs(5)
            ));
            fixture.nexus.stop(&[socket.as_path()]);
            let _ = serving.join().expect("the accept loop returns");
        });
    }

    /// The receipt a refused ordinary greeting is answered with: this
    /// contract's own digest.
    pub(crate) fn refused_ordinary_greeting() -> signal::HandshakeReceipt {
        use signal::Contracted;
        signal::HandshakeReceipt::ContractMismatch(signal_flow::Input::contract_digest())
    }

    /// A test peer of the ordinary socket greets as every client does.
    pub(crate) trait GreetsOrdinarySocket {
        /// Writes signal-flow's greeting and asserts it is Greeted.
        fn greet_ordinary(&mut self);
        /// The receipt frame the Nexus wrote.
        fn receipt(&mut self) -> signal::HandshakeReceipt;
    }

    impl GreetsOrdinarySocket for std::os::unix::net::UnixStream {
        fn greet_ordinary(&mut self) {
            use super::CarriesSignalFrames;
            use signal::Contracted;
            self.write_frame(
                &rkyv::to_bytes::<rkyv::rancor::Error>(&signal_flow::Input::greeting())
                    .expect("greeting encodes"),
            )
            .expect("greeting written");
            assert_eq!(
                self.receipt(),
                signal::HandshakeReceipt::Greeted(signal_flow::Input::contract_digest())
            );
        }

        fn receipt(&mut self) -> signal::HandshakeReceipt {
            use super::CarriesSignalFrames;
            rkyv::from_bytes::<signal::HandshakeReceipt, rkyv::rancor::Error>(
                &self.read_frame().expect("receipt frame"),
            )
            .expect("receipt decodes")
        }
    }

    #[test]
    fn running_nexus_parses_actual_working_interactive_snapshot() {
        let fixture = NexusFixture::new();
        fixture.set_agents(vec![fixture.current_agent()]);
        let node = fixture.node();
        assert_eq!(
            fixture
                .nexus
                .dispatch_meta(meta_signal_flow::Input::RegisterFlow(node.clone())),
            meta_signal_flow::Output::FlowRegistered(node.clone())
        );
        assert_eq!(
            fixture.nexus.dispatch(Input::ResolveRecipient(
                signal_flow::RecipientResolutionRequest(flow_ethos::FlowId("908786".into()))
            )),
            Output::RecipientResolved(node)
        );
    }

    impl NexusFixture {
        fn settled_agent(&self) -> serde_json::Value {
            let mut agent = self.current_agent();
            agent["agent_status"] = serde_json::Value::String("idle".into());
            agent
        }

        /// A synthetic native observation for a test whose boundary is the
        /// downstream pane writer. Registration alone supplies no standing.
        fn native_activity(&self, id: &str, activity: crate::generated::memory::SeatActivity) {
            use crate::store::current_seat::RecordsCurrentSeats;
            self.nexus
                .store
                .record_observation(
                    id,
                    Some(crate::generated::memory::SeatStanding::Alive(activity)),
                )
                .unwrap();
        }

        fn register_with(&self, lifecycle: FlowLifecycle) {
            let mut node = self.node();
            let active = lifecycle == FlowLifecycle::Active;
            let id = node.flow_id.clone();
            node.flow_lifecycle = lifecycle;
            let response = self
                .nexus
                .dispatch_meta(meta_signal_flow::Input::RegisterFlow(node));
            assert!(
                matches!(response, meta_signal_flow::Output::FlowRegistered(_)),
                "{response:?}"
            );
            if active {
                use crate::generated::memory::{SeatActivity, SeatStanding};
                use crate::store::current_seat::RecordsCurrentSeats;
                self.nexus
                    .store
                    .record_observation(&id.0, Some(SeatStanding::Alive(SeatActivity::Working)))
                    .unwrap();
            }
        }

        /// A MiddleAbrupt Deliver of `text` from the owner: the tier that
        /// neither interrupts nor waits for the recipient to rest.
        fn send(&self, text: &str) -> Sent {
            self.send_to("908786", text)
        }

        fn send_to(&self, flow_id: &str, text: &str) -> Sent {
            match self
                .nexus
                .dispatch_meta(meta_signal_flow::Input::TypeMessage(
                    meta_signal_flow::DeliveryRequest {
                        typing_idempotency_key: meta_signal_flow::TypingIdempotencyKey(format!(
                            "delivery-{flow_id}-{text}"
                        )),
                        flow_id: flow_ethos::FlowId(flow_id.into()),
                        message: middle_abrupt(text),
                    },
                )) {
                meta_signal_flow::Output::MessageTyped(delivery) => {
                    assert_eq!(
                        delivery.interrupt_witness,
                        meta_signal_flow::InterruptWitness::NotRequested
                    );
                    Sent::Graded(delivery.delivery_grade)
                }
                meta_signal_flow::Output::DeliveryRejected(rejection) => Sent::Refused(rejection),
                other => panic!("Deliver answers Delivered or DeliveryRejected: {other:?}"),
            }
        }

        /// The lifecycle as the row holds it, with no reconciliation. This
        /// is what the Deliver path did or did not write; reconciliation is
        /// a separate claim from the stored row.
        fn stored_lifecycle(&self) -> FlowLifecycle {
            use crate::store::ReadsFlowRows as _;
            self.nexus
                .store
                .flow_node("908786")
                .expect("stored row")
                .expect("registered flow")
                .flow_lifecycle
        }

        fn only_lifecycle(&self) -> FlowLifecycle {
            use crate::store::ReadsFlowRows as _;
            let rows = self.nexus.store.flow_nodes().expect("Flow rows read");
            assert_eq!(rows.len(), 1);
            self.nexus.reconciled_node(rows[0].clone()).flow_lifecycle
        }
    }

    /// What a Deliver answered, without its identifiers.
    #[derive(Debug, PartialEq, Eq)]
    enum Sent {
        Graded(meta_signal_flow::DeliveryGrade),
        Refused(meta_signal_flow::DeliveryRejection),
    }

    fn middle_abrupt(text: &str) -> meta_signal_flow::Message {
        meta_signal_flow::Message::MiddleAbrupt(meta_signal_flow::Letter {
            visible_sender: signal_flow::VisibleSender::Notification,
            content: meta_signal_flow::Content::Text(text.into()),
        })
    }

    /// The pane text of a MiddleAbrupt from the Nexus, written out by hand.
    fn rendered(text: &str) -> String {
        format!("{{ Notification Text.«{text}» }}")
    }

    fn prompts(operation_log: &std::path::Path) -> Vec<String> {
        fs::read_to_string(operation_log)
            .unwrap_or_default()
            .lines()
            .filter(|line| line.contains(" agent prompt "))
            .map(str::to_owned)
            .collect()
    }

    const OBSERVED_PROMPT: &str = "--session messaging-build agent prompt w1:p3 { Notification Text.«bare prompt» } --wait --until working --until idle --until done --until blocked --timeout 10000";

    #[test]
    fn observed_send_promotes_a_pending_flow_and_types_only_the_bare_input() {
        let fixture = NexusFixture::new();
        let operation_log = fixture.accept_pane_operations(
            vec![fixture.settled_agent()],
            PromptFixture::Prompted("w1:p3"),
        );
        fixture.register_with(FlowLifecycle::Pending);
        fixture.native_activity("908786", crate::generated::memory::SeatActivity::Resting);

        assert_eq!(
            fixture.send("bare prompt"),
            Sent::Graded(meta_signal_flow::DeliveryGrade::Presented),
            "a settled recipient seen reacting is Presented"
        );
        assert_eq!(fixture.only_lifecycle(), FlowLifecycle::Active);
        assert_eq!(
            fixture.typed().as_deref(),
            Some(rendered("bare prompt").as_str())
        );
        assert_eq!(prompts(&operation_log), vec![OBSERVED_PROMPT.to_owned()]);

        assert_eq!(
            fixture
                .nexus
                .dispatch(Input::Stop(flow_ethos::FlowId("908786".into()))),
            Output::Stopped(flow_ethos::FlowId("908786".into()))
        );
        assert_eq!(fixture.only_lifecycle(), FlowLifecycle::Stopped);
        let operations = fs::read_to_string(operation_log).expect("Herdr operation log");
        assert!(operations.contains("pane close w1:p3"));
        assert!(!operations.contains("pane wait-output"));
        assert!(!operations.contains("pane read"));
    }

    /// The pane a staged launch registered, as Herdr shows a seat not yet
    /// able to take a prompt.
    fn unready_launch_agent() -> serde_json::Value {
        serde_json::json!({
            "agent":"codex","agent_status":"unknown","interactive_ready":false,
            "name":"fixture-agent","pane_id":"w1:p1","terminal_id":"fixture-terminal",
            "workspace_id":"fixture-workspace",
            "agent_session":{
                "source":"herdr:codex","agent":"codex","kind":"id",
                "value":STAGED_SESSION
            }
        })
    }

    /// A launch refused after its flow was registered, whose FlowId claim
    /// was given back, leaves a Pending flow in a live pane that is not
    /// ready for a prompt. Stop resolves the route from the recorded pane,
    /// closes it, and records the flow Stopped.
    #[test]
    fn stop_closes_the_live_pane_of_a_pending_flow_that_was_never_ready() {
        let fixture = NexusFixture::new();
        let operation_log = fixture.accept_pane_operations(
            vec![unready_launch_agent()],
            PromptFixture::Prompted("w1:p1"),
        );
        let launch = fixture.staged_launch("orphaned-request", None);
        launch.reserve(&fixture.nexus);
        launch.record_native_intent(&fixture.nexus);
        launch.bind(&fixture.nexus);
        launch.register_and_acknowledge(&fixture.nexus);
        fs::remove_file(fixture.directory.path().join("flows/.908786.flow-id")).unwrap();
        assert_eq!(fixture.lifecycle("908786"), FlowLifecycle::Pending);

        assert_eq!(
            fixture
                .nexus
                .dispatch(Input::Stop(flow_ethos::FlowId("908786".into()))),
            Output::Stopped(flow_ethos::FlowId("908786".into()))
        );
        assert_eq!(fixture.lifecycle("908786"), FlowLifecycle::Stopped);
        let operations = fs::read_to_string(&operation_log).expect("Herdr operation log");
        assert!(operations.contains("pane close w1:p1"), "{operations}");

        // A pane Herdr no longer shows is not closed: the route is gone.
        let fixture = NexusFixture::new();
        fixture.accept_pane_operations(vec![], PromptFixture::Prompted("w1:p1"));
        let launch = fixture.staged_launch("vanished-request", None);
        launch.reserve(&fixture.nexus);
        launch.record_native_intent(&fixture.nexus);
        launch.bind(&fixture.nexus);
        launch.register_and_acknowledge(&fixture.nexus);
        assert_eq!(
            fixture
                .nexus
                .dispatch(Input::Stop(flow_ethos::FlowId("908786".into()))),
            Output::StopRejected(signal_flow::StopRejection::RouteUnavailable)
        );
    }

    /// A launch refused after its flow was registered in its pane closes
    /// that pane and records the flow Stopped, which gives back the Address
    /// its acknowledgement held.
    #[test]
    fn a_refused_launch_closes_its_pane_and_stops_its_flow() {
        use crate::launching::{AbandonsRefusedLaunch, LaunchesFlows};
        use crate::store::address_hold::HoldsLaunchAddress;
        use crate::store::metaflow::SleepsMetaflows;

        let fixture = NexusFixture::new();
        let operation_log = fixture.accept_pane_operations(
            vec![unready_launch_agent()],
            PromptFixture::Prompted("w1:p1"),
        );
        let launch = fixture.staged_launch("refused-title-request", None);
        launch.reserve(&fixture.nexus);
        launch.record_native_intent(&fixture.nexus);
        launch.bind(&fixture.nexus);
        launch.register_and_acknowledge(&fixture.nexus);
        assert!(
            fixture
                .nexus
                .store
                .metaflow_awake_as("908786")
                .unwrap()
                .is_some()
        );

        fixture
            .nexus
            .abandon_refused_launch("refused-title-request", &HarnessKind::Codex, None);
        let operations = fs::read_to_string(&operation_log).expect("Herdr operation log");
        assert!(operations.contains("pane close w1:p1"), "{operations}");
        assert_eq!(fixture.lifecycle("908786"), FlowLifecycle::Stopped);
        assert_eq!(
            fixture.nexus.store.metaflow_awake_as("908786").unwrap(),
            None
        );
        assert_eq!(fixture.nexus.store.address_hold("908786").unwrap(), None);
        assert_eq!(
            fixture.nexus.settle(
                "refused-title-request",
                Output::StartRejected(title_not_ready())
            ),
            Output::StartRejected(title_not_ready())
        );
    }

    /// A pane whose harness never appeared shows in Herdr's snapshot as a
    /// pane with no agent; the refused launch closes it once it holds the
    /// session the pane was created for. Without one, nothing is closed and
    /// the pane stays recorded for a later reconciliation.
    #[test]
    fn a_refused_launch_closes_a_pane_whose_harness_never_appeared() {
        use crate::herdr::PaneOwnership;
        use crate::launching::{AbandonsRefusedLaunch, LaunchTeardown};
        use crate::store::opened_thread::RecordsOpenedThreads;
        use crate::store::{ReadsCreatedLaunchPane, RecordsCreatedLaunchPane};
        let fixture = NexusFixture::new();
        let launch = fixture.staged_launch("bare-pane-request", None);
        launch.reserve(&fixture.nexus);
        launch.record_native_intent(&fixture.nexus);
        assert!(
            fixture
                .nexus
                .store
                .record_created_launch_pane(launch.pane.clone())
                .unwrap()
        );
        fixture
            .nexus
            .store
            .request_harness_start("bare-pane-request")
            .unwrap();
        let snapshot = serde_json::json!({
            "id":"cli:api:snapshot",
            "result":{"snapshot":{
                "agents":[],
                "panes":[{"pane_id":launch.pane.herdr_pane_id.0,"terminal_id":launch.pane.herdr_terminal_id.0}],
                "protocol":22,"version":"0.9.5"},
            "type":"session_snapshot"}
        });
        let log = fixture.directory.path().join("bare-pane.log");
        FixtureExecutable {
            path: fixture.snapshot_program.clone(),
        }
        .install(&format!(
            "#!/bin/sh\ncase \"$3 $4\" in\n  \"api snapshot\") printf '%s\\n' '{}' ;;\n  \"pane close\") printf '%s\\n' \"$*\" >> '{}' ;;\n  *) exit 64 ;;\nesac\n",
            snapshot,
            log.display(),
        ));
        // No session recorded for the pane: missing identity closes nothing.
        assert_eq!(
            fixture
                .nexus
                .abandon_refused_launch("bare-pane-request", &HarnessKind::Codex, None),
            LaunchTeardown::Kept(PaneOwnership::Unidentified)
        );
        assert!(fs::read_to_string(&log).unwrap_or_default().is_empty());
        assert!(
            fixture
                .nexus
                .store
                .recoverable_launch_pane("bare-pane-request")
                .unwrap()
                .is_some()
        );
        // The thread the launch opened is the pane's session.
        assert!(
            fixture
                .nexus
                .store
                .record_opened_thread("bare-pane-request", "bare-pane-thread")
                .unwrap()
        );
        assert_eq!(
            fixture
                .nexus
                .abandon_refused_launch("bare-pane-request", &HarnessKind::Codex, None),
            LaunchTeardown::TakenDown
        );
        let operations = fs::read_to_string(&log).expect("Herdr operation log");
        assert!(
            operations.contains(&format!("pane close {}", launch.pane.herdr_pane_id.0)),
            "{operations}"
        );
        assert_eq!(
            fixture
                .nexus
                .store
                .recoverable_launch_pane("bare-pane-request")
                .unwrap(),
            None
        );
    }

    #[test]
    fn working_pending_flow_takes_the_send_as_accepted_and_stays_pending() {
        let fixture = NexusFixture::new();
        let operation_log = fixture.accept_pane_operations(
            vec![fixture.current_agent()],
            PromptFixture::Prompted("w1:p3"),
        );
        fixture.register_with(FlowLifecycle::Pending);
        fixture.native_activity("908786", crate::generated::memory::SeatActivity::Working);

        assert_eq!(
            fixture.send("queued prompt"),
            Sent::Graded(meta_signal_flow::DeliveryGrade::Transported)
        );
        // The Deliver did not promote it: only a Presented Deliver does that.
        // List separately reports the seat live, because its pane is.
        assert_eq!(fixture.stored_lifecycle(), FlowLifecycle::Pending);
        assert_eq!(fixture.only_lifecycle(), FlowLifecycle::Active);
        assert_eq!(
            fixture.typed().as_deref(),
            Some(rendered("queued prompt").as_str())
        );
        assert_eq!(
            prompts(&operation_log),
            vec![format!(
                "--session messaging-build agent prompt w1:p3 {}",
                rendered("queued prompt")
            )]
        );
    }

    #[test]
    fn refusal_before_input_types_nothing_and_is_not_delivered() {
        for code in [
            "agent_blocked",
            "agent_not_found",
            "agent_not_ready",
            "agent_target_ambiguous",
            "empty_agent_prompt",
        ] {
            let fixture = NexusFixture::new();
            let operation_log = fixture.accept_pane_operations(
                vec![fixture.settled_agent()],
                PromptFixture::RefusedBeforeInput(code),
            );
            fixture.register_with(FlowLifecycle::Pending);
            fixture.native_activity("908786", crate::generated::memory::SeatActivity::Resting);

            assert_eq!(
                fixture.send("bare prompt"),
                Sent::Refused(meta_signal_flow::DeliveryRejection::NotDelivered),
                "{code}"
            );
            assert_eq!(fixture.typed(), None, "{code}");
            assert_eq!(prompts(&operation_log).len(), 1, "{code}");
            assert_eq!(fixture.stored_lifecycle(), FlowLifecycle::Pending, "{code}");
        }
    }

    #[test]
    fn typed_prompt_whose_reaction_is_unobserved_is_uncertain_once() {
        for failure in [
            "agent_prompt_stalled",
            "agent_prompt_failed",
            "timeout",
            "agent_not_running",
            "unlisted",
        ] {
            let fixture = NexusFixture::new();
            let operation_log = fixture.accept_pane_operations(
                vec![fixture.settled_agent()],
                PromptFixture::FailedAfterInput(failure),
            );
            fixture.register_with(FlowLifecycle::Pending);
            fixture.native_activity("908786", crate::generated::memory::SeatActivity::Resting);

            assert_eq!(
                fixture.send("bare prompt"),
                Sent::Graded(meta_signal_flow::DeliveryGrade::Uncertain),
                "{failure}"
            );
            assert_eq!(
                fixture.typed().as_deref(),
                Some(rendered("bare prompt").as_str()),
                "{failure}"
            );
            assert_eq!(
                prompts(&operation_log),
                vec![OBSERVED_PROMPT.to_owned()],
                "{failure}: exactly one prompt, no retry"
            );
            assert_eq!(
                fixture.stored_lifecycle(),
                FlowLifecycle::Pending,
                "{failure}"
            );
        }
    }

    #[test]
    fn reaction_reported_for_another_pane_is_uncertain_and_keeps_pending() {
        let fixture = NexusFixture::new();
        let operation_log = fixture.accept_pane_operations(
            vec![fixture.settled_agent()],
            PromptFixture::Prompted("w1:p9"),
        );
        fixture.register_with(FlowLifecycle::Pending);
        fixture.native_activity("908786", crate::generated::memory::SeatActivity::Resting);

        assert_eq!(
            fixture.send("bare prompt"),
            Sent::Graded(meta_signal_flow::DeliveryGrade::Uncertain)
        );
        assert_eq!(prompts(&operation_log).len(), 1);
        assert_eq!(fixture.stored_lifecycle(), FlowLifecycle::Pending);
    }

    #[test]
    fn active_send_to_a_working_flow_is_accepted_without_claiming_presentation() {
        let fixture = NexusFixture::new();
        fixture.accept_pane_operations(
            vec![fixture.current_agent()],
            PromptFixture::Prompted("w1:p3"),
        );
        fixture.register_with(FlowLifecycle::Active);

        assert_eq!(
            fixture.send("ordinary active prompt"),
            Sent::Graded(meta_signal_flow::DeliveryGrade::Transported)
        );
        assert_eq!(fixture.only_lifecycle(), FlowLifecycle::Active);
    }

    #[test]
    fn active_send_to_a_settled_flow_is_observed_presented() {
        let fixture = NexusFixture::new();
        fixture.accept_pane_operations(
            vec![fixture.settled_agent()],
            PromptFixture::Prompted("w1:p3"),
        );
        fixture.register_with(FlowLifecycle::Active);
        fixture.native_activity("908786", crate::generated::memory::SeatActivity::Resting);

        assert_eq!(
            fixture.send("bare prompt"),
            Sent::Graded(meta_signal_flow::DeliveryGrade::Presented)
        );
        assert_eq!(fixture.only_lifecycle(), FlowLifecycle::Active);
    }

    #[test]
    fn stale_pending_send_is_refused_before_prompt_and_keeps_pending() {
        let fixture = NexusFixture::new();
        fixture.set_agents(vec![fixture.current_agent()]);
        let mut node = fixture.node();
        node.flow_lifecycle = FlowLifecycle::Pending;
        assert!(matches!(
            fixture
                .nexus
                .dispatch_meta(meta_signal_flow::Input::RegisterFlow(node)),
            meta_signal_flow::Output::FlowRegistered(_)
        ));
        let mut stale = fixture.current_agent();
        stale["terminal_id"] = serde_json::Value::String("term-replaced".into());
        fixture.set_agents(vec![stale]);
        fixture.native_activity("908786", crate::generated::memory::SeatActivity::Resting);

        assert_eq!(
            fixture.send_to("908786", "stale route prompt"),
            Sent::Refused(meta_signal_flow::DeliveryRejection::RouteUnavailable)
        );
        use crate::store::ReadsFlowRows as _;
        let rows = fixture.nexus.store.flow_nodes().expect("Flow rows read");
        assert_eq!(rows[0].flow_lifecycle, FlowLifecycle::Pending);
    }

    #[test]
    fn observed_registration_moves_the_link_and_only_the_old_local_binding() {
        use crate::binding::ChecksProcessIdentity;
        use crate::registering::{ObservedRegistration, ObservesForeignRegistration};
        use crate::socket_link::{LaunchSockets, LinksOrdinarySocket, ObservesSocketLinks};
        use crate::store::ReadsFlowRows;
        use crate::store::metaflow::SeedsMetaflow;
        use crate::store::registration::RecordsRegistration;
        use crate::store::socket_links::ConfiguresSocketLinks;

        let mut old = NexusFixture::new();
        let new = NexusFixture::new();
        let links = tempfile::tempdir().unwrap();
        let source = links.path().join("old.sock");
        let target = links.path().join("new.sock");
        let _old_listener = UnixListener::bind(&source).unwrap();
        let _new_listener = UnixListener::bind(&target).unwrap();
        old.nexus.herdr.ordinary_socket = source.clone();
        let link_settings = LaunchSockets {
            directory: Some(links.path().to_owned()),
            mcp: None,
            fixed_mcp: None,
        };
        old.nexus
            .store
            .configure_socket_link(&meta_signal_flow::SocketLinkChange::Directory(Some(
                meta_signal_flow::SocketLinkDirectory(links.path().to_string_lossy().into_owned()),
            )))
            .unwrap();
        configure_existing_binding_model(&new);
        let address = signal_flow::Address {
            aspect: Aspect::Mind,
            topic: flow_ethos::Topic("registerSeat".into()),
            model: Model::Sol,
        };
        let node = old.node();
        let id = node.flow_id.clone();
        old.nexus.store.register_flow(node.clone()).unwrap();
        old.nexus.store.seed_metaflow(flow_ethos::Metaflow {
            address: address.clone(),
            state: flow_ethos::State::Awake(id.clone()),
            past: flow_ethos::Past(vec![]),
            queue: flow_ethos::Queue(vec![]),
        });
        let mut binding = existing_binding(&id.0, "w1:p3");
        binding.native_session_id = signal_flow::NativeSessionId(node.session_id.0.clone());
        let process = binding.process_identity.clone();
        let path = link_settings.publish_link(&id, &source).unwrap();
        assert!(!old.nexus.observes_foreign_registration(&address).unwrap());
        let read = || ObservedRegistration {
            binding: binding.clone(),
            node: node.clone(),
            link: link_settings.existing_link(&id).unwrap(),
        };
        // A non-socket target must not leave a receiving row behind.
        let regular = links.path().join("not-a-socket");
        fs::write(&regular, b"regular").unwrap();
        assert!(
            new.nexus
                .store
                .record_and_retarget(&address, read(), &regular)
                .is_err()
        );
        assert_eq!(fs::read_link(&path).unwrap(), source);
        assert!(new.nexus.store.flow_node(&id.0).unwrap().is_none());

        assert_eq!(
            new.nexus
                .store
                .record_and_retarget(&address, read(), &target)
                .unwrap(),
            id
        );
        assert!(old.nexus.store.flow_node(&id.0).unwrap().is_some());
        use crate::waking::{AtStop, KeptAtStop, SleepsAndWakesSeats};
        assert_eq!(
            old.nexus.settle_native_rest(&id.0, &node.session_id.0),
            AtStop::Kept(KeptAtStop::NotAwake),
        );
        assert!(old.nexus.observes_foreign_registration(&address).unwrap());
        assert!(old.nexus.store.flow_node(&id.0).unwrap().is_none());
        assert!(new.nexus.store.flow_node(&id.0).unwrap().is_some());
        assert_eq!(fs::read_link(&path).unwrap(), target);
        assert!(process.is_live_process());
    }

    #[test]
    fn verified_visitor_preserves_exact_role_and_foreign_link() {
        use crate::registering::{ObservedRegistration, RegistrationKind};
        use crate::socket_link::{LaunchSockets, LinksOrdinarySocket, ObservesSocketLinks};
        use crate::store::ReadsFlowRows;
        use crate::store::registration::RecordsRegistration;

        let owner = NexusFixture::new();
        let visitor = NexusFixture::new();
        configure_existing_binding_model(&visitor);
        let links = tempfile::tempdir().unwrap();
        let source = links.path().join("owner.sock");
        let receiver = links.path().join("receiver.sock");
        let _owner_listener = UnixListener::bind(&source).unwrap();
        let _receiver_listener = UnixListener::bind(&receiver).unwrap();
        let sockets = LaunchSockets {
            directory: Some(links.path().to_owned()),
            mcp: None,
            fixed_mcp: None,
        };
        let address = signal_flow::Address {
            aspect: Aspect::Mind,
            topic: flow_ethos::Topic("registerVisitor".into()),
            model: Model::Sol,
        };
        let mut node = owner.node();
        node.flow_lifecycle = FlowLifecycle::Active;
        let id = node.flow_id.clone();
        let mut binding = existing_binding(&id.0, "w1:p3");
        binding.native_session_id = signal_flow::NativeSessionId(node.session_id.0.clone());
        let link = sockets.publish_link(&id, &source).unwrap();
        let observe = || ObservedRegistration {
            binding: binding.clone(),
            node: node.clone(),
            link: sockets.existing_link(&id).unwrap(),
        };
        let store = &visitor.nexus.store;
        assert!(
            store
                .record_running_registration(
                    &address,
                    observe(),
                    &source,
                    RegistrationKind::Visitor
                )
                .is_err()
        );
        assert!(store.flow_node(&id.0).unwrap().is_none());
        for _ in [(), ()] {
            assert_eq!(
                store
                    .record_running_registration(
                        &address,
                        observe(),
                        &receiver,
                        RegistrationKind::Visitor
                    )
                    .unwrap(),
                id
            );
        }
        assert!(store.visitor_registration(&id.0).unwrap().is_some());
        assert_eq!(fs::read_link(link).unwrap(), source);
        // A registered visitor holds its address here: Current names it.
        use crate::store::socket_links::ConfiguresSocketLinks;
        store
            .configure_socket_link(&meta_signal_flow::SocketLinkChange::Directory(Some(
                meta_signal_flow::SocketLinkDirectory(links.path().to_string_lossy().into_owned()),
            )))
            .unwrap();
        assert_eq!(
            visitor.nexus.dispatch(Input::Current(address)),
            Output::Current(signal_flow::Current_Data::Awake(id))
        );
    }

    /// A visitor registered on a receiving Nexus whose link directory is
    /// configured, with the other Nexus's socket still live.
    struct RegisteredVisitor {
        receiving: NexusFixture,
        links: tempfile::TempDir,
        address: signal_flow::Address,
        id: flow_ethos::FlowId,
        link: PathBuf,
        source: PathBuf,
        _listeners: [UnixListener; 2],
    }

    impl RegisteredVisitor {
        fn registered(kind: crate::registering::RegistrationKind) -> Self {
            use crate::registering::ObservedRegistration;
            use crate::socket_link::{LaunchSockets, LinksOrdinarySocket, ObservesSocketLinks};
            use crate::store::registration::RecordsRegistration;
            use crate::store::socket_links::ConfiguresSocketLinks;

            let other = NexusFixture::new();
            let mut receiving = NexusFixture::new();
            configure_existing_binding_model(&receiving);
            let links = tempfile::tempdir().unwrap();
            let source = links.path().join("other.sock");
            let receiver = links.path().join("receiver.sock");
            let listeners = [
                UnixListener::bind(&source).unwrap(),
                UnixListener::bind(&receiver).unwrap(),
            ];
            receiving.nexus.herdr.ordinary_socket = receiver.clone();
            receiving
                .nexus
                .store
                .configure_socket_link(&meta_signal_flow::SocketLinkChange::Directory(Some(
                    meta_signal_flow::SocketLinkDirectory(
                        links.path().to_string_lossy().into_owned(),
                    ),
                )))
                .unwrap();
            let sockets = LaunchSockets {
                directory: Some(links.path().to_owned()),
                mcp: None,
                fixed_mcp: None,
            };
            let address = signal_flow::Address {
                aspect: Aspect::Mind,
                topic: flow_ethos::Topic("withdrawVisitor".into()),
                model: Model::Sol,
            };
            let mut node = other.node();
            node.flow_lifecycle = FlowLifecycle::Active;
            let id = node.flow_id.clone();
            let mut binding = existing_binding(&id.0, "w1:p3");
            binding.native_session_id = signal_flow::NativeSessionId(node.session_id.0.clone());
            let link = sockets.publish_link(&id, &source).unwrap();
            receiving
                .nexus
                .store
                .record_running_registration(
                    &address,
                    ObservedRegistration {
                        binding,
                        node,
                        link: sockets.existing_link(&id).unwrap(),
                    },
                    &receiver,
                    kind,
                )
                .unwrap();
            Self {
                receiving,
                links,
                address,
                id,
                link,
                source,
                _listeners: listeners,
            }
        }

        fn withdraw(&self) -> crate::registering::RegistrationPresence {
            use crate::registering::RegistrationPresence::{Foreign, Local};
            use crate::store::registration::WithdrawsLocalRegistration;
            self.receiving
                .nexus
                .store
                .withdraw_if_foreign(&self.address, |id| {
                    Ok(if *id == self.id { Foreign } else { Local })
                })
                .unwrap()
        }

        fn address_presence(&self) -> crate::registering::RegistrationPresence {
            use crate::registering::ObservesForeignRegistration;
            self.receiving
                .nexus
                .address_registration(&self.address)
                .unwrap()
        }
    }

    #[test]
    fn withdrawing_a_visitor_removes_its_own_link_and_the_address_reads_local() {
        use crate::registering::{RegistrationKind, RegistrationPresence};
        use crate::store::registration::RecordsRegistration;

        let visitor = RegisteredVisitor::registered(RegistrationKind::Visitor);
        assert!(
            visitor
                .receiving
                .nexus
                .store
                .visitor_registration(&visitor.id.0)
                .unwrap()
                .is_some()
        );
        assert_eq!(visitor.withdraw(), RegistrationPresence::Foreign);
        assert!(fs::symlink_metadata(&visitor.link).is_err());
        assert_eq!(visitor.address_presence(), RegistrationPresence::Local);
        // The other Nexus's own socket is never touched.
        assert!(fs::symlink_metadata(&visitor.source).is_ok());
    }

    #[test]
    fn withdrawing_a_visitor_keeps_a_link_replaced_since_registration() {
        use crate::registering::{RegistrationKind, RegistrationPresence};
        use std::os::unix::fs::{MetadataExt, symlink};

        let visitor = RegisteredVisitor::registered(RegistrationKind::Visitor);
        let registered = fs::symlink_metadata(&visitor.link).unwrap().ino();
        // The replacement exists beside the original, so its inode differs.
        let staged = visitor.links.path().join("replacement");
        symlink(&visitor.source, &staged).unwrap();
        fs::rename(&staged, &visitor.link).unwrap();
        assert_ne!(
            fs::symlink_metadata(&visitor.link).unwrap().ino(),
            registered
        );
        assert_eq!(visitor.withdraw(), RegistrationPresence::Foreign);
        assert_eq!(fs::read_link(&visitor.link).unwrap(), visitor.source);
        assert_eq!(visitor.address_presence(), RegistrationPresence::Foreign);
    }

    #[test]
    fn withdrawing_a_visitor_keeps_a_path_that_is_no_longer_a_link() {
        use crate::registering::{RegistrationKind, RegistrationPresence};

        let visitor = RegisteredVisitor::registered(RegistrationKind::Visitor);
        fs::remove_file(&visitor.link).unwrap();
        fs::write(&visitor.link, b"not a link").unwrap();
        assert_eq!(visitor.withdraw(), RegistrationPresence::Foreign);
        assert_eq!(fs::read(&visitor.link).unwrap(), b"not a link");
    }

    #[test]
    fn withdrawing_a_visitor_whose_link_is_already_gone_still_withdraws() {
        use crate::registering::{RegistrationKind, RegistrationPresence};

        let visitor = RegisteredVisitor::registered(RegistrationKind::Visitor);
        fs::remove_file(&visitor.link).unwrap();
        assert_eq!(visitor.withdraw(), RegistrationPresence::Foreign);
        assert_eq!(visitor.address_presence(), RegistrationPresence::Local);
    }

    /// A visitor whose end this Nexus recorded, by its exit or by its
    /// address's sleep, before reading it gone, is withdrawn at the next
    /// read of its address once its process is gone: its registration and
    /// its own link go, and a Start by hand is admitted.
    #[test]
    fn a_visitor_ended_here_before_it_was_read_gone_is_withdrawn_at_the_next_read() {
        use crate::generated::overriding::{AdmitsPermaflowControl, Subject};
        use crate::registering::{RegistrationKind, RegistrationPresence};
        use crate::store::RecordsFlowLifecycle;
        use crate::store::metaflow::SleepsMetaflows;
        use crate::store::registration::{RecordsRegistration, SeedsVisitorStartToken};

        let ends: [fn(&RegisteredVisitor) -> bool; 2] = [
            |visitor| {
                visitor
                    .receiving
                    .nexus
                    .store
                    .record_exited(&visitor.id.0)
                    .unwrap()
            },
            |visitor| {
                visitor
                    .receiving
                    .nexus
                    .store
                    .sleep_metaflow(&visitor.address, &visitor.id.0)
                    .unwrap()
            },
        ];
        for end in ends {
            let visitor = RegisteredVisitor::registered(RegistrationKind::Visitor);
            assert!(end(&visitor));
            // Its process is gone: the pid it was proven by runs another start.
            visitor
                .receiving
                .nexus
                .store
                .seed_visitor_start_token(&visitor.id.0, "another start");
            assert!(
                visitor
                    .receiving
                    .nexus
                    .ordinary_control(Subject::Permaflow(visitor.address.clone()))
                    .is_ok()
            );
            assert!(fs::symlink_metadata(&visitor.link).is_err());
            assert!(
                visitor
                    .receiving
                    .nexus
                    .store
                    .visitor_registration(&visitor.id.0)
                    .unwrap()
                    .is_none()
            );
            assert_eq!(visitor.address_presence(), RegistrationPresence::Local);
            // The other Nexus's own socket is never touched.
            assert!(fs::symlink_metadata(&visitor.source).is_ok());
        }
    }

    #[test]
    fn withdrawing_an_owner_registration_keeps_the_link_another_nexus_retargeted() {
        use crate::registering::{RegistrationKind, RegistrationPresence};
        use crate::store::registration::RecordsRegistration;

        let owner = RegisteredVisitor::registered(RegistrationKind::Owner);
        assert!(
            owner
                .receiving
                .nexus
                .store
                .visitor_registration(&owner.id.0)
                .unwrap()
                .is_none()
        );
        assert_eq!(owner.withdraw(), RegistrationPresence::Foreign);
        assert!(fs::symlink_metadata(&owner.link).unwrap().is_symlink());
    }

    /// A visitor registered on a fixture Nexus, its proven process the one
    /// named by `process`, as another Nexus's Claude thread would be.
    struct VisitorWorld {
        nexus: NexusFixture,
        _links: tempfile::TempDir,
        _listeners: [UnixListener; 2],
        address: signal_flow::Address,
        id: signal_flow::FlowId,
        link: PathBuf,
    }

    impl VisitorWorld {
        fn registered(process: meta_signal_flow::ProcessIdentity) -> Self {
            use crate::registering::{ObservedRegistration, RegistrationKind};
            use crate::socket_link::{LaunchSockets, LinksOrdinarySocket, ObservesSocketLinks};
            use crate::store::registration::RecordsRegistration;
            use crate::store::socket_links::ConfiguresSocketLinks;

            let nexus = NexusFixture::new();
            configure_existing_binding_model(&nexus);
            let links = tempfile::tempdir().unwrap();
            let source = links.path().join("owner.sock");
            let receiver = links.path().join("receiver.sock");
            let listeners = [
                UnixListener::bind(&source).unwrap(),
                UnixListener::bind(&receiver).unwrap(),
            ];
            let sockets = LaunchSockets {
                directory: Some(links.path().to_owned()),
                mcp: None,
                fixed_mcp: None,
            };
            let address = signal_flow::Address {
                aspect: Aspect::Mind,
                topic: flow_ethos::Topic("registerVisitor".into()),
                model: Model::Sol,
            };
            let node = nexus.node();
            let id = node.flow_id.clone();
            let mut binding = existing_binding(&id.0, "w1:p3");
            binding.native_session_id = signal_flow::NativeSessionId(node.session_id.0.clone());
            binding.process_identity = process;
            let link = sockets.publish_link(&id, &source).unwrap();
            nexus
                .nexus
                .store
                .record_running_registration(
                    &address,
                    ObservedRegistration {
                        binding,
                        node,
                        link: sockets.existing_link(&id).unwrap(),
                    },
                    &receiver,
                    RegistrationKind::Visitor,
                )
                .unwrap();
            nexus
                .nexus
                .store
                .configure_socket_link(&meta_signal_flow::SocketLinkChange::Directory(Some(
                    meta_signal_flow::SocketLinkDirectory(
                        links.path().to_string_lossy().into_owned(),
                    ),
                )))
                .unwrap();
            Self {
                nexus,
                _links: links,
                _listeners: listeners,
                address,
                id,
                link,
            }
        }

        fn authority_of(&self, peer: &signal_flow::Process) -> crate::caller::ProcessAuthority {
            use crate::caller::AuthenticatesProcessAuthority;
            self.nexus.nexus.process_authority(peer).unwrap()
        }

        fn sender_of(&self, peer: &signal_flow::Process) -> signal_flow::SentBy {
            use crate::sending::IdentifiesSender;
            self.nexus.nexus.sender_of(peer).unwrap()
        }
    }

    /// A process the test spawns, killed when it is dropped.
    struct VisitorChild(std::process::Child);

    impl VisitorChild {
        fn spawned() -> Self {
            Self(
                std::process::Command::new("sleep")
                    .arg("30")
                    .spawn()
                    .unwrap(),
            )
        }

        fn process(&self) -> signal_flow::Process {
            use crate::store::ReadsFlowMemory;
            FlowStore::process_identity_for_pid(self.0.id()).unwrap()
        }

        fn identity(&self) -> meta_signal_flow::ProcessIdentity {
            use crate::binding::ReadsProcessIdentity;
            meta_signal_flow::ProcessIdentity::of(self.0.id()).unwrap()
        }
    }

    impl Drop for VisitorChild {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    /// The ancestors a walk reads are the configured ones, read at each call:
    /// a Configure.AncestryLimit takes effect for the next call, with no
    /// restart.
    #[test]
    fn a_configured_ancestry_limit_bounds_the_next_walk() {
        let world = VisitorWorld::registered(current_process_identity());
        let child = VisitorChild::spawned();
        let peer = child.process();
        let sends_as_visitor = crate::caller::ProcessAuthority::Sending(world.address.clone());
        let configure = |limit: i64| {
            assert_eq!(
                world
                    .nexus
                    .nexus
                    .dispatch_meta(meta_signal_flow::Input::Configure(
                        meta_signal_flow::ConfigurationChange::AncestryLimit(
                            meta_signal_flow::AncestorBound(limit)
                        )
                    )),
                meta_signal_flow::Output::Configured(
                    meta_signal_flow::ConfigurationChange::AncestryLimit(
                        meta_signal_flow::AncestorBound(limit)
                    )
                )
            );
        };
        assert_eq!(world.authority_of(&peer), sends_as_visitor);
        // One ancestor is the peer alone, a child of the visitor's process.
        configure(1);
        assert_ne!(world.authority_of(&peer), sends_as_visitor);
        configure(2);
        assert_eq!(world.authority_of(&peer), sends_as_visitor);
        configure(0);
        assert_ne!(world.authority_of(&peer), sends_as_visitor);
        configure(i64::from(64u8));
        assert_eq!(world.authority_of(&peer), sends_as_visitor);
    }

    /// A request a visitor's process sends straight to the ordinary socket
    /// is sent as the visitor's Address, whatever its depth below the
    /// proven process; nothing else is the visitor's.
    #[test]
    fn a_descendant_of_a_visitors_proven_process_sends_as_the_visitor() {
        use crate::caller::RecordsOriginOfProcess;
        use crate::store::ReadsFlowMemory;
        use crate::store::registration::RecordsRegistration;

        let world = VisitorWorld::registered(current_process_identity());
        let child = VisitorChild::spawned();
        let peer = child.process();
        assert_eq!(
            world
                .nexus
                .nexus
                .store
                .visitor_of_process(&peer, crate::store::SEEDED_ANCESTRY_LIMIT as usize)
                .unwrap(),
            Some(world.id.clone())
        );
        assert_eq!(
            world.authority_of(&peer),
            crate::caller::ProcessAuthority::Sending(world.address.clone())
        );
        assert_eq!(
            world.sender_of(&peer),
            signal_flow::SentBy::Sender(world.address.clone())
        );
        // The proven process itself is the nearest ancestor.
        let proven = FlowStore::process_identity_for_pid(std::process::id()).unwrap();
        assert_eq!(
            world.authority_of(&proven),
            crate::caller::ProcessAuthority::Sending(world.address.clone())
        );
        // A Launch or Refresh names its origin from a Bound caller only.
        assert_eq!(
            world.nexus.nexus.origin_of_process(Some(&peer)),
            Origin::Unbound
        );
    }

    #[test]
    fn a_visitor_withdrawn_or_unverified_leaves_its_descendants_unbound() {
        use crate::registering::RegistrationPresence;
        use crate::store::registration::WithdrawsLocalRegistration;

        let unverified = VisitorWorld::registered(current_process_identity());
        let child = VisitorChild::spawned();
        let peer = child.process();
        assert_eq!(
            unverified.sender_of(&peer),
            signal_flow::SentBy::Sender(unverified.address.clone())
        );
        // Its link no longer names the stamped foreign link: Unverified.
        fs::remove_file(&unverified.link).unwrap();
        assert_eq!(
            unverified.authority_of(&peer),
            crate::caller::ProcessAuthority::Unbound
        );
        assert_eq!(unverified.sender_of(&peer), signal_flow::SentBy::Unbound);

        let withdrawn = VisitorWorld::registered(current_process_identity());
        assert_eq!(
            withdrawn
                .nexus
                .nexus
                .store
                .withdraw_if_foreign(&withdrawn.address, |_| Ok(RegistrationPresence::Foreign))
                .unwrap(),
            RegistrationPresence::Foreign
        );
        assert_eq!(
            withdrawn.authority_of(&peer),
            crate::caller::ProcessAuthority::Unbound
        );
        assert_eq!(withdrawn.sender_of(&peer), signal_flow::SentBy::Unbound);
    }

    #[test]
    fn a_process_that_is_not_a_descendant_of_a_visitors_proven_process_is_unbound() {
        use crate::store::ReadsFlowMemory;
        use crate::store::registration::RecordsRegistration;

        let visiting = VisitorChild::spawned();
        let world = VisitorWorld::registered(visiting.identity());
        let sibling = VisitorChild::spawned();
        let peer = sibling.process();
        assert_eq!(
            world
                .nexus
                .nexus
                .store
                .visitor_of_process(&peer, crate::store::SEEDED_ANCESTRY_LIMIT as usize)
                .unwrap(),
            None
        );
        assert_eq!(
            world.authority_of(&peer),
            crate::caller::ProcessAuthority::Unbound
        );
        assert_eq!(world.sender_of(&peer), signal_flow::SentBy::Unbound);
        // The test process is the visitor's parent, not its descendant.
        let parent = FlowStore::process_identity_for_pid(std::process::id()).unwrap();
        assert_eq!(
            world.authority_of(&parent),
            crate::caller::ProcessAuthority::Unbound
        );
    }

    #[test]
    fn an_ancestor_of_the_visitors_pid_under_another_start_token_does_not_count() {
        use crate::store::registration::{RecordsRegistration, SeedsVisitorStartToken};

        let world = VisitorWorld::registered(current_process_identity());
        let child = VisitorChild::spawned();
        let peer = child.process();
        let started = current_process_identity().process_start_token.0;
        world
            .nexus
            .nexus
            .store
            .seed_visitor_start_token(&world.id.0, &format!("{started}0"));
        assert_eq!(
            world
                .nexus
                .nexus
                .store
                .visitor_of_process(&peer, crate::store::SEEDED_ANCESTRY_LIMIT as usize)
                .unwrap(),
            None
        );
        assert_eq!(
            world.authority_of(&peer),
            crate::caller::ProcessAuthority::Unbound
        );
        assert_eq!(world.sender_of(&peer), signal_flow::SentBy::Unbound);
    }

    #[test]
    fn meta_bind_existing_atomically_adopts_one_verified_seat() {
        let fixture = NexusFixture::new();
        let socket_path = fixture.directory.path().join("herdr.sock");
        let _listener = UnixListener::bind(&socket_path).expect("live Herdr fixture socket");
        let container = flow_container(&socket_path);
        let mut accepted = existing_binding("a001", "pane-1");
        accepted.native_session_id =
            signal_flow::NativeSessionId("01a0b22c-e24f-7452-9940-64490878680f".into());
        let address = signal_flow::Address {
            aspect: Aspect::Mind,
            topic: flow_ethos::Topic("message".into()),
            model: Model::Sol,
        };

        let response = with_bound_world(&fixture, &[&accepted.clone()], || {
            fixture.nexus.dispatch_meta_from(
                meta_signal_flow::Input::MetaBindExisting(meta_signal_flow::MetaBindExisting {
                    flow_container: container.clone(),
                    address: address.clone(),
                    flow_binding: accepted,
                }),
                Some(adoption_resolver()),
            )
        });
        let bound = match response {
            meta_signal_flow::Output::BoundExisting(bound) => bound,
            other => panic!("valid container returned {other:?}"),
        };
        assert_eq!(bound.flow_container, container);
        assert!(matches!(
            &bound.flow_binding_result,
            meta_signal_flow::FlowBindingResult::Bound(binding)
                if binding.flow_id.0 == "a001"
                    && binding.flow_lifecycle
                        == meta_signal_flow::FlowLifecycle::AdoptedActive
        ));

        let Output::RecipientResolved(node) = fixture.nexus.dispatch(Input::ResolveRecipient(
            signal_flow::RecipientResolutionRequest(flow_ethos::FlowId("a001".into())),
        )) else {
            panic!("accepted existing flow must resolve")
        };
        assert_eq!(node.flow_lifecycle, FlowLifecycle::Active);
        assert_eq!(node.origin, Origin::Unbound);
        assert!(matches!(
            fixture.nexus.dispatch(Input::ResolveRecipient(
                signal_flow::RecipientResolutionRequest(flow_ethos::FlowId(
                    "field-ambiguous".into()
                ))
            )),
            Output::RecipientResolutionRejected(
                signal_flow::RecipientResolutionRejection::UnknownFlow
            )
        ));
    }

    #[test]
    fn meta_bind_existing_rejects_unverified_container_without_store_effects() {
        let fixture = NexusFixture::new();
        let socket_path = fixture.directory.path().join("herdr.sock");
        let _listener = UnixListener::bind(&socket_path).expect("live Herdr fixture socket");
        let mut container = flow_container(&socket_path);
        container.process_identity.process_start_token =
            meta_signal_flow::ProcessStartToken("stale".into());

        assert_eq!(
            fixture
                .nexus
                .dispatch_meta(meta_signal_flow::Input::MetaBindExisting(
                    meta_signal_flow::MetaBindExisting {
                        flow_container: container,
                        address: signal_flow::Address {
                            aspect: Aspect::Mind,
                            topic: flow_ethos::Topic("message".into()),
                            model: Model::Sol,
                        },
                        flow_binding: existing_binding("a002", "pane-1"),
                    }
                ),),
            meta_signal_flow::Output::BindExistingRejected(
                meta_signal_flow::BindExistingRejection::ContainerIdentityMismatch
            )
        );
        assert!(matches!(
            fixture.nexus.dispatch(Input::ResolveRecipient(
                signal_flow::RecipientResolutionRequest(flow_ethos::FlowId("a002".into()))
            )),
            Output::RecipientResolutionRejected(
                signal_flow::RecipientResolutionRejection::UnknownFlow
            )
        ));
    }

    /// MetaBindExisting is taken from any peer: one naming another owner
    /// than the container's binds the verified seat all the same.
    #[test]
    fn meta_bind_existing_is_taken_from_any_peer() {
        let fixture = NexusFixture::new();
        let socket_path = fixture.directory.path().join("herdr-owner.sock");
        let _listener = UnixListener::bind(&socket_path).expect("live Herdr fixture socket");
        let binding = existing_binding("a003", "pane-1");
        let address = signal_flow::Address {
            aspect: Aspect::Mind,
            topic: flow_ethos::Topic("message".into()),
            model: Model::Sol,
        };
        let response = with_bound_world(&fixture, &[&binding], || {
            fixture.nexus.dispatch_meta_from(
                meta_signal_flow::Input::MetaBindExisting(meta_signal_flow::MetaBindExisting {
                    flow_container: flow_container(&socket_path),
                    address,
                    flow_binding: binding.clone(),
                }),
                Some(meta_signal_flow::ResolverIdentity {
                    process_identity: current_process_identity(),
                    flow_id_option: Some(flow_ethos::FlowId("different-owner".into())),
                }),
            )
        });
        assert!(
            matches!(
                &response,
                meta_signal_flow::Output::BoundExisting(meta_signal_flow::BoundExisting {
                    flow_binding_result: meta_signal_flow::FlowBindingResult::Bound(_),
                    ..
                })
            ),
            "{response:?}"
        );
        assert!(matches!(
            fixture.nexus.dispatch(Input::ResolveRecipient(
                signal_flow::RecipientResolutionRequest(flow_ethos::FlowId("a003".into()))
            )),
            Output::RecipientResolved(_)
        ));
    }

    #[test]
    fn native_claim_compares_the_canonical_identity_of_a_uuid_session() {
        let fixture = NexusFixture::new();
        let socket_path = fixture.directory.path().join("herdr-canonical-id.sock");
        let _listener = UnixListener::bind(&socket_path).expect("live Herdr fixture socket");
        let binding = existing_binding("a008", "pane-1");
        let response = with_bound_world(&fixture, &[&binding], || {
            let claim = fixture.directory.path().join("flows/.a008.flow-id");
            fs::write(
                claim,
                "version=1\nharness=codex\nidentity=ffffffffffffffffffffffffffffffff\nalias=a008\n",
            )
            .expect("mismatched canonical claim written");
            fixture.nexus.dispatch_meta_from(
                meta_signal_flow::Input::MetaBindExisting(meta_signal_flow::MetaBindExisting {
                    flow_container: flow_container(&socket_path),
                    address: signal_flow::Address {
                        aspect: Aspect::Mind,
                        topic: flow_ethos::Topic("core".into()),
                        model: Model::Sol,
                    },
                    flow_binding: binding.clone(),
                }),
                Some(adoption_resolver()),
            )
        });
        assert!(matches!(
            response,
            meta_signal_flow::Output::BoundExisting(meta_signal_flow::BoundExisting {
                flow_binding_result: meta_signal_flow::FlowBindingResult::Refused(
                    meta_signal_flow::RefusedFlowBinding {
                        flow_binding_refusal_reason:
                            meta_signal_flow::FlowBindingRefusalReason::NativeIdentityMismatch,
                        ..
                    }
                ),
                ..
            })
        ));
        let accepted = existing_binding("a009", "pane-2");
        let accepted = meta_signal_flow::FlowBinding {
            native_session_id: signal_flow::NativeSessionId(
                "01a0b22c-e24f-7452-9940-64490878680f".into(),
            ),
            ..accepted
        };
        let response = with_bound_world(&fixture, &[&accepted], || {
            fixture.nexus.dispatch_meta_from(
                meta_signal_flow::Input::MetaBindExisting(meta_signal_flow::MetaBindExisting {
                    flow_container: flow_container(&socket_path),
                    address: signal_flow::Address {
                        aspect: Aspect::Mind,
                        topic: flow_ethos::Topic("core".into()),
                        model: Model::Sol,
                    },
                    flow_binding: accepted.clone(),
                }),
                Some(adoption_resolver()),
            )
        });
        assert!(matches!(
            response,
            meta_signal_flow::Output::BoundExisting(meta_signal_flow::BoundExisting {
                flow_binding_result: meta_signal_flow::FlowBindingResult::Bound(_),
                ..
            })
        ));
    }

    #[test]
    fn adoption_of_a_historical_owner_without_process_proof_refuses_without_touching_queue() {
        use crate::store::ManagesMetaflowState;
        use crate::store::metaflow::SeedsMetaflow;
        let fixture = NexusFixture::new();
        let address = signal_flow::Address {
            aspect: Aspect::Mind,
            topic: flow_ethos::Topic("message".into()),
            model: Model::Sol,
        };
        let mut previous = fixture.node();
        previous.flow_id = flow_ethos::FlowId("historical-owner".into());
        previous.session_id = signal_flow::SessionId("historical-session".into());
        previous.flow_lifecycle = FlowLifecycle::Active;
        let previous_role = CallerIdentity {
            flow_id: previous.flow_id.clone(),
            aspect: Aspect::Mind,
            model_name: flow_ethos::ModelName("gpt-sol".into()),
        };
        fixture
            .nexus
            .store
            .register_flow_in_role(previous, previous_role)
            .expect("legacy owner row persists without native proof");
        let original = flow_ethos::Metaflow {
            address: address.clone(),
            state: flow_ethos::State::Awake(flow_ethos::FlowId("historical-owner".into())),
            past: flow_ethos::Past(vec![]),
            queue: flow_ethos::Queue(vec![signal_flow::QueueEntry {
                delivery_id: flow_ethos::DeliveryId(101),
                request_id: flow_ethos::RequestId("test".into()),
                sent_by: signal_flow::SentBy::Sender(signal_flow::Address {
                    aspect: Aspect::Field,
                    topic: flow_ethos::Topic("core".into()),
                    model: Model::Luna,
                }),
                delivery: flow_ethos::Delivery::Queue,
                message: signal_flow::Message::Soft(signal_flow::Request::Order(
                    "leave queued".into(),
                )),
            }]),
        };
        fixture.nexus.store.seed_metaflow(original.clone());

        let socket_path = fixture.directory.path().join("herdr-unknown-owner.sock");
        let _listener = UnixListener::bind(&socket_path).expect("live Herdr fixture socket");
        let binding = existing_binding("a004", "pane-1");
        let response = with_bound_world(&fixture, &[&binding], || {
            fixture.nexus.dispatch_meta_from(
                meta_signal_flow::Input::MetaBindExisting(meta_signal_flow::MetaBindExisting {
                    flow_container: flow_container(&socket_path),
                    address: address.clone(),
                    flow_binding: binding.clone(),
                }),
                Some(adoption_resolver()),
            )
        });
        assert!(matches!(
            response,
            meta_signal_flow::Output::BoundExisting(meta_signal_flow::BoundExisting {
                flow_binding_result: meta_signal_flow::FlowBindingResult::Refused(
                    meta_signal_flow::RefusedFlowBinding {
                        flow_binding_refusal_reason:
                            meta_signal_flow::FlowBindingRefusalReason::AddressOwnerUnknown,
                        ..
                    }
                ),
                ..
            })
        ));
        assert_eq!(
            fixture.nexus.store.list_metaflows().unwrap(),
            vec![original]
        );
        assert!(matches!(
            fixture.nexus.dispatch(Input::ResolveRecipient(
                signal_flow::RecipientResolutionRequest(flow_ethos::FlowId("a004".into()))
            )),
            Output::RecipientResolutionRejected(
                signal_flow::RecipientResolutionRejection::UnknownFlow
            )
        ));
    }

    #[test]
    fn same_verified_owner_can_refresh_without_changing_queued_logical_work() {
        use crate::store::ManagesMetaflowState;
        use crate::store::metaflow::SeedsMetaflow;
        let fixture = NexusFixture::new();
        let binding = existing_binding("a001", "pane-1");
        let address = signal_flow::Address {
            aspect: binding.aspect.clone(),
            topic: flow_ethos::Topic("core".into()),
            model: Model::Sol,
        };
        let original_queue = vec![signal_flow::QueueEntry {
            delivery_id: flow_ethos::DeliveryId(101),
            request_id: flow_ethos::RequestId("test".into()),
            sent_by: signal_flow::SentBy::Sender(signal_flow::Address {
                aspect: Aspect::Field,
                topic: flow_ethos::Topic("core".into()),
                model: Model::Luna,
            }),
            delivery: flow_ethos::Delivery::Queue,
            message: signal_flow::Message::Soft(signal_flow::Request::Order("leave queued".into())),
        }];
        fixture.nexus.store.seed_metaflow(flow_ethos::Metaflow {
            address,
            state: flow_ethos::State::Asleep,
            past: flow_ethos::Past(vec![]),
            queue: flow_ethos::Queue(original_queue.clone()),
        });
        let first = rebind(&fixture, binding.clone());
        let second = rebind(&fixture, binding);
        assert!(
            matches!(&first, meta_signal_flow::FlowBindingResult::Bound(_)),
            "{first:?}"
        );
        assert!(
            matches!(&second, meta_signal_flow::FlowBindingResult::Bound(_)),
            "{second:?}"
        );
        assert_eq!(
            fixture.nexus.store.list_metaflows().unwrap()[0].queue,
            flow_ethos::Queue(original_queue)
        );
    }

    #[test]
    fn adoption_refuses_a_different_live_address_owner_without_mutation() {
        use crate::store::ManagesMetaflowState;
        let fixture = NexusFixture::new();
        let socket_path = fixture.directory.path().join("herdr-live-owner.sock");
        let _listener = UnixListener::bind(&socket_path).expect("live Herdr fixture socket");
        let address = signal_flow::Address {
            aspect: Aspect::Mind,
            topic: flow_ethos::Topic("core".into()),
            model: Model::Sol,
        };
        let incumbent = existing_binding("a005", "pane-incumbent");
        let incumbent_result = with_bound_world(&fixture, &[&incumbent], || {
            fixture.nexus.dispatch_meta_from(
                meta_signal_flow::Input::MetaBindExisting(meta_signal_flow::MetaBindExisting {
                    flow_container: flow_container(&socket_path),
                    address: address.clone(),
                    flow_binding: incumbent.clone(),
                }),
                Some(adoption_resolver()),
            )
        });
        assert!(matches!(
            incumbent_result,
            meta_signal_flow::Output::BoundExisting(meta_signal_flow::BoundExisting {
                flow_binding_result: meta_signal_flow::FlowBindingResult::Bound(_),
                ..
            })
        ));
        let original = fixture.nexus.store.list_metaflows().unwrap();

        let challenger = existing_binding("a006", "pane-challenger");
        let response = with_bound_world(&fixture, &[&challenger], || {
            fixture.nexus.dispatch_meta_from(
                meta_signal_flow::Input::MetaBindExisting(meta_signal_flow::MetaBindExisting {
                    flow_container: flow_container(&socket_path),
                    address: address.clone(),
                    flow_binding: challenger.clone(),
                }),
                Some(adoption_resolver()),
            )
        });
        assert!(matches!(
            response,
            meta_signal_flow::Output::BoundExisting(meta_signal_flow::BoundExisting {
                flow_binding_result: meta_signal_flow::FlowBindingResult::Refused(
                    meta_signal_flow::RefusedFlowBinding {
                        flow_binding_refusal_reason:
                            meta_signal_flow::FlowBindingRefusalReason::AddressOwnerLive,
                        ..
                    }
                ),
                ..
            })
        ));
        assert_eq!(fixture.nexus.store.list_metaflows().unwrap(), original);
        assert!(matches!(
            fixture.nexus.dispatch(Input::ResolveRecipient(
                signal_flow::RecipientResolutionRequest(flow_ethos::FlowId("a006".into()))
            )),
            Output::RecipientResolutionRejected(
                signal_flow::RecipientResolutionRejection::UnknownFlow
            )
        ));
    }

    /// A binding is refused RoleMismatch, writing nothing, when its seat's
    /// identity does not match its Address: its model is not the native
    /// model configured for the Address's Model, or its aspect is not the
    /// Address's. No power or rank is read.
    #[test]
    fn adoption_refuses_an_address_whose_role_does_not_match_without_partial_rows() {
        use crate::store::ManagesMetaflowState;
        for (case, address) in [
            (
                "the binding's model is not the one configured for Astra",
                signal_flow::Address {
                    aspect: Aspect::Mind,
                    topic: flow_ethos::Topic("message".into()),
                    model: Model::Astra,
                },
            ),
            (
                "the binding's aspect is not the Address's",
                signal_flow::Address {
                    aspect: Aspect::Field,
                    topic: flow_ethos::Topic("message".into()),
                    model: Model::Sol,
                },
            ),
        ] {
            let fixture = NexusFixture::new();
            configure_existing_binding_model(&fixture);
            let socket_path = fixture.directory.path().join("herdr-role-mismatch.sock");
            let _listener = UnixListener::bind(&socket_path).expect("live Herdr fixture socket");
            let binding = existing_binding("a007", "pane-1");
            let response = with_bound_world(&fixture, &[&binding], || {
                fixture.nexus.dispatch_meta_from(
                    meta_signal_flow::Input::MetaBindExisting(meta_signal_flow::MetaBindExisting {
                        flow_container: flow_container(&socket_path),
                        address,
                        flow_binding: binding.clone(),
                    }),
                    Some(adoption_resolver()),
                )
            });
            assert!(
                matches!(
                    response,
                    meta_signal_flow::Output::BoundExisting(meta_signal_flow::BoundExisting {
                        flow_binding_result: meta_signal_flow::FlowBindingResult::Refused(
                            meta_signal_flow::RefusedFlowBinding {
                                flow_binding_refusal_reason:
                                    meta_signal_flow::FlowBindingRefusalReason::RoleMismatch,
                                ..
                            }
                        ),
                        ..
                    })
                ),
                "{case}: {response:?}"
            );
            assert!(matches!(
                fixture.nexus.dispatch(Input::ResolveRecipient(
                    signal_flow::RecipientResolutionRequest(flow_ethos::FlowId("a007".into()))
                )),
                Output::RecipientResolutionRejected(
                    signal_flow::RecipientResolutionRejection::UnknownFlow
                )
            ));
            assert!(
                fixture.nexus.store.list_metaflows().unwrap().is_empty(),
                "{case}"
            );
        }
    }

    /// A Codex pane as Herdr 0.8.2 reports a rested imported Codex flow: done,
    /// with no `interactive_ready` key (the live 26c50c, 2026-09-25).
    fn rested_imported_codex_agent() -> serde_json::Value {
        serde_json::json!({
            "agent":"codex", "agent_status":"done", "name":"agent-w1:p3",
            "pane_id":"w1:p3", "terminal_id":"terminal-w1:p3"
        })
    }

    /// Herdr omits `name` for a pane it was never given one for. The label
    /// is not part of the binding and is no part of the presentation either:
    /// a nameless recipient seen reacting is Presented, as any other is.
    /// Grading through `current_route`, which re-reads the name, settled
    /// every such delivery Uncertain.
    fn nameless_rested_codex_agent() -> serde_json::Value {
        let mut agent = rested_imported_codex_agent();
        agent.as_object_mut().expect("agent object").remove("name");
        agent
    }

    #[test]
    fn a_nameless_recipient_seen_reacting_is_presented() {
        let fixture = NexusFixture::new();
        let operation_log = fixture.accept_pane_operations(
            vec![nameless_rested_codex_agent()],
            PromptFixture::Prompted("w1:p3"),
        );
        bind_existing_caller(&fixture, "908786", "w1:p3");
        fixture.native_activity("908786", crate::generated::memory::SeatActivity::Resting);

        assert_eq!(
            fixture.send("bare prompt"),
            Sent::Graded(meta_signal_flow::DeliveryGrade::Presented)
        );
        assert_eq!(prompts(&operation_log), vec![OBSERVED_PROMPT.to_owned()]);
    }

    fn resolved(fixture: &NexusFixture) -> FlowNode {
        let Output::RecipientResolved(node) = fixture.nexus.dispatch(Input::ResolveRecipient(
            signal_flow::RecipientResolutionRequest(flow_ethos::FlowId("908786".into())),
        )) else {
            panic!("an imported flow must resolve")
        };
        node
    }

    fn listed(fixture: &NexusFixture) -> FlowNode {
        use crate::store::ReadsFlowRows as _;
        let rows = fixture.nexus.store.flow_nodes().expect("Flow rows read");
        assert_eq!(rows.len(), 1);
        fixture.nexus.reconciled_node(rows[0].clone())
    }

    // The fixture's Codex endpoints name sockets that do not exist: an
    // imported Codex flow is routed through its Herdr pane alone, and its
    // endpoint stays a separate fact that neither gates nor changes.
    #[test]
    fn an_imported_codex_flow_is_sent_through_its_pane_without_an_endpoint() {
        let fixture = NexusFixture::new();
        let operation_log = fixture.accept_pane_operations(
            vec![rested_imported_codex_agent()],
            PromptFixture::Prompted("w1:p3"),
        );
        bind_existing_caller(&fixture, "908786", "w1:p3");
        fixture.native_activity("908786", crate::generated::memory::SeatActivity::Resting);

        let node = resolved(&fixture);
        assert_eq!(node.endpoint_selection, EndpointSelection::Unavailable);
        assert_eq!(
            node.herdr_route_selection,
            HerdrRouteSelection::Available(HerdrRoute {
                herdr_session_name: signal_flow::HerdrSessionName("messaging-build".into()),
                herdr_agent_name: signal_flow::HerdrAgentName("agent-w1:p3".into()),
                herdr_pane_id: signal_flow::HerdrPaneId("w1:p3".into()),
                herdr_terminal_id: signal_flow::HerdrTerminalId("terminal-w1:p3".into()),
            })
        );
        assert_eq!(node.flow_lifecycle, FlowLifecycle::Active);

        assert_eq!(
            fixture.send("bare prompt"),
            Sent::Graded(meta_signal_flow::DeliveryGrade::Presented)
        );
        assert_eq!(
            fixture.typed().as_deref(),
            Some(rendered("bare prompt").as_str())
        );
        assert_eq!(prompts(&operation_log), vec![OBSERVED_PROMPT.to_owned()]);
        let after = listed(&fixture);
        assert_eq!(after.flow_lifecycle, FlowLifecycle::Active);
        assert_eq!(after.endpoint_selection, EndpointSelection::Unavailable);
    }

    #[test]
    fn an_imported_codex_flow_whose_pane_is_gone_is_refused_before_typing() {
        use crate::store::current_seat::RecordsCurrentSeats;
        let fixture = NexusFixture::new();
        let operation_log =
            fixture.accept_pane_operations(vec![], PromptFixture::Prompted("w1:p3"));
        bind_existing_caller(&fixture, "908786", "w1:p3");

        fixture
            .nexus
            .store
            .record_observation(
                "908786",
                Some(crate::generated::memory::SeatStanding::Alive(
                    crate::generated::memory::SeatActivity::Working,
                )),
            )
            .unwrap();
        let before = fixture.stored_lifecycle();
        let node = resolved(&fixture);
        assert_eq!(node.herdr_route_selection, HerdrRouteSelection::Unavailable);
        assert_eq!(
            fixture.send("bare prompt"),
            Sent::Refused(meta_signal_flow::DeliveryRejection::RouteUnavailable)
        );
        assert_eq!(fixture.typed(), None);
        assert!(prompts(&operation_log).is_empty());
        assert_eq!(fixture.stored_lifecycle(), before);
        assert_eq!(fixture.only_lifecycle(), FlowLifecycle::Active);
    }

    fn rebind(
        fixture: &NexusFixture,
        binding: meta_signal_flow::FlowBinding,
    ) -> meta_signal_flow::FlowBindingResult {
        rebind_against(fixture, binding.clone(), binding)
    }

    fn rebind_against(
        fixture: &NexusFixture,
        binding: meta_signal_flow::FlowBinding,
        witnessed_binding: meta_signal_flow::FlowBinding,
    ) -> meta_signal_flow::FlowBindingResult {
        let socket_path = fixture.directory.path().join("herdr-rebind.sock");
        let _ = fs::remove_file(&socket_path);
        let _listener = UnixListener::bind(&socket_path).expect("live Herdr fixture socket");
        let meta_signal_flow::Output::BoundExisting(bound) =
            with_bound_world(fixture, &[&witnessed_binding], || {
                fixture.nexus.dispatch_meta_from(
                    meta_signal_flow::Input::MetaBindExisting(meta_signal_flow::MetaBindExisting {
                        flow_container: flow_container(&socket_path),
                        address: signal_flow::Address {
                            aspect: binding.aspect.clone(),
                            topic: flow_ethos::Topic("core".into()),
                            model: signal_flow::Model::Sol,
                        },
                        flow_binding: binding,
                    }),
                    Some(adoption_resolver()),
                )
            })
        else {
            panic!("a live container answers per binding")
        };
        bound.flow_binding_result
    }

    /// The exact binding of the registered 908786 row (a RegisterFlow row,
    /// Active and roleless, as 5f38bc is live).
    fn binding_of_registered_row(fixture: &NexusFixture) -> meta_signal_flow::FlowBinding {
        let mut binding = existing_binding("908786", "w1:p3");
        binding.native_session_id = signal_flow::NativeSessionId(fixture.node().session_id.0);
        binding.herdr_terminal_id = signal_flow::HerdrTerminalId("term_65bb7f87270cb3".into());
        binding.herdr_agent_name = signal_flow::HerdrAgentName("psyche-mind-astra".into());
        binding
    }

    fn duplicate(flow_binding_result: &meta_signal_flow::FlowBindingResult) -> bool {
        matches!(
            flow_binding_result,
            meta_signal_flow::FlowBindingResult::Refused(refused)
                if refused.flow_binding_refusal_reason
                    == meta_signal_flow::FlowBindingRefusalReason::DuplicateFlowId
        )
    }

    #[test]
    fn a_matching_binding_of_a_flow_already_held_asserts_only_its_role() {
        use crate::store::{ReadsFlowRoles, ReadsFlowRows};
        let fixture = NexusFixture::new();
        fixture.set_agents(vec![fixture.current_agent()]);
        fixture.register_with(FlowLifecycle::Active);
        let before = fixture.nexus.store.flow_nodes().expect("Flow rows read");
        assert_eq!(fixture.nexus.store.role("908786").expect("role read"), None);

        let role = CallerIdentity {
            flow_id: flow_ethos::FlowId("908786".into()),
            aspect: Aspect::Mind,
            model_name: flow_ethos::ModelName("gpt-sol".into()),
        };
        for _ in 0..2 {
            let result = rebind(&fixture, binding_of_registered_row(&fixture));
            assert!(
                matches!(
                    &result,
                    meta_signal_flow::FlowBindingResult::Bound(bound) if bound.flow_id.0 == "908786"
                ),
                "{result:?}"
            );
            assert_eq!(
                fixture.nexus.store.role("908786").expect("role read"),
                Some(role.clone())
            );
            assert_eq!(
                fixture.nexus.store.flow_nodes().expect("Flow rows read"),
                before
            );
        }
    }

    #[test]
    fn a_differing_binding_of_a_flow_already_held_is_refused_and_writes_nothing() {
        use crate::store::ReadsFlowRoles;
        let fixture = NexusFixture::new();
        fixture.set_agents(vec![fixture.current_agent()]);
        fixture.register_with(FlowLifecycle::Active);
        let before = listed(&fixture);

        let mut other_terminal = binding_of_registered_row(&fixture);
        other_terminal.herdr_terminal_id = signal_flow::HerdrTerminalId("term_reused".into());
        let mut other_pane = binding_of_registered_row(&fixture);
        other_pane.herdr_pane_id = signal_flow::HerdrPaneId("w1:p4".into());
        let mut other_thread = binding_of_registered_row(&fixture);
        other_thread.native_session_id = signal_flow::NativeSessionId("another-thread".into());
        let mut other_harness = binding_of_registered_row(&fixture);
        other_harness.harness_kind = HarnessKind::Claude;
        for binding in [other_terminal, other_pane, other_thread, other_harness] {
            let result = rebind_against(&fixture, binding, binding_of_registered_row(&fixture));
            assert!(
                matches!(result, meta_signal_flow::FlowBindingResult::Refused(_)),
                "{result:?}"
            );
            assert_eq!(fixture.nexus.store.role("908786").expect("role read"), None);
            assert_eq!(listed(&fixture), before);
        }

        // A role once recorded is not replaced by a different one.
        assert!(!duplicate(&rebind(
            &fixture,
            binding_of_registered_row(&fixture)
        )));
        let mut other_role = binding_of_registered_row(&fixture);
        other_role.model_name = flow_ethos::ModelName("gpt-astra".into());
        let refused_role = rebind(&fixture, other_role);
        assert!(
            matches!(
                &refused_role,
                meta_signal_flow::FlowBindingResult::Refused(
                    meta_signal_flow::RefusedFlowBinding {
                        flow_binding_refusal_reason:
                            meta_signal_flow::FlowBindingRefusalReason::RoleMismatch,
                        ..
                    }
                )
            ),
            "{refused_role:?}"
        );
        assert_eq!(
            fixture
                .nexus
                .store
                .role("908786")
                .expect("role read")
                .map(|role| role.model_name),
            Some(flow_ethos::ModelName("gpt-sol".to_owned()))
        );
        assert_eq!(listed(&fixture), before);
    }

    /// A missing transport removes the route but cannot end the harness.
    #[test]
    fn a_native_live_flow_keeps_its_lifecycle_when_its_pane_leaves_herdr() {
        use crate::store::ReadsFlowRows;
        let fixture = NexusFixture::new();
        fixture.set_agents(vec![fixture.current_agent()]);
        fixture.register_with(FlowLifecycle::Active);
        fixture.set_agents(vec![]);
        let rows = fixture
            .nexus
            .reconciled(fixture.nexus.store.flow_nodes().unwrap());
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].flow_lifecycle, FlowLifecycle::Active);
        assert_eq!(
            rows[0].herdr_route_selection,
            HerdrRouteSelection::Unavailable
        );
        assert_eq!(rows[0].endpoint_selection, EndpointSelection::Unavailable);
        assert_eq!(rows[0].origin, fixture.node().origin);
        assert_eq!(
            fixture.send("unrouted"),
            Sent::Refused(meta_signal_flow::DeliveryRejection::RouteUnavailable)
        );
        assert_eq!(fixture.stored_lifecycle(), FlowLifecycle::Active);
        assert!(fixture.typed().is_none());
    }

    #[test]
    fn a_pending_row_without_native_evidence_cannot_deliver_even_with_a_pane() {
        let fixture = NexusFixture::new();
        fixture.set_agents(vec![fixture.current_agent()]);
        fixture.register_with(FlowLifecycle::Pending);
        assert_eq!(
            fixture.send("unobserved"),
            Sent::Refused(meta_signal_flow::DeliveryRejection::Unconfirmed)
        );
        assert_eq!(fixture.only_lifecycle(), FlowLifecycle::Pending);
        assert!(fixture.typed().is_none());
    }

    /// A Herdr that cannot be read never retires a flow: the pane's fate is
    /// unknown, so the row is answered as it stands.
    #[test]
    fn an_unreadable_herdr_leaves_a_listed_flow_as_it_stands() {
        let fixture = NexusFixture::new();
        fixture.set_agents(vec![fixture.current_agent()]);
        assert!(matches!(
            fixture
                .nexus
                .dispatch_meta(meta_signal_flow::Input::RegisterFlow(fixture.node())),
            meta_signal_flow::Output::FlowRegistered(_)
        ));
        FixtureExecutable {
            path: fixture.snapshot_program.clone(),
        }
        .install("#!/bin/sh\necho 'herdr: server unreachable' >&2\nexit 1\n");

        assert_eq!(fixture.only_lifecycle(), FlowLifecycle::Active);
    }

    #[test]
    fn a_pending_row_with_a_native_live_record_is_listed_active_without_writing() {
        use crate::store::current_seat::RecordsCurrentSeats;
        let fixture = NexusFixture::new();
        fixture.set_agents(vec![fixture.current_agent()]);
        fixture.register_with(FlowLifecycle::Pending);
        assert_eq!(fixture.only_lifecycle(), FlowLifecycle::Pending);
        fixture
            .nexus
            .store
            .record_observation(
                "908786",
                Some(crate::generated::memory::SeatStanding::Alive(
                    crate::generated::memory::SeatActivity::Working,
                )),
            )
            .unwrap();
        assert_eq!(fixture.only_lifecycle(), FlowLifecycle::Active);
        assert_eq!(fixture.stored_lifecycle(), FlowLifecycle::Pending);
    }

    /// Flow had no way to retire a flow at all, so a seat retired elsewhere
    /// stayed listed as if it were launchable. Retire is privileged, keeps the
    /// row and its history, and takes the flow out of receiving. It is the
    /// only thing that produces Retired: no observation ever does.
    #[test]
    fn an_operation_is_answered_by_its_own_outcome() {
        use crate::generated::operation::{Failed_Data, Operation, Outcome, Record_Data};
        use crate::performing::Performs;
        let fixture = NexusFixture::new();
        fixture.set_agents(vec![fixture.current_agent()]);
        fixture.register_with(FlowLifecycle::Active);

        // A record of a flow the store does not hold is refused, not made.
        assert_eq!(
            fixture
                .nexus
                .perform(Operation::Record(Record_Data::Stopped(flow_ethos::FlowId(
                    "unknown".into()
                )))),
            Outcome::Failed(Failed_Data::StoreRefused)
        );
        // Confirming a launch the store never bound does not start it.
        assert_eq!(
            fixture
                .nexus
                .perform(Operation::Confirm(flow_ethos::FlowId("unknown".into()))),
            Outcome::Failed(Failed_Data::Unstarted)
        );
        // A witnessed exit of a live flow is recorded, and the row says so.
        assert_eq!(
            fixture
                .nexus
                .perform(Operation::Record(Record_Data::Exited(flow_ethos::FlowId(
                    "908786".into()
                )))),
            Outcome::Recorded
        );
        assert_eq!(fixture.stored_lifecycle(), FlowLifecycle::Exited);
        // An exit is recorded once: the flow is no longer live.
        assert_eq!(
            fixture
                .nexus
                .perform(Operation::Record(Record_Data::Exited(flow_ethos::FlowId(
                    "908786".into()
                )))),
            Outcome::Failed(Failed_Data::StoreRefused)
        );
    }

    /// Ruling 12 of flow f1c841: a harness event reaches Flow as
    /// `Report.{ FlowId Event }`, recorded in the flow's Memory and answered
    /// Reported; a FlowId Flow does not hold is refused and never adopted.
    /// The owner reads the events back with ReadEvents.
    #[test]
    fn a_quiet_sender_observer_exits_on_peer_close_and_resume_reads_new_state() {
        use crate::store::logical_delivery::RecordsLogicalDeliveries;
        use crate::store::metaflow::SeedsMetaflow;

        let fixture = NexusFixture::new();
        let sender = signal_flow::Address {
            aspect: Aspect::Field,
            topic: flow_ethos::Topic("core".into()),
            model: Model::Luna,
        };
        let recipient = signal_flow::Address {
            aspect: Aspect::Mind,
            topic: flow_ethos::Topic("message".into()),
            model: Model::Sol,
        };
        fixture.nexus.store.seed_metaflow(flow_ethos::Metaflow {
            address: recipient.clone(),
            state: flow_ethos::State::Asleep,
            past: flow_ethos::Past(vec![]),
            queue: flow_ethos::Queue(vec![]),
        });

        let nexus = Arc::new(fixture.nexus);
        let (server, mut client) = UnixStream::pair().expect("observer socket pair");
        let connection = Connection {
            peer: server,
            process: None,
            entrance: crate::SignalEntrance::Direct,
        };
        let thread_nexus = Arc::clone(&nexus);
        let thread_sender = sender.clone();
        let observer = std::thread::spawn(move || {
            let mut connection = connection;
            connection.serve_sends(
                &thread_nexus,
                &crate::observe_sends::SendSelection::Sent(signal_flow::SentBy::Sender(
                    thread_sender,
                )),
                None,
            )
        });

        let Output::SendsObserved(initial) = client
            .read_response()
            .expect("initial subscription snapshot")
        else {
            panic!("subscription begins with its snapshot")
        };
        assert!(initial.faculty_delivery_snapshot_vector.is_empty());
        drop(client);
        let result = observer.join().expect("quiet observer exits after close");
        assert!(result.is_err(), "a closed subscription is not kept alive");

        let signal_flow::PrivateSendResponse::SendAccepted(accepted) = nexus
            .store
            .accept_logical_delivery(
                &recipient,
                signal_flow::SentBy::Sender(sender.clone()),
                flow_ethos::Delivery::Queue,
                signal_flow::Message::Soft(signal_flow::Request::Order(
                    "resume from durable state".into(),
                )),
                None,
            )
            .expect("logical send accepted after observer disconnect")
        else {
            panic!("queued admission has an acceptance cursor")
        };
        let resumed = nexus
            .store
            .read_logical_delivery_snapshots(&sender, Some(initial.delivery_cursor.0))
            .expect("resume reads changes after the last cursor");
        assert_eq!(resumed.delivery_cursor.0, accepted.delivery_id.0);
        assert_eq!(resumed.delivery_snapshot_vector.len(), 1);
        assert_eq!(
            resumed.delivery_snapshot_vector[0].delivery_id,
            accepted.delivery_id
        );
        assert_eq!(
            resumed.delivery_snapshot_vector[0].delivery_state,
            signal_flow::DeliveryState::Queued
        );
    }

    #[test]
    fn sender_observation_replays_archived_history_in_cursor_order_and_keeps_other_senders_private()
    {
        use crate::store::logical_delivery::RecordsLogicalDeliveries;
        use crate::store::metaflow::SeedsMetaflow;

        let fixture = NexusFixture::new();
        let sender = signal_flow::Address {
            aspect: Aspect::Field,
            topic: flow_ethos::Topic("observerA".into()),
            model: Model::Luna,
        };
        let other_sender = signal_flow::Address {
            aspect: Aspect::Field,
            topic: flow_ethos::Topic("observerB".into()),
            model: Model::Luna,
        };
        let recipient = signal_flow::Address {
            aspect: Aspect::Mind,
            topic: flow_ethos::Topic("message".into()),
            model: Model::Sol,
        };
        fixture.nexus.store.seed_metaflow(flow_ethos::Metaflow {
            address: recipient.clone(),
            state: flow_ethos::State::Asleep,
            past: flow_ethos::Past(vec![]),
            queue: flow_ethos::Queue(vec![]),
        });
        let admit = |sender: &signal_flow::Address, words: &str| {
            let signal_flow::PrivateSendResponse::SendAccepted(accepted) = fixture
                .nexus
                .store
                .accept_logical_delivery(
                    &recipient,
                    signal_flow::SentBy::Sender(sender.clone()),
                    flow_ethos::Delivery::Queue,
                    signal_flow::Message::Soft(signal_flow::Request::Notice(words.into())),
                    None,
                )
                .expect("logical send admits")
            else {
                panic!("queued admission has an acceptance cursor")
            };
            accepted
        };
        let archived = admit(&sender, "archive this sender's request");
        let other = admit(&other_sender, "another sender's request");
        fixture
            .nexus
            .store
            .transition_logical_delivery(
                &archived.delivery_id,
                signal_flow::DeliveryState::Delivered(signal_flow::NativeReceipt {
                    harness_kind: flow_ethos::HarnessKind::Codex,
                    native_session_id: signal_flow::NativeSessionId("recipient-session".into()),
                    native_prompt_id: signal_flow::NativePromptId("recipient-prompt".into()),
                }),
            )
            .expect("request ends");
        assert_eq!(
            fixture
                .nexus
                .store
                .archive_request(&archived.request_id.0)
                .expect("archive reads"),
            Ok(())
        );

        let current = fixture
            .nexus
            .store
            .read_logical_delivery_snapshots(&sender, None)
            .expect("cursorless opening reads");
        assert!(
            current.delivery_snapshot_vector.is_empty(),
            "an archived request is absent from the held-only opening"
        );
        let history = fixture
            .nexus
            .store
            .read_logical_delivery_snapshots(&sender, Some(0))
            .expect("sender history reads");
        assert_eq!(history.store_identity, current.store_identity);
        assert_eq!(history.delivery_cursor, current.delivery_cursor);
        assert_eq!(
            history
                .delivery_snapshot_vector
                .iter()
                .map(|snapshot| snapshot.delivery_state.clone())
                .collect::<Vec<_>>(),
            vec![
                signal_flow::DeliveryState::Queued,
                signal_flow::DeliveryState::Delivered(signal_flow::NativeReceipt {
                    harness_kind: flow_ethos::HarnessKind::Codex,
                    native_session_id: signal_flow::NativeSessionId("recipient-session".into()),
                    native_prompt_id: signal_flow::NativePromptId("recipient-prompt".into()),
                }),
                signal_flow::DeliveryState::Archived,
            ]
        );
        assert!(
            history
                .delivery_snapshot_vector
                .windows(2)
                .all(|pair| pair[0].delivery_cursor < pair[1].delivery_cursor)
        );
        assert!(
            history
                .delivery_snapshot_vector
                .iter()
                .all(|snapshot| snapshot.delivery_id == archived.delivery_id)
        );

        let other_opening = fixture
            .nexus
            .store
            .read_logical_delivery_snapshots(&other_sender, None)
            .expect("other sender opening reads");
        assert_eq!(other_opening.store_identity, history.store_identity);
        assert_eq!(other_opening.delivery_cursor, history.delivery_cursor);
        assert_eq!(other_opening.delivery_snapshot_vector.len(), 1);
        assert_eq!(
            other_opening.delivery_snapshot_vector[0].delivery_id,
            other.delivery_id
        );
        assert!(
            history
                .delivery_snapshot_vector
                .iter()
                .all(|snapshot| snapshot.delivery_id != other.delivery_id)
        );
        assert!(
            fixture
                .nexus
                .store
                .read_logical_delivery_snapshots(&sender, Some(history.delivery_cursor.0))
                .expect("caught-up sender reads")
                .delivery_snapshot_vector
                .is_empty()
        );
    }

    /// An archive with no process behind it is answered by the request's
    /// state alone: an id no request holds is unknown.
    #[test]
    fn archive_from_an_unidentified_process_is_answered_by_the_requests_state() {
        let fixture = NexusFixture::new();
        assert_eq!(
            fixture
                .nexus
                .dispatch(Input::ArchiveRequest(flow_ethos::RequestId("none".into()))),
            Output::ArchiveRejected(signal_flow::ArchiveRejection::UnknownRequest)
        );
    }

    #[test]
    fn a_report_is_recorded_for_a_held_flow_and_refused_for_an_unknown_one() {
        use signal_flow::{Event, Report_Data};
        let fixture = NexusFixture::new();
        fixture.set_agents(vec![fixture.current_agent()]);
        fixture.register_with(FlowLifecycle::Active);
        let report = |flow_id: &str, event: Event| {
            fixture.nexus.dispatch(Input::Report(Report_Data {
                flow_id: flow_ethos::FlowId(flow_id.into()),
                process_option: None,
                event,
            }))
        };

        assert_eq!(
            report("0a0a0a", Event::Started(None)),
            Output::Refused(signal_flow::Refusal::Unknown(
                signal_flow::Unknown_Data::FlowId(flow_ethos::FlowId("0a0a0a".into()))
            ))
        );
        assert_eq!(
            fixture
                .nexus
                .dispatch_meta(meta_signal_flow::Input::ReadEvents(flow_ethos::FlowId(
                    "0a0a0a".into()
                ))),
            meta_signal_flow::Output::ReadEventsRejected(
                meta_signal_flow::ReadEventsRejected_Data::UnknownFlow
            ),
            "the refused flow was not adopted"
        );
        assert_eq!(report("908786", Event::Started(None)), Output::Reported);
        assert_eq!(
            report("908786", Event::ToolUsed("Bash".into())),
            Output::Reported
        );
        let stop = Event::Stopped(signal_flow::NativeStop {
            native_session_id_option: Some(signal_flow::NativeSessionId("other-session".into())),
            transcript_path_option: None,
            last_assistant_message_option: signal_flow::LastAssistantMessageOption(None),
            background_work: signal_flow::BackgroundWork(vec![]),
        });
        assert_eq!(report("908786", stop.clone()), Output::Reported);
        assert_eq!(
            fixture
                .nexus
                .dispatch_meta(meta_signal_flow::Input::ReadEvents(flow_ethos::FlowId(
                    "908786".into()
                ))),
            meta_signal_flow::Output::EventsRead(meta_signal_flow::EventsRead_Data {
                flow_id: flow_ethos::FlowId("908786".into()),
                harness_event_metadata_vector: [
                    Event::Started(None),
                    Event::ToolUsed("Bash".into()),
                    stop
                ]
                .iter()
                .map(|event| {
                    use crate::store::events::{
                        ProjectsHarnessEventMetadata, ProjectsRecordedHarnessEvent,
                    };
                    event.recorded().metadata()
                })
                .collect(),
            })
        );
    }

    /// Close is the owner's act Retire was: the flow's row and history are
    /// kept, its pane closed, and it leaves receiving.
    #[test]
    fn close_keeps_the_row_and_takes_the_flow_out_of_receiving() {
        use crate::store::ReadsFlowRows;
        use crate::store::metaflow::SeedsMetaflow;
        let fixture = NexusFixture::new();
        fixture.accept_pane_operations(
            vec![fixture.current_agent()],
            PromptFixture::Prompted("w1:p3"),
        );
        let node = fixture.node();
        fixture.register_with(FlowLifecycle::Active);
        fixture.nexus.store.seed_metaflow(flow_ethos::Metaflow {
            address: signal_flow::Address {
                aspect: signal_flow::Aspect::Mind,
                topic: signal_flow::Topic("core".into()),
                model: signal_flow::Model::Sol,
            },
            state: flow_ethos::State::Awake(flow_ethos::FlowId("908786".into())),
            past: flow_ethos::Past(vec![]),
            queue: flow_ethos::Queue(vec![]),
        });
        let close = |flow_id: &str| {
            fixture
                .nexus
                .dispatch_meta(meta_signal_flow::Input::Close(flow_ethos::FlowId(
                    flow_id.into(),
                )))
        };

        assert_eq!(
            close("unknown"),
            meta_signal_flow::Output::Refused(meta_signal_flow::Refused_Data::UnknownFlow(
                flow_ethos::FlowId("unknown".into())
            ))
        );
        assert_eq!(
            close("908786"),
            meta_signal_flow::Output::Closed(flow_ethos::FlowId("908786".into()))
        );
        let retired = fixture
            .nexus
            .store
            .flow_node("908786")
            .unwrap()
            .expect("the closed flow's row is kept");
        assert_eq!(retired.flow_lifecycle, FlowLifecycle::Retired);
        assert_eq!(retired.session_id, node.session_id, "its history is kept");
        assert_eq!(retired.origin, node.origin);

        // Closing it again closes nothing more and says it is closed.
        assert_eq!(
            close("908786"),
            meta_signal_flow::Output::Closed(flow_ethos::FlowId("908786".into()))
        );

        // Its pane is closed, and though Herdr still shows it live, it
        // stays Retired:
        // retirement is a decision about the flow, not a reading of Herdr,
        // and List does not talk it back into being live.
        assert_eq!(fixture.only_lifecycle(), FlowLifecycle::Retired);
        assert_eq!(fixture.stored_lifecycle(), FlowLifecycle::Retired);
        assert_eq!(
            fixture.send("to a retired flow"),
            Sent::Refused(meta_signal_flow::DeliveryRejection::FlowRetired)
        );
        assert_eq!(
            fixture.nexus.dispatch(Input::ResolveRecipient(
                signal_flow::RecipientResolutionRequest(flow_ethos::FlowId("908786".into()))
            )),
            Output::RecipientResolutionRejected(
                signal_flow::RecipientResolutionRejection::FlowUnavailable
            )
        );
    }

    #[test]
    fn running_nexus_marks_stale_or_noninteractive_snapshots_unavailable() {
        let fixture = NexusFixture::new();
        fixture.set_agents(vec![fixture.current_agent()]);
        let node = fixture.node();
        assert!(matches!(
            fixture
                .nexus
                .dispatch_meta(meta_signal_flow::Input::RegisterFlow(node.clone())),
            meta_signal_flow::Output::FlowRegistered(_)
        ));

        for changed_field in ["terminal", "pane", "harness", "interactive"] {
            let mut agent = fixture.current_agent();
            match changed_field {
                "terminal" => agent["terminal_id"] = "term_replaced".into(),
                "pane" => agent["pane_id"] = "w1:p9".into(),
                "harness" => agent["agent"] = "claude".into(),
                "interactive" => agent["interactive_ready"] = false.into(),
                _ => unreachable!("closed fixture variants"),
            }
            fixture.set_agents(vec![agent]);
            let Output::RecipientResolved(resolved) =
                fixture.nexus.dispatch(Input::ResolveRecipient(
                    signal_flow::RecipientResolutionRequest(flow_ethos::FlowId("908786".into())),
                ))
            else {
                panic!("registered recipient resolves")
            };
            assert_eq!(
                resolved.herdr_route_selection,
                HerdrRouteSelection::Unavailable,
                "stale {changed_field} must not remain routable"
            );
            assert!(matches!(
                resolved.endpoint_selection,
                EndpointSelection::Available(signal_flow::Available_Data {
                    route_readiness: signal_flow::RouteReadiness::Parked,
                    ..
                })
            ));
        }
    }

    /// 88475f renamed its Herdr agent after launch (claude-86b6e54c… to
    /// psyche-opus-88475f). The route is the session, pane and terminal
    /// ids; the new name is read back, and the pane is still the one to
    /// close.
    #[test]
    fn a_renamed_agent_keeps_its_route_and_reports_its_current_name() {
        let fixture = NexusFixture::new();
        fixture.set_agents(vec![fixture.current_agent()]);
        let node = fixture.node();
        assert!(matches!(
            fixture
                .nexus
                .dispatch_meta(meta_signal_flow::Input::RegisterFlow(node.clone())),
            meta_signal_flow::Output::FlowRegistered(_)
        ));
        let mut renamed = fixture.current_agent();
        renamed["name"] = "psyche-opus-88475f".into();
        fixture.set_agents(vec![renamed]);
        let Output::RecipientResolved(resolved) = fixture.nexus.dispatch(Input::ResolveRecipient(
            signal_flow::RecipientResolutionRequest(flow_ethos::FlowId("908786".into())),
        )) else {
            panic!("registered recipient resolves")
        };
        let HerdrRouteSelection::Available(route) = &resolved.herdr_route_selection else {
            panic!("a renamed agent keeps its route: {resolved:?}")
        };
        let HerdrRouteSelection::Available(stored) = &node.herdr_route_selection else {
            panic!("fixture node carries a route")
        };
        assert_eq!(
            route.herdr_agent_name,
            signal_flow::HerdrAgentName("psyche-opus-88475f".into())
        );
        assert_eq!(route.herdr_session_name, stored.herdr_session_name);
        assert_eq!(route.herdr_pane_id, stored.herdr_pane_id);
        assert_eq!(route.herdr_terminal_id, stored.herdr_terminal_id);
        assert!(crate::herdr::ReadsHerdrRoster::route_is_available(
            &fixture.nexus.herdr,
            &node
        ));
        assert_eq!(
            fixture.nexus.herdr.pane_presence(&node),
            crate::herdr::PanePresence::Present
        );
    }

    #[test]
    fn duplicate_registration_is_idempotent_and_conflict_has_no_partial_mutation() {
        let fixture = NexusFixture::new();
        let mut second_agent = fixture.current_agent();
        second_agent["terminal_id"] = "term_conflicting".into();
        fixture.set_agents(vec![fixture.current_agent(), second_agent]);
        let node = fixture.node();
        let registration = meta_signal_flow::Input::RegisterFlow(node.clone());
        assert!(matches!(
            fixture.nexus.dispatch_meta(registration.clone()),
            meta_signal_flow::Output::FlowRegistered(_)
        ));
        assert!(matches!(
            fixture.nexus.dispatch_meta(registration),
            meta_signal_flow::Output::FlowRegistered(_)
        ));

        let mut conflict = node.clone();
        let HerdrRouteSelection::Available(route) = &mut conflict.herdr_route_selection else {
            panic!("fixture route")
        };
        route.herdr_terminal_id = signal_flow::HerdrTerminalId("term_conflicting".into());
        assert_eq!(
            fixture
                .nexus
                .dispatch_meta(meta_signal_flow::Input::RegisterFlow(conflict)),
            meta_signal_flow::Output::FlowRegistrationRejected(
                meta_signal_flow::FlowRegistrationRejection::ConflictingBinding
            )
        );

        fixture.set_agents(vec![fixture.current_agent()]);
        assert_eq!(
            fixture.nexus.dispatch(Input::ResolveRecipient(
                signal_flow::RecipientResolutionRequest(flow_ethos::FlowId("908786".into()))
            )),
            Output::RecipientResolved(node)
        );
        assert!(fixture.directory.path().join("flow.sema").exists());
    }

    /// A launch driven phase by phase through the store, as the Start path
    /// drives it, so a fixture can stop at any phase.
    struct StagedLaunch {
        profile: LaunchProfile,
        origin: Origin,
        composed: signal_flow::ComposedLaunch,
        pane: HerdrPaneBinding,
        binding: NativeLaunchBinding,
        intent: Option<PromptDeliveryIntent>,
        transcript_root: PathBuf,
    }

    const STAGED_SESSION: &str = "01a0b22c-e24f-7452-9940-64490878680f";

    impl NexusFixture {
        /// Declares the model a profile names as the one native model
        /// configured for its Address's Model, as a running Nexus's
        /// configuration would before such a Start.
        fn configure_model_of(&self, profile: &LaunchProfile) {
            use crate::store::ManagesMetaflowState as _;
            self.nexus
                .store
                .configure_change(meta_signal_flow::ConfigurationChange::Models(vec![
                    meta_signal_flow::ConfigureModel {
                        model: profile.address.model.clone(),
                        native: meta_signal_flow::Native(profile.model_name.0.clone()),
                    },
                ]))
                .expect("model configured");
        }

        fn staged_launch(
            &self,
            launch_request_id: &str,
            predecessor: Option<&str>,
        ) -> StagedLaunch {
            // A staged launch opens in the session the Nexus declares.
            self.declare_launch_session("fixture-session");
            let profile = LaunchProfile {
                launch_request_id: signal_flow::LaunchRequestId(launch_request_id.into()),
                system_modules: signal_flow::SystemModules(vec![
                    signal_flow::ModuleIdentity("spirit:core:0".into()),
                    signal_flow::ModuleIdentity("intent:flow:0".into()),
                ]),
                prompt_modules: signal_flow::PromptModules(vec![signal_flow::ModuleIdentity(
                    "knowledge:main-flow:0".into(),
                )]),
                flow_kind: signal_flow::FlowKind::Regular,
                tool_set: signal_flow::ToolSet::Default,
                // Each staged launch is the seat of its own Address, its
                // topic the request id with its hyphens taken out.
                address: signal_flow::Address {
                    aspect: Aspect::Field,
                    topic: flow_ethos::Topic(launch_request_id.replace('-', "")),
                    model: signal_flow::Model::Sol,
                },
                model_name: flow_ethos::ModelName("fixture-model".into()),
                effort: signal_flow::Effort("medium".into()),
                flow_id_option: predecessor.map(str::to_owned).map(flow_ethos::FlowId),
                remembering: signal_flow::Remembering::Predecessors(signal_flow::RememberingDepth(
                    0,
                )),
                herdr_session_name: signal_flow::HerdrSessionName("fixture-session".into()),
                leave_outs_option: None,
                instruction_prompt: signal_flow::InstructionPrompt("fixture instruction".into()),
            };
            let composed = self
                .nexus
                .composer
                .current()
                .compose(
                    crate::composition::HarnessedProfile {
                        remembered_flows: crate::generated::starter::RememberedFlows(Vec::new()),
                        harness_kind: HarnessKind::Codex,
                        launch_profile: profile.clone(),
                    },
                    Vec::<signal_flow::LeaveOut>::new(),
                )
                .expect("launch composes");
            let pane = HerdrPaneBinding {
                launch_request_id: signal_flow::LaunchRequestId(launch_request_id.into()),
                herdr_session_name: signal_flow::HerdrSessionName("fixture-session".into()),
                herdr_agent_name: signal_flow::HerdrAgentName("fixture-agent".into()),
                herdr_workspace_id: signal_flow::HerdrWorkspaceId("fixture-workspace".into()),
                herdr_pane_id: signal_flow::HerdrPaneId("w1:p1".into()),
                herdr_terminal_id: signal_flow::HerdrTerminalId("fixture-terminal".into()),
            };
            let transcript_root = self.directory.path().join("native-transcripts/codex");
            fs::create_dir_all(&transcript_root).expect("transcript root");
            self.configure_model_of(&profile);
            StagedLaunch {
                binding: NativeLaunchBinding {
                    launch_request_id: signal_flow::LaunchRequestId(launch_request_id.into()),
                    flow_id: flow_ethos::FlowId("908786".into()),
                    native_session_id: signal_flow::NativeSessionId(STAGED_SESSION.into()),
                    harness_kind: HarnessKind::Codex,
                    herdr_pane_binding: pane.clone(),
                },
                profile,
                origin: Origin::Unbound,
                composed,
                pane,
                intent: None,
                transcript_root,
            }
        }

        /// A Herdr stand-in that knows the successor's agent, shows the
        /// predecessor's pane in every snapshot, and logs every call.
        fn herdr_for_replacement(&self, close_status: i32) -> PathBuf {
            self.herdr_for_replacement_showing(close_status, vec![self.current_agent()])
        }

        /// The successor's own pane as a snapshot shows it: the staged
        /// launch binds w1:p1 on the fixture terminal. Every replacement
        /// stand-in shows it, because the successor's seat is really there;
        /// only the predecessor's presence varies between these tests.
        fn successor_agent(&self) -> serde_json::Value {
            serde_json::json!({
                "agent":"codex",
                "agent_status":"working",
                "interactive_ready":true,
                "name":"fixture-agent",
                "pane_id":"w1:p1",
                "revision":1,
                "terminal_id":"fixture-terminal",
                "workspace_id":"fixture-workspace",
                "agent_session":{
                    "source":"herdr:codex","agent":"codex","kind":"id",
                    "value":STAGED_SESSION
                }
            })
        }

        fn herdr_for_replacement_showing(
            &self,
            close_status: i32,
            agents: Vec<serde_json::Value>,
        ) -> PathBuf {
            self.herdr_for_replacement_answering(close_status, agents, "")
        }

        /// As `herdr_for_replacement_showing`, Herdr also taking the keys
        /// pressed into a pane and showing at once that its agent left
        /// Working, so an interrupt reaches the pane it is pressed into.
        fn herdr_for_replacement_taking_keys(&self, agents: Vec<serde_json::Value>) -> PathBuf {
            self.herdr_for_replacement_answering(
                0,
                agents,
                "  *\" pane send-keys \"*|*\" agent wait \"*) printf '%s\\n' '{\"result\":{}}' ;;\n",
            )
        }

        /// The replacement's Herdr, answering `more` cases before refusing
        /// what it does not know.
        fn herdr_for_replacement_answering(
            &self,
            close_status: i32,
            agents: Vec<serde_json::Value>,
            more: &str,
        ) -> PathBuf {
            let mut agents = agents;
            agents.push(self.successor_agent());
            let log = self.directory.path().join("herdr-calls.log");
            let agent = serde_json::json!({"result":{"agent":{
                "name":"fixture-agent",
                "agent":"codex",
                "workspace_id":"fixture-workspace",
                "pane_id":"w1:p1",
                "terminal_id":"fixture-terminal",
                "agent_session":{
                    "source":"herdr:codex",
                    "agent":"codex",
                    "kind":"id",
                    "value":STAGED_SESSION
                }
            }}});
            let snapshot = serde_json::json!({
                "id":"cli:api:snapshot",
                "result":{"snapshot":{"agents":agents.clone(),"protocol":22,"version":"0.9.5"},
                "type":"session_snapshot"}
            });
            let body = format!(
                "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\n{}\ncase \"$*\" in\n  \"--session fixture-session agent get w1:p1\") printf '%s\\n' '{}' ;;\n  *\" api snapshot\") printf '%s\\n' '{}' ;;\n  *\" pane close \"*) exit {} ;;\n  *\" agent read \"*) printf '%s\\n' '› ' ;;\n{}  *) exit 64 ;;\nesac\n",
                log.display(),
                self.session_listing(),
                agent,
                snapshot,
                close_status,
                more
            );
            FixtureExecutable {
                path: self.snapshot_program.clone(),
            }
            .install(&body);
            log
        }

        /// The predecessor: the fixture's Herdr pane w1:p3, Active.
        fn register_predecessor(&self, flow_id: &str) {
            fs::write(
                self.directory
                    .path()
                    .join(format!("flows/.{flow_id}.flow-id")),
                format!(
                    "version=1\nharness=codex\nidentity=02b0c33df35f8563aa5175501989791a\nalias={flow_id}\n"
                ),
            )
            .expect("predecessor flow claim");
            let mut node = self.node();
            node.flow_id = flow_ethos::FlowId(flow_id.into());
            assert!(matches!(
                self.nexus.store.register_flow(node),
                Ok(crate::store::FlowRegistration::Registered(_))
            ));
            assert!(self.nexus.store.record_active(flow_id).unwrap());
        }

        fn routable(&self, flow_id: &str) -> bool {
            matches!(
                self.nexus.dispatch(Input::ResolveRecipient(
                    signal_flow::RecipientResolutionRequest(flow_ethos::FlowId(flow_id.into()))
                )),
                Output::RecipientResolved(_)
            )
        }

        fn lifecycle(&self, flow_id: &str) -> FlowLifecycle {
            use crate::store::ReadsFlowRows as _;
            self.nexus
                .store
                .flow_node(flow_id)
                .expect("Flow row read")
                .expect("flow row")
                .flow_lifecycle
        }
    }

    #[test]
    fn metaflows_resolve_their_own_workspace_or_the_nexus_source_root() {
        use crate::launching::ResolvesLaunchRoot as _;
        use crate::store::faculty_fixture::{NamesFixtureFaculty, RegistersFixtureNames};
        use crate::store::{ConfiguresFlowStore as _, ManagesMetaflowState as _};
        let fixture = NexusFixture::new();
        let first = fixture.staged_launch("workspace-first", None).profile;
        let second = fixture.staged_launch("workspace-default", None).profile;
        let own_root = fixture.directory.path().join("first-workspace");
        fs::create_dir(&own_root).unwrap();
        let declaration =
            |profile: &LaunchProfile, root_option| meta_signal_flow::ConfigureMetaflow {
                faculty: profile.address.fixture_faculty(),
                effort: meta_signal_flow::Effort::Default,
                address: profile.address.clone(),
                root_option,
                leave_outs: signal_flow::LeaveOuts(Vec::new()),
                system_modules: profile.system_modules.clone(),
                prompt_modules: profile.prompt_modules.clone(),
                flow_kind: profile.flow_kind.clone(),
                tool_set: profile.tool_set.clone(),
                continuity: meta_signal_flow::Continuity::OneShot,
                refresh_mode: meta_signal_flow::RefreshMode::Automatic,
                purpose: meta_signal_flow::Purpose(String::new()),
                records: meta_signal_flow::Records(vec![]),
            };
        let declarations = vec![
            declaration(
                &first,
                Some(meta_signal_flow::Root(
                    own_root.to_string_lossy().into_owned(),
                )),
            ),
            declaration(&second, None),
        ];
        fixture
            .nexus
            .store
            .configure_change(declarations.fixture_domains())
            .unwrap();
        fixture
            .nexus
            .store
            .configure_change(meta_signal_flow::ConfigurationChange::Metaflows(
                declarations,
            ))
            .unwrap();
        assert_eq!(
            fixture.nexus.launch_root(&first.address).unwrap().0,
            own_root.to_string_lossy()
        );
        assert_eq!(
            fixture.nexus.launch_root(&second.address).unwrap(),
            meta_signal_flow::Root(
                fixture
                    .nexus
                    .store
                    .runtime_configuration()
                    .unwrap()
                    .source_root
                    .0
            )
        );
    }

    #[test]
    fn invalid_metaflow_workspace_is_refused_before_launch_reservation_or_native_artifacts() {
        use crate::store::faculty_fixture::{NamesFixtureFaculty, RegistersFixtureNames};
        use crate::store::{ManagesMetaflowState as _, ReadsLaunchAttempt as _};
        let fixture = NexusFixture::new();
        let staged = fixture.staged_launch("invalid-workspace", None);
        let invalid = fixture.directory.path().join("absent-workspace");
        let declarations = vec![meta_signal_flow::ConfigureMetaflow {
            faculty: staged.profile.address.fixture_faculty(),
            effort: meta_signal_flow::Effort::Default,
            address: staged.profile.address.clone(),
            leave_outs: signal_flow::LeaveOuts(Vec::new()),
            root_option: Some(meta_signal_flow::Root(
                invalid.to_string_lossy().into_owned(),
            )),
            system_modules: staged.profile.system_modules.clone(),
            prompt_modules: staged.profile.prompt_modules.clone(),
            flow_kind: staged.profile.flow_kind.clone(),
            tool_set: staged.profile.tool_set.clone(),
            continuity: meta_signal_flow::Continuity::OneShot,
            refresh_mode: meta_signal_flow::RefreshMode::Automatic,
            purpose: meta_signal_flow::Purpose(String::new()),
            records: meta_signal_flow::Records(vec![]),
        }];
        fixture
            .nexus
            .store
            .configure_change(declarations.fixture_domains())
            .expect("fixture names are registered");
        fixture
            .nexus
            .store
            .configure_change(meta_signal_flow::ConfigurationChange::Metaflows(
                declarations,
            ))
            .expect("invalid workspace declaration is stored as configuration");

        assert_eq!(
            crate::launching::LaunchesFlows::start(
                &fixture.nexus,
                staged.profile.clone(),
                staged.origin,
            ),
            Output::StartRejected(StartRejection::CompositionRefused(
                signal_flow::CompositionRefusal::Unconfigured,
            ))
        );
        assert_eq!(
            fixture
                .nexus
                .store
                .launch_attempt(&staged.profile.launch_request_id.0)
                .unwrap(),
            None
        );
        assert!(!invalid.exists());
        assert!(
            !fs::read_to_string(fixture.directory.path().join("calls"))
                .unwrap_or_default()
                .contains("workspace create")
        );
    }

    impl StagedLaunch {
        /// The profile a Start or Replace carries; an ordinary dispatch
        /// with no calling flow derives the Unbound origin.
        fn request(&self) -> LaunchProfile {
            self.profile.clone()
        }

        fn reserve(&self, nexus: &RunningNexus) {
            nexus
                .store
                .reserve_launch_attempt(&self.composed, self.origin.clone())
                .expect("reservation persists");
        }

        fn record_native_intent(&self, nexus: &RunningNexus) {
            assert!(
                nexus
                    .store
                    .record_native_launch_intent(NativeLaunchIntent {
                        launch_request_id: self.profile.launch_request_id.clone(),
                        prompt_sha256: self.composed.first_prompt_payload.prompt_sha256.clone(),
                        system_prompt_sha256: self
                            .composed
                            .system_prompt
                            .system_prompt_sha256
                            .clone(),
                        harness_kind: HarnessKind::Codex,
                        model_name: self.profile.model_name.clone(),
                        effort: self.profile.effort.clone(),
                        prompt_sha256_vector: self
                            .composed
                            .first_prompt_payload
                            .prompt_part_vector
                            .iter()
                            .map(|part| part.prompt_sha256.clone())
                            .collect(),
                    })
                    .unwrap()
            );
        }

        fn bind(&self, nexus: &RunningNexus) {
            assert!(
                nexus
                    .store
                    .record_native_launch_binding(self.binding.clone())
                    .unwrap()
            );
        }

        /// Registers the bound flow in the role its profile names, as
        /// Start does, and journals the acknowledgement, which takes the
        /// launch's Address.
        fn register_and_acknowledge(&self, nexus: &RunningNexus) {
            nexus
                .store
                .register_flow_in_role(
                    FlowNode {
                        flow_id: self.binding.flow_id.clone(),
                        session_id: signal_flow::SessionId(
                            self.binding.native_session_id.0.clone(),
                        ),
                        harness_kind: HarnessKind::Codex,
                        endpoint_selection: EndpointSelection::Unavailable,
                        herdr_route_selection: HerdrRouteSelection::Available(HerdrRoute {
                            herdr_session_name: self.pane.herdr_session_name.clone(),
                            herdr_agent_name: self.pane.herdr_agent_name.clone(),
                            herdr_pane_id: self.pane.herdr_pane_id.clone(),
                            herdr_terminal_id: self.pane.herdr_terminal_id.clone(),
                        }),
                        origin: self.origin.clone(),
                        flow_lifecycle: FlowLifecycle::Pending,
                    },
                    signal_flow::CallerIdentity {
                        flow_id: self.binding.flow_id.clone(),
                        aspect: self.profile.address.aspect.clone(),
                        model_name: self.profile.model_name.clone(),
                    },
                )
                .unwrap();
            assert!(
                nexus
                    .store
                    .record_registration_acknowledgement(RegistrationAcknowledgement {
                        launch_request_id: self.profile.launch_request_id.clone(),
                        flow_id: self.binding.flow_id.clone(),
                        native_session_id: self.binding.native_session_id.clone(),
                        herdr_pane_binding: self.pane.clone(),
                    })
                    .unwrap()
            );
        }

        fn record_prompt_intent(&mut self, nexus: &RunningNexus) {
            let root_metadata = fs::metadata(&self.transcript_root).unwrap();
            let intent = PromptDeliveryIntent {
                launch_request_id: self.profile.launch_request_id.clone(),
                prompt_sha256: self.composed.first_prompt_payload.prompt_sha256.clone(),
                flow_id: self.binding.flow_id.clone(),
                native_session_id: self.binding.native_session_id.clone(),
                harness_kind: HarnessKind::Codex,
                model_name: self.profile.model_name.clone(),
                effort: self.profile.effort.clone(),
                prompt_sha256_vector: self
                    .composed
                    .first_prompt_payload
                    .prompt_part_vector
                    .iter()
                    .map(|part| part.prompt_sha256.clone())
                    .collect(),
                parts_submitted: signal_flow::PartsSubmitted(1),
                stops_reported: signal_flow::StopsReported(0),
                leave_outs: signal_flow::LeaveOuts(Vec::new()),
                herdr_pane_binding: self.pane.clone(),
                native_transcript_boundary: NativeTranscriptBoundary::Absent(
                    NativeTranscriptAbsence {
                        native_session_id: self.binding.native_session_id.clone(),
                        harness_kind: HarnessKind::Codex,
                        transcript_root_device: signal_flow::TranscriptRootDevice(
                            root_metadata.dev().to_string(),
                        ),
                        transcript_root_inode: signal_flow::TranscriptRootInode(
                            root_metadata.ino().to_string(),
                        ),
                    },
                ),
            };
            assert!(
                nexus
                    .store
                    .record_prompt_delivery_intent(intent.clone())
                    .unwrap()
            );
            self.intent = Some(intent);
        }

        fn record_ambiguity(&self, nexus: &RunningNexus) {
            assert!(
                nexus
                    .store
                    .record_prompt_delivery_result(PromptDeliveryResult::Ambiguous(
                        self.intent.clone().expect("prompt intent recorded"),
                    ))
                    .unwrap()
            );
        }

        fn stage_to_ambiguity(&mut self, nexus: &RunningNexus) {
            self.reserve(nexus);
            self.record_native_intent(nexus);
            self.bind(nexus);
            self.register_and_acknowledge(nexus);
            self.record_prompt_intent(nexus);
            self.record_ambiguity(nexus);
        }

        /// The harness writes the authenticated first turn: the receipt.
        fn write_receipt(&self) {
            let mut rows = String::new();
            for row in [
                serde_json::json!({"type":"session_meta","payload":{"id":STAGED_SESSION}}),
                serde_json::json!({"type":"turn_context","payload":{"model":"fixture-model","effort":"medium","turn_id":"turn-staged"}}),
                serde_json::json!({"type":"event_msg","payload":{"thread_id":STAGED_SESSION,"turn_id":"turn-staged","item":{"type":"UserMessage","content":[{"type":"text","text":self.composed.first_prompt_payload.first_prompt_body.0}]}}}),
                // The flow's first answer: the receipt.
                serde_json::json!({"type":"response_item","payload":{"type":"message","role":"assistant","content":[{"type":"output_text","text":"Beginning."}]}}),
            ] {
                rows.push_str(&format!("{row}\n"));
            }
            fs::write(
                self.transcript_root
                    .join(format!("rollout-{STAGED_SESSION}.jsonl")),
                rows,
            )
            .expect("transcript written");
        }
    }

    #[test]
    fn replace_refuses_an_absent_unknown_or_stopped_predecessor() {
        let fixture = NexusFixture::new();
        let absent = fixture.staged_launch("absent-request", None);
        assert_eq!(
            fixture.nexus.dispatch(Input::Replace(absent.request())),
            Output::ReplaceRejected(signal_flow::ReplaceRejection::PredecessorAbsent)
        );
        let unknown = fixture.staged_launch("unknown-request", Some("nobody"));
        assert_eq!(
            fixture.nexus.dispatch(Input::Replace(unknown.request())),
            Output::ReplaceRejected(signal_flow::ReplaceRejection::UnknownPredecessor)
        );
        fixture.register_predecessor("fac697");
        assert!(fixture.nexus.store.record_stopped("fac697").unwrap());
        let stopped = fixture.staged_launch("stopped-request", Some("fac697"));
        assert_eq!(
            fixture.nexus.dispatch(Input::Replace(stopped.request())),
            Output::ReplaceRejected(signal_flow::ReplaceRejection::PredecessorStopped)
        );
        for request in ["absent-request", "unknown-request", "stopped-request"] {
            assert_eq!(
                fixture
                    .nexus
                    .dispatch(Input::LaunchStatus(signal_flow::LaunchRequestId(
                        request.into()
                    ))),
                Output::LaunchStatusRejected(
                    signal_flow::LaunchStatusRejection::UnknownLaunchRequest
                )
            );
        }
        fixture
            .nexus
            .store
            .record_launch_outcome(
                "outcome-without-attempt",
                LaunchOutcome::StartRejected(StartRejection::CompositionRefused(
                    signal_flow::CompositionRefusal::InvalidRemembering,
                )),
            )
            .unwrap();
        assert_eq!(
            fixture
                .nexus
                .dispatch(Input::LaunchStatus(signal_flow::LaunchRequestId(
                    "outcome-without-attempt".into()
                ))),
            Output::LaunchStatusRejected(signal_flow::LaunchStatusRejection::InconsistentRecords)
        );
        assert!(
            !fixture.snapshot_program.exists(),
            "no launch was attempted"
        );
    }

    /// 42265e: a launch registered at its Address but never confirmed was
    /// Stopped; the Address came back, yet the unsettled attempt kept
    /// refusing every fresh Start there. A launch whose flow has ended is
    /// settled by that end, and the Address takes a fresh launch.
    #[test]
    fn an_unconfirmed_launch_stopped_leaves_its_address_to_a_fresh_start() {
        use crate::store::ReadsLaunchAttempt as _;
        use crate::store::address_hold::HoldsLaunchAddress as _;
        use crate::store::metaflow::SleepsMetaflows as _;
        use crate::store::metaflow::TakesLaunchAddress as _;
        let fixture = NexusFixture::new();
        fixture.herdr_for_replacement(0);
        let mut seat = fixture.staged_launch("seat-request", None);
        let address = seat.profile.address.clone();
        seat.stage_to_ambiguity(&fixture.nexus);
        let mut fresh = fixture.staged_launch("fresh-request", None);
        fresh.profile.address = address.clone();
        assert_eq!(
            fixture
                .nexus
                .store
                .launch_address_refusal(&fresh.profile)
                .unwrap(),
            Some(StartRejection::AddressAwake),
            "the unconfirmed launch holds the Address while its flow lives"
        );

        assert!(matches!(
            fixture
                .nexus
                .dispatch(Input::Stop(flow_ethos::FlowId("908786".into()))),
            Output::Stopped(_)
        ));
        assert_eq!(fixture.lifecycle("908786"), FlowLifecycle::Stopped);
        assert_eq!(fixture.nexus.store.metaflow(&address).unwrap(), None);
        assert_eq!(fixture.nexus.store.address_hold("908786").unwrap(), None);
        assert_eq!(
            fixture.nexus.store.launch_outcome("seat-request").unwrap(),
            None,
            "the stopped launch has no outcome, as the live store holds it"
        );
        assert_eq!(
            fixture
                .nexus
                .store
                .launch_address_refusal(&fresh.profile)
                .unwrap(),
            None,
            "a fresh Start at the Address is not refused"
        );
        assert!(
            fixture
                .nexus
                .store
                .ambiguous_launch_attempts()
                .unwrap()
                .is_empty(),
            "a stopped launch is no longer watched for its receipt"
        );
    }

    /// A store an older Nexus left with a hold and an Awake metaflow behind
    /// an ended flow: the next Start at that Address gives the hold back
    /// before it reads the Address, with no hand edit.
    #[test]
    fn a_stale_hold_behind_an_ended_flow_is_given_back_at_start() {
        use crate::store::address_hold::HoldsLaunchAddress as _;
        use crate::store::address_hold::LeavesStaleHold as _;
        use crate::store::metaflow::SleepsMetaflows as _;
        let fixture = NexusFixture::new();
        fixture.herdr_for_replacement(0);
        let mut seat = fixture.staged_launch("seat-request", None);
        let address = seat.profile.address.clone();
        seat.stage_to_ambiguity(&fixture.nexus);
        assert!(fixture.nexus.store.record_stopped("908786").unwrap());
        fixture.nexus.store.leave_stale_hold("908786", &address);
        // Now the old native seat is gone too, rather than just stopped in
        // the store.
        fixture.set_agents(vec![]);
        assert!(
            fixture
                .nexus
                .store
                .address_hold("908786")
                .unwrap()
                .is_some()
        );

        let mut fresh = fixture.staged_launch("fresh-request", None);
        fresh.profile.address = address.clone();
        // The Start gives the stale hold back before anything launches; the
        // fixture's Herdr refuses what follows.
        let response = fixture.nexus.dispatch(Input::StartProfile(fresh.request()));
        assert!(
            !matches!(
                response,
                Output::StartRejected(StartRejection::AddressAwake)
            ),
            "the Address is free: {response:?}"
        );
        assert_eq!(fixture.nexus.store.address_hold("908786").unwrap(), None);
        assert!(
            fixture
                .nexus
                .store
                .metaflow(&address)
                .unwrap()
                .is_none_or(|metaflow| metaflow.state
                    != flow_ethos::State::Awake(flow_ethos::FlowId("908786".into()))),
            "the ended flow no longer names the Address"
        );
    }

    /// A launch at an Address that is in flight before its native binding,
    /// while no metaflow exists yet, still refuses another Start there.
    #[test]
    fn a_launch_in_flight_before_binding_refuses_another_start_at_its_address() {
        use crate::store::metaflow::SleepsMetaflows as _;
        let fixture = NexusFixture::new();
        let calls = fixture.herdr_for_replacement(0);
        let seat = fixture.staged_launch("seat-request", None);
        let address = seat.profile.address.clone();
        seat.reserve(&fixture.nexus);
        seat.record_native_intent(&fixture.nexus);
        assert_eq!(fixture.nexus.store.metaflow(&address).unwrap(), None);
        let before = fs::read_to_string(&calls).unwrap_or_default();
        let mut second = fixture.staged_launch("second-request", None);
        second.profile.address = address;
        assert_eq!(
            fixture
                .nexus
                .dispatch(Input::StartProfile(second.request())),
            Output::StartRejected(StartRejection::AddressAwake)
        );
        assert_eq!(
            fs::read_to_string(&calls).unwrap_or_default(),
            before,
            "the refused Start touches no pane"
        );
    }

    #[test]
    fn pending_native_prompt_receipt_does_not_close_or_resend_after_herdr_ack() {
        use crate::StopsNexus as _;
        use crate::herdr::launch::{ObservesNativeLaunchBinding, StartsNativeHerdrHarness};
        use crate::herdr::{ReadsRecordedLaunchPane, RecordedLaunchPanePresence};
        use crate::launching::{
            LaunchesFlows, LaunchesImplicitDownStarts, RecoversImplicitLaunchAttempt,
        };
        use crate::store::FixtureRecordsCreatedLaunchPane as _;
        use crate::store::down::{ImplicitStartAdmission, RecordsDown};
        use crate::store::{
            ReadsLaunchAttempt, RecordsLaunchOutcome, RecordsNativeLaunchIntent,
            ReservesLaunchAttempt,
        };
        use crate::test_faults::{PausesReceiptObservation, ReceiptObservationPoint};
        use std::io::Write as _;

        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        enum Receipt {
            BeforeCutoff,
            Absent,
            AfterCutoff,
            ReadCrossesCutoff,
            StoppedDuringRead,
        }

        for scenario in [
            Receipt::BeforeCutoff,
            Receipt::Absent,
            Receipt::AfterCutoff,
            Receipt::ReadCrossesCutoff,
            Receipt::StoppedDuringRead,
        ] {
            let mut fixture = NexusFixture::new();
            let wait = Duration::from_millis(if scenario == Receipt::Absent {
                120
            } else {
                1500
            });
            fixture.nexus.native_prompt_receipt_wait = wait;
            let launch = crate::herdr::launch::tests::launch(HarnessKind::Claude);
            let (herdr, adapter, session, pane) =
                crate::herdr::launch::tests::reserved_claude(&launch);
            let workspace = &pane.herdr_workspace_id.0;
            let pane_id = &pane.herdr_pane_id.0;
            let terminal = &pane.herdr_terminal_id.0;
            let tab = format!("{workspace}:t1");
            let rect = serde_json::json!({"x":0,"y":0,"width":80,"height":24});
            let pane_row = serde_json::json!({
                "pane_id":pane_id,"terminal_id":terminal,"workspace_id":workspace,
                "tab_id":tab,"focused":true,"agent_status":"idle","revision":1,"agent":"claude",
                "agent_session":{"source":"herdr:claude","agent":"claude","kind":"id","value":session}
            });
            let mut agent = pane_row.clone();
            agent["name"] = serde_json::json!(pane.herdr_agent_name.0);
            let snapshot = serde_json::json!({
                "version":"0.9.5","protocol":22,"focused_workspace_id":workspace,
                "focused_tab_id":tab,"focused_pane_id":pane_id,
                "workspaces":[{"workspace_id":workspace,"number":1,"label":"fixture",
                    "focused":true,"pane_count":1,"tab_count":1,"active_tab_id":tab,"agent_status":"idle"}],
                "tabs":[{"tab_id":tab,"workspace_id":workspace,"number":1,"label":"fixture",
                    "focused":true,"pane_count":1,"agent_status":"idle"}],
                "layouts":[{"workspace_id":workspace,"tab_id":tab,"zoomed":false,"area":rect,
                    "focused_pane_id":pane_id,"panes":[{"pane_id":pane_id,"focused":true,"rect":rect}],
                    "splits":[]}],
                "panes":[pane_row],"agents":[agent]
            });
            fs::write(
                herdr.path().join("launch-route-snapshot"),
                serde_json::json!({"result":{"snapshot":snapshot}}).to_string(),
            )
            .unwrap();
            fixture.nexus.herdr = adapter;
            let nexus = &fixture.nexus;
            assert_eq!(
                nexus
                    .herdr
                    .recorded_launch_pane_presence(&pane, &HarnessKind::Claude),
                RecordedLaunchPanePresence::Present,
                "the fixture must actually enter observation-only recovery"
            );
            let request = launch.launch_profile.launch_request_id.clone();
            let address = launch.launch_profile.address.clone();
            let origin = Origin::Unbound;
            assert!(matches!(
                nexus
                    .store
                    .begin_implicit_down_start(&address, &request, None, String::new())
                    .unwrap(),
                ImplicitStartAdmission::Started,
            ));
            assert!(matches!(
                nexus
                    .store
                    .reserve_launch_attempt(&launch, origin.clone())
                    .unwrap(),
                signal_flow::LaunchAttemptReservation::Reserved(_),
            ));
            assert!(
                nexus
                    .store
                    .record_native_launch_intent(NativeLaunchIntent {
                        launch_request_id: request.clone(),
                        prompt_sha256: launch.first_prompt_payload.prompt_sha256.clone(),
                        harness_kind: HarnessKind::Claude,
                        model_name: launch.launch_profile.model_name.clone(),
                        effort: launch.launch_profile.effort.clone(),
                        system_prompt_sha256: launch.system_prompt.system_prompt_sha256.clone(),
                        prompt_sha256_vector: vec![
                            launch.first_prompt_payload.prompt_sha256.clone()
                        ],
                    })
                    .unwrap()
            );
            assert!(
                nexus
                    .store
                    .record_created_launch_pane(pane.clone())
                    .unwrap()
            );
            assert_eq!(
                nexus.store.request_harness_start(&request.0).unwrap(),
                Some(pane.clone())
            );
            nexus
                .herdr
                .start_native_harness(&launch, &pane, Some("123456"))
                .unwrap();
            let binding = nexus
                .herdr
                .observe_native_binding(&launch, &pane, Some("123456"))
                .unwrap();
            let prompts = herdr.path().join("socket-prompts");
            let calls = herdr.path().join("calls");
            let transcript = herdr
                .path()
                .join("native-transcripts/claude")
                .join(format!("{session}.jsonl"));
            let first = launch.first_prompt_payload.first_prompt_body.0.clone();
            let checkpoint = match scenario {
                Receipt::BeforeCutoff | Receipt::AfterCutoff => {
                    Some(ReceiptObservationPoint::BeforePoll)
                }
                Receipt::ReadCrossesCutoff | Receipt::StoppedDuringRead => {
                    Some(ReceiptObservationPoint::DuringRead)
                }
                Receipt::Absent => None,
            };
            let gate = checkpoint.map(|point| nexus.store.faults.hold_receipt_observation(point));
            let result = std::thread::scope(|scope| {
                if let Some((reached, release)) = gate {
                    let request = &request;
                    scope.spawn(move || {
                        reached.recv_timeout(Duration::from_secs(10)).unwrap();
                        // The deadline was set before either checkpoint, and
                        // DuringRead is past the first deadline check. Waiting
                        // a whole bound here forces the new receipt to be late.
                        match scenario {
                            Receipt::BeforeCutoff => std::thread::sleep(Duration::from_millis(300)),
                            Receipt::AfterCutoff | Receipt::ReadCrossesCutoff => {
                                std::thread::sleep(wait)
                            }
                            Receipt::StoppedDuringRead => nexus.stop(&[]),
                            Receipt::Absent => unreachable!(),
                        }
                        let attempt = nexus.store.launch_attempt(&request.0).unwrap().unwrap();
                        assert_eq!(attempt.launch_attempt_phase, LaunchAttemptPhase::PromptAmbiguous);
                        assert_eq!(nexus.store.launch_outcome(&request.0).unwrap(), None);
                        let mut file = fs::OpenOptions::new().append(true).open(transcript).unwrap();
                        writeln!(file, "{}", serde_json::json!({
                            "type":"user", "sessionId":session, "message":{"role":"user","content":first}
                        })).unwrap();
                        writeln!(file, "{}", serde_json::json!({
                            "type":"assistant", "sessionId":session, "session_id":session,
                            "uuid":"after-delayed-enter", "effort":"high", "perTurnEffort":"high",
                            "message":{"model":"model-current","content":[{"type":"text","text":"Ready."}]}
                        })).unwrap();
                        release.send(()).unwrap();
                    });
                }
                nexus.settle(
                    &request.0,
                    nexus.finish_bound_launch(launch, origin, binding.clone()),
                )
            });
            if scenario == Receipt::BeforeCutoff {
                assert!(
                    matches!(result, Output::Started(ref started) if started.flow_id == binding.flow_id),
                    "{scenario:?}: {result:?}"
                );
                assert!(nexus.store.launch_attempt(&request.0).unwrap().is_some_and(
                    |attempt| matches!(
                        attempt.prompt_delivery_result_option,
                        Some(PromptDeliveryResult::Observed(_))
                    )
                ));
                assert!(matches!(
                    nexus.store.launch_outcome(&request.0).unwrap(),
                    Some(LaunchOutcome::Started(_))
                ));
            } else {
                if scenario == Receipt::Absent {
                    let ack_available = fs::metadata(&prompts).unwrap().modified().unwrap();
                    assert!(ack_available.elapsed().unwrap() >= wait);
                }
                assert!(
                    matches!(result, Output::LaunchPending(ref attempt)
                    if attempt.launch_request_id == request
                        && attempt.native_launch_binding_option.as_ref() == Some(&binding)
                        && attempt.launch_attempt_phase == LaunchAttemptPhase::PromptAmbiguous
                        && matches!(attempt.prompt_delivery_result_option, Some(PromptDeliveryResult::Ambiguous(_)))),
                    "{scenario:?}: {result:?}"
                );
                assert_eq!(nexus.store.launch_outcome(&request.0).unwrap(), None);
                let durable = nexus.store.launch_attempt(&request.0).unwrap().unwrap();
                assert_eq!(result, Output::LaunchPending(durable));
                match scenario {
                    Receipt::Absent => assert_eq!(
                        nexus.recover_implicit_down_start(&address, &request),
                        result
                    ),
                    Receipt::AfterCutoff | Receipt::ReadCrossesCutoff => {
                        let recovered = nexus.settle(
                            &request.0,
                            nexus.recover_implicit_down_start(&address, &request),
                        );
                        assert!(
                            matches!(recovered, Output::Started(started) if started.flow_id == binding.flow_id),
                            "{scenario:?}: explicit recovery must observe the original receipt"
                        );
                    }
                    Receipt::StoppedDuringRead => {}
                    Receipt::BeforeCutoff => unreachable!(),
                }
            }
            assert_eq!(fs::read_to_string(&prompts).unwrap().lines().count(), 1);
            let calls = fs::read_to_string(&calls).unwrap();
            assert!(
                !calls.contains("pane close") && !calls.contains("workspace close"),
                "{calls}"
            );
        }
    }

    /// A launch names the Address of its seat: the write acknowledging the
    /// seat's witnessed binding records that metaflow Awake as the launched
    /// flow and holds it, confirmation keeps it in the write that makes the
    /// flow Active, and a Start at an Address a live seat holds is refused
    /// before anything launches.
    #[test]
    fn a_confirmed_launch_takes_its_address_and_a_held_address_refuses_the_next_start() {
        use crate::store::address_hold::HoldsLaunchAddress as _;
        use crate::store::metaflow::SleepsMetaflows as _;
        let fixture = NexusFixture::new();
        let calls = fixture.herdr_for_replacement(0);
        let mut seat = fixture.staged_launch("seat-request", None);
        let address = seat.profile.address.clone();
        seat.stage_to_ambiguity(&fixture.nexus);
        let held = fixture
            .nexus
            .store
            .metaflow(&address)
            .unwrap()
            .expect("the acknowledged binding took the Address");
        assert_eq!(
            held.state,
            flow_ethos::State::Awake(flow_ethos::FlowId("908786".into()))
        );
        assert!(
            fixture
                .nexus
                .store
                .address_hold("908786")
                .unwrap()
                .is_some(),
            "until confirmation the launch only holds it"
        );
        let mut second = fixture.staged_launch("second-request", None);
        second.profile.address = address.clone();
        assert_eq!(
            fixture
                .nexus
                .dispatch(Input::StartProfile(second.request())),
            Output::StartRejected(StartRejection::AddressAwake),
            "another unsettled launch names the Address"
        );

        seat.write_receipt();
        let Output::Started(started) = fixture.nexus.dispatch(Input::StartProfile(seat.request()))
        else {
            panic!("the observed launch starts")
        };
        let metaflow = fixture
            .nexus
            .store
            .metaflow(&address)
            .unwrap()
            .expect("the launch recorded its metaflow");
        assert_eq!(
            metaflow.state,
            flow_ethos::State::Awake(started.flow_id.clone())
        );
        assert!(metaflow.past.0.is_empty());
        assert_eq!(
            fixture
                .nexus
                .store
                .address_hold(&started.flow_id.0)
                .unwrap(),
            None,
            "confirmation keeps the Address and drops the hold"
        );
        assert_eq!(
            fixture
                .nexus
                .store
                .metaflow_awake_as(&started.flow_id.0)
                .unwrap(),
            Some(metaflow)
        );

        let launched = fs::read_to_string(&calls).unwrap_or_default();
        assert_eq!(
            fixture
                .nexus
                .dispatch(Input::StartProfile(second.request())),
            Output::StartRejected(StartRejection::AddressAwake),
            "the Address is Awake as a live flow"
        );
        assert_eq!(
            fs::read_to_string(&calls).unwrap_or_default(),
            launched,
            "a refused Start touches no pane"
        );
    }

    #[test]
    fn launch_status_answers_pending_and_every_outcome_once() {
        let fixture = NexusFixture::new();
        assert_eq!(
            fixture
                .nexus
                .dispatch(Input::LaunchStatus(signal_flow::LaunchRequestId(
                    "never-sent".into()
                ))),
            Output::LaunchStatusRejected(signal_flow::LaunchStatusRejection::UnknownLaunchRequest)
        );

        // Started.
        fixture.herdr_for_replacement(0);
        let mut started = fixture.staged_launch("started-request", None);
        started.stage_to_ambiguity(&fixture.nexus);
        let pending = inspected(
            fixture
                .nexus
                .dispatch(Input::LaunchStatus(signal_flow::LaunchRequestId(
                    "started-request".into(),
                ))),
            "started-request",
        );
        assert_eq!(
            pending.launch_attempt.launch_attempt_phase,
            LaunchAttemptPhase::PromptAmbiguous
        );
        assert!(pending.launch_status_outcome_option.is_none());
        started.write_receipt();
        let Output::Started(outcome) = fixture
            .nexus
            .dispatch(Input::StartProfile(started.request()))
        else {
            panic!("the observed launch starts")
        };
        assert_inspection_outcome(
            fixture
                .nexus
                .dispatch(Input::LaunchStatus(signal_flow::LaunchRequestId(
                    "started-request".into(),
                ))),
            "started-request",
            LaunchStatusOutcome::Started(outcome),
            Some("908786"),
        );

        // StartRejected after reservation: Herdr cannot open the pane. The
        // Claude launch's FlowId is claimed at Reserve, before the pane.
        fixture.claims_flow_ids();
        fs::remove_file(&fixture.snapshot_program).expect("Herdr withdrawn");
        let mut rejected = fixture.staged_launch("rejected-request", None);
        rejected.profile.model_name = flow_ethos::ModelName("claude-fixture".into());
        fixture.configure_model_of(&rejected.profile);
        let rejection = fixture
            .nexus
            .dispatch(Input::StartProfile(rejected.request()));
        assert_eq!(rejection, Output::StartRejected(pane_unopened()));
        assert_inspection_outcome(
            fixture
                .nexus
                .dispatch(Input::LaunchStatus(signal_flow::LaunchRequestId(
                    "rejected-request".into(),
                ))),
            "rejected-request",
            LaunchStatusOutcome::StartRejected(pane_unopened()),
            None,
        );
        assert_eq!(
            fixture
                .nexus
                .dispatch(Input::StartProfile(rejected.request())),
            rejection,
            "a settled rejection is not launched again"
        );
        // Nothing composed was written to disk for it.
        assert!(!fixture.directory.path().join("launch-bundles").exists());

        // ReplaceRejected: the successor's launch is refused; the
        // predecessor keeps receiving.
        fixture.register_predecessor("fac697");
        let mut refused = fixture.staged_launch("refused-request", Some("fac697"));
        use crate::store::metaflow::SeedsMetaflow;
        fixture.nexus.store.seed_metaflow(flow_ethos::Metaflow {
            address: refused.profile.address.clone(),
            state: flow_ethos::State::Awake(flow_ethos::FlowId("fac697".into())),
            past: flow_ethos::Past(vec![]),
            queue: flow_ethos::Queue(vec![]),
        });
        refused.profile.model_name = flow_ethos::ModelName("claude-fixture".into());
        fixture.configure_model_of(&refused.profile);
        fixture.native_activity("fac697", crate::generated::memory::SeatActivity::Resting);
        let rejection = fixture.nexus.dispatch(Input::Replace(refused.request()));
        assert_eq!(
            rejection,
            Output::ReplaceRejected(signal_flow::ReplaceRejection::LaunchRefused(pane_unopened()))
        );
        assert_inspection_outcome(
            fixture
                .nexus
                .dispatch(Input::LaunchStatus(signal_flow::LaunchRequestId(
                    "refused-request".into(),
                ))),
            "refused-request",
            LaunchStatusOutcome::ReplaceRejected(signal_flow::ReplaceRejection::LaunchRefused(
                pane_unopened(),
            )),
            None,
        );
        assert_eq!(fixture.lifecycle("fac697"), FlowLifecycle::Active);
        // Replaced is answered by the replacement fixture above.
    }

    fn bind_existing_caller(fixture: &NexusFixture, flow_id: &str, pane: &str) {
        let socket_path = fixture
            .directory
            .path()
            .join(format!("herdr-{flow_id}.sock"));
        let _listener = UnixListener::bind(&socket_path).expect("live Herdr fixture socket");
        let binding = existing_binding(flow_id, pane);
        let response = with_bound_world(fixture, &[&binding.clone()], || {
            fixture.nexus.dispatch_meta_from(
                meta_signal_flow::Input::MetaBindExisting(meta_signal_flow::MetaBindExisting {
                    flow_container: flow_container(&socket_path),
                    address: signal_flow::Address {
                        aspect: binding.aspect.clone(),
                        topic: flow_ethos::Topic("core".into()),
                        model: signal_flow::Model::Sol,
                    },
                    flow_binding: binding,
                }),
                Some(adoption_resolver()),
            )
        });
        assert!(
            matches!(
                &response,
                meta_signal_flow::Output::BoundExisting(bound)
                    if matches!(bound.flow_binding_result, meta_signal_flow::FlowBindingResult::Bound(_))
            ),
            "{response:?}"
        );
    }

    fn codex_agent_in(pane: &str, terminal: &str) -> serde_json::Value {
        serde_json::json!({
            "agent":"codex", "agent_status":"working", "name":format!("agent-{pane}"),
            "pane_id":pane, "terminal_id":terminal
        })
    }

    fn pane(pane: &str) -> Option<CallerPane> {
        Some(CallerPane {
            herdr_session_name: "messaging-build".into(),
            herdr_pane_id: pane.into(),
        })
    }

    fn mind_live() -> CallerIdentity {
        CallerIdentity {
            flow_id: flow_ethos::FlowId("a001".into()),
            aspect: Aspect::Mind,
            model_name: flow_ethos::ModelName("gpt-sol".into()),
        }
    }

    /// A freshly spawned process is not yet marked. glibc's `posix_spawn`
    /// wakes the vfork parent from inside the child's `execve`, at
    /// `mm_release`, which the kernel reaches before it has laid the new
    /// environment into the new address space: for a few dozen microseconds
    /// `/proc/<pid>/environ` reads back empty (the `comm` is already the new
    /// program's). A reader cannot tell that from a scrubbed environment, so
    /// it would take the peer for the owner. Every fixture peer is therefore
    /// spawned so that the spawn returns once the kernel reports its
    /// `execve` complete (`exec_witness`), and its marks are read then,
    /// once. The Nexus needs no such wait: its peers are processes that have
    /// already connected to it.
    trait SpawnsMarkedPeer {
        /// Spawns the command marked with `pane`, returning once its new
        /// image runs and its marks are readable.
        fn spawn_marked(&mut self, pane: &str) -> std::process::Child;
        /// Spawns the command marked with `pane`, as `spawn_marked`, and
        /// returns once the first process it starts has exec'd into an
        /// image whose `comm` is `comm`, with that process's id.
        fn spawn_marked_with_child(&mut self, pane: &str, comm: &str)
        -> (std::process::Child, u32);
    }

    impl SpawnsMarkedPeer for std::process::Command {
        fn spawn_marked(&mut self, pane: &str) -> std::process::Child {
            use crate::exec_witness::SpawnsWitnessedExec;
            let child = self
                .env_remove("HERDR_SESSION")
                .env("HERDR_PANE_ID", pane)
                .spawn_after_exec()
                .expect("marked fixture process");
            assert_eq!(
                CallerProcess {
                    process_id: child.id(),
                }
                .marked_pane_id()
                .as_deref(),
                Some(pane),
                "the fixture peer's Herdr marks are readable once its exec completed"
            );
            child
        }

        fn spawn_marked_with_child(
            &mut self,
            pane: &str,
            comm: &str,
        ) -> (std::process::Child, u32) {
            use crate::exec_witness::SpawnsWitnessedExec;
            let (child, started) = self
                .env_remove("HERDR_SESSION")
                .env("HERDR_PANE_ID", pane)
                .spawn_until_child_execs(comm)
                .expect("marked fixture process and its child");
            assert_eq!(
                CallerProcess {
                    process_id: child.id(),
                }
                .marked_pane_id()
                .as_deref(),
                Some(pane),
                "the fixture peer's Herdr marks are readable once its exec completed"
            );
            (child, started)
        }
    }

    /// A process that sleeps in a pane of Herdr's default-session shape,
    /// killed on drop: it carries `HERDR_PANE_ID` alone, and its Herdr
    /// server ancestor is the test process, listening on the fixture
    /// session's socket.
    struct MarkedProcess(std::process::Child);

    impl MarkedProcess {
        /// The program is spawned directly, never through a shell that
        /// `exec`s it: the spawn is witnessed at the one `execve` it makes,
        /// and a second `execve` in that same process reopens the window
        /// — `/proc/<pid>/environ` reads back empty again, which a reader
        /// cannot tell from a scrubbed environment. A shell is spawned only
        /// where the shell itself is the marked process and stays (its
        /// command line ends in another word, so the shell does not turn
        /// its last command into an `exec` of its own accord).
        fn spawn(program: &str, arguments: &[&str], pane: &str) -> Self {
            Self(
                std::process::Command::new(program)
                    .args(arguments)
                    .spawn_marked(pane),
            )
        }
    }

    impl Drop for MarkedProcess {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    #[test]
    fn a_caller_bound_in_the_registry_resolves_with_its_role() {
        let fixture = NexusFixture::new();
        bind_existing_caller(&fixture, "a001", "pane-1");
        fixture.set_agents(vec![codex_agent_in("pane-1", "terminal-pane-1")]);

        assert_eq!(
            fixture.nexus.resolve_caller(pane("pane-1"), None),
            Output::CallerResolved(mind_live())
        );
        assert_eq!(
            fixture
                .nexus
                .resolve_caller(pane("pane-1"), Some(flow_ethos::FlowId("a001".into()))),
            Output::CallerResolved(mind_live())
        );
    }

    #[test]
    fn a_process_in_a_pane_is_found_by_its_own_marks_or_its_ancestors() {
        let fixture = NexusFixture::new();
        bind_existing_caller(&fixture, "a001", "pane-1");
        fixture.set_agents(vec![codex_agent_in("pane-1", "terminal-pane-1")]);
        // The first sleeper carries the pane mark itself; the second shell
        // stays the parent of a sleeper whose environment drops it. Neither
        // carries a session: the session is the one whose socket their
        // Herdr server ancestor listens on.
        let marked = MarkedProcess::spawn("sleep", &["30"], "pane-1");
        // The shell's child is `env` until it execs `sleep` without the
        // marks; the spawn returns once it has.
        let (scrubbed, sleeper) = std::process::Command::new("sh")
            .args(["-c", "env -u HERDR_SESSION -u HERDR_PANE_ID sleep 30; true"])
            .spawn_marked_with_child("pane-2", "sleep");
        let scrubbed = MarkedProcess(scrubbed);
        let marked_process = CallerProcess {
            process_id: marked.0.id(),
        };
        assert_eq!(marked_process.marked_pane(), None);
        assert_eq!(
            marked_process.caller_pane(&fixture.nexus.herdr),
            pane("pane-1")
        );

        assert_eq!(
            fs::read_to_string(format!(
                "/proc/{}/task/{}/children",
                scrubbed.0.id(),
                scrubbed.0.id()
            ))
            .unwrap_or_default()
            .split_whitespace()
            .next(),
            Some(sleeper.to_string().as_str()),
            "the sleeper is the shell's child"
        );
        let sleeper = CallerProcess {
            process_id: sleeper,
        };
        assert_eq!(sleeper.marked_pane_id(), None);
        assert_eq!(sleeper.caller_pane(&fixture.nexus.herdr), pane("pane-2"));

        assert_eq!(
            fixture
                .nexus
                .resolve_caller(marked_process.caller_pane(&fixture.nexus.herdr), None),
            Output::CallerResolved(mind_live())
        );
    }

    /// The Report of a hook built on an earlier contract, a Stop without its
    /// background work, decodes as no Input: it is refused in this
    /// contract's words, naming the calling process and its seat (the pane
    /// it runs in and the flow bound there), and the refusal is recorded,
    /// so Observe.Undecodable shows it to an owner the earlier client
    /// could not answer.
    #[test]
    fn an_undecodable_report_frame_is_recorded_as_a_typed_refusal_with_process_and_seat_and_appears_in_observe()
     {
        use crate::store::ReadsFlowMemory;
        use crate::undecodable::{ObservesUndecodableFrames, ReadsOrdinaryFrames};
        let fixture = NexusFixture::new();
        bind_existing_caller(&fixture, "a001", "pane-1");
        fixture.set_agents(vec![codex_agent_in("pane-1", "terminal-pane-1")]);
        let hook = MarkedProcess::spawn("sleep", &["30"], "pane-1");
        let caller = CallerProcess {
            process_id: hook.0.id(),
        };
        let process = FlowStore::process_identity_for_pid(hook.0.id()).expect("hook identity");
        let earlier = signal_flow_before_request_ids::Query::Report(
            signal_flow_before_request_ids::Report_Data {
                flow_id: "a001".into(),
                event: signal_flow_before_request_ids::Event::Stopped(
                    signal_flow_before_request_ids::NativeStop {
                        native_session_id_option: Some("session-a001".into()),
                        transcript_path_option: Some("/p/session-a001.jsonl".into()),
                        last_assistant_message_option: None,
                    },
                ),
            },
        );
        let frame = rkyv::to_bytes::<rkyv::rancor::Error>(&earlier).expect("earlier frame");

        let refused = fixture
            .nexus
            .ordinary_query(&frame, Some(&process), Some(caller))
            .map(|_| ())
            .map_err(|refused| *refused);
        let Err(Output::FrameRefused(refused)) = refused else {
            panic!("an earlier hook's Report decodes as no Input");
        };
        assert_eq!(
            refused
                .flow_id_option
                .as_ref()
                .map(|value| value.0.as_str()),
            Some("a001")
        );
        assert_eq!(refused.seat_evidence.process, process);
        assert_eq!(
            refused.seat_evidence.seat_pane_option,
            Some(signal_flow::SeatPane {
                herdr_session_name: signal_flow::HerdrSessionName("messaging-build".into()),
                herdr_pane_id: signal_flow::HerdrPaneId("pane-1".into()),
            })
        );

        let mut observed = Vec::new();
        let ended = fixture.nexus.observe_undecodable(
            &std::sync::atomic::AtomicBool::new(false),
            &mut |response| {
                observed.push(response.clone());
                Err("the observer has what it came for".into())
            },
        );
        assert!(ended.is_err());
        assert_eq!(observed, vec![Output::UndecodableObserved(vec![refused])]);
    }

    /// A flow sends through Flow from the process it runs: the sender is
    /// the metaflow Awake as the flow bound in the caller's pane, the request
    /// to a running recipient is queued under that sender. A process in no
    /// bound pane is correctly attributed as Unbound.
    #[test]
    fn a_send_is_authenticated_and_primary_coordination_is_refused() {
        use crate::sending::SendsRequests;
        use crate::store::ReadsFlowMemory;
        use crate::store::metaflow::{SeedsMetaflow, SleepsMetaflows};
        use flow_ethos::Metaflow;
        use signal_flow::{Address, Message, Model, Request, SendRequest, SentBy};
        let fixture = NexusFixture::new();
        bind_existing_caller(&fixture, "a001", "pane-1");
        fixture.set_agents(vec![codex_agent_in("pane-1", "terminal-pane-1")]);
        let address = |aspect: Aspect, topic: &str, model: Model| Address {
            aspect,
            topic: flow_ethos::Topic(topic.into()),
            model,
        };
        let sender = address(Aspect::Mind, "core", Model::Sol);
        let sibling = address(Aspect::Mind, "flow", Model::Sol);
        let field = address(Aspect::Field, "core", Model::Sol);
        let elsewhere = address(Aspect::Psyche, "flow", Model::Sol);
        for (target, flow_number) in [(&sibling, 1), (&field, 2), (&elsewhere, 3)] {
            use crate::generated::memory::SeatActivity;
            let mut node = fixture.node();
            node.flow_id = flow_ethos::FlowId(format!("57000{flow_number}"));
            node.session_id =
                signal_flow::SessionId(format!("01a0b22c-0000-7000-8000-00000057000{flow_number}"));
            let flow_id = node.flow_id.clone();
            node.herdr_route_selection = HerdrRouteSelection::Available(HerdrRoute {
                herdr_session_name: signal_flow::HerdrSessionName("messaging-build".into()),
                herdr_agent_name: signal_flow::HerdrAgentName(format!("test-agent-{flow_number}")),
                herdr_pane_id: signal_flow::HerdrPaneId(format!("w1:p7{flow_number}")),
                herdr_terminal_id: signal_flow::HerdrTerminalId(format!("test-term-{flow_number}")),
            });
            assert!(matches!(
                fixture.nexus.store.register_flow(node),
                Ok(crate::store::FlowRegistration::Registered(_))
            ));
            fixture.native_activity(&flow_id.0, SeatActivity::Working);
            fixture.nexus.store.seed_metaflow(Metaflow {
                address: target.clone(),
                state: flow_ethos::State::Awake(flow_id),
                past: flow_ethos::Past(vec![]),
                queue: flow_ethos::Queue(vec![]),
            });
        }
        let caller = MarkedProcess::spawn("sleep", &["30"], "pane-1");
        let peer = FlowStore::process_identity_for_pid(caller.0.id()).expect("caller identity");
        let send = |recipient: Address, request: Request, peer: &signal_flow::Process| {
            fixture
                .nexus
                .send_request(
                    SendRequest {
                        address: recipient,
                        sendable_message: sendable_message(Message::Soft(request)),
                    },
                    Some(peer),
                )
                .response
        };
        let order = Request::Order("Review the drain fix".into());
        assert!(matches!(
            send(sibling.clone(), order.clone(), &peer),
            Output::SendAccepted(_)
        ));
        assert!(matches!(
            send(field.clone(), Request::Notice("released".into()), &peer),
            Output::SendAccepted(_)
        ));
        assert!(matches!(
            send(elsewhere, order.clone(), &peer),
            Output::SendAccepted(_)
        ));
        assert!(matches!(
            send(
                sibling.clone(),
                Request::Result(flow_ethos::ResultPayload::Answered(
                    flow_ethos::ResultPayload_Answered_Data {
                        delivery_id: flow_ethos::DeliveryId(0),
                        request_id: flow_ethos::RequestId("none".into()),
                        string: "done".into(),
                    },
                )),
                &peer
            ),
            Output::SendRefused(signal_flow::VisibleRefusal::Unresolved)
        ));
        let queue = fixture
            .nexus
            .store
            .metaflow(&sibling)
            .expect("metaflow reads")
            .expect("metaflow held")
            .queue;
        let [queued] = queue.0.as_slice() else {
            panic!("one request is queued: {queue:?}")
        };
        assert_eq!(queued.delivery_id, flow_ethos::DeliveryId(1));
        assert_eq!(queued.request_id.0.len(), 4);
        assert!(
            queued
                .request_id
                .0
                .bytes()
                .all(|byte| byte.is_ascii_digit() || byte.is_ascii_lowercase())
        );
        assert_eq!(queued.sent_by, SentBy::Sender(sender));
        assert_eq!(queued.delivery, flow_ethos::Delivery::Queue);
        assert_eq!(queued.message, Message::Soft(order.clone()));
        let stranger = MarkedProcess::spawn("sleep", &["30"], "pane-9");
        let stranger =
            FlowStore::process_identity_for_pid(stranger.0.id()).expect("stranger identity");
        // A caller in no flow sends as Unbound and is served.
        assert!(matches!(
            send(sibling.clone(), order, &stranger),
            Output::SendAccepted(_)
        ));
        let queue = fixture
            .nexus
            .store
            .metaflow(&sibling)
            .expect("metaflow reads")
            .expect("metaflow held")
            .queue;
        assert_eq!(
            queue.0.last().map(|entry| entry.sent_by.clone()),
            Some(SentBy::Unbound)
        );
    }

    /// Result correlation uses only the reverse route and the exact typed
    /// Order retained in the delivery ledger, whoever answers. Missing and
    /// misaddressed matches leave every retained request untouched.
    #[test]
    fn a_result_resolves_one_owned_request_id_and_refuses_missing_or_foreign_ids() {
        use crate::store::RecordsLogicalDeliveries;
        use crate::store::metaflow::SeedsMetaflow;
        use flow_ethos::{ResultPayload, State};
        use signal_flow::{
            Address, Message, Model, PrivateSendResponse, Refusal, SendableMessage,
            SendableRequest, SentBy,
        };

        let fixture = NexusFixture::new();
        let at = |topic: &str| Address {
            aspect: Aspect::Mind,
            topic: flow_ethos::Topic(topic.into()),
            model: Model::Sol,
        };
        let sender = at("resultSender");
        let recipient = at("resultRecipient");
        let stranger = at("resultStranger");
        for address in [&sender, &recipient, &stranger] {
            fixture.nexus.store.seed_metaflow(flow_ethos::Metaflow {
                address: address.clone(),
                state: State::Asleep,
                past: flow_ethos::Past(vec![]),
                queue: flow_ethos::Queue(vec![]),
            });
        }
        let PrivateSendResponse::SendAccepted(accepted) = fixture
            .nexus
            .store
            .accept_logical_delivery(
                &recipient,
                SentBy::Sender(sender.clone()),
                flow_ethos::Delivery::Queue,
                Message::Soft(flow_ethos::Request::Question("Review".into())),
                None,
            )
            .expect("question admission")
        else {
            panic!("question accepted")
        };
        fixture
            .nexus
            .store
            .transition_logical_delivery(
                &accepted.delivery_id,
                signal_flow::DeliveryState::Uncertain,
            )
            .expect("question reaches an answerable state");
        let result = |request_id: String| {
            SendableMessage::Soft(SendableRequest::Result(
                signal_flow::SendableRequest_Result_Data {
                    request_id: flow_ethos::RequestId(request_id),
                    string: "done".into(),
                },
            ))
        };
        assert!(matches!(
            fixture
                .nexus
                .store
                .resolve_sendable_message(result(accepted.request_id.clone().0)),
            Ok(Ok(Message::Soft(flow_ethos::Request::Result(
                ResultPayload::Answered(_)
            ))))
        ));
        assert_eq!(
            fixture
                .nexus
                .store
                .resolve_sendable_message(result("none".into()))
                .unwrap(),
            Err(Refusal::Unresolved)
        );
    }

    #[test]
    fn archive_waits_for_its_answer_then_each_sender_archives_its_own_request() {
        use crate::store::logical_delivery::RecordsLogicalDeliveries;
        use crate::store::metaflow::SeedsMetaflow;
        use flow_ethos::{ResultPayload, State};
        use signal_flow::{
            Address, ArchiveRejection, Message, Model, PrivateSendResponse, SendableMessage,
            SendableRequest, SentBy,
        };

        let fixture = NexusFixture::new();
        let at = |topic: &str| Address {
            aspect: Aspect::Mind,
            topic: flow_ethos::Topic(topic.into()),
            model: Model::Sol,
        };
        let sender = at("archiveQuestionSender");
        let recipient = at("archiveQuestionRecipient");
        for address in [&sender, &recipient] {
            fixture.nexus.store.seed_metaflow(flow_ethos::Metaflow {
                address: address.clone(),
                state: State::Asleep,
                past: flow_ethos::Past(vec![]),
                queue: flow_ethos::Queue(vec![]),
            });
        }
        let PrivateSendResponse::SendAccepted(question) = fixture
            .nexus
            .store
            .accept_logical_delivery(
                &recipient,
                SentBy::Sender(sender.clone()),
                flow_ethos::Delivery::Queue,
                Message::Soft(flow_ethos::Request::Question("Review".into())),
                None,
            )
            .expect("question admits")
        else {
            panic!("question accepted")
        };
        fixture
            .nexus
            .store
            .transition_logical_delivery(
                &question.delivery_id,
                signal_flow::DeliveryState::Delivered(signal_flow::NativeReceipt {
                    harness_kind: signal_flow::HarnessKind::Codex,
                    native_session_id: signal_flow::NativeSessionId(
                        "archive-question-session".into(),
                    ),
                    native_prompt_id: signal_flow::NativePromptId("archive-question-prompt".into()),
                }),
            )
            .expect("question delivered");
        let resolved = fixture
            .nexus
            .store
            .resolve_sendable_message(SendableMessage::Soft(SendableRequest::Result(
                signal_flow::SendableRequest_Result_Data {
                    request_id: question.request_id.clone(),
                    string: "done".into(),
                },
            )))
            .expect("answer resolves")
            .expect("answer is authorized");
        assert!(matches!(
            resolved,
            Message::Soft(flow_ethos::Request::Result(ResultPayload::Answered(_)))
        ));
        let PrivateSendResponse::SendAccepted(answer) = fixture
            .nexus
            .store
            .accept_logical_delivery(
                &sender,
                SentBy::Sender(recipient.clone()),
                flow_ethos::Delivery::Queue,
                resolved,
                None,
            )
            .expect("answer admits")
        else {
            panic!("answer accepted")
        };
        assert_eq!(
            fixture
                .nexus
                .store
                .archive_request(&question.request_id.0)
                .expect("archive checks answer"),
            Err(ArchiveRejection::NotYet(
                signal_flow::ArchiveHold::AnswerUndelivered
            ))
        );
        fixture
            .nexus
            .store
            .transition_logical_delivery(
                &answer.delivery_id,
                signal_flow::DeliveryState::Delivered(signal_flow::NativeReceipt {
                    harness_kind: signal_flow::HarnessKind::Codex,
                    native_session_id: signal_flow::NativeSessionId(
                        "archive-answer-session".into(),
                    ),
                    native_prompt_id: signal_flow::NativePromptId("archive-answer-prompt".into()),
                }),
            )
            .expect("answer delivered");
        assert_eq!(
            fixture
                .nexus
                .store
                .archive_request(&answer.request_id.0)
                .expect("answer archives"),
            Ok(())
        );
        assert_eq!(
            fixture
                .nexus
                .store
                .archive_request(&question.request_id.0)
                .expect("question archives"),
            Ok(())
        );
    }

    /// Done resolution is the same exact typed operation for Tasks. The
    /// resolved private task key and its new delivery enter one atomic
    /// admission; repeating the public Done cannot close another task.
    #[test]
    fn a_done_closes_one_owned_task_id_once() {
        use crate::store::RecordsLogicalDeliveries;
        use crate::store::metaflow::SeedsMetaflow;
        use flow_ethos::{AnswerableTask, DonePayload, State};
        use signal_flow::{
            Address, Message, Model, PrivateSendResponse, Refusal, SendableMessage,
            SendableRequest, SentBy,
        };

        let fixture = NexusFixture::new();
        let at = |topic: &str| Address {
            aspect: Aspect::Mind,
            topic: flow_ethos::Topic(topic.into()),
            model: Model::Sol,
        };
        let sender = at("taskSender");
        let recipient = at("taskRecipient");
        for address in [&sender, &recipient] {
            fixture.nexus.store.seed_metaflow(flow_ethos::Metaflow {
                address: address.clone(),
                state: State::Asleep,
                past: flow_ethos::Past(vec![]),
                queue: flow_ethos::Queue(vec![]),
            });
        }
        let task = AnswerableTask {
            minutes: flow_ethos::Minutes(5),
            string: "Do it".into(),
        };
        let PrivateSendResponse::SendAccepted(accepted) = fixture
            .nexus
            .store
            .accept_logical_delivery(
                &recipient,
                SentBy::Sender(sender.clone()),
                flow_ethos::Delivery::Queue,
                Message::Soft(flow_ethos::Request::Task(task)),
                None,
            )
            .expect("task admission")
        else {
            panic!("task accepted")
        };
        fixture
            .nexus
            .store
            .transition_logical_delivery(
                &accepted.delivery_id,
                signal_flow::DeliveryState::Delivered(signal_flow::NativeReceipt {
                    harness_kind: signal_flow::HarnessKind::Codex,
                    native_session_id: signal_flow::NativeSessionId(
                        "answerable-task-session".into(),
                    ),
                    native_prompt_id: signal_flow::NativePromptId("answerable-task-turn".into()),
                }),
            )
            .expect("task reaches an answerable state");
        let done = || {
            SendableMessage::Soft(SendableRequest::Done(
                signal_flow::SendableRequest_Done_Data {
                    request_id: accepted.request_id.clone(),
                    string: "done".into(),
                },
            ))
        };
        let private_done = fixture
            .nexus
            .store
            .resolve_sendable_message(done())
            .expect("done resolution")
            .expect("task id resolves");
        assert!(matches!(
            &private_done,
            Message::Soft(flow_ethos::Request::Done(DonePayload::Answered(_)))
        ));
        assert!(matches!(
            fixture
                .nexus
                .store
                .accept_logical_delivery(
                    &sender,
                    SentBy::Sender(recipient.clone()),
                    flow_ethos::Delivery::Queue,
                    private_done,
                    None
                )
                .expect("done admission"),
            PrivateSendResponse::SendAccepted(_)
        ));
        assert_eq!(
            fixture
                .nexus
                .store
                .resolve_sendable_message(done())
                .unwrap(),
            Err(Refusal::Unresolved)
        );
    }

    /// A profile is composed from the declaration. Only Start can start
    /// a down address; Launch keeps the declared live replacement path.
    #[test]
    fn a_launch_is_composed_from_the_declaration_or_refused_undeclared() {
        use crate::sending::LaunchesDeclared;
        use crate::store::faculty_fixture::{NamesFixtureFaculty, RegistersFixtureNames};
        use meta_signal_flow::{ConfigurationChange, ConfigureMetaflow, ConfigureModel};
        use signal_flow::{Address, LaunchRequest, Model};
        let fixture = NexusFixture::new();
        let declared = Address {
            aspect: Aspect::Field,
            topic: flow_ethos::Topic("publisher".into()),
            model: Model::Terra,
        };
        let declarations = vec![ConfigureMetaflow {
            faculty: declared.fixture_faculty(),
            effort: meta_signal_flow::Effort::Default,
            leave_outs: signal_flow::LeaveOuts(Vec::new()),
            root_option: None,
            address: declared.clone(),
            system_modules: signal_flow::SystemModules(vec![signal_flow::ModuleIdentity(
                "spirit:core:0".into(),
            )]),
            prompt_modules: signal_flow::PromptModules(vec![signal_flow::ModuleIdentity(
                "knowledge:flow:0".into(),
            )]),
            flow_kind: signal_flow::FlowKind::Regular,
            tool_set: signal_flow::ToolSet::Default,
            continuity: meta_signal_flow::Continuity::OneShot,
            refresh_mode: meta_signal_flow::RefreshMode::Automatic,
            purpose: meta_signal_flow::Purpose("Publishes the books.".into()),
            records: meta_signal_flow::Records(vec![meta_signal_flow::RecordPath(
                "flows/a68420/vision/flow.md".into(),
            )]),
        }];
        assert!(matches!(
            fixture
                .nexus
                .dispatch_meta(meta_signal_flow::Input::Configure(
                    declarations.fixture_domains()
                )),
            meta_signal_flow::Output::Configured(_)
        ));
        assert!(matches!(
            fixture
                .nexus
                .dispatch_meta(meta_signal_flow::Input::Configure(
                    ConfigurationChange::Metaflows(declarations)
                )),
            meta_signal_flow::Output::Configured(_)
        ));
        assert!(matches!(
            fixture
                .nexus
                .dispatch_meta(meta_signal_flow::Input::Configure(
                    ConfigurationChange::Models(vec![ConfigureModel {
                        model: Model::Terra,
                        native: meta_signal_flow::Native("gpt-6.1-terra".into()),
                    }])
                )),
            meta_signal_flow::Output::Configured(_)
        ));
        let launch = |address: Address| LaunchRequest {
            address,
            remembering: signal_flow::Remembering::Predecessors(signal_flow::RememberingDepth(1)),
            instruction_prompt: signal_flow::InstructionPrompt(
                "Publish the newest edition.".into(),
            ),
        };
        let Ok((profile, None)) = fixture
            .nexus
            .declared_profile(launch(declared.clone()), false)
        else {
            panic!("a declared down Address has a profile but no predecessor");
        };
        assert!(matches!(
            fixture.nexus.declared_launch(launch(declared.clone())),
            Err(refusal) if *refusal == Output::StartRejected(StartRejection::StartRequired)
        ));
        assert_eq!(profile.address, declared);
        assert_eq!(
            profile.system_modules.0,
            vec![signal_flow::ModuleIdentity("spirit:core:0".to_owned())]
        );
        assert_eq!(
            profile.prompt_modules.0,
            vec![signal_flow::ModuleIdentity("knowledge:flow:0".to_owned())]
        );
        assert_eq!(
            profile.model_name,
            flow_ethos::ModelName("gpt-6.1-terra".into())
        );
        assert_eq!(profile.effort, signal_flow::Effort("low".into()));
        assert_eq!(profile.flow_id_option, None);
        // Every launch opens in the one Herdr session the Nexus declares,
        // whoever asks: the fixture's live session, then another declared.
        assert_eq!(
            profile.herdr_session_name,
            signal_flow::HerdrSessionName("messaging-build".into())
        );
        fixture.declare_launch_session("declaredSession");
        let Ok((redeclared, None)) = fixture
            .nexus
            .declared_profile(launch(declared.clone()), false)
        else {
            panic!("the profile still composes after the launch session changes");
        };
        assert_eq!(
            redeclared.herdr_session_name,
            signal_flow::HerdrSessionName("declaredSession".into())
        );
        fixture.declare_launch_session("messaging-build");
        assert_eq!(
            profile.instruction_prompt,
            signal_flow::InstructionPrompt(
                "Publishes the books.\n\nPublish the newest edition.".into()
            )
        );
        assert_eq!(
            profile.remembering,
            signal_flow::Remembering::Predecessors(signal_flow::RememberingDepth(1)),
            "the Launch's Remembering is the profile's"
        );
        fixture.set_agents(vec![fixture.current_agent()]);
        fixture.register_with(FlowLifecycle::Active);
        {
            use crate::store::metaflow::SeedsMetaflow;
            fixture.nexus.store.seed_metaflow(flow_ethos::Metaflow {
                address: declared.clone(),
                state: flow_ethos::State::Awake(fixture.node().flow_id),
                past: flow_ethos::Past(vec![]),
                queue: flow_ethos::Queue(vec![]),
            });
        }
        assert!(matches!(
            fixture.nexus.declared_launch(launch(declared)),
            Ok(Input::Replace(profile)) if profile.flow_id_option == Some(fixture.node().flow_id)
        ));
        assert_eq!(
            fixture.nexus.dispatch(Input::Launch(launch(Address {
                aspect: Aspect::Mind,
                topic: flow_ethos::Topic("nowhere".into()),
                model: Model::Sol,
            }))),
            Output::StartRejected(StartRejection::Undeclared)
        );
    }

    /// A Start's origin is derived from its calling process as Identify
    /// resolves a caller: the one flow bound in the peer's pane, with its
    /// native session. A process in no bound pane, or a peer not read, is
    /// Unbound: recorded as such, never refused.
    #[test]
    fn a_start_origin_is_the_bound_flow_in_the_callers_pane_or_unbound() {
        use crate::generated::starter::DerivesOrigin;
        use crate::store::ReadsFlowRows;
        let fixture = NexusFixture::new();
        bind_existing_caller(&fixture, "a001", "pane-1");
        fixture.set_agents(vec![codex_agent_in("pane-1", "terminal-pane-1")]);
        let bound = MarkedProcess::spawn("sleep", &["30"], "pane-1");
        let unbound = MarkedProcess::spawn("sleep", &["30"], "pane-9");
        let session_id = fixture
            .nexus
            .store
            .flow_node("a001")
            .unwrap()
            .expect("the bound flow's row")
            .session_id;
        assert_eq!(
            fixture.nexus.origin_of(Some(CallerProcess {
                process_id: bound.0.id(),
            })),
            Origin::Flow(FlowOrigin {
                flow_id: flow_ethos::FlowId("a001".into()),
                session_id,
            })
        );
        assert_eq!(
            fixture.nexus.origin_of(Some(CallerProcess {
                process_id: unbound.0.id(),
            })),
            Origin::Unbound
        );
        assert_eq!(
            fixture.nexus.origin_of(None::<CallerProcess>),
            Origin::Unbound
        );
    }

    /// A Herdr server that listens on the sockets of two listed sessions
    /// does not say which one its pane is in: the pane is not found, and no
    /// flow is named.
    #[test]
    fn a_pane_id_whose_herdr_server_serves_two_sessions_names_no_pane() {
        let fixture = NexusFixture::new();
        bind_existing_caller(&fixture, "a001", "pane-1");
        fixture.set_agents(vec![codex_agent_in("pane-1", "terminal-pane-1")]);
        let marked = MarkedProcess::spawn("sleep", &["30"], "pane-1");
        let marked_process = CallerProcess {
            process_id: marked.0.id(),
        };
        assert_eq!(
            marked_process.caller_pane(&fixture.nexus.herdr),
            pane("pane-1")
        );

        let herdr_config = fixture.directory.path().join("herdr-config");
        let other_socket = herdr_config.join("sessions/other/herdr.sock");
        fs::create_dir_all(other_socket.parent().unwrap()).unwrap();
        let _other_server = UnixListener::bind(&other_socket).unwrap();
        fixture.list_herdr_sessions(&[
            ("default", herdr_config.join("herdr.sock")),
            (
                "messaging-build",
                herdr_config.join("sessions/messaging-build/herdr.sock"),
            ),
            ("other", other_socket),
        ]);
        assert_eq!(marked_process.caller_pane(&fixture.nexus.herdr), None);
        assert_eq!(
            fixture
                .nexus
                .resolve_caller(marked_process.caller_pane(&fixture.nexus.herdr), None),
            Output::CallerResolutionRejected(signal_flow::CallerResolutionRejection::CallerUnknown)
        );
    }

    /// The Herdr server is known by the session socket it serves, never by
    /// its binary: the `herdr` this Nexus runs (here the fixture script, as
    /// on a host where a wrapper on `PATH` stands before Herdr's own binary)
    /// is not the binary the server runs, and a process between the peer and
    /// the server that serves no session is walked past.
    #[test]
    fn a_pane_id_names_the_session_its_server_serves_whatever_herdr_path_names() {
        let fixture = NexusFixture::new();
        bind_existing_caller(&fixture, "a001", "pane-1");
        fixture.set_agents(vec![codex_agent_in("pane-1", "terminal-pane-1")]);
        let server = fs::canonicalize(std::env::current_exe().unwrap()).unwrap();
        let herdr_cli = fs::canonicalize(&fixture.snapshot_program).unwrap();
        assert_ne!(herdr_cli, server);

        // The spawn returns once the shell's child has exec'd `sleep`.
        let (shell, child) = std::process::Command::new("sh")
            .args(["-c", "sleep 30; true"])
            .spawn_marked_with_child("pane-1", "sleep");
        let _shell = MarkedProcess(shell);
        let peer = CallerProcess { process_id: child };
        assert_eq!(peer.marked_pane_id().as_deref(), Some("pane-1"));
        assert_eq!(peer.caller_pane(&fixture.nexus.herdr), pane("pane-1"));
        assert_eq!(
            fixture
                .nexus
                .resolve_caller(peer.caller_pane(&fixture.nexus.herdr), None),
            Output::CallerResolved(mind_live())
        );
    }

    #[test]
    fn an_unbound_peer_is_caller_unknown() {
        let fixture = NexusFixture::new();
        bind_existing_caller(&fixture, "a001", "pane-1");
        fixture.set_agents(vec![
            codex_agent_in("pane-1", "terminal-pane-1"),
            codex_agent_in("pane-9", "terminal-pane-9"),
        ]);
        let unknown =
            Output::CallerResolutionRejected(signal_flow::CallerResolutionRejection::CallerUnknown);

        // A pane the registry binds no flow to.
        assert_eq!(fixture.nexus.resolve_caller(pane("pane-9"), None), unknown);
        // A peer outside any Herdr pane.
        assert_eq!(fixture.nexus.resolve_caller(None, None), unknown);
        // A dispatch has no connection, so no peer.
        assert_eq!(fixture.nexus.dispatch(Input::ResolveCaller(None)), unknown);
        // Herdr reused the pane ID for a new terminal: the binding is gone.
        fixture.set_agents(vec![codex_agent_in("pane-1", "terminal-new")]);
        assert_eq!(fixture.nexus.resolve_caller(pane("pane-1"), None), unknown);
    }

    #[test]
    fn a_claimed_flow_id_that_differs_is_caller_mismatch() {
        let fixture = NexusFixture::new();
        bind_existing_caller(&fixture, "a001", "pane-1");
        fixture.set_agents(vec![codex_agent_in("pane-1", "terminal-pane-1")]);
        assert_eq!(
            fixture.nexus.resolve_caller(
                pane("pane-1"),
                Some(flow_ethos::FlowId("field-other".into()))
            ),
            Output::CallerResolutionRejected(
                signal_flow::CallerResolutionRejection::CallerMismatch(mind_live())
            )
        );
    }

    #[test]
    fn matching_meta_cli_reads_configuration_and_populated_metadata_over_the_server() {
        use crate::store::events::RecordsHarnessEvents;
        use signal_flow::Event;
        let fixture = NexusFixture::new();
        bind_existing_caller(&fixture, "a001", "pane-1");
        fixture
            .nexus
            .store
            .record_event(
                "a001",
                Event::Stopped(signal_flow::NativeStop {
                    native_session_id_option: Some(signal_flow::NativeSessionId(
                        "cli-session".into(),
                    )),
                    transcript_path_option: Some(signal_flow::TranscriptPath(
                        "/fixture/cli-transcript".into(),
                    )),
                    last_assistant_message_option: signal_flow::LastAssistantMessageOption(Some(
                        "CLI_BODY_MUST_BE_ABSENT".into(),
                    )),
                    background_work: signal_flow::BackgroundWork(vec![]),
                }),
            )
            .unwrap();
        let directory = tempfile::tempdir().unwrap();
        let runtime = directory.path().join("runtime");
        let configuration = directory.path().join("configuration");
        // The Runtime is the one the place file holds, not a default under
        // XDG_RUNTIME_DIR, which the CLI does not read.
        let socket = runtime.join("elsewhere/flow-meta.sock");
        fs::create_dir_all(socket.parent().unwrap()).unwrap();
        fs::create_dir_all(configuration.join("nexus")).unwrap();
        fs::write(configuration.join("nexus/flow-nexus.datom"), "{ main }").unwrap();
        {
            use crate::place::WritesTestPlaceFile;
            crate::place::PlaceName("main".into())
                .write_place_file(&configuration, socket.parent().unwrap());
        }
        let listener = UnixListener::bind(&socket).unwrap();
        listener.set_nonblocking(true).unwrap();
        let executable = std::env::current_exe().unwrap();
        let directory = executable.parent().unwrap();
        let binary = [Some(directory), directory.parent()]
            .into_iter()
            .flatten()
            .map(|path| path.join("flow-meta"))
            .find(|path| path.is_file())
            .expect("build the matching flow-meta client before the process witness");
        std::thread::scope(|scope| {
            let server = scope.spawn(|| {
                use std::io::ErrorKind;
                use std::time::{Duration, Instant};
                for _ in 0..2 {
                    let deadline = Instant::now() + Duration::from_secs(5);
                    let peer = loop {
                        match listener.accept() {
                            Ok((peer, _)) => break peer,
                            Err(error) if error.kind() == ErrorKind::WouldBlock => {
                                assert!(Instant::now() < deadline, "meta client did not connect");
                                std::thread::sleep(Duration::from_millis(10));
                            }
                            Err(error) => panic!("meta fixture accept failed: {error}"),
                        }
                    };
                    Connection {
                        peer,
                        process: None,
                        entrance: crate::SignalEntrance::Direct,
                    }
                    .serve_meta(&fixture.nexus)
                    .unwrap();
                }
            });
            for query in ["Configuration", "ReadEvents.a001"] {
                let output = std::process::Command::new(&binary)
                    .env_clear()
                    .env("XDG_CONFIG_HOME", &configuration)
                    .arg(query)
                    .output()
                    .expect("matching actual meta CLI runs");
                assert!(output.status.success(), "{output:?}");
                let text = String::from_utf8(output.stdout).unwrap();
                if query == "Configuration" {
                    assert!(text.starts_with("Configuration."), "{text}");
                } else {
                    assert!(text.starts_with("EventsRead."), "{text}");
                    assert!(
                        text.contains("cli-session") && text.contains("/fixture/cli-transcript"),
                        "{text}"
                    );
                    assert!(!text.contains("CLI_BODY_MUST_BE_ABSENT"), "{text}");
                    println!("MATCHED_META_CLI_POPULATED_READ_EVENTS={text}");
                }
            }
            server.join().unwrap();
        });
    }

    #[test]
    fn meta_connection_settles_contract_before_decoding_queries() {
        use signal::Contracted;
        for greeting in [
            meta_signal_flow::Input::greeting(),
            meta_signal_flow_77::Query::greeting(),
            // The ordinary 61 greeting is no meta greeting either.
            signal_flow::Input::greeting(),
        ] {
            let fixture = NexusFixture::new();
            let (peer, mut client) = UnixStream::pair().unwrap();
            client
                .set_read_timeout(Some(Duration::from_secs(3)))
                .unwrap();
            std::thread::scope(|scope| {
                let server = scope.spawn(|| {
                    Connection {
                        peer,
                        process: None,
                        entrance: crate::SignalEntrance::Direct,
                    }
                    .serve_meta(&fixture.nexus)
                });
                client
                    .write_frame(&rkyv::to_bytes::<rkyv::rancor::Error>(&greeting).unwrap())
                    .unwrap();
                let receipt = rkyv::from_bytes::<signal::HandshakeReceipt, rkyv::rancor::Error>(
                    &client.read_frame().unwrap(),
                )
                .unwrap();
                if greeting == meta_signal_flow::Input::greeting() {
                    assert_eq!(
                        receipt,
                        signal::HandshakeReceipt::Greeted(
                            meta_signal_flow::Input::contract_digest()
                        )
                    );
                    client
                        .write_frame(
                            &rkyv::to_bytes::<rkyv::rancor::Error>(
                                &meta_signal_flow::Input::Configuration,
                            )
                            .unwrap(),
                        )
                        .unwrap();
                    let response =
                        rkyv::from_bytes::<meta_signal_flow::Output, rkyv::rancor::Error>(
                            &client.read_frame().unwrap(),
                        )
                        .unwrap();
                    assert!(matches!(
                        response,
                        meta_signal_flow::Output::Configuration(_)
                    ));
                    assert!(server.join().unwrap().is_ok());
                } else {
                    assert_eq!(
                        receipt,
                        signal::HandshakeReceipt::ContractMismatch(
                            meta_signal_flow::Input::contract_digest()
                        )
                    );
                    assert!(
                        server
                            .join()
                            .unwrap()
                            .unwrap_err()
                            .contains("meta greeting refused")
                    );
                    assert!(
                        client.read_frame().is_err(),
                        "refusal closes before any Input is decoded"
                    );
                    // The refusal is recorded as the ordinary socket records
                    // its own: one record, metadata alone.
                    use crate::store::undecodable_frame::RecordsUndecodableFrames;
                    assert_eq!(fixture.nexus.store.undecodable_frames().unwrap().len(), 1);
                }
            });
        }

        use crate::store::ReadsFlowRows;
        let fixture = NexusFixture::new();
        bind_existing_caller(&fixture, "a001", "pane-1");
        let before = fixture.nexus.store.flow_node("a001").unwrap();
        let (peer, mut client) = UnixStream::pair().unwrap();
        client
            .write_frame(
                &rkyv::to_bytes::<rkyv::rancor::Error>(&meta_signal_flow_77::Query::Retire(
                    retained_flow_ethos::FlowId("a001".into()),
                ))
                .unwrap(),
            )
            .unwrap();
        let result = Connection {
            peer,
            process: None,
            entrance: crate::SignalEntrance::Direct,
        }
        .serve_meta(&fixture.nexus);
        assert!(result.unwrap_err().contains("meta greeting refused"));
        let receipt = rkyv::from_bytes::<signal::HandshakeReceipt, rkyv::rancor::Error>(
            &client.read_frame().unwrap(),
        )
        .unwrap();
        assert_eq!(
            receipt,
            signal::HandshakeReceipt::ContractMismatch(meta_signal_flow::Input::contract_digest())
        );
        assert!(
            client.read_frame().is_err(),
            "raw legacy queries are closed without dispatch"
        );
        assert_eq!(
            fixture.nexus.store.flow_node("a001").unwrap(),
            before,
            "the raw Retire query never takes effect"
        );
    }

    #[test]
    fn the_kernel_names_the_peer_of_a_connection() {
        let (ours, theirs) = std::os::unix::net::UnixStream::pair().expect("socket pair");
        let own = Some(CallerProcess {
            process_id: std::process::id(),
        });
        assert_eq!(ours.peer_process(), own);
        assert_eq!(theirs.peer_process(), own);
    }
    #[test]
    fn agent_connection_cancellation_releases_quiet_subscriptions_without_exit() {
        use crate::HoldsStopRequest;
        use crate::observation_lifetime::ServesCancellableObservation;
        use crate::observe_agent::ObservesAgent;
        use std::sync::mpsc;
        {
            for stop in [false, true] {
                let fixture = NexusFixture::new();
                bind_existing_caller(&fixture, "a001", "pane-1");
                use crate::generated::memory::{SeatActivity, SeatStanding};
                use crate::store::current_seat::RecordsCurrentSeats;
                fixture
                    .nexus
                    .store
                    .record_observation("a001", Some(SeatStanding::Alive(SeatActivity::Working)))
                    .unwrap();
                fixture.set_agents(vec![codex_agent_in("pane-1", "terminal-pane-1")]);
                let (peer, client) = UnixStream::pair().unwrap();
                let (sent, received) = mpsc::channel();
                std::thread::scope(|scope| {
                    let nexus = &fixture.nexus;
                    let observer = scope.spawn(move || {
                        let mut connection = Connection::accepted(peer).unwrap();
                        connection.serve_cancellable_observation(
                            nexus,
                            &mut |cancellation, _peer| {
                                nexus.observe_agent("a001", cancellation, &mut |response| {
                                    sent.send(response.clone()).unwrap();
                                    Ok(())
                                })
                            },
                        )
                    });
                    let opening = received.recv_timeout(Duration::from_secs(3)).unwrap();
                    assert!(matches!(
                        opening,
                        Output::AgentObserved(signal_flow::AgentObservation {
                            agent_state: signal_flow::AgentState::Working,
                            ..
                        })
                    ));
                    if stop {
                        nexus.stopping.request();
                    } else {
                        drop(client);
                    }
                    let result = observer.join().unwrap();
                    assert!(result.unwrap_err().contains(if stop {
                        "NexusStopped"
                    } else {
                        "PeerClosed"
                    }));
                    assert!(
                        received.try_recv().is_err(),
                        "cancellation never emits Gone"
                    );
                });
                assert_eq!(fixture.lifecycle("a001"), FlowLifecycle::Active);
            }
        }
    }

    #[test]
    fn pending_launch_connection_releases_on_peer_close_or_stop() {
        use crate::HoldsStopRequest;
        use crate::launching::ObservesLaunch;
        use crate::observation_lifetime::ServesCancellableObservation;
        use std::sync::mpsc;
        for stop in [false, true] {
            let fixture = NexusFixture::new();
            let staged = fixture.staged_launch("pending-observation", None);
            staged.reserve(&fixture.nexus);
            let (peer, client) = UnixStream::pair().unwrap();
            let (sent, received) = mpsc::channel();
            let (done, finished) = mpsc::channel();
            std::thread::scope(|scope| {
                let nexus = &fixture.nexus;
                let observer = scope.spawn(move || {
                    let mut connection = Connection::accepted(peer).unwrap();
                    let result = connection.serve_cancellable_observation(
                        nexus,
                        &mut |cancellation, _peer| {
                            nexus.observe_launch(
                                "pending-observation",
                                cancellation,
                                &mut |response| {
                                    sent.send(response.clone()).unwrap();
                                    Ok(())
                                },
                            )
                        },
                    );
                    done.send(result).unwrap();
                });
                assert!(matches!(
                    received.recv_timeout(Duration::from_secs(3)).unwrap(),
                    Output::LaunchInspected(_)
                ));
                if stop {
                    nexus.stopping.request();
                } else {
                    drop(client);
                }
                assert!(
                    finished
                        .recv_timeout(Duration::from_secs(3))
                        .unwrap()
                        .is_err()
                );
                observer.join().unwrap();
            });
        }
    }

    #[test]
    fn agent_subscription_ignores_herdr_activity_and_delivers_current_harness_events() {
        use crate::generated::memory::{SeatActivity, SeatStanding};
        use crate::observation_lifetime::ServesCancellableObservation;
        use crate::observe_agent::ObservesAgent;
        use crate::store::current_seat::RecordsCurrentSeats;
        use std::sync::mpsc;
        let fixture = NexusFixture::new();
        bind_existing_caller(&fixture, "a001", "pane-1");
        let mut pane = codex_agent_in("pane-1", "terminal-pane-1");
        pane["agent_status"] = serde_json::json!("idle");
        fixture.set_agents(vec![pane]);
        fixture
            .nexus
            .store
            .record_observation("a001", Some(SeatStanding::Alive(SeatActivity::Working)))
            .unwrap();
        let (peer, _client) = UnixStream::pair().unwrap();
        let (sent, received) = mpsc::channel();
        let (done, finished) = mpsc::channel();
        std::thread::scope(|scope| {
            let nexus = &fixture.nexus;
            let observer = scope.spawn(move || {
                let mut connection = Connection::accepted(peer).unwrap();
                let result =
                    connection.serve_cancellable_observation(nexus, &mut |cancellation, _peer| {
                        nexus.observe_agent("a001", cancellation, &mut |response| {
                            sent.send(response.clone()).unwrap();
                            Ok(())
                        })
                    });
                done.send(result).unwrap();
            });
            assert!(matches!(
                received.recv_timeout(Duration::from_secs(3)).unwrap(),
                Output::AgentObserved(signal_flow::AgentObservation {
                    agent_state: signal_flow::AgentState::Working,
                    ..
                })
            ));
            fixture.set_agents(vec![codex_agent_in("pane-1", "terminal-pane-1")]);
            nexus
                .store
                .record_observation("a001", Some(SeatStanding::Alive(SeatActivity::Resting)))
                .unwrap();
            assert!(matches!(
                received.recv_timeout(Duration::from_secs(3)).unwrap(),
                Output::AgentObserved(signal_flow::AgentObservation {
                    agent_state: signal_flow::AgentState::Idle,
                    ..
                })
            ));
            nexus
                .store
                .record_observation("a001", Some(SeatStanding::Ended))
                .unwrap();
            assert!(matches!(
                received.recv_timeout(Duration::from_secs(3)).unwrap(),
                Output::AgentObserved(signal_flow::AgentObservation {
                    agent_state: signal_flow::AgentState::Gone,
                    ..
                })
            ));
            assert!(
                finished
                    .recv_timeout(Duration::from_secs(3))
                    .unwrap()
                    .is_ok()
            );
            observer.join().unwrap();
        });
    }
    fn disposable_takeover_place(root: &Path) -> crate::place::Place {
        let runtime = root.join("runtime");
        let state = root.join("state");
        fs::create_dir(&runtime).unwrap();
        fs::create_dir(&state).unwrap();
        crate::place::Place {
            place_name: crate::place::PlaceName("proof".into()),
            runtime: crate::place::Runtime(runtime.to_str().unwrap().into()),
            state: crate::place::State(state.to_str().unwrap().into()),
        }
    }

    /// Only the new private file is opened by the store engine. Open the
    /// daemon's real configured layout, then substitute unavailable native
    /// sources before invoking its takeover. No listeners or workers start.
    fn open_disposable_takeover(snapshot: &Path, root: &Path) -> RunningNexus {
        use crate::OpensRunningNexus;
        use crate::place::LaysOutPlace;
        use std::os::unix::fs::PermissionsExt;
        assert!(snapshot.is_absolute() && fs::symlink_metadata(snapshot).unwrap().is_file());
        let place = disposable_takeover_place(root);
        let destination = place.store();
        assert!(!destination.exists());
        fs::copy(snapshot, &destination).expect("copy restricted export to disposable store");
        fs::set_permissions(&destination, fs::Permissions::from_mode(0o600)).unwrap();
        let mut nexus =
            RunningNexus::open(&place).expect("production configured opener accepts the copy");
        let endpoints = nexus.codex_endpoints.edit();
        endpoints.workspace_root = root.to_path_buf();
        for (_, endpoint) in &mut endpoints.records {
            endpoint.client_path = root.join("absent-codex");
            endpoint.home = root.join("absent-home");
            endpoint.socket = root.join("absent.sock").to_str().unwrap().into();
            endpoint.transcript_root = root.join("absent-transcripts");
        }
        nexus.herdr = HerdrCli::at(root.join("absent-herdr"), root.join("flows"))
            .with_codex_endpoints(endpoints.clone())
            .with_ordinary_socket(&place.ordinary_socket());
        nexus
    }

    fn assert_unavailable_takeover(nexus: &RunningNexus) -> usize {
        use crate::seat_observation::ObservesCurrentSeats;
        use crate::store::current_seat::{CurrentSeatRead, RecordsCurrentSeats};
        use crate::store::{ManagesMetaflowState, ReadsFlowRows};
        let store = &nexus.store;
        let before = store.list_metaflows().unwrap();
        let mut seats = 0;
        nexus.observe_takeover().unwrap();
        for seat in &before {
            if let flow_ethos::State::Awake(id) = &seat.state {
                assert!(store.flow_node(&id.0).unwrap().is_some());
                assert!(matches!(
                    store.current_seat(&id.0).unwrap(),
                    CurrentSeatRead::NoRecord
                ));
                seats += 1;
            }
        }
        assert!(seats > 0, "copy contained no bound seats");
        assert_eq!(before, store.list_metaflows().unwrap());
        seats
    }

    #[test]
    fn a_synthetic_configured_store_copy_uses_the_daemon_takeover_path() {
        use crate::OpensRunningNexus;
        use crate::place::LaysOutPlace;
        use crate::store::logical_delivery::MintsRequestIds;
        use crate::store::metaflow::SeedsMetaflow;
        let source = tempfile::tempdir().unwrap();
        let place = disposable_takeover_place(source.path());
        let source_identity = {
            let nexus = RunningNexus::open(&place).unwrap();
            let node = NexusFixture::new().node();
            let id = node.flow_id.clone();
            nexus.store.register_flow(node).unwrap();
            nexus.store.seed_metaflow(waking::metaflow(
                Model::Sol,
                flow_ethos::State::Awake(id),
                vec![],
                vec![],
            ));
            nexus.store.store_identity().unwrap()
        };
        let copy = tempfile::tempdir().unwrap();
        let nexus = open_disposable_takeover(&place.store(), copy.path());
        assert_eq!(nexus.store.store_identity().unwrap(), source_identity);
        assert_eq!(assert_unavailable_takeover(&nexus), 1);
    }

    #[test]
    #[ignore = "requires the store owner's restricted 0.60.7 snapshot"]
    fn takeover_of_disposable_store_snapshot_preserves_queues_without_native_sources() {
        use crate::store::logical_delivery::MintsRequestIds;
        let snapshot =
            std::env::var_os("FLOW_RECOVERY_STORE_SNAPSHOT").expect("authorized snapshot");
        let scratch = tempfile::tempdir().unwrap();
        let nexus = open_disposable_takeover(Path::new(&snapshot), scratch.path());
        assert_eq!(nexus.store.store_identity().unwrap().0, "7551gjk27y7nagmi");
        let seats = assert_unavailable_takeover(&nexus);
        println!(
            "store 7551gjk27y7nagmi: {seats} bound seats; unavailable sources, no fabricated state; all queues unchanged"
        );
    }

    #[test]
    fn a_missing_agent_record_does_not_ask_herdr_or_end_the_flow() {
        use crate::observe_agent::ObservesAgent;
        use crate::store::current_seat::RecordsCurrentSeats;
        let fixture = NexusFixture::new();
        bind_existing_caller(&fixture, "a001", "pane-1");
        fixture
            .nexus
            .store
            .record_observation("a001", None)
            .unwrap();
        fixture.set_agents(vec![codex_agent_in("pane-1", "terminal-pane-1")]);
        assert!(matches!(
            fixture.nexus.agent_observation("a001"),
            Output::AgentObserved(signal_flow::AgentObservation {
                agent_state: signal_flow::AgentState::Unknown,
                ..
            })
        ));
        assert_eq!(fixture.lifecycle("a001"), FlowLifecycle::Active);
    }
}
