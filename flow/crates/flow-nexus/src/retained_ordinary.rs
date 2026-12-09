//! What the retained ordinary entrances share: the exhaustive projection of
//! an old root onto the current one, what an old input arrives as, why a
//! projection fails, and the typed projection of every old type that is, or
//! holds, a flow-ethos type.
//!
//! The retained contract ordinary 0.79
//! is built on the frozen flow-ethos, the package
//! `flow-ethos-before-integer-delivery-ids`. Each flow-ethos type, and each
//! type that holds one, is therefore a different Rust type from the current
//! one of the same declaration. A value crosses by one named trait method per
//! type, field by field and variant by variant, and never by the bytes of
//! another pin's type: `ProjectsToCurrent::to_current` for what an old peer
//! sends, `ProjectsToOld::to_old` for what the Nexus answers it. A value with
//! no counterpart on the other side fails the projection before any effect.
//! The old delivery id has no projection at all: no arm that carries it is
//! projected, and no id is parsed, formatted or imported.

use retained_flow_ethos as frozen;
use signal_flow as current;

// These are exhaustive matches of the source roots. A typed arm projects its
// whole body by the trait method named after `via`. Only the separately
// named leaf payloads whose whole type tree is declared identically at both
// pins and holds no flow-ethos type are archived/restored between pins, and
// each is listed as `payload:`. Never restore one root as another. A kept
// variant returns at once with what its method makes of it. An absent
// variant, whatever its shape, has no old counterpart and fails the
// projection as NoOldReply. There is no `shared:` list: no old and current
// type is one Rust type any longer.
macro_rules! project_variants {
    ($value:expr, $from:ident => $to:ident via $via:ident;
        unit: [$($unit:ident),* $(,)?];
        typed: [$($typed:ident),* $(,)?];
        payload: [$($payload:ident),* $(,)?];
        projected: [$($projected:ident . $projection:ident),* $(,)?];
        kept: [$($kept:ident . $keep:ident),* $(,)?];
        absent: [$($absent:ident),* $(,)?];
        $(renamed: [$($new:ident => $old:ident),* $(,)?];)?
    ) => {
        match $value {
            $($from::$projected(body) => body.$projection()?,)*
            $($from::$kept(body) => return body.$keep().map_err(Into::into),)*
            $($from::$unit => $to::$unit,)*
            $($from::$typed(body) => $to::$typed(body.$via()?),)*
            $($($from::$new(body) => $to::$old(body.$via()?),)*)?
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
                    signal_flow::ArchiveHold::AdmissionPending => {
                        $old::ArchiveHold::AdmissionPending
                    }
                    signal_flow::ArchiveHold::AttemptUnfinished => {
                        $old::ArchiveHold::AttemptUnfinished
                    }
                    signal_flow::ArchiveHold::SimplifiedReplyOpen => {
                        $old::ArchiveHold::SimplifiedReplyOpen
                    }
                    signal_flow::ArchiveHold::AnswerUndelivered => {
                        $old::ArchiveHold::AnswerUndelivered
                    }
                    signal_flow::ArchiveHold::DirectSendInFlight => {
                        $old::ArchiveHold::DirectSendInFlight
                    }
                    signal_flow::ArchiveHold::DeliveryNotEnded => {
                        $old::ArchiveHold::DeliveryNotEnded
                    }
                }
            }
        }

        trait RetainsArchiveRejection {
            fn retained_rejection(&self) -> $old::ArchiveRejection;
            fn archive_rejected(
                &self,
            ) -> Result<$old::Output, $crate::retained_ordinary::ProjectionFailure> {
                Ok($old::Output::ArchiveRejected(self.retained_rejection()))
            }
        }

        impl RetainsArchiveRejection for signal_flow::ArchiveRejection {
            fn retained_rejection(&self) -> $old::ArchiveRejection {
                match self {
                    signal_flow::ArchiveRejection::UnknownRequest => {
                        $old::ArchiveRejection::UnknownRequest
                    }
                    signal_flow::ArchiveRejection::NotYet(hold) => {
                        $old::ArchiveRejection::NotYet(hold.retained_hold())
                    }
                    signal_flow::ArchiveRejection::StoreRefused => {
                        $old::ArchiveRejection::StoreRefused
                    }
                }
            }
        }

        trait RetainsRequestRejection {
            fn retained_rejection(&self) -> $old::RequestRejection;
            fn cancel_rejected(
                &self,
            ) -> Result<$old::Output, $crate::retained_ordinary::ProjectionFailure> {
                Ok($old::Output::CancelRejected(self.retained_rejection()))
            }
            fn silence_rejected(
                &self,
            ) -> Result<$old::Output, $crate::retained_ordinary::ProjectionFailure> {
                Ok($old::Output::SilenceRejected(self.retained_rejection()))
            }
            fn close_request_rejected(
                &self,
            ) -> Result<$old::Output, $crate::retained_ordinary::ProjectionFailure> {
                Ok($old::Output::CloseRequestRejected(
                    self.retained_rejection(),
                ))
            }
        }

        impl RetainsRequestRejection for signal_flow::RequestRejection {
            fn retained_rejection(&self) -> $old::RequestRejection {
                match self {
                    signal_flow::RequestRejection::UnknownRequest => {
                        $old::RequestRejection::UnknownRequest
                    }
                    signal_flow::RequestRejection::NotYet(hold) => {
                        $old::RequestRejection::NotYet(hold.retained_hold())
                    }
                    signal_flow::RequestRejection::Closed => $old::RequestRejection::Closed,
                    signal_flow::RequestRejection::NotTask => $old::RequestRejection::NotTask,
                    signal_flow::RequestRejection::StoreRefused => {
                        $old::RequestRejection::StoreRefused
                    }
                }
            }
        }
    };
}
pub(crate) use project_rejections;

