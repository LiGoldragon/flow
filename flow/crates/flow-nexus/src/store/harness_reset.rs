//! A flow's HarnessReset under way, and the seat a restart bound.
//!
//! The HarnessResetRecord is the restart's durable lock on the flow's Address:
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

use super::current_seat::{RecordsCurrentSeats, SeatEvent};
use super::transitions::StagesObservationAudit;
use super::writer_version::StampsWrites as _;
use super::{AnnouncesLaunchChanges, FlowHerdrRouteRecord, FlowStore, ReadsFlowStore, StoreError};
pub(crate) use crate::generated::memory::StoredHarnessReset;
use crate::generated::memory::{SeatBirth, SeatStanding};
use crate::harness_reset::RoutesCreatedPane;
use meta_signal_flow::{HarnessResetPhase, HarnessResetRecord};
use sema_engine::{
    AtomicCommit, EngineRecord, FamilyName, MemoryDefinition, MemoryVersion, QueryPlan, RecordKey,
    SchemaHash, TableDescriptor, TableName,
};
use signal_flow::Address;

pub(super) const RESTART_TABLE_NAME: TableName = TableName::new("flow_nexus_restarts");
pub(super) const RESTART_FAMILY: &str = "flow-nexus-restart";
pub(super) const RESTART_SCHEMA: &str = "flow-nexus-restart-v1";
pub(super) const SEAT_BIRTH_TABLE_NAME: TableName = TableName::new("flow_nexus_seat_births");
pub(super) const SEAT_BIRTH_FAMILY: &str = "flow-nexus-seat-birth";
pub(super) const SEAT_BIRTH_SCHEMA: &str = "flow-nexus-seat-birth-v1";

impl EngineRecord for StoredHarnessReset {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.harness_reset_record.flow_id.clone().0)
    }
}

