//! The Curriculum answer limit: the length, in bytes, past which one
//! Curriculum answer frame is refused unread. Configure declares it, 1 or
//! more; each exchange reads it as it stands then.
//!
//! A family of its own, one row, added in 0.98.4 and re-keying nothing. It
//! is optional in the store catalog, so a store an earlier Flow wrote opens
//! as it stands: the open registers the family and seeds it with the value
//! the code held (`SeedsLaunchConfiguration`), and a family that holds no
//! row reads as that seed.

use super::{
    EngineRecord, FamilyName, MemoryDefinition, MemoryVersion, RecordKey, SchemaHash, StoreError,
    TableDescriptor, TableName,
};
use meta_signal_flow::{ByteBound, ConfigureRefusal};

pub(super) const TABLE: &str = "flow_nexus_meta_curriculum_answer_limit_configuration";
pub(super) const FAMILY: &str = "flow-nexus-meta-curriculum-answer-limit-configuration";
pub(super) const SCHEMA: &str = "flow-nexus-meta-curriculum-answer-limit-configuration-v1";

/// The key of the family's one row.
const KEY: &str = "curriculum-answer-limit";

/// The value the code held before it was configuration: a new Memory is
/// seeded with it, and a family that holds no row reads as it.
pub(crate) const SEED: ByteBound = ByteBound(64 * 1024 * 1024);

/// The least limit Configure takes.
const LEAST: ByteBound = ByteBound(1);

/// The length past which one Curriculum answer frame is refused, one row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
pub(crate) struct StoredCurriculumAnswerLimit {
    pub(crate) byte_bound: ByteBound,
}

pub(crate) trait HoldsCurriculumAnswerLimit: Sized {
    fn descriptor() -> TableDescriptor<Self>;
    /// The row a new Memory is seeded with.
    fn seeded() -> Self;
    /// The row a Configure of `byte_bound` writes; a limit below 1 is
    /// refused CurriculumAnswerLimitRefused, and nothing is written.
    fn declared(byte_bound: ByteBound) -> Result<Self, StoreError>;
    /// The limit the family's rows hold: the seed while it holds none, and
    /// a fault when it holds more than one or one below 1.
    fn held(rows: &[Self]) -> Result<ByteBound, StoreError>;
}

impl HoldsCurriculumAnswerLimit for StoredCurriculumAnswerLimit {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            TableName::new(TABLE),
            FamilyName::new(FAMILY),
            SchemaHash::for_label(SCHEMA),
        )
    }

    fn seeded() -> Self {
        Self { byte_bound: SEED }
    }

    fn declared(byte_bound: ByteBound) -> Result<Self, StoreError> {
        if byte_bound < LEAST {
            return Err(StoreError::ConfigureRefused(
                ConfigureRefusal::CurriculumAnswerLimitRefused,
            ));
        }
        Ok(Self { byte_bound })
    }

    fn held(rows: &[Self]) -> Result<ByteBound, StoreError> {
        match rows {
            [] => Ok(SEED),
            [stored] if stored.byte_bound >= LEAST => Ok(stored.byte_bound),
            _ => Err(StoreError::StateInvariant),
        }
    }
}

impl EngineRecord for StoredCurriculumAnswerLimit {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(KEY)
    }
}

impl MemoryDefinition for StoredCurriculumAnswerLimit {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(SCHEMA)
    }
}

#[cfg(test)]
mod tests {
    use super::{HoldsCurriculumAnswerLimit, StoredCurriculumAnswerLimit};
    use crate::store::StoreError;
    use meta_signal_flow::{ByteBound, ConfigureRefusal};

    /// A family that holds no row reads as the 64 MiB the code held; one row
    /// reads as its limit; a row below 1, or two, is a fault.
    #[test]
    fn the_family_reads_as_its_row_or_as_the_seed_while_it_holds_none() {
        assert_eq!(
            StoredCurriculumAnswerLimit::held(&[]).unwrap(),
            ByteBound(67_108_864)
        );
        assert_eq!(
            StoredCurriculumAnswerLimit::held(&[StoredCurriculumAnswerLimit::seeded()]).unwrap(),
            ByteBound(67_108_864)
        );
        assert_eq!(
            StoredCurriculumAnswerLimit::held(&[StoredCurriculumAnswerLimit {
                byte_bound: ByteBound(1)
            }])
            .unwrap(),
            ByteBound(1)
        );
        assert!(matches!(
            StoredCurriculumAnswerLimit::held(&[StoredCurriculumAnswerLimit {
                byte_bound: ByteBound(0)
            }]),
            Err(StoreError::StateInvariant)
        ));
        assert!(matches!(
            StoredCurriculumAnswerLimit::held(&[
                StoredCurriculumAnswerLimit::seeded(),
                StoredCurriculumAnswerLimit::seeded()
            ]),
            Err(StoreError::StateInvariant)
        ));
    }

    /// A limit is taken from 1 up; below 1 it is refused.
    #[test]
    fn a_limit_below_one_is_refused() {
        for value in [0, -1, i64::MIN] {
            assert!(matches!(
                StoredCurriculumAnswerLimit::declared(ByteBound(value)),
                Err(StoreError::ConfigureRefused(
                    ConfigureRefusal::CurriculumAnswerLimitRefused
                ))
            ));
        }
        assert_eq!(
            StoredCurriculumAnswerLimit::declared(ByteBound(1)).unwrap(),
            StoredCurriculumAnswerLimit {
                byte_bound: ByteBound(1)
            }
        );
    }
}
