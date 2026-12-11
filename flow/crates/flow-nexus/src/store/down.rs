//! Faculty-scoped custody of an operator's TakeDown and its explicit Start.
//! The incumbent metaflow and hold layouts stay unchanged: the ordinary
//! lineage is asleep while this additional authority makes the faculty Down.

use super::codex_bindings::PublishesCodexBindings;
use super::current_seat::{RecordsCurrentSeats, SeatEvent};
use super::faculty_hold::HoldsLaunchFaculty;
use super::fresh_launch::{ChecksUnissuedLaunch, TracksFreshLaunches};
use super::launch_cleanup::KeepsLaunchCleanups;
use super::launch_no_pane::KeepsLaunchNoPane;
use super::launch_reservation_owner::TracksLaunchClaims;
use super::logical_delivery::{RecordsQueueWrites, StagesDownQueue};
use super::native_absence::KeepsNativeAbsence;
use super::pending_reap::ReassignsPendingReaps;
use super::restart::RecordsRestarts;
use super::successor::{OwesSuccessors, SuccessionCause};
use super::writer_version::StampsWrites as _;
use super::{
    AnnouncesLaunchChanges, FlowStore, LaunchOutcome, ManagesMetaflowState, NamesLiveFlow,
    ReadsFlowMemory, ReadsFlowRows, ReadsFlowStore, ReadsLaunchAttempt, RecordsLaunchOutcome,
    StoreError,
};
use crate::generated::memory::{Cause, Flow, Moment, StoredLaunchOutcome, Transition};
use crate::reminding::CountsUnixSeconds;
use crate::store::force_assign::PlacesForcedSeats;
use sema_engine::{
    AtomicCommit, EngineRecord, FamilyName, MemoryDefinition, MemoryVersion, QueryPlan, RecordKey,
    SchemaHash, TableDescriptor, TableName,
};
use signal_flow::{
    Faculty, FlowId, FlowLifecycle, FlowNode, HerdrRouteSelection, LaunchRequestId, Process,
    StartRejection,
};

pub(super) const TABLE: &str = "flow_nexus_down_permaflows";
pub(super) const FAMILY: &str = "flow-nexus-down-permaflow";
pub(super) const SCHEMA: &str = "flow-nexus-down-permaflow-v2";
pub(super) const IMPLICIT_START_TABLE: &str = "flow_nexus_implicit_down_starts";
pub(super) const IMPLICIT_START_FAMILY: &str = "flow-nexus-implicit-down-start";
pub(super) const IMPLICIT_START_SCHEMA: &str = "flow-nexus-implicit-down-start-v2";

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq)]
pub(crate) enum DownPhase {
    /// The exact old seat is fenced but may still have native custody.
    TakingDown,
    /// The faculty and its frozen crystals have no live seat.
    Down,
    /// Only this explicit request may start the next seat.
    Starting(LaunchRequestId),
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq)]
pub(crate) struct DownRecord {
    pub(crate) faculty: Faculty,
    pub(crate) flow_id: Option<FlowId>,
    pub(crate) process: Option<Process>,
    pub(crate) phase: DownPhase,
    pub(crate) crystals: String,
}

/// Provenance for a Start that acquired an unoccupied faculty directly,
/// not a Start authorized by an operator's prior TakeDown.
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq)]
pub(crate) struct ImplicitDownStart {
    pub(crate) faculty: Faculty,
    pub(crate) request: LaunchRequestId,
}

impl EngineRecord for ImplicitDownStart {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(FlowStore::faculty_record_key(&self.faculty))
    }
}

impl MemoryDefinition for ImplicitDownStart {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(2)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(IMPLICIT_START_SCHEMA)
    }
}

pub(super) trait DescribesImplicitDownStartTable {
    fn descriptor() -> TableDescriptor<ImplicitDownStart>;
}

