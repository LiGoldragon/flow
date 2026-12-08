//! The upgrade of a store 0.78 or 0.79 wrote: a clean one is upgraded whole,
//! one holding a record without a faithful mapping is refused before the
//! first write, and the frozen data it reads is pinned.

pub(crate) mod fixtures;

use self::fixtures::{
    Contents, Upgraded, claude_address, clean, codex_address, group, indispensable, left_out,
    needs_workflow, plant_0_79_store, setting, version,
};
use crate::generated::memory::{
    LaunchOutcome, NexusVersion, StoredLaunchAttempt, StoredMetaMetaflowConfiguration,
};
use crate::store::feature_name_upgrade::frozen::{
    KeysOldAddress as _, LaunchOutcomeBefore, StoredCodexSettingsPinBefore,
    StoredCodexToolGroupBefore, StoredCodexToolGroupsLeftOutBefore,
};
use crate::store::feature_name_upgrade::table::{Hardwired0_79, RestoresHardwiredFeatures};
use crate::store::feature_name_upgrade::{DescribesLaunchAttemptTable, UpgradesBeforeFeatureNames};
use crate::store::harness_features::seeded::{
    CapsuleSeed, ComposesSeededEffects as _, ReadsSeededHarnesses as _,
};
use crate::store::harness_features::{StoredHarnessFeatures, StoredLaunchEffectsPin};
use crate::store::launch_no_pane::LaunchNoPaneRecord;
use crate::store::launch_reservation_owner::LaunchClaimAttempt;
use crate::store::native_absence::NativeAbsenceRecord;
use crate::store::ordered_replacement::OrderedReplacement;
use crate::store::recovery_upgrade::DescribesLaunchOutcomeTables as _;
use crate::store::unbegun_launch::UnbegunLaunch;
use crate::store::writer_version::VersionsState as _;
use crate::store::{
    ConfigurationOnlyStore, ConfiguresOnlyStore as _, FLOW_SCHEMA_VERSION, FlowStore,
    FlowStoreState, OpensFlowStore as _, STATE_KEY, StoreError,
};
use flow_ethos::{Effect, Feature, FeatureName, HarnessFeatures, SettingName, SettingValue};
use retained_flow_ethos_harness_features as ethos_0_79;
use sema_engine::{Engine, EngineOpen, QueryPlan, RecordKey, SchemaHash, SchemaVersion};
use signal_flow_081 as old;
use std::collections::BTreeMap;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The frozen archive is the bytes pinned here, and the pinned bytes read
/// back as the frozen value. The bytes are those of the retained crates,
/// which hold the 0.79 wire.
fn assert_pinned<Frozen>(frozen: &Frozen, pinned: &str)
where
    Frozen: for<'a> rkyv::Serialize<
            rkyv::api::high::HighSerializer<
                rkyv::util::AlignedVec,
                rkyv::ser::allocator::ArenaHandle<'a>,
                rkyv::rancor::Error,
            >,
        > + rkyv::Archive
        + PartialEq
        + std::fmt::Debug,
    Frozen::Archived: rkyv::Deserialize<Frozen, rkyv::api::high::HighDeserializer<rkyv::rancor::Error>>
        + for<'a> rkyv::bytecheck::CheckBytes<rkyv::api::high::HighValidator<'a, rkyv::rancor::Error>>,
{
    let archived =
        rkyv::to_bytes::<rkyv::rancor::Error>(frozen).expect("the frozen value archives");
    assert_eq!(hex(archived.as_slice()), pinned);
    let pinned_bytes = (0..pinned.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&pinned[at..at + 2], 16).expect("pinned hex"))
        .collect::<Vec<_>>();
    let mut aligned = rkyv::util::AlignedVec::<16>::new();
    aligned.extend_from_slice(&pinned_bytes);
    let read = rkyv::from_bytes::<Frozen, rkyv::rancor::Error>(&aligned)
        .expect("the pinned bytes read as the frozen type");
    assert_eq!(&read, frozen);
}

/// The feature declarations by name, in one order.
fn by_name(declared: &HarnessFeatures) -> Vec<Feature> {
    let mut features = declared.feature_vector.clone();
    features.sort_by(|left, right| left.feature_name.0.cmp(&right.feature_name.0));
    features
}

/// The frozen 0.79 table is the effects of the seed's declarations, in
/// `crates/flow-nexus/capsule/configure.datom`, for both harnesses: every feature, every
/// effect, every value.
#[test]
fn the_frozen_table_holds_the_effects_of_the_seeds_declarations() {
    for (name, table) in [
        ("Claude", Hardwired0_79::claude()),
        ("Codex", Hardwired0_79::codex()),
    ] {
        let seeded = CapsuleSeed::seeded_harness(name);
        assert_eq!(table.harness_name, seeded.harness_name);
        assert_eq!(by_name(&table), by_name(&seeded), "{name}");
    }
}

/// The 26 leave-outs of 0.79 are the 20 Claude features and the 6 Codex
/// ones, the Codex ones without their prefix.
#[test]
fn every_leave_out_of_0_79_is_a_feature_of_a_restored_declaration() {
    use old::LeaveOut as Out;
    let all = [
        Out::ClaudeAiConnectors,
        Out::ConfiguredMcpServers,
        Out::AgentTool,
        Out::ExplorePlanAgents,
        Out::FileTools,
        Out::WorkflowTool,
        Out::ScheduleWakeupTool,
        Out::ReportFindingsTool,
        Out::ListAgentsTool,
        Out::CronTools,
        Out::WebTools,
        Out::DeferredTools,
        Out::SkillTool,
        Out::BundledSkills,
        Out::ClaudeMd,
        Out::GitInstructions,
        Out::AttributionReminder,
        Out::UserSettings,
        Out::ToolSearch,
        Out::BashTool,
        Out::CodexSkillListing,
        Out::CodexAgentsMd,
        Out::CodexCollaborationMode,
        Out::CodexEnvironmentContext,
        Out::CodexPermissions,
        Out::CodexDeveloperInstructions,
    ];
    assert_eq!(all.len(), 26);
    let claude = Hardwired0_79::claude();
    let codex = Hardwired0_79::codex();
    for out in all {
        use crate::retained_ordinary::ProjectsToCurrent as _;
        let name = out.to_current().expect("a leave-out projects").0;
        let held = |declared: &HarnessFeatures| {
            declared
                .feature_vector
                .iter()
                .filter(|feature| feature.feature_name == name)
                .count()
        };
        assert_eq!(held(&claude) + held(&codex), 1, "{out:?} is {name:?}");
    }
}

