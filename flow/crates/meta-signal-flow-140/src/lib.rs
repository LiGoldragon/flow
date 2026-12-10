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
pub use signal::{ContractDigest, Contracted, Handshake, HandshakeReceipt, HandshakeRejection};

pub const ETHOS: &str = include_str!("../ethos/signal.ethos");
/// The whole contract this socket speaks: the meta Signal, the override
/// panel standing at its root.
pub const CONTRACT: &str = ETHOS;
pub const WIRE_VERSION: &str = env!("CARGO_PKG_VERSION");

/// The contract is identified on the wire by the digest of its authored
/// Ethos source and of the ordinary Ethos source whose types it nests; the
/// querying side greets with it. A change to a nested ordinary type, such as
/// the send acceptance a send outcome carries, or to a library type, such as
/// the faculty name, changes this greeting, so two meta layouts never greet
/// as one.
impl signal::Contracted for Input {
    const CONTRACT_SOURCE: &'static str = CONTRACT;

    fn greeting() -> Handshake {
        Handshake::of_source(&format!(
            "{}\n{}\n{}",
            Self::CONTRACT_SOURCE,
            signal_flow::ETHOS,
            flow_ethos::ETHOS
        ))
    }
}
