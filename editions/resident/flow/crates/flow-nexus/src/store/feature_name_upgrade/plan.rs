//! What the Codex tool groups, the settings pinned to launches and the
//! leave-outs of launches in flight become in a store 0.79 wrote: the two
//! harness declarations, the leave-outs a permaflow adds, and the effects
//! each launch is pinned to.
//!
//! The Codex tool group has no family of its own in 0.80. A group is a
//! feature of the Codex harness, its settings the effects that feature
//! carries; a permaflow that left a group out names its feature among its
//! leave-outs; the settings a launch was pinned to are the effects it is
//! pinned to now. A launch's own leave-outs were hardwired in 0.79: the
//! effects they composed are those of the declaration restored from the
//! frozen table.

use super::table::{Hardwired0_79, RestoresHardwiredFeatures};
use super::{Unfaithful, UnfaithfulRecord};
use crate::generated::starter::ComposedEffects;
use crate::store::FlowStore;
use crate::store::harness_features::{ComposesEffects, StoredLaunchEffectsPin};
use flow_ethos::{
    Effect, Feature, FeatureName, HarnessFeatures, Setting_Data, SettingName, SettingValue,
};
use retained_flow_ethos_harness_features as ethos_0_79;
use signal_flow::{HarnessKind, LaunchAttempt, LeaveOut};

pub(super) const CODEX_TOOL_GROUP_TABLE: &str = "flow_nexus_meta_codex_tool_groups";
pub(super) const CODEX_TOOL_GROUPS_LEFT_OUT_TABLE: &str =
    "flow_nexus_meta_codex_tool_groups_left_out";
pub(super) const LAUNCH_ATTEMPT_TABLE: &str = "flow_nexus_launch_attempts";

/// A Codex tool group a 0.79 store holds: its name and its settings, each
/// as the effect it becomes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CodexToolGroup {
    pub(crate) name: String,
    pub(crate) settings: Vec<Setting_Data>,
}

/// What a 0.79 store holds in its three Codex tool group families.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct CodexToolGroups {
    pub(crate) groups: Vec<CodexToolGroup>,
    /// The groups a permaflow left out, by the permaflow's address key.
    pub(crate) left_out: Vec<(String, Vec<String>)>,
    /// The settings pinned to a launch, by its launch request id.
    pub(crate) pins: Vec<(String, Vec<Setting_Data>)>,
}

/// A 0.79 Codex setting as the effect it becomes: its key the setting's
/// name, its value as the old TUI wrote it, a boolean and an integer as
/// they print and a text as a JSON string.
pub(crate) trait BecomesSetting {
    fn setting(&self) -> Setting_Data;
}

impl BecomesSetting for ethos_0_79::CodexSetting {
    fn setting(&self) -> Setting_Data {
        let value = match &self.codex_setting_value {
            ethos_0_79::CodexSettingValue::Boolean(value) => value.to_string(),
            ethos_0_79::CodexSettingValue::Integer(value) => value.to_string(),
            ethos_0_79::CodexSettingValue::Text(text) => {
                serde_json::Value::String(text.clone()).to_string()
            }
        };
        Setting_Data {
            setting_name: SettingName(self.codex_setting_key.0.clone()),
            setting_value: SettingValue(value),
        }
    }
}

/// What the upgrade writes beyond the families it converts.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PostPlan {
    pub(crate) claude: HarnessFeatures,
    pub(crate) codex: HarnessFeatures,
    /// The features to append to each permaflow's leave-outs, by its address
    /// key, in the order it left the groups out.
    pub(crate) leave_outs: Vec<(String, Vec<FeatureName>)>,
    /// The pins of the launches in flight, by launch request id.
    pub(crate) pins: Vec<StoredLaunchEffectsPin>,
}

/// How the plan the upgrade writes beyond the families it converts is drawn.
pub(crate) trait DrawsPostPlan: Sized {
    /// The two declarations, the Codex one holding each group as a feature.
    /// A group named as a feature of the restored Codex declaration, with
    /// other effects, has no faithful mapping: the declaration would hold
    /// two features of one name, or the group would lose its settings.
    fn declarations(
        groups: &CodexToolGroups,
    ) -> Result<(HarnessFeatures, HarnessFeatures), Vec<UnfaithfulRecord>>;

    /// The whole plan for the launch attempts a store holds, as the current
    /// layout holds them.
    fn drawn(
        attempts: &[LaunchAttempt],
        groups: &CodexToolGroups,
    ) -> Result<Self, Vec<UnfaithfulRecord>>;
}

