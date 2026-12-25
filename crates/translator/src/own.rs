//! A flow's own way to the Nexus: its hook and its MCP server send in Signal,
//! over the link made for the flow, connected anew at each call.

use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::Duration;

use flow_emission::{FLOW_ID, FLOW_SOCKET};
use nexus_exchange::{ExchangeError, Unasked};
use nexus_querying::{ExchangeFollowing, Patience, Querying, QueryingConnection};
use signal::FrameCapacity;
use signal_flow::{FlowId, Input, Output, call};

/// How long an answer that has begun may stand still.
const STANDSTILL: Duration = Duration::from_secs(10);

pub struct Own {
    pub flow_id: FlowId,
    pub socket: PathBuf,
}

pub trait Reaching: Sized {
    /// The flow this process runs in, as its environment names it.
    fn of_process() -> Result<Self, std::env::VarError>;

    fn ask(&self, input: Input) -> Result<Output, ExchangeError>;
}

impl Reaching for Own {
    fn of_process() -> Result<Self, std::env::VarError> {
        Ok(Self {
            flow_id: FlowId(std::env::var(FLOW_ID)?),
            socket: std::env::var(FLOW_SOCKET)?.into(),
        })
    }

    fn ask(&self, input: Input) -> Result<Output, ExchangeError> {
        let mut connection = QueryingConnection::<call::Input, call::Output>::greeted(
            UnixStream::connect(&self.socket)?,
            Patience::Progress(STANDSTILL),
            FrameCapacity::from(signal::MAXIMUM_SIGNAL_BYTES),
        )?;
        connection.open(call::Input::FromFlowId(call::FromFlowId_Data {
            flow_id_option: Some(self.flow_id.clone()),
            query: input,
        }))?;
        let mut answer = None;
        connection.follow(|call::Output::Answered(output)| {
            answer = Some(output);
            Ok::<_, ExchangeError>(())
        })?;
        answer.ok_or(ExchangeError::Unexpected(Unasked::ClosedBeforeEnd))
    }
}
