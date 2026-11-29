//! Strict CLI output evidence for the Herdr snapshot that can prove a pane
//! Bare or absent. Ordinary snapshot consumers keep their usual decoding.

use std::collections::{HashMap, HashSet};

use serde_core::de::{DeserializeSeed, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Number, Value};

// The SessionSnapshot schema and producer at the pinned Herdr v0.8.2.
const HERDR_SNAPSHOT_PROTOCOL: u64 = 20;

/// Unlike a plain Value decode, retain the fact that a member occurred
/// more than once in stdout. The pinned Herdr CLI decodes and reserializes
/// the server response; this is not server-wire duplicate detection.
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
    status: Attention,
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
        let status = self.attention()?;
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

/// Both TabInfo and WorkspaceInfo report the most urgent pane status,
/// in this order, in the pinned producer.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Attention {
    Unknown,
    Idle,
    Working,
    Done,
    Blocked,
}

trait ReadsInventoryFields {
    fn optional_id(&self, key: &str) -> Option<Option<&str>>;
    fn attention(&self) -> Option<Attention>;
    fn rect(&self) -> Option<[u16; 4]>;
}

impl ReadsInventoryFields for Value {
    fn optional_id(&self, key: &str) -> Option<Option<&str>> {
        match self.get(key) {
            None | Some(Value::Null) => Some(None),
            Some(id) => Some(Some(id.nonblank()?)),
        }
    }

    fn attention(&self) -> Option<Attention> {
        Some(match self.get("agent_status")?.as_str()? {
            "unknown" => Attention::Unknown,
            "idle" => Attention::Idle,
            "working" => Attention::Working,
            "done" => Attention::Done,
            "blocked" => Attention::Blocked,
            _ => return None,
        })
    }

    fn rect(&self) -> Option<[u16; 4]> {
        let coord = |key: &str| u16::try_from(self.get(key)?.as_u64()?).ok();
        Some([coord("x")?, coord("y")?, coord("width")?, coord("height")?])
    }
}

struct GlobalFocus<'a> {
    workspace: &'a str,
    tab: &'a str,
    pane: &'a str,
}

trait ReadsGlobalFocus<'a>: Sized {
    fn read(row: &'a Value) -> Option<Option<Self>>;
}

impl<'a> ReadsGlobalFocus<'a> for GlobalFocus<'a> {
    fn read(row: &'a Value) -> Option<Option<Self>> {
        match (
            row.optional_id("focused_workspace_id")?,
            row.optional_id("focused_tab_id")?,
            row.optional_id("focused_pane_id")?,
        ) {
            (None, None, None) => Some(None),
            (Some(workspace), Some(tab), Some(pane)) => Some(Some(Self {
                workspace,
                tab,
                pane,
            })),
            _ => None,
        }
    }
}

struct WorkspaceEvidence<'a> {
    active_tab: &'a str,
    pane_count: u64,
    tab_count: u64,
    attention: Attention,
    seen_panes: u64,
    seen_tabs: u64,
    seen_attention: Attention,
}

trait ReadsWorkspaceEvidence<'a>: Sized {
    fn read_all(
        rows: &'a [Value],
        focus: Option<&GlobalFocus<'_>>,
    ) -> Option<HashMap<&'a str, Self>>;
    fn count(&mut self, tab: &TabEvidence<'_>) -> Option<()>;
    fn agrees(&self) -> bool;
}

