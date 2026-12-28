//! The Flow Nexus's two contracts, answered.

use flow_emission::{Presence, Reaching};
use meta_signal_flow::Settings;
use signal_flow::{
    Address, EditPermaflow_Data, FlowId, Interrupt_Data, Keep_Data, Listing, MatrixFault, Message,
    Output, Permaflow, PermaflowId, Reached, RefreshWith_Data, Refreshing, Refusal, Remind_Data,
    Report_Data, RequestId, Send_Data, SendFlow_Data, SendPermaflow_Data, Sending, StartWith_Data,
    State, Using,
};

use crate::delivery::{Calling, Delivering, Mailing};
use crate::index::{By, Continuing, Flows, Indexing};
use crate::launch::Launching;
use crate::matrix::{Due, Remembering, Row};
use crate::reminder::Reminding;

/// What is asked on the public socket, by one flow or by none.
pub struct Asked {
    pub flows: Flows,
    pub caller: Option<FlowId>,
}

/// What the flow that asks does.
trait Calls {
    fn caller(&self) -> Result<&FlowId, Refusal>;

    /// Sends one message, and gives its id.
    fn one(&self, to: By<'_>, message: &Message, reaching: Reaching) -> Result<RequestId, Refusal>;

    /// Starts the next flow where the running one rests. One in a turn comes
    /// to its end first: the refresh is due.
    fn fresh(&self, address: &Address, using: Using) -> Result<FlowId, Output>;
}

impl Calls for Asked {
    fn caller(&self) -> Result<&FlowId, Refusal> {
        self.caller.as_ref().ok_or(Refusal::NoFlow)
    }

    fn one(&self, to: By<'_>, message: &Message, reaching: Reaching) -> Result<RequestId, Refusal> {
        let mut ids = self
            .flows
            .send(self.caller.as_ref(), to, &[message], reaching)?;
        Ok(ids.remove(0))
    }

    fn fresh(&self, address: &Address, using: Using) -> Result<FlowId, Output> {
        let mut taken = self.flows.taken(By::Address(address))?;
        let (id, current) = (&taken.row.permaflow_id, taken.row.running()?);
        if self.flows.turn(id).launch.try_lock().is_err() {
            return Err(Refusal::Starting(address.clone()).into());
        }
        if !self.flows.ready(current) || self.flows.unread(&taken.row) {
            taken.row.handover(&using)?;
            self.flows
                .change(id, |row| row.refreshing(Refreshing::Due(using)))?;
            let flow = current.flow_id.clone();
            self.flows.watch(&mut taken);
            return Err(Output::RefreshDue(flow));
        }
        let flow = current.flow_id.clone();
        Ok(self.flows.launch(taken, Some(&flow), &using)?)
    }
}

impl signal_flow::Answering for Asked {
    fn mint_permaflow(&self) -> Result<PermaflowId, Output> {
        Ok(self.flows.mint()?)
    }

    fn edit_permaflow(&self, edit: &EditPermaflow_Data) -> Result<PermaflowId, Output> {
        self.flows.edit(&edit.permaflow_id, edit.edit.clone())?;
        Ok(edit.permaflow_id.clone())
    }

    fn send(&self, send: &Send_Data) -> Result<RequestId, Output> {
        Ok(self.one(By::Address(&send.address), &send.message, Reaching::Sending)?)
    }

    fn send_permaflow(&self, send: &SendPermaflow_Data) -> Result<RequestId, Output> {
        Ok(self.one(
            By::Permaflow(&send.permaflow_id),
            &send.message,
            Reaching::Sending,
        )?)
    }

    fn send_flow(&self, send: &SendFlow_Data) -> Result<RequestId, Output> {
        Ok(self.one(By::Flow(&send.flow_id), &send.message, Reaching::Sending)?)
    }

