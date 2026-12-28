//! What reaches a flow: what was sent to it is put in its harness, and is
//! its own once the harness's hook says so.
//!
//! What there is to do for a permaflow is read from its row, whoever asks and
//! whenever: it is tended when something is sent to it, when its harness
//! tells something, and when it comes to rest. Nothing looks again by itself.

use std::sync::mpsc::{Receiver, channel};
use std::thread::spawn;
use std::time::{Duration, Instant};

use flow_emission::{Emission, Note, Outcome, Part, Prompt, Put, Reaching, Rest, Still, Undone};
use meta_signal_flow::Beginning;
use nexus::Unobserved;
use signal_flow::{
    Address, Current, Delivered, Event, FlowId, Message, Model, Next, Permaflow, PermaflowId,
    RefreshFailed_Data, Refreshing, Refusal, Report_Data, RequestId,
};
use translator_contract::{Dialing, TRANSLATOR};

use crate::index::{By, Chosen, Flows, Indexing};
use crate::launch::Launching;
use crate::matrix::{Due, Remembering, Row};
use crate::permaflow::{Closed, Continuing, Lettered, Sent};
use crate::reminder::Reminding;

pub trait Delivering {
    /// Lets a message wait for this permaflow's flow, where one runs, and gives
    /// the permaflow and the id. Whoever sends then has it tended.
    fn send(
        &self,
        sender: Option<&FlowId>,
        to: By<'_>,
        message: &Message,
        by: Reaching,
    ) -> Result<(PermaflowId, RequestId), Refusal>;

    /// Lets this wait, where a flow runs: what interrupts it, before all else.
    fn admit(&self, to: &PermaflowId, letter: Delivered, by: Reaching) -> Result<(), Refusal>;

    /// Keeps what a flow's harness tells, and does what follows once it has
    /// been answered.
    fn report(&self, flow: &FlowId, report: Report_Data) -> Result<(), Refusal>;
}

impl Delivering for Flows {
    fn send(
        &self,
        sender: Option<&FlowId>,
        to: By<'_>,
        message: &Message,
        by: Reaching,
    ) -> Result<(PermaflowId, RequestId), Refusal> {
        let sender = sender.map(|flow| self.row(By::Flow(flow))).transpose()?;
        let address = match &sender {
            Some(sender) => sender.address()?.clone(),
            None => self.settings().outsider.0,
        };
        let recipient = self.row(to)?;
        let flow = &recipient.running()?.flow_id;
        let to = recipient.permaflow_id.clone();
        let letter = message.delivered(&address, self.request_id()?);
        let id = letter.id().clone();
        match (&letter, &sender) {
            (Delivered::Task(task), Some(_)) => {
                self.remind(id.clone(), address, &task.minutes, task.string.clone())?;
            }
            (Delivered::Result(_) | Delivered::Done(_), Some(sender)) => {
                self.close(&sender.permaflow_id, &id, None)?;
            }
            (Delivered::Withdrawal(_), _)
                if self.close(&to, &id, Some(&address))? == Closed::Waiting
                    && !self.giving(flow) =>
            {
                return Ok((to, id));
            }
            _ => {}
        }
        self.admit(&to, letter, by)?;
        Ok((to, id))
    }

    fn admit(&self, to: &PermaflowId, letter: Delivered, by: Reaching) -> Result<(), Refusal> {
        self.change(to, |row| {
            row.running()?;
            let place = match by {
                Reaching::Sending => row.waiting.0.len(),
                Reaching::Interrupting => 0,
            };
            row.waiting.0.insert(place, letter);
            Ok(())
        })?
    }

