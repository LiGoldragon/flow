//! What reaches a flow, and what its harness reports of it.

use std::time::Duration;

use flow_emission::{
    Close, Emission, Ending, Listen, Note, Outcome, Part, Presence, Prompt, Reaching,
    RefreshFailed, Undone,
};
use nexus::Unobserved;
use signal_flow::{
    Activity, Address, Current, Delivered, Event, FlowId, Message, Permaflow, PermaflowId,
    Refreshing, Refusal, Report_Data, RequestId, Tokens, Using, Verbatim,
};

use translator_contract::{Dialing, TRANSLATOR};

use crate::index::{By, Chosen, Continuing, Flows, Indexing, Sent, Taken};
use crate::launch::Launching;
use crate::matrix::{Due, Letter, Mailbox, Offered, Remembering, Row};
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

    fn presence(&self, flow: &Current) -> Result<Presence, Refusal>;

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
        let _taken = self.taken(By::Permaflow(asked))?;
        let withdrew = self.matrix().mail(asked, |mail| {
            let mut withdrew = false;
            for letter in &mut mail.letter_vector {
                let count = letter.delivered_vector.len();
                letter.delivered_vector.retain(|value| {
                    !matches!(value, Delivered::Task(_) | Delivered::Question(_))
                        || value.request() != Some(request)
                });
                withdrew |= letter.delivered_vector.len() != count;
            }
            mail.letter_vector
                .retain(|letter| !letter.delivered_vector.is_empty());
            withdrew
        })?;
        if self.change(asked, |row| row.answer(request))? || withdrew {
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
        let ready = !launching && (!sending || self.ready(current));
        if matches!(to, By::Flow(_)) {
            // An exact flow does not enter a permaflow mailbox.
            if launching {
                return Err(Refusal::Starting(taken.row.address()?.clone()));
            }
            if !ready {
                return Err(Refusal::Running(taken.row.address()?.clone()));
            }
            return self.submit(
                &mut taken,
                Letter {
                    delivered_vector: delivered,
                    reaching: by,
                },
                0,
            );
        }
        let letter = Letter {
            delivered_vector: delivered,
            reaching: by,
        };
        if !ready {
            self.enqueue(&taken, letter, false)?;
            self.watch(&mut taken);
            return Ok(());
        }
        if sending && self.waiting(&taken)? {
            self.enqueue(&taken, letter, false)?;
            self.flush(&mut taken);
            self.watch(&mut taken);
            return Ok(());
        }
        self.submit(&mut taken, letter, 0)
    }

    fn report(&self, id: &PermaflowId, flow: &FlowId, report: Report_Data) -> Result<(), Refusal> {
        let turn = self.turn(id);
        let mut heard = turn.heard.blocking_lock();
        let mailbox = self.matrix().mailbox(id)?;
        let offered = |part: &Delivered| {
            mailbox
                .offered_vector
                .iter()
                .any(|offer| &offer.flow_id == flow && &offer.delivered == part)
        };
        let typed = match &report.event {
            Event::Prompted(typed) => typed.clone(),
            Event::Arrived(arrived) => arrived
                .verbatim_option
                .clone()
                .filter(|_| !arrived.delivered_vector.iter().all(offered)),
            Event::Rested(_) => None,
        };
        let carried: Vec<_> = match &report.event {
            Event::Arrived(arrived) => arrived
                .delivered_vector
                .iter()
                .filter(|part| matches!(part, Delivered::Typed(_)) && offered(part))
                .collect(),
            _ => Vec::new(),
        };
        let current = self.change(id, |row| {
            let current = row
                .current_option
                .as_mut()
                .filter(|current| &current.flow_id == flow);
            let through_current = current.is_some();
            if let Some(current) = current {
                current.session_id = report.session_id.clone();
                current.activity = match report.event {
                    Event::Rested(_) => Activity::Resting,
                    _ => Activity::Working,
                };
            }
            if let Some(typed) = &typed {
                row.pending.0.push(Delivered::Typed(typed.clone()));
            }
            for typed in &carried {
                if let Some(index) = row.pending.0.iter().position(|part| part == *typed) {
                    row.pending.0.remove(index);
                }
            }
            through_current
        })?;
        if current {
            heard.generation += 1;
        }
        if let Event::Arrived(arrived) = &report.event {
            if !arrived.delivered_vector.is_empty() {
                self.matrix().mail(id, |mail| {
                    mail.offered_vector.retain(|offer| {
                        &offer.flow_id != flow
                            || !arrived.delivered_vector.contains(&offer.delivered)
                    });
                })?;
            }
        }
        let generation = heard.generation;
        drop(heard);
        let flows = self.clone();
        let (id, flow) = (id.clone(), flow.clone());
        if current && let Event::Rested(tokens) = report.event {
            std::thread::spawn(move || {
                if let Ok(taken) = flows.taken(By::Permaflow(&id)) {
                    let address = taken.row.address().cloned();
                    let result = flows.rested(taken, &flow, generation, tokens);
                    if let Ok(address) = address {
                        flows.note(&address, Undone::Reporting(flow), result);
                    }
                }
            });
        } else if !current && let Some(typed) = typed {
            std::thread::spawn(move || flows.carry_late(&id, &flow, typed));
        }
        Ok(())
    }
}

