//! A flow's harness, opened: a permaflow's next flow, given its first prompt
//! and put in the running one's place, or the running one again.

use flow_emission::{Emission, Open, Outcome, Part, Reaching, Undone};
use nexus::Unobserved;
use signal_flow::{
    Activity, Current, Delivered, Effort, FlowId, Permaflow, PermaflowId, Refreshing, Refusal,
    Using,
};

use crate::curriculum::Composing;
use crate::delivery::{Calling, Mailing};
use crate::index::{By, Chosen, Continuing, Flows, Indexing, Taken};
use crate::matrix::Letter;

pub trait Launching {
    /// Starts the flow that follows this one, or the first where none runs.
    /// New mail waits for the result of the first prompt. Only then can
    /// the successor or the surviving predecessor own it.
    fn launch(
        &self,
        taken: Taken,
        after: Option<&FlowId>,
        using: &Using,
    ) -> Result<FlowId, Refusal>;

    /// Ends the running flow's harness and opens it again, on the same
    /// conversation.
    fn reopen(&self, of: &Taken) -> Result<Permaflow, Refusal>;
}

impl Launching for Flows {
    fn launch(
        &self,
        taken: Taken,
        after: Option<&FlowId>,
        using: &Using,
    ) -> Result<FlowId, Refusal> {
        let row = &taken.row;
        let id = row.permaflow_id.clone();
        let turn = self.turn(&id);
        let address = row.address()?.clone();
        let launching = turn
            .launch
            .try_lock()
            .map_err(|_| Refusal::Starting(address.clone()))?;
        if row.flow() != after {
            return Err(Refusal::Running(address));
        }
        row.handover(using)?;
        let row = row.clone();
        drop(taken);

        let launched = self.open(&row, None).and_then(|(next, told)| {
            let replaced = self.replace(&id, after, using, &next, told);
            if replaced.is_err() {
                let undone = Undone::Closing(next.pane_id.clone());
                self.note(&address, undone, self.close(&next));
            }
            replaced.map(|()| next.flow_id)
        });

        let mut taken = self.taken(By::Permaflow(&id))?;
        drop(launching);
        self.flush(&mut taken);
        if self.waiting(&taken)? {
            self.watch(&mut taken);
        }
        launched
    }

    fn reopen(&self, of: &Taken) -> Result<Permaflow, Refusal> {
        let (again, _) = self.open(&of.row, Some(of.row.running()?))?;
        self.change(&of.row.permaflow_id, |row| {
            row.current_option = Some(again);
            row.clone()
        })
    }
}

trait Opening {
    /// Opens a harness in a pane of its own, for a new flow, or in the place
    /// of this one's, on its conversation, and gives what a new flow is told
    /// of itself.
    fn open(
        &self,
        row: &Permaflow,
        again: Option<&Current>,
    ) -> Result<(Current, Vec<Part>), Refusal>;

    /// Gives the next flow its first prompt, without a letter it does not own.
    fn replace(
        &self,
        id: &PermaflowId,
        after: Option<&FlowId>,
        using: &Using,
        next: &Current,
        told: Vec<Part>,
    ) -> Result<(), Refusal>;
}

impl Opening for Flows {
    fn open(
        &self,
        row: &Permaflow,
        again: Option<&Current>,
    ) -> Result<(Current, Vec<Part>), Refusal> {
        let settings = self.settings();
        let address = row.address()?;
        let model = again.map(|flow| &flow.model);
        let model = model.or(row.configuration.model_option.as_ref());
        let model = model.ok_or_else(|| Refusal::NoModel(row.permaflow_id.clone()))?;
        let record = settings.chosen(model)?;
        let effort = match &row.configuration.effort {
            Effort::Default => &record.effort,
            effort => effort,
        };
        let texts = settings.compose(row, &record.target)?;
        let opened = Emission::Open(Open {
            address: address.clone(),
            root_option: row.configuration.root_option.clone(),
            target: record.target.clone(),
            model_id: record.model_id.clone(),
            effort: effort.clone(),
            features: row.configuration.features.clone(),
            current_option: again.cloned(),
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
            model: model.clone(),
            activity: Activity::Resting,
            refreshing: again.map_or(Refreshing::Unasked, |flow| flow.refreshing.clone()),
        };
        let told = [
            Part::Address(address.clone()),
            Part::PermaflowId(row.permaflow_id.clone()),
            Part::FlowId(flow.flow_id.clone()),
            Part::ModelId(record.model_id.clone()),
            Part::Effort(effort.clone()),
        ];
        let modules = Some(texts.user_text).filter(|text| !text.0.is_empty());
        Ok((
            flow,
            modules
                .map(Part::UserText)
                .into_iter()
                .chain(told)
                .collect(),
        ))
    }

    fn replace(
        &self,
        id: &PermaflowId,
        after: Option<&FlowId>,
        using: &Using,
        next: &Current,
        told: Vec<Part>,
    ) -> Result<(), Refusal> {
        let taken = self.taken(By::Permaflow(id))?;
        let before = &taken.row;
        let kept = self.settings().previous_flows_kept;
        let down = Err(Refusal::Down(before.address()?.clone()));
        if before.flow() != after {
            return down;
        }
        let handover = before.handover(using)?.map(Part::Handover);
        let mut parts: Vec<Part> = handover.into_iter().chain(told).collect();
        let purpose = before.configuration.purpose_option.clone();
        parts.extend(purpose.map(Part::Purpose));
        // Open asks remain in Read, not as fresh work for a provisional
        // replacement. An explicit Start can recover a stopped flow's work.
        if after.is_none() {
            parts.extend(
                before
                    .pending
                    .0
                    .iter()
                    .filter(|value| !matches!(value, Delivered::Typed(_)))
                    .cloned()
                    .map(Part::Delivered),
            );
        }
        let (row, typed) = self.change(id, |row| {
            let typed: Vec<_> = row
                .pending
                .0
                .iter()
                .filter(|value| matches!(value, Delivered::Typed(_)))
                .cloned()
                .collect();
            row.end(&kept);
            let mut next = next.clone();
            next.activity = Activity::Working;
            row.current_option = Some(next);
            (row.clone(), typed)
        })?;
        let prompted = self.prompt(&row, parts, Reaching::Sending);
        if !matches!(prompted, Ok(true)) {
            self.change(id, |row| {
                row.current_option = before.current_option.clone();
                row.previous_flows = before.previous_flows.clone();
                row.handover_option = before.handover_option.clone();
            })?;
            return prompted.and(down);
        }
        self.change(id, Continuing::settle)?;
        if let Some(before) = &before.current_option {
            let undone = Undone::Closing(before.pane_id.clone());
            self.note(taken.row.address()?, undone, self.close(before));
        }
        if !typed.is_empty() {
            self.enqueue(
                &taken,
                Letter {
                    delivered_vector: typed,
                    reaching: Reaching::Sending,
                },
                true,
            )?;
        }
        Ok(())
    }
}