/// What an old peer sent, as the current value of the same declaration, field
/// by field and variant by variant. Implemented once for each old type that
/// is, or holds, a flow-ethos type; a value with no current counterpart
/// fails as NoOldReply, before any effect.
pub(crate) trait ProjectsToCurrent {
    type Current;
    fn to_current(&self) -> Result<Self::Current, ProjectionFailure>;
}

/// What the Nexus answers, as the old value of the same declaration, field
/// by field and variant by variant. A current value with no old counterpart
/// fails as NoOldReply, and no reply is written for it.
pub(crate) trait ProjectsToOld<Old> {
    fn to_old(&self) -> Result<Old, ProjectionFailure>;
}

// A primitive is the same Rust type on both sides.
macro_rules! project_primitives {
    ($($primitive:ty),* $(,)?) => {$(
        impl ProjectsToCurrent for $primitive {
            type Current = $primitive;
            fn to_current(&self) -> Result<$primitive, ProjectionFailure> {
                Ok(self.clone())
            }
        }
        impl ProjectsToOld<$primitive> for $primitive {
            fn to_old(&self) -> Result<$primitive, ProjectionFailure> {
                Ok(self.clone())
            }
        }
    )*};
}
project_primitives!(String, i64, bool);

impl<T: ProjectsToCurrent> ProjectsToCurrent for Vec<T> {
    type Current = Vec<T::Current>;
    fn to_current(&self) -> Result<Vec<T::Current>, ProjectionFailure> {
        self.iter().map(T::to_current).collect()
    }
}

impl<T: ProjectsToCurrent> ProjectsToCurrent for Option<T> {
    type Current = Option<T::Current>;
    fn to_current(&self) -> Result<Option<T::Current>, ProjectionFailure> {
        self.as_ref().map(T::to_current).transpose()
    }
}

impl<Old, T: ProjectsToOld<Old>> ProjectsToOld<Vec<Old>> for Vec<T> {
    fn to_old(&self) -> Result<Vec<Old>, ProjectionFailure> {
        self.iter().map(<T as ProjectsToOld<Old>>::to_old).collect()
    }
}

impl<Old, T: ProjectsToOld<Old>> ProjectsToOld<Option<Old>> for Option<T> {
    fn to_old(&self) -> Result<Option<Old>, ProjectionFailure> {
        self.as_ref()
            .map(<T as ProjectsToOld<Old>>::to_old)
            .transpose()
    }
}

