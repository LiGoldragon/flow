//! What the retained ordinary entrances share: the exhaustive projection of
//! an old root onto the current one, what an old input arrives as, and why a
//! projection fails.

use signal_flow as current;

// These are exhaustive matches of the source roots. Only the separately
// named leaf payloads are archived/restored between pins, and only where
// their declarations are unchanged. Never restore one root as another. A
// kept variant returns at once with what its method makes of it. An absent
// variant, whatever its shape, has no old counterpart and fails the
// projection as NoOldReply.
macro_rules! project_variants {
    ($value:expr, $from:ident => $to:ident;
        unit: [$($unit:ident),* $(,)?];
        shared: [$($shared:ident),* $(,)?];
        payload: [$($payload:ident),* $(,)?];
        projected: [$($projected:ident . $projection:ident),* $(,)?];
        kept: [$($kept:ident . $keep:ident),* $(,)?];
        absent: [$($absent:ident),* $(,)?];
    ) => {
        match $value {
            $($from::$projected(body) => body.$projection()?,)*
            $($from::$kept(body) => return body.$keep().map_err(Into::into),)*
            $($from::$unit => $to::$unit,)*
            $($from::$shared(body) => $to::$shared(body.clone()),)*
            $($from::$payload(body) => {
                let archive = rkyv::to_bytes::<rkyv::rancor::Error>(body)?;
                $to::$payload(rkyv::from_bytes::<_, rkyv::rancor::Error>(&archive)?)
            },)*
            $($from::$absent { .. } => return Err(
                $crate::retained_ordinary::ProjectionFailure::NoOldReply(stringify!($absent))
            ),)*
        }
    };
}
pub(crate) use project_variants;

// An ArchiveHold, and the ArchiveRejection and RequestRejection that carry
// one, are projected by name, never by archive bytes: a retained contract
// declares more holds than the current one, so the same archive byte can
// name a different hold there. Each arm maps to the old arm of the same
// name; there is no catch-all, so a new current arm does not compile until
// it is mapped. Invoked once per retained contract with its crate's alias,
// it defines the methods the `projected:` list of `project_variants!` names:
// `archive_rejected` on an ArchiveRejection, and `cancel_rejected`,
// `silence_rejected` and `close_request_rejected` on a RequestRejection.
macro_rules! project_rejections {
    ($old:ident) => {
        trait RetainsArchiveHold {
            fn retained_hold(&self) -> $old::ArchiveHold;
        }

        impl RetainsArchiveHold for signal_flow::ArchiveHold {
            fn retained_hold(&self) -> $old::ArchiveHold {
                match self {
                    signal_flow::ArchiveHold::AdmissionPending => $old::ArchiveHold::AdmissionPending,
                    signal_flow::ArchiveHold::AttemptUnfinished => $old::ArchiveHold::AttemptUnfinished,
                    signal_flow::ArchiveHold::SimplifiedReplyOpen => $old::ArchiveHold::SimplifiedReplyOpen,
                    signal_flow::ArchiveHold::AnswerUndelivered => $old::ArchiveHold::AnswerUndelivered,
                    signal_flow::ArchiveHold::DirectSendInFlight => $old::ArchiveHold::DirectSendInFlight,
                    signal_flow::ArchiveHold::DeliveryNotEnded => $old::ArchiveHold::DeliveryNotEnded,
                }
            }
        }

        trait RetainsArchiveRejection {
            fn retained_rejection(&self) -> $old::ArchiveRejection;
            fn archive_rejected(&self) -> Result<$old::Output, $crate::retained_ordinary::ProjectionFailure> {
                Ok($old::Output::ArchiveRejected(self.retained_rejection()))
            }
        }

        impl RetainsArchiveRejection for signal_flow::ArchiveRejection {
            fn retained_rejection(&self) -> $old::ArchiveRejection {
                match self {
                    signal_flow::ArchiveRejection::UnknownRequest => $old::ArchiveRejection::UnknownRequest,
                    signal_flow::ArchiveRejection::NotYet(hold) => {
                        $old::ArchiveRejection::NotYet(hold.retained_hold())
                    }
                    signal_flow::ArchiveRejection::StoreRefused => $old::ArchiveRejection::StoreRefused,
                }
            }
        }

        trait RetainsRequestRejection {
            fn retained_rejection(&self) -> $old::RequestRejection;
            fn cancel_rejected(&self) -> Result<$old::Output, $crate::retained_ordinary::ProjectionFailure> {
                Ok($old::Output::CancelRejected(self.retained_rejection()))
            }
            fn silence_rejected(&self) -> Result<$old::Output, $crate::retained_ordinary::ProjectionFailure> {
                Ok($old::Output::SilenceRejected(self.retained_rejection()))
            }
            fn close_request_rejected(&self) -> Result<$old::Output, $crate::retained_ordinary::ProjectionFailure> {
                Ok($old::Output::CloseRequestRejected(self.retained_rejection()))
            }
        }

        impl RetainsRequestRejection for signal_flow::RequestRejection {
            fn retained_rejection(&self) -> $old::RequestRejection {
                match self {
                    signal_flow::RequestRejection::UnknownRequest => $old::RequestRejection::UnknownRequest,
                    signal_flow::RequestRejection::NotYet(hold) => {
                        $old::RequestRejection::NotYet(hold.retained_hold())
                    }
                    signal_flow::RequestRejection::Closed => $old::RequestRejection::Closed,
                    signal_flow::RequestRejection::NotTask => $old::RequestRejection::NotTask,
                    signal_flow::RequestRejection::StoreRefused => $old::RequestRejection::StoreRefused,
                }
            }
        }
    };
}
pub(crate) use project_rejections;

