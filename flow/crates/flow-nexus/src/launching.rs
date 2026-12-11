//! Launch settlement: the Start path, Replace, LaunchStatus and the
//! Observe.Launch subscription, which all answer from one durable account of
//! a launch request — its attempt, its outcome, and whether it replaces a
//! predecessor.

use crate::assignment_authority::{
    ClosesRevokedSpare, EffectAuthority, OrdersAssignmentEffects, StewardsFacultyAuthority,
};
use crate::delivery::lease::LeasesPanes;
use crate::generated::operation::{
    Failed_Data, LaunchReservation, Open_Data, Operation, Outcome, PaneLaunch, Record_Data,
    Record_Data_Settled_Data, Register_Data, Reserved_Data, Submit_Data, Title_Data,
};
use crate::generated::starter::CarriesFlowId;
use crate::harness_command::ParsesHarnessFlags;
use crate::herdr::launch::{ChecksComposedLaunch, ObservesNativeLaunchBinding};
use crate::herdr::{ReadsHerdrPanes, ReadsRecordedLaunchPane};
use crate::live::HoldsLiveValue;
use crate::observation_lifetime::{CancelsObservation, ObservationCancellation};
use crate::performing::ClassifiesNativeLaunchFailure;
use crate::performing::{
    Performs, PerformsInParts, PerformsOpenWithEvidence, PerformsSpawnWithEvidence,
    ReleasesLaunchReservations,
};
use crate::restarting::RoutesCreatedPane;
use crate::send_tool::{AdmitsLiveReplacement, KeepsLaunchEffects, ServesLaunchCalls};
use crate::store::ManagesMetaflowState;
use crate::store::NamesLiveFlow;
use crate::store::ReadsLaunchInspectionRecords;
use crate::store::down::RecordsDown;
use crate::store::events::RecordedHarnessEvent;
use crate::store::events::RecordsHarnessEvents;
use crate::store::faculty_hold::HoldsLaunchFaculty;
use crate::store::force_assign::PlacesForcedSeats;
use crate::store::fresh_launch::ChecksUnissuedLaunch;
use crate::store::launch_cleanup::{
    CleanupPart, CleanupStep, CompletesCleanup, KeepsLaunchCleanups, LaunchCleanup,
};
use crate::store::launch_no_pane::{KeepsLaunchNoPane, NoPaneEvidence};
use crate::store::launch_reservation_owner::{
    ClaimAttemptPhase, KeepsLaunchReservationOwners, TracksLaunchClaims,
};
use crate::store::metaflow::TakesLaunchFaculty;
use crate::store::metaflow_declaration::ReadsMetaflowDeclarations;
use crate::store::native_absence::{KeepsNativeAbsence, NativeAbsence, NativeAbsenceRecord};
use crate::store::opened_thread::RecordsOpenedThreads;
use crate::store::ordered_replacement::{OrderedReplacement, OrdersReplacements};
use crate::store::unbegun_launch::TracksUnbegunLaunches;
use crate::store::{
    AnnouncesLaunchChanges, ReadsCreatedLaunchPane, RecordsCreatedLaunchPane,
    RecordsNativeLaunchBinding,
};
use crate::store::{AnswersLaunchOutcome, LaunchedRecord};
use crate::store::{ConfiguresFlowStore, NamesConfiguredModel};
use crate::taking_down::ControlsDownFaculties;
use crate::tool_catalog::AuthorizesToolCatalog;
use crate::waking::{RestsEndedAwake, SettlesStopsAtConfirmation};
use crate::{
    RunningNexus,
    herdr::{PaneOwnership, launch::AcceptsLaunchRegistration},
    store::{
        LaunchInspectionRecords, LaunchOutcome, ReadsFlowRows, ReadsLaunchAttempt,
        RecordsLaunchOutcome, RecordsReplacement, Replacement, StoreError,
    },
};
use signal_flow::{
    BindingRefusal, ComposedLaunch, EndpointSelection, Faculty, FlowLifecycle, FlowNode,
    HarnessKind, HerdrRoute, HerdrRouteSelection, LaunchAttempt, LaunchAttemptPhase,
    LaunchAttemptReservation, LaunchInspection, LaunchProfile, LaunchStatusRejection,
    NativeLaunchFailure, NativeLaunchIntent, NativeLaunchRefusal, NativeLaunchStage, Origin,
    Output, RegistrationAcknowledgement, RegistrationRefusal, ReplaceRejection, StartRejection,
};
use std::path::Path;

pub(crate) trait InterpretsLaunchObservations {
    fn stops_reported(&self, flow_id: &str) -> i64;
    fn composition_refused(outcome: Outcome) -> Output;
}

impl InterpretsLaunchObservations for RunningNexus {
    fn stops_reported(&self, flow_id: &str) -> i64 {
        let session = self
            .store
            .flow_node(flow_id)
            .ok()
            .flatten()
            .map(|node| node.session_id.0)
            .unwrap_or_default();
        self.store
            .events(flow_id)
            .ok()
            .flatten()
            .map(|events| {
                events
                    .iter()
                    .filter(|event| {
                        matches!(event, RecordedHarnessEvent::Stopped(stop)
                if session.is_empty() || stop.native_session_id_option.as_ref().map(|value| value.0.as_str())
                    .is_none_or(|stopped| stopped == session))
                    })
                    .count()
            })
            .unwrap_or_default() as i64
    }

    fn composition_refused(outcome: Outcome) -> Output {
        match outcome {
            Outcome::Failed(Failed_Data::ContextRefused(refusal)) => {
                Output::StartRejected(StartRejection::ContextRefused(refusal))
            }
            Outcome::Failed(Failed_Data::LeaveOutRefused(refusal)) => {
                Output::StartRejected(StartRejection::LeaveOutRefused(refusal))
            }
            Outcome::Failed(Failed_Data::CompositionRefused(refusal)) => {
                Output::StartRejected(StartRejection::CompositionRefused(refusal))
            }
            // Compose answers no other outcome but a store that refused the
            // read of the flows the launch remembers.
            _ => Output::StartRejected(StartRejection::LaunchPersistenceRefused),
        }
    }
}

/// The launch verbs of the running Nexus. `start` is the one Start path;
/// `settle` records what a launch came to and, for a replacement, stops and
/// reaps the predecessor before the successor becomes routable.
pub trait LaunchesFlows {
    /// Runs or resumes the launch a profile names, for its origin.
    fn start(&self, profile: LaunchProfile, origin: Origin) -> Output {
        self.start_with_order(profile, origin, None)
    }
    fn start_with_order(
        &self,
        profile: LaunchProfile,
        origin: Origin,
        order: Option<&OrderedReplacement>,
    ) -> Output;
    /// The recorded outcome of a request already settled, or None.
    fn settled(&self, profile: &LaunchProfile) -> Option<Output>;
    /// Records what a Start-path response settles, completing a replacement.
    fn settle(&self, launch_request_id: &str, response: Output) -> Output;
    fn settle_guarded(
        &self,
        launch_request_id: &str,
        response: Output,
        turn: &std::sync::MutexGuard<'_, ()>,
    ) -> Output;
    /// Starts the successor through the Start path, then replaces.
    fn replace(&self, profile: LaunchProfile, origin: Origin) -> Output {
        self.replace_with_order(profile, origin, None)
    }
    fn replace_with_order(
        &self,
        profile: LaunchProfile,
        origin: Origin,
        order: Option<&OrderedReplacement>,
    ) -> Output;
    /// Answers once: the outcome, else the pending attempt.
    fn launch_status(&self, launch_request_id: &str) -> Output;
    /// Everything a new launch does after Reserve, from the native intent
    /// to the confirmed receipt.
    fn launch_reserved(
        &self,
        launch: ComposedLaunch,
        origin: Origin,
        reserved: Option<String>,
        root: meta_signal_flow::Root,
        harness_arguments: Vec<String>,
        order: Option<&OrderedReplacement>,
    ) -> Output;
}

/// Reads and parses the configured native argv tail before any launch effect.
pub(crate) trait ReadsHarnessArguments {
    fn harness_arguments(&self, faculty: &Faculty) -> Result<Vec<String>, StartRejection>;
}

impl ReadsHarnessArguments for RunningNexus {
    fn harness_arguments(&self, faculty: &Faculty) -> Result<Vec<String>, StartRejection> {
        self.store
            .harness_flags(faculty)
            .map_err(|_| StartRejection::LaunchPersistenceRefused)?
            .as_str()
            .harness_arguments()
            .map_err(StartRejection::MalformedHarnessFlags)
    }
}

pub(crate) trait ResolvesLaunchRoot {
    /// Resolves the declaration's optional launch workspace against the
    /// Nexus source root. The source root remains the home of records and
    /// reservations; this path is only the harness cwd.
    fn launch_root(
        &self,
        faculty: &signal_flow::Faculty,
    ) -> Result<meta_signal_flow::Root, StartRejection>;
}

impl ResolvesLaunchRoot for RunningNexus {
    fn launch_root(
        &self,
        faculty: &signal_flow::Faculty,
    ) -> Result<meta_signal_flow::Root, StartRejection> {
        let declaration = self
            .store
            .metaflow_declaration(faculty)
            .map_err(|_| StartRejection::LaunchPersistenceRefused)?;
        let root = match declaration.and_then(|declaration| declaration.root_option) {
            Some(root) => root,
            None => meta_signal_flow::Root(
                self.store
                    .runtime_configuration()
                    .map_err(|_| StartRejection::LaunchPersistenceRefused)?
                    .source_root
                    .0,
            ),
        };
        let path = Path::new(&root.0);
        if !path.is_absolute() || !path.is_dir() {
            return Err(StartRejection::CompositionRefused(
                signal_flow::CompositionRefusal::Unconfigured,
            ));
        }
        Ok(root)
    }
}

/// The one Herdr session every launch opens its pane in, whoever asks: the
/// one the configured Nexus names. A Start's or a Replace's own is set to
/// it, as its model is set to the configured one.
pub(crate) trait NamesLaunchSession {
    fn launch_session(&self) -> Result<signal_flow::HerdrSessionName, crate::store::StoreError>;

    /// A Herdr session other than the configured one: Herdr is run on the
    /// configured session alone, so nothing in another is read or closed.
    /// An unreadable configuration counts as the configured session.
    fn out_of_reach(&self, session: &signal_flow::HerdrSessionName) -> bool {
        self.launch_session()
            .is_ok_and(|configured| &configured != session)
    }
}

impl NamesLaunchSession for RunningNexus {
    fn launch_session(&self) -> Result<signal_flow::HerdrSessionName, crate::store::StoreError> {
        self.store
            .configuration_snapshot()?
            .map(|snapshot| snapshot.configured_nexus.0.herdr_session_name)
            .ok_or(crate::store::StoreError::NotConfigured)
    }
}

/// A replacement may initiate native work only while its exact predecessor
/// is still the running seat. A persisted attempt already beyond Reserve
/// can still reconcile its own effects without creating a new seat.
pub(crate) trait KnowsRunningPredecessors {
    fn running_predecessor(&self, faculty: &Faculty, predecessor: &str)
    -> Result<bool, StoreError>;
    fn check_fresh_start(&self, profile: &LaunchProfile) -> Result<(), StartRejection>;
}

impl KnowsRunningPredecessors for RunningNexus {
    fn running_predecessor(
        &self,
        faculty: &Faculty,
        predecessor: &str,
    ) -> Result<bool, StoreError> {
        use crate::sending::SendsRequests;
        Ok(self
            .confirmed_running_recipient(faculty)?
            .is_some_and(|id| id.0 == predecessor))
    }

    fn check_fresh_start(&self, profile: &LaunchProfile) -> Result<(), StartRejection> {
        use crate::sending::SendsRequests;
        use crate::store::metaflow::SleepsMetaflows;
        let read_failed = |_| StartRejection::LaunchPersistenceRefused;
        if self
            .confirmed_running_recipient(&profile.faculty)
            .map_err(read_failed)?
            .is_some()
        {
            return Err(StartRejection::FacultyAwake);
        }
        let Some(seat) = self.store.metaflow(&profile.faculty).map_err(read_failed)? else {
            return Ok(());
        };
        let predecessor = match &seat.state {
            flow_ethos::State::Awake(id) => Some(id),
            flow_ethos::State::Asleep => seat.past.0.last(),
        };
        let Some(previous) = predecessor else {
            return Ok(());
        };
        let Some(node) = self.store.flow_node(&previous.0).map_err(read_failed)? else {
            return Ok(());
        };
        if node.session_id.0.is_empty() {
            return Ok(());
        }
        // A previous durable End is not proof that its native session is
        // absent. Check its route's Herdr session as well as the configured
        // destination before performing a new Start.
        let configured = &profile.herdr_session_name.0;
        let prior = match &node.herdr_route_selection {
            HerdrRouteSelection::Available(route) if route.herdr_session_name.0 != *configured => {
                Some(&route.herdr_session_name.0)
            }
            _ => None,
        };
        for session in std::iter::once(configured).chain(prior) {
            match self.herdr.holds_native_session(session, &node) {
                Some(false) => {}
                Some(true) => return Err(StartRejection::FacultyAwake),
                None => {
                    return Err(StartRejection::NativeLaunchRefused(NativeLaunchRefusal {
                        native_launch_stage: NativeLaunchStage::Bind,
                        native_launch_failure: NativeLaunchFailure::HerdrUnreadable,
                    }));
                }
            }
        }
        Ok(())
    }
}

pub(crate) trait AnswersLegacyParkedLaunch {
    fn legacy_parked_reply(&self, profile: &LaunchProfile) -> Result<Option<Output>, StoreError>;
}

impl AnswersLegacyParkedLaunch for RunningNexus {
    fn legacy_parked_reply(&self, profile: &LaunchProfile) -> Result<Option<Output>, StoreError> {
        use crate::store::ordered_replacement::{
            NamesOrderedLaunch, OrdersReplacements, ShowsWaitingAttempt,
        };
        let request = &profile.launch_request_id;
        if !self.store.legacy_parked_unresolved(request)? {
            return Ok(None);
        }
        if let Some(attempt) = self.store.launch_attempt(&request.0)? {
            return Ok(
                (attempt.launch_profile == *profile).then_some(Output::LaunchPending(attempt))
            );
        }
        Ok(self
            .store
            .ordered_launch_request(&request.0)?
            .and_then(|order| {
                let launch = order.ordered_launch()?;
                (launch.launch_profile == *profile)
                    .then(|| Output::LaunchPending(launch.waiting_attempt()))
            }))
    }
}

trait StartsWithAuthority {
    fn start_with_authority(
        &self,
        profile: LaunchProfile,
        origin: Origin,
        order: Option<&OrderedReplacement>,
        fresh_implicit: bool,
    ) -> Output;
}

