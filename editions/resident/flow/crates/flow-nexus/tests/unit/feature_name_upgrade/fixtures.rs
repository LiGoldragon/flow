//! A store as 0.78 and 0.79 wrote it, planted for the upgrade's tests, and
//! the rows it becomes.
//!
//! A frozen row is the 0.79 value; the current row beside it is written out
//! by hand, so that the test compares the upgrade with what the rule says
//! and not with itself. A frozen row is built from its current value where
//! the layout is the same, and its leave-outs, the one declaration that
//! changed, are then set on the frozen row alone.

use crate::generated::memory::{
    LaunchOutcome, OrderedReplacement, Predecessor, PromptSha256, RefreshCaller, Replacement,
    ReplacementOrder, StoredLaunchAttempt, StoredLaunchOutcome, StoredMetaMetaflowConfiguration,
};
use crate::herdr::launch::NoPaneEvidence;
use crate::retained_ordinary::cross;
use crate::store::faculty_fixture::NamesFixtureFaculty as _;
use crate::store::feature_name_upgrade::frozen::{
    LaunchClaimAttemptBefore, LaunchNoPaneRecordBefore, LaunchOutcomeBefore,
    NativeAbsenceRecordBefore, OrderedLaunchBefore, OrderedReplacementBefore,
    ReplacementOrderBefore, StoredCodexSettingsPinBefore, StoredCodexToolGroupBefore,
    StoredCodexToolGroupsLeftOutBefore, StoredLaunchAttemptBefore, StoredLaunchOutcomeBefore,
    StoredMetaMetaflowConfigurationBefore, UnbegunLaunchBefore,
};
use crate::store::feature_name_upgrade::{NamesIdentityBeforeFeatureNames as _, Unfaithful};
use crate::store::launch_no_pane::LaunchNoPaneRecord;
use crate::store::launch_reservation_owner::{ClaimAttemptPhase, LaunchClaimAttempt};
use crate::store::leave_out_upgrade::NamesRetiredCodexToolGroupFamilies as _;
use crate::store::native_absence::{NativeAbsence, NativeAbsenceRecord};
use crate::store::ordered_replacement::OrderedLaunch;
use crate::store::unbegun_launch::{UnbegunLaunch, UnbegunOrigin};
use crate::store::writer_version::VersionsState as _;
use crate::store::{
    ConfigurationOnlyStore, ConfiguresOnlyStore as _, FLOW_SCHEMA_VERSION, FlowStore,
    FlowStoreState, OpensFlowStore as _, SEMA_CATALOG_TABLE, STATE_KEY,
};
use ::retained_meta_118 as meta_0_118;
use retained_flow_ethos_harness_features as ethos_0_79;
use sema_engine::{
    Assertion, Engine, EngineOpen, FamilyName, MemoryDefinition, QueryPlan, RecordKey,
    SchemaVersion, TableDescriptor, TableName,
};
use signal_flow as current;
use signal_flow_081 as old;

/// A value carried to the type of the same declaration by its archive.
pub(super) fn cross<Old, New>(value: &Old) -> Result<New, Unfaithful>
where
    Old: for<'a> rkyv::Serialize<
            rkyv::api::high::HighSerializer<
                rkyv::util::AlignedVec,
                rkyv::ser::allocator::ArenaHandle<'a>,
                rkyv::rancor::Error,
            >,
        >,
    New: rkyv::Archive,
    New::Archived: rkyv::Deserialize<New, rkyv::api::high::HighDeserializer<rkyv::rancor::Error>>
        + for<'a> rkyv::bytecheck::CheckBytes<rkyv::api::high::HighValidator<'a, rkyv::rancor::Error>>,
{
    Ok(cross!(value))
}

pub(super) fn address(
    aspect: current::Aspect,
    topic: &str,
    model: current::Model,
) -> current::Address {
    current::Address {
        aspect,
        topic: flow_ethos::Topic(topic.into()),
        model,
    }
}

pub(super) fn feature(name: &str) -> current::LeaveOut {
    current::LeaveOut(flow_ethos::FeatureName(name.into()))
}

pub(super) fn new_outs(names: &[&str]) -> current::LeaveOuts {
    current::LeaveOuts(names.iter().map(|name| feature(name)).collect())
}