// One old type and the current type of its declaration, projected in the
// direction its entrance needs: `inputs` (old to current), `outputs` (current
// to old) or `both`. The shapes are the declaration's, written out:
//   newtype  the one field of a tuple struct;
//   struct   the named fields, the same on both sides;
//   renamed  the named fields, each as `old_field => current_field`;
//   enum     `unit` and `tuple` variants both sides declare, `old_only` and
//            `cur_only` variants one side declares, `refused` variants both
//            declare with payloads that cannot cross;
//   renamed  optional: `old => current` variants the two sides declare
//            under different names, with the payload projected as it is.
// Every variant of the matched side is an arm: there is no catch-all, so a
// variant added to either declaration does not compile until it is placed.
macro_rules! project_type {
    (inputs; $($shape:tt)*) => {
        $crate::retained_ordinary::project_type!(@current $($shape)*);
    };
    (outputs; $($shape:tt)*) => {
        $crate::retained_ordinary::project_type!(@old $($shape)*);
    };
    (both; $($shape:tt)*) => {
        $crate::retained_ordinary::project_type!(@current $($shape)*);
        $crate::retained_ordinary::project_type!(@old $($shape)*);
    };

    (@current newtype $om:ident :: $on:ident => $cm:ident :: $cn:ident) => {
        impl $crate::retained_ordinary::ProjectsToCurrent for $om::$on {
            type Current = $cm::$cn;
            fn to_current(
                &self,
            ) -> Result<$cm::$cn, $crate::retained_ordinary::ProjectionFailure> {
                Ok($cm::$cn(
                    $crate::retained_ordinary::ProjectsToCurrent::to_current(&self.0)?,
                ))
            }
        }
    };
    (@old newtype $om:ident :: $on:ident => $cm:ident :: $cn:ident) => {
        impl $crate::retained_ordinary::ProjectsToOld<$om::$on> for $cm::$cn {
            fn to_old(
                &self,
            ) -> Result<$om::$on, $crate::retained_ordinary::ProjectionFailure> {
                Ok($om::$on(
                    $crate::retained_ordinary::ProjectsToOld::to_old(&self.0)?,
                ))
            }
        }
    };

    (@current struct $om:ident :: $on:ident => $cm:ident :: $cn:ident
        { $($field:ident),* $(,)? }) => {
        $crate::retained_ordinary::project_type!(@current renamed $om::$on => $cm::$cn
            { $($field => $field),* });
    };
    (@old struct $om:ident :: $on:ident => $cm:ident :: $cn:ident
        { $($field:ident),* $(,)? }) => {
        $crate::retained_ordinary::project_type!(@old renamed $om::$on => $cm::$cn
            { $($field => $field),* });
    };

    (@current renamed $om:ident :: $on:ident => $cm:ident :: $cn:ident
        { $($of:ident => $cf:ident),* $(,)? }) => {
        impl $crate::retained_ordinary::ProjectsToCurrent for $om::$on {
            type Current = $cm::$cn;
            fn to_current(
                &self,
            ) -> Result<$cm::$cn, $crate::retained_ordinary::ProjectionFailure> {
                Ok($cm::$cn {
                    $($cf: $crate::retained_ordinary::ProjectsToCurrent::to_current(&self.$of)?,)*
                })
            }
        }
    };
    (@old renamed $om:ident :: $on:ident => $cm:ident :: $cn:ident
        { $($of:ident => $cf:ident),* $(,)? }) => {
        impl $crate::retained_ordinary::ProjectsToOld<$om::$on> for $cm::$cn {
            fn to_old(
                &self,
            ) -> Result<$om::$on, $crate::retained_ordinary::ProjectionFailure> {
                Ok($om::$on {
                    $($of: $crate::retained_ordinary::ProjectsToOld::to_old(&self.$cf)?,)*
                })
            }
        }
    };

    (@current enum $om:ident :: $on:ident => $cm:ident :: $cn:ident {
        unit: [$($unit:ident),* $(,)?];
        tuple: [$($tuple:ident),* $(,)?];
        old_only: [$($old_only:ident),* $(,)?];
        cur_only: [$($cur_only:ident),* $(,)?];
        refused: [$($refused:ident),* $(,)?];
        $(renamed: [$($renamed_old:ident => $renamed_cur:ident),* $(,)?];)?
    }) => {
        impl $crate::retained_ordinary::ProjectsToCurrent for $om::$on {
            type Current = $cm::$cn;
            fn to_current(
                &self,
            ) -> Result<$cm::$cn, $crate::retained_ordinary::ProjectionFailure> {
                Ok(match self {
                    $($om::$on::$unit => $cm::$cn::$unit,)*
                    $($om::$on::$tuple(body) => $cm::$cn::$tuple(
                        $crate::retained_ordinary::ProjectsToCurrent::to_current(body)?,
                    ),)*
                    $($($om::$on::$renamed_old(body) => $cm::$cn::$renamed_cur(
                        $crate::retained_ordinary::ProjectsToCurrent::to_current(body)?,
                    ),)*)?
                    $($om::$on::$old_only { .. } => return Err(
                        $crate::retained_ordinary::ProjectionFailure::NoOldReply(
                            concat!(stringify!($on), ".", stringify!($old_only)),
                        ),
                    ),)*
                    $($om::$on::$refused { .. } => return Err(
                        $crate::retained_ordinary::ProjectionFailure::NoOldReply(
                            concat!(stringify!($on), ".", stringify!($refused)),
                        ),
                    ),)*
                })
            }
        }
    };
    (@old enum $om:ident :: $on:ident => $cm:ident :: $cn:ident {
        unit: [$($unit:ident),* $(,)?];
        tuple: [$($tuple:ident),* $(,)?];
        old_only: [$($old_only:ident),* $(,)?];
        cur_only: [$($cur_only:ident),* $(,)?];
        refused: [$($refused:ident),* $(,)?];
        $(renamed: [$($renamed_old:ident => $renamed_cur:ident),* $(,)?];)?
    }) => {
        impl $crate::retained_ordinary::ProjectsToOld<$om::$on> for $cm::$cn {
            fn to_old(
                &self,
            ) -> Result<$om::$on, $crate::retained_ordinary::ProjectionFailure> {
                Ok(match self {
                    $($cm::$cn::$unit => $om::$on::$unit,)*
                    $($cm::$cn::$tuple(body) => $om::$on::$tuple(
                        $crate::retained_ordinary::ProjectsToOld::to_old(body)?,
                    ),)*
                    $($($cm::$cn::$renamed_cur(body) => $om::$on::$renamed_old(
                        $crate::retained_ordinary::ProjectsToOld::to_old(body)?,
                    ),)*)?
                    $($cm::$cn::$cur_only { .. } => return Err(
                        $crate::retained_ordinary::ProjectionFailure::NoOldReply(
                            concat!(stringify!($cn), ".", stringify!($cur_only)),
                        ),
                    ),)*
                    $($cm::$cn::$refused { .. } => return Err(
                        $crate::retained_ordinary::ProjectionFailure::NoOldReply(
                            concat!(stringify!($cn), ".", stringify!($refused)),
                        ),
                    ),)*
                })
            }
        }
    };
}
pub(crate) use project_type;