impl DescribesImplicitDownStartTable for ImplicitDownStart {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            TableName::new(IMPLICIT_START_TABLE),
            FamilyName::new(IMPLICIT_START_FAMILY),
            Self::schema_hash(),
        )
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum ImplicitStartAdmission {
    Started,
    Refused,
    QueueFenced,
}

impl EngineRecord for DownRecord {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(FlowStore::faculty_record_key(&self.faculty))
    }
}

impl MemoryDefinition for DownRecord {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(2)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(SCHEMA)
    }
}

pub(super) trait DescribesDownTable {
    fn descriptor() -> TableDescriptor<DownRecord>;
}

impl DescribesDownTable for DownRecord {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            TableName::new(TABLE),
            FamilyName::new(FAMILY),
            Self::schema_hash(),
        )
    }
}

pub(crate) trait RecordsDown {
    fn down(&self, faculty: &Faculty) -> Result<Option<DownRecord>, StoreError>;
    fn down_has_competing_launch(&self, faculty: &Faculty) -> Result<bool, StoreError>;
    fn implicit_down_start(
        &self,
        faculty: &Faculty,
        request: &LaunchRequestId,
    ) -> Result<bool, StoreError>;
    fn implicit_down_starts(&self) -> Result<Vec<ImplicitDownStart>, StoreError>;
    fn begin_implicit_down_start(
        &self,
        faculty: &Faculty,
        request: &LaunchRequestId,
        process: Option<Process>,
        crystals: String,
    ) -> Result<ImplicitStartAdmission, StoreError>;
    /// Only the live invocation may report a refusal before any attempt.
    /// A crash-found empty attempt is not failure evidence.
    fn fail_unreserved_implicit_down_start(
        &self,
        faculty: &Faculty,
        request: &LaunchRequestId,
        refusal: StartRejection,
    ) -> Result<bool, StoreError>;
    /// Whether an in-flight TakeDown owns the observer's native close.
    /// A competing identity or unreadable custody is not permission to close.
    fn taking_down_owns_exit(&self, exiting: &FlowNode) -> Result<bool, StoreError>;

    /// Fence before close; a retry keeps the exact original target and crystals.
    /// A target of None represents TakeDown of an already-unoccupied faculty.
    fn begin_take_down(
        &self,
        faculty: &Faculty,
        flow_id: Option<&str>,
        process: Option<Process>,
        crystals: String,
    ) -> Result<bool, StoreError>;

    /// The operation has proved native custody clear. This write settles all
    /// safely undelivered work, ends the exact flow and publishes Down.
    fn finish_take_down(
        &self,
        faculty: &Faculty,
        flow_id: Option<&str>,
    ) -> Result<bool, StoreError>;

    /// A handover text replaces the frozen crystals in the same commit.
    fn authorize_down_start(
        &self,
        faculty: &Faculty,
        request: &LaunchRequestId,
        handover: Option<String>,
    ) -> Result<bool, StoreError>;

    /// Some(empty) is authorization for an explicitly empty first prompt.
    fn down_start_crystals(
        &self,
        faculty: &Faculty,
        request: &LaunchRequestId,
    ) -> Result<Option<String>, StoreError>;

    /// Give back authority only when the request could not have a live effect.
    fn release_down_start(
        &self,
        faculty: &Faculty,
        request: &LaunchRequestId,
    ) -> Result<bool, StoreError>;

    /// An exact manual removal must not settle even this faculty's queue.
    fn release_down_start_preserving_queue(
        &self,
        faculty: &Faculty,
        request: &LaunchRequestId,
    ) -> Result<bool, StoreError>;
}

pub(super) trait ConfirmsDownStart {
    fn taken_down_flow(&self, flow_id: &str) -> Result<bool, StoreError>;
    fn stage_down_confirmation(
        &self,
        faculty: &Faculty,
        request: &LaunchRequestId,
        commit: AtomicCommit,
    ) -> Result<AtomicCommit, StoreError>;
}

