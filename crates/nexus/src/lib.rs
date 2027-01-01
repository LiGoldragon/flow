//! The Flow Nexus: the index of permaflows, and what is done with their flows.
//!
//! It takes and gives Signal alone. What it wants done in the world is an
//! emission, which its translator makes; what a person sets is in its Matrix.
//!
//! Two things are told it of a flow, each by one alone who knows: that a
//! prompt has reached it, by its harness's hook; that it rests, or is gone, by
//! Herdr.

mod answering;
mod curriculum;
mod index;
mod launch;
mod mail;
mod matrix;
mod permaflow;
mod reminder;

pub use answering::Asked;
pub use index::{By, Flows, Placed, Tabling};
pub use mail::Resuming;
pub use matrix::{
    Began, Begun, Due, FORMER, Matrix, Moment, Remembering, Row, Stand, Turning, Waits,
};