    fn report(&self, flow: &FlowId, report: Report_Data) -> Result<(), Refusal> {
        let id = self.row(By::AnyFlow(flow))?.permaflow_id;
        let (new, settings) = (self.request_id()?, self.settings());
        let runs = {
            let mut all = self.heard();
            let mut heard = all.remove(flow).unwrap_or_default();
            let runs = self.change(&id, |row| {
                let runs = row
                    .flow(flow)
                    .map(|flow| flow.session_id = report.session_id);
                match report.event {
                    Event::Prompted(whose) => {
                        let given = row.prompted(flow, whose, new);
                        heard.prompts += 1;
                        if let Some(giver) = &heard.giver {
                            let _ = giver.send(given);
                        }
                    }
                    Event::Stopped(tokens) => {
                        let large = |model: &Model| {
                            let chosen = settings.chosen(model);
                            chosen.is_ok_and(|chosen| tokens >= chosen.refresh_size.0)
                        };
                        row.sized(flow, large, new);
                        row.over(flow, |letter| heard.stopped.contains(letter.id()));
                        let left = row.flow(flow).into_iter().flat_map(|flow| &flow.turn.0);
                        heard.stopped = left.map(|letter| letter.id().clone()).collect();
                    }
                }
                runs.is_some()
            })?;
            if runs {
                all.insert(flow.clone(), heard);
            }
            runs
        };
        if runs {
            self.watch(&id, flow);
        }
        self.tended(id, None);
        Ok(())
    }
}

pub trait Tending {
    /// Tends a permaflow, with nobody waiting for it: what is to interrupt its
    /// flow is given first.
    fn tended(&self, id: PermaflowId, interrupting: Option<RequestId>);

    /// Does what there is to do for a permaflow: the refresh that is due once
    /// its flow rests, or what waits put in its flow.
    fn tend(&self, id: &PermaflowId);

    /// Puts this in a flow's harness as one prompt, and waits until it says it
    /// has it.
    fn give(
        &self,
        flow: &Current,
        parts: impl IntoIterator<Item = Part>,
        by: Reaching,
    ) -> Result<Put, Refusal>;

    fn in_turn(&self, flow: &FlowId) -> bool;

    /// A prompt is on its way to it.
    fn giving(&self, flow: &FlowId) -> bool;

    /// Waits for the end of this flow's turn, and tends its permaflow then.
    fn watch(&self, id: &PermaflowId, flow: &FlowId);

    fn emit(&self, emission: Emission) -> Result<Outcome, Refusal>;

    /// Writes in the journal what was not done, where nobody waits for it.
    fn note(&self, row: &Permaflow, undone: Undone, done: Result<(), Refusal>);
}

impl Tending for Flows {
    fn tended(&self, id: PermaflowId, interrupting: Option<RequestId>) {
        let flows = self.clone();
        spawn(move || {
            if let Some(letter) = interrupting {
                flows.interrupt(&id, &letter);
            }
            flows.tend(&id);
        });
    }

    fn tend(&self, id: &PermaflowId) {
        let _hands = self.hands(id);
        let Ok(row) = self.row(By::Permaflow(id)) else {
            return;
        };
        let Some(flow) = &row.current_option else {
            return;
        };
        if let Refreshing::Due(using) = &flow.refreshing
            && !self.in_turn(&flow.flow_id)
        {
            let missed = self.launch(&row, using).map(drop);
            let missed = missed.or_else(|refusal| self.missed(&row, refusal));
            self.note(&row, Undone::Refreshing(flow.flow_id.clone()), missed);
        }
        let given = self.give_waiting(id);
        self.note(&row, Undone::Delivering(flow.flow_id.clone()), given);
    }

    fn give(
        &self,
        flow: &Current,
        parts: impl IntoIterator<Item = Part>,
        by: Reaching,
    ) -> Result<Put, Refusal> {
        let settings = self.settings();
        let prompt = Prompt {
            flow_id: flow.flow_id.clone(),
            target: settings.chosen(&flow.model)?.target.clone(),
            reaching: by,
            part_vector: parts.into_iter().collect(),
        };
        let (giver, told) = channel();
        let giving = |giver| {
            let mut heard = self.heard();
            heard.entry(flow.flow_id.clone()).or_default().giver = giver;
        };
        giving(Some(giver));
        let put = self.put(prompt, &told, &settings.beginning);
        giving(None);
        put
    }

