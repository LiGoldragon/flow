//! The index: the permaflows, each found by its address, its ID or its flow,
//! and what a row becomes as its flows go by.

use std::collections::HashMap;
use std::io;
use std::sync::Arc;

use meta_signal_flow::{ModelRecord, PreviousFlowsKept, SETTINGS, Settings};
use signal_flow::id::Id;
use signal_flow::{
    Address, Configuration, Current, Delivered, Edit, Effort, Features, FlowId, Handover, Message,
    Model, Modules, Pending, Permaflow, PermaflowId, PreviousFlow, PreviousFlows, Refreshing,
    Refusal, RequestId, Said, Using,
};
use tokio::sync::{Mutex, MutexGuard, OwnedMutexGuard};
use translator_contract::Resting;

use crate::matrix::{Matrix, Remembering, Row};

/// The permaflows and their flows, held once and shared.
#[derive(Clone)]
pub struct Flows(pub(crate) Arc<Held>);

pub struct Held {
    matrix: Mutex<Matrix>,
    settings: Mutex<Settings>,
    turns: Mutex<HashMap<PermaflowId, Arc<Turn>>>,
}

pub trait Placed: Sized {
    /// The Matrix and the Settings of the place this process runs in.
    fn open() -> io::Result<Self>;
}

impl Placed for Flows {
    fn open() -> io::Result<Self> {
        Ok(Self(Arc::new(Held {
            matrix: Mutex::new(Matrix::open()?),
            settings: Mutex::new(SETTINGS.read()?),
            turns: Mutex::default(),
        })))
    }
}

/// One recipient's terminal submissions and turnover.
#[derive(Default)]
pub struct Turn {
    delivery: Arc<Mutex<Mail>>,
    pub(crate) launch: Mutex<()>,
    pub(crate) heard: Mutex<Heard>,
}

#[derive(Default)]
pub(crate) struct Mail {
    pub(crate) watching: bool,
}

/// Native receipts live apart from the terminal lock. A prompt may call its
/// hook before the terminal submission returns.
#[derive(Default)]
pub(crate) struct Heard {
    pub(crate) generation: u64,
}

/// A permaflow, while nothing else reaches its flow.
pub struct Taken {
    pub row: Permaflow,
    pub(crate) mail: OwnedMutexGuard<Mail>,
}

