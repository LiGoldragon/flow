//! What a harness is started with, from its declaration.

use std::collections::BTreeMap;

use serde_json::{Value, from_str, json};
use signal_flow::{Effort, FlowId, Refusal, SessionId};

use crate::link::{FLOW_ID, FLOW_SOCKET, Linking};
use crate::tuned::Declared;
use crate::tuning::{Effect, FlagName, Harness, Held, JsonText, Tuning, Value as Carried};
use crate::{Open, Written};

/// The variables of a flow's pane, and the arguments of its harness.
pub struct Start {
    pub variables: Value,
    pub arguments: Vec<String>,
}

pub trait Starting {
    /// Makes what a flow's harness is started with, and puts the flow's own
    /// files where they are to be.
    fn start(&self, tuning: &Tuning, flow: &FlowId, session: &SessionId) -> Result<Start, Refusal>;
}

impl Starting for Open {
    fn start(&self, tuning: &Tuning, flow: &FlowId, session: &SessionId) -> Result<Start, Refusal> {
        let harness = tuning.harness(&self.target)?;
        let link = tuning.directory.socket_link(flow);
        let prompt = tuning.directory.system_prompt(flow).display().to_string();
        let mut start = Start {
            variables: json!({ FLOW_ID: flow.0, FLOW_SOCKET: link }),
            arguments: self.words(harness, session, prompt),
        };
        let mut lists = BTreeMap::<&FlagName, Vec<&str>>::new();
        let mut objects = BTreeMap::<&FlagName, BTreeMap<&str, Value>>::new();
        for effect in self.effects(harness)? {
            match effect {
                Effect::Arguments(arguments) => {
                    let arguments = arguments.iter().map(|argument| argument.0.clone());
                    start.arguments.extend(arguments);
                }
                Effect::List(list) => {
                    let values = list.argument_vector.iter().map(|value| &*value.0);
                    lists.entry(&list.flag_name).or_default().extend(values);
                }
                Effect::Environment(variable) => {
                    start.variables[&variable.variable_name.0] = json!(variable.variable_value.0);
                }
                Effect::Json(property) => {
                    let object = objects.entry(&property.flag_name).or_default();
                    object.insert(&property.property_name.0, tuning.held(&property.held)?);
                }
                Effect::Toml(property) => {
                    let value = tuning.held(&property.held)?.toml();
                    let property_name = &property.property_name.0;
                    start.arguments.push(property.flag_name.0.clone());
                    start.arguments.push(format!("{property_name}={value}"));
                }
            }
        }
        let lists = lists
            .into_iter()
            .map(|(flag, values)| (flag, values.join(",")));
        let objects = objects
            .into_iter()
            .map(|(flag, object)| (flag, json!(object).to_string()));
        for (flag, value) in lists.chain(objects) {
            start.arguments.extend([flag.0.clone(), value]);
        }
        tuning
            .directory
            .keep(flow, &self.system_text)
            .map_err(|error| Refusal::Herdr(error.to_string()))?;
        Ok(start)
    }
}

/// A harness's declaration, as one flow's launch has it.
trait Declaring {
    /// What every launch has, then what each feature named adds.
    fn effects<'tuned>(&self, harness: &'tuned Harness) -> Result<Vec<&'tuned Effect>, Refusal>;

    fn words(&self, harness: &Harness, session: &SessionId, prompt: String) -> Vec<String>;
}

impl Declaring for Open {
    fn effects<'tuned>(&self, harness: &'tuned Harness) -> Result<Vec<&'tuned Effect>, Refusal> {
        let mut effects: Vec<&Effect> = harness.effect_vector.iter().collect();
        for name in &self.features.0 {
            let mut features = harness.feature_vector.iter();
            let feature = features
                .find(|feature| feature.feature_name == *name)
                .ok_or_else(|| Refusal::UnknownFeature(name.clone()))?;
            effects.extend(&feature.effect_vector);
        }
        Ok(effects)
    }

    fn words(&self, harness: &Harness, session: &SessionId, prompt: String) -> Vec<String> {
        let opening = match self.current_option {
            Some(_) => &harness.again.0,
            None => &harness.new.0,
        };
        let mut words = Vec::new();
        for word in opening.iter().chain(&harness.word_vector) {
            let value = match (&word.value, &self.effort) {
                (Carried::Title, _) => self.address.written(),
                (Carried::SystemPromptFile, _) => prompt.clone(),
                (Carried::Session, _) => session.0.clone(),
                (Carried::ModelName, _) => self.model_id.0.clone(),
                (Carried::EffortLevel, Effort::Native(effort)) => effort.clone(),
                (Carried::EffortLevel, Effort::Default) => continue,
            };
            let value = format!("{}{value}", word.prefix.0);
            words.extend([word.flag_name.0.clone(), value]);
        }
        words
    }
}

trait Holding {
    /// The value a property holds.
    fn held(&self, held: &Held) -> Result<Value, Refusal>;
}

impl Holding for Tuning {
    fn held(&self, held: &Held) -> Result<Value, Refusal> {
        let read = |JsonText(text): &JsonText| -> Result<Value, Refusal> {
            from_str(text).map_err(|error| Refusal::Herdr(error.to_string()))
        };
        Ok(match held {
            Held::JsonText(text) => read(text)?,
            Held::Hooks(hooks) => {
                let mut events = BTreeMap::<&str, Vec<Value>>::new();
                for hook in hooks {
                    let told = hook.told.written().replace('\'', r"'\''");
                    let command = format!("{} '{told}'", self.hook_program.0);
                    let mut called =
                        json!({ "hooks": [{ "type": "command", "command": command }] });
                    if let Some(matcher) = &hook.matcher_option {
                        called["matcher"] = json!(matcher.0);
                    }
                    events.entry(&hook.event_name.0).or_default().push(called);
                }
                json!(events)
            }
            Held::Server(further) => {
                let mut server = read(further)?;
                server["command"] = json!(self.tool.tool_program.0);
                server["args"] = json!([self.tool.written()]);
                json!({ &self.tool.tool_name.0: server })
            }
        })
    }
}

/// A value in TOML, whose strings are written as JSON's are.
trait Tomled {
    fn toml(&self) -> String;
}

impl Tomled for Value {
    fn toml(&self) -> String {
        match self {
            Self::Object(members) => {
                let members: Vec<String> = members
                    .iter()
                    .map(|(name, value)| format!("{}={}", json!(name), value.toml()))
                    .collect();
                format!("{{{}}}", members.join(","))
            }
            Self::Array(values) => {
                let values: Vec<String> = values.iter().map(Tomled::toml).collect();
                format!("[{}]", values.join(","))
            }
            value => value.to_string(),
        }
    }
}
