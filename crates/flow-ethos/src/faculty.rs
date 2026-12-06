//! A faculty's name: its role carrying its domain, written `Design.System`.
//!
//! Role and Domain are extensible enums: the variants held from the start
//! are Rust variants, and a variant added while the Nexus runs is a checked
//! word in the `Added` arm. A word is one identity: a fixed word always reads
//! as its fixed variant, never as an added one. Which added words a Nexus
//! has registered is a [`Variants`] value it keeps; reading a name checks its
//! form alone, and [`Registry::admits`] checks it was added.
//!
//! The Ethos these stand in for, until Ethos Zero declares them:
//!
//! ```text
//! Domain.( System )
//! Role.( Direction.Domain Design.Domain Code.Domain Audit.Domain Operation.Domain )
//! ```

use std::{fmt, marker::PhantomData, str::FromStr};

/// A word an extensible enum holds as a variant: an ASCII capital, then ASCII
/// letters and digits, as `System`, `CriomOS`, `EthosOne`.
#[derive(
    rkyv::Archive,
    rkyv::Serialize,
    rkyv::Deserialize,
    Clone,
    Debug,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
)]
pub struct VariantName(String);

/// Why a text is not a variant name, or not a role carrying a domain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NameRefusal {
    Empty,
    InitialNotCapital(String),
    NotLetterOrDigit(String),
    /// A role carrying a domain is two words joined by one dot.
    NotTwoWords(String),
}

impl VariantName {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for VariantName {
    type Error = NameRefusal;
    fn try_from(word: String) -> Result<Self, NameRefusal> {
        let mut characters = word.chars();
        match characters.next() {
            None => Err(NameRefusal::Empty),
            Some(initial) if !initial.is_ascii_uppercase() => {
                Err(NameRefusal::InitialNotCapital(word))
            }
            Some(_) if !characters.all(|character| character.is_ascii_alphanumeric()) => {
                Err(NameRefusal::NotLetterOrDigit(word))
            }
            Some(_) => Ok(Self(word)),
        }
    }
}

impl FromStr for VariantName {
    type Err = NameRefusal;
    fn from_str(word: &str) -> Result<Self, NameRefusal> {
        Self::try_from(word.to_owned())
    }
}

impl fmt::Display for VariantName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl fmt::Display for NameRefusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => formatter.write_str("a variant name is empty"),
            Self::InitialNotCapital(word) => {
                write!(formatter, "{word:?} does not begin with a capital")
            }
            Self::NotLetterOrDigit(word) => {
                write!(formatter, "{word:?} holds more than letters and digits")
            }
            Self::NotTwoWords(text) => write!(
                formatter,
                "{text:?} is not a role and a domain joined by one dot"
            ),
        }
    }
}

impl std::error::Error for NameRefusal {}

/// An enum whose variants are added while the Nexus runs.
pub trait Extensible {
    /// The variants held from the start, in their order.
    const FIXED: &'static [&'static str];
    /// The word this value is a variant by.
    fn variant_name(&self) -> &str;
}

/// What a role carries: the domain the faculty works in.
#[derive(
    rkyv::Archive,
    rkyv::Serialize,
    rkyv::Deserialize,
    Clone,
    Debug,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
)]
pub enum Domain {
    System,
    Added(AddedDomain),
}

/// A domain added while the Nexus runs; never a fixed domain's word.
#[derive(
    rkyv::Archive,
    rkyv::Serialize,
    rkyv::Deserialize,
    Clone,
    Debug,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
)]
pub struct AddedDomain(VariantName);

impl AddedDomain {
    pub fn variant_name(&self) -> &VariantName {
        &self.0
    }
}

impl From<VariantName> for Domain {
    fn from(word: VariantName) -> Self {
        match word.as_str() {
            "System" => Self::System,
            _ => Self::Added(AddedDomain(word)),
        }
    }
}

