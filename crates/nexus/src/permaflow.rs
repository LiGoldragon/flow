//! A permaflow, through its flows: what its row becomes as they go by.

use std::mem::take;

use flow_emission::{Opened, Reaching, Untaken};
use meta_signal_flow::PreviousFlowsKept;
use signal_flow::{
    Address, Continuity, Current, Delivered, Delivered_Living_Data, Delivered_Task_Data, FlowId,
    Handover, Message, Model, Next, Permaflow, PreviousFlow, Refreshing, Refusal, Refused_Data,
    Reply, RequestId, Said, Using,
};

pub trait Continuing {
    fn address(&self) -> Result<&Address, Refusal>;

    /// The running flow.
    fn running(&self) -> Result<&Current, Refusal>;

    /// The flow of this name, where it runs or is to follow.
    fn flow(&mut self, id: &FlowId) -> Option<&mut Current>;

    /// The handover the next flow is given, where it is to have one.
    fn handover(&self, using: &Using) -> Result<Option<Handover>, Refusal>;

    /// Each of its lists of what was sent.
    fn lists(&mut self) -> impl Iterator<Item = &mut Vec<Delivered>>;

    /// What is to be put in the running flow now, as one prompt, and how. While
    /// it writes its handover, or a refresh is due, what waits is for the next.
    fn ready(&self, in_turn: bool) -> (Vec<Delivered>, Reaching);

    /// A flow of it has a prompt that gives this: gives the ids of it. What the
    /// living typed in a flow that is no more waits for the one after it. What
    /// is asked and is here no more was withdrawn.
    fn prompted(&mut self, flow: &FlowId, given: Vec<Delivered>) -> Vec<RequestId>;

    /// Its harness began with this, and no model is given it: what the living typed
    /// of it waits, and all else is here.
    fn untaken(&mut self, given: Vec<Delivered>);

    /// These wait, and were of a turn of this flow: they are of it again.
    fn regained(&mut self, flow: &FlowId, these: impl Fn(&Delivered) -> bool);

    /// The running flow is asked for its handover once, where it is large for
    /// its model, and is not refreshed by hand alone.
    fn sized(&mut self, flow: &FlowId, large: impl Fn(&Model) -> bool, id: RequestId);

    /// It is a OneShot, and its running flow has nothing left to do.
    fn finished(&self) -> bool;

    /// These, of what the running flow was given, are of a turn that is over.
    /// What its handover covers is held no more, but for what is asked.
    fn over(&mut self, flow: &FlowId, these: impl Fn(&Delivered) -> bool, covered: &[RequestId]);

    /// The running flow's turn is over: true, where it was asked for its
    /// handover in it, and gave none.
    fn rested(&mut self, flow: &FlowId, covered: &[RequestId]) -> bool;

    /// The running flow gives its handover, in the place of the one before. It
    /// covers the turns that are over, and what this one began with: what is
    /// put into this one may still be before the model as it writes.
    fn keep(&mut self, handover: Handover);

    /// What is asked of it under this id, and is open.
    fn asked(&mut self, id: &RequestId) -> Option<Delivered>;

    /// That is open no more: true, where it still waited.
    fn close(&mut self, id: &RequestId) -> bool;

    /// The running flow is no more: what was of its turn waits again. What was
    /// for it alone, and it was not given, is refused: gives who is told so.
    fn end(&mut self, kept: PreviousFlowsKept) -> Vec<(Address, Delivered)>;

    /// The next flow runs in the place of the running one, which ends. What it
    /// was not told of waits for it.
    fn follow(&mut self, told: &[Delivered], kept: PreviousFlowsKept) -> Vec<(Address, Delivered)>;

    /// The running flow's turn was cut: what was in it waits again.
    fn cut(&mut self);

    /// The running flow's harness is opened again: its turn was cut.
    fn again(&mut self, opened: Opened);

    /// Its harness would not take these: it has them no more. Gives who is told
    /// so.
    fn refused(&mut self, untaken: &Untaken) -> Vec<(Address, Delivered)>;
}

/// What is delivered, whatever it is.
pub trait Lettered {
    fn id(&self) -> &RequestId;

    /// Whom it is from, or about.
    fn address(&mut self) -> Option<&mut Address>;

    /// It is open until it is answered.
    fn asks(&self) -> bool;

    /// It names what it is to.
    fn replies(&self) -> bool;

    /// It is the reply that closes that one.
    fn answers(&self, asked: &Self) -> bool;