pub(super) fn old_outs(outs: &[old::LeaveOut]) -> old::LeaveOuts {
    old::LeaveOuts(outs.to_vec())
}

fn profile(request: &str) -> current::LaunchProfile {
    current::LaunchProfile {
        launch_request_id: current::LaunchRequestId(request.into()),
        system_modules: current::SystemModules(vec![
            current::ModuleIdentity("spirit:core:0".into()),
            current::ModuleIdentity("intent:flow:0".into()),
        ]),
        prompt_modules: current::PromptModules(vec![current::ModuleIdentity(
            "knowledge:flow:0".into(),
        )]),
        address: address(current::Aspect::Field, "flow", current::Model::Sol),
        model_name: flow_ethos::ModelName("gpt-6-astra".into()),
        effort: current::Effort("medium".into()),
        flow_id_option: Some(flow_ethos::FlowId("1b8ac0".into())),
        remembering: current::Remembering::Custom(vec![flow_ethos::FlowId("836818".into())]),
        herdr_session_name: current::HerdrSessionName("messaging-build".into()),
        leave_outs_option: None,
        flow_kind: current::FlowKind::Regular,
        tool_set: current::ToolSet::Default,
        instruction_prompt: current::InstructionPrompt("Carry the bounded task.".into()),
    }
}

/// A launch profile as 0.79 stored it, with the leave-outs, and as it
/// becomes with the features.
pub(super) fn profiles(
    request: &str,
    outs: &[old::LeaveOut],
    names: &[&str],
) -> (old::LaunchProfile, current::LaunchProfile) {
    let mut now = profile(request);
    let mut before: old::LaunchProfile = cross(&now).expect("the profile crosses");
    if !outs.is_empty() {
        before.leave_outs_option = Some(old_outs(outs));
        now.leave_outs_option = Some(new_outs(names));
    }
    (before, now)
}

pub(crate) fn native_intent(
    request: &str,
    harness: flow_ethos::HarnessKind,
) -> current::NativeLaunchIntent {
    current::NativeLaunchIntent {
        launch_request_id: current::LaunchRequestId(request.into()),
        prompt_sha256: current::PromptSha256("prompt-sha".into()),
        system_prompt_sha256: current::SystemPromptSha256("system-sha".into()),
        harness_kind: harness,
        model_name: flow_ethos::ModelName("gpt-6-astra".into()),
        effort: current::Effort("medium".into()),
        prompt_sha256_vector: vec![current::PromptSha256("prompt-sha".into())],
    }
}

pub(crate) fn pane(request: &str) -> current::HerdrPaneBinding {
    current::HerdrPaneBinding {
        launch_request_id: current::LaunchRequestId(request.into()),
        herdr_session_name: current::HerdrSessionName("messaging-build".into()),
        herdr_agent_name: current::HerdrAgentName("agent".into()),
        herdr_workspace_id: current::HerdrWorkspaceId("workspace".into()),
        herdr_pane_id: current::HerdrPaneId("pane".into()),
        herdr_terminal_id: current::HerdrTerminalId("terminal".into()),
    }
}

fn delivery_intent(
    request: &str,
    harness: flow_ethos::HarnessKind,
) -> current::PromptDeliveryIntent {
    current::PromptDeliveryIntent {
        launch_request_id: current::LaunchRequestId(request.into()),
        prompt_sha256: current::PromptSha256("prompt-sha".into()),
        flow_id: flow_ethos::FlowId("1b8ac0".into()),
        native_session_id: current::NativeSessionId("native-session".into()),
        harness_kind: harness.clone(),
        model_name: flow_ethos::ModelName("gpt-6-astra".into()),
        effort: current::Effort("medium".into()),
        prompt_sha256_vector: vec![current::PromptSha256("prompt-sha".into())],
        parts_submitted: current::PartsSubmitted(1),
        stops_reported: current::StopsReported(0),
        leave_outs: current::LeaveOuts(Vec::new()),
        herdr_pane_binding: pane(request),
        native_transcript_boundary: current::NativeTranscriptBoundary::Absent(
            current::NativeTranscriptAbsence {
                native_session_id: current::NativeSessionId("native-session".into()),
                harness_kind: harness,
                transcript_root_device: current::TranscriptRootDevice("device".into()),
                transcript_root_inode: current::TranscriptRootInode("inode".into()),
            },
        ),
    }
}

