//! What reaches a flow: what was sent to it is put in its harness, and is
//! its own once the harness, or its hook, says so.
//!
//! What there is to do for a permaflow is read from its row, whoever asks and
//! whenever: it is tended when something is sent to it, when its harness
//! tells something, and when it comes to rest. Nothing looks again by itself.

use std::sync::mpsc::channel;
use std::thread::spawn;
use std::time::{Duration, Instant};

use flow_emission::{
    Emission, Note, Outcome, Part, Prompt, Put, Reaching, Rest, Seat, Still, Undone,
};
use nexus::Unobserved;
use signal_curriculum_nexus::Target;
use signal_flow::{
    Address, Current, Delivered, Event, FlowId, Message, Next, Permaflow, PermaflowId,
    RefreshFailed_Data, Refreshing, Refusal, Report_Data, RequestId, Whose,
};
use translator_contract::{Dialing, TRANSLATOR};

use crate::index::{By, Chosen, Flows, Indexing, Tabling};
use crate::launch::Launching;
use crate::matrix::{Due, Moment, Row};
use crate::permaflow::{Continuing, Lettered, Sent};
use crate::reminder::{Reminding, Timing};

pub trait Delivering {
    /// Lets these messages wait for one permaflow's flow, where one runs: they
    /// are put in as one prompt. Gives the id of each, or why it was not sent.
    fn send(
        &self,
        sender: Option<&FlowId>,
        to: By<'_>,
        messages: &[&Message],
        by: Reaching,
    ) -> Result<Vec<Result<RequestId, Refusal>>, Refusal>;

    /// Keeps what a flow's harness tells, and does what follows once it has
    /// been answered.
    fn report(&self, flow: &FlowId, report: Report_Data) -> Result<(), Refusal>;
}

impl Delivering for Flows {
    fn send(
        &self,
        sender: Option<&FlowId>,
        to: By<'_>,
        messages: &[&Message],
        by: Reaching,
    ) -> Result<Vec<Result<RequestId, Refusal>>, Refusal> {
        let heard = self.heard();
        let outsider = self.settings().outsider.0;
        let (to, ids) = self.change(|rows| {
            let from = sender.map(|flow| rows.place(By::Flow(flow))).transpose()?;
            let alone = match to {
                By::Flow(flow) => Some(flow),
                _ => None,
            };
            let to = rows.place(to)?;
            let address = match from {
                Some(from) => rows[from].permaflow.address()?.clone(),
                None => outsider,
            };
            let flow = heard.get(&rows[to].permaflow.running()?.flow_id);
            let giving = flow.is_some_and(|flow| flow.giver.is_some());
            if let Some(alone) = alone
                && flow.is_some_and(|flow| flow.replaced)
            {
                return Err(Refusal::Replaced(alone.clone()));
            }
            let send = |message: &&Message| {
                let letter = message.delivered(&address, || rows.request_id());
                let id = letter.id().clone();
                let withdraws = matches!(letter, Delivered::Withdrawal(_));
                let asked = match (&letter, from) {
                    (Delivered::Task(task), Some(from)) => {
                        rows[from].due_vector.push(Due {
                            request_id: id.clone(),
                            moment: Moment::after(&task.minutes),
                            string: task.string.clone(),
                        });
                        None
                    }
                    (Delivered::Result(_) | Delivered::Done(_), from) => from,
                    _ => withdraws.then_some(to),
                };
                if let Some(asked) = asked
                    && let Some(mut open) = rows[asked].permaflow.asked(&id)
                    && let Some(asker) = open.address().cloned()
                {
                    let at = &rows[to].permaflow.address_option;
                    if !withdraws && at.as_ref() != Some(&asker) {
                        return Err(Refusal::AskedBy(asker));
                    }
                    if letter.answers(&open) || withdraws && asker == address {
                        for row in rows.iter_mut() {
                            row.due_vector.retain(|due| due.request_id != id);
                        }
                        let waited = rows[asked].permaflow.close(&id);
                        if withdraws && waited && !giving {
                            return Ok(id);
                        }
                    }
                }
                let row = &mut rows[to].permaflow;
                let letters = match (&mut row.current_option, &by) {
                    (Some(flow), Reaching::Interrupting) => &mut flow.urgent.0,
                    (Some(flow), Reaching::Sending) if alone.is_some() => &mut flow.alone.0,
                    _ => &mut row.waiting.0,
                };
                letters.push(letter);
                Ok(id)
            };
            let ids = messages.iter().map(send).collect();
            Ok((rows[to].permaflow.permaflow_id.clone(), ids))
        })?;
        drop(heard);
        self.reminding();
        self.tended(to);
        Ok(ids)
    }

