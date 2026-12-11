pub mod generated;
pub use generated::signal::ConfigurationChange as Configuration;
pub use generated::signal::*;

pub use flow_ethos::{
    Aspect, Blake3, ClientPath, CodexEndpoint, CommandSigil, ControlSocketPath, HarnessKind,
    HarnessProfile, HarnessProfiles, Hash, Home, InterruptKeys, Key, KeyName, MessageNexusBinary,
    MessageNexusPath, MetaAspects, MetaSocketPath, Model, ModelName, OrdinarySocketPath, Path,
    Repository, Source, SourceRoot, Subaspect, SubmitKeys, Topic,
};

pub use flow_ethos::Hash as SourceHash;
pub use flow_ethos::Path as SourcePath;
pub use flow_ethos::Repository as SourceRepository;

pub use signal::{ByteViewable, Restorable, Signal, Signalizable};

/// The greeting every meta connection opens with, re-exported so a peer
/// greets through this contract alone.
pub use signal::{ContractDigest, Contracted, Handshake, HandshakeReceipt};

pub const ETHOS: &str = include_str!("../ethos/signal.ethos");
/// The whole contract this socket speaks: the meta Signal, the override
/// panel standing at its root.
pub const CONTRACT: &str = ETHOS;
pub const WIRE_VERSION: &str = env!("CARGO_PKG_VERSION");
