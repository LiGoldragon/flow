//! A Codex restart's pacing and the Codex app-server timeout: three values
//! Configure declares one at a time. CodexColdResumes is the times a restart
//! resumes a Codex thread cold before its configuration is called unapplied,
//! CodexChildPoll how often the restart reads the app-server's children
//! while the resumed thread's servers start, and CodexAppServerTimeout how
//! long one exchange with a Codex app-server is waited on. Each is 1 or
//! more: a restart's patience for one resume is the timeout divided by the
//! resumes, and a poll or a timeout of nothing would spin.
//!
//! Three families of their own, one row each, added in 0.98.2 and re-keying
//! nothing. Each is optional in the store catalog, so a store an earlier
//! Flow wrote opens as it stands: the open registers each family and seeds
//! it with the value the code held (`SeedsLaunchConfiguration`), and a
//! family that holds no row reads as that seed.

use super::{
    EngineRecord, FamilyName, MemoryDefinition, MemoryVersion, RecordKey, SchemaHash, StoreError,
    TableDescriptor, TableName,
};
use meta_signal_flow::{ConfigureRefusal, Duration, ResumeBound};

pub(super) const COLD_RESUMES_TABLE: &str = "flow_nexus_meta_codex_cold_resumes_configuration";
pub(super) const COLD_RESUMES_FAMILY: &str = "flow-nexus-meta-codex-cold-resumes-configuration";
pub(super) const COLD_RESUMES_SCHEMA: &str = "flow-nexus-meta-codex-cold-resumes-configuration-v1";
pub(super) const CHILD_POLL_TABLE: &str = "flow_nexus_meta_codex_child_poll_configuration";
pub(super) const CHILD_POLL_FAMILY: &str = "flow-nexus-meta-codex-child-poll-configuration";
pub(super) const CHILD_POLL_SCHEMA: &str = "flow-nexus-meta-codex-child-poll-configuration-v1";
pub(super) const APP_SERVER_TIMEOUT_TABLE: &str =
    "flow_nexus_meta_codex_app_server_timeout_configuration";
pub(super) const APP_SERVER_TIMEOUT_FAMILY: &str =
    "flow-nexus-meta-codex-app-server-timeout-configuration";
pub(super) const APP_SERVER_TIMEOUT_SCHEMA: &str =
    "flow-nexus-meta-codex-app-server-timeout-configuration-v1";

/// The times a restart resumes a Codex thread cold, one row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
pub(crate) struct StoredCodexColdResumes {
    pub(crate) resume_bound: ResumeBound,
}

/// How often a restart reads a Codex app-server's children, in
/// milliseconds, one row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
pub(crate) struct StoredCodexChildPoll {
    pub(crate) duration: Duration,
}

/// How long one exchange with a Codex app-server is waited on, in
/// milliseconds, one row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
pub(crate) struct StoredCodexAppServerTimeout {
    pub(crate) duration: Duration,
}

/// One of the three values as its family holds it: the one row, under its
/// key, of the family its table names.
pub(crate) trait HoldsCodexValue: Sized {
    type Value: Copy + Ord;
    const TABLE: &'static str;
    const FAMILY: &'static str;
    const SCHEMA: &'static str;
    /// The key of the family's one row.
    const KEY: &'static str;
    /// The value the code held before it was configuration: a new Memory is
    /// seeded with it, and a family that holds no row reads as it.
    const SEED: Self::Value;
    /// The least value Configure takes; one below it is refused `REFUSAL`.
    const LEAST: Self::Value;
    const REFUSAL: ConfigureRefusal;

    fn holding(value: Self::Value) -> Self;
    fn value(&self) -> Self::Value;

    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            TableName::new(Self::TABLE),
            FamilyName::new(Self::FAMILY),
            SchemaHash::for_label(Self::SCHEMA),
        )
    }

    /// The row a new Memory is seeded with.
    fn seeded() -> Self {
        Self::holding(Self::SEED)
    }

    /// The row a Configure of `value` writes; a value below the least is
    /// refused, and nothing is written.
    fn declared(value: Self::Value) -> Result<Self, StoreError> {
        if value < Self::LEAST {
            return Err(StoreError::ConfigureRefused(Self::REFUSAL));
        }
        Ok(Self::holding(value))
    }

    /// The value the family's rows hold: the seed while it holds none, and
    /// a fault when it holds more than one or one below the least.
    fn held(rows: &[Self]) -> Result<Self::Value, StoreError> {
        match rows {
            [] => Ok(Self::SEED),
            [stored] if stored.value() >= Self::LEAST => Ok(stored.value()),
            _ => Err(StoreError::StateInvariant),
        }
    }
}

impl HoldsCodexValue for StoredCodexColdResumes {
    type Value = ResumeBound;
    const TABLE: &'static str = COLD_RESUMES_TABLE;
    const FAMILY: &'static str = COLD_RESUMES_FAMILY;
    const SCHEMA: &'static str = COLD_RESUMES_SCHEMA;
    const KEY: &'static str = "codex-cold-resumes";
    const SEED: ResumeBound = ResumeBound(3);
    const LEAST: ResumeBound = ResumeBound(1);
    const REFUSAL: ConfigureRefusal = ConfigureRefusal::CodexColdResumesRefused;

