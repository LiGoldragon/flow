//! The Operation root at work: every effect the running Nexus performs is
//! one generated `Operation`, performed through `Performs` on the Nexus that
//! holds the store, Herdr, the Codex endpoints and the composer, and every
//! answer is one generated `Outcome`. The launch, stop, retire and delivery
//! paths decide what to do next; this is the only place they act.

use crate::RunningNexus;
use crate::assignment_authority::{EffectAuthority, StewardsAddressAuthority};
use crate::codex::{OpensCodexThread, SubmitsBoundCodexPart, ThreadOpenProgress};
use crate::composition::{ComposesInRoot, HandoverRoot, HarnessedProfile};
use crate::generated::operation::{
    Failed_Data, LaunchReservation, Open_Data, Operation, Outcome, PaneLaunch, Record_Data,
    Record_Data_Asleep_Data, Record_Data_Awoken_Data, Record_Data_Context_Data,
    Record_Data_Harness_Data, Record_Data_Settled_Data, Register_Data, Reserved_Data, Submit_Data,
    Title_Data,
};
use crate::generated::starter::DerivesHarness;
use crate::herdr::launch::{
    NativeTargetRefusal, NoPaneEvidence, ObservesNativeLaunchBinding, OpenLaunchPaneFailure,
    OpensLaunchPaneWithEvidence, SpawnFailure, StartsConfiguredNativeHerdrHarness,
    SubmitsStartupPart, TitleRefusal, TitlesNativeFlow,
};
use crate::herdr::{OperatesHerdrPane, ReadsHerdrPanes};
use crate::launching::ResolvesLaunchRoot;
use crate::live::HoldsLiveValue;
use crate::send_tool::ServesLaunchCalls;
use crate::store::native_absence::NativeAbsence;
use crate::store::{
    ConfirmsStartedFlow, FlowRegistration, RecordsFlowLifecycle, RecordsLaunchOutcome,
    RecordsNativeLaunchBinding, RecordsNativeLaunchIntent, RecordsPromptDeliveryIntent,
    RecordsPromptDeliveryResult, RecordsRegistrationAcknowledgement, RecordsReplacement,
    RegistersFlowIdentity, ReservesLaunchAttempt,
};
use crate::store::{ManagesMetaflowState, ReadsFlowRows};
use crate::title::TitleRefused;
use crate::waking::PerformsWakeAndDrain;
use signal_flow::{
    HarnessKind, LaunchAttemptReservation, NativeLaunchFailure, NativeLaunchRefusal,
    NativeLaunchStage, Output, StartRejection,
};

/// Performs Open while retaining affirmative evidence before workspace creation.
pub(crate) trait PerformsOpenWithEvidence {
    fn open_with_evidence(&self, open: Open_Data) -> (Outcome, Option<NoPaneEvidence>);
}

impl PerformsOpenWithEvidence for RunningNexus {
    fn open_with_evidence(
        &self,
        Open_Data {
            composed_launch,
            root,
        }: Open_Data,
    ) -> (Outcome, Option<NoPaneEvidence>) {
        match self
            .herdr
            .open_launch_pane(&composed_launch, std::path::Path::new(&root.0))
        {
            Ok(pane) => (Outcome::Opened(pane), None),
            Err(OpenLaunchPaneFailure::NotIssued(proof, detail)) => (
                NativeLaunchRefusal::refused(NativeLaunchStage::Open, detail),
                Some(proof),
            ),
            Err(OpenLaunchPaneFailure::Unresolved(detail)) => (
                NativeLaunchRefusal::refused(NativeLaunchStage::Open, detail),
                None,
            ),
        }
    }
}

/// Perform Spawn without erasing the decision made at the native boundary.
pub(crate) trait PerformsSpawnWithEvidence {
    fn spawn_with_evidence(&self, launch: PaneLaunch) -> (Outcome, Option<NativeAbsence>);
}

impl PerformsSpawnWithEvidence for RunningNexus {
    fn spawn_with_evidence(&self, launch: PaneLaunch) -> (Outcome, Option<NativeAbsence>) {
        let mut evidence = None;
        let outcome = self.perform_reporting_spawn(Operation::Spawn(launch), &mut evidence);
        (outcome, evidence)
    }
}

trait LabelsNativeLaunchStage {
    fn label(&self) -> &'static str;
}

impl LabelsNativeLaunchStage for NativeLaunchStage {
    fn label(&self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::CodexThread => "codex-thread",
            Self::Spawn => "spawn",
            Self::Bind => "bind",
            Self::Naming => "title",
            Self::Receipt => "receipt",
            Self::Confirm => "confirm",
            Self::Unclassified => "unclassified",
        }
    }
}

/// The fixed, actionable categories Flow may retain from an adapter failure.
/// Adapter error text and stderr may contain private paths, arguments, or
/// provider output, so they are deliberately never stored or printed.
pub(crate) trait ClassifiesNativeLaunchFailure {
    fn label(&self) -> &'static str;
    fn from_adapter_error(error: &str) -> Self;
}

impl ClassifiesNativeLaunchFailure for NativeLaunchFailure {
    fn label(&self) -> &'static str {
        match self {
            Self::PaneTargetMismatch => "pane-target-mismatch",
            Self::NativeSessionMissing => "native-session-missing",
            Self::NativeIdentityConflict => "native-identity-conflict",
            Self::FlowClaimUnavailable => "flow-claim-unavailable",
            Self::HarnessMismatch => "harness-mismatch",
            Self::HerdrUnreadable => "herdr-unreadable",
            Self::ForeignBinding => "foreign-binding",
            Self::InvalidFlowId => "invalid-flow-id",
            Self::NotReady => "not-ready",
            Self::TranscriptUnreadable => "transcript-unreadable",
            Self::TitleReadbackDiffers => "title-readback-differs",
            Self::CodexNamingRefused => "codex-naming-refused",
            Self::PaneLabelRefused => "pane-label-refused",
            Self::WorkspaceLabelRefused => "workspace-label-refused",
            Self::AdapterRefused => "adapter-refused",
            Self::BoundaryMismatch => "boundary-mismatch",
            Self::ThreadNotNamed => "thread-not-named",
            Self::PartDiffers => "part-differs",
            Self::LeaveOutShown => "leave-out-shown",
            Self::ModelOrEffortDiffers => "model-or-effort-differs",
            Self::SessionUnrecorded => "session-unrecorded",
            Self::Unclassified => "unclassified",
            Self::SendToolUnsupported => "send-tool-unsupported",
        }
    }

    fn from_adapter_error(error: &str) -> Self {
        if error.contains("not ready") {
            Self::NotReady
        } else if error.contains("does not match the created native pane") {
            Self::PaneTargetMismatch
        } else if error.contains("no native session")
            || error.contains("no official native session")
            || error.contains("empty native identity")
        {
            Self::NativeSessionMissing
        } else if error.contains("conflicts with the Flow-selected")
            || error.contains("not the one Flow reserved")
            || error.contains("observed native identity")
        {
            Self::NativeIdentityConflict
        } else if error.contains("flow claim") || error.contains("flow-id claim") {
            Self::FlowClaimUnavailable
        } else if error.contains("harness") {
            Self::HarnessMismatch
        } else {
            Self::AdapterRefused
        }
    }
}

impl From<&TitleRefusal> for NativeLaunchFailure {
    fn from(refusal: &TitleRefusal) -> Self {
        match refusal {
            TitleRefusal::ForeignBinding => Self::ForeignBinding,
            TitleRefusal::Title(TitleRefused::InvalidFlowId) => Self::InvalidFlowId,
            TitleRefusal::Target(target) => target.into(),
            TitleRefusal::NotReady => Self::NotReady,
            TitleRefusal::TranscriptUnreadable => Self::TranscriptUnreadable,
            TitleRefusal::ReadbackDiffers => Self::TitleReadbackDiffers,
            TitleRefusal::CodexNamingRefused => Self::CodexNamingRefused,
            TitleRefusal::PaneLabelRefused => Self::PaneLabelRefused,
            TitleRefusal::WorkspaceLabelRefused => Self::WorkspaceLabelRefused,
        }
    }
}

impl From<&NativeTargetRefusal> for NativeLaunchFailure {
    fn from(refusal: &NativeTargetRefusal) -> Self {
        match refusal {
            NativeTargetRefusal::HerdrUnreadable(_) => Self::HerdrUnreadable,
            NativeTargetRefusal::PaneMismatch => Self::PaneTargetMismatch,
            NativeTargetRefusal::NoNativeSession => Self::NativeSessionMissing,
            NativeTargetRefusal::IdentityInexact => Self::NativeIdentityConflict,
        }
    }
}

/// A native launch step's refusal: logged as a fixed line, then answered
/// on the operation's outcome with its stage and category.
pub(crate) trait RefusesNativeLaunch {
    fn refused(stage: NativeLaunchStage, adapter_error: String) -> Outcome;
    /// A typed Title refusal, logged by its own category.
    fn refused_title(refusal: &TitleRefusal) -> Outcome;
    fn logged(self) -> Outcome;
    fn log_line(&self) -> String;
}

