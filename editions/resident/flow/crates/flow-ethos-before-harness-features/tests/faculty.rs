use flow_ethos::{
    AdditionRefusal, Domain, Extensible, Model, NameRefusal, NeverAdded, Registry, Role,
    VariantName,
};

// A directory row as Ethos Zero writes it for `Row.{ Role Model }`: the
// derives are the generator's, so a Role field takes what a generated field
// takes.
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct Row {
    pub role: Role,
    pub model: Model,
}

fn word(text: &str) -> VariantName {
    text.parse().unwrap()
}

#[test]
fn a_fixed_name_reads_as_its_fixed_variants() {
    assert_eq!(
        "Direction.System".parse::<Role>().unwrap(),
        Role::Direction(Domain::System)
    );
}

#[test]
fn a_name_prints_as_it_was_read() {
    for text in [
        "Direction.System",
        "Design.EthosOne",
        "Operation.CriomOS",
        "Research.Heartbeat",
    ] {
        assert_eq!(text.parse::<Role>().unwrap().to_string(), text);
    }
}

#[test]
fn a_fixed_word_has_one_identity() {
    assert_eq!(
        Role::new(word("Code"), Domain::from(word("System"))),
        Role::Code(Domain::System)
    );
    let added = "Gather.Loom".parse::<Role>().unwrap();
    assert!(matches!(added, Role::Added(_)));
    assert!(matches!(added.domain(), Domain::Added(_)));
    assert_eq!(added.variant_name(), "Gather");
}

#[test]
fn a_word_that_is_not_capitalized_letters_and_digits_is_refused() {
    assert_eq!("".parse::<VariantName>(), Err(NameRefusal::Empty));
    assert_eq!(
        "system".parse::<VariantName>(),
        Err(NameRefusal::InitialNotCapital("system".into()))
    );
    assert_eq!(
        "9Lives".parse::<VariantName>(),
        Err(NameRefusal::InitialNotCapital("9Lives".into()))
    );
    assert_eq!(
        "Flow-Zero".parse::<VariantName>(),
        Err(NameRefusal::NotLetterOrDigit("Flow-Zero".into()))
    );
    assert_eq!(
        "Flow Zero".parse::<VariantName>(),
        Err(NameRefusal::NotLetterOrDigit("Flow Zero".into()))
    );
}

#[test]
fn a_name_is_two_words_joined_by_one_dot() {
    for text in ["Direction", "Direction.System.Extra", "Direction..System"] {
        let refused = text.parse::<Role>();
        assert!(refused.is_err(), "{text} was read");
    }
    assert_eq!(
        "Direction".parse::<Role>(),
        Err(NameRefusal::NotTwoWords("Direction".into()))
    );
    assert_eq!("Direction.".parse::<Role>(), Err(NameRefusal::Empty));
    assert_eq!(
        "direction.System".parse::<Role>(),
        Err(NameRefusal::InitialNotCapital("direction".into()))
    );
}

#[test]
fn the_registry_admits_fixed_and_added_words_and_refuses_the_rest() {
    let mut registry = Registry::default();
    let heartbeat = "Operation.Heartbeat".parse::<Role>().unwrap();
    assert_eq!(registry.admits(&"Design.System".parse().unwrap()), Ok(()));
    assert_eq!(
        registry.admits(&heartbeat),
        Err(NeverAdded(word("Heartbeat")))
    );
    registry.domains.add(word("Heartbeat")).unwrap();
    assert_eq!(registry.admits(&heartbeat), Ok(()));
    let research = "Research.Heartbeat".parse::<Role>().unwrap();
    assert_eq!(
        registry.admits(&research),
        Err(NeverAdded(word("Research")))
    );
    registry.roles.add(word("Research")).unwrap();
    assert_eq!(registry.admits(&research), Ok(()));
    assert_eq!(
        registry.roles.add(word("Design")),
        Err(AdditionRefusal::Fixed(word("Design")))
    );
    assert_eq!(
        registry.domains.add(word("System")),
        Err(AdditionRefusal::Fixed(word("System")))
    );
    assert_eq!(
        registry.roles.add(word("Research")),
        Err(AdditionRefusal::AlreadyAdded(word("Research")))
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
        role: "Design.NexusOne".parse().unwrap(),
        model: Model::Fable,
    };
    let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&row).unwrap();
    assert_eq!(
        rkyv::from_bytes::<Row, rkyv::rancor::Error>(&archive).unwrap(),
        row
    );
    let mut registry = Registry::default();
    registry.domains.add(word("NexusOne")).unwrap();
    registry.roles.add(word("Gather")).unwrap();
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
    use flow_ethos::{Domain, Model, Role};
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
    fn a_name_is_written_headed_and_read_back() {
        let role: Role = read("Direction.System").unwrap();
        assert_eq!(role, Role::Direction(Domain::System));
        assert_eq!(written(&role), "Direction.System");
    }

    #[test]
    fn a_row_carrying_a_name_round_trips() {
        for text in [
            "{ Design.NexusOne Fable }",
            "{ Operation.CriomOS Opus }",
            "{ Gather.System Luna }",
        ] {
            let row: Row = read(text).unwrap();
            assert_eq!(written(&row), text);
        }
        let row: Row = read("{ Direction.System Opus }").unwrap();
        assert_eq!(
            row,
            Row {
                role: Role::Direction(Domain::System),
                model: Model::Opus
            }
        );
    }

    #[test]
    fn a_name_in_an_option_and_a_vector_round_trips() {
        let names: Vec<Option<Role>> =
            read("[ Some.Design.System None Some.Code.FlowZero ]").unwrap();
        assert_eq!(
            written(&names),
            "[ Some.Design.System None Some.Code.FlowZero ]"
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
            "Direction",
            "direction.System",
            "Direction.system",
            "Direction.System.Extra",
            "{ Direction System }",
            "«Direction.System»",
        ] {
            assert!(read::<Role>(text).is_err(), "{text} was read");
        }
    }
}