/// A refused Claude launch whose harness start was requested and which
/// never bound a native session.
pub(crate) trait ReadsRefusedClaudePanes {
    /// The pane custody of an unbound launch refused after its harness start
    /// was requested, with no native-absence or no-pane proof recorded.
    fn refused_claude_pane(
        &self,
        request: &LaunchRequestId,
    ) -> Result<Option<crate::generated::memory::StoredLaunchPane>, StoreError>;
    /// That pane custody once Flow has orphaned it.
    fn completed_orphaned_claude_pane(&self, request: &LaunchRequestId)
    -> Result<bool, StoreError>;
}

pub(super) trait ChecksDownCustody {
    fn implicit_start_at(&self, faculty: &Faculty)
    -> Result<Option<ImplicitDownStart>, StoreError>;
    fn take_down_matches(
        &self,
        faculty: &Faculty,
        flow_id: Option<&str>,
    ) -> Result<bool, StoreError>;
    fn released_start_custody(&self, request: &LaunchRequestId) -> Result<bool, StoreError>;
    fn stage_take_down_transition(
        &self,
        faculty: &Faculty,
        flow_id: &str,
        commit: AtomicCommit,
    ) -> Result<AtomicCommit, StoreError>;
}

impl ChecksDownCustody for FlowStore {
    fn implicit_start_at(
        &self,
        faculty: &Faculty,
    ) -> Result<Option<ImplicitDownStart>, StoreError> {
        let found = self.engine.match_records(QueryPlan::key(
            self.implicit_down_starts,
            RecordKey::new(Self::faculty_record_key(faculty)),
        ))?;
        match found.records() {
            [] => Ok(None),
            [marker] => Ok(Some(marker.clone())),
            _ => Err(StoreError::StateInvariant),
        }
    }

    fn take_down_matches(
        &self,
        faculty: &Faculty,
        flow_id: Option<&str>,
    ) -> Result<bool, StoreError> {
        Ok(match (self.stored_metaflow(faculty)?, flow_id) {
            (None, None) => true,
            (Some(stored), Some(expected)) => match &stored.metaflow.state {
                flow_ethos::State::Awake(id) => id.0 == expected,
                flow_ethos::State::Asleep => stored
                    .metaflow
                    .past
                    .0
                    .last()
                    .is_some_and(|id| id.0 == expected),
            },
            (Some(stored), None) => stored.metaflow.state == flow_ethos::State::Asleep,
            (None, Some(_)) => false,
        })
    }

    fn released_start_custody(&self, request: &LaunchRequestId) -> Result<bool, StoreError> {
        use super::created_pane::ReadsCreatedLaunchPane;
        use super::opened_thread::RecordsOpenedThreads;
        if !self.reservation_clear(request)? {
            return Ok(false);
        }
        let opened = self.opened_thread(&request.0)?;
        let Some(attempt) = self.launch_attempt(&request.0)? else {
            return Ok(opened.is_none()
                && !self.has_external_claim(request)?
                && self.recorded_launch_pane(&request.0)?.is_none()
                && self.native_absence(request)?.is_none()
                && self.launch_no_pane(request)?.is_none());
        };
        let outcome = self.launch_outcome(&request.0)?;
        let terminal = matches!(
            &outcome,
            Some(
                LaunchOutcome::StartRejected(_)
                    | LaunchOutcome::ReplaceRejected(signal_flow::ReplaceRejection::LaunchRefused(
                        _
                    ))
            )
        );
        Ok(attempt.launch_request_id == *request
            && attempt.launch_profile.launch_request_id == *request
            && terminal
            && match opened {
                Some(_) => self.completed_opened_cleanup(&request.0)?,
                None => {
                    (self.launch_was_unissued(&attempt)?
                        && self.pre_intent_claim_accounted(&attempt, outcome.as_ref())?)
                        || self.completed_native_absence(request)?
                        || self.completed_launch_no_pane(request)?
                        || self.completed_orphaned_claude_pane(request)?
                }
            })
    }

