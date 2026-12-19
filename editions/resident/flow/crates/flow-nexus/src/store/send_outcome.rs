//! Durable, countable answers to ordinary Send queries.

use super::writer_version::StampsWrites as _;
use super::*;
pub(crate) use crate::generated::memory::StoredSendOutcome;
pub(crate) use crate::generated::memory::{NextId, SendOutcomeCounter};
use meta_signal_flow::{OrdinarySendOutcome, SendOutcomeRecord};
use signal_flow::{Address, PrivateSendResponse, Process, SentBy};

pub(super) const COUNTER_FAMILY: &str = "flow-nexus-send-outcome-counter";
pub(super) const COUNTER_SCHEMA: &str = "flow-nexus-send-outcome-counter-v1";
pub(super) const OUTCOME_FAMILY: &str = "flow-nexus-send-outcome";
pub(super) const OUTCOME_SCHEMA: &str = "flow-nexus-send-outcome-v11";

const COUNTER_KEY: &str = "counter";
const SEND_OUTCOME_COUNTER_TABLE_NAME: TableName =
    TableName::new("flow_nexus_send_outcome_counter");
pub(super) const SEND_OUTCOME_TABLE_NAME: TableName = TableName::new("flow_nexus_send_outcomes");

impl EngineRecord for SendOutcomeCounter {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(COUNTER_KEY)
    }
}

impl MemoryDefinition for SendOutcomeCounter {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(COUNTER_SCHEMA)
    }
}

impl EngineRecord for StoredSendOutcome {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.send_outcome_record.send_outcome_id.clone().0)
    }
}

impl MemoryDefinition for StoredSendOutcome {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(11)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(OUTCOME_SCHEMA)
    }
}

pub(crate) struct SendOutcomeTables {
    pub(super) counter: TableReference<SendOutcomeCounter>,
    pub(super) outcomes: TableReference<StoredSendOutcome>,
    write_gate: Mutex<()>,
}

pub(crate) struct SendOutcomeDescriptors {
    pub(crate) counter: TableDescriptor<SendOutcomeCounter>,
    pub(crate) outcomes: TableDescriptor<StoredSendOutcome>,
}

pub(crate) trait DeclaresSendOutcomeTables {
    fn descriptors() -> SendOutcomeDescriptors;
    fn register(
        engine: &mut Engine,
        descriptors: SendOutcomeDescriptors,
    ) -> Result<SendOutcomeTables, StoreError>;
}

impl DeclaresSendOutcomeTables for SendOutcomeTables {
    fn descriptors() -> SendOutcomeDescriptors {
        SendOutcomeDescriptors {
            counter: TableDescriptor::new(
                SEND_OUTCOME_COUNTER_TABLE_NAME,
                FamilyName::new(COUNTER_FAMILY),
                SendOutcomeCounter::schema_hash(),
            ),
            outcomes: TableDescriptor::new(
                SEND_OUTCOME_TABLE_NAME,
                FamilyName::new(OUTCOME_FAMILY),
                StoredSendOutcome::schema_hash(),
            )
            .with_predecessor::<super::delivery_cursor_upgrade::StoredSendOutcomeBeforeNoCursor>()
            .with_predecessor::<super::refusal_shape_upgrade::frozen::StoredSendOutcome092>(),
        }
    }

    fn register(
        engine: &mut Engine,
        descriptors: SendOutcomeDescriptors,
    ) -> Result<SendOutcomeTables, StoreError> {
        Ok(SendOutcomeTables {
            counter: engine.register_table(descriptors.counter)?,
            outcomes: engine.register_table(descriptors.outcomes)?,
            write_gate: Mutex::new(()),
        })
    }
}

pub(crate) trait RecordsSendOutcomes {
    fn record_send_outcome(
        &self,
        caller: Option<Process>,
        sender: SentBy,
        recipient: Option<Address>,
        request_digest: String,
        response: PrivateSendResponse,
    ) -> Result<SendOutcomeRecord, StoreError>;
    fn read_send_outcomes(&self) -> Result<Vec<SendOutcomeRecord>, StoreError>;
}

impl RecordsSendOutcomes for FlowStore {
    fn record_send_outcome(
        &self,
        caller: Option<Process>,
        sender: SentBy,
        recipient: Option<Address>,
        request_digest: String,
        response: PrivateSendResponse,
    ) -> Result<SendOutcomeRecord, StoreError> {
        let ordinary_send_outcome = match response {
            PrivateSendResponse::SendAccepted(acceptance) => {
                OrdinarySendOutcome::Accepted(acceptance)
            }
            PrivateSendResponse::Refused(refusal) => OrdinarySendOutcome::Refused(refusal),
            PrivateSendResponse::Sent(receipt) => OrdinarySendOutcome::Sent(receipt),
            PrivateSendResponse::Kept(request_id) => OrdinarySendOutcome::Kept(request_id),
            PrivateSendResponse::Failed(failure) => OrdinarySendOutcome::Failed(failure),
            PrivateSendResponse::Down(_) => return Err(StoreError::StateInvariant),
        };
        let _write = self
            .send_outcomes
            .write_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let counters = self
            .engine
            .match_records(QueryPlan::key(
                self.send_outcomes.counter,
                RecordKey::new(COUNTER_KEY),
            ))?
            .records()
            .to_vec();
        let existing_counter = match counters.as_slice() {
            [] => None,
            [counter] => Some(counter.clone()),
            _ => return Err(StoreError::StateInvariant),
        };
        let record_number = existing_counter
            .as_ref()
            .map(|counter| counter.next_id.0)
            .unwrap_or(1);
        let next_counter = SendOutcomeCounter {
            next_id: NextId(
                record_number
                    .checked_add(1)
                    .ok_or(StoreError::StateInvariant)?,
            ),
        };
        let record = SendOutcomeRecord {
            send_outcome_id: meta_signal_flow::SendOutcomeId(format!(
                "send-outcome-{record_number:016x}"
            )),
            process_option: caller,
            sent_by: sender,
            address_option: recipient,
            request_digest: meta_signal_flow::RequestDigest(request_digest),
            ordinary_send_outcome,
        };
        let counter_mutation = self.engine.begin_atomic_commit();
        let counter_mutation = if existing_counter.is_some() {
            counter_mutation.mutate(self.send_outcomes.counter, next_counter)
        } else {
            counter_mutation.assert(self.send_outcomes.counter, next_counter)
        };
        self.engine.commit_atomic(counter_mutation.assert(
            self.send_outcomes.outcomes,
            StoredSendOutcome {
                send_outcome_record: record.clone(),
            },
        ))?;
        Ok(record)
    }

