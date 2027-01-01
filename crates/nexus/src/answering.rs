//! The Flow Nexus's two contracts, answered.

use std::collections::HashMap;
use std::slice::from_ref;

use flow_emission::Reaching;
use meta_signal_flow::Settings;
use signal_curriculum_nexus::Target;
use signal_flow::{
    Address, EditPermaflow_Data, FlowId, Interrupt_Data, Keep_Data, Left, Listing, MatrixFault,
    Message, Output, Permaflow, PermaflowId, Reached, RefreshWith_Data, Refreshing, Refusal,
    Remind_Data, Report_Data, RequestId, Send_Data, SendFlow_Data, SendPermaflow_Data, Sending,
    StartWith_Data, State, Using,
};

use crate::index::{By, Flows, Indexing, Tabling};
use crate::launch::Launching;
use crate::mail::{Delivering, Resuming, Tending};
use crate::matrix::{Due, Moment, Row};
use crate::permaflow::Continuing;
use crate::reminder::{Reminding, Timing};

/// What is asked on the public socket, by one flow or by none.
pub struct Asked {
    pub flows: Flows,
    pub caller: Option<FlowId>,
    /// When its hook had left what is told here.
    pub left: Option<Left>,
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
        let caller = self.caller.as_ref();
        self.flows.send(caller, to, &[message], reaching)?.remove(0)
    }
}

/// What is done with a permaflow's flow by whoever asks for it, with the
/// permaflow in hand; it is tended then.
trait Turning {
    fn turned<Answer>(
        &self,
        address: &Address,
        turn: impl FnOnce(&Permaflow) -> Result<Answer, Refusal>,
    ) -> Result<Answer, Refusal>;

    /// The first flow, where none runs.
    fn started(&self, address: &Address, using: &Using) -> Result<FlowId, Refusal>;

    /// The next flow, where the running one rests. One in a turn comes to its
    /// end first: the refresh is due.
    fn refreshed(&self, address: &Address, using: Using) -> Result<FlowId, Output>;
}

impl Turning for Flows {
    fn turned<Answer>(
        &self,
        address: &Address,
        turn: impl FnOnce(&Permaflow) -> Result<Answer, Refusal>,
    ) -> Result<Answer, Refusal> {
        let id = self.row(By::Address(address))?.permaflow_id;
        let answer = {
            let _hands = self.hands(&id);
            turn(&self.row(By::Permaflow(&id))?)
        };
        self.tended(id);
        answer
    }

    fn started(&self, address: &Address, using: &Using) -> Result<FlowId, Refusal> {
        self.turned(address, |row| match row.current_option {
            Some(_) => Err(Refusal::Running(address.clone())),
            None => self.launch(row, using),
        })
    }

    fn refreshed(&self, address: &Address, using: Using) -> Result<FlowId, Output> {
        let refreshed = self.turned(address, |row| {
            let flow = &row.running()?.flow_id;
            row.handover(&using)?;
            if !self.in_turn(flow) {
                return Ok(Ok(self.launch(row, &using)?));
            }
            self.alter(&row.permaflow_id, |row| {
                if let Some(flow) = &mut row.current_option {
                    flow.refreshing = Refreshing::Due(using);
                }
            })?;
            Ok(Err(flow.clone()))
        })?;
        refreshed.map_err(Output::RefreshDue)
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
        let named = sendings.iter().flat_map(|sending| {
            let (addresses, message) = match sending {
                Sending::ToOne(one) => (from_ref(&one.address), &one.message),
                Sending::ToSeveral(several) => (&several.address_vector[..], &several.message),
            };
            addresses.iter().map(move |address| (address, message))
        });
        let mut each: HashMap<&Address, Vec<&Message>> = HashMap::new();
        for (address, message) in named.clone() {
            each.entry(address).or_default().push(message);
        }
        let caller = self.caller.as_ref();
        let sent = each.into_iter().map(|(address, messages)| {
            let to = By::Address(address);
            let sent = self.flows.send(caller, to, &messages, Reaching::Sending);
            let sent = sent.unwrap_or_else(|refusal| vec![Err(refusal); messages.len()]);
            (address, sent.into_iter())
        });
        let mut sent: HashMap<_, _> = sent.collect();
        let reached = named.filter_map(|(address, _)| {
            Some(match sent.get_mut(address)?.next()? {
                Ok(id) => Reached::Sent(id),
                Err(refusal) => refusal.into(),
            })
        });
        Ok(reached.collect())
    }

    fn interrupt(&self, interrupt: &Interrupt_Data) -> Result<RequestId, Output> {
        Ok(self.one(
            By::Address(&interrupt.address),
            &interrupt.message,
            Reaching::Interrupting,
        )?)
    }

