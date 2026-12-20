use signal_flow_090::{
    Contracted, DeliveryId, Handshake, HandshakeReceipt, Input, Output, RequestId,
    VisibleDeliveryState, VisibleSendAcceptance,
};

#[test]
fn the_retained_greeting_covers_the_ordinary_and_library_sources() {
    let source = format!("{}\n{}", signal_flow_090::ETHOS, flow_ethos::ETHOS);
    let released = Handshake::of_source(&source);
    assert_eq!(Input::greeting(), released);
    assert_eq!(
        Input::receipt(&released),
        HandshakeReceipt::Greeted(released.contract_digest)
    );
    assert_eq!(
        Input::receipt(&Handshake::of_source(signal_flow_090::ETHOS)),
        HandshakeReceipt::ContractMismatch(released.contract_digest)
    );
}

#[test]
fn the_retained_send_receipt_carries_request_and_delivery_identity() {
    let receipt = Output::SendAccepted(VisibleSendAcceptance {
        request_id: RequestId("kept-request".into()),
        delivery_id: DeliveryId(714),
        visible_delivery_state: VisibleDeliveryState::Queued,
    });
    let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&receipt).unwrap();
    assert_eq!(
        rkyv::from_bytes::<Output, rkyv::rancor::Error>(&bytes).unwrap(),
        receipt
    );
}
