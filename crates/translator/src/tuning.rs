//! The tuning socket, the translator's own: a datom, what is to be held, and
//! its answer. The Nexus is not told of it.

use std::os::unix::net::{UnixListener, UnixStream};

use flow_emission::tuning::{Answerable, Input};
use flow_emission::{Own, Written};
use nexus_exchange::lane::{Frame, Kind, Lane, LaneReading, LaneWriting, Textual, TransportError};
use nexus_exchange::{ComponentName, ComponentTitle, Named};

use crate::read::Read;

/// What the tuning socket and the archive are named after.
pub struct FlowTuning;

impl Named for FlowTuning {
    fn name() -> ComponentName {
        ComponentName("flow-tuning".into())
    }

    fn title() -> ComponentTitle {
        ComponentTitle("Flow tuning".into())
    }
}

pub trait Tunable {
    /// Answers each connection, one after the other, until accepting fails.
    fn serve(&self, own: &Own) -> std::io::Result<()>;
}

impl Tunable for UnixListener {
    fn serve(&self, own: &Own) -> std::io::Result<()> {
        loop {
            if let Err(error) = self.accept()?.0.tune(own) {
                eprintln!("{error}");
            }
        }
    }
}

trait Tuning {
    fn tune(self, own: &Own) -> Result<(), TransportError>;
}

impl Tuning for UnixStream {
    fn tune(mut self, own: &Own) -> Result<(), TransportError> {
        let limit = signal::MAXIMUM_SIGNAL_BYTES;
        let (kind, answer) = match Input::read(&self.read_lane_frame(limit)?.text()?) {
            Ok(input) => (Kind::Answered, input.answer(own).written()),
            Err(unread) => (Kind::Failed, unread),
        };
        let frame = Frame {
            lane: Lane::PublicText,
            kind,
            payload: answer.into_bytes(),
        };
        self.write_lane_frame(&frame, limit)?;
        let ended = Frame {
            kind: Kind::Ended,
            payload: Vec::new(),
            ..frame
        };
        self.write_lane_frame(&ended, limit)
    }
}
