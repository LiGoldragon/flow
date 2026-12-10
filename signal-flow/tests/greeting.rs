use signal_flow::{Contracted, ETHOS, Handshake, HandshakeReceipt, HandshakeRejection, Input};

#[test]
fn a_peer_built_from_this_source_is_greeted() {
    // The contract's text and the flow-ethos text its types come from: a
    // change to a faculty's name in the library is a change of contract.
    let source = format!("{ETHOS}\n{}", flow_ethos::ETHOS);
    let digest = Input::contract_digest();
    assert_eq!(digest, Handshake::of_source(&source).contract_digest);
    assert_eq!(
        Input::receipt(&Handshake::of_source(&source)),
        HandshakeReceipt::Greeted(digest)
    );
}

#[test]
fn a_peer_built_from_another_source_is_refused_with_this_digest() {
    let older = format!("{ETHOS}\n");
    assert_eq!(
        Input::receipt(&Handshake::of_source(&older)),
        HandshakeReceipt::GreetingRefused(HandshakeRejection::ContractMismatch(
            Input::contract_digest()
        ))
    );
}

/// Ordinary 0.88 had this contract's text, but wrote a faculty's name as a
/// Role carrying its Domain, and greeted with its text alone. Its peer is
/// refused here, so the Nexus reads it at its own retained entrance.
#[test]
fn an_ordinary_0_88_peer_of_the_same_text_is_refused_with_this_digest() {
    let former = Handshake::of_source(ETHOS);
    assert_ne!(former, Input::greeting());
    assert_eq!(
        Input::receipt(&former),
        HandshakeReceipt::GreetingRefused(HandshakeRejection::ContractMismatch(
            Input::contract_digest()
        ))
    );
}

/// A peer built on signal-flow 67.0.0 greets with 67's digest and is
/// refused with 0.68's, before any of its inputs is read.
#[test]
fn a_signal_flow_67_peer_is_refused_with_this_digest() {
    let older = include_str!("fixtures/signal-flow-67.ethos");
    assert_ne!(Handshake::of_source(older), Input::greeting());
    assert_eq!(
        Input::receipt(&Handshake::of_source(older)),
        HandshakeReceipt::GreetingRefused(HandshakeRejection::ContractMismatch(
            Input::contract_digest()
        ))
    );
}

/// A peer built on signal-flow 0.68.0, whose NotYet named no hold, greets
/// with 0.68's digest and is refused with 0.69's, before any of its inputs
/// is read.
#[test]
fn a_signal_flow_0_68_peer_is_refused_with_this_digest() {
    let older = include_str!("fixtures/signal-flow-0.68.ethos");
    assert_ne!(Handshake::of_source(older), Input::greeting());
    assert_eq!(
        Input::receipt(&Handshake::of_source(older)),
        HandshakeReceipt::GreetingRefused(HandshakeRejection::ContractMismatch(
            Input::contract_digest()
        ))
    );
}

/// A peer built on signal-flow 0.69.0 is refused before it can send an old
/// output discriminant that 0.70 shifted by pairing SnapshotSends.
#[test]
fn a_signal_flow_0_69_peer_is_refused_before_shifted_outputs_are_read() {
    let older = include_str!("fixtures/signal-flow-0.69.ethos");
    assert_ne!(Handshake::of_source(older), Input::greeting());
    assert_eq!(
        Input::receipt(&Handshake::of_source(older)),
        HandshakeReceipt::GreetingRefused(HandshakeRejection::ContractMismatch(
            Input::contract_digest()
        ))
    );
}

/// The greeting a peer writes is the rkyv archive of its Handshake, and it
/// reads the receipt back the same way.
#[test]
fn the_greeting_and_its_receipt_round_trip_as_frames() {
    let greeting = Input::greeting();
    let frame = rkyv::to_bytes::<rkyv::rancor::Error>(&greeting).unwrap();
    let read = rkyv::from_bytes::<Handshake, rkyv::rancor::Error>(&frame).unwrap();
    assert_eq!(read, greeting);
    let receipt = Input::receipt(&read);
    let frame = rkyv::to_bytes::<rkyv::rancor::Error>(&receipt).unwrap();
    assert_eq!(
        rkyv::from_bytes::<HandshakeReceipt, rkyv::rancor::Error>(&frame).unwrap(),
        HandshakeReceipt::Greeted(Input::contract_digest())
    );
}