/// A launch in flight of `harness`, at the point its prompt intent is
/// recorded, as 0.79 stored it and as it becomes.
pub(super) fn attempt(
    request: &str,
    harness: flow_ethos::HarnessKind,
    outs: &[old::LeaveOut],
    names: &[&str],
) -> (StoredLaunchAttemptBefore, StoredLaunchAttempt) {
    let (before_profile, now_profile) = profiles(request, outs, names);
    let mut now = current::LaunchAttempt {
        launch_request_id: current::LaunchRequestId(request.into()),
        launch_profile: profile(request),
        prompt_sha256: current::PromptSha256("prompt-sha".into()),
        origin: current::Origin::Unbound,
        launch_attempt_phase: current::LaunchAttemptPhase::PromptIntentRecorded,
        native_launch_intent_option: Some(native_intent(request, harness.clone())),
        native_launch_binding_option: None,
        registration_acknowledgement_option: None,
        prompt_delivery_intent_option: Some(delivery_intent(request, harness)),
        prompt_delivery_result_option: None,
    };
    // The layout is the same while no leave-out is held: the leave-outs are
    // set on the frozen attempt alone.
    now.launch_profile = profile(request);
    let mut before: old::LaunchAttempt = cross(&now).expect("the attempt crosses");
    now.launch_profile = now_profile;
    before.launch_profile = before_profile;
    before
        .prompt_delivery_intent_option
        .as_mut()
        .expect("the intent is recorded")
        .leave_outs = old_outs(outs);
    now.prompt_delivery_intent_option
        .as_mut()
        .expect("the intent is recorded")
        .leave_outs = new_outs(names);
    (
        StoredLaunchAttemptBefore {
            launch_attempt: before,
        },
        StoredLaunchAttempt {
            launch_attempt: now,
        },
    )
}

/// A permaflow's declaration as 0.79 stored it, and as it becomes.
pub(super) fn configuration(
    address: &current::Address,
    outs: &[old::LeaveOut],
    names: &[&str],
) -> (
    StoredMetaMetaflowConfigurationBefore,
    StoredMetaMetaflowConfiguration,
) {
    let now = meta_signal_flow::ConfigureMetaflow {
        faculty: address.fixture_faculty(),
        effort: meta_signal_flow::Effort::Default,
        leave_outs: new_outs(names),
        root_option: None,
        address: address.clone(),
        system_modules: current::SystemModules(vec![current::ModuleIdentity(
            "spirit:core:0".into(),
        )]),
        prompt_modules: current::PromptModules(vec![]),
        flow_kind: current::FlowKind::Regular,
        tool_set: current::ToolSet::Default,
        continuity: meta_signal_flow::Continuity::Maintained,
        refresh_mode: meta_signal_flow::RefreshMode::Automatic,
        purpose: meta_signal_flow::Purpose(String::new()),
        records: meta_signal_flow::Records(vec![]),
    };
    let mut empty = now.clone();
    empty.leave_outs = current::LeaveOuts(Vec::new());
    let mut before: meta_0_118::ConfigureMetaflow = cross(&empty).expect("the declaration crosses");
    before.leave_outs = old_outs(outs);
    // The name is not declared identically at the two pins: 0.79 held a Role
    // carrying its Domain, so the archive crossing above placed none, and the
    // name is written in 0.79's form, word by word.
    before.role = crate::faculty_crossing::BecomesFormerName::former_name(&now.faculty)
        .expect("a fixture name is a name 0.79 holds");
    (
        StoredMetaMetaflowConfigurationBefore {
            configure_metaflow: before,
        },
        StoredMetaMetaflowConfiguration {
            configure_metaflow: now,
        },
    )
}

/// The old refusal a 0.79 launch was refused with, by the leave-out.
pub(super) fn not_for_harness(out: old::LeaveOut) -> old::StartRejection {
    old::StartRejection::LeaveOutRefused(old::LeaveOutRefusal::NotForHarness(out))
}

pub(super) fn indispensable(out: old::LeaveOut) -> old::StartRejection {
    old::StartRejection::LeaveOutRefused(old::LeaveOutRefusal::Indispensable(out))
}

