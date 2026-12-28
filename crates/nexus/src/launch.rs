//! A flow's harness, opened: a permaflow's next flow, given its first prompt
//! and put in the running one's place, or the running one again. And closed.

use flow_emission::{
    AfterHandover, Close, Emission, Open, Opened, Outcome, Part, Put, Reaching, Undone,
};
use nexus::Unobserved;
use signal_flow::{
    Address, Alone, Current, Delivered, Effort, FlowId, Next, Permaflow, Refreshing, Refusal, Turn,
    Urgent, Using,
};

use crate::curriculum::Composing;
use crate::index::{By, Chosen, Flows, Indexing, Tabling};
use crate::mail::Tending;
use crate::permaflow::{Continuing, Lettered};

/// Each is done by whoever has the permaflow in hand.
pub trait Launching {
    /// Starts the flow that follows. Once it has its first prompt it runs in
    /// the place of the running one, which is closed; where it does not come
    /// to that it is closed itself, and nothing has changed. Until then what
    /// is sent to the running one alone is refused.
    fn launch(&self, row: &Permaflow, using: &Using) -> Result<FlowId, Refusal>;

    /// Ends the running flow's harness and opens it again, on the same
    /// conversation.
    fn reopen(&self, row: &Permaflow) -> Result<FlowId, Refusal>;

    /// Closes the running flow, and records it as ended.
    fn end(&self, row: &Permaflow) -> Result<FlowId, Refusal>;

    /// Closes a flow's pane.
    fn shut(&self, flow: &Current) -> Result<(), Refusal>;
}

impl Launching for Flows {
    fn launch(&self, row: &Permaflow, using: &Using) -> Result<FlowId, Refusal> {
        row.handover(using)?;
        let replaced = |replaced| {
            if let Some(flow) = &row.current_option
                && let Some(heard) = self.heard().get_mut(&flow.flow_id)
            {
                heard.replaced = replaced;
            }
        };
        replaced(true);
        let launched = self.follow(row, using);
        replaced(false);
        launched
    }

    fn reopen(&self, row: &Permaflow) -> Result<FlowId, Refusal> {
        let (opened, _) = self.open(row, Some(row.running()?))?;
        let flow = opened.flow_id.clone();
        self.alter(&row.permaflow_id, |row| row.again(opened))?;
        Ok(flow)
    }

    fn end(&self, row: &Permaflow) -> Result<FlowId, Refusal> {
        let (flow, kept) = (row.running()?, self.settings().previous_flows_kept);
        self.shut(flow)?;
        self.pass(row, |row| row.end(kept))?;
        Ok(flow.flow_id.clone())
    }

    fn shut(&self, flow: &Current) -> Result<(), Refusal> {
        let closed = self.emit(Emission::Close(Close {
            pane_id: flow.pane_id.clone(),
            flow_id: flow.flow_id.clone(),
        }))?;
        self.heard().remove(&flow.flow_id);
        match closed {
            Outcome::Closing(closed) => closed.map(drop),
            _ => Err(Refusal::Unobserved(Unobserved::Unanswered)),
        }
    }
}

/// The parts of it.
trait Opening {
    /// Starts the flow that follows, and puts it in the running one's place.
    fn follow(&self, row: &Permaflow, using: &Using) -> Result<FlowId, Refusal>;

    /// Ends the running flow in its row, and tells whoever sent it what it was
    /// not given.
    fn pass(
        &self,
        row: &Permaflow,
        end: impl FnOnce(&mut Permaflow) -> Vec<(Address, Delivered)>,
    ) -> Result<(), Refusal>;

    /// Opens a harness in a pane of its own, for a new flow, or in the place
    /// of this one's, on its conversation, and gives what a new flow is told
    /// of itself.
    fn open(
        &self,
        row: &Permaflow,
        again: Option<&Current>,
    ) -> Result<(Opened, Vec<Part>), Refusal>;
}