impl RefusesNativeLaunch for NativeLaunchRefusal {
    fn refused(stage: NativeLaunchStage, adapter_error: String) -> Outcome {
        Self {
            native_launch_stage: stage,
            native_launch_failure: NativeLaunchFailure::from_adapter_error(&adapter_error),
        }
        .logged()
    }

    fn refused_title(refusal: &TitleRefusal) -> Outcome {
        Self {
            native_launch_stage: NativeLaunchStage::Naming,
            native_launch_failure: refusal.into(),
        }
        .logged()
    }

    fn logged(self) -> Outcome {
        // This fixed-format line has no adapter text, stderr, paths, IDs, or
        // request content. Its bounded fields remain useful for diagnosis.
        eprintln!("{}", self.log_line());
        Outcome::Failed(Failed_Data::LaunchRefused(self))
    }

    fn log_line(&self) -> String {
        format!(
            "flow-nexus: herdr stage={} category={}",
            self.native_launch_stage.label(),
            self.native_launch_failure.label()
        )
    }
}

/// The Nexus acting: one Operation in, one Outcome out.
pub trait Performs {
    fn perform(&self, operation: Operation) -> Outcome;
}

/// A journal or lifecycle write: `Ok(true)` is the only Recorded.
trait AnswersRecord {
    fn recorded(self) -> Outcome;
}

impl<E> AnswersRecord for Result<bool, E> {
    fn recorded(self) -> Outcome {
        match self {
            Ok(true) => Outcome::Recorded,
            Ok(false) | Err(_) => Outcome::Failed(Failed_Data::StoreRefused),
        }
    }
}

impl<E> AnswersRecord for Result<(), E> {
    fn recorded(self) -> Outcome {
        match self {
            Ok(()) => Outcome::Recorded,
            Err(_) => Outcome::Failed(Failed_Data::StoreRefused),
        }
    }
}
trait FencesOperationRecords {
    fn fenced_record(&self, write: impl FnOnce() -> Outcome) -> Outcome;
}

impl FencesOperationRecords for RunningNexus {
    fn fenced_record(&self, write: impl FnOnce() -> Outcome) -> Outcome {
        EffectAuthority::while_current(write).unwrap_or(Outcome::Failed(Failed_Data::StoreRefused))
    }
}

impl Performs for RunningNexus {
    fn perform(&self, operation: Operation) -> Outcome {
        self.perform_reporting_spawn(operation, &mut None)
    }
}

trait ReportsSpawnEvidence {
    fn perform_reporting_spawn(
        &self,
        operation: Operation,
        spawn_absence: &mut Option<NativeAbsence>,
    ) -> Outcome;
}