pub(super) fn needs_workflow(out: old::LeaveOut) -> old::StartRejection {
    old::StartRejection::LeaveOutRefused(old::LeaveOutRefusal::NeedsWorkflowLeftOut(out))
}

pub(super) fn unknown_feature(name: &str) -> current::StartRejection {
    current::StartRejection::LeaveOutRefused(current::LeaveOutRefusal(feature(name)))
}

pub(super) fn outcome(
    request: &str,
    before: LaunchOutcomeBefore,
    now: LaunchOutcome,
) -> (StoredLaunchOutcomeBefore, StoredLaunchOutcome) {
    (
        StoredLaunchOutcomeBefore {
            launch_request_id: current::LaunchRequestId(request.into()),
            launch_outcome: before,
        },
        StoredLaunchOutcome {
            launch_request_id: current::LaunchRequestId(request.into()),
            launch_outcome: now,
        },
    )
}

pub(super) fn claim(
    request: &str,
    refusal: Option<old::StartRejection>,
    now: Option<current::StartRejection>,
) -> (LaunchClaimAttemptBefore, LaunchClaimAttempt) {
    (
        LaunchClaimAttemptBefore {
            request: current::LaunchRequestId(request.into()),
            native_session_id: current::NativeSessionId("native-session".into()),
            flows_root: "/flows".into(),
            phase: ClaimAttemptPhase::Begun,
            refusal,
        },
        LaunchClaimAttempt {
            request: current::LaunchRequestId(request.into()),
            native_session_id: current::NativeSessionId("native-session".into()),
            flows_root: "/flows".into(),
            phase: ClaimAttemptPhase::Begun,
            refusal: now,
        },
    )
}

pub(super) fn no_pane(
    request: &str,
    rejection: old::StartRejection,
    now: current::StartRejection,
) -> (LaunchNoPaneRecordBefore, LaunchNoPaneRecord) {
    let replacement = Replacement {
        launch_request_id: current::LaunchRequestId(request.into()),
        predecessor: Predecessor("predecessor".into()),
    };
    (
        LaunchNoPaneRecordBefore {
            request: current::LaunchRequestId(request.into()),
            evidence: NoPaneEvidence::AssignedElsewhere,
            intent: native_intent(request, flow_ethos::HarnessKind::Codex),
            replacement: Some(replacement.clone()),
            rejection,
        },
        LaunchNoPaneRecord {
            request: current::LaunchRequestId(request.into()),
            evidence: NoPaneEvidence::AssignedElsewhere,
            intent: native_intent(request, flow_ethos::HarnessKind::Codex),
            replacement: Some(replacement),
            rejection: now,
        },
    )
}

pub(super) fn absence(
    request: &str,
    rejection: old::StartRejection,
    now: current::StartRejection,
) -> (NativeAbsenceRecordBefore, NativeAbsenceRecord) {
    (
        NativeAbsenceRecordBefore {
            request: current::LaunchRequestId(request.into()),
            proof: NativeAbsence::CodexThreadNotOpened,
            intent: native_intent(request, flow_ethos::HarnessKind::Codex),
            pane: pane(request),
            pane_done: true,
            rejection,
        },
        NativeAbsenceRecord {
            request: current::LaunchRequestId(request.into()),
            proof: NativeAbsence::CodexThreadNotOpened,
            intent: native_intent(request, flow_ethos::HarnessKind::Codex),
            pane: pane(request),
            pane_done: true,
            rejection: now,
        },
    )
}

pub(super) fn replacement(
    address: &current::Address,
    outs: &[old::LeaveOut],
    names: &[&str],
) -> (OrderedReplacementBefore, OrderedReplacement) {
    let (before_profile, now_profile) = profiles("ordered-launch", outs, names);
    (
        OrderedReplacementBefore {
            address: address.clone(),
            predecessor: Predecessor("predecessor".into()),
            replacement_order: ReplacementOrderBefore::Launch(Box::new(OrderedLaunchBefore {
                launch_profile: before_profile,
                origin: current::Origin::Unbound,
                prompt_sha256: PromptSha256("ordered-sha".into()),
            })),
        },
        OrderedReplacement {
            address: address.clone(),
            predecessor: Predecessor("predecessor".into()),
            replacement_order: ReplacementOrder::Launch(Box::new(OrderedLaunch {
                launch_profile: now_profile,
                origin: current::Origin::Unbound,
                prompt_sha256: PromptSha256("ordered-sha".into()),
            })),
        },
    )
}