impl StartsWithAuthority for RunningNexus {
    fn start_with_authority(
        &self,
        mut profile: LaunchProfile,
        origin: Origin,
        order: Option<&OrderedReplacement>,
        fresh_implicit: bool,
    ) -> Output {
        use crate::generated::overriding::{HeedsOverrides, SerializesPermaflowEffects};
        let _authority = self.store.effect_epochs.enter(&profile.faculty);
        if !matches!(
            self.store.launch_revoked(&profile.launch_request_id.0),
            Ok(false)
        ) {
            return Output::StartRejected(StartRejection::StartRequired);
        }
        if let Some(order) = order {
            let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
            match self.store.ordered_launch_matches(order, &profile, &origin) {
                Ok(true) => {}
                Ok(false) => return Output::StartRejected(StartRejection::LaunchRequestConflict),
                Err(_) => {
                    return Output::StartRejected(StartRejection::LaunchPersistenceRefused);
                }
            }
        }
        let _effect = self.waking.effect(profile.faculty.clone());
        use crate::store::down::DownPhase;
        match self.store.down(&profile.faculty) {
            Ok(None) => {}
            Ok(Some(record)) if matches!(&record.phase, DownPhase::Starting(id) if id == &profile.launch_request_id) =>
                {}
            Ok(Some(_)) => return Output::StartRejected(StartRejection::StartRequired),
            Err(_) => return Output::StartRejected(StartRejection::LaunchPersistenceRefused),
        }
        match self
            .store
            .implicit_down_start(&profile.faculty, &profile.launch_request_id)
        {
            Ok(implicit) if implicit == fresh_implicit => {}
            Ok(_) => return Output::StartRejected(StartRejection::StartRequired),
            Err(_) => return Output::StartRejected(StartRejection::LaunchPersistenceRefused),
        }

        if let Ok(Some(response)) = self.legacy_parked_reply(&profile) {
            return response;
        }

        // An exact old profile can return the claim under its captured root
        // even if the current model/session configuration has changed.
        if let Ok(Some(attempt)) = self.store.launch_attempt(&profile.launch_request_id.0)
            && attempt.launch_profile == profile
            && attempt.launch_attempt_phase == LaunchAttemptPhase::Reserved
        {
            match self.store.has_external_claim(&attempt.launch_request_id) {
                Ok(false) => {}
                Ok(true) => {
                    let Some(_launch_effect) =
                        self.launch_calls.try_effect(&attempt.launch_request_id.0)
                    else {
                        return Output::LaunchPending(attempt);
                    };
                    return self
                        .reconcile_pre_intent(&attempt, None)
                        .unwrap_or(Output::LaunchPending(attempt.clone()));
                }
                Err(_) => return Output::LaunchPending(attempt),
            }
        }

        profile.herdr_session_name = match self.launch_session() {
            Ok(session) => session,
            Err(_) => return Output::StartRejected(StartRejection::LaunchPersistenceRefused),
        };
        let harness_arguments = match self.harness_arguments(&profile.faculty) {
            Ok(arguments) => arguments,
            Err(rejection) => return Output::StartRejected(rejection),
        };
        profile.model_name = match self.store.configured_model(&profile.faculty) {
            Ok(Some(model)) => signal_flow::ModelName(model),
            // A faculty the directory does not hold is refused as Launch
            // refuses it.
            Err(StoreError::UnknownPermaflow(_)) => {
                return Output::StartRejected(StartRejection::Undeclared);
            }
            Ok(None) | Err(_) => {
                return Output::StartRejected(StartRejection::LaunchPersistenceRefused);
            }
        };
        let launch_request_id = profile.launch_request_id.clone();
        // Hold exact native-effect ownership before examining this
        // attempt. Resume can see a durable opened thread before Bind, but
        // cannot treat a live owner of that request as an interrupted launch.
        let Some(_launch_effect) = self.launch_calls.try_effect(&launch_request_id.0) else {
            return match self.store.launch_attempt(&launch_request_id.0) {
                Ok(Some(attempt)) if attempt.launch_profile == profile => {
                    Output::LaunchPending(attempt)
                }
                // No durable attempt yet, or a different profile: do not
                // settle, withdraw or otherwise change the owner's work.
                _ => Output::StartRejected(StartRejection::LaunchRequestConflict),
            };
        };
        let existing = match self.store.launch_attempt(&launch_request_id.0) {
            Ok(existing) => existing,
            Err(_) => {
                return Output::StartRejected(StartRejection::LaunchPersistenceRefused);
            }
        };
        if fresh_implicit && let Some(attempt) = existing.as_ref() {
            // Fresh authority comes only from the invocation that asserted
            // Starting. Once an attempt exists, use evidence recovery.
            return Output::LaunchPending(attempt.clone());
        }
        if existing
            .as_ref()
            .is_some_and(|attempt| attempt.launch_profile != profile)
        {
            return Output::StartRejected(StartRejection::LaunchRequestConflict);
        }
        match self.store.legacy_parked_unresolved(&launch_request_id) {
            Ok(false) => {}
            Ok(true) => {
                return self
                    .legacy_parked_reply(&profile)
                    .ok()
                    .flatten()
                    .unwrap_or(Output::StartRejected(StartRejection::LaunchRequestConflict));
            }
            Err(_) => return self.unsettled_launch_refusal(&launch_request_id.0),
        }
        if let Some(attempt) = &existing
            && attempt.launch_attempt_phase == LaunchAttemptPhase::Reserved
            && let Some(response) = self.reconcile_pre_intent(attempt, None)
        {
            return response;
        }
        let outcome = match self.store.launch_outcome(&launch_request_id.0) {
            Ok(outcome) => outcome,
            Err(_) => return Output::StartRejected(StartRejection::LaunchPersistenceRefused),
        };
        if let Some(outcome) = outcome {
            return outcome.response(&self.store);
        }
        // A crash after an affirmative refusal can leave its plan without
        // a terminal result. Reconciliation owns the plan; never Bind or
        // reissue Open/Spawn merely because the caller repeated Start.
        match self.store.native_absence(&launch_request_id) {
            Ok(Some(_)) => return self.unsettled_launch_refusal(&launch_request_id.0),
            Ok(None) => {}
            Err(_) => return self.unsettled_launch_refusal(&launch_request_id.0),
        }
        match self.store.launch_no_pane(&launch_request_id) {
            Ok(None) => {}
            _ => return self.unsettled_launch_refusal(&launch_request_id.0),
        }
        // A stored wake cohort names a historical automatic attempt. It
        // cannot start natively, nor can a different Start race the cohort's
        // unresolved possible effect. Reconciliation owns that old attempt.
        use crate::restarting::ReadsRestartCustody;
        use crate::store::fresh_launch::{ProvesPreNative, TracksFreshLaunches};
        match self.store.fresh_cohort(&profile.faculty) {
            Ok(Some(claim)) if claim.launch_request_id == launch_request_id => {
                return match existing {
                    Some(attempt)
                        if attempt.launch_attempt_phase != LaunchAttemptPhase::Reserved =>
                    {
                        Output::LaunchPending(attempt)
                    }
                    _ => Output::StartRejected(StartRejection::StartRequired),
                };
            }
            Ok(Some(_)) => return Output::StartRejected(StartRejection::FacultyAwake),
            Ok(None) => {}
            Err(_) => return Output::StartRejected(StartRejection::LaunchPersistenceRefused),
        }
        if let Some(attempt) = &existing
            && attempt.launch_attempt_phase == LaunchAttemptPhase::Reserved
            && !attempt.proves_pre_native()
        {
            return Output::LaunchPending(attempt.clone());
        }
        if existing
            .as_ref()
            .is_none_or(|attempt| attempt.launch_attempt_phase == LaunchAttemptPhase::Reserved)
        {
            use crate::store::successor::{OwesSuccessors, SuccessionCause};
            match self.store.successor_intent(&profile.faculty) {
                Ok(Some(intent))
                    if intent.launch_request_id == launch_request_id
                        && intent.succession_cause == SuccessionCause::Exit =>
                {
                    return Output::StartRejected(StartRejection::StartRequired);
                }
                Ok(_) => {}
                Err(_) => return Output::StartRejected(StartRejection::LaunchPersistenceRefused),
            }
            use crate::waking::PermitsAutomaticSuccessors;
            match self
                .unresolved_restart_of(&profile.faculty)
                .and_then(|restart| {
                    if restart {
                        Ok(true)
                    } else {
                        self.unresolved_successor(&profile.faculty, &launch_request_id)
                    }
                }) {
                Ok(false) => {}
                Ok(true) => return Output::StartRejected(StartRejection::FacultyAwake),
                Err(_) => return Output::StartRejected(StartRejection::LaunchPersistenceRefused),
            }
            match self.store.replacement(&launch_request_id.0) {
                Ok(Some(replacement)) => {
                    match self.running_predecessor(&profile.faculty, &replacement.predecessor.0) {
                        Ok(true) => {}
                        Ok(false) => return Output::StartRejected(StartRejection::StartRequired),
                        Err(_) => {
                            return Output::StartRejected(StartRejection::LaunchPersistenceRefused);
                        }
                    }
                    use crate::waking::ClassifiesSuccessorCause;
                    match self.store.successor_intent(&profile.faculty) {
                        Ok(Some(intent)) if intent.launch_request_id == launch_request_id => {
                            if intent.succession_cause.is_automatic_refresh() {
                                match self.automatic_successor_allowed(&profile.faculty) {
                                    Ok(true) => {}
                                    Ok(false) => {
                                        return Output::StartRejected(
                                            StartRejection::StartRequired,
                                        );
                                    }
                                    Err(_) => {
                                        return Output::StartRejected(
                                            StartRejection::LaunchPersistenceRefused,
                                        );
                                    }
                                }
                            }
                        }
                        Ok(_) => {}
                        Err(_) => {
                            return Output::StartRejected(StartRejection::LaunchPersistenceRefused);
                        }
                    }
                }
                Ok(None) => {
                    if let Err(rejection) = self.check_fresh_start(&profile) {
                        return Output::StartRejected(rejection);
                    }
                }
                Err(_) => return Output::StartRejected(StartRejection::LaunchPersistenceRefused),
            }
        }
        use crate::store::ordered_replacement::{
            NamesOrderedLaunch, OrdersReplacements, ShowsWaitingAttempt,
        };
        use crate::store::overriding::DecidesParkedLaunches;
        let permitted = match self.store.start_permitted(&launch_request_id) {
            Ok(value) => value,
            Err(_) => return Output::StartRejected(StartRejection::LaunchPersistenceRefused),
        };
        if !permitted
            && existing
                .as_ref()
                .is_none_or(|attempt| attempt.launch_attempt_phase == LaunchAttemptPhase::Reserved)
        {
            match self.store.ordered_launch_request(&launch_request_id.0) {
                Ok(Some(order)) => {
                    if let Some(launch) = order.ordered_launch() {
                        return if launch.launch_profile == profile && launch.origin == origin {
                            Output::LaunchPending(launch.waiting_attempt())
                        } else {
                            Output::StartRejected(StartRejection::LaunchRequestConflict)
                        };
                    }
                }
                Ok(None) => (),
                Err(_) => return Output::StartRejected(StartRejection::LaunchPersistenceRefused),
            }
        }
        let resumable = existing.as_ref().is_some_and(|attempt| {
            permitted
                && matches!(self.store.start_origin_proven(&launch_request_id), Ok(true))
                && attempt.launch_attempt_phase == LaunchAttemptPhase::Reserved
                && !self.permaflow_held(profile.faculty.clone())
        });
        if let Some(attempt) = existing.filter(|_| !resumable) {
            if attempt.launch_profile != profile {
                return Output::StartRejected(StartRejection::LaunchRequestConflict);
            }
            if self.permaflow_held(profile.faculty.clone()) {
                return Output::LaunchPending(attempt);
            }
            if attempt.launch_attempt_phase == LaunchAttemptPhase::PromptObserved {
                let Some(binding) = attempt.native_launch_binding_option else {
                    return Output::StartRejected(StartRejection::LaunchPersistenceRefused);
                };
                return self.confirmed(&binding.flow_id.0);
            }
            if attempt.launch_attempt_phase == LaunchAttemptPhase::NativeLaunchIntentRecorded
                && attempt
                    .native_launch_intent_option
                    .as_ref()
                    .is_some_and(|intent| intent.harness_kind == HarnessKind::Codex)
            {
                let launch = match self.perform(Operation::Compose(attempt.launch_profile.clone()))
                {
                    Outcome::Composed(launch) => launch,
                    outcome => return Self::composition_refused(outcome),
                };
                let pane = match self.store.recoverable_launch_pane(&launch_request_id.0) {
                    Ok(Some(pane)) => pane,
                    _ => return Output::LaunchPending(attempt),
                };
                // The thread Spawn opened and recorded is the one the pane's
                // TUI attached to; a remote-resumed TUI reports no session.
                let observed = match self.store.opened_thread(&launch_request_id.0) {
                    Ok(Some(thread)) => self
                        .herdr
                        .observe_attached_codex_binding(&launch, &pane, &thread),
                    Ok(None) => self.herdr.observe_native_binding(&launch, &pane, None),
                    Err(_) => {
                        return Output::StartRejected(StartRejection::LaunchPersistenceRefused);
                    }
                };
                let binding = match observed {
                    Ok(binding) => binding,
                    Err(error) => {
                        return self.refuse_codex_launch(
                            &launch_request_id.0,
                            &profile.model_name.0,
                            StartRejection::NativeLaunchRefused(NativeLaunchRefusal {
                                native_launch_stage: NativeLaunchStage::Bind,
                                native_launch_failure: NativeLaunchFailure::from_adapter_error(
                                    &error,
                                ),
                            }),
                        );
                    }
                };
                if !EffectAuthority::while_current(|| {
                    self.store.record_native_launch_binding(binding)
                })
                .and_then(Result::ok)
                .unwrap_or(false)
                {
                    return self.refuse_codex_launch(
                        &launch_request_id.0,
                        &profile.model_name.0,
                        StartRejection::LaunchPersistenceRefused,
                    );
                }
                return self
                    .store
                    .launch_attempt(&launch_request_id.0)
                    .ok()
                    .flatten()
                    .map(Output::LaunchPending)
                    .unwrap_or(Output::StartRejected(
                        StartRejection::LaunchPersistenceRefused,
                    ));
            }
            // A launch whose first prompt was submitted is confirmed only
            // by its receipt: the bound session's transcript showing the
            // first message and the flow's first answer. Until then it is
            // pending, and a replacement's predecessor is not reaped.
            if matches!(
                attempt.launch_attempt_phase,
                LaunchAttemptPhase::PromptIntentRecorded | LaunchAttemptPhase::PromptAmbiguous
            ) && let Some(binding) = attempt.native_launch_binding_option.clone()
            {
                use crate::generated::starter::StartupProgress;
                use crate::herdr::launch::ObservesNativeTargetReceipt;
                let Some(intent) = attempt.prompt_delivery_intent_option.clone() else {
                    return Output::LaunchPending(attempt);
                };
                return match self.herdr.observe_native_target_receipt(&intent) {
                    Ok(StartupProgress::Received(receipt)) => {
                        if self.perform(Operation::Record(Record_Data::Delivered(
                            signal_flow::PromptDeliveryResult::Observed(receipt),
                        ))) != Outcome::Recorded
                        {
                            return Output::StartRejected(StartRejection::LaunchPersistenceRefused);
                        }
                        self.confirmed(&binding.flow_id.0)
                    }
                    _ => Output::LaunchPending(attempt),
                };
            }
            return Output::LaunchPending(attempt);
        }
        let root = match self.launch_root(&profile.faculty) {
            Ok(root) => root,
            Err(rejection) => return Output::StartRejected(rejection),
        };
        let persistence = || Output::StartRejected(StartRejection::LaunchPersistenceRefused);
        // A hold an ended flow still keeps on this faculty is given back
        // first, so the refusal reads what Metaflows reports.
        match EffectAuthority::while_current(|| self.store.give_back_ended_holds(&profile.faculty))
        {
            Some(Ok(given)) => {
                for flow_id in given {
                    eprintln!(
                        "flow-nexus: the Faculty hold of ended flow {flow_id} was given back"
                    );
                }
            }
            _ => return persistence(),
        }
        // A metaflow an older Nexus left Awake as an ended flow is Asleep.
        {
            let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
            if EffectAuthority::revoked() {
                return persistence();
            }
            self.rest_ended_awake(&profile.faculty);
        }
        // A proved-down historical replacement may still own an
        // unresolved native delivery. Do not carry that queue into Start.
        use crate::store::metaflow::SleepsMetaflows;
        use crate::store::restart::RecordsRestarts;
        if let Ok(Some(metaflow)) = self.store.metaflow(&profile.faculty)
            && !metaflow.queue.0.is_empty()
        {
            let exact = match &metaflow.state {
                flow_ethos::State::Awake(id) => Some(id),
                flow_ethos::State::Asleep => metaflow.past.0.last(),
            };
            if let Some(id) = exact {
                match self.store.restart_record(&id.0) {
                    Ok(None) => {}
                    Ok(Some(_)) => return Output::StartRejected(StartRejection::FacultyAwake),
                    Err(_) => return persistence(),
                }
            }
        }
        // A seat whose faculty it could not take is never launched.
        match self.store.launch_faculty_refusal(&profile) {
            Ok(None) => {}
            Ok(Some(rejection)) => return Output::StartRejected(rejection),
            Err(_) => return persistence(),
        }
        let launch = match self.perform(Operation::Compose(profile)) {
            Outcome::Composed(launch) => launch,
            outcome => return Self::composition_refused(outcome),
        };
        let reservation = LaunchReservation {
            composed_launch: launch.clone(),
            origin: origin.clone(),
        };
        if self.permaflow_held(launch.launch_profile.faculty.clone()) {
            return match self.park_with_order(reservation, order) {
                Outcome::Reserved(Reserved_Data {
                    launch_attempt_reservation:
                        LaunchAttemptReservation::Reserved(attempt)
                        | LaunchAttemptReservation::Existing(attempt),
                    ..
                }) => Output::LaunchPending(attempt),
                Outcome::Reserved(Reserved_Data {
                    launch_attempt_reservation: LaunchAttemptReservation::Conflict,
                    ..
                }) => Output::StartRejected(StartRejection::LaunchRequestConflict),
                _ => persistence(),
            };
        }
        // A Claude identity is claimed only when the parked launch executes.
        let reserved = match self.reserve(reservation, order) {
            Outcome::Reserved(Reserved_Data {
                launch_attempt_reservation: LaunchAttemptReservation::Reserved(_),
                flow_id_option,
            }) => flow_id_option,
            Outcome::Reserved(Reserved_Data {
                launch_attempt_reservation: LaunchAttemptReservation::Existing(attempt),
                flow_id_option,
            }) => {
                if resumable {
                    flow_id_option
                } else {
                    return Output::LaunchPending(attempt);
                }
            }
            Outcome::Reserved(Reserved_Data {
                launch_attempt_reservation: LaunchAttemptReservation::Conflict,
                ..
            }) => {
                return Output::StartRejected(StartRejection::LaunchRequestConflict);
            }
            Outcome::Failed(Failed_Data::ClaimRefused) => {
                return self.failed_reserve(
                    &launch.launch_profile,
                    StartRejection::BindingRefused(BindingRefusal::ClaimUnavailable),
                );
            }
            _ => {
                return self.failed_reserve(
                    &launch.launch_profile,
                    StartRejection::LaunchPersistenceRefused,
                );
            }
        };
        if launch.harness_kind == HarnessKind::Claude && reserved.is_none() {
            return self.unsettled_launch_refusal(&launch_request_id.0);
        }
        // A Claude launch knows its FlowId now, before its harness exists,
        // and its seat is told it in its system prompt. A Codex seat is
        // told it when Bind has claimed it, before its first turn.
        let launch = match &reserved {
            Some(flow_id) => launch.carrying_flow_id(&flow_id.0),
            None => launch,
        };
        let harness_kind = launch.harness_kind.clone();
        let model = launch.launch_profile.model_name.0.clone();
        #[cfg(test)]
        crate::test_faults::InjectsCrashes::crash_if_armed(
            &self.store.faults,
            crate::test_faults::CrashPoint::AfterFreshReservation,
        );
        let replacing = launch.launch_profile.flow_id_option.is_some();
        if replacing {
            _launch_effect.admit_replacement();
        }
        let launch_profile = launch.launch_profile.clone();
        let response = self.launch_reserved(
            launch,
            origin,
            reserved.clone().map(|value| value.0),
            root,
            harness_arguments,
            order,
        );
        if EffectAuthority::revoked() {
            self.close_launch_responder(&launch_request_id.0);
            return Output::StartRejected(StartRejection::StartRequired);
        }
        if let Output::StartRejected(rejection) = response {
            // The positive pre-native path has its own exact teardown and
            // durable reservation-release custody.
            match self.store.native_absence(&launch_request_id) {
                Ok(Some(_)) => return Output::StartRejected(rejection),
                Ok(None) => {}
                Err(_) => return self.unsettled_launch_refusal(&launch_request_id.0),
            }
            match self.store.launch_no_pane(&launch_request_id) {
                Ok(Some(_)) => return Output::StartRejected(rejection),
                Ok(None) => {}
                Err(_) => return self.unsettled_launch_refusal(&launch_request_id.0),
            }
            if let Ok(Some(attempt)) = self.store.launch_attempt(&launch_request_id.0)
                && attempt.launch_profile == launch_profile
                && attempt.launch_attempt_phase == LaunchAttemptPhase::Reserved
                && let Some(response) = self.reconcile_pre_intent(&attempt, Some(rejection.clone()))
            {
                self.close_launch_responder(&launch_request_id.0);
                return response;
            }
            if harness_kind == HarnessKind::Codex {
                return self.refuse_codex_launch(&launch_request_id.0, &model, rejection);
            }
            self.close_launch_responder(&launch_request_id.0);
            let teardown = self.abandon_refused_launch(
                &launch_request_id.0,
                &harness_kind,
                reserved.as_ref().map(|value| value.0.as_str()),
            );
            // Close may refuse and leave Ack's unconfirmed successor
            // holding the faculty. Settle the handback under dispatch
            // before dropping this invocation's exact admission lease.
            // No dispatch turn was held over native Close or Release.
            if replacing {
                let settled = self.settle(&launch_request_id.0, Output::StartRejected(rejection));
                // A refused unbound Claude launch whose pane this refusal
                // took down returns its reservation now, once its harness is
                // shown gone too, so the Refresh that ordered it can retire
                // its successor intent at once.
                if teardown == LaunchTeardown::TakenDown
                    && let Ok(Some(attempt)) = self.store.launch_attempt(&launch_request_id.0)
                {
                    self.release_refused_claude_launch(&attempt);
                }
                return settled;
            }
            return Output::StartRejected(rejection);
        }
        self.close_launch_responder(&launch_request_id.0);
        response
    }
}

