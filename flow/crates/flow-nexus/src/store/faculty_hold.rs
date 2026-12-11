//! A launched seat's hold on its Faculty. A launch takes the Faculty its
//! profile names in the write that acknowledges the seat's witnessed native
//! binding, before its first prompt is typed, so the seat is identified
//! from its first tool call. Until the launch is confirmed the taking is a
//! hold: the row keeps the metaflow as the launch found it. Confirmation
//! keeps the Faculty and drops the hold; a launch refused, or a flow that
//! ends before it was confirmed, gives the Faculty back, the metaflow
//! returning to what the hold kept (absent when there was none) with any
//! request queued meanwhile still queued.
//!
//! A hold behind a flow that ended without giving it back, as an older
//! Nexus could leave it, is given back by the next Start at its Faculty.
//!
//! A confirmed flow that ends (Stopped, Retired or Exited) while its
//! metaflow is Awake as it puts the metaflow to sleep in the same write,
//! the flow joining Past: a faculty never dies, its flows are turned off.

use super::metaflow::{FacultyTaking, SleepsMetaflows, TakesLaunchFaculty, WritesTakenFaculty};
use super::writer_version::StampsWrites as _;
use super::{
    FlowStore, ManagesMetaflowState, MetaflowState, ReadsFlowMemory, StoreError, StoredMetaflow,
};
pub(crate) use crate::generated::memory::FacultyHold;
use flow_ethos::Metaflow;
use sema_engine::{
    AtomicCommit, EngineRecord, FamilyName, MemoryDefinition, MemoryVersion, QueryPlan, RecordKey,
    SchemaHash, TableDescriptor, TableName,
};
use signal_flow::{Faculty, LaunchProfile, StartRejection};

pub(super) const FACULTY_HOLD_TABLE_NAME: TableName = TableName::new("flow_nexus_address_holds");
pub(super) const FACULTY_HOLD_FAMILY: &str = "flow-nexus-address-hold";
pub(super) const FACULTY_HOLD_SCHEMA: &str = "flow-nexus-address-hold-v10";

impl EngineRecord for FacultyHold {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.flow_id.0.clone())
    }
}

impl MemoryDefinition for FacultyHold {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(10)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(FACULTY_HOLD_SCHEMA)
    }
}

pub(super) trait DescribesFacultyHoldTable {
    fn descriptor() -> TableDescriptor<FacultyHold>;
}

impl DescribesFacultyHoldTable for FacultyHold {
    fn descriptor() -> TableDescriptor<FacultyHold> {
        TableDescriptor::new(
            FACULTY_HOLD_TABLE_NAME,
            FamilyName::new(FACULTY_HOLD_FAMILY),
            FacultyHold::schema_hash(),
        )
    }
}

/// The writes that take, keep and give back a launch's Faculty. Each adds
/// to an atomic commit the caller writes with the change it belongs to.
pub(crate) trait HoldsLaunchFaculty {
    /// Takes the profile's Faculty as `flow_id` and holds it, under the
    /// rules a launch takes its Faculty by; the rejection when it cannot.
    fn held(
        &self,
        profile: &LaunchProfile,
        flow_id: &str,
        commit: AtomicCommit,
    ) -> Result<Result<AtomicCommit, StartRejection>, StoreError>;
    /// The launch of `flow_id` is confirmed: the Faculty stays taken and
    /// the hold goes.
    fn kept(&self, flow_id: &str, commit: AtomicCommit) -> Result<AtomicCommit, StoreError>;
    /// The launch of `flow_id` came to nothing: a metaflow still Awake as
    /// it returns to what the hold found, keeping its queue, and the hold
    /// goes. Without a hold nothing is written.
    fn given_back(&self, flow_id: &str, commit: AtomicCommit) -> Result<AtomicCommit, StoreError>;
    /// `flow_id` ended: its hold is given back when it has one; otherwise a
    /// metaflow Awake as it is recorded Asleep, the flow joining Past, and
    /// every lock that metaflow holds as a sender is retracted, so a
    /// recipient is never held by a sender that has ended. In that same
    /// commit every pending reap the ended flow owed at the Faculty is
    /// reassigned to the Faculty (`reaps_reassigned`): a row whose pane
    /// was witnessed gone is finished, one whose pane step is owed is held
    /// by the Faculty, with no Herdr call. A flow that only held the
    /// Faculty, or is Awake nowhere, owns no reap and reassigns none.
    fn ended_at_faculty(
        &self,
        flow_id: &str,
        commit: AtomicCommit,
    ) -> Result<AtomicCommit, StoreError>;
    /// Retracts every lock the metaflow at `sender` holds as a sender.
    fn sender_locks_released(
        &self,
        sender: &Faculty,
        commit: AtomicCommit,
    ) -> Result<AtomicCommit, StoreError>;
    /// The hold `flow_id` has, if any.
    fn faculty_hold(&self, flow_id: &str) -> Result<Option<FacultyHold>, StoreError>;
    /// Gives back, each in its own write, every hold on `faculty` whose
    /// flow has ended or was never registered, as an older Nexus that did
    /// not give a hold back with its flow's end left it; the flows whose
    /// holds were given back.
    fn give_back_ended_holds(&self, faculty: &Faculty) -> Result<Vec<String>, StoreError>;
}

