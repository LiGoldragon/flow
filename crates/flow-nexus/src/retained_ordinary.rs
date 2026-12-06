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
