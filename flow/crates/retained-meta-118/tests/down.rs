#![cfg(feature = "datom")]
extern crate retained_meta_118 as meta_signal_flow;

use datom_codec::{Actualizing, Budget, Datomizable, Potential};
use meta_signal_flow::{Input, State};
use protos::{Compactable, Protosizable, ReaderBudget};

#[test]
fn down_is_a_state_distinct_from_asleep() {
    let text = "SetState.{ ab124c Down }";
    let mut budget = Budget {
        remaining: 4096,
        reader: ReaderBudget::try_from(4096).unwrap(),
        depth: 0,
        maximum_depth: 1024,
    };
    let input = Potential::<Input>::from(text)
        .actualize(&mut budget)
        .unwrap();
    assert!(matches!(&input, Input::SetState(set) if set.state == State::Down));
    assert_eq!(input.datomize(vec![]).protosize().compact(), text);

    // The earlier unit tags retain their archive ordinals.
    for (ordinal, state) in [
        State::Acting,
        State::Resting,
        State::Crystallizing,
        State::Asleep,
        State::Down,
    ]
    .into_iter()
    .enumerate()
    {
        let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&state).unwrap();
        assert_eq!(&archive[..], &[u8::try_from(ordinal).unwrap()]);
        assert_eq!(
            rkyv::from_bytes::<State, rkyv::rancor::Error>(&archive).unwrap(),
            state
        );
    }
}