impl Extensible for Domain {
    const FIXED: &'static [&'static str] = &["System"];
    fn variant_name(&self) -> &str {
        match self {
            Self::System => "System",
            Self::Added(added) => added.0.as_str(),
        }
    }
}

impl FromStr for Domain {
    type Err = NameRefusal;
    fn from_str(word: &str) -> Result<Self, NameRefusal> {
        Ok(Self::from(word.parse::<VariantName>()?))
    }
}

impl fmt::Display for Domain {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.variant_name())
    }
}

/// A faculty's name: what it does, carrying where it does it.
#[derive(
    rkyv::Archive,
    rkyv::Serialize,
    rkyv::Deserialize,
    Clone,
    Debug,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
)]
pub enum Role {
    Direction(Domain),
    Design(Domain),
    Code(Domain),
    Audit(Domain),
    Operation(Domain),
    Added(AddedRole),
}

/// A role added while the Nexus runs, with its domain; never a fixed role's
/// word.
#[derive(
    rkyv::Archive,
    rkyv::Serialize,
    rkyv::Deserialize,
    Clone,
    Debug,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
)]
pub struct AddedRole {
    variant_name: VariantName,
    domain: Domain,
}

impl AddedRole {
    pub fn variant_name(&self) -> &VariantName {
        &self.variant_name
    }
}

impl Role {
    /// The role the word names, carrying the domain.
    pub fn new(word: VariantName, domain: Domain) -> Self {
        match word.as_str() {
            "Direction" => Self::Direction(domain),
            "Design" => Self::Design(domain),
            "Code" => Self::Code(domain),
            "Audit" => Self::Audit(domain),
            "Operation" => Self::Operation(domain),
            _ => Self::Added(AddedRole {
                variant_name: word,
                domain,
            }),
        }
    }

    pub fn domain(&self) -> &Domain {
        match self {
            Self::Direction(domain)
            | Self::Design(domain)
            | Self::Code(domain)
            | Self::Audit(domain)
            | Self::Operation(domain) => domain,
            Self::Added(added) => &added.domain,
        }
    }
}

impl Extensible for Role {
    const FIXED: &'static [&'static str] = &["Direction", "Design", "Code", "Audit", "Operation"];
    fn variant_name(&self) -> &str {
        match self {
            Self::Direction(_) => "Direction",
            Self::Design(_) => "Design",
            Self::Code(_) => "Code",
            Self::Audit(_) => "Audit",
            Self::Operation(_) => "Operation",
            Self::Added(added) => added.variant_name.as_str(),
        }
    }
}

impl FromStr for Role {
    type Err = NameRefusal;
    /// `Design.System`: two words joined by one dot.
    fn from_str(text: &str) -> Result<Self, NameRefusal> {
        let mut words = text.split('.');
        match (words.next(), words.next(), words.next()) {
            (Some(role), Some(domain), None) => Ok(Self::new(role.parse()?, domain.parse()?)),
            _ => Err(NameRefusal::NotTwoWords(text.to_owned())),
        }
    }
}

impl fmt::Display for Role {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}", self.variant_name(), self.domain())
    }
}

/// The words one extensible enum has had added while the Nexus runs. It is a
/// plain value: the Nexus keeps it, and answers a Configure by it.
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Variants<Enum> {
    added: Vec<VariantName>,
    of: PhantomData<Enum>,
}

/// Why a word is not added.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AdditionRefusal {
    Fixed(VariantName),
    AlreadyAdded(VariantName),
}

/// A value whose variant was never added, named by its word.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NeverAdded(pub VariantName);

impl<Enum> Default for Variants<Enum> {
    fn default() -> Self {
        Self {
            added: Vec::new(),
            of: PhantomData,
        }
    }
}

impl<Enum: Extensible> Variants<Enum> {
    /// The words added, in the order they were added.
    pub fn added(&self) -> &[VariantName] {
        &self.added
    }