impl ReportsSpawnEvidence for RunningNexus {
    fn perform_reporting_spawn(
        &self,
        operation: Operation,
        spawn_absence: &mut Option<NativeAbsence>,
    ) -> Outcome {
        match operation {
            // A model that is not exact on its harness is never launched: its
            // receipt could not match the model the transcript records.
            Operation::Compose(profile)
                if !self
                    .codex_endpoints
                    .current()
                    .launches_exactly(&profile.model_name.0) =>
            {
                eprintln!(
                    "flow-nexus: launch {} not composed: model {} is not an exact native model",
                    profile.launch_request_id.0, profile.model_name.0
                );
                Outcome::Failed(Failed_Data::CompositionRefused(
                    signal_flow::CompositionRefusal::InexactModel,
                ))
            }
            Operation::Compose(profile) => {
                // A Start naming no leave-outs takes its permaflow's, from
                // its declaration as it stands now; the composition checks
                // them against the harness it starts on.
                let harness_kind = self
                    .codex_endpoints
                    .current()
                    .harness_for(&profile.model_name.0);
                // A declaration that cannot be read is not an empty one:
                // composing without it would start the harness with the
                // features the permaflow declares it goes without.
                let default = match self.store.declared_leave_outs(&profile.address) {
                    Ok(declared) => declared,
                    Err(_) => return Outcome::Failed(Failed_Data::StoreRefused),
                };
                // Each leave-out is a feature its harness declares; the first
                // it does not is refused, naming it.
                {
                    use crate::store::harness_features::ReadsHarnessFeatures;
                    let effective = profile
                        .leave_outs_option
                        .clone()
                        .map(|leave_outs| leave_outs.0)
                        .unwrap_or_else(|| default.clone());
                    match self
                        .store
                        .composed_launch_effects(&harness_kind, &effective)
                    {
                        Ok(_) => {}
                        Err(crate::store::StoreError::UnknownFeature(name)) => {
                            return Outcome::Failed(Failed_Data::LeaveOutRefused(
                                signal_flow::LeaveOutRefusal(signal_flow::LeaveOut(name)),
                            ));
                        }
                        Err(_) => return Outcome::Failed(Failed_Data::StoreRefused),
                    }
                }
                let request = profile.launch_request_id.clone();
                use crate::composition::ComposesCrystals;
                use crate::store::down::RecordsDown;
                match self.store.down_start_crystals(&profile.address, &request) {
                    Ok(Some(crystals)) => {
                        return match self.composer.current().compose_crystals(
                            profile,
                            harness_kind,
                            default,
                            &crystals,
                        ) {
                            Ok(launch) => Outcome::Composed(launch),
                            Err(error) => {
                                eprintln!(
                                    "flow-nexus: Down start {} not composed: {error}",
                                    request.0
                                );
                                Outcome::Failed(Failed_Data::from(error))
                            }
                        };
                    }
                    Ok(None) => {}
                    Err(_) => return Outcome::Failed(Failed_Data::StoreRefused),
                }
                // Refresh requires a current Keep even when its launch was
                // queued earlier. Compose the very body this read proved,
                // rather than looking it up a second time after validation.
                use crate::handover::RequiresKeptHandover;
                use crate::store::handover::HoldsHandovers;
                use crate::store::successor::{OwesSuccessors, SuccessionCause};
                let kept = match self.store.successor_intent(&profile.address) {
                    Ok(Some(intent))
                        if intent.launch_request_id == request
                            && matches!(
                                intent.succession_cause,
                                SuccessionCause::Refresh
                                    | SuccessionCause::Ordered(_)
                                    | SuccessionCause::EmergencyRefreshWithoutHandover(_)
                            ) =>
                    {
                        let predecessor = signal_flow::FlowId(intent.predecessor.0);
                        if profile.flow_id_option.as_ref() != Some(&predecessor) {
                            return Outcome::Failed(Failed_Data::StoreRefused);
                        }
                        match self
                            .store
                            .kept_handover_body(&profile.address, &predecessor.0)
                        {
                            Ok(Some(body)) => Some(body),
                            Ok(None) => {
                                return Outcome::Failed(Failed_Data::ContextRefused(
                                    predecessor.missing_handover_context(),
                                ));
                            }
                            Err(_) => return Outcome::Failed(Failed_Data::StoreRefused),
                        }
                    }
                    Ok(_) => None,
                    Err(_) => return Outcome::Failed(Failed_Data::StoreRefused),
                };
                // The launch's Remembering, resolved to the flows whose raw
                // records the composer reads into its first message.
                let remembered_flows = {
                    use crate::store::metaflow::ResolvesRemembering;
                    match self.store.remembered_flows(&profile) {
                        Ok(flows) => flows,
                        Err(_) => return Outcome::Failed(Failed_Data::StoreRefused),
                    }
                };
                // A successor's handover is read under the root its flow runs
                // in. A launch that names no predecessor needs none; one that
                // names a predecessor and whose root cannot be resolved is
                // refused if it is given a handover.
                let launch_root = match profile.flow_id_option {
                    None => None,
                    Some(_) => Some(self.launch_root(&profile.address).inspect_err(|rejection| {
                        eprintln!(
                            "flow-nexus: launch {request} root unresolved: {rejection:?}",
                            request = request.0
                        );
                    })),
                };
                // A successor is given every request delivered to its
                // permaflow's flows and still open, under the id it was
                // delivered with.
                let open_requests = match profile.flow_id_option {
                    None => Vec::new(),
                    Some(_) => {
                        use crate::message_projection::ProjectsReading;
                        use crate::store::logical_delivery::HoldsOpenRequests;
                        match self.store.open_requests(&profile.address) {
                            Ok(open) => open
                                .iter()
                                .map(|entry| entry.reading(self.store.as_ref()))
                                .collect::<Vec<_>>(),
                            Err(_) => return Outcome::Failed(Failed_Data::StoreRefused),
                        }
                    }
                };
                match self.composer.current().compose_in_root(
                    HarnessedProfile {
                        remembered_flows: crate::generated::starter::RememberedFlows(
                            remembered_flows,
                        ),
                        harness_kind,
                        launch_profile: profile,
                    },
                    default,
                    match (kept.as_deref(), &launch_root) {
                        (Some(body), _) => HandoverRoot::Kept(body),
                        (None, None) => HandoverRoot::Unread,
                        (None, Some(Ok(root))) => HandoverRoot::At(std::path::Path::new(&root.0)),
                        (None, Some(Err(_))) => HandoverRoot::Unresolved,
                    },
                    &open_requests,
                ) {
                    Ok(launch) => Outcome::Composed(launch),
                    Err(error) => {
                        eprintln!(
                            "flow-nexus: launch {request} not composed: {error}",
                            request = request.0
                        );
                        Outcome::Failed(Failed_Data::from(error))
                    }
                }
            }
            Operation::Reserve(reserve) => self.reserve(reserve, None),
            Operation::ParkLaunch(reserve) => self.park_with_order(reserve, None),
            Operation::Record(record) => self.record(record),
            Operation::Register(Register_Data {
                flow_node,
                caller_identity: caller,
            }) => {
                self.fenced_record(
                    || match self.store.register_flow_in_role(flow_node, caller) {
                        Ok(FlowRegistration::Registered(node)) => Outcome::Registered(*node),
                        Ok(FlowRegistration::ConflictingBinding) => {
                            Outcome::Failed(Failed_Data::ConflictingBinding)
                        }
                        Err(_) => Outcome::Failed(Failed_Data::StoreRefused),
                    },
                )
            }
            Operation::Confirm(flow_id) => {
                self.fenced_record(|| match self.store.confirm_started(&flow_id.0) {
                    Ok(Output::Started(started)) => Outcome::Started(started),
                    Ok(Output::StartRejected(StartRejection::AddressAwake)) => {
                        Outcome::Failed(Failed_Data::AddressAwake)
                    }
                    Ok(_) => Outcome::Failed(Failed_Data::Unstarted),
                    Err(_) => Outcome::Failed(Failed_Data::StoreRefused),
                })
            }
            Operation::Open(open) => self.open_with_evidence(open).0,
            Operation::Spawn(PaneLaunch {
                composed_launch,
                root,
                herdr_pane_binding,
                flow_id_option,
                harness_arguments,
                native_session_id_option: _,
            }) => {
                // Codex: the thread is opened lean through the app-server
                // and named with its title, then the TUI attaches to it while
                // it is idle; its first turn is started at Submit, once the
                // pane is bound.
                use crate::socket_link::{
                    DeclaresCodexSocketBinding, LinksOrdinarySocket, RemembersLaunchLeftovers,
                };
                let sockets = match self.launch_sockets_now() {
                    Ok(sockets) => sockets,
                    Err(error) => {
                        eprintln!("flow-nexus: cannot read launch socket settings: {error}");
                        return NativeLaunchRefusal {
                            native_launch_stage: NativeLaunchStage::Spawn,
                            native_launch_failure: NativeLaunchFailure::AdapterRefused,
                        }
                        .logged();
                    }
                };
                // A Codex start proves its pane's shell ready before it
                // creates anything: a thread, a link or a binding file would
                // outlive a start Herdr then refuses.
                if composed_launch.harness_kind == HarnessKind::Codex {
                    use crate::herdr::launch::ProvesPaneReady;
                    if let Err(error) = self
                        .herdr
                        .prove_codex_pane_ready(&composed_launch, &herdr_pane_binding)
                    {
                        eprintln!(
                            "flow-nexus: launch {} Codex pane not ready: {error}",
                            composed_launch.launch_profile.launch_request_id.0
                        );
                        *spawn_absence = Some(NativeAbsence::CodexThreadNotOpened);
                        return NativeLaunchRefusal {
                            native_launch_stage: NativeLaunchStage::CodexThread,
                            native_launch_failure: NativeLaunchFailure::from_adapter_error(&error),
                        }
                        .logged();
                    }
                }
                let mut leftovers = crate::socket_link::LaunchLeftovers::default();
                let mut progress = ThreadOpenProgress::NoThread;
                let opened = match composed_launch.harness_kind {
                    HarnessKind::Codex => match crate::codex::PlacesCodexThreads::launch_codex_adapter(
                        self,
                        &composed_launch.launch_profile.launch_request_id.0,
                        &composed_launch.launch_profile.model_name.0,
                    )
                        .and_then(|adapter| self.leaving_out_codex_features(adapter, &composed_launch))
                        .map(|adapter| self.giving_flow_clients(adapter))
                        .and_then(|adapter| {
                            let refused = |error: std::io::Error|
                                crate::codex::CodexAdapterUnavailable::Protocol(error.to_string());
                            let mut binding = sockets.prepare_codex_binding().map_err(refused)?;
                            let start = binding.as_ref().map(|binding| binding.start_config())
                                .transpose().map_err(refused)?.unwrap_or_default();
                            use crate::codex::ComposesCodexThreadConfiguration;
                            let configuration = adapter.thread_configuration(&composed_launch, start);
                            adapter.open_thread_with_progress(
                                &composed_launch,
                                std::path::Path::new(&root.0),
                                &configuration,
                                &mut |thread| {
                                    // Before anything runs on it: the thread is
                                    // recorded as this launch's, durably (a
                                    // remote-resumed TUI never reports it to
                                    // Herdr, so a launch recovered after this
                                    // start binds to it, and a call is sent from
                                    // this launch's Address), and its FlowId is
                                    // claimed, which names its title.
                                    use crate::herdr::launch::ClaimsNativeIdentity;
                                    use crate::store::opened_thread::RecordsOpenedThreads;
                                    use crate::title::TitlesLaunch;
                                    let refused = |detail: String| {
                                        crate::codex::CodexAdapterUnavailable::Protocol(detail)
                                    };
                                    let request = &composed_launch.launch_profile.launch_request_id.0;
                                    {
                                        let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
                                        if EffectAuthority::revoked()
                                            || !self.store.record_opened_thread(request, thread).unwrap_or(false) {
                                            return Err(refused(format!(
                                                "opened thread {thread} not recorded as the launch's"
                                            )));
                                        }
                                    }
                                    let flow_id = self
                                        .herdr
                                        .claim_flow_identity(&HarnessKind::Codex, thread)
                                        .map_err(refused)?;
                                    let alias = signal_flow::FlowId(flow_id);
                                    leftovers.linked(
                                        sockets.publish_link(&alias, &self.herdr.ordinary_socket)
                                            .map_err(|error| refused(error.to_string()))?,
                                    );
                                    if let Some(binding) = binding.take() {
                                        leftovers.bound(
                                            binding.bind(thread, &alias)
                                                .map_err(|error| refused(error.to_string()))?,
                                        );
                                    }
                                    // Every resume of the thread gives it the
                                    // configuration it started with, now with
                                    // its FlowId, directory and socket.
                                    {
                                        use crate::codex::{LocatesFlowDirectory, NamesCodexThread};
                                        use crate::socket_link::NamesShellSocket;
                                        use crate::store::codex_thread_configuration::KeepsCodexThreadConfiguration;
                                        let named = configuration.clone().named(
                                            &alias.0,
                                            &adapter.flow_directory(&alias.0),
                                            &sockets.shell_socket(&alias, &self.herdr.ordinary_socket),
                                        );
                                        let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
                                        if EffectAuthority::revoked()
                                            || !self.store.record_codex_thread_configuration(thread, &named).unwrap_or(false) {
                                            return Err(refused(format!(
                                                "the launch configuration of thread {thread} not recorded"
                                            )));
                                        }
                                    }
                                    self.herdr
                                        .launch_title(&composed_launch.launch_profile, alias)
                                        .map_err(|refusal| refused(refusal.to_string()))
                                },
                                &mut progress,
                            )
                        }) {
                        // Only this launch can borrow or close the
                        // subscription that opened its thread.
                        Ok((thread, connection)) => {
                            self.hold_launch_responder(
                                &composed_launch.launch_profile.launch_request_id.0,
                                connection,
                            );
                            Some(thread)
                        }
                        Err(error) => {
                            eprintln!(
                                "flow-nexus: launch {} Codex thread startup refused: {error}",
                                composed_launch.launch_profile.launch_request_id.0
                            );
                            leftovers.remove(&self.herdr.ordinary_socket);
                            *spawn_absence = (progress == ThreadOpenProgress::NoThread)
                                .then_some(NativeAbsence::CodexThreadNotOpened);
                            return NativeLaunchRefusal {
                                native_launch_stage: NativeLaunchStage::CodexThread,
                                native_launch_failure: match error {
                                    crate::codex::CodexAdapterUnavailable::SendToolUnsupported(
                                        _,
                                    ) => NativeLaunchFailure::SendToolUnsupported,
                                    _ => NativeLaunchFailure::AdapterRefused,
                                },
                            }
                            .logged();
                        }
                    },
                    HarnessKind::Claude => None,
                };
                // Herdr's start returns once the TUI is at rest; the thread
                // it attaches to has no turn yet.
                let started = match &opened {
                    Some(thread) => self.herdr.attach_configured_codex_harness(
                        &composed_launch,
                        &herdr_pane_binding,
                        thread,
                        &harness_arguments.0,
                    ),
                    None => self.herdr.start_configured_native_harness(
                        &composed_launch,
                        &herdr_pane_binding,
                        flow_id_option.as_ref().map(|value| value.0.as_str()),
                        &sockets,
                        &harness_arguments.0,
                    ),
                };
                *spawn_absence = (composed_launch.harness_kind == HarnessKind::Claude
                    && matches!(
                        &started,
                        Err(SpawnFailure::RefusedBeforeSubmit(_) | SpawnFailure::NotSubmitted(_))
                    ))
                .then_some(NativeAbsence::ClaudeShellNotSubmitted);
                // A start that was refused, or not submitted at all, leaves
                // no link and no binding file behind; one whose reply is
                // unknown may be running on them, so they stay.
                if matches!(
                    &started,
                    Err(SpawnFailure::Refused(_)
                        | SpawnFailure::RefusedBeforeSubmit(_)
                        | SpawnFailure::NotSubmitted(_))
                ) {
                    if composed_launch.harness_kind == HarnessKind::Claude
                        && let Some(flow_id) = &flow_id_option
                    {
                        leftovers.expects_link(&sockets, flow_id);
                    }
                    leftovers.remove(&self.herdr.ordinary_socket);
                }
                match started {
                    Ok(()) => Outcome::Spawned(opened.map(signal_flow::NativeSessionId)),
                    // A refused start keeps its cause, and the thread a
                    // Codex start opened is accounted for and archived.
                    Err(
                        SpawnFailure::Refused(spawn_refusal_cause)
                        | SpawnFailure::RefusedBeforeSubmit(spawn_refusal_cause),
                    ) => {
                        eprintln!(
                            "{}",
                            NativeLaunchRefusal {
                                native_launch_stage: NativeLaunchStage::Spawn,
                                native_launch_failure: NativeLaunchFailure::AdapterRefused,
                            }
                            .log_line()
                        );
                        // The attempt's owner accounts for exactly this
                        // thread after its cleanup row is durable.
                        let opened_thread_option = opened.map(|thread| signal_flow::OpenedThread {
                            native_session_id: signal_flow::NativeSessionId(thread),
                            first_turn: signal_flow::FirstTurn::Unread,
                            thread_archive: signal_flow::ThreadArchive::ArchiveRefused,
                        });
                        Outcome::Failed(Failed_Data::SpawnRefused(
                            signal_flow::HarnessSpawnRefusal {
                                spawn_refusal_cause,
                                opened_thread_option,
                            },
                        ))
                    }
                    Err(SpawnFailure::Unattempted(error) | SpawnFailure::NotSubmitted(error)) => {
                        NativeLaunchRefusal::refused(NativeLaunchStage::Spawn, error)
                    }
                }
            }
            Operation::Bind(PaneLaunch {
                composed_launch,
                herdr_pane_binding,
                flow_id_option,
                native_session_id_option,
                ..
            }) => {
                let observed = match native_session_id_option {
                    Some(thread) => self.herdr.observe_attached_codex_binding(
                        &composed_launch,
                        &herdr_pane_binding,
                        &thread.0,
                    ),
                    None => self.herdr.observe_native_binding(
                        &composed_launch,
                        &herdr_pane_binding,
                        flow_id_option.as_ref().map(|value| value.0.as_str()),
                    ),
                };
                match observed {
                    Ok(binding) => Outcome::Bound(binding),
                    Err(error) => NativeLaunchRefusal::refused(NativeLaunchStage::Bind, error),
                }
            }
            Operation::Title(Title_Data {
                composed_launch,
                native_launch_binding,
            }) => match self
                .herdr
                .title_native_flow(&composed_launch, &native_launch_binding)
            {
                Ok(_) => Outcome::Titled,
                Err(refusal) => NativeLaunchRefusal::refused_title(&refusal),
            },
            Operation::Submit(Submit_Data {
                composed_launch,
                prompt_delivery_intent,
            }) => {
                let submission = match composed_launch.harness_kind {
                    // The part's turn may call the send tool at once: the
                    // launch answers it meanwhile with short dispatch turns.
                    HarnessKind::Codex => self
                        .serving_launch_calls(
                            &composed_launch.launch_profile.launch_request_id.0,
                            || {
                                crate::codex::PlacesCodexThreads::launch_codex_adapter(
                                    self,
                                    &composed_launch.launch_profile.launch_request_id.0,
                                    &composed_launch.launch_profile.model_name.0,
                                )
                                .and_then(|adapter| {
                                    self.leaving_out_codex_features(adapter, &composed_launch)
                                })
                                .map_err(|_| Failed_Data::CodexRefused)
                                .and_then(|adapter| {
                                    use crate::codex::ReadsCodexThreadConfiguration;
                                    adapter
                                        .submit_bound_codex_part(
                                            &composed_launch,
                                            &prompt_delivery_intent,
                                            &self.store.configuration_of(
                                                &prompt_delivery_intent.native_session_id.0,
                                            ),
                                        )
                                        .map_err(|_| Failed_Data::CodexRefused)
                                })
                            },
                        )
                        .map(|submitted| {
                            // The part's own turn, as `turn/start` answered
                            // it: the thread works until that turn's end,
                            // whatever status or idle the app-server sent
                            // before the turn began.
                            if let Some(turn) = submitted.opened_turn {
                                use crate::codex_turns::TracksCodexTurns;
                                let _turn =
                                    self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
                                if !EffectAuthority::revoked() {
                                    self.codex_turns.apply(
                                        &prompt_delivery_intent.native_session_id.0,
                                        crate::generated::turn_ledger::LedgerEvent::TurnOpened(
                                            turn,
                                        ),
                                    );
                                }
                            }
                            submitted.prompt_delivery_result
                        }),
                    HarnessKind::Claude => self
                        .herdr
                        .submit_startup_part(&composed_launch, &prompt_delivery_intent)
                        .map_err(|_| Failed_Data::HerdrRefused),
                };
                match submission {
                    Ok(result) => Outcome::Submitted(result),
                    Err(failure) => Outcome::Failed(failure),
                }
            }
            Operation::Release(flow_id) => self.release(&flow_id.0),
            Operation::Close(node) => match self.herdr.close(&node) {
                true => Outcome::Closed,
                false => Outcome::Failed(Failed_Data::HerdrRefused),
            },
            // A restart's resume: the session the flow holds, in the new
            // pane, with its FlowId; no prompt follows.
            Operation::Resume(PaneLaunch {
                composed_launch,
                herdr_pane_binding,
                flow_id_option,
                native_session_id_option,
                harness_arguments,
                ..
            }) => {
                use crate::herdr::launch::ResumesHarness;
                let (Some(flow_id), Some(session)) = (flow_id_option, native_session_id_option)
                else {
                    return NativeLaunchRefusal::refused(
                        NativeLaunchStage::Spawn,
                        "a resume needs its FlowId and native session".into(),
                    );
                };
                // The resume composes what a start does: the flow's link, its
                // MCP servers and its clients' directory, as now configured.
                let sockets = match self.launch_sockets_now() {
                    Ok(sockets) => sockets,
                    Err(error) => {
                        eprintln!("flow-nexus: cannot read launch socket settings: {error}");
                        return NativeLaunchRefusal {
                            native_launch_stage: NativeLaunchStage::Spawn,
                            native_launch_failure: NativeLaunchFailure::AdapterRefused,
                        }
                        .logged();
                    }
                };
                match self.herdr.resume_configured_harness(
                    &composed_launch,
                    &herdr_pane_binding,
                    &flow_id.0,
                    &session.0,
                    &sockets,
                    &harness_arguments.0,
                ) {
                    Ok(()) => Outcome::Spawned(None),
                    Err(
                        SpawnFailure::Refused(spawn_refusal_cause)
                        | SpawnFailure::RefusedBeforeSubmit(spawn_refusal_cause),
                    ) => Outcome::Failed(Failed_Data::SpawnRefused(
                        signal_flow::HarnessSpawnRefusal {
                            spawn_refusal_cause,
                            opened_thread_option: None,
                        },
                    )),
                    Err(SpawnFailure::Unattempted(error) | SpawnFailure::NotSubmitted(error)) => {
                        NativeLaunchRefusal::refused(NativeLaunchStage::Spawn, error)
                    }
                }
            }
            Operation::Discard(pane) => {
                use crate::harness_reset::DiscardsCreatedPane;
                match self.herdr.discard_created(&pane) {
                    true => Outcome::Closed,
                    false => Outcome::Failed(Failed_Data::HerdrRefused),
                }
            }
            Operation::ContextWarning(observation) => {
                use crate::store::context_warnings::{
                    AdmitsContextWarnings, ContextWarningAdmission,
                };
                match self.store.admit_context_warning(ContextWarningAdmission {
                    flow_id: observation.flow_id,
                    tokens: signal_flow::Tokens(observation.tokens.0),
                }) {
                    Ok(Some(signal_flow::PrivateSendResponse::SendAccepted(accepted))) => {
                        Outcome::ContextWarningAdmitted(accepted.delivery_id)
                    }
                    Ok(None)
                    | Ok(Some(signal_flow::PrivateSendResponse::Refused(
                        signal_flow::Refusal::Unresolved,
                    ))) => Outcome::ContextWarningUnchanged,
                    _ => Outcome::Failed(Failed_Data::StoreRefused),
                }
            }
            Operation::Wake(address) => self.wake(address),
            Operation::Drain(address) => self.drain(address),
        }
    }
}

