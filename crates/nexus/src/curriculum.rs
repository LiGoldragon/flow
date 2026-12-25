//! Curriculum, which composes a flow's two prompts from its modules.

use std::os::unix::net::UnixStream;
use std::time::Duration;

use meta_signal_flow::Curriculum;
use nexus_exchange::ExchangeError;
use nexus_querying::{ExchangeFollowing, Patience, Querying, QueryingConnection};
use signal::{ContractDigest, Contracted, FrameCapacity, Handshake};
use signal_curriculum_nexus::{ETHOS, Input, Output, StartupComposition, StartupSelection};
use signal_flow::Refusal;

/// The most a flow's two prompts may take, in bytes.
const COMPOSITION: usize = 8 << 20;

/// Curriculum's own input. The Curriculum that runs names its contract by the
/// digest of its text, and is greeted by it.
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
struct Call(Input);

impl Contracted for Call {
    const CONTRACT_DIGEST: ContractDigest = Handshake::of_source(ETHOS).contract_digest;
}

pub trait Composing {
    fn compose(&self, selection: StartupSelection) -> Result<StartupComposition, Refusal>;
}

impl Composing for Curriculum {
    fn compose(&self, selection: StartupSelection) -> Result<StartupComposition, Refusal> {
        match self.asked(Call(Input::ComposeStartup(selection))) {
            Ok(Some(Output::StartupComposed(composition))) => Ok(composition),
            Ok(Some(Output::Rejected(refusal))) => Err(Refusal::Curriculum(refusal)),
            Ok(_) => Err(Refusal::CurriculumUnread(String::new())),
            Err(error) => Err(Refusal::CurriculumUnread(error.to_string())),
        }
    }
}

/// One call on Curriculum's socket, with the answer it has.
trait Asking {
    fn asked(&self, call: Call) -> Result<Option<Output>, ExchangeError>;
}

impl Asking for Curriculum {
    fn asked(&self, call: Call) -> Result<Option<Output>, ExchangeError> {
        let bound = Duration::from_millis(u64::try_from(self.call_timeout.0).unwrap_or_default());
        let mut connection = QueryingConnection::<Call, Output>::greeted(
            UnixStream::connect(&self.socket_path.0)?,
            Patience::Progress(bound),
            FrameCapacity::from(COMPOSITION),
        )?;
        connection.open(call)?;
        let mut answer = None;
        connection.follow(|output| {
            answer = Some(output);
            Ok::<_, ExchangeError>(())
        })?;
        Ok(answer)
    }
}
