//! A faculty's name: a struct of its role and its domain, written
//! `{ Design System }`.
//!
//! Role and Domain are payloadless open enums, declared in `library.ethos`
//! and generated with their Datom and rkyv forms: the variants held from the
//! start are Rust variants, and a word added while the Nexus runs is the
//! `Added` arm. A
//! fixed word always reads as its fixed variant. What every open enum shares,
//! the checked word, the kept words and their refusal, is Datom Codec's.
//!
//! Which words were added is a [`Registry`] the Nexus keeps; reading a name
//! checks its form alone, and [`Registry::admits`] checks both its words were
//! added. That check is Flow's.

pub use datom_codec::{
    OpenEnum, OpenEnumAdded, OpenEnumAdding, OpenEnumRefusal, OpenEnumRegistering,
    OpenEnumVariants, VariantName,
};

use crate::{Domain, Faculty, Role};

/// Where one word stands among the words of its open enum: the fixed variants
/// in the order they are declared, then the added words by their spelling.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct WordPlace {
    fixed_index: usize,
    added_word: String,
}

/// Where a name stands in a listing of faculties: its role's place, then its
/// domain's.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ListingPlace {
    role: WordPlace,
    domain: WordPlace,
}

/// The place of a word of an open enum.
trait PlacingWord: OpenEnum {
    fn word_place(&self) -> WordPlace {
        let word = self.variant_name();
        match Self::FIXED.iter().position(|fixed| *fixed == word) {
            Some(fixed_index) => WordPlace {
                fixed_index,
                added_word: String::new(),
            },
            None => WordPlace {
                fixed_index: Self::FIXED.len(),
                added_word: word.to_owned(),
            },
        }
    }
}

impl PlacingWord for Role {}
impl PlacingWord for Domain {}

/// The order faculties are listed in.
pub trait NameOrdering {
    fn listing_place(&self) -> ListingPlace;
}

impl NameOrdering for Faculty {
    fn listing_place(&self) -> ListingPlace {
        ListingPlace {
            role: self.role.word_place(),
            domain: self.domain.word_place(),
        }
    }
}

/// A name whose role or domain is a word the Nexus never added, named by
/// that word.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NeverAdded(pub VariantName);

/// The words added to the two enums of a faculty's name. It is a plain
/// value: the Nexus keeps it, and answers a Configure by it.
#[derive(
    rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, Default, PartialEq, Eq,
)]
pub struct Registry {
    pub roles: OpenEnumVariants<Role>,
    pub domains: OpenEnumVariants<Domain>,
}

impl Registry {
    /// A name whose role and domain were each fixed or added. A fixed word
    /// is always admitted, so a refusal names an added word.
    pub fn admits(&self, faculty: &Faculty) -> Result<(), NeverAdded> {
        let role = &faculty.role;
        if let (Err(_), Role::Added(added)) = (self.roles.admits(role), role) {
            return Err(NeverAdded(added.variant_name().clone()));
        }
        let domain = &faculty.domain;
        if let (Err(_), Domain::Added(added)) = (self.domains.admits(domain), domain) {
            return Err(NeverAdded(added.variant_name().clone()));
        }
        Ok(())
    }
}