    /// Each address named gets one prompt, with the sendings that name it.
    fn send_several(&self, sendings: &Vec<Sending>) -> Result<Vec<Reached>, Output> {
        let named: Vec<(&Address, &Message)> = sendings
            .iter()
            .flat_map(|sending| match sending {
                Sending::ToOne(one) => vec![(&one.address, &one.message)],
                Sending::ToSeveral(several) => several
                    .address_vector
                    .iter()
                    .map(|address| (address, &several.message))
                    .collect(),
            })
            .collect();
        let mut reached: Vec<Option<Reached>> = vec![None; named.len()];
        while let Some(first) = reached.iter().position(Option::is_none) {
            let address = named[first].0;
            let places: Vec<usize> = (first..named.len())
                .filter(|place| named[*place].0 == address)
                .collect();
            let messages: Vec<&Message> = places.iter().map(|place| named[*place].1).collect();
            let sent = self.flows.send(
                self.caller.as_ref(),
                By::Address(address),
                &messages,
                Reaching::Sending,
            );
            for (turn, place) in places.into_iter().enumerate() {
                reached[place] = Some(match &sent {
                    Ok(ids) => Reached::Sent(ids[turn].clone()),
                    Err(refusal) => refusal.clone().into(),
                });
            }
        }
        Ok(reached.into_iter().flatten().collect())
    }

    fn interrupt(&self, interrupt: &Interrupt_Data) -> Result<RequestId, Output> {
        Ok(self.one(
            By::Address(&interrupt.address),
            &interrupt.message,
            Reaching::Interrupting,
        )?)
    }

    fn remind(&self, remind: &Remind_Data) -> Result<RequestId, Output> {
        self.flows.row(By::Address(&remind.address))?;
        let id = RequestId(self.flows.matrix().unused::<Due>()?);
        self.flows.remind(
            id.clone(),
            remind.address.clone(),
            &remind.minutes,
            remind.string.clone(),
        )?;
        Ok(id)
    }

    fn start(&self, address: &Address) -> Result<FlowId, Output> {
        let taken = self.flows.taken(By::Address(address))?;
        Ok(self.flows.launch(taken, None, &Using::Kept)?)
    }

    fn start_with(&self, start: &StartWith_Data) -> Result<FlowId, Output> {
        let taken = self.flows.taken(By::Address(&start.address))?;
        let using = Using::Once(start.handover_option.clone());
        Ok(self.flows.launch(taken, None, &using)?)
    }

    fn take_down(&self, address: &Address) -> Result<FlowId, Output> {
        Ok(self.flows.end(&self.flows.taken(By::Address(address))?)?)
    }

    fn refresh(&self, address: &Address) -> Result<FlowId, Output> {
        self.fresh(address, Using::Kept)
    }

    fn refresh_with(&self, refresh: &RefreshWith_Data) -> Result<FlowId, Output> {
        self.fresh(
            &refresh.address,
            Using::Once(refresh.handover_option.clone()),
        )
    }

    fn harness_reset(&self, address: &Address) -> Result<FlowId, Output> {
        let mut taken = self.flows.taken(By::Address(address))?;
        if self
            .flows
            .turn(&taken.row.permaflow_id)
            .launch
            .try_lock()
            .is_err()
        {
            return Err(Refusal::Starting(address.clone()).into());
        }
        if self.flows.unread(&taken.row)
            && !matches!(
                self.flows.presence(taken.row.running()?),
                Ok(Presence::Absent)
            )
        {
            return Err(Refusal::Running(address.clone()).into());
        }
        taken.row = self.flows.reopen(&taken)?;
        self.flows.flush(&mut taken);
        if self.flows.waiting(&taken)? {
            self.flows.watch(&mut taken);
        }
        Ok(taken.row.running()?.flow_id.clone())
    }

