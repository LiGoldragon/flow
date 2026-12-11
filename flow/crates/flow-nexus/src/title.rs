//! The canonical native title of a started Flow, which its chat and its
//! Herdr pane both show.
//!
//! A flow is titled by its faculty's name, printed by its own codec: its
//! Role and its Domain as two fields in braces, `{ Design NexusOne }`,
//! `{ Direction System }`, `{ Operation Gathering }`. The launch carries the
//! faculty, so a Rename shows at the faculty's next thread. The title holds
//! neither the model nor the Flow ID.

use flow_ethos::FlowId;
use signal_flow::LaunchProfile;
use thiserror::Error;

#[derive(Clone, Copy, Debug, Error, PartialEq, Eq)]
pub enum TitleRefused {
    #[error("a title requires the exact six-character Flow ID")]
    InvalidFlowId,
}

/// The title text a native session and its pane are given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeTitle(String);

impl NativeTitle {
    /// The title as the chat and the pane show it.
    pub fn text(&self) -> &str {
        &self.0
    }
}

/// The title a launch gives the Flow it starts: its faculty's name.
pub(crate) trait TitlesLaunch {
    fn launch_title(
        &self,
        profile: &LaunchProfile,
        flow_id: FlowId,
    ) -> Result<NativeTitle, TitleRefused>;
}

impl TitlesLaunch for crate::herdr::HerdrCli {
    fn launch_title(
        &self,
        profile: &LaunchProfile,
        flow_id: FlowId,
    ) -> Result<NativeTitle, TitleRefused> {
        profile.native_title(flow_id)
    }
}

/// The title a launch profile gives the Flow it starts.
pub trait TitlesFlow {
    /// The faculty's name, once the claimed Flow ID is the exact six-character
    /// form.
    fn native_title(&self, flow_id: FlowId) -> Result<NativeTitle, TitleRefused>;
}

impl TitlesFlow for LaunchProfile {
    fn native_title(&self, flow_id: FlowId) -> Result<NativeTitle, TitleRefused> {
        if flow_id.0.len() < 6
            || !flow_id
                .0
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            return Err(TitleRefused::InvalidFlowId);
        }
        Ok(NativeTitle(translator::encode(&self.faculty)))
    }
}

#[cfg(test)]
mod tests {
    use super::{TitleRefused, TitlesFlow};
    use datom_codec::OpenEnum;
    use flow_ethos::{Domain, Role};
    use signal_flow::{Faculty, FlowId, LaunchProfile};

    fn faculty(role: &str, domain: &str) -> Faculty {
        Faculty {
            role: Role::named(role, ()).unwrap(),
            domain: Domain::named(domain, ()).unwrap(),
        }
    }

    fn profile(faculty: Faculty, native: &str) -> LaunchProfile {
        LaunchProfile {
            launch_request_id: signal_flow::LaunchRequestId("launch-title".into()),
            system_modules: signal_flow::SystemModules(vec![
                signal_flow::ModuleIdentity("spirit:core:0".into()),
                signal_flow::ModuleIdentity("intent:flow:0".into()),
            ]),
            prompt_modules: signal_flow::PromptModules(vec![signal_flow::ModuleIdentity(
                "knowledge:main-flow:0".into(),
            )]),
            faculty,
            model_name: flow_ethos::ModelName(native.into()),
            effort: signal_flow::Effort("high".into()),
            flow_id_option: None,
            remembering: signal_flow::Remembering::Predecessors(signal_flow::RememberingDepth(0)),
            herdr_session_name: signal_flow::HerdrSessionName("session".into()),
            leave_outs_option: None,
            flow_kind: signal_flow::FlowKind::Regular,
            tool_set: signal_flow::ToolSet::Default,
            instruction_prompt: signal_flow::InstructionPrompt("work".into()),
        }
    }

    /// A flow is titled by its faculty's name alone, Role and Domain in
    /// braces, whatever its model and Flow ID.
    #[test]
    fn a_flow_is_titled_by_its_role_and_domain() {
        for (role, domain, expected) in [
            ("Design", "NexusOne", "{ Design NexusOne }"),
            ("Direction", "System", "{ Direction System }"),
            ("Operation", "Gathering", "{ Operation Gathering }"),
        ] {
            let title = profile(faculty(role, domain), "claude-fable-5-1")
                .native_title(FlowId("38de5b".into()))
                .unwrap();
            assert_eq!(title.text(), expected);
        }
    }

    #[test]
    fn malformed_flow_ids_are_refused() {
        for flow_id in ["38DE5B", "38de5", "38de5g", "38de5bg", ""] {
            assert_eq!(
                profile(faculty("Code", "System"), "haiku").native_title(FlowId(flow_id.into())),
                Err(TitleRefused::InvalidFlowId)
            );
        }
    }
}
