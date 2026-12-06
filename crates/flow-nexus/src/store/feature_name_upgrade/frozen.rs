//! The records of the families Flow 0.79 wrote and 0.80 changes, as 0.79
//! archived them, and what each becomes.
//!
//! A frozen record is built from the retained crates that hold the 0.79
//! wire exactly: `signal-flow-081` is the signal-flow Flow 0.79 linked up to
//! the send acceptance, which no stored family below holds, `retained-meta-118`
//! is its meta contract, and both are built on the flow-ethos of Flow 0.79,
//! `retained-flow-ethos-harness-features`. Where 0.79's record holds a type
//! the two declare identically, the frozen record holds the current type.
//! Pinned bytes in the tests hold each layout, so a change to a retained
//! crate cannot silently change what is read.
//!
//! The one declaration that changed is the leave-out: a closed enum of 26
//! variants in 0.79, a feature name now, and with it the leave-out refusal,
//! three variants then and one now. A leave-out becomes the feature of its
//! name, by the rule the retained wires read it with. A refusal that
//! `NotForHarness` made becomes the refusal of an undeclared feature, which
//! is what it said. `Indispensable` and `NeedsWorkflowLeftOut` have no
//! counterpart: a record that holds one is not converted.

use super::{Unfaithful, cross};
use crate::generated::memory::{
    LaunchOutcome, OrderedReplacement, PromptSha256, Predecessor, RefreshCaller, Replacement,
    ReplacementOrder, StoredLaunchAttempt, StoredLaunchOutcome, StoredMetaMetaflowConfiguration,
    SupersededHandover,
};
use crate::generated::starter::{LaunchedRecord, ReplacedRecord};
use crate::herdr::launch::NoPaneEvidence;
use crate::retained_ordinary::ProjectsToCurrent;
use crate::store::{FlowStore, ReadsFlowMemory as _};
use crate::store::launch_no_pane::LaunchNoPaneRecord;
use crate::store::launch_reservation_owner::{ClaimAttemptPhase, LaunchClaimAttempt};
use crate::store::native_absence::{NativeAbsence, NativeAbsenceRecord};
use crate::store::ordered_replacement::OrderedLaunch;
use crate::store::unbegun_launch::{UnbegunLaunch, UnbegunOrigin};
use ::retained_meta_118 as meta_0_118;
use retained_flow_ethos_harness_features as ethos_0_79;
use rkyv::{Archive, Deserialize as RkyvDeserialize, Serialize as RkyvSerialize};
use sema_engine::{
    Decision, EngineRecord, MemoryDefinition, MemoryVersion, RecordKey, SchemaHash, UpgradeFrom,
};
use signal_flow as current;
use signal_flow_081 as ordinary_0_81;

pub(crate) const METAFLOW_CONFIGURATION_SCHEMA_V10: &str =
    "flow-nexus-meta-metaflow-configuration-v10";
pub(crate) const LAUNCH_ATTEMPT_SCHEMA_V5: &str = "flow-nexus-launch-attempt-v5";
pub(crate) const LAUNCH_OUTCOME_SCHEMA_V11: &str = "flow-nexus-launch-outcome-v11";
pub(crate) const ORDERED_REPLACEMENT_SCHEMA_V2: &str = "flow-nexus-ordered-replacement-v2";
pub(crate) const UNBEGUN_LAUNCH_SCHEMA_V1: &str = "flow-nexus-unbegun-launch-v1";
pub(crate) const LAUNCH_CLAIM_ATTEMPT_SCHEMA_V1: &str = "flow-nexus-launch-claim-attempt-v1";
pub(crate) const LAUNCH_NO_PANE_SCHEMA_V1: &str = "flow-nexus-launch-no-pane-v1";
pub(crate) const NATIVE_ABSENCE_SCHEMA_V1: &str = "flow-nexus-native-absence-v1";
pub(crate) const CODEX_TOOL_GROUP_SCHEMA_V1: &str = "flow-nexus-meta-codex-tool-groups-v1";
pub(crate) const CODEX_TOOL_GROUPS_LEFT_OUT_SCHEMA_V1: &str =
    "flow-nexus-meta-codex-tool-groups-left-out-v1";
pub(crate) const CODEX_SETTINGS_PIN_SCHEMA_V1: &str = "flow-nexus-codex-setting-pins-v1";

