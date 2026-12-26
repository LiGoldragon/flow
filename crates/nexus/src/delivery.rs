//! What reaches a flow, and what its harness reports of it.

use flow_emission::{Close, Emission, Ending, Outcome, Part, Prompt, RefreshFailed};
use meta_signal_flow::{Before, Keys};
use nexus::Unobserved;
use nexus_serving::Emitting;
use signal_flow::{
    Activity, Current, Delivered, Event, FlowId, Message, Permaflow, PermaflowId, Refreshing,
    Refusal, Report_Data, RequestId, Tokens,
};

use crate::index::{By, Chosen, Continuing, Flows, Indexing, Sent, Taken};
use crate::launch::Launching;
use crate::matrix::{Due, Remembering};
use crate::reminder::Reminding;

/// How a prompt reaches a flow: as if typed, or after Escape.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Reaching {
    Sending,
    Interrupting,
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

    /// Does what follows from what the running flow's harness reports.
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

    /// Prompts the running flow, whose harness is opened again where it is
    /// there no more.
    fn reach(&self, to: &Taken, parts: Vec<Part>, by: Reaching) -> Result<(), Refusal>;

    /// Closes the running flow's pane, and records the flow as ended.
    fn end(&self, of: &Taken) -> Result<FlowId, Refusal>;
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

    fn report(&self, id: &PermaflowId, flow: &FlowId, report: Report_Data) -> Result<(), Refusal> {
        let mut taken = self.taken(By::Permaflow(id))?;
        if taken.row.flow() != Some(flow) {
            return Ok(());
        }
        taken.row = self.change(id, |row| {
            if let Some(current) = &mut row.current_option {
                current.session_id = report.session_id;
                current.activity = match report.event {
                    Event::Prompted(_) => Activity::Working,
                    Event::Rested(_) => Activity::Resting,
                };
            }
            match &report.event {
                Event::Prompted(typed) => row.pending.0.extend(typed.clone().map(Delivered::Typed)),
                Event::Rested(_) if row.handover_option.is_none() => row.settle(),
                Event::Rested(_) => {}
            }
            row.clone()
        })?;
        match report.event {
            Event::Prompted(_) => Ok(()),
            Event::Rested(tokens) => self.rested(taken, tokens),
        }
    }
}

/// The refresh a flow comes to by itself.
trait Refreshes {
    /// A turn is over: the refresh that is due is done, one asked for and not
    /// given is missed, and a flow at its size is asked for its handover.
    fn rested(&self, taken: Taken, tokens: Tokens) -> Result<(), Refusal>;

    /// The flow runs on, and the investigator is told, or the journal where
    /// there is none.
    fn missed(&self, row: &Permaflow, refusal: Refusal) -> Result<(), Refusal>;
}

impl Refreshes for Flows {
    fn rested(&self, taken: Taken, tokens: Tokens) -> Result<(), Refusal> {
        let (row, settings) = (taken.row.clone(), self.settings()?);
        let (id, current) = (&row.permaflow_id, row.running()?);
        match &current.refreshing {
            Refreshing::Due(using) => {
                drop(taken);
                match self.launch(id, Some(&current.flow_id), using) {
                    Ok(_) | Err(Refusal::Running(_) | Refusal::Starting(_)) => Ok(()),
                    Err(refusal) => self.missed(&row, refusal),
                }
            }
            Refreshing::Asked => {
                drop(taken);
                self.missed(&row, Refusal::NoHandover)
            }
            Refreshing::Unasked if tokens >= settings.chosen(&row)?.0.refresh_size.0 => {
                let request = Part::HandoverRequest(settings.handover_request);
                self.reach(&taken, vec![request], Reaching::Sending)?;
                self.change(id, |row| row.refreshing(Refreshing::Asked))
            }
            Refreshing::Unasked | Refreshing::Missed => Ok(()),
        }
    }

    fn missed(&self, row: &Permaflow, refusal: Refusal) -> Result<(), Refusal> {
        self.change(&row.permaflow_id, |row| row.refreshing(Refreshing::Missed))?;
        let Some(investigator) = self.settings()?.investigator_option else {
            return Err(refusal);
        };
        let failed = Part::RefreshFailed(RefreshFailed {
            address: row.address()?.clone(),
            refusal,
        });
        let taken = self.taken(By::Address(&investigator.0))?;
        self.reach(&taken, vec![failed], Reaching::Sending)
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
            Outcome::Prompting(ended) | Outcome::Closing(ended) => Ok(ended? == Ending::Made),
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

    fn reach(&self, to: &Taken, parts: Vec<Part>, by: Reaching) -> Result<(), Refusal> {
        if self.prompt(&to.row, parts.clone(), by)?
            || self.prompt(&self.reopen(to)?, parts, Reaching::Sending)?
        {
            return Ok(());
        }
        Err(Refusal::Down(to.row.address()?.clone()))
    }

    fn end(&self, of: &Taken) -> Result<FlowId, Refusal> {
        let (current, settings) = (of.row.running()?, self.settings()?);
        self.close(current)?;
        self.change(&of.row.permaflow_id, |row| {
            row.end(&settings.previous_flows_kept)
        })?;
        Ok(current.flow_id.clone())
    }
}