    fn stage_take_down_transition(
        &self,
        faculty: &Faculty,
        flow_id: &str,
        commit: AtomicCommit,
    ) -> Result<AtomicCommit, StoreError> {
        let id = FlowId(flow_id.into());
        let records = self.engine.match_records(QueryPlan::key(
            self.flow_transitions,
            RecordKey::new(flow_id),
        ))?;
        let (mut flow, existed) = match records.records() {
            [] => (
                Flow {
                    flow_id: id,
                    faculty: faculty.clone(),
                    transition_vector: Vec::new(),
                },
                false,
            ),
            [flow] if flow.faculty == *faculty => (flow.clone(), true),
            _ => return Err(StoreError::StateInvariant),
        };
        flow.transition_vector.push(Transition {
            state: meta_signal_flow::State::Down,
            cause: Cause::Overridden,
            moment: Moment(std::time::SystemTime::now().seconds_since_epoch()),
        });
        Ok(if existed {
            commit.mutate(self.flow_transitions, flow)
        } else {
            commit.assert(self.flow_transitions, flow)
        })
    }
}

impl ReadsRefusedClaudePanes for FlowStore {
    fn refused_claude_pane(
        &self,
        request: &LaunchRequestId,
    ) -> Result<Option<crate::generated::memory::StoredLaunchPane>, StoreError> {
        use super::created_pane::ReadsCreatedLaunchPane;
        use super::opened_thread::RecordsOpenedThreads;
        let Some(attempt) = self.launch_attempt(&request.0)? else {
            return Ok(None);
        };
        let refused = matches!(
            self.launch_outcome(&request.0)?,
            Some(
                LaunchOutcome::StartRejected(_)
                    | LaunchOutcome::ReplaceRejected(signal_flow::ReplaceRejection::LaunchRefused(
                        _
                    ))
            )
        );
        let claude = attempt
            .native_launch_intent_option
            .as_ref()
            .is_some_and(|intent| {
                intent.launch_request_id == *request
                    && intent.harness_kind == signal_flow::HarnessKind::Claude
            });
        if !refused
            || !claude
            || attempt.launch_request_id != *request
            || attempt.launch_profile.launch_request_id != *request
            || attempt.launch_attempt_phase
                != signal_flow::LaunchAttemptPhase::NativeLaunchIntentRecorded
            || attempt.native_launch_binding_option.is_some()
            || attempt.registration_acknowledgement_option.is_some()
            || attempt.prompt_delivery_intent_option.is_some()
            || attempt.prompt_delivery_result_option.is_some()
            || self.opened_thread(&request.0)?.is_some()
            || self.native_absence(request)?.is_some()
            || self.launch_no_pane(request)?.is_some()
        {
            return Ok(None);
        }
        Ok(self
            .launch_pane_custody(&request.0)?
            .filter(|pane| pane.harness_start_requested.0))
    }

    fn completed_orphaned_claude_pane(
        &self,
        request: &LaunchRequestId,
    ) -> Result<bool, StoreError> {
        Ok(self
            .refused_claude_pane(request)?
            .is_some_and(|pane| pane.orphaned.0))
    }
}

impl RecordsDown for FlowStore {
    fn down(&self, faculty: &Faculty) -> Result<Option<DownRecord>, StoreError> {
        let found = self.engine.match_records(QueryPlan::key(
            self.down_permaflows,
            RecordKey::new(Self::faculty_record_key(faculty)),
        ))?;
        match found.records() {
            [] => Ok(None),
            [row] => Ok(Some(row.clone())),
            _ => Err(StoreError::StateInvariant),
        }
    }