/// A permaflow, by one of its three names: the last is that of the flow that
/// runs.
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

    /// The author of a native report, including the predecessor closing.
    fn reporter(&self, flow: &FlowId) -> Result<Permaflow, Refusal>;

    /// Waits until nothing else reaches the permaflow's flow.
    fn taken(&self, by: By<'_>) -> Result<Taken, Refusal>;

    fn settings(&self) -> Settings;

    /// Written before they are held.
    fn set(&self, settings: &Settings) -> io::Result<()>;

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
        let rows = self.matrix().every::<Row>()?;
        let found = rows.into_iter().find(|Row(row)| match by {
            By::Address(address) => row.address_option.as_ref() == Some(address),
            By::Permaflow(id) => row.permaflow_id == *id,
            By::Flow(flow) => row.flow() == Some(flow),
        });
        found.map(|Row(row)| row).ok_or_else(|| match by {
            By::Address(address) => Refusal::UnknownAddress(address.clone()),
            By::Permaflow(id) => Refusal::UnknownPermaflow(id.clone()),
            By::Flow(flow) => Refusal::UnknownFlow(flow.clone()),
        })
    }

    fn reporter(&self, flow: &FlowId) -> Result<Permaflow, Refusal> {
        self.matrix()
            .every::<Row>()?
            .into_iter()
            .find(|Row(row)| {
                row.flow() == Some(flow)
                    || row
                        .previous_flows
                        .0
                        .iter()
                        .any(|old| old.flow_id_option.as_ref() == Some(flow))
            })
            .map(|Row(row)| row)
            .ok_or_else(|| Refusal::UnknownFlow(flow.clone()))
    }

    fn taken(&self, by: By<'_>) -> Result<Taken, Refusal> {
        let id = self.row(by)?.permaflow_id;
        let held = Arc::clone(&self.turn(&id).delivery).blocking_lock_owned();
        let row = self.row(by)?;
        Ok(Taken { row, mail: held })
    }

    fn settings(&self) -> Settings {
        self.0.settings.blocking_lock().clone()
    }

    fn set(&self, settings: &Settings) -> io::Result<()> {
        let mut held = self.0.settings.blocking_lock();
        SETTINGS.write(settings)?;
        *held = settings.clone();
        Ok(())
    }

    fn mint(&self) -> Result<PermaflowId, Refusal> {
        let matrix = self.matrix();
        let id = PermaflowId(matrix.unused::<Row>()?);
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
            pending: Pending(Vec::new()),
        }))?;
        Ok(id)
    }

    fn edit(&self, id: &PermaflowId, edit: Edit) -> Result<(), Refusal> {
        let matrix = self.matrix();
        if let Edit::Address(address) = &edit
            && matrix.every::<Row>()?.iter().any(|Row(row)| {
                row.address_option.as_ref() == Some(address) && row.permaflow_id != *id
            })
        {
            return Err(Refusal::AddressTaken(address.clone()));
        }
        matrix.change(id, |row| match edit {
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
        self.matrix().change(id, change)
    }
}

/// A permaflow, through its flows.
pub trait Continuing {
    fn address(&self) -> Result<&Address, Refusal>;

    /// The running flow.
    fn running(&self) -> Result<&Current, Refusal>;

    fn flow(&self) -> Option<&FlowId>;

    /// The handover the next flow is given, where it is to have one.
    fn handover(&self, using: &Using) -> Result<Option<Handover>, Refusal>;

    /// The running flow becomes the newest of the previous ones.
    fn end(&mut self, kept: &PreviousFlowsKept);

    /// What has been read is pending no more: the open requests are.
    fn settle(&mut self);

    /// The running flow gives its handover, in the place of the one before. It
    /// covers what was read until now, or until it was asked for: the refresh
    /// is then due.
    fn keep(&mut self, handover: Handover);

    fn refreshing(&mut self, refreshing: Refreshing);

    /// The request of this id is open no more: false, where it was not.
    fn answer(&mut self, id: &RequestId) -> bool;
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
        self.pending.0.retain(|delivered| {
            matches!(
                delivered,
                Delivered::Question(_) | Delivered::Task(_) | Delivered::Typed(_)
            )
        });
    }

    fn keep(&mut self, handover: Handover) {
        let current = self.current_option.as_ref();
        if current.is_none_or(|current| current.refreshing == Refreshing::Unasked) {
            self.settle();
        }
        self.handover_option = Some(handover);
        if let Some(current) = &mut self.current_option
            && let Refreshing::Asked | Refreshing::Missed = current.refreshing
        {
            current.refreshing = Refreshing::Due(Using::Kept);
        }
    }

    fn refreshing(&mut self, refreshing: Refreshing) {
        if let Some(current) = &mut self.current_option {
            current.refreshing = refreshing;
        }
    }

    fn answer(&mut self, id: &RequestId) -> bool {
        let open = self.pending.0.len();
        self.pending.0.retain(|delivered| match delivered {
            Delivered::Question(question) => question.request_id != *id,
            Delivered::Task(task) => task.request_id != *id,
            _ => true,
        });
        self.pending.0.len() < open
    }
}

/// A message, once it has a sender and an id: this one, or that of what it is
/// to.
pub trait Sent {
    fn delivered(&self, address: &Address, id: RequestId) -> (RequestId, Delivered);
}

impl Sent for Message {
    fn delivered(&self, address: &Address, id: RequestId) -> (RequestId, Delivered) {
        let address = address.clone();
        let id = match self {
            Self::Result(reply) | Self::Done(reply) | Self::Withdrawal(reply) => {
                reply.request_id.clone()
            }
            _ => id,
        };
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
        (id, delivered)
    }
}

/// What the settings hold for a model.
pub trait Chosen {
    fn chosen(&self, model: &Model) -> Result<&ModelRecord, Refusal>;
}

impl Chosen for Settings {
    fn chosen(&self, model: &Model) -> Result<&ModelRecord, Refusal> {
        self.model_record_vector
            .iter()
            .find(|record| record.model == *model)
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