pub(crate) trait Mailing {
    fn flush(&self, taken: &mut Taken);

    fn submit(&self, taken: &mut Taken, letter: Letter, waiting: usize) -> Result<(), Refusal>;

    fn enqueue(&self, taken: &Taken, letter: Letter, first: bool) -> Result<(), Refusal>;

    fn waiting(&self, taken: &Taken) -> Result<bool, Refusal>;

    fn ready(&self, flow: &Current) -> bool;

    fn unread(&self, row: &Permaflow) -> bool;

    fn watch(&self, taken: &mut Taken);

    fn resume_mail(&self) -> Result<(), Refusal>;

    fn carry_late(&self, id: &PermaflowId, from: &FlowId, typed: Verbatim);
}

impl Mailing for Flows {
    fn flush(&self, taken: &mut Taken) {
        let id = &taken.row.permaflow_id;
        if self.turn(id).launch.try_lock().is_err()
            || !taken.row.running().is_ok_and(|flow| self.ready(flow))
        {
            return;
        }
        let Ok(mail) = self.matrix().mailbox(id) else {
            return;
        };
        let Some(first) = mail.letter_vector.first() else {
            return;
        };
        let sending = matches!(first.reaching, Reaching::Sending);
        let count = if sending {
            mail.letter_vector
                .iter()
                .take_while(|letter| matches!(letter.reaching, Reaching::Sending))
                .count()
        } else {
            1
        };
        let letter = Letter {
            delivered_vector: mail
                .letter_vector
                .iter()
                .take(count)
                .flat_map(|letter| letter.delivered_vector.iter().cloned())
                .collect(),
            reaching: first.reaching.clone(),
        };
        let ids: Vec<_> = letter
            .delivered_vector
            .iter()
            .filter_map(Identified::request)
            .cloned()
            .collect();
        let outcome = self.submit(taken, letter, count);
        if !matches!(
            outcome,
            Ok(()) | Err(Refusal::Unobserved(Unobserved::Unsubmitted))
        ) && let Ok(address) = taken.row.address()
        {
            for id in ids {
                self.note(address, Undone::Delivering(id), outcome.clone());
            }
        }
    }