/// The steps of drawing the plan.
trait PlansPostPlanSteps {
    /// The naming of a group a permaflow left out that no configuration
    /// held. 0.79 passed it over, and it has no faithful 0.80 form: neither a
    /// leave-out no declaration holds nor its absence. Each is named.
    fn undefined_groups_left_out(groups: &CodexToolGroups) -> Vec<UnfaithfulRecord>;

    /// A group a permaflow left out, as a leave-out it names, once. Every
    /// group named here is defined: an undefined one refused the open.
    fn leaving_groups_out(&mut self, groups: &CodexToolGroups);

    fn features_of(&self, harness: &HarnessKind) -> &[Feature];

    /// The effects a launch's leave-outs compose under the restored
    /// declarations: of the harness the launch names, or, where it names
    /// none yet, of the one that declares every leave-out.
    fn composed(
        &self,
        harness: Option<HarnessKind>,
        leave_outs: &[LeaveOut],
    ) -> Result<ComposedEffects, FeatureName>;

    /// The pin of each launch that has leave-outs, the effects they compose,
    /// and of each launch that has settings pinned, those settings after
    /// them: a setting of a name the composition holds takes the pinned
    /// value, where the Codex config map took it in 0.79.
    fn pinning_launches(
        &mut self,
        attempts: &[LaunchAttempt],
        groups: &CodexToolGroups,
    ) -> Result<(), Vec<UnfaithfulRecord>>;
}

impl DrawsPostPlan for PostPlan {
    fn declarations(
        groups: &CodexToolGroups,
    ) -> Result<(HarnessFeatures, HarnessFeatures), Vec<UnfaithfulRecord>> {
        let claude = Hardwired0_79::claude();
        let mut codex = Hardwired0_79::codex();
        let mut offenders = Vec::new();
        for group in &groups.groups {
            let effects: Vec<Effect> = group
                .settings
                .iter()
                .cloned()
                .map(Effect::Setting)
                .collect();
            let declared = codex
                .feature_vector
                .iter()
                .find(|feature| feature.feature_name.0 == group.name);
            match declared {
                Some(feature) if feature.effect_vector == effects => {}
                Some(_) => offenders.push(UnfaithfulRecord {
                    table: CODEX_TOOL_GROUP_TABLE.to_owned(),
                    key: group.name.clone(),
                    cause: Unfaithful::CollidingCodexToolGroup(group.name.clone()),
                }),
                None => codex.feature_vector.push(Feature {
                    feature_name: FeatureName(group.name.clone()),
                    effect_vector: effects,
                }),
            }
        }
        if offenders.is_empty() {
            Ok((claude, codex))
        } else {
            Err(offenders)
        }
    }

    fn drawn(
        attempts: &[LaunchAttempt],
        groups: &CodexToolGroups,
    ) -> Result<Self, Vec<UnfaithfulRecord>> {
        // Every record with no faithful form is named in one refusal: the
        // colliding groups and the undefined groups left out alike.
        let (claude, codex) = match (
            Self::declarations(groups),
            Self::undefined_groups_left_out(groups),
        ) {
            (Ok(declared), undefined) if undefined.is_empty() => declared,
            (declared, undefined) => {
                return Err(declared
                    .err()
                    .unwrap_or_default()
                    .into_iter()
                    .chain(undefined)
                    .collect());
            }
        };
        let mut plan = Self {
            claude,
            codex,
            leave_outs: Vec::new(),
            pins: Vec::new(),
        };
        plan.leaving_groups_out(groups);
        plan.pinning_launches(attempts, groups)?;
        Ok(plan)
    }
}

impl PlansPostPlanSteps for PostPlan {
    fn undefined_groups_left_out(groups: &CodexToolGroups) -> Vec<UnfaithfulRecord> {
        groups
            .left_out
            .iter()
            .flat_map(|(address, names)| {
                names
                    .iter()
                    .filter(|name| !groups.groups.iter().any(|group| &group.name == *name))
                    .map(|name| UnfaithfulRecord {
                        table: CODEX_TOOL_GROUPS_LEFT_OUT_TABLE.to_owned(),
                        key: address.clone(),
                        cause: Unfaithful::UndefinedCodexToolGroup(name.clone()),
                    })
            })
            .collect()
    }

