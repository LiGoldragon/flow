//! The index: the permaflows, each found by its address, its ID or its flow,
//! and what is held of each while this Nexus runs.

use std::collections::HashMap;
use std::io;
use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};
use std::time::Duration;

use flow_emission::Drawing;
use meta_signal_flow::{ModelRecord, SETTINGS, Settings};
use signal_flow::id::Id;
use signal_flow::{
    Address, Configuration, Continuity, Current, Delivered, Edit, Effort, Features, FlowId, Left,
    Model, Modules, Next, Pending, Permaflow, PermaflowId, PreviousFlows, Refusal, RequestId, Said,
    Tokens, Waiting,
};
use tokio::sync::{Mutex, MutexGuard, OwnedMutexGuard};
use translator_contract::Resting;

use crate::mail::Tending;
use crate::matrix::{Began, Begun, Matrix, Remembering, Row, Stand, Turning, Waits};
use crate::permaflow::{Continuing, Lettered};
use crate::reminder::Reminding;

/// The permaflows and their flows, held once and shared.
#[derive(Clone)]
pub struct Flows(Arc<Held>);

struct Held {
    matrix: Mutex<Matrix>,
    settings: Mutex<Settings>,
    /// Whoever holds a permaflow's reaches its flow, and nobody else does.
    hands: Mutex<HashMap<PermaflowId, Arc<Mutex<()>>>>,
    heard: Mutex<HashMap<FlowId, Heard>>,
    /// Rung where a reminder may have been added.
    bell: Sender<()>,
}

/// That of a permaflow as it is minted: with it, it cannot be started.
const NO_CONFIGURATION: Configuration = Configuration {
    model_option: None,
    effort: Effort::Default,
    purpose_option: None,
    modules: Modules(Vec::new()),
    features: Features(Vec::new()),
    root_option: None,
    continuity: Continuity::Maintained,
};

/// What is heard of a flow while this Nexus runs.
#[derive(Default)]
pub struct Heard {
    /// How many prompts it has had.
    pub prompts: u64,
    /// How many times it was opened again.
    pub opened: u64,
    /// What the turn it is in began with, and is over as that stops; once it has
    /// stopped, what came amid it: some of that may have waited in its harness
    /// for the turn after, whose beginning is not told then.
    pub began: Vec<RequestId>,
    /// What its harness had begun with, and was gone as that was told: it waits in its
    /// row again.
    pub waits: Vec<RequestId>,
    /// What a turn began with in which it kept its handover: it had read that
    /// as it wrote.
    pub covered: Vec<RequestId>,
    /// It may be in a turn, for all that its harness told.
    pub turning: bool,
    /// The last that was heeded of what its hook had left.
    pub left: Option<Left>,
    /// Somebody waits until it rests: a turn may end, and another begin, before.
    pub watched: bool,
    /// It was there before a start, of this Nexus or of its harness: where it is gone
    /// now, it is opened again.
    pub taken_up: bool,
    /// Whether it is there is not known yet, or it is being opened again: what it
    /// begins with before, where it is not, is not for its model.
    pub unopened: bool,
    /// The flow that follows it is being started.
    pub replaced: bool,
    /// Who is giving it a prompt, and waits to hear that it has it.
    pub giver: Option<Sender<Vec<RequestId>>>,
}

/// Of its turn, all that a Nexus knows that begins after this one.
pub trait Turned {
    fn stand(&self, flow: &FlowId) -> Stand;

    /// Where nothing was kept of it, as by a release before 1.19.0, it may be in any
    /// turn: the end of that is not taken for the end of what came amid it.
    fn taken_up(stand: Option<&Stand>) -> Self;

    /// Nothing goes on there: what its harness, or the one before, was in is no more,
    /// and nothing that is told from here on is of that.
    fn anew(&mut self);
}