/// A 0.79 record and the current record it becomes, or the reason it
/// becomes none.
pub(crate) trait BecomesCurrent {
    type Current;
    fn current_record(&self) -> Result<Self::Current, Unfaithful>;
}

/// Declares one 0.79 record: its key and its identity.
macro_rules! frozen_record {
    ($record:ident, $version:expr, $label:expr, |$row:ident| $key:expr) => {
        impl EngineRecord for $record {
            fn record_key(&self) -> RecordKey {
                let $row = self;
                RecordKey::new($key)
            }
        }
        impl MemoryDefinition for $record {
            fn memory_version() -> MemoryVersion {
                MemoryVersion::new($version)
            }
            fn schema_hash() -> SchemaHash {
                SchemaHash::for_label($label)
            }
        }
    };
}

/// The conversion the engine runs on each row of a family it upgrades.
macro_rules! upgrades_by_conversion {
    ($before:ident => $current:ty) => {
        impl UpgradeFrom<$before> for $current {
            type Refusal = Unfaithful;
            fn upgrade_from(before: $before) -> Decision<Self, Self::Refusal> {
                match before.current_record() {
                    Ok(current) => Decision::Ready(current),
                    Err(refusal) => Decision::Refused(refusal),
                }
            }
        }
    };
}

/// The old leave-out as the feature of its name.
fn leave_out(old: &ordinary_0_81::LeaveOut) -> Result<current::LeaveOut, Unfaithful> {
    old.to_current()
        .map_err(|failure| Unfaithful::Undecodable(format!("{failure:?}")))
}

fn leave_outs(old: &ordinary_0_81::LeaveOuts) -> Result<current::LeaveOuts, Unfaithful> {
    Ok(current::LeaveOuts(
        old.0.iter().map(leave_out).collect::<Result<_, _>>()?,
    ))
}

fn leave_out_refusal(
    old: &ordinary_0_81::LeaveOutRefusal,
) -> Result<current::LeaveOutRefusal, Unfaithful> {
    match old {
        ordinary_0_81::LeaveOutRefusal::NotForHarness(refused) => {
            Ok(current::LeaveOutRefusal::UnknownFeature(leave_out(refused)?))
        }
        ordinary_0_81::LeaveOutRefusal::Indispensable(refused) => {
            Err(Unfaithful::Indispensable(format!("{refused:?}")))
        }
        ordinary_0_81::LeaveOutRefusal::NeedsWorkflowLeftOut(refused) => {
            Err(Unfaithful::NeedsWorkflowLeftOut(format!("{refused:?}")))
        }
    }
}

fn start_rejection(
    old: &ordinary_0_81::StartRejection,
) -> Result<current::StartRejection, Unfaithful> {
    use current::StartRejection as Now;
    use ordinary_0_81::StartRejection as Then;
    Ok(match old {
        Then::CompositionRefused(refusal) => Now::CompositionRefused(cross(refusal)?),
        Then::MalformedHarnessFlags(refusal) => Now::MalformedHarnessFlags(cross(refusal)?),
        Then::LaunchRequestConflict => Now::LaunchRequestConflict,
        Then::LaunchPersistenceRefused => Now::LaunchPersistenceRefused,
        Then::NativeLaunchRefused(refusal) => Now::NativeLaunchRefused(cross(refusal)?),
        Then::BindingRefused(refusal) => Now::BindingRefused(cross(refusal)?),
        Then::RegistrationRefused(refusal) => Now::RegistrationRefused(cross(refusal)?),
        Then::IntentPersistenceRefused => Now::IntentPersistenceRefused,
        Then::OriginUnavailable => Now::OriginUnavailable,
        Then::AddressAwake => Now::AddressAwake,
        Then::ContextRefused(refusal) => Now::ContextRefused(cross(refusal)?),
        Then::LeaveOutRefused(refusal) => Now::LeaveOutRefused(leave_out_refusal(refusal)?),
        Then::HarnessSpawnRefused(refusal) => Now::HarnessSpawnRefused(cross(refusal)?),
        Then::ModelRefused(refusal) => Now::ModelRefused(cross(refusal)?),
        Then::Undeclared => Now::Undeclared,
        Then::TopicRefused(topic) => Now::TopicRefused(cross(topic)?),
        Then::ToolCatalogRefused(refusal) => Now::ToolCatalogRefused(cross(refusal)?),
        Then::ParkedLaunchDropped => Now::ParkedLaunchDropped,
        Then::StartRequired => Now::StartRequired,
    })
}

