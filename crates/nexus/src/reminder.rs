//! What a permaflow is told once its minutes have passed.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use flow_emission::Reaching;
use signal_flow::{Address, Delivered, Minutes, Refusal, Reminder_Data, RequestId};

use crate::index::{By, Flows, Indexing};
use crate::mail::{Delivering, Tending};
use crate::matrix::{Due, Moment, Remembering};

pub trait Reminding {
    /// Keeps a reminder, and waits for it.
    fn remind(
        &self,
        id: RequestId,
        address: Address,
        minutes: &Minutes,
        string: String,
    ) -> Result<(), Refusal>;

    /// Gives a reminder once it is due, unless it is taken away before. Where
    /// nothing runs at its address it is given to nobody.
    fn wait(&self, due: Due);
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

    fn wait(&self, due: Due) {
        let flows = self.clone();
        std::thread::spawn(move || {
            let left = due.moment.0 - Moment::now().0;
            std::thread::sleep(Duration::from_secs(u64::try_from(left).unwrap_or_default()));
            let taken = flows.matrix().take::<Due>(&due.request_id.0);
            if taken == Ok(true) {
                let reminder = Delivered::Reminder(Reminder_Data {
                    request_id: due.request_id,
                    string: due.string,
                });
                let to = flows.row(By::Address(&due.address));
                if let Ok(to) = to.map(|row| row.permaflow_id)
                    && flows.admit(&to, reminder, Reaching::Sending).is_ok()
                {
                    flows.tended(to, None);
                }
            }
        });
    }
}

trait Telling {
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