    fn report(&self, flow: &FlowId, report: Report_Data) -> Result<(), Refusal> {
        let settings = self.settings();
        let (id, runs) = {
            let mut all = self.heard();
            let heard = all.entry(flow.clone()).or_default();
            let (id, runs) = self.change(|rows| {
                let (new, place) = (rows.request_id(), rows.place(By::AnyFlow(flow))?);
                let row = &mut rows[place].permaflow;
                let ids = |row: &mut Permaflow| -> Vec<RequestId> {
                    let turn = row.flow(flow).into_iter().flat_map(|flow| &flow.turn.0);
                    turn.map(|letter| letter.id().clone()).collect()
                };
                match report.event {
                    Event::Prompted(whose) => {
                        let empty = ids(row).is_empty();
                        let given = row.prompted(flow, whose, new);
                        if empty && !heard.watched {
                            heard.began = ids(row);
                        }
                        heard.prompts += 1;
                        if let Some(giver) = &heard.giver {
                            let _ = giver.send(given);
                        }
                    }
                    Event::Stopped(tokens) => {
                        row.sized(flow, |model| settings.large(&tokens, model), new);
                        let these = |letter: &Delivered| heard.stopped.contains(letter.id());
                        row.over(flow, these, &heard.covered);
                        heard.stopped = ids(row);
                    }
                }
                let runs = row.flow(flow);
                let runs = runs.map(|flow| flow.session_id = report.session_id);
                Ok((row.permaflow_id.clone(), runs.is_some()))
            })?;
            if !runs {
                all.remove(flow);
            }
            (id, runs)
        };
        if runs {
            self.watch(&id, flow);
        }
        self.tended(id);
        Ok(())
    }
}

pub trait Tending {
    /// Tends a permaflow, with nobody waiting for it.
    fn tended(&self, id: PermaflowId);

    /// Does what there is to do for a permaflow: the refresh that is due once
    /// its flow rests, or what waits put in its flow.
    fn tend(&self, id: &PermaflowId);

    /// Has what there is then typed in a flow's harness as one prompt, and
    /// waits until that says it has all that is delivered in it.
    fn give(
        &self,
        flow: &Current,
        parts: impl FnOnce() -> Result<(Vec<Part>, Reaching), Refusal>,
    ) -> Result<Put, Refusal>;

    /// Where this flow is.
    fn seat(&self, flow: &Current) -> Result<Seat, Refusal>;

    fn in_turn(&self, flow: &FlowId) -> bool;

    /// Waits for the end of this flow's turn, and tends its permaflow then.
    fn watch(&self, id: &PermaflowId, flow: &FlowId);

    fn emit(&self, emission: Emission) -> Result<Outcome, Refusal>;

    /// Writes in the journal what was not done, where nobody waits for it.
    fn note(&self, row: &Permaflow, undone: Undone, done: Result<(), Refusal>);

    /// Changes one permaflow, and tells whoever sent it what it will not be
    /// given.
    fn pass(
        &self,
        id: &PermaflowId,
        change: impl FnOnce(&mut Permaflow) -> Vec<(Address, Delivered)>,
    ) -> Result<(), Refusal>;
}

