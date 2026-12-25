//! What a permaflow is told once its minutes have passed.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use nexus_exchange::Named;
use signal_flow::{Address, Delivered, FlowNexus, Minutes, Refusal, Reminder_Data, RequestId};

use crate::delivery::{Delivering, Reaching};
use crate::index::{By, Flows, Indexing};
use crate::matrix::{Due, Moment, Remembering, Row};
use crate::reopening::Attending;

pub trait Reminding {
    /// Keeps a reminder, and gives it once its minutes have passed, unless it
    /// is taken away before.
    fn remind(
        &self,
        id: RequestId,
        address: Address,
        minutes: &Minutes,
        string: String,
    ) -> Result<(), Refusal>;

    /// Waits for every reminder kept, and stays by every running flow, as the
    /// Nexus starts.
    fn resume(&self) -> Result<(), Refusal>;
}

impl Reminding for Flows {
    fn remind(
        &self,
        id: RequestId,
        address: Address,
        minutes: &Minutes,
        string: String,
    ) -> Result<(), Refusal> {
        let due = Due {
            request_id: id,
            address,
            moment: Moment(Moment::now().0 + minutes.0 * 60),
            string,
        };
        self.matrix().write(due.clone())?;
        self.wait(due);
        Ok(())
    }

    fn resume(&self) -> Result<(), Refusal> {
        for due in self.matrix().every::<Due>()? {
            self.wait(due);
        }
        for Row(row) in self.matrix().every()? {
            let running = row.current_option.iter();
            running.for_each(|current| self.attend(&current.flow_id));
        }
        Ok(())
    }
}

/// A reminder, until it is due.
trait Waiting {
    fn wait(&self, due: Due);

    fn give(&self, due: &Due) -> Result<(), Refusal>;
}

impl Waiting for Flows {
    fn wait(&self, due: Due) {
        let flows = self.clone();
        std::thread::spawn(move || {
            let left = due.moment.0 - Moment::now().0;
            std::thread::sleep(Duration::from_secs(u64::try_from(left).unwrap_or_default()));
            flows.give(&due).noted();
        });
    }

    fn give(&self, due: &Due) -> Result<(), Refusal> {
        let Some(due) = self.matrix().take::<Due>(&due.request_id.0)? else {
            return Ok(());
        };
        let reminder = Delivered::Reminder(Reminder_Data {
            request_id: due.request_id,
            string: due.string,
        });
        self.deliver(By::Address(&due.address), vec![reminder], Reaching::Sending)
    }
}

pub trait Telling {
    fn now() -> Self;
}

impl Telling for Moment {
    fn now() -> Self {
        let elapsed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        Self(i64::try_from(elapsed.as_secs()).unwrap_or(i64::MAX))
    }
}

/// What is done with nobody waiting for its answer: a refusal is written in
/// the Nexus's journal.
pub trait Noted {
    fn noted(self);
}

impl Noted for Result<(), Refusal> {
    fn noted(self) {
        if let Err(refusal) = self {
            eprintln!("{}: {refusal:?}", FlowNexus::title().0);
        }
    }
}
