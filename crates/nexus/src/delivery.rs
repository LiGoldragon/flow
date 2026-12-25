//! What reaches a flow, and what its harness reports of it.

use flow_emission::{Close, Emission, Ending, Outcome, Part, Prompt};
use meta_signal_flow::{Before, Keys};
use nexus::Unobserved;
use nexus_serving::Emitting;
use signal_flow::{
    Activity, Context, Current, Delivered, Event, FlowId, HandoverState, Message,
    Message_Living_Data, Permaflow, PermaflowId, Refusal, Report_Data, RequestId,
};

use crate::index::{By, Chosen, Continuing, Flows, Indexing, Sent, Taken};
use crate::launch::Launching;
use crate::matrix::{Due, Remembering};
use crate::reminder::Reminding;
use crate::reopening::Attending;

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

    /// Asks the running flow for its handover. What reached it before is read
    /// by then, and what comes after is the next flow's.
    fn ask_handover(&self, to: By<'_>) -> Result<FlowId, Refusal>;

    /// Does what follows from what a flow's harness reports. What the living
    /// says to a flow that is followed already is said to the running one. A
    /// harness that went on to another conversation, by /clear, may tell the
    /// end of the one before a minute later: it has not been left.
    fn report(&self, flow: &FlowId, report: Report_Data) -> Result<(), Refusal>;
}

/// The calls on a flow's pane.
pub trait Calling {
    fn emit(&self, emission: Emission) -> Result<Outcome, Refusal>;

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

    fn ask_handover(&self, to: By<'_>) -> Result<FlowId, Refusal> {
        let mut taken = self.taken(to)?;
        let request = self.settings()?.handover_request;
        taken.row = self.change(&taken.row.permaflow_id, |row| {
            row.settle();
            if let Some(current) = &mut row.current_option {
                current.handover_state = HandoverState::Asked;
            }
            row.clone()
        })?;
        let parts = vec![Part::HandoverRequest(request)];
        self.reach(&taken, parts, Reaching::Sending)
    }

    fn report(&self, flow: &FlowId, report: Report_Data) -> Result<(), Refusal> {
        let (to, settings) = (By::Flow(flow), self.settings()?);
        let taken = self.taken(to)?;
        let id = taken.row.permaflow_id.clone();
        let said = match &report.event {
            Event::Prompted(Some(verbatim)) => Some(Message::Living(Message_Living_Data {
                context: Context(String::new()),
                verbatim: verbatim.clone(),
            })),
            _ => None,
        };
        if taken.row.flow() != Some(flow) {
            drop(taken);
            if let Some(said) = said {
                self.send(None, to, &[&said], Reaching::Sending)?;
            }
            return Ok(());
        }
        if report.event == Event::Left && report.session_id != taken.row.running()?.session_id {
            return Ok(());
        }
        let row = self.change(&id, |row| {
            if let Some(current) = &mut row.current_option {
                current.session_id = report.session_id.clone();
                current.activity = match (&report.event, &current.activity) {
                    (Event::Prompted(_), Activity::Mended) => Activity::Mended,
                    (Event::Prompted(_) | Event::Waiting(_), _) => Activity::Working,
                    (Event::Rested(_) | Event::Ended, _) => Activity::Resting,
                    (Event::Left, _) => Activity::Left,
                };
            }
            let said = said.map(|said| said.delivered(&settings.outsider.0).1);
            row.pending.0.extend(said);
            row.clone()
        })?;
        match report.event {
            Event::Prompted(_) | Event::Left => {}
            Event::Ended => self.end(&taken).map(drop)?,
            Event::Rested(tokens) | Event::Waiting(tokens) => {
                drop(taken);
                if row.running()?.handover_state == HandoverState::Given {
                    return match self.launch(&id, Some(flow)) {
                        Err(Refusal::Starting(_)) => Ok(()),
                        launched => launched.map(drop),
                    };
                }
                self.change(&id, Continuing::settle)?;
                if tokens >= settings.chosen(&row)?.0.refresh_size.0 {
                    self.ask_handover(to)?;
                }
            }
        }
        Ok(())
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

    fn made(&self, emission: Emission) -> Result<bool, Refusal> {
        match self.emit(emission)? {
            Outcome::Launching(ending)
            | Outcome::Attending(ending)
            | Outcome::Prompting(ending)
            | Outcome::Closing(ending) => match ending {
                Ending::Made => Ok(true),
                Ending::Gone => Ok(false),
                Ending::Refused(said) => Err(Refusal::Herdr(said)),
            },
            Outcome::Opening(_) => Err(Refusal::Unobserved(Unobserved::Unanswered)),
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
}