impl HoldsLaunchFaculty for FlowStore {
    fn held(
        &self,
        profile: &LaunchProfile,
        flow_id: &str,
        commit: AtomicCommit,
    ) -> Result<Result<AtomicCommit, StartRejection>, StoreError> {
        if self.faculty_hold(flow_id)?.is_some() {
            return Ok(Ok(commit));
        }
        let taken = match self.faculty_taking(
            &profile.faculty,
            flow_id,
            profile
                .flow_id_option
                .as_ref()
                .map(|value| value.0.as_str()),
            0,
        )? {
            FacultyTaking::Takes(taken) => taken,
            FacultyTaking::Refused(rejection) => return Ok(Err(rejection)),
        };
        let found = self
            .stored_metaflow(&profile.faculty)?
            .map(|stored| stored.metaflow);
        let hold = FacultyHold {
            flow_id: flow_ethos::FlowId(flow_id.to_owned()),
            faculty: profile.faculty.clone(),
            metaflow_option: found,
        };
        Ok(Ok(taken
            .written(self, commit)
            .assert(self.faculty_holds, hold)))
    }

    fn kept(&self, flow_id: &str, commit: AtomicCommit) -> Result<AtomicCommit, StoreError> {
        use super::successor::OwesSuccessors;
        // A confirmed flow is the successor its Faculty was owed, if any.
        Ok(match self.faculty_hold(flow_id)? {
            Some(hold) => self.successor_given(
                &hold.faculty,
                commit.retract(self.faculty_holds, RecordKey::new(flow_id)),
            )?,
            None => commit,
        })
    }

    fn given_back(&self, flow_id: &str, commit: AtomicCommit) -> Result<AtomicCommit, StoreError> {
        let Some(hold) = self.faculty_hold(flow_id)? else {
            return Ok(commit);
        };
        let commit = commit.retract(self.faculty_holds, RecordKey::new(flow_id));
        let Some(current) = self.stored_metaflow(&hold.faculty)? else {
            return Ok(commit);
        };
        // A metaflow another binding or an End changed since is left as it is.
        if current.metaflow.state != MetaflowState::Awake(flow_ethos::FlowId(flow_id.to_owned())) {
            return Ok(commit);
        }
        #[cfg(test)]
        crate::test_faults::PausesRefusalHandback::await_refusal_handback(&self.faults);
        let queue = current.metaflow.queue;
        Ok(match hold.metaflow_option {
            Some(found) => commit.mutate(
                self.metaflows,
                StoredMetaflow {
                    metaflow: Metaflow { queue, ..found },
                },
            ),
            None if queue.0.is_empty() => commit.retract(
                self.metaflows,
                RecordKey::new(FlowStore::faculty_record_key(&hold.faculty)),
            ),
            None => commit.mutate(
                self.metaflows,
                StoredMetaflow {
                    metaflow: Metaflow {
                        faculty: hold.faculty,
                        state: MetaflowState::Asleep,
                        past: flow_ethos::Past(vec![]),
                        queue,
                    },
                },
            ),
        })
    }

