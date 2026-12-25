//! A flow's harness, opened: a permaflow's next flow, given its first prompt
//! and put in the running one's place.

use flow_emission::{Emission, Launch, Open, Opening, Outcome, Part};
use meta_signal_flow::{Effect, Harness, Settings};
use nexus::Unobserved;
use signal_curriculum_nexus::{
    CallerFaculty, FacultyDomain, FacultyRole, StartupComposition, StartupSelection, SystemModules,
    UserModules,
};
use signal_flow::{
    Activity, Current, Effort, Features, FlowId, HandoverState, Permaflow, PermaflowId, Refusal,
};

use crate::curriculum::Composing;
use crate::delivery::{Calling, Reaching};
use crate::index::{By, Chosen, Continuing, Flows, Indexing};
use crate::reminder::Noted;
use crate::reopening::Attending;

pub trait Launching {
    /// Starts the flow that follows this one, or the first where none runs.
    /// The running flow is prompted as before until the next one is up. One
    /// that does not come up is closed, and the running one stays.
    fn launch(&self, id: &PermaflowId, after: Option<&FlowId>) -> Result<FlowId, Refusal>;

    /// Opens a harness in a pane of its own, for a new flow, or for this one
    /// on its conversation, and gives what a new flow is told of itself. One
    /// that does not come up is closed.
    fn open(
        &self,
        row: &Permaflow,
        again: Option<&Current>,
    ) -> Result<(Current, Vec<Part>), Refusal>;
}

impl Launching for Flows {
    fn launch(&self, id: &PermaflowId, after: Option<&FlowId>) -> Result<FlowId, Refusal> {
        let turn = self.turn(id);
        let launching = turn.launch.try_lock();
        let row = self.row(By::Permaflow(id))?;
        let address = row.address()?;
        if launching.is_err() {
            return Err(Refusal::Starting(address.clone()));
        }
        if row.flow() != after {
            return Err(Refusal::Running(address.clone()));
        }
        let (next, told) = self.open(&row, None)?;
        let replaced = self.replace(id, after, &next, told);
        if replaced.is_err() {
            self.close(&next)?;
        }
        replaced.map(|()| next.flow_id)
    }

    fn open(
        &self,
        row: &Permaflow,
        again: Option<&Current>,
    ) -> Result<(Current, Vec<Part>), Refusal> {
        let settings = self.settings()?;
        let address = row.address()?;
        let (record, harness) = settings.chosen(row)?;
        let effects = harness.effects(&row.configuration.features)?;
        let texts = settings.composed(row)?;
        let root = row.configuration.root_option.as_ref();
        let flow = match self.emit(Emission::Open(Open {
            herdr: settings.herdr.clone(),
            root: root.unwrap_or(&settings.root).clone(),
            directory: settings.directory.clone(),
            socket_path: self.0.socket_path.clone(),
            address: address.clone(),
            effect_vector: effects.clone(),
            current_option: again.cloned(),
        }))? {
            Outcome::Opening(Opening::Opened(opened)) => Current {
                flow_id: opened.flow_id,
                session_id: opened.session_id,
                pane_id: opened.pane_id,
                handover_state: again
                    .map_or(HandoverState::Unasked, |flow| flow.handover_state.clone()),
                activity: Activity::Resting,
            },
            Outcome::Opening(Opening::Refused(said)) => return Err(Refusal::Herdr(said)),
            _ => return Err(Refusal::Unobserved(Unobserved::Unanswered)),
        };
        let effort = match &row.configuration.effort {
            Effort::Default => &record.effort,
            effort => effort,
        };
        let words = again.map_or(&harness.new.0, |_| &harness.again.0);
        let launched = self.made(Emission::Launch(Launch {
            herdr: settings.herdr.clone(),
            pane_id: flow.pane_id.clone(),
            directory: settings.directory.clone(),
            address: address.clone(),
            flow_id: flow.flow_id.clone(),
            model_id: record.model_id.clone(),
            effort: effort.clone(),
            session_id: flow.session_id.clone(),
            system_text: texts.system_text,
            harness_name: harness.harness_name.clone(),
            word_vector: words.iter().chain(&harness.word_vector).cloned().collect(),
            effect_vector: effects,
        }));
        if !matches!(launched, Ok(true)) {
            self.close(&flow)?;
            launched?;
            return Err(Refusal::Down(address.clone()));
        }
        let told = vec![
            Part::UserText(texts.user_text),
            Part::Address(address.clone()),
            Part::PermaflowId(row.permaflow_id.clone()),
            Part::FlowId(flow.flow_id.clone()),
            Part::ModelId(record.model_id.clone()),
            Part::Effort(effort.clone()),
        ];
        Ok((flow, told))
    }
}