fn replace_rejection(
    old: &ordinary_0_81::ReplaceRejection,
) -> Result<current::ReplaceRejection, Unfaithful> {
    use current::ReplaceRejection as Now;
    use ordinary_0_81::ReplaceRejection as Then;
    Ok(match old {
        Then::PredecessorAbsent => Now::PredecessorAbsent,
        Then::UnknownPredecessor => Now::UnknownPredecessor,
        Then::PredecessorStopped => Now::PredecessorStopped,
        Then::LaunchRefused(rejection) => Now::LaunchRefused(start_rejection(rejection)?),
        Then::Locked => Now::Locked,
    })
}

fn launch_profile(
    old: &ordinary_0_81::LaunchProfile,
) -> Result<current::LaunchProfile, Unfaithful> {
    Ok(current::LaunchProfile {
        launch_request_id: cross(&old.launch_request_id)?,
        system_modules: cross(&old.system_modules)?,
        prompt_modules: cross(&old.prompt_modules)?,
        remembering: cross(&old.remembering)?,
        address: cross(&old.address)?,
        model_name: cross(&old.model_name)?,
        effort: cross(&old.effort)?,
        flow_id_option: cross(&old.flow_id_option)?,
        herdr_session_name: cross(&old.herdr_session_name)?,
        leave_outs_option: old.leave_outs_option.as_ref().map(leave_outs).transpose()?,
        flow_kind: cross(&old.flow_kind)?,
        tool_set: cross(&old.tool_set)?,
        instruction_prompt: cross(&old.instruction_prompt)?,
    })
}

fn prompt_delivery_intent(
    old: &ordinary_0_81::PromptDeliveryIntent,
) -> Result<current::PromptDeliveryIntent, Unfaithful> {
    Ok(current::PromptDeliveryIntent {
        launch_request_id: cross(&old.launch_request_id)?,
        prompt_sha256: cross(&old.prompt_sha256)?,
        flow_id: cross(&old.flow_id)?,
        native_session_id: cross(&old.native_session_id)?,
        harness_kind: cross(&old.harness_kind)?,
        model_name: cross(&old.model_name)?,
        effort: cross(&old.effort)?,
        prompt_sha256_vector: cross(&old.prompt_sha256_vector)?,
        parts_submitted: cross(&old.parts_submitted)?,
        stops_reported: cross(&old.stops_reported)?,
        leave_outs: leave_outs(&old.leave_outs)?,
        herdr_pane_binding: cross(&old.herdr_pane_binding)?,
        native_transcript_boundary: cross(&old.native_transcript_boundary)?,
    })
}

fn prompt_delivery_result(
    old: &ordinary_0_81::PromptDeliveryResult,
) -> Result<current::PromptDeliveryResult, Unfaithful> {
    Ok(match old {
        ordinary_0_81::PromptDeliveryResult::Observed(receipt) => {
            current::PromptDeliveryResult::Observed(cross(receipt)?)
        }
        ordinary_0_81::PromptDeliveryResult::Ambiguous(intent) => {
            current::PromptDeliveryResult::Ambiguous(prompt_delivery_intent(intent)?)
        }
    })
}

fn launch_attempt(
    old: &ordinary_0_81::LaunchAttempt,
) -> Result<current::LaunchAttempt, Unfaithful> {
    Ok(current::LaunchAttempt {
        launch_request_id: cross(&old.launch_request_id)?,
        launch_profile: launch_profile(&old.launch_profile)?,
        prompt_sha256: cross(&old.prompt_sha256)?,
        origin: cross(&old.origin)?,
        launch_attempt_phase: cross(&old.launch_attempt_phase)?,
        native_launch_intent_option: cross(&old.native_launch_intent_option)?,
        native_launch_binding_option: cross(&old.native_launch_binding_option)?,
        registration_acknowledgement_option: cross(&old.registration_acknowledgement_option)?,
        prompt_delivery_intent_option: old
            .prompt_delivery_intent_option
            .as_ref()
            .map(prompt_delivery_intent)
            .transpose()?,
        prompt_delivery_result_option: old
            .prompt_delivery_result_option
            .as_ref()
            .map(prompt_delivery_result)
            .transpose()?,
    })
}