// The frozen flow-ethos types, and the current ones of the same declaration.
// They are written once here, for every retained contract: ordinary 0.79 is
// built on the one frozen package, so each of its flow-ethos types is the
// same Rust type. Each declaration is
// the same at flow 062ef9e1 and at the current flow-ethos; the old delivery
// id, LogicalDeliveryId, is not among them, and neither are the types that
// hold it (QueueEntry, NativeInput, ResultPayload, DonePayload, Request,
// Message, Metaflow).
project_type!(both; struct frozen::Address => flow_ethos::Address { aspect, topic, model });
project_type!(both; struct frozen::AnswerableTask => flow_ethos::AnswerableTask { minutes, string });
project_type!(both; enum frozen::Aspect => flow_ethos::Aspect { unit: [Psyche, Mind, Field]; tuple: []; old_only: []; cur_only: []; refused: []; });
project_type!(both; newtype frozen::ClientPath => flow_ethos::ClientPath);
project_type!(both; struct frozen::CodexEndpoint => flow_ethos::CodexEndpoint { client_path, home, control_socket_path, model_name_vector });
project_type!(both; newtype frozen::CommandSigil => flow_ethos::CommandSigil);
project_type!(both; newtype frozen::Context => flow_ethos::Context);
project_type!(both; newtype frozen::ControlSocketPath => flow_ethos::ControlSocketPath);
project_type!(both; newtype frozen::FlowId => flow_ethos::FlowId);
project_type!(both; enum frozen::HarnessKind => flow_ethos::HarnessKind { unit: [Codex, Claude]; tuple: []; old_only: []; cur_only: []; refused: []; });
project_type!(both; struct frozen::HarnessProfile => flow_ethos::HarnessProfile { harness_kind, command_sigil_vector, interrupt_keys, submit_keys });
project_type!(both; newtype frozen::HarnessProfiles => flow_ethos::HarnessProfiles);
project_type!(both; newtype frozen::Home => flow_ethos::Home);
project_type!(both; newtype frozen::InterruptKeys => flow_ethos::InterruptKeys);
project_type!(outputs; struct frozen::Key => flow_ethos::Key { subaspect, topic });
project_type!(both; newtype frozen::KeyName => flow_ethos::KeyName);
project_type!(both; newtype frozen::Lease => flow_ethos::Lease);
project_type!(both; struct frozen::Lock => flow_ethos::Lock { first_address, second_address, until });
project_type!(both; newtype frozen::MessageNexusBinary => flow_ethos::MessageNexusBinary);
project_type!(both; newtype frozen::MessageNexusPath => flow_ethos::MessageNexusPath);
project_type!(both; newtype frozen::MetaAspects => flow_ethos::MetaAspects);
project_type!(both; newtype frozen::Minutes => flow_ethos::Minutes);
project_type!(both; enum frozen::Model => flow_ethos::Model { unit: [Fable, Opus, Sonnet, Haiku, Astra, Sol, Luna, Terra]; tuple: []; old_only: []; cur_only: []; refused: []; });
project_type!(both; newtype frozen::ModelName => flow_ethos::ModelName);
project_type!(both; newtype frozen::Pid => flow_ethos::Pid);
project_type!(both; struct frozen::Process => flow_ethos::Process { pid, started });
project_type!(both; newtype frozen::RequestId => flow_ethos::RequestId);
project_type!(outputs; enum frozen::SentBy => flow_ethos::SentBy { unit: [Unknown, Flow, Unbound]; tuple: [Sender]; old_only: []; cur_only: []; refused: []; });
project_type!(both; newtype frozen::SourceRoot => flow_ethos::SourceRoot);
project_type!(both; newtype frozen::Started => flow_ethos::Started);
project_type!(outputs; enum frozen::State => flow_ethos::State { unit: [Asleep]; tuple: [Awake]; old_only: []; cur_only: []; refused: []; });
project_type!(outputs; enum frozen::Subaspect => flow_ethos::Subaspect { unit: [Vision, Intent, Knowledge, Operation, Trial, Compensation]; tuple: []; old_only: []; cur_only: []; refused: []; });
project_type!(both; newtype frozen::SubmitKeys => flow_ethos::SubmitKeys);
project_type!(both; newtype frozen::Topic => flow_ethos::Topic);
project_type!(both; newtype frozen::Until => flow_ethos::Until);
project_type!(both; newtype frozen::Verbatim => flow_ethos::Verbatim);

