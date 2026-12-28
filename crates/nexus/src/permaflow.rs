//! A permaflow, through its flows: what its row becomes as they go by.

use std::mem::take;

use flow_emission::Opened;
use meta_signal_flow::PreviousFlowsKept;
use signal_flow::{
    Address, Current, Delivered, Delivered_Living_Data, Delivered_Task_Data, FlowId, Handover,
    Message, Model, Next, Permaflow, PreviousFlow, Refreshing, Refusal, RequestId, Said,
    Typed_Data, Using, Whose,
};

pub trait Continuing {
    fn address(&self) -> Result<&Address, Refusal>;

    /// The running flow.
    fn running(&self) -> Result<&Current, Refusal>;

    /// The flow of this name, where it runs or is to follow.
    fn flow(&mut self, id: &FlowId) -> Option<&mut Current>;

    /// The handover the next flow is given, where it is to have one.
    fn handover(&self, using: &Using) -> Result<Option<Handover>, Refusal>;

    /// Everything it holds that was sent.
    fn letters(&self) -> impl Iterator<Item = &Delivered>;

    /// What waits is not for the running flow, but for the one that follows.
    fn held(&self) -> bool;

    /// A flow of it has this prompt: gives the ids of what was in it. What the
    /// living typed in a flow that is no more waits for the one after it. What
    /// is asked and waits no more was withdrawn, or is there already.
    fn prompted(&mut self, flow: &FlowId, whose: Whose, id: RequestId) -> Vec<RequestId>;

    /// The running flow is asked for its handover once, where it is large for
    /// its model.
    fn sized(&mut self, flow: &FlowId, large: impl Fn(&Model) -> bool, id: RequestId);

    /// These, of what the running flow was given, are of a turn that is over.
    fn over(&mut self, flow: &FlowId, these: impl Fn(&Delivered) -> bool);

    /// The running flow's turn is over: true, where it was asked for its
    /// handover in it, and gave none.
    fn rested(&mut self, flow: &FlowId) -> bool;

    /// The running flow gives its handover, in the place of the one before. It
    /// covers the turns that are over: what is given in this one may still be
    /// before the model as it writes.
    fn keep(&mut self, handover: Handover);

    /// What this address asked under this id is open no more, or what anyone
    /// asked where it is answered.
    fn close(&mut self, id: &RequestId, asker: Option<&Address>) -> Closed;

    /// The running flow is no more: what was of its turn waits again.
    fn end(&mut self, kept: PreviousFlowsKept);

    /// The next flow runs in the place of the running one. What it was not
    /// told of waits for it.
    fn follow(&mut self, told: &[Delivered], kept: PreviousFlowsKept);

    /// The running flow's harness is opened again: what was of its turn waits
    /// again.
    fn again(&mut self, opened: Opened);
}

/// How a request was closed: it still waited, a flow has it, or it was not
/// there.
#[derive(PartialEq, Eq)]
pub enum Closed {
    Waiting,
    Given,
    Unknown,
}

/// What is delivered, whatever it is.
pub trait Lettered {
    fn id(&self) -> &RequestId;

    /// Whether it is asked, and by whom.
    fn asker(&self) -> Option<&Address>;

    /// It is that one, though its harness may have changed a letter of it.
    fn is(&self, other: &Self) -> bool;