    fn in_turn(&self, flow: &FlowId) -> bool {
        self.heard().get(flow).is_some_and(|heard| heard.watched)
    }

    fn giving(&self, flow: &FlowId) -> bool {
        self.heard()
            .get(flow)
            .is_some_and(|heard| heard.giver.is_some())
    }

    fn watch(&self, id: &PermaflowId, flow: &FlowId) {
        {
            let mut heard = self.heard();
            let heard = heard.entry(flow.clone()).or_default();
            if std::mem::replace(&mut heard.watched, true) {
                return;
            }
        }
        let (flows, id, flow) = (self.clone(), id.clone(), flow.clone());
        spawn(move || {
            let ended = flows.ended(&id, &flow);
            let Ok(row) = flows.row(By::Permaflow(&id)) else {
                return;
            };
            let ended = ended.and_then(|missed| match missed {
                true => flows.missed(&row, Refusal::NoHandover),
                false => Ok(()),
            });
            flows.note(&row, Undone::Watching(flow), ended);
            flows.tend(&id);
        });
    }

    fn emit(&self, emission: Emission) -> Result<Outcome, Refusal> {
        TRANSLATOR
            .ask::<Result<Outcome, Unobserved>>(&emission)
            .flatten()
            .map_err(Refusal::Unobserved)
    }

    fn note(&self, row: &Permaflow, undone: Undone, done: Result<(), Refusal>) {
        if let (Err(refusal), Ok(address)) = (done, row.address()) {
            let _ = self.emit(Emission::Note(Note {
                address: address.clone(),
                undone,
                refusal,
            }));
        }
    }
}

/// The parts of tending a permaflow.
trait Caring {
    /// Gives this one alone, after what interrupts the flow.
    fn interrupt(&self, id: &PermaflowId, letter: &RequestId);

    /// Puts what waits in the running flow. One whose harness is there no more
    /// is opened again; one the living is asked in is let be until it rests.
    fn give_waiting(&self, id: &PermaflowId) -> Result<(), Refusal>;

    /// Has a prompt typed, and waits until the harness says it has all that is
    /// delivered in it.
    fn put(
        &self,
        prompt: Prompt,
        told: &Receiver<Vec<RequestId>>,
        beginning: &Beginning,
    ) -> Result<Put, Refusal>;

    /// Waits until a flow's turn is over, with whatever it is given meanwhile:
    /// true, where it was asked for its handover in it, and gave none.
    fn ended(&self, id: &PermaflowId, flow: &FlowId) -> Result<bool, Refusal>;

    /// The flow runs on, and the investigator is told, or the journal where
    /// there is none.
    fn missed(&self, row: &Permaflow, refusal: Refusal) -> Result<(), Refusal>;

    /// Closes what was asked of a permaflow, with its reminder.
    fn close(
        &self,
        asked: &PermaflowId,
        id: &RequestId,
        asker: Option<&Address>,
    ) -> Result<Closed, Refusal>;
}

impl Caring for Flows {
    fn interrupt(&self, id: &PermaflowId, letter: &RequestId) {
        let _hands = self.hands(id);
        if let Ok(row) = self.row(By::Permaflow(id))
            && let Some(flow) = &row.current_option
            && let Some(first) = row.waiting.0.iter().find(|first| first.id() == letter)
        {
            let given = self.give(
                flow,
                [Part::Delivered(first.clone())],
                Reaching::Interrupting,
            );
            let undone = Undone::Delivering(flow.flow_id.clone());
            self.note(&row, undone, given.map(drop));
        }
    }

    fn give_waiting(&self, id: &PermaflowId) -> Result<(), Refusal> {
        let mut row = self.row(By::Permaflow(id))?;
        for _ in 0..2 {
            if row.waiting.0.is_empty() || row.held() {
                break;
            }
            let flow = row.running()?;
            let letters = row.waiting.0.iter().cloned().map(Part::Delivered);
            match self.give(flow, letters, Reaching::Sending)? {
                Put::Submitted => break,
                Put::Blocked => {
                    self.watch(id, &flow.flow_id);
                    break;
                }
                Put::Gone => row = self.reopen(&row)?,
            }
        }
        Ok(())
    }

