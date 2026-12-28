//! What reaches a flow, and what its harness reports of it.

use flow_emission::{
    Close, Emission, Ending, Note, Outcome, Part, Prompt, Reaching, RefreshFailed, Undone,
};
use nexus::Unobserved;
use signal_flow::{
    Activity, Address, Current, Delivered, Event, FlowId, Message, Permaflow, PermaflowId,
    Refreshing, Refusal, Report_Data, RequestId, Tokens,
};

use translator_contract::{Dialing, TRANSLATOR};

use crate::index::{By, Chosen, Continuing, Flows, Indexing, Letter, Sent, Taken};
use crate::launch::Launching;
use crate::matrix::{Due, Remembering};
use crate::reminder::Reminding;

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

    /// A request this permaflow was asked is open no more: it is not given it
    /// again, and nobody is reminded of it.
    fn forget(&self, asked: &PermaflowId, request: &RequestId) -> Result<(), Refusal>;

    /// Puts what is delivered to the running flow, and in what is pending.
    fn deliver(&self, to: By<'_>, delivered: Vec<Delivered>, by: Reaching) -> Result<(), Refusal>;

    /// Does what follows from what the running flow's harness reports.
    fn report(&self, id: &PermaflowId, flow: &FlowId, report: Report_Data) -> Result<(), Refusal>;
}

/// The calls on a flow's pane.
pub trait Calling {
    fn emit(&self, emission: Emission) -> Result<Outcome, Refusal>;

    /// Writes in the journal what was not done, where nobody waits for it.
    fn note(&self, address: &Address, undone: Undone, done: Result<(), Refusal>);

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
            None => self.settings().outsider.0,
        };
        let mut sent = Vec::new();
        for message in messages {
            let id = RequestId(self.matrix().unused::<Due>()?);
            sent.push(message.delivered(&address, id));
        }
        let (ids, delivered): (Vec<_>, Vec<_>) = sent.into_iter().unzip();
        let recipient = self.row(to)?.permaflow_id;
        self.deliver(to, delivered.clone(), by)?;
        for delivered in delivered {
            match (delivered, &sender) {
                (Delivered::Task(task), Some(_)) => {
                    self.remind(task.request_id, address.clone(), &task.minutes, task.string)?
                }
                (Delivered::Result(said) | Delivered::Done(said), Some(sender)) => {
                    self.forget(&sender.permaflow_id, &said.request_id)?
                }
                (Delivered::Withdrawal(said), _) => self.forget(&recipient, &said.request_id)?,
                _ => {}
            }
        }
        Ok(ids)
    }

    fn forget(&self, asked: &PermaflowId, request: &RequestId) -> Result<(), Refusal> {
        if self.change(asked, |row| row.answer(request))? {
            self.matrix().take::<Due>(&request.0)?;
        }
        Ok(())
    }

    fn deliver(&self, to: By<'_>, delivered: Vec<Delivered>, by: Reaching) -> Result<(), Refusal> {
        let mut taken = self.taken(to)?;
        let current = taken.row.running()?;
        let turn = self.turn(&taken.row.permaflow_id);
        let launching = turn.launch.try_lock().is_err();
        let sending = matches!(by, Reaching::Sending);
        if matches!(to, By::Flow(_)) {
            // An exact flow does not enter a permaflow mailbox.
            if launching {
                return Err(Refusal::Starting(taken.row.address()?.clone()));
            }
            if sending && current.activity == Activity::Working {
                return Err(Refusal::Running(taken.row.address()?.clone()));
            }
            return self.submit(
                &mut taken,
                Letter {
                    delivered,
                    reaching: by,
                },
            );
        }
        let letter = Letter {
            delivered,
            reaching: by,
        };
        if launching || (sending && current.activity == Activity::Working) {
            taken.mail.waiting.push_back(letter);
            return Ok(());
        }
        if sending && !taken.mail.waiting.is_empty() {
            taken.mail.waiting.push_back(letter);
            self.flush(&mut taken);
            return Ok(());
        }
        self.submit(&mut taken, letter)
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
            if let Event::Prompted(typed) = &report.event {
                row.pending.0.extend(typed.clone().map(Delivered::Typed));
            }
            row.clone()
        })?;
        match report.event {
            Event::Prompted(_) => Ok(()),
            Event::Rested(tokens) => self.rested(taken, tokens),
        }
    }
}

pub(crate) trait Mailing {
    /// Gives waiting mail once, to the flow that owns the next turn.
    fn flush(&self, taken: &mut Taken);

    fn submit(&self, taken: &mut Taken, letter: Letter) -> Result<(), Refusal>;
}

impl Mailing for Flows {
    fn flush(&self, taken: &mut Taken) {
        let idle = taken
            .row
            .running()
            .is_ok_and(|flow| flow.activity == Activity::Resting);
        let turn = self.turn(&taken.row.permaflow_id);
        if !idle || turn.launch.try_lock().is_err() {
            return;
        }
        // A refusal is observed, not an invitation to retry possibly
        // accepted terminal input.
        while let Some(mut letter) = taken.mail.waiting.pop_front() {
            if matches!(letter.reaching, Reaching::Sending) {
                while taken
                    .mail
                    .waiting
                    .front()
                    .is_some_and(|next| matches!(next.reaching, Reaching::Sending))
                {
                    if let Some(next) = taken.mail.waiting.pop_front() {
                        letter.delivered.extend(next.delivered);
                    }
                }
            }
            let ids: Vec<_> = letter
                .delivered
                .iter()
                .filter_map(Identified::request)
                .cloned()
                .collect();
            let outcome = self.submit(taken, letter);
            if outcome.is_ok() {
                break;
            }
            if let Ok(address) = taken.row.address() {
                for id in ids {
                    self.note(address, Undone::Delivering(id), outcome.clone());
                }
            }
        }
    }