pub(super) fn restart_replacement(
    address: &current::Address,
) -> (OrderedReplacementBefore, OrderedReplacement) {
    (
        OrderedReplacementBefore {
            address: address.clone(),
            predecessor: Predecessor("predecessor".into()),
            replacement_order: ReplacementOrderBefore::Refresh(RefreshCaller::AddressFlow(
                flow_ethos::FlowId("836818".into()),
            )),
        },
        OrderedReplacement {
            address: address.clone(),
            predecessor: Predecessor("predecessor".into()),
            replacement_order: ReplacementOrder::Refresh(RefreshCaller::AddressFlow(
                flow_ethos::FlowId("836818".into()),
            )),
        },
    )
}

pub(super) fn unbegun(
    request: &str,
    outs: &[old::LeaveOut],
    names: &[&str],
) -> (UnbegunLaunchBefore, UnbegunLaunch) {
    let (before_profile, now_profile) = profiles(request, outs, names);
    (
        UnbegunLaunchBefore {
            profile: before_profile,
            origin: current::Origin::Unbound,
            source: UnbegunOrigin::Held,
        },
        UnbegunLaunch {
            profile: now_profile,
            origin: current::Origin::Unbound,
            source: UnbegunOrigin::Held,
        },
    )
}

pub(super) fn setting(key: &str, value: ethos_0_79::CodexSettingValue) -> ethos_0_79::CodexSetting {
    ethos_0_79::CodexSetting {
        codex_setting_key: ethos_0_79::CodexSettingKey(key.into()),
        codex_setting_value: value,
    }
}

pub(super) fn group(
    name: &str,
    settings: Vec<ethos_0_79::CodexSetting>,
) -> StoredCodexToolGroupBefore {
    StoredCodexToolGroupBefore {
        group: ethos_0_79::CodexToolGroup {
            codex_tool_group_name: ethos_0_79::CodexToolGroupName(name.into()),
            codex_setting_vector: settings,
        },
    }
}

pub(super) fn left_out(
    address: &current::Address,
    names: &[&str],
) -> StoredCodexToolGroupsLeftOutBefore {
    StoredCodexToolGroupsLeftOutBefore {
        left_out: meta_0_118::CodexToolGroupsLeftOut {
            address: cross(address).expect("the address crosses"),
            codex_tool_group_name_vector: names
                .iter()
                .map(|name| ethos_0_79::CodexToolGroupName((*name).into()))
                .collect(),
        },
    }
}

pub(super) fn setting_pin(
    request: &str,
    settings: Vec<ethos_0_79::CodexSetting>,
) -> StoredCodexSettingsPinBefore {
    StoredCodexSettingsPinBefore {
        launch_request_id: request.into(),
        settings,
    }
}

/// What a store 0.79 wrote holds in the families the upgrade reads: the
/// rows as 0.79 stored them.
#[derive(Default, Clone)]
pub(crate) struct Contents {
    pub(super) configurations: Vec<StoredMetaMetaflowConfigurationBefore>,
    pub(super) attempts: Vec<StoredLaunchAttemptBefore>,
    pub(super) outcomes: Vec<StoredLaunchOutcomeBefore>,
    pub(super) replacements: Vec<OrderedReplacementBefore>,
    pub(super) unbegun: Vec<UnbegunLaunchBefore>,
    pub(super) claims: Vec<LaunchClaimAttemptBefore>,
    pub(super) no_panes: Vec<LaunchNoPaneRecordBefore>,
    pub(super) absences: Vec<NativeAbsenceRecordBefore>,
    pub(super) groups: Vec<StoredCodexToolGroupBefore>,
    pub(super) groups_left_out: Vec<StoredCodexToolGroupsLeftOutBefore>,
    pub(super) setting_pins: Vec<StoredCodexSettingsPinBefore>,
}

