//! The Nexus logs each Send it admits on one line: the logical delivery
//! request's kind and the time of admission, in Unix seconds to the
//! millisecond.

use crate::admission::{Admission, LogsAdmission};
use flow_ethos::{DonePayload, Historical_Data, Request};
use std::time::{Duration, UNIX_EPOCH};

#[test]
fn every_admission_names_its_kind_and_time() {
    for (request, kind) in [
        (Request::Order("Draft it.".into()), "Order"),
        (Request::Notice("Noted.".into()), "Notice"),
        (Request::Task("Answer with one word.".into()), "Task"),
        (
            Request::Done(DonePayload::Historical(Historical_Data {
                delivery_id: flow_ethos::DeliveryId(42),
                string: "Done.".into(),
            })),
            "Done",
        ),
    ] {
        assert_eq!(
            Admission {
                request: &request,
                at: UNIX_EPOCH + Duration::from_millis(1_793_329_027_500),
            }
            .log_line(),
            format!("flow-nexus: admitted {kind} at 1793329027.500")
        );
    }
}