    fn submit(&self, taken: &mut Taken, letter: Letter, waiting: usize) -> Result<(), Refusal> {
        let id = taken.row.permaflow_id.clone();
        let flow = taken.row.running()?.flow_id.clone();
        if waiting != 0 && matches!(self.presence(taken.row.running()?), Ok(Presence::Absent)) {
            // Opening failed before any letter was offered. It is still waiting.
            taken.row = self.reopen(taken)?;
        }
        let turn = self.turn(&id);
        let generation = {
            let heard = turn.heard.blocking_lock();
            self.matrix().mail(&id, |mail| {
                mail.offered_vector
                    .extend(
                        letter
                            .delivered_vector
                            .iter()
                            .cloned()
                            .map(|delivered| Offered {
                                flow_id: flow.clone(),
                                delivered,
                            }),
                    );
                mail.letter_vector.drain(..waiting);
            })?;
            heard.generation
        };
        let parts = letter
            .delivered_vector
            .iter()
            .cloned()
            .map(Part::Delivered)
            .collect();
        if let Err(refusal) = self.reach(taken, parts, letter.reaching.clone()) {
            let unsubmitted = matches!(refusal, Refusal::Unobserved(Unobserved::Unsubmitted));
            if waiting == 0 || unsubmitted {
                self.matrix().mail(&id, |mail| {
                    mail.offered_vector.retain(|offer| {
                        offer.flow_id != flow || !letter.delivered_vector.contains(&offer.delivered)
                    });
                    if waiting != 0 && unsubmitted {
                        mail.letter_vector.insert(0, letter);
                    }
                })?;
            }
            return Err(refusal);
        }
        let heard = turn.heard.blocking_lock();
        taken.row = self.change(&id, |row| {
            row.pending.0.extend(
                letter
                    .delivered_vector
                    .into_iter()
                    .filter(|value| !matches!(value, Delivered::Typed(_))),
            );
            if heard.generation == generation
                && let Some(current) = &mut row.current_option
            {
                current.activity = Activity::Working;
            }
            row.clone()
        })?;
        Ok(())
    }

    fn enqueue(&self, taken: &Taken, letter: Letter, first: bool) -> Result<(), Refusal> {
        self.matrix().mail(&taken.row.permaflow_id, |mail| {
            if first {
                mail.letter_vector.insert(0, letter);
            } else {
                mail.letter_vector.push(letter);
            }
        })
    }

    fn waiting(&self, taken: &Taken) -> Result<bool, Refusal> {
        Ok(!self
            .matrix()
            .mailbox(&taken.row.permaflow_id)?
            .letter_vector
            .is_empty())
    }

    fn ready(&self, flow: &Current) -> bool {
        matches!(self.presence(flow), Ok(Presence::Ready | Presence::Absent))
    }

    fn unread(&self, row: &Permaflow) -> bool {
        self.matrix()
            .mailbox(&row.permaflow_id)
            .map_or(true, |mail| {
                mail.offered_vector
                    .iter()
                    .any(|offer| row.flow() == Some(&offer.flow_id))
            })
    }

    fn watch(&self, taken: &mut Taken) {
        if taken.mail.watching {
            return;
        }
        taken.mail.watching = true;
        let flows = self.clone();
        let id = taken.row.permaflow_id.clone();
        std::thread::spawn(move || flows.watch_mail(&id));
    }

    fn resume_mail(&self) -> Result<(), Refusal> {
        let mails = self.matrix().every::<Mailbox>()?;
        for mailbox in mails {
            if !mailbox.letter_vector.is_empty() {
                let mut taken = self.taken(By::Permaflow(&mailbox.permaflow_id))?;
                self.watch(&mut taken);
            }
        }
        let rows = self.matrix().every::<Row>()?;
        for Row(row) in rows {
            if row
                .running()
                .is_ok_and(|flow| matches!(flow.refreshing, Refreshing::Due(_)))
            {
                let mut taken = self.taken(By::Permaflow(&row.permaflow_id))?;
                self.watch(&mut taken);
            }
        }
        Ok(())
    }

