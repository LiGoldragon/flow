//! Lean starts: the parts of a harness start a flow goes without.
//!
//! A launch's effective leave-outs are its Start's, or else its metaflow's
//! configured default. Each names a feature its harness declares as
//! configuration, and the declaration holds the effects that leave it out:
//! a flag, an environment variable or a setting. The effects a launch's
//! leave-outs compose are merged once (`crate::store::harness_features`)
//! and carried with the start; this module turns them into the harness's
//! words and reads them back. It names no feature: the declaration does.

use crate::generated::starter::{LeanStart, RendersLeanStart};
use flow_ethos::Effect;
use signal_flow::{HarnessKind, ToolSet};

/// The flag a Claude launch takes the tools it goes without by, and the one
/// that turns its slash commands off: the words a composed start is read
/// back by, for the tools the transcript must not show and the skill
/// listing it must not carry.
const DISALLOWED_TOOLS_FLAG: &str = "--disallowedTools";
const DISABLE_SLASH_COMMANDS_FLAG: &str = "--disable-slash-commands";

/// A flag as its declaration writes it: its word, then the value it takes,
/// when it takes one.
pub(crate) trait SplitsFlag {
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

/// What a composed start says, read back: the tools it removes, whether it
/// turned the slash commands off (which is what lists no skill), and the
/// settings it carries as the harness's name and value pairs.
pub(crate) trait ReadsComposedEffects {
    fn removed_tools(&self) -> Vec<String>;
    fn skill_listing_off(&self) -> bool;
    fn settings(&self) -> Vec<(String, String)>;
}

impl ReadsComposedEffects for LeanStart {
    fn removed_tools(&self) -> Vec<String> {
        let mut tools: Vec<String> = Vec::new();
        for effect in &self.composed_effects.0 {
            if let Effect::Flag(text) = effect
                && text.flag_word() == DISALLOWED_TOOLS_FLAG
                && let Some(value) = text.flag_value()
            {
                for tool in value.split(',') {
                    if !tools.iter().any(|known| known == tool) {
                        tools.push(tool.to_owned());
                    }
                }
            }
        }
        tools
    }

    fn skill_listing_off(&self) -> bool {
        self.composed_effects.0.iter().any(|effect| {
            matches!(effect, Effect::Flag(text) if text.flag_word() == DISABLE_SLASH_COMMANDS_FLAG)
        })
    }

    fn settings(&self) -> Vec<(String, String)> {
        self.composed_effects
            .0
            .iter()
            .filter_map(|effect| match effect {
                Effect::Setting(setting) => Some((
                    setting.setting_name.0.clone(),
                    setting.setting_value.0.clone(),
                )),
                _ => None,
            })
            .collect()
    }
}

impl RendersLeanStart for LeanStart {
    /// The harness's words: each flag, then, for a Codex terminal, each
    /// setting as `-c name=value`; a Claude setting is the `--settings`
    /// document's, never a word. The tool set follows, passed exactly as
    /// declared.
    fn arguments(&self) -> Vec<String> {
        let mut arguments = Vec::new();
        for effect in &self.composed_effects.0 {
            match effect {
                Effect::Flag(text) => {
                    arguments.push(text.flag_word().to_owned());
                    arguments.extend(text.flag_value().map(str::to_owned));
                }
                Effect::Setting(setting) if self.harness_kind == HarnessKind::Codex => {
                    arguments.push("-c".into());
                    arguments.push(format!(
                        "{}={}",
                        setting.setting_name.0, setting.setting_value.0
                    ));
                }
                Effect::Setting(_) | Effect::Environment(_) => {}
            }
        }
        // The tool set is configuration: a declared list is passed exactly
        // as declared, and the default passes none.
        let tools = match &self.tool_set {
            ToolSet::Explicit(tools) => Some(tools.clone()),
            ToolSet::Default => None,
        };
        if self.harness_kind == HarnessKind::Claude
            && let Some(tools) = tools
        {
            arguments.push("--tools".into());
            arguments.push(tools.join(","));
        }
        arguments
    }