/// The arms of `perform` that are longer than one adapter call.
pub(crate) trait PerformsInParts {
    /// Opens the launch attempt; a new Claude attempt also claims its
    /// FlowId for the session Flow chose and holds the flow in Memory, so
    /// the id exists before any harness runs. An attempt that already
    /// existed reserves nothing again: it is not spawned again.
    fn reserve(
        &self,
        reserve: LaunchReservation,
        order: Option<&crate::store::ordered_replacement::OrderedReplacement>,
    ) -> Outcome;
    fn park_with_order(
        &self,
        reserve: LaunchReservation,
        order: Option<&crate::store::ordered_replacement::OrderedReplacement>,
    ) -> Outcome;
    fn begin_claim_with_order(
        &self,
        request: &signal_flow::LaunchRequestId,
        session: &signal_flow::NativeSessionId,
        root: &str,
        order: Option<&crate::store::ordered_replacement::OrderedReplacement>,
    ) -> Result<(), crate::store::StoreError>;
    fn record_intent_with_order(
        &self,
        intent: signal_flow::NativeLaunchIntent,
        order: Option<&crate::store::ordered_replacement::OrderedReplacement>,
    ) -> Outcome;
    fn record(&self, record: Record_Data) -> Outcome;
    /// Gives back what Reserve took for a launch that was then refused: the
    /// flow held in Memory, then the FlowId claim. Both are needed for
    /// Released; a failure of either is reported to the Nexus log.
    fn release(&self, flow_id: &str) -> Outcome;
}

