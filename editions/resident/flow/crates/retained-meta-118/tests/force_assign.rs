extern crate retained_meta_118 as meta_signal_flow;
use meta_signal_flow::{
    Displaced, ForceAssign_Data, ForceAssignRejected_Data, ForceAssigned_Data, Input, Output,
    Vacated,
};

#[test]
fn force_assign_and_each_answer_round_trip_over_the_wire() {
    use rkyv::rancor::Error;

    let address = flow_ethos::Address {
        aspect: flow_ethos::Aspect::Mind,
        topic: flow_ethos::Topic("core".into()),
        model: flow_ethos::Model::Astra,
    };
    let pane = signal_flow::SeatPane {
        herdr_session_name: signal_flow::HerdrSessionName("session".into()),
        herdr_pane_id: signal_flow::HerdrPaneId("pane".into()),
    };
    let input = Input::ForceAssign(ForceAssign_Data {
        address: address.clone(),
        seat_pane: pane,
        native_session_id: signal_flow::NativeSessionId("native-session".into()),
    });
    let bytes = rkyv::to_bytes::<Error>(&input).unwrap();
    assert_eq!(rkyv::from_bytes::<Input, Error>(&bytes).unwrap(), input);

    let success = Output::ForceAssigned(ForceAssigned_Data {
        flow_id: flow_ethos::FlowId("new-flow".into()),
        displaced: Displaced(Some(flow_ethos::FlowId("old-flow".into()))),
        vacated: Vacated(vec![address]),
    });
    let bytes = rkyv::to_bytes::<Error>(&success).unwrap();
    assert_eq!(rkyv::from_bytes::<Output, Error>(&bytes).unwrap(), success);

    for rejection in [
        ForceAssignRejected_Data::UnknownAddress,
        ForceAssignRejected_Data::PaneAbsent,
        ForceAssignRejected_Data::HerdrUnavailable,
        ForceAssignRejected_Data::ModelUnconfigured,
    ] {
        let output = Output::ForceAssignRejected(rejection);
        let bytes = rkyv::to_bytes::<Error>(&output).unwrap();
        assert_eq!(rkyv::from_bytes::<Output, Error>(&bytes).unwrap(), output);
    }
}