impl LaunchesFlows for RunningNexus {
    fn start_with_order(
        &self,
        profile: LaunchProfile,
        origin: Origin,
        order: Option<&OrderedReplacement>,
    ) -> Output {
        use crate::slow_start::ConfirmsAtTurnEnd;
        // Its exact lease dropped, a launch takes up a turn end it kept
        // from the turn-end reading while it held it.
        let response = self.start_with_authority(profile, origin, order, false);
        self.hand_off_turn_end(response)
    }

    fn launch_reserved(
        &self,
        launch: ComposedLaunch,
        origin: Origin,
        reserved: Option<String>,
        root: meta_signal_flow::Root,
        harness_arguments: Vec<String>,
        order: Option<&OrderedReplacement>,
    ) -> Output {
        if let Err(refusal) =
            Self::authorize_tool_catalog(&launch.harness_kind, &launch.launch_profile.tool_set)
        {
            return Output::StartRejected(StartRejection::ToolCatalogRefused(refusal));
        }
        let persistence = || Output::StartRejected(StartRejection::LaunchPersistenceRefused);
        let native_intent = NativeLaunchIntent {
            launch_request_id: launch.launch_profile.launch_request_id.clone(),
            prompt_sha256: launch.first_prompt_payload.prompt_sha256.clone(),
            harness_kind: launch.harness_kind.clone(),
            model_name: launch.launch_profile.model_name.clone(),
            effort: launch.launch_profile.effort.clone(),
            system_prompt_sha256: launch.system_prompt.system_prompt_sha256.clone(),
            prompt_sha256_vector: launch.part_hashes(),
        };
        if self.record_intent_with_order(native_intent, order) != Outcome::Recorded {
            return persistence();
        }
        let (opened, no_pane) = self.open_with_evidence(Open_Data {
            composed_launch: launch.clone(),
            root: root.clone(),
        });
        let pane = match opened {
            Outcome::Opened(pane) => pane,
            outcome => {
                if EffectAuthority::revoked() {
                    return persistence();
                }
                let response = Self::native_refused(NativeLaunchStage::Open, outcome);
                if let (Some(proof), Output::StartRejected(rejection)) = (no_pane, &response) {
                    return self.refuse_launch_without_pane(
                        &launch.launch_profile.launch_request_id,
                        proof,
                        rejection.clone(),
                    );
                }
                return response;
            }
        };
        let route = pane.route();
        let pane_recorded = EffectAuthority::while_current(|| {
            if self
                .store
                .pane_assigned_elsewhere(&launch.launch_profile.faculty, &route)?
            {
                return Ok(None);
            }
            self.store
                .record_created_launch_pane(pane.clone())
                .map(Some)
        });
        match pane_recorded {
            Some(Ok(Some(true))) => {}
            Some(Ok(None)) => {
                return self.refuse_launch_without_pane(
                    &launch.launch_profile.launch_request_id,
                    NoPaneEvidence::AssignedElsewhere,
                    StartRejection::NativeLaunchRefused(NativeLaunchRefusal {
                        native_launch_stage: NativeLaunchStage::Open,
                        native_launch_failure: NativeLaunchFailure::NotReady,
                    }),
                );
            }
            _ => {
                self.close_revoked_spare(&pane);
                return persistence();
            }
        }
        self.spawn_in_recorded_pane(launch, origin, reserved, root, harness_arguments)
    }

    fn settled(&self, profile: &LaunchProfile) -> Option<Output> {
        use crate::store::pending_reap::{NamesReapedRecord, RecordsPendingReaps};
        let launch_request_id = &profile.launch_request_id;
        let outcome = match self.store.launch_outcome(&launch_request_id.0) {
            Ok(Some(outcome)) => outcome,
            // A replacement with no outcome whose successor is confirmed owes
            // its reap: a caller's repeat is no bearing event, so it is
            // answered as it stands and nothing is written.
            Ok(None) => {
                let derived = self.store.derived_reap(&launch_request_id.0).ok()??;
                if &derived.attempt.launch_profile != profile {
                    return Some(Output::StartRejected(StartRejection::LaunchRequestConflict));
                }
                let replaced = derived.replaced_record();
                use crate::generated::starter::NamesLaunchedRoute;
                return Some(Output::ReapPending(signal_flow::ReapPending {
                    faculty: derived.attempt.launch_profile.faculty.clone(),
                    predecessor: signal_flow::Predecessor(replaced.flow_id.clone()),
                    launched: self.store.launched(&replaced.launched_record),
                    reap_standing: signal_flow::ReapStanding::Unrecorded,
                }));
            }
            Err(_) => {
                return Some(Output::StartRejected(
                    StartRejection::LaunchPersistenceRefused,
                ));
            }
        };
        match self.store.launch_attempt(&launch_request_id.0) {
            // A retried launch request is the same launch whoever asks it.
            Ok(Some(attempt)) if &attempt.launch_profile != profile => {
                return Some(Output::StartRejected(StartRejection::LaunchRequestConflict));
            }
            Ok(_) => {}
            Err(_) => {
                return Some(Output::StartRejected(
                    StartRejection::LaunchPersistenceRefused,
                ));
            }
        }
        Some(outcome.response(&self.store))
    }

    fn settle(&self, launch_request_id: &str, response: Output) -> Output {
        let turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
        self.settle_guarded(launch_request_id, response, &turn)
    }

    fn settle_guarded(
        &self,
        launch_request_id: &str,
        response: Output,
        _turn: &std::sync::MutexGuard<'_, ()>,
    ) -> Output {
        if EffectAuthority::revoked()
            || !matches!(self.store.launch_revoked(launch_request_id), Ok(false))
        {
            return Output::StartRejected(StartRejection::StartRequired);
        }
        let replacement = match self.store.replacement(launch_request_id) {
            Ok(replacement) => replacement,
            Err(_) if matches!(response, Output::StartRejected(_)) => {
                return self.unsettled_launch_refusal(launch_request_id);
            }
            Err(_) => return response,
        };
        match response {
            Output::Started(started) => match replacement {
                // The successor is confirmed and receiving: its reap is owed
                // in one commit and answered at once.
                Some(replacement) => {
                    use crate::reaping::ReapsPredecessors;
                    self.owe_reap(&replacement, &started)
                }
                None => {
                    use crate::reaping::HandsOverGenerations;
                    let faculty = match self.store.launch_attempt(launch_request_id) {
                        Ok(Some(attempt)) => attempt.launch_profile.faculty,
                        _ => {
                            // No attempt names the faculty: nothing to hand
                            // over, and the flow did start.
                            let _ = self.perform(Self::settled_as(
                                launch_request_id,
                                LaunchOutcome::Started(LaunchedRecord::from(&started)),
                            ));
                            return Output::Started(started);
                        }
                    };
                    self.settle_fresh(launch_request_id, &faculty, &started)
                }
            },
            Output::StartRejected(rejection)
                if rejection != StartRejection::LaunchRequestConflict =>
            {
                match self.store.launch_outcome(launch_request_id) {
                    Ok(Some(existing)) => return existing.response(&self.store),
                    Ok(None) => {}
                    Err(_) => return self.unsettled_launch_refusal(launch_request_id),
                }
                let reserved = match self.store.launch_attempt(launch_request_id) {
                    Ok(Some(attempt)) => {
                        if attempt.launch_attempt_phase == LaunchAttemptPhase::Reserved
                            && !matches!(
                                self.pre_intent_settlement_allowed(&attempt, &rejection),
                                Ok(true)
                            )
                        {
                            return Output::LaunchPending(attempt);
                        }
                        true
                    }
                    Ok(None) => false,
                    Err(_) => return self.unsettled_launch_refusal(launch_request_id),
                };
                let outcome = match replacement {
                    Some(_) => {
                        LaunchOutcome::ReplaceRejected(ReplaceRejection::LaunchRefused(rejection))
                    }
                    None => LaunchOutcome::StartRejected(rejection),
                };
                if reserved {
                    if self.perform(Self::settled_as(launch_request_id, outcome.clone()))
                        != Outcome::Recorded
                    {
                        return self.unsettled_launch_refusal(launch_request_id);
                    }
                } else {
                    // Nothing was reserved: the request never became a
                    // launch, and it may be sent again.
                    let _ = self.perform(Operation::Record(Record_Data::Withdrawn(
                        signal_flow::LaunchRequestId(launch_request_id.into()),
                    )));
                }
                outcome.response(&self.store)
            }
            response => response,
        }
    }

    fn replace_with_order(
        &self,
        mut profile: LaunchProfile,
        origin: Origin,
        order: Option<&OrderedReplacement>,
    ) -> Output {
        let _authority = self.store.effect_epochs.enter(&profile.faculty);
        if !matches!(
            self.store.launch_revoked(&profile.launch_request_id.0),
            Ok(false)
        ) {
            return Output::ReplaceRejected(ReplaceRejection::LaunchRefused(
                StartRejection::StartRequired,
            ));
        }
        profile.herdr_session_name = match self.launch_session() {
            Ok(session) => session,
            Err(_) => {
                return Output::ReplaceRejected(ReplaceRejection::LaunchRefused(
                    StartRejection::LaunchPersistenceRefused,
                ));
            }
        };
        profile.model_name = match self.store.configured_model(&profile.faculty) {
            Ok(Some(model)) => signal_flow::ModelName(model),
            Err(StoreError::UnknownPermaflow(_)) => {
                return Output::ReplaceRejected(ReplaceRejection::LaunchRefused(
                    StartRejection::Undeclared,
                ));
            }
            Ok(None) | Err(_) => {
                return Output::ReplaceRejected(ReplaceRejection::LaunchRefused(
                    StartRejection::LaunchPersistenceRefused,
                ));
            }
        };
        let refused = |rejection| Output::ReplaceRejected(rejection);
        let persistence = || {
            Output::ReplaceRejected(ReplaceRejection::LaunchRefused(
                StartRejection::LaunchPersistenceRefused,
            ))
        };
        if let Some(order) = order {
            let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
            match self.store.ordered_launch_matches(order, &profile, &origin) {
                Ok(true) => {}
                Ok(false) => {
                    return refused(ReplaceRejection::LaunchRefused(
                        StartRejection::LaunchRequestConflict,
                    ));
                }
                Err(_) => return persistence(),
            }
        }
        let launch_request_id = profile.launch_request_id.clone();
        let settle_replacement = |response| {
            #[cfg(test)]
            if matches!(
                &response,
                Output::StartRejected(_)
                    | Output::ReplaceRejected(ReplaceRejection::LaunchRefused(_))
            ) {
                use crate::test_faults::PausesOuterReplacement;
                self.store.faults.await_outer_replacement();
            }
            Self::as_replacement(self.settle(&launch_request_id.0, response))
        };
        let Some(predecessor) = profile.flow_id_option.clone() else {
            return refused(ReplaceRejection::PredecessorAbsent);
        };
        match self.legacy_parked_reply(&profile) {
            Ok(Some(response)) => return response,
            Ok(None) => {}
            Err(_) => return self.unsettled_launch_refusal(&launch_request_id.0),
        }
        match self.store.replacement(&launch_request_id.0) {
            Ok(Some(_)) => {
                // A replacement already under way or settled: resume it.
                if let Some(settled) = self.settled(&profile) {
                    return Self::as_replacement(settled);
                }
                let response = self.start_with_order(profile, origin, order);
                return settle_replacement(response);
            }
            Ok(None) => {}
            Err(_) => return persistence(),
        }
        match self.store.launch_outcome(&launch_request_id.0) {
            Ok(None) => {}
            Ok(Some(_)) => {
                return refused(ReplaceRejection::LaunchRefused(
                    StartRejection::LaunchRequestConflict,
                ));
            }
            Err(_) => return persistence(),
        }
        let native_intent_recorded = match self.store.launch_attempt(&launch_request_id.0) {
            Ok(Some(attempt)) if attempt.launch_profile != profile => {
                return refused(ReplaceRejection::LaunchRefused(
                    StartRejection::LaunchRequestConflict,
                ));
            }
            Ok(Some(attempt)) => {
                attempt.native_launch_intent_option.is_some()
                    && attempt.launch_attempt_phase != LaunchAttemptPhase::Reserved
            }
            Ok(None) => false,
            Err(_) => return persistence(),
        };
        match self.store.flow_node(&predecessor.0) {
            Ok(None) => return refused(ReplaceRejection::UnknownPredecessor),
            Ok(Some(node))
                if !native_intent_recorded && node.flow_lifecycle == FlowLifecycle::Stopped =>
            {
                return refused(ReplaceRejection::PredecessorStopped);
            }
            Ok(Some(_)) => {}
            Err(_) => return persistence(),
        }
        // A fresh or merely Reserved replacement needs its predecessor
        // still receiving. Past native intent, Start can only observe the
        // exact attempt already recorded; the faculty may already be held
        // by its pending successor.
        if !native_intent_recorded {
            match self.running_predecessor(&profile.faculty, &predecessor.0) {
                Ok(true) => {}
                Ok(false) => return refused(ReplaceRejection::PredecessorStopped),
                Err(_) => return persistence(),
            }
        }
        if let Err(rejection) = self.launch_root(&profile.faculty) {
            return refused(ReplaceRejection::LaunchRefused(rejection));
        }
        if self.perform(Operation::Record(Record_Data::Replacing(Replacement {
            launch_request_id: launch_request_id.clone(),
            predecessor: crate::generated::memory::Predecessor(predecessor.0),
        }))) != Outcome::Recorded
        {
            return persistence();
        }
        let response = self.start_with_order(profile, origin, order);
        settle_replacement(response)
    }

    fn launch_status(&self, launch_request_id: &str) -> Output {
        use crate::store::ordered_replacement::{
            NamesOrderedLaunch, OrdersReplacements, ShowsWaitingAttempt,
        };
        match self.store.launch_inspection_records(launch_request_id) {
            Ok(Some(records)) => Output::LaunchInspected(records.launch_inspection(&self.store)),
            // A Launch waiting for its predecessor's rest is pending, as the
            // attempt it waits as.
            Ok(None) => match self.store.ordered_launch_request(launch_request_id) {
                Ok(Some(order)) => match order.ordered_launch() {
                    Some(launch) => Output::LaunchInspected(LaunchInspection {
                        launch_attempt: launch.waiting_attempt(),
                        launch_status_outcome_option: None,
                        flow_node_option: None,
                    }),
                    None => {
                        Output::LaunchStatusRejected(LaunchStatusRejection::UnknownLaunchRequest)
                    }
                },
                Ok(None) => {
                    Output::LaunchStatusRejected(LaunchStatusRejection::UnknownLaunchRequest)
                }
                Err(_) => Output::LaunchStatusRejected(LaunchStatusRejection::PersistenceRefused),
            },
            Err(StoreError::LaunchStatusReadViewChanged) => {
                Output::LaunchStatusRejected(LaunchStatusRejection::ReadViewChanged)
            }
            Err(StoreError::LaunchStatusInconsistent) => {
                Output::LaunchStatusRejected(LaunchStatusRejection::InconsistentRecords)
            }
            Err(_) => Output::LaunchStatusRejected(LaunchStatusRejection::PersistenceRefused),
        }
    }
}