    fn taking_down_owns_exit(&self, exiting: &FlowNode) -> Result<bool, StoreError> {
        let active = self
            .engine
            .match_records(QueryPlan::all(self.down_permaflows))?;
        for record in active.records() {
            if record.phase != DownPhase::TakingDown {
                continue;
            }
            let Some(original) = &record.flow_id else {
                continue;
            };
            if original == &exiting.flow_id {
                if record.process.is_none()
                    || !self.take_down_matches(&record.faculty, Some(&original.0))?
                {
                    return Err(StoreError::StateInvariant);
                }
                if let Some(birth) = self.seat_birth(&original.0)?
                    && (record.process.as_ref() != Some(&birth.process)
                        || !matches!(&exiting.herdr_route_selection,
                            HerdrRouteSelection::Available(route) if *route == birth.herdr_route))
                {
                    return Err(StoreError::StateInvariant);
                }
                return Ok(true);
            }
            let Some(node) = self.flow_node(&original.0)? else {
                return Err(StoreError::StateInvariant);
            };
            if matches!((&node.herdr_route_selection, &exiting.herdr_route_selection),
                (HerdrRouteSelection::Available(pane), HerdrRouteSelection::Available(other))
                    if pane.herdr_session_name == other.herdr_session_name
                        && pane.herdr_pane_id == other.herdr_pane_id)
            {
                // TakeDown owns this physical pane ID. A foreign session
                // or terminal cannot race a Close of that same pane.
                return Err(StoreError::StateInvariant);
            }
        }
        Ok(false)
    }

    fn down_has_competing_launch(&self, faculty: &Faculty) -> Result<bool, StoreError> {
        let attempts = self
            .engine
            .match_records(QueryPlan::all(self.launch_attempts))?;
        for stored in attempts.records() {
            let attempt = &stored.launch_attempt;
            if attempt.launch_profile.faculty != *faculty
                || self.launch_revoked(&attempt.launch_request_id.0)?
            {
                continue;
            }
            match self.launch_outcome(&attempt.launch_request_id.0)? {
                Some(
                    LaunchOutcome::Started(_)
                    | LaunchOutcome::Replaced(_)
                    | LaunchOutcome::ReapPending(_)
                    | LaunchOutcome::HandoverPending(_)
                    | LaunchOutcome::HandoverSuperseded(_),
                ) => {}
                Some(_) if self.released_start_custody(&attempt.launch_request_id)? => {}
                _ => return Ok(true),
            }
        }
        Ok(false)
    }

    fn implicit_down_start(
        &self,
        faculty: &Faculty,
        request: &LaunchRequestId,
    ) -> Result<bool, StoreError> {
        let Some(marker) = self.implicit_start_at(faculty)? else {
            return Ok(false);
        };
        if !self
            .down(faculty)?
            .is_some_and(|row| row.phase == DownPhase::Starting(marker.request.clone()))
        {
            return Err(StoreError::StateInvariant);
        }
        Ok(marker.request == *request)
    }

    fn implicit_down_starts(&self) -> Result<Vec<ImplicitDownStart>, StoreError> {
        Ok(self
            .engine
            .match_records(QueryPlan::all(self.implicit_down_starts))?
            .records()
            .to_vec())
    }