    fn carry_late(&self, id: &PermaflowId, from: &FlowId, typed: Verbatim) {
        let Ok(mut taken) = self.taken(By::Permaflow(id)) else {
            return;
        };
        if taken.row.flow().is_some_and(|flow| flow != from)
            && self
                .enqueue(
                    &taken,
                    Letter {
                        delivered_vector: vec![Delivered::Typed(typed)],
                        reaching: Reaching::Sending,
                    },
                    false,
                )
                .is_ok()
        {
            self.watch(&mut taken);
        }
    }
}

trait Watching {
    fn watch_mail(&self, id: &PermaflowId);

    fn due(&self, taken: Taken, using: Using, flow: FlowId) -> Result<(), Refusal>;
}

impl Watching for Flows {
    fn watch_mail(&self, id: &PermaflowId) {
        loop {
            let wait = self.settings().reminder_wait.0;
            std::thread::sleep(Duration::from_millis(
                u64::try_from(wait).unwrap_or_default(),
            ));
            let Ok(mut taken) = self.taken(By::Permaflow(id)) else {
                return;
            };
            let Ok(current) = taken.row.running().cloned() else {
                taken.mail.watching = false;
                return;
            };
            let opening = self.turn(id).launch.try_lock().is_err();
            if !opening
                && self.ready(&current)
                && !self.unread(&taken.row)
                && let Refreshing::Due(using) = current.refreshing.clone()
            {
                let row = taken.row.clone();
                taken.mail.watching = false;
                let result = self.due(taken, using, current.flow_id.clone());
                if let Ok(address) = row.address() {
                    self.note(address, Undone::Reporting(current.flow_id), result);
                }
                return;
            }
            self.flush(&mut taken);
            if self.waiting(&taken).is_ok_and(|waiting| !waiting)
                && !matches!(current.refreshing, Refreshing::Due(_))
            {
                taken.mail.watching = false;
                return;
            }
        }
    }

    fn due(&self, taken: Taken, using: Using, flow: FlowId) -> Result<(), Refusal> {
        let row = taken.row.clone();
        match self.launch(taken, Some(&flow), &using) {
            Ok(_) | Err(Refusal::Running(_) | Refusal::Starting(_)) => Ok(()),
            Err(refusal) => self.missed(&row, refusal),
        }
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
    fn rested(
        &self,
        taken: Taken,
        flow: &FlowId,
        generation: u64,
        tokens: Tokens,
    ) -> Result<(), Refusal>;

    /// The flow runs on, and the investigator is told, or the journal where
    /// there is none.
    fn missed(&self, row: &Permaflow, refusal: Refusal) -> Result<(), Refusal>;
}

impl Refreshes for Flows {
    fn rested(
        &self,
        mut taken: Taken,
        flow: &FlowId,
        generation: u64,
        tokens: Tokens,
    ) -> Result<(), Refusal> {
        let (row, settings) = (taken.row.clone(), self.settings());
        let (id, current) = (&row.permaflow_id, row.running()?);
        let turn = self.turn(id);
        if row.flow() != Some(flow)
            || turn.heard.blocking_lock().generation != generation
            || turn.launch.try_lock().is_err()
        {
            return Ok(());
        }
        match &current.refreshing {
            Refreshing::Due(using) => {
                if !self.unread(&row) && self.ready(current) {
                    return self.due(taken, using.clone(), current.flow_id.clone());
                }
                self.watch(&mut taken);
                return Ok(());
            }
            Refreshing::Asked => {
                drop(taken);
                let missed = self.missed(&row, Refusal::NoHandover);
                let mut taken = self.taken(By::Permaflow(id))?;
                self.flush(&mut taken);
                if self.waiting(&taken)? {
                    self.watch(&mut taken);
                }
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
        if self.waiting(&taken)? {
            self.watch(&mut taken);
        }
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

    fn presence(&self, flow: &Current) -> Result<Presence, Refusal> {
        match self.emit(Emission::Listen(Listen(flow.pane_id.clone())))? {
            Outcome::Listening(observed) => observed,
            _ => Err(Refusal::Unobserved(Unobserved::Unanswered)),
        }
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
