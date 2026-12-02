//! A flow's Restart under way, and the seat a restart bound.
//!
//! The RestartRecord is the restart's durable lock on the flow's Address:
//! every admission reads it, and it survives a Nexus restart. Each phase is
//! written before the effect it names. The record goes in the one write that
//! binds the resumed seat: its route, its SeatBirth and the record's removal
//! together, so a Nexus that dies on either side of that write finds either
//! the record (and binds again by observation) or the bound seat (and hands
//! it its queue through the ordinary delivery custody), never both and
//! never neither.
//!
//! A SeatBirth stays after the record is gone: it is the route the bound
//! seat runs in and the birth of its harness process, by which a late event
//! of the seat it replaced is told from the seat's own.

use super::current_seat::{CurrentSeatRead, RecordsCurrentSeats, SeatEvent};
use super::down::RecordsDown;
use super::ordered_replacement::{OrdersReplacements, ReplacementOrder};
use super::pending_reap::ReassignsPendingReaps;
use super::transitions::StagesObservationAudit;
use super::{
    AnnouncesLaunchChanges, FlowHerdrRouteRecord, FlowStore, ManagesMetaflowState, NamesLiveFlow,
    ReadsFlowStore, StoreError,
};
pub(crate) use crate::generated::memory::StoredRestart;
use crate::generated::memory::{SeatBirth, SeatStanding};
use crate::restarting::RoutesCreatedPane;
use meta_signal_flow::{RestartPhase, RestartRecord};
use sema_engine::{
    AtomicCommit, EngineRecord, FamilyName, MemoryDefinition, MemoryVersion, QueryPlan, RecordKey,
    SchemaHash, TableDescriptor, TableName,
};
use signal_flow::{Address, FlowLifecycle};

pub(super) const RESTART_TABLE_NAME: TableName = TableName::new("flow_nexus_restarts");
pub(super) const RESTART_FAMILY: &str = "flow-nexus-restart";
pub(super) const RESTART_SCHEMA: &str = "flow-nexus-restart-v1";
pub(super) const SEAT_BIRTH_TABLE_NAME: TableName = TableName::new("flow_nexus_seat_births");
pub(super) const SEAT_BIRTH_FAMILY: &str = "flow-nexus-seat-birth";
pub(super) const SEAT_BIRTH_SCHEMA: &str = "flow-nexus-seat-birth-v1";

impl EngineRecord for StoredRestart {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.restart_record.flow_id.clone().0)
    }
}

impl MemoryDefinition for StoredRestart {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(RESTART_SCHEMA)
    }
}

impl EngineRecord for SeatBirth {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.flow_id.clone().0)
    }
}

impl MemoryDefinition for SeatBirth {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(SEAT_BIRTH_SCHEMA)
    }
}

pub(super) trait DescribesRestartTables {
    fn restart_descriptor() -> TableDescriptor<StoredRestart>;
    fn seat_birth_descriptor() -> TableDescriptor<SeatBirth>;
}

impl DescribesRestartTables for FlowStore {
    fn restart_descriptor() -> TableDescriptor<StoredRestart> {
        TableDescriptor::new(
            RESTART_TABLE_NAME,
            FamilyName::new(RESTART_FAMILY),
            StoredRestart::schema_hash(),
        )
    }

    fn seat_birth_descriptor() -> TableDescriptor<SeatBirth> {
        TableDescriptor::new(
            SEAT_BIRTH_TABLE_NAME,
            FamilyName::new(SEAT_BIRTH_FAMILY),
            SeatBirth::schema_hash(),
        )
    }
}

#[cfg(test)]
pub(crate) trait SeedsReboundBirth {
    /// Changes only a previously recorded birth, to model a competing
    /// store writer after a native Close began.
    fn seed_rebound_birth(&self, birth: SeatBirth) -> Result<(), StoreError>;
}

#[cfg(test)]
impl SeedsReboundBirth for FlowStore {
    fn seed_rebound_birth(&self, birth: SeatBirth) -> Result<(), StoreError> {
        self.engine.commit_atomic(
            self.engine
                .begin_atomic_commit()
                .mutate(self.seat_births, birth),
        )?;
        Ok(())
    }
}

