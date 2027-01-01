//! A flow's harness, opened: a permaflow's next flow, given its first prompt
//! and put in the running one's place, or the running one again. And closed.

use flow_emission::{
    AfterHandover, Beginning, Close, Drawing, Emission, Ending, Open, Opened, Outcome, Part, Put,
    Reaching, Undone,
};
use meta_signal_flow::ModelRecord;
use nexus::Unobserved;
use signal_flow::{
    Alone, Current, Effort, FlowId, Next, PaneId, Permaflow, Refreshing, Refusal, SessionId, Turn,
    Urgent, Using,
};

use crate::curriculum::Composing;
use crate::index::{Chosen, Flows, Indexing};
use crate::mail::Tending;
use crate::permaflow::Continuing;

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

    /// Closes a flow's harness.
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
        let flow = row.running()?;
        let (opened, _) = self.open(row, &self.record(flow)?, &flow.session_id, Some(flow))?;
        let flow = opened.flow_id.clone();
        self.anew(&row.permaflow_id, &flow, |row| row.again(opened))?;
        let mut heard = self.heard();
        let heard = heard.entry(flow.clone()).or_default();
        (heard.opened, heard.unopened) = (heard.opened + 1, false);
        Ok(flow)
    }

    fn end(&self, row: &Permaflow) -> Result<FlowId, Refusal> {
        let (flow, kept) = (row.running()?, self.settings().previous_flows_kept);
        self.shut(flow)?;
        self.pass(&row.permaflow_id, |row| row.end(kept))?;
        Ok(flow.flow_id.clone())
    }

    fn shut(&self, flow: &Current) -> Result<(), Refusal> {
        let holds =
            |other: &Current| other.flow_id != flow.flow_id && other.session_id == flow.session_id;
        let rows = self.rows();
        let mut others = rows
            .iter()
            .filter_map(|row| row.permaflow.current_option.as_ref());
        let ending = match others.any(holds) {
            true => Ending::Held,
            false => Ending::Over,
        };
        let seat = self.seat(flow)?;
        let closed = self.insist(&Emission::Close(Close { seat, ending }))?;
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

    /// Opens a harness in a pane of its own, for a new flow, or in the place
    /// of this one's, on its conversation, and gives what a new flow is told
    /// of itself. That this one's turn is cut is written once all is there that
    /// opens it, and before it opens: the Nexus may end in that.
    fn open(
        &self,
        row: &Permaflow,
        record: &ModelRecord,
        session: &SessionId,
        again: Option<&Current>,
    ) -> Result<(Opened, Vec<Part>), Refusal>;

    /// Has the translator open or close, and asks it again where it ended in it:
    /// done once more, either is as if done once.
    fn insist(&self, emission: &Emission) -> Result<Outcome, Refusal>;
}

impl Opening for Flows {
    fn follow(&self, row: &Permaflow, using: &Using) -> Result<FlowId, Refusal> {
        let id = &row.permaflow_id;
        let model = row.configuration.model_option.clone();
        let model = model.ok_or_else(|| Refusal::NoModel(id.clone()))?;
        let record = self.settings().chosen(&model)?.clone();
        let session = SessionId::drawn();
        let mut next = Current {
            flow_id: session.flow(),
            session_id: session.clone(),
            pane_id: PaneId(String::new()),
            model,
            refreshing: Refreshing::Unasked,
            turn: Turn(Vec::new()),
            urgent: Urgent(Vec::new()),
            alone: Alone(Vec::new()),
        };
        // Written before there is one: this Nexus may end while its harness opens,
        // and nobody else would know of it.
        self.alter(id, |row| row.next_option = Some(Next(next.clone())))?;
        let begun = self
            .open(row, &record, &session, None)
            .and_then(|(opened, told)| {
                next.flow_id = opened.flow_id;
                next.session_id = opened.session_id;
                next.pane_id = opened.pane_id;
                let (handover, pending) = self.alter(id, |row| {
                    row.next_option = Some(Next(next.clone()));
                    (row.handover(using), row.pending.0.clone())
                })?;
                self.begin(&next.flow_id, &record)?;
                let after = Some(pending.clone()).filter(|pending| !pending.is_empty());
                let before = handover?.map(Part::Handover).into_iter();
                let before = before.chain(after.map(AfterHandover).map(Part::AfterHandover));
                let parts = before.chain(told).collect();
                match self.give(&next, || Ok((parts, Reaching::Sending)))? {
                    Put::Submitted | Put::Received => Ok(pending),
                    Put::Blocked | Put::Gone => Err(Refusal::Unbegun),
                }
            });
        let kept = self.settings().previous_flows_kept;
        let before = match &begun {
            Ok(told) => {
                self.pass(id, |row| row.follow(told, kept))?;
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

    fn open(
        &self,
        row: &Permaflow,
        record: &ModelRecord,
        session: &SessionId,
        again: Option<&Current>,
    ) -> Result<(Opened, Vec<Part>), Refusal> {
        let address = row.address()?;
        let effort = match &row.configuration.effort {
            Effort::Default => &record.effort,
            effort => effort,
        };
        let texts = self.settings().compose(row, &record.target)?;
        if let Some(flow) = again {
            self.anew(&row.permaflow_id, &flow.flow_id, Permaflow::cut)?;
        }
        let opened = self.insist(&Emission::Open(Open {
            address: address.clone(),
            root_option: row.configuration.root_option.clone(),
            target: record.target.clone(),
            model_id: record.model_id.clone(),
            effort: effort.clone(),
            features: row.configuration.features.clone(),
            session_id: session.clone(),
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

    fn insist(&self, emission: &Emission) -> Result<Outcome, Refusal> {
        loop {
            match self.emit(emission.clone()) {
                Err(Refusal::Unobserved(Unobserved::Unanswered)) => self.pause(),
                outcome => return outcome,
            }
        }
    }
}
