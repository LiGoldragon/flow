//! What a permaflow is told once its minutes have passed.

use std::sync::mpsc::Receiver;
use std::thread::spawn;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use signal_flow::{Delivered, Minutes, Refusal, Reminder_Data};

use crate::index::{Flows, Indexing};
use crate::mail::Tending;
use crate::matrix::{Moment, Row};

pub trait Reminding {
    /// Gives each reminder once it is due, unless it is taken away before: it
    /// waits for the first of them, or until the bell is rung.
    fn remind(&self, bell: Receiver<()>);

    /// Rings it, as there may be another.
    fn reminding(&self);

    /// Gives those that are due: where nothing runs, to nobody.
    fn give_due(&self) -> Result<(), Refusal>;
}

impl Reminding for Flows {
    fn remind(&self, bell: Receiver<()>) {
        let flows = self.clone();
        spawn(move || {
            loop {
                let rows = flows.rows();
                let dues = rows.iter().flat_map(|row| &row.due_vector);
                let first = dues.map(|due| due.moment.0).min();
                let wait = match first.map(|first| first - Moment::now().0) {
                    Some(left @ 1..) => Duration::from_secs(left.unsigned_abs()),
                    Some(_) if flows.give_due().is_ok() => continue,
                    _ => Duration::MAX,
                };
                let _ = bell.recv_timeout(wait);
            }
        });
    }

    fn reminding(&self) {
        let _ = self.bell().send(());
    }

    fn give_due(&self) -> Result<(), Refusal> {
        let now = Moment::now().0;
        let given = self.change(|rows| {
            let mut given = Vec::new();
            for Row {
                permaflow,
                due_vector,
                ..
            } in rows
            {
                let due = due_vector.extract_if(.., |due| due.moment.0 <= now);
                let due = due.map(|due| {
                    Delivered::Reminder(Reminder_Data {
                        request_id: due.request_id,
                        string: due.string,
                    })
                });
                let due: Vec<_> = due.collect();
                if permaflow.current_option.is_some() && !due.is_empty() {
                    permaflow.waiting.0.extend(due);
                    given.push(permaflow.permaflow_id.clone());
                }
            }
            Ok(given)
        })?;
        for id in given {
            self.tended(id);
        }
        Ok(())
    }
}

pub trait Timing {
    fn now() -> Self;

    /// Once these minutes have passed.
    fn after(minutes: &Minutes) -> Self;
}

impl Timing for Moment {
    fn now() -> Self {
        let elapsed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        Self(i64::try_from(elapsed.as_secs()).unwrap_or(i64::MAX))
    }

    fn after(minutes: &Minutes) -> Self {
        Self(Self::now().0.saturating_add(minutes.0.saturating_mul(60)))
    }
}
