//! The emission made on Curriculum, which composes a permaflow's two prompts
//! from its modules.

use std::os::unix::net::UnixStream;
use std::time::Duration;

use datom_codec::OpenEnum;
use nexus::Unobserved;
use nexus_exchange::ExchangeError;
use nexus_querying::{ExchangeFollowing, Patience, Querying, QueryingConnection};
use signal::{ContractDigest, Contracted, FrameCapacity, Handshake};
use signal_curriculum_nexus::{
    CallerFaculty, ETHOS, FacultyDomain, FacultyRole, Input, Output, StartupSelection,
    SystemModules, UserModules,
};
use signal_flow::Refusal;
use translator_contract::Emittable;

use crate::{Compose, Composed};

/// Curriculum's own input. The Curriculum that runs names its contract by the
/// digest of its text, and is greeted by it.
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
struct Call(Input);

impl Contracted for Call {
    const CONTRACT_DIGEST: ContractDigest = Handshake::of_source(ETHOS).contract_digest;
}

impl Emittable for Compose {
    type Outcome = Result<Composed, Refusal>;

    fn emit(&self) -> Result<Self::Outcome, Unobserved> {
        let modules = self.modules.0.iter().cloned();
        let (system, user) =
            modules.partition(|module| self.system_kinds.0.contains(&module.module_kind));
        let asked = self.asked(Call(Input::ComposeStartup(StartupSelection {
            caller_faculty: CallerFaculty {
                faculty_role: FacultyRole(self.address.role.capitalized()),
                faculty_domain: FacultyDomain(self.address.domain.capitalized()),
            },
            target: self.target.clone(),
            system_modules: SystemModules(system),
            user_modules: UserModules(user),
            flow_id_vector: Vec::new(),
        })));
        match asked {
            Ok(Some(Output::StartupComposed(composition))) => Ok(Ok(Composed {
                system_text: composition.system_text,
                user_text_option: Some(composition.user_text).filter(|text| !text.0.is_empty()),
            })),
            Ok(Some(Output::Rejected(refusal))) => Ok(Err(Refusal::Curriculum(refusal))),
            Ok(_) => Err(Unobserved::Unanswered),
            Err(error) => Ok(Err(Refusal::CurriculumUnread(error.to_string()))),
        }
    }
}

/// One call on Curriculum's socket, with the answer it has.
trait Asking {
    fn asked(&self, call: Call) -> Result<Option<Output>, ExchangeError>;
}

impl Asking for Compose {
    fn asked(&self, call: Call) -> Result<Option<Output>, ExchangeError> {
        let timeout = self.curriculum.call_timeout.0;
        let bound = Duration::from_millis(u64::try_from(timeout).unwrap_or_default());
        let mut connection = QueryingConnection::<Call, Output>::greeted(
            UnixStream::connect(&self.curriculum.socket_path.0)?,
            Patience::Progress(bound),
            FrameCapacity::from(signal::MAXIMUM_SIGNAL_BYTES),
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

/// A word of an address as Curriculum takes it, which knows none that begins
/// with a small letter.
trait Capitalized {
    fn capitalized(&self) -> String;
}

impl<Word: OpenEnum> Capitalized for Word {
    fn capitalized(&self) -> String {
        let (initial, rest) = self.variant_name().split_at(1);
        initial.to_uppercase() + rest
    }
}