    fn holding(resume_bound: ResumeBound) -> Self {
        Self { resume_bound }
    }

    fn value(&self) -> ResumeBound {
        self.resume_bound
    }
}

impl HoldsCodexValue for StoredCodexChildPoll {
    type Value = Duration;
    const TABLE: &'static str = CHILD_POLL_TABLE;
    const FAMILY: &'static str = CHILD_POLL_FAMILY;
    const SCHEMA: &'static str = CHILD_POLL_SCHEMA;
    const KEY: &'static str = "codex-child-poll";
    const SEED: Duration = Duration(100);
    const LEAST: Duration = Duration(1);
    const REFUSAL: ConfigureRefusal = ConfigureRefusal::CodexChildPollRefused;

    fn holding(duration: Duration) -> Self {
        Self { duration }
    }

    fn value(&self) -> Duration {
        self.duration
    }
}

impl HoldsCodexValue for StoredCodexAppServerTimeout {
    type Value = Duration;
    const TABLE: &'static str = APP_SERVER_TIMEOUT_TABLE;
    const FAMILY: &'static str = APP_SERVER_TIMEOUT_FAMILY;
    const SCHEMA: &'static str = APP_SERVER_TIMEOUT_SCHEMA;
    const KEY: &'static str = "codex-app-server-timeout";
    const SEED: Duration = Duration(10_000);
    const LEAST: Duration = Duration(1);
    const REFUSAL: ConfigureRefusal = ConfigureRefusal::CodexAppServerTimeoutRefused;

    fn holding(duration: Duration) -> Self {
        Self { duration }
    }

    fn value(&self) -> Duration {
        self.duration
    }
}

impl EngineRecord for StoredCodexColdResumes {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(Self::KEY)
    }
}

impl EngineRecord for StoredCodexChildPoll {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(Self::KEY)
    }
}

impl EngineRecord for StoredCodexAppServerTimeout {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(Self::KEY)
    }
}

impl MemoryDefinition for StoredCodexColdResumes {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(Self::SCHEMA)
    }
}

impl MemoryDefinition for StoredCodexChildPoll {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(Self::SCHEMA)
    }
}

impl MemoryDefinition for StoredCodexAppServerTimeout {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(Self::SCHEMA)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        HoldsCodexValue, StoredCodexAppServerTimeout, StoredCodexChildPoll, StoredCodexColdResumes,
    };
    use crate::store::StoreError;
    use meta_signal_flow::{ConfigureRefusal, Duration, ResumeBound};

    /// A family that holds no row reads as the value the code held; one row
    /// reads as its value; a row below the least, or two, is a fault.
    #[test]
    fn a_family_reads_as_its_row_or_as_the_seed_while_it_holds_none() {
        assert_eq!(StoredCodexColdResumes::held(&[]).unwrap(), ResumeBound(3));
        assert_eq!(StoredCodexChildPoll::held(&[]).unwrap(), Duration(100));
        assert_eq!(
            StoredCodexAppServerTimeout::held(&[]).unwrap(),
            Duration(10_000)
        );
        assert_eq!(
            StoredCodexColdResumes::held(&[StoredCodexColdResumes::holding(ResumeBound(1))])
                .unwrap(),
            ResumeBound(1)
        );
        assert_eq!(
            StoredCodexAppServerTimeout::held(&[StoredCodexAppServerTimeout::holding(Duration(
                20_000
            ))])
            .unwrap(),
            Duration(20_000)
        );
        assert!(matches!(
            StoredCodexChildPoll::held(&[StoredCodexChildPoll::holding(Duration(0))]),
            Err(StoreError::StateInvariant)
        ));
        assert!(matches!(
            StoredCodexColdResumes::held(&[
                StoredCodexColdResumes::seeded(),
                StoredCodexColdResumes::seeded()
            ]),
            Err(StoreError::StateInvariant)
        ));
    }

    /// Each value is taken from 1 up; below 1 it is refused with its own
    /// refusal.
    #[test]
    fn a_value_below_one_is_refused_with_its_own_refusal() {
        for value in [0, -1, i64::MIN] {
            assert!(matches!(
                StoredCodexColdResumes::declared(ResumeBound(value)),
                Err(StoreError::ConfigureRefused(
                    ConfigureRefusal::CodexColdResumesRefused
                ))
            ));
            assert!(matches!(
                StoredCodexChildPoll::declared(Duration(value)),
                Err(StoreError::ConfigureRefused(
                    ConfigureRefusal::CodexChildPollRefused
                ))
            ));
            assert!(matches!(
                StoredCodexAppServerTimeout::declared(Duration(value)),
                Err(StoreError::ConfigureRefused(
                    ConfigureRefusal::CodexAppServerTimeoutRefused
                ))
            ));
        }
        assert_eq!(
            StoredCodexColdResumes::declared(ResumeBound(1)).unwrap(),
            StoredCodexColdResumes::holding(ResumeBound(1))
        );
        assert_eq!(
            StoredCodexChildPoll::declared(Duration(1)).unwrap(),
            StoredCodexChildPoll::holding(Duration(1))
        );
        assert_eq!(
            StoredCodexAppServerTimeout::declared(Duration(1)).unwrap(),
            StoredCodexAppServerTimeout::holding(Duration(1))
        );
    }
}
