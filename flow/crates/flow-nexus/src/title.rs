//! The canonical native title of a started Flow, which its chat and its
//! Herdr pane both show.
//!
//! A flow at a faculty's Address is titled by the faculty's name as the
//! directory holds it, its Role and its Domain as two fields in braces:
//! `{ Design NexusOne }`, `{ Direction System }`, `{ Operation Gathering }`.
//! The title is that data, so a Rename shows at the faculty's next thread.
//! A flow at an Address no faculty holds is titled by the Address and the
//! Flow ID claimed from its native session, `{ <Aspect> <Topic> <Model>
//! <FlowId> }`, the topic exactly as the Address holds it:
//! `{ Field flow Haiku 2712d3 }`. Neither form holds the native model.

use flow_ethos::{Address, Aspect, FlowId, Model, Role, Topic};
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

/// An Address and a claimed Flow ID, in the order the Datom translator
/// writes them.
#[derive(Clone, Debug, PartialEq, Eq, datom_codec::Datomizable)]
struct AddressTitle {
    aspect: Aspect,
    topic: Topic,
    model: Model,
    flow_id: FlowId,
}

/// A faculty's name as two words: its Role and its Domain.
#[derive(Clone, Debug, PartialEq, Eq, datom_codec::Datomizable)]
struct FacultyTitle {
    role: Topic,
    domain: Topic,
}

/// What names the faculty the directory holds at an Address: the Nexus's
/// store, or, before one is attached, nothing.
pub trait NamesFacultyAt: Send + Sync {
    fn faculty_at(&self, address: &Address) -> Option<Role>;
}

/// A reader that holds no faculty directory.
pub(crate) struct NoFaculties;

impl NamesFacultyAt for NoFaculties {
    fn faculty_at(&self, _: &Address) -> Option<Role> {
        None
    }
}

/// The title a launch gives the Flow it starts, its faculty's name read
/// from the directory as the launch titles it.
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
        let faculty = self.faculty_names.faculty_at(&profile.address);
        profile.native_title(faculty.as_ref(), flow_id)
    }
}

/// The title a launch profile gives the Flow it starts.
pub trait TitlesFlow {
    /// `faculty` is the name of the faculty the directory holds at the
    /// launch's Address, if one does.
    fn native_title(
        &self,
        faculty: Option<&Role>,
        flow_id: FlowId,
    ) -> Result<NativeTitle, TitleRefused>;
}

impl TitlesFlow for LaunchProfile {
    fn native_title(
        &self,
        faculty: Option<&Role>,
        flow_id: FlowId,
    ) -> Result<NativeTitle, TitleRefused> {
        self.address.native_title(faculty, flow_id)
    }
}

impl TitlesFlow for Address {
    fn native_title(
        &self,
        faculty: Option<&Role>,
        flow_id: FlowId,
    ) -> Result<NativeTitle, TitleRefused> {
        if flow_id.0.len() < 6
            || !flow_id
                .0
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            return Err(TitleRefused::InvalidFlowId);
        }
        match faculty {
            Some(role) => {
                use datom_codec::OpenEnum;
                Ok(NativeTitle(translator::encode(&FacultyTitle {
                    role: Topic(role.variant_name().to_owned()),
                    domain: Topic(role.carried().variant_name().to_owned()),
                })))
            }
            None => Ok(NativeTitle(translator::encode(&AddressTitle {
                aspect: self.aspect.clone(),
                topic: self.topic.clone(),
                model: self.model.clone(),
                flow_id,
            }))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{TitleRefused, TitlesFlow};
    use signal_flow::{Aspect, FlowId, LaunchProfile, Model};

    fn profile(aspect: Aspect, model: Model, native: &str) -> LaunchProfile {
        LaunchProfile {
            launch_request_id: signal_flow::LaunchRequestId("launch-title".into()),
            system_modules: signal_flow::SystemModules(vec![
                signal_flow::ModuleIdentity("spirit:core:0".into()),
                signal_flow::ModuleIdentity("intent:flow:0".into()),
            ]),
            prompt_modules: signal_flow::PromptModules(vec![signal_flow::ModuleIdentity(
                "knowledge:main-flow:0".into(),
            )]),
            address: signal_flow::Address {
                aspect,
                topic: flow_ethos::Topic("flow".into()),
                model,
            },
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

    #[test]
    fn title_is_typed_identity_not_the_native_model() {
        let launch = profile(Aspect::Field, Model::Haiku, "haiku");
        let title = launch.native_title(None, FlowId("2712d3".into())).unwrap();
        assert_eq!(title.text(), "{ Field flow Haiku 2712d3 }");
    }

    /// A faculty's flow is titled by its name alone, Role and Domain in
    /// braces, whatever its Address and Flow ID.
    #[test]
    fn a_faculty_flow_is_titled_by_its_role_and_domain() {
        use datom_codec::OpenEnum;
        use flow_ethos::{Domain, Role};
        let launch = profile(Aspect::Psyche, Model::Fable, "claude-fable-5-1");
        let role = |role: &str, domain: &str| {
            Role::named(role, Domain::named(domain, ()).unwrap()).unwrap()
        };
        for (role, expected) in [
            (role("Design", "NexusOne"), "{ Design NexusOne }"),
            (role("Direction", "System"), "{ Direction System }"),
            (role("Operation", "Gathering"), "{ Operation Gathering }"),
        ] {
            let title = launch
                .native_title(Some(&role), FlowId("38de5b".into()))
                .unwrap();
            assert_eq!(title.text(), expected);
        }
    }

    #[test]
    fn title_bytes_preserve_mixed_case_quoting_and_claimed_id() {
        let mut launch = profile(Aspect::Psyche, Model::Fable, "claude-fable-5-1");
        for (topic, id, expected) in [
            ("flowNexus", "38de5bb", "{ Psyche flowNexus Fable 38de5bb }"),
            (
                "PrimaryCommitting",
                "00f95a",
                "{ Psyche PrimaryCommitting Fable 00f95a }",
            ),
            ("Flow", "001234", "{ Psyche Flow Fable 001234 }"),
            (
                "a «named» topic",
                "2712d3",
                "{ Psyche «a «named» topic» Fable 2712d3 }",
            ),
        ] {
            launch.address.topic = flow_ethos::Topic(topic.into());
            let title = launch.native_title(None, FlowId(id.into())).unwrap();
            assert_eq!(title.text(), expected);
        }
    }

    #[test]
    fn malformed_flow_ids_are_refused() {
        for flow_id in ["38DE5B", "38de5", "38de5g", "38de5bg", ""] {
            assert_eq!(
                profile(Aspect::Psyche, Model::Fable, "haiku")
                    .native_title(None, FlowId(flow_id.into())),
                Err(TitleRefused::InvalidFlowId)
            );
        }
    }
}
