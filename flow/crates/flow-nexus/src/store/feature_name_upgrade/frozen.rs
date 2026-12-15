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

use super::Unfaithful;
use crate::generated::memory::{
    LaunchOutcome, OrderedReplacement, Predecessor, PromptSha256, RefreshCaller, Replacement,
    ReplacementOrder, StoredLaunchAttempt, StoredLaunchOutcome, StoredMetaMetaflowConfiguration,
    SupersededHandover,
};
use crate::generated::starter::{LaunchedRecord, ReplacedRecord};
use crate::herdr::launch::NoPaneEvidence;
use crate::retained_ordinary::{ProjectsToCurrent, cross};
use crate::store::launch_no_pane::LaunchNoPaneRecord;
use crate::store::launch_reservation_owner::{ClaimAttemptPhase, LaunchClaimAttempt};
use crate::store::native_absence::{NativeAbsence, NativeAbsenceRecord};
use crate::store::ordered_replacement::OrderedLaunch;
use crate::store::unbegun_launch::{UnbegunLaunch, UnbegunOrigin};
use crate::store::{FlowStore, ReadsFlowMemory as _};
use ::retained_meta_118 as meta_0_118;
use retained_flow_ethos_harness_features as ethos_0_79;
use rkyv::{Archive, Deserialize as RkyvDeserialize, Serialize as RkyvSerialize};
use sema_engine::{
    Decision, EngineRecord, MemoryDefinition, MemoryVersion, RecordKey, SchemaHash, UpgradeFrom,
};
use signal_flow as current;
use signal_flow_081 as ordinary_0_81;

// A leave-out as the 0.79 wire wrote it, a closed enum, read as the feature of
// its name: the one projection the records below reach, and where it is
// written now that no ordinary 0.81 entrance remains.
crate::retained_signal_types::project_leave_out!(ordinary_0_81; [ClaudeAiConnectors, ConfiguredMcpServers, AgentTool, ExplorePlanAgents, FileTools, WorkflowTool, ScheduleWakeupTool, ReportFindingsTool, ListAgentsTool, CronTools, WebTools, DeferredTools, SkillTool, BundledSkills, ClaudeMd, GitInstructions, AttributionReminder, UserSettings, ToolSearch, BashTool, CodexSkillListing, CodexAgentsMd, CodexCollaborationMode, CodexEnvironmentContext, CodexPermissions, CodexDeveloperInstructions]);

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
impl BecomesCurrent for ordinary_0_81::LeaveOut {
    type Current = current::LeaveOut;
    fn current_record(&self) -> Result<Self::Current, Unfaithful> {
        self.to_current()
            .map_err(|failure| Unfaithful::Undecodable(format!("{failure:?}")))
    }
}

impl BecomesCurrent for ordinary_0_81::LeaveOuts {
    type Current = current::LeaveOuts;
    fn current_record(&self) -> Result<Self::Current, Unfaithful> {
        Ok(current::LeaveOuts(
            self.0
                .iter()
                .map(BecomesCurrent::current_record)
                .collect::<Result<_, _>>()?,
        ))
    }
}

impl BecomesCurrent for ordinary_0_81::LeaveOutRefusal {
    type Current = current::LeaveOutRefusal;
    fn current_record(&self) -> Result<Self::Current, Unfaithful> {
        match self {
            Self::NotForHarness(refused) => Ok(current::LeaveOutRefusal(refused.current_record()?)),
            Self::Indispensable(refused) => Err(Unfaithful::Indispensable(format!("{refused:?}"))),
            Self::NeedsWorkflowLeftOut(refused) => {
                Err(Unfaithful::NeedsWorkflowLeftOut(format!("{refused:?}")))
            }
        }
    }
}

