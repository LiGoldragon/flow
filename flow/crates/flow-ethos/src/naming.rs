//! How a delivered message's sender is named on the wire.
//!
//! A [`MessageSender`] is who a delivered message is from, as its reader sees
//! it: a faculty's name, `{ Design System }`, or one of the three origins
//! that are no faculty. Each is written bare, told apart by its form: a name
//! is a struct of two fields, an origin a bare word. The name form is read
//! and written by its generated codec; only the choice between the forms is
//! made here.

use crate::Faculty;

/// Who a delivered message is from, as its reader reads it.
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub enum MessageSender {
    /// A faculty, by its current name.
    Named(Faculty),
    /// The Nexus itself.
    Flow,
    /// An admitted caller in no flow, the living at a shell among them.
    Unbound,
    /// An origin kept before Flow kept senders.
    Unknown,
}

#[cfg(feature = "datom")]
mod datom {
    use super::MessageSender;
    use crate::Faculty;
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

    /// `{ Design System }`, `Flow`, `Unbound` or `Unknown`.
    impl Datomizable for MessageSender {
        fn datomize(&self, at: Path) -> Datom {
            let bare = |word: &str| Datom {
                path: at.clone(),
                form: Form::Bare(word.to_owned()),
            };
            match self {
                Self::Named(faculty) => faculty.datomize(at.clone()),
                Self::Flow => bare("Flow"),
                Self::Unbound => bare("Unbound"),
                Self::Unknown => bare("Unknown"),
            }
        }
    }

    impl Composing for MessageSender {
        fn compose(datom: &Datom, budget: &mut Budget) -> Result<Self, Error> {
            match &datom.form {
                Form::Struct(_) => Ok(Self::Named(Faculty::compose(datom, budget)?)),
                Form::Bare(word) => {
                    datom_codec::Budgeted::spend(budget, &datom.path)?;
                    match word.as_str() {
                        "Flow" => Ok(Self::Flow),
                        "Unbound" => Ok(Self::Unbound),
                        "Unknown" => Ok(Self::Unknown),
                        _ => Err(datom.refused_form("Flow, Unbound or Unknown")),
                    }
                }
                _ => Err(datom.refused_form("a name, { Role Domain }, Flow, Unbound or Unknown")),
            }
        }
    }
}
