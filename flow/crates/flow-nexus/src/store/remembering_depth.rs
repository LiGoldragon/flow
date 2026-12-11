//! The depth of remembering: how many of its permaflow's last flows a
//! successor started on a refresh remembers, oldest first. Configure
//! declares it, 0 or more; each successor reads it as it is composed.
//!
//! A family of its own, one row, re-keying nothing. It is optional in the
//! store catalog, so a store an earlier Flow wrote opens as it stands: the
//! open registers the family and seeds it with the value the code held
//! (`SeedsLaunchConfiguration`), and a family that holds no row reads as
//! that seed.

use super::{
    EngineRecord, FamilyName, FlowStore, MemoryDefinition, MemoryVersion, QueryPlan, RecordKey,
    SchemaHash, StoreError, TableDescriptor, TableName,
};
use meta_signal_flow::ConfigureRefusal;
use signal_flow::RememberingDepth;

pub(super) const TABLE: &str = "flow_nexus_meta_remembering_depth_configuration";
pub(super) const FAMILY: &str = "flow-nexus-meta-remembering-depth-configuration";
pub(super) const SCHEMA: &str = "flow-nexus-meta-remembering-depth-configuration-v1";

/// The key of the family's one row.
const KEY: &str = "remembering-depth";

/// The value the code held before it was configuration: a new Memory is
/// seeded with it, and a family that holds no row reads as it.
pub(crate) const SEED: RememberingDepth = RememberingDepth(1);

/// The least depth Configure takes: a successor that remembers nothing.
const LEAST: RememberingDepth = RememberingDepth(0);

/// How many of its permaflow's last flows a successor remembers, one row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
pub(crate) struct StoredRememberingDepth {
    pub(crate) remembering_depth: RememberingDepth,
}

pub(crate) trait HoldsRememberingDepth: Sized {
    fn descriptor() -> TableDescriptor<Self>;
    /// The row a new Memory is seeded with.
    fn seeded() -> Self;
    /// The row a Configure of `remembering_depth` writes; a negative depth
    /// is refused RememberingDepthRefused, and nothing is written.
    fn declared(remembering_depth: RememberingDepth) -> Result<Self, StoreError>;
    /// The depth the family's rows hold: the seed while it holds none, and
    /// a fault when it holds more than one or a negative one.
    fn held(rows: &[Self]) -> Result<RememberingDepth, StoreError>;
}

impl HoldsRememberingDepth for StoredRememberingDepth {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            TableName::new(TABLE),
            FamilyName::new(FAMILY),
            SchemaHash::for_label(SCHEMA),
        )
    }

    fn seeded() -> Self {
        Self {
            remembering_depth: SEED,
        }
    }

    fn declared(remembering_depth: RememberingDepth) -> Result<Self, StoreError> {
        if remembering_depth < LEAST {
            return Err(StoreError::ConfigureRefused(
                ConfigureRefusal::RememberingDepthRefused,
            ));
        }
        Ok(Self { remembering_depth })
    }

    fn held(rows: &[Self]) -> Result<RememberingDepth, StoreError> {
        match rows {
            [] => Ok(SEED),
            [stored] if stored.remembering_depth >= LEAST => Ok(stored.remembering_depth),
            _ => Err(StoreError::StateInvariant),
        }
    }
}

/// The depth a successor is composed with, as the store holds it now.
pub(crate) trait ReadsRememberingDepth {
    fn remembering_depth(&self) -> Result<RememberingDepth, StoreError>;
}

impl ReadsRememberingDepth for FlowStore {
    fn remembering_depth(&self) -> Result<RememberingDepth, StoreError> {
        let rows = self.engine.match_records(QueryPlan::all(
            self.meta_configuration_tables.remembering_depth,
        ))?;
        StoredRememberingDepth::held(rows.records())
    }
}

impl EngineRecord for StoredRememberingDepth {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(KEY)
    }
}

impl MemoryDefinition for StoredRememberingDepth {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(SCHEMA)
    }
}

#[cfg(test)]
mod tests {
    use super::{HoldsRememberingDepth, StoredRememberingDepth};
    use crate::store::StoreError;
    use meta_signal_flow::ConfigureRefusal;
    use signal_flow::RememberingDepth;

    /// A family that holds no row reads as the one layer the code held; one
    /// row reads as its depth; a negative row, or two, is a fault.
    #[test]
    fn the_family_reads_as_its_row_or_as_the_seed_while_it_holds_none() {
        assert_eq!(
            StoredRememberingDepth::held(&[]).unwrap(),
            RememberingDepth(1)
        );
        assert_eq!(
            StoredRememberingDepth::held(&[StoredRememberingDepth::seeded()]).unwrap(),
            RememberingDepth(1)
        );
        assert_eq!(
            StoredRememberingDepth::held(&[StoredRememberingDepth {
                remembering_depth: RememberingDepth(0)
            }])
            .unwrap(),
            RememberingDepth(0)
        );
        assert!(matches!(
            StoredRememberingDepth::held(&[StoredRememberingDepth {
                remembering_depth: RememberingDepth(-1)
            }]),
            Err(StoreError::StateInvariant)
        ));
        assert!(matches!(
            StoredRememberingDepth::held(&[
                StoredRememberingDepth::seeded(),
                StoredRememberingDepth::seeded()
            ]),
            Err(StoreError::StateInvariant)
        ));
    }

    /// A depth is taken from 0 up; below 0 it is refused.
    #[test]
    fn a_negative_depth_is_refused() {
        for value in [-1, i64::MIN] {
            assert!(matches!(
                StoredRememberingDepth::declared(RememberingDepth(value)),
                Err(StoreError::ConfigureRefused(
                    ConfigureRefusal::RememberingDepthRefused
                ))
            ));
        }
        for value in [0, 3] {
            assert_eq!(
                StoredRememberingDepth::declared(RememberingDepth(value)).unwrap(),
                StoredRememberingDepth {
                    remembering_depth: RememberingDepth(value)
                }
            );
        }
    }
}
