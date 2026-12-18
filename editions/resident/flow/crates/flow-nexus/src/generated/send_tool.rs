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
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum SendKind {
    Order,
    Question,
    Result(signal_flow::RequestId),
    Notice,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct Target(pub signal_flow::Address);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct Body(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum SendWay {
    Send,
    Interrupt,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct SendArguments {
    pub target: Target,
    pub send_way: SendWay,
    pub send_kind: SendKind,
    pub body: Body,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ThreadId(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct TurnId(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct CallId(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ToolName(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ToolCallKey {
    pub thread_id: ThreadId,
    pub turn_id: TurnId,
    pub call_id: CallId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct Arguments(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ToolCall {
    pub tool_call_key: ToolCallKey,
    pub tool_name: ToolName,
    pub arguments: Arguments,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ContentSha256(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct WrongAnswer_Data {
    pub request_id: signal_flow::RequestId,
    pub request_kind: signal_flow::RequestKind,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum SendRefusal {
    UnknownTool,
    Malformed,
    ThreadUnowned,
    FlowEnded,
    NotAwake,
    KeyReused,
    UnknownRecipient(Target),
    Held,
    Oversized(signal_flow::SendPayloadSize),
    Store,
    TopicRefused(signal_flow::Topic),
    Unresolved,
    RequestIdSpaceFull,
    RequestIdDrawsCollided,
    WrongAnswer(WrongAnswer_Data),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct Accepted_Data {
    pub sent_by: signal_flow::SentBy,
    pub target: Target,
    pub send_acceptance: signal_flow::SendAcceptance,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct LegacyUnknown_Data {
    pub sent_by: signal_flow::SentBy,
    pub target: Target,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct Archived_Data {
    pub sent_by: signal_flow::SentBy,
    pub target: Target,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct Kept_Data {
    pub sent_by: signal_flow::SentBy,
    pub request_id: signal_flow::RequestId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum SendOutcome {
    Accepted(Accepted_Data),
    LegacyUnknown(LegacyUnknown_Data),
    Archived(Archived_Data),
    Refused(SendRefusal),
    Kept(Kept_Data),
    Down(Target),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct SendInvocationId(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct SendInvocation {
    pub send_invocation_id: SendInvocationId,
    pub tool_call_key: ToolCallKey,
    pub tool_name: ToolName,
    pub content_sha256: ContentSha256,
    pub send_outcome: SendOutcome,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct SendCall {
    pub tool_call_key: ToolCallKey,
    pub content_sha256: ContentSha256,
    pub send_outcome: SendOutcome,
}
#[rustfmt::skip]
pub trait ParamsCarrying {
    fn params(&self) -> serde_json::Value;
}
#[rustfmt::skip]
pub trait ToolCallCarrying {
    fn tool_call(&self) -> ToolCall;
}
#[rustfmt::skip]
pub trait DeclaresSendTool {
    fn tool_name() -> ToolName;
    fn tool_spec() -> serde_json::Value;
}
#[rustfmt::skip]
pub trait ReadsToolCall {
    fn read_tool_call<N: ParamsCarrying>(input: N) -> core::option::Option<ToolCall>;
}
#[rustfmt::skip]
pub trait ReadsSendArguments {
    fn send_arguments(&self) -> core::option::Option<SendArguments>;
    fn content_sha256(&self) -> ContentSha256;
}
#[rustfmt::skip]
pub trait AnswersToolCall {
    fn tool_response(&self) -> serde_json::Value;
}
#[rustfmt::skip]
pub trait HandlesSendCall {
    fn handle_send_call<N: ToolCallCarrying>(&self, input: N) -> SendOutcome;
    fn handle_held_send_call<N: ToolCallCarrying>(&self, input: N) -> SendOutcome;
}