    /// It is that one, though its harness may have changed a letter of it.
    fn is(&self, other: &Self) -> bool;

    fn requests_handover(&self) -> bool;

    /// That it is refused, and who is told so.
    fn refused(self, refusal: &Refusal) -> Option<(Address, Self)>
    where
        Self: Sized;
}

impl Lettered for Delivered {
    fn id(&self) -> &RequestId {
        match self {
            Self::Order(said)
            | Self::Question(said)
            | Self::Result(said)
            | Self::Notice(said)
            | Self::Done(said)
            | Self::Withdrawal(said) => &said.request_id,
            Self::Living(living) => &living.request_id,
            Self::Task(task) => &task.request_id,
            Self::Reminder(reminder) => &reminder.request_id,
            Self::HandoverRequest(id) => id,
            Self::RefreshFailed(failed) => &failed.request_id,
            Self::Refused(refused) => &refused.request_id,
            Self::Typed(typed) => &typed.request_id,
        }
    }

    fn address(&mut self) -> Option<&mut Address> {
        match self {
            Self::Order(said)
            | Self::Question(said)
            | Self::Result(said)
            | Self::Notice(said)
            | Self::Done(said)
            | Self::Withdrawal(said) => Some(&mut said.address),
            Self::Living(living) => Some(&mut living.address),
            Self::Task(task) => Some(&mut task.address),
            Self::RefreshFailed(failed) => Some(&mut failed.address),
            Self::Reminder(_) | Self::HandoverRequest(_) | Self::Refused(_) | Self::Typed(_) => {
                None
            }
        }
    }

    fn asks(&self) -> bool {
        matches!(self, Self::Question(_) | Self::Task(_))
    }

    fn replies(&self) -> bool {
        matches!(self, Self::Result(_) | Self::Done(_) | Self::Withdrawal(_))
    }

    fn answers(&self, asked: &Self) -> bool {
        matches!(
            (self, asked),
            (Self::Result(_), Self::Question(_))
                | (Self::Done(_), Self::Task(_))
                | (Self::Withdrawal(_), Self::Question(_) | Self::Task(_))
        )
    }

    fn is(&self, other: &Self) -> bool {
        std::mem::discriminant(self) == std::mem::discriminant(other) && self.id() == other.id()
    }

    fn requests_handover(&self) -> bool {
        matches!(self, Self::HandoverRequest(_))
    }

    fn refused(mut self, refusal: &Refusal) -> Option<(Address, Self)> {
        let refused = Self::Refused(Refused_Data {
            request_id: self.id().clone(),
            refusal: refusal.clone(),
        });
        Some((self.address()?.clone(), refused))
    }
}

impl Continuing for Permaflow {
    fn address(&self) -> Result<&Address, Refusal> {
        self.address_option
            .as_ref()
            .ok_or_else(|| Refusal::NoAddress(self.permaflow_id.clone()))
    }

    fn running(&self) -> Result<&Current, Refusal> {
        let down = Refusal::Down(self.address()?.clone());
        self.current_option.as_ref().ok_or(down)
    }

    fn flow(&mut self, id: &FlowId) -> Option<&mut Current> {
        let next = self.next_option.iter_mut().map(|Next(next)| next);
        let mut flows = self.current_option.iter_mut().chain(next);
        flows.find(|flow| flow.flow_id == *id)
    }

    fn handover(&self, using: &Using) -> Result<Option<Handover>, Refusal> {
        if let Using::Once(handover) = using {
            return Ok(handover.clone());
        }
        let previous = self.previous_flows.0.first();
        let kept = match &self.current_option {
            Some(_) => self.handover_option.clone(),
            None => previous.and_then(|previous| previous.handover_option.clone()),
        };
        kept.ok_or(Refusal::NoHandover).map(Some)
    }

    fn lists(&mut self) -> impl Iterator<Item = &mut Vec<Delivered>> {
        let next = self.next_option.iter_mut().map(|Next(next)| next);
        let flows = self.current_option.iter_mut().chain(next);
        let of_flows =
            flows.flat_map(|flow| [&mut flow.turn.0, &mut flow.urgent.0, &mut flow.alone.0]);
        let own = [&mut self.waiting.0, &mut self.pending.0];
        own.into_iter().chain(of_flows)
    }

