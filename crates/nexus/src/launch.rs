//! A flow's harness, opened: a permaflow's next flow, given its first prompt
//! and put in the running one's place.

use flow_emission::{Compose, Emission, Open, Outcome, Part, ReadHandover};
use nexus::Unobserved;
use signal_flow::{
    Activity, BeforeAsk, Current, Effort, FlowId, Handover, HandoverState, Investigation,
    Permaflow, PermaflowId, Refusal, Text,
};

use crate::delivery::{Calling, Reaching};
use crate::index::{By, Chosen, Continuing, Flows, Indexing};
use crate::reopening::Attending;

/// Which handover to give the successor, without changing what its predecessor kept.
#[derive(Clone, Copy)]
pub enum Using<'a> {
    Kept,
    AtSize,
    Once(Option<&'a Handover>),
}

/// When the old pane is closed, if it is still in a turn.
#[derive(PartialEq, Eq)]
pub enum Departure {
    AfterTurn,
    AtOnce,
}

pub trait Launching {
    /// Starts the flow that follows this one, or the first where none runs.
    /// The running flow is prompted as before until the next one is up. One
    /// that does not come up is closed, and the running one stays.
    fn launch(
        &self,
        id: &PermaflowId,
        after: Option<&FlowId>,
        using: Using<'_>,
        departure: Departure,
    ) -> Result<FlowId, Refusal>;

    /// Opens a harness in a pane of its own, for a new flow, or for this one
    /// on its conversation, and gives what a new flow is told of itself.
    fn open(
        &self,
        row: &Permaflow,
        again: Option<&Current>,
    ) -> Result<(Current, Vec<Part>), Refusal>;
}

impl Launching for Flows {
    fn launch(
        &self,
        id: &PermaflowId,
        after: Option<&FlowId>,
        using: Using<'_>,
        departure: Departure,
    ) -> Result<FlowId, Refusal> {
        let turn = self.turn(id);
        let launching = turn.launch.try_lock();
        let row = self.row(By::Permaflow(id))?;
        let address = row.address()?;
        if launching.is_err() {
            return Err(Refusal::Starting(address.clone()));
        }
        if row.flow() != after
            || (matches!(using, Using::AtSize)
                && row.running()?.handover_state != HandoverState::ReadyAtSize)
        {
            return Err(Refusal::Running(address.clone()));
        }
        let handover = self.handover(&row, using)?;
        let (next, mut told) = self.open(&row, None)?;
        if let Some(handover) = handover {
            told.insert(0, Part::Handover(handover));
        }
        let replaced = self.replace(id, after, &next, told, departure);
        if replaced.is_err() {
            self.note(self.close(&next));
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
            investigation: again.map_or(Investigation::Untold, |flow| flow.investigation.clone()),
            before_ask: again.map_or(BeforeAsk(0), |flow| flow.before_ask),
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

trait HandingOver {
    fn handover(&self, row: &Permaflow, using: Using<'_>) -> Result<Option<Text>, Refusal>;
}

impl HandingOver for Flows {
    fn handover(&self, row: &Permaflow, using: Using<'_>) -> Result<Option<Text>, Refusal> {
        let handover = match using {
            Using::Once(handover) => handover,
            Using::Kept | Using::AtSize => Some(
                if row.current_option.is_some() {
                    row.handover_option.as_ref()
                } else {
                    row.previous_flows
                        .0
                        .first()
                        .and_then(|previous| previous.handover_option.as_ref())
                }
                .ok_or(Refusal::NoHandover)?,
            ),
        };
        match handover {
            None => Ok(None),
            Some(Handover::Text(text)) => Ok(Some(text.clone())),
            Some(Handover::Path(path)) => {
                let read = Emission::ReadHandover(ReadHandover(path.clone()));
                match self.emit(read)? {
                    Outcome::Reading(read) => read.map(Some),
                    _ => Err(Refusal::Unobserved(Unobserved::Unanswered)),
                }
            }
        }
    }
}

/// The next flow, put in the running one's place.
trait Replacing {
    /// Gives the next flow its first prompt: the handover, what it is told of
    /// itself, its purpose and all that is pending. Only after this succeeds
    /// does the preceding flow depart.
    fn replace(
        &self,
        id: &PermaflowId,
        after: Option<&FlowId>,
        next: &Current,
        told: Vec<Part>,
        departure: Departure,
    ) -> Result<(), Refusal>;
}

impl Replacing for Flows {
    fn replace(
        &self,
        id: &PermaflowId,
        after: Option<&FlowId>,
        next: &Current,
        mut parts: Vec<Part>,
        departure: Departure,
    ) -> Result<(), Refusal> {
        let taken = self.taken(By::Permaflow(id))?;
        let before = &taken.row;
        let kept = self.settings()?.previous_flows_kept;
        let down = Err(Refusal::Down(before.address()?.clone()));
        if before.flow() != after {
            return down;
        }
        let purpose = before.configuration.purpose_option.clone();
        parts.extend(purpose.map(Part::Purpose));
        parts.extend(before.pending.0.iter().cloned().map(Part::Delivered));
        let draining = before.current_option.as_ref().filter(|flow| {
            departure == Departure::AfterTurn
                && matches!(flow.activity, Activity::Working | Activity::Mended)
        });
        let row = self.change(id, |row| {
            row.end(&kept);
            // Keep the old flow's binding until its successor's prompt has
            // succeeded, even when the history limit is zero.
            row.draining.0.extend(before.current_option.clone());
            row.current_option = Some(next.clone());
            row.clone()
        })?;
        let prompted = self.prompt(&row, parts, Reaching::Sending);
        if !matches!(prompted, Ok(true)) {
            self.change(id, |row| {
                row.current_option = before.current_option.clone();
                row.previous_flows = before.previous_flows.clone();
                row.handover_option = before.handover_option.clone();
                row.draining = before.draining.clone();
            })?;
            return prompted.and(down);
        }
        self.change(id, Continuing::settle)?;
        self.attend(&next.flow_id);
        if draining.is_none()
            && let Some(before) = &before.current_option
        {
            self.note(self.finish(&taken, before));
        }
        Ok(())
    }
}
