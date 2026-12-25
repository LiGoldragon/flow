//! The Flow Nexus's two contracts, answered.

use meta_signal_flow::Settings;
use signal_flow::id::Id;
use signal_flow::{
    Activity, Address, EditPermaflow_Data, FlowId, Handover, HandoverState, Interrupt_Data,
    Listing, Message, Output, Permaflow, PermaflowId, Reached, Refusal, Remind_Data, Report_Data,
    RequestId, Send_Data, SendFlow_Data, SendPermaflow_Data, Sending, State,
};

use crate::delivery::{Calling, Delivering, Reaching};
use crate::index::{By, Drawing, Flows, Indexing};
use crate::launch::Launching;
use crate::matrix::{Kept, Remembering, Row};
use crate::reminder::Reminding;
use crate::reopening::Attending;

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
        let id = RequestId(Id::drawn());
        self.flows.remind(
            id.clone(),
            remind.address.clone(),
            &remind.minutes,
            remind.string.clone(),
        )?;
        Ok(id)
    }

    fn start(&self, address: &Address) -> Result<FlowId, Output> {
        let row = self.flows.row(By::Address(address))?;
        match row.current_option {
            Some(current) if current.activity == Activity::Left => self.harness_reset(address),
            _ => Ok(self.flows.launch(&row.permaflow_id, None)?),
        }
    }

    fn take_down(&self, address: &Address) -> Result<FlowId, Output> {
        Ok(self.flows.end(&self.flows.taken(By::Address(address))?)?)
    }

    fn refresh(&self, address: &Address) -> Result<FlowId, Output> {
        Ok(self.flows.ask_handover(By::Address(address))?)
    }

    fn harness_reset(&self, address: &Address) -> Result<FlowId, Output> {
        let taken = self.flows.taken(By::Address(address))?;
        Ok(self.flows.reopen(&taken, Vec::new())?)
    }

    /// From the flow that was asked for it, the next one is started meanwhile.
    fn keep(&self, handover: &Handover) -> Result<FlowId, Output> {
        let caller = self.caller()?.clone();
        let id = self.flows.row(By::Flow(&caller))?.permaflow_id;
        let asked = self.flows.change(&id, |row| {
            row.handover_option = Some(handover.clone());
            let mut running = row.current_option.iter_mut();
            let asked = running.find(|current| {
                current.flow_id == caller && current.handover_state == HandoverState::Asked
            });
            asked.map(|current| current.handover_state = HandoverState::Given)
        })?;
        if asked.is_some() {
            let (flows, flow) = (self.flows.clone(), caller.clone());
            std::thread::spawn(move || flows.note(flows.launch(&id, Some(&flow)).map(drop)));
        }
        Ok(caller)
    }

    fn read(&self, address: &Address) -> Result<Permaflow, Output> {
        Ok(self.flows.row(By::Address(address))?)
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

    /// The harness is answered at once: what follows from its report is done
    /// meanwhile.
    fn report(&self, report: &Report_Data) -> Result<FlowId, Output> {
        let caller = self.caller()?.clone();
        self.flows.row(By::Flow(&caller))?;
        let (flows, flow, report) = (self.flows.clone(), caller.clone(), report.clone());
        std::thread::spawn(move || flows.note(flows.report(&flow, report)));
        Ok(caller)
    }
}

/// What a person sets.
impl meta_signal_flow::Answering for Flows {
    fn configure(&self, settings: &Settings) -> Result<(), meta_signal_flow::Output> {
        self.matrix()
            .write(Kept(settings.clone()))
            .map_err(Refused::refused)
    }

    fn read_settings(&self) -> Result<Settings, meta_signal_flow::Output> {
        self.settings().map_err(Refused::refused)
    }
}

/// A refusal, as the meta contract answers it.
trait Refused {
    fn refused(self) -> meta_signal_flow::Output;
}

impl Refused for Refusal {
    fn refused(self) -> meta_signal_flow::Output {
        meta_signal_flow::Output::Refused(self)
    }
}