impl Opening for Flows {
    fn follow(&self, row: &Permaflow, using: &Using) -> Result<FlowId, Refusal> {
        let id = &row.permaflow_id;
        let (opened, told) = self.open(row, None)?;
        let model = row.configuration.model_option.clone();
        let next = Current {
            flow_id: opened.flow_id,
            session_id: opened.session_id,
            pane_id: opened.pane_id,
            model: model.ok_or_else(|| Refusal::NoModel(id.clone()))?,
            refreshing: Refreshing::Unasked,
            turn: Turn(Vec::new()),
            urgent: Urgent(Vec::new()),
            alone: Alone(Vec::new()),
        };
        let begun = self
            .alter(id, |row| {
                row.next_option = Some(Next(next.clone()));
                (row.handover(using), row.pending.0.clone())
            })
            .and_then(|(handover, pending)| {
                let after = Some(pending.clone()).filter(|pending| !pending.is_empty());
                let before = handover?.map(Part::Handover).into_iter();
                let before = before.chain(after.map(AfterHandover).map(Part::AfterHandover));
                let parts = before.chain(told).collect();
                match self.give(&next, || Ok((parts, Reaching::Sending)))? {
                    Put::Submitted => Ok(pending),
                    Put::Blocked | Put::Gone => Err(Refusal::Unbegun),
                }
            });
        let kept = self.settings().previous_flows_kept;
        let before = match &begun {
            Ok(told) => {
                self.pass(row, |row| row.follow(told, kept))?;
                row.current_option.as_ref()
            }
            Err(_) => {
                self.alter(id, |row| row.next_option = None)?;
                Some(&next)
            }
        };
        if let Some(before) = before {
            let undone = Undone::Closing(before.pane_id.clone());
            self.note(row, undone, self.shut(before));
        }
        begun.map(|_| next.flow_id)
    }

    fn pass(
        &self,
        row: &Permaflow,
        end: impl FnOnce(&mut Permaflow) -> Vec<(Address, Delivered)>,
    ) -> Result<(), Refusal> {
        let told = self.change(|rows| {
            let place = rows.place(By::Permaflow(&row.permaflow_id))?;
            let refused = end(&mut rows[place].permaflow).into_iter();
            let told = refused.filter_map(|(sender, refused)| {
                for row in rows.iter_mut() {
                    row.due_vector.retain(|due| due.request_id != *refused.id());
                }
                let place = rows.place(By::Address(&sender)).ok()?;
                let sender = &mut rows[place].permaflow;
                sender.waiting.0.push(refused);
                Some(sender.permaflow_id.clone())
            });
            Ok(told.collect::<Vec<_>>())
        })?;
        for sender in told {
            self.tended(sender);
        }
        Ok(())
    }

    fn open(
        &self,
        row: &Permaflow,
        again: Option<&Current>,
    ) -> Result<(Opened, Vec<Part>), Refusal> {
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
        let opened = self.emit(Emission::Open(Open {
            address: address.clone(),
            root_option: row.configuration.root_option.clone(),
            target: record.target.clone(),
            model_id: record.model_id.clone(),
            effort: effort.clone(),
            features: row.configuration.features.clone(),
            current_option: again.cloned(),
            system_text: texts.system_text,
        }))?;
        let Outcome::Opening(opened) = opened else {
            return Err(Refusal::Unobserved(Unobserved::Unanswered));
        };
        let opened = opened?;
        let modules = Some(texts.user_text).filter(|text| !text.0.is_empty());
        let mut told: Vec<Part> = modules.map(Part::UserText).into_iter().collect();
        told.extend([
            Part::Address(address.clone()),
            Part::PermaflowId(row.permaflow_id.clone()),
            Part::FlowId(opened.flow_id.clone()),
            Part::ModelId(record.model_id.clone()),
            Part::Effort(effort.clone()),
        ]);
        told.extend(row.configuration.purpose_option.clone().map(Part::Purpose));
        Ok((opened, told))
    }
}
