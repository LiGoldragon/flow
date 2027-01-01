//! What a harness is started with, from its declaration.

use std::collections::{BTreeMap, HashMap};

use serde_json::{Value, from_str, json};
use signal_flow::{Effort, FlowId, Refusal, SessionId};
use translator::Worded;

use crate::Open;
use crate::link::{FLOW_ID, FLOW_SOCKET, Linking};
use crate::tuned::Declared;
use crate::tuning::{
    Carrier, Effect, FlagName, Harness, Held, JsonText, Telling, Tuning, Value as Carried, Way,
};

/// The variables of a flow's pane, and the arguments of its harness; and the request
/// that opens its thread, where a server holds that.
pub struct Start {
    pub variables: Value,
    pub arguments: Vec<String>,
    pub request: Value,
}

pub trait Starting {
    /// What a flow's harness is started with.
    fn start(&self, tuning: &Tuning, flow: &FlowId, session: &SessionId) -> Result<Start, Refusal>;
}

impl Starting for Open {
    fn start(&self, tuning: &Tuning, flow: &FlowId, session: &SessionId) -> Result<Start, Refusal> {
        let harness = tuning.harness(&self.target)?;
        let link = tuning.directory.socket_link(flow);
        let prompt = tuning.directory.system_prompt(flow).display().to_string();
        let own = json!({ FLOW_ID: flow.0, FLOW_SOCKET: link });
        // What a server runs has its environment, and not that of a pane.
        let told = matches!(&harness.way, Way::Pane(pane) if pane.served_option.is_some());
        let told = told.then_some(&own);
        let mut start = Start {
            variables: own.clone(),
            arguments: Vec::new(),
            request: json!({}),
        };
        for (carrier, value) in self.words(harness, session, prompt, tuning.tool.word()) {
            start.carry(carrier, json!(value));
        }
        let mut lists = BTreeMap::<&FlagName, Vec<&str>>::new();
        let mut objects = HashMap::<&Carrier, BTreeMap<&str, Value>>::new();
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
                    let object = objects.entry(&property.carrier).or_default();
                    let held = object.entry(&property.property_name.0).or_default();
                    held.join(tuning.held(&property.held, told)?);
                }
                Effect::Parameters(text) => start.request.join(text.held()?),
                Effect::Toml(property) => {
                    let value = tuning.held(&property.held, told)?.toml();
                    let property_name = &property.property_name.0;
                    start.arguments.push(property.flag_name.0.clone());
                    start.arguments.push(format!("{property_name}={value}"));
                }
            }
        }
        for (flag, values) in lists {
            start.arguments.extend([flag.0.clone(), values.join(",")]);
        }
        for (carrier, object) in objects {
            start.carry(carrier, json!(object));
        }
        Ok(start)
    }
}

/// What is declared of one property, with what is declared of it further.
pub trait Joining {
    fn join(&mut self, further: Self);
}

impl Joining for Value {
    fn join(&mut self, further: Self) {
        match (self, further) {
            (Self::Object(held), Self::Object(further)) => {
                for (name, value) in further {
                    held.entry(name).or_insert_with(Self::default).join(value);
                }
            }
            (Self::Array(held), Self::Array(mut further)) => held.append(&mut further),
            (held, further) => *held = further,
        }
    }
}

trait Carrying {
    fn carry(&mut self, carrier: &Carrier, value: Value);
}

impl Carrying for Start {
    fn carry(&mut self, carrier: &Carrier, value: Value) {
        let text = |value: &Value| {
            value
                .as_str()
                .map_or_else(|| value.to_string(), str::to_owned)
        };
        match carrier {
            Carrier::Flag(flag) => self.arguments.extend([flag.0.clone(), text(&value)]),
            Carrier::Variable(variable) => self.variables[&variable.0] = json!(text(&value)),
            Carrier::Member(names) => {
                let names = names.0.iter().rev();
                let member = names.fold(value, |value, name| json!({ &name.0: value }));
                self.request.join(member);
            }
        }
    }
}

/// A harness's declaration, as one flow's launch has it.
pub trait Declaring {
    /// What every launch has, then what each feature named adds.
    fn effects<'tuned>(&self, harness: &'tuned Harness) -> Result<Vec<&'tuned Effect>, Refusal>;

    fn words<'tuned>(
        &self,
        harness: &'tuned Harness,
        session: &SessionId,
        prompt: String,
        tool: String,
    ) -> Vec<(&'tuned Carrier, String)>;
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

    fn words<'tuned>(
        &self,
        harness: &'tuned Harness,
        session: &SessionId,
        prompt: String,
        tool: String,
    ) -> Vec<(&'tuned Carrier, String)> {
        let opening = match self.current_option {
            Some(_) => &harness.again.0,
            None => &harness.new.0,
        };
        let mut words = Vec::new();
        for word in opening.iter().chain(&harness.word_vector) {
            let value = match (&word.value, &self.effort) {
                (Carried::Title, _) => self.address.word(),
                (Carried::SystemPromptFile, _) if self.system_text.0.is_empty() => continue,
                (Carried::SystemPromptFile, _) => prompt.clone(),
                (Carried::Session, _) => session.0.clone(),
                (Carried::ModelName, _) => self.model_id.0.clone(),
                (Carried::EffortLevel, Effort::Native(effort)) => effort.clone(),
                (Carried::EffortLevel, Effort::Default) => continue,
                (Carried::ToolText, _) => tool.clone(),
            };
            words.push((&word.carrier, format!("{}{value}", word.prefix.0)));
        }
        words
    }
}

pub trait Jsoned {
    /// The JSON that this is.
    fn held(&self) -> Result<Value, Refusal>;
}

impl Jsoned for JsonText {
    fn held(&self) -> Result<Value, Refusal> {
        from_str(&self.0).map_err(|error| Refusal::Unmade(error.to_string()))
    }
}

trait Holding {
    /// The value a property holds: with these variables told what is run by it, where
    /// it would not have them.
    fn held(&self, held: &Held, told: Option<&Value>) -> Result<Value, Refusal>;
}

impl Holding for Tuning {
    fn held(&self, held: &Held, told: Option<&Value>) -> Result<Value, Refusal> {
        Ok(match held {
            Held::JsonText(text) => text.held()?,
            Held::Hooks(hooks) => {
                let mut events = BTreeMap::<&str, Vec<Value>>::new();
                let told = told.and_then(Value::as_object).into_iter().flatten();
                let told =
                    told.filter_map(|(name, value)| Some(format!("{name}='{}' ", value.as_str()?)));
                let told: String = told.collect();
                for hook in hooks {
                    let hooking = &self.hooking;
                    let telling = Telling {
                        told: hook.told.clone(),
                        times: hooking.times,
                        pause: hooking.pause,
                    };
                    let telling = telling.word().replace('\'', r"'\''");
                    let command = format!("{told}{} '{telling}'", hooking.hook_program.0);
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
                let mut server = further.held()?;
                if let Some(told) = told {
                    server["env"] = told.clone();
                }
                server["command"] = json!(self.tool.tool_program.0);
                server["args"] = json!([self.tool.word()]);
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