pub(crate) trait LaunchesImplicitDownStarts {
    fn start_fresh_implicit(&self, profile: LaunchProfile, origin: Origin) -> Output;
    /// Resume only the exact implicit Start. The caller has the faculty's
    /// admission, but not dispatch; the effect lease covers evidence and
    /// the native action it authorizes.
    fn recover_implicit_down_start(
        &self,
        faculty: &Faculty,
        request: &signal_flow::LaunchRequestId,
    ) -> Output;
}

impl LaunchesImplicitDownStarts for RunningNexus {
    fn start_fresh_implicit(&self, profile: LaunchProfile, origin: Origin) -> Output {
        use crate::slow_start::ConfirmsAtTurnEnd;
        let response = self.start_with_authority(profile, origin, None, true);
        self.hand_off_turn_end(response)
    }

    fn recover_implicit_down_start(
        &self,
        faculty: &Faculty,
        request: &signal_flow::LaunchRequestId,
    ) -> Output {
        use crate::generated::overriding::{HeedsOverrides, SerializesPermaflowEffects};
        let _authority = self.store.effect_epochs.enter(faculty);
        let _effect = self.waking.effect(faculty.clone());
        let refused = || Output::StartRejected(StartRejection::StartRequired);
        let unreadable = || Output::StartRejected(StartRejection::LaunchPersistenceRefused);
        match self.store.implicit_down_start(faculty, request) {
            Ok(true) if !self.held() && !self.permaflow_held(faculty.clone()) => {}
            Ok(_) => return refused(),
            Err(_) => return unreadable(),
        }
        let Some(_launch_effect) = self.launch_calls.try_effect(&request.0) else {
            return refused();
        };
        let attempt = match self.store.launch_attempt(&request.0) {
            Ok(Some(attempt))
                if attempt.launch_request_id == *request
                    && attempt.launch_profile.launch_request_id == *request
                    && attempt.launch_profile.faculty == *faculty
                    && attempt.launch_profile.flow_id_option.is_none() =>
            {
                attempt
            }
            Ok(_) => {
                eprintln!(
                    "flow-nexus: implicit Start {} has no exact attempt; pane unknown",
                    request.0
                );
                return refused();
            }
            Err(_) => return unreadable(),
        };
        let response = self.recover_implicit_attempt(&attempt);
        self.close_launch_responder(&request.0);
        drop(_launch_effect);
        use crate::slow_start::ConfirmsAtTurnEnd;
        self.hand_off_turn_end(response)
    }
}

pub(crate) trait RecoversImplicitLaunchAttempt {
    fn recover_implicit_attempt(&self, attempt: &LaunchAttempt) -> Output;
    fn spawn_in_recorded_pane(
        &self,
        launch: ComposedLaunch,
        origin: Origin,
        reserved: Option<String>,
        root: meta_signal_flow::Root,
        harness_arguments: Vec<String>,
    ) -> Output;
    fn finish_bound_launch(
        &self,
        launch: ComposedLaunch,
        origin: Origin,
        binding: signal_flow::NativeLaunchBinding,
    ) -> Output;
}

impl RecoversImplicitLaunchAttempt for RunningNexus {
    fn recover_implicit_attempt(&self, attempt: &LaunchAttempt) -> Output {
        use crate::herdr::RecordedLaunchPanePresence;
        use crate::store::fresh_launch::TracksFreshLaunches;
        let request = &attempt.launch_request_id;
        let faculty = &attempt.launch_profile.faculty;
        if !matches!(self.store.launch_revoked(&request.0), Ok(false)) {
            return Output::StartRejected(StartRejection::StartRequired);
        }
        let keep = |reason: &str| {
            eprintln!(
                "flow-nexus: implicit Start {} kept fenced: {reason}",
                request.0
            );
            Output::LaunchPending(attempt.clone())
        };
        match self.store.launch_outcome(&request.0) {
            Ok(Some(outcome)) => return outcome.response(&self.store),
            Ok(None) => {}
            Err(_) => return keep("outcome unreadable"),
        }
        if !matches!(self.store.fresh_cohort(faculty), Ok(None))
            || !matches!(self.store.native_absence(request), Ok(None))
            || !matches!(self.store.launch_no_pane(request), Ok(None))
        {
            return keep("independent proof or custody still outstanding");
        }
        let Some(intent) = &attempt.native_launch_intent_option else {
            return keep("no exact native launch intent; pane unknown");
        };
        let stored = match self.store.launch_pane_custody(&request.0) {
            Ok(Some(pane)) if !pane.orphaned.0 => pane,
            _ => return keep("no usable recorded pane; pane unknown"),
        };
        let mut pane = stored.herdr_pane_binding;
        if pane.launch_request_id != *request
            || pane.herdr_session_name != attempt.launch_profile.herdr_session_name
        {
            return keep("recorded pane does not match the attempt");
        }
        let presence = self
            .herdr
            .recorded_launch_pane_presence(&pane, &intent.harness_kind);
        if presence == RecordedLaunchPanePresence::Unknown {
            return keep("Herdr cannot prove the recorded pane's state");
        }
        if stored.harness_start_requested.0 && presence != RecordedLaunchPanePresence::Present {
            return keep("Spawn may have been issued; pane evidence alone cannot retry it");
        }
        if !stored.harness_start_requested.0
            && presence != RecordedLaunchPanePresence::Bare
            && presence != RecordedLaunchPanePresence::Absent
        {
            return keep("the pre-Spawn pane reports an unexpected agent");
        }
        if attempt.launch_attempt_phase != LaunchAttemptPhase::NativeLaunchIntentRecorded {
            // A later phase already owns its exact native binding. Check
            // only durable prompt receipt recovery; never resubmit it.
            let Some(binding) = &attempt.native_launch_binding_option else {
                return keep("later attempt has no exact binding");
            };
            if !stored.harness_start_requested.0 || binding.herdr_pane_binding != pane {
                return keep("later attempt has conflicting pane evidence");
            }
            if attempt.launch_attempt_phase == LaunchAttemptPhase::PromptObserved {
                return self.confirmed(&binding.flow_id.0);
            }
            if matches!(
                attempt.launch_attempt_phase,
                LaunchAttemptPhase::PromptIntentRecorded | LaunchAttemptPhase::PromptAmbiguous
            ) && let Some(prompt) = &attempt.prompt_delivery_intent_option
            {
                use crate::generated::starter::StartupProgress;
                use crate::herdr::launch::ObservesNativeTargetReceipt;
                if let Ok(StartupProgress::Received(receipt)) =
                    self.herdr.observe_native_target_receipt(prompt)
                    && self.perform(Operation::Record(Record_Data::Delivered(
                        signal_flow::PromptDeliveryResult::Observed(receipt),
                    ))) == Outcome::Recorded
                {
                    return self.confirmed(&binding.flow_id.0);
                }
            }
            return keep("later attempt remains bound to its existing pane");
        }
        let owner = match self.store.reservation_for_launch(request) {
            Ok(Some(row)) if intent.harness_kind == HarnessKind::Claude && !row.lane_released => {
                Some(row)
            }
            Ok(None) if intent.harness_kind == HarnessKind::Codex => None,
            _ => return keep("exact Flow identity reservation unavailable"),
        };
        let reserved = owner.as_ref().map(|row| row.flow_id.0.clone());
        let launch = match self.perform(Operation::Compose(attempt.launch_profile.clone())) {
            Outcome::Composed(launch) => match &reserved {
                Some(flow_id) => launch.carrying_flow_id(flow_id),
                None => launch,
            },
            _ => return keep("exact launch cannot be composed"),
        };
        if launch.launch_profile != attempt.launch_profile
            || intent.launch_request_id != *request
            || launch.harness_kind != intent.harness_kind
            || launch.launch_profile.model_name != intent.model_name
            || launch.launch_profile.effort != intent.effort
            || launch.first_prompt_payload.prompt_sha256 != intent.prompt_sha256
            || launch.system_prompt.system_prompt_sha256 != intent.system_prompt_sha256
            || launch.part_hashes() != intent.prompt_sha256_vector
            || launch.binding_matches_launch(&pane).is_err()
        {
            return keep("composition or recorded pane differs from native intent");
        }
        if let Some(owner) = &owner {
            use crate::herdr::HerdrCli;
            use crate::herdr::launch::ClaimsNativeIdentity;
            use crate::herdr::reservation::ChoosesNativeSession;
            if self.herdr.flows_root.current().as_path() != Path::new(&owner.flows_root)
                || self.herdr.reserved_native_session_id(&launch).as_deref()
                    != Some(owner.native_session_id.0.as_str())
                || !matches!(
                    self.herdr.claimed_native_identity(&owner.flow_id.0, &intent.harness_kind),
                    Ok(identity)
                        if identity == HerdrCli::canonical_native_identity(&owner.native_session_id.0)
                )
            {
                return keep("the reserved native identity no longer matches");
            }
        }
        if stored.harness_start_requested.0 {
            let observed = match intent.harness_kind {
                HarnessKind::Claude => {
                    self.herdr
                        .observe_native_binding(&launch, &pane, reserved.as_deref())
                }
                HarnessKind::Codex => {
                    let Ok(Some(thread)) = self.store.opened_thread(&request.0) else {
                        return keep("Codex has no exact recorded thread");
                    };
                    self.herdr
                        .observe_attached_codex_binding(&launch, &pane, &thread)
                }
            };
            return match observed {
                Ok(binding) => self.finish_bound_launch(launch, attempt.origin.clone(), binding),
                Err(_) => keep("present agent does not prove the exact native binding"),
            };
        }
        if !matches!(self.store.opened_thread(&request.0), Ok(None))
            || Self::authorize_tool_catalog(&launch.harness_kind, &launch.launch_profile.tool_set)
                .is_err()
        {
            return keep("pre-Spawn custody is inconsistent");
        }
        let Ok(root) = self.launch_root(faculty) else {
            return keep("launch root unreadable");
        };
        let Ok(harness_arguments) = self.harness_arguments(faculty) else {
            return keep("harness arguments unreadable");
        };
        if presence == RecordedLaunchPanePresence::Absent {
            if !matches!(
                EffectAuthority::while_current(|| self.store.consume_absent_implicit_pane(&pane)),
                Some(Ok(true))
            ) {
                return keep("could not consume the recorded absence");
            }
            let (opened, _) = self.open_with_evidence(Open_Data {
                composed_launch: launch.clone(),
                root: root.clone(),
            });
            let Outcome::Opened(new) = opened else {
                return keep("retry did not positively record a new pane");
            };
            if launch.binding_matches_launch(&new).is_err()
                || !matches!(
                    EffectAuthority::while_current(|| self
                        .store
                        .pane_assigned_elsewhere(faculty, &new.route())
                        .and_then(|taken| {
                            if taken {
                                Ok(false)
                            } else {
                                self.store.record_reopened_implicit_pane(&pane, new.clone())
                            }
                        })),
                    Some(Ok(true))
                )
            {
                self.close_revoked_spare(&new);
                return keep("retry pane receipt could not be recorded");
            }
            pane = new;
        }
        if !matches!(self.store.recorded_launch_pane(&request.0), Ok(Some(current)) if current == pane)
        {
            return keep("recorded pane changed");
        }
        self.spawn_in_recorded_pane(
            launch,
            attempt.origin.clone(),
            reserved,
            root,
            harness_arguments,
        )
    }

    fn spawn_in_recorded_pane(
        &self,
        launch: ComposedLaunch,
        origin: Origin,
        reserved: Option<String>,
        root: meta_signal_flow::Root,
        harness_arguments: Vec<String>,
    ) -> Output {
        let persistence = || Output::StartRejected(StartRejection::LaunchPersistenceRefused);
        let recorded_pane = self
            .store
            .recorded_launch_pane(&launch.launch_profile.launch_request_id.0)
            .ok()
            .flatten();
        let Some(pane) = EffectAuthority::while_current(|| {
            self.store
                .request_harness_start(&launch.launch_profile.launch_request_id.0)
        })
        .and_then(Result::ok)
        .flatten() else {
            if let Some(pane) = recorded_pane {
                self.close_revoked_spare(&pane);
            }
            return persistence();
        };
        // The effects the launch's leave-outs compose are pinned before its
        // harness starts: the thread keeps them across a restart.
        {
            use crate::store::harness_features::ReadsHarnessFeatures;
            if self.store.launch_effects(&launch).is_err() {
                return persistence();
            }
        }
        let pane_launch = PaneLaunch {
            composed_launch: launch.clone(),
            root,
            herdr_pane_binding: pane,
            flow_id_option: reserved.clone().map(flow_ethos::FlowId),
            native_session_id_option: None,
            harness_arguments: crate::generated::operation::HarnessArguments(harness_arguments),
        };
        // A Codex Spawn names the thread it opened, idle and titled, that
        // the TUI attached to; Bind requires that thread, and Submit gives
        // it its first turn.
        let (spawned, absence) = self.spawn_with_evidence(pane_launch.clone());
        if EffectAuthority::revoked() {
            self.close_revoked_spare(&pane_launch.herdr_pane_binding);
            return persistence();
        }
        let opened = match spawned {
            Outcome::Spawned(opened) => opened,
            outcome => {
                let response = match outcome {
                    Outcome::Failed(Failed_Data::SpawnRefused(refusal)) => {
                        Output::StartRejected(StartRejection::HarnessSpawnRefused(refusal))
                    }
                    outcome => Self::native_refused(NativeLaunchStage::Spawn, outcome),
                };
                if let (Some(proof), Output::StartRejected(rejection)) = (absence, &response) {
                    return self.refuse_absent_native_launch(
                        &launch.launch_profile.launch_request_id,
                        proof,
                        rejection.clone(),
                    );
                }
                return response;
            }
        };
        let pane = pane_launch.herdr_pane_binding.clone();
        let observed = self.perform(Operation::Bind(PaneLaunch {
            native_session_id_option: opened,
            ..pane_launch
        }));
        if EffectAuthority::revoked() {
            self.close_revoked_spare(&pane);
            return persistence();
        }
        let binding = match observed {
            Outcome::Bound(binding) => binding,
            outcome => return Self::native_refused(NativeLaunchStage::Bind, outcome),
        };
        let response = self.finish_bound_launch(launch, origin, binding);
        self.close_revoked_spare(&pane);
        response
    }

    fn finish_bound_launch(
        &self,
        launch: ComposedLaunch,
        origin: Origin,
        binding: signal_flow::NativeLaunchBinding,
    ) -> Output {
        let persistence = || Output::StartRejected(StartRejection::LaunchPersistenceRefused);
        if self.perform(Operation::Record(Record_Data::Binding(binding.clone())))
            != Outcome::Recorded
        {
            return persistence();
        }
        let node = FlowNode {
            flow_id: binding.flow_id.clone(),
            session_id: signal_flow::SessionId(binding.native_session_id.0.clone()),
            harness_kind: binding.harness_kind.clone(),
            endpoint_selection: EndpointSelection::Unavailable,
            herdr_route_selection: HerdrRouteSelection::Available(HerdrRoute {
                herdr_session_name: binding.herdr_pane_binding.herdr_session_name.clone(),
                herdr_agent_name: binding.herdr_pane_binding.herdr_agent_name.clone(),
                herdr_pane_id: binding.herdr_pane_binding.herdr_pane_id.clone(),
                herdr_terminal_id: binding.herdr_pane_binding.herdr_terminal_id.clone(),
            }),
            origin,
            flow_lifecycle: FlowLifecycle::Pending,
        };
        if !self.herdr.validate_registration(&node) {
            return Output::StartRejected(StartRejection::RegistrationRefused(
                RegistrationRefusal::RouteUnverified,
            ));
        }
        let caller = signal_flow::CallerIdentity {
            flow_id: binding.flow_id.clone(),
            faculty: launch.launch_profile.faculty.clone(),
            model_name: launch.launch_profile.model_name.clone(),
        };
        let registered = match self.perform(Operation::Register(Register_Data {
            flow_node: node,
            caller_identity: caller,
        })) {
            Outcome::Registered(node) => node,
            Outcome::Failed(Failed_Data::ConflictingBinding) => {
                return Output::StartRejected(StartRejection::RegistrationRefused(
                    RegistrationRefusal::RoleConflict,
                ));
            }
            _ => {
                return Output::StartRejected(StartRejection::RegistrationRefused(
                    RegistrationRefusal::RoleUnrecorded,
                ));
            }
        };
        let acknowledgement = RegistrationAcknowledgement {
            launch_request_id: binding.launch_request_id.clone(),
            flow_id: registered.flow_id.clone(),
            native_session_id: signal_flow::NativeSessionId(registered.session_id.0.clone()),
            herdr_pane_binding: binding.herdr_pane_binding.clone(),
        };
        // The acknowledgement takes the seat's faculty in the same write, so
        // the seat is identified before its first prompt; a faculty taken
        // meanwhile refuses it.
        if self.perform(Operation::Record(Record_Data::Acknowledgement(
            acknowledgement.clone(),
        ))) != Outcome::Recorded
        {
            return match self.store.launch_faculty_refusal(&launch.launch_profile) {
                Ok(Some(rejection)) => Output::StartRejected(rejection),
                _ => persistence(),
            };
        }
        // The claimed Flow names its own pane before any prompt: a new pane
        // never keeps a title another Flow left behind.
        match self.perform(Operation::Title(Title_Data {
            composed_launch: launch.clone(),
            native_launch_binding: binding.clone(),
        })) {
            Outcome::Titled => {}
            outcome => return Self::native_refused(NativeLaunchStage::Naming, outcome),
        }
        let mut delivery_intent =
            match self
                .herdr
                .accept_registration(&launch, &binding, &acknowledgement)
            {
                Ok(intent) => intent,
                Err(refusal) => {
                    eprintln!(
                        "flow-nexus: registration of flow {} refused at {refusal:?}: {refusal}",
                        binding.flow_id.0
                    );
                    return Output::StartRejected(StartRejection::RegistrationRefused(
                        (&refusal).into(),
                    ));
                }
            };
        // A later part waits for a Stop reported after this one.
        delivery_intent.stops_reported =
            signal_flow::StopsReported(self.stops_reported(&binding.flow_id.0));
        if self.perform(Operation::Record(Record_Data::Delivery(
            delivery_intent.clone(),
        ))) != Outcome::Recorded
        {
            return Output::StartRejected(StartRejection::IntentPersistenceRefused);
        }
        // A dry seat is ready after registration and title; its first
        // model turn belongs to a later admitted request, not this Start.
        if launch.first_prompt_payload.prompt_part_vector.is_empty() {
            return self.confirmed(&binding.flow_id.0);
        }
        match self.perform(Operation::Submit(Submit_Data {
            composed_launch: launch,
            prompt_delivery_intent: delivery_intent.clone(),
        })) {
            Outcome::Submitted(result) => {
                #[cfg(test)]
                crate::test_faults::InjectsCrashes::crash_if_armed(
                    &self.store.faults,
                    crate::test_faults::CrashPoint::AfterFreshSubmission,
                );
                // Commit the transport observation before waiting on any
                // native evidence. An ACK can precede even the native Enter.
                if self.perform(Operation::Record(Record_Data::Delivered(result.clone())))
                    != Outcome::Recorded
                {
                    return match result {
                        signal_flow::PromptDeliveryResult::Ambiguous(_) => {
                            self.unsettled_launch_refusal(&binding.launch_request_id.0)
                        }
                        _ => Output::StartRejected(StartRejection::LaunchPersistenceRefused),
                    };
                }
                match result {
                    signal_flow::PromptDeliveryResult::Observed(_) => {
                        self.confirmed(&binding.flow_id.0)
                    }
                    signal_flow::PromptDeliveryResult::Ambiguous(intent) => {
                        self.await_native_prompt_receipt(intent)
                    }
                }
            }
            outcome => Self::native_refused(NativeLaunchStage::Confirm, outcome),
        }
    }
}

