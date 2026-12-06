//! The harness feature declarations: what a harness can leave out of a
//! launch, held as configuration. A harness declares its features, each a
//! name and the effects (a flag, an environment variable or a setting) that
//! leave it out, set whole by Configure.Harness and taken away by
//! Remove.Harness. A permaflow lists the feature names it leaves out in its
//! declaration; a launch composes the effects of those names alone from the
//! declaration of its harness.
//!
//! A launch's thread keeps the effects it was first opened with, pinned
//! under its launch request id: a restart or resume takes them again, and a
//! Configure reaches a permaflow at its next fresh launch.
//!
//! Two additive families, none of them re-keying anything: the declarations
//! by harness name, and the pins. A fresh store holds no declaration: a
//! feature exists only as a Configure.Harness writes it.

use super::{
    ConfigurationCommit, EngineRecord, FamilyName, FlowStore, MemoryDefinition, MemoryVersion,
    MetaConfigurationTables, QueryPlan, ReadsFlowMemory, RecordKey, SchemaHash, StoreError,
    TableDescriptor, TableName, WritingEngine,
};
use crate::generated::starter::ComposedEffects;
use flow_ethos::{
    Effect, EnvironmentName, EnvironmentValue, Feature, FeatureName, HarnessFeatures, HarnessName,
    SettingName, SettingValue,
};
use signal_flow::{HarnessKind, LeaveOut};

pub(super) const TABLE: &str = "flow_nexus_meta_harness_features";
pub(super) const FAMILY: &str = "flow-nexus-meta-harness-features";
pub(super) const SCHEMA: &str = "flow-nexus-meta-harness-features-v1";
pub(super) const PIN_TABLE: &str = "flow_nexus_launch_effect_pins";
pub(super) const PIN_FAMILY: &str = "flow-nexus-launch-effect-pins";
pub(super) const PIN_SCHEMA: &str = "flow-nexus-launch-effect-pins-v1";

/// One harness's feature declaration, under its name.
#[derive(Clone, Debug, PartialEq, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
pub(crate) struct StoredHarnessFeatures {
    pub(crate) harness: HarnessFeatures,
}

impl EngineRecord for StoredHarnessFeatures {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.harness.harness_name.0.as_str())
    }
}

impl MemoryDefinition for StoredHarnessFeatures {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(SCHEMA)
    }
}

/// The effects one launch took when its thread was first opened, under its
/// launch request id: a restart or resume of that thread takes them again,
/// and only a fresh launch reads the declaration anew.
#[derive(Clone, Debug, PartialEq, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
pub(crate) struct StoredLaunchEffectsPin {
    pub(crate) launch_request_id: String,
    pub(crate) effects: Vec<Effect>,
}

impl EngineRecord for StoredLaunchEffectsPin {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.launch_request_id.as_str())
    }
}

impl MemoryDefinition for StoredLaunchEffectsPin {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(PIN_SCHEMA)
    }
}

pub(crate) trait DescribesHarnessFeatureTables: Sized {
    fn descriptor() -> TableDescriptor<Self>;
}

impl DescribesHarnessFeatureTables for StoredHarnessFeatures {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            TableName::new(TABLE),
            FamilyName::new(FAMILY),
            Self::schema_hash(),
        )
    }
}

impl DescribesHarnessFeatureTables for StoredLaunchEffectsPin {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            TableName::new(PIN_TABLE),
            FamilyName::new(PIN_FAMILY),
            Self::schema_hash(),
        )
    }
}

/// The name a harness declares its features under: its kind's own name.
pub(crate) trait NamesHarness {
    fn harness_name(&self) -> HarnessName;
}

impl NamesHarness for HarnessKind {
    fn harness_name(&self) -> HarnessName {
        HarnessName(format!("{self:?}"))
    }
}

/// A flag as its declaration writes it: its word, then the value it takes,
/// when it takes one.
trait SplitsFlag {
    fn flag_word(&self) -> &str;
    fn flag_value(&self) -> Option<&str>;
}

impl SplitsFlag for str {
    fn flag_word(&self) -> &str {
        self.split_once(char::is_whitespace)
            .map_or(self, |(word, _)| word)
    }

    fn flag_value(&self) -> Option<&str> {
        self.split_once(char::is_whitespace)
            .map(|(_, value)| value.trim())
            .filter(|value| !value.is_empty())
    }
}

/// One flag of a launch as it merges: its word, and the values the features
/// gave it, each once, in the order they were listed.
struct MergedFlag {
    word: String,
    values: Option<Vec<String>>,
}

