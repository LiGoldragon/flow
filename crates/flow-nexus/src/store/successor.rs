//! Successors of running seats. A replacement records the intent before
//! starting its successor and consumes it when the successor confirms.
//! An ended seat owes no new launch. Historical Exit intents remain
//! decodable but grant no Start authority.

use super::current_seat::{RecordsCurrentSeats, SeatDecision};
use super::down::ChecksDownCustody;
use super::fresh_launch::TracksFreshLaunches;
use super::logical_delivery::StagesDownQueue;
use super::metaflow::SleepsMetaflows;
use super::queue_delivery::{AccountsQueueDelivery, QueueDeliveryPhase};
use super::writer_version::StampsWrites as _;
use super::{AnnouncesLaunchChanges, FlowStore, ManagesMetaflowState, ReadsFlowMemory, StoreError};
use crate::generated::memory::SeatStanding;
pub(crate) use crate::generated::memory::{SuccessionCause, SuccessorIntent};
use meta_signal_flow::Continuity;
use sema_engine::{
    AtomicCommit, EngineRecord, FamilyName, MemoryDefinition, MemoryVersion, QueryPlan, RecordKey,
    SchemaHash, TableDescriptor, TableName,
};
use signal_flow::{Address, Metaflow};

pub(super) const SUCCESSOR_INTENT_TABLE_NAME: TableName =
    TableName::new("flow_nexus_successor_intents");
pub(super) const SUCCESSOR_INTENT_FAMILY: &str = "flow-nexus-successor-intent";
pub(super) const SUCCESSOR_INTENT_SCHEMA: &str = "flow-nexus-successor-intent-v5";

impl EngineRecord for SuccessorIntent {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(FlowStore::address_record_key(&self.address))
    }
}

impl MemoryDefinition for SuccessorIntent {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(5)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(SUCCESSOR_INTENT_SCHEMA)
    }
}

pub(super) trait DescribesSuccessorIntentTable {
    fn descriptor() -> TableDescriptor<SuccessorIntent>;
}

impl DescribesSuccessorIntentTable for SuccessorIntent {
    fn descriptor() -> TableDescriptor<SuccessorIntent> {
        TableDescriptor::new(
            SUCCESSOR_INTENT_TABLE_NAME,
            FamilyName::new(SUCCESSOR_INTENT_FAMILY),
            SchemaHash::for_label(SUCCESSOR_INTENT_SCHEMA),
        )
        .with_predecessor::<super::successor_upgrade::SuccessorIntentV3>()
        .with_predecessor::<super::successor_upgrade::SuccessorIntentV4>()
    }
}

/// How a metaflow continues, as its declaration names it; a metaflow no
/// declaration names is maintained: no declaration authorizes closing an
/// existing manually registered or adopted seat as OneShot.
pub(crate) trait ReadsContinuity {
    fn continuity(&self, address: &Address) -> Result<Continuity, StoreError>;
}

impl ReadsContinuity for FlowStore {
    fn continuity(&self, address: &Address) -> Result<Continuity, StoreError> {
        use super::metaflow_declaration::ReadsMetaflowDeclarations;
        Ok(self
            .metaflow_declaration(address)?
            .map(|declared| declared.continuity)
            .unwrap_or(Continuity::Maintained))
    }
}