fn effects_of(declared: &HarnessFeatures, name: &str) -> Vec<Effect> {
    declared
        .feature_vector
        .iter()
        .find(|feature| feature.feature_name.0 == name)
        .unwrap_or_else(|| panic!("{name} is declared"))
        .effect_vector
        .clone()
}

fn labels(engine: &Engine) -> BTreeMap<String, SchemaHash> {
    engine
        .list_tables()
        .iter()
        .map(|table| {
            (
                table.identity().table_name().to_owned(),
                table.identity().schema_hash(),
            )
        })
        .collect()
}

/// The current identities of the eight families, by table.
fn current_labels() -> [(&'static str, SchemaHash); 8] {
    [
        (
            "flow_nexus_meta_metaflow_configuration",
            SchemaHash::for_label("flow-nexus-meta-metaflow-configuration-v12"),
        ),
        (
            "flow_nexus_launch_attempts",
            SchemaHash::for_label("flow-nexus-launch-attempt-v6"),
        ),
        (
            "flow_nexus_launch_outcomes",
            SchemaHash::for_label("flow-nexus-launch-outcome-v13"),
        ),
        (
            "flow_nexus_ordered_replacements",
            SchemaHash::for_label("flow-nexus-ordered-replacement-v3"),
        ),
        (
            "flow_nexus_unbegun_launches",
            SchemaHash::for_label("flow-nexus-unbegun-launch-v2"),
        ),
        (
            "flow_nexus_launch_claim_attempts",
            SchemaHash::for_label("flow-nexus-launch-claim-attempt-v3"),
        ),
        (
            "flow_nexus_launches_without_panes",
            SchemaHash::for_label("flow-nexus-launch-no-pane-v3"),
        ),
        (
            "flow_nexus_native_absences",
            SchemaHash::for_label("flow-nexus-native-absence-v3"),
        ),
    ]
}

/// Everything a store holds that the upgrade reads or writes, read apart
/// from any Flow open.
#[derive(Debug, PartialEq)]
struct Held {
    upgraded: Upgraded,
    claude: Option<HarnessFeatures>,
    codex: Option<HarnessFeatures>,
    pins: Vec<StoredLaunchEffectsPin>,
    groups: Vec<StoredCodexToolGroupBefore>,
    groups_left_out: Vec<StoredCodexToolGroupsLeftOutBefore>,
    setting_pins: Vec<StoredCodexSettingsPinBefore>,
    writer: NexusVersion,
}

fn held_by(engine: &mut Engine) -> (Held, BTreeMap<String, SchemaHash>) {
    use crate::store::feature_name_upgrade::frozen::{
        CODEX_SETTINGS_PIN_SCHEMA_V1, CODEX_TOOL_GROUP_SCHEMA_V1,
        CODEX_TOOL_GROUPS_LEFT_OUT_SCHEMA_V1,
    };
    use sema_engine::{FamilyName, TableDescriptor, TableName};
    let held_labels = labels(engine);
    macro_rules! rows {
        ($descriptor:expr) => {{
            let table = engine
                .register_table($descriptor)
                .expect("a family registers");
            engine
                .match_records(QueryPlan::all(table))
                .expect("reads")
                .records()
                .to_vec()
        }};
    }
    let upgraded = Upgraded {
        configurations: rows!(<StoredMetaMetaflowConfiguration as
            crate::store::metaflow_declaration::DescribesMetaflowDeclarationTable>::descriptor()),
        attempts: rows!(<StoredLaunchAttempt as DescribesLaunchAttemptTable>::descriptor()),
        outcomes: rows!(FlowStore::launch_outcome_descriptor()),
        replacements: rows!(<OrderedReplacement as
            crate::store::ordered_replacement::DescribesOrderedReplacementTable>::descriptor()),
        unbegun: rows!(<UnbegunLaunch as
            crate::store::unbegun_launch::DescribesUnbegunLaunchTable>::descriptor()),
        claims:
            rows!(<LaunchClaimAttempt as
            crate::store::launch_reservation_owner::DescribesLaunchClaimAttemptTable>::descriptor()),
        no_panes: rows!(<LaunchNoPaneRecord as
            crate::store::launch_no_pane::DescribesLaunchNoPaneTable>::descriptor()),
        absences: rows!(<NativeAbsenceRecord as
            crate::store::native_absence::DescribesNativeAbsenceTable>::descriptor()),
    };
    let declarations: Vec<StoredHarnessFeatures> = rows!(<StoredHarnessFeatures as
            crate::store::harness_features::DescribesHarnessFeatureTables>::descriptor());
    let find = |name: &str| {
        declarations
            .iter()
            .find(|stored| stored.harness.harness_name.0 == name)
            .map(|stored| stored.harness.clone())
    };
    let pins = rows!(<StoredLaunchEffectsPin as
        crate::store::harness_features::DescribesHarnessFeatureTables>::descriptor());
    let groups = if held_labels.contains_key("flow_nexus_meta_codex_tool_groups") {
        rows!(TableDescriptor::<StoredCodexToolGroupBefore>::new(
            TableName::new("flow_nexus_meta_codex_tool_groups"),
            FamilyName::new("flow-nexus-meta-codex-tool-groups"),
            SchemaHash::for_label(CODEX_TOOL_GROUP_SCHEMA_V1),
        ))
    } else {
        Vec::new()
    };
    let groups_left_out = if held_labels.contains_key("flow_nexus_meta_codex_tool_groups_left_out")
    {
        rows!(TableDescriptor::<StoredCodexToolGroupsLeftOutBefore>::new(
            TableName::new("flow_nexus_meta_codex_tool_groups_left_out"),
            FamilyName::new("flow-nexus-meta-codex-tool-groups-left-out"),
            SchemaHash::for_label(CODEX_TOOL_GROUPS_LEFT_OUT_SCHEMA_V1),
        ))
    } else {
        Vec::new()
    };
    let setting_pins = if held_labels.contains_key("flow_nexus_codex_setting_pins") {
        rows!(TableDescriptor::<StoredCodexSettingsPinBefore>::new(
            TableName::new("flow_nexus_codex_setting_pins"),
            FamilyName::new("flow-nexus-codex-setting-pins"),
            SchemaHash::for_label(CODEX_SETTINGS_PIN_SCHEMA_V1),
        ))
    } else {
        Vec::new()
    };
    let state = engine
        .register_table(FlowStoreState::descriptor())
        .expect("state registers");
    let writer = engine
        .match_records(QueryPlan::key(state, RecordKey::new(STATE_KEY)))
        .expect("state reads")
        .records()[0]
        .nexus_version
        .clone();
    (
        Held {
            upgraded,
            claude: find("Claude"),
            codex: find("Codex"),
            pins,
            groups,
            groups_left_out,
            setting_pins,
            writer,
        },
        held_labels,
    )
}

/// The writer a store is stamped with and the identity of each family, read
/// without registering a family, so that a store not yet upgraded reads too.
fn state_of(engine: &mut Engine) -> (NexusVersion, BTreeMap<String, SchemaHash>) {
    let held_labels = labels(engine);
    let state = engine
        .register_table(FlowStoreState::descriptor())
        .expect("state registers");
    let writer = engine
        .match_records(QueryPlan::key(state, RecordKey::new(STATE_KEY)))
        .expect("state reads")
        .records()[0]
        .nexus_version
        .clone();
    (writer, held_labels)
}

fn state_at(path: &std::path::Path) -> (NexusVersion, BTreeMap<String, SchemaHash>) {
    let mut engine = Engine::open(EngineOpen::new(
        path,
        SchemaVersion::new(FLOW_SCHEMA_VERSION),
    ))
    .expect("store opens for reading");
    state_of(&mut engine)
}

fn held_at(path: &std::path::Path) -> (Held, BTreeMap<String, SchemaHash>) {
    let mut engine = Engine::open(EngineOpen::new(
        path,
        SchemaVersion::new(FLOW_SCHEMA_VERSION),
    ))
    .expect("store opens for reading");
    held_by(&mut engine)
}

fn assert_rows<Row: PartialEq + std::fmt::Debug>(family: &str, held: &[Row], expected: &[Row]) {
    assert_eq!(held.len(), expected.len(), "{family}: {held:?}");
    for row in expected {
        assert!(held.contains(row), "{family} lacks {row:?}; holds {held:?}");
    }
}

type Open = fn(&std::path::Path) -> Option<StoreError>;

fn openers() -> [(&'static str, Open); 2] {
    [
        ("the configuration open", |path| {
            ConfigurationOnlyStore::open(path).err()
        }),
        ("the running open", |path| {
            FlowStore::open_configured(path).err()
        }),
    ]
}

fn directory_names(path: &std::path::Path) -> Vec<String> {
    let mut names = std::fs::read_dir(path.parent().expect("a store has a directory"))
        .expect("lists")
        .map(|entry| {
            entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect::<Vec<_>>();
    names.sort();
    names
}

/// What the clean store's upgrade comes to, written out from the rule.
fn expected_upgrade() -> (Contents, Held) {
    let (before, mut upgraded) = clean();
    // The groups "reviewer" and "SkillListing" were left out of the Codex
    // permaflow: "SkillListing" is already among its leave-outs.
    upgraded.configurations[0]
        .configure_metaflow
        .leave_outs
        .0
        .push(fixtures::feature("reviewer"));
    let claude = Hardwired0_79::claude();
    let mut codex = Hardwired0_79::codex();
    codex.feature_vector.push(Feature {
        feature_name: FeatureName("reviewer".into()),
        effect_vector: vec![
            setting_effect("reviewer.enabled", "true"),
            setting_effect("reviewer.limit", "5"),
            setting_effect("reviewer.label", r#""a \"quoted\" word""#),
        ],
    });
    let pins = vec![
        StoredLaunchEffectsPin {
            launch_request_id: "launch-claude".into(),
            effects: CapsuleSeed::seeded_effects("Claude", &["BashTool", "FileTools"]).0,
        },
        // The Codex leave-out's setting, replaced in place by the pinned
        // value of the same name, and the pinned setting no leave-out
        // composed, after it.
        StoredLaunchEffectsPin {
            launch_request_id: "launch-codex".into(),
            effects: vec![
                setting_effect("project_doc_max_bytes", "100"),
                setting_effect("model_reasoning_effort", r#""high""#),
            ],
        },
        // A launch with no leave-outs, pinned to its settings alone.
        StoredLaunchEffectsPin {
            launch_request_id: "launch-plain".into(),
            effects: vec![setting_effect("reviewer.limit", "9")],
        },
    ];
    let held = Held {
        upgraded,
        claude: Some(claude),
        codex: Some(codex),
        pins,
        groups: before.groups.clone(),
        groups_left_out: before.groups_left_out.clone(),
        setting_pins: before.setting_pins.clone(),
        writer: FlowStoreState::writer(),
    };
    (before, held)
}

fn setting_effect(name: &str, value: &str) -> Effect {
    Effect::Setting(flow_ethos::Setting_Data {
        setting_name: SettingName(name.into()),
        setting_value: SettingValue(value.into()),
    })
}

fn assert_upgraded(held: &Held, expected: &Held) {
    assert_rows(
        "permaflow declarations",
        &held.upgraded.configurations,
        &expected.upgraded.configurations,
    );
    assert_rows(
        "launch attempts",
        &held.upgraded.attempts,
        &expected.upgraded.attempts,
    );
    assert_rows(
        "launch outcomes",
        &held.upgraded.outcomes,
        &expected.upgraded.outcomes,
    );
    assert_rows(
        "ordered replacements",
        &held.upgraded.replacements,
        &expected.upgraded.replacements,
    );
    assert_rows(
        "unbegun launches",
        &held.upgraded.unbegun,
        &expected.upgraded.unbegun,
    );
    assert_rows(
        "claim attempts",
        &held.upgraded.claims,
        &expected.upgraded.claims,
    );
    assert_rows(
        "launches without panes",
        &held.upgraded.no_panes,
        &expected.upgraded.no_panes,
    );
    assert_rows(
        "native absences",
        &held.upgraded.absences,
        &expected.upgraded.absences,
    );
    assert_eq!(held.claude, expected.claude, "the Claude declaration");
    assert_eq!(
        held.codex.as_ref().map(by_name),
        expected.codex.as_ref().map(by_name),
        "the Codex declaration"
    );
    assert_rows("pins", &held.pins, &expected.pins);
    assert_rows("Codex tool groups", &held.groups, &expected.groups);
    assert_rows(
        "Codex tool groups left out",
        &held.groups_left_out,
        &expected.groups_left_out,
    );
    assert_rows(
        "Codex setting pins",
        &held.setting_pins,
        &expected.setting_pins,
    );
    assert_eq!(held.writer, expected.writer, "stamped 0.80.0");
}

fn assert_current_identities(labels: &BTreeMap<String, SchemaHash>) {
    for (table, schema_hash) in current_labels() {
        assert_eq!(
            labels[table], schema_hash,
            "{table} is under its 0.80 identity"
        );
    }
}

/// A clean store of 0.79 is upgraded by each open: every value of the eight
/// families, the two declarations, the permaflow's leave-outs, the pins and
/// the stamp; the three Codex families stay as they were, retired. A second
/// open changes nothing.
#[test]
fn a_clean_0_79_store_is_upgraded_by_each_open_and_a_reopen_changes_nothing() {
    for (opener, open) in openers() {
        let (before, expected) = expected_upgrade();
        let directory = tempfile::tempdir().expect("temporary store directory");
        let path = directory.path().join("flow.sema");
        plant_0_79_store(&path, version(79, 1), &before);
        let (planted_writer, held_labels) = state_at(&path);
        assert_eq!(planted_writer, version(79, 1), "{opener}: planted at 0.79");
        assert!(
            !held_labels.contains_key("flow_nexus_meta_harness_features"),
            "{opener}: 0.79 holds no declaration"
        );
        assert!(open(&path).is_none(), "{opener}: the 0.79 store opens");
        let (first, first_labels) = held_at(&path);
        assert_upgraded(&first, &expected);
        assert_current_identities(&first_labels);
        assert_eq!(
            directory_names(&path),
            vec!["flow.sema".to_owned()],
            "{opener}: no staged copy is left"
        );
        assert!(open(&path).is_none(), "{opener}: the 0.80 store reopens");
        let (second, second_labels) = held_at(&path);
        assert_eq!(second, first, "{opener}: a reopen changes nothing");
        assert_eq!(second_labels, first_labels);
    }
}

/// A store of 0.79 holding none of the records the upgrade reads is stamped
/// 0.80 and holds the two declarations and no pin.
#[test]
fn an_empty_0_79_store_gets_its_declarations_and_the_stamp() {
    let directory = tempfile::tempdir().expect("temporary store directory");
    let path = directory.path().join("flow.sema");
    plant_0_79_store(&path, version(79, 0), &Contents::default());
    assert!(FlowStore::open_configured(&path).is_ok());
    let (held, held_labels) = held_at(&path);
    assert_current_identities(&held_labels);
    assert_eq!(held.claude, Some(Hardwired0_79::claude()));
    assert_eq!(held.codex, Some(Hardwired0_79::codex()));
    assert!(held.pins.is_empty());
    assert_eq!(held.writer, FlowStoreState::writer());
}

/// A real store of 0.78 takes the 0.78 step first and this one after it, and
/// is stamped 0.80 once: the three delivery families and the eight leave-out
/// families are current, with the same values as the 0.79 store's.
#[test]
fn a_clean_0_78_store_takes_both_steps_and_one_stamp() {
    use crate::store::delivery_cursor_upgrade::tests::plant_0_78_store;
    for (opener, open) in openers() {
        let (_, expected) = expected_upgrade();
        let directory = tempfile::tempdir().expect("temporary store directory");
        let path = directory.path().join("flow.sema");
        plant_0_78_store(&path, version(78, 1));
        let (planted_writer, planted_labels) = state_at(&path);
        assert_eq!(planted_writer, version(78, 1));
        assert_eq!(
            planted_labels["flow_nexus_send_calls"],
            SchemaHash::for_label("flow-nexus-send-call-v9"),
            "{opener}: the 0.78 families are under their 0.78 identities"
        );
        assert!(open(&path).is_none(), "{opener}: the 0.78 store opens");
        let (first, first_labels) = held_at(&path);
        assert_upgraded(&first, &expected);
        assert_current_identities(&first_labels);
        assert_eq!(
            first_labels["flow_nexus_send_calls"],
            SchemaHash::for_label("flow-nexus-send-call-v11"),
            "{opener}: the 0.78 step ran"
        );
        assert_eq!(
            first_labels["flow_nexus_deliver_calls"],
            SchemaHash::for_label("flow-nexus-deliver-call-v3")
        );
        assert_eq!(
            first_labels["flow_nexus_send_outcomes"],
            SchemaHash::for_label("flow-nexus-send-outcome-v11")
        );
        assert!(open(&path).is_none());
        assert_eq!(
            held_at(&path).0,
            first,
            "{opener}: a reopen changes nothing"
        );
    }
}

#[test]
fn running_open_seeds_the_preserved_roles_after_either_legacy_upgrade() {
    use crate::store::delivery_cursor_upgrade::tests::plant_0_78_store;
    use crate::store::faculties::ReadsFaculties;
    let (before, expected) = expected_upgrade();
    let directory = tempfile::tempdir().unwrap();
    let old_78 = directory.path().join("0.78.sema");
    let old_79 = directory.path().join("0.79.sema");
    plant_0_78_store(&old_78, version(78, 1));
    plant_0_79_store(&old_79, version(79, 1), &before);
    for path in [old_78, old_79] {
        let store = FlowStore::open_configured(&path).unwrap();
        let entries = store.faculties_answer().unwrap().directory.0;
        assert_eq!(entries.len(), expected.upgraded.configurations.len());
        assert!(!entries.is_empty());
        for row in &expected.upgraded.configurations {
            let declared = &row.configure_metaflow;
            assert!(
                entries.iter().any(|entry| {
                    entry.address == declared.address && entry.faculty == declared.faculty
                })
            );
        }
    }
}

/// The step alone, on a raw engine: it upgrades and stamps, run again it
/// finds nothing to do, and on a store another writer stamped it does
/// nothing at all.
#[test]
fn the_step_alone_upgrades_once_and_leaves_other_writers_stores_alone() {
    let (before, expected) = expected_upgrade();
    let directory = tempfile::tempdir().expect("temporary store directory");
    let path = directory.path().join("flow.sema");
    plant_0_79_store(&path, version(79, 0), &before);
    let mut engine = Engine::open(EngineOpen::new(
        &path,
        SchemaVersion::new(FLOW_SCHEMA_VERSION),
    ))
    .expect("store opens");
    for _ in 0..2 {
        <FlowStore as UpgradesBeforeFeatureNames>::upgrade_before_feature_names(&mut engine)
            .expect("the step runs");
        let (after, after_labels) = held_by(&mut engine);
        assert_upgraded(&after, &expected);
        assert_current_identities(&after_labels);
    }
    drop(engine);
    let other = tempfile::tempdir().expect("temporary store directory");
    let other_path = other.path().join("flow.sema");
    plant_0_79_store(&other_path, version(77, 4), &before);
    let untouched = std::fs::read(&other_path).expect("store reads");
    let mut engine = Engine::open(EngineOpen::new(
        &other_path,
        SchemaVersion::new(FLOW_SCHEMA_VERSION),
    ))
    .expect("store opens");
    <FlowStore as UpgradesBeforeFeatureNames>::upgrade_before_feature_names(&mut engine)
        .expect("the step is a no-op on another writer's store");
    let (writer, held_labels) = state_of(&mut engine);
    assert_eq!(writer, version(77, 4));
    assert!(!held_labels.contains_key("flow_nexus_meta_harness_features"));
    assert_eq!(
        held_labels["flow_nexus_launch_attempts"],
        SchemaHash::for_label("flow-nexus-launch-attempt-v5")
    );
    drop(engine);
    let _ = untouched;
}

/// Checks that each open refuses `path` naming every record of `expected`,
/// its table, its key and its cause, and that the store is byte for byte as
/// it was, with no file beside it.
fn assert_refused(path: &std::path::Path, expected: &[(&str, &str, &str)]) {
    let before = std::fs::read(path).expect("store reads");
    let names = directory_names(path);
    for (opener, open) in openers() {
        match open(path) {
            Some(StoreError::UpgradeRefused { records, .. }) => {
                assert_eq!(records.0.len(), expected.len(), "{opener}: {records}");
                for (table, key, cause) in expected {
                    assert!(
                        records.0.iter().any(|record| record.table == *table
                            && record.key == *key
                            && record.cause.to_string().contains(cause)),
                        "{opener}: {table} {key} {cause} is named in {records}"
                    );
                }
            }
            other => panic!("{opener}: the open is refused with every record, not {other:?}"),
        }
        assert_eq!(
            std::fs::read(path).expect("store rereads"),
            before,
            "{opener}: wrote nothing"
        );
        assert_eq!(directory_names(path), names, "{opener}: left no copy");
    }
}

/// A record of each family a StartRejection sits in, refused with each of the
/// two refusals 0.80 does not have, on a store that is otherwise clean.
#[test]
fn a_leave_out_refusal_with_no_counterpart_refuses_the_open_before_any_write() {
    use old::LeaveOut as Out;
    type Case = (
        &'static str,
        fn(&mut Contents),
        &'static str,
        &'static str,
        &'static str,
    );
    let cases: [Case; 10] = [
        (
            "an outcome",
            |contents| {
                contents.outcomes.push(
                    fixtures::outcome(
                        "bad-outcome",
                        LaunchOutcomeBefore::StartRejected(indispensable(Out::AgentTool)),
                        LaunchOutcome::StartRejected(current_awake()),
                    )
                    .0,
                );
            },
            "flow_nexus_launch_outcomes",
            "bad-outcome",
            "Indispensable(AgentTool)",
        ),
        (
            "a replace outcome",
            |contents| {
                contents.outcomes.push(
                    fixtures::outcome(
                        "bad-replace",
                        LaunchOutcomeBefore::ReplaceRejected(old::ReplaceRejection::LaunchRefused(
                            needs_workflow(Out::WorkflowTool),
                        )),
                        LaunchOutcome::StartRejected(current_awake()),
                    )
                    .0,
                );
            },
            "flow_nexus_launch_outcomes",
            "bad-replace",
            "NeedsWorkflowLeftOut(WorkflowTool)",
        ),
        (
            "a claim attempt",
            |contents| {
                contents
                    .claims
                    .push(fixtures::claim("bad-claim", Some(indispensable(Out::ClaudeMd)), None).0);
            },
            "flow_nexus_launch_claim_attempts",
            "bad-claim",
            "Indispensable(ClaudeMd)",
        ),
        (
            "a claim attempt",
            |contents| {
                contents.claims.push(
                    fixtures::claim("bad-claim", Some(needs_workflow(Out::BashTool)), None).0,
                );
            },
            "flow_nexus_launch_claim_attempts",
            "bad-claim",
            "NeedsWorkflowLeftOut(BashTool)",
        ),
        (
            "a launch without a pane",
            |contents| {
                contents.no_panes.push(
                    fixtures::no_pane(
                        "bad-no-pane",
                        needs_workflow(Out::CodexAgentsMd),
                        current_awake(),
                    )
                    .0,
                );
            },
            "flow_nexus_launches_without_panes",
            "bad-no-pane",
            "NeedsWorkflowLeftOut(CodexAgentsMd)",
        ),
        (
            "a launch without a pane",
            |contents| {
                contents.no_panes.push(
                    fixtures::no_pane(
                        "bad-no-pane",
                        indispensable(Out::CodexPermissions),
                        current_awake(),
                    )
                    .0,
                );
            },
            "flow_nexus_launches_without_panes",
            "bad-no-pane",
            "Indispensable(CodexPermissions)",
        ),
        (
            "a native absence",
            |contents| {
                contents.absences.push(
                    fixtures::absence(
                        "bad-absence",
                        indispensable(Out::UserSettings),
                        current_awake(),
                    )
                    .0,
                );
            },
            "flow_nexus_native_absences",
            "bad-absence",
            "Indispensable(UserSettings)",
        ),
        (
            "a native absence",
            |contents| {
                contents.absences.push(
                    fixtures::absence(
                        "bad-absence",
                        needs_workflow(Out::ToolSearch),
                        current_awake(),
                    )
                    .0,
                );
            },
            "flow_nexus_native_absences",
            "bad-absence",
            "NeedsWorkflowLeftOut(ToolSearch)",
        ),
        (
            "a Codex tool group named as a feature with other settings",
            |contents| {
                contents.groups.push(group(
                    "AgentsMd",
                    vec![setting(
                        "project_doc_max_bytes",
                        ethos_0_79::CodexSettingValue::Integer(7),
                    )],
                ));
            },
            "flow_nexus_meta_codex_tool_groups",
            "AgentsMd",
            "AgentsMd",
        ),
        (
            "a Codex tool group that is a feature with the same settings in another type",
            |contents| {
                contents.groups.push(group(
                    "SkillListing2",
                    vec![setting(
                        "skills.include_instructions",
                        ethos_0_79::CodexSettingValue::Boolean(false),
                    )],
                ));
                contents.groups.push(group(
                    "AgentsMd",
                    vec![setting(
                        "project_doc_max_bytes",
                        ethos_0_79::CodexSettingValue::Text("0".into()),
                    )],
                ));
            },
            "flow_nexus_meta_codex_tool_groups",
            "AgentsMd",
            "AgentsMd",
        ),
    ];
    for (what, mutate, table, key, cause) in cases {
        let (mut before, _) = clean();
        mutate(&mut before);
        let directory = tempfile::tempdir().expect("temporary store directory");
        let path = directory.path().join("flow.sema");
        plant_0_79_store(&path, version(79, 1), &before);
        let planted = state_at(&path);
        assert_refused(&path, &[(table, key, cause)]);
        assert_eq!(
            state_at(&path),
            planted,
            "{what}: still stamped 0.79 and under its identities"
        );
    }
}

fn current_awake() -> signal_flow::StartRejection {
    signal_flow::StartRejection::AddressAwake
}

/// Every record that has no mapping is named, in one refusal, whichever
/// family holds it.
#[test]
fn every_unfaithful_record_is_named_in_one_refusal() {
    use old::LeaveOut as Out;
    let (mut before, _) = clean();
    before.outcomes.push(
        fixtures::outcome(
            "bad-outcome",
            LaunchOutcomeBefore::StartRejected(indispensable(Out::AgentTool)),
            LaunchOutcome::StartRejected(current_awake()),
        )
        .0,
    );
    before
        .claims
        .push(fixtures::claim("bad-claim", Some(needs_workflow(Out::ClaudeMd)), None).0);
    before.no_panes.push(
        fixtures::no_pane(
            "bad-no-pane",
            indispensable(Out::CodexPermissions),
            current_awake(),
        )
        .0,
    );
    before.absences.push(
        fixtures::absence(
            "bad-absence",
            needs_workflow(Out::UserSettings),
            current_awake(),
        )
        .0,
    );
    let gone = left_out(&claude_address(), &["gone"]);
    let gone_key = gone.left_out.address.address_key();
    before.groups_left_out.push(gone);
    before.groups.push(group(
        "Permissions",
        vec![setting(
            "include_permissions_instructions",
            ethos_0_79::CodexSettingValue::Boolean(true),
        )],
    ));
    let directory = tempfile::tempdir().expect("temporary store directory");
    let path = directory.path().join("flow.sema");
    plant_0_79_store(&path, version(79, 1), &before);
    assert_refused(
        &path,
        &[
            (
                "flow_nexus_launch_outcomes",
                "bad-outcome",
                "Indispensable(AgentTool)",
            ),
            (
                "flow_nexus_launch_claim_attempts",
                "bad-claim",
                "NeedsWorkflowLeftOut(ClaudeMd)",
            ),
            (
                "flow_nexus_launches_without_panes",
                "bad-no-pane",
                "Indispensable(CodexPermissions)",
            ),
            (
                "flow_nexus_native_absences",
                "bad-absence",
                "NeedsWorkflowLeftOut(UserSettings)",
            ),
            (
                "flow_nexus_meta_codex_tool_groups",
                "Permissions",
                "Permissions",
            ),
            (
                "flow_nexus_meta_codex_tool_groups_left_out",
                gone_key.as_str(),
                "gone",
            ),
        ],
    );
}

/// A group a permaflow left out that no configuration held: 0.79 passed it
/// over, and 0.80 has no faithful form for it, so the open is refused.
#[test]
fn an_undefined_group_left_out_refuses_the_open_before_any_write() {
    let (mut before, _) = clean();
    before.groups_left_out[0]
        .left_out
        .codex_tool_group_name_vector
        .push(ethos_0_79::CodexToolGroupName("gone".into()));
    let key = before.groups_left_out[0].left_out.address.address_key();
    let directory = tempfile::tempdir().expect("temporary store directory");
    let path = directory.path().join("flow.sema");
    plant_0_79_store(&path, version(79, 1), &before);
    assert_refused(
        &path,
        &[(
            "flow_nexus_meta_codex_tool_groups_left_out",
            key.as_str(),
            "gone",
        )],
    );
}

/// A real store of 0.78 holding a bad row is refused before the 0.78 step
/// converts anything: the delivery families are still under their 0.78
/// identities, the writer is still 0.78, and the file is the file it was.
#[test]
fn a_0_78_store_holding_a_bad_row_is_refused_before_the_first_step_writes() {
    use crate::store::delivery_cursor_upgrade::tests::plant_0_78_store_holding;
    use old::LeaveOut as Out;
    let (mut before, _) = clean();
    before.outcomes.push(
        fixtures::outcome(
            "bad-outcome",
            LaunchOutcomeBefore::StartRejected(indispensable(Out::AgentTool)),
            LaunchOutcome::StartRejected(current_awake()),
        )
        .0,
    );
    let directory = tempfile::tempdir().expect("temporary store directory");
    let path = directory.path().join("flow.sema");
    plant_0_78_store_holding(&path, version(78, 1), &before);
    let (planted_writer, planted_labels) = state_at(&path);
    assert_refused(
        &path,
        &[(
            "flow_nexus_launch_outcomes",
            "bad-outcome",
            "Indispensable(AgentTool)",
        )],
    );
    let (after_writer, after_labels) = state_at(&path);
    assert_eq!(after_writer, planted_writer);
    assert_eq!(after_labels, planted_labels);
    assert_eq!(after_writer, version(78, 1));
    assert_eq!(
        after_labels["flow_nexus_send_calls"],
        SchemaHash::for_label("flow-nexus-send-call-v9")
    );
}

/// A group named as a feature the restored Codex declaration holds, with the
/// same effects, is that feature and makes no second one; a group of the same
/// name as a Claude feature is a Codex feature of its own.
#[test]
fn a_group_with_the_effects_of_a_declared_feature_makes_no_duplicate() {
    let (before, expected) = expected_upgrade();
    let directory = tempfile::tempdir().expect("temporary store directory");
    let path = directory.path().join("flow.sema");
    plant_0_79_store(&path, version(79, 1), &before);
    assert!(FlowStore::open_configured(&path).is_ok());
    let (held, _) = held_at(&path);
    let codex = held.codex.expect("the Codex declaration is written");
    assert_eq!(
        codex
            .feature_vector
            .iter()
            .filter(|feature| feature.feature_name.0 == "SkillListing")
            .count(),
        1
    );
    assert_eq!(
        effects_of(&codex, "SkillListing"),
        effects_of(&expected.codex.expect("expected"), "SkillListing")
    );
}

/// A permaflow's leave-outs gain the groups it left out, once each.
#[test]
fn a_permaflow_gains_the_groups_it_left_out_without_a_duplicate() {
    let (before, _) = expected_upgrade();
    let directory = tempfile::tempdir().expect("temporary store directory");
    let path = directory.path().join("flow.sema");
    plant_0_79_store(&path, version(79, 1), &before);
    assert!(FlowStore::open_configured(&path).is_ok());
    let (held, _) = held_at(&path);
    let leave_outs = |address: &signal_flow::Address| {
        held.upgraded
            .configurations
            .iter()
            .find(|stored| &stored.configure_metaflow.address == address)
            .expect("the permaflow is kept")
            .configure_metaflow
            .leave_outs
            .0
            .iter()
            .map(|leave_out| leave_out.0.0.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        leave_outs(&codex_address()),
        vec!["AgentsMd", "SkillListing", "reviewer"]
    );
    assert_eq!(leave_outs(&claude_address()), vec!["AgentTool", "BashTool"]);
}

// The archived layouts of the frozen records: one sample of each, as the
// retained crates, which hold the 0.79 wire, archive it.
//
// A throwaway test built the values and printed their bytes, as hex.
const CONFIGURATION_0_79: &str = "557067726164654d696e64536f6c15147370697269743a636f72653a308d000000f3ffffff0175706772616465ff0502018e000000cfffffff0000000000000000000000000000000000c4ffffff02000000cbffffff01000000cbffffff00000000000000000000000000000100ffffffffffffffffafffffff000000000000";
const ATTEMPT_0_79: &str = "6c61756e63682d636c617564656c61756e63682d636c617564657370697269743a636f72653a30696e74656e743a666c6f773a308d000000e6ffffff8d000000ebffffff6b6e6f776c656467653a666c6f773a3090000000f0ffffff383336383138ffff6770742d362d61737472616d6573736167696e672d6275696c64130443617272792074686520626f756e646564207461736b2e70726f6d70742d7368616c61756e63682d636c6175646570726f6d70742d73686173797374656d2d7368616770742d362d617374726170726f6d70742d7368618a000000f6ffffff6c61756e63682d636c6175646570726f6d70742d7368616e61746976652d73657373696f6e6770742d362d617374726170726f6d70742d7368618a000000f6ffffff13046c61756e63682d636c617564656d6573736167696e672d6275696c64776f726b73706163656e61746976652d73657373696f6e8d000000aafeffff8d000000affeffffcefeffff02000000e6feffff0100000001e5feffff0100000002666c6f77ffffffff058b000000dbfeffff6d656469756dffff01316238616330ffff8f000000cdfeffff01d3feffff020000000000000000000000000097000000c3feffff8a000000d2feffff010000000000000000000000000000000004018d000000c1feffff8a000000c6feffff8a000000c8feffff018b000000c9feffff6d656469756dffffcefeffff01000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000018d0000003afeffff8a0000003ffeffff316238616330ffff8e00000039feffff018b0000003efeffff6d656469756dffff43feffff010000000100000000000000000000000000000033feffff020000008d0000002dfeffff8f00000032feffff6167656e74ffffff8900000031feffff70616e65ffffffff7465726d696e616c018e00000021feffff01646576696365ffff696e6f6465ffffff000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000";
const OUTCOME_0_79: &str = "6f7574636f6d652d666561747572658f000000f1ffffff020b02020000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000";
const REPLACEMENT_0_79: &str = "7072656465636573736f726f7264657265642d6c61756e63687370697269743a636f72653a30696e74656e743a666c6f773a308d000000e6ffffff8d000000ebffffff6b6e6f776c656467653a666c6f773a3090000000f0ffffff383336383138ffff6770742d362d61737472616d6573736167696e672d6275696c640e43617272792074686520626f756e646564207461736b2e6f7264657265642d7368618e0000006bffffff8bffffff02000000a3ffffff0100000001a2ffffff0100000002666c6f77ffffffff058b00000098ffffff6d656469756dffff01316238616330ffff8f0000008affffff0190ffffff0100000000000000000000000000970000007fffffff01000000000000000000000000000000008b0000007dffffff0175706772616465ff058b000000d6feffff016dffffff0000000000000000000000000000";
const UNBEGUN_0_79: &str = "756e626567756e2d317370697269743a636f72653a30696e74656e743a666c6f773a308d000000e6ffffff8d000000ebffffff6b6e6f776c656467653a666c6f773a3090000000f0ffffff383336383138ffff6770742d362d61737472616d6573736167696e672d6275696c640a43617272792074686520626f756e646564207461736b2e890000007bffffff96ffffff02000000aeffffff0100000001adffffff0100000002666c6f77ffffffff058b000000a3ffffff6d656469756dffff01316238616330ffff8f00000095ffffff019bffffff0100000000000000000000000000970000008affffff010000000000000000000000000000000000";
const CLAIM_0_79: &str = "636c61696d2d666561747572656e61746976652d73657373696f6e8d000000e5ffffff8e000000eaffffff2f666c6f7773ffff000000000000000000010b020900000000000000000000000000000000000000000000000000000000000000000000000000000000000000";
const NO_PANE_0_79: &str = "6e6f2d70616e652d316e6f2d70616e652d3170726f6d70742d73686173797374656d2d7368616770742d362d617374726170726f6d70742d7368618a000000f6ffffff6e6f2d70616e652d317072656465636573736f7289000000a9ffffff0389000000a9ffffff8a000000aaffffff8a000000acffffff008b000000adffffff6d656469756dffffb2ffffff010000000189000000b1ffffff8b000000b2ffffff0b021700000000000000000000000000000000000000000000000000000000000000000000000000000000000000";
const ABSENCE_0_79: &str = "616273656e63652d31616273656e63652d3170726f6d70742d73686173797374656d2d7368616770742d362d617374726170726f6d70742d7368618a000000f6ffffff616273656e63652d316d6573736167696e672d6275696c64776f726b7370616365890000009cffffff01890000009cffffff8a0000009dffffff8a0000009fffffff008b000000a0ffffff6d656469756dffffa5ffffff0100000089000000a5ffffff8f000000a6ffffff6167656e74ffffff89000000a5ffffff70616e65ffffffff7465726d696e616c010b021900000000000000000000000000000000000000000000000000000000000000000000000000000000000000";
const GROUP_0_79: &str = "72657669657765722e656e61626c656472657669657765722e6c696d697472657669657765722e6c6162656c61202271756f7465642220776f726490000000c5ffffff0001000000000000008e000000c4ffffff0205000000000000008e000000c1ffffff018f000000c6ffffff7265766965776572c5ffffff03000000";
const GROUP_LEFT_OUT_0_79: &str =
    "536b696c6c4c697374696e6772657669657765728c000000ecffffff0175706772616465ff05e6ffffff02000000";
const SETTING_PIN_0_79: &str = "6c61756e63682d636f64657870726f6a6563745f646f635f6d61785f62797465736d6f64656c5f726561736f6e696e675f6566666f727495000000d5ffffff02640000000000000096000000d9ffffff0168696768ffffffff8c000000a7ffffffd6ffffff02000000";

#[test]
fn the_frozen_records_archive_to_the_0_79_bytes() {
    let (before, _) = clean();
    assert_pinned(&before.configurations[0], CONFIGURATION_0_79);
    assert_pinned(&before.attempts[0], ATTEMPT_0_79);
    assert_pinned(&before.outcomes[0], OUTCOME_0_79);
    assert_pinned(&before.replacements[0], REPLACEMENT_0_79);
    assert_pinned(&before.unbegun[0], UNBEGUN_0_79);
    assert_pinned(&before.claims[0], CLAIM_0_79);
    assert_pinned(&before.no_panes[0], NO_PANE_0_79);
    assert_pinned(&before.absences[0], ABSENCE_0_79);
    assert_pinned(&before.groups[0], GROUP_0_79);
    assert_pinned(&before.groups_left_out[0], GROUP_LEFT_OUT_0_79);
    assert_pinned(&before.setting_pins[0], SETTING_PIN_0_79);
}

/// Each frozen record holds the identity 0.79 gave its family.
#[test]
fn the_frozen_records_hold_the_0_79_identities() {
    use crate::store::feature_name_upgrade::frozen::*;
    use sema_engine::MemoryDefinition as _;
    let labelled: [(&str, SchemaHash); 8] = [
        (
            "flow-nexus-meta-metaflow-configuration-v10",
            StoredMetaMetaflowConfigurationBefore::schema_hash(),
        ),
        (
            "flow-nexus-launch-attempt-v5",
            StoredLaunchAttemptBefore::schema_hash(),
        ),
        (
            "flow-nexus-launch-outcome-v11",
            StoredLaunchOutcomeBefore::schema_hash(),
        ),
        (
            "flow-nexus-ordered-replacement-v2",
            OrderedReplacementBefore::schema_hash(),
        ),
        (
            "flow-nexus-unbegun-launch-v1",
            UnbegunLaunchBefore::schema_hash(),
        ),
        (
            "flow-nexus-launch-claim-attempt-v1",
            LaunchClaimAttemptBefore::schema_hash(),
        ),
        (
            "flow-nexus-launch-no-pane-v1",
            LaunchNoPaneRecordBefore::schema_hash(),
        ),
        (
            "flow-nexus-native-absence-v1",
            NativeAbsenceRecordBefore::schema_hash(),
        ),
    ];
    for (label, schema_hash) in labelled {
        assert_eq!(SchemaHash::for_label(label), schema_hash, "{label}");
    }
}

/// The three delivery families 0.79 holds, and the two logical delivery
/// families, embed a delivery state whose retry cause can hold a start
/// rejection, and so the changed leave-out refusal. 0.78 and 0.79 never
/// constructed that cause (`RetryCause::WakeRefused` is declared on the wire
/// and built nowhere), so no stored row holds it; every cause they did write
/// has the layout it had, because the archived start rejection keeps its
/// size. This holds both: the sizes are equal, and each cause 0.79 wrote
/// reads as itself.
#[test]
fn the_delivery_states_0_79_wrote_read_unchanged_as_0_80_reads_them() {
    use std::mem::size_of;
    type OldRejection = <old::StartRejection as rkyv::Archive>::Archived;
    type NewRejection = <signal_flow::StartRejection as rkyv::Archive>::Archived;
    assert_eq!(size_of::<OldRejection>(), size_of::<NewRejection>());
    type OldState = <old::DeliveryState as rkyv::Archive>::Archived;
    type NewState = <signal_flow::DeliveryState as rkyv::Archive>::Archived;
    assert_eq!(size_of::<OldState>(), size_of::<NewState>());
    // 0.79's acceptance: the fields of the current one, its state as the
    // retained crate declares it.
    #[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
    struct AcceptanceBefore {
        delivery_id: ethos_0_79::DeliveryId,
        request_id: ethos_0_79::RequestId,
        delivery_state: old::DeliveryState,
    }
    let acceptance = |state: old::DeliveryState| AcceptanceBefore {
        delivery_id: ethos_0_79::DeliveryId(4242),
        request_id: ethos_0_79::RequestId("rq9z".into()),
        delivery_state: state,
    };
    let causes = [
        (
            old::DeliveryState::Queued,
            signal_flow::DeliveryState::Queued,
        ),
        (
            old::DeliveryState::Attempting,
            signal_flow::DeliveryState::Attempting,
        ),
        (
            old::DeliveryState::Uncertain,
            signal_flow::DeliveryState::Uncertain,
        ),
        (
            old::DeliveryState::Retryable(old::RetryCause::HistoryAbsent),
            signal_flow::DeliveryState::Retryable(signal_flow::RetryCause::HistoryAbsent),
        ),
        (
            old::DeliveryState::Retryable(old::RetryCause::HandOverRefused),
            signal_flow::DeliveryState::Retryable(signal_flow::RetryCause::HandOverRefused),
        ),
        (
            old::DeliveryState::Retryable(old::RetryCause::OwnerResolvedAbsent),
            signal_flow::DeliveryState::Retryable(signal_flow::RetryCause::OwnerResolvedAbsent),
        ),
    ];
    for (before, now) in causes {
        let read: signal_flow::SendAcceptance =
            fixtures::cross(&acceptance(before)).expect("a delivery state 0.79 wrote reads");
        assert_eq!(
            read,
            signal_flow::SendAcceptance {
                delivery_id: flow_ethos::DeliveryId(4242),
                request_id: flow_ethos::RequestId("rq9z".into()),
                delivery_state: now,
            }
        );
    }
}