impl PerformsInParts for RunningNexus {
    fn reserve(
        &self,
        reserve: LaunchReservation,
        order: Option<&crate::store::ordered_replacement::OrderedReplacement>,
    ) -> Outcome {
        use crate::herdr::launch::FlowIdentityClaimFailure;
        use crate::herdr::reservation::CapturesFlowIdentity;
        use crate::store::launch_reservation_owner::{
            KeepsLaunchReservationOwners, TracksLaunchClaims,
        };
        let LaunchReservation {
            composed_launch,
            origin,
        } = reserve;
        let reservation = {
            // Creating a live Reserved row must see the same parked/order
            // disposition as its provenance gate.
            let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
            if EffectAuthority::revoked() {
                return Outcome::Failed(Failed_Data::StoreRefused);
            }
            let _seat = self
                .store
                .transitions_gate
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            if let Some(refused) =
                self.ordered_reservation_refusal(order, &composed_launch.launch_profile, &origin)
            {
                return refused;
            }
            match self.store.reserve_launch_attempt(&composed_launch, origin) {
                Ok(reservation) => reservation,
                Err(_) => return Outcome::Failed(Failed_Data::StoreRefused),
            }
        };
        use crate::store::unbegun_launch::TracksUnbegunLaunches;
        let claim = match &reservation {
            LaunchAttemptReservation::Reserved(_) => true,
            LaunchAttemptReservation::Existing(attempt) => {
                use crate::store::overriding::DecidesParkedLaunches;
                attempt.launch_attempt_phase == signal_flow::LaunchAttemptPhase::Reserved
                    && matches!(
                        self.store.start_origin_proven(&attempt.launch_request_id),
                        Ok(true)
                    )
                    && matches!(
                        self.store.start_permitted(&attempt.launch_request_id),
                        Ok(true)
                    )
            }
            LaunchAttemptReservation::Conflict => false,
        };
        let prepared = if claim {
            match self.herdr.prepare_flow_identity(&composed_launch) {
                Ok(prepared) => prepared,
                Err(error) => {
                    eprintln!(
                        "flow-nexus: launch {} FlowId not claimed: {error}",
                        composed_launch.launch_profile.launch_request_id.0
                    );
                    return Outcome::Failed(Failed_Data::ClaimRefused);
                }
            }
        } else {
            None
        };
        let request = &composed_launch.launch_profile.launch_request_id;
        let flow_id_option = if let Some(prepared) = prepared {
            // The external helper may commit without its reply surviving.
            // A begun plan is never a permit to invoke the helper again.
            if self
                .begin_claim_with_order(
                    request,
                    &signal_flow::NativeSessionId(prepared.native_session_id.clone()),
                    &prepared.flows_root,
                    order,
                )
                .is_err()
            {
                return Outcome::Failed(Failed_Data::StoreRefused);
            }
            let claim = match self.herdr.claim_prepared_flow_identity(&prepared) {
                Ok(claim) => claim,
                Err(FlowIdentityClaimFailure::Unstarted(error)) => {
                    eprintln!("flow-nexus: claim {} not started: {error}", request.0);
                    if !matches!(
                        EffectAuthority::while_current(|| self
                            .store
                            .mark_launch_claim_unstarted(request)),
                        Some(Ok(()))
                    ) {
                        return Outcome::Failed(Failed_Data::StoreRefused);
                    }
                    return Outcome::Failed(Failed_Data::ClaimRefused);
                }
                Err(FlowIdentityClaimFailure::Ambiguous(error)) => {
                    eprintln!("flow-nexus: begun claim {} unresolved: {error}", request.0);
                    return Outcome::Failed(Failed_Data::ClaimRefused);
                }
            };
            #[cfg(test)]
            crate::test_faults::InjectsCrashes::crash_if_armed(
                &self.store.faults,
                crate::test_faults::CrashPoint::AfterExternalClaimBeforeHold,
            );
            if let Err(error) = EffectAuthority::while_current(|| {
                self.store.hold_launch_reservation(
                    request,
                    &claim.flow_id,
                    &claim.native_session_id,
                    &claim.flows_root,
                )
            })
            .unwrap_or(Err(crate::store::StoreError::StateInvariant))
            {
                eprintln!(
                    "flow-nexus: reservation for {} not recorded: {error}",
                    claim.flow_id
                );
                // Recovery still owns the exact begun plan. Do not delete
                // a claimed alias on the strength of a refused Memory write.
                return Outcome::Failed(Failed_Data::StoreRefused);
            }
            Some(signal_flow::FlowId(claim.flow_id))
        } else {
            None
        };
        Outcome::Reserved(Reserved_Data {
            launch_attempt_reservation: reservation,
            flow_id_option,
        })
    }

    fn park_with_order(
        &self,
        reserve: LaunchReservation,
        order: Option<&crate::store::ordered_replacement::OrderedReplacement>,
    ) -> Outcome {
        use crate::generated::overriding::ParksHeldLaunches;
        let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
        if EffectAuthority::revoked() {
            return Outcome::Failed(Failed_Data::StoreRefused);
        }
        let _seat = self
            .store
            .transitions_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if let Some(refused) = self.ordered_reservation_refusal(
            order,
            &reserve.composed_launch.launch_profile,
            &reserve.origin,
        ) {
            return refused;
        }
        match self.store.park_held_launch(reserve) {
            Ok(launch_attempt_reservation) => Outcome::Reserved(Reserved_Data {
                launch_attempt_reservation,
                flow_id_option: None,
            }),
            Err(_) => Outcome::Failed(Failed_Data::StoreRefused),
        }
    }

    fn begin_claim_with_order(
        &self,
        request: &signal_flow::LaunchRequestId,
        session: &signal_flow::NativeSessionId,
        root: &str,
        order: Option<&crate::store::ordered_replacement::OrderedReplacement>,
    ) -> Result<(), crate::store::StoreError> {
        use crate::store::ReadsLaunchAttempt;
        use crate::store::StoreError;
        use crate::store::launch_reservation_owner::TracksLaunchClaims;
        let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
        if EffectAuthority::revoked() {
            return Err(StoreError::StateInvariant);
        }
        let _seat = self
            .store
            .transitions_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let attempt = self
            .store
            .launch_attempt(&request.0)?
            .ok_or(StoreError::StateInvariant)?;
        if !self.ordered_effect_authorized(order, &attempt.launch_profile, &attempt.origin, true)? {
            return Err(StoreError::StateInvariant);
        }
        self.store.begin_launch_claim(request, session, root)?;
        Ok(())
    }

    fn record_intent_with_order(
        &self,
        intent: signal_flow::NativeLaunchIntent,
        order: Option<&crate::store::ordered_replacement::OrderedReplacement>,
    ) -> Outcome {
        use crate::store::ReadsLaunchAttempt;
        let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
        if EffectAuthority::revoked() {
            return Outcome::Failed(Failed_Data::StoreRefused);
        }
        let _seat = self
            .store
            .transitions_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let Ok(Some(attempt)) = self.store.launch_attempt(&intent.launch_request_id.0) else {
            return Outcome::Failed(Failed_Data::StoreRefused);
        };
        // Claude's already-begun identity claim is not authority to open
        // a new pane. The store separately checks its exact Held claim.
        if !matches!(
            self.ordered_effect_authorized(order, &attempt.launch_profile, &attempt.origin, false),
            Ok(true)
        ) {
            return Outcome::Failed(Failed_Data::StoreRefused);
        }
        #[cfg(test)]
        if crate::test_faults::InjectsCrashes::refused_now(
            &self.store.faults,
            crate::test_faults::RefusedWrite::NativeLaunchIntent,
        ) {
            return Outcome::Failed(Failed_Data::StoreRefused);
        }
        self.store.record_native_launch_intent(intent).recorded()
    }