    fn leaving_groups_out(&mut self, groups: &CodexToolGroups) {
        for (address, names) in &groups.left_out {
            let mut leave_outs: Vec<FeatureName> = Vec::new();
            for name in names {
                if !leave_outs.iter().any(|known| &known.0 == name) {
                    leave_outs.push(FeatureName(name.clone()));
                }
            }
            if !leave_outs.is_empty() {
                self.leave_outs.push((address.clone(), leave_outs));
            }
        }
    }

    fn features_of(&self, harness: &HarnessKind) -> &[Feature] {
        match harness {
            HarnessKind::Claude => &self.claude.feature_vector,
            HarnessKind::Codex => &self.codex.feature_vector,
        }
    }

    fn composed(
        &self,
        harness: Option<HarnessKind>,
        leave_outs: &[LeaveOut],
    ) -> Result<ComposedEffects, FeatureName> {
        match harness {
            Some(harness) => FlowStore::composed_effects(self.features_of(&harness), leave_outs),
            None => FlowStore::composed_effects(self.features_of(&HarnessKind::Claude), leave_outs)
                .or_else(|_| {
                    FlowStore::composed_effects(self.features_of(&HarnessKind::Codex), leave_outs)
                })
                .map_err(|_| {
                    leave_outs
                        .iter()
                        .map(|leave_out| &leave_out.0)
                        .find(|name| {
                            [HarnessKind::Claude, HarnessKind::Codex]
                                .iter()
                                .all(|harness| {
                                    !self
                                        .features_of(harness)
                                        .iter()
                                        .any(|feature| &feature.feature_name == *name)
                                })
                        })
                        .or(leave_outs.first().map(|leave_out| &leave_out.0))
                        .cloned()
                        .unwrap_or_else(|| FeatureName(String::new()))
                }),
        }
    }

    fn pinning_launches(
        &mut self,
        attempts: &[LaunchAttempt],
        groups: &CodexToolGroups,
    ) -> Result<(), Vec<UnfaithfulRecord>> {
        let mut pins: Vec<StoredLaunchEffectsPin> = Vec::new();
        let mut offenders = Vec::new();
        for attempt in attempts {
            let request = attempt.launch_request_id.0.clone();
            let leave_outs = attempt
                .prompt_delivery_intent_option
                .as_ref()
                .map(|intent| intent.leave_outs.0.clone())
                .or_else(|| {
                    attempt
                        .launch_profile
                        .leave_outs_option
                        .as_ref()
                        .map(|leave_outs| leave_outs.0.clone())
                })
                .unwrap_or_default();
            if leave_outs.is_empty() {
                continue;
            }
            let harness = attempt
                .prompt_delivery_intent_option
                .as_ref()
                .map(|intent| intent.harness_kind.clone())
                .or_else(|| {
                    attempt
                        .native_launch_intent_option
                        .as_ref()
                        .map(|intent| intent.harness_kind.clone())
                });
            match self.composed(harness, &leave_outs) {
                Ok(ComposedEffects(effects)) => pins.push(StoredLaunchEffectsPin {
                    launch_request_id: request,
                    effects,
                }),
                Err(missing) => offenders.push(UnfaithfulRecord {
                    table: LAUNCH_ATTEMPT_TABLE.to_owned(),
                    key: request,
                    cause: Unfaithful::UndeclaredFeature(missing.0),
                }),
            }
        }
        if !offenders.is_empty() {
            return Err(offenders);
        }
        for (request, settings) in &groups.pins {
            let at = pins
                .iter()
                .position(|pin| &pin.launch_request_id == request);
            let pin = match at {
                Some(at) => &mut pins[at],
                None => {
                    pins.push(StoredLaunchEffectsPin {
                        launch_request_id: request.clone(),
                        effects: Vec::new(),
                    });
                    let last = pins.len() - 1;
                    &mut pins[last]
                }
            };
            for setting in settings {
                let held = pin.effects.iter_mut().find_map(|effect| match effect {
                    Effect::Setting(held) if held.setting_name == setting.setting_name => {
                        Some(held)
                    }
                    _ => None,
                });
                match held {
                    Some(held) => held.setting_value = setting.setting_value.clone(),
                    None => pin.effects.push(Effect::Setting(setting.clone())),
                }
            }
        }
        pins.sort_by(|left, right| left.launch_request_id.cmp(&right.launch_request_id));
        self.pins = pins;
        Ok(())
    }
}