/// After an acknowledged transport, observe only. The pending launch keeps
/// its faculty and pane if the place's wait ends without a native receipt.
trait AwaitsNativePromptReceipt {
    fn await_native_prompt_receipt(&self, intent: signal_flow::PromptDeliveryIntent) -> Output;
}

impl AwaitsNativePromptReceipt for RunningNexus {
    fn await_native_prompt_receipt(&self, mut intent: signal_flow::PromptDeliveryIntent) -> Output {
        use crate::HoldsStopRequest;
        use crate::event_wait::AwaitsDescriptors;
        use crate::generated::starter::StartupProgress;
        use crate::herdr::launch::ObservesNativeTargetReceipt;
        use std::time::{Duration, Instant};

        #[cfg(test)]
        use crate::test_faults::{PausesReceiptObservation, ReceiptObservationPoint};

        let deadline = Instant::now() + self.native_prompt_receipt_wait;
        let admissible = || !self.stopping.requested() && Instant::now() < deadline;
        let request = intent.launch_request_id.clone();
        loop {
            #[cfg(test)]
            self.store
                .faults
                .await_receipt_observation(ReceiptObservationPoint::BeforePoll);
            if !admissible() {
                break;
            }
            #[cfg(test)]
            self.store
                .faults
                .await_receipt_observation(ReceiptObservationPoint::DuringRead);
            let observation = self.herdr.observe_native_target_receipt(&intent);
            // A synchronous read can straddle the cutoff, or complete after
            // shutdown was requested. Neither observation admits a write.
            // A later recovery can still observe this same durable attempt.
            if !admissible() {
                break;
            }
            match observation {
                Ok(StartupProgress::Received(receipt)) => {
                    if self.perform(Operation::Record(Record_Data::Delivered(
                        signal_flow::PromptDeliveryResult::Observed(receipt),
                    ))) == Outcome::Recorded
                    {
                        return self.confirmed(&intent.flow_id.0);
                    }
                    break;
                }
                Ok(StartupProgress::Waiting(next)) if next != intent => {
                    // When a transcript first appears, keep the exact
                    // adopted cursor; this never issues another prompt.
                    if self.perform(Operation::Record(Record_Data::Delivered(
                        signal_flow::PromptDeliveryResult::Ambiguous(next.clone()),
                    ))) != Outcome::Recorded
                    {
                        break;
                    }
                    intent = next;
                }
                _ => {}
            }
            let now = Instant::now();
            if now >= deadline {
                break;
            }
            // This is only the read cadence, not the give-up time. A stop
            // request interrupts the observation without a native effect.
            let next = deadline.min(now + Duration::from_millis(50));
            if !matches!([self.stopping.descriptor()].ready(Some(next)), Ok(ready) if !ready[0]) {
                break;
            }
        }
        self.unsettled_launch_refusal(&request.0)
    }
}

/// A Codex launch an earlier Nexus left between opening its thread and
/// acknowledging its seat is never finished: nothing replays it. At the
/// unheld Nexus start, before any socket or responder is served, each such
/// launch (unsettled, Codex, its thread recorded, its phase
/// NativeLaunchIntentRecorded or NativeBound) is reconciled. Global and
/// permaflow holds defer cleanup until Resume or Release; responder selection
/// excludes these interrupted threads meanwhile.
///
/// Its outcome and its cleanup are apart. First its cleanup is begun, a
/// durable record with every step Pending; then its outcome is settled
/// refused, `NativeLaunchRefused.{ Spawn Unclassified }`, so it is never a
/// sender again and a replayed Start answers the settlement. Then each step
/// still Pending is taken: the thread step answers the calls the
/// app-server replays on the thread (a call whose commit the earlier Nexus
/// recorded is answered from its record and queued nothing more; any other
/// is refused, `ThreadUnowned`, and queues nothing), then accounts for the
/// thread and archives it, and is Done only once the archive succeeded; the
/// pane step takes down its pane and any flow it registered, closing only a
/// pane proven its own, and is Done only once nothing of it is left
/// running. A step not Done is taken again at the next start, the launch
/// already settled. A launch past its acknowledgement holds its faculty and
/// is served by the Nexus's responders; a settled one with no unfinished
/// cleanup is left alone. No launch is granted send authority here, and the
/// queue of a target a recorded call reached is left as it is: its wake is
/// the Nexus's start's `recover_wakes`, or the next request queued for it.
pub trait ReconcilesInterruptedLaunches {
    fn reconcile_interrupted_launches(&self);
}

impl crate::generated::overriding::LaunchAttemptCarrying for signal_flow::LaunchAttempt {
    fn carried_launch_attempt(&self) -> signal_flow::LaunchAttempt {
        self.clone()
    }
}

impl crate::generated::overriding::RecognizesInterruptedLaunches for crate::store::FlowStore {
    fn launch_is_interrupted<N: crate::generated::overriding::LaunchAttemptCarrying>(
        &self,
        input: N,
    ) -> Result<bool, StoreError> {
        let attempt = input.carried_launch_attempt();
        Ok(self.launch_attempt_unsettled(&attempt)?
            && attempt
                .native_launch_intent_option
                .as_ref()
                .is_some_and(|intent| intent.harness_kind == HarnessKind::Codex)
            && matches!(
                attempt.launch_attempt_phase,
                LaunchAttemptPhase::NativeLaunchIntentRecorded | LaunchAttemptPhase::NativeBound
            ))
    }
}

/// A durable claim makes Reserved an interrupted execution, not permission
/// to enter Reserve again. Before releasing it we need independent evidence
/// that this exact request never reached Open.
trait ReconcilesPreIntentClaims {
    fn failed_reserve(&self, profile: &LaunchProfile, rejection: StartRejection) -> Output;
    fn pre_intent_no_open(&self, attempt: &LaunchAttempt) -> Result<bool, StoreError>;
    fn pre_intent_settlement_allowed(
        &self,
        attempt: &LaunchAttempt,
        rejection: &StartRejection,
    ) -> Result<bool, StoreError>;
    /// The caller owns the exact launch-effect lease, not the dispatch turn.
    /// None means there was no durable claim (including a legacy owner).
    fn reconcile_pre_intent(
        &self,
        attempt: &LaunchAttempt,
        refusal: Option<StartRejection>,
    ) -> Option<Output>;
    fn resume_pre_intent_claims(&self, faculty: &Faculty) -> bool;
}

impl ReconcilesPreIntentClaims for RunningNexus {
    fn failed_reserve(&self, profile: &LaunchProfile, rejection: StartRejection) -> Output {
        match self.store.launch_attempt(&profile.launch_request_id.0) {
            Ok(Some(attempt)) if attempt.launch_profile == *profile => self
                .reconcile_pre_intent(&attempt, Some(rejection.clone()))
                .unwrap_or(Output::StartRejected(rejection)),
            Ok(None) => Output::StartRejected(rejection),
            _ => self.unsettled_launch_refusal(&profile.launch_request_id.0),
        }
    }

    fn pre_intent_no_open(&self, attempt: &LaunchAttempt) -> Result<bool, StoreError> {
        let request = &attempt.launch_request_id;
        if self.store.launch_attempt(&request.0)?.as_ref() != Some(attempt)
            || !self.store.launch_was_unissued(attempt)?
            || self.store.launch_cleanup(&request.0)?.is_some()
        {
            return Ok(false);
        }
        Ok(
            match (
                self.store.replacement(&request.0)?,
                &attempt.launch_profile.flow_id_option,
            ) {
                (None, None) => true,
                (Some(replacement), Some(predecessor)) => {
                    replacement.launch_request_id == *request
                        && replacement.predecessor.0 == predecessor.0
                }
                _ => false,
            },
        )
    }

    fn pre_intent_settlement_allowed(
        &self,
        attempt: &LaunchAttempt,
        rejection: &StartRejection,
    ) -> Result<bool, StoreError> {
        let request = &attempt.launch_request_id;
        if self.store.legacy_parked_unresolved(request)? {
            return Ok(false);
        }
        match self.store.launch_claim(request)? {
            None => Ok(self.store.reservation_for_launch(request)?.is_none()),
            Some(claim) => Ok(matches!(
                claim.phase,
                ClaimAttemptPhase::Returned(_) | ClaimAttemptPhase::NotClaimed
            ) && claim.refusal.as_ref() == Some(rejection)
                && self.store.reservation_clear(request)?
                && self.pre_intent_no_open(attempt)?),
        }
    }

    fn reconcile_pre_intent(
        &self,
        attempt: &LaunchAttempt,
        refusal: Option<StartRejection>,
    ) -> Option<Output> {
        use crate::generated::overriding::HeedsOverrides;
        let request = &attempt.launch_request_id;
        let faculty = &attempt.launch_profile.faculty;
        let pending = || Some(Output::LaunchPending(attempt.clone()));
        let turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
        if !self.launch_effect_pending(&request.0) {
            return pending();
        }
        let (claim, owner) = match (
            self.store.launch_claim(request),
            self.store.reservation_for_launch(request),
        ) {
            (Ok(None), Ok(None)) => return None,
            (Ok(claim), Ok(owner)) => (claim, owner),
            _ => return pending(),
        };
        if (refusal.is_none() && (self.held() || self.permaflow_held(faculty.clone())))
            || !matches!(self.pre_intent_no_open(attempt), Ok(true))
        {
            return pending();
        }
        let replacement = match self.store.replacement(&request.0) {
            Ok(replacement) => replacement.is_some(),
            Err(_) => return pending(),
        };
        let old = match self.store.launch_outcome(&request.0) {
            Ok(old) => old,
            Err(_) => return pending(),
        };
        let prior =
            match &old {
                None => None,
                Some(LaunchOutcome::StartRejected(rejection)) if !replacement => Some(rejection),
                Some(LaunchOutcome::ReplaceRejected(ReplaceRejection::LaunchRefused(
                    rejection,
                ))) if replacement => Some(rejection),
                _ => return pending(),
            };
        let claim = match (claim, owner) {
            (Some(claim), _) => claim,
            (None, Some(owner)) => match self.store.adopt_launch_claim(&owner) {
                Ok(claim) => claim,
                Err(_) => return pending(),
            },
            (None, None) => return pending(),
        };
        let rejection = claim
            .refusal
            .clone()
            .or(refusal.clone())
            .or_else(|| prior.cloned())
            .unwrap_or(StartRejection::LaunchPersistenceRefused);
        if prior.is_some_and(|old| old != &rejection)
            || refusal.is_some_and(|new| new != rejection)
            || rejection == StartRejection::LaunchRequestConflict
        {
            return pending();
        }
        let claim = match self
            .store
            .note_pre_intent_refusal(request, rejection.clone())
        {
            Ok(claim) => claim,
            Err(_) => return pending(),
        };
        if self.held() || self.permaflow_held(faculty.clone()) {
            return pending();
        }
        drop(turn);

        if let Err(error) = self.release_launch_reservation(request) {
            eprintln!(
                "flow-nexus: pre-Intent launch {} reservation retained: {error}",
                request.0
            );
            return pending();
        }

        let turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
        if !matches!(self.store.launch_claim(request), Ok(Some(current))
                if current.request == claim.request
                    && current.native_session_id == claim.native_session_id
                    && current.flows_root == claim.flows_root
                    && current.refusal == claim.refusal
                    && matches!(&current.phase, ClaimAttemptPhase::Returned(_) | ClaimAttemptPhase::NotClaimed))
            || !matches!(
                self.pre_intent_settlement_allowed(attempt, &rejection),
                Ok(true)
            )
        {
            return pending();
        }
        let expected = if replacement {
            LaunchOutcome::ReplaceRejected(ReplaceRejection::LaunchRefused(rejection.clone()))
        } else {
            LaunchOutcome::StartRejected(rejection.clone())
        };
        let response = self.settle_guarded(&request.0, Output::StartRejected(rejection), &turn);
        if !matches!(self.store.launch_outcome(&request.0), Ok(Some(outcome)) if outcome == expected)
        {
            return pending();
        }
        let _ = self.store.release_down_start(faculty, request);
        Some(response)
    }

    fn resume_pre_intent_claims(&self, faculty: &Faculty) -> bool {
        use crate::generated::overriding::{HeedsOverrides, SerializesPermaflowEffects};
        let Ok(requests) = self.store.launch_claim_requests() else {
            return false;
        };
        for request in requests {
            let turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
            if self.held() || self.permaflow_held(faculty.clone()) {
                return false;
            }
            let Ok(Some(attempt)) = self.store.launch_attempt(&request.0) else {
                continue;
            };
            if attempt.launch_profile.faculty != *faculty
                || attempt.launch_attempt_phase != LaunchAttemptPhase::Reserved
            {
                continue;
            }
            match self.store.implicit_down_start(faculty, &request) {
                Ok(false) => {}
                Ok(true) if matches!(self.store.launch_outcome(&request.0), Ok(Some(_))) => {}
                // An unsettled implicit Start with no recorded pane must
                // retain its exact request even if the claim was pre-native.
                _ => continue,
            }
            let Some(_launch_effect) = self.launch_calls.try_effect(&request.0) else {
                continue;
            };
            let _authority = self.store.effect_epochs.enter(faculty);
            if !self.launch_effect_pending(&request.0) {
                continue;
            }
            let _effect = self.waking.effect(faculty.clone());
            drop(turn);
            self.reconcile_pre_intent(&attempt, None);
        }
        true
    }
}

impl ReconcilesInterruptedLaunches for RunningNexus {
    fn reconcile_interrupted_launches(&self) {
        use crate::generated::overriding::{HeedsOverrides, ResumesPermaflowCleanup};
        if self.held() {
            return;
        }
        self.recover_implicit_down_starts();
        let faculties = self
            .store
            .opened_threads()
            .unwrap_or_default()
            .into_iter()
            .map(|opened| opened.launch_request_id)
            .chain(
                self.store
                    .native_absences()
                    .unwrap_or_default()
                    .into_iter()
                    .map(|row| row.request),
            )
            .chain(
                self.store
                    .launches_without_panes()
                    .unwrap_or_default()
                    .into_iter()
                    .map(|row| row.request),
            )
            .chain(self.store.launch_claim_requests().unwrap_or_default())
            .filter_map(|request| self.store.launch_attempt(&request.0).ok().flatten())
            .map(|attempt| attempt.launch_profile.faculty)
            .collect::<std::collections::HashSet<_>>();
        for faculty in faculties {
            self.resume_permaflow_cleanup(faculty);
        }
    }
}

/// Says at start that a flow tool path stored through OrdinaryMcp is not
/// read (`socket_link::NamesFlowTool`).
pub trait ReportsIgnoredFlowTool {
    fn report_ignored_flow_tool(&self);
}