    fn release(&self, flow_id: &str) -> Outcome {
        use crate::herdr::reservation::ReleasesFlowIdentity;
        use crate::store::events::RecordsHarnessEvents;
        use crate::store::launch_reservation_owner::KeepsLaunchReservationOwners;
        // The legacy alias-only operation cannot present proof of which
        // launch still owns a reservation. Tracked claims have an exact
        // release route and must never fall through here.
        if !matches!(self.store.launch_reservation_owner(flow_id), Ok(None)) {
            return Outcome::Failed(Failed_Data::ClaimRefused);
        }
        if let Err(error) = self.store.release_reserved_flow(flow_id) {
            eprintln!("flow-nexus: reserved flow {flow_id} not released: {error:?}");
            return Outcome::Failed(Failed_Data::StoreRefused);
        }
        match self.herdr.release_flow_identity(flow_id) {
            Ok(()) => Outcome::Released,
            Err(error) => {
                eprintln!("flow-nexus: FlowId {flow_id} claim not released: {error}");
                Outcome::Failed(Failed_Data::ClaimRefused)
            }
        }
    }

    fn record(&self, record: Record_Data) -> Outcome {
        match record {
            Record_Data::Intent(intent) => self.record_intent_with_order(intent, None),
            Record_Data::Binding(binding) => {
                self.fenced_record(|| self.store.record_native_launch_binding(binding).recorded())
            }
            Record_Data::Acknowledgement(acknowledgement) => {
                // Taking the Address reworks its durable queue. Admissions
                // must not commit between the snapshot and the Ack commit.
                // This turn ends before Title or Submit touches the harness.
                let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
                self.fenced_record(|| {
                    self.store
                        .record_registration_acknowledgement(acknowledgement)
                        .recorded()
                })
            }
            Record_Data::Delivery(intent) => {
                self.fenced_record(|| self.store.record_prompt_delivery_intent(intent).recorded())
            }
            Record_Data::Delivered(result) => {
                self.fenced_record(|| self.store.record_prompt_delivery_result(result).recorded())
            }
            Record_Data::Active(flow_id) => self.store.record_active(&flow_id.0).recorded(),
            Record_Data::Stopped(flow_id) => self.store.record_stopped(&flow_id.0).recorded(),
            Record_Data::Retired(flow_id) => self.store.record_retired(&flow_id.0).recorded(),
            // No pane outlives its flow: a flow that exited with its pane
            // still there, its harness gone or its own session ended, has
            // that pane closed in the event that records the exit. A pane
            // now running another session is never closed. The close takes
            // no pane lease: an exit is recorded where a write may already
            // hold it, and nothing more is typed into an exited flow.
            // A flow a restart holds has not ended: the pane it left is the
            // restart's to close, and its seat's own exit is fenced.
            Record_Data::Exited(flow_id)
                if !matches!(
                    crate::store::harness_reset::RecordsHarnessResets::harness_reset_record(
                        &*self.store,
                        &flow_id.0
                    ),
                    Ok(None)
                ) =>
            {
                eprintln!(
                    "flow-nexus: flow {flow_id} has a harness reset in progress; no exit is recorded for it",
                    flow_id = flow_id.0
                );
                Outcome::Failed(Failed_Data::HarnessResetting)
            }
            Record_Data::Exited(flow_id) => {
                use crate::store::down::RecordsDown;
                // Read the custodian before recording exit moves Awake to
                // Asleep. Its exact TakingDown fence owns native teardown;
                // this observer still records Exited but doesn't race Close
                // or probe Herdr while holding dispatch for that same seat.
                let node = self
                    .store
                    .flow_node(&flow_id.0)
                    .ok()
                    .flatten()
                    .filter(|node| matches!(self.store.taking_down_owns_exit(node), Ok(false)));
                let recorded = self.store.record_exited(&flow_id.0).recorded();
                if recorded == Outcome::Recorded
                    && let Some(node) = node
                    && matches!(
                        self.herdr.pane_presence(&node),
                        crate::herdr::PanePresence::Present | crate::herdr::PanePresence::Bare
                    )
                    && !self.herdr.close(&node)
                {
                    eprintln!(
                        "flow-nexus: flow {flow_id} exited; its pane was not closed",
                        flow_id = flow_id.0
                    );
                }
                recorded
            }
            Record_Data::Replacing(replacement) => {
                self.fenced_record(|| self.store.record_replacement(replacement).recorded())
            }
            Record_Data::Withdrawn(launch_request_id) => self
                .store
                .withdraw_replacement(&launch_request_id.0)
                .recorded(),
            Record_Data::Settled(Record_Data_Settled_Data {
                launch_request_id,
                launch_outcome,
            }) => self
                .store
                .record_launch_outcome(&launch_request_id.0, launch_outcome)
                .recorded(),
            Record_Data::Asleep(Record_Data_Asleep_Data { address, flow_id }) => {
                use crate::store::metaflow::SleepsMetaflows;
                self.store.sleep_metaflow(&address, &flow_id.0).recorded()
            }
            Record_Data::Awoken(Record_Data_Awoken_Data {
                address,
                flow_id,
                delivered_count: delivered,
            }) => {
                use crate::store::metaflow::SleepsMetaflows;
                match usize::try_from(delivered.0) {
                    Ok(delivered) => self
                        .store
                        .awaken_metaflow(&address, &flow_id.0, delivered)
                        .recorded(),
                    Err(_) => Outcome::Failed(Failed_Data::StoreRefused),
                }
            }
            Record_Data::HarnessReset(record) => {
                use crate::store::harness_reset::RecordsHarnessResets;
                self.fenced_record(|| self.store.record_harness_reset(record).recorded())
            }
            Record_Data::Rebound(birth) => {
                use crate::claude::ReadsClaudeSessions;
                use crate::harness_reset::{ExitProof, ProcFs, ProvesExit};
                use crate::seat_observation::ReadsNativeStanding;
                use crate::store::harness_reset::RecordsHarnessResets;
                let Ok(Some(record)) = self.store.harness_reset_record(&birth.flow_id.0) else {
                    return Outcome::Failed(Failed_Data::StoreRefused);
                };
                let Ok(Some(node)) = self.store.flow_node(&birth.flow_id.0) else {
                    return Outcome::Failed(Failed_Data::UnknownFlow);
                };
                if node.session_id.0 != record.native_session_id.0
                    || birth.process.exit_proof(&ProcFs) != ExitProof::Running
                {
                    return Outcome::Failed(Failed_Data::StoreRefused);
                }
                let named = || {
                    node.harness_kind != HarnessKind::Claude
                        || u32::try_from(birth.process.pid.0)
                            .ok()
                            .and_then(|pid| self.herdr.claude_sessions.session_of(pid))
                            .as_deref()
                            == Some(node.session_id.0.as_str())
                };
                let observed = named().then(|| self.read_native_standing(&node)).flatten();
                if birth.process.exit_proof(&ProcFs) != ExitProof::Running {
                    return Outcome::Failed(Failed_Data::StoreRefused);
                }
                let observed = observed.filter(|_| named());
                self.fenced_record(|| {
                    self.store
                        .rebind_after_harness_reset(&record, birth, observed)
                        .recorded()
                })
            }
            Record_Data::Context(Record_Data_Context_Data { flow_id, tokens }) => {
                use crate::store::context::RecordsContextSize;
                self.store
                    .record_context_size(&flow_id.0, tokens.0)
                    .recorded()
            }
            Record_Data::Harness(Record_Data_Harness_Data { flow_id, event }) => {
                use crate::store::events::{EventRecording, RecordsHarnessEvents};
                match self.store.record_event(&flow_id.0, event) {
                    Ok(EventRecording::Recorded) => Outcome::Recorded,
                    Ok(EventRecording::UnknownFlow) => Outcome::Failed(Failed_Data::UnknownFlow),
                    Err(_) => Outcome::Failed(Failed_Data::StoreRefused),
                }
            }
            // The obligation records: each one commit (`store::pending_reap`,
            // `store::pending_handover`), the generation it closes judged
            // where the record needs one.
            Record_Data::ReapOwed(owed) => {
                use crate::store::pending_reap::RecordsPendingReaps;
                self.store
                    .reap_owed(owed.pending_reap, owed.replaced_record)
                    .recorded()
            }
            Record_Data::ReapRefused(refused) => {
                use crate::store::pending_reap::RecordsPendingReaps;
                self.store
                    .reap_refused(&refused.flow_id.0, refused.reap_standing)
                    .recorded()
            }
            Record_Data::Reaped(flow_id) => {
                use crate::reaping::ReapsPredecessors;
                match self.settle_reap(&flow_id.0) {
                    Some(Output::Replaced(_)) => Outcome::Recorded,
                    _ => Outcome::Failed(Failed_Data::StoreRefused),
                }
            }
            Record_Data::HandoverOwed(owed) => {
                use crate::store::pending_handover::RecordsPendingHandovers;
                self.store
                    .handover_owed(owed.pending_handover, owed.launched_record)
                    .recorded()
            }
            Record_Data::HandoverRefused(refused) => {
                use crate::store::pending_handover::RecordsPendingHandovers;
                self.store
                    .handover_refused(&refused.address, refused.handover_close_refusal)
                    .recorded()
            }
            Record_Data::HandedOver(address) => {
                use crate::reaping::HandsOverGenerations;
                match self.retry_handover(&address) {
                    Some(Output::Started(_)) => Outcome::Recorded,
                    _ => Outcome::Failed(Failed_Data::StoreRefused),
                }
            }
            Record_Data::StartedHandedOver(launched) => {
                use crate::reaping::HandsOverGenerations;
                use crate::store::ReadsLaunchAttempt;
                let Some((launch_request_id, address)) = self
                    .store
                    .launch_requests_bound_to(&launched.flow_id.0)
                    .ok()
                    .and_then(|mut ids| ids.pop())
                    .and_then(|id| {
                        self.store
                            .launch_attempt(&id)
                            .ok()
                            .flatten()
                            .map(|attempt| (id, attempt.launch_profile.address))
                    })
                else {
                    return Outcome::Failed(Failed_Data::StoreRefused);
                };
                use crate::generated::starter::NamesLaunchedRoute;
                let started = self.store.launched(&launched);
                match self.settle_fresh(&launch_request_id, &address, &started) {
                    Output::Started(_) => Outcome::Recorded,
                    _ => Outcome::Failed(Failed_Data::StoreRefused),
                }
            }
            // The override panel's writes: a transition appended to its
            // flow's record; the switch set, a switch already where it is
            // asked to be recorded as set; a flow with no harness forgotten
            // with its transition, one Flow holds no row for UnknownFlow.
            Record_Data::Transitioned(transitioned) => {
                use crate::generated::overriding::RemembersOverrides;
                self.store.record_transition(transitioned).recorded()
            }
            // A cause that leads to no state writes nothing, and is answered
            // as recorded: nothing it owes is left unwritten.
            Record_Data::Caused(caused) => {
                use crate::generated::transitions::RecordsTransitions;
                match self.store.record_caused(caused) {
                    Ok(_) => Outcome::Recorded,
                    Err(_) => Outcome::Failed(Failed_Data::StoreRefused),
                }
            }
            Record_Data::Switched(holding) => {
                use crate::generated::overriding::RemembersOverrides;
                match self.store.switch(holding) {
                    Ok(_) => Outcome::Recorded,
                    Err(_) => Outcome::Failed(Failed_Data::StoreRefused),
                }
            }
            Record_Data::PermaflowHeld(address) => {
                use crate::generated::overriding::RemembersOverrides;
                match self.store.hold_permaflow(address) {
                    Ok(_) => Outcome::Recorded,
                    Err(_) => Outcome::Failed(Failed_Data::StoreRefused),
                }
            }
            Record_Data::PermaflowReleased(address) => {
                use crate::generated::overriding::RemembersOverrides;
                match self.store.release_permaflow(address) {
                    Ok(_) => Outcome::Recorded,
                    Err(_) => Outcome::Failed(Failed_Data::StoreRefused),
                }
            }
            Record_Data::Forgotten(transitioned) => {
                use crate::generated::overriding::RemembersOverrides;
                match self.store.forget_flow(transitioned) {
                    Ok(true) => Outcome::Recorded,
                    Ok(false) => Outcome::Failed(Failed_Data::UnknownFlow),
                    Err(crate::store::StoreError::HandoverOwned) => {
                        Outcome::Failed(Failed_Data::HandoverOwned)
                    }
                    Err(_) => Outcome::Failed(Failed_Data::StoreRefused),
                }
            }
        }
    }
}