impl<'a> ReadsWorkspaceEvidence<'a> for WorkspaceEvidence<'a> {
    fn read_all(
        rows: &'a [Value],
        focus: Option<&GlobalFocus<'_>>,
    ) -> Option<HashMap<&'a str, Self>> {
        let mut workspaces = HashMap::new();
        for (index, row) in rows.iter().enumerate() {
            let id = row.get("workspace_id")?.nonblank()?;
            let focused = focus.filter(|focus| focus.workspace == id);
            let active_tab = row.get("active_tab_id")?.nonblank()?;
            row.get("label")?.as_str()?;
            if row.get("number")?.as_u64()? != index as u64 + 1
                || row.get("focused")?.as_bool()? != focused.is_some()
                || focused.is_some_and(|focus| focus.tab != active_tab)
            {
                return None;
            }
            let evidence = Self {
                active_tab,
                pane_count: row.get("pane_count")?.as_u64()?,
                tab_count: row.get("tab_count")?.as_u64()?,
                attention: row.attention()?,
                seen_panes: 0,
                seen_tabs: 0,
                seen_attention: Attention::Unknown,
            };
            if workspaces.insert(id, evidence).is_some() {
                return None;
            }
        }
        Some(workspaces)
    }

    fn count(&mut self, tab: &TabEvidence<'_>) -> Option<()> {
        self.seen_tabs += 1;
        self.seen_panes = self.seen_panes.checked_add(tab.pane_count)?;
        self.seen_attention = self.seen_attention.max(tab.attention);
        Some(())
    }

    fn agrees(&self) -> bool {
        self.pane_count == self.seen_panes
            && self.tab_count == self.seen_tabs
            && self.attention == self.seen_attention
    }
}

struct TabEvidence<'a> {
    workspace: &'a str,
    pane_count: u64,
    attention: Attention,
}

trait ReadsTabEvidence<'a>: Sized {
    fn read_all(
        rows: &'a [Value],
        workspaces: &mut HashMap<&'a str, WorkspaceEvidence<'a>>,
        focus: Option<&GlobalFocus<'_>>,
    ) -> Option<HashMap<&'a str, Self>>;
    fn check_layout<'pane>(
        &self,
        id: &str,
        layout: &Value,
        panes: &HashMap<&str, RosterIdentity<'pane>>,
        laid_out: &mut HashSet<&'pane str>,
        focus: Option<&GlobalFocus<'_>>,
    ) -> Option<[u16; 4]>;
}

impl<'a> ReadsTabEvidence<'a> for TabEvidence<'a> {
    fn read_all(
        rows: &'a [Value],
        workspaces: &mut HashMap<&'a str, WorkspaceEvidence<'a>>,
        focus: Option<&GlobalFocus<'_>>,
    ) -> Option<HashMap<&'a str, Self>> {
        let mut tabs = HashMap::new();
        let mut numbers = HashSet::new();
        for row in rows {
            let id = row.get("tab_id")?.nonblank()?;
            let workspace = row.get("workspace_id")?.nonblank()?;
            let number = row.get("number")?.as_u64()?;
            row.get("label")?.as_str()?;
            if number == 0
                || !numbers.insert((workspace, number))
                || row.get("focused")?.as_bool()? != focus.is_some_and(|focus| focus.tab == id)
            {
                return None;
            }
            let tab = Self {
                workspace,
                pane_count: row.get("pane_count")?.as_u64()?,
                attention: row.attention()?,
            };
            workspaces.get_mut(workspace)?.count(&tab)?;
            if tabs.insert(id, tab).is_some() {
                return None;
            }
        }
        for (id, workspace) in workspaces {
            if !workspace.agrees() || tabs.get(workspace.active_tab)?.workspace != *id {
                return None;
            }
        }
        Some(tabs)
    }

    fn check_layout<'pane>(
        &self,
        id: &str,
        layout: &Value,
        panes: &HashMap<&str, RosterIdentity<'pane>>,
        laid_out: &mut HashSet<&'pane str>,
        focus: Option<&GlobalFocus<'_>>,
    ) -> Option<[u16; 4]> {
        let workspace = layout.get("workspace_id")?.nonblank()?;
        let local = layout.get("focused_pane_id")?.nonblank()?;
        layout.get("zoomed")?.as_bool()?;
        let area = layout.get("area")?.rect()?;
        let leaves = layout.get("panes")?.as_array()?;
        let splits = layout.get("splits")?.as_array()?;
        if workspace != self.workspace
            || leaves.len() as u64 != self.pane_count
            || leaves.len().checked_sub(1)? != splits.len()
            || focus.is_some_and(|focus| {
                focus.tab == id && (focus.workspace != workspace || focus.pane != local)
            })
        {
            return None;
        }
        let mut split_ids = HashSet::new();
        for split in splits {
            if !split_ids.insert(split.get("id")?.nonblank()?)
                || !matches!(split.get("direction")?.as_str()?, "right" | "down")
                || !(split.get("ratio")?.as_f64()? as f32).is_finite()
            {
                return None;
            }
            split.get("rect")?.rect()?;
        }
        let mut found_local = false;
        let mut attention = Attention::Unknown;
        for leaf in leaves {
            let pane = panes.get(leaf.get("pane_id")?.nonblank()?)?;
            leaf.get("rect")?.rect()?;
            let is_local = pane.pane == local;
            if pane.workspace != workspace
                || pane.tab != id
                || !laid_out.insert(pane.pane)
                || leaf.get("focused")?.as_bool()? != is_local
                || pane.focused != focus.is_some_and(|focus| focus.pane == pane.pane)
            {
                return None;
            }
            found_local |= is_local;
            attention = attention.max(pane.status);
        }
        (found_local && attention == self.attention).then_some(area)
    }
}

