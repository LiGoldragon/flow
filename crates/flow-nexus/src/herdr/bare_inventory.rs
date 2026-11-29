//! Strict wire evidence for the one Herdr snapshot that can prove a pane
//! Bare or absent. Ordinary snapshot consumers keep their usual decoding.

use serde_core::de::{DeserializeSeed, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Number, Value};

/// Unlike a plain Value decode, retain the fact that a member occurred
/// more than once. Reject ambiguity at any object in the response.
#[derive(Clone, Copy)]
struct UniqueJson;

impl<'de> DeserializeSeed<'de> for UniqueJson {
    type Value = Value;

    fn deserialize<D: serde_core::Deserializer<'de>>(self, wire: D) -> Result<Value, D::Error> {
        wire.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for UniqueJson {
    type Value = Value;

    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("JSON with unique object members")
    }

    fn visit_unit<E: serde_core::de::Error>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_bool<E: serde_core::de::Error>(self, value: bool) -> Result<Value, E> {
        Ok(Value::Bool(value))
    }

    fn visit_i64<E: serde_core::de::Error>(self, value: i64) -> Result<Value, E> {
        Ok(Value::Number(value.into()))
    }

    fn visit_u64<E: serde_core::de::Error>(self, value: u64) -> Result<Value, E> {
        Ok(Value::Number(value.into()))
    }

    fn visit_f64<E: serde_core::de::Error>(self, value: f64) -> Result<Value, E> {
        Number::from_f64(value)
            .map(Value::Number)
            .ok_or_else(|| E::custom("non-finite JSON number"))
    }

    fn visit_str<E: serde_core::de::Error>(self, value: &str) -> Result<Value, E> {
        Ok(Value::String(value.to_owned()))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut wire: A) -> Result<Value, A::Error> {
        let mut values = Vec::new();
        while let Some(value) = wire.next_element_seed(self)? {
            values.push(value);
        }
        Ok(Value::Array(values))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut wire: A) -> Result<Value, A::Error> {
        let mut fields = Map::new();
        while let Some(key) = wire.next_key::<String>()? {
            if fields.contains_key(&key) {
                return Err(serde_core::de::Error::custom("duplicate JSON member"));
            }
            fields.insert(key, wire.next_value_seed(self)?);
        }
        Ok(Value::Object(fields))
    }
}

pub(super) trait ParsesBareSnapshot: Sized {
    fn parse_bare_snapshot(stdout: &str) -> Option<Self>;
}

impl ParsesBareSnapshot for Value {
    fn parse_bare_snapshot(stdout: &str) -> Option<Self> {
        let mut json = serde_json::Deserializer::from_str(stdout);
        let Value::Object(mut envelope) = UniqueJson.deserialize(&mut json).ok()? else {
            return None;
        };
        json.end().ok()?;

        // The dedicated CLI invocation has no competing messages. A
        // result may omit the discriminator used by newer CLI replies,
        // but it cannot contradict it or carry error/request controls.
        if envelope
            .remove("id")
            .is_some_and(|id| id.as_str() != Some("cli:api:snapshot"))
            || envelope.len() != 1
        {
            return None;
        }
        let Value::Object(mut result) = envelope.remove("result")? else {
            return None;
        };
        if result
            .remove("type")
            .is_some_and(|kind| kind.as_str() != Some("session_snapshot"))
            || result.len() != 1
        {
            return None;
        }
        result.remove("snapshot")
    }
}