    fn begin_implicit_down_start(
        &self,
        faculty: &Faculty,
        request: &LaunchRequestId,
        process: Option<Process>,
        crystals: String,
    ) -> Result<ImplicitStartAdmission, StoreError> {
        use super::queue_delivery::AccountsQueueDelivery;
        use ImplicitStartAdmission::*;
        let _queue = self
            .logical_deliveries
            .write_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let _state = self
            .transitions_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if self.down(faculty)?.is_some()
            || self.implicit_start_at(faculty)?.is_some()
            || !self.take_down_matches(faculty, None)?
            || self.launch_attempt(&request.0)?.is_some()
            || self.launch_outcome(&request.0)?.is_some()
        {
            return Ok(Refused);
        }
        if self.fresh_cohort(faculty)?.is_some()
            || (self
                .successor_intent(faculty)?
                .is_some_and(|intent| intent.succession_cause != SuccessionCause::Exit)
                && self.has_successor_queue_work(faculty)?)
            || !self.unsettled_deliveries(faculty)?.is_empty()
        {
            return Ok(QueueFenced);
        }
        // The new authority can keep admitted, pending work, not take over
        // an earlier native delivery whose disposition is still unknown.
        if let Some(stored) = self.stored_metaflow(faculty)? {
            for entry in &stored.metaflow.queue.0 {
                if !self.queue_entry_is_writable(entry)? {
                    return Ok(QueueFenced);
                }
            }
        }
        let mut commit = self.engine.begin_atomic_commit();
        if let Some(binding) = self.stored_metaflow_process(faculty)? {
            commit = commit.retract(self.metaflow_processes, binding.record_key());
        }
        commit = self.sender_locks_released(faculty, commit)?;
        commit = self.reaps_reassigned(faculty, None, commit)?.commit;
        let row = DownRecord {
            faculty: faculty.clone(),
            flow_id: None,
            process,
            phase: DownPhase::Starting(request.clone()),
            crystals,
        };
        let marker = ImplicitDownStart {
            faculty: faculty.clone(),
            request: request.clone(),
        };
        #[cfg(test)]
        {
            use crate::test_faults::{InjectsCrashes, RefusedWrite};
            self.faults.attempted("FlowEnded");
            if self.faults.refused_now(RefusedWrite::FlowEnded) {
                return Err(StoreError::StateInvariant);
            }
        }
        self.engine.commit_atomic(
            commit
                .assert(self.down_permaflows, row)
                .assert(self.implicit_down_starts, marker),
        )?;
        #[cfg(test)]
        crate::test_faults::InjectsCrashes::crash_if_armed(
            &self.faults,
            crate::test_faults::CrashPoint::AfterFlowEnded,
        );
        self.launch_changes.announce();
        Ok(Started)
    }

    fn begin_take_down(
        &self,
        faculty: &Faculty,
        flow_id: Option<&str>,
        process: Option<Process>,
        crystals: String,
    ) -> Result<bool, StoreError> {
        let _state = self
            .transitions_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if let Some(existing) = self.down(faculty)? {
            return Ok(!matches!(existing.phase, DownPhase::Starting(_))
                && existing.flow_id.as_ref().map(|id| id.0.as_str()) == flow_id);
        }
        if !self.take_down_matches(faculty, flow_id)? {
            return Ok(false);
        }
        let row = DownRecord {
            faculty: faculty.clone(),
            flow_id: flow_id.map(|id| FlowId(id.into())),
            process,
            phase: DownPhase::TakingDown,
            crystals,
        };
        self.engine.commit_atomic(
            self.engine
                .begin_atomic_commit()
                .assert(self.down_permaflows, row),
        )?;
        self.launch_changes.announce();
        Ok(true)
    }

    fn finish_take_down(
        &self,
        faculty: &Faculty,
        flow_id: Option<&str>,
    ) -> Result<bool, StoreError> {
        let _queue_writer = self
            .logical_deliveries
            .write_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let _state_writer = self
            .transitions_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let Some(mut row) = self.down(faculty)? else {
            return Ok(false);
        };
        if row.flow_id.as_ref().map(|id| id.0.as_str()) != flow_id {
            return Ok(false);
        }
        if row.phase == DownPhase::Down {
            return Ok(true);
        }
        if row.phase != DownPhase::TakingDown
            || !self.take_down_matches(faculty, flow_id)?
            || self.fresh_cohort(faculty)?.is_some()
        {
            return Ok(false);
        }

        let mut commit = self.engine.begin_atomic_commit();
        if let Some(mut stored) = self.stored_metaflow(faculty)? {
            let (queued, cleared) = self.stage_down_queue(faculty, &mut stored, commit)?;
            if !cleared {
                return Ok(false);
            }
            if let flow_ethos::State::Awake(id) = &stored.metaflow.state {
                stored.metaflow.past.0.retain(|previous| previous != id);
                stored.metaflow.past.0.push(id.clone());
                stored.metaflow.state = flow_ethos::State::Asleep;
            }
            commit = queued.mutate(self.metaflows, stored);
        }
        if let Some(flow_id) = flow_id {
            if self.faculty_hold(flow_id)?.is_some() {
                return Ok(false);
            }
            let Some(mut flow) = self.flow(flow_id)? else {
                return Ok(false);
            };
            if flow.flow_lifecycle.is_live() {
                flow.flow_lifecycle = FlowLifecycle::Stopped;
                commit = commit.mutate(self.flows, flow);
            }
            commit = self.stage_current_event(commit, flow_id, SeatEvent::Ended)?;
            commit = self.stage_take_down_transition(faculty, flow_id, commit)?;
        }
        if let Some(binding) = self.stored_metaflow_process(faculty)? {
            commit = commit.retract(self.metaflow_processes, binding.record_key());
        }
        commit = self.sender_locks_released(faculty, commit)?;
        commit = self.reaps_reassigned(faculty, None, commit)?.commit;
        row.phase = DownPhase::Down;
        #[cfg(test)]
        {
            use crate::test_faults::{InjectsCrashes, RefusedWrite};
            self.faults.attempted("FlowEnded");
            if self.faults.refused_now(RefusedWrite::FlowEnded) {
                return Err(StoreError::StateInvariant);
            }
        }
        self.commit_flow_bindings(commit.mutate(self.down_permaflows, row))?;
        #[cfg(test)]
        crate::test_faults::InjectsCrashes::crash_if_armed(
            &self.faults,
            crate::test_faults::CrashPoint::AfterFlowEnded,
        );
        self.launch_changes.announce();
        Ok(true)
    }

