//! The index: the permaflows, each found by its address, its ID or its flow,
//! and what a row becomes as its flows go by.

use std::collections::HashMap;
use std::sync::Arc;

use meta_signal_flow::{Harness, ModelRecord, PreviousFlowsKept, Settings};
use nexus_exchange::ValidAdmission;
use nexus_serving::EmissionLane;
use signal_flow::id::Id;
use signal_flow::{
    Address, BeforeAsk, Configuration, Current, Delivered, Draining, Edit, Effort, Features,
    FlowId, HandoverState, Message, Modules, Pending, Permaflow, PermaflowId, PreviousFlow,
    PreviousFlows, Refusal, RequestId, Said,
};
use tokio::sync::{Mutex, MutexGuard, OwnedMutexGuard};

use crate::matrix::{Kept, Matrix, Remembering, Row, SETTINGS};

/// The permaflows and their flows, held once and shared.
#[derive(Clone)]
pub struct Flows(pub(crate) Arc<Held>);

pub struct Held {
    pub(crate) matrix: Mutex<Matrix>,
    pub(crate) turns: Mutex<HashMap<PermaflowId, Arc<Turn>>>,
    pub(crate) translator: EmissionLane,
    pub(crate) admission: ValidAdmission,
}

/// What is done to one permaflow one at a time: its running flow prompted or
/// replaced, and its next flow started. The two are apart, so that while the
/// next flow starts the running one still gets every message.
#[derive(Default)]
pub struct Turn {
    delivery: Arc<Mutex<()>>,
    pub(crate) launch: Mutex<()>,
}

/// A permaflow, while nothing else reaches its flow.
pub struct Taken {
    pub row: Permaflow,
    _held: OwnedMutexGuard<()>,
}

