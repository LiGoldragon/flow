use meta_signal_flow_140::Input;
use signal::{Contracted, Handshake, HandshakeReceipt};

#[test]
fn the_retained_wire_greets_its_own_contract_and_refuses_another() {
    assert!(matches!(
        Input::receipt(&Input::greeting()),
        HandshakeReceipt::Greeted(_)
    ));
    assert!(matches!(
        Input::receipt(&Handshake::of_source("not this contract")),
        HandshakeReceipt::ContractMismatch(_)
    ));
}