    pub fn holds(&self, word: &str) -> bool {
        Enum::FIXED.contains(&word) || self.added.iter().any(|added| added.as_str() == word)
    }

    pub fn add(&mut self, word: VariantName) -> Result<(), AdditionRefusal> {
        if Enum::FIXED.contains(&word.as_str()) {
            return Err(AdditionRefusal::Fixed(word));
        }
        if self.holds(word.as_str()) {
            return Err(AdditionRefusal::AlreadyAdded(word));
        }
        self.added.push(word);
        Ok(())
    }

    /// The value's own variant is fixed or added; what it carries is not
    /// looked at.
    pub fn admits(&self, value: &Enum) -> Result<(), NeverAdded> {
        let word = value.variant_name();
        if self.holds(word) {
            return Ok(());
        }
        Err(NeverAdded(VariantName(word.to_owned())))
    }
}

/// The variants of a faculty's name, both enums.
#[derive(
    rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, Default, PartialEq, Eq,
)]
pub struct Registry {
    pub roles: Variants<Role>,
    pub domains: Variants<Domain>,
}

impl Registry {
    /// A name whose role and domain were each fixed or added.
    pub fn admits(&self, role: &Role) -> Result<(), NeverAdded> {
        self.roles.admits(role)?;
        self.domains.admits(role.domain())
    }
}

#[cfg(feature = "datom")]
mod datom {
    use super::{Domain, NameRefusal, Role, VariantName};
    use datom_codec::{
        Branchable, Budget, Budgeted, Composing, Datom, Datomizable, Error, ErrorKind,
        ErrorRaising, Form, Path, Variantizing,
    };

    trait WordRefusing {
        fn refused(self, datom: &Datom) -> Error;
    }

    impl WordRefusing for NameRefusal {
        fn refused(self, datom: &Datom) -> Error {
            Error::composition(
                datom.path.clone(),
                ErrorKind::Value {
                    expected: "a capitalized variant name".to_owned(),
                    value: self.to_string(),
                },
            )
        }
    }

    impl Datomizable for VariantName {
        fn datomize(&self, at: Path) -> Datom {
            Datom {
                path: at,
                form: Form::Bare(self.0.clone()),
            }
        }
    }

    impl Composing for VariantName {
        fn compose(datom: &Datom, budget: &mut Budget) -> Result<Self, Error> {
            budget.spend(&datom.path)?;
            match &datom.form {
                Form::Bare(word) => word
                    .parse()
                    .map_err(|refusal: NameRefusal| refusal.refused(datom)),
                found => Err(Error::composition(
                    datom.path.clone(),
                    ErrorKind::Form {
                        expected: "Bare".to_owned(),
                        found: datom_codec::Naming::form_name(found).to_owned(),
                    },
                )),
            }
        }
    }

    /// `System`, bare.
    impl Datomizable for Domain {
        fn datomize(&self, at: Path) -> Datom {
            Datom {
                path: at,
                form: Form::Bare(super::Extensible::variant_name(self).to_owned()),
            }
        }
    }

    impl Composing for Domain {
        fn compose(datom: &Datom, budget: &mut Budget) -> Result<Self, Error> {
            Ok(Self::from(VariantName::compose(datom, budget)?))
        }
    }

    /// `Design.System`: the role's word heads its domain.
    impl Datomizable for Role {
        fn datomize(&self, at: Path) -> Datom {
            self.domain()
                .datomize(at.child(1))
                .named_variant(at, super::Extensible::variant_name(self))
        }
    }

    impl Composing for Role {
        fn compose(datom: &Datom, budget: &mut Budget) -> Result<Self, Error> {
            let (head, body) = datom.variant(budget, "Variant")?;
            let word = head
                .parse()
                .map_err(|refusal: NameRefusal| refusal.refused(datom))?;
            Ok(Self::new(word, Domain::compose(body, budget)?))
        }
    }
}
