//! The arguments a harness is started with, from its declaration.

use std::path::Path;

use meta_signal_flow::{Argument, Effect, FlagName, Value};
use serde_json::{Map, from_str};
use shared_translator::encode;
use signal_flow::Effort;

use crate::Launch;

pub trait Worded {
    fn words(&self, system_prompt: &Path) -> Result<Vec<String>, serde_json::Error>;
}

impl Worded for Launch {
    fn words(&self, system_prompt: &Path) -> Result<Vec<String>, serde_json::Error> {
        let mut words = Vec::new();
        for word in &self.word_vector {
            let value = match (&word.value, &self.identity.effort) {
                (Value::Title, _) => encode(&self.identity.address),
                (Value::SystemPromptFile, _) => system_prompt.display().to_string(),
                (Value::Session, _) => self.session_id.0.clone(),
                (Value::ModelName, _) => self.identity.model_id.0.clone(),
                (Value::EffortLevel, Effort::Native(effort)) => effort.clone(),
                (Value::EffortLevel, Effort::Default) => continue,
                (Value::Properties, _) => self.properties()?,
            };
            words.push(word.flag_name.0.clone());
            words.push(format!("{}{value}", word.prefix.0));
        }
        for effect in &self.effect_vector {
            if let Effect::Arguments(arguments) = effect {
                words.extend(arguments.iter().map(|argument| argument.0.clone()));
            }
        }
        for (flag, values) in self.lists() {
            let values: Vec<&str> = values.iter().map(|value| &*value.0).collect();
            words.extend([flag.0.clone(), values.join(",")]);
        }
        Ok(words)
    }
}

/// What several effects of a launch make together.
trait Merging {
    /// The Properties, as one JSON object.
    fn properties(&self) -> Result<String, serde_json::Error>;

    /// Each list's flag once, with the values of all its lists.
    fn lists(&self) -> Vec<(&FlagName, Vec<&Argument>)>;
}

impl Merging for Launch {
    fn properties(&self) -> Result<String, serde_json::Error> {
        let mut properties = Map::new();
        for effect in &self.effect_vector {
            if let Effect::Property(property) = effect {
                let value = from_str(&property.json.0)?;
                properties.insert(property.property_name.0.clone(), value);
            }
        }
        Ok(serde_json::Value::Object(properties).to_string())
    }

    fn lists(&self) -> Vec<(&FlagName, Vec<&Argument>)> {
        let mut lists: Vec<(&FlagName, Vec<&Argument>)> = Vec::new();
        for effect in &self.effect_vector {
            if let Effect::List(list) = effect {
                match lists.iter_mut().find(|(flag, _)| **flag == list.flag_name) {
                    Some((_, values)) => values.extend(&list.argument_vector),
                    None => lists.push((&list.flag_name, list.argument_vector.iter().collect())),
                }
            }
        }
        lists
    }
}
