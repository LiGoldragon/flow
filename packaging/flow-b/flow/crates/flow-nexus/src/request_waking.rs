//! Request classification for the next turn of a running seat. The
//! historical names `WakesSleepingPermaflow`, `Delivery::Wake` and
//! `Delivery::Queue` remain for API and durable-data compatibility.
//! `Wake` means work eligible to start a turn in an already-running seat;
//! `Queue` may wait and travel with the next eligible work. Neither record
//! grants permission to start a new seat at a down address.
//!
//! An Order, Question, Task, Living, Result or Done is eligible. A Notice
//! waits unless an abrupt priority makes it due. A Reminder follows the
//! durable mark applied at admission. HardAbrupt interrupts; MiddleAbrupt
//! and Soft still use their own running-seat delivery boundaries.

use flow_ethos::Delivery;
use signal_flow::{Message, QueueEntry, Request, SendableMessage, SendableRequest};

/// Historical name for whether queued work can begin a turn in a running
/// seat at rest. It cannot start a seat.
pub trait WakesSleepingPermaflow {
    fn wakes_sleeping_permaflow(&self) -> bool;

    /// How work persists once admitted: Wake is due for a running seat,
    /// Queue may wait to be carried with other work.
    fn queued_delivery(&self) -> Delivery {
        if self.wakes_sleeping_permaflow() {
            Delivery::Wake
        } else {
            Delivery::Queue
        }
    }
}

impl WakesSleepingPermaflow for Request {
    fn wakes_sleeping_permaflow(&self) -> bool {
        match self {
            Request::Order(_)
            | Request::Question(_)
            | Request::Living(_)
            | Request::Result(_)
            | Request::Task(_)
            | Request::Done(_) => true,
            Request::Notice(_) | Request::Reminder(_) => false,
        }
    }
}

impl WakesSleepingPermaflow for Message {
    fn wakes_sleeping_permaflow(&self) -> bool {
        let (Message::HardAbrupt(request)
        | Message::MiddleAbrupt(request)
        | Message::Soft(request)) = self;
        request.wakes_sleeping_permaflow()
    }
}

impl WakesSleepingPermaflow for SendableRequest {
    fn wakes_sleeping_permaflow(&self) -> bool {
        match self {
            SendableRequest::Order(_)
            | SendableRequest::Question(_)
            | SendableRequest::Living(_)
            | SendableRequest::Result(_)
            | SendableRequest::Task(_)
            | SendableRequest::Done(_) => true,
            SendableRequest::Notice(_) => false,
        }
    }
}

impl WakesSleepingPermaflow for SendableMessage {
    fn wakes_sleeping_permaflow(&self) -> bool {
        let (SendableMessage::HardAbrupt(request)
        | SendableMessage::MiddleAbrupt(request)
        | SendableMessage::Soft(request)) = self;
        request.wakes_sleeping_permaflow()
    }
}

impl WakesSleepingPermaflow for QueueEntry {
    fn wakes_sleeping_permaflow(&self) -> bool {
        self.message.wakes_sleeping_permaflow() || self.delivery == Delivery::Wake
    }
}

/// Whether a queue has work eligible for a running seat at rest.
pub trait HoldsWakingRequest {
    fn holds_waking_request(&self) -> bool;
}

impl HoldsWakingRequest for [QueueEntry] {
    fn holds_waking_request(&self) -> bool {
        self.iter()
            .any(WakesSleepingPermaflow::wakes_sleeping_permaflow)
    }
}