    fn authorize_down_start(
        &self,
        faculty: &Faculty,
        request: &LaunchRequestId,
        handover: Option<String>,
    ) -> Result<bool, StoreError> {
        let Some(mut row) = self.down(faculty)? else {
            return Ok(false);
        };
        match &row.phase {
            DownPhase::TakingDown => return Ok(false),
            DownPhase::Starting(active) if active == request => return Ok(true),
            DownPhase::Starting(active) if !self.released_start_custody(active)? => {
                return Ok(false);
            }
            DownPhase::Starting(_) | DownPhase::Down => {}
        }
        if self.launch_attempt(&request.0)?.is_some() || self.launch_outcome(&request.0)?.is_some()
        {
            return Ok(false);
        }
        row.phase = DownPhase::Starting(request.clone());
        if let Some(text) = handover {
            row.crystals = text;
        }
        self.engine.commit_atomic(
            self.engine
                .begin_atomic_commit()
                .mutate(self.down_permaflows, row),
        )?;
        self.launch_changes.announce();
        Ok(true)
    }

    fn down_start_crystals(
        &self,
        faculty: &Faculty,
        request: &LaunchRequestId,
    ) -> Result<Option<String>, StoreError> {
        Ok(self.down(faculty)?.and_then(|row| match row.phase {
            DownPhase::Starting(current) if current == *request => Some(row.crystals),
            _ => None,
        }))
    }

    fn release_down_start(
        &self,
        faculty: &Faculty,
        request: &LaunchRequestId,
    ) -> Result<bool, StoreError> {
        if self.implicit_down_start(faculty, request)? {
            return self.release_implicit_down_start(faculty, request, None, true);
        }
        self.release_explicit_down_start(faculty, request)
    }

    fn release_down_start_preserving_queue(
        &self,
        faculty: &Faculty,
        request: &LaunchRequestId,
    ) -> Result<bool, StoreError> {
        if self.implicit_down_start(faculty, request)? {
            return self.release_implicit_down_start(faculty, request, None, false);
        }
        self.release_explicit_down_start(faculty, request)
    }

    fn fail_unreserved_implicit_down_start(
        &self,
        faculty: &Faculty,
        request: &LaunchRequestId,
        refusal: StartRejection,
    ) -> Result<bool, StoreError> {
        self.release_implicit_down_start(faculty, request, Some(refusal), true)
    }
}

trait ReleasesDownStarts {
    fn release_explicit_down_start(
        &self,
        faculty: &Faculty,
        request: &LaunchRequestId,
    ) -> Result<bool, StoreError>;