/// The next flow, put in the running one's place.
trait Replacing {
    /// Gives the next flow its first prompt: what it is told of itself, its
    /// purpose, the last handover and all that is pending. From then on every
    /// message is the next flow's, and the one before is closed.
    fn replace(
        &self,
        id: &PermaflowId,
        after: Option<&FlowId>,
        next: &Current,
        told: Vec<Part>,
    ) -> Result<(), Refusal>;
}

impl Replacing for Flows {
    fn replace(
        &self,
        id: &PermaflowId,
        after: Option<&FlowId>,
        next: &Current,
        mut parts: Vec<Part>,
    ) -> Result<(), Refusal> {
        let before = self.taken(By::Permaflow(id))?.row;
        let kept = self.settings()?.previous_flows_kept;
        let down = Err(Refusal::Down(before.address()?.clone()));
        if before.flow() != after {
            return down;
        }
        parts.push(Part::Purpose(before.configuration.purpose.clone()));
        parts.extend(before.handover_option.clone().map(Part::Handover));
        parts.extend(before.pending.0.iter().cloned().map(Part::Delivered));
        let row = self.change(id, |row| {
            row.end(&kept);
            row.current_option = Some(next.clone());
            row.clone()
        })?;
        let prompted = self.prompt(&row, parts, Reaching::Sending);
        if !matches!(prompted, Ok(true)) {
            self.change(id, |row| {
                row.current_option = before.current_option;
                row.previous_flows = before.previous_flows;
            })?;
            return prompted.and(down);
        }
        self.change(id, Continuing::settle)?;
        self.attend(&next.flow_id);
        if let Some(before) = &before.current_option {
            self.close(before).noted();
        }
        Ok(())
    }
}

/// What a harness does at a launch.
trait Affecting {
    /// What every launch has, then what each feature named adds.
    fn effects(&self, features: &Features) -> Result<Vec<Effect>, Refusal>;
}

impl Affecting for Harness {
    fn effects(&self, features: &Features) -> Result<Vec<Effect>, Refusal> {
        let mut effects = self.effect_vector.clone();
        for name in &features.0 {
            let feature = self
                .feature_vector
                .iter()
                .find(|feature| feature.feature_name == *name)
                .ok_or_else(|| Refusal::UnknownFeature(name.clone()))?;
            effects.extend(feature.effect_vector.iter().cloned());
        }
        Ok(effects)
    }
}

/// A permaflow's modules, composed as its two prompts.
trait Composed {
    fn composed(&self, row: &Permaflow) -> Result<StartupComposition, Refusal>;
}

impl Composed for Settings {
    fn composed(&self, row: &Permaflow) -> Result<StartupComposition, Refusal> {
        let address = row.address()?;
        let (system, user) = row
            .configuration
            .modules
            .0
            .iter()
            .cloned()
            .partition(|module| self.system_kinds.0.contains(&module.module_kind));
        self.curriculum.compose(StartupSelection {
            caller_faculty: CallerFaculty {
                faculty_role: FacultyRole(address.role.0.clone()),
                faculty_domain: FacultyDomain(address.domain.0.clone()),
            },
            target: self.chosen(row)?.1.target.clone(),
            system_modules: SystemModules(system),
            user_modules: UserModules(user),
            flow_id_vector: Vec::new(),
        })
    }
}