pub(crate) trait OwesSuccessors {
    /// The successor owed to the metaflow at `address`, if any.
    fn successor_intent(&self, address: &Address) -> Result<Option<SuccessorIntent>, StoreError>;
    /// Every successor owed.
    fn successor_intents(&self) -> Result<Vec<SuccessorIntent>, StoreError>;
    /// Queue work that still needs its successor fence. Callers holding the
    /// seat transition gate only read it; disposition takes the queue gate
    /// separately.
    fn has_successor_queue_work(&self, address: &Address) -> Result<bool, StoreError>;
    /// Whether queue custody prevents a fresh launch at this address.
    fn successor_queue_fenced(&self, intent: &SuccessorIntent) -> Result<bool, StoreError>;
    /// Records the successor owed, in its own write; an intent already
    /// recorded for the Address is replaced.
    fn owe_successor(&self, intent: SuccessorIntent) -> Result<(), StoreError>;
    /// Adds the intent to a commit that ends its predecessor.
    fn owing_successor(
        &self,
        intent: SuccessorIntent,
        commit: AtomicCommit,
    ) -> Result<AtomicCommit, StoreError>;
    /// Adds the retraction of the intent at `address`, if one is recorded,
    /// to a commit in which a flow takes the Address.
    fn successor_given(
        &self,
        address: &Address,
        commit: AtomicCommit,
    ) -> Result<AtomicCommit, StoreError>;
    /// Settle eligible work and relinquish superseded custody only for the
    /// exact intent. The caller must already have proved launch custody clear.
    fn settle_successor_queue(&self, intent: &SuccessorIntent) -> Result<(), StoreError>;
    /// Takeover may unlink exact undeclared custody but not dispose of work.
    fn forget_successor_without_work(&self, intent: &SuccessorIntent) -> Result<(), StoreError>;
}

enum SuccessorQueue {
    Unfenced,
    Down,
    Unproven,
}

trait StagesSuccessorQueue {
    fn unsettled_successor_deliveries(&self, address: &Address) -> Result<bool, StoreError>;
    fn successor_queue_work(
        &self,
        address: &Address,
        metaflow: Option<&Metaflow>,
    ) -> Result<bool, StoreError>;
    fn classify_successor_queue(
        &self,
        intent: &SuccessorIntent,
        metaflow: Option<&Metaflow>,
    ) -> Result<SuccessorQueue, StoreError>;
    fn stage_forget_exact_successor(
        &self,
        intent: &SuccessorIntent,
        commit: AtomicCommit,
    ) -> AtomicCommit;
}

impl StagesSuccessorQueue for FlowStore {
    fn unsettled_successor_deliveries(&self, address: &Address) -> Result<bool, StoreError> {
        Ok(self.unsettled_deliveries(address)?.iter().any(|attempt| {
            matches!(
                attempt.queue_delivery_phase,
                QueueDeliveryPhase::Prepared
                    | QueueDeliveryPhase::Uncertain(_)
                    | QueueDeliveryPhase::ReceiptRecorded(_)
                    | QueueDeliveryPhase::Absent(_)
            )
        }))
    }

    fn successor_queue_work(
        &self,
        address: &Address,
        metaflow: Option<&Metaflow>,
    ) -> Result<bool, StoreError> {
        Ok(metaflow.is_some_and(|flow| !flow.queue.0.is_empty())
            || self.fresh_cohort(address)?.is_some()
            || self.unsettled_successor_deliveries(address)?)
    }

    fn classify_successor_queue(
        &self,
        intent: &SuccessorIntent,
        metaflow: Option<&Metaflow>,
    ) -> Result<SuccessorQueue, StoreError> {
        if intent.succession_cause == SuccessionCause::Exit
            || !self.successor_queue_work(&intent.address, metaflow)?
        {
            return Ok(SuccessorQueue::Unfenced);
        }
        let Some(metaflow) = metaflow else {
            return Ok(SuccessorQueue::Unproven);
        };
        Ok(match &metaflow.state {
            flow_ethos::State::Asleep => {
                if metaflow
                    .past
                    .0
                    .last()
                    .is_some_and(|id| id.0 == intent.predecessor.0)
                {
                    SuccessorQueue::Down
                } else {
                    SuccessorQueue::Unproven
                }
            }
            flow_ethos::State::Awake(id)
                if id.0 == intent.predecessor.0
                    && matches!(
                        self.seat_decision(&id.0)?,
                        SeatDecision::Observed(SeatStanding::Ended)
                    ) =>
            {
                SuccessorQueue::Down
            }
            flow_ethos::State::Awake(_) => SuccessorQueue::Unfenced,
        })
    }

    fn stage_forget_exact_successor(
        &self,
        intent: &SuccessorIntent,
        commit: AtomicCommit,
    ) -> AtomicCommit {
        commit.retract(self.successor_intents, intent.record_key())
    }
}