impl ReportsIgnoredFlowTool for RunningNexus {
    fn report_ignored_flow_tool(&self) {
        use crate::socket_link::{NamesFlowTool, NexusExecutable};
        use crate::store::socket_links::ConfiguresSocketLinks;
        match self.store.socket_link_settings() {
            Ok(settings) => {
                if let Some(stored) = settings.ordinary_mcp_executable_option {
                    NexusExecutable.report_ignored(&stored.0);
                }
            }
            Err(error) => eprintln!("flow-nexus: cannot read launch socket settings: {error}"),
        }
    }
}

/// A crash between a launch's link and its refusal leaves the link, and a
/// Codex launch's binding file, in the link directory. At start, after the
/// interrupted launches are reconciled and before anything is served, each
/// link to this Nexus's socket whose FlowId it no longer holds goes, with its
/// binding file. A FlowId is held while the Memory names it: a flow's row in
/// a live lifecycle, a seat's Awake flow, a Claude launch's reservation owner
/// or held claim, or the claim of a Codex launch's opened thread that has
/// neither started nor completed its cleanup, on which a harness may still
/// run. A Hold, or a held set that cannot be read whole, sweeps nothing.
pub trait SweepsLaunchLeftovers {
    fn sweep_launch_leftovers(&self);
}

trait NamesHeldFlowIds {
    /// The flows that may still reach this Nexus through their link: each
    /// flow whose row is live, each seat's Awake flow, each launch under way,
    /// and the flow claimed for each opened thread whose launch has neither
    /// started nor been cleaned up. A flow that has ended is held by none of
    /// them, a seat's Past among them.
    fn held_flow_ids(&self) -> Result<std::collections::BTreeSet<String>, String>;
}

impl NamesHeldFlowIds for RunningNexus {
    fn held_flow_ids(&self) -> Result<std::collections::BTreeSet<String>, String> {
        use crate::herdr::FindsExistingClaim;
        use crate::store::launch_reservation_owner::{
            ClaimAttemptPhase, KeepsLaunchReservationOwners, TracksLaunchClaims,
        };
        use crate::store::opened_thread::RecordsOpenedThreads;
        use crate::store::{NamesLiveFlow, ReadsFlowRows};
        let text = |error: StoreError| error.to_string();
        let mut held = std::collections::BTreeSet::new();
        for node in self.store.flow_nodes().map_err(text)? {
            if node.flow_lifecycle.is_live() {
                held.insert(node.flow_id.0);
            }
        }
        for seat in self.store.list_metaflows().map_err(text)? {
            if let flow_ethos::State::Awake(flow_id) = seat.state {
                held.insert(flow_id.0);
            }
        }
        for request in self.store.launch_claim_requests().map_err(text)? {
            if let Some(owner) = self.store.reservation_for_launch(&request).map_err(text)? {
                held.insert(owner.flow_id.0);
            }
            if let Some(claim) = self.store.launch_claim(&request).map_err(text)?
                && let ClaimAttemptPhase::Held(flow_id) | ClaimAttemptPhase::Returning(flow_id) =
                    claim.phase
            {
                held.insert(flow_id.0);
            }
        }
        for opened in self.store.opened_threads().map_err(text)? {
            // A launch that started is settled: its claim stays for good, so
            // from then on its flow is held by its row or its seat alone.
            let started = self
                .store
                .launch_outcome(&opened.launch_request_id.0)
                .map_err(text)?
                .is_some_and(|outcome| {
                    !matches!(
                        outcome,
                        LaunchOutcome::StartRejected(_) | LaunchOutcome::ReplaceRejected(_)
                    )
                });
            let cleaned = self
                .store
                .launch_cleanup(&opened.launch_request_id.0)
                .map_err(text)?
                .is_some_and(|cleanup| cleanup.is_complete());
            if !started
                && !cleaned
                && let Some((flow_id, _)) = self
                    .herdr
                    .existing_claim(&opened.native_session_id.0)
                    .map_err(|error| error.to_string())?
            {
                held.insert(flow_id.0);
            }
        }
        Ok(held)
    }
}

impl SweepsLaunchLeftovers for RunningNexus {
    fn sweep_launch_leftovers(&self) {
        use crate::generated::overriding::HeedsOverrides;
        use crate::socket_link::SweepsLinkDirectory;
        use crate::store::socket_links::ConfiguresSocketLinks;
        if self.held() {
            return;
        }
        let swept = self
            .store
            .launch_sockets()
            .map_err(|error| error.to_string())
            .and_then(|sockets| {
                let held = self.held_flow_ids()?;
                sockets
                    .sweep_unheld(&self.herdr.ordinary_socket, &held)
                    .map_err(|error| error.to_string())
            });
        match swept {
            Ok(removed) => {
                for path in removed {
                    eprintln!("flow-nexus: removed the leftover {}", path.display());
                }
            }
            Err(error) => eprintln!("flow-nexus: the link directory was not swept: {error}"),
        }
    }
}

/// What taking down a refused launch came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaunchTeardown {
    /// Nothing the launch recorded is left running: the flow it registered
    /// is recorded Stopped, its pane closed or gone; or it registered no
    /// flow and recorded no pane to recover.
    TakenDown,
    /// The pane is left as it is: Herdr did not prove it the launch's own
    /// (`PaneOwnership`), and any flow it registered stays as it was.
    Kept(PaneOwnership),
    /// The pane was the launch's own and closing it failed.
    CloseFailed,
    /// The pane is gone and the flow it registered was not recorded
    /// Stopped.
    StopUnrecorded,
}

/// What a launch refused after Reserve leaves in Herdr is taken down.
pub(crate) trait ChecksLaunchEffect {
    /// A durable cancellation also stops recovery after the process reopens;
    /// a worker's epoch stops the continuation immediately in this process.
    fn launch_effect_pending(&self, request: &str) -> bool;
}

impl ChecksLaunchEffect for RunningNexus {
    fn launch_effect_pending(&self, request: &str) -> bool {
        !EffectAuthority::revoked() && matches!(self.store.launch_revoked(request), Ok(false))
    }
}

pub(crate) trait AbandonsRefusedLaunch {
    /// Closes the pane a refused launch created, only when Herdr shows it
    /// running that launch's own native session, or running none: the
    /// session of the flow it registered, else the thread it opened (Codex)
    /// or the session its reserved FlowId claims (Claude). A launch with no
    /// recorded session closes nothing, and its pane stays recorded for a
    /// later reconciliation. A flow it registered is recorded Stopped once
    /// its pane is closed or Herdr shows it gone; otherwise it stays as it
    /// was, for Stop to finish.
    fn abandon_refused_launch(
        &self,
        launch_request_id: &str,
        harness_kind: &HarnessKind,
        reserved: Option<&str>,
    ) -> LaunchTeardown;
}

impl AbandonsRefusedLaunch for RunningNexus {
    fn abandon_refused_launch(
        &self,
        launch_request_id: &str,
        harness_kind: &HarnessKind,
        reserved: Option<&str>,
    ) -> LaunchTeardown {
        use crate::herdr::launch::ClaimsNativeIdentity;
        if !self.launch_effect_pending(launch_request_id) {
            return LaunchTeardown::Kept(PaneOwnership::Unknown);
        }
        let bound = self
            .store
            .launch_attempt(launch_request_id)
            .ok()
            .flatten()
            .and_then(|attempt| attempt.native_launch_binding_option)
            .map(|binding| binding.flow_id);
        let registered = bound
            .as_ref()
            .map(|value| value.0.as_str())
            .or(reserved)
            .and_then(|flow_id| self.store.flow_node(flow_id).ok().flatten())
            .filter(|node| node.flow_lifecycle.is_live());
        if let Some(node) = registered {
            let HerdrRouteSelection::Available(route) = &node.herdr_route_selection else {
                return LaunchTeardown::Kept(PaneOwnership::Unknown);
            };
            match self.herdr.pane_ownership(&node) {
                PaneOwnership::Absent => {}
                PaneOwnership::Owned | PaneOwnership::Bare => {
                    let _lease = self.pane_leases.hold(route);
                    if self.perform(Operation::Close(node.clone())) != Outcome::Closed {
                        eprintln!(
                            "flow-nexus: refused launch {launch_request_id} left flow {} Pending: its pane was not closed",
                            node.flow_id.0
                        );
                        return LaunchTeardown::CloseFailed;
                    }
                }
                kept => {
                    eprintln!(
                        "flow-nexus: refused launch {launch_request_id} left flow {} and its pane as they are: {kept:?}",
                        node.flow_id.0
                    );
                    return LaunchTeardown::Kept(kept);
                }
            }
            // This entry is ungated while Herdr closes the pane. The
            // stopped handback itself shares dispatch with Send admission.
            let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
            if !self.launch_effect_pending(launch_request_id) {
                return LaunchTeardown::StopUnrecorded;
            }
            if self.perform(Operation::Record(Record_Data::Stopped(
                node.flow_id.clone(),
            ))) != Outcome::Recorded
            {
                eprintln!(
                    "flow-nexus: refused launch {launch_request_id}: flow {} not recorded Stopped",
                    node.flow_id.0
                );
                return LaunchTeardown::StopUnrecorded;
            }
            return LaunchTeardown::TakenDown;
        }
        let Ok(Some(pane)) = self.store.recoverable_launch_pane(launch_request_id) else {
            return LaunchTeardown::TakenDown;
        };
        // The session the pane was created for: the thread a Codex launch
        // opened, or the session a Claude launch's reserved FlowId claims.
        let session_id = match harness_kind {
            HarnessKind::Codex => self.store.opened_thread(launch_request_id).ok().flatten(),
            HarnessKind::Claude => reserved.and_then(|flow_id| {
                self.herdr
                    .claimed_native_identity(flow_id, &HarnessKind::Claude)
                    .ok()
            }),
        }
        .unwrap_or_default();
        let node = FlowNode {
            flow_id: signal_flow::FlowId(reserved.unwrap_or_default().into()),
            session_id: signal_flow::SessionId(session_id),
            harness_kind: harness_kind.clone(),
            endpoint_selection: EndpointSelection::Unavailable,
            herdr_route_selection: HerdrRouteSelection::Available(HerdrRoute {
                herdr_session_name: pane.herdr_session_name.clone(),
                herdr_agent_name: pane.herdr_agent_name.clone(),
                herdr_pane_id: pane.herdr_pane_id.clone(),
                herdr_terminal_id: pane.herdr_terminal_id.clone(),
            }),
            origin: Origin::Unbound,
            flow_lifecycle: FlowLifecycle::Pending,
        };
        let teardown = match self.herdr.pane_ownership(&node) {
            PaneOwnership::Absent => LaunchTeardown::TakenDown,
            PaneOwnership::Owned | PaneOwnership::Bare => {
                if self.perform(Operation::Close(node)) == Outcome::Closed {
                    LaunchTeardown::TakenDown
                } else {
                    LaunchTeardown::CloseFailed
                }
            }
            kept => LaunchTeardown::Kept(kept),
        };
        // Only a pane taken down stops being recoverable; any other stays
        // recorded, for the next reconciliation to look at again.
        if teardown == LaunchTeardown::TakenDown {
            let _ =
                EffectAuthority::while_current(|| self.store.orphan_launch_pane(launch_request_id));
        } else {
            eprintln!(
                "flow-nexus: refused launch {launch_request_id} left its pane {} as it is: {teardown:?}",
                pane.herdr_pane_id.0
            );
        }
        teardown
    }
}

trait CleansAbsentNativeLaunches {
    fn refuse_absent_native_launch(
        &self,
        request: &signal_flow::LaunchRequestId,
        proof: NativeAbsence,
        rejection: StartRejection,
    ) -> Output;
    fn settle_absent_native_after_pane(&self, plan: &NativeAbsenceRecord) -> Output;
    fn clean_absent_native_pane(&self, plan: &NativeAbsenceRecord);
    fn resume_absent_native_cleanup(&self, faculty: &Faculty) -> bool;
}

impl CleansAbsentNativeLaunches for RunningNexus {
    fn refuse_absent_native_launch(
        &self,
        request: &signal_flow::LaunchRequestId,
        proof: NativeAbsence,
        rejection: StartRejection,
    ) -> Output {
        let turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
        if !self.launch_effect_pending(&request.0) {
            return self.unsettled_launch_refusal(&request.0);
        }
        let plan = match self
            .store
            .begin_native_absence(request, proof, rejection.clone())
        {
            Ok(plan) => plan,
            Err(error) => {
                eprintln!(
                    "flow-nexus: launch {} native refusal proof not recorded: {error}",
                    request.0
                );
                return self.unsettled_launch_refusal(&request.0);
            }
        };
        drop(turn);
        self.settle_absent_native_after_pane(&plan)
    }

    fn settle_absent_native_after_pane(&self, plan: &NativeAbsenceRecord) -> Output {
        self.clean_absent_native_pane(plan);
        let turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
        let mut complete = plan.clone();
        complete.pane_done = true;
        let request = &plan.request;
        if !matches!(self.store.native_absence(request), Ok(Some(current)) if current == complete) {
            return self.unsettled_launch_refusal(&request.0);
        }
        let response = self.settle_guarded(
            &request.0,
            Output::StartRejected(plan.rejection.clone()),
            &turn,
        );
        drop(turn);
        self.release_proven_launch_reservation(request);
        response
    }

    fn clean_absent_native_pane(&self, plan: &NativeAbsenceRecord) {
        use crate::herdr::ClosesBareLaunchPane;
        if plan.pane_done || !self.launch_effect_pending(&plan.request.0) {
            return;
        }
        let route = HerdrRoute {
            herdr_session_name: plan.pane.herdr_session_name.clone(),
            herdr_agent_name: plan.pane.herdr_agent_name.clone(),
            herdr_pane_id: plan.pane.herdr_pane_id.clone(),
            herdr_terminal_id: plan.pane.herdr_terminal_id.clone(),
        };
        let Some(lease) = self.pane_leases.try_hold(&route) else {
            return;
        };
        if !self.herdr.close_bare_launch_pane(&route) {
            return;
        }
        // The exact launch-effect owner still fences this request. Avoid
        // taking dispatch while another path can wait on the pane lease.
        drop(lease);
        let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
        if self.launch_effect_pending(&plan.request.0)
            && matches!(self.store.native_absence(&plan.request), Ok(Some(current)) if current == *plan)
            && matches!(self.store.orphan_launch_pane(&plan.request.0), Ok(true))
        {
            let _ = self.store.finish_native_absence_pane(&plan.request);
        }
    }

    fn resume_absent_native_cleanup(&self, faculty: &Faculty) -> bool {
        use crate::generated::overriding::{HeedsOverrides, SerializesPermaflowEffects};
        let plans = match self.store.native_absences() {
            Ok(plans) => plans,
            Err(_) => return false,
        };
        for candidate in plans {
            let turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
            if self.held() || self.permaflow_held(faculty.clone()) {
                return false;
            }
            let request = &candidate.request;
            let Ok(Some(attempt)) = self.store.launch_attempt(&request.0) else {
                continue;
            };
            if attempt.launch_profile.faculty != *faculty {
                continue;
            }
            let Some(_launch_effect) = self.launch_calls.try_effect(&request.0) else {
                continue;
            };
            let Ok(Some(plan)) = self.store.native_absence(request) else {
                continue;
            };
            let _authority = self.store.effect_epochs.enter(faculty);
            if !self.launch_effect_pending(&request.0) {
                continue;
            }
            let _effect = self.waking.effect(faculty.clone());
            drop(turn);
            self.settle_absent_native_after_pane(&plan);
            if matches!(self.store.reservation_clear(request), Ok(true)) {
                let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
                let _ = self.store.release_down_start(faculty, request);
            }
        }
        true
    }
}

/// An operator can settle one terminal pre-prompt failure by exact
/// identity. Unlike automatic sweeping, this never closes even a bare pane.
pub(crate) trait RemovesFailedLaunchOwners {
    fn remove_failed_launch_owner(
        &self,
        owner: &meta_signal_flow::FailedLaunchOwner,
    ) -> Result<(), meta_signal_flow::FailedLaunchOwnerRemovalRefusal>;
}