trait ChecksOrderedReservation {
    /// Called under dispatch at each first-effect admission. Explicit
    /// authority cannot disappear into an ordinary launch; even an
    /// untagged replay must honor persisted ordered provenance.
    fn ordered_effect_authorized(
        &self,
        supplied: Option<&crate::store::ordered_replacement::OrderedReplacement>,
        profile: &signal_flow::LaunchProfile,
        origin: &signal_flow::Origin,
        needs_untouched: bool,
    ) -> Result<bool, crate::store::StoreError>;
    fn ordered_reservation_refusal(
        &self,
        order: Option<&crate::store::ordered_replacement::OrderedReplacement>,
        profile: &signal_flow::LaunchProfile,
        origin: &signal_flow::Origin,
    ) -> Option<Outcome>;
}

impl ChecksOrderedReservation for RunningNexus {
    fn ordered_effect_authorized(
        &self,
        supplied: Option<&crate::store::ordered_replacement::OrderedReplacement>,
        profile: &signal_flow::LaunchProfile,
        origin: &signal_flow::Origin,
        needs_untouched: bool,
    ) -> Result<bool, crate::store::StoreError> {
        use crate::launching::KnowsRunningPredecessors;
        use crate::store::harness_reset::RecordsHarnessResets;
        use crate::store::ordered_replacement::OrdersReplacements;
        use crate::store::unbegun_launch::{TracksUnbegunLaunches, UnbegunOrigin};
        use crate::waking::HoldsWakingMetaflows;

        let request = &profile.launch_request_id;
        let current = self.store.ordered_launch_request(&request.0)?;
        if supplied.is_some() && supplied != current.as_ref() {
            return Ok(false);
        }
        let Some(order) = current else {
            use crate::store::overriding::DecidesParkedLaunches;
            let proof = self.store.unbegun_launch(request)?;
            // Older Begin consumed Ordered provenance while leaving the
            // permit. A permitted replacement with no remaining proof
            // or current order cannot establish ordinary origin.
            if proof
                .as_ref()
                .is_some_and(|row| row.source == UnbegunOrigin::Ordered)
                || (proof.is_none()
                    && profile.flow_id_option.is_some()
                    && self.store.start_permitted(request)?)
            {
                return Ok(false);
            }
            return Ok(!self.store.legacy_parked_unresolved(request)?);
        };
        if !self.store.ordered_launch_matches(&order, profile, origin)?
            || (needs_untouched
                && !self
                    .store
                    .ordered_reserve_authorized(&order, profile, origin)?)
        {
            return Ok(false);
        }
        // Send can accept into a live HarnessReset's queue during its native
        // gap. That exception is not authority to begin a replacement.
        // Check restart custody first so the shared predicate is a
        // durable-only read here (no legacy restart native probe).
        if self.harness_reset.is_waking(&order.address)
            || self.store.harness_reset_at(&order.address)?.is_some()
            || self
                .store
                .harness_reset_record(&order.predecessor.0)?
                .is_some()
        {
            return Ok(false);
        }
        self.running_predecessor(&order.address, &order.predecessor.0)
    }

    fn ordered_reservation_refusal(
        &self,
        order: Option<&crate::store::ordered_replacement::OrderedReplacement>,
        profile: &signal_flow::LaunchProfile,
        origin: &signal_flow::Origin,
    ) -> Option<Outcome> {
        match self.ordered_effect_authorized(order, profile, origin, true) {
            Ok(true) => None,
            Ok(false) => Some(Outcome::Reserved(Reserved_Data {
                launch_attempt_reservation: LaunchAttemptReservation::Conflict,
                flow_id_option: None,
            })),
            Err(_) => Some(Outcome::Failed(Failed_Data::StoreRefused)),
        }
    }
}

/// Releases the exact reservation of this launch, not whichever launch or
/// registered seat might later own a recycled alias.
pub(crate) trait ReleasesLaunchReservations {
    fn release_launch_reservation(
        &self,
        request: &signal_flow::LaunchRequestId,
    ) -> Result<(), String>;
}

impl ReleasesLaunchReservations for RunningNexus {
    fn release_launch_reservation(
        &self,
        request: &signal_flow::LaunchRequestId,
    ) -> Result<(), String> {
        use crate::herdr::reservation::{
            CapturesFlowIdentity, ExactClaimReturn, PreparedFlowIdentity, ReleasesExactFlowIdentity,
        };
        use crate::store::launch_reservation_owner::{
            ClaimAttemptPhase, KeepsLaunchReservationOwners, TracksLaunchClaims,
        };
        let claim = match self
            .store
            .launch_claim(request)
            .map_err(|error| error.to_string())?
        {
            Some(claim) => claim,
            None => match self
                .store
                .reservation_for_launch(request)
                .map_err(|error| error.to_string())?
            {
                Some(owner) => self
                    .store
                    .adopt_launch_claim(&owner)
                    .map_err(|error| error.to_string())?,
                None => return Ok(()),
            },
        };
        let alias = match &claim.phase {
            ClaimAttemptPhase::Begun => self
                .herdr
                .observe_prepared_flow_identity(&PreparedFlowIdentity {
                    native_session_id: claim.native_session_id.0.clone(),
                    flows_root: claim.flows_root.clone(),
                })?
                .ok_or_else(|| "begun external claim has no exact observable marker".to_owned())?,
            ClaimAttemptPhase::Held(id) | ClaimAttemptPhase::Returning(id) => id.0.clone(),
            ClaimAttemptPhase::Returned(_) | ClaimAttemptPhase::NotClaimed => return Ok(()),
        };
        #[cfg(test)]
        if crate::test_faults::InjectsCrashes::refused_now(
            &self.store.faults,
            crate::test_faults::RefusedWrite::LaunchReservationRelease,
        ) {
            return Err("injected launch reservation release refusal".into());
        }
        self.herdr.return_exact_flow_identity(
            std::path::Path::new(&claim.flows_root),
            &alias,
            &claim.native_session_id.0,
            || {
                self.store
                    .stage_launch_claim_return(&claim, &alias)
                    .map_err(|error| error.to_string())
            },
            |after| {
                if after == ExactClaimReturn::Removed {
                    #[cfg(test)]
                    crate::test_faults::InjectsCrashes::crash_if_armed(
                        &self.store.faults,
                        crate::test_faults::CrashPoint::AfterReservationMarkerRemoval,
                    );
                } else {
                    match &claim.phase {
                        ClaimAttemptPhase::Returning(id) if id.0 == alias => {}
                        ClaimAttemptPhase::Held(id) if id.0 == alias => {
                            // The prior store format staged the lane return
                            // on the owner row itself, before marker removal.
                            self.store
                                .stage_legacy_return_after_marker_absence(&claim, &alias)
                                .map_err(|error| error.to_string())?;
                        }
                        _ => {
                            return Err(
                                "claim was absent or rebound before the old lane was accounted for"
                                    .into(),
                            );
                        }
                    }
                }
                // Still under the same alias lock. A recovered rebound
                // permits completing the old request only; no new alias
                // row, event lane or disk resource is accessed here.
                self.store
                    .finish_launch_claim_return(&claim, &alias)
                    .map_err(|error| error.to_string())
            },
        )
    }
}