trait ChecksSnapshotTopology {
    fn check_topology(&self, panes: &HashMap<&str, RosterIdentity<'_>>) -> Option<()>;
}

impl ChecksSnapshotTopology for Value {
    fn check_topology(&self, panes: &HashMap<&str, RosterIdentity<'_>>) -> Option<()> {
        self.get("version")?.nonblank()?;
        if self.get("protocol")?.as_u64()? != HERDR_SNAPSHOT_PROTOCOL {
            return None;
        }
        let focus = GlobalFocus::read(self)?;
        let focus = focus.as_ref();
        let mut workspaces =
            WorkspaceEvidence::read_all(self.get("workspaces")?.as_array()?, focus)?;
        let mut tabs =
            TabEvidence::read_all(self.get("tabs")?.as_array()?, &mut workspaces, focus)?;
        if let Some(focus) = focus {
            workspaces.get(focus.workspace)?;
            tabs.get(focus.tab)?;
        }

        // Local layout focus exists for every tab, even with no global
        // focus. Every leaf must have an exact roster row and vice versa;
        // an independent target occurrence can never look like absence.
        let mut laid_out = HashSet::new();
        let mut common_area = None;
        for layout in self.get("layouts")?.as_array()? {
            let id = layout.get("tab_id")?.nonblank()?;
            let area = tabs
                .remove(id)?
                .check_layout(id, layout, panes, &mut laid_out, focus)?;
            if common_area.replace(area).is_some_and(|other| other != area) {
                return None;
            }
        }
        (tabs.is_empty() && laid_out.len() == panes.len()).then_some(())
    }
}

pub(super) trait QualifiesBareSnapshot {
    /// Some(true) is the exact Bare route, Some(false) its certified
    /// absence; incomplete, occupied or contradictory evidence is None.
    fn bare_pane(&self, pane: &str, terminal: &str) -> Option<bool>;
}

impl QualifiesBareSnapshot for Value {
    fn bare_pane(&self, pane: &str, terminal: &str) -> Option<bool> {
        let mut panes = HashMap::new();
        let mut terminals = HashSet::new();
        for entry in self.get("panes")?.as_array()? {
            let row = entry.roster_identity()?;
            if !terminals.insert(row.terminal) || panes.insert(row.pane, row).is_some() {
                return None;
            }
        }
        self.check_topology(&panes)?;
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
                    && row.status == Attention::Unknown
                    && row.agent.is_none()
                    && row.session.is_none() =>
            {
                Some(true)
            }
            _ => None,
        }
    }
}