/// The rows the upgrade writes into the families it converts, written out
/// beside the frozen ones.
#[derive(Default, Clone, Debug, PartialEq)]
pub(crate) struct Upgraded {
    pub(crate) configurations: Vec<StoredMetaMetaflowConfiguration>,
    pub(crate) attempts: Vec<StoredLaunchAttempt>,
    pub(crate) outcomes: Vec<StoredLaunchOutcome>,
    pub(crate) replacements: Vec<OrderedReplacement>,
    pub(crate) unbegun: Vec<UnbegunLaunch>,
    pub(crate) claims: Vec<LaunchClaimAttempt>,
    pub(crate) no_panes: Vec<LaunchNoPaneRecord>,
    pub(crate) absences: Vec<NativeAbsenceRecord>,
}

pub(super) fn codex_address() -> current::Address {
    address(current::Aspect::Mind, "upgrade", current::Model::Sol)
}

pub(super) fn claude_address() -> current::Address {
    address(current::Aspect::Psyche, "claudey", current::Model::Opus)
}

/// A store with every kind of row 0.79 wrote and a faithful mapping for
/// each: both harnesses' leave-outs, a refusal of an undeclared feature in
/// every family that holds one, Codex tool groups, a group a permaflow left
/// out, a group no configuration held, and the settings pinned to launches.
pub(crate) fn clean() -> (Contents, Upgraded) {
    use old::LeaveOut as Out;
    let mut before = Contents::default();
    let mut now = Upgraded::default();

    let rows = [
        configuration(
            &codex_address(),
            &[Out::CodexAgentsMd, Out::CodexSkillListing],
            &["AgentsMd", "SkillListing"],
        ),
        configuration(
            &claude_address(),
            &[Out::AgentTool, Out::BashTool],
            &["AgentTool", "BashTool"],
        ),
    ];
    for (old_row, new_row) in rows {
        before.configurations.push(old_row);
        now.configurations.push(new_row);
    }

    let rows = [
        attempt(
            "launch-claude",
            flow_ethos::HarnessKind::Claude,
            &[Out::BashTool, Out::FileTools],
            &["BashTool", "FileTools"],
        ),
        attempt(
            "launch-codex",
            flow_ethos::HarnessKind::Codex,
            &[Out::CodexAgentsMd],
            &["AgentsMd"],
        ),
        attempt("launch-plain", flow_ethos::HarnessKind::Claude, &[], &[]),
    ];
    for (old_row, new_row) in rows {
        before.attempts.push(old_row);
        now.attempts.push(new_row);
    }

    let rows = [
        outcome(
            "outcome-feature",
            LaunchOutcomeBefore::StartRejected(not_for_harness(Out::AgentTool)),
            LaunchOutcome::StartRejected(unknown_feature("AgentTool")),
        ),
        outcome(
            "outcome-codex",
            LaunchOutcomeBefore::ReplaceRejected(old::ReplaceRejection::LaunchRefused(
                not_for_harness(Out::CodexPermissions),
            )),
            LaunchOutcome::ReplaceRejected(current::ReplaceRejection::LaunchRefused(
                unknown_feature("Permissions"),
            )),
        ),
        outcome(
            "outcome-other",
            LaunchOutcomeBefore::StartRejected(old::StartRejection::AddressAwake),
            LaunchOutcome::StartRejected(current::StartRejection::AddressAwake),
        ),
        outcome(
            "outcome-model",
            LaunchOutcomeBefore::StartRejected(old::StartRejection::ModelRefused(
                old::ModelRefusal::Differs(ethos_0_79::ModelName("other".into())),
            )),
            LaunchOutcome::StartRejected(current::StartRejection::ModelRefused(
                current::ModelRefusal::Differs(flow_ethos::ModelName("other".into())),
            )),
        ),
    ];
    for (old_row, new_row) in rows {
        before.outcomes.push(old_row);
        now.outcomes.push(new_row);
    }

    let rows = [
        replacement(&codex_address(), &[Out::ClaudeMd], &["ClaudeMd"]),
        restart_replacement(&claude_address()),
    ];
    for (old_row, new_row) in rows {
        before.replacements.push(old_row);
        now.replacements.push(new_row);
    }

    let (old_row, new_row) = unbegun("unbegun-1", &[Out::WebTools], &["WebTools"]);
    before.unbegun.push(old_row);
    now.unbegun.push(new_row);

    let rows = [
        claim(
            "claim-feature",
            Some(not_for_harness(Out::CronTools)),
            Some(unknown_feature("CronTools")),
        ),
        claim("claim-none", None, None),
    ];
    for (old_row, new_row) in rows {
        before.claims.push(old_row);
        now.claims.push(new_row);
    }

    let (old_row, new_row) = no_pane(
        "no-pane-1",
        not_for_harness(Out::CodexEnvironmentContext),
        unknown_feature("EnvironmentContext"),
    );
    before.no_panes.push(old_row);
    now.no_panes.push(new_row);

    let (old_row, new_row) = absence(
        "absence-1",
        not_for_harness(Out::CodexDeveloperInstructions),
        unknown_feature("DeveloperInstructions"),
    );
    before.absences.push(old_row);
    now.absences.push(new_row);

    use ethos_0_79::CodexSettingValue::{Boolean, Integer, Text};
    before.groups = vec![
        group(
            "reviewer",
            vec![
                setting("reviewer.enabled", Boolean(true)),
                setting("reviewer.limit", Integer(5)),
                setting("reviewer.label", Text("a \"quoted\" word".into())),
            ],
        ),
        // A group the restored declaration holds already, with the same
        // effects: it makes no second feature.
        group(
            "SkillListing",
            vec![setting("skills.include_instructions", Boolean(false))],
        ),
    ];
    before.groups_left_out = vec![left_out(&codex_address(), &["reviewer", "SkillListing"])];
    before.setting_pins = vec![
        setting_pin(
            "launch-codex",
            vec![
                setting("project_doc_max_bytes", Integer(100)),
                setting("model_reasoning_effort", Text("high".into())),
            ],
        ),
        setting_pin("launch-plain", vec![setting("reviewer.limit", Integer(9))]),
    ];
    (before, now)
}

