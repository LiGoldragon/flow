//! The direct meta entrance for meta 0.118, the meta contract Flow 0.78
//! spoke. Its greeting selects its own reader and writer: meta 0.118 greets
//! with the digest of its own Ethos text alone, and meta 0.119 with its text
//! and the ordinary text it nests, so the two never greet as one.
//!
//! Meta 0.118 is built on this Nexus's flow-ethos and on signal-flow 0.81.
//! Its Ethos text is meta 0.119's word for word, and signal-flow 0.81's is
//! 0.82's but for the send acceptance, which named the cursor of its
//! admission where 0.82 names its delivery id. So every variant but
//! SendOutcomesRead carries a payload whose whole type tree is declared
//! identically at both pins, and that payload crosses by its archive.
//! SendOutcomesRead is projected record by record, and an accepted outcome's
//! cursor is its delivery id, the cursor its admission always had. The test
//! `the_meta_0_118_entrance_differs_only_by_the_acceptance` pins both texts,
//! so a later change to either is seen before any payload is misread.

use crate::incumbent_meta::translate_variants;
use crate::retained_ordinary::{ProjectionFailure, WordsProjectionFailure};
use ::retained_meta_118 as old;
use meta_signal_flow as current;
use rkyv::rancor::Error;

/// A value whose type tree is declared identically at both pins, carried
/// across by its archive.
macro_rules! cross {
    ($value:expr) => {
        rkyv::from_bytes::<_, Error>(&rkyv::to_bytes::<Error>($value)?)?
    };
}

pub(super) trait ReadsMeta118Request {
    fn read_meta_118_request(&self) -> Result<current::Input, String>;
}

impl ReadsMeta118Request for [u8] {
    fn read_meta_118_request(&self) -> Result<current::Input, String> {
        use current::Input as To;
        use old::Input as From;
        let input = rkyv::from_bytes::<From, Error>(self).map_err(|error| error.to_string())?;
        // No input of meta 0.118 nests the send acceptance: each crosses whole.
        Ok(translate_variants!(&input, From => To via to_current in "meta 0.118";
            empty: [
                Configuration, ReadSendOutcomes, ObserveLegacyArchive, ObserveConfiguration, Hold,
                Resume, SocketLinkConfiguration, Faculties, CodexToolGroups,
            ];
            typed: [];
            payload: [
                InspectModelEffort, Configure, ConsumeReset, RegisterFlow, MetaBindExisting,
                Restart, TypeMessage, Vet, Command, ResolvePeer, ReadEvents, ReadQueueDeliveries,
                Debug, ResolveQueueDelivery, Inspect, DebugDelivery, Rebind, Withdraw, Remove,
                SetState, CrystallizeNow, Renew, Close, Deliver, Unlock, Forget, HoldPermaflow,
                ReleasePermaflow, AbandonQueueDelivery, ReleaseParkedLaunches, ForceAssign,
                ConfigureSocketLink, Register,
            ];
            absent: [];
        ))
    }
}

pub(super) trait EncodesMeta118Reply {
    fn meta_118_reply(&self) -> Result<Vec<u8>, String>;
}

impl EncodesMeta118Reply for current::Output {
    fn meta_118_reply(&self) -> Result<Vec<u8>, String> {
        use current::Output as From;
        use old::Output as To;
        let reply = translate_variants!(self, From => To via to_118 in "meta 0.118";
            empty: [
                Vetted, Withdrawn, Unconfigured, Held, Resumed, ReadSendOutcomesRejected,
                InspectRejected,
            ];
            typed: [SendOutcomesRead];
            payload: [
                Configuration, ModelEffortInspected, Configured, ResetConsumed, FlowRegistered,
                BoundExisting, Restarted, MessageTyped, Commanded, PeerResolved, EventsRead,
                QueueDeliveriesRead, LegacyArchiveObserved, Debugged, QueueDeliveryResolved,
                Inspected, DeliveryDebugged, Rebound, Removed, StateSet, Asked, Renewed, Closed,
                Delivered, Unlocked, Forgotten, PermaflowHeld, PermaflowReleased,
                QueueDeliveryAbandoned, ParkedLaunchesReleased, ForceAssigned,
                SocketLinkConfigured, SocketLinkConfiguration, Registered, ConfigureRefused,
                ResetRejected, FlowRegistrationRejected, BindExistingRejected, RestartRefused,
                OrdinaryRefused, DeliveryRejected, CommandRejected, PeerResolutionRejected,
                Refused, ReadEventsRejected, ReadQueueDeliveriesRejected,
                ObserveLegacyArchiveRejected, ResolveQueueDeliveryRejected, RebindRejected,
                DebugDeliveryRejected, WithdrawRejected, RestartQueued,
                AbandonQueueDeliveryRejected, ParkedLaunchReleaseRejected, ForceAssignRejected,
                SocketLinkRefused, FacultyDirectory, CodexToolGroupConfiguration,
            ];
            absent: [];
        );
        rkyv::to_bytes::<Error>(&reply)
            .map(|bytes| bytes.to_vec())
            .map_err(|error| error.to_string())
    }
}

/// A current value as meta 0.118 declares it.
trait ProjectsTo118 {
    type Old;
    fn to_118(&self) -> Result<Self::Old, ProjectionFailure>;
}

impl ProjectsTo118 for Vec<current::VisibleSendOutcomeRecord> {
    type Old = Vec<old::VisibleSendOutcomeRecord>;
    fn to_118(&self) -> Result<Self::Old, ProjectionFailure> {
        self.iter().map(ProjectsTo118::to_118).collect()
    }
}

impl ProjectsTo118 for current::VisibleSendOutcomeRecord {
    type Old = old::VisibleSendOutcomeRecord;
    fn to_118(&self) -> Result<Self::Old, ProjectionFailure> {
        Ok(old::VisibleSendOutcomeRecord {
            process_option: self.process_option.clone(),
            sent_by: self.sent_by.clone(),
            address_option: self.address_option.clone(),
            request_digest: cross!(&self.request_digest),
            visible_ordinary_send_outcome: self.visible_ordinary_send_outcome.to_118()?,
        })
    }
}

impl ProjectsTo118 for current::VisibleOrdinarySendOutcome {
    type Old = old::VisibleOrdinarySendOutcome;
    fn to_118(&self) -> Result<Self::Old, ProjectionFailure> {
        use current::VisibleOrdinarySendOutcome as From;
        use old::VisibleOrdinarySendOutcome as To;
        Ok(match self {
            From::Accepted(acceptance) => To::Accepted(acceptance.to_118()?),
            From::Refused(refusal) => To::Refused(cross!(refusal)),
            From::PriorAdmission(prior) => To::PriorAdmission(cross!(prior)),
            From::Sent(receipt) => To::Sent(cross!(receipt)),
            From::Failed(failure) => To::Failed(cross!(failure)),
        })
    }
}

/// The old acceptance answered with the cursor of the delivery's admission,
/// and the delivery id is that cursor: meta 0.118's cursor is the current
/// delivery id, as it always was.
impl ProjectsTo118 for signal_flow::VisibleSendAcceptance {
    type Old = signal_flow_081::VisibleSendAcceptance;
    fn to_118(&self) -> Result<Self::Old, ProjectionFailure> {
        Ok(signal_flow_081::VisibleSendAcceptance {
            request_id: self.request_id.clone(),
            delivery_cursor: signal_flow_081::DeliveryCursor(self.delivery_id.0),
            visible_delivery_state: cross!(&self.visible_delivery_state),
        })
    }
}
