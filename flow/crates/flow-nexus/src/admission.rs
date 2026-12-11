//! The line the Nexus logs for each Send it admits: the request's kind and
//! the time of admission in Unix seconds to the millisecond.

use flow_ethos::Request;
use std::time::{SystemTime, UNIX_EPOCH};

/// One Send the Nexus admitted.
pub(crate) struct Admission<'admitted> {
    pub(crate) request: &'admitted Request,
    pub(crate) at: SystemTime,
}

pub(crate) trait LogsAdmission {
    fn log_line(&self) -> String;
}

/// The request's variant, as its datom heads it.
trait NamesRequestKind {
    fn kind(&self) -> &'static str;
}

impl NamesRequestKind for Request {
    fn kind(&self) -> &'static str {
        match self {
            Request::Order(_) => "Order",
            Request::Question(_) => "Question",
            Request::Living(_) => "Living",
            Request::Result(_) => "Result",
            Request::Notice(_) => "Notice",
            Request::Task(_) => "Task",
            Request::Done(_) => "Done",
            Request::Reminder(_) => "Reminder",
        }
    }
}

impl LogsAdmission for Admission<'_> {
    fn log_line(&self) -> String {
        let since = self.at.duration_since(UNIX_EPOCH).unwrap_or_default();
        let at = format!("{}.{:03}", since.as_secs(), since.subsec_millis());
        format!("flow-nexus: admitted {} at {at}", self.request.kind())
    }
}
