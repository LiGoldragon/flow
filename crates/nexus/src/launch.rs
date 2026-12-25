//! A permaflow's next flow: opened, launched, given its first prompt, and put
//! in the running one's place.

use flow_emission::{Emission, Launch, Open, Opening, Outcome, Part, Prompt};
use meta_signal_flow::{Effect, Harness, Settings};
use nexus::Unobserved;
use signal_curriculum_nexus::{
    CallerFaculty, FacultyDomain, FacultyRole, StartupComposition, StartupSelection, SystemModules,
    UserModules,
};
use signal_flow::{
    Current, Effort, Features, Flow, FlowId, HandoverState, Permaflow, PermaflowId, Refusal,
};

use crate::curriculum::Composing;
use crate::delivery::Calling;
use crate::index::{By, Chosen, Continuing, Flows, Indexing, Turn};

pub trait Launching {
    /// Starts the flow that follows this one, or the first where none runs.
    /// The running flow is prompted as before until the next one is up. One
    /// that does not come up is closed, and the running one stays.
    fn launch(&self, id: &PermaflowId, after: Option<&FlowId>) -> Result<FlowId, Refusal>;
}

impl Launching for Flows {
    fn launch(&self, id: &PermaflowId, after: Option<&FlowId>) -> Result<FlowId, Refusal> {
        let turn = self.turn(id);
        let launching = turn.launch.try_lock();
        let row = self.row(By::Permaflow(id))?;
        let address = row.address()?.clone();
        if launching.is_err() {
            return Err(Refusal::Starting(address));
        }
        if row
            .current_option
            .as_ref()
            .map(|current| &current.flow.flow_id)
            != after
        {
            return Err(Refusal::Running(address));
        }
        let settings = self.settings()?;
        let (record, harness) = settings.chosen(&row)?;
        let effects = harness.effects(&row.configuration.features)?;
        let texts = settings.composed(&row)?;
        let opened = match self.emit(Emission::Open(Open {
            herdr: settings.herdr.clone(),
            root: row
                .configuration
                .root_option
                .unwrap_or_else(|| settings.root.clone()),
            directory: settings.directory.clone(),
            socket_path: self.0.socket_path.clone(),
            address: address.clone(),
            effect_vector: effects.clone(),
        }))? {
            Outcome::Opening(Opening::Opened(opened)) => opened,
            Outcome::Opening(Opening::Refused(said)) => return Err(Refusal::Herdr(said)),
            _ => return Err(Refusal::Unobserved(Unobserved::Unanswered)),
        };
        let next = Current {
            flow: Flow {
                flow_id: opened.flow_id.clone(),
                handover_option: None,
            },
            pane_id: opened.pane_id,
            handover_state: HandoverState::Unasked,
        };
        let effort = match &row.configuration.effort {
            Effort::Default => record.effort.clone(),
            effort => effort.clone(),
        };
        let told = vec![
            Part::UserText(texts.user_text),
            Part::Address(address.clone()),
            Part::PermaflowId(id.clone()),
            Part::FlowId(opened.flow_id.clone()),
            Part::ModelId(record.model_id.clone()),
            Part::Effort(effort.clone()),
        ];
        let launch = Launch {
            herdr: settings.herdr.clone(),
            pane_id: next.pane_id.clone(),
            directory: settings.directory.clone(),
            address: address.clone(),
            flow_id: opened.flow_id.clone(),
            model_id: record.model_id.clone(),
            effort,
            session_id: opened.session_id,
            system_text: texts.system_text,
            harness_name: harness.harness_name.clone(),
            word_vector: harness.word_vector.clone(),
            effect_vector: effects,
        };
        let up = self.made(Emission::Launch(launch)).and_then(|launched| {
            if !launched {
                return Err(Refusal::Down(address));
            }
            self.replace(&turn, &settings, id, told, &next)
        });
        if up.is_err() {
            self.close(&settings, &next)?;
        }
        up.map(|()| opened.flow_id)
    }
}

/// The next flow, put in the running one's place.
trait Replacing {
    /// Gives the next flow its first prompt: what it is told of itself, its
    /// purpose, the last handover and all that is pending. From then on every
    /// message is the next flow's, and the one before is closed.
    fn replace(
        &self,
        turn: &Turn,
        settings: &Settings,
        id: &PermaflowId,
        told: Vec<Part>,
        next: &Current,
    ) -> Result<(), Refusal>;
}

impl Replacing for Flows {
    fn replace(
        &self,
        turn: &Turn,
        settings: &Settings,
        id: &PermaflowId,
        told: Vec<Part>,
        next: &Current,
    ) -> Result<(), Refusal> {
        let _held = turn.delivery.blocking_lock();
        let row = self.row(By::Permaflow(id))?;
        let mut parts = told;
        parts.push(Part::Purpose(row.configuration.purpose.clone()));
        parts.extend(row.handover().cloned().map(Part::Handover));
        parts.extend(row.pending.0.iter().cloned().map(Part::Delivered));
        if !self.made(Emission::Prompt(Prompt {
            herdr: settings.herdr.clone(),
            pane_id: next.pane_id.clone(),
            part_vector: parts,
        }))? {
            return Err(Refusal::Down(row.address()?.clone()));
        }
        self.change(id, |row| {
            row.succeed(next.clone(), &settings.previous_flows_kept);
        })?;
        match &row.current_option {
            Some(before) => self.close(settings, before),
            None => Ok(()),
        }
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