/// The restart records and seat births Flow keeps.
pub(crate) trait RecordsRestarts {
    /// The unique current owner, or an Asleep address's latest flow, never
    /// an older predecessor. An ambiguous binding is a store invariant.
    fn restart_target(&self, flow_id: &str) -> Result<Option<flow_ethos::Metaflow>, StoreError>;
    /// The restart of `flow_id` under way, if any.
    fn restart_record(&self, flow_id: &str) -> Result<Option<RestartRecord>, StoreError>;
    /// The restart under way of a flow at `address`, if any.
    fn restart_at(&self, address: &Address) -> Result<Option<RestartRecord>, StoreError>;
    /// Every restart under way.
    fn restart_records(&self) -> Result<Vec<RestartRecord>, StoreError>;
    /// Writes the record whole, as its phase now stands.
    fn record_restart(&self, record: RestartRecord) -> Result<(), StoreError>;
    /// Binds the resumed seat in one write: the flow's route becomes the
    /// birth's, the birth is kept, and the restart record is removed. False,
    /// writing nothing, unless the record is Spawning in the birth's pane
    /// or an earlier observer left that exact pane Interrupted.
    fn rebind_restarted(
        &self,
        expected: &RestartRecord,
        birth: SeatBirth,
        observed: Option<SeatStanding>,
    ) -> Result<bool, StoreError>;
    /// The seat a restart bound for `flow_id`, if one did.
    fn seat_birth(&self, flow_id: &str) -> Result<Option<SeatBirth>, StoreError>;
    /// Adds the removal of `flow_id`'s restart record, when it has one, to
    /// `commit`: a retired flow holds its Address no longer.
    fn restart_retracted(
        &self,
        flow_id: &str,
        commit: AtomicCommit,
    ) -> Result<AtomicCommit, StoreError>;
}

impl RecordsRestarts for FlowStore {
    fn restart_target(&self, flow_id: &str) -> Result<Option<flow_ethos::Metaflow>, StoreError> {
        let mut targets =
            self.list_metaflows()?
                .into_iter()
                .filter(|metaflow| match &metaflow.state {
                    flow_ethos::State::Awake(current) => current.0 == flow_id,
                    flow_ethos::State::Asleep => {
                        metaflow.past.0.last().is_some_and(|last| last.0 == flow_id)
                    }
                });
        let target = targets.next();
        if targets.next().is_some() {
            return Err(StoreError::StateInvariant);
        }
        Ok(target)
    }

    fn restart_record(&self, flow_id: &str) -> Result<Option<RestartRecord>, StoreError> {
        let records = self
            .engine
            .match_records(QueryPlan::key(self.restarts, RecordKey::new(flow_id)))?
            .records()
            .to_vec();
        match records.as_slice() {
            [] => Ok(None),
            [stored] => Ok(Some(stored.restart_record.clone())),
            _ => Err(StoreError::StateInvariant),
        }
    }

    fn restart_at(&self, address: &Address) -> Result<Option<RestartRecord>, StoreError> {
        Ok(self
            .restart_records()?
            .into_iter()
            .find(|record| &record.address == address))
    }

    fn restart_records(&self) -> Result<Vec<RestartRecord>, StoreError> {
        Ok(self
            .engine
            .match_records(QueryPlan::all(self.restarts))?
            .records()
            .iter()
            .map(|stored| stored.restart_record.clone())
            .collect())
    }

    fn record_restart(&self, record: RestartRecord) -> Result<(), StoreError> {
        let _state = self
            .transitions_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let exists = self.restart_record(&record.flow_id.0)?.is_some();
        let stored = StoredRestart {
            restart_record: record,
        };
        let commit = self.engine.begin_atomic_commit();
        let commit = if exists {
            commit.mutate(self.restarts, stored)
        } else {
            commit.assert(self.restarts, stored)
        };
        self.engine.commit_atomic(commit)?;
        self.launch_changes.announce();
        Ok(())
    }