/// The Codex adapter of a launch, leaving out what the launch's leave-outs
/// compose from the Codex declaration: the settings of its effects, as
/// pinned when the launch first opened its thread, or composed now.
pub(crate) trait LeavesOutCodexFeatures {
    fn leaving_out_codex_features(
        &self,
        adapter: crate::codex::CodexAdapter,
        launch: &signal_flow::ComposedLaunch,
    ) -> Result<crate::codex::CodexAdapter, crate::codex::CodexAdapterUnavailable>;
}

impl LeavesOutCodexFeatures for RunningNexus {
    fn leaving_out_codex_features(
        &self,
        adapter: crate::codex::CodexAdapter,
        launch: &signal_flow::ComposedLaunch,
    ) -> Result<crate::codex::CodexAdapter, crate::codex::CodexAdapterUnavailable> {
        use crate::codex::LeavesOutCodexSettings as _;
        use crate::store::harness_features::ReadsHarnessFeatures;
        self.store
            .launch_effects(launch)
            .map(|effects| {
                adapter.leaving_out(
                    effects
                        .0
                        .into_iter()
                        .filter_map(|effect| match effect {
                            flow_ethos::Effect::Setting(setting) => Some(setting),
                            _ => None,
                        })
                        .collect(),
                )
            })
            .map_err(|error| crate::codex::CodexAdapterUnavailable::Protocol(error.to_string()))
    }
}

/// The launch sockets as the configuration stands now: the stored link
/// directory and fixed pair, and the flow tool of the configured clients
/// ([`crate::socket_link::FlowClients`]), read at each composition.
pub(crate) trait ComposesLaunchSockets {
    fn launch_sockets_now(&self) -> Result<crate::socket_link::LaunchSockets, crate::StoreError>;
}

impl ComposesLaunchSockets for RunningNexus {
    fn launch_sockets_now(&self) -> Result<crate::socket_link::LaunchSockets, crate::StoreError> {
        use crate::socket_link::{GivesFlowTool, NamesFlowClients, NamesFlowTool};
        use crate::store::socket_links::ConfiguresSocketLinks;
        let sockets = self.store.launch_sockets()?;
        Ok(crate::socket_link::LaunchSockets {
            fixed_mcp: self.fixed_mcp_pair.clone(),
            ..sockets.with_flow_tool(self.herdr.flow_clients().flow_tool())
        })
    }
}

/// An adapter that composes a thread's configuration with the clients'
/// directory now configured.
pub(crate) trait GivesCodexFlowClients {
    fn giving_flow_clients(
        &self,
        adapter: crate::codex::CodexAdapter,
    ) -> crate::codex::CodexAdapter;
}

impl GivesCodexFlowClients for RunningNexus {
    fn giving_flow_clients(
        &self,
        adapter: crate::codex::CodexAdapter,
    ) -> crate::codex::CodexAdapter {
        use crate::socket_link::{NamesFlowCliDirectory, NamesFlowClients};
        crate::codex::CodexAdapter {
            flow_clients: self.herdr.flow_clients().flow_cli_directory(),
            ..adapter
        }
    }
}

#[cfg(test)]
mod failure_tests {
    use super::{ClassifiesNativeLaunchFailure, RefusesNativeLaunch};
    use crate::generated::operation::{Failed_Data, Outcome};
    use signal_flow::{NativeLaunchFailure, NativeLaunchRefusal, NativeLaunchStage};

    #[test]
    fn a_binding_failure_is_answered_with_its_stage_and_allowlisted_category() {
        assert_eq!(
            NativeLaunchFailure::from_adapter_error(
                "official Herdr integration reported no native session",
            ),
            NativeLaunchFailure::NativeSessionMissing
        );
        assert_eq!(
            NativeLaunchRefusal::refused(
                NativeLaunchStage::Bind,
                "official Herdr integration reported no native session".into()
            ),
            Outcome::Failed(Failed_Data::LaunchRefused(NativeLaunchRefusal {
                native_launch_stage: NativeLaunchStage::Bind,
                native_launch_failure: NativeLaunchFailure::NativeSessionMissing,
            }))
        );
    }

    #[test]
    fn a_title_refusal_is_answered_and_logged_by_its_typed_category() {
        use crate::herdr::launch::{NativeTargetRefusal, TitleRefusal};
        let missing = TitleRefusal::Target(NativeTargetRefusal::NoNativeSession);
        let failure = NativeLaunchRefusal {
            native_launch_stage: NativeLaunchStage::Naming,
            native_launch_failure: (&missing).into(),
        };
        assert_eq!(
            failure.log_line(),
            "flow-nexus: herdr stage=title category=native-session-missing"
        );
        assert_eq!(
            NativeLaunchRefusal::refused_title(&missing),
            Outcome::Failed(Failed_Data::LaunchRefused(failure))
        );
        for (refusal, label) in [
            (TitleRefusal::NotReady, "not-ready"),
            (TitleRefusal::ReadbackDiffers, "title-readback-differs"),
            (
                TitleRefusal::Title(crate::title::TitleRefused::InvalidFlowId),
                "invalid-flow-id",
            ),
            (
                TitleRefusal::Target(NativeTargetRefusal::HerdrUnreadable(
                    "secret=/private/socket".into(),
                )),
                "herdr-unreadable",
            ),
        ] {
            let line = NativeLaunchRefusal {
                native_launch_stage: NativeLaunchStage::Naming,
                native_launch_failure: (&refusal).into(),
            }
            .log_line();
            assert!(line.ends_with(&format!("category={label}")), "{line}");
            assert!(!line.contains("secret="));
        }
        // The adapter's own words for a missing session are classified, not
        // filed as a catch-all refusal.
        assert_eq!(
            NativeLaunchFailure::from_adapter_error(
                "receipt target has no official native session"
            ),
            NativeLaunchFailure::NativeSessionMissing
        );
    }

    #[test]
    fn a_workspace_label_refusal_reaches_the_wire_as_its_own_category() {
        use crate::herdr::launch::TitleRefusal;
        for (refusal, category, label) in [
            (
                TitleRefusal::WorkspaceLabelRefused,
                NativeLaunchFailure::WorkspaceLabelRefused,
                "workspace-label-refused",
            ),
            (
                TitleRefusal::PaneLabelRefused,
                NativeLaunchFailure::PaneLabelRefused,
                "pane-label-refused",
            ),
        ] {
            let failure = NativeLaunchRefusal {
                native_launch_stage: NativeLaunchStage::Naming,
                native_launch_failure: category,
            };
            assert_eq!(
                NativeLaunchRefusal::refused_title(&refusal),
                Outcome::Failed(Failed_Data::LaunchRefused(failure.clone()))
            );
            assert_eq!(
                failure.log_line(),
                format!("flow-nexus: herdr stage=title category={label}")
            );
        }
    }

    #[test]
    fn malicious_or_long_adapter_text_is_not_retained_or_rendered() {
        let attacker_text = format!("secret=/private/socket {}", "x".repeat(20_000));
        let failure = NativeLaunchRefusal {
            native_launch_stage: NativeLaunchStage::Spawn,
            native_launch_failure: NativeLaunchFailure::from_adapter_error(&attacker_text),
        };
        let line = failure.log_line();
        assert_eq!(
            failure.native_launch_failure,
            NativeLaunchFailure::AdapterRefused
        );
        assert!(!line.contains("secret="));
        assert!(!line.contains("/private/socket"));
        assert!(line.len() <= 96, "bounded fixed diagnostic");
        assert!(!format!("{failure:?}").contains("secret="));
    }
}