/// The writer a store of 0.79 or 0.78 is stamped with.
pub(crate) fn version(subversion: i64, revision: i64) -> crate::generated::memory::NexusVersion {
    use crate::generated::memory::{Major, NexusVersion, Revision, Subversion};
    NexusVersion {
        major: Major(0),
        subversion: Subversion(subversion),
        revision: Revision(revision),
    }
}

/// Removes the tables, from the catalog and the store.
pub(crate) fn remove_tables(path: &std::path::Path, tables: &[&str]) {
    let database = redb::Database::open(path).expect("store opens directly");
    let write = database.begin_write().expect("catalog transaction starts");
    {
        let mut catalog = write.open_table(SEMA_CATALOG_TABLE).expect("catalog opens");
        for table in tables {
            let _ = catalog.remove(*table).expect("the family removes");
        }
    }
    for table in tables {
        let _ = write.delete_table(redb::TableDefinition::<String, &[u8]>::new(table));
    }
    write.commit().expect("catalog commits");
}

/// The eight families 0.80 changes, the three Codex families it retires,
/// and the two it adds.
pub(super) const CHANGED_TABLES: [&str; 8] = [
    "flow_nexus_meta_metaflow_configuration",
    "flow_nexus_launch_attempts",
    "flow_nexus_launch_outcomes",
    "flow_nexus_ordered_replacements",
    "flow_nexus_unbegun_launches",
    "flow_nexus_launch_claim_attempts",
    "flow_nexus_launches_without_panes",
    "flow_nexus_native_absences",
];
pub(super) const CODEX_TABLES: [&str; 3] = [
    "flow_nexus_meta_codex_tool_groups",
    "flow_nexus_meta_codex_tool_groups_left_out",
    "flow_nexus_codex_setting_pins",
];
pub(super) const ADDED_TABLES: [&str; 2] = [
    "flow_nexus_meta_harness_features",
    "flow_nexus_launch_effect_pins",
];

fn before_identity(table: &str) -> (&'static str, sema_engine::SchemaHash) {
    FlowStore::identity_before_feature_names(table)
        .or_else(|| FlowStore::retired_codex_tool_group_identity(table))
        .unwrap_or_else(|| panic!("{table} has a 0.79 identity"))
}