impl RemovesFailedLaunchOwners for RunningNexus {
    fn remove_failed_launch_owner(
        &self,
        owner: &meta_signal_flow::FailedLaunchOwner,
    ) -> Result<(), meta_signal_flow::FailedLaunchOwnerRemovalRefusal> {
        use crate::claude::ReadsClaudeSessions;
        use crate::herdr::RecordedLaunchPanePresence;
        use crate::store::ChecksStartup;
        use crate::store::down::{DownPhase, ReadsRefusedClaudePanes};
        use crate::store::faculties::ReadsFaculties;
        use crate::store::metaflow::SleepsMetaflows;
        use meta_signal_flow::{FailedLaunchOwnerRemovalRefusal as Refusal, StoreFailure};

        let request = &owner.launch_request_id;
        let store_refused = |error: StoreError| Refusal::Store(StoreFailure(error.to_string()));
        let Some(_effect) = self.launch_calls.try_effect(&request.0) else {
            return Err(Refusal::Busy);
        };
        let read_custody = || {
            let faculty = self
                .store
                .resolve_faculty(&owner.faculty)
                .map_err(store_refused)?
                .ok_or(Refusal::IdentityMismatch)?;
            let attempt = self
                .store
                .launch_attempt(&request.0)
                .map_err(store_refused)?
                .ok_or(Refusal::UnknownLaunch)?;
            if attempt.launch_profile.faculty != faculty {
                return Err(Refusal::IdentityMismatch);
            }
            if !matches!(
                self.store.down(&faculty).map_err(store_refused)?,
                Some(row) if row.phase == DownPhase::Starting(request.clone())
            ) || self
                .store
                .launch_revoked(&request.0)
                .map_err(store_refused)?
                || !matches!(
                    self.store
                        .launch_outcome(&request.0)
                        .map_err(store_refused)?,
                    Some(LaunchOutcome::StartRejected(
                        StartRejection::HarnessSpawnRefused(_)
                    ))
                )
            {
                return Err(Refusal::NotFailedPrePrompt);
            }
            let pane = self
                .store
                .refused_claude_pane(request)
                .map_err(store_refused)?
                .ok_or(Refusal::NotFailedPrePrompt)?;
            let claim = self
                .store
                .launch_claim(request)
                .map_err(store_refused)?
                .ok_or(Refusal::IdentityMismatch)?;
            let alias = match &claim.phase {
                ClaimAttemptPhase::Held(id)
                | ClaimAttemptPhase::Returning(id)
                | ClaimAttemptPhase::Returned(id) => id,
                _ => return Err(Refusal::IdentityMismatch),
            };
            if claim.request != *request
                || alias != &owner.flow_id
                || claim.native_session_id != owner.native_session_id
                || owner.native_session_id.0.is_empty()
                || pane.herdr_pane_binding.launch_request_id != *request
                || pane.herdr_pane_binding.herdr_session_name
                    != attempt.launch_profile.herdr_session_name
            {
                return Err(Refusal::IdentityMismatch);
            }
            if self
                .store
                .flow_node(&owner.flow_id.0)
                .map_err(store_refused)?
                .is_some()
                || self
                    .store
                    .metaflow_awake_as(&owner.flow_id.0)
                    .map_err(store_refused)?
                    .is_some()
                || self
                    .store
                    .metaflow(&faculty)
                    .map_err(store_refused)?
                    .is_some_and(|row| {
                        matches!(row.state, flow_ethos::State::Awake(_)) || !row.queue.0.is_empty()
                    })
                || self
                    .store
                    .disputed_faculty(&faculty)
                    .map_err(store_refused)?
                    .is_some()
            {
                return Err(Refusal::Busy);
            }
            Ok((faculty, pane, claim))
        };
        let custody = {
            let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
            read_custody()?
        };
        let pane = &custody.1;
        if (!pane.orphaned.0
            && self
                .herdr
                .recorded_launch_pane_presence(&pane.herdr_pane_binding, &HarnessKind::Claude)
                != RecordedLaunchPanePresence::Absent)
            || self
                .herdr
                .claude_sessions
                .session_process(&owner.native_session_id.0)
                != Some(None)
        {
            return Err(Refusal::NativeAbsenceUnproved);
        }
        let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
        if read_custody()? != custody {
            return Err(Refusal::Busy);
        }
        if !self
            .store
            .orphan_launch_pane(&request.0)
            .map_err(store_refused)?
        {
            return Err(Refusal::IdentityMismatch);
        }
        // This is the reservation file and its exact empty event lane, not
        // a native transcript, process, pane or declaration.
        self.release_launch_reservation(request)
            .map_err(|detail| Refusal::Store(StoreFailure(detail)))?;
        if !self
            .store
            .release_down_start_preserving_queue(&custody.0, request)
            .map_err(store_refused)?
        {
            return Err(Refusal::Busy);
        }
        Ok(())
    }
}

pub(crate) trait SettlesRefusedClaudeLaunches {
    /// Lifts the fence of a refused Claude launch whose recorded pane Herdr's
    /// own snapshot shows gone, or lies in a Herdr session other than the
    /// configured one, and whose reserved session Claude's own registry shows
    /// no live process of. Anything else keeps the fence.
    fn resume_refused_claude_launches(&self, faculty: &Faculty) -> bool;
    /// The caller holds exact launch-effect ownership, not dispatch. A Bare
    /// pane is closed first; the pane custody is then orphaned, once no live
    /// process runs the launch's reserved session: a harness can outlive its
    /// pane. A pane in another Herdr session than the configured one is out
    /// of reach: Herdr is not read for it, and the registry alone settles it.
    fn refused_claude_pane_gone(&self, attempt: &LaunchAttempt) -> bool;
    /// Returns the reservation of a refused Claude launch whose pane and
    /// harness are shown gone: true once it is clear. The caller holds exact
    /// launch-effect ownership, not dispatch.
    fn release_refused_claude_launch(&self, attempt: &LaunchAttempt) -> bool;
    /// Whether Claude's own session registry shows no live process of the
    /// session the launch reserved. Unreadable evidence proves nothing.
    fn reserved_claude_session_ended(&self, request: &signal_flow::LaunchRequestId) -> bool;
}

impl SettlesRefusedClaudeLaunches for RunningNexus {
    fn resume_refused_claude_launches(&self, faculty: &Faculty) -> bool {
        use crate::generated::overriding::{HeedsOverrides, SerializesPermaflowEffects};
        use crate::store::down::ReadsRefusedClaudePanes;
        let Ok(requests) = self.store.launch_claim_requests() else {
            return false;
        };
        for request in requests {
            let turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
            if self.held() || self.permaflow_held(faculty.clone()) {
                return false;
            }
            let Ok(Some(attempt)) = self.store.launch_attempt(&request.0) else {
                continue;
            };
            if attempt.launch_profile.faculty != *faculty
                || !matches!(self.store.refused_claude_pane(&request), Ok(Some(_)))
            {
                continue;
            }
            let Some(_launch_effect) = self.launch_calls.try_effect(&request.0) else {
                continue;
            };
            let _authority = self.store.effect_epochs.enter(faculty);
            if !self.launch_effect_pending(&request.0) {
                continue;
            }
            let _effect = self.waking.effect(faculty.clone());
            drop(turn);
            if !self.release_refused_claude_launch(&attempt) {
                continue;
            }
            let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
            let _ = self.store.release_down_start(faculty, &request);
        }
        true
    }

    fn release_refused_claude_launch(&self, attempt: &LaunchAttempt) -> bool {
        let request = &attempt.launch_request_id;
        // Only Herdr's own snapshot of a recorded pane in the configured
        // session, and Claude's own registry of its sessions, lift the fence;
        // for a pane out of reach, the registry alone.
        self.refused_claude_pane_gone(attempt)
            && self.release_launch_reservation(request).is_ok()
            && matches!(self.store.reservation_clear(request), Ok(true))
    }

    fn reserved_claude_session_ended(&self, request: &signal_flow::LaunchRequestId) -> bool {
        use crate::claude::ReadsClaudeSessions;
        use crate::store::launch_reservation_owner::{
            KeepsLaunchReservationOwners, TracksLaunchClaims,
        };
        // The session the reserved FlowId claims, as the claim recorded it:
        // it outlives the claim marker once the reservation is returned.
        let session = match self.store.launch_claim(request) {
            Ok(Some(claim)) => claim.native_session_id,
            Ok(None) => match self.store.reservation_for_launch(request) {
                Ok(Some(owner)) => owner.native_session_id,
                Ok(None) | Err(_) => return false,
            },
            Err(_) => return false,
        };
        !session.0.is_empty()
            && self.herdr.claude_sessions.session_process(&session.0) == Some(None)
    }

    fn refused_claude_pane_gone(&self, attempt: &LaunchAttempt) -> bool {
        use crate::herdr::{ClosesBareLaunchPane, RecordedLaunchPanePresence};
        use crate::store::down::ReadsRefusedClaudePanes;
        let request = &attempt.launch_request_id;
        let Ok(Some(stored)) = self.store.refused_claude_pane(request) else {
            return false;
        };
        if !stored.orphaned.0 {
            let pane = &stored.herdr_pane_binding;
            if pane.launch_request_id != *request
                || pane.herdr_session_name != attempt.launch_profile.herdr_session_name
            {
                return false;
            }
            // Herdr is run on the configured session alone. A pane recorded
            // in another session is out of reach: as Restart does with a
            // seat there, nothing of it is read, closed or waited for, and
            // Claude's own registry below is the whole proof.
            if !self.out_of_reach(&pane.herdr_session_name) {
                let route = HerdrRoute {
                    herdr_session_name: pane.herdr_session_name.clone(),
                    herdr_agent_name: pane.herdr_agent_name.clone(),
                    herdr_pane_id: pane.herdr_pane_id.clone(),
                    herdr_terminal_id: pane.herdr_terminal_id.clone(),
                };
                match self
                    .herdr
                    .recorded_launch_pane_presence(pane, &HarnessKind::Claude)
                {
                    RecordedLaunchPanePresence::Absent => {}
                    RecordedLaunchPanePresence::Bare => {
                        let Some(_lease) = self.pane_leases.try_hold(&route) else {
                            return false;
                        };
                        if !self.herdr.close_bare_launch_pane(&route) {
                            return false;
                        }
                    }
                    RecordedLaunchPanePresence::Present | RecordedLaunchPanePresence::Unknown => {
                        return false;
                    }
                }
            }
        }
        // A harness can outlive its pane: an orphaned pane, too, waits for
        // Claude's own registry to show its session's process gone.
        if !self.reserved_claude_session_ended(request) {
            return false;
        }
        let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
        self.launch_effect_pending(&request.0)
            && matches!(self.store.orphan_launch_pane(&request.0), Ok(true))
    }
}

trait SettlesLaunchesWithoutPanes {
    fn refuse_launch_without_pane(
        &self,
        request: &signal_flow::LaunchRequestId,
        proof: NoPaneEvidence,
        rejection: StartRejection,
    ) -> Output;
    fn resume_launches_without_panes(&self, faculty: &Faculty) -> bool;
}

impl SettlesLaunchesWithoutPanes for RunningNexus {
    fn refuse_launch_without_pane(
        &self,
        request: &signal_flow::LaunchRequestId,
        proof: NoPaneEvidence,
        rejection: StartRejection,
    ) -> Output {
        let turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
        if !self.launch_effect_pending(&request.0) {
            return self.unsettled_launch_refusal(&request.0);
        }
        let response = match self
            .store
            .begin_launch_no_pane(request, proof, rejection.clone())
        {
            Ok(_) => self.settle_guarded(&request.0, Output::StartRejected(rejection), &turn),
            Err(error) => {
                eprintln!(
                    "flow-nexus: launch {} no-pane proof not recorded: {error}",
                    request.0
                );
                self.unsettled_launch_refusal(&request.0)
            }
        };
        drop(turn);
        self.release_proven_launch_reservation(request);
        response
    }

    fn resume_launches_without_panes(&self, faculty: &Faculty) -> bool {
        use crate::generated::overriding::{HeedsOverrides, SerializesPermaflowEffects};
        let Ok(plans) = self.store.launches_without_panes() else {
            return false;
        };
        for candidate in plans {
            let turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
            if self.held() || self.permaflow_held(faculty.clone()) {
                return false;
            }
            let request = &candidate.request;
            let Ok(Some(attempt)) = self.store.launch_attempt(&request.0) else {
                continue;
            };
            if attempt.launch_profile.faculty != *faculty {
                continue;
            }
            let Some(_launch_effect) = self.launch_calls.try_effect(&request.0) else {
                continue;
            };
            if !matches!(self.store.launch_no_pane(request), Ok(Some(plan)) if plan == candidate) {
                continue;
            }
            let _authority = self.store.effect_epochs.enter(faculty);
            if !self.launch_effect_pending(&request.0) {
                continue;
            }
            let _effect = self.waking.effect(faculty.clone());
            self.settle_guarded(
                &request.0,
                Output::StartRejected(candidate.rejection),
                &turn,
            );
            drop(turn);
            if self.release_proven_launch_reservation(request) {
                let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
                let _ = self.store.release_down_start(faculty, request);
            }
        }
        true
    }
}

trait ReturnsProvenLaunchReservations {
    /// The caller holds exact launch-effect ownership, not dispatch.
    fn release_proven_launch_reservation(&self, request: &signal_flow::LaunchRequestId) -> bool;
}

impl ReturnsProvenLaunchReservations for RunningNexus {
    fn release_proven_launch_reservation(&self, request: &signal_flow::LaunchRequestId) -> bool {
        if !self.launch_effect_pending(&request.0)
            || (!matches!(self.store.completed_launch_no_pane(request), Ok(true))
                && !matches!(self.store.completed_native_absence(request), Ok(true)))
        {
            return false;
        }
        match self.store.reservation_clear(request) {
            Ok(true) => return true,
            Ok(false) => {}
            Err(_) => return false,
        }
        #[cfg(test)]
        crate::test_faults::InjectsCrashes::crash_if_armed(
            &self.store.faults,
            crate::test_faults::CrashPoint::BeforeProvenReservationRelease,
        );
        match self.release_launch_reservation(request) {
            Ok(()) => matches!(self.store.reservation_clear(request), Ok(true)),
            Err(error) => {
                eprintln!(
                    "flow-nexus: launch {} reservation release remains owed: {error}",
                    request.0
                );
                false
            }
        }
    }
}

trait CleansOpenedCodexLaunches {
    fn unsettled_launch_refusal(&self, request: &str) -> Output;
    fn refuse_codex_launch(&self, request: &str, model: &str, rejection: StartRejection) -> Output;
    fn clean_opened_codex_launch(
        &self,
        cleanup: &LaunchCleanup,
        model: &str,
        replay: bool,
    ) -> Option<signal_flow::OpenedThread>;
    fn clean_opened_codex_pane(&self, request: &str, thread: &str) -> LaunchTeardown;
}

trait AccountsForLaunchRefusal {
    /// A structured Spawn refusal from an earlier Nexus may already contain
    /// the exact archive acknowledgement, even if no cleanup row was left.
    fn archived_thread(&self, thread: &str) -> bool;
}

impl AccountsForLaunchRefusal for StartRejection {
    fn archived_thread(&self, thread: &str) -> bool {
        matches!(self, StartRejection::HarnessSpawnRefused(refusal)
            if refusal.opened_thread_option.as_ref().is_some_and(|opened|
                opened.native_session_id.0 == thread
                    && opened.thread_archive == signal_flow::ThreadArchive::Archived))
    }
}

impl CleansOpenedCodexLaunches for RunningNexus {
    fn unsettled_launch_refusal(&self, request: &str) -> Output {
        match self.store.launch_attempt(request) {
            Ok(Some(attempt)) => Output::LaunchPending(attempt),
            _ => Output::Refused(signal_flow::Refusal::Store(
                "launch refusal custody not recorded".into(),
            )),
        }
    }

    fn refuse_codex_launch(
        &self,
        request: &str,
        model: &str,
        mut rejection: StartRejection,
    ) -> Output {
        // Do not admit new calls out of a refused launch. If a prompt could
        // have been sent, the cleanup answers old invocations from durable
        // records (and refuses unknown ones) before archiving.
        drop(self.launch_calls.take_responder(request));
        let thread = match self.store.opened_thread(request) {
            Ok(Some(thread)) => thread,
            Ok(None) => {
                self.abandon_refused_launch(request, &HarnessKind::Codex, None);
                return Output::StartRejected(rejection);
            }
            Err(_) => return self.unsettled_launch_refusal(request),
        };
        let cleanup = {
            let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
            if !self.launch_effect_pending(request) {
                return self.unsettled_launch_refusal(request);
            }
            match self.store.begin_launch_cleanup(request, &thread) {
                Ok(cleanup) => cleanup,
                Err(_) => return self.unsettled_launch_refusal(request),
            }
        };
        let replay = match self.store.launch_attempt(request) {
            Ok(Some(attempt)) => attempt.prompt_delivery_intent_option.is_some(),
            _ => return self.unsettled_launch_refusal(request),
        };
        if let Some(account) = self.clean_opened_codex_launch(&cleanup, model, replay)
            && let StartRejection::HarnessSpawnRefused(ref mut refusal) = rejection
        {
            refusal.opened_thread_option = Some(account);
        }
        // Finish the refusal while still owning the exact launch. Resume
        // must not replace this refusal with a historical one in the gap
        // between returning from start and the caller's settlement.
        let turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
        self.settle_guarded(request, Output::StartRejected(rejection), &turn)
    }

    fn clean_opened_codex_launch(
        &self,
        cleanup: &LaunchCleanup,
        model: &str,
        replay: bool,
    ) -> Option<signal_flow::OpenedThread> {
        use crate::codex::{AccountsOpenedThread, DeletesUnrunThread};
        use crate::send_tool::RefusesInterruptedCalls;
        let request = &cleanup.launch_request_id.0;
        let thread = &cleanup.native_session_id.0;
        if !self.launch_effect_pending(request)
            || !matches!(self.store.opened_thread(request), Ok(Some(id)) if id == *thread)
            || !matches!(self.store.thread_launch(thread), Ok(Some(id)) if id == *request)
        {
            return None;
        }
        let mut account = None;
        if cleanup.step(CleanupPart::Thread) == CleanupStep::Pending
            && let Ok(adapter) =
                crate::codex::PlacesCodexThreads::launch_codex_adapter(self, request, model)
        {
            if replay {
                let answered = self.refuse_interrupted_calls(thread, &adapter);
                eprintln!("flow-nexus: launch {request} replayed {thread}: {answered:?}");
            }
            let read = adapter.account_opened_thread(thread);
            if read.native_session_id.0 == *thread
                && read.thread_archive == signal_flow::ThreadArchive::Archived
            {
                // A launch that never delivered a prompt ran no turn the
                // user saw, so its archived thread holds nothing: it is
                // deleted. A replayed launch (a prompt may have been sent)
                // and a thread with a turn stay archived.
                if !replay
                    && read.first_turn == signal_flow::FirstTurn::Unread
                    && let Err(error) = adapter.delete_unrun_thread(thread)
                {
                    eprintln!("flow-nexus: launch {request} thread {thread} not deleted: {error}");
                }
                let _ = EffectAuthority::while_current(|| {
                    self.store.finish_cleanup_step(request, CleanupPart::Thread)
                });
            }
            account = Some(read);
        }
        if cleanup.step(CleanupPart::Pane) == CleanupStep::Pending {
            match self.clean_opened_codex_pane(request, thread) {
                LaunchTeardown::TakenDown => {
                    let _ = EffectAuthority::while_current(|| {
                        self.store.finish_cleanup_step(request, CleanupPart::Pane)
                    });
                }
                kept => eprintln!("flow-nexus: launch {request} pane cleanup not proven: {kept:?}"),
            }
        }
        account
    }