    fn rebind_restarted(
        &self,
        expected: &RestartRecord,
        birth: SeatBirth,
        observed: Option<SeatStanding>,
    ) -> Result<bool, StoreError> {
        let _gate = self
            .transitions_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let Some(record) = self.restart_record(&birth.flow_id.0)? else {
            return Ok(false);
        };
        let pane = match &record.restart_phase {
            RestartPhase::Spawning(pane) => pane,
            RestartPhase::Interrupted(Some(pane))
                if !pane.matches_route(&record.old_seat.herdr_route) =>
            {
                pane
            }
            _ => return Ok(false),
        };
        if &record != expected
            || record.old_seat.process_option.as_ref() == Some(&birth.process)
            || self
                .seat_birth(&birth.flow_id.0)?
                .is_some_and(|previous| previous.process == birth.process)
            || pane.herdr_session_name != birth.herdr_route.herdr_session_name
            || pane.herdr_pane_id != birth.herdr_route.herdr_pane_id
            || pane.herdr_terminal_id != birth.herdr_route.herdr_terminal_id
        {
            return Ok(false);
        }
        let id = &birth.flow_id.0;
        let Some(mut owner) = self.stored_metaflow(&record.address)? else {
            return Ok(false);
        };
        let Some(mut flow) = self.flow(id)? else {
            return Ok(false);
        };
        if self.restart_target(id)?.as_ref() != Some(&owner.metaflow)
            || self.down(&record.address)?.is_some()
            || flow.session_id_option.as_ref().map(|session| &session.0)
                != Some(&record.native_session_id.0)
            || !(flow.flow_lifecycle.is_live() || flow.flow_lifecycle == FlowLifecycle::Exited)
        {
            return Ok(false);
        }
        let asleep = owner.metaflow.state == flow_ethos::State::Asleep;
        if asleep
            && (observed == Some(SeatStanding::Ended)
                || (flow.flow_lifecycle != FlowLifecycle::Exited
                    && !matches!(
                        self.current_seat(id)?,
                        CurrentSeatRead::Known(row) if row.seat_standing == SeatStanding::Ended
                    )))
        {
            return Ok(false);
        }
        let route = FlowHerdrRouteRecord {
            flow_id: birth.flow_id.clone(),
            herdr_route: birth.herdr_route.clone(),
        };
        let mut commit = self
            .engine
            .begin_atomic_commit()
            .retract(self.restarts, RecordKey::new(birth.flow_id.clone().0));
        if flow.flow_lifecycle == FlowLifecycle::Exited {
            flow.flow_lifecycle = FlowLifecycle::Active;
            commit = commit.mutate(self.flows, flow);
        }
        if asleep {
            // Change who receives only with a verified new birth. Keep
            // the queue and every other flow in Past.
            owner.metaflow.past.0.retain(|past| past != &birth.flow_id);
            owner.metaflow.state = flow_ethos::State::Awake(birth.flow_id.clone());
            commit = self
                .reaps_reassigned(
                    &record.address,
                    Some(&birth.flow_id),
                    commit.mutate(self.metaflows, owner),
                )?
                .commit;
        }
        if let Some(order) = self.ordered_replacement(&record.address)?
            && order.replacement_order == ReplacementOrder::Restart
            && order.predecessor.0 == *id
        {
            // An older Restart queued against the vanished harness is now
            // fulfilled; do not let its order close the new seat again.
            commit = commit.retract(self.ordered_replacements, order.record_key());
        }
        // This verified birth, not an ordinary report, can supersede the
        // predecessor's terminal state. No source answer clears stale state.
        let commit = match observed {
            Some(standing) => {
                let commit = self.stage_observation_audit(
                    commit,
                    crate::generated::overriding::Seat {
                        flow_id: birth.flow_id.clone(),
                        address: record.address.clone(),
                    },
                    &standing,
                )?;
                self.stage_current_event(commit, id, SeatEvent::NewIncarnation(standing))?
            }
            None if self.seat_record(id)?.is_some() => {
                commit.retract(self.current_seats, RecordKey::new(id))
            }
            None => commit,
        };
        let commit = match self.herdr_route(&birth.flow_id.0)? {
            Some(_) => commit.mutate(self.herdr_routes, route),
            None => commit.assert(self.herdr_routes, route),
        };
        let commit = match self.seat_birth(&birth.flow_id.0)? {
            Some(_) => commit.mutate(self.seat_births, birth),
            None => commit.assert(self.seat_births, birth),
        };
        self.engine.commit_atomic(commit)?;
        self.launch_changes.announce();
        Ok(true)
    }

    fn seat_birth(&self, flow_id: &str) -> Result<Option<SeatBirth>, StoreError> {
        let records = self
            .engine
            .match_records(QueryPlan::key(self.seat_births, RecordKey::new(flow_id)))?
            .records()
            .to_vec();
        match records.as_slice() {
            [] => Ok(None),
            [birth] => Ok(Some(birth.clone())),
            _ => Err(StoreError::StateInvariant),
        }
    }

    fn restart_retracted(
        &self,
        flow_id: &str,
        commit: AtomicCommit,
    ) -> Result<AtomicCommit, StoreError> {
        Ok(match self.restart_record(flow_id)? {
            Some(_) => commit.retract(self.restarts, RecordKey::new(flow_id)),
            None => commit,
        })
    }
}