impl OwesSuccessors for FlowStore {
    fn successor_intent(&self, address: &Address) -> Result<Option<SuccessorIntent>, StoreError> {
        let records = self
            .engine
            .match_records(QueryPlan::key(
                self.successor_intents,
                RecordKey::new(FlowStore::address_record_key(address)),
            ))?
            .records()
            .to_vec();
        match records.as_slice() {
            [] => Ok(None),
            [intent] => Ok(Some(intent.clone())),
            _ => Err(StoreError::StateInvariant),
        }
    }

    fn successor_intents(&self) -> Result<Vec<SuccessorIntent>, StoreError> {
        Ok(self
            .engine
            .match_records(QueryPlan::all(self.successor_intents))?
            .records()
            .to_vec())
    }

    fn has_successor_queue_work(&self, address: &Address) -> Result<bool, StoreError> {
        self.successor_queue_work(address, self.metaflow(address)?.as_ref())
    }

    fn successor_queue_fenced(&self, intent: &SuccessorIntent) -> Result<bool, StoreError> {
        Ok(!matches!(
            self.classify_successor_queue(intent, self.metaflow(&intent.address)?.as_ref())?,
            SuccessorQueue::Unfenced
        ))
    }

    fn owe_successor(&self, intent: SuccessorIntent) -> Result<(), StoreError> {
        let commit = self.owing_successor(intent, self.engine.begin_atomic_commit())?;
        self.engine.commit_atomic(commit)?;
        Ok(())
    }

    fn owing_successor(
        &self,
        intent: SuccessorIntent,
        commit: AtomicCommit,
    ) -> Result<AtomicCommit, StoreError> {
        Ok(match self.successor_intent(&intent.address)? {
            Some(_) => commit.mutate(self.successor_intents, intent),
            None => commit.assert(self.successor_intents, intent),
        })
    }

    fn successor_given(
        &self,
        address: &Address,
        commit: AtomicCommit,
    ) -> Result<AtomicCommit, StoreError> {
        Ok(match self.successor_intent(address)? {
            Some(_) => commit.retract(
                self.successor_intents,
                RecordKey::new(FlowStore::address_record_key(address)),
            ),
            None => commit,
        })
    }

    fn settle_successor_queue(&self, intent: &SuccessorIntent) -> Result<(), StoreError> {
        let _queue = self
            .logical_deliveries
            .write_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let _state = self
            .transitions_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let address = &intent.address;
        if self.successor_intent(address)?.as_ref() != Some(intent)
            || self.implicit_start_at(address)?.is_some()
        {
            return Ok(());
        }
        let mut stored = self.stored_metaflow(address)?;
        let mut commit = self.engine.begin_atomic_commit();
        let mut queue_changed = false;
        match self.classify_successor_queue(intent, stored.as_ref().map(|row| &row.metaflow))? {
            SuccessorQueue::Unproven => return Ok(()),
            SuccessorQueue::Unfenced => {
                commit = self.stage_forget_exact_successor(intent, commit);
            }
            SuccessorQueue::Down => {
                if self.fresh_cohort(address)?.is_some() {
                    return Ok(());
                }
                let mut stored = stored.take().ok_or(StoreError::StateInvariant)?;
                let (staged, cleared) = self.stage_down_queue(address, &mut stored, commit)?;
                queue_changed = staged.operation_count() != 0;
                commit = if queue_changed {
                    staged.mutate(self.metaflows, stored)
                } else {
                    staged
                };
                if cleared && !self.unsettled_successor_deliveries(address)? {
                    commit = self.stage_forget_exact_successor(intent, commit);
                }
            }
        }
        if commit.operation_count() != 0 {
            self.engine.commit_atomic(commit)?;
            if queue_changed {
                self.launch_changes.announce();
            }
        }
        Ok(())
    }

    fn forget_successor_without_work(&self, intent: &SuccessorIntent) -> Result<(), StoreError> {
        let _queue = self
            .logical_deliveries
            .write_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let _state = self
            .transitions_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if self.successor_intent(&intent.address)?.as_ref() == Some(intent)
            && !self.has_successor_queue_work(&intent.address)?
        {
            let commit =
                self.stage_forget_exact_successor(intent, self.engine.begin_atomic_commit());
            self.engine.commit_atomic(commit)?;
        }
        Ok(())
    }
}