/// The key a permaflow or an ordered replacement is stored under, from the
/// address as 0.79 archived it.
pub(super) fn address_key(address: &ethos_0_79::Address) -> String {
    cross::<_, current::Address>(address)
        .map(|address| FlowStore::address_record_key(&address))
        .unwrap_or_default()
}

/// A permaflow's declaration as 0.79 stored it (v10).
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct StoredMetaMetaflowConfigurationBefore {
    pub(crate) configure_metaflow: meta_0_118::ConfigureMetaflow,
}
frozen_record!(
    StoredMetaMetaflowConfigurationBefore,
    10,
    METAFLOW_CONFIGURATION_SCHEMA_V10,
    |row| address_key(&row.configure_metaflow.address)
);

impl BecomesCurrent for StoredMetaMetaflowConfigurationBefore {
    type Current = StoredMetaMetaflowConfiguration;
    fn current_record(&self) -> Result<Self::Current, Unfaithful> {
        let old = &self.configure_metaflow;
        Ok(StoredMetaMetaflowConfiguration {
            configure_metaflow: meta_signal_flow::ConfigureMetaflow {
                address: cross(&old.address)?,
                role: cross(&old.role)?,
                root_option: cross(&old.root_option)?,
                leave_outs: leave_outs(&old.leave_outs)?,
                system_modules: cross(&old.system_modules)?,
                prompt_modules: cross(&old.prompt_modules)?,
                flow_kind: cross(&old.flow_kind)?,
                tool_set: cross(&old.tool_set)?,
                continuity: cross(&old.continuity)?,
                refresh_mode: cross(&old.refresh_mode)?,
                purpose: cross(&old.purpose)?,
                records: cross(&old.records)?,
                effort: cross(&old.effort)?,
            },
        })
    }
}
upgrades_by_conversion!(StoredMetaMetaflowConfigurationBefore => StoredMetaMetaflowConfiguration);

/// A launch attempt as 0.79 stored it (v5).
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct StoredLaunchAttemptBefore {
    pub(crate) launch_attempt: ordinary_0_81::LaunchAttempt,
}
frozen_record!(
    StoredLaunchAttemptBefore,
    5,
    LAUNCH_ATTEMPT_SCHEMA_V5,
    |row| row.launch_attempt.launch_request_id.0.clone()
);

impl BecomesCurrent for StoredLaunchAttemptBefore {
    type Current = StoredLaunchAttempt;
    fn current_record(&self) -> Result<Self::Current, Unfaithful> {
        Ok(StoredLaunchAttempt {
            launch_attempt: launch_attempt(&self.launch_attempt)?,
        })
    }
}
upgrades_by_conversion!(StoredLaunchAttemptBefore => StoredLaunchAttempt);

/// A launch outcome as 0.79 stored it (v11).
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) enum LaunchOutcomeBefore {
    Started(LaunchedRecord),
    Replaced(ReplacedRecord),
    StartRejected(ordinary_0_81::StartRejection),
    ReplaceRejected(ordinary_0_81::ReplaceRejection),
    ReapPending(ReplacedRecord),
    HandoverPending(LaunchedRecord),
    HandoverSuperseded(SupersededHandover),
}

#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct StoredLaunchOutcomeBefore {
    pub(crate) launch_request_id: current::LaunchRequestId,
    pub(crate) launch_outcome: LaunchOutcomeBefore,
}
frozen_record!(
    StoredLaunchOutcomeBefore,
    11,
    LAUNCH_OUTCOME_SCHEMA_V11,
    |row| row.launch_request_id.0.clone()
);

fn launch_outcome(old: &LaunchOutcomeBefore) -> Result<LaunchOutcome, Unfaithful> {
    Ok(match old {
        LaunchOutcomeBefore::Started(record) => LaunchOutcome::Started(record.clone()),
        LaunchOutcomeBefore::Replaced(record) => LaunchOutcome::Replaced(record.clone()),
        LaunchOutcomeBefore::StartRejected(rejection) => {
            LaunchOutcome::StartRejected(start_rejection(rejection)?)
        }
        LaunchOutcomeBefore::ReplaceRejected(rejection) => {
            LaunchOutcome::ReplaceRejected(replace_rejection(rejection)?)
        }
        LaunchOutcomeBefore::ReapPending(record) => LaunchOutcome::ReapPending(record.clone()),
        LaunchOutcomeBefore::HandoverPending(record) => {
            LaunchOutcome::HandoverPending(record.clone())
        }
        LaunchOutcomeBefore::HandoverSuperseded(superseded) => {
            LaunchOutcome::HandoverSuperseded(superseded.clone())
        }
    })
}

