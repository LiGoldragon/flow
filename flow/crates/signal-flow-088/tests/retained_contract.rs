use signal::{Contracted, Handshake, HandshakeReceipt};
use signal_flow_088::Input;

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
