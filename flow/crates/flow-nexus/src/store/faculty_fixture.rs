//! The names a test declares its permaflows under. Every fixture word has
//! its own: the role Code, carrying a domain spelled from the word, which
//! the test registers with Configure.Domains before it declares.

use flow_ethos::{Domain, Faculty, OpenEnum, Role, VariantName};
use meta_signal_flow::{ConfigurationChange, ConfigureMetaflow};

pub(crate) trait NamesFixtureFaculty {
    /// The domain word of this word's fixture name: the word, capital
    /// first.
    fn fixture_domain(&self) -> VariantName;
    /// The fixture name: Code, carrying that domain.
    fn fixture_faculty(&self) -> Faculty;
}

impl NamesFixtureFaculty for str {
    fn fixture_domain(&self) -> VariantName {
        let mut letters = self.chars();
        let initial = letters.next().map(|initial| initial.to_ascii_uppercase());
        let word: String = initial.into_iter().chain(letters).collect();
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

/// A fixture faculty read back as the word it was made from.
pub(crate) trait ReadsFixtureWord {
    /// The domain word of the fixture name, as the test spelled it for a
    /// flow id, a session id or a path.
    fn fixture_word(&self) -> String;
}

impl ReadsFixtureWord for Faculty {
    fn fixture_word(&self) -> String {
        self.domain.variant_name().to_string()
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
                .filter_map(|declaration| match &declaration.faculty.domain {
                    Domain::Added(_) => declaration.faculty.domain.variant_name().parse().ok(),
                    _ => None,
                })
                .collect(),
        )
    }
}

/// A declaration as the Permaflow Configure carries it: the same values, the
/// faculty's name and model among them.
pub(crate) fn permaflow(declaration: ConfigureMetaflow) -> meta_signal_flow::Permaflow {
    meta_signal_flow::Permaflow {
        faculty: declaration.faculty,
        model: declaration.model,
        root_option: declaration.root_option,
        leave_outs: declaration.leave_outs,
        system_modules: declaration.system_modules,
        prompt_modules: declaration.prompt_modules,
        flow_kind: declaration.flow_kind,
        tool_set: declaration.tool_set,
        continuity: declaration.continuity,
        refresh_mode: declaration.refresh_mode,
        purpose: declaration.purpose,
        records: declaration.records,
        effort: declaration.effort,
    }
}
