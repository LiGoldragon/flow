//! What reaches a flow, and what its harness reports of it.

use flow_emission::{Close, Emission, Ending, Outcome, Part, Prompt, RefreshFailed};
use meta_signal_flow::{Before, Keys, Settings};
use nexus::Unobserved;
use nexus_serving::Emitting;
use signal_flow::{
    Activity, Current, Delivered, Event, FlowId, HandoverState, Investigation, Message, Permaflow,
    PermaflowId, Refusal, Report_Data, RequestId,
};

use crate::index::{By, Chosen, Continuing, Flows, Indexing, Sent, Taken};
use crate::launch::{Departure, Launching, Using};
use crate::matrix::{Due, Remembering};
use crate::reminder::Reminding;
use crate::reopening::Attending;

/// How a prompt reaches a flow: as if typed, or after Escape.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Reaching {
    Sending,
    Interrupting,
}

#[derive(PartialEq, Eq)]
pub enum Asking {
    Explicit,
    AtSize,
}

pub trait Delivering {
    /// Sends messages from one flow to one permaflow, as one prompt, and gives
    /// each its id.
    fn send(
        &self,
        sender: Option<&FlowId>,
        to: By<'_>,
        messages: &[&Message],
        by: Reaching,
    ) -> Result<Vec<RequestId>, Refusal>;

    /// A request is open no more: the permaflow asked is not given it again,
    /// and nobody is reminded of it.
    fn forget(&self, asked: &PermaflowId, request: &RequestId) -> Result<(), Refusal>;

