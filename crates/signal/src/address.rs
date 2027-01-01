//! The name of a permaflow: three words. One of a release before 1.20.0 has no domain
//! yet, and is written as it was, in two. In which order is said in `signal.logos`.

use crate::{Domain, Function, Role};

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Address {
    pub domain_option: Option<Domain>,
    pub role: Role,
    pub function: Function,
}

#[cfg(feature = "datom")]
mod written {
    use datom_codec::{Budget, Composing, Datom, Datomizable, Error, Form, Path};

    use super::Address;
    use crate::{FormerWords, Words};

    impl Datomizable for Address {
        fn datomize(&self, at: Path) -> Datom {
            let (role, function) = (self.role.clone(), self.function.clone());
            match self.domain_option.clone() {
                Some(domain) => {
                    let words = Words {
                        domain,
                        role,
                        function,
                    };
                    words.datomize(at)
                }
                None => FormerWords { role, function }.datomize(at),
            }
        }
    }

    impl Composing for Address {
        fn compose(datom: &Datom, budget: &mut Budget) -> Result<Self, Error> {
            Ok(match &datom.form {
                Form::Struct(words) if words.len() == 2 => {
                    let words = FormerWords::compose(datom, budget)?;
                    Self {
                        domain_option: None,
                        role: words.role,
                        function: words.function,
                    }
                }
                _ => {
                    let words = Words::compose(datom, budget)?;
                    Self {
                        domain_option: Some(words.domain),
                        role: words.role,
                        function: words.function,
                    }
                }
            })
        }
    }
}
