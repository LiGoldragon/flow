#![cfg(feature = "datom")]
extern crate signal_flow_079 as signal_flow;

use datom_codec::{Actualizing, Budget, Datomizable, Potential};
use protos::{Compactable, Protosizable, ReaderBudget};
use signal_flow::{Address, Aspect, Current_Data, Input, Model, Output, TakeDownRejection, Topic};

#[test]
fn down_is_an_address_and_not_an_admission_receipt() {
    let down = Output::Down(Address {
        aspect: Aspect::Field,
        topic: Topic("holdTest".into()),
        model: Model::Luna,
    });
    let text = "Down.{ Field holdTest Luna }";
    assert_eq!(down.datomize(vec![]).protosize().compact(), text);
    let mut budget = Budget {
        remaining: 4096,
        reader: ReaderBudget::try_from(4096).unwrap(),
        depth: 0,
        maximum_depth: 1024,
    };
    assert_eq!(
        Potential::<Output>::from(text)
            .actualize(&mut budget)
            .unwrap(),
        down
    );
    let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&down).unwrap();
    assert_eq!(
        rkyv::from_bytes::<Output, rkyv::rancor::Error>(&archive).unwrap(),
        down
    );
}

#[test]
fn address_start_and_take_down_have_distinct_typed_frames() {
    let address = Address {
        aspect: Aspect::Field,
        topic: Topic("holdTest".into()),
        model: Model::Luna,
    };
    for (input, text) in [
        (
            Input::Start(address.clone()),
            "Start.{ Field holdTest Luna }",
        ),
        (
            Input::TakeDown(address.clone()),
            "TakeDown.{ Field holdTest Luna }",
        ),
    ] {
        let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&input).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Input, rkyv::rancor::Error>(&archive).unwrap(),
            input,
        );
        assert_eq!(input.datomize(vec![]).protosize().compact(), text);
        let mut budget = Budget {
            remaining: 4096,
            reader: ReaderBudget::try_from(4096).unwrap(),
            depth: 0,
            maximum_depth: 1024,
        };
        assert_eq!(
            Potential::<Input>::from(text)
                .actualize(&mut budget)
                .unwrap(),
            input,
        );
    }
    for (reply, text) in [
        (Output::Current(Current_Data::Down), "Current.Down"),
        (
            Output::TakenDown(address),
            "TakenDown.{ Field holdTest Luna }",
        ),
        (
            Output::TakeDownRejected(TakeDownRejection::CustodyUnresolved),
            "TakeDownRejected.CustodyUnresolved",
        ),
    ] {
        assert_eq!(reply.datomize(vec![]).protosize().compact(), text);
        let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&reply).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Output, rkyv::rancor::Error>(&archive).unwrap(),
            reply,
        );
    }
}
