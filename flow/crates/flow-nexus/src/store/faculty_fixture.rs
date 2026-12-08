//! The names a test declares its permaflows under. Every Address has its
//! own: the role Code, carrying a domain spelled from the Address, which the
//! test registers with Configure.Domains before it declares.

use flow_ethos::{Address, Domain, Faculty, OpenEnum, Role, VariantName};
use meta_signal_flow::{ConfigurationChange, ConfigureMetaflow};

pub(crate) trait NamesFixtureFaculty {
    /// The domain word of this Address's fixture name: its topic, capital
    /// first, then its aspect and its model.
    fn fixture_domain(&self) -> VariantName;
    /// The fixture name: Code, carrying that domain.
    fn fixture_faculty(&self) -> Faculty;
}

impl NamesFixtureFaculty for Address {
    fn fixture_domain(&self) -> VariantName {
        let mut letters = self.topic.0.chars();
        let initial = letters.next().map(|initial| initial.to_ascii_uppercase());
        let word: String = initial
            .into_iter()
            .chain(letters)
            .chain(format!("{:?}{:?}", self.aspect, self.model).chars())
            .collect();
        word.parse().expect("a fixture domain is a variant name")
    }

    fn fixture_faculty(&self) -> Faculty {
        let domain = self.fixture_domain();
        Faculty {
            role: Role::Code,
            domain: Domain::named(domain.as_ref(), ()).expect("a fixture domain is a variant name"),
        }
    }
}

/// The Configure that registers the domains of the fixture names some
/// declarations carry; registering one twice keeps it.
pub(crate) trait RegistersFixtureNames {
    fn fixture_domains(&self) -> ConfigurationChange;
}

impl RegistersFixtureNames for [ConfigureMetaflow] {
    fn fixture_domains(&self) -> ConfigurationChange {
        ConfigurationChange::Domains(
            self.iter()
                .map(|declaration| declaration.address.fixture_domain())
                .collect(),
        )
    }
}