    fn release_implicit_down_start(
        &self,
        faculty: &Faculty,
        request: &LaunchRequestId,
        unreserved: Option<StartRejection>,
        settle_queue: bool,
    ) -> Result<bool, StoreError>;
}

impl ReleasesDownStarts for FlowStore {
    fn release_explicit_down_start(
        &self,
        faculty: &Faculty,
        request: &LaunchRequestId,
    ) -> Result<bool, StoreError> {
        let Some(mut row) = self.down(faculty)? else {
            return Ok(false);
        };
        if !matches!(&row.phase, DownPhase::Starting(current) if current == request)
            || !self.released_start_custody(request)?
        {
            return Ok(false);
        }
        row.phase = DownPhase::Down;
        self.engine.commit_atomic(
            self.engine
                .begin_atomic_commit()
                .mutate(self.down_permaflows, row),
        )?;
        self.launch_changes.announce();
        Ok(true)
    }

    fn release_implicit_down_start(
        &self,
        faculty: &Faculty,
        request: &LaunchRequestId,
        unreserved: Option<StartRejection>,
        settle_queue: bool,
    ) -> Result<bool, StoreError> {
        let _queue = self
            .logical_deliveries
            .write_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let _state = self
            .transitions_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if !self.implicit_down_start(faculty, request)?
            || !self.released_start_custody(request)?
            || self.fresh_cohort(faculty)?.is_some()
        {
            return Ok(false);
        }
        let row = self.down(faculty)?.ok_or(StoreError::StateInvariant)?;
        let mut commit = self.engine.begin_atomic_commit();
        match self.launch_outcome(&request.0)? {
            Some(LaunchOutcome::StartRejected(_)) => {}
            None if self.launch_attempt(&request.0)?.is_none() => {
                let Some(refusal) = unreserved else {
                    return Ok(false);
                };
                commit = commit.assert(
                    self.launch_outcomes,
                    StoredLaunchOutcome {
                        launch_request_id: request.clone(),
                        launch_outcome: LaunchOutcome::StartRejected(refusal),
                    },
                );
            }
            _ => return Ok(false),
        }
        if let Some(mut stored) = self.stored_metaflow(faculty)? {
            if settle_queue {
                let (staged, cleared) = self.stage_down_queue(faculty, &mut stored, commit)?;
                if !cleared {
                    return Ok(false);
                }
                commit = staged.mutate(self.metaflows, stored);
            } else if !stored.metaflow.queue.0.is_empty() {
                return Ok(false);
            }
        }
        self.engine.commit_atomic(
            commit
                .mutate(
                    self.down_permaflows,
                    DownRecord {
                        phase: DownPhase::Down,
                        ..row
                    },
                )
                .retract(
                    self.implicit_down_starts,
                    RecordKey::new(Self::faculty_record_key(faculty)),
                ),
        )?;
        self.launch_changes.announce();
        Ok(true)
    }
}

impl ConfirmsDownStart for FlowStore {
    fn taken_down_flow(&self, flow_id: &str) -> Result<bool, StoreError> {
        Ok(self
            .engine
            .match_records(QueryPlan::all(self.down_permaflows))?
            .records()
            .iter()
            .any(|row| row.flow_id.as_ref().is_some_and(|id| id.0 == flow_id)))
    }

    fn stage_down_confirmation(
        &self,
        faculty: &Faculty,
        request: &LaunchRequestId,
        commit: AtomicCommit,
    ) -> Result<AtomicCommit, StoreError> {
        match self.down(faculty)? {
            None => Ok(commit),
            Some(row) if row.phase == DownPhase::Starting(request.clone()) => {
                let key = row.record_key();
                let commit = commit.retract(self.down_permaflows, key.clone());
                Ok(if self.implicit_down_start(faculty, request)? {
                    commit.retract(self.implicit_down_starts, key)
                } else {
                    commit
                })
            }
            Some(_) => Err(StoreError::StateInvariant),
        }
    }
}
