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

/// The proof projection of Herdr v0.8.2 PaneInfo and AgentInfo. Both
/// carry these required fields; AgentInfo is built from the same PaneInfo.
/// Presentation-only optional fields are not evidence of a native agent.
#[derive(PartialEq, Eq)]
struct RosterIdentity<'a> {
    pane: &'a str,
    terminal: &'a str,
    workspace: &'a str,
    tab: &'a str,
    focused: bool,
    revision: u64,
    status: &'a str,
    agent: Option<&'a str>,
    session: Option<NativeSession<'a>>,
}

#[derive(PartialEq, Eq)]
struct NativeSession<'a> {
    source: &'a str,
    agent: &'a str,
    kind: &'a str,
    value: &'a str,
}

trait ReadsRosterIdentity {
    fn nonblank(&self) -> Option<&str>;
    fn roster_identity(&self) -> Option<RosterIdentity<'_>>;
    fn native_session(&self) -> Option<NativeSession<'_>>;
}

impl ReadsRosterIdentity for Value {
    fn nonblank(&self) -> Option<&str> {
        self.as_str().filter(|value| !value.trim().is_empty())
    }

    fn roster_identity(&self) -> Option<RosterIdentity<'_>> {
        let status = self.get("agent_status")?.as_str()?;
        if !matches!(status, "unknown" | "idle" | "done" | "working" | "blocked") {
            return None;
        }
        let agent = match self.get("agent") {
            None | Some(Value::Null) => None,
            Some(agent) => Some(agent.nonblank()?),
        };
        let session = match self.get("agent_session") {
            None | Some(Value::Null) => None,
            Some(session) => Some(session.native_session()?),
        };
        Some(RosterIdentity {
            pane: self.get("pane_id")?.nonblank()?,
            terminal: self.get("terminal_id")?.nonblank()?,
            workspace: self.get("workspace_id")?.nonblank()?,
            tab: self.get("tab_id")?.nonblank()?,
            focused: self.get("focused")?.as_bool()?,
            revision: self.get("revision")?.as_u64()?,
            status,
            agent,
            session,
        })
    }

    fn native_session(&self) -> Option<NativeSession<'_>> {
        let kind = self.get("kind")?.as_str()?;
        if !matches!(kind, "id" | "path") {
            return None;
        }
        Some(NativeSession {
            source: self.get("source")?.nonblank()?,
            agent: self.get("agent")?.nonblank()?,
            kind,
            value: self.get("value")?.nonblank()?,
        })
    }
}

pub(super) trait QualifiesBareSnapshot {
    /// Some(true) is the exact Bare route, Some(false) its certified
    /// absence; incomplete, occupied or contradictory evidence is None.
    fn bare_pane(&self, pane: &str, terminal: &str) -> Option<bool>;
}

impl QualifiesBareSnapshot for Value {
    fn bare_pane(&self, pane: &str, terminal: &str) -> Option<bool> {
        use std::collections::{HashMap, HashSet};

        let mut panes = HashMap::new();
        let mut terminals = HashSet::new();
        for entry in self.get("panes")?.as_array()? {
            let row = entry.roster_identity()?;
            if !terminals.insert(row.terminal) || panes.insert(row.pane, row).is_some() {
                return None;
            }
        }
        let mut agents = HashSet::new();
        for entry in self.get("agents")?.as_array()? {
            let row = entry.roster_identity()?;
            // Herdr derives the roster from the exact pane/terminal in the
            // same snapshot; a dangling or discordant row defeats absence.
            if !agents.insert(row.pane) || panes.get(row.pane) != Some(&row) {
                return None;
            }
        }

        // Herdr includes every effective native agent label in its agent
        // roster. A persisted session by itself need not have an agent row.
        if panes
            .values()
            .any(|row| row.agent.is_some() && !agents.contains(row.pane))
        {
            return None;
        }

        match panes.get(pane) {
            None if !terminals.contains(terminal) => Some(false),
            Some(row)
                if row.terminal == terminal
                    && !agents.contains(pane)
                    && row.status == "unknown"
                    && row.agent.is_none()
                    && row.session.is_none() =>
            {
                Some(true)
            }
            _ => None,
        }
    }
}