impl MemoryDefinition for StoredHarnessReset {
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

pub(super) trait DescribesHarnessResetTables {
    fn harness_reset_descriptor() -> TableDescriptor<StoredHarnessReset>;
    fn seat_birth_descriptor() -> TableDescriptor<SeatBirth>;
}

impl DescribesHarnessResetTables for FlowStore {
    fn harness_reset_descriptor() -> TableDescriptor<StoredHarnessReset> {
        TableDescriptor::new(
            RESTART_TABLE_NAME,
            FamilyName::new(RESTART_FAMILY),
            StoredHarnessReset::schema_hash(),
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

/// The restart records and seat births Flow keeps.
pub(crate) trait RecordsHarnessResets {
    /// The restart of `flow_id` under way, if any.
    fn harness_reset_record(&self, flow_id: &str)
    -> Result<Option<HarnessResetRecord>, StoreError>;
    /// The restart under way of a flow at `address`, if any.
    fn harness_reset_at(&self, address: &Address)
    -> Result<Option<HarnessResetRecord>, StoreError>;
    /// Every restart under way.
    fn harness_reset_records(&self) -> Result<Vec<HarnessResetRecord>, StoreError>;
    /// Writes the record whole, as its phase now stands.
    fn record_harness_reset(&self, record: HarnessResetRecord) -> Result<(), StoreError>;
    /// Binds the resumed seat in one write: the flow's route becomes the
    /// birth's, the birth is kept, and the restart record is removed. A
    /// moved seat whose exit left it Exited, its Address Asleep with it as
    /// the last flow, is Active and Awake again in the same write. False,
    /// writing nothing, unless the record is Spawning in the birth's pane
    /// or an earlier observer left that exact pane Interrupted.
    fn rebind_after_harness_reset(
        &self,
        expected: &HarnessResetRecord,
        birth: SeatBirth,
        observed: Option<SeatStanding>,
    ) -> Result<bool, StoreError>;
    /// The seat a restart bound for `flow_id`, if one did.
    fn seat_birth(&self, flow_id: &str) -> Result<Option<SeatBirth>, StoreError>;
    /// Adds the removal of `flow_id`'s restart record, when it has one, to
    /// `commit`: a retired flow holds its Address no longer.
    fn harness_reset_retracted(
        &self,
        flow_id: &str,
        commit: AtomicCommit,
    ) -> Result<AtomicCommit, StoreError>;
}

impl RecordsHarnessResets for FlowStore {
    fn harness_reset_record(
        &self,
        flow_id: &str,
    ) -> Result<Option<HarnessResetRecord>, StoreError> {
        let records = self
            .engine
            .match_records(QueryPlan::key(self.harness_resets, RecordKey::new(flow_id)))?
            .records()
            .to_vec();
        match records.as_slice() {
            [] => Ok(None),
            [stored] => Ok(Some(stored.harness_reset_record.clone())),
            _ => Err(StoreError::StateInvariant),
        }
    }

    fn harness_reset_at(
        &self,
        address: &Address,
    ) -> Result<Option<HarnessResetRecord>, StoreError> {
        Ok(self
            .harness_reset_records()?
            .into_iter()
            .find(|record| &record.address == address))
    }

    fn harness_reset_records(&self) -> Result<Vec<HarnessResetRecord>, StoreError> {
        Ok(self
            .engine
            .match_records(QueryPlan::all(self.harness_resets))?
            .records()
            .iter()
            .map(|stored| stored.harness_reset_record.clone())
            .collect())
    }

    fn record_harness_reset(&self, record: HarnessResetRecord) -> Result<(), StoreError> {
        let _state = self
            .transitions_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let exists = self.harness_reset_record(&record.flow_id.0)?.is_some();
        let stored = StoredHarnessReset {
            harness_reset_record: record,
        };
        let commit = self.engine.begin_atomic_commit();
        let commit = if exists {
            commit.mutate(self.harness_resets, stored)
        } else {
            commit.assert(self.harness_resets, stored)
        };
        self.engine.commit_atomic(commit)?;
        self.launch_changes.announce();
        Ok(())
    }

    fn rebind_after_harness_reset(
        &self,
        expected: &HarnessResetRecord,
        birth: SeatBirth,
        observed: Option<SeatStanding>,
    ) -> Result<bool, StoreError> {
        let _gate = self
            .transitions_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let Some(record) = self.harness_reset_record(&birth.flow_id.0)? else {
            return Ok(false);
        };
        let pane = match &record.harness_reset_phase {
            HarnessResetPhase::Spawning(pane) => pane,
            HarnessResetPhase::Interrupted(Some(pane))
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
        let route = FlowHerdrRouteRecord {
            flow_id: birth.flow_id.clone(),
            herdr_route: birth.herdr_route.clone(),
        };
        let commit = self
            .engine
            .begin_atomic_commit()
            .retract(self.harness_resets, RecordKey::new(birth.flow_id.clone().0));
        // This verified birth, not an ordinary report, can supersede the
        // predecessor's terminal state. No source answer clears stale state.
        let id = &birth.flow_id.0;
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
        let commit = self.revived(&record, commit)?;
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

    fn harness_reset_retracted(
        &self,
        flow_id: &str,
        commit: AtomicCommit,
    ) -> Result<AtomicCommit, StoreError> {
        Ok(match self.harness_reset_record(flow_id)? {
            Some(_) => commit.retract(self.harness_resets, RecordKey::new(flow_id)),
            None => commit,
        })
    }
}

/// The seat a moved restart binds, Active and Awake again.
trait RevivesMovedSeat {
    /// Stages, into `commit`, the flow's lifecycle Active when its exit was
    /// recorded, and its Address Awake as it when the Address sleeps with it
    /// as its last flow; anything else is left as it stands.
    fn revived(
        &self,
        record: &HarnessResetRecord,
        commit: AtomicCommit,
    ) -> Result<AtomicCommit, StoreError>;
}

impl RevivesMovedSeat for FlowStore {
    fn revived(
        &self,
        record: &HarnessResetRecord,
        commit: AtomicCommit,
    ) -> Result<AtomicCommit, StoreError> {
        use super::{ManagesMetaflowState, MetaflowState, StoredMetaflow};
        use signal_flow::FlowLifecycle;
        let commit = match self.flow(&record.flow_id.0)? {
            Some(mut flow) if flow.flow_lifecycle == FlowLifecycle::Exited => {
                flow.flow_lifecycle = FlowLifecycle::Active;
                commit.mutate(self.flows, flow)
            }
            _ => commit,
        };
        Ok(match self.stored_metaflow(&record.address)? {
            Some(StoredMetaflow { mut metaflow })
                if metaflow.state == MetaflowState::Asleep
                    && metaflow.past.0.last() == Some(&record.flow_id) =>
            {
                metaflow.past.0.retain(|past| past != &record.flow_id);
                metaflow.state = MetaflowState::Awake(record.flow_id.clone());
                commit.mutate(self.metaflows, StoredMetaflow { metaflow })
            }
            _ => commit,
        })
    }
}
