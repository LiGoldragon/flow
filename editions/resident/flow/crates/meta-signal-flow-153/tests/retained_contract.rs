use meta_signal_flow_153::{
    Contracted, Handshake, HandshakeReceipt, Input, Output, Register_Data, Session,
};
use signal_flow::{Address, Aspect, FlowId, Model, Topic};

#[test]
fn the_retained_greeting_covers_the_meta_ordinary_and_library_sources() {
    let meta = meta_signal_flow_153::ETHOS;
    let ordinary = signal_flow::ETHOS;
    let library = flow_ethos::ETHOS;
    let released = Handshake::of_source(&format!("{meta}\n{ordinary}\n{library}"));
    assert_eq!(Input::greeting(), released);
    assert_eq!(
        Input::receipt(&released),
        HandshakeReceipt::Greeted(released.contract_digest)
    );
    for incomplete in [
        Handshake::of_source(&format!("{meta}\n{library}")),
        Handshake::of_source(&format!("{meta}\n{ordinary}")),
        Handshake::of_source(&format!("{ordinary}\n{library}")),
    ] {
        assert_eq!(
            Input::receipt(&incomplete),
            HandshakeReceipt::ContractMismatch(released.contract_digest)
        );
    }
}

#[test]
fn the_retained_register_frames_carry_the_native_session_and_flow_id() {
    let register = Input::Register(Register_Data {
        address: Address {
            aspect: Aspect::Mind,
            topic: Topic("core".into()),
            model: Model::Sol,
        },
        session: Session("019b0000-0000-4000-8000-000000000001".into()),
    });
    let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&register).unwrap();
    assert_eq!(
        rkyv::from_bytes::<Input, rkyv::rancor::Error>(&bytes).unwrap(),
        register
    );

    let registered = Output::Registered(FlowId("0f0e1d".into()));
    let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&registered).unwrap();
    assert_eq!(
        rkyv::from_bytes::<Output, rkyv::rancor::Error>(&bytes).unwrap(),
        registered
    );
}