impl Tending for Flows {
    fn tended(&self, id: PermaflowId) {
        let flows = self.clone();
        spawn(move || flows.tend(&id));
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
        parts: impl FnOnce() -> Result<(Vec<Part>, Reaching), Refusal>,
    ) -> Result<Put, Refusal> {
        let (settings, seat) = (self.settings(), self.seat(flow)?);
        let (giver, told) = channel();
        let giving = |giver| {
            let mut heard = self.heard();
            heard.entry(flow.flow_id.clone()).or_default().giver = giver;
        };
        giving(Some(giver));
        let put = parts().and_then(|(parts, by)| {
            let delivered = |part: &Part| match part {
                Part::Delivered(letter) => Some(letter.clone()),
                _ => None,
            };
            let given: Vec<Delivered> = parts.iter().filter_map(delivered).collect();
            let mut left: Vec<RequestId> = given.iter().map(|given| given.id().clone()).collect();
            if parts.is_empty() {
                return Ok(Put::Submitted);
            }
            let prompt = Emission::Prompt(Prompt {
                seat,
                reaching: by,
                part_vector: parts,
            });
            let Outcome::Prompting(put) = self.emit(prompt)? else {
                return Err(Refusal::Unobserved(Unobserved::Unanswered));
            };
            let put = put?;
            if put == Put::Received {
                let received = Report_Data {
                    session_id: flow.session_id.clone(),
                    event: Event::Prompted(Whose::Given(given)),
                };
                self.report(&flow.flow_id, received)?;
            }
            let wait = Duration::from_millis(settings.beginning.0.unsigned_abs());
            let end = Instant::now() + wait;
            let mut has = matches!(put, Put::Blocked | Put::Gone);
            while !has {
                let wait = end.saturating_duration_since(Instant::now());
                let ids = told.recv_timeout(wait).map_err(|_| Refusal::Unbegun)?;
                left.retain(|id| !ids.contains(id));
                has = left.is_empty();
            }
            Ok(put)
        });
        giving(None);
        put
    }

    fn seat(&self, flow: &Current) -> Result<Seat, Refusal> {
        Ok(Seat {
            target: self.record(flow)?.target,
            flow_id: flow.flow_id.clone(),
            session_id: flow.session_id.clone(),
            pane_id: flow.pane_id.clone(),
        })
    }