/// What an old input arrives as: the current Input it is, or a Send or a
/// SendSeveral kept as written, each request admitted at the priority it
/// wrote. A priority a sender wrote before a message named none keeps its
/// timing.
#[derive(Debug, PartialEq)]
pub(crate) enum Arrival {
    Current(current::Input),
    AsWritten(current::SendRequest),
    /// One request per address, in the order written.
    AsWrittenSeveral(Vec<current::SendRequest>),
    /// An old Answer, answered with the kept message in the form written
    /// before.
    AnswerAsWritten(current::RequestId),
}

/// An old Answer names the request whose kept answer it reads. The old
/// replies carry the kept message itself, so the current Answered, which
/// carries a Reading, is never projected to the old one.
pub(crate) trait KeepsAnswer {
    fn answer_as_written(&self) -> Result<Arrival, rkyv::rancor::Error>;
}

/// The old and the current RequestId are one type, flow_ethos's, shared by
/// every contract through the workspace patch.
impl KeepsAnswer for current::RequestId {
    fn answer_as_written(&self) -> Result<Arrival, rkyv::rancor::Error> {
        Ok(Arrival::AnswerAsWritten(self.clone()))
    }
}

#[derive(Debug)]
pub(crate) enum ProjectionFailure {
    Archive(rkyv::rancor::Error),
    NoOldReply(&'static str),
}

impl From<rkyv::rancor::Error> for ProjectionFailure {
    fn from(error: rkyv::rancor::Error) -> Self {
        Self::Archive(error)
    }
}

/// A failure in the words of the contract it happened in, as its peer reads
/// it, whether an input or an output failed to project: "ordinary 0.76", "ordinary 0.79".
pub(crate) trait WordsProjectionFailure {
    fn worded(&self, contract: &str) -> String;
}

impl WordsProjectionFailure for ProjectionFailure {
    fn worded(&self, contract: &str) -> String {
        match self {
            Self::Archive(error) => format!("{contract} projection failed: {error}"),
            Self::NoOldReply(variant) => format!("{contract} has no {variant} reply"),
        }
    }
}
