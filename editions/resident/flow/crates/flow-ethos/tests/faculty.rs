use flow_ethos::{
    Domain, Faculty, Model, NeverAdded, OpenEnum, OpenEnumRefusal, OpenEnumRegistering, Registry,
    Role, VariantName,
};

// A directory row as Ethos Zero writes it for `Row.{ Faculty Model }`: the
// derives are the generator's, so a Faculty field takes what a generated field
// takes.
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct Row {
    pub faculty: Faculty,
    pub model: Model,
}

fn word(text: &str) -> VariantName {
    text.parse().unwrap()
}

/// The domain a word names, fixed or added.
fn domain(text: &str) -> Domain {
    Domain::named(text, ()).unwrap()
}

/// The faculty a role word and a domain word name.
fn role(role: &str, domain_word: &str) -> Faculty {
    Faculty {
        role: Role::named(role, ()).unwrap(),
        domain: domain(domain_word),
    }
}

#[test]
fn a_fixed_name_is_its_fixed_variants() {
    assert_eq!(
        role("Direction", "System"),
        Faculty {
            role: Role::Direction,
            domain: Domain::System
        }
    );
}

#[test]
fn a_fixed_word_has_one_identity() {
    assert_eq!(
        role("Code", "System"),
        Faculty {
            role: Role::Code,
            domain: Domain::System
        }
    );
    let added = role("Gather", "Loom");
    assert!(matches!(added.role, Role::Added(_)));
    assert!(matches!(added.domain, Domain::Added(_)));
    assert_eq!(added.role.variant_name(), "Gather");
    assert_eq!(added.domain.variant_name(), "Loom");
}

#[test]
fn a_word_that_is_not_capitalized_letters_and_digits_is_refused() {
    assert_eq!("".parse::<VariantName>(), Err(OpenEnumRefusal::Empty));
    assert_eq!(
        "system".parse::<VariantName>(),
        Err(OpenEnumRefusal::InitialNotCapital("system".into()))
    );
    assert_eq!(
        "9Lives".parse::<VariantName>(),
        Err(OpenEnumRefusal::InitialNotCapital("9Lives".into()))
    );
    assert_eq!(
        "Flow-Zero".parse::<VariantName>(),
        Err(OpenEnumRefusal::NotLetterOrDigit("Flow-Zero".into()))
    );
    assert_eq!(
        "Flow Zero".parse::<VariantName>(),
        Err(OpenEnumRefusal::NotLetterOrDigit("Flow Zero".into()))
    );
    assert_eq!(
        Role::named("direction", ()),
        Err(OpenEnumRefusal::InitialNotCapital("direction".into()))
    );
}

#[test]
fn the_registry_admits_fixed_and_added_words_and_refuses_the_rest() {
    let mut registry = Registry::default();
    let heartbeat = role("Operation", "Heartbeat");
    assert_eq!(registry.admits(&role("Design", "System")), Ok(()));
    assert_eq!(
        registry.admits(&heartbeat),
        Err(NeverAdded(word("Heartbeat")))
    );
    registry.domains.add("Heartbeat").unwrap();
    assert_eq!(registry.admits(&heartbeat), Ok(()));
    let research = role("Research", "Heartbeat");
    assert_eq!(
        registry.admits(&research),
        Err(NeverAdded(word("Research")))
    );
    registry.roles.add("Research").unwrap();
    assert_eq!(registry.admits(&research), Ok(()));
    assert_eq!(
        registry.roles.add("Design"),
        Err(OpenEnumRefusal::Fixed("Design".into()))
    );
    assert_eq!(
        registry.domains.add("System"),
        Err(OpenEnumRefusal::Fixed("System".into()))
    );
    assert_eq!(
        registry.roles.add("Research"),
        Err(OpenEnumRefusal::AlreadyAdded("Research".into()))
    );
    assert_eq!(registry.roles.added(), [word("Research")]);
    assert_eq!(
        Role::FIXED,
        ["Direction", "Design", "Code", "Audit", "Operation"]
    );
}