    fn environment(&self) -> Vec<String> {
        self.composed_effects
            .0
            .iter()
            .filter_map(|effect| match effect {
                Effect::Environment(variable) => Some(format!(
                    "{}={}",
                    variable.environment_name.0, variable.environment_value.0
                )),
                _ => None,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generated::starter::ComposedEffects;
    use crate::store::FlowStore;
    use crate::store::harness_features::ComposesEffects;
    use crate::store::harness_features::seeded::{CapsuleSeed, ReadsSeededHarnesses};
    use signal_flow::{LeaveOut, ToolSet};

    /// A start of a harness declared by the capsule seed, leaving out the
    /// features named, composed as a launch composes them.
    fn lean(harness: &str, harness_kind: HarnessKind, names: &[&str]) -> LeanStart {
        let leave_outs: Vec<LeaveOut> = names
            .iter()
            .map(|name| LeaveOut(flow_ethos::FeatureName((*name).to_string())))
            .collect();
        let declared = CapsuleSeed::seeded_harness(harness);
        LeanStart {
            harness_kind,
            composed_effects: <FlowStore as ComposesEffects>::composed_effects(
                &declared.feature_vector,
                &leave_outs,
            )
            .expect("the seed declares every name"),
            leave_outs: signal_flow::LeaveOuts(leave_outs),
            tool_set: ToolSet::Default,
        }
    }

    #[test]
    fn explicit_empty_claude_tool_set_is_passed_to_harness() {
        let launch = LeanStart {
            harness_kind: HarnessKind::Claude,
            leave_outs: signal_flow::LeaveOuts(Vec::new()),
            tool_set: ToolSet::Explicit(Vec::new()),
            composed_effects: ComposedEffects(Vec::new()),
        };
        assert!(
            launch
                .arguments()
                .windows(2)
                .any(|args| args == ["--tools", ""])
        );
        assert!(
            !launch
                .environment()
                .iter()
                .any(|variable| variable.starts_with("CLAUDE_CODE_ARTIFACT"))
        );
    }

    /// The tool set is configuration: a declared list is passed exactly as
    /// declared, and the default passes no tool flag at all; Flow adds
    /// nothing to either.
    #[test]
    fn a_declared_tool_set_is_passed_exactly_and_the_default_passes_none() {
        for (tool_set, expected) in [
            (ToolSet::Explicit(Vec::new()), Some("")),
            (
                ToolSet::Explicit(vec!["Bash".into(), "Read".into()]),
                Some("Bash,Read"),
            ),
            (
                ToolSet::Explicit(vec!["Artifact".into(), "Read".into()]),
                Some("Artifact,Read"),
            ),
            (ToolSet::Default, None),
        ] {
            let launch = LeanStart {
                harness_kind: HarnessKind::Claude,
                leave_outs: signal_flow::LeaveOuts(Vec::new()),
                tool_set: tool_set.clone(),
                composed_effects: ComposedEffects(Vec::new()),
            };
            let arguments = launch.arguments();
            let named = arguments
                .windows(2)
                .filter(|pair| pair[0] == "--tools")
                .map(|pair| pair[1].as_str())
                .collect::<Vec<_>>();
            assert_eq!(
                named,
                expected.into_iter().collect::<Vec<_>>(),
                "{tool_set:?}: {arguments:?}"
            );
            assert!(
                !arguments.contains(&"--disallowedTools".to_owned()),
                "{arguments:?}"
            );
            assert!(
                !arguments.contains(&"--strict-mcp-config".to_owned()),
                "{arguments:?}"
            );
            assert!(launch.environment().is_empty(), "{tool_set:?}");
        }
    }

    /// Leaving a tool out is the flag its declaration writes, whichever
    /// tool: Bash, ToolSearch and the Agent tool each remove their own.
    #[test]
    fn a_tool_a_declaration_names_is_removed_by_its_flag() {
        for (name, tool) in [
            ("BashTool", "Bash"),
            ("ToolSearch", "ToolSearch"),
            ("AgentTool", "Agent"),
        ] {
            assert!(
                lean("Claude", HarnessKind::Claude, &[name])
                    .removed_tools()
                    .contains(&tool.to_owned()),
                "{name}"
            );
        }
        assert!(
            lean("Claude", HarnessKind::Claude, &["UserSettings"])
                .arguments()
                .windows(2)
                .any(|pair| pair == ["--setting-sources", "project"])
        );
    }

    #[test]
    fn claude_leave_outs_become_its_flags_environment_and_settings() {
        let start = lean(
            "Claude",
            HarnessKind::Claude,
            &[
                "SkillTool",
                "WorkflowTool",
                "BundledSkills",
                "ClaudeAiConnectors",
                "GitInstructions",
                "WebTools",
                "DeferredTools",
                "AttributionReminder",
            ],
        );
        let arguments = start.arguments();
        assert!(arguments.contains(&"--disable-slash-commands".to_owned()));
        let tools = &arguments[arguments
            .iter()
            .position(|argument| argument == "--disallowedTools")
            .expect("disallowed tools")
            + 1];
        assert!(tools.starts_with("Skill,Workflow,WebFetch,WebSearch,CronCreate"));
        assert_eq!(tools.matches("WebFetch").count(), 1, "each tool once");
        assert_eq!(
            arguments
                .iter()
                .filter(|argument| *argument == "--disallowedTools")
                .count(),
            1,
            "one flag, its values merged"
        );
        assert_eq!(
            start.environment(),
            [
                "CLAUDE_CODE_DISABLE_WORKFLOWS=1",
                "CLAUDE_CODE_DISABLE_BUNDLED_SKILLS=1",
                "ENABLE_CLAUDEAI_MCP_SERVERS=false",
                "CLAUDE_CODE_DISABLE_GIT_INSTRUCTIONS=1"
            ]
        );
        assert_eq!(
            start.settings(),
            [(
                "attribution".to_owned(),
                r#"{"commit":"","pr":""}"#.to_owned()
            )]
        );
        assert!(start.skill_listing_off());
        assert!(
            !arguments
                .iter()
                .any(|argument| argument.contains("attribution")),
            "a Claude setting is the settings document's, not a word"
        );
        assert_eq!(
            lean("Claude", HarnessKind::Claude, &[]).arguments(),
            Vec::<String>::new(),
            "a seat configured Regular Default passes no tool flag"
        );
        assert!(
            lean("Claude", HarnessKind::Claude, &[])
                .environment()
                .is_empty()
        );
    }

    #[test]
    fn codex_leave_outs_become_its_config_overrides() {
        let start = lean("Codex", HarnessKind::Codex, &["SkillListing", "AgentsMd"]);
        assert_eq!(
            start.arguments(),
            [
                "-c",
                "skills.include_instructions=false",
                "-c",
                "project_doc_max_bytes=0"
            ]
        );
        assert!(start.environment().is_empty());
        let developer = lean("Codex", HarnessKind::Codex, &["DeveloperInstructions"]);
        assert_eq!(
            developer.arguments(),
            [
                "-c",
                "developer_instructions=\"\"",
                "-c",
                "features.multi_agent_v2.root_agent_usage_hint_text=\"\"",
                "-c",
                "features.multi_agent_v2.multi_agent_mode_hint_text=\"\""
            ]
        );
    }

    /// Each of the six Codex features settles what `-c` words the old
    /// closed variants gave, value for value.
    #[test]
    fn the_six_codex_features_are_the_old_config_words() {
        for (name, words) in [
            ("AgentsMd", vec!["project_doc_max_bytes=0"]),
            ("SkillListing", vec!["skills.include_instructions=false"]),
            (
                "CollaborationMode",
                vec!["include_collaboration_mode_instructions=false"],
            ),
            (
                "EnvironmentContext",
                vec!["include_environment_context=false"],
            ),
            (
                "Permissions",
                vec!["include_permissions_instructions=false"],
            ),
        ] {
            let arguments = lean("Codex", HarnessKind::Codex, &[name]).arguments();
            assert_eq!(
                arguments,
                words
                    .iter()
                    .flat_map(|word| ["-c", *word])
                    .collect::<Vec<_>>(),
                "{name}"
            );
        }
    }

    /// The seed declares Claude's twenty features and Codex's six, the Codex
    /// names without the prefix their old closed spellings carried.
    #[test]
    fn the_seed_declares_twenty_claude_features_and_six_codex_ones() {
        let names = |harness: &str| {
            CapsuleSeed::seeded_harness(harness)
                .feature_vector
                .into_iter()
                .map(|feature| feature.feature_name.0)
                .collect::<Vec<_>>()
        };
        assert_eq!(names("Claude").len(), 20);
        assert_eq!(
            names("Codex"),
            [
                "AgentsMd",
                "SkillListing",
                "CollaborationMode",
                "EnvironmentContext",
                "Permissions",
                "DeveloperInstructions"
            ]
        );
    }

    /// A name no declaration holds composes nothing and is named back.
    #[test]
    fn a_name_the_declaration_does_not_hold_is_refused_by_name() {
        let declared = CapsuleSeed::seeded_harness("Codex");
        let leave_outs = [LeaveOut(flow_ethos::FeatureName("GitInstructions".into()))];
        assert_eq!(
            <FlowStore as ComposesEffects>::composed_effects(&declared.feature_vector, &leave_outs),
            Err(flow_ethos::FeatureName("GitInstructions".into()))
        );
    }
}