    fn clean_opened_codex_pane(&self, request: &str, thread: &str) -> LaunchTeardown {
        let unproven = LaunchTeardown::Kept(PaneOwnership::Unknown);
        let Ok(Some(attempt)) = self.store.launch_attempt(request) else {
            return unproven;
        };
        if !matches!(&attempt.native_launch_intent_option, Some(intent)
            if intent.launch_request_id.0 == request && intent.harness_kind == HarnessKind::Codex)
        {
            return unproven;
        }
        let bound = attempt.native_launch_binding_option;
        let (pane, recorded) = match self.store.recorded_launch_pane(request) {
            Ok(Some(pane)) => (pane, true),
            Ok(None) => match &bound {
                Some(binding) => (binding.herdr_pane_binding.clone(), false),
                None => return unproven,
            },
            Err(_) => return unproven,
        };
        if pane.launch_request_id.0 != request
            || bound.as_ref().is_some_and(|binding| {
                binding.native_session_id.0 != thread
                    || binding.harness_kind != HarnessKind::Codex
                    || binding.herdr_pane_binding != pane
            })
        {
            return unproven;
        }
        let route = HerdrRoute {
            herdr_session_name: pane.herdr_session_name,
            herdr_agent_name: pane.herdr_agent_name,
            herdr_pane_id: pane.herdr_pane_id,
            herdr_terminal_id: pane.herdr_terminal_id,
        };
        let Some(_lease) = self.pane_leases.try_hold(&route) else {
            return unproven;
        };
        let (flow_id, registered) = if let Some(binding) = bound {
            match self.store.flow_node(&binding.flow_id.0) {
                Ok(node) => (binding.flow_id, node),
                Err(_) => return unproven,
            }
        } else {
            (signal_flow::FlowId(String::new()), None)
        };
        use crate::restarting::{ExitProof, ProcFs, ProvesExit};
        use crate::store::restart::RecordsRestarts;
        let birth = if flow_id.0.is_empty() {
            None
        } else {
            match self.store.seat_birth(&flow_id.0) {
                Ok(Some(birth)) if birth.herdr_route != route => return unproven,
                Ok(birth) => birth,
                Err(_) => return unproven,
            }
        };
        let route_selection = HerdrRouteSelection::Available(route);
        if registered.as_ref().is_some_and(|node| {
            node.session_id.0 != thread
                || node.harness_kind != HarnessKind::Codex
                || node.herdr_route_selection != route_selection
        }) {
            return LaunchTeardown::Kept(PaneOwnership::Foreign);
        }
        let node = FlowNode {
            flow_id,
            session_id: signal_flow::SessionId(thread.into()),
            harness_kind: HarnessKind::Codex,
            endpoint_selection: EndpointSelection::Unavailable,
            herdr_route_selection: route_selection,
            origin: Origin::Unbound,
            flow_lifecycle: FlowLifecycle::Pending,
        };
        match self.herdr.pane_ownership(&node) {
            PaneOwnership::Absent => {}
            PaneOwnership::Owned | PaneOwnership::Bare => {
                if self.perform(Operation::Close(node.clone())) != Outcome::Closed {
                    return LaunchTeardown::CloseFailed;
                }
                let after = self.herdr.pane_ownership(&node);
                if after != PaneOwnership::Absent {
                    return LaunchTeardown::Kept(after);
                }
            }
            kept => return LaunchTeardown::Kept(kept),
        }
        if birth
            .is_some_and(|birth| !matches!(birth.process.exit_proof(&ProcFs), ExitProof::Exited(_)))
        {
            return unproven;
        }
        if let Some(registered) = registered.filter(|node| node.flow_lifecycle.is_live()) {
            let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
            if !self.launch_effect_pending(request)
                || !matches!(self.store.flow_node(&registered.flow_id.0), Ok(Some(current)) if current == registered)
            {
                return unproven;
            }
            if self.perform(Operation::Record(Record_Data::Stopped(registered.flow_id)))
                != Outcome::Recorded
            {
                return LaunchTeardown::StopUnrecorded;
            }
        }
        // Keep the original binding as teardown evidence, but never
        // present a proved closed pane as eligible to bind a launch.
        if recorded
            && !matches!(
                EffectAuthority::while_current(|| self.store.orphan_launch_pane(request)),
                Some(Ok(true))
            )
        {
            return unproven;
        }
        LaunchTeardown::TakenDown
    }
}

trait DescribesLaunchInspection {
    fn launch_inspection(self, store: &crate::store::FlowStore) -> LaunchInspection;
}

impl DescribesLaunchInspection for LaunchInspectionRecords {
    fn launch_inspection(self, store: &crate::store::FlowStore) -> LaunchInspection {
        let launch_status_outcome_option = self
            .launch_outcome_option
            .and_then(|outcome| outcome.status_outcome(store));
        LaunchInspection {
            launch_attempt: self.launch_attempt,
            launch_status_outcome_option,
            flow_node_option: self.flow_node_option,
        }
    }
}

/// Helpers of the launch verbs that are not themselves wire operations.
pub(crate) trait ResumesReplacement {
    fn as_replacement(response: Output) -> Output;
    /// The Record operation that stores what a launch request came to.
    fn settled_as(launch_request_id: &str, launch_outcome: LaunchOutcome) -> Operation;
    /// Confirms a launch whose receipt was observed: it is Started.
    fn confirmed(&self, flow_id: &str) -> Output;
    /// The answer to a native launch step that did not succeed: the stage
    /// and category its operation failed with, else the step's stage with
    /// the catch-all category.
    fn native_refused(stage: NativeLaunchStage, outcome: Outcome) -> Output;
}

impl ResumesReplacement for RunningNexus {
    fn native_refused(stage: NativeLaunchStage, outcome: Outcome) -> Output {
        Output::StartRejected(StartRejection::NativeLaunchRefused(match outcome {
            Outcome::Failed(Failed_Data::LaunchRefused(refusal)) => refusal,
            _ => NativeLaunchRefusal {
                native_launch_stage: stage,
                native_launch_failure: NativeLaunchFailure::AdapterRefused,
            },
        }))
    }

    fn settled_as(launch_request_id: &str, launch_outcome: LaunchOutcome) -> Operation {
        Operation::Record(Record_Data::Settled(Record_Data_Settled_Data {
            launch_request_id: signal_flow::LaunchRequestId(launch_request_id.into()),
            launch_outcome,
        }))
    }

    fn confirmed(&self, flow_id: &str) -> Output {
        match self.perform(Operation::Confirm(signal_flow::FlowId(flow_id.into()))) {
            Outcome::Started(started) => {
                // A Stop that landed before this commit found the seat
                // unconfirmed and left it; it is settled once the gate is
                // released.
                self.note_stop_at_confirmation(flow_id);
                Output::Started(started)
            }
            Outcome::Failed(Failed_Data::Unstarted) => {
                Output::StartRejected(StartRejection::NativeLaunchRefused(NativeLaunchRefusal {
                    native_launch_stage: NativeLaunchStage::Confirm,
                    native_launch_failure: NativeLaunchFailure::SessionUnrecorded,
                }))
            }
            Outcome::Failed(Failed_Data::FacultyAwake) => {
                Output::StartRejected(StartRejection::FacultyAwake)
            }
            _ => Output::StartRejected(StartRejection::LaunchPersistenceRefused),
        }
    }

    fn as_replacement(response: Output) -> Output {
        match response {
            Output::StartRejected(rejection) => {
                Output::ReplaceRejected(ReplaceRejection::LaunchRefused(rejection))
            }
            response => response,
        }
    }
}

pub trait ObservesLaunch {
    fn observe_launch(
        &self,
        launch_request_id: &str,
        cancellation: &ObservationCancellation,
        send: &mut dyn FnMut(&Output) -> Result<(), String>,
    ) -> Result<(), String>;
}

impl ObservesLaunch for RunningNexus {
    fn observe_launch(
        &self,
        launch_request_id: &str,
        cancellation: &ObservationCancellation,
        send: &mut dyn FnMut(&Output) -> Result<(), String>,
    ) -> Result<(), String> {
        let changes = self.store.launch_changes.clone();
        let mut sent_phase: Option<LaunchAttemptPhase> = None;
        loop {
            let seen = changes.current();
            cancellation.check()?;
            let answer = self.launch_status(launch_request_id);
            let Output::LaunchInspected(inspection) = &answer else {
                return send(&answer);
            };
            if inspection.launch_status_outcome_option.is_some() {
                return send(&answer);
            }
            let phase = &inspection.launch_attempt.launch_attempt_phase;
            if sent_phase.as_ref() != Some(phase) {
                send(&answer)?;
                sent_phase = Some(phase.clone());
            }
            changes.after_while(seen, &|| cancellation.cause().is_none());
        }
    }
}

impl crate::generated::overriding::ResumesHeldLaunches for RunningNexus {
    fn resume_held_launches<N: crate::generated::overriding::NamesFaculty>(
        &self,
        input: N,
    ) -> bool {
        use crate::generated::overriding::{HeedsOverrides, ParksHeldLaunches};
        use crate::registering::ObservesForeignRegistration;
        let faculty = input.faculty();
        let mut turn = self
            .dispatch_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if self.held() || self.permaflow_held(faculty.clone()) {
            return false;
        }
        let Ok(markers) = self.store.held_launches() else {
            return false;
        };
        for marker in markers {
            if self.held() || self.permaflow_held(faculty.clone()) {
                break;
            }
            let Ok(Some(attempt)) = self.store.launch_attempt(&marker.launch_request_id.0) else {
                continue;
            };
            if attempt.launch_profile.faculty != faculty {
                continue;
            }
            match self.store.launch_outcome(&marker.launch_request_id.0) {
                Ok(Some(outcome)) => {
                    // A retained marker from an earlier settlement is removed
                    // by the same atomic settlement, and never executed.
                    let _ = self.perform(Self::settled_as(&marker.launch_request_id.0, outcome));
                    continue;
                }
                Ok(None) => {}
                Err(_) => continue,
            }
            if attempt.launch_attempt_phase == LaunchAttemptPhase::Reserved
                && !matches!(
                    self.store
                        .legacy_parked_unresolved(&marker.launch_request_id),
                    Ok(false)
                )
            {
                continue;
            }
            use crate::store::overriding::DecidesParkedLaunches;
            if !matches!(
                self.store.start_permitted(&marker.launch_request_id),
                Ok(true)
            ) {
                continue;
            }
            let order = match self
                .store
                .ordered_launch_request(&marker.launch_request_id.0)
            {
                Ok(order) => order,
                Err(_) => continue,
            };
            if order.as_ref().is_some_and(|order| {
                !matches!(
                    self.running_predecessor(&order.faculty, &order.predecessor.0),
                    Ok(true)
                )
            }) {
                // Held still owns the attempt; it is not authority to
                // start a replacement without its predecessor.
                continue;
            }
            // Settled outcomes above remain readable; do not begin
            // unstarted native work once this faculty is held elsewhere.
            if !matches!(self.observes_foreign_registration(&faculty), Ok(false)) {
                return false;
            }
            drop(turn);
            let response =
                self.start_with_order(attempt.launch_profile, attempt.origin, order.as_ref());
            turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
            if response == Output::StartRejected(StartRejection::LaunchRequestConflict) {
                // This is the stored parked profile, not a conflicting caller.
                // Changed configuration refuses this request terminally.
                let _ = self.perform(Self::settled_as(
                    &marker.launch_request_id.0,
                    LaunchOutcome::StartRejected(StartRejection::LaunchRequestConflict),
                ));
            } else {
                let _ = self.settle_guarded(&marker.launch_request_id.0, response, &turn);
            }
            use crate::store::fresh_launch::TracksFreshLaunches;
            if let Ok(Some(claim)) = self.store.fresh_cohort(&faculty)
                && claim.launch_request_id == marker.launch_request_id
                && let Some(_reconciliation) =
                    self.launch_calls.try_effect(&claim.launch_request_id.0)
                && self.store.reconcile_fresh(&claim).is_err()
            {
                return false;
            }
        }
        true
    }
}

impl crate::generated::overriding::ResumesPermaflowCleanup for RunningNexus {
    fn resume_permaflow_cleanup<N: crate::generated::overriding::NamesFaculty>(
        &self,
        input: N,
    ) -> bool {
        use crate::generated::overriding::{HeedsOverrides, RecognizesInterruptedLaunches};
        let faculty = input.faculty();
        if self.held() || self.permaflow_held(faculty.clone()) {
            return false;
        }
        if !self.resume_pre_intent_claims(&faculty)
            || !self.resume_launches_without_panes(&faculty)
            || !self.resume_absent_native_cleanup(&faculty)
            || !self.resume_refused_claude_launches(&faculty)
        {
            return false;
        }
        let opened = match self.store.opened_threads() {
            Ok(opened) => opened,
            Err(error) => {
                eprintln!("flow-nexus: opened launch threads unreadable: {error}");
                return false;
            }
        };
        for opened in opened {
            let turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
            if self.held() || self.permaflow_held(faculty.clone()) {
                return false;
            }
            let launch_request_id = opened.launch_request_id.0;
            let thread = opened.native_session_id.0;
            let Some(_launch_effect) = self.launch_calls.try_effect(&launch_request_id) else {
                // An opened-but-unbound row is a live launch phase as well
                // as a crash phase. Only this probe distinguishes them.
                continue;
            };
            let Ok(Some(attempt)) = self.store.launch_attempt(&launch_request_id) else {
                continue;
            };
            if attempt.launch_profile.faculty != faculty {
                continue;
            }
            use crate::generated::overriding::{HeedsOverrides, SerializesPermaflowEffects};
            let _authority = self.store.effect_epochs.enter(&faculty);
            if !self.launch_effect_pending(&launch_request_id) {
                continue;
            }
            let _effect = self.waking.effect(attempt.launch_profile.faculty.clone());
            if self.permaflow_held(attempt.launch_profile.faculty.clone()) {
                continue;
            }
            let outcome = match self.store.launch_outcome(&launch_request_id) {
                Ok(outcome) => outcome,
                Err(_) => continue,
            };
            let refusal = match &outcome {
                Some(
                    LaunchOutcome::StartRejected(refusal)
                    | LaunchOutcome::ReplaceRejected(ReplaceRejection::LaunchRefused(refusal)),
                ) => Some(refusal),
                Some(_) => continue, // A different terminal result is not ours to undo.
                None => None,
            };
            let held = match self.store.launch_cleanup(&launch_request_id) {
                Ok(held) => held,
                Err(_) => continue,
            };
            let interrupted = if outcome.is_none() && held.is_none() {
                // Marked Starts own their queue until exact recovery; do
                // not turn a possible adoption into historical cleanup.
                if !matches!(
                    self.store
                        .implicit_down_start(&faculty, &attempt.launch_request_id),
                    Ok(false)
                ) {
                    continue;
                }
                match self.store.launch_is_interrupted(attempt.clone()) {
                    Ok(interrupted) => interrupted,
                    Err(_) => continue,
                }
            } else {
                false
            };
            if refusal.is_none() && held.is_none() && !interrupted {
                continue;
            }
            let mut cleanup = match self.store.begin_launch_cleanup(&launch_request_id, &thread) {
                Ok(cleanup) => cleanup,
                Err(error) => {
                    eprintln!(
                        "flow-nexus: launch {launch_request_id} cleanup not recorded: {error}"
                    );
                    continue;
                }
            };
            if cleanup.step(CleanupPart::Thread) == CleanupStep::Pending
                && refusal.is_some_and(|refusal| refusal.archived_thread(&thread))
                && let Ok(Some(recorded)) = self
                    .store
                    .finish_cleanup_step(&launch_request_id, CleanupPart::Thread)
            {
                cleanup = recorded;
            }
            if outcome.is_none() {
                // This is historical, not a live in-progress launch. The
                // durable row precedes any newly settled terminal refusal.
                self.settle_guarded(
                    &launch_request_id,
                    Output::StartRejected(StartRejection::NativeLaunchRefused(
                        NativeLaunchRefusal {
                            native_launch_stage: NativeLaunchStage::Spawn,
                            native_launch_failure: NativeLaunchFailure::Unclassified,
                        },
                    )),
                    &turn,
                );
            }
            // Never hold dispatch over external archive/close. The exact
            // launch lease still excludes another owner of these effects.
            drop(turn);
            if !cleanup.is_complete() {
                self.clean_opened_codex_launch(
                    &cleanup,
                    &attempt.launch_profile.model_name.0,
                    true,
                );
            }
            let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
            if self
                .store
                .launch_cleanup(&launch_request_id)
                .ok()
                .flatten()
                .is_some_and(|cleanup| cleanup.is_complete())
            {
                let _ = self
                    .store
                    .release_down_start(&faculty, &attempt.launch_request_id);
            }
        }
        true
    }
}