impl BecomesCurrent for StoredLaunchOutcomeBefore {
    type Current = StoredLaunchOutcome;
    fn current_record(&self) -> Result<Self::Current, Unfaithful> {
        Ok(StoredLaunchOutcome {
            launch_request_id: self.launch_request_id.clone(),
            launch_outcome: launch_outcome(&self.launch_outcome)?,
        })
    }
}
upgrades_by_conversion!(StoredLaunchOutcomeBefore => StoredLaunchOutcome);

/// A launch an ordered replacement carries, as 0.79 stored it.
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct OrderedLaunchBefore {
    pub(crate) launch_profile: ordinary_0_81::LaunchProfile,
    pub(crate) origin: current::Origin,
    pub(crate) prompt_sha256: PromptSha256,
}

#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) enum ReplacementOrderBefore {
    Refresh(RefreshCaller),
    Launch(Box<OrderedLaunchBefore>),
    Restart,
}

/// An ordered replacement as 0.79 stored it (v2).
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct OrderedReplacementBefore {
    pub(crate) address: current::Address,
    pub(crate) predecessor: Predecessor,
    pub(crate) replacement_order: ReplacementOrderBefore,
}
frozen_record!(
    OrderedReplacementBefore,
    2,
    ORDERED_REPLACEMENT_SCHEMA_V2,
    |row| FlowStore::address_record_key(&row.address)
);

impl BecomesCurrent for OrderedReplacementBefore {
    type Current = OrderedReplacement;
    fn current_record(&self) -> Result<Self::Current, Unfaithful> {
        let replacement_order = match &self.replacement_order {
            ReplacementOrderBefore::Refresh(caller) => ReplacementOrder::Refresh(caller.clone()),
            ReplacementOrderBefore::Launch(launch) => {
                ReplacementOrder::Launch(Box::new(OrderedLaunch {
                    launch_profile: launch_profile(&launch.launch_profile)?,
                    origin: launch.origin.clone(),
                    prompt_sha256: launch.prompt_sha256.clone(),
                }))
            }
            ReplacementOrderBefore::Restart => ReplacementOrder::Restart,
        };
        Ok(OrderedReplacement {
            address: self.address.clone(),
            predecessor: self.predecessor.clone(),
            replacement_order,
        })
    }
}
upgrades_by_conversion!(OrderedReplacementBefore => OrderedReplacement);

/// A launch that has not begun, as 0.79 stored it (v1).
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct UnbegunLaunchBefore {
    pub(crate) profile: ordinary_0_81::LaunchProfile,
    pub(crate) origin: current::Origin,
    pub(crate) source: UnbegunOrigin,
}
frozen_record!(
    UnbegunLaunchBefore,
    1,
    UNBEGUN_LAUNCH_SCHEMA_V1,
    |row| row.profile.launch_request_id.0.clone()
);

impl BecomesCurrent for UnbegunLaunchBefore {
    type Current = UnbegunLaunch;
    fn current_record(&self) -> Result<Self::Current, Unfaithful> {
        Ok(UnbegunLaunch {
            profile: launch_profile(&self.profile)?,
            origin: self.origin.clone(),
            source: self.source.clone(),
        })
    }
}
upgrades_by_conversion!(UnbegunLaunchBefore => UnbegunLaunch);

/// A launch claim attempt as 0.79 stored it (v1). Step 2 changed the layout
/// of its refusal without moving its label.
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct LaunchClaimAttemptBefore {
    pub(crate) request: current::LaunchRequestId,
    pub(crate) native_session_id: current::NativeSessionId,
    pub(crate) flows_root: String,
    pub(crate) phase: ClaimAttemptPhase,
    pub(crate) refusal: Option<ordinary_0_81::StartRejection>,
}
frozen_record!(
    LaunchClaimAttemptBefore,
    1,
    LAUNCH_CLAIM_ATTEMPT_SCHEMA_V1,
    |row| row.request.0.clone()
);

