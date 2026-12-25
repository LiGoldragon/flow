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

use crate::generated::AnswerTimeout;

pub struct Own {
    pub flow_id: FlowId,
    pub socket: PathBuf,
}

pub trait Reaching: Sized {
    /// The flow this process runs in, as its environment names it.
    fn of_process() -> Result<Self, std::env::VarError>;

    fn ask(&self, input: Input, timeout: &AnswerTimeout) -> Result<Output, ExchangeError>;
}

impl Reaching for Own {
    fn of_process() -> Result<Self, std::env::VarError> {
        Ok(Self {
            flow_id: FlowId(std::env::var(FLOW_ID)?),
            socket: std::env::var(FLOW_SOCKET)?.into(),
        })
    }

    fn ask(&self, input: Input, timeout: &AnswerTimeout) -> Result<Output, ExchangeError> {
        let bound = Duration::from_millis(u64::try_from(timeout.0).unwrap_or_default());
        let mut connection = QueryingConnection::<call::Input, call::Output>::greeted(
            UnixStream::connect(&self.socket)?,
            Patience::Progress(bound),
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
