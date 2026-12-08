//! The launch-outcome family as 0.54.6 wrote it (v9): its schema label,
//! which the recognition of a store still names, and, under test, its frozen
//! record layout, which the older-daemon refusal test declares.

/// The launch-outcome family's schema label in 0.54.6.
pub(crate) const LAUNCH_OUTCOME_SCHEMA_V9: &str = "flow-nexus-launch-outcome-v9";

#[cfg(test)]
pub(crate) use frozen_layout::StoredLaunchOutcomeV9;

#[cfg(test)]
mod frozen_layout {
    use super::LAUNCH_OUTCOME_SCHEMA_V9;
    use crate::generated::starter::{LaunchedRecord, ReplacedRecord};
    use rkyv::{Archive, Deserialize as RkyvDeserialize, Serialize as RkyvSerialize};
    use sema_engine::{EngineRecord, MemoryDefinition, MemoryVersion, RecordKey, SchemaHash};
    use signal_flow::StopRejection;

    /// `CompositionRefusal` as signal-flow 51.0.0 to 63.0.0 archived it: the
    /// thirteen variants before the two recovery refusals 64.0.0 appends, whose
    /// payload widens every rejection that holds one. The v9 and v10 launch
    /// outcomes both hold it.
    #[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
    pub(crate) enum CompositionRefusalV9 {
        InvalidLaunchRequestId,
        InvalidModelName,
        InvalidEffort,
        InvalidToolSet,
        InvalidHerdrSessionName,
        InvalidSystemModules,
        InvalidPromptModules,
        InvalidRemembering,
        InexactModel,
        Unconfigured,
        PresentationUnavailable,
        Unrecorded,
        HandoverUnreadable(signal_flow::HandoverUnreadable_Data),
    }

    /// `StartRejection` as 0.54.6 to 0.56.x stored it, holding the
    /// CompositionRefusal of its day: the v9 and v10 layout is kept whole,
    /// whatever signal-flow appends.
    #[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
    pub(crate) enum StartRejectionV9 {
        CompositionRefused(CompositionRefusalV9),
        MalformedHarnessFlags(signal_flow::HarnessFlagsRefusal),
        LaunchRequestConflict,
        LaunchPersistenceRefused,
        NativeLaunchRefused(signal_flow::NativeLaunchRefusal),
        BindingRefused(signal_flow::BindingRefusal),
        RegistrationRefused(signal_flow::RegistrationRefusal),
        IntentPersistenceRefused,
        OriginUnavailable,
        AddressAwake,
        ContextRefused(signal_flow::ContextRefusal),
        LeaveOutRefused(crate::store::refusal_shape_upgrade::frozen::LeaveOutRefusal092),
        HarnessSpawnRefused(signal_flow::HarnessSpawnRefusal),
        ModelRefused(signal_flow::ModelRefusal),
        Undeclared,
        TopicRefused(signal_flow::Topic),
    }

    /// `ReplaceRejection` as 0.54.6 stored it: six variants, `ReapRefused`
    /// among them.
    #[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
    pub(crate) enum ReplaceRejectionV9 {
        PredecessorAbsent,
        UnknownPredecessor,
        PredecessorStopped,
        LaunchRefused(StartRejectionV9),
        ReapRefused(StopRejection),
        Locked,
    }

    /// `LaunchOutcome` as 0.54.6 stored it: four variants.
    #[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
    pub(crate) enum LaunchOutcomeV9 {
        Started(LaunchedRecord),
        Replaced(ReplacedRecord),
        StartRejected(StartRejectionV9),
        ReplaceRejected(ReplaceRejectionV9),
    }

    /// One stored launch outcome of v9.
    #[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
    pub(crate) struct StoredLaunchOutcomeV9 {
        pub(crate) launch_request_id: String,
        pub(crate) launch_outcome: LaunchOutcomeV9,
    }

    impl EngineRecord for StoredLaunchOutcomeV9 {
        fn record_key(&self) -> RecordKey {
            RecordKey::new(self.launch_request_id.clone())
        }
    }

    impl MemoryDefinition for StoredLaunchOutcomeV9 {
        fn memory_version() -> MemoryVersion {
            MemoryVersion::new(9)
        }

        fn schema_hash() -> SchemaHash {
            SchemaHash::for_label(LAUNCH_OUTCOME_SCHEMA_V9)
        }
    }
}