/// What an old input arrives as: the current Input it is, or a Send or a
/// SendSeveral kept as written, each request admitted at the priority it
/// wrote. A priority a sender wrote before a message named none keeps its
/// timing.
#[derive(Debug, PartialEq)]
pub(crate) enum Arrival {
    Current(Box<current::Input>),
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
    fn answer_as_written(&self) -> Result<Arrival, ProjectionFailure>;
}

/// The old RequestId is the frozen flow-ethos's, declared as the current
/// one is, a String; it is a different Rust type, so it crosses by its own
/// projection and is not shared.
impl KeepsAnswer for frozen::RequestId {
    fn answer_as_written(&self) -> Result<Arrival, ProjectionFailure> {
        Ok(Arrival::AnswerAsWritten(self.to_current()?))
    }
}

#[derive(Debug)]
pub(crate) enum ProjectionFailure {
    Archive(rkyv::rancor::Error),
    NoOldReply(&'static str),
    /// A faculty name whose word the other form refuses.
    Name(crate::faculty_crossing::NameRefused),
}

impl From<crate::faculty_crossing::NameRefused> for ProjectionFailure {
    fn from(refused: crate::faculty_crossing::NameRefused) -> Self {
        Self::Name(refused)
    }
}

impl From<rkyv::rancor::Error> for ProjectionFailure {
    fn from(error: rkyv::rancor::Error) -> Self {
        Self::Archive(error)
    }
}

/// A failure in the words of the contract it happened in, as its peer reads
/// it, whether an input or an output failed to project: "ordinary 0.79", "ordinary 0.88".
pub(crate) trait WordsProjectionFailure {
    fn worded(&self, contract: &str) -> String;
}

impl WordsProjectionFailure for ProjectionFailure {
    fn worded(&self, contract: &str) -> String {
        match self {
            Self::Archive(error) => format!("{contract} projection failed: {error}"),
            Self::NoOldReply(variant) => format!("{contract} has no {variant} reply"),
            Self::Name(refused) => format!("{contract} projection failed: {refused}"),
        }
    }
}

/// A value whose type tree is declared identically at both pins, carried
/// across by its archive. The two pins' flow-ethos types are different Rust
/// types, so the value is restored as the other pin's type from the bytes of
/// its own: an archive is the layout of the declaration, which is the same.
macro_rules! cross {
    ($value:expr) => {
        rkyv::from_bytes::<_, rkyv::rancor::Error>(&rkyv::to_bytes::<rkyv::rancor::Error>($value)?)?
    };
}

pub(crate) use cross;

// One old type and the current type of its declaration, projected in the
// direction its entrance needs (`inputs`, `outputs` or `both`, as
// `project_type!` reads them), where only the named fields or variants hold a
// changed declaration:
//   struct  the named fields, the same on both sides: `typed` ones by the
//           projection of their type, `crossed` ones by archive;
//   enum    `unit` variants, `typed` and `crossed` tuple variants both sides
//           declare, `old_only` and `cur_only` variants one side declares,
//           and optional `renamed: [old => current]` variants the two sides
//           declare under different names, their payload crossed, and
//           optional `becomes: [current => old]` current variants the old
//           side has no form for, each answered as the old unit variant
//           named (a current-to-old direction only).
// Every field and variant of the matched side is placed: there is no
// catch-all, so one added to either declaration does not compile until it is.
macro_rules! project_crossing {
    (inputs; $($shape:tt)*) => {
        $crate::retained_ordinary::project_crossing!(@current $($shape)*);
    };
    (outputs; $($shape:tt)*) => {
        $crate::retained_ordinary::project_crossing!(@old $($shape)*);
    };
    (both; $($shape:tt)*) => {
        $crate::retained_ordinary::project_crossing!(@current $($shape)*);
        $crate::retained_ordinary::project_crossing!(@old $($shape)*);
    };

    (@current struct $om:ident :: $on:ident => $cm:ident :: $cn:ident {
        typed: [$($typed:ident),* $(,)?];
        crossed: [$($crossed:ident),* $(,)?];
    }) => {
        impl $crate::retained_ordinary::ProjectsToCurrent for $om::$on {
            type Current = $cm::$cn;
            fn to_current(
                &self,
            ) -> Result<$cm::$cn, $crate::retained_ordinary::ProjectionFailure> {
                Ok($cm::$cn {
                    $($typed: $crate::retained_ordinary::ProjectsToCurrent::to_current(&self.$typed)?,)*
                    $($crossed: $crate::retained_ordinary::cross!(&self.$crossed),)*
                })
            }
        }
    };
    (@old struct $om:ident :: $on:ident => $cm:ident :: $cn:ident {
        typed: [$($typed:ident),* $(,)?];
        crossed: [$($crossed:ident),* $(,)?];
    }) => {
        impl $crate::retained_ordinary::ProjectsToOld<$om::$on> for $cm::$cn {
            fn to_old(
                &self,
            ) -> Result<$om::$on, $crate::retained_ordinary::ProjectionFailure> {
                Ok($om::$on {
                    $($typed: $crate::retained_ordinary::ProjectsToOld::to_old(&self.$typed)?,)*
                    $($crossed: $crate::retained_ordinary::cross!(&self.$crossed),)*
                })
            }
        }
    };

    (@current enum $om:ident :: $on:ident => $cm:ident :: $cn:ident {
        unit: [$($unit:ident),* $(,)?];
        typed: [$($typed:ident),* $(,)?];
        crossed: [$($crossed:ident),* $(,)?];
        old_only: [$($old_only:ident),* $(,)?];
        cur_only: [$($cur_only:ident),* $(,)?];
        $(renamed: [$($renamed_old:ident => $renamed_cur:ident),* $(,)?];)?
        $(renamed_typed: [$($typed_old:ident => $typed_cur:ident),* $(,)?];)?
        $(becomes: [$($becomes_cur:ident => $becomes_old:ident),* $(,)?];)?
    }) => {
        impl $crate::retained_ordinary::ProjectsToCurrent for $om::$on {
            type Current = $cm::$cn;
            fn to_current(
                &self,
            ) -> Result<$cm::$cn, $crate::retained_ordinary::ProjectionFailure> {
                Ok(match self {
                    $($om::$on::$unit => $cm::$cn::$unit,)*
                    $($om::$on::$typed(body) => $cm::$cn::$typed(
                        $crate::retained_ordinary::ProjectsToCurrent::to_current(body)?,
                    ),)*
                    $($om::$on::$crossed(body) => $cm::$cn::$crossed($crate::retained_ordinary::cross!(body)),)*
                    $($($om::$on::$typed_old(body) => $cm::$cn::$typed_cur(
                        $crate::retained_ordinary::ProjectsToCurrent::to_current(body)?,
                    ),)*)?
                    $($($om::$on::$renamed_old(body) => $cm::$cn::$renamed_cur($crate::retained_ordinary::cross!(body)),)*)?
                    $($om::$on::$old_only { .. } => return Err(
                        $crate::retained_ordinary::ProjectionFailure::NoOldReply(
                            concat!(stringify!($on), ".", stringify!($old_only)),
                        ),
                    ),)*
                })
            }
        }
    };
    (@old enum $om:ident :: $on:ident => $cm:ident :: $cn:ident {
        unit: [$($unit:ident),* $(,)?];
        typed: [$($typed:ident),* $(,)?];
        crossed: [$($crossed:ident),* $(,)?];
        old_only: [$($old_only:ident),* $(,)?];
        cur_only: [$($cur_only:ident),* $(,)?];
        $(renamed: [$($renamed_old:ident => $renamed_cur:ident),* $(,)?];)?
        $(renamed_typed: [$($typed_old:ident => $typed_cur:ident),* $(,)?];)?
        $(becomes: [$($becomes_cur:ident => $becomes_old:ident),* $(,)?];)?
    }) => {
        impl $crate::retained_ordinary::ProjectsToOld<$om::$on> for $cm::$cn {
            fn to_old(
                &self,
            ) -> Result<$om::$on, $crate::retained_ordinary::ProjectionFailure> {
                Ok(match self {
                    $($cm::$cn::$unit => $om::$on::$unit,)*
                    $($cm::$cn::$typed(body) => $om::$on::$typed(
                        $crate::retained_ordinary::ProjectsToOld::to_old(body)?,
                    ),)*
                    $($cm::$cn::$crossed(body) => $om::$on::$crossed($crate::retained_ordinary::cross!(body)),)*
                    $($($cm::$cn::$typed_cur(body) => $om::$on::$typed_old(
                        $crate::retained_ordinary::ProjectsToOld::to_old(body)?,
                    ),)*)?
                    $($($cm::$cn::$renamed_cur(body) => $om::$on::$renamed_old($crate::retained_ordinary::cross!(body)),)*)?
                    $($($cm::$cn::$becomes_cur { .. } => $om::$on::$becomes_old,)*)?
                    $($cm::$cn::$cur_only { .. } => return Err(
                        $crate::retained_ordinary::ProjectionFailure::NoOldReply(
                            concat!(stringify!($cn), ".", stringify!($cur_only)),
                        ),
                    ),)*
                })
            }
        }
    };
}
pub(crate) use project_crossing;