    fn read_send_outcomes(&self) -> Result<Vec<SendOutcomeRecord>, StoreError> {
        Ok(self
            .engine
            .match_records(QueryPlan::all(self.send_outcomes.outcomes))?
            .records()
            .iter()
            .map(|stored| stored.send_outcome_record.clone())
            .collect())
    }
}

/// The send outcome ids: a store that has allocated none begins at 1.
pub(crate) struct SendOutcomeIds<'store>(pub(crate) &'store FlowStore);

impl super::counters::CountsIds for SendOutcomeIds<'_> {
    fn hold_writes(&self) -> Option<std::sync::MutexGuard<'_, ()>> {
        Some(
            self.0
                .send_outcomes
                .write_gate
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()),
        )
    }

    fn id_counter(&self) -> Result<super::counters::IdCounter, StoreError> {
        let counters = self.0.engine.match_records(QueryPlan::key(
            self.0.send_outcomes.counter,
            RecordKey::new(COUNTER_KEY),
        ))?;
        match counters.records() {
            [] => Ok(super::counters::IdCounter {
                next: 1,
                written: false,
            }),
            [counter] => Ok(super::counters::IdCounter {
                next: counter.next_id.0,
                written: true,
            }),
            _ => Err(StoreError::StateInvariant),
        }
    }

    fn ids_recorded(&self) -> Result<bool, StoreError> {
        Ok(!self
            .0
            .engine
            .match_first_in_key_range(QueryPlan::first_in_key_range(
                self.0.send_outcomes.outcomes,
                sema_engine::KeyRange::new(None, None),
                sema_engine::KeyRangeLimit::new(1),
            ))?
            .records()
            .is_empty())
    }

    fn declare_next_id(
        &self,
        commit: sema_engine::AtomicCommit,
        counter: &super::counters::IdCounter,
        next: i64,
    ) -> Result<sema_engine::AtomicCommit, StoreError> {
        if next < 0 {
            return Err(StoreError::StateInvariant);
        }
        let row = SendOutcomeCounter {
            next_id: NextId(next),
        };
        Ok(if counter.written {
            commit.mutate(self.0.send_outcomes.counter, row)
        } else {
            commit.assert(self.0.send_outcomes.counter, row)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open_tables(engine: &mut Engine) -> Result<SendOutcomeTables, StoreError> {
        SendOutcomeTables::register(engine, SendOutcomeTables::descriptors())
    }

    #[test]
    fn send_outcome_counter_and_records_survive_reopen() {
        let fixture = tempfile::tempdir().expect("temporary store path");
        let store_path = fixture.path().join("outcomes.sema");
        let first = SendOutcomeRecord {
            send_outcome_id: meta_signal_flow::SendOutcomeId(
                "send-outcome-0000000000000001".into(),
            ),
            process_option: None,
            sent_by: SentBy::Unknown,
            address_option: None,
            request_digest: meta_signal_flow::RequestDigest("abc".into()),
            ordinary_send_outcome: OrdinarySendOutcome::Accepted(signal_flow::SendAcceptance {
                delivery_id: flow_ethos::DeliveryId(1),
                request_id: flow_ethos::RequestId("test".into()),
                delivery_state: signal_flow::DeliveryState::Queued,
            }),
        };
        {
            let descriptors = SendOutcomeTables::descriptors();
            let mut engine = Engine::open(
                EngineOpen::new(&store_path, SchemaVersion::new(1))
                    .with_family(&descriptors.counter)
                    .with_family(&descriptors.outcomes),
            )
            .expect("ledger store opens");
            let tables = open_tables(&mut engine).expect("ledger tables register");
            let stored = StoredSendOutcome {
                send_outcome_record: first.clone(),
            };
            engine
                .commit_atomic(
                    engine
                        .begin_atomic_commit()
                        .assert(tables.counter, SendOutcomeCounter { next_id: NextId(2) })
                        .assert(tables.outcomes, stored),
                )
                .expect("seed record commits");
        }
        {
            let descriptors = SendOutcomeTables::descriptors();
            let mut engine = Engine::open(
                EngineOpen::new(&store_path, SchemaVersion::new(1))
                    .with_family(&descriptors.counter)
                    .with_family(&descriptors.outcomes),
            )
            .expect("ledger store reopens");
            let tables = open_tables(&mut engine).expect("ledger tables reopen");
            let rows = engine
                .match_records(QueryPlan::all(tables.outcomes))
                .expect("ledger reads")
                .records()
                .to_vec();
            assert_eq!(
                rows,
                vec![StoredSendOutcome {
                    send_outcome_record: first
                }]
            );
        }
    }
}