    fn submit(&self, taken: &mut Taken, letter: Letter) -> Result<(), Refusal> {
        let parts = letter
            .delivered
            .iter()
            .cloned()
            .map(Part::Delivered)
            .collect();
        self.reach(taken, parts, letter.reaching)?;
        taken.row = self.change(&taken.row.permaflow_id, |row| {
            row.pending.0.extend(letter.delivered);
            if let Some(current) = &mut row.current_option {
                current.activity = Activity::Working;
            }
            row.clone()
        })?;
        Ok(())
    }
}

trait Identified {
    fn request(&self) -> Option<&RequestId>;
}

impl Identified for Delivered {
    fn request(&self) -> Option<&RequestId> {
        match self {
            Self::Order(said)
            | Self::Question(said)
            | Self::Result(said)
            | Self::Notice(said)
            | Self::Done(said)
            | Self::Withdrawal(said) => Some(&said.request_id),
            Self::Task(task) => Some(&task.request_id),
            Self::Living(living) => Some(&living.request_id),
            Self::Reminder(reminder) => Some(&reminder.request_id),
            Self::Typed(_) => None,
        }
    }
}

/// The refresh a flow comes to by itself.
trait Refreshes {
    /// A turn is over: the refresh that is due is done, one asked for and not
    /// given is missed, and a flow at its size is asked for its handover. What
    /// has been read is settled as it is asked, or where nothing is kept.
    fn rested(&self, taken: Taken, tokens: Tokens) -> Result<(), Refusal>;

    /// The flow runs on, and the investigator is told, or the journal where
    /// there is none.
    fn missed(&self, row: &Permaflow, refusal: Refusal) -> Result<(), Refusal>;
}

impl Refreshes for Flows {
    fn rested(&self, mut taken: Taken, tokens: Tokens) -> Result<(), Refusal> {
        let (row, settings) = (taken.row.clone(), self.settings());
        let (id, current) = (&row.permaflow_id, row.running()?);
        if self.turn(id).launch.try_lock().is_err() {
            return Ok(());
        }
        match &current.refreshing {
            Refreshing::Due(using) => {
                return match self.launch(taken, Some(&current.flow_id), using) {
                    Ok(_) | Err(Refusal::Running(_) | Refusal::Starting(_)) => Ok(()),
                    Err(refusal) => self.missed(&row, refusal),
                };
            }
            Refreshing::Asked => {
                drop(taken);
                let missed = self.missed(&row, Refusal::NoHandover);
                let mut taken = self.taken(By::Permaflow(id))?;
                self.flush(&mut taken);
                return missed;
            }
            Refreshing::Unasked if tokens >= settings.chosen(&current.model)?.refresh_size.0 => {
                self.reach(&taken, vec![Part::HandoverRequest], Reaching::Sending)?;
                return self.change(id, |row| {
                    row.settle();
                    row.refreshing(Refreshing::Asked);
                    if let Some(flow) = &mut row.current_option {
                        flow.activity = Activity::Working;
                    }
                });
            }
            _ if row.handover_option.is_none() => self.change(id, Permaflow::settle)?,
            Refreshing::Unasked | Refreshing::Missed => (),
        }
        self.flush(&mut taken);
        Ok(())
    }

    fn missed(&self, row: &Permaflow, refusal: Refusal) -> Result<(), Refusal> {
        self.change(&row.permaflow_id, |row| row.refreshing(Refreshing::Missed))?;
        let Some(investigator) = self.settings().investigator_option else {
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
        TRANSLATOR
            .ask::<Result<Outcome, Unobserved>>(&emission)
            .flatten()
            .map_err(Refusal::Unobserved)
    }

    fn note(&self, address: &Address, undone: Undone, done: Result<(), Refusal>) {
        if let Err(refusal) = done {
            let _ = self.emit(Emission::Note(Note {
                address: address.clone(),
                undone,
                refusal,
            }));
        }
    }

    fn made(&self, emission: Emission) -> Result<bool, Refusal> {
        match self.emit(emission)? {
            Outcome::Prompting(ended) | Outcome::Closing(ended) => Ok(ended? == Ending::Made),
            _ => Err(Refusal::Unobserved(Unobserved::Unanswered)),
        }
    }

    fn close(&self, flow: &Current) -> Result<(), Refusal> {
        self.made(Emission::Close(Close {
            pane_id: flow.pane_id.clone(),
            flow_id: flow.flow_id.clone(),
        }))
        .map(drop)
    }

    fn prompt(&self, row: &Permaflow, parts: Vec<Part>, by: Reaching) -> Result<bool, Refusal> {
        let current = row.running()?;
        self.made(Emission::Prompt(Prompt {
            pane_id: current.pane_id.clone(),
            target: self.settings().chosen(&current.model)?.target.clone(),
            reaching: by,
            part_vector: parts,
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
        let (current, settings) = (of.row.running()?, self.settings());
        self.close(current)?;
        self.change(&of.row.permaflow_id, |row| {
            row.end(&settings.previous_flows_kept)
        })?;
        Ok(current.flow_id.clone())
    }
}