impl BecomesCurrent for LaunchClaimAttemptBefore {
    type Current = LaunchClaimAttempt;
    fn current_record(&self) -> Result<Self::Current, Unfaithful> {
        Ok(LaunchClaimAttempt {
            request: self.request.clone(),
            native_session_id: self.native_session_id.clone(),
            flows_root: self.flows_root.clone(),
            phase: self.phase.clone(),
            refusal: self.refusal.as_ref().map(start_rejection).transpose()?,
        })
    }
}
upgrades_by_conversion!(LaunchClaimAttemptBefore => LaunchClaimAttempt);

/// A launch without a pane as 0.79 stored it (v1).
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct LaunchNoPaneRecordBefore {
    pub(crate) request: current::LaunchRequestId,
    pub(crate) evidence: NoPaneEvidence,
    pub(crate) intent: current::NativeLaunchIntent,
    pub(crate) replacement: Option<Replacement>,
    pub(crate) rejection: ordinary_0_81::StartRejection,
}
frozen_record!(
    LaunchNoPaneRecordBefore,
    1,
    LAUNCH_NO_PANE_SCHEMA_V1,
    |row| row.request.0.clone()
);

impl BecomesCurrent for LaunchNoPaneRecordBefore {
    type Current = LaunchNoPaneRecord;
    fn current_record(&self) -> Result<Self::Current, Unfaithful> {
        Ok(LaunchNoPaneRecord {
            request: self.request.clone(),
            evidence: self.evidence.clone(),
            intent: self.intent.clone(),
            replacement: self.replacement.clone(),
            rejection: start_rejection(&self.rejection)?,
        })
    }
}
upgrades_by_conversion!(LaunchNoPaneRecordBefore => LaunchNoPaneRecord);

/// A native absence as 0.79 stored it (v1).
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct NativeAbsenceRecordBefore {
    pub(crate) request: current::LaunchRequestId,
    pub(crate) proof: NativeAbsence,
    pub(crate) intent: current::NativeLaunchIntent,
    pub(crate) pane: current::HerdrPaneBinding,
    pub(crate) pane_done: bool,
    pub(crate) rejection: ordinary_0_81::StartRejection,
}
frozen_record!(
    NativeAbsenceRecordBefore,
    1,
    NATIVE_ABSENCE_SCHEMA_V1,
    |row| row.request.0.clone()
);

impl BecomesCurrent for NativeAbsenceRecordBefore {
    type Current = NativeAbsenceRecord;
    fn current_record(&self) -> Result<Self::Current, Unfaithful> {
        Ok(NativeAbsenceRecord {
            request: self.request.clone(),
            proof: self.proof.clone(),
            intent: self.intent.clone(),
            pane: self.pane.clone(),
            pane_done: self.pane_done,
            rejection: start_rejection(&self.rejection)?,
        })
    }
}
upgrades_by_conversion!(NativeAbsenceRecordBefore => NativeAbsenceRecord);

/// A Codex tool group as 0.79 stored it (v1), keyed by its name.
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct StoredCodexToolGroupBefore {
    pub(crate) group: ethos_0_79::CodexToolGroup,
}
frozen_record!(
    StoredCodexToolGroupBefore,
    1,
    CODEX_TOOL_GROUP_SCHEMA_V1,
    |row| row.group.codex_tool_group_name.0.clone()
);

/// The Codex tool groups a permaflow left out, as 0.79 stored them (v1),
/// keyed by its address.
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct StoredCodexToolGroupsLeftOutBefore {
    pub(crate) left_out: meta_0_118::CodexToolGroupsLeftOut,
}
frozen_record!(
    StoredCodexToolGroupsLeftOutBefore,
    1,
    CODEX_TOOL_GROUPS_LEFT_OUT_SCHEMA_V1,
    |row| address_key(&row.left_out.address)
);

/// The settings pinned to a launch, as 0.79 stored them (v1), keyed by its
/// launch request id.
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct StoredCodexSettingsPinBefore {
    pub(crate) launch_request_id: String,
    pub(crate) settings: Vec<ethos_0_79::CodexSetting>,
}
frozen_record!(
    StoredCodexSettingsPinBefore,
    1,
    CODEX_SETTINGS_PIN_SCHEMA_V1,
    |row| row.launch_request_id.clone()
);