impl BecomesCurrent for ordinary_0_81::StartRejection {
    type Current = current::StartRejection;
    fn current_record(&self) -> Result<Self::Current, Unfaithful> {
        use current::StartRejection as Now;
        use ordinary_0_81::StartRejection as Then;
        Ok(match self {
            Then::CompositionRefused(refusal) => Now::CompositionRefused(cross!(refusal)),
            Then::MalformedHarnessFlags(refusal) => Now::MalformedHarnessFlags(cross!(refusal)),
            Then::LaunchRequestConflict => Now::LaunchRequestConflict,
            Then::LaunchPersistenceRefused => Now::LaunchPersistenceRefused,
            Then::NativeLaunchRefused(refusal) => Now::NativeLaunchRefused(cross!(refusal)),
            Then::BindingRefused(refusal) => Now::BindingRefused(cross!(refusal)),
            Then::RegistrationRefused(refusal) => Now::RegistrationRefused(cross!(refusal)),
            Then::IntentPersistenceRefused => Now::IntentPersistenceRefused,
            Then::OriginUnavailable => Now::OriginUnavailable,
            Then::AddressAwake => Now::AddressAwake,
            Then::ContextRefused(refusal) => Now::ContextRefused(cross!(refusal)),
            Then::LeaveOutRefused(refusal) => Now::LeaveOutRefused(refusal.current_record()?),
            Then::HarnessSpawnRefused(refusal) => Now::HarnessSpawnRefused(cross!(refusal)),
            Then::ModelRefused(refusal) => Now::ModelRefused(cross!(refusal)),
            Then::Undeclared => Now::Undeclared,
            Then::TopicRefused(topic) => Now::TopicRefused(cross!(topic)),
            // The old refusal is an enum of one variant over its payload; the
            // current one is that payload as a struct, so it is built field by
            // field, each field of a declaration the two pins share.
            Then::ToolCatalogRefused(ordinary_0_81::ToolCatalogRefusal::Unenforceable(refusal)) => {
                Now::ToolCatalogRefused(current::ToolCatalogRefusal {
                    harness_kind: cross!(&refusal.harness_kind),
                    tool_catalog_observation: cross!(&refusal.tool_catalog_observation),
                })
            }
            Then::ParkedLaunchDropped => Now::ParkedLaunchDropped,
            Then::StartRequired => Now::StartRequired,
        })
    }
}

impl BecomesCurrent for ordinary_0_81::ReplaceRejection {
    type Current = current::ReplaceRejection;
    fn current_record(&self) -> Result<Self::Current, Unfaithful> {
        use current::ReplaceRejection as Now;
        use ordinary_0_81::ReplaceRejection as Then;
        Ok(match self {
            Then::PredecessorAbsent => Now::PredecessorAbsent,
            Then::UnknownPredecessor => Now::UnknownPredecessor,
            Then::PredecessorStopped => Now::PredecessorStopped,
            Then::LaunchRefused(rejection) => Now::LaunchRefused(rejection.current_record()?),
            Then::Locked => Now::Locked,
        })
    }
}

impl BecomesCurrent for ordinary_0_81::LaunchProfile {
    type Current = current::LaunchProfile;
    fn current_record(&self) -> Result<Self::Current, Unfaithful> {
        Ok(current::LaunchProfile {
            launch_request_id: cross!(&self.launch_request_id),
            system_modules: cross!(&self.system_modules),
            prompt_modules: cross!(&self.prompt_modules),
            remembering: cross!(&self.remembering),
            address: cross!(&self.address),
            model_name: cross!(&self.model_name),
            effort: cross!(&self.effort),
            flow_id_option: cross!(&self.flow_id_option),
            herdr_session_name: cross!(&self.herdr_session_name),
            leave_outs_option: self
                .leave_outs_option
                .as_ref()
                .map(BecomesCurrent::current_record)
                .transpose()?,
            flow_kind: cross!(&self.flow_kind),
            tool_set: cross!(&self.tool_set),
            instruction_prompt: cross!(&self.instruction_prompt),
        })
    }
}

impl BecomesCurrent for ordinary_0_81::PromptDeliveryIntent {
    type Current = current::PromptDeliveryIntent;
    fn current_record(&self) -> Result<Self::Current, Unfaithful> {
        Ok(current::PromptDeliveryIntent {
            launch_request_id: cross!(&self.launch_request_id),
            prompt_sha256: cross!(&self.prompt_sha256),
            flow_id: cross!(&self.flow_id),
            native_session_id: cross!(&self.native_session_id),
            harness_kind: cross!(&self.harness_kind),
            model_name: cross!(&self.model_name),
            effort: cross!(&self.effort),
            prompt_sha256_vector: cross!(&self.prompt_sha256_vector),
            parts_submitted: cross!(&self.parts_submitted),
            stops_reported: cross!(&self.stops_reported),
            leave_outs: self.leave_outs.current_record()?,
            herdr_pane_binding: cross!(&self.herdr_pane_binding),
            native_transcript_boundary: cross!(&self.native_transcript_boundary),
        })
    }
}

impl BecomesCurrent for ordinary_0_81::PromptDeliveryResult {
    type Current = current::PromptDeliveryResult;
    fn current_record(&self) -> Result<Self::Current, Unfaithful> {
        Ok(match self {
            Self::Observed(receipt) => current::PromptDeliveryResult::Observed(cross!(receipt)),
            Self::Ambiguous(intent) => {
                current::PromptDeliveryResult::Ambiguous(intent.current_record()?)
            }
        })
    }
}

