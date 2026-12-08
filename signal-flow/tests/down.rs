#![cfg(feature = "datom")]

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

#[test]
fn start_with_handover_and_its_refusal_have_distinct_typed_frames() {
    let mut budget = Budget {
        remaining: 4096,
        reader: ReaderBudget::try_from(4096).unwrap(),
        depth: 0,
        maximum_depth: 1024,
    };
    let start = Input::StartWithHandover(signal_flow::StartWithHandover_Data {
        address: Address {
            aspect: Aspect::Mind,
            topic: Topic("flow".into()),
            model: Model::Sol,
        },
        handover_path: signal_flow::HandoverPath("/home/li/handover.md".into()),
    });
    let text = "StartWithHandover.{ { Mind flow Sol } /home/li/handover.md }";
    assert_eq!(start.datomize(vec![]).protosize().compact(), text);
    assert_eq!(
        Potential::<Input>::from(text)
            .actualize(&mut budget)
            .unwrap(),
        start
    );
    let plain = Potential::<Input>::from("Start.{ Mind flow Sol }")
        .actualize(&mut budget)
        .unwrap();
    assert!(matches!(plain, Input::Start(_)));
    assert_ne!(plain, start);
    let refused = Output::HandoverFileRefused(signal_flow::HandoverFileRefused_Data {
        handover_path: signal_flow::HandoverPath("relative.md".into()),
        handover_file_refusal: signal_flow::HandoverFileRefusal::NotAbsolute,
    });
    let text = "HandoverFileRefused.{ relative.md NotAbsolute }";
    assert_eq!(refused.datomize(vec![]).protosize().compact(), text);
    assert_eq!(
        Potential::<Output>::from(text)
            .actualize(&mut budget)
            .unwrap(),
        refused
    );
    for refusal in ["NotAbsolute", "Unreadable", "NotText", "Empty"] {
        let text = format!("HandoverFileRefused.{{ x {refusal} }}");
        let read = Potential::<Output>::from(text.as_str())
            .actualize(&mut budget)
            .unwrap();
        assert_eq!(read.datomize(vec![]).protosize().compact(), text);
    }
    let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&start).unwrap();
    assert_eq!(
        rkyv::from_bytes::<Input, rkyv::rancor::Error>(&archive).unwrap(),
        start
    );
}
