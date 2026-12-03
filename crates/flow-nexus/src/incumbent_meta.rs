//! The direct meta entrance for the incumbent 0.109 contract. Its greeting
//! selects its own reader and writer. Neither root enum is wire-compatible
//! by assumption: each variant is named on both sides of the boundary.

use ::incumbent_meta as incumbent;
use meta_signal_flow as current;
use rkyv::rancor::Error;

// Reuse shared crate types directly. Where the two generated crates each
// declare a payload, the checked conversion is of that named variant's
// payload alone: these payload declarations are identical at the two pins.
// Never pass the bytes of an Input or Output through as another root enum.
macro_rules! translate_variants {
    ($value:expr, $from:ident => $to:ident;
        empty: [$($empty:ident),* $(,)?];
        shared: [$($shared:ident),* $(,)?];
        payload: [$($payload:ident),* $(,)?];
        absent: [$($absent:ident),* $(,)?];
    ) => {
        match $value {
            $($from::$empty => $to::$empty,)*
            $($from::$shared(body) => $to::$shared(body.clone()),)*
            $($from::$payload(body) => {
                let bytes = rkyv::to_bytes::<Error>(body).map_err(|error| error.to_string())?;
                $to::$payload(rkyv::from_bytes::<_, Error>(&bytes).map_err(|error| error.to_string())?)
            },)*
            $($from::$absent(_) => return Err(concat!(
                "incumbent meta contract has no ", stringify!($absent), " reply"
            ).to_owned()),)*
        }
    };
}

pub(super) trait ReadsIncumbentRequest {
    fn read_incumbent_request(&self) -> Result<current::Input, String>;
}

impl ReadsIncumbentRequest for [u8] {
    fn read_incumbent_request(&self) -> Result<current::Input, String> {
        use current::Input as To;
        use incumbent::Input as From;
        let input = rkyv::from_bytes::<From, Error>(self).map_err(|error| error.to_string())?;
        Ok(translate_variants!(&input, From => To;
            empty: [Configuration, ReadSendOutcomes, ObserveLegacyArchive, ObserveConfiguration, Hold, Resume];
            shared: [
                InspectModelEffort, RegisterFlow, Restart, ReadEvents, ReadQueueDeliveries, Debug,
                Inspect, DebugDelivery, CrystallizeNow, Renew, Close, Deliver, Unlock, Forget,
                HoldPermaflow, ReleasePermaflow,
            ];
            payload: [
                Configure, ConsumeReset, MetaBindExisting, TypeMessage, Vet, Command, ResolvePeer,
                ResolveQueueDelivery, Rebind, Withdraw, Remove, SetState, AbandonQueueDelivery,
                ReleaseParkedLaunches,
            ];
            absent: [];
        ))
    }
}

pub(super) trait EncodesIncumbentReply {
    fn incumbent_reply(&self) -> Result<Vec<u8>, String>;
}

impl EncodesIncumbentReply for current::Output {
    fn incumbent_reply(&self) -> Result<Vec<u8>, String> {
        use current::Output as From;
        use incumbent::Output as To;
        let reply = translate_variants!(self, From => To;
            empty: [
                Vetted, Withdrawn, Unconfigured, Held, Resumed, ReadSendOutcomesRejected, InspectRejected,
            ];
            shared: [
                FlowRegistered, Restarted, PeerResolved, Rebound, Asked, Renewed, Closed, Delivered,
                Unlocked, Forgotten, PermaflowHeld, PermaflowReleased, RestartRefused, OrdinaryRefused,
                PeerResolutionRejected, RestartQueued,
            ];
            payload: [
                Configuration, ModelEffortInspected, Configured, ResetConsumed, BoundExisting,
                MessageTyped, Commanded, EventsRead, QueueDeliveriesRead, SendOutcomesRead,
                LegacyArchiveObserved, Debugged, QueueDeliveryResolved, Inspected, DeliveryDebugged,
                Removed, StateSet, QueueDeliveryAbandoned, ParkedLaunchesReleased, ConfigureRefused,
                ResetRejected, FlowRegistrationRejected, BindExistingRejected, DeliveryRejected,
                CommandRejected, Refused, ReadEventsRejected, ReadQueueDeliveriesRejected,
                ObserveLegacyArchiveRejected, ResolveQueueDeliveryRejected, RebindRejected,
                DebugDeliveryRejected, WithdrawRejected, AbandonQueueDeliveryRejected,
                ParkedLaunchReleaseRejected,
            ];
            absent: [ForceAssigned, ForceAssignRejected, SocketLinkConfigured, SocketLinkConfiguration, SocketLinkRefused, Registered];
        );
        rkyv::to_bytes::<Error>(&reply)
            .map(|bytes| bytes.to_vec())
            .map_err(|error| error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incumbent_input_is_validated_and_its_payload_preserved() {
        let old = incumbent::Input::AbandonQueueDelivery(incumbent::AbandonQueueDelivery_Data {
            queue_attempt_id: incumbent::QueueAttemptId("attempt".into()),
            queue_resolution_reason: incumbent::QueueResolutionReason("reason".into()),
        });
        let bytes = rkyv::to_bytes::<Error>(&old).unwrap();
        assert_eq!(
            bytes.read_incumbent_request().unwrap(),
            current::Input::AbandonQueueDelivery(current::AbandonQueueDelivery_Data {
                queue_attempt_id: current::QueueAttemptId("attempt".into()),
                queue_resolution_reason: current::QueueResolutionReason("reason".into()),
            })
        );
        assert!([].read_incumbent_request().is_err());
    }

    #[test]
    fn incumbent_reads_its_shifted_refusal_with_its_own_discriminant_and_reason() {
        let current = current::Output::Refused(current::Refused_Data::StoreRefused(
            current::StoreFailure("unavailable".into()),
        ));
        let expected = incumbent::Output::Refused(incumbent::Refused_Data::StoreRefused(
            incumbent::StoreFailure("unavailable".into()),
        ));
        let reply = current.incumbent_reply().unwrap();
        assert_eq!(
            reply,
            rkyv::to_bytes::<Error>(&expected).unwrap().as_slice()
        );
        assert_eq!(
            rkyv::from_bytes::<incumbent::Output, Error>(&reply).unwrap(),
            expected
        );
    }

    #[test]
    fn current_only_outputs_have_no_incumbent_encoding() {
        let rejected =
            current::Output::ForceAssignRejected(current::ForceAssignRejected_Data::PaneAbsent);
        let assigned = current::Output::ForceAssigned(current::ForceAssigned_Data {
            flow_id: signal_flow::FlowId("abcdef".into()),
            displaced: current::Displaced(None),
            vacated: current::Vacated(vec![]),
        });
        assert!(rejected.incumbent_reply().is_err());
        assert!(assigned.incumbent_reply().is_err());
    }
}