/// What a launch's leave-outs compose from one harness's features.
pub(crate) trait ComposesEffects {
    /// The effects of the features `leave_outs` name, in the order they are
    /// listed, each named once. Flags of the same word merge: their values
    /// join with commas, each once, at the place the word first stood, and a
    /// bare flag stands once. An environment variable stands once under its
    /// name, a setting once under its name. A name the declaration does not
    /// hold is refused.
    fn composed_effects(
        features: &[Feature],
        leave_outs: &[LeaveOut],
    ) -> Result<ComposedEffects, FeatureName>;
}

enum Placed {
    Flag(usize),
    Environment(EnvironmentName, EnvironmentValue),
    Setting(SettingName, SettingValue),
}

impl ComposesEffects for FlowStore {
    fn composed_effects(
        features: &[Feature],
        leave_outs: &[LeaveOut],
    ) -> Result<ComposedEffects, FeatureName> {
        let mut named: Vec<&FeatureName> = Vec::new();
        for leave_out in leave_outs {
            if !named.contains(&&leave_out.0) {
                named.push(&leave_out.0);
            }
        }
        let mut flags: Vec<MergedFlag> = Vec::new();
        let mut order: Vec<Placed> = Vec::new();
        for name in named {
            let feature = features
                .iter()
                .find(|feature| &feature.feature_name == name)
                .ok_or_else(|| name.clone())?;
            for effect in &feature.effect_vector {
                match effect {
                    Effect::Flag(text) => {
                        let word = text.flag_word();
                        let index = match flags.iter().position(|flag| flag.word == word) {
                            Some(index) => index,
                            None => {
                                flags.push(MergedFlag {
                                    word: word.to_owned(),
                                    values: None,
                                });
                                order.push(Placed::Flag(flags.len() - 1));
                                flags.len() - 1
                            }
                        };
                        if let Some(value) = text.flag_value() {
                            let values = flags[index].values.get_or_insert_with(Vec::new);
                            for part in value.split(',') {
                                if !values.iter().any(|known| known == part) {
                                    values.push(part.to_owned());
                                }
                            }
                        }
                    }
                    Effect::Environment(variable) => {
                        let known = order.iter().any(|placed| {
                            matches!(placed, Placed::Environment(name, _)
                                if name == &variable.environment_name)
                        });
                        if !known {
                            order.push(Placed::Environment(
                                variable.environment_name.clone(),
                                variable.environment_value.clone(),
                            ));
                        }
                    }
                    Effect::Setting(setting) => {
                        let known = order.iter().any(|placed| {
                            matches!(placed, Placed::Setting(name, _)
                                if name == &setting.setting_name)
                        });
                        if !known {
                            order.push(Placed::Setting(
                                setting.setting_name.clone(),
                                setting.setting_value.clone(),
                            ));
                        }
                    }
                }
            }
        }
        Ok(ComposedEffects(
            order
                .into_iter()
                .map(|placed| match placed {
                    Placed::Flag(index) => {
                        let flag = &flags[index];
                        Effect::Flag(match &flag.values {
                            Some(values) => format!("{} {}", flag.word, values.join(",")),
                            None => flag.word.clone(),
                        })
                    }
                    Placed::Environment(name, value) => {
                        Effect::Environment(flow_ethos::Environment_Data {
                            environment_name: name,
                            environment_value: value,
                        })
                    }
                    Placed::Setting(name, value) => Effect::Setting(flow_ethos::Setting_Data {
                        setting_name: name,
                        setting_value: value,
                    }),
                })
                .collect(),
        ))
    }
}

/// What a launch and the meta socket ask of the declarations.
pub(crate) trait ReadsHarnessFeatures {
    /// The features one harness declares; none while it declares none.
    fn declared_features(&self, harness: &HarnessName) -> Result<Vec<Feature>, StoreError>;
    /// The effects `leave_outs` compose for `harness_kind`, as the
    /// declaration stands now; nothing is pinned.
    fn composed_launch_effects(
        &self,
        harness_kind: &HarnessKind,
        leave_outs: &[LeaveOut],
    ) -> Result<ComposedEffects, StoreError>;
    /// The effects a launch's thread runs with: the ones pinned when it was
    /// first opened, or, at its first opening, the effects composed as the
    /// declaration stands now, pinned under its launch request id.
    fn launch_effects(
        &self,
        launch: &signal_flow::ComposedLaunch,
    ) -> Result<ComposedEffects, StoreError>;
    /// The effects pinned for a launch, none before it first opened.
    fn pinned_effects(
        &self,
        launch_request_id: &str,
    ) -> Result<Option<ComposedEffects>, StoreError>;
    /// The meta answer to Harnesses: every declaration, in the order of its
    /// harness name.
    fn harness_declarations_answer(
        &self,
    ) -> Result<meta_signal_flow::HarnessDeclarations, StoreError>;
}

