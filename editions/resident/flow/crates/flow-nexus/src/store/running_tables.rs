//! The same typed table declarations construct both a normal store and a
//! finalized store. The latter only prepares references to existing families.

use super::*;

pub(super) type ArchiveValidation<'a> = rkyv::rancor::Strategy<
    rkyv::validation::Validator<
        rkyv::validation::archive::ArchiveValidator<'a>,
        rkyv::validation::shared::SharedValidator,
    >,
    rkyv::rancor::Error,
>;

pub trait RegistersStoreTables {
    fn register_table<T>(
        &mut self,
        descriptor: TableDescriptor<T>,
    ) -> Result<TableReference<T>, StoreError>
    where
        T: sema_engine::EngineStoredValue + Send + Sync + 'static,
        T::Archived: rkyv::Deserialize<T, rkyv::api::high::HighDeserializer<rkyv::rancor::Error>>
            + for<'a> rkyv::bytecheck::CheckBytes<ArchiveValidation<'a>>;

    /// The normal opening engine can populate absent configuration rows;
    /// preparing existing families must never seed any.
    fn initialization_engine(&self) -> Option<&Engine>;
}

impl RegistersStoreTables for Engine {
    fn register_table<T>(
        &mut self,
        descriptor: TableDescriptor<T>,
    ) -> Result<TableReference<T>, StoreError>
    where
        T: sema_engine::EngineStoredValue + Send + Sync + 'static,
        T::Archived: rkyv::Deserialize<T, rkyv::api::high::HighDeserializer<rkyv::rancor::Error>>
            + for<'a> rkyv::bytecheck::CheckBytes<ArchiveValidation<'a>>,
    {
        Ok(Engine::register_table(self, descriptor)?)
    }

    fn initialization_engine(&self) -> Option<&Engine> {
        Some(self)
    }
}

pub(super) struct PreparedTables {
    catalog: std::collections::BTreeMap<String, TableRegistration>,
    request: EngineOpen,
}

pub(super) trait PreparesRunningTables: Sized {
    fn new(
        catalog: std::collections::BTreeMap<String, TableRegistration>,
        request: EngineOpen,
    ) -> Self;
    fn into_request(self) -> EngineOpen;
}

impl PreparesRunningTables for PreparedTables {
    fn new(
        catalog: std::collections::BTreeMap<String, TableRegistration>,
        request: EngineOpen,
    ) -> Self {
        Self { catalog, request }
    }

    fn into_request(self) -> EngineOpen {
        self.request
    }
}

impl RegistersStoreTables for PreparedTables {
    fn register_table<T>(
        &mut self,
        descriptor: TableDescriptor<T>,
    ) -> Result<TableReference<T>, StoreError>
    where
        T: sema_engine::EngineStoredValue + Send + Sync + 'static,
        T::Archived: rkyv::Deserialize<T, rkyv::api::high::HighDeserializer<rkyv::rancor::Error>>
            + for<'a> rkyv::bytecheck::CheckBytes<ArchiveValidation<'a>>,
    {
        let table = *descriptor.name();
        let expected = descriptor.family_identity();
        if !self
            .catalog
            .get(table.as_str())
            .is_some_and(|stored| stored.identity() == &expected)
        {
            return Err(StoreError::SwitchImage(format!(
                "missing or incompatible family {table:?}"
            )));
        }
        // Engine rechecks every declaration under the exclusive writer.
        self.request = self.request.clone().with_family(&descriptor);
        Ok(TableReference::new(table))
    }

    fn initialization_engine(&self) -> Option<&Engine> {
        None
    }
}