    fn keep(&self, keep: &Keep_Data) -> Result<(), Output> {
        let caller = self.caller()?;
        let taken = self.flows.taken(By::Address(&keep.address))?;
        if taken.row.running()?.flow_id != *caller {
            return Err(Refusal::UnknownFlow(caller.clone()).into());
        }
        self.flows.change(&taken.row.permaflow_id, |row| {
            row.keep(keep.handover.clone())
        })?;
        Ok(())
    }

    fn read(&self, address: &Address) -> Result<Permaflow, Output> {
        let taken = self.flows.taken(By::Address(address))?;
        let mut row = taken.row;
        let mailbox = self.flows.matrix().mailbox(&row.permaflow_id)?;
        for value in mailbox
            .letter_vector
            .iter()
            .flat_map(|letter| &letter.delivered_vector)
            .chain(mailbox.offered_vector.iter().map(|offer| &offer.delivered))
        {
            if !row.pending.0.contains(value) {
                row.pending.0.push(value.clone());
            }
        }
        Ok(row)
    }

    fn metaflows(&self) -> Result<Vec<Address>, Output> {
        let rows = self.flows.matrix().every::<Row>()?;
        Ok(rows
            .into_iter()
            .filter_map(|Row(row)| row.address_option)
            .collect())
    }

    fn metaflows_with_ids(&self) -> Result<Vec<Listing>, Output> {
        let rows = self.flows.matrix().every::<Row>()?;
        Ok(rows
            .into_iter()
            .filter_map(|Row(row)| {
                Some(Listing {
                    address: row.address_option?,
                    state: match row.current_option {
                        Some(current) => State::Awake(current.flow_id),
                        None => State::Asleep,
                    },
                })
            })
            .collect())
    }

    /// Record the native evidence before acknowledging it. Waiting on the
    /// terminal must not block the hook that the terminal is waiting for.
    fn report(&self, report: &Report_Data) -> Result<FlowId, Output> {
        let caller = self.caller()?.clone();
        let row = self.flows.reporter(&caller)?;
        self.flows
            .report(&row.permaflow_id, &caller, report.clone())?;
        Ok(caller)
    }
}

/// What a person sets.
impl meta_signal_flow::Answering for Flows {
    fn configure(&self, settings: &Settings) -> Result<(), meta_signal_flow::Output> {
        self.set(settings)
            .map_err(|_| Refusal::MatrixFault(MatrixFault::Unwritten).refused())
    }

    fn read_settings(&self) -> Result<Settings, meta_signal_flow::Output> {
        Ok(self.settings())
    }

    fn renew(&self, address: &Address) -> Result<FlowId, meta_signal_flow::Output> {
        self.replacement(address, &Using::Kept)
            .map_err(Refused::refused)
    }

    fn renew_with(
        &self,
        renew: &meta_signal_flow::RenewWith_Data,
    ) -> Result<FlowId, meta_signal_flow::Output> {
        let using = Using::Once(renew.handover_option.clone());
        self.replacement(&renew.address, &using)
            .map_err(Refused::refused)
    }
}

trait Renewing {
    /// Starts the next flow at once, also where the running one is in a turn.
    fn replacement(&self, address: &Address, using: &Using) -> Result<FlowId, Refusal>;
}

impl Renewing for Flows {
    fn replacement(&self, address: &Address, using: &Using) -> Result<FlowId, Refusal> {
        let taken = self.taken(By::Address(address))?;
        if self.unread(&taken.row) {
            return Err(Refusal::Running(address.clone()));
        }
        let after = taken.row.flow().cloned();
        self.launch(taken, after.as_ref(), using)
    }
}

/// A refusal, as the meta contract answers it.
trait Refused {
    fn refused(self) -> meta_signal_flow::Output;
}

impl Refused for Refusal {
    fn refused(self) -> meta_signal_flow::Output {
        match self {
            Self::NoHandover => meta_signal_flow::Output::NoHandover,
            Self::NoHandoverFile(path) => meta_signal_flow::Output::NoHandoverFile(path),
            refusal => meta_signal_flow::Output::Refused(refusal),
        }
    }
}
