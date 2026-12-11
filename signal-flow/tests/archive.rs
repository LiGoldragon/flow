//! The refusals that carry a faculty or a handover fault archive and read
//! back: RecoveryPredecessorMismatch carries two faculties and three FlowIds.
//! No earlier archive is read: the store admits only what a 0.97 writer last
//! wrote, and the contract keeps no reader of an older one.

use signal_flow::{CompositionRefusal, ReplaceRejection, StartRejection};

#[test]
fn a_recovery_refusal_archives_and_reads_back() {
    let faculty = signal_flow::Faculty {
        role: flow_ethos::Role::Code,
        domain: flow_ethos::Domain::System,
    };
    for refusal in [
        CompositionRefusal::RecoveryUnavailable(signal_flow::RecoveryUnavailable_Data {
            faculty: faculty.clone(),
            flow_id: signal_flow::FlowId("0e068b".to_string()),
            string: "the recovery text could not be read".to_string(),
        }),
        CompositionRefusal::RecoveryPredecessorMismatch(
            signal_flow::RecoveryPredecessorMismatch_Data {
                first_faculty: faculty.clone(),
                second_faculty: faculty.clone(),
                first_flow_id: signal_flow::FlowId("0e068b".to_string()),
                second_flow_id: signal_flow::FlowId("afc2ca".to_string()),
                third_flow_id: signal_flow::FlowId("28c285".to_string()),
            },
        ),
    ] {
        let rejection =
            ReplaceRejection::LaunchRefused(StartRejection::CompositionRefused(refusal));
        let written = rkyv::to_bytes::<rkyv::rancor::Error>(&rejection).unwrap();
        let read = rkyv::from_bytes::<ReplaceRejection, rkyv::rancor::Error>(&written).unwrap();
        assert_eq!(read, rejection);
    }
}

#[test]
fn a_handover_refusal_archives_and_reads_back() {
    let refusal = ReplaceRejection::LaunchRefused(StartRejection::CompositionRefused(
        CompositionRefusal::HandoverUnreadable(signal_flow::HandoverUnreadable_Data {
            flow_id: signal_flow::FlowId("abc123".to_string()),
            handover_fault: signal_flow::HandoverFault::Unreadable(
                "flows/abc123/handover.md: Permission denied (os error 13)".into(),
            ),
        }),
    ));
    let written = rkyv::to_bytes::<rkyv::rancor::Error>(&refusal).unwrap();
    let read = rkyv::from_bytes::<ReplaceRejection, rkyv::rancor::Error>(&written).unwrap();
    assert_eq!(read, refusal);
}