    fn requests_handover(&self) -> bool;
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
            Self::Typed(typed) => &typed.request_id,
        }
    }

    fn asker(&self) -> Option<&Address> {
        match self {
            Self::Question(said) => Some(&said.address),
            Self::Task(task) => Some(&task.address),
            _ => None,
        }
    }

    fn is(&self, other: &Self) -> bool {
        std::mem::discriminant(self) == std::mem::discriminant(other) && self.id() == other.id()
    }

    fn requests_handover(&self) -> bool {
        matches!(self, Self::HandoverRequest(_))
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

    fn letters(&self) -> impl Iterator<Item = &Delivered> {
        let next = self.next_option.iter().map(|Next(next)| next);
        let turns = self.current_option.iter().chain(next);
        let turns = turns.flat_map(|flow| &flow.turn.0);
        self.pending.0.iter().chain(turns).chain(&self.waiting.0)
    }

    fn held(&self) -> bool {
        let refreshing = self.current_option.as_ref().map(|flow| &flow.refreshing);
        match refreshing {
            Some(Refreshing::Due(_)) => true,
            Some(Refreshing::Asked) => !self.waiting.0.iter().any(Lettered::requests_handover),
            _ => false,
        }
    }

    fn prompted(&mut self, flow: &FlowId, whose: Whose, id: RequestId) -> Vec<RequestId> {
        let given = match whose {
            Whose::Own => Vec::new(),
            Whose::Typed(verbatim) => vec![Delivered::Typed(Typed_Data {
                request_id: id,
                verbatim,
            })],
            Whose::Given(letters) => letters,
        };
        let ids = given.iter().map(|letter| letter.id().clone()).collect();
        for letter in given {
            let waited = self.waiting.0.iter().position(|had| had.is(&letter));
            let letter = match waited {
                Some(place) => self.waiting.0.remove(place),
                None if letter.asker().is_some() => continue,
                None if self.letters().any(|had| had.is(&letter)) => continue,
                None => letter,
            };
            match self.flow(flow) {
                Some(running) => running.turn.0.push(letter),
                None => self.waiting.0.push(letter),
            }
        }
        ids
    }

    fn sized(&mut self, flow: &FlowId, large: impl Fn(&Model) -> bool, id: RequestId) {
        if let Some(running) = &mut self.current_option
            && running.flow_id == *flow
            && running.refreshing == Refreshing::Unasked
            && large(&running.model)
        {
            running.refreshing = Refreshing::Asked;
            self.waiting.0.push(Delivered::HandoverRequest(id));
        }
    }

    fn over(&mut self, flow: &FlowId, these: impl Fn(&Delivered) -> bool) {
        let running = self.current_option.as_mut();
        if let Some(running) = running.filter(|running| running.flow_id == *flow) {
            let over = running.turn.0.extract_if(.., |letter| these(letter));
            self.pending.0.extend(over);
        }
        let kept = self.handover_option.is_some();
        self.pending
            .0
            .retain(|letter| letter.asker().is_some() || kept && !letter.requests_handover());
    }

    fn rested(&mut self, flow: &FlowId) -> bool {
        let held = self.held();
        self.over(flow, |_| true);
        let running = self.current_option.as_ref();
        held && running.is_some_and(|running| {
            running.flow_id == *flow && running.refreshing == Refreshing::Asked
        })
    }

    fn keep(&mut self, handover: Handover) {
        self.handover_option = Some(handover);
        self.pending.0.retain(|letter| letter.asker().is_some());
        self.waiting.0.retain(|letter| !letter.requests_handover());
        if let Some(flow) = &mut self.current_option
            && let Refreshing::Asked | Refreshing::Missed = flow.refreshing
        {
            flow.refreshing = Refreshing::Due(Using::Kept);
        }
    }

    fn close(&mut self, id: &RequestId, asker: Option<&Address>) -> Closed {
        let asked = |letter: &Delivered| {
            let by = letter.asker().filter(|_| letter.id() == id);
            by.is_some_and(|by| asker.is_none_or(|asker| asker == by))
        };
        let closed = match (self.waiting.0.iter().any(asked), self.letters().any(asked)) {
            (true, _) => Closed::Waiting,
            (_, true) => Closed::Given,
            _ => Closed::Unknown,
        };
        let turn = self.current_option.as_mut().map(|flow| &mut flow.turn.0);
        let rest = [&mut self.pending.0, &mut self.waiting.0];
        for letters in turn.into_iter().chain(rest) {
            letters.retain(|letter| !asked(letter));
        }
        closed
    }

    fn end(&mut self, kept: PreviousFlowsKept) {
        if let Some(mut flow) = self.current_option.take() {
            self.waiting.0.splice(0..0, take(&mut flow.turn.0));
            self.waiting.0.retain(|letter| !letter.requests_handover());
            let previous = &mut self.previous_flows.0;
            previous.insert(
                0,
                PreviousFlow {
                    flow_id: flow.flow_id,
                    handover_option: self.handover_option.take(),
                },
            );
            previous.truncate(usize::try_from(kept.0).unwrap_or_default());
        }
    }

    fn follow(&mut self, told: &[Delivered], kept: PreviousFlowsKept) {
        self.end(kept);
        let (told, untold) = take(&mut self.pending.0)
            .into_iter()
            .partition(|letter| told.contains(letter));
        self.pending.0 = told;
        self.waiting.0.splice(0..0, untold);
        self.current_option = self.next_option.take().map(|Next(next)| next);
    }

    fn again(&mut self, opened: Opened) {
        if let Some(flow) = &mut self.current_option {
            (flow.session_id, flow.pane_id) = (opened.session_id, opened.pane_id);
            self.waiting.0.splice(0..0, take(&mut flow.turn.0));
        }
    }
}

/// A message, once it has a sender and an id: this one, or that of what it is
/// to.
pub trait Sent {
    fn delivered(&self, address: &Address, id: RequestId) -> Delivered;
}

impl Sent for Message {
    fn delivered(&self, address: &Address, id: RequestId) -> Delivered {
        let said = |id: &RequestId, string: &String| Said {
            address: address.clone(),
            request_id: id.clone(),
            string: string.clone(),
        };
        match self {
            Self::Order(string) => Delivered::Order(said(&id, string)),
            Self::Question(string) => Delivered::Question(said(&id, string)),
            Self::Notice(string) => Delivered::Notice(said(&id, string)),
            Self::Result(reply) => Delivered::Result(said(&reply.request_id, &reply.string)),
            Self::Done(reply) => Delivered::Done(said(&reply.request_id, &reply.string)),
            Self::Withdrawal(reply) => {
                Delivered::Withdrawal(said(&reply.request_id, &reply.string))
            }
            Self::Living(living) => Delivered::Living(Delivered_Living_Data {
                address: address.clone(),
                request_id: id,
                context: living.context.clone(),
                verbatim: living.verbatim.clone(),
            }),
            Self::Task(task) => Delivered::Task(Delivered_Task_Data {
                address: address.clone(),
                request_id: id,
                minutes: task.minutes,
                string: task.string.clone(),
            }),
        }
    }
}
