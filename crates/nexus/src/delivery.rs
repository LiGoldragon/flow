//! What reaches a flow, and what its harness reports of it.

use flow_emission::{Close, Emission, Ending, Interrupt, Look, Outcome, Part, Prompt};
use meta_signal_flow::Settings;
use nexus::Unobserved;
use nexus_serving::Emitting;
use signal_flow::{
    Current, Delivered, Event, FlowId, HandoverState, Message, PermaflowId, Refusal, RequestId,
};
use tokio::sync::MutexGuard;

use crate::index::{By, Chosen, Continuing, Flows, Indexing, Sent};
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
        reaching: Reaching,
    ) -> Result<Vec<RequestId>, Refusal>;

    /// A request is open no more: the permaflow asked is not given it again,
    /// and nobody is reminded of it.
    fn forget(&self, asked: &PermaflowId, request: &RequestId) -> Result<(), Refusal>;

    /// Puts what is delivered to the running flow, and in what is pending.
    fn deliver(
        &self,
        to: By<'_>,
        delivered: Vec<Delivered>,
        reaching: Reaching,
    ) -> Result<(), Refusal>;

    /// Asks the running flow for its handover.
    fn ask_handover(&self, to: By<'_>) -> Result<FlowId, Refusal>;

    /// Records the running flow as ended where its harness is there no more, as
    /// after a restart of the machine.
    fn look(&self, to: By<'_>) -> Result<(), Refusal>;

    /// Does what follows from what a flow's harness reports.
    fn report(&self, flow: &FlowId, event: &Event) -> Result<(), Refusal>;

    /// Takes the running flow down.
    fn take_down(&self, to: By<'_>) -> Result<FlowId, Refusal>;
}

/// The calls on a flow's pane.
pub trait Calling {
    fn emit(&self, emission: Emission) -> Result<Outcome, Refusal>;

    /// Makes a call that only ends: false where the pane is there no more.
    fn made(&self, emission: Emission) -> Result<bool, Refusal>;

    fn close(&self, settings: &Settings, flow: &Current) -> Result<(), Refusal>;

    /// Prompts the running flow, which is recorded as ended where its pane is
    /// there no more. The permaflow's delivery is held meanwhile.
    fn prompt(
        &self,
        to: By<'_>,
        held: &MutexGuard<'_, ()>,
        parts: Vec<Part>,
        reaching: Reaching,
    ) -> Result<FlowId, Refusal>;

    /// Records the running flow as ended, and closes its pane.
    fn end(
        &self,
        id: &PermaflowId,
        held: &MutexGuard<'_, ()>,
        settings: &Settings,
        flow: &Current,
    ) -> Result<(), Refusal>;
}

impl Delivering for Flows {
    fn send(
        &self,
        sender: Option<&FlowId>,
        to: By<'_>,
        messages: &[&Message],
        reaching: Reaching,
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
        self.deliver(to, delivered.clone(), reaching)?;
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

    fn deliver(
        &self,
        to: By<'_>,
        delivered: Vec<Delivered>,
        reaching: Reaching,
    ) -> Result<(), Refusal> {
        let id = self.row(to)?.permaflow_id;
        let turn = self.turn(&id);
        let held = turn.delivery.blocking_lock();
        let parts = delivered.iter().cloned().map(Part::Delivered).collect();
        self.prompt(to, &held, parts, reaching)?;
        self.change(&id, |row| row.pending.0.extend(delivered))
    }

    fn ask_handover(&self, to: By<'_>) -> Result<FlowId, Refusal> {
        let id = self.row(to)?.permaflow_id;
        let turn = self.turn(&id);
        let held = turn.delivery.blocking_lock();
        let request = self.settings()?.handover_request;
        self.change(&id, |row| {
            if let Some(current) = &mut row.current_option {
                current.handover_state = HandoverState::Asked;
            }
        })?;
        self.prompt(
            to,
            &held,
            vec![Part::HandoverRequest(request)],
            Reaching::Sending,
        )
    }

    fn look(&self, to: By<'_>) -> Result<(), Refusal> {
        let turn = self.turn(&self.row(to)?.permaflow_id);
        let held = turn.delivery.blocking_lock();
        let row = self.row(to)?;
        let settings = self.settings()?;
        if let Some(current) = &row.current_option
            && !self.made(Emission::Look(Look {
                herdr: settings.herdr.clone(),
                pane_id: current.pane_id.clone(),
            }))?
        {
            self.end(&row.permaflow_id, &held, &settings, current)?;
        }
        Ok(())
    }

    fn report(&self, flow: &FlowId, event: &Event) -> Result<(), Refusal> {
        let to = By::Flow(flow);
        let row = self.row(to)?;
        let Event::Rested(tokens) = event else {
            return self.take_down(to).map(drop);
        };
        if row
            .current_option
            .as_ref()
            .is_some_and(|current| current.handover_state == HandoverState::Given)
        {
            return self.launch(&row.permaflow_id, Some(flow)).map(drop);
        }
        self.change(&row.permaflow_id, Continuing::settle)?;
        if *tokens >= self.settings()?.chosen(&row)?.0.refresh_size.0 {
            self.ask_handover(to)?;
        }
        Ok(())
    }

    fn take_down(&self, to: By<'_>) -> Result<FlowId, Refusal> {
        let turn = self.turn(&self.row(to)?.permaflow_id);
        let held = turn.delivery.blocking_lock();
        let row = self.row(to)?;
        let Some(current) = &row.current_option else {
            return Err(Refusal::Down(row.address()?.clone()));
        };
        self.end(&row.permaflow_id, &held, &self.settings()?, current)?;
        Ok(current.flow.flow_id.clone())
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
            | Outcome::Looking(ending)
            | Outcome::Prompting(ending)
            | Outcome::Interrupting(ending)
            | Outcome::Closing(ending) => match ending {
                Ending::Made => Ok(true),
                Ending::Gone => Ok(false),
                Ending::Refused(said) => Err(Refusal::Herdr(said)),
            },
            Outcome::Opening(_) => Err(Refusal::Unobserved(Unobserved::Unanswered)),
        }
    }

    fn close(&self, settings: &Settings, flow: &Current) -> Result<(), Refusal> {
        self.made(Emission::Close(Close {
            herdr: settings.herdr.clone(),
            pane_id: flow.pane_id.clone(),
            directory: settings.directory.clone(),
            flow_id: flow.flow.flow_id.clone(),
        }))
        .map(drop)
    }

    fn prompt(
        &self,
        to: By<'_>,
        held: &MutexGuard<'_, ()>,
        parts: Vec<Part>,
        reaching: Reaching,
    ) -> Result<FlowId, Refusal> {
        let row = self.row(to)?;
        let address = row.address()?;
        let settings = self.settings()?;
        let Some(current) = &row.current_option else {
            return Err(Refusal::Down(address.clone()));
        };
        let interrupted = reaching == Reaching::Sending
            || self.made(Emission::Interrupt(Interrupt {
                herdr: settings.herdr.clone(),
                pane_id: current.pane_id.clone(),
                keys: settings.chosen(&row)?.1.keys.clone(),
            }))?;
        let prompted = interrupted
            && self.made(Emission::Prompt(Prompt {
                herdr: settings.herdr.clone(),
                pane_id: current.pane_id.clone(),
                part_vector: parts,
            }))?;
        if prompted {
            return Ok(current.flow.flow_id.clone());
        }
        self.end(&row.permaflow_id, held, &settings, current)?;
        Err(Refusal::Down(address.clone()))
    }

    fn end(
        &self,
        id: &PermaflowId,
        _held: &MutexGuard<'_, ()>,
        settings: &Settings,
        flow: &Current,
    ) -> Result<(), Refusal> {
        self.change(id, |row| row.end(&settings.previous_flows_kept))?;
        self.close(settings, flow)
    }
}
