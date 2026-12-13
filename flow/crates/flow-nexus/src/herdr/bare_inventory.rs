//! Strict CLI output evidence for the Herdr snapshot that can prove a pane
//! bare, present, or absent. Ordinary snapshot consumers keep their usual decoding.

use super::RecordedLaunchPanePresence;
use std::collections::{HashMap, HashSet};

use serde_core::de::{DeserializeSeed, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Number, Value};

// The SessionSnapshot schema and producer at the pinned Herdr v0.9.5.
const HERDR_SNAPSHOT_PROTOCOL: u64 = 22;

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

/// The proof projection of Herdr v0.9.5 PaneInfo and AgentInfo. Both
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

struct SnapshotInventory<'a> {
    panes: HashMap<&'a str, RosterIdentity<'a>>,
    terminals: HashSet<&'a str>,
    agents: HashMap<&'a str, &'a Value>,
}

trait ReadsSnapshotInventory<'a>: Sized {
    fn read(snapshot: &'a Value) -> Option<Self>;

    fn exact_bare(&self, row: &RosterIdentity<'_>) -> bool;
}

impl<'a> ReadsSnapshotInventory<'a> for SnapshotInventory<'a> {
    fn read(snapshot: &'a Value) -> Option<Self> {
        let mut panes = HashMap::new();
        let mut terminals = HashSet::new();
        for entry in snapshot.get("panes")?.as_array()? {
            let row = entry.roster_identity()?;
            if !terminals.insert(row.terminal) || panes.insert(row.pane, row).is_some() {
                return None;
            }
        }
        snapshot.check_topology(&panes)?;
        let mut agents = HashMap::new();
        for entry in snapshot.get("agents")?.as_array()? {
            let row = entry.roster_identity()?;
            // Herdr derives the roster from the exact pane/terminal in the
            // same snapshot; a dangling or discordant row defeats absence.
            if agents.insert(row.pane, entry).is_some() || panes.get(row.pane) != Some(&row) {
                return None;
            }
        }

        // Herdr includes every effective native agent label in its agent
        // roster. A persisted session by itself need not have an agent row.
        if panes
            .values()
            .any(|row| row.agent.is_some() && !agents.contains_key(row.pane))
        {
            return None;
        }
        Some(Self {
            panes,
            terminals,
            agents,
        })
    }

    fn exact_bare(&self, row: &RosterIdentity<'_>) -> bool {
        !self.agents.contains_key(row.pane)
            && row.status == Attention::Unknown
            && row.agent.is_none()
            && row.session.is_none()
    }
}

pub(super) trait QualifiesBareSnapshot {
    /// Some(true) is the exact Bare route, Some(false) its certified
    /// absence; incomplete, occupied or contradictory evidence is None.
    fn bare_pane(&self, pane: &str, terminal: &str) -> Option<bool>;
}

impl QualifiesBareSnapshot for Value {
    fn bare_pane(&self, pane: &str, terminal: &str) -> Option<bool> {
        let inventory = SnapshotInventory::read(self)?;
        match inventory.panes.get(pane) {
            None if !inventory.terminals.contains(terminal) => Some(false),
            Some(row) if row.terminal == terminal && inventory.exact_bare(row) => Some(true),
            _ => None,
        }
    }
}

pub(super) trait QualifiesRecordedLaunchSnapshot {
    fn recorded_launch_pane(
        &self,
        binding: &signal_flow::HerdrPaneBinding,
        harness: &str,
    ) -> Option<RecordedLaunchPanePresence>;
}

