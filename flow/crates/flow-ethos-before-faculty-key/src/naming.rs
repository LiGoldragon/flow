//! How a faculty is named on the wire while its old address is still read.
//!
//! A [`Target`] is whom a request is for: a faculty's name, `{ Design System }`,
//! or the present address it is stored under, `{ Psyche system Fable }`. A
//! [`MessageSender`] is who a delivered message is from, as its reader sees
//! it: a name, an address that has no name yet, or one of the three origins
//! that are no faculty. Each is written bare, told apart by its form: a name
//! is a struct of two fields, an address a struct of three, an origin a bare
//! word. Each form is read and written by its own generated codec; only the
//! choice among them is made here. Whether that choice is generated too is
//! an open question of design.

use crate::{Address, Faculty};

/// Whom a request is for. The Nexus resolves either form to the one faculty
/// before it does anything with the request.
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Target {
    /// A faculty's current name, or a name it has had.
    Named(Faculty),
    /// The address a faculty is stored under.
    Addressed(Address),
}

/// Who a delivered message is from, as its reader reads it.
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub enum MessageSender {
    /// A faculty, by its current name.
    Named(Faculty),
    /// A faculty that has no name yet, by its address.
    Addressed(Address),
    /// The Nexus itself.
    Flow,
    /// An admitted caller in no flow, the living at a shell among them.
    Unbound,
    /// An origin kept before Flow kept senders.
    Unknown,
}

#[cfg(feature = "datom")]
mod datom {
    use super::{MessageSender, Target};
    use crate::{Address, Faculty};
    use datom_codec::{
        Budget, Composing, Datom, Datomizable, Error, ErrorKind, ErrorRaising, Form, Path,
    };

    trait RefusesForm {
        fn refused_form(&self, expected: &str) -> Error;
    }

    impl RefusesForm for Datom {
        fn refused_form(&self, expected: &str) -> Error {
            Error::composition(
                self.path.clone(),
                ErrorKind::Form {
                    expected: expected.to_owned(),
                    found: datom_codec::Naming::form_name(&self.form).to_owned(),
                },
            )
        }
    }

    /// The fields of a struct form, by which a name, two, is told from an
    /// address, three.
    trait CountsFields {
        fn struct_fields(&self) -> Option<usize>;
    }

    impl CountsFields for Datom {
        fn struct_fields(&self) -> Option<usize> {
            match &self.form {
                Form::Struct(fields) => Some(fields.len()),
                _ => None,
            }
        }
    }

    /// `{ Design System }`, or `{ Psyche system Fable }`.
    impl Datomizable for Target {
        fn datomize(&self, at: Path) -> Datom {
            match self {
                Self::Named(faculty) => faculty.datomize(at),
                Self::Addressed(address) => address.datomize(at),
            }
        }
    }

    impl Composing for Target {
        fn compose(datom: &Datom, budget: &mut Budget) -> Result<Self, Error> {
            match datom.struct_fields() {
                Some(2) => Ok(Self::Named(Faculty::compose(datom, budget)?)),
                Some(3) => Ok(Self::Addressed(Address::compose(datom, budget)?)),
                _ => Err(datom.refused_form(
                    "a name, { Role Domain }, or an address, { Aspect Topic Model }",
                )),
            }
        }
    }

    /// `{ Design System }`, `{ Psyche system Fable }`, `Flow`, `Unbound` or
    /// `Unknown`.
    impl Datomizable for MessageSender {
        fn datomize(&self, at: Path) -> Datom {
            let bare = |word: &str| Datom {
                path: at.clone(),
                form: Form::Bare(word.to_owned()),
            };
            match self {
                Self::Named(faculty) => faculty.datomize(at.clone()),
                Self::Addressed(address) => address.datomize(at.clone()),
                Self::Flow => bare("Flow"),
                Self::Unbound => bare("Unbound"),
                Self::Unknown => bare("Unknown"),
            }
        }
    }

    impl Composing for MessageSender {
        fn compose(datom: &Datom, budget: &mut Budget) -> Result<Self, Error> {
            match (&datom.form, datom.struct_fields()) {
                (_, Some(2)) => Ok(Self::Named(Faculty::compose(datom, budget)?)),
                (_, Some(3)) => Ok(Self::Addressed(Address::compose(datom, budget)?)),
                (Form::Bare(word), _) => {
                    datom_codec::Budgeted::spend(budget, &datom.path)?;
                    match word.as_str() {
                        "Flow" => Ok(Self::Flow),
                        "Unbound" => Ok(Self::Unbound),
                        "Unknown" => Ok(Self::Unknown),
                        _ => Err(datom.refused_form("Flow, Unbound or Unknown")),
                    }
                }
                _ => Err(datom.refused_form(
                    "a name, { Role Domain }, an address, { Aspect Topic Model }, Flow, Unbound or Unknown",
                )),
            }
        }
    }
}