    fn ended_at_faculty(
        &self,
        flow_id: &str,
        commit: AtomicCommit,
    ) -> Result<AtomicCommit, StoreError> {
        if self.faculty_hold(flow_id)?.is_some() {
            return self.given_back(flow_id, commit);
        }
        let Some(mut metaflow) = self.metaflow_awake_as(flow_id)? else {
            return Ok(commit);
        };
        let faculty = metaflow.faculty.clone();
        metaflow.state = MetaflowState::Asleep;
        metaflow.past.0.retain(|past| past.0 != flow_id);
        metaflow.past.0.push(flow_ethos::FlowId(flow_id.to_owned()));
        let commit = commit.mutate(self.metaflows, StoredMetaflow { metaflow });
        // This commit puts the Faculty to sleep: what the ended flow owed
        // there is reassigned in it, to the Faculty, read now under the
        // caller's dispatch-gate hold.
        use super::pending_reap::ReassignsPendingReaps;
        let commit = self.reaps_reassigned(&faculty, None, commit)?.commit;
        self.sender_locks_released(&faculty, commit)
    }

    fn sender_locks_released(
        &self,
        sender: &Faculty,
        commit: AtomicCommit,
    ) -> Result<AtomicCommit, StoreError> {
        let held = self
            .engine
            .match_records(QueryPlan::all(self.metaflow_locks))?
            .records()
            .iter()
            .filter(|row| &row.lock.first_faculty == sender)
            .map(|row| row.lock.second_faculty.clone())
            .collect::<Vec<_>>();
        Ok(held.into_iter().fold(commit, |commit, recipient| {
            commit.retract(
                self.metaflow_locks,
                RecordKey::new(FlowStore::faculty_record_key(&recipient)),
            )
        }))
    }

    fn faculty_hold(&self, flow_id: &str) -> Result<Option<FacultyHold>, StoreError> {
        let records = self
            .engine
            .match_records(QueryPlan::key(self.faculty_holds, RecordKey::new(flow_id)))?
            .records()
            .to_vec();
        match records.as_slice() {
            [] => Ok(None),
            [hold] => Ok(Some(hold.clone())),
            _ => Err(StoreError::StateInvariant),
        }
    }

    fn give_back_ended_holds(&self, faculty: &Faculty) -> Result<Vec<String>, StoreError> {
        let holds = self
            .engine
            .match_records(QueryPlan::all(self.faculty_holds))?
            .records()
            .to_vec();
        let mut given = Vec::new();
        for hold in holds {
            if &hold.faculty != faculty || self.flow_is_live(&hold.flow_id.0)? {
                continue;
            }
            let commit = self.given_back(&hold.flow_id.0, self.engine.begin_atomic_commit())?;
            self.engine.commit_atomic(commit)?;
            given.push(hold.flow_id.0);
        }
        Ok(given)
    }
}

/// Writes a hold and its Awake metaflow as an older Nexus left them behind
/// a flow it then ended without giving the Faculty back.
#[cfg(test)]
pub(crate) trait LeavesStaleHold {
    fn leave_stale_hold(&self, flow_id: &str, faculty: &Faculty);
}

#[cfg(test)]
impl LeavesStaleHold for FlowStore {
    fn leave_stale_hold(&self, flow_id: &str, faculty: &Faculty) {
        let commit = self
            .engine
            .begin_atomic_commit()
            .assert(
                self.metaflows,
                StoredMetaflow {
                    metaflow: Metaflow {
                        faculty: faculty.clone(),
                        state: MetaflowState::Awake(flow_ethos::FlowId(flow_id.to_owned())),
                        past: flow_ethos::Past(vec![]),
                        queue: flow_ethos::Queue(vec![]),
                    },
                },
            )
            .assert(
                self.faculty_holds,
                FacultyHold {
                    flow_id: flow_ethos::FlowId(flow_id.to_owned()),
                    faculty: faculty.clone(),
                    metaflow_option: None,
                },
            );
        self.engine
            .commit_atomic(commit)
            .expect("stale hold written");
    }
}
