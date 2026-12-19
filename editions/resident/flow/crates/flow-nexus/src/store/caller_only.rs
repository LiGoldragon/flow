//! Attribution for sessions owned by another Nexus; neither registration nor
//! the return record is a local seat, lifecycle, or delivery destination.
use super::{
    EngineRecord, FamilyName, FlowStore, MemoryDefinition, MemoryVersion, QueryPlan, RecordKey,
    SchemaHash, StoreError, TableDescriptor, TableName, TableReference,
    writer_version::StampsWrites,
};
use crate::generated::memory::{CallerOnlyRegistration, CallerOnlyStanding, PullOnlyReturn};
use crate::launching::NamesTopic;
use meta_signal_flow::{CallerOnlyIdentity, CallerOnlyRejection as Rejection, StoreFailure};
use signal_flow::{FlowId, RequestId};

pub(super) const REGISTRATION_TABLE: &str = "flow_nexus_caller_only_registrations";
pub(super) const REGISTRATION_FAMILY: &str = "flow-nexus-caller-only-registration";
pub(super) const REGISTRATION_SCHEMA: &str = "flow-nexus-caller-only-registration-v1";
pub(super) const RETURN_TABLE: &str = "flow_nexus_pull_only_returns";
pub(super) const RETURN_FAMILY: &str = "flow-nexus-pull-only-return";
pub(super) const RETURN_SCHEMA: &str = "flow-nexus-pull-only-return-v1";

impl EngineRecord for CallerOnlyRegistration {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.flow_id.0.as_str())
    }
}
impl MemoryDefinition for CallerOnlyRegistration {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }
    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(REGISTRATION_SCHEMA)
    }
}
impl EngineRecord for PullOnlyReturn {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.request_id.0.as_str())
    }
}
impl MemoryDefinition for PullOnlyReturn {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }
    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(RETURN_SCHEMA)
    }
}

pub(super) struct CallerOnlyTables {
    pub(super) registrations: TableReference<CallerOnlyRegistration>,
    pub(super) returns: TableReference<PullOnlyReturn>,
}

pub(super) trait DeclaresCallerOnlyTables: Sized {
    fn register(
        engine: &mut impl super::running_tables::RegistersStoreTables,
    ) -> Result<Self, StoreError>;
}

impl DeclaresCallerOnlyTables for CallerOnlyTables {
    fn register(
        engine: &mut impl super::running_tables::RegistersStoreTables,
    ) -> Result<Self, StoreError> {
        Ok(Self {
            registrations: engine.register_table(TableDescriptor::new(
                TableName::new(REGISTRATION_TABLE),
                FamilyName::new(REGISTRATION_FAMILY),
                CallerOnlyRegistration::schema_hash(),
            ))?,
            returns: engine.register_table(TableDescriptor::new(
                TableName::new(RETURN_TABLE),
                FamilyName::new(RETURN_FAMILY),
                PullOnlyReturn::schema_hash(),
            ))?,
        })
    }
}

pub(crate) trait RecognizesCallerOnly {
    fn caller_only(&self, flow_id: &FlowId) -> Result<Option<CallerOnlyIdentity>, StoreError>;
    fn admit_caller_only(&self, caller: &CallerOnlyIdentity) -> Result<(), Rejection>;
    fn remove_caller_only(&self, flow_id: &FlowId) -> Result<(), Rejection>;
    fn pull_only_return(&self, request: &RequestId) -> Result<Option<PullOnlyReturn>, StoreError>;
}

trait ReadsCallerOnly {
    fn caller_only_registration(
        &self,
        flow_id: &FlowId,
    ) -> Result<Option<CallerOnlyRegistration>, StoreError>;
}

impl ReadsCallerOnly for FlowStore {
    fn caller_only_registration(
        &self,
        flow_id: &FlowId,
    ) -> Result<Option<CallerOnlyRegistration>, StoreError> {
        let rows = self.engine.match_records(QueryPlan::key(
            self.caller_only.registrations,
            RecordKey::new(flow_id.0.as_str()),
        ))?;
        match rows.records() {
            [] => Ok(None),
            [registration] => Ok(Some(registration.clone())),
            _ => Err(StoreError::StateInvariant),
        }
    }
}

impl RecognizesCallerOnly for FlowStore {
    fn caller_only(&self, flow_id: &FlowId) -> Result<Option<CallerOnlyIdentity>, StoreError> {
        Ok(self
            .caller_only_registration(flow_id)?
            .filter(|registration| {
                registration.caller_only_standing == CallerOnlyStanding::Admitted
            })
            .map(|registration| CallerOnlyIdentity {
                flow_id: registration.flow_id,
                address: registration.address,
            }))
    }

    fn admit_caller_only(&self, caller: &CallerOnlyIdentity) -> Result<(), Rejection> {
        use super::ReadsFlowStore;
        if caller.flow_id.0.len() < 6
            || !caller
                .flow_id
                .0
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            || !caller.address.topic.0.is_camel_case_topic()
        {
            return Err(Rejection::InvalidIdentity(caller.clone()));
        }
        let refused = |error: StoreError| Rejection::StoreRefused(StoreFailure(error.to_string()));
        if self.flow(&caller.flow_id.0).map_err(refused)?.is_some() {
            return Err(Rejection::LocallyOwned(caller.flow_id.clone()));
        }
        let previous = self
            .caller_only_registration(&caller.flow_id)
            .map_err(refused)?;
        if let Some(previous) = &previous {
            if previous.address != caller.address {
                return Err(Rejection::AlreadyNamed(CallerOnlyIdentity {
                    flow_id: previous.flow_id.clone(),
                    address: previous.address.clone(),
                }));
            }
            if previous.caller_only_standing == CallerOnlyStanding::Admitted {
                return Ok(());
            }
        }
        let registration = CallerOnlyRegistration {
            flow_id: caller.flow_id.clone(),
            address: caller.address.clone(),
            caller_only_standing: CallerOnlyStanding::Admitted,
        };
        let commit = self.engine.begin_atomic_commit();
        let commit = if previous.is_some() {
            commit.mutate(self.caller_only.registrations, registration)
        } else {
            commit.assert(self.caller_only.registrations, registration)
        };
        self.engine
            .commit_atomic(commit)
            .map_err(StoreError::from)
            .map_err(refused)?;
        Ok(())
    }

    fn remove_caller_only(&self, flow_id: &FlowId) -> Result<(), Rejection> {
        let refused = |error: StoreError| Rejection::StoreRefused(StoreFailure(error.to_string()));
        let Some(mut registration) = self.caller_only_registration(flow_id).map_err(refused)?
        else {
            return Err(Rejection::Unknown(flow_id.clone()));
        };
        if registration.caller_only_standing == CallerOnlyStanding::Admitted {
            registration.caller_only_standing = CallerOnlyStanding::Removed;
            let commit = self
                .engine
                .begin_atomic_commit()
                .mutate(self.caller_only.registrations, registration);
            self.engine
                .commit_atomic(commit)
                .map_err(StoreError::from)
                .map_err(refused)?;
        }
        Ok(())
    }

    fn pull_only_return(&self, request: &RequestId) -> Result<Option<PullOnlyReturn>, StoreError> {
        let rows = self.engine.match_records(QueryPlan::key(
            self.caller_only.returns,
            RecordKey::new(request.0.as_str()),
        ))?;
        match rows.records() {
            [] => Ok(None),
            [returning] => Ok(Some(returning.clone())),
            _ => Err(StoreError::StateInvariant),
        }
    }
}