    fn in_turn(&self, flow: &FlowId) -> bool {
        self.heard().get(flow).is_some_and(|heard| heard.watched)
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

    fn pass(
        &self,
        id: &PermaflowId,
        change: impl FnOnce(&mut Permaflow) -> Vec<(Address, Delivered)>,
    ) -> Result<(), Refusal> {
        let told = self.change(|rows| {
            let place = rows.place(By::Permaflow(id))?;
            let refused = change(&mut rows[place].permaflow).into_iter();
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
}

/// The parts of tending a permaflow.
trait Caring {
    /// Puts what waits in the running flow. One whose harness is there no more
    /// is opened again; one the living is asked in is let be until it rests.
    fn give_waiting(&self, id: &PermaflowId) -> Result<(), Refusal>;

    /// Waits until a flow's turn is over, with whatever it is given meanwhile:
    /// true, where it was asked for its handover in it, and gave none.
    fn ended(&self, id: &PermaflowId, flow: &FlowId) -> Result<bool, Refusal>;

    /// Opens the running flow again, where nobody has since it was in this seat.
    fn again(&self, id: &PermaflowId, seat: &Seat) -> Result<(), Refusal>;

    /// The flow runs on, and the investigator is told, or the journal where
    /// there is none.
    fn missed(&self, row: &Permaflow, refusal: Refusal) -> Result<(), Refusal>;
}

impl Caring for Flows {
    fn give_waiting(&self, id: &PermaflowId) -> Result<(), Refusal> {
        let mut reopened = false;
        loop {
            let row = self.row(By::Permaflow(id))?;
            let flow = row.running()?;
            let ready = |row: &Permaflow| row.ready(self.in_turn(&flow.flow_id));
            let (letters, by) = ready(&row);
            if letters.is_empty() {
                return Ok(());
            }
            let put = self.give(flow, || {
                let (letters, by) = ready(&self.row(By::Permaflow(id))?);
                Ok((letters.into_iter().map(Part::Delivered).collect(), by))
            })?;
            match put {
                Put::Submitted | Put::Received if by == Reaching::Interrupting => {}
                Put::Submitted | Put::Received => return Ok(()),
                Put::Blocked => {
                    self.watch(id, &flow.flow_id);
                    return Ok(());
                }
                Put::Gone if reopened => return Err(Refusal::Unbegun),
                Put::Gone => {
                    self.reopen(&row)?;
                    reopened = true;
                }
            }
        }
    }

    fn ended(&self, id: &PermaflowId, flow: &FlowId) -> Result<bool, Refusal> {
        let settings = self.settings();
        loop {
            let seen = self.heard().get(flow).map(|heard| heard.prompts);
            let seat = self.row(By::Permaflow(id)).and_then(|mut row| {
                let there = row.flow(flow);
                self.seat(there.ok_or_else(|| Refusal::UnknownFlow(flow.clone()))?)
            });
            let still = seat.clone();
            let still = still.and_then(|seat| self.emit(Emission::Rest(Rest(seat))));
            // Also where it has begun with more since.
            if let Ok(Outcome::Resting(Ok(Still::Sized(sized)))) = &still {
                for untaken in &sized.untaken_vector {
                    self.pass(id, |row| row.refused(flow, untaken))?;
                }
            }
            let mut all = self.heard();
            let Some(heard) = all.get_mut(flow) else {
                return Ok(false);
            };
            if Some(heard.prompts) != seen && still.is_ok() {
                continue;
            }
            heard.watched = false;
            let Outcome::Resting(still) = still? else {
                return Err(Refusal::Unobserved(Unobserved::Unanswered));
            };
            let still = still?;
            match &still {
                Still::Gone => return Ok(false),
                Still::Cut => {
                    drop(all);
                    return self.again(id, &seat?).map(|()| false);
                }
                Still::Resting | Still::Sized(_) => {}
            }
            return self.change(|rows| {
                let (new, place) = (rows.request_id(), rows.place(By::Permaflow(id))?);
                let row = &mut rows[place].permaflow;
                if let Still::Sized(sized) = &still {
                    row.sized(flow, |model| settings.large(&sized.tokens, model), new);
                }
                Ok(row.rested(flow, &heard.covered))
            });
        }
    }

    fn again(&self, id: &PermaflowId, seat: &Seat) -> Result<(), Refusal> {
        let _hands = self.hands(id);
        let row = self.row(By::Permaflow(id))?;
        let there = |flow: &Current| flow.flow_id == seat.flow_id && flow.pane_id == seat.pane_id;
        match row.current_option.as_ref().is_some_and(there) {
            true => self.reopen(&row).map(drop),
            false => Ok(()),
        }
    }

    fn missed(&self, row: &Permaflow, refusal: Refusal) -> Result<(), Refusal> {
        self.alter(&row.permaflow_id, |row| {
            if let Some(flow) = &mut row.current_option {
                flow.refreshing = Refreshing::Missed;
            }
        })?;
        let Some(investigator) = self.settings().investigator_option else {
            return Err(refusal);
        };
        let address = row.address()?.clone();
        let to = self.change(|rows| {
            let failed = Delivered::RefreshFailed(RefreshFailed_Data {
                request_id: rows.request_id(),
                address,
                refusal,
            });
            let place = rows.place(By::Address(&investigator.0))?;
            let investigator = &mut rows[place].permaflow;
            investigator.running()?;
            investigator.waiting.0.push(failed);
            Ok(investigator.permaflow_id.clone())
        })?;
        self.tended(to);
        Ok(())
    }
}

pub trait Resuming {
    /// Takes up what was there as the Nexus ended. A flow that was to follow,
    /// and did not yet, is closed.
    fn resume(&self) -> Result<(), Refusal>;

    /// Takes up what there is for these flows: what waits, and the turns that
    /// may be under way.
    fn take_up(&self, these: impl Fn(&Current) -> bool) -> Vec<FlowId>;

    /// Those whose harness this is.
    fn harness_up(&self, target: &Target) -> Vec<FlowId>;
}

impl Resuming for Flows {
    fn resume(&self) -> Result<(), Refusal> {
        let settings = self.settings();
        for Row { permaflow: row, .. } in self.rows() {
            if let Some(Next(next)) = &row.next_option {
                self.alter(&row.permaflow_id, |row| row.next_option = None)?;
                let undone = Undone::Closing(next.pane_id.clone());
                self.note(&row, undone, self.shut(next));
            }
            if let Some(flow) = &row.current_option
                && let Ok(record) = settings.chosen(&flow.model)
            {
                self.begin(&flow.flow_id, record)?;
            }
        }
        self.take_up(|_| true);
        Ok(())
    }

    fn take_up(&self, these: impl Fn(&Current) -> bool) -> Vec<FlowId> {
        let mut taken = Vec::new();
        for Row { permaflow: row, .. } in self.rows() {
            if let Some(flow) = row.current_option.filter(&these) {
                self.watch(&row.permaflow_id, &flow.flow_id);
                self.tended(row.permaflow_id);
                taken.push(flow.flow_id);
            }
        }
        taken
    }

    fn harness_up(&self, target: &Target) -> Vec<FlowId> {
        self.take_up(|flow| {
            self.record(flow)
                .is_ok_and(|record| record.target == *target)
        })
    }
}