/// A permaflow, by one of its three names: a flow's that runs, or ran.
#[derive(Clone, Copy)]
pub enum By<'name> {
    Address(&'name Address),
    Permaflow(&'name PermaflowId),
    Flow(&'name FlowId),
}

pub trait Indexing {
    fn matrix(&self) -> MutexGuard<'_, Matrix>;

    fn turn(&self, id: &PermaflowId) -> Arc<Turn>;

    fn row(&self, by: By<'_>) -> Result<Permaflow, Refusal>;

    /// Waits until nothing else reaches the permaflow's flow.
    fn taken(&self, by: By<'_>) -> Result<Taken, Refusal>;

    fn settings(&self) -> Result<Settings, Refusal>;

    fn mint(&self) -> Result<PermaflowId, Refusal>;

    fn edit(&self, id: &PermaflowId, edit: Edit) -> Result<(), Refusal>;

    /// Reads a row, changes it and writes it, as one step.
    fn change<Answer>(
        &self,
        id: &PermaflowId,
        change: impl FnOnce(&mut Permaflow) -> Answer,
    ) -> Result<Answer, Refusal>;
}

impl Indexing for Flows {
    fn matrix(&self) -> MutexGuard<'_, Matrix> {
        self.0.matrix.blocking_lock()
    }

    fn turn(&self, id: &PermaflowId) -> Arc<Turn> {
        Arc::clone(self.0.turns.blocking_lock().entry(id.clone()).or_default())
    }

    fn row(&self, by: By<'_>) -> Result<Permaflow, Refusal> {
        if let By::Permaflow(id) = by {
            return match self.matrix().one::<Row>(&id.0)? {
                Some(Row(row)) => Ok(row),
                None => Err(Refusal::UnknownPermaflow(id.clone())),
            };
        }
        let rows = self.matrix().every::<Row>()?;
        let found = rows.into_iter().find(|Row(row)| match by {
            By::Address(address) => row.address_option.as_ref() == Some(address),
            By::Permaflow(id) => row.permaflow_id == *id,
            By::Flow(flow) => {
                row.flow() == Some(flow)
                    || row
                        .draining
                        .0
                        .iter()
                        .any(|current| current.flow_id == *flow)
                    || row
                        .previous_flows
                        .0
                        .iter()
                        .any(|previous| previous.flow_id_option.as_ref() == Some(flow))
            }
        });
        match (found, by) {
            (Some(Row(row)), _) => Ok(row),
            (None, By::Address(address)) => Err(Refusal::UnknownAddress(address.clone())),
            (None, By::Permaflow(id)) => Err(Refusal::UnknownPermaflow(id.clone())),
            (None, By::Flow(flow)) => Err(Refusal::UnknownFlow(flow.clone())),
        }
    }

    fn taken(&self, by: By<'_>) -> Result<Taken, Refusal> {
        let id = self.row(by)?.permaflow_id;
        let held = Arc::clone(&self.turn(&id).delivery).blocking_lock_owned();
        let row = self.row(By::Permaflow(&id))?;
        Ok(Taken { row, _held: held })
    }

    fn settings(&self) -> Result<Settings, Refusal> {
        match self.matrix().one::<Kept>(&SETTINGS)? {
            Some(Kept(settings)) => Ok(settings),
            None => Err(Refusal::Unconfigured),
        }
    }

    fn mint(&self) -> Result<PermaflowId, Refusal> {
        let matrix = self.matrix();
        let mut id = PermaflowId(Id::drawn());
        while matrix.one::<Row>(&id.0)?.is_some() {
            id = PermaflowId(Id::drawn());
        }
        matrix.write(Row(Permaflow {
            permaflow_id: id.clone(),
            address_option: None,
            configuration: Configuration {
                model_option: None,
                effort: Effort::Default,
                purpose_option: None,
                modules: Modules(Vec::new()),
                features: Features(Vec::new()),
                root_option: None,
            },
            handover_option: None,
            current_option: None,
            previous_flows: PreviousFlows(Vec::new()),
            draining: Draining(Vec::new()),
            pending: Pending(Vec::new()),
        }))?;
        Ok(id)
    }

    fn edit(&self, id: &PermaflowId, edit: Edit) -> Result<(), Refusal> {
        if let Edit::Address(address) = &edit
            && let Ok(holder) = self.row(By::Address(address))
            && holder.permaflow_id != *id
        {
            return Err(Refusal::AddressTaken(address.clone()));
        }
        self.change(id, |row| match edit {
            Edit::Address(address) => row.address_option = Some(address),
            Edit::Model(model) => row.configuration.model_option = Some(model),
            Edit::Effort(effort) => row.configuration.effort = effort,
            Edit::Purpose(purpose) => row.configuration.purpose_option = Some(purpose),
            Edit::Modules(modules) => row.configuration.modules = modules,
            Edit::Features(features) => row.configuration.features = features,
            Edit::Root(root) => row.configuration.root_option = Some(root),
        })
    }

    fn change<Answer>(
        &self,
        id: &PermaflowId,
        change: impl FnOnce(&mut Permaflow) -> Answer,
    ) -> Result<Answer, Refusal> {
        let matrix = self.matrix();
        let Some(Row(mut row)) = matrix.one::<Row>(&id.0)? else {
            return Err(Refusal::UnknownPermaflow(id.clone()));
        };
        let answer = change(&mut row);
        matrix.write(Row(row))?;
        Ok(answer)
    }
}

/// A permaflow, through its flows.
pub trait Continuing {
    fn address(&self) -> Result<&Address, Refusal>;

    /// The running flow.
    fn running(&self) -> Result<&Current, Refusal>;

    fn flow(&self) -> Option<&FlowId>;

    /// The running flow becomes the newest of the previous ones.
    fn end(&mut self, kept: &PreviousFlowsKept);

    /// What has been read is pending no more: the open requests are.
    fn settle(&mut self);

    /// The pending deliveries through the ask are kept for a plain Refresh
    /// until the flow gives a fresh handover.
    fn mark_ask(&mut self, state: HandoverState);

    /// The new handover covers the deliveries through the ask, not those
    /// that reached the flow afterwards.
    fn settle_at_ask(&mut self);

    /// The request of this id is open no more.
    fn answer(&mut self, id: &RequestId);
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

    fn flow(&self) -> Option<&FlowId> {
        self.current_option.as_ref().map(|current| &current.flow_id)
    }

    fn end(&mut self, kept: &PreviousFlowsKept) {
        if let Some(current) = self.current_option.take() {
            self.previous_flows.0.insert(
                0,
                PreviousFlow {
                    flow_id_option: Some(current.flow_id),
                    handover_option: self.handover_option.take(),
                },
            );
            self.previous_flows
                .0
                .truncate(usize::try_from(kept.0).unwrap_or_default());
        }
    }

    fn settle(&mut self) {
        self.pending.0.retain(PendingDelivery::open_request);
        if let Some(current) = &mut self.current_option {
            current.before_ask = BeforeAsk(0);
        }
    }

    fn mark_ask(&mut self, state: HandoverState) {
        if let Some(current) = &mut self.current_option {
            // Closing a Question or Task does not move this boundary.
            let before = self
                .pending
                .0
                .iter()
                .filter(|part| !part.open_request())
                .count();
            current.before_ask = BeforeAsk(before as i64);
            current.handover_state = state;
        }
    }

    fn settle_at_ask(&mut self) {
        if let Some(current) = &mut self.current_option {
            let mut earlier = std::mem::take(&mut current.before_ask.0);
            self.pending.0.retain(|delivered| {
                if delivered.open_request() || earlier == 0 {
                    return true;
                }
                earlier -= 1;
                false
            });
        }
    }

    fn answer(&mut self, id: &RequestId) {
        self.pending.0.retain(|delivered| match delivered {
            Delivered::Question(question) => question.request_id != *id,
            Delivered::Task(task) => task.request_id != *id,
            _ => true,
        });
    }
}

trait PendingDelivery {
    fn open_request(&self) -> bool;
}

impl PendingDelivery for Delivered {
    fn open_request(&self) -> bool {
        matches!(self, Delivered::Question(_) | Delivered::Task(_))
    }
}

/// A message, once it has a sender and an id of its own.
pub trait Sent {
    fn delivered(&self, address: &Address) -> (RequestId, Delivered);
}

impl Sent for Message {
    fn delivered(&self, address: &Address) -> (RequestId, Delivered) {
        let address = address.clone();
        let request_id = match self {
            Self::Result(reply) | Self::Done(reply) | Self::Withdrawal(reply) => {
                reply.request_id.clone()
            }
            _ => RequestId(Id::drawn()),
        };
        let id = request_id.clone();
        let said = |string: &String| Said {
            address: address.clone(),
            request_id: id.clone(),
            string: string.clone(),
        };
        let delivered = match self {
            Self::Order(string) => Delivered::Order(said(string)),
            Self::Question(string) => Delivered::Question(said(string)),
            Self::Notice(string) => Delivered::Notice(said(string)),
            Self::Result(reply) => Delivered::Result(said(&reply.string)),
            Self::Done(reply) => Delivered::Done(said(&reply.string)),
            Self::Withdrawal(reply) => Delivered::Withdrawal(said(&reply.string)),
            Self::Living(living) => Delivered::Living(signal_flow::Delivered_Living_Data {
                address: address.clone(),
                request_id: id.clone(),
                context: living.context.clone(),
                verbatim: living.verbatim.clone(),
            }),
            Self::Task(task) => Delivered::Task(signal_flow::Delivered_Task_Data {
                address: address.clone(),
                request_id: id.clone(),
                minutes: task.minutes,
                string: task.string.clone(),
            }),
        };
        (request_id, delivered)
    }
}

/// What the settings hold for one permaflow.
pub trait Chosen {
    fn chosen(&self, row: &Permaflow) -> Result<(&ModelRecord, &Harness), Refusal>;
}

impl Chosen for Settings {
    fn chosen(&self, row: &Permaflow) -> Result<(&ModelRecord, &Harness), Refusal> {
        let model = row
            .configuration
            .model_option
            .as_ref()
            .ok_or_else(|| Refusal::NoModel(row.permaflow_id.clone()))?;
        self.model_record_vector
            .iter()
            .find(|record| record.model == *model)
            .and_then(|record| {
                self.harness_vector
                    .iter()
                    .find(|harness| harness.target == record.target)
                    .map(|harness| (record, harness))
            })
            .ok_or_else(|| Refusal::UnknownModel(model.clone()))
    }
}

pub trait Drawing {
    fn drawn() -> Self;
}

impl Drawing for Id {
    fn drawn() -> Self {
        let mut random = [0u8; 4];
        rustix::rand::getrandom(&mut random, rustix::rand::GetRandomFlags::empty())
            .expect("the kernel gives four bytes at random");
        Self(u32::from_le_bytes(random) % Self::COUNT)
    }
}
