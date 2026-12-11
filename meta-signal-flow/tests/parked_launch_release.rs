//! Operator intent and its exact launch identities survive the wire.
use flow_ethos::{Domain, Faculty, Role};
use meta_signal_flow::{
    Input, Output, ParkedLaunchDisposition, ParkedLaunchRelease, ParkedLaunchReleaseRejected_Data,
};
use signal_flow::LaunchRequestId;

fn faculty() -> Faculty {
    Faculty {
        role: Role::Code,
        domain: Domain::System,
    }
}

fn orders() -> Vec<LaunchRequestId> {
    vec![
        LaunchRequestId("first".into()),
        LaunchRequestId("second".into()),
    ]
}

fn release(disposition: ParkedLaunchDisposition) -> ParkedLaunchRelease {
    ParkedLaunchRelease {
        faculty: faculty(),
        parked_launch_disposition: disposition,
        launch_request_id_vector: orders(),
    }
}

fn inputs() -> Vec<(&'static str, Input)> {
    vec![
        (
            "ReleasePermaflow.{ Code System }",
            Input::ReleasePermaflow(faculty()),
        ),
        (
            "ReleaseParkedLaunches.{ { Code System } Start [ first second ] }",
            Input::ReleaseParkedLaunches(release(ParkedLaunchDisposition::Start)),
        ),
        (
            "ReleaseParkedLaunches.{ { Code System } Drop [ first second ] }",
            Input::ReleaseParkedLaunches(release(ParkedLaunchDisposition::Drop)),
        ),
    ]
}

fn outputs() -> Vec<(&'static str, Output)> {
    vec![
        (
            "PermaflowReleased.{ Code System }",
            Output::PermaflowReleased(faculty()),
        ),
        (
            "ParkedLaunchesReleased.{ { Code System } Start [ first second ] }",
            Output::ParkedLaunchesReleased(release(ParkedLaunchDisposition::Start)),
        ),
        (
            "ParkedLaunchesReleased.{ { Code System } Drop [ first second ] }",
            Output::ParkedLaunchesReleased(release(ParkedLaunchDisposition::Drop)),
        ),
        (
            "ParkedLaunchReleaseRejected.{ { Code System } [ first second ] }",
            Output::ParkedLaunchReleaseRejected(ParkedLaunchReleaseRejected_Data {
                faculty: faculty(),
                launch_request_id_vector: orders(),
            }),
        ),
    ]
}

#[test]
fn parked_launch_dispositions_and_order_identities_round_trip_on_the_wire() {
    for (_, value) in inputs() {
        let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&value).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Input, rkyv::rancor::Error>(&bytes).unwrap(),
            value
        );
    }
    for (_, value) in outputs() {
        let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&value).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Output, rkyv::rancor::Error>(&bytes).unwrap(),
            value
        );
    }
}

#[cfg(feature = "datom")]
#[test]
fn operator_can_read_actual_parked_ids_and_submit_them_with_an_explicit_choice() {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use protos::{Compactable, Protosizable, ReaderBudget};
    let budget = || Budget {
        remaining: 4096,
        reader: ReaderBudget::try_from(4096).unwrap(),
        depth: 0,
        maximum_depth: 1024,
    };
    for (text, value) in inputs() {
        assert_eq!(
            Potential::<Input>::from(text)
                .actualize(&mut budget())
                .unwrap(),
            value
        );
        assert_eq!(value.datomize(vec![]).protosize().compact(), text);
    }
    for (text, value) in outputs() {
        assert_eq!(
            Potential::<Output>::from(text)
                .actualize(&mut budget())
                .unwrap(),
            value
        );
        assert_eq!(value.datomize(vec![]).protosize().compact(), text);
    }
    for text in [
        "ReleaseParkedLaunches.{ { Code System } [ first second ] }",
        "ReleaseParkedLaunches.{ { Code System } Start }",
    ] {
        assert!(
            Potential::<Input>::from(text)
                .actualize(&mut budget())
                .is_err(),
            "{text}"
        );
    }
}
