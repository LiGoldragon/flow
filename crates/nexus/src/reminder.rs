//! What a permaflow is told once its minutes have passed.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use flow_emission::{Reaching, Undone};
use signal_flow::{Address, Delivered, Minutes, Refusal, Reminder_Data, RequestId};

use crate::delivery::{Calling, Delivering, Mailing};
use crate::index::{By, Flows, Indexing};
use crate::matrix::{Due, Moment, Remembering};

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

    /// Waits for every reminder kept, as the Nexus starts.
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
            moment: Moment(Moment::now().0.saturating_add(minutes.0.saturating_mul(60))),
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
        self.resume_mail()
    }
}

/// A reminder, until it is given.
trait Waiting {
    /// Gives it once it is due. Where it could not be given, as while Herdr is
    /// not up, the journal says why, once, and it is given as soon as it can
    /// be.
    fn wait(&self, due: Due);

    /// Takes the reminder away once it is given, or not begun, or where there
    /// is nobody to give it to.
    fn give(&self, due: &Due) -> Result<(), Refusal>;
}

impl Waiting for Flows {
    fn wait(&self, due: Due) {
        let flows = self.clone();
        std::thread::spawn(move || {
            let left = due.moment.0 - Moment::now().0;
            std::thread::sleep(Duration::from_secs(u64::try_from(left).unwrap_or_default()));
            let mut said = Ok(());
            while let given @ Err(_) = flows.give(&due) {
                if given != said {
                    said = given.clone();
                    flows.note(
                        &due.address,
                        Undone::Reminding(due.request_id.clone()),
                        given,
                    );
                }
                let wait = flows.settings().reminder_wait.0;
                std::thread::sleep(Duration::from_millis(
                    u64::try_from(wait).unwrap_or_default(),
                ));
            }
        });
    }

    fn give(&self, due: &Due) -> Result<(), Refusal> {
        let id = &due.request_id;
        if self.matrix().one::<Due>(&id.0)?.is_none() {
            return Ok(());
        }
        let reminder = Delivered::Reminder(Reminder_Data {
            request_id: id.clone(),
            string: due.string.clone(),
        });
        let given = self.deliver(By::Address(&due.address), vec![reminder], Reaching::Sending);
        if let Ok(()) | Err(Refusal::Down(_) | Refusal::Unbegun | Refusal::UnknownAddress(_)) =
            given
        {
            self.matrix().take::<Due>(&id.0)?;
        }
        given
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
