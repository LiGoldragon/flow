//! A flow's own way to its translator, over the link made for the flow.

use flow_emission::FLOW_SOCKET;
use translator_client::{TextClient, TextLane};

pub trait Reaching: Sized {
    /// From the flow this process runs in, as its environment names it.
    fn of_process() -> Result<Self, std::env::VarError>;
}

impl Reaching for TextClient {
    fn of_process() -> Result<Self, std::env::VarError> {
        Ok(Self {
            socket: std::env::var(FLOW_SOCKET)?.into(),
            lane: TextLane::PublicText,
            admission_limit: signal::MAXIMUM_SIGNAL_BYTES,
        })
    }
}
