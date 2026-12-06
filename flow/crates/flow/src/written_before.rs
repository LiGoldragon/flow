//! A call as a thread wrote it before a message named no priority:
//! `Send.{ { Psyche core Opus } Soft.Notice.«…» }`. Read while threads taught
//! the old form have not yet refreshed. It is read as ordinary 0.79, the
//! contract it was written in, and sent to the Nexus's retained 0.79
//! entrance, so it keeps its kind, the priority it wrote and its 0.79 reply.

use crate::Invocation;
use datom_codec::{Actualizing, Budget, Potential};
use flow_ethos::OrdinarySocketPath;
use signal_flow::Input;

/// One call: in the current form, or in the form written before.
#[derive(Clone, Debug, PartialEq)]
pub enum FlowCall {
    Current(Invocation),
    WrittenBefore(InvocationWrittenBefore),
}

/// A call in ordinary 0.79, to the socket the current call would reach.
#[derive(Clone, Debug, PartialEq)]
pub struct InvocationWrittenBefore {
    pub ordinary_socket_path: OrdinarySocketPath,
    pub input: signal_flow_079::Input,
}

/// One inline Input, read in the current form, or else as ordinary 0.79.
pub enum ReadInput {
    Current(Input),
    WrittenBefore(signal_flow_079::Input),
}

/// Either failing, the current form's error is answered.
pub trait ReadsFlowInput {
    fn flow_input(self, budget: &mut Budget) -> Result<ReadInput, String>;
}

impl ReadsFlowInput for String {
    fn flow_input(self, budget: &mut Budget) -> Result<ReadInput, String> {
        let mut before_budget = *budget;
        match Potential::<Input>::from(self.clone()).actualize(budget) {
            Ok(input) => Ok(ReadInput::Current(input)),
            Err(current) => Potential::<signal_flow_079::Input>::from(self)
                .actualize(&mut before_budget)
                .map(ReadInput::WrittenBefore)
                .map_err(|_| format!("invalid Flow Input: {current:?}")),
        }
    }
}

/// The call a read input makes at a socket.
pub trait CallsAt {
    fn call_at(self, ordinary_socket_path: OrdinarySocketPath) -> FlowCall;
}

impl CallsAt for ReadInput {
    fn call_at(self, ordinary_socket_path: OrdinarySocketPath) -> FlowCall {
        match self {
            ReadInput::Current(input) => FlowCall::Current(Invocation {
                ordinary_socket_path,
                input,
            }),
            ReadInput::WrittenBefore(input) => {
                FlowCall::WrittenBefore(InvocationWrittenBefore {
                    ordinary_socket_path,
                    input,
                })
            }
        }
    }
}