#[test]
fn a_row_and_a_registry_round_trip_through_their_archive() {
    let row = Row {
        faculty: role("Design", "NexusOne"),
        model: Model::Fable,
    };
    let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&row).unwrap();
    assert_eq!(
        rkyv::from_bytes::<Row, rkyv::rancor::Error>(&archive).unwrap(),
        row
    );
    let mut registry = Registry::default();
    registry.domains.add("NexusOne").unwrap();
    registry.roles.add("Gather").unwrap();
    let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&registry).unwrap();
    assert_eq!(
        rkyv::from_bytes::<Registry, rkyv::rancor::Error>(&archive).unwrap(),
        registry
    );
}

#[cfg(feature = "datom")]
mod datom {
    use super::Row;
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use flow_ethos::{Domain, Faculty, Model, Role};
    use protos::{Compactable, Protosizable, ReaderBudget};

    fn budget() -> Budget {
        Budget {
            remaining: 4096,
            reader: ReaderBudget::try_from(4096).expect("a constant reader budget"),
            depth: 0,
            maximum_depth: 1024,
        }
    }

    fn read<T: datom_codec::Composing>(text: &str) -> Result<T, datom_codec::Error> {
        Potential::<T>::from(text).actualize(&mut budget())
    }

    fn written<T: Datomizable>(value: &T) -> String {
        value.datomize(vec![]).protosize().compact()
    }

    #[test]
    fn a_name_is_written_as_a_struct_and_read_back() {
        let faculty: Faculty = read("{ Direction System }").unwrap();
        assert_eq!(
            faculty,
            Faculty {
                role: Role::Direction,
                domain: Domain::System
            }
        );
        assert_eq!(written(&faculty), "{ Direction System }");
    }

    #[test]
    fn a_name_prints_as_it_was_read() {
        for text in [
            "{ Direction System }",
            "{ Design EthosOne }",
            "{ Operation CriomOS }",
            "{ Research Heartbeat }",
        ] {
            let faculty: Faculty = read(text).unwrap();
            assert_eq!(written(&faculty), text);
        }
    }

    #[test]
    fn a_fixed_word_reads_as_its_fixed_variant_and_another_as_an_added_one() {
        let fixed: Faculty = read("{ Code System }").unwrap();
        assert_eq!(
            fixed,
            Faculty {
                role: Role::Code,
                domain: Domain::System
            }
        );
        let added: Faculty = read("{ Gather Loom }").unwrap();
        assert!(matches!(added.role, Role::Added(_)));
        assert!(matches!(added.domain, Domain::Added(_)));
    }

    #[test]
    fn a_row_carrying_a_name_round_trips() {
        for text in [
            "{ { Design NexusOne } Fable }",
            "{ { Operation CriomOS } Opus }",
            "{ { Gather System } Luna }",
        ] {
            let row: Row = read(text).unwrap();
            assert_eq!(written(&row), text);
        }
        let row: Row = read("{ { Direction System } Opus }").unwrap();
        assert_eq!(
            row,
            Row {
                faculty: Faculty {
                    role: Role::Direction,
                    domain: Domain::System
                },
                model: Model::Opus
            }
        );
    }

    #[test]
    fn a_name_in_an_option_and_a_vector_round_trips() {
        let names: Vec<Option<Faculty>> =
            read("[ Some.{ Design System } None Some.{ Code FlowZero } ]").unwrap();
        assert_eq!(
            written(&names),
            "[ Some.{ Design System } None Some.{ Code FlowZero } ]"
        );
    }

    #[test]
    fn a_domain_is_written_bare() {
        let domain: Domain = read("CriomOS").unwrap();
        assert_eq!(written(&domain), "CriomOS");
    }

    #[test]
    fn a_malformed_name_is_refused() {
        for text in [
            "{ Direction }",
            "{ direction System }",
            "{ Direction system }",
            "{ Direction System Extra }",
            "{ Direction.System Extra }",
            "{ }",
            "Direction",
            "«{ Direction System }»",
            // The old form, a Role carrying its Domain, is no name now.
            "Direction.System",
            "Direction.",
            "Direction..System",
        ] {
            assert!(read::<Faculty>(text).is_err(), "{text} was read");
        }
    }
}
