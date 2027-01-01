//! Curriculum, a Nexus as this one is, called on its socket, in signal: it
//! composes a permaflow's two prompts from its modules.

use std::error::Error;
use std::os::unix::net::UnixStream;
use std::time::Duration;

use meta_signal_flow::Settings;
use nexus::Unobserved;
use nexus_querying::{ExchangeFollowing, Patience, Querying, QueryingConnection};
use signal::{ContractDigest, FrameCapacity, Greeting};
use signal_curriculum_nexus::{
    CallerFaculty, FacultyDomain, FacultyRole, Input, Output, StartupComposition, StartupSelection,
    SystemModules, Target, UserModules,
};
use signal_flow::{Permaflow, Refusal};

use crate::permaflow::Continuing;

pub trait Composing {
    /// The system prompt and the first prompt of this permaflow's next flow. Of its
    /// address Curriculum has two words, and gives them back as they are.
    fn compose(&self, row: &Permaflow, target: &Target) -> Result<StartupComposition, Refusal>;
}

impl Composing for Settings {
    fn compose(&self, row: &Permaflow, target: &Target) -> Result<StartupComposition, Refusal> {
        let address = row.address()?;
        let modules = row.configuration.modules.0.iter().cloned();
        let (system, user) =
            modules.partition(|module| self.system_kinds.0.contains(&module.module_kind));
        let asked = self.asked(Call(Input::ComposeStartup(StartupSelection {
            caller_faculty: CallerFaculty {
                faculty_role: FacultyRole(address.role.0.clone()),
                faculty_domain: FacultyDomain(address.function.0.clone()),
            },
            target: target.clone(),
            system_modules: SystemModules(system),
            user_modules: UserModules(user),
            flow_id_vector: Vec::new(),
        })));
        match asked {
            Ok(Some(Output::StartupComposed(composed))) => Ok(composed),
            Ok(Some(Output::Rejected(refusal))) => Err(Refusal::CurriculumRefusal(refusal)),
            Ok(_) => Err(Refusal::Unobserved(Unobserved::Unanswered)),
            Err(error) => Err(Refusal::CurriculumUnread(error.to_string())),
        }
    }
}

/// Curriculum's own input, with the generated greeting of its paired release.
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
struct Call(Input);

impl Greeting for Call {
    const GREETING: ContractDigest = <Input as Greeting>::GREETING;
}

/// One call on Curriculum's socket, with the answer it has.
trait Asking {
    fn asked(&self, call: Call) -> Result<Option<Output>, Box<dyn Error>>;
}

impl Asking for Settings {
    fn asked(&self, call: Call) -> Result<Option<Output>, Box<dyn Error>> {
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
            Ok::<_, Box<dyn Error>>(())
        })?;
        Ok(answer)
    }
}
