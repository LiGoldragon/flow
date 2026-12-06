//! The canonical native title of a started Flow.
//!
//! A title is the Datom struct of the seat's Address and the Flow ID claimed
//! from its native session, `{ <Aspect> <Topic> <Model> <FlowId> }`, the topic
//! exactly as the metaflow's Address holds it and always shown:
//! `{ Field flow Haiku 2712d3 }`, `{ Field flowNexus Astra 2712d3 }`.
//! It is the seat's own datom, so the
//! native model a seat runs never enters it, and no native model identifier
//! can refuse it.

use flow_ethos::{Address, Aspect, FlowId, Model, Topic};
use signal_flow::LaunchProfile;
use thiserror::Error;

#[derive(Clone, Copy, Debug, Error, PartialEq, Eq)]
pub enum TitleRefused {
    #[error("a title requires the exact six-character Flow ID")]
    InvalidFlowId,
}

/// The claimed identity, in the order the Datom translator writes it.
#[derive(Clone, Debug, PartialEq, Eq, datom_codec::Datomizable)]
pub struct NativeTitle {
    aspect: Aspect,
    topic: Topic,
    model: Model,
    flow_id: FlowId,
}

/// The title a launch profile gives the Flow it starts.
pub trait TitlesFlow {
    fn native_title(&self, flow_id: FlowId) -> Result<NativeTitle, TitleRefused>;
}

impl TitlesFlow for LaunchProfile {
    fn native_title(&self, flow_id: FlowId) -> Result<NativeTitle, TitleRefused> {
        self.address.native_title(flow_id)
    }
}

impl TitlesFlow for Address {
    fn native_title(&self, flow_id: FlowId) -> Result<NativeTitle, TitleRefused> {
        if flow_id.0.len() < 6
            || !flow_id
                .0
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            return Err(TitleRefused::InvalidFlowId);
        }
        Ok(NativeTitle {
            aspect: self.aspect.clone(),
            topic: self.topic.clone(),
            model: self.model.clone(),
            flow_id,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{NativeTitle, TitleRefused, TitlesFlow};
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
        let title = launch.native_title(FlowId("2712d3".into())).unwrap();
        assert_eq!(
            title,
            NativeTitle {
                aspect: Aspect::Field,
                topic: flow_ethos::Topic("flow".into()),
                model: Model::Haiku,
                flow_id: FlowId("2712d3".into()),
            }
        );
        assert_eq!(translator::encode(&title), "{ Field flow Haiku 2712d3 }");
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
            let title = launch.native_title(FlowId(id.into())).unwrap();
            assert_eq!(translator::encode(&title), expected);
        }
    }

    #[test]
    fn malformed_flow_ids_are_refused() {
        for flow_id in ["38DE5B", "38de5", "38de5g", "38de5bg", ""] {
            assert_eq!(
                profile(Aspect::Psyche, Model::Fable, "haiku").native_title(FlowId(flow_id.into())),
                Err(TitleRefused::InvalidFlowId)
            );
        }
    }
}