impl ReadsHarnessFeatures for FlowStore {
    fn declared_features(&self, harness: &HarnessName) -> Result<Vec<Feature>, StoreError> {
        Self::features_of(&self.engine, &self.meta_configuration_tables, harness)
    }

    fn composed_launch_effects(
        &self,
        harness_kind: &HarnessKind,
        leave_outs: &[LeaveOut],
    ) -> Result<ComposedEffects, StoreError> {
        let features = self.declared_features(&harness_kind.harness_name())?;
        Self::composed_effects(&features, leave_outs).map_err(StoreError::UnknownFeature)
    }

    fn launch_effects(
        &self,
        launch: &signal_flow::ComposedLaunch,
    ) -> Result<ComposedEffects, StoreError> {
        let launch_request_id = launch.launch_profile.launch_request_id.0.clone();
        if let Some(pinned) = self.pinned_effects(&launch_request_id)? {
            return Ok(pinned);
        }
        let effects = self.composed_launch_effects(&launch.harness_kind, &launch.leave_outs.0)?;
        self.engine
            .commit_atomic(self.engine.begin_atomic_commit().assert(
                self.launch_effect_pins,
                StoredLaunchEffectsPin {
                    launch_request_id,
                    effects: effects.0.clone(),
                },
            ))?;
        Ok(effects)
    }

    fn pinned_effects(
        &self,
        launch_request_id: &str,
    ) -> Result<Option<ComposedEffects>, StoreError> {
        Ok(self
            .engine
            .match_records(QueryPlan::key(
                self.launch_effect_pins,
                RecordKey::new(launch_request_id),
            ))?
            .records()
            .first()
            .map(|pin| ComposedEffects(pin.effects.clone())))
    }

    fn harness_declarations_answer(
        &self,
    ) -> Result<meta_signal_flow::HarnessDeclarations, StoreError> {
        let mut declarations: Vec<HarnessFeatures> = self
            .engine
            .match_records(QueryPlan::all(
                self.meta_configuration_tables.harness_features,
            ))?
            .records()
            .iter()
            .map(|stored| stored.harness.clone())
            .collect();
        declarations.sort_by(|left, right| left.harness_name.cmp(&right.harness_name));
        Ok(meta_signal_flow::HarnessDeclarations(declarations))
    }
}

/// The effects a launch's thread was first opened with, read by its launch
/// request id from wherever they are pinned.
pub trait ReadsLaunchEffects: Send + Sync {
    fn pinned_launch_effects(
        &self,
        launch_request_id: &str,
    ) -> Result<Option<ComposedEffects>, StoreError>;
}

/// The reader that holds no pins: no launch has pinned effects.
pub(crate) struct UnpinnedLaunchEffects;

impl ReadsLaunchEffects for UnpinnedLaunchEffects {
    fn pinned_launch_effects(&self, _: &str) -> Result<Option<ComposedEffects>, StoreError> {
        Ok(None)
    }
}

impl ReadsLaunchEffects for FlowStore {
    fn pinned_launch_effects(
        &self,
        launch_request_id: &str,
    ) -> Result<Option<ComposedEffects>, StoreError> {
        self.pinned_effects(launch_request_id)
    }
}

trait ReadsHarnessFeatureRows {
    fn features_of(
        engine: &super::Engine,
        tables: &MetaConfigurationTables,
        harness: &HarnessName,
    ) -> Result<Vec<Feature>, StoreError>;
}

impl ReadsHarnessFeatureRows for FlowStore {
    fn features_of(
        engine: &super::Engine,
        tables: &MetaConfigurationTables,
        harness: &HarnessName,
    ) -> Result<Vec<Feature>, StoreError> {
        Ok(engine
            .match_records(QueryPlan::key(
                tables.harness_features,
                RecordKey::new(harness.0.as_str()),
            ))?
            .records()
            .first()
            .map(|stored| stored.harness.feature_vector.clone())
            .unwrap_or_default())
    }
}

/// The checking of a permaflow's leave-outs against its harness's
/// declaration.
pub(super) trait ChecksLeaveOutsAgainstHarness {
    /// The first of `leave_outs` the declaration of `harness_kind` holds no
    /// feature for.
    fn undeclared_leave_out(
        engine: &super::Engine,
        tables: &MetaConfigurationTables,
        harness_kind: &HarnessKind,
        leave_outs: &[LeaveOut],
    ) -> Result<Option<FeatureName>, StoreError>;
}

