//! The Flow Nexus's two contracts, answered.

use meta_signal_flow::Settings;
use signal_flow::id::Id;
use signal_flow::{
    Activity, Address, EditPermaflow_Data, FlowId, HandoverState, Interrupt_Data, Keep_Data,
    Listing, Message, Output, Permaflow, PermaflowId, Reached, RefreshWith_Data, Refusal,
    Remind_Data, Report_Data, RequestId, Send_Data, SendFlow_Data, SendPermaflow_Data, Sending,
    StartWith_Data, State,
};

use crate::delivery::{Asking, Calling, Delivering, Reaching};
use crate::index::{By, Continuing, Drawing, Flows, Indexing};
use crate::launch::{Departure, Launching, Using};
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

    fn fresh(&self, address: &Address, using: Using<'_>) -> Result<FlowId, Refusal>;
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

    fn fresh(&self, address: &Address, using: Using<'_>) -> Result<FlowId, Refusal> {
        let row = self.flows.row(By::Address(address))?;
        let current = &row.running()?.flow_id;
        let result = self.flows.launch(
            &row.permaflow_id,
            Some(current),
            using,
            Departure::AfterTurn,
        );
        if matches!(using, Using::Kept)
            && matches!(
                result,
                Err(Refusal::NoHandover | Refusal::NoHandoverFile(_))
            )
        {
            let (flows, current) = (self.flows.clone(), current.clone());
            std::thread::spawn(move || {
                flows.note(
                    flows
                        .ask_handover(By::Flow(&current), Asking::Explicit)
                        .map(drop),
                )
            });
        }
        result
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
        if row
            .current_option
            .is_some_and(|current| current.activity == Activity::Left)
        {
            return self.harness_reset(address);
        }
        Ok(self
            .flows
            .launch(&row.permaflow_id, None, Using::Kept, Departure::AtOnce)?)
    }

    fn start_with(&self, start: &StartWith_Data) -> Result<FlowId, Output> {
        let row = self.flows.row(By::Address(&start.address))?;
        Ok(self.flows.launch(
            &row.permaflow_id,
            None,
            Using::Once(start.handover_option.as_ref()),
            Departure::AtOnce,
        )?)
    }

    fn take_down(&self, address: &Address) -> Result<FlowId, Output> {
        Ok(self.flows.end(&self.flows.taken(By::Address(address))?)?)
    }

    fn refresh(&self, address: &Address) -> Result<FlowId, Output> {
        Ok(self.fresh(address, Using::Kept)?)
    }

    fn refresh_with(&self, refresh: &RefreshWith_Data) -> Result<FlowId, Output> {
        Ok(self.fresh(
            &refresh.address,
            Using::Once(refresh.handover_option.as_ref()),
        )?)
    }

    fn harness_reset(&self, address: &Address) -> Result<FlowId, Output> {
        let taken = self.flows.taken(By::Address(address))?;
        Ok(self.flows.reopen(&taken, Vec::new())?)
    }

    fn keep(&self, keep: &Keep_Data) -> Result<(), Output> {
        let caller = self.caller()?;
        let id = self.flows.row(By::Address(&keep.address))?.permaflow_id;
        let turn = self.flows.turn(&id);
        let _launch = turn.launch.blocking_lock();
        let taken = self.flows.taken(By::Permaflow(&id))?;
        let current = taken.row.running()?;
        if current.flow_id != *caller {
            return Err(Refusal::UnknownFlow(caller.clone()).into());
        }
        self.flows.change(&id, |row| {
            use HandoverState::{
                AskAgainAtSize, Asked, AskedAtSize, Given, GivenAtSize, ReadyAtSize,
            };
            let given = match current.handover_state {
                AskedAtSize | AskAgainAtSize => {
                    row.settle_at_ask();
                    GivenAtSize
                }
                GivenAtSize | ReadyAtSize => GivenAtSize,
                Asked => Given,
                _ => {
                    row.settle();
                    Given
                }
            };
            row.handover_option = Some(keep.handover.clone());
            if let Some(current) = &mut row.current_option {
                current.handover_state = given;
                current.before_ask.0 = 0;
            }
        })?;
        Ok(())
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
        let id = self.flows.row(By::Flow(&caller))?.permaflow_id;
        let (flows, flow, report) = (self.flows.clone(), caller.clone(), report.clone());
        std::thread::spawn(move || flows.note(flows.report(&id, &flow, report)));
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

    fn renew(&self, address: &Address) -> Result<FlowId, meta_signal_flow::Output> {
        self.replacement(address, Using::Kept)
            .map_err(Refused::refused)
    }

    fn renew_with(
        &self,
        renew: &meta_signal_flow::RenewWith_Data,
    ) -> Result<FlowId, meta_signal_flow::Output> {
        self.replacement(&renew.address, Using::Once(renew.handover_option.as_ref()))
            .map_err(Refused::refused)
    }
}

trait Renewing {
    fn replacement(&self, address: &Address, using: Using<'_>) -> Result<FlowId, Refusal>;
}

impl Renewing for Flows {
    fn replacement(&self, address: &Address, using: Using<'_>) -> Result<FlowId, Refusal> {
        let row = self.row(By::Address(address))?;
        self.launch(&row.permaflow_id, row.flow(), using, Departure::AtOnce)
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
