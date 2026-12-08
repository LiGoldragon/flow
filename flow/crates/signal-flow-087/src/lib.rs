pub mod generated;
pub use generated::signal::*;

pub use flow_ethos::MessageSender;
/// Every metaflow whole, as Observe.Metaflows answers it. Metaflow, here,
/// is a faculty and its state, as MetaflowsWithIds lists it.
pub use flow_ethos::Metaflow as ObservedMetaflow;
pub use flow_ethos::{
    Address, AnswerableTask, Aspect, Context, DeliveryId, DonePayload, Faculty, FlowId,
    HarnessKind, Key, Lock, Message, MetaSocketPath, Model, ModelName, NativeInput,
    OrdinarySocketPath, Process, QueueEntry, Request, RequestId, ResultPayload, SentBy, Source,
    Start, State, Subaspect, Target, Topic, Verbatim,
};

pub use signal::{ByteViewable, Restorable, Signal, Signalizable};

/// The greeting every ordinary connection opens with, re-exported so a peer
/// greets through this contract alone, whatever Signal its own contracts
/// are built on.
pub use signal::{ContractDigest, Contracted, Handshake, HandshakeReceipt, HandshakeRejection};

pub const ETHOS: &str = include_str!("../ethos/signal.ethos");
pub const WIRE_VERSION: &str = env!("CARGO_PKG_VERSION");

/// The contract is identified on the wire by the digest of its authored
/// Ethos source; the querying side greets with it.
impl signal::Contracted for Input {
    const CONTRACT_SOURCE: &'static str = ETHOS;
}
