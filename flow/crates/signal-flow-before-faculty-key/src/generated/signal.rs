#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    unused_extern_crates,
    clippy::type_complexity
)]
#[rustfmt::skip]
extern crate alloc;
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Metaflow {
    pub faculty: flow_ethos::Faculty,
    pub state: flow_ethos::State,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum TakeDownRejection {
    UnknownAddress,
    Locked,
    CustodyUnresolved,
    NativeCloseRefused,
    PersistenceRefused,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct SessionId(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for SessionId {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Tokens(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Timestamp(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct FlowType(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for FlowType {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct EndpointPath(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for EndpointPath {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct HerdrSessionName(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for HerdrSessionName {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct HerdrAgentName(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for HerdrAgentName {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct HerdrWorkspaceId(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for HerdrWorkspaceId {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct HerdrPaneId(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for HerdrPaneId {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct HerdrTerminalId(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for HerdrTerminalId {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct LaunchRequestId(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for LaunchRequestId {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct ModuleIdentity(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for ModuleIdentity {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct SystemModules(pub alloc::vec::Vec<ModuleIdentity>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct PromptModules(pub alloc::vec::Vec<ModuleIdentity>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Effort(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for Effort {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct RememberingDepth(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Remembering {
    Predecessors(RememberingDepth),
    Custom(alloc::vec::Vec<flow_ethos::FlowId>),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct LaunchRequest {
    pub address: flow_ethos::Address,
    pub remembering: Remembering,
    pub instruction_prompt: InstructionPrompt,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct SystemPromptText(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for SystemPromptText {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct SystemPromptSha256(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for SystemPromptSha256 {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct InstructionPrompt(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for InstructionPrompt {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Command(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for Command {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct FirstPromptBody(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for FirstPromptBody {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct PromptPartText(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for PromptPartText {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct PromptSha256(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for PromptSha256 {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct NativeSessionId(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for NativeSessionId {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct NativeTurnId(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for NativeTurnId {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct ReceiptSha256(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for ReceiptSha256 {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct TranscriptDevice(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for TranscriptDevice {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct TranscriptInode(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for TranscriptInode {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct TranscriptByteOffset(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct TranscriptPrefixSha256(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for TranscriptPrefixSha256 {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct TranscriptRootDevice(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for TranscriptRootDevice {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct TranscriptRootInode(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for TranscriptRootInode {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct PartsSubmitted(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct StopsReported(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct LeaveOut(pub flow_ethos::FeatureName);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct LeaveOuts(pub alloc::vec::Vec<LeaveOut>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum FlowKind {
    Regular,
    Simplified,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum ToolSet {
    Default,
    Explicit(alloc::vec::Vec<alloc::string::String>),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct DeclaredTools(pub alloc::vec::Vec<alloc::string::String>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct FixedTools(pub alloc::vec::Vec<alloc::string::String>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ObservedTools(pub alloc::vec::Vec<alloc::string::String>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ToolCatalogObservation {
    pub declared_tools: DeclaredTools,
    pub fixed_tools: FixedTools,
    pub observed_tools_option: core::option::Option<ObservedTools>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ToolCatalogReceipt {
    pub declared_tools: DeclaredTools,
    pub fixed_tools: FixedTools,
    pub observed_tools: ObservedTools,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ToolCatalogAuthorization {
    pub launch_request_id: LaunchRequestId,
    pub harness_kind: flow_ethos::HarnessKind,
    pub tool_catalog_receipt: ToolCatalogReceipt,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ToolCatalogRefusal {
    pub harness_kind: flow_ethos::HarnessKind,
    pub tool_catalog_observation: ToolCatalogObservation,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ArtifactToolsAllowed(pub bool);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct LaunchProfile {
    pub launch_request_id: LaunchRequestId,
    pub system_modules: SystemModules,
    pub prompt_modules: PromptModules,
    pub remembering: Remembering,
    pub address: flow_ethos::Address,
    pub model_name: flow_ethos::ModelName,
    pub effort: Effort,
    pub flow_id_option: core::option::Option<flow_ethos::FlowId>,
    pub herdr_session_name: HerdrSessionName,
    pub leave_outs_option: core::option::Option<LeaveOuts>,
    pub flow_kind: FlowKind,
    pub tool_set: ToolSet,
    pub instruction_prompt: InstructionPrompt,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct TargetReceiptRequest {
    pub launch_request_id: LaunchRequestId,
    pub prompt_sha256: PromptSha256,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct PromptPart {
    pub prompt_part_text: PromptPartText,
    pub prompt_sha256: PromptSha256,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct FirstPromptPayload {
    pub first_prompt_body: FirstPromptBody,
    pub prompt_sha256: PromptSha256,
    pub prompt_part_vector: alloc::vec::Vec<PromptPart>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct SystemPrompt {
    pub system_prompt_text: SystemPromptText,
    pub system_prompt_sha256: SystemPromptSha256,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ComposedLaunch {
    pub launch_profile: LaunchProfile,
    pub harness_kind: flow_ethos::HarnessKind,
    pub system_prompt: SystemPrompt,
    pub first_prompt_payload: FirstPromptPayload,
    pub target_receipt_request: TargetReceiptRequest,
    pub leave_outs: LeaveOuts,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct HerdrPaneBinding {
    pub launch_request_id: LaunchRequestId,
    pub herdr_session_name: HerdrSessionName,
    pub herdr_agent_name: HerdrAgentName,
    pub herdr_workspace_id: HerdrWorkspaceId,
    pub herdr_pane_id: HerdrPaneId,
    pub herdr_terminal_id: HerdrTerminalId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct NativeLaunchIntent {
    pub launch_request_id: LaunchRequestId,
    pub prompt_sha256: PromptSha256,
    pub system_prompt_sha256: SystemPromptSha256,
    pub harness_kind: flow_ethos::HarnessKind,
    pub model_name: flow_ethos::ModelName,
    pub effort: Effort,
    pub prompt_sha256_vector: alloc::vec::Vec<PromptSha256>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct NativeLaunchBinding {
    pub launch_request_id: LaunchRequestId,
    pub flow_id: flow_ethos::FlowId,
    pub native_session_id: NativeSessionId,
    pub harness_kind: flow_ethos::HarnessKind,
    pub herdr_pane_binding: HerdrPaneBinding,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct RegistrationAcknowledgement {
    pub launch_request_id: LaunchRequestId,
    pub flow_id: flow_ethos::FlowId,
    pub native_session_id: NativeSessionId,
    pub herdr_pane_binding: HerdrPaneBinding,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct NativeTranscriptCursor {
    pub native_session_id: NativeSessionId,
    pub harness_kind: flow_ethos::HarnessKind,
    pub transcript_device: TranscriptDevice,
    pub transcript_inode: TranscriptInode,
    pub transcript_byte_offset: TranscriptByteOffset,
    pub transcript_prefix_sha256: TranscriptPrefixSha256,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct NativeTranscriptAbsence {
    pub native_session_id: NativeSessionId,
    pub harness_kind: flow_ethos::HarnessKind,
    pub transcript_root_device: TranscriptRootDevice,
    pub transcript_root_inode: TranscriptRootInode,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum NativeTranscriptBoundary {
    Existing(NativeTranscriptCursor),
    Absent(NativeTranscriptAbsence),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct PromptDeliveryIntent {
    pub launch_request_id: LaunchRequestId,
    pub prompt_sha256: PromptSha256,
    pub flow_id: flow_ethos::FlowId,
    pub native_session_id: NativeSessionId,
    pub harness_kind: flow_ethos::HarnessKind,
    pub model_name: flow_ethos::ModelName,
    pub effort: Effort,
    pub prompt_sha256_vector: alloc::vec::Vec<PromptSha256>,
    pub parts_submitted: PartsSubmitted,
    pub stops_reported: StopsReported,
    pub leave_outs: LeaveOuts,
    pub herdr_pane_binding: HerdrPaneBinding,
    pub native_transcript_boundary: NativeTranscriptBoundary,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct NativeTargetReceipt {
    pub launch_request_id: LaunchRequestId,
    pub prompt_sha256: PromptSha256,
    pub flow_id: flow_ethos::FlowId,
    pub native_session_id: NativeSessionId,
    pub native_turn_id: NativeTurnId,
    pub receipt_sha256: ReceiptSha256,
    pub model_name: flow_ethos::ModelName,
    pub effort: Effort,
    pub prompt_sha256_vector: alloc::vec::Vec<PromptSha256>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum PromptDeliveryResult {
    Observed(NativeTargetReceipt),
    Ambiguous(PromptDeliveryIntent),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum LaunchAttemptPhase {
    Reserved,
    NativeLaunchIntentRecorded,
    NativeBound,
    RegistrationAcknowledged,
    PromptIntentRecorded,
    PromptObserved,
    PromptAmbiguous,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct LaunchAttempt {
    pub launch_request_id: LaunchRequestId,
    pub launch_profile: LaunchProfile,
    pub prompt_sha256: PromptSha256,
    pub origin: Origin,
    pub launch_attempt_phase: LaunchAttemptPhase,
    pub native_launch_intent_option: core::option::Option<NativeLaunchIntent>,
    pub native_launch_binding_option: core::option::Option<NativeLaunchBinding>,
    pub registration_acknowledgement_option: core::option::Option<
        RegistrationAcknowledgement,
    >,
    pub prompt_delivery_intent_option: core::option::Option<PromptDeliveryIntent>,
    pub prompt_delivery_result_option: core::option::Option<PromptDeliveryResult>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum LaunchStatusOutcome {
    Started(Launched),
    Replaced(Replaced),
    StartRejected(StartRejection),
    ReplaceRejected(ReplaceRejection),
    ReapPending(ReapPending),
    HandoverPending(HandoverPending),
    HandoverSuperseded(HandoverSuperseded),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct LaunchInspection {
    pub launch_attempt: LaunchAttempt,
    pub launch_status_outcome_option: core::option::Option<LaunchStatusOutcome>,
    pub flow_node_option: core::option::Option<FlowNode>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum LaunchAttemptReservation {
    Reserved(LaunchAttempt),
    Existing(LaunchAttempt),
    Conflict,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct FlowOrigin {
    pub flow_id: flow_ethos::FlowId,
    pub session_id: SessionId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Origin {
    Flow(FlowOrigin),
    Unbound,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct RecipientResolutionRequest(pub flow_ethos::FlowId);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct StopRequest(pub flow_ethos::FlowId);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum RouteReadiness {
    Ready,
    Parked,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Available_Data {
    pub endpoint_path: EndpointPath,
    pub route_readiness: RouteReadiness,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum EndpointSelection {
    Available(Available_Data),
    Unavailable,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct HerdrRoute {
    pub herdr_session_name: HerdrSessionName,
    pub herdr_agent_name: HerdrAgentName,
    pub herdr_pane_id: HerdrPaneId,
    pub herdr_terminal_id: HerdrTerminalId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum HerdrRouteSelection {
    Available(HerdrRoute),
    Unavailable,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum FlowLifecycle {
    Pending,
    Active,
    Stopped,
    Retired,
    Exited,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct FlowNode {
    pub flow_id: flow_ethos::FlowId,
    pub session_id: SessionId,
    pub harness_kind: flow_ethos::HarnessKind,
    pub endpoint_selection: EndpointSelection,
    pub herdr_route_selection: HerdrRouteSelection,
    pub origin: Origin,
    pub flow_lifecycle: FlowLifecycle,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Launched {
    pub flow_id: flow_ethos::FlowId,
    pub session_id: SessionId,
    pub herdr_route_selection: HerdrRouteSelection,
    pub origin: Origin,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Refreshed {
    pub address: flow_ethos::Address,
    pub flow_id: flow_ethos::FlowId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct RefreshQueued {
    pub address: flow_ethos::Address,
    pub flow_id: flow_ethos::FlowId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum BindingRefusal {
    PaneMismatch,
    TerminalMismatch,
    HarnessMismatch,
    NotReady,
    ReservedIdentityMismatch,
    ClaimUnavailable,
    ObservationRefused,
    TransportRefused,
    Unclassified,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct LeaveOutRefusal(pub LeaveOut);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum ModelRefusal {
    Unconfigured,
    Differs(flow_ethos::ModelName),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum ContextRefusal {
    ComposerUnavailable,
    ComposerRejected(alloc::string::String),
    MetaflowMismatch,
    PayloadMismatch,
    ModuleMissing(core::option::Option<ModuleIdentity>),
    RecordMissing,
    SystemTooLarge,
    ModuleTooLarge,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct HerdrErrorCode(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for HerdrErrorCode {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct HerdrErrorMessage(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for HerdrErrorMessage {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct HerdrRefusal {
    pub herdr_error_code_option: core::option::Option<HerdrErrorCode>,
    pub herdr_error_message: HerdrErrorMessage,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum SpawnRefusalCause {
    Herdr(HerdrRefusal),
    ControlCharacter,
    CommandTooLong,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum FirstTurn {
    Answered,
    InProgress,
    Unanswered,
    Unread,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum ThreadArchive {
    Archived,
    ArchiveRefused,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct OpenedThread {
    pub native_session_id: NativeSessionId,
    pub first_turn: FirstTurn,
    pub thread_archive: ThreadArchive,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct HarnessSpawnRefusal {
    pub spawn_refusal_cause: SpawnRefusalCause,
    pub opened_thread_option: core::option::Option<OpenedThread>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum NativeTargetRefusal {
    HerdrUnreadable,
    PaneMismatch,
    NoNativeSession,
    IdentityInexact,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum RegistrationRefusal {
    RouteUnverified,
    RoleConflict,
    RoleUnrecorded,
    PaneBindingForeign,
    AcknowledgementMismatch,
    PromptNotCanonical,
    NativeTarget(NativeTargetRefusal),
    TranscriptBoundary,
    ThreadNotNamed,
    Unclassified,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum NativeLaunchStage {
    Open,
    CodexThread,
    Spawn,
    Bind,
    Naming,
    Receipt,
    Confirm,
    Unclassified,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum NativeLaunchFailure {
    PaneTargetMismatch,
    NativeSessionMissing,
    NativeIdentityConflict,
    FlowClaimUnavailable,
    HarnessMismatch,
    HerdrUnreadable,
    ForeignBinding,
    InvalidFlowId,
    NotReady,
    TranscriptUnreadable,
    TitleReadbackDiffers,
    CodexNamingRefused,
    PaneLabelRefused,
    AdapterRefused,
    BoundaryMismatch,
    ThreadNotNamed,
    PartDiffers,
    LeaveOutShown,
    ModelOrEffortDiffers,
    SessionUnrecorded,
    Unclassified,
    SendToolUnsupported,
    WorkspaceLabelRefused,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct NativeLaunchRefusal {
    pub native_launch_stage: NativeLaunchStage,
    pub native_launch_failure: NativeLaunchFailure,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct HandoverUnreadable_Data {
    pub flow_id: flow_ethos::FlowId,
    pub handover_fault: HandoverFault,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct RecoveryUnavailable_Data {
    pub address: flow_ethos::Address,
    pub flow_id: flow_ethos::FlowId,
    pub string: alloc::string::String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct RecoveryPredecessorMismatch_Data {
    pub first_address: flow_ethos::Address,
    pub second_address: flow_ethos::Address,
    pub first_flow_id: flow_ethos::FlowId,
    pub second_flow_id: flow_ethos::FlowId,
    pub third_flow_id: flow_ethos::FlowId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum CompositionRefusal {
    InvalidLaunchRequestId,
    InvalidModelName,
    InvalidEffort,
    InvalidToolSet,
    InvalidHerdrSessionName,
    InvalidSystemModules,
    InvalidPromptModules,
    InvalidRemembering,
    InexactModel,
    Unconfigured,
    PresentationUnavailable,
    Unrecorded,
    HandoverUnreadable(HandoverUnreadable_Data),
    RecoveryUnavailable(RecoveryUnavailable_Data),
    RecoveryPredecessorMismatch(RecoveryPredecessorMismatch_Data),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum HandoverFault {
    InvalidPredecessor,
    RootUnresolved,
    NotUtf8,
    Unreadable(alloc::string::String),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum HarnessFlagsRefusal {
    UnclosedSingleQuote,
    UnclosedDoubleQuote,
    TrailingEscape,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum StartRejection {
    CompositionRefused(CompositionRefusal),
    MalformedHarnessFlags(HarnessFlagsRefusal),
    LaunchRequestConflict,
    LaunchPersistenceRefused,
    NativeLaunchRefused(NativeLaunchRefusal),
    BindingRefused(BindingRefusal),
    RegistrationRefused(RegistrationRefusal),
    IntentPersistenceRefused,
    OriginUnavailable,
    AddressAwake,
    ContextRefused(ContextRefusal),
    LeaveOutRefused(LeaveOutRefusal),
    HarnessSpawnRefused(HarnessSpawnRefusal),
    ModelRefused(ModelRefusal),
    Undeclared,
    TopicRefused(flow_ethos::Topic),
    ToolCatalogRefused(ToolCatalogRefusal),
    ParkedLaunchDropped,
    StartRequired,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct CallerNotCurrent_Data {
    pub flow_id: flow_ethos::FlowId,
    pub flow_id_option: core::option::Option<flow_ethos::FlowId>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum RefreshRejection {
    NotAwake,
    Locked,
    CloseRefused,
    PersistenceRefused,
    HerdrUnavailable,
    SuccessorRefused(ReplaceRejection),
    Undeclared,
    SuccessorUnconfirmed,
    CallerNotCurrent(CallerNotCurrent_Data),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum RecipientResolutionRejection {
    UnknownFlow,
    FlowUnavailable,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum StopRejection {
    UnknownFlow,
    AlreadyStopped,
    RouteUnavailable,
    CloseRefused,
    PersistenceRefused,
    Restarting,
    SpawnUnproven,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ResumeRefused_Data {
    pub flow_id: flow_ethos::FlowId,
    pub string: alloc::string::String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ToolCatalogRefused_Data {
    pub flow_id: flow_ethos::FlowId,
    pub tool_catalog_refusal: ToolCatalogRefusal,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum RestartRefusal {
    UnknownFlow(flow_ethos::FlowId),
    NoHeldSession(flow_ethos::FlowId),
    TranscriptAbsent(flow_ethos::FlowId),
    Busy(flow_ethos::FlowId),
    CloseRefused(flow_ethos::FlowId),
    ResumeRefused(ResumeRefused_Data),
    Interrupted(flow_ethos::FlowId),
    Unsupported(flow_ethos::FlowId),
    Asleep(flow_ethos::FlowId),
    ToolCatalogRefused(ToolCatalogRefused_Data),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Replaced {
    pub flow_id: flow_ethos::FlowId,
    pub launched: Launched,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum ReplaceRejection {
    PredecessorAbsent,
    UnknownPredecessor,
    PredecessorStopped,
    LaunchRefused(StartRejection),
    Locked,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ReapPending {
    pub address: flow_ethos::Address,
    pub predecessor: Predecessor,
    pub launched: Launched,
    pub reap_standing: ReapStanding,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum ReapStanding {
    Owed,
    Unrecorded,
    PredecessorMissing,
    PredecessorUnknown,
    HerdrUnavailable,
    CloseRefused,
    HandoverRefused(HandoverCloseRefusal),
    SettleUnrecorded,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct HandoverPending {
    pub address: flow_ethos::Address,
    pub handover_owner: HandoverOwner,
    pub launched: Launched,
    pub handover_close_refusal: HandoverCloseRefusal,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct HandoverSuperseded {
    pub address: flow_ethos::Address,
    pub handover_owner: HandoverOwner,
    pub launched: Launched,
    pub successor: Successor,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct HandoverOwner(pub flow_ethos::FlowId);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum HandoverCloseRefusal {
    PersistenceRefused,
    Owner(HandoverOwnerRefusal),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum HandoverOwnerRefusal {
    Live(flow_ethos::FlowId),
    Missing(flow_ethos::FlowId),
    Unknown(flow_ethos::FlowId),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum ObserveSelection {
    Launch(LaunchRequestId),
    Agent(flow_ethos::FlowId),
    Retirement(flow_ethos::Address),
    Undecodable,
    TurnEnds,
    Metaflows,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct HandoverGeneration(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Predecessor(pub flow_ethos::FlowId);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Successor(pub flow_ethos::FlowId);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct HandoverGenerationKey {
    pub address: flow_ethos::Address,
    pub handover_generation: HandoverGeneration,
    pub predecessor: Predecessor,
    pub successor: Successor,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct GitCommit(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for GitCommit {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct GitBlob(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for GitBlob {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct ArchiveDocumentPath(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for ArchiveDocumentPath {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct HandoverArchiveIdentity {
    pub git_commit: GitCommit,
    pub archive_document_path: ArchiveDocumentPath,
    pub git_blob: GitBlob,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct RetirementSnapshot {
    pub address: flow_ethos::Address,
    pub handover_generation_key_vector: alloc::vec::Vec<HandoverGenerationKey>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ArchiveCommitted {
    pub handover_generation_key: HandoverGenerationKey,
    pub handover_archive_identity: HandoverArchiveIdentity,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum RetirementChange {
    GenerationClosed(HandoverGenerationKey),
    ArchiveCommitted(ArchiveCommitted),
    GenerationRemoved(HandoverGenerationKey),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum RetirementObservationFailure {
    Overflow,
    MissingEvidence(alloc::string::String),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum AgentState {
    Idle,
    Working,
    Blocked,
    Done,
    Unknown,
    Gone,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct AgentObservation {
    pub flow_id: flow_ethos::FlowId,
    pub agent_state: AgentState,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum LaunchStatusRejection {
    UnknownLaunchRequest,
    PersistenceRefused,
    ReadViewChanged,
    InconsistentRecords,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct CallerIdentity {
    pub flow_id: flow_ethos::FlowId,
    pub aspect: flow_ethos::Aspect,
    pub model_name: flow_ethos::ModelName,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum CallerResolutionRejection {
    CallerUnknown,
    CallerMismatch(CallerIdentity),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Title(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for Title {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Presentation {
    pub title: Title,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct TranscriptPath(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for TranscriptPath {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct SeatPane {
    pub herdr_session_name: HerdrSessionName,
    pub herdr_pane_id: HerdrPaneId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct PaneLabel(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for PaneLabel {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ObservedAt(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct SeatEvidence {
    pub seat_pane_option: core::option::Option<SeatPane>,
    pub pane_label_option: core::option::Option<PaneLabel>,
    pub native_session_id_option: core::option::Option<NativeSessionId>,
    pub observed_at: ObservedAt,
    pub process: flow_ethos::Process,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct UndecodableFrame {
    pub flow_id_option: core::option::Option<flow_ethos::FlowId>,
    pub seat_evidence: SeatEvidence,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct TurnEnd {
    pub address: flow_ethos::Address,
    pub harness_kind: flow_ethos::HarnessKind,
    pub flow_id: flow_ethos::FlowId,
    pub observed_at: ObservedAt,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Unknown_Data {
    Address(flow_ethos::Address),
    Lock(flow_ethos::Lock),
    FlowId(flow_ethos::FlowId),
    Key(flow_ethos::Key),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Refusal_WrongAnswer_Data {
    pub request_id: flow_ethos::RequestId,
    pub request_kind: RequestKind,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Refusal {
    Locked,
    Held(flow_ethos::Lock),
    Awake(flow_ethos::FlowId),
    Asleep,
    Lapsed,
    Unknown(Unknown_Data),
    NotConfigured,
    NotMessage,
    Taken(flow_ethos::Address),
    Unidentified(SeatEvidence),
    Store(alloc::string::String),
    NotSendServer(flow_ethos::Process),
    Oversized(SendPayloadSize),
    Direct(alloc::string::String),
    TopicRefused(flow_ethos::Topic),
    Unresolved,
    RequestIdSpaceFull,
    RequestIdDrawsCollided,
    MinutesRefused(MinutesRefusal),
    PermaflowHeld(flow_ethos::Address),
    HeldElsewhere(flow_ethos::Address),
    WrongAnswer(Refusal_WrongAnswer_Data),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum RequestKind {
    Order,
    Question,
    Living,
    Result,
    Notice,
    Task,
    Done,
    Reminder,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum MinutesRefusal {
    Zero,
    Negative,
    Unreachable,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ActualBytes(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct MaximumBytes(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct SendPayloadSize {
    pub actual_bytes: ActualBytes,
    pub maximum_bytes: MaximumBytes,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct PromptId(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for PromptId {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct LastAssistantMessageOption(pub core::option::Option<alloc::string::String>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct BackgroundTaskId(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for BackgroundTaskId {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum BackgroundTaskKind {
    Shell,
    Subagent,
    Monitor,
    Workflow,
    Teammate,
    CloudSession,
    McpTask,
    Other(alloc::string::String),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct BackgroundTaskStatus(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for BackgroundTaskStatus {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct BackgroundTask {
    pub background_task_id: BackgroundTaskId,
    pub background_task_kind: BackgroundTaskKind,
    pub background_task_status: BackgroundTaskStatus,
    pub description: Description,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct BackgroundWork(pub alloc::vec::Vec<BackgroundTask>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct NativeStop {
    pub native_session_id_option: core::option::Option<NativeSessionId>,
    pub transcript_path_option: core::option::Option<TranscriptPath>,
    pub last_assistant_message_option: LastAssistantMessageOption,
    pub background_work: BackgroundWork,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct NativePrompt {
    pub native_session_id_option: core::option::Option<NativeSessionId>,
    pub prompt_id_option: core::option::Option<PromptId>,
    pub prompt_sha256: PromptSha256,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct VisibleResultPayload_Answered_Data {
    pub request_id: flow_ethos::RequestId,
    pub string: alloc::string::String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum VisibleResultPayload {
    Answered(VisibleResultPayload_Answered_Data),
    Historical(alloc::string::String),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct VisibleDonePayload_Answered_Data {
    pub request_id: flow_ethos::RequestId,
    pub string: alloc::string::String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum VisibleDonePayload {
    Answered(VisibleDonePayload_Answered_Data),
    Historical(alloc::string::String),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct SendableRequest_Living_Data {
    pub context: flow_ethos::Context,
    pub verbatim: flow_ethos::Verbatim,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct SendableRequest_Result_Data {
    pub request_id: flow_ethos::RequestId,
    pub string: alloc::string::String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct SendableRequest_Done_Data {
    pub request_id: flow_ethos::RequestId,
    pub string: alloc::string::String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum SendableRequest {
    Order(alloc::string::String),
    Question(alloc::string::String),
    Living(SendableRequest_Living_Data),
    Result(SendableRequest_Result_Data),
    Notice(alloc::string::String),
    Task(flow_ethos::AnswerableTask),
    Done(SendableRequest_Done_Data),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum SendableMessage {
    HardAbrupt(SendableRequest),
    MiddleAbrupt(SendableRequest),
    Soft(SendableRequest),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct DeliveredRequest_Order_Data {
    pub request_id: flow_ethos::RequestId,
    pub string: alloc::string::String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct DeliveredRequest_Question_Data {
    pub request_id: flow_ethos::RequestId,
    pub string: alloc::string::String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct DeliveredRequest_Living_Data {
    pub request_id: flow_ethos::RequestId,
    pub context: flow_ethos::Context,
    pub verbatim: flow_ethos::Verbatim,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct DeliveredRequest_Result_Data {
    pub request_id: flow_ethos::RequestId,
    pub string: alloc::string::String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct DeliveredRequest_Notice_Data {
    pub request_id: flow_ethos::RequestId,
    pub string: alloc::string::String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct DeliveredRequest_Task_Data {
    pub request_id: flow_ethos::RequestId,
    pub minutes: flow_ethos::Minutes,
    pub string: alloc::string::String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct DeliveredRequest_Done_Data {
    pub request_id: flow_ethos::RequestId,
    pub string: alloc::string::String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct DeliveredRequest_Reminder_Data {
    pub request_id: flow_ethos::RequestId,
    pub string: alloc::string::String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum DeliveredRequest {
    Order(DeliveredRequest_Order_Data),
    Question(DeliveredRequest_Question_Data),
    Living(DeliveredRequest_Living_Data),
    Result(DeliveredRequest_Result_Data),
    Notice(DeliveredRequest_Notice_Data),
    Task(DeliveredRequest_Task_Data),
    Done(DeliveredRequest_Done_Data),
    Reminder(DeliveredRequest_Reminder_Data),
    PriorResult(alloc::string::String),
    PriorDone(alloc::string::String),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum DeliveredMessage {
    HardAbrupt(DeliveredRequest),
    MiddleAbrupt(DeliveredRequest),
    Soft(DeliveredRequest),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct VisibleRequest_Living_Data {
    pub context: flow_ethos::Context,
    pub verbatim: flow_ethos::Verbatim,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct VisibleRequest_Reminder_Data {
    pub request_id: flow_ethos::RequestId,
    pub string: alloc::string::String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum VisibleRequest {
    Order(alloc::string::String),
    Question(alloc::string::String),
    Living(VisibleRequest_Living_Data),
    Result(VisibleResultPayload),
    Notice(alloc::string::String),
    Task(flow_ethos::AnswerableTask),
    Done(VisibleDonePayload),
    Reminder(VisibleRequest_Reminder_Data),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum VisibleSender {
    Sender(flow_ethos::Address),
    Unknown,
    Notification,
    Unbound,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct VisibleNativeInput {
    pub visible_sender: VisibleSender,
    pub delivered_message: DeliveredMessage,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct SendRequest {
    pub address: flow_ethos::Address,
    pub sendable_message: SendableMessage,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct TargetedRequest {
    pub target: flow_ethos::Target,
    pub sendable_request: SendableRequest,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Reading_Order_Data {
    pub message_sender: flow_ethos::MessageSender,
    pub request_id: flow_ethos::RequestId,
    pub string: alloc::string::String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Reading_Question_Data {
    pub message_sender: flow_ethos::MessageSender,
    pub request_id: flow_ethos::RequestId,
    pub string: alloc::string::String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Reading_Living_Data {
    pub message_sender: flow_ethos::MessageSender,
    pub request_id: flow_ethos::RequestId,
    pub context: flow_ethos::Context,
    pub verbatim: flow_ethos::Verbatim,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Reading_Result_Data {
    pub message_sender: flow_ethos::MessageSender,
    pub request_id: flow_ethos::RequestId,
    pub string: alloc::string::String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Reading_Notice_Data {
    pub message_sender: flow_ethos::MessageSender,
    pub request_id: flow_ethos::RequestId,
    pub string: alloc::string::String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Reading_Task_Data {
    pub message_sender: flow_ethos::MessageSender,
    pub request_id: flow_ethos::RequestId,
    pub minutes: flow_ethos::Minutes,
    pub string: alloc::string::String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Reading_Done_Data {
    pub message_sender: flow_ethos::MessageSender,
    pub request_id: flow_ethos::RequestId,
    pub string: alloc::string::String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Reading_Reminder_Data {
    pub request_id: flow_ethos::RequestId,
    pub string: alloc::string::String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct PriorResult_Data {
    pub message_sender: flow_ethos::MessageSender,
    pub string: alloc::string::String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct PriorDone_Data {
    pub message_sender: flow_ethos::MessageSender,
    pub string: alloc::string::String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Reading {
    Order(Reading_Order_Data),
    Question(Reading_Question_Data),
    Living(Reading_Living_Data),
    Result(Reading_Result_Data),
    Notice(Reading_Notice_Data),
    Task(Reading_Task_Data),
    Done(Reading_Done_Data),
    Reminder(Reading_Reminder_Data),
    PriorResult(PriorResult_Data),
    PriorDone(PriorDone_Data),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ToSeveral_Data {
    pub target_vector: alloc::vec::Vec<flow_ethos::Target>,
    pub sendable_request: SendableRequest,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Sending {
    ToOne(TargetedRequest),
    ToSeveral(ToSeveral_Data),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Reached {
    Sent(flow_ethos::RequestId),
    Down(flow_ethos::Address),
    Refused(VisibleRefusal),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct DeliveryCursor(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Namespace(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for Namespace {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Counter(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct DeliverKey {
    pub namespace: Namespace,
    pub counter: Counter,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct StoreIdentity(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for StoreIdentity {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct NativePromptId(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for NativePromptId {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct NativeReceipt {
    pub harness_kind: flow_ethos::HarnessKind,
    pub native_session_id: NativeSessionId,
    pub native_prompt_id: NativePromptId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum RetryCause {
    HistoryAbsent,
    HandOverRefused,
    OwnerResolvedAbsent,
    WakeRefused(StartRejection),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum DeliveryState {
    Queued,
    Attempting,
    Retryable(RetryCause),
    Uncertain,
    Delivered(NativeReceipt),
    Read,
    Failed(Refusal),
    Withdrawn,
    Archived,
    Abandoned,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct SendReceipt {
    pub delivery_id: flow_ethos::DeliveryId,
    pub request_id: flow_ethos::RequestId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct SendFailure_Admitted_Data {
    pub delivery_id: flow_ethos::DeliveryId,
    pub request_id: flow_ethos::RequestId,
    pub send_failure_reason: SendFailureReason,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum SendFailure {
    Unadmitted(SendFailureReason),
    Admitted(SendFailure_Admitted_Data),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum SendFailureReason {
    RecipientUnavailable(flow_ethos::Address),
    QueueNotPermitted,
    Refused(Refusal),
    ReceiptUncertain,
    NotSent(alloc::string::String),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct SendAcceptance {
    pub delivery_id: flow_ethos::DeliveryId,
    pub request_id: flow_ethos::RequestId,
    pub delivery_state: DeliveryState,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct DeliverySnapshot {
    pub delivery_cursor: DeliveryCursor,
    pub delivery_id: flow_ethos::DeliveryId,
    pub request_id: flow_ethos::RequestId,
    pub sent_by: flow_ethos::SentBy,
    pub address: flow_ethos::Address,
    pub delivery_state: DeliveryState,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct SendObservation {
    pub store_identity: StoreIdentity,
    pub delivery_cursor: DeliveryCursor,
    pub delivery_snapshot_vector: alloc::vec::Vec<DeliverySnapshot>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum DrainState {
    Delivered,
    Held(alloc::vec::Vec<flow_ethos::DeliveryId>),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct DrainOutcome {
    pub address: flow_ethos::Address,
    pub drain_state: DrainState,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum PrivateSendResponse {
    SendAccepted(SendAcceptance),
    Refused(Refusal),
    Sent(SendReceipt),
    Failed(SendFailure),
    Down(flow_ethos::Address),
    Kept(flow_ethos::RequestId),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct VisibleRefusal_WrongAnswer_Data {
    pub request_id: flow_ethos::RequestId,
    pub request_kind: RequestKind,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum VisibleRefusal {
    Locked,
    Held(flow_ethos::Lock),
    Awake,
    Asleep,
    Lapsed,
    Unknown(VisibleUnknown),
    NotConfigured,
    NotMessage,
    Taken(flow_ethos::Address),
    Unidentified(SeatEvidence),
    Store(alloc::string::String),
    NotSendServer(flow_ethos::Process),
    Oversized(SendPayloadSize),
    Direct(alloc::string::String),
    TopicRefused(flow_ethos::Topic),
    Unresolved,
    RequestIdSpaceFull,
    RequestIdDrawsCollided,
    MinutesRefused(MinutesRefusal),
    PermaflowHeld(flow_ethos::Address),
    HeldElsewhere(flow_ethos::Address),
    WrongAnswer(VisibleRefusal_WrongAnswer_Data),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum VisibleUnknown {
    Address(flow_ethos::Address),
    Lock(flow_ethos::Lock),
    Flow,
    Key(flow_ethos::Key),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum VisibleDeliveryState {
    Queued,
    Attempting,
    Retryable(RetryCause),
    Uncertain,
    Delivered,
    Read,
    Failed(VisibleRefusal),
    Withdrawn,
    Archived,
    Abandoned,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct VisibleSendReceipt(pub flow_ethos::RequestId);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct VisibleSendFailure_Admitted_Data {
    pub request_id: flow_ethos::RequestId,
    pub visible_send_failure_reason: VisibleSendFailureReason,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum VisibleSendFailure {
    Unadmitted(VisibleSendFailureReason),
    Admitted(VisibleSendFailure_Admitted_Data),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum VisibleSendFailureReason {
    RecipientUnavailable(flow_ethos::Address),
    QueueNotPermitted,
    Refused(VisibleRefusal),
    ReceiptUncertain,
    NotSent(alloc::string::String),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct VisibleSendAcceptance {
    pub request_id: flow_ethos::RequestId,
    pub delivery_id: flow_ethos::DeliveryId,
    pub visible_delivery_state: VisibleDeliveryState,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct VisibleDeliverySnapshot {
    pub request_id: flow_ethos::RequestId,
    pub delivery_cursor: DeliveryCursor,
    pub visible_sender: VisibleSender,
    pub address: flow_ethos::Address,
    pub visible_delivery_state: VisibleDeliveryState,
    pub delivery_id: flow_ethos::DeliveryId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct FacultyDeliverySnapshot {
    pub delivery_cursor: DeliveryCursor,
    pub delivery_id: flow_ethos::DeliveryId,
    pub request_id: flow_ethos::RequestId,
    pub message_sender: flow_ethos::MessageSender,
    pub target: flow_ethos::Target,
    pub visible_delivery_state: VisibleDeliveryState,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct FacultySendObservation {
    pub store_identity: StoreIdentity,
    pub delivery_cursor: DeliveryCursor,
    pub faculty_delivery_snapshot_vector: alloc::vec::Vec<FacultyDeliverySnapshot>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct VisibleSendObservation {
    pub store_identity: StoreIdentity,
    pub delivery_cursor: DeliveryCursor,
    pub visible_delivery_snapshot_vector: alloc::vec::Vec<VisibleDeliverySnapshot>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum ArchiveHold {
    AdmissionPending,
    AttemptUnfinished,
    SimplifiedReplyOpen,
    AnswerUndelivered,
    DirectSendInFlight,
    DeliveryNotEnded,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum ArchiveRejection {
    UnknownRequest,
    NotYet(ArchiveHold),
    StoreRefused,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum RequestRejection {
    UnknownRequest,
    NotYet(ArchiveHold),
    Closed,
    NotTask,
    StoreRefused,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Priority {
    HardAbrupt,
    MiddleAbrupt,
    Soft,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Queue {
    pub address: flow_ethos::Address,
    pub visible_native_input_vector: alloc::vec::Vec<VisibleNativeInput>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct FacultyQueue {
    pub target: flow_ethos::Target,
    pub reading_vector: alloc::vec::Vec<Reading>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum AnswerRejection {
    UnknownRequest,
    Open,
    Routed,
    StoreRefused,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Warmth {
    pub address: flow_ethos::Address,
    pub minutes_option: core::option::Option<flow_ethos::Minutes>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum VisibleDrainState {
    Delivered,
    Held,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct VisibleDrainOutcome {
    pub address: flow_ethos::Address,
    pub visible_drain_state: VisibleDrainState,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Description(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for Description {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Body(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for Body {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Section {
    pub title: Title,
    pub description: Description,
    pub body: Body,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Heading {
    pub title: Title,
    pub description: Description,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Known_Data {
    pub flow_id: flow_ethos::FlowId,
    pub tokens: Tokens,
    pub timestamp: Timestamp,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Touch {
    Unknown,
    Known(Known_Data),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum HandoverRefusal {
    MissingTitle,
    UnknownFlow,
    NotOwner,
    Store(alloc::string::String),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct HandoverPath(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for HandoverPath {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum HandoverFileRefusal {
    NotAbsolute,
    Unreadable,
    NotText,
    Empty,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Event {
    Started(core::option::Option<NativeSessionId>),
    ToolUsed(alloc::string::String),
    Stopped(NativeStop),
    PromptSubmitted(NativePrompt),
    Ended(core::option::Option<NativeSessionId>),
    Cleared(core::option::Option<NativeSessionId>),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Report_Data {
    pub flow_id: flow_ethos::FlowId,
    pub process_option: core::option::Option<flow_ethos::Process>,
    pub event: Event,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Lock_Data {
    pub first_address: flow_ethos::Address,
    pub second_address: flow_ethos::Address,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Bind_Data {
    pub address: flow_ethos::Address,
    pub process: flow_ethos::Process,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Deliver_Data {
    pub lock: flow_ethos::Lock,
    pub deliver_key: DeliverKey,
    pub sendable_message: SendableMessage,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct IdentifyThread_Data {
    pub process: flow_ethos::Process,
    pub native_session_id: NativeSessionId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ObserveSender_Data {
    pub process: flow_ethos::Process,
    pub native_session_id_option: core::option::Option<NativeSessionId>,
    pub delivery_cursor_option: core::option::Option<DeliveryCursor>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct BindSeat_Data {
    pub address: flow_ethos::Address,
    pub seat_pane: SeatPane,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Adopt_Data {
    pub address: flow_ethos::Address,
    pub seat_pane: SeatPane,
    pub native_session_id: NativeSessionId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Keep_Data {
    pub address: flow_ethos::Address,
    pub section: Section,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Drop_Data {
    pub address: flow_ethos::Address,
    pub title: Title,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Push_Data {
    pub address: flow_ethos::Address,
    pub priority: Priority,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Remind_Data {
    pub address: flow_ethos::Address,
    pub minutes: flow_ethos::Minutes,
    pub string: alloc::string::String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct StartWithHandover_Data {
    pub address: flow_ethos::Address,
    pub handover_path: HandoverPath,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Input {
    StartProfile(LaunchProfile),
    Refresh(flow_ethos::Address),
    ResolveRecipient(RecipientResolutionRequest),
    Stop(flow_ethos::FlowId),
    Replace(LaunchProfile),
    LaunchStatus(LaunchRequestId),
    Observe(ObserveSelection),
    ResolveCaller(core::option::Option<flow_ethos::FlowId>),
    Report(Report_Data),
    Lock(Lock_Data),
    Bind(Bind_Data),
    Identify(flow_ethos::Process),
    Deliver(Deliver_Data),
    Acknowledge(alloc::vec::Vec<DeliverKey>),
    ArchiveRequest(flow_ethos::RequestId),
    Release(flow_ethos::Lock),
    Current(flow_ethos::Target),
    Metaflows,
    IdentifyThread(IdentifyThread_Data),
    Send(TargetedRequest),
    ObserveSends(core::option::Option<DeliveryCursor>),
    ObserveSender(ObserveSender_Data),
    ObserveDeliveries(core::option::Option<DeliveryCursor>),
    DeliverAll(flow_ethos::Address),
    Launch(LaunchRequest),
    Rehearse(LaunchRequest),
    BindSeat(BindSeat_Data),
    Adopt(Adopt_Data),
    Restart(flow_ethos::FlowId),
    Keep(Keep_Data),
    Drop(Drop_Data),
    Glance(flow_ethos::Address),
    Read(flow_ethos::Address),
    Cancel(flow_ethos::RequestId),
    Silence(flow_ethos::RequestId),
    Clear(flow_ethos::Address),
    ClearAll,
    Push(Push_Data),
    Queues,
    Hot,
    Remind(Remind_Data),
    Answer(flow_ethos::RequestId),
    CloseRequest(flow_ethos::RequestId),
    SnapshotSends(core::option::Option<DeliveryCursor>),
    Start(flow_ethos::Address),
    TakeDown(flow_ethos::Address),
    SendSeveral(alloc::vec::Vec<Sending>),
    Interrupt(TargetedRequest),
    MetaflowsWithIds,
    StartWithHandover(StartWithHandover_Data),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Current_Data {
    Awake(flow_ethos::FlowId),
    Asleep,
    Unknown,
    Down,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Kept_Data {
    pub address: flow_ethos::Address,
    pub title: Title,
    pub touch: Touch,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Dropped_Data {
    pub address: flow_ethos::Address,
    pub title: Title,
    pub touch: Touch,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct HandoverFileRefused_Data {
    pub handover_path: HandoverPath,
    pub handover_file_refusal: HandoverFileRefusal,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Output {
    Started(Launched),
    Refreshed(Refreshed),
    RecipientResolved(FlowNode),
    Stopped(flow_ethos::FlowId),
    Replaced(Replaced),
    LaunchInspected(LaunchInspection),
    AgentObserved(AgentObservation),
    CallerResolved(CallerIdentity),
    Reported,
    Locked(flow_ethos::Lock),
    Bound(flow_ethos::FlowId),
    Identified(flow_ethos::Address),
    SendAccepted(VisibleSendAcceptance),
    Acknowledged,
    RequestArchived(flow_ethos::RequestId),
    Released,
    Current(Current_Data),
    Listed(alloc::vec::Vec<flow_ethos::Faculty>),
    ThreadIdentified(flow_ethos::Address),
    Sent(VisibleSendReceipt),
    SendsObservedAtAddresses(VisibleSendObservation),
    SendChangedAtAddresses(VisibleDeliverySnapshot),
    DeliveriesObservedAtAddresses(VisibleSendObservation),
    Drained(VisibleDrainOutcome),
    LaunchPending(LaunchAttempt),
    Rehearsed(Command),
    SeatBound(flow_ethos::FlowId),
    Adopted(flow_ethos::FlowId),
    Restarted(flow_ethos::FlowId),
    Kept(Kept_Data),
    Dropped(Dropped_Data),
    Glanced(alloc::vec::Vec<Heading>),
    Handover(alloc::vec::Vec<Section>),
    Cancelled(flow_ethos::RequestId),
    Silenced(flow_ethos::RequestId),
    Cleared(alloc::vec::Vec<flow_ethos::RequestId>),
    AllCleared(alloc::vec::Vec<flow_ethos::RequestId>),
    Pushed(alloc::vec::Vec<flow_ethos::RequestId>),
    QueuesAtAddresses(alloc::vec::Vec<Queue>),
    Hot(alloc::vec::Vec<Warmth>),
    Reminded(flow_ethos::RequestId),
    Answered(Reading),
    RequestClosed(flow_ethos::RequestId),
    SendsSnapshottedAtAddresses(VisibleSendObservation),
    StartAmbiguous(PromptDeliveryIntent),
    StartRejected(StartRejection),
    RehearseRejected(StartRejection),
    RefreshRejected(RefreshRejection),
    RecipientResolutionRejected(RecipientResolutionRejection),
    StopRejected(StopRejection),
    ReplaceRejected(ReplaceRejection),
    LaunchStatusRejected(LaunchStatusRejection),
    CallerResolutionRejected(CallerResolutionRejection),
    RetirementObserved(RetirementSnapshot),
    RetirementChanged(RetirementChange),
    RetirementObservationFailed(RetirementObservationFailure),
    Woken(flow_ethos::FlowId),
    Refused(Refusal),
    SendRefused(VisibleRefusal),
    Failed(VisibleSendFailure),
    RestartRefused(RestartRefusal),
    KeepRefused(HandoverRefusal),
    DropRefused(HandoverRefusal),
    GlanceRefused(HandoverRefusal),
    ReadRefused(HandoverRefusal),
    DeliverKeyReused,
    ArchiveRejected(ArchiveRejection),
    RefreshQueued(RefreshQueued),
    FrameRefused(UndecodableFrame),
    UndecodableObserved(alloc::vec::Vec<UndecodableFrame>),
    TurnEndsObserved(alloc::vec::Vec<TurnEnd>),
    TurnEnded(TurnEnd),
    MetaflowsObserved(alloc::vec::Vec<flow_ethos::Metaflow>),
    MetaflowChanged(flow_ethos::Metaflow),
    MetaflowGone(flow_ethos::Address),
    CancelRejected(RequestRejection),
    SilenceRejected(RequestRejection),
    AnswerRejected(AnswerRejection),
    CloseRequestRejected(RequestRejection),
    RestartQueued(flow_ethos::FlowId),
    ReapPending(ReapPending),
    HandoverPending(HandoverPending),
    HandoverSuperseded(HandoverSuperseded),
    Down(flow_ethos::Address),
    TakenDown(flow_ethos::Address),
    TakeDownRejected(TakeDownRejection),
    StartedDry(Launched),
    SentSeveral(alloc::vec::Vec<Reached>),
    UnknownFaculty(flow_ethos::Target),
    ListedWithIds(alloc::vec::Vec<Metaflow>),
    Queues(alloc::vec::Vec<FacultyQueue>),
    SendsObserved(FacultySendObservation),
    SendChanged(FacultyDeliverySnapshot),
    DeliveriesObserved(FacultySendObservation),
    SendsSnapshotted(FacultySendObservation),
    HandoverFileRefused(HandoverFileRefused_Data),
}
#[rustfmt::skip]
#[allow(clippy::result_large_err, clippy::ptr_arg, clippy::borrowed_box)]
pub trait Answering {
    fn start_profile(
        &self,
        launch_profile: &LaunchProfile,
    ) -> core::result::Result<Launched, Output>;
    fn refresh(
        &self,
        address: &flow_ethos::Address,
    ) -> core::result::Result<Refreshed, Output>;
    fn resolve_recipient(
        &self,
        recipient_resolution_request: &RecipientResolutionRequest,
    ) -> core::result::Result<FlowNode, Output>;
    fn stop(
        &self,
        flow_id: &flow_ethos::FlowId,
    ) -> core::result::Result<flow_ethos::FlowId, Output>;
    fn replace(
        &self,
        launch_profile: &LaunchProfile,
    ) -> core::result::Result<Replaced, Output>;
    fn launch_status(
        &self,
        launch_request_id: &LaunchRequestId,
    ) -> core::result::Result<LaunchInspection, Output>;
    fn observe(
        &self,
        observe_selection: &ObserveSelection,
    ) -> core::result::Result<AgentObservation, Output>;
    fn resolve_caller(
        &self,
        flow_id_option: &core::option::Option<flow_ethos::FlowId>,
    ) -> core::result::Result<CallerIdentity, Output>;
    fn report(&self, report: &Report_Data) -> core::result::Result<(), Output>;
    fn lock(&self, lock: &Lock_Data) -> core::result::Result<flow_ethos::Lock, Output>;
    fn bind(&self, bind: &Bind_Data) -> core::result::Result<flow_ethos::FlowId, Output>;
    fn identify(
        &self,
        process: &flow_ethos::Process,
    ) -> core::result::Result<flow_ethos::Address, Output>;
    fn deliver(
        &self,
        deliver: &Deliver_Data,
    ) -> core::result::Result<VisibleSendAcceptance, Output>;
    fn acknowledge(
        &self,
        deliver_key_vector: &alloc::vec::Vec<DeliverKey>,
    ) -> core::result::Result<(), Output>;
    fn archive_request(
        &self,
        request_id: &flow_ethos::RequestId,
    ) -> core::result::Result<flow_ethos::RequestId, Output>;
    fn release(&self, lock: &flow_ethos::Lock) -> core::result::Result<(), Output>;
    fn current(
        &self,
        target: &flow_ethos::Target,
    ) -> core::result::Result<Current_Data, Output>;
    fn metaflows(
        &self,
    ) -> core::result::Result<alloc::vec::Vec<flow_ethos::Faculty>, Output>;
    fn identify_thread(
        &self,
        identify_thread: &IdentifyThread_Data,
    ) -> core::result::Result<flow_ethos::Address, Output>;
    fn send(
        &self,
        targeted_request: &TargetedRequest,
    ) -> core::result::Result<VisibleSendReceipt, Output>;
    fn observe_sends(
        &self,
        delivery_cursor_option: &core::option::Option<DeliveryCursor>,
    ) -> core::result::Result<VisibleSendObservation, Output>;
    fn observe_sender(
        &self,
        observe_sender: &ObserveSender_Data,
    ) -> core::result::Result<VisibleDeliverySnapshot, Output>;
    fn observe_deliveries(
        &self,
        delivery_cursor_option: &core::option::Option<DeliveryCursor>,
    ) -> core::result::Result<VisibleSendObservation, Output>;
    fn deliver_all(
        &self,
        address: &flow_ethos::Address,
    ) -> core::result::Result<VisibleDrainOutcome, Output>;
    fn launch(
        &self,
        launch_request: &LaunchRequest,
    ) -> core::result::Result<LaunchAttempt, Output>;
    fn rehearse(
        &self,
        launch_request: &LaunchRequest,
    ) -> core::result::Result<Command, Output>;
    fn bind_seat(
        &self,
        bind_seat: &BindSeat_Data,
    ) -> core::result::Result<flow_ethos::FlowId, Output>;
    fn adopt(
        &self,
        adopt: &Adopt_Data,
    ) -> core::result::Result<flow_ethos::FlowId, Output>;
    fn restart(
        &self,
        flow_id: &flow_ethos::FlowId,
    ) -> core::result::Result<flow_ethos::FlowId, Output>;
    fn keep(&self, keep: &Keep_Data) -> core::result::Result<Kept_Data, Output>;
    fn drop(&self, drop: &Drop_Data) -> core::result::Result<Dropped_Data, Output>;
    fn glance(
        &self,
        address: &flow_ethos::Address,
    ) -> core::result::Result<alloc::vec::Vec<Heading>, Output>;
    fn read(
        &self,
        address: &flow_ethos::Address,
    ) -> core::result::Result<alloc::vec::Vec<Section>, Output>;
    fn cancel(
        &self,
        request_id: &flow_ethos::RequestId,
    ) -> core::result::Result<flow_ethos::RequestId, Output>;
    fn silence(
        &self,
        request_id: &flow_ethos::RequestId,
    ) -> core::result::Result<flow_ethos::RequestId, Output>;
    fn clear(
        &self,
        address: &flow_ethos::Address,
    ) -> core::result::Result<alloc::vec::Vec<flow_ethos::RequestId>, Output>;
    fn clear_all(
        &self,
    ) -> core::result::Result<alloc::vec::Vec<flow_ethos::RequestId>, Output>;
    fn push(
        &self,
        push: &Push_Data,
    ) -> core::result::Result<alloc::vec::Vec<flow_ethos::RequestId>, Output>;
    fn queues(&self) -> core::result::Result<alloc::vec::Vec<Queue>, Output>;
    fn hot(&self) -> core::result::Result<alloc::vec::Vec<Warmth>, Output>;
    fn remind(
        &self,
        remind: &Remind_Data,
    ) -> core::result::Result<flow_ethos::RequestId, Output>;
    fn answer(
        &self,
        request_id: &flow_ethos::RequestId,
    ) -> core::result::Result<Reading, Output>;
    fn close_request(
        &self,
        request_id: &flow_ethos::RequestId,
    ) -> core::result::Result<flow_ethos::RequestId, Output>;
    fn snapshot_sends(
        &self,
        delivery_cursor_option: &core::option::Option<DeliveryCursor>,
    ) -> core::result::Result<VisibleSendObservation, Output>;
    fn start(
        &self,
        address: &flow_ethos::Address,
    ) -> core::result::Result<PromptDeliveryIntent, Output>;
    fn take_down(
        &self,
        address: &flow_ethos::Address,
    ) -> core::result::Result<StartRejection, Output>;
    fn send_several(
        &self,
        sending_vector: &alloc::vec::Vec<Sending>,
    ) -> core::result::Result<StartRejection, Output>;
    fn interrupt(
        &self,
        targeted_request: &TargetedRequest,
    ) -> core::result::Result<RefreshRejection, Output>;
    fn metaflows_with_ids(
        &self,
    ) -> core::result::Result<RecipientResolutionRejection, Output>;
    fn start_with_handover(
        &self,
        start_with_handover: &StartWithHandover_Data,
    ) -> core::result::Result<StopRejection, Output>;
}
#[rustfmt::skip]
pub trait Answerable {
    type Answer;
    fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Self::Answer;
}
#[rustfmt::skip]
impl Answerable for Input {
    type Answer = Output;
    fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Output {
        match self {
            Input::StartProfile(carried) => {
                nexus
                    .start_profile(carried)
                    .map_or_else(|refusal| refusal, Output::Started)
            }
            Input::Refresh(carried) => {
                nexus.refresh(carried).map_or_else(|refusal| refusal, Output::Refreshed)
            }
            Input::ResolveRecipient(carried) => {
                nexus
                    .resolve_recipient(carried)
                    .map_or_else(|refusal| refusal, Output::RecipientResolved)
            }
            Input::Stop(carried) => {
                nexus.stop(carried).map_or_else(|refusal| refusal, Output::Stopped)
            }
            Input::Replace(carried) => {
                nexus.replace(carried).map_or_else(|refusal| refusal, Output::Replaced)
            }
            Input::LaunchStatus(carried) => {
                nexus
                    .launch_status(carried)
                    .map_or_else(|refusal| refusal, Output::LaunchInspected)
            }
            Input::Observe(carried) => {
                nexus
                    .observe(carried)
                    .map_or_else(|refusal| refusal, Output::AgentObserved)
            }
            Input::ResolveCaller(carried) => {
                nexus
                    .resolve_caller(carried)
                    .map_or_else(|refusal| refusal, Output::CallerResolved)
            }
            Input::Report(carried) => {
                nexus
                    .report(carried)
                    .map_or_else(|refusal| refusal, |()| Output::Reported)
            }
            Input::Lock(carried) => {
                nexus.lock(carried).map_or_else(|refusal| refusal, Output::Locked)
            }
            Input::Bind(carried) => {
                nexus.bind(carried).map_or_else(|refusal| refusal, Output::Bound)
            }
            Input::Identify(carried) => {
                nexus
                    .identify(carried)
                    .map_or_else(|refusal| refusal, Output::Identified)
            }
            Input::Deliver(carried) => {
                nexus
                    .deliver(carried)
                    .map_or_else(|refusal| refusal, Output::SendAccepted)
            }
            Input::Acknowledge(carried) => {
                nexus
                    .acknowledge(carried)
                    .map_or_else(|refusal| refusal, |()| Output::Acknowledged)
            }
            Input::ArchiveRequest(carried) => {
                nexus
                    .archive_request(carried)
                    .map_or_else(|refusal| refusal, Output::RequestArchived)
            }
            Input::Release(carried) => {
                nexus
                    .release(carried)
                    .map_or_else(|refusal| refusal, |()| Output::Released)
            }
            Input::Current(carried) => {
                nexus.current(carried).map_or_else(|refusal| refusal, Output::Current)
            }
            Input::Metaflows => {
                nexus.metaflows().map_or_else(|refusal| refusal, Output::Listed)
            }
            Input::IdentifyThread(carried) => {
                nexus
                    .identify_thread(carried)
                    .map_or_else(|refusal| refusal, Output::ThreadIdentified)
            }
            Input::Send(carried) => {
                nexus.send(carried).map_or_else(|refusal| refusal, Output::Sent)
            }
            Input::ObserveSends(carried) => {
                nexus
                    .observe_sends(carried)
                    .map_or_else(|refusal| refusal, Output::SendsObservedAtAddresses)
            }
            Input::ObserveSender(carried) => {
                nexus
                    .observe_sender(carried)
                    .map_or_else(|refusal| refusal, Output::SendChangedAtAddresses)
            }
            Input::ObserveDeliveries(carried) => {
                nexus
                    .observe_deliveries(carried)
                    .map_or_else(
                        |refusal| refusal,
                        Output::DeliveriesObservedAtAddresses,
                    )
            }
            Input::DeliverAll(carried) => {
                nexus
                    .deliver_all(carried)
                    .map_or_else(|refusal| refusal, Output::Drained)
            }
            Input::Launch(carried) => {
                nexus
                    .launch(carried)
                    .map_or_else(|refusal| refusal, Output::LaunchPending)
            }
            Input::Rehearse(carried) => {
                nexus.rehearse(carried).map_or_else(|refusal| refusal, Output::Rehearsed)
            }
            Input::BindSeat(carried) => {
                nexus
                    .bind_seat(carried)
                    .map_or_else(|refusal| refusal, Output::SeatBound)
            }
            Input::Adopt(carried) => {
                nexus.adopt(carried).map_or_else(|refusal| refusal, Output::Adopted)
            }
            Input::Restart(carried) => {
                nexus.restart(carried).map_or_else(|refusal| refusal, Output::Restarted)
            }
            Input::Keep(carried) => {
                nexus.keep(carried).map_or_else(|refusal| refusal, Output::Kept)
            }
            Input::Drop(carried) => {
                nexus.drop(carried).map_or_else(|refusal| refusal, Output::Dropped)
            }
            Input::Glance(carried) => {
                nexus.glance(carried).map_or_else(|refusal| refusal, Output::Glanced)
            }
            Input::Read(carried) => {
                nexus.read(carried).map_or_else(|refusal| refusal, Output::Handover)
            }
            Input::Cancel(carried) => {
                nexus.cancel(carried).map_or_else(|refusal| refusal, Output::Cancelled)
            }
            Input::Silence(carried) => {
                nexus.silence(carried).map_or_else(|refusal| refusal, Output::Silenced)
            }
            Input::Clear(carried) => {
                nexus.clear(carried).map_or_else(|refusal| refusal, Output::Cleared)
            }
            Input::ClearAll => {
                nexus.clear_all().map_or_else(|refusal| refusal, Output::AllCleared)
            }
            Input::Push(carried) => {
                nexus.push(carried).map_or_else(|refusal| refusal, Output::Pushed)
            }
            Input::Queues => {
                nexus.queues().map_or_else(|refusal| refusal, Output::QueuesAtAddresses)
            }
            Input::Hot => nexus.hot().map_or_else(|refusal| refusal, Output::Hot),
            Input::Remind(carried) => {
                nexus.remind(carried).map_or_else(|refusal| refusal, Output::Reminded)
            }
            Input::Answer(carried) => {
                nexus.answer(carried).map_or_else(|refusal| refusal, Output::Answered)
            }
            Input::CloseRequest(carried) => {
                nexus
                    .close_request(carried)
                    .map_or_else(|refusal| refusal, Output::RequestClosed)
            }
            Input::SnapshotSends(carried) => {
                nexus
                    .snapshot_sends(carried)
                    .map_or_else(|refusal| refusal, Output::SendsSnapshottedAtAddresses)
            }
            Input::Start(carried) => {
                nexus
                    .start(carried)
                    .map_or_else(|refusal| refusal, Output::StartAmbiguous)
            }
            Input::TakeDown(carried) => {
                nexus
                    .take_down(carried)
                    .map_or_else(|refusal| refusal, Output::StartRejected)
            }
            Input::SendSeveral(carried) => {
                nexus
                    .send_several(carried)
                    .map_or_else(|refusal| refusal, Output::RehearseRejected)
            }
            Input::Interrupt(carried) => {
                nexus
                    .interrupt(carried)
                    .map_or_else(|refusal| refusal, Output::RefreshRejected)
            }
            Input::MetaflowsWithIds => {
                nexus
                    .metaflows_with_ids()
                    .map_or_else(|refusal| refusal, Output::RecipientResolutionRejected)
            }
            Input::StartWithHandover(carried) => {
                nexus
                    .start_with_handover(carried)
                    .map_or_else(|refusal| refusal, Output::StopRejected)
            }
        }
    }
}
#[rustfmt::skip]
pub const DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
    ::signal::ContractDigest(5703158183968298024i64),
    &[::flow_ethos::DIGEST],
);
#[rustfmt::skip]
impl ::signal::Contracted for Input {
    const CONTRACT_DIGEST: ::signal::ContractDigest = DIGEST;
}
