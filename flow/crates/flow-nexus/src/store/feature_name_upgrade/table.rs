//! What each of the 26 leave-outs of Flow 0.79 did, as 0.79's own code
//! hardwired it: the harness declarations the upgrade writes for a store
//! 0.78 or 0.79 wrote, which holds none.
//!
//! This is migration data for that one upgrade and nothing else. No launch
//! reads it, it is never a fallback for a declaration the store lacks, and
//! the declarations it wrote are the only ones a launch of the upgraded
//! store reads. The effects are those of `lean.rs` (`arguments`,
//! `environment`, `disallowed_tools`, the attribution setting) and
//! `codex.rs` (`exclusion_config`) at Flow 0.79.0, commit 6705cc00, each
//! variant written as the feature of its name, the six Codex ones without
//! their `Codex` prefix. A test holds the table equal to the effects of the
//! seed's declarations, in `crates/flow-nexus/capsule/configure.datom`.

use flow_ethos::{
    Effect, Environment_Data, EnvironmentName, EnvironmentValue, Feature, FeatureName,
    HarnessFeatures, HarnessName, Setting_Data, SettingName, SettingValue,
};

/// One effect as the 0.79 code wrote it.
#[derive(Clone, Copy)]
enum Hardwired {
    /// A switch of the Claude command line, its word and its value.
    Flag(&'static str),
    /// An environment variable of the Claude process.
    Environment(&'static str, &'static str),
    /// A setting, its value as the harness reads it.
    Setting(&'static str, &'static str),
}

/// An effect of the 0.79 code as the effect 0.80 declares.
trait BecomesEffect {
    fn effect(self) -> Effect;
}

impl BecomesEffect for Hardwired {
    fn effect(self) -> Effect {
        match self {
            Self::Flag(flag) => Effect::Flag(flag.to_owned()),
            Self::Environment(name, value) => Effect::Environment(Environment_Data {
                environment_name: EnvironmentName(name.to_owned()),
                environment_value: EnvironmentValue(value.to_owned()),
            }),
            Self::Setting(name, value) => Effect::Setting(Setting_Data {
                setting_name: SettingName(name.to_owned()),
                setting_value: SettingValue(value.to_owned()),
            }),
        }
    }
}

use Hardwired::{Environment, Flag, Setting};

/// The tools Claude Code defers to ToolSearch: leaving them out removes
/// their names from the listing.
const CLAUDE_DEFERRED_TOOLS: &str = "--disallowedTools CronCreate,CronDelete,CronList,DesignSync,EnterWorktree,ExitWorktree,LSP,Monitor,NotebookEdit,PushNotification,RemoteTrigger,SendMessage,TaskStop,WebFetch,WebSearch";

/// The Claude leave-outs of 0.79, in the order of the old enum.
const CLAUDE: &[(&str, &[Hardwired])] = &[
    (
        "ClaudeAiConnectors",
        &[Environment("ENABLE_CLAUDEAI_MCP_SERVERS", "false")],
    ),
    ("ConfiguredMcpServers", &[Flag("--strict-mcp-config")]),
    ("AgentTool", &[Flag("--disallowedTools Agent")]),
    (
        "ExplorePlanAgents",
        &[Environment("CLAUDE_CODE_DISABLE_EXPLORE_PLAN_AGENTS", "1")],
    ),
    ("FileTools", &[Flag("--disallowedTools Read,Edit,Write")]),
    (
        "WorkflowTool",
        &[
            Environment("CLAUDE_CODE_DISABLE_WORKFLOWS", "1"),
            Flag("--disallowedTools Workflow"),
        ],
    ),
    (
        "ScheduleWakeupTool",
        &[Flag("--disallowedTools ScheduleWakeup")],
    ),
    (
        "ReportFindingsTool",
        &[Flag("--disallowedTools ReportFindings")],
    ),
    ("ListAgentsTool", &[Flag("--disallowedTools ListAgents")]),
    ("CronTools", &[Environment("CLAUDE_CODE_DISABLE_CRON", "1")]),
    ("WebTools", &[Flag("--disallowedTools WebFetch,WebSearch")]),
    ("DeferredTools", &[Flag(CLAUDE_DEFERRED_TOOLS)]),
    (
        "SkillTool",
        &[
            Flag("--disable-slash-commands"),
            Flag("--disallowedTools Skill"),
        ],
    ),
    (
        "BundledSkills",
        &[Environment("CLAUDE_CODE_DISABLE_BUNDLED_SKILLS", "1")],
    ),
    (
        "ClaudeMd",
        &[Environment("CLAUDE_CODE_DISABLE_CLAUDE_MDS", "1")],
    ),
    (
        "GitInstructions",
        &[Environment("CLAUDE_CODE_DISABLE_GIT_INSTRUCTIONS", "1")],
    ),
    (
        "AttributionReminder",
        &[Setting("attribution", r#"{"commit":"","pr":""}"#)],
    ),
    ("UserSettings", &[Flag("--setting-sources project")]),
    ("ToolSearch", &[Flag("--disallowedTools ToolSearch")]),
    ("BashTool", &[Flag("--disallowedTools Bash")]),
];

/// The Codex leave-outs of 0.79, in the order of the old enum, named
/// without their `Codex` prefix.
const CODEX: &[(&str, &[Hardwired])] = &[
    (
        "SkillListing",
        &[Setting("skills.include_instructions", "false")],
    ),
    ("AgentsMd", &[Setting("project_doc_max_bytes", "0")]),
    (
        "CollaborationMode",
        &[Setting("include_collaboration_mode_instructions", "false")],
    ),
    (
        "EnvironmentContext",
        &[Setting("include_environment_context", "false")],
    ),
    (
        "Permissions",
        &[Setting("include_permissions_instructions", "false")],
    ),
    (
        "DeveloperInstructions",
        &[
            Setting("developer_instructions", r#""""#),
            Setting(
                "features.multi_agent_v2.root_agent_usage_hint_text",
                r#""""#,
            ),
            Setting(
                "features.multi_agent_v2.multi_agent_mode_hint_text",
                r#""""#,
            ),
        ],
    ),
];

/// The two harness declarations 0.79 hardwired.
pub(crate) trait RestoresHardwiredFeatures {
    /// The declaration of the Claude harness.
    fn claude() -> HarnessFeatures;
    /// The declaration of the Codex harness, before any Codex tool group is
    /// added to it.
    fn codex() -> HarnessFeatures;
}

/// The table of this module, as the namespace the two declarations are read
/// from.
pub(crate) struct Hardwired0_79;

/// A harness declaration drawn from one of the tables of this module.
trait DeclaresHarness {
    fn declaration(harness: &str, table: &[(&str, &[Hardwired])]) -> HarnessFeatures;
}

impl DeclaresHarness for Hardwired0_79 {
    fn declaration(harness: &str, table: &[(&str, &[Hardwired])]) -> HarnessFeatures {
        HarnessFeatures {
            harness_name: HarnessName(harness.to_owned()),
            feature_vector: table
                .iter()
                .map(|(name, effects)| Feature {
                    feature_name: FeatureName((*name).to_owned()),
                    effect_vector: effects.iter().map(|effect| effect.effect()).collect(),
                })
                .collect(),
        }
    }
}

impl RestoresHardwiredFeatures for Hardwired0_79 {
    fn claude() -> HarnessFeatures {
        Self::declaration("Claude", CLAUDE)
    }

    fn codex() -> HarnessFeatures {
        Self::declaration("Codex", CODEX)
    }
}