/// A peer built on signal-flow 0.85.0, whose ToolCatalogRefusal was a
/// one-variant enum, whose LeaveOutRefusal was a one-variant enum and whose
/// vectors were written `Vector<T>`, greets with 0.85's digest and is refused
/// with 0.86's, before any of its inputs is read.
#[test]
fn a_signal_flow_0_85_peer_is_refused_with_this_digest() {
    let older = include_str!("fixtures/signal-flow-0.85.ethos");
    assert_ne!(older, ETHOS);
    assert_ne!(Handshake::of_source(older), Input::greeting());
    assert_eq!(
        Input::receipt(&Handshake::of_source(older)),
        HandshakeReceipt::GreetingRefused(HandshakeRejection::ContractMismatch(
            Input::contract_digest()
        ))
    );
}

/// A peer built on signal-flow 0.86.0, which had no StartWithHandover and no
/// HandoverFileRefused, greets with 0.86's digest and is refused with 0.87's,
/// before any of its inputs is read.
#[test]
fn a_signal_flow_0_86_peer_is_refused_with_this_digest() {
    let older = include_str!("fixtures/signal-flow-0.86.ethos");
    assert_ne!(older, ETHOS);
    assert_ne!(Handshake::of_source(older), Input::greeting());
    assert_eq!(
        Input::receipt(&Handshake::of_source(older)),
        HandshakeReceipt::GreetingRefused(HandshakeRejection::ContractMismatch(
            Input::contract_digest()
        ))
    );
}

/// A peer built on signal-flow 0.87.0, which had no HeldElsewhere refusal,
/// greets with 0.87's digest and is refused with 0.88's, before any of its
/// inputs is read.
#[test]
fn a_signal_flow_0_87_peer_is_refused_with_this_digest() {
    let older = include_str!("fixtures/signal-flow-0.87.ethos");
    assert_ne!(older, ETHOS);
    assert_ne!(Handshake::of_source(older), Input::greeting());
    assert_eq!(
        Input::receipt(&Handshake::of_source(older)),
        HandshakeReceipt::GreetingRefused(HandshakeRejection::ContractMismatch(
            Input::contract_digest()
        ))
    );
}

/// A peer built on signal-flow 0.89.0, which had no WrongAnswer refusal,
/// greets with the digest of 0.89's text and the flow-ethos text, and is
/// refused with 0.90's, before any of its inputs is read. The Nexus reads it
/// at its own retained entrance.
#[test]
fn a_signal_flow_0_89_peer_is_refused_with_this_digest() {
    let older = include_str!("fixtures/signal-flow-0.89.ethos");
    assert_ne!(older, ETHOS);
    let former = Handshake::of_source(&format!("{older}\n{}", flow_ethos::ETHOS));
    assert_ne!(former, Input::greeting());
    assert_eq!(
        Input::receipt(&former),
        HandshakeReceipt::GreetingRefused(HandshakeRejection::ContractMismatch(
            Input::contract_digest()
        ))
    );
}

/// A peer built on signal-flow 0.90.0, whose Current took an Address alone,
/// greets with the digest of 0.90's text and the flow-ethos text, and is
/// refused with 0.91's, before any of its inputs is read. The Nexus reads it
/// at its own retained entrance.
#[test]
fn a_signal_flow_0_90_peer_is_refused_with_this_digest() {
    let older = include_str!("fixtures/signal-flow-0.90.ethos");
    assert_ne!(older, ETHOS);
    let former = Handshake::of_source(&format!("{older}\n{}", flow_ethos::ETHOS));
    assert_ne!(former, Input::greeting());
    assert_eq!(
        Input::receipt(&former),
        HandshakeReceipt::GreetingRefused(HandshakeRejection::ContractMismatch(
            Input::contract_digest()
        ))
    );
}
