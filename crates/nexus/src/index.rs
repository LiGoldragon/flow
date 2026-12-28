//! The index: the permaflows, each found by its address, its ID or its flow,
//! and what is held of each while this Nexus runs.

use std::collections::HashMap;
use std::io;
use std::sync::Arc;
use std::sync::mpsc::Sender;

use meta_signal_flow::{ModelRecord, SETTINGS, Settings};
use signal_flow::id::Id;
use signal_flow::{
    Address, Configuration, Edit, Effort, Features, FlowId, Model, Modules, Next, Pending,
    Permaflow, PermaflowId, PreviousFlows, Refusal, RequestId, Waiting,
};
use tokio::sync::{Mutex, MutexGuard, OwnedMutexGuard};
use translator_contract::Resting;

use crate::matrix::{Due, Matrix, Remembering, Row};
use crate::permaflow::{Continuing, Lettered};

/// The permaflows and their flows, held once and shared.
#[derive(Clone)]
pub struct Flows(Arc<Held>);

struct Held {
    matrix: Mutex<Matrix>,
    settings: Mutex<Settings>,
    /// Whoever holds a permaflow's reaches its flow, and nobody else does.
    hands: Mutex<HashMap<PermaflowId, Arc<Mutex<()>>>>,
    heard: Mutex<HashMap<FlowId, Heard>>,
}

/// What is heard of a flow while this Nexus runs.
#[derive(Default)]
pub struct Heard {
    /// How many prompts it has had.
    pub prompts: u64,
    /// What it had been given when it last stopped. Some of that may have
    /// waited in its harness for the turn after: at the next stop it is over.
    pub stopped: Vec<RequestId>,
    /// It is in a turn, and somebody waits for its end.
    pub watched: bool,
    /// Who is giving it a prompt, and waits to hear that it has it.
    pub giver: Option<Sender<Vec<RequestId>>>,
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
            hands: Mutex::default(),
            heard: Mutex::default(),
        })))
    }
}

/// A permaflow, by one of its names: the last two are that of the flow that
/// runs, and that of any flow it has or had.
#[derive(Clone, Copy)]
pub enum By<'name> {
    Address(&'name Address),
    Permaflow(&'name PermaflowId),
    Flow(&'name FlowId),
    AnyFlow(&'name FlowId),
}

pub trait Indexing {
    fn matrix(&self) -> MutexGuard<'_, Matrix>;

    fn heard(&self) -> MutexGuard<'_, HashMap<FlowId, Heard>>;

    /// Waits until nobody else reaches this permaflow's flow.
    fn hands(&self, id: &PermaflowId) -> OwnedMutexGuard<()>;

    fn row(&self, by: By<'_>) -> Result<Permaflow, Refusal>;

    /// An id that nothing has.
    fn request_id(&self) -> Result<RequestId, Refusal>;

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

    fn heard(&self) -> MutexGuard<'_, HashMap<FlowId, Heard>> {
        self.0.heard.blocking_lock()
    }

    fn hands(&self, id: &PermaflowId) -> OwnedMutexGuard<()> {
        let hands = Arc::clone(self.0.hands.blocking_lock().entry(id.clone()).or_default());
        hands.blocking_lock_owned()
    }

    fn row(&self, by: By<'_>) -> Result<Permaflow, Refusal> {
        let rows = self.matrix().every::<Row>()?;
        let runs = |row: &Permaflow, flow: &FlowId| {
            let running = row.current_option.as_ref();
            running.is_some_and(|running| running.flow_id == *flow)
        };
        let found = rows.into_iter().find(|Row(row)| match by {
            By::Address(address) => row.address_option.as_ref() == Some(address),
            By::Permaflow(id) => row.permaflow_id == *id,
            By::Flow(flow) => runs(row, flow),
            By::AnyFlow(flow) => {
                let next = row.next_option.as_ref();
                let mut previous = row.previous_flows.0.iter();
                runs(row, flow)
                    || next.is_some_and(|Next(next)| next.flow_id == *flow)
                    || previous.any(|previous| previous.flow_id == *flow)
            }
        });
        found.map(|Row(row)| row).ok_or_else(|| match by {
            By::Address(address) => Refusal::UnknownAddress(address.clone()),
            By::Permaflow(id) => Refusal::UnknownPermaflow(id.clone()),
            By::Flow(flow) | By::AnyFlow(flow) => Refusal::UnknownFlow(flow.clone()),
        })
    }

    fn request_id(&self) -> Result<RequestId, Refusal> {
        let (rows, dues) = {
            let matrix = self.matrix();
            (matrix.every::<Row>()?, matrix.every::<Due>()?)
        };
        loop {
            let id = RequestId(Id::drawn());
            let letters = rows.iter().flat_map(|Row(row)| row.letters());
            let mut had = letters
                .map(Lettered::id)
                .chain(dues.iter().map(|due| &due.request_id));
            if !had.any(|had| *had == id) {
                return Ok(id);
            }
        }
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
        let mut id = Id::drawn();
        while matrix.one::<Row>(&id)?.is_some() {
            id = Id::drawn();
        }
        let id = PermaflowId(id);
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
            next_option: None,
            previous_flows: PreviousFlows(Vec::new()),
            waiting: Waiting(Vec::new()),
            pending: Pending(Vec::new()),
        }))?;
        Ok(id)
    }

    fn edit(&self, id: &PermaflowId, edit: Edit) -> Result<(), Refusal> {
        if let Edit::Address(address) = &edit
            && let Ok(row) = self.row(By::Address(address))
            && row.permaflow_id != *id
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

trait Drawing {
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
