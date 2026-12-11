pub mod faculty;
pub mod generated;
pub mod naming;
pub mod place;
pub mod socket_link;

pub use faculty::{
    CamelId, ListingPlace, NameOrdering, NeverAdded, OpenEnum, OpenEnumAdded, OpenEnumAdding,
    OpenEnumRefusal, OpenEnumRegistering, OpenEnumVariants, Registry,
};
pub use generated::delivery::*;
pub use generated::library::*;
pub use naming::MessageSender;
// The ruled message contract, a namespace of its own until the store
// migration retires the shapes library.rs gives the stored records.
pub use generated::message;

pub const ETHOS: &str = include_str!("../ethos/library.ethos");

/// The digest of the generated namespaces this root re-exports, delivery's
/// then library's, in the order of their `pub use`; it shadows their glob
/// constants. The hand-written modules add nothing (ethos-zero 41). The
/// message namespace keeps its own at `message::DIGEST`.
pub const DIGEST: signal::ContractDigest =
    signal::Handshake::composed(generated::delivery::DIGEST, &[generated::library::DIGEST]);