    fn remind(&self, remind: &Remind_Data) -> Result<RequestId, Output> {
        let id = self.flows.change(|rows| {
            let (id, place) = (rows.request_id(), rows.place(By::Address(&remind.address))?);
            rows[place].due_vector.push(Due {
                request_id: id.clone(),
                moment: Moment::after(&remind.minutes),
                string: remind.string.clone(),
            });
            Ok(id)
        })?;
        self.flows.reminding();
        Ok(id)
    }

    fn start(&self, address: &Address) -> Result<FlowId, Output> {
        Ok(self.flows.started(address, &Using::Kept)?)
    }

    fn start_with(&self, start: &StartWith_Data) -> Result<FlowId, Output> {
        let using = Using::Once(start.handover_option.clone());
        Ok(self.flows.started(&start.address, &using)?)
    }

    fn take_down(&self, address: &Address) -> Result<FlowId, Output> {
        Ok(self.flows.turned(address, |row| self.flows.end(row))?)
    }

    fn refresh(&self, address: &Address) -> Result<FlowId, Output> {
        self.flows.refreshed(address, Using::Kept)
    }

    fn refresh_with(&self, refresh: &RefreshWith_Data) -> Result<FlowId, Output> {
        let using = Using::Once(refresh.handover_option.clone());
        self.flows.refreshed(&refresh.address, using)
    }

    fn harness_reset(&self, address: &Address) -> Result<FlowId, Output> {
        Ok(self.flows.turned(address, |row| self.flows.reopen(row))?)
    }

    fn keep(&self, keep: &Keep_Data) -> Result<(), Output> {
        let (caller, address) = (self.caller()?, By::Address(&keep.address));
        let row = self.flows.row(address)?;
        if row.running()?.flow_id != *caller {
            return Err(Refusal::UnknownFlow(caller.clone()).into());
        }
        let handover = keep.handover.clone();
        let mut heard = self.flows.heard();
        self.flows
            .alter(&row.permaflow_id, |row| row.keep(handover))?;
        if let Some(heard) = heard.get_mut(caller) {
            heard.covered.clone_from(&heard.began);
        }
        Ok(())
    }

    fn read(&self, address: &Address) -> Result<Permaflow, Output> {
        Ok(self.flows.row(By::Address(address))?)
    }

    fn read_permaflow(&self, id: &PermaflowId) -> Result<Permaflow, Output> {
        Ok(self.flows.row(By::Permaflow(id))?)
    }

    fn metaflows(&self) -> Result<Vec<Address>, Output> {
        let rows = self.flows.rows().into_iter();
        let addresses = rows.filter_map(|row| row.permaflow.address_option);
        Ok(addresses.collect())
    }

    fn metaflows_with_ids(&self) -> Result<Vec<Listing>, Output> {
        let rows = self.flows.rows();
        let running = rows
            .iter()
            .filter_map(|row| row.permaflow.current_option.as_ref());
        let seen = self.flows.seen(running);
        let listed = rows.iter().filter_map(|Row { permaflow: row, .. }| {
            let flow = row.current_option.as_ref().map(|current| &current.flow_id);
            let state = match flow.map(|flow| seen.get(flow)) {
                Some(None) => return None,
                Some(Some(true)) => State::Awake(flow?.clone()),
                Some(Some(false)) | None => State::Asleep,
            };
            let address = row.address_option.clone()?;
            Some(Listing { address, state })
        });
        Ok(listed.collect())
    }

    /// It waits for nothing that a harness does: that harness waits for it.
    fn report(&self, report: &Report_Data) -> Result<FlowId, Output> {
        let caller = self.caller()?;
        self.flows.report(caller, self.left, report.clone())?;
        Ok(caller.clone())
    }

    fn harness_up(&self, target: &Target) -> Result<Vec<FlowId>, Output> {
        Ok(self.flows.harness_up(target))
    }
}

/// What a person sets.
impl meta_signal_flow::Answering for Flows {
    fn configure(&self, settings: &Settings) -> Result<(), meta_signal_flow::Output> {
        self.set(settings)
            .map_err(|_| Refusal::MatrixFault(MatrixFault::Unwritten).into())
    }

    fn read_settings(&self) -> Result<Settings, meta_signal_flow::Output> {
        Ok(self.settings())
    }

    /// The next flow at once, also where the running one is in a turn.
    fn renew(&self, address: &Address) -> Result<FlowId, meta_signal_flow::Output> {
        Ok(self.turned(address, |row| self.launch(row, &Using::Kept))?)
    }

    fn renew_with(
        &self,
        renew: &meta_signal_flow::RenewWith_Data,
    ) -> Result<FlowId, meta_signal_flow::Output> {
        let using = Using::Once(renew.handover_option.clone());
        Ok(self.turned(&renew.address, |row| self.launch(row, &using))?)
    }
}