impl QualifiesRecordedLaunchSnapshot for Value {
    fn recorded_launch_pane(
        &self,
        binding: &signal_flow::HerdrPaneBinding,
        harness: &str,
    ) -> Option<RecordedLaunchPanePresence> {
        use RecordedLaunchPanePresence::{Absent, Bare, Present};

        let inventory = SnapshotInventory::read(self)?;
        let pane = binding.herdr_pane_id.0.as_str();
        let terminal = binding.herdr_terminal_id.0.as_str();
        let workspace = binding.herdr_workspace_id.0.as_str();
        let name = binding.herdr_agent_name.0.as_str();

        // The recorded launch name found at another pane is contrary
        // evidence even when neither of the recorded physical IDs is seen.
        for (&id, agent) in &inventory.agents {
            if agent.optional_id("name")? == Some(name) && id != pane {
                return None;
            }
        }

        match inventory.panes.get(pane) {
            None if !inventory.terminals.contains(terminal) => Some(Absent),
            Some(row) if row.terminal == terminal && row.workspace == workspace => {
                if inventory.exact_bare(row) {
                    return Some(Bare);
                }
                let agent = inventory.agents.get(pane)?;
                (agent.optional_id("name")? == Some(name)
                    && row.agent == Some(harness)
                    && row
                        .session
                        .as_ref()
                        .is_none_or(|session| session.agent == harness))
                .then_some(Present)
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{QualifiesRecordedLaunchSnapshot, RecordedLaunchPanePresence};
    use serde_json::{Value, json};
    use signal_flow::{
        HerdrAgentName, HerdrPaneBinding, HerdrPaneId, HerdrSessionName, HerdrTerminalId,
        HerdrWorkspaceId, LaunchRequestId,
    };

    fn binding() -> HerdrPaneBinding {
        HerdrPaneBinding {
            launch_request_id: LaunchRequestId("request".into()),
            herdr_session_name: HerdrSessionName("recorded-session".into()),
            herdr_agent_name: HerdrAgentName("claude-recorded".into()),
            herdr_workspace_id: HerdrWorkspaceId("w1".into()),
            herdr_pane_id: HerdrPaneId("w1:p1".into()),
            herdr_terminal_id: HerdrTerminalId("recorded-terminal".into()),
        }
    }

    fn snapshot(harness: Option<&str>) -> Value {
        let status = if harness.is_some() { "idle" } else { "unknown" };
        let rect = json!({"x":0,"y":0,"width":80,"height":24});
        let mut pane = json!({
            "pane_id":"w1:p1","terminal_id":"recorded-terminal","workspace_id":"w1",
            "tab_id":"w1:t1","focused":true,"agent_status":status,"revision":1
        });
        let mut agents = Vec::new();
        if let Some(harness) = harness {
            pane["agent"] = json!(harness);
            let mut agent = pane.clone();
            agent["name"] = json!("claude-recorded");
            agents.push(agent);
        }
        json!({
            "version":"0.9.5","protocol":22,
            "focused_workspace_id":"w1","focused_tab_id":"w1:t1","focused_pane_id":"w1:p1",
            "workspaces":[{
                "workspace_id":"w1","number":1,"label":"fixture","focused":true,
                "pane_count":1,"tab_count":1,"active_tab_id":"w1:t1","agent_status":status
            }],
            "tabs":[{
                "tab_id":"w1:t1","workspace_id":"w1","number":1,"label":"fixture",
                "focused":true,"pane_count":1,"agent_status":status
            }],
            "layouts":[{
                "workspace_id":"w1","tab_id":"w1:t1","zoomed":false,"area":rect,
                "focused_pane_id":"w1:p1",
                "panes":[{"pane_id":"w1:p1","focused":true,"rect":rect}],"splits":[]
            }],
            "panes":[pane],"agents":agents
        })
    }

    #[test]
    fn launch_inventory_distinguishes_exact_present_bare_and_absent() {
        use RecordedLaunchPanePresence::{Absent, Bare, Present};
        let binding = binding();
        assert_eq!(
            snapshot(Some("claude")).recorded_launch_pane(&binding, "claude"),
            Some(Present)
        );
        assert_eq!(
            snapshot(None).recorded_launch_pane(&binding, "claude"),
            Some(Bare)
        );

        let mut unrelated = binding.clone();
        unrelated.herdr_pane_id = HerdrPaneId("w1:p2".into());
        unrelated.herdr_terminal_id = HerdrTerminalId("missing-terminal".into());
        assert_eq!(
            snapshot(None).recorded_launch_pane(&unrelated, "claude"),
            Some(Absent)
        );
        // The complete snapshot still contains the recorded launch's agent
        // name, contrary to physical absence of both requested IDs.
        assert_eq!(
            snapshot(Some("claude")).recorded_launch_pane(&unrelated, "claude"),
            None
        );
    }

    #[test]
    fn launch_inventory_reads_protocol_22() {
        use RecordedLaunchPanePresence::{Bare, Present};
        let binding = binding();
        // A 0.9.5 snapshot: protocol 22 and the optional fields it adds.
        let with_optional_fields = |harness: Option<&str>| {
            let mut snapshot = snapshot(harness);
            snapshot["panes"][0]["restore_error"] = json!("pane could not be restored");
            if harness.is_some() {
                snapshot["agents"][0]["restore_error"] = json!("pane could not be restored");
                snapshot["agents"][0]["completion_seq"] = json!(3);
            }
            snapshot
        };
        assert_eq!(snapshot(None)["protocol"], json!(22));
        assert_eq!(snapshot(None)["version"], json!("0.9.5"));
        assert_eq!(
            snapshot(None).recorded_launch_pane(&binding, "claude"),
            Some(Bare)
        );
        assert_eq!(
            with_optional_fields(None).recorded_launch_pane(&binding, "claude"),
            Some(Bare)
        );
        assert_eq!(
            with_optional_fields(Some("claude")).recorded_launch_pane(&binding, "claude"),
            Some(Present)
        );
        for other in [20, 21] {
            let mut snapshot = snapshot(None);
            snapshot["protocol"] = json!(other);
            assert_eq!(snapshot.recorded_launch_pane(&binding, "claude"), None);
        }
    }

    #[test]
    fn launch_inventory_refuses_foreign_or_incomplete_evidence() {
        let binding = binding();
        assert_eq!(
            snapshot(Some("codex")).recorded_launch_pane(&binding, "claude"),
            None
        );
        let mut reused = snapshot(None);
        reused["panes"][0]["terminal_id"] = json!("replacement-terminal");
        assert_eq!(reused.recorded_launch_pane(&binding, "claude"), None);

        let mut renamed = snapshot(Some("claude"));
        renamed["agents"][0]["name"] = json!("foreign-name");
        assert_eq!(renamed.recorded_launch_pane(&binding, "claude"), None);

        let mut incomplete = snapshot(None);
        incomplete["panes"] = json!([]);
        assert_eq!(incomplete.recorded_launch_pane(&binding, "claude"), None);
    }
}