    /// Puts what is delivered to the running flow, and in what is pending.
    fn deliver(&self, to: By<'_>, delivered: Vec<Delivered>, by: Reaching) -> Result<(), Refusal>;

    /// Asks the running flow for its handover. What reached it before is read
    /// by then, and what comes after is the next flow's.
    fn ask_handover(&self, to: By<'_>, asking: Asking) -> Result<FlowId, Refusal>;

    /// Does what follows from what a flow's harness reports. What the living
    /// says to a flow that is followed already is said to the running one. A
    /// harness that went on to another conversation, by /clear, may tell the
    /// end of the one before a minute later: it has not been left.
    fn report(&self, id: &PermaflowId, flow: &FlowId, report: Report_Data) -> Result<(), Refusal>;
}

/// The calls on a flow's pane.
pub trait Calling {
    fn emit(&self, emission: Emission) -> Result<Outcome, Refusal>;

    /// Writes a refusal in the journal, where nobody waits for it.
    fn note(&self, done: Result<(), Refusal>);

    /// Makes a call that only ends: false where the harness is there no more.
    fn made(&self, emission: Emission) -> Result<bool, Refusal>;

    fn close(&self, flow: &Current) -> Result<(), Refusal>;

    /// Prompts the running flow: false where it is there no more.
    fn prompt(&self, row: &Permaflow, parts: Vec<Part>, by: Reaching) -> Result<bool, Refusal>;

    /// Prompts the running flow, which is opened again where it is there no
    /// more.
    fn reach(&self, to: &Taken, parts: Vec<Part>, by: Reaching) -> Result<FlowId, Refusal>;

    /// Closes the running flow's pane, and records the flow as ended.
    fn end(&self, of: &Taken) -> Result<FlowId, Refusal>;

    /// Closes an old pane once its last turn is over.
    fn finish(&self, of: &Taken, old: &Current) -> Result<(), Refusal>;
}

impl Delivering for Flows {
    fn send(
        &self,
        sender: Option<&FlowId>,
        to: By<'_>,
        messages: &[&Message],
        by: Reaching,
    ) -> Result<Vec<RequestId>, Refusal> {
        let sender = sender.map(|flow| self.row(By::Flow(flow))).transpose()?;
        let address = match &sender {
            Some(sender) => sender.address()?.clone(),
            None => self.settings()?.outsider.0,
        };
        let (ids, delivered): (Vec<_>, Vec<_>) = messages
            .iter()
            .map(|message| message.delivered(&address))
            .unzip();
        let recipient = self.row(to)?.permaflow_id;
        for delivered in &delivered {
            if let Delivered::Withdrawal(said) = delivered {
                self.forget(&recipient, &said.request_id)?;
            }
        }
        self.deliver(to, delivered.clone(), by)?;
        for delivered in delivered {
            match (delivered, &sender) {
                (Delivered::Task(task), _) => {
                    self.remind(task.request_id, address.clone(), &task.minutes, task.string)?
                }
                (Delivered::Result(said) | Delivered::Done(said), Some(sender)) => {
                    self.forget(&sender.permaflow_id, &said.request_id)?
                }
                _ => {}
            }
        }
        Ok(ids)
    }

    fn forget(&self, asked: &PermaflowId, request: &RequestId) -> Result<(), Refusal> {
        self.change(asked, |row| row.answer(request))?;
        self.matrix().take::<Due>(&request.0).map(drop)
    }

    fn deliver(&self, to: By<'_>, delivered: Vec<Delivered>, by: Reaching) -> Result<(), Refusal> {
        let taken = self.taken(to)?;
        let parts = delivered.iter().cloned().map(Part::Delivered).collect();
        self.reach(&taken, parts, by)?;
        self.change(&taken.row.permaflow_id, |row| {
            row.pending.0.extend(delivered)
        })
    }

    fn ask_handover(&self, to: By<'_>, asking: Asking) -> Result<FlowId, Refusal> {
        let taken = self.taken(to)?;
        let current = taken.row.running()?;
        if let By::Flow(flow) = to
            && *flow != current.flow_id
        {
            return Err(Refusal::UnknownFlow(flow.clone()));
        }
        use HandoverState::{
            AskAgain, AskAgainAtSize, Asked, AskedAtSize, GivenAtSize, ReadyAtSize,
        };
        let state = &current.handover_state;
        if matches!(state, Asked | AskedAtSize)
            || (asking == Asking::AtSize
                && matches!(state, AskAgain | AskAgainAtSize | GivenAtSize))
        {
            return Ok(current.flow_id.clone());
        }
        let asked = if asking == Asking::AtSize
            || matches!(state, AskAgainAtSize | GivenAtSize | ReadyAtSize)
        {
            AskedAtSize
        } else {
            Asked
        };
        let request = self.settings()?.handover_request;
        let reached = self.reach(
            &taken,
            vec![Part::HandoverRequest(request)],
            Reaching::Sending,
        );
        if reached.is_ok() {
            self.change(&taken.row.permaflow_id, |row| {
                if row.handover_option.is_none() {
                    row.settle();
                }
                row.mark_ask(asked);
            })?;
        }
        reached
    }

    fn report(&self, id: &PermaflowId, flow: &FlowId, report: Report_Data) -> Result<(), Refusal> {
        let (to, settings) = (By::Permaflow(id), self.settings()?);
        let taken = self.taken(to)?;
        let typed = match &report.event {
            Event::Prompted(verbatim) => verbatim.clone().map(Delivered::Typed),
            _ => None,
        };
        if taken.row.flow() != Some(flow) {
            let draining = taken
                .row
                .draining
                .0
                .iter()
                .find(|old| old.flow_id == *flow && old.session_id == report.session_id);
            if let Some(old) = draining
                && matches!(
                    report.event,
                    Event::Rested(_) | Event::Waiting(_) | Event::Ended | Event::Left
                )
            {
                return self.finish(&taken, old);
            }
            drop(taken);
            return typed.map_or(Ok(()), |typed| {
                self.deliver(to, vec![typed], Reaching::Sending)
            });
        }
        if report.event == Event::Left && report.session_id != taken.row.running()?.session_id {
            return Ok(());
        }
        let at_size = match &report.event {
            Event::Rested(tokens) | Event::Waiting(tokens) => settings
                .chosen(&taken.row)
                .map(|(model, _)| tokens >= &model.refresh_size.0),
            _ => Ok(false),
        };
        let row = self.change(id, |row| {
            if let Some(current) = &mut row.current_option {
                current.session_id = report.session_id.clone();
                current.activity = match (&report.event, &current.activity) {
                    (Event::Prompted(_), Activity::Mended) => Activity::Mended,
                    (Event::Prompted(_), _) => Activity::Working,
                    (Event::Waiting(_), _) => Activity::Waiting,
                    (Event::Rested(_) | Event::Ended, _) => Activity::Resting,
                    (Event::Left, _) => Activity::Left,
                };
                current.handover_state = match report.event {
                    Event::Rested(_) | Event::Waiting(_) => {
                        current.handover_state.rest(matches!(at_size, Ok(true)))
                    }
                    Event::Left => current.handover_state.left(),
                    _ => current.handover_state.clone(),
                };
            }
            row.pending.0.extend(typed);
            row.clone()
        })?;
        match report.event {
            Event::Prompted(_) | Event::Left => {}
            Event::Ended => self.end(&taken).map(drop)?,
            Event::Rested(_) | Event::Waiting(_) => {
                if row.handover_option.is_none()
                    && row.running()?.handover_state != HandoverState::AskAgainAtSize
                {
                    self.change(id, Continuing::settle)?;
                }
                drop(taken);
                self.after_turn(&row, flow, &settings, at_size?)?;
            }
        }
        Ok(())
    }
}

trait HandoverTurn {
    fn rest(&self, at_size: bool) -> Self;
    fn left(&self) -> Self;
}

impl HandoverTurn for HandoverState {
    fn rest(&self, at_size: bool) -> Self {
        use HandoverState::*;
        match self {
            Asked | AskAgain if at_size => AskAgainAtSize,
            Asked => AskAgain,
            AskedAtSize => AskAgainAtSize,
            GivenAtSize => ReadyAtSize,
            state => state.clone(),
        }
    }

    fn left(&self) -> Self {
        use HandoverState::*;
        match self {
            Asked => AskAgain,
            AskedAtSize => AskAgainAtSize,
            GivenAtSize | ReadyAtSize => Given,
            state => state.clone(),
        }
    }
}

impl Calling for Flows {
    fn emit(&self, emission: Emission) -> Result<Outcome, Refusal> {
        self.0
            .translator
            .emit(
                &emission,
                self.0.admission.deadline,
                self.0.admission.frame_capacity,
            )
            .map_err(Refusal::Unobserved)
    }

    fn note(&self, done: Result<(), Refusal>) {
        if let Err(refusal) = done {
            let _ = self.emit(Emission::Note(refusal));
        }
    }

    fn made(&self, emission: Emission) -> Result<bool, Refusal> {
        match self.emit(emission)? {
            Outcome::Attending(ended) | Outcome::Prompting(ended) | Outcome::Closing(ended) => {
                Ok(ended? == Ending::Made)
            }
            _ => Err(Refusal::Unobserved(Unobserved::Unanswered)),
        }
    }

    fn close(&self, flow: &Current) -> Result<(), Refusal> {
        let settings = self.settings()?;
        self.made(Emission::Close(Close {
            herdr: settings.herdr,
            pane_id: flow.pane_id.clone(),
            directory: settings.directory,
            flow_id: flow.flow_id.clone(),
        }))
        .map(drop)
    }

    fn prompt(&self, row: &Permaflow, parts: Vec<Part>, by: Reaching) -> Result<bool, Refusal> {
        let settings = self.settings()?;
        let harness = settings.chosen(row)?.1;
        let mut keys = harness.before.0.0.clone();
        if by == Reaching::Interrupting {
            keys.splice(..0, harness.interrupting.0.0.clone());
        }
        self.made(Emission::Prompt(Prompt {
            herdr: settings.herdr.clone(),
            pane_id: row.running()?.pane_id.clone(),
            before: Before(Keys(keys)),
            part_vector: parts,
            after: harness.after.clone(),
        }))
    }

    fn reach(&self, to: &Taken, parts: Vec<Part>, by: Reaching) -> Result<FlowId, Refusal> {
        if self.prompt(&to.row, parts.clone(), by)? {
            return Ok(to.row.running()?.flow_id.clone());
        }
        self.reopen(to, parts)
    }

    fn end(&self, of: &Taken) -> Result<FlowId, Refusal> {
        let (current, settings) = (of.row.running()?, self.settings()?);
        self.close(current)?;
        self.change(&of.row.permaflow_id, |row| {
            row.end(&settings.previous_flows_kept)
        })?;
        Ok(current.flow_id.clone())
    }

    fn finish(&self, of: &Taken, old: &Current) -> Result<(), Refusal> {
        self.close(old)?;
        self.change(&of.row.permaflow_id, |row| {
            row.draining.0.retain(|flow| flow.flow_id != old.flow_id);
        })
    }
}

trait AtSize {
    fn after_turn(
        &self,
        row: &Permaflow,
        flow: &FlowId,
        settings: &Settings,
        at_size: bool,
    ) -> Result<(), Refusal>;

    fn tell_investigator(
        &self,
        row: &Permaflow,
        flow: &FlowId,
        settings: &Settings,
        failure: Refusal,
    ) -> Result<(), Refusal>;

    /// Claims the investigator's one report for this flow, not the ask.
    fn report_miss(&self, id: &PermaflowId, flow: &FlowId) -> Result<bool, Refusal>;
}

impl AtSize for Flows {
    fn after_turn(
        &self,
        row: &Permaflow,
        flow: &FlowId,
        settings: &Settings,
        at_size: bool,
    ) -> Result<(), Refusal> {
        match row.running()?.handover_state {
            HandoverState::ReadyAtSize => match self.launch(
                &row.permaflow_id,
                Some(flow),
                Using::AtSize,
                Departure::AfterTurn,
            ) {
                Ok(_) | Err(Refusal::Running(_) | Refusal::Starting(_)) => Ok(()),
                Err(failure @ (Refusal::NoHandover | Refusal::NoHandoverFile(_))) => {
                    self.tell_investigator(row, flow, settings, failure)?;
                    self.ask_handover(By::Flow(flow), Asking::AtSize).map(drop)
                }
                Err(refusal) => Err(refusal),
            },
            HandoverState::AskAgainAtSize => {
                self.tell_investigator(row, flow, settings, Refusal::NoHandover)
            }
            _ if at_size => self.ask_handover(By::Flow(flow), Asking::AtSize).map(drop),
            _ => Ok(()),
        }
    }

    fn tell_investigator(
        &self,
        row: &Permaflow,
        flow: &FlowId,
        settings: &Settings,
        failure: Refusal,
    ) -> Result<(), Refusal> {
        if self.report_miss(&row.permaflow_id, flow)? {
            let told = if let Some(investigator) = &settings.investigator_option {
                let notice = Part::RefreshFailed(RefreshFailed {
                    address: row.address()?.clone(),
                    refusal: failure.clone(),
                });
                self.taken(By::Address(&investigator.0))
                    .and_then(|to| self.reach(&to, vec![notice], Reaching::Sending))
                    .is_ok()
            } else {
                false
            };
            if !told {
                self.note(Err(failure));
            }
        }
        Ok(())
    }

    fn report_miss(&self, id: &PermaflowId, flow: &FlowId) -> Result<bool, Refusal> {
        let taken = self.taken(By::Permaflow(id))?;
        if !taken.row.current_option.as_ref().is_some_and(|current| {
            current.flow_id == *flow && current.investigation == Investigation::Untold
        }) {
            return Ok(false);
        }
        self.change(id, |row| {
            if let Some(current) = &mut row.current_option {
                current.investigation = Investigation::Told;
            }
        })?;
        Ok(true)
    }
}
