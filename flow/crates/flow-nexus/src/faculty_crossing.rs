//! A faculty's name as the contracts before Flow 0.96 wrote it, a Role
//! carrying its Domain, `Design.System`, and as it is now, a Faculty of two
//! fields, `{ Design System }`.
//!
//! Each form is read and written by its own generated codec. A name crosses
//! between them word by word, through each open enum's own constructor, and
//! its text is never parsed by hand. A retained entrance that reads a name in
//! the former form journals the reading as amiss and goes on: everything the
//! Nexus prints is in the current form.

use crate::flow_text::WritesFlowDatom as _;
use flow_ethos::{Domain, Faculty, OpenEnum, Role};

/// A word of a name that the other form's open enum refuses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NameRefused(pub String);

impl std::fmt::Display for NameRefused {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "the faculty name word {} is refused", self.0)
    }
}

/// A name in a former form, read as the Faculty it names.
pub(crate) trait BecomesFaculty {
    fn faculty(&self) -> Result<Faculty, NameRefused>;
    /// The name as its own form's codec writes it.
    fn written(&self) -> String;
}

/// A Faculty, written in a former form for a peer that reads only it.
pub(crate) trait BecomesFormerName<Former> {
    fn former_name(&self) -> Result<Former, NameRefused>;
}

/// A name read in a former form is journaled once, as amiss, with the form
/// it was read in and the Faculty it was read as.
pub(crate) trait JournalsFormerName {
    fn journal_former_name(&self, entrance: &str) -> Result<Faculty, NameRefused>;
}

impl<Former: BecomesFaculty> JournalsFormerName for Former {
    fn journal_former_name(&self, entrance: &str) -> Result<Faculty, NameRefused> {
        let faculty = self.faculty()?;
        eprintln!(
            "flow-nexus: amiss: {entrance} read the faculty name {} in its form before 0.96; read as {}",
            self.written(),
            faculty.flow_datom()
        );
        Ok(faculty)
    }
}

trait ReadsNameWord: Sized {
    fn from_name_word(name: &str) -> Result<Self, NameRefused>;
}

impl<Enum: OpenEnum<Carried = ()>> ReadsNameWord for Enum {
    fn from_name_word(name: &str) -> Result<Self, NameRefused> {
        Self::named(name, ()).map_err(|_| NameRefused(name.to_owned()))
    }
}

/// The two crossings for one frozen flow-ethos whose Role carries its Domain.
macro_rules! crosses_names_of {
    ($frozen:ident) => {
        impl BecomesFaculty for $frozen::Role {
            fn faculty(&self) -> Result<Faculty, NameRefused> {
                Ok(Faculty {
                    role: Role::from_name_word(self.variant_name())?,
                    domain: Domain::from_name_word(self.carried().variant_name())?,
                })
            }

            fn written(&self) -> String {
                self.flow_datom()
            }
        }

        impl BecomesFormerName<$frozen::Role> for Faculty {
            fn former_name(&self) -> Result<$frozen::Role, NameRefused> {
                let domain = <$frozen::Domain>::named(self.domain.variant_name(), ())
                    .map_err(|_| NameRefused(self.domain.variant_name().to_owned()))?;
                <$frozen::Role>::named(self.role.variant_name(), domain)
                    .map_err(|_| NameRefused(self.role.variant_name().to_owned()))
            }
        }
    };
}

use retained_flow_ethos_role_names as role_names;
crosses_names_of!(role_names);

/// The flow-ethos of Flow 0.79, which the 0.79 store records are built on, writes its
/// Role and Domain by hand rather than generating them, with the same form,
/// `Design.System`.
mod harness_features {
    use super::{BecomesFaculty, BecomesFormerName, NameRefused, ReadsNameWord};
    use flow_ethos::{Domain, Faculty, OpenEnum, Role};
    use retained_flow_ethos_harness_features::{self as frozen, Extensible};

    impl BecomesFaculty for frozen::Role {
        fn faculty(&self) -> Result<Faculty, NameRefused> {
            Ok(Faculty {
                role: Role::from_name_word(Extensible::variant_name(self))?,
                domain: Domain::from_name_word(Extensible::variant_name(self.domain()))?,
            })
        }

        fn written(&self) -> String {
            self.to_string()
        }
    }

    impl BecomesFormerName<frozen::Role> for Faculty {
        fn former_name(&self) -> Result<frozen::Role, NameRefused> {
            let refused = |word: &str| NameRefused(word.to_owned());
            let domain: frozen::Domain = self
                .domain
                .variant_name()
                .parse()
                .map_err(|_| refused(self.domain.variant_name()))?;
            let role: frozen::VariantName = self
                .role
                .variant_name()
                .parse()
                .map_err(|_| refused(self.role.variant_name()))?;
            Ok(frozen::Role::new(role, domain))
        }
    }
}

