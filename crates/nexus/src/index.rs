//! The index: the permaflows, each found by its address, its ID or its flow,
//! and what a row becomes as its flows go by.

use std::collections::BTreeMap;
use std::sync::Arc;

use meta_signal_flow::{Harness, ModelRecord, PreviousFlowsKept, Settings, SocketPath};
use nexus_exchange::ValidAdmission;
use nexus_serving::EmissionLane;
use signal_flow::{
    Address, Configuration, Current, Delivered, Edit, Effort, Features, FlowId, Handover, Message,
    Modules, Pending, Permaflow, PermaflowId, PreviousFlows, Purpose, Refusal, RequestId, Said,
};
use tokio::sync::{Mutex, MutexGuard};

use crate::matrix::{Kept, Matrix, Remembering, Row, Tabled};

/// The permaflows and their flows, held once and shared.
#[derive(Clone)]
pub struct Flows(pub(crate) Arc<Held>);

pub struct Held {
    pub(crate) matrix: Mutex<Matrix>,
    pub(crate) turns: Mutex<BTreeMap<PermaflowId, Arc<Turn>>>,
    pub(crate) translator: EmissionLane,
    /// The Nexus's own socket, where every flow's link leads.
    pub(crate) socket_path: SocketPath,
    pub(crate) admission: ValidAdmission,
}

/// What is done to one permaflow one at a time: its running flow prompted or
/// replaced, and its next flow started. The two are apart, so that while the
/// next flow starts the running one still gets every message.
#[derive(Default)]
pub struct Turn {
    pub(crate) delivery: Mutex<()>,
    pub(crate) launch: Mutex<()>,
}

/// A permaflow, by one of its three names.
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
            By::Flow(flow) => row
                .current_option
                .as_ref()
                .is_some_and(|current| current.flow.flow_id == *flow),
        });
        match (found, by) {
            (Some(Row(row)), _) => Ok(row),
            (None, By::Address(address)) => Err(Refusal::UnknownAddress(address.clone())),
            (None, By::Permaflow(id)) => Err(Refusal::UnknownPermaflow(id.clone())),
            (None, By::Flow(flow)) => Err(Refusal::UnknownFlow(flow.clone())),
        }
    }

    fn settings(&self) -> Result<Settings, Refusal> {
        match self.matrix().one::<Kept>(Kept::TABLE)? {
            Some(Kept(settings)) => Ok(settings),
            None => Err(Refusal::Unconfigured),
        }
    }

    fn mint(&self) -> Result<PermaflowId, Refusal> {
        let matrix = self.matrix();
        let mut id = PermaflowId(Drawn::drawn().0);
        while matrix.one::<Row>(&id.0)?.is_some() {
            id = PermaflowId(Drawn::drawn().0);
        }
        matrix.write(Row(Permaflow {
            permaflow_id: id.clone(),
            address_option: None,
            configuration: Configuration {
                model_option: None,
                effort: Effort::Default,
                purpose: Purpose(String::new()),
                modules: Modules(Vec::new()),
                features: Features(Vec::new()),
                root_option: None,
            },
            current_option: None,
            previous_flows: PreviousFlows(Vec::new()),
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
            Edit::Purpose(purpose) => row.configuration.purpose = purpose,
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

    /// The last handover given: the running flow's, or that of the newest of
    /// the previous flows to have given one.
    fn handover(&self) -> Option<&Handover>;

    /// The running flow becomes the newest of the previous ones.
    fn end(&mut self, kept: &PreviousFlowsKept);

    /// The next flow takes the running one's place, and has been given what
    /// was pending.
    fn succeed(&mut self, next: Current, kept: &PreviousFlowsKept);

    /// What has been read is pending no more: the open requests are.
    fn settle(&mut self);

    /// The request of this id is open no more.
    fn answer(&mut self, id: &RequestId);
}

impl Continuing for Permaflow {
    fn address(&self) -> Result<&Address, Refusal> {
        self.address_option
            .as_ref()
            .ok_or_else(|| Refusal::NoAddress(self.permaflow_id.clone()))
    }

    fn handover(&self) -> Option<&Handover> {
        let running = self.current_option.iter().map(|current| &current.flow);
        running
            .chain(&self.previous_flows.0)
            .find_map(|flow| flow.handover_option.as_ref())
    }

    fn end(&mut self, kept: &PreviousFlowsKept) {
        if let Some(current) = self.current_option.take() {
            self.previous_flows.0.insert(0, current.flow);
            self.previous_flows
                .0
                .truncate(usize::try_from(kept.0).unwrap_or_default());
        }
    }

    fn succeed(&mut self, next: Current, kept: &PreviousFlowsKept) {
        self.end(kept);
        self.current_option = Some(next);
        self.settle();
    }

    fn settle(&mut self) {
        self.pending
            .0
            .retain(|delivered| matches!(delivered, Delivered::Question(_) | Delivered::Task(_)));
    }

    fn answer(&mut self, id: &RequestId) {
        self.pending.0.retain(|delivered| match delivered {
            Delivered::Question(question) => question.request_id != *id,
            Delivered::Task(task) => task.request_id != *id,
            _ => true,
        });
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
            _ => RequestId(Drawn::drawn().0),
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
                    .find(|harness| harness.harness_name == record.harness_name)
                    .map(|harness| (record, harness))
            })
            .ok_or_else(|| Refusal::UnknownModel(model.clone()))
    }
}

/// An id of the Nexus's own: a letter, a digit, and again.
pub struct Drawn(pub String);

pub trait Drawing {
    fn drawn() -> Self;
}

impl Drawing for Drawn {
    fn drawn() -> Self {
        const LETTERS: &[u8] = b"abcdefghjkmnpqrstuvwxyz";
        const DIGITS: &[u8] = b"23456789";
        let mut random = [0u8; 4];
        rustix::rand::getrandom(&mut random, rustix::rand::GetRandomFlags::empty())
            .expect("the kernel gives four bytes at random");
        Self(
            random
                .iter()
                .zip([LETTERS, DIGITS, LETTERS, DIGITS])
                .map(|(byte, set)| char::from(set[usize::from(*byte) % set.len()]))
                .collect(),
        )
    }
}
