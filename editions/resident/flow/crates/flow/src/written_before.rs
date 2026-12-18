//! A call as a thread wrote it before the form of today: with a priority,
//! `Send.{ { Psyche core Opus } Soft.Notice.«…» }`, or with a faculty named as
//! a Role carrying its Domain, `Send.{ Design.System Notice.«…» }`. Read while
//! threads taught the old form have not yet refreshed. The current form is
//! read first; if it fails, the form of Flow 0.95 (ordinary 0.88), then the
//! form before a message named no priority (ordinary 0.79). Each is read by
//! its contract's own codec, and sent to the Nexus's retained entrance of its
//! form, so it keeps its kind and is answered in its own contract.

use crate::Invocation;
use crate::expected_form::Refusable;
use datom_codec::{Actualizing, Budget, Potential};
use flow_ethos::OrdinarySocketPath;
use signal_flow::Input;

/// One call: in the current form, or in the form written before.
#[derive(Clone, Debug, PartialEq)]
pub enum FlowCall {
    Current(Invocation),
    Ordinary088(Invocation088),
    WrittenBefore(InvocationWrittenBefore),
}

/// A call in ordinary 0.88, to the socket the current call would reach.
#[derive(Clone, Debug, PartialEq)]
pub struct Invocation088 {
    pub ordinary_socket_path: OrdinarySocketPath,
    pub input: signal_flow_088::Input,
}

/// A call in ordinary 0.79, to the socket the current call would reach.
#[derive(Clone, Debug, PartialEq)]
pub struct InvocationWrittenBefore {
    pub ordinary_socket_path: OrdinarySocketPath,
    pub input: signal_flow_079::Input,
}

/// One inline Input, read in the current form, or else as ordinary 0.88, or
/// else as ordinary 0.79.
pub enum ReadInput {
    Current(Input),
    Ordinary088(signal_flow_088::Input),
    WrittenBefore(signal_flow_079::Input),
}

/// All failing, the current form's error is answered, with the form expected
/// where it failed.
pub trait ReadsFlowInput {
    fn flow_input(self, budget: &mut Budget) -> Result<ReadInput, String>;
}

impl ReadsFlowInput for String {
    fn flow_input(self, budget: &mut Budget) -> Result<ReadInput, String> {
        // Each reading starts from the budget the call was given.
        let mut ordinary_088_budget = *budget;
        let mut before_budget = *budget;
        match Potential::<Input>::from(self.clone()).actualize(budget) {
            Ok(input) => Ok(ReadInput::Current(input)),
            Err(current) => Potential::<signal_flow_088::Input>::from(self.clone())
                .actualize(&mut ordinary_088_budget)
                .ok()
                .filter(|input| !matches!(input, signal_flow_088::Input::Restart(_)))
                .map(ReadInput::Ordinary088)
                .or_else(|| {
                    Potential::<signal_flow_079::Input>::from(self.clone())
                        .actualize(&mut before_budget)
                        .ok()
                        .filter(|input| !matches!(input, signal_flow_079::Input::Restart(_)))
                        .map(ReadInput::WrittenBefore)
                })
                .ok_or_else(|| current.refusal(&self)),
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
            ReadInput::Ordinary088(input) => FlowCall::Ordinary088(Invocation088 {
                ordinary_socket_path,
                input,
            }),
            ReadInput::WrittenBefore(input) => FlowCall::WrittenBefore(InvocationWrittenBefore {
                ordinary_socket_path,
                input,
            }),
        }
    }
}