/// The projections of the name types a retained entrance carries: a Role
/// that stood for a name, Target, MessageSender and a directory entry. A
/// name an old peer wrote is journaled as amiss as it is read; a name the
/// Nexus answers an old peer with is written in that peer's form.
macro_rules! projects_names_of {
    ($frozen:ident) => {
        impl crate::retained_ordinary::ProjectsToCurrent for $frozen::Role {
            type Current = Faculty;
            fn to_current(&self) -> Result<Faculty, crate::retained_ordinary::ProjectionFailure> {
                Ok(self.journal_former_name(RETAINED_ENTRANCE)?)
            }
        }

        impl crate::retained_ordinary::ProjectsToOld<$frozen::Role> for Faculty {
            fn to_old(&self) -> Result<$frozen::Role, crate::retained_ordinary::ProjectionFailure> {
                Ok(self.former_name()?)
            }
        }

        impl crate::retained_ordinary::ProjectsToCurrent for $frozen::Target {
            type Current = flow_ethos::Target;
            fn to_current(
                &self,
            ) -> Result<flow_ethos::Target, crate::retained_ordinary::ProjectionFailure> {
                use crate::retained_ordinary::cross;
                Ok(match self {
                    $frozen::Target::Named(role) => {
                        flow_ethos::Target::Named(role.journal_former_name(RETAINED_ENTRANCE)?)
                    }
                    $frozen::Target::Addressed(address) => {
                        flow_ethos::Target::Addressed(cross!(address))
                    }
                })
            }
        }

        impl crate::retained_ordinary::ProjectsToOld<$frozen::Target> for flow_ethos::Target {
            fn to_old(
                &self,
            ) -> Result<$frozen::Target, crate::retained_ordinary::ProjectionFailure> {
                use crate::retained_ordinary::cross;
                Ok(match self {
                    flow_ethos::Target::Named(faculty) => {
                        $frozen::Target::Named(faculty.former_name()?)
                    }
                    flow_ethos::Target::Addressed(address) => {
                        $frozen::Target::Addressed(cross!(address))
                    }
                })
            }
        }

        impl crate::retained_ordinary::ProjectsToCurrent for $frozen::MessageSender {
            type Current = flow_ethos::MessageSender;
            fn to_current(
                &self,
            ) -> Result<flow_ethos::MessageSender, crate::retained_ordinary::ProjectionFailure>
            {
                use crate::retained_ordinary::cross;
                use flow_ethos::MessageSender as Now;
                use $frozen::MessageSender as Then;
                Ok(match self {
                    Then::Named(role) => Now::Named(role.journal_former_name(RETAINED_ENTRANCE)?),
                    Then::Addressed(address) => Now::Addressed(cross!(address)),
                    Then::Flow => Now::Flow,
                    Then::Unbound => Now::Unbound,
                    Then::Unknown => Now::Unknown,
                })
            }
        }

        impl crate::retained_ordinary::ProjectsToOld<$frozen::MessageSender>
            for flow_ethos::MessageSender
        {
            fn to_old(
                &self,
            ) -> Result<$frozen::MessageSender, crate::retained_ordinary::ProjectionFailure> {
                use crate::retained_ordinary::cross;
                use flow_ethos::MessageSender as Now;
                use $frozen::MessageSender as Then;
                Ok(match self {
                    Now::Named(faculty) => Then::Named(faculty.former_name()?),
                    Now::Addressed(address) => Then::Addressed(cross!(address)),
                    Now::Flow => Then::Flow,
                    Now::Unbound => Then::Unbound,
                    Now::Unknown => Then::Unknown,
                })
            }
        }

        impl crate::retained_ordinary::ProjectsToOld<$frozen::FacultyDirectoryEntry>
            for flow_ethos::FacultyDirectoryEntry
        {
            fn to_old(
                &self,
            ) -> Result<$frozen::FacultyDirectoryEntry, crate::retained_ordinary::ProjectionFailure>
            {
                use crate::retained_ordinary::cross;
                Ok($frozen::FacultyDirectoryEntry {
                    faculty_id: cross!(&self.faculty_id),
                    address: cross!(&self.address),
                    role: self.faculty.former_name()?,
                    former: $frozen::Former(
                        self.former
                            .0
                            .iter()
                            .map(BecomesFormerName::<$frozen::Role>::former_name)
                            .collect::<Result<_, _>>()?,
                    ),
                    model: cross!(&self.model),
                    codex_server_option: cross!(&self.codex_server_option),
                })
            }
        }
    };
}

/// Who read a name in its former form, as the journal names it: every
/// retained entrance reads its names through these projections.
const RETAINED_ENTRANCE: &str = "a retained entrance";

projects_names_of!(role_names);

/// A name the contracts on the former flow-ethos wrapped as their Faculty,
/// a newtype of the Role: ordinary 0.87 and 0.88 list faculties by it, and
/// meta 0.138 delivers and amends by it.
impl crate::retained_ordinary::ProjectsToCurrent for role_names::Faculty {
    type Current = Faculty;
    fn to_current(&self) -> Result<Faculty, crate::retained_ordinary::ProjectionFailure> {
        Ok(self.0.journal_former_name(RETAINED_ENTRANCE)?)
    }
}

impl crate::retained_ordinary::ProjectsToOld<role_names::Faculty> for Faculty {
    fn to_old(&self) -> Result<role_names::Faculty, crate::retained_ordinary::ProjectionFailure> {
        Ok(role_names::Faculty(self.former_name()?))
    }
}

mod harness_features_names {
    use super::{BecomesFormerName, JournalsFormerName, RETAINED_ENTRANCE};
    use flow_ethos::Faculty;
    use retained_flow_ethos_harness_features as harness_features;
    projects_names_of!(harness_features);
}