impl ChecksLeaveOutsAgainstHarness for FlowStore {
    fn undeclared_leave_out(
        engine: &super::Engine,
        tables: &MetaConfigurationTables,
        harness_kind: &HarnessKind,
        leave_outs: &[LeaveOut],
    ) -> Result<Option<FeatureName>, StoreError> {
        let declared = Self::features_of(engine, tables, &harness_kind.harness_name())?;
        Ok(leave_outs
            .iter()
            .find(|leave_out| {
                !declared
                    .iter()
                    .any(|feature| feature.feature_name == leave_out.0)
            })
            .map(|leave_out| leave_out.0.clone()))
    }
}

/// The Configures of the declarations, each one atomic commit.
pub(super) trait ConfiguresHarnessFeatures {
    /// A harness's declaration, whole, added or replaced.
    fn configure_harness_features(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        harness: HarnessFeatures,
    ) -> Result<ConfigurationCommit, StoreError>;
    /// A harness's declaration taken away, by its name.
    fn remove_harness_features(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        name: HarnessName,
    ) -> Result<ConfigurationCommit, StoreError>;
}

impl ConfiguresHarnessFeatures for FlowStore {
    fn configure_harness_features(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        harness: HarnessFeatures,
    ) -> Result<ConfigurationCommit, StoreError> {
        Self::declare_configuration_entry(
            engine,
            tables.harness_features,
            StoredHarnessFeatures { harness },
        )
    }

    fn remove_harness_features(
        engine: &WritingEngine,
        tables: &MetaConfigurationTables,
        name: HarnessName,
    ) -> Result<ConfigurationCommit, StoreError> {
        Self::remove_configuration_entry(engine, tables.harness_features, RecordKey::new(name.0))
    }
}

/// The declarations the capsule seed holds, read as the Nexus reads them, for
/// the tests that need a store whose harnesses declare their features.
#[cfg(test)]
pub(crate) mod seeded {
    use super::*;
    use datom_codec::{Actualizing, Budget, Potential};
    use protos::ReaderBudget;

    const CAPSULE_SEED: &str = include_str!("../../../../capsule/configure.datom");

    pub(crate) trait ReadsSeededHarnesses {
        /// Every `Configure.Harness` line of the seed, as the declaration it
        /// configures.
        fn seeded_harnesses() -> Vec<HarnessFeatures>;
        fn seeded_harness(name: &str) -> HarnessFeatures {
            Self::seeded_harnesses()
                .into_iter()
                .find(|declared| declared.harness_name.0 == name)
                .unwrap_or_else(|| panic!("the seed declares no harness {name}"))
        }
    }

    pub(crate) struct CapsuleSeed;

    /// The effects the seed's declaration of a harness composes for the
    /// named leave-outs, as a launch composes them.
    pub(crate) trait ComposesSeededEffects {
        fn seeded_effects(harness: &str, names: &[&str]) -> ComposedEffects;
    }

    impl ComposesSeededEffects for CapsuleSeed {
        fn seeded_effects(harness: &str, names: &[&str]) -> ComposedEffects {
            let leave_outs: Vec<LeaveOut> = names
                .iter()
                .map(|name| LeaveOut(FeatureName((*name).to_string())))
                .collect();
            <FlowStore as ComposesEffects>::composed_effects(
                &Self::seeded_harness(harness).feature_vector,
                &leave_outs,
            )
            .expect("the seed declares every name")
        }
    }

    impl ReadsSeededHarnesses for CapsuleSeed {
        fn seeded_harnesses() -> Vec<HarnessFeatures> {
            CAPSULE_SEED
                .lines()
                .filter(|line| line.starts_with("Configure.Harness."))
                .map(|line| {
                    let mut budget = Budget {
                        remaining: 1 << 20,
                        reader: ReaderBudget::try_from(1 << 20).expect("a constant reader budget"),
                        depth: 0,
                        maximum_depth: 1024,
                    };
                    let input = Potential::<meta_signal_flow::Input>::from(line)
                        .actualize(&mut budget)
                        .unwrap_or_else(|error| panic!("{line}: {error:?}"));
                    match input {
                        meta_signal_flow::Input::Configure(
                            meta_signal_flow::ConfigurationChange::Harness(declared),
                        ) => declared,
                        other => panic!("{line} is not a harness declaration: {other:?}"),
                    }
                })
                .collect()
        }
    }
}
