//! A flow's harness, opened: a permaflow's next flow, given its first prompt
//! and put in the running one's place.

use flow_emission::{Compose, Emission, Open, Outcome, Part};
use nexus::Unobserved;
use signal_flow::{
    Activity, Current, Effort, FlowId, HandoverState, Permaflow, PermaflowId, Refusal,
};

use crate::delivery::{Calling, Reaching};
use crate::index::{By, Chosen, Continuing, Flows, Indexing};
use crate::reopening::Attending;

pub trait Launching {
    /// Starts the flow that follows this one, or the first where none runs.
    /// The running flow is prompted as before until the next one is up. One
    /// that does not come up is closed, and the running one stays.
    fn launch(&self, id: &PermaflowId, after: Option<&FlowId>) -> Result<FlowId, Refusal>;

    /// Opens a harness in a pane of its own, for a new flow, or for this one
    /// on its conversation, and gives what a new flow is told of itself.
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
        let effort = match &row.configuration.effort {
            Effort::Default => &record.effort,
            effort => effort,
        };
        let composed = Emission::Compose(Compose {
            curriculum: settings.curriculum.clone(),
            address: address.clone(),
            target: record.target.clone(),
            system_kinds: settings.system_kinds.clone(),
            modules: row.configuration.modules.clone(),
        });
        let Outcome::Composing(composed) = self.emit(composed)? else {
            return Err(Refusal::Unobserved(Unobserved::Unanswered));
        };
        let texts = composed?;
        let root = row.configuration.root_option.as_ref();
        let opened = Emission::Open(Open {
            herdr: settings.herdr.clone(),
            directory: settings.directory.clone(),
            root: root.unwrap_or(&settings.root).clone(),
            address: address.clone(),
            current_option: again.cloned(),
            model_id: record.model_id.clone(),
            effort: effort.clone(),
            harness: harness.clone(),
            features: row.configuration.features.clone(),
            hook_program: settings.hook_program.clone(),
            tool: settings.tool.clone(),
            system_text: texts.system_text,
        });
        let Outcome::Opening(opened) = self.emit(opened)? else {
            return Err(Refusal::Unobserved(Unobserved::Unanswered));
        };
        let opened = opened?;
        let flow = Current {
            flow_id: opened.flow_id,
            session_id: opened.session_id,
            pane_id: opened.pane_id,
            handover_state: again
                .map_or(HandoverState::Unasked, |flow| flow.handover_state.clone()),
            activity: Activity::Resting,
        };
        let told = [
            Part::Address(address.clone()),
            Part::PermaflowId(row.permaflow_id.clone()),
            Part::FlowId(flow.flow_id.clone()),
            Part::ModelId(record.model_id.clone()),
            Part::Effort(effort.clone()),
        ];
        let modules = texts.user_text_option.map(Part::UserText);
        Ok((flow, modules.into_iter().chain(told).collect()))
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
        let purpose = before.configuration.purpose_option.clone();
        parts.extend(purpose.map(Part::Purpose));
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
            self.note(self.close(before));
        }
        Ok(())
    }
}