    fn ready(&self, in_turn: bool) -> (Vec<Delivered>, Reaching) {
        let Some(flow) = &self.current_option else {
            return (Vec::new(), Reaching::Sending);
        };
        if !flow.urgent.0.is_empty() {
            return (flow.urgent.0.clone(), Reaching::Interrupting);
        }
        let held = match flow.refreshing {
            Refreshing::Asked => in_turn,
            Refreshing::Due(_) => true,
            Refreshing::Unasked | Refreshing::Missed => false,
        };
        let waiting = self.waiting.0.iter().filter(|_| !held);
        let ready = flow.alone.0.iter().chain(waiting);
        (ready.cloned().collect(), Reaching::Sending)
    }

    fn prompted(&mut self, flow: &FlowId, given: Vec<Delivered>) -> Vec<RequestId> {
        let ids = given.iter().map(|letter| letter.id().clone()).collect();
        if self.flow(flow).is_none() {
            self.untaken(given);
            return ids;
        }
        let mut turn = Vec::new();
        for letter in given {
            // The id he typed under is not known to be of that alone: only of
            // what waits does it tell which it is.
            let waits = self.waiting.0.iter().any(|held| held.is(&letter));
            let is_new = matches!(letter, Delivered::Typed(_)) && !waits;
            let is_it = |held: &Delivered| held.is(&letter) && (!is_new || *held == letter);
            let held = self.lists().find_map(|letters| {
                let place = letters.iter().position(is_it)?;
                Some(letters.remove(place))
            });
            turn.extend(held.or_else(|| Some(letter).filter(|letter| !letter.asks())));
        }
        if let Some(running) = self.flow(flow) {
            running.turn.0.append(&mut turn);
        }
        ids
    }

    fn untaken(&mut self, given: Vec<Delivered>) {
        for letter in given {
            let waits = self.waiting.0.iter().any(|held| held.is(&letter));
            let is_new = matches!(letter, Delivered::Typed(_)) && !waits;
            if is_new && !self.lists().flatten().any(|held| *held == letter) {
                self.waiting.0.push(letter);
            }
        }
    }

    fn regained(&mut self, flow: &FlowId, these: impl Fn(&Delivered) -> bool) {
        let regained = self.waiting.0.extract_if(.., |letter| these(letter));
        let regained: Vec<_> = regained.collect();
        if let Some(running) = self.flow(flow) {
            running.turn.0.extend(regained);
        }
    }

    fn sized(&mut self, flow: &FlowId, large: impl Fn(&Model) -> bool, id: RequestId) {
        if let Some(running) = &mut self.current_option
            && running.flow_id == *flow
            && running.refreshing == Refreshing::Unasked
            && self.configuration.continuity != Continuity::Manual
            && large(&running.model)
        {
            running.refreshing = Refreshing::Asked;
            running.alone.0.push(Delivered::HandoverRequest(id));
        }
    }

    fn finished(&self) -> bool {
        let Some(flow) = &self.current_option else {
            return false;
        };
        let given = [&flow.turn.0, &flow.urgent.0, &flow.alone.0, &self.waiting.0];
        self.configuration.continuity == Continuity::OneShot
            && given.into_iter().flatten().all(Lettered::requests_handover)
            && !self.pending.0.iter().any(Lettered::asks)
    }

    fn over(&mut self, flow: &FlowId, these: impl Fn(&Delivered) -> bool, covered: &[RequestId]) {
        let running = self.current_option.as_mut();
        if let Some(running) = running.filter(|running| running.flow_id == *flow) {
            let over = running.turn.0.extract_if(.., |letter| these(letter));
            let told = |letter: &Delivered| letter.asks() || !covered.contains(letter.id());
            self.pending.0.extend(over.filter(told));
        }
        let kept = self.handover_option.is_some();
        self.pending
            .0
            .retain(|letter| letter.asks() || kept && !letter.requests_handover());
    }

    fn rested(&mut self, flow: &FlowId, covered: &[RequestId]) -> bool {
        self.over(flow, |_| true, covered);
        self.current_option.as_ref().is_some_and(|running| {
            running.flow_id == *flow
                && running.refreshing == Refreshing::Asked
                && !running.alone.0.iter().any(Lettered::requests_handover)
        })
    }

    fn keep(&mut self, handover: Handover) {
        self.handover_option = Some(handover);
        self.pending.0.retain(Lettered::asks);
        if let Some(flow) = &mut self.current_option {
            flow.alone.0.retain(|letter| !letter.requests_handover());
            if let Refreshing::Asked | Refreshing::Missed = flow.refreshing {
                flow.refreshing = Refreshing::Due(Using::Kept);
            }
        }
    }