fn plant_rows<Row>(engine: &mut Engine, table: &'static str, rows: &[Row])
where
    Row: sema_engine::EngineRecord
        + MemoryDefinition
        + Clone
        + Send
        + Sync
        + 'static
        + rkyv::Archive
        + for<'a> rkyv::Serialize<
            rkyv::api::high::HighSerializer<
                rkyv::util::AlignedVec,
                rkyv::ser::allocator::ArenaHandle<'a>,
                rkyv::rancor::Error,
            >,
        >,
    Row::Archived: rkyv::Deserialize<Row, rkyv::api::high::HighDeserializer<rkyv::rancor::Error>>
        + for<'a> rkyv::bytecheck::CheckBytes<rkyv::api::high::HighValidator<'a, rkyv::rancor::Error>>,
{
    let (family, schema_hash) = before_identity(table);
    let reference = engine
        .register_table(TableDescriptor::<Row>::new(
            TableName::new(table),
            FamilyName::new(family),
            schema_hash,
        ))
        .expect("the 0.79 family registers");
    for row in rows {
        engine
            .assert(Assertion::new(reference, row.clone()))
            .expect("row writes");
    }
}

/// Puts a store the current Flow just created into the shape 0.79 wrote:
/// the eight families under their 0.79 identities holding `contents`, the
/// three Codex families holding theirs, the registration role family as
/// role v1, and neither of the two tables 0.80 adds. The writer is not
/// stamped.
pub(crate) fn plant_closed_families(path: &std::path::Path, contents: &Contents) {
    remove_tables(path, &CHANGED_TABLES);
    remove_tables(path, &ADDED_TABLES);
    // Every writer from 0.78 to 0.86 held the registration role as v1.
    remove_tables(path, &["flow_nexus_roles"]);
    let mut engine = Engine::open(EngineOpen::new(
        path,
        SchemaVersion::new(FLOW_SCHEMA_VERSION),
    ))
    .expect("store opens");
    engine
        .register_table(TableDescriptor::<
            crate::store::registration_role_upgrade::StoredRoleBeforeVisitor,
        >::new(
            TableName::new("flow_nexus_roles"),
            FamilyName::new(crate::store::registration_role_upgrade::ROLE_FAMILY),
            <crate::store::registration_role_upgrade::StoredRoleBeforeVisitor as MemoryDefinition>::schema_hash(),
        ))
        .expect("the role family registers as role v1");
    plant_rows(&mut engine, CHANGED_TABLES[0], &contents.configurations);
    plant_rows(&mut engine, CHANGED_TABLES[1], &contents.attempts);
    plant_rows(&mut engine, CHANGED_TABLES[2], &contents.outcomes);
    plant_rows(&mut engine, CHANGED_TABLES[3], &contents.replacements);
    plant_rows(&mut engine, CHANGED_TABLES[4], &contents.unbegun);
    plant_rows(&mut engine, CHANGED_TABLES[5], &contents.claims);
    plant_rows(&mut engine, CHANGED_TABLES[6], &contents.no_panes);
    plant_rows(&mut engine, CHANGED_TABLES[7], &contents.absences);
    plant_rows(&mut engine, CODEX_TABLES[0], &contents.groups);
    plant_rows(&mut engine, CODEX_TABLES[1], &contents.groups_left_out);
    plant_rows(&mut engine, CODEX_TABLES[2], &contents.setting_pins);
}

/// Stamps a planted store with the writer.
pub(crate) fn stamp(path: &std::path::Path, writer: crate::generated::memory::NexusVersion) {
    let mut engine = Engine::open(EngineOpen::new(
        path,
        SchemaVersion::new(FLOW_SCHEMA_VERSION),
    ))
    .expect("store opens");
    let state = engine
        .register_table(FlowStoreState::descriptor())
        .expect("state registers");
    let rows = engine
        .match_records(QueryPlan::key(state, RecordKey::new(STATE_KEY)))
        .expect("state reads");
    let stamped = FlowStoreState {
        next_flow_number: rows.records()[0].next_flow_number,
        nexus_version: writer,
    };
    engine
        .commit_atomic(engine.begin_atomic_commit().mutate(state, stamped))
        .expect("the stamp writes");
}

/// A running store as 0.79 left it, holding `contents`.
pub(crate) fn plant_0_79_store(
    path: &std::path::Path,
    writer: crate::generated::memory::NexusVersion,
    contents: &Contents,
) {
    drop(ConfigurationOnlyStore::open(path).expect("a fresh store opens"));
    drop(FlowStore::open_configured(path).expect("its running open"));
    plant_closed_families(path, contents);
    stamp(path, writer);
}