impl Turned for Heard {
    fn stand(&self, flow: &FlowId) -> Stand {
        let turning = self.turning.then(|| Turning {
            began: Began(self.began.clone()),
            waits: Waits(self.waits.clone()),
        });
        Stand {
            flow_id: flow.clone(),
            turning_option: turning,
            left_option: self.left,
        }
    }

    fn taken_up(stand: Option<&Stand>) -> Self {
        let turning = stand.and_then(|stand| stand.turning_option.clone());
        let is_turning = turning.is_some() || stand.is_none();
        let turning = turning.map(|turning| (turning.began.0, turning.waits.0));
        let (began, waits) = turning.unwrap_or_default();
        Self {
            turning: is_turning,
            began,
            waits,
            left: stand.and_then(|stand| stand.left_option),
            ..Self::default()
        }
    }

    fn anew(&mut self) {
        self.turning = false;
        self.began.clear();
        self.waits.clear();
    }
}

pub trait Placed: Sized {
    /// The Matrix and the Settings of the place this process runs in.
    fn open() -> io::Result<Self>;
}

impl Placed for Flows {
    fn open() -> io::Result<Self> {
        let (bell, rung) = channel();
        let flows = Self(Arc::new(Held {
            matrix: Mutex::new(Matrix::open()?),
            settings: Mutex::new(SETTINGS.read()?),
            hands: Mutex::default(),
            heard: Mutex::default(),
            bell,
        }));
        flows.remind(rung);
        Ok(flows)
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
    fn heard(&self) -> MutexGuard<'_, HashMap<FlowId, Heard>>;

    fn bell(&self) -> &Sender<()>;

    /// Waits until nobody else reaches this permaflow's flow.
    fn hands(&self, id: &PermaflowId) -> OwnedMutexGuard<()>;

    fn rows(&self) -> Vec<Row>;

    fn row(&self, by: By<'_>) -> Result<Permaflow, Refusal>;

    fn settings(&self) -> Settings;

    /// Written before they are held.
    fn set(&self, settings: &Settings) -> io::Result<()>;

    /// Keeps what a flow is started with, where nothing is kept of it yet.
    fn begin(&self, begun: Begun) -> Result<(), Refusal>;

    /// Whether this flow was last told another address than this.
    fn misnamed(&self, flow: &FlowId, address: &Address) -> bool;

    /// It was told this one.
    fn named(&self, flow: &FlowId, address: &Address) -> Result<(), Refusal>;

    /// What a flow runs with: what the settings hold for its model now, where
    /// that is in the harness it was started in, and else what it was started
    /// with.
    fn record(&self, flow: &Current) -> Result<ModelRecord, Refusal>;

    fn mint(&self) -> Result<PermaflowId, Refusal>;

    fn edit(&self, id: &PermaflowId, edit: Edit) -> Result<(), Refusal>;

    /// Changes the rows as one step: all of it is kept, or none.
    fn change<Answer>(
        &self,
        change: impl FnOnce(&mut Vec<Row>) -> Result<Answer, Refusal>,
    ) -> Result<Answer, Refusal>;

    /// Changes them so, and with that what is kept of the turn of one flow.
    fn change_with<Answer>(
        &self,
        change: impl FnOnce(&mut Vec<Row>) -> Result<(Answer, Option<Stand>), Refusal>,
    ) -> Result<Answer, Refusal>;

    /// What was kept of the turn of this flow.
    fn stand(&self, flow: &FlowId) -> Option<Stand>;

    /// Changes one permaflow.
    fn alter<Answer>(
        &self,
        id: &PermaflowId,
        change: impl FnOnce(&mut Permaflow) -> Answer,
    ) -> Result<Answer, Refusal>;

    /// Changes one permaflow, where the turn of this flow of it is no more.
    fn anew(
        &self,
        id: &PermaflowId,
        flow: &FlowId,
        change: impl FnOnce(&mut Permaflow),
    ) -> Result<(), Refusal>;
}

impl Indexing for Flows {
    fn heard(&self) -> MutexGuard<'_, HashMap<FlowId, Heard>> {
        self.0.heard.blocking_lock()
    }

    fn bell(&self) -> &Sender<()> {
        &self.0.bell
    }

    fn hands(&self, id: &PermaflowId) -> OwnedMutexGuard<()> {
        let hands = Arc::clone(self.0.hands.blocking_lock().entry(id.clone()).or_default());
        hands.blocking_lock_owned()
    }

    fn rows(&self) -> Vec<Row> {
        self.0.matrix.blocking_lock().rows().to_vec()
    }

    fn row(&self, by: By<'_>) -> Result<Permaflow, Refusal> {
        let matrix = self.0.matrix.blocking_lock();
        let place = matrix.rows().place(by)?;
        Ok(matrix.rows()[place].permaflow.clone())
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

    fn begin(&self, begun: Begun) -> Result<(), Refusal> {
        let mut matrix = self.0.matrix.blocking_lock();
        match matrix.begun(&begun.flow_id) {
            Some(_) => Ok(()),
            None => matrix.begin(begun),
        }
    }

    fn misnamed(&self, flow: &FlowId, address: &Address) -> bool {
        let matrix = self.0.matrix.blocking_lock();
        let begun = matrix.begun(flow);
        begun.is_some_and(|begun| begun.address != *address)
    }

    fn named(&self, flow: &FlowId, address: &Address) -> Result<(), Refusal> {
        let mut matrix = self.0.matrix.blocking_lock();
        let Some(begun) = matrix.begun(flow).cloned() else {
            return Ok(());
        };
        matrix.begin(Begun {
            address: address.clone(),
            ..begun
        })
    }

    fn record(&self, flow: &Current) -> Result<ModelRecord, Refusal> {
        let settings = self.settings();
        let matrix = self.0.matrix.blocking_lock();
        let begun = matrix.begun(&flow.flow_id);
        let begun = begun.map(|begun| &begun.model_record);
        let now = settings.chosen(&flow.model);
        let other =
            |begun: &&ModelRecord| !now.as_ref().is_ok_and(|now| now.target == begun.target);
        begun
            .filter(other)
            .map_or(now.cloned(), |begun| Ok(begun.clone()))
    }

    fn mint(&self) -> Result<PermaflowId, Refusal> {
        self.change(|rows| {
            let mut id = PermaflowId(Id::drawn());
            while rows.place(By::Permaflow(&id)).is_ok() {
                id = PermaflowId(Id::drawn());
            }
            let permaflow = Permaflow {
                permaflow_id: id.clone(),
                address_option: None,
                configuration: NO_CONFIGURATION,
                handover_option: None,
                current_option: None,
                next_option: None,
                previous_flows: PreviousFlows(Vec::new()),
                waiting: Waiting(Vec::new()),
                pending: Pending(Vec::new()),
            };
            rows.push(Row {
                permaflow,
                address_vector: Vec::new(),
                due_vector: Vec::new(),
            });
            Ok(id)
        })
    }

    fn edit(&self, id: &PermaflowId, edit: Edit) -> Result<(), Refusal> {
        // Nobody starts a flow there meanwhile.
        let takes_away = matches!(edit, Edit::NoConfiguration | Edit::NoAddress);
        let _hands = takes_away.then(|| self.hands(id));
        let renames = matches!(edit, Edit::Address(_));
        let heard = self.heard();
        let told = self.change(|rows| {
            let place = rows.place(By::Permaflow(id))?;
            if let Edit::Address(address) = &edit {
                rows.rename(place, address)?;
            }
            let permaflow = &mut rows[place].permaflow;
            if takes_away && permaflow.current_option.is_some() {
                return Err(Refusal::Running(permaflow.address()?.clone()));
            }
            let configuration = &mut permaflow.configuration;
            match edit {
                Edit::Address(_) => {}
                Edit::Model(model) => configuration.model_option = Some(model),
                Edit::Effort(effort) => configuration.effort = effort,
                Edit::Purpose(purpose) => configuration.purpose_option = Some(purpose),
                Edit::Modules(modules) => configuration.modules = modules,
                Edit::Features(features) => configuration.features = features,
                Edit::Root(root) => configuration.root_option = Some(root),
                Edit::Continuity(continuity) => configuration.continuity = continuity,
                Edit::NoConfiguration => *configuration = NO_CONFIGURATION,
                Edit::NoAddress => {
                    let had = permaflow.address()?.clone();
                    if permaflow.configuration != NO_CONFIGURATION {
                        return Err(Refusal::Configured(had));
                    }
                    permaflow.address_option = None;
                    rows[place].address_vector.clear();
                    return Ok(rows.withdraw(&had, &heard));
                }
            }
            Ok(Vec::new())
        })?;
        drop(heard);
        for told in told {
            self.tended(told);
        }
        if renames {
            self.title(id);
        }
        Ok(())
    }

    fn change<Answer>(
        &self,
        change: impl FnOnce(&mut Vec<Row>) -> Result<Answer, Refusal>,
    ) -> Result<Answer, Refusal> {
        self.0.matrix.blocking_lock().change(change)
    }

    fn change_with<Answer>(
        &self,
        change: impl FnOnce(&mut Vec<Row>) -> Result<(Answer, Option<Stand>), Refusal>,
    ) -> Result<Answer, Refusal> {
        self.0.matrix.blocking_lock().change_with(change)
    }

    fn stand(&self, flow: &FlowId) -> Option<Stand> {
        self.0.matrix.blocking_lock().stand(flow).cloned()
    }

    fn alter<Answer>(
        &self,
        id: &PermaflowId,
        change: impl FnOnce(&mut Permaflow) -> Answer,
    ) -> Result<Answer, Refusal> {
        self.change(|rows| {
            let place = rows.place(By::Permaflow(id))?;
            Ok(change(&mut rows[place].permaflow))
        })
    }

    fn anew(
        &self,
        id: &PermaflowId,
        flow: &FlowId,
        change: impl FnOnce(&mut Permaflow),
    ) -> Result<(), Refusal> {
        let mut heard = self.heard();
        let heard = heard.entry(flow.clone()).or_default();
        heard.anew();
        self.change_with(|rows| {
            let place = rows.place(By::Permaflow(id))?;
            change(&mut rows[place].permaflow);
            Ok(((), Some(heard.stand(flow))))
        })
    }
}

pub trait Tabling {
    /// Which row it is.
    fn place(&self, by: By<'_>) -> Result<usize, Refusal>;

    /// Gives one this address, and with it each letter that names the one it had. It is
    /// reached by that still, until another is given it.
    fn rename(&mut self, place: usize, address: &Address) -> Result<(), Refusal>;

    /// An id that nothing has.
    fn request_id(&mut self) -> RequestId;

    /// Something that this address asked is open.
    fn asked_by(&mut self, asker: &Option<Address>) -> bool;

    /// What this address asked is asked no more. A flow that has it, or is
    /// being given it, is to be told so: gives the permaflows of those.
    fn withdraw(&mut self, asker: &Address, heard: &HashMap<FlowId, Heard>) -> Vec<PermaflowId>;
}

impl Tabling for [Row] {
    fn place(&self, by: By<'_>) -> Result<usize, Refusal> {
        let runs = |row: &Permaflow, flow: &FlowId| {
            let running = row.current_option.as_ref();
            running.is_some_and(|running| running.flow_id == *flow)
        };
        let found = self.iter().position(|Row { permaflow: row, .. }| match by {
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
        let found = found.or_else(|| match by {
            By::Address(address) => self
                .iter()
                .position(|row| row.address_vector.contains(address)),
            _ => None,
        });
        found.ok_or_else(|| match by {
            By::Address(address) => Refusal::UnknownAddress(address.clone()),
            By::Permaflow(id) => Refusal::UnknownPermaflow(id.clone()),
            By::Flow(flow) | By::AnyFlow(flow) => Refusal::UnknownFlow(flow.clone()),
        })
    }

    fn rename(&mut self, place: usize, address: &Address) -> Result<(), Refusal> {
        let has = |row: &Row| row.permaflow.address_option.as_ref() == Some(address);
        if self
            .iter()
            .position(has)
            .is_some_and(|taken| taken != place)
        {
            return Err(Refusal::AddressTaken(address.clone()));
        }
        for row in self.iter_mut() {
            row.address_vector.retain(|had| had != address);
        }
        let row = &mut self[place];
        let had = row.permaflow.address_option.replace(address.clone());
        let Some(had) = had.filter(|had| had != address) else {
            return Ok(());
        };
        row.address_vector.push(had.clone());
        let letters = self.iter_mut().flat_map(|row| row.permaflow.lists());
        let named = letters.flatten().filter_map(Lettered::address);
        let named = named.filter(|named| **named == had);
        named.for_each(|named| *named = address.clone());
        Ok(())
    }

    fn request_id(&mut self) -> RequestId {
        loop {
            let id = RequestId(Id::drawn());
            let had = self.iter_mut().any(|row| {
                let mut letters = row.permaflow.lists().flatten();
                letters.any(|letter| *letter.id() == id)
                    || row.due_vector.iter().any(|due| due.request_id == id)
            });
            if !had {
                return id;
            }
        }
    }

    fn asked_by(&mut self, asker: &Option<Address>) -> bool {
        let mut letters = self
            .iter_mut()
            .flat_map(|row| row.permaflow.lists())
            .flatten();
        letters.any(|letter| letter.asks() && letter.address().as_deref() == asker.as_ref())
    }

    fn withdraw(&mut self, asker: &Address, heard: &HashMap<FlowId, Heard>) -> Vec<PermaflowId> {
        let (mut withdrawn, mut told) = (Vec::new(), Vec::new());
        for Row { permaflow: row, .. } in self.iter_mut() {
            let letters = row.lists().flatten();
            let asked = letters.filter_map(|letter| {
                let asked = letter.asks() && letter.address().as_deref() == Some(asker);
                asked.then(|| letter.id().clone())
            });
            for id in asked.collect::<Vec<_>>() {
                let waited = row.close(&id);
                if let Some(flow) = &row.current_option
                    && (!waited
                        || heard
                            .get(&flow.flow_id)
                            .is_some_and(|flow| flow.giver.is_some()))
                {
                    row.waiting.0.push(Delivered::Withdrawal(Said {
                        address: asker.clone(),
                        request_id: id.clone(),
                        string: String::new(),
                    }));
                    told.push(row.permaflow_id.clone());
                }
                withdrawn.push(id);
            }
        }
        for row in self {
            row.due_vector
                .retain(|due| !withdrawn.contains(&due.request_id));
        }
        told
    }
}

/// What the settings hold for a model.
pub trait Chosen {
    fn chosen(&self, model: &Model) -> Result<&ModelRecord, Refusal>;

    /// Whether a flow of this size is to be asked for its handover.
    fn large(&self, size: &Tokens, model: &Model) -> bool;

    /// How long a harness may take to say that it has what it was given.
    fn beginning(&self) -> Duration;
}

impl Chosen for Settings {
    fn chosen(&self, model: &Model) -> Result<&ModelRecord, Refusal> {
        self.model_record_vector
            .iter()
            .find(|record| record.model == *model)
            .ok_or_else(|| Refusal::UnknownModel(model.clone()))
    }

    fn large(&self, size: &Tokens, model: &Model) -> bool {
        let ahead = size.0.saturating_add(self.ahead.0.0);
        let chosen = self.chosen(model);
        chosen.is_ok_and(|chosen| ahead >= chosen.refresh_size.0.0)
    }

    fn beginning(&self) -> Duration {
        Duration::from_millis(self.beginning.0.unsigned_abs())
    }
}