    fn asked(&mut self, id: &RequestId) -> Option<Delivered> {
        let mut letters = self.lists().flatten();
        letters
            .find(|letter| letter.asks() && letter.id() == id)
            .cloned()
    }

    fn close(&mut self, id: &RequestId) -> bool {
        let open = |letter: &Delivered| letter.asks() && letter.id() == id;
        let waited = self.waiting.0.iter().any(open);
        for letters in self.lists() {
            letters.retain(|letter| !open(letter));
        }
        waited
    }

    fn end(&mut self, kept: PreviousFlowsKept) -> Vec<(Address, Delivered)> {
        let Some(flow) = self.current_option.take() else {
            return Vec::new();
        };
        let cut = flow.turn.0.into_iter().chain(flow.urgent.0);
        let cut = cut.filter(|letter| !letter.requests_handover());
        self.waiting.0.splice(0..0, cut);
        let refusal = Refusal::UnknownFlow(flow.flow_id.clone());
        let refused = flow.alone.0.into_iter();
        let refused = refused.filter_map(|letter| letter.refused(&refusal));
        let refused = refused.collect();
        let previous = &mut self.previous_flows.0;
        previous.insert(
            0,
            PreviousFlow {
                flow_id: flow.flow_id,
                handover_option: self.handover_option.take(),
            },
        );
        previous.truncate(usize::try_from(kept.0).unwrap_or_default());
        refused
    }

    fn follow(&mut self, told: &[Delivered], kept: PreviousFlowsKept) -> Vec<(Address, Delivered)> {
        let refused = self.end(kept);
        let (told, untold) = take(&mut self.pending.0)
            .into_iter()
            .partition(|letter| told.iter().any(|told| told.is(letter)));
        self.pending.0 = told;
        self.waiting.0.splice(0..0, untold);
        self.current_option = self.next_option.take().map(|Next(next)| next);
        refused
    }

    fn cut(&mut self) {
        if let Some(flow) = &mut self.current_option {
            let cut = take(&mut flow.turn.0).into_iter();
            let (asked, cut): (Vec<_>, Vec<_>) = cut.partition(Lettered::requests_handover);
            flow.alone.0.extend(asked);
            self.waiting.0.splice(0..0, cut);
        }
    }

    fn again(&mut self, opened: Opened) {
        self.cut();
        if let Some(flow) = &mut self.current_option {
            (flow.session_id, flow.pane_id) = (opened.session_id, opened.pane_id);
        }
    }

    fn refused(&mut self, untaken: &Untaken) -> Vec<(Address, Delivered)> {
        let these = |held: &mut Delivered| untaken.delivered_vector.iter().any(|it| it.is(held));
        let lists = self.lists();
        let refused = lists.flat_map(|letters| letters.extract_if(.., these));
        refused
            .filter_map(|letter| letter.refused(&untaken.refusal))
            .collect()
    }
}

/// A message, once it has a sender and an id: a fresh one, or that of what it
/// is to.
pub trait Sent {
    fn delivered(&self, address: &Address, fresh: impl FnOnce() -> RequestId) -> Delivered;
}

impl Sent for Message {
    fn delivered(&self, address: &Address, fresh: impl FnOnce() -> RequestId) -> Delivered {
        let said = |id: RequestId, string: &String| Said {
            address: address.clone(),
            request_id: id,
            string: string.clone(),
        };
        let reply = |reply: &Reply| said(reply.request_id.clone(), &reply.string);
        match self {
            Self::Order(string) => Delivered::Order(said(fresh(), string)),
            Self::Question(string) => Delivered::Question(said(fresh(), string)),
            Self::Notice(string) => Delivered::Notice(said(fresh(), string)),
            Self::Result(result) => Delivered::Result(reply(result)),
            Self::Done(done) => Delivered::Done(reply(done)),
            Self::Withdrawal(withdrawal) => Delivered::Withdrawal(reply(withdrawal)),
            Self::Living(living) => Delivered::Living(Delivered_Living_Data {
                address: address.clone(),
                request_id: fresh(),
                context: living.context.clone(),
                verbatim: living.verbatim.clone(),
            }),
            Self::Task(task) => Delivered::Task(Delivered_Task_Data {
                address: address.clone(),
                request_id: fresh(),
                minutes: task.minutes,
                string: task.string.clone(),
            }),
        }
    }
}