    fn put(
        &self,
        prompt: Prompt,
        told: &Receiver<Vec<RequestId>>,
        beginning: &Beginning,
    ) -> Result<Put, Refusal> {
        let delivered = |part: &Part| match part {
            Part::Delivered(letter) => Some(letter.id().clone()),
            _ => None,
        };
        let mut left: Vec<RequestId> = prompt.part_vector.iter().filter_map(delivered).collect();
        let Outcome::Prompting(put) = self.emit(Emission::Prompt(prompt))? else {
            return Err(Refusal::Unobserved(Unobserved::Unanswered));
        };
        let put = put?;
        let end = Instant::now() + Duration::from_millis(beginning.0.unsigned_abs());
        let mut has = put != Put::Submitted;
        while !has {
            let wait = end.saturating_duration_since(Instant::now());
            let ids = told.recv_timeout(wait).map_err(|_| Refusal::Unbegun)?;
            left.retain(|id| !ids.contains(id));
            has = left.is_empty();
        }
        Ok(put)
    }

    fn ended(&self, id: &PermaflowId, flow: &FlowId) -> Result<bool, Refusal> {
        loop {
            let seen = self.heard().get(flow).map(|heard| heard.prompts);
            let still = self.emit(Emission::Rest(Rest(flow.clone())));
            let mut heard = self.heard();
            let Some(heard) = heard.get_mut(flow) else {
                return Ok(false);
            };
            if Some(heard.prompts) == seen || still.is_err() {
                heard.watched = false;
                return match still? {
                    Outcome::Resting(Ok(Still::Resting)) => self.change(id, |row| row.rested(flow)),
                    Outcome::Resting(still) => still.map(|_| false),
                    _ => Err(Refusal::Unobserved(Unobserved::Unanswered)),
                };
            }
        }
    }

    fn missed(&self, row: &Permaflow, refusal: Refusal) -> Result<(), Refusal> {
        self.change(&row.permaflow_id, |row| {
            if let Some(flow) = &mut row.current_option {
                flow.refreshing = Refreshing::Missed;
            }
        })?;
        let Some(investigator) = self.settings().investigator_option else {
            return Err(refusal);
        };
        let failed = Delivered::RefreshFailed(RefreshFailed_Data {
            request_id: self.request_id()?,
            address: row.address()?.clone(),
            refusal,
        });
        let to = self.row(By::Address(&investigator.0))?.permaflow_id;
        self.admit(&to, failed, Reaching::Sending)?;
        self.tended(to, None);
        Ok(())
    }

    fn close(
        &self,
        asked: &PermaflowId,
        id: &RequestId,
        asker: Option<&Address>,
    ) -> Result<Closed, Refusal> {
        let closed = self.change(asked, |row| row.close(id, asker))?;
        if closed != Closed::Unknown {
            self.matrix().take::<Due>(&id.0)?;
        }
        Ok(closed)
    }
}

pub trait Resuming {
    /// Takes up what was there as the Nexus ended: the reminders, what waits,
    /// and the turns that may be under way. A flow that was to follow, and did
    /// not yet, is closed.
    fn resume(&self) -> Result<(), Refusal>;
}

impl Resuming for Flows {
    fn resume(&self) -> Result<(), Refusal> {
        for due in self.matrix().every::<Due>()? {
            self.wait(due);
        }
        for Row(row) in self.matrix().every::<Row>()? {
            if let Some(Next(next)) = &row.next_option {
                self.change(&row.permaflow_id, |row| row.next_option = None)?;
                let undone = Undone::Closing(next.pane_id.clone());
                self.note(&row, undone, self.shut(next));
            }
            if let Some(flow) = &row.current_option {
                self.watch(&row.permaflow_id, &flow.flow_id);
                self.tended(row.permaflow_id, None);
            }
        }
        Ok(())
    }
}