impl BecomesCurrent for ordinary_0_81::LaunchAttempt {
    type Current = current::LaunchAttempt;
    fn current_record(&self) -> Result<Self::Current, Unfaithful> {
        Ok(current::LaunchAttempt {
            launch_request_id: cross!(&self.launch_request_id),
            launch_profile: self.launch_profile.current_record()?,
            prompt_sha256: cross!(&self.prompt_sha256),
            origin: cross!(&self.origin),
            launch_attempt_phase: cross!(&self.launch_attempt_phase),
            native_launch_intent_option: cross!(&self.native_launch_intent_option),
            native_launch_binding_option: cross!(&self.native_launch_binding_option),
            registration_acknowledgement_option: cross!(&self.registration_acknowledgement_option),
            prompt_delivery_intent_option: self
                .prompt_delivery_intent_option
                .as_ref()
                .map(BecomesCurrent::current_record)
                .transpose()?,
            prompt_delivery_result_option: self
                .prompt_delivery_result_option
                .as_ref()
                .map(BecomesCurrent::current_record)
                .transpose()?,
        })
    }
}

/// The 0.79 address, as the current one of the same declaration.
impl BecomesCurrent for ethos_0_79::Address {
    type Current = current::Address;
    fn current_record(&self) -> Result<Self::Current, Unfaithful> {
        Ok(cross!(self))
    }
}

/// The key a permaflow or an ordered replacement is stored under, from the
/// address as 0.79 archived it.
pub(crate) trait KeysOldAddress {
    fn address_key(&self) -> String;
}

impl KeysOldAddress for ethos_0_79::Address {
    fn address_key(&self) -> String {
        self.current_record()
            .map(|address| FlowStore::address_record_key(&address))
            .unwrap_or_default()
    }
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
    |row| row.configure_metaflow.address.address_key()
);

impl BecomesCurrent for StoredMetaMetaflowConfigurationBefore {
    type Current = StoredMetaMetaflowConfiguration;
    fn current_record(&self) -> Result<Self::Current, Unfaithful> {
        let old = &self.configure_metaflow;
        Ok(StoredMetaMetaflowConfiguration {
            configure_metaflow: meta_signal_flow::ConfigureMetaflow {
                address: cross!(&old.address),
                faculty: {
                    use crate::faculty_crossing::BecomesFaculty;
                    old.role.faculty()?
                },
                root_option: cross!(&old.root_option),
                leave_outs: old.leave_outs.current_record()?,
                system_modules: cross!(&old.system_modules),
                prompt_modules: cross!(&old.prompt_modules),
                flow_kind: cross!(&old.flow_kind),
                tool_set: cross!(&old.tool_set),
                continuity: cross!(&old.continuity),
                refresh_mode: cross!(&old.refresh_mode),
                purpose: cross!(&old.purpose),
                records: cross!(&old.records),
                effort: cross!(&old.effort),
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
            launch_attempt: self.launch_attempt.current_record()?,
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

impl BecomesCurrent for LaunchOutcomeBefore {
    type Current = LaunchOutcome;
    fn current_record(&self) -> Result<Self::Current, Unfaithful> {
        Ok(match self {
            Self::Started(record) => LaunchOutcome::Started(record.clone()),
            Self::Replaced(record) => LaunchOutcome::Replaced(record.clone()),
            Self::StartRejected(rejection) => {
                LaunchOutcome::StartRejected(rejection.current_record()?)
            }
            Self::ReplaceRejected(rejection) => {
                LaunchOutcome::ReplaceRejected(rejection.current_record()?)
            }
            Self::ReapPending(record) => LaunchOutcome::ReapPending(record.clone()),
            Self::HandoverPending(record) => LaunchOutcome::HandoverPending(record.clone()),
            Self::HandoverSuperseded(superseded) => {
                LaunchOutcome::HandoverSuperseded(superseded.clone())
            }
        })
    }
}

impl BecomesCurrent for StoredLaunchOutcomeBefore {
    type Current = StoredLaunchOutcome;
    fn current_record(&self) -> Result<Self::Current, Unfaithful> {
        Ok(StoredLaunchOutcome {
            launch_request_id: self.launch_request_id.clone(),
            launch_outcome: self.launch_outcome.current_record()?,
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
                    launch_profile: launch.launch_profile.current_record()?,
                    origin: launch.origin.clone(),
                    prompt_sha256: launch.prompt_sha256.clone(),
                }))
            }
            ReplacementOrderBefore::Restart => ReplacementOrder::HarnessReset,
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
frozen_record!(UnbegunLaunchBefore, 1, UNBEGUN_LAUNCH_SCHEMA_V1, |row| row
    .profile
    .launch_request_id
    .0
    .clone());

impl BecomesCurrent for UnbegunLaunchBefore {
    type Current = UnbegunLaunch;
    fn current_record(&self) -> Result<Self::Current, Unfaithful> {
        Ok(UnbegunLaunch {
            profile: self.profile.current_record()?,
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
            refusal: self
                .refusal
                .as_ref()
                .map(BecomesCurrent::current_record)
                .transpose()?,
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
            rejection: self.rejection.current_record()?,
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
            rejection: self.rejection.current_record()?,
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
    |row| row.left_out.address.address_key()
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
