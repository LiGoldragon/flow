//! A meta call as a thread wrote it before Flow 0.96, a faculty named as a
//! Role carrying its Domain, `Design.System`. The current form is read
//! first; if it fails, the form of Flow 0.95 is read as meta 0.138, by that
//! contract's own codec, and sent to the Nexus's retained 0.138 entrance,
//! where the name is journaled as amiss and read as the current Faculty.

use crate::Invocation;
use datom_codec::{Actualizing, Budget, Potential};
use flow_ethos::MetaSocketPath;
use meta_signal_flow::Input;

/// One call: in the current form, or in the form of Flow 0.95.
#[derive(Clone, Debug, PartialEq)]
pub enum MetaCall {
    Current(Invocation),
    Meta138(Invocation138),
}

/// A call in meta 0.138, to the socket the current call would reach.
#[derive(Clone, Debug, PartialEq)]
pub struct Invocation138 {
    pub meta_socket_path: MetaSocketPath,
    pub input: meta_signal_flow_138::Input,
}

/// One inline Input, read in the current form, or else as meta 0.138.
pub enum ReadMetaInput {
    Current(Input),
    Meta138(meta_signal_flow_138::Input),
}

/// Either failing, the current form's error is answered.
pub trait ReadsMetaInput {
    fn meta_input(self, budget: &mut Budget) -> Result<ReadMetaInput, String>;
}

impl ReadsMetaInput for String {
    fn meta_input(self, budget: &mut Budget) -> Result<ReadMetaInput, String> {
        let mut before_budget = *budget;
        match Potential::<Input>::from(self.clone()).actualize(budget) {
            Ok(input) => Ok(ReadMetaInput::Current(input)),
            Err(current) => Potential::<meta_signal_flow_138::Input>::from(self)
                .actualize(&mut before_budget)
                .ok()
                .filter(|input| !matches!(input, meta_signal_flow_138::Input::Restart(_)))
                .map(ReadMetaInput::Meta138)
                .ok_or_else(|| format!("invalid Flow meta Input: {current:?}")),
        }
    }
}

/// The call a read input makes at a socket.
pub trait CallsAt {
    fn call_at(self, meta_socket_path: MetaSocketPath) -> MetaCall;
}

impl CallsAt for ReadMetaInput {
    fn call_at(self, meta_socket_path: MetaSocketPath) -> MetaCall {
        match self {
            ReadMetaInput::Current(input) => MetaCall::Current(Invocation {
                meta_socket_path,
                input,
            }),
            ReadMetaInput::Meta138(input) => MetaCall::Meta138(Invocation138 {
                meta_socket_path,
                input,
            }),
        }
    }
}
