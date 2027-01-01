//! What reaches a flow: what was sent to it is put in its harness, and is
//! its own once the harness, or its hook, says so.
//!
//! What there is to do for a permaflow is read from its row, whoever asks and
//! whenever: it is tended when something is sent to it, when its harness
//! tells something, and when it comes to rest. Nothing looks again by itself.

use std::collections::HashMap;
use std::mem::{replace, take};
use std::sync::mpsc::channel;
use std::thread::{scope, sleep, spawn};
use std::time::{Duration, Instant};

use flow_emission::{
    Emission, Find, Note, Outcome, Part, Prompt, Put, Reaching, Rest, Seat, Still, Title, Undone,
    Untaken,
};
use nexus::Unobserved;
use signal_curriculum_nexus::Target;
use signal_flow::{
    Address, Current, Delivered, Event, FlowId, Left, Message, Next, Permaflow, PermaflowId,
    RefreshFailed_Data, Refreshing, Refusal, Report_Data, RequestId,
};
use translator_contract::{
    CLASSIC_STOCK_LIMITS, ConfiguredSocket, Dialing, FirstAnswer, TRANSLATOR,
};

use crate::index::{By, Chosen, Flows, Heard, Indexing, Tabling, Turned};
use crate::launch::Launching;
use crate::matrix::{Begun, Due, Moment, Row};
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
    /// been answered. What its hook had left is heeded once: who told it may have ended
    /// before the answer came.
    fn report(&self, flow: &FlowId, left: Option<Left>, report: Report_Data)
    -> Result<(), Refusal>;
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
                if let (Delivered::Task(task), Some(from)) = (&letter, from) {
                    rows[from].due_vector.push(Due {
                        request_id: id.clone(),
                        moment: Moment::after(&task.minutes),
                        string: task.string.clone(),
                    });
                }
                if letter.replies() {
                    let asked = if withdraws { Some(to) } else { from };
                    let open = asked.and_then(|asked| {
                        let mut open = rows[asked].permaflow.asked(&id)?;
                        Some((asked, open.address()?.clone(), open))
                    });
                    let (asked, asker, open) = open.ok_or(Refusal::NotOpen(id.clone()))?;
                    let at = rows[to].permaflow.address_option.as_ref();
                    if Some(&asker) != if withdraws { Some(&address) } else { at } {
                        return Err(Refusal::AskedBy(asker));
                    }
                    if letter.answers(&open) {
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

    fn report(
        &self,
        flow: &FlowId,
        left: Option<Left>,
        report: Report_Data,
    ) -> Result<(), Refusal> {
        let settings = self.settings();
        let is_returned = matches!(report.event, Event::Returned(_));
        let is_unopened = !is_returned && self.is_unopened(flow);
        let is_unbegun = is_unopened && matches!(report.event, Event::Prompted(_));
        let (id, runs) = {
            let mut all = self.heard();
            let heard = all.entry(flow.clone()).or_default();
            if left.is_some() && heard.left == left {
                let waits = |letter: &Delivered| heard.waits.contains(letter.id());
                return match &report.event {
                    Event::Prompted(given) if given.iter().any(waits) => Err(Refusal::Unbegun),
                    _ => Ok(()),
                };
            }
            let (id, runs) = self.change_with(|rows| {
                let (new, place) = (rows.request_id(), rows.place(By::AnyFlow(flow))?);
                if left.is_some() {
                    heard.left = left;
                }
                let row = &mut rows[place].permaflow;
                let ids = |row: &mut Permaflow, waits: &[RequestId]| -> Vec<RequestId> {
                    let turn = row.flow(flow).into_iter().flat_map(|flow| &flow.turn.0);
                    let turn = turn.map(|letter| letter.id());
                    turn.chain(waits).cloned().collect()
                };
                match report.event {
                    Event::Prompted(given) if is_unopened => {
                        let waits = given.iter().map(|letter| letter.id().clone());
                        heard.waits.extend(waits);
                        row.untaken(given);
                        if !replace(&mut heard.turning, true) {
                            heard.began = ids(row, &heard.waits);
                        }
                    }
                    Event::Prompted(given) => {
                        let given = row.prompted(flow, given);
                        if !replace(&mut heard.turning, true) {
                            heard.began = ids(row, &heard.waits);
                        }
                        heard.prompts += 1;
                        if let Some(giver) = &heard.giver {
                            let _ = giver.send(given);
                        }
                    }
                    Event::Returned(given) => row.untaken(given),
                    Event::Stopped(tokens) => {
                        row.sized(flow, |model| settings.large(&tokens, model), new);
                        let began = take(&mut heard.began);
                        let these = |letter: &Delivered| began.contains(letter.id());
                        let waited = |letter: &Delivered| heard.waits.contains(letter.id());
                        row.regained(flow, |letter| waited(letter) && these(letter));
                        row.over(flow, these, &heard.covered);
                        heard.waits.retain(|id| !began.contains(id));
                        heard.began = ids(row, &heard.waits);
                        heard.turning = !heard.began.is_empty();
                    }
                }
                let runs = row.flow(flow);
                let runs = runs.map(|runs| {
                    if !is_unopened {
                        runs.session_id = report.session_id;
                    }
                    heard.stand(flow)
                });
                Ok(((row.permaflow_id.clone(), runs.is_some()), runs))
            })?;
            if !runs {
                all.remove(flow);
            }
            (id, runs)
        };
        if runs && !is_returned && !is_unopened {
            self.watch(&id, flow);
        }
        self.tended(id);
        match is_unbegun {
            true => Err(Refusal::Unbegun),
            false => Ok(()),
        }
    }
}

pub trait Tending {
    /// Tends a permaflow, with nobody waiting for it.
    fn tended(&self, id: PermaflowId);

    /// Does what there is to do for a permaflow: the refresh that is due once
    /// its flow rests, a OneShot taken down once its work is done, or what
    /// waits put in its flow.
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

    /// Those of these whose harness is there. Each that runs has in its row the pane that
    /// it has there.
    fn there<'a>(
        &self,
        flows: impl IntoIterator<Item = &'a Current>,
    ) -> Result<Vec<FlowId>, Refusal>;

    /// Whether each of these is there, but for those whose harness does not say: each
    /// harness is asked by itself, all at once.
    fn seen<'a>(&self, flows: impl IntoIterator<Item = &'a Current>) -> HashMap<FlowId, bool>;

    /// Whether this flow's harness is another than it was opened in, and it is not
    /// opened there yet.
    fn is_unopened(&self, flow: &FlowId) -> bool;

    fn in_turn(&self, flow: &FlowId) -> bool;

    /// Waits for the end of this flow's turn, and tends its permaflow then.
    fn watch(&self, id: &PermaflowId, flow: &FlowId);

    /// Has the translator do this. Where it is not there, it did nothing of it:
    /// it is asked again, until it is.
    fn emit(&self, emission: Emission) -> Result<Outcome, Refusal>;

    /// Has the translator open, close or give a title, and asks it again where it ended
    /// in it: done once more, each is as if done once.
    fn insist(&self, emission: &Emission) -> Result<Outcome, Refusal>;

    /// Waits until a thing that was not done is asked again.
    fn pause(&self);

    /// Has the harness of a permaflow's flow, where one is there, take its address for its
    /// title, with nobody waiting for it: once the living has closed what he has open
    /// there, if anything.
    fn title(&self, id: &PermaflowId);

    /// The same, where that flow was last told another address: so it has the title of
    /// that, unless it was opened since.
    fn entitle(&self, id: &PermaflowId) -> Result<(), Refusal>;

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
        if !self.in_turn(&flow.flow_id) {
            if let Refreshing::Due(using) = &flow.refreshing {
                let missed = self.launch(&row, using).map(drop);
                let missed = missed.or_else(|refusal| self.missed(&row, refusal));
                self.note(&row, Undone::Refreshing(flow.flow_id.clone()), missed);
            } else if let Some(shut) = self.finish(&row, flow).transpose() {
                return self.note(&row, Undone::Closing(flow.pane_id.clone()), shut);
            }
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
            let prompt = Prompt {
                seat,
                reaching: by,
                part_vector: parts,
            };
            loop {
                // Where the translator ended in it, it may have been put in, or not:
                // its harness says so, or it is put in again.
                let answer = match self.emit(Emission::Prompt(prompt.clone())) {
                    Ok(Outcome::Prompting(put)) => Some(put?),
                    _ => None,
                };
                if answer == Some(Put::Received) {
                    let received = Report_Data {
                        session_id: flow.session_id.clone(),
                        event: Event::Prompted(given.clone()),
                    };
                    self.report(&flow.flow_id, None, received)?;
                }
                let end = Instant::now() + settings.beginning();
                let mut has = matches!(answer, Some(Put::Blocked | Put::Gone));
                while !has {
                    let wait = end.saturating_duration_since(Instant::now());
                    let Ok(ids) = told.recv_timeout(wait) else {
                        break;
                    };
                    left.retain(|id| !ids.contains(id));
                    has = left.is_empty();
                }
                match answer {
                    None if !has => {}
                    _ if !has => return Err(Refusal::Unbegun),
                    answer => return Ok(answer.unwrap_or(Put::Submitted)),
                }
            }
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

    fn there<'a>(
        &self,
        flows: impl IntoIterator<Item = &'a Current>,
    ) -> Result<Vec<FlowId>, Refusal> {
        let seats = flows.into_iter().filter_map(|flow| self.seat(flow).ok());
        let seats: Vec<Seat> = seats.collect();
        if seats.is_empty() {
            return Ok(Vec::new());
        }
        let Outcome::Finding(found) = self.emit(Emission::Find(Find(seats.clone())))? else {
            return Err(Refusal::Unobserved(Unobserved::Unanswered));
        };
        let found = found?;
        for seat in found.iter().filter(|seat| !seats.contains(seat)) {
            self.change(|rows| {
                let place = rows.place(By::Flow(&seat.flow_id))?;
                if let Some(flow) = &mut rows[place].permaflow.current_option {
                    flow.pane_id = seat.pane_id.clone();
                }
                Ok(())
            })?;
        }
        Ok(found.into_iter().map(|seat| seat.flow_id).collect())
    }

    fn seen<'a>(&self, flows: impl IntoIterator<Item = &'a Current>) -> HashMap<FlowId, bool> {
        let mut by_harness: HashMap<Target, Vec<&Current>> = HashMap::new();
        for flow in flows {
            if let Ok(record) = self.record(flow) {
                by_harness.entry(record.target).or_default().push(flow);
            }
        }
        let asks = |flows: Vec<&'a Current>| {
            let there = self.there(flows.iter().copied()).ok()?;
            let seen = |flow: &Current| (flow.flow_id.clone(), there.contains(&flow.flow_id));
            Some(flows.into_iter().map(seen).collect::<Vec<_>>())
        };
        scope(|scope| {
            let harnesses = by_harness.into_values();
            let asked = harnesses.map(|flows| scope.spawn(move || asks(flows)));
            let asked: Vec<_> = asked.collect();
            let answers = asked.into_iter().filter_map(|asked| asked.join().ok()?);
            answers.flatten().collect()
        })
    }

    fn is_unopened(&self, flow: &FlowId) -> bool {
        let unopened = self.heard().get(flow).is_some_and(|heard| heard.unopened);
        let current = || self.row(By::AnyFlow(flow)).ok()?.current_option;
        let current = unopened.then(current).flatten();
        let current = current.filter(|current| current.flow_id == *flow);
        current.is_some_and(|current| self.there([&current]).is_ok_and(|there| there.is_empty()))
    }

    fn in_turn(&self, flow: &FlowId) -> bool {
        let heard = self.heard();
        let heard = heard.get(flow);
        heard.is_some_and(|heard| heard.turning || heard.watched)
    }

    fn watch(&self, id: &PermaflowId, flow: &FlowId) {
        {
            let mut heard = self.heard();
            let heard = heard.entry(flow.clone()).or_default();
            if replace(&mut heard.watched, true) {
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
        const TRANSLATOR_BOUNDED: ConfiguredSocket = TRANSLATOR.with_limits(CLASSIC_STOCK_LIMITS);
        loop {
            let answer = TRANSLATOR_BOUNDED.ask_with(&emission, FirstAnswer::Unbounded);
            match answer.map_err(Unobserved::from).flatten() {
                Err(Unobserved::Unsubmitted) => self.pause(),
                outcome => return outcome.map_err(Refusal::Unobserved),
            }
        }
    }

    fn insist(&self, emission: &Emission) -> Result<Outcome, Refusal> {
        loop {
            match self.emit(emission.clone()) {
                Err(Refusal::Unobserved(Unobserved::Unanswered)) => self.pause(),
                outcome => return outcome,
            }
        }
    }

    fn pause(&self) {
        let pause = self.settings().pause.0.unsigned_abs();
        sleep(Duration::from_millis(pause));
    }

    fn title(&self, id: &PermaflowId) {
        let (flows, id) = (self.clone(), id.clone());
        let title = move || {
            loop {
                let hands = flows.hands(&id);
                let row = flows.row(By::Permaflow(&id))?;
                let (Some(flow), Some(address)) = (&row.current_option, &row.address_option) else {
                    return Ok::<_, Refusal>(());
                };
                let seat = flows.seat(flow)?;
                let title = Emission::Title(Title {
                    seat: seat.clone(),
                    address: address.clone(),
                });
                let titled = match flows.insist(&title) {
                    Ok(Outcome::Titling(titled)) => titled,
                    Ok(_) => Err(Refusal::Unobserved(Unobserved::Unanswered)),
                    Err(refusal) => Err(refusal),
                };
                drop(hands);
                if titled != Ok(Put::Blocked) {
                    let undone = Undone::Titling(flow.flow_id.clone());
                    flows.note(&row, undone, titled.map(drop));
                    return Ok(());
                }
                flows.emit(Emission::Rest(Rest(seat)))?;
            }
        };
        spawn(title);
    }

    fn entitle(&self, id: &PermaflowId) -> Result<(), Refusal> {
        let row = self.row(By::Permaflow(id))?;
        if let (Some(flow), Some(address)) = (&row.current_option, &row.address_option)
            && self.misnamed(&flow.flow_id, address)
        {
            self.title(id);
        }
        Ok(())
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
    /// Takes this flow down, where it is of a OneShot, and its work is done:
    /// what is sent there from then on is refused, as Down.
    fn finish(&self, row: &Permaflow, flow: &Current) -> Result<Option<()>, Refusal>;

    /// Puts what waits in the running flow. One whose harness is there no more
    /// is opened again; one the living is asked in is let be until it rests. Who
    /// sent what it will not take is told so.
    fn give_waiting(&self, id: &PermaflowId) -> Result<(), Refusal>;

    /// Waits until a flow's turn is over, with whatever it is given meanwhile:
    /// true, where it was asked for its handover in it, and gave none. A wait that
    /// fails says nothing of the flow: it is asked again.
    fn ended(&self, id: &PermaflowId, flow: &FlowId) -> Result<bool, Refusal>;

    /// Opens the running flow again, whose harness is gone or whose turn was cut as it
    /// had been opened so many times: where it was since, and is there, it is let be.
    /// What was in that turn waits again, also where it does not open yet; and
    /// Curriculum is waited for, which may start later.
    fn again(&self, id: &PermaflowId, flow: &FlowId, opened: u64) -> Result<(), Refusal>;

    /// The flow runs on, and the investigator is told, or the journal where
    /// there is none.
    fn missed(&self, row: &Permaflow, refusal: Refusal) -> Result<(), Refusal>;
}

impl Caring for Flows {
    fn finish(&self, row: &Permaflow, flow: &Current) -> Result<Option<()>, Refusal> {
        let kept = self.settings().previous_flows_kept;
        let finished = self.change(|rows| {
            let place = rows.place(By::Permaflow(&row.permaflow_id))?;
            let finished = !rows.asked_by(&row.address_option) && rows[place].permaflow.finished();
            if finished {
                rows[place].permaflow.end(kept);
            }
            Ok(finished)
        })?;
        finished.then(|| self.shut(flow)).transpose()
    }

    fn give_waiting(&self, id: &PermaflowId) -> Result<(), Refusal> {
        let mut reopened = false;
        loop {
            let row = self.row(By::Permaflow(id))?;
            let flow = row.running()?;
            let ready = |row: &Permaflow| row.ready(self.in_turn(&flow.flow_id));
            let (mut letters, by) = ready(&row);
            if letters.is_empty() {
                return Ok(());
            }
            let mut named = None;
            let put = self.give(flow, || {
                let row = self.row(By::Permaflow(id))?;
                let (letters, by) = ready(&row);
                if by == Reaching::Interrupting
                    && let Some(heard) = self.heard().get_mut(&flow.flow_id)
                {
                    heard.turning = false;
                }
                // With what comes to it next it is told its new address, as it was told the
                // one it had.
                let address = row
                    .address_option
                    .filter(|address| !letters.is_empty() && self.misnamed(&flow.flow_id, address));
                named.clone_from(&address);
                let parts = letters.into_iter().map(Part::Delivered);
                let parts = address.map(Part::Address).into_iter().chain(parts);
                Ok((parts.collect(), by))
            });
            if let (Ok(Put::Submitted | Put::Received), Some(address)) = (&put, &named) {
                self.named(&flow.flow_id, address)?;
            }
            letters.retain_mut(|letter| letter.address().is_some());
            if let Err(refusal @ Refusal::Untaken(_)) = &put
                && !letters.is_empty()
            {
                let untaken = Untaken {
                    delivered_vector: letters,
                    refusal: refusal.clone(),
                };
                return self.pass(id, |row| row.refused(&untaken));
            }
            match put? {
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
        let mut failed = None;
        loop {
            let seen = self
                .heard()
                .get(flow)
                .map(|heard| (heard.prompts, heard.opened));
            let mut row = self.row(By::Permaflow(id))?;
            let Some(there) = row.flow(flow).cloned() else {
                return Ok(false);
            };
            let still =
                self.seat(&there)
                    .and_then(|seat| match self.emit(Emission::Rest(Rest(seat)))? {
                        Outcome::Resting(still) => still,
                        _ => Err(Refusal::Unobserved(Unobserved::Unanswered)),
                    });
            let still = match still {
                Ok(still) => still,
                Err(refusal) => {
                    if failed.as_ref() != Some(&refusal) {
                        self.note(&row, Undone::Watching(flow.clone()), Err(refusal.clone()));
                        failed = Some(refusal);
                    }
                    self.pause();
                    continue;
                }
            };
            // Also where it has begun with more since.
            if let Still::Sized(sized) = &still {
                for untaken in &sized.untaken_vector {
                    self.pass(id, |row| row.refused(untaken))?;
                }
            }
            let mut all = self.heard();
            let Some(heard) = all.get_mut(flow) else {
                return Ok(false);
            };
            let Some((_, opened)) = seen.filter(|(prompts, _)| heard.prompts == *prompts) else {
                continue;
            };
            heard.anew();
            heard.watched = false;
            let taken_up = take(&mut heard.taken_up);
            heard.unopened = match &still {
                Still::Gone => taken_up,
                Still::Cut => true,
                _ => false,
            };
            match &still {
                Still::Gone if !taken_up => return Ok(false),
                Still::Gone | Still::Cut => {
                    drop(all);
                    return self.again(id, flow, opened).map(|()| false);
                }
                Still::Resting | Still::Sized(_) => {}
            }
            return self.change_with(|rows| {
                let (new, place) = (rows.request_id(), rows.place(By::Permaflow(id))?);
                let row = &mut rows[place].permaflow;
                if let Still::Sized(sized) = &still {
                    row.sized(flow, |model| settings.large(&sized.tokens, model), new);
                }
                let missed = row.rested(flow, &heard.covered);
                Ok((missed, Some(heard.stand(flow))))
            });
        }
    }

    fn again(&self, id: &PermaflowId, flow: &FlowId, opened: u64) -> Result<(), Refusal> {
        let mut is_told = false;
        loop {
            let hands = self.hands(id);
            let row = self.row(By::Permaflow(id))?;
            let same = |current: &&Current| current.flow_id == *flow;
            let Some(current) = row.current_option.as_ref().filter(same) else {
                return Ok(());
            };
            let heard = self.heard().get(flow).map(|heard| heard.opened);
            if heard != Some(opened) && !self.there([current])?.is_empty() {
                return Ok(());
            }
            self.anew(id, flow, Permaflow::cut)?;
            let opened = self.reopen(&row).map(drop);
            drop(hands);
            if !matches!(opened, Err(Refusal::CurriculumUnread(_))) {
                return opened;
            }
            if !replace(&mut is_told, true) {
                self.note(&row, Undone::Watching(flow.clone()), opened);
            }
            self.pause();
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
    /// and did not yet, is closed. What was being given then waits as all else
    /// does, until its harness may have said that it has it.
    fn resume(&self) -> Result<(), Refusal>;

    /// Takes up what there is for these flows: the turns that may be under way, and
    /// what waits as they rest; and, after so long, what waits still. One whose
    /// harness is gone is opened again.
    fn take_up(&self, after: Duration, these: impl Fn(&Current) -> bool) -> Vec<FlowId>;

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
                self.begin(Begun {
                    flow_id: flow.flow_id.clone(),
                    address: row.address()?.clone(),
                    model_record: record.clone(),
                })?;
                self.entitle(&row.permaflow_id)?;
            }
        }
        self.take_up(settings.beginning(), |_| true);
        Ok(())
    }

    fn take_up(&self, after: Duration, these: impl Fn(&Current) -> bool) -> Vec<FlowId> {
        let rows = self.rows().into_iter().filter_map(|row| {
            let flow = row.permaflow.current_option.filter(&these)?;
            Some((row.permaflow.permaflow_id, flow))
        });
        let (ids, flows): (Vec<_>, Vec<_>) = rows.collect();
        for (id, flow) in ids.iter().zip(&flows) {
            {
                let mut heard = self.heard();
                let heard = heard.entry(flow.flow_id.clone());
                let heard =
                    heard.or_insert_with(|| Heard::taken_up(self.stand(&flow.flow_id).as_ref()));
                (heard.taken_up, heard.unopened) = (true, true);
            }
            self.watch(id, &flow.flow_id);
        }
        let taken = flows.iter().map(|flow| flow.flow_id.clone()).collect();
        let nexus = self.clone();
        spawn(move || {
            // A Nexus that ended as it had one opened again was not told where it is now.
            nexus.seen(&flows);
            sleep(after);
            for id in ids {
                nexus.tended(id);
            }
        });
        taken
    }

    fn harness_up(&self, target: &Target) -> Vec<FlowId> {
        self.take_up(self.settings().beginning(), |flow| {
            self.record(flow)
                .is_ok_and(|record| record.target == *target)
        })
    }
}
