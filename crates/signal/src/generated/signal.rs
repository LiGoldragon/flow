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
pub struct PermaflowId(pub crate::id::Id);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct FlowId(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for FlowId {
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
pub struct RequestId(pub crate::id::Id);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Domain(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for Domain {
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
pub struct Role(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for Role {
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
pub struct Function(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for Function {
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
pub struct Words {
    pub domain: Domain,
    pub role: Role,
    pub function: Function,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct FormerWords {
    pub role: Role,
    pub function: Function,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Model {
    Fable,
    Opus,
    Sonnet,
    Haiku,
    Astra,
    Sol,
    Luna,
    Terra,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Effort {
    Default,
    Native(alloc::string::String),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Purpose(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for Purpose {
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
pub struct Modules(pub alloc::vec::Vec<signal_curriculum_nexus::ModuleReference>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct FeatureName(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for FeatureName {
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
pub struct Features(pub alloc::vec::Vec<FeatureName>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Root(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for Root {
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
pub enum Continuity {
    Maintained,
    Manual,
    OneShot,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Configuration {
    pub model_option: core::option::Option<Model>,
    pub effort: Effort,
    pub purpose_option: core::option::Option<Purpose>,
    pub modules: Modules,
    pub features: Features,
    pub root_option: core::option::Option<Root>,
    pub continuity: Continuity,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Edit {
    Address(crate::address::Address),
    Model(Model),
    Effort(Effort),
    Purpose(Purpose),
    Modules(Modules),
    Features(Features),
    Root(Root),
    Continuity(Continuity),
    NoConfiguration,
    NoAddress,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Context(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for Context {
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
pub struct Verbatim(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for Verbatim {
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
pub struct Minutes(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Reply {
    pub request_id: RequestId,
    pub string: alloc::string::String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Message_Living_Data {
    pub context: Context,
    pub verbatim: Verbatim,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Message_Task_Data {
    pub minutes: Minutes,
    pub string: alloc::string::String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Message {
    Order(alloc::string::String),
    Question(alloc::string::String),
    Living(Message_Living_Data),
    Result(Reply),
    Notice(alloc::string::String),
    Task(Message_Task_Data),
    Done(Reply),
    Withdrawal(Reply),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ToOne_Data {
    pub address: crate::address::Address,
    pub message: Message,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ToSeveral_Data {
    pub address_vector: alloc::vec::Vec<crate::address::Address>,
    pub message: Message,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Sending {
    ToOne(ToOne_Data),
    ToSeveral(ToSeveral_Data),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Reached {
    Sent(RequestId),
    Down(crate::address::Address),
    Refused(Refusal),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Said {
    pub address: crate::address::Address,
    pub request_id: RequestId,
    pub string: alloc::string::String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Delivered_Living_Data {
    pub address: crate::address::Address,
    pub request_id: RequestId,
    pub context: Context,
    pub verbatim: Verbatim,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Delivered_Task_Data {
    pub address: crate::address::Address,
    pub request_id: RequestId,
    pub minutes: Minutes,
    pub string: alloc::string::String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Reminder_Data {
    pub request_id: RequestId,
    pub string: alloc::string::String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct RefreshFailed_Data {
    pub request_id: RequestId,
    pub address: crate::address::Address,
    pub refusal: Refusal,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Refused_Data {
    pub request_id: RequestId,
    pub refusal: Refusal,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Typed_Data {
    pub request_id: RequestId,
    pub verbatim: Verbatim,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Delivered {
    Order(Said),
    Question(Said),
    Living(Delivered_Living_Data),
    Result(Said),
    Notice(Said),
    Task(Delivered_Task_Data),
    Done(Said),
    Withdrawal(Said),
    Reminder(Reminder_Data),
    HandoverRequest(RequestId),
    RefreshFailed(RefreshFailed_Data),
    Refused(Refused_Data),
    Typed(Typed_Data),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Waiting(pub alloc::vec::Vec<Delivered>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Urgent(pub alloc::vec::Vec<Delivered>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Alone(pub alloc::vec::Vec<Delivered>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Turn(pub alloc::vec::Vec<Delivered>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Pending(pub alloc::vec::Vec<Delivered>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Text(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for Text {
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
pub struct Path(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for Path {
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
pub enum Handover {
    Text(Text),
    Path(Path),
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
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct PaneId(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for PaneId {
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
pub enum Using {
    Kept,
    Once(core::option::Option<Handover>),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Refreshing {
    Unasked,
    Asked,
    Missed,
    Due(Using),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Current {
    pub flow_id: FlowId,
    pub session_id: SessionId,
    pub pane_id: PaneId,
    pub model: Model,
    pub refreshing: Refreshing,
    pub turn: Turn,
    pub urgent: Urgent,
    pub alone: Alone,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Next(pub Current);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct PreviousFlow {
    pub flow_id: FlowId,
    pub handover_option: core::option::Option<Handover>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct PreviousFlows(pub alloc::vec::Vec<PreviousFlow>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Permaflow {
    pub permaflow_id: PermaflowId,
    pub address_option: core::option::Option<crate::address::Address>,
    pub configuration: Configuration,
    pub handover_option: core::option::Option<Handover>,
    pub current_option: core::option::Option<Current>,
    pub next_option: core::option::Option<Next>,
    pub previous_flows: PreviousFlows,
    pub waiting: Waiting,
    pub pending: Pending,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum State {
    Awake(FlowId),
    Asleep,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Listing {
    pub address: crate::address::Address,
    pub state: State,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Tokens(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Event {
    Prompted(alloc::vec::Vec<Delivered>),
    Returned(alloc::vec::Vec<Delivered>),
    Stopped(Tokens),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum MatrixFault {
    Unread,
    Unwritten,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Refusal {
    Down(crate::address::Address),
    UnknownAddress(crate::address::Address),
    UnknownPermaflow(PermaflowId),
    UnknownFlow(FlowId),
    Replaced(FlowId),
    UnknownModel(Model),
    UnknownFeature(FeatureName),
    AddressTaken(crate::address::Address),
    AskedBy(crate::address::Address),
    NoAddress(PermaflowId),
    NoModel(PermaflowId),
    NoFlow,
    NoHandover,
    NoHandoverFile(Path),
    Running(crate::address::Address),
    Unbegun,
    Untuned,
    UnknownHarness(signal_curriculum_nexus::Target),
    Unobserved(nexus::Unobserved),
    Unmade(alloc::string::String),
    Herdr(alloc::string::String),
    CurriculumRefusal(signal_curriculum_nexus::Refusal),
    CurriculumUnread(alloc::string::String),
    MatrixFault(MatrixFault),
    Gateway(alloc::string::String),
    Untaken(alloc::string::String),
    Configured(crate::address::Address),
    NotOpen(RequestId),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct EditPermaflow_Data {
    pub permaflow_id: PermaflowId,
    pub edit: Edit,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Send_Data {
    pub address: crate::address::Address,
    pub message: Message,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct SendPermaflow_Data {
    pub permaflow_id: PermaflowId,
    pub message: Message,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct SendFlow_Data {
    pub flow_id: FlowId,
    pub message: Message,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Interrupt_Data {
    pub address: crate::address::Address,
    pub message: Message,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Remind_Data {
    pub address: crate::address::Address,
    pub minutes: Minutes,
    pub string: alloc::string::String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct StartWith_Data {
    pub address: crate::address::Address,
    pub handover_option: core::option::Option<Handover>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct RefreshWith_Data {
    pub address: crate::address::Address,
    pub handover_option: core::option::Option<Handover>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Keep_Data {
    pub address: crate::address::Address,
    pub handover: Handover,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Report_Data {
    pub session_id: SessionId,
    pub event: Event,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Input {
    MintPermaflow,
    EditPermaflow(EditPermaflow_Data),
    Send(Send_Data),
    SendPermaflow(SendPermaflow_Data),
    SendFlow(SendFlow_Data),
    SendSeveral(alloc::vec::Vec<Sending>),
    Interrupt(Interrupt_Data),
    Remind(Remind_Data),
    Start(crate::address::Address),
    StartWith(StartWith_Data),
    TakeDown(crate::address::Address),
    Refresh(crate::address::Address),
    RefreshWith(RefreshWith_Data),
    HarnessReset(crate::address::Address),
    Keep(Keep_Data),
    Read(crate::address::Address),
    ReadPermaflow(PermaflowId),
    Metaflows,
    MetaflowsWithIds,
    Report(Report_Data),
    HarnessUp(signal_curriculum_nexus::Target),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Output {
    Minted(PermaflowId),
    Edited(PermaflowId),
    Sent(RequestId),
    SentToPermaflow(RequestId),
    SentToFlow(RequestId),
    SentSeveral(alloc::vec::Vec<Reached>),
    Interrupted(RequestId),
    Reminded(RequestId),
    Started(FlowId),
    StartedWith(FlowId),
    TakenDown(FlowId),
    Refreshed(FlowId),
    RefreshedWith(FlowId),
    Reopened(FlowId),
    Kept,
    Permaflow(Permaflow),
    PermaflowRead(Permaflow),
    Listed(alloc::vec::Vec<crate::address::Address>),
    ListedWithIds(alloc::vec::Vec<Listing>),
    Reported(FlowId),
    Resumed(alloc::vec::Vec<FlowId>),
    Down(crate::address::Address),
    NoHandover,
    NoHandoverFile(Path),
    RefreshDue(FlowId),
    Refused(Refusal),
}
#[rustfmt::skip]
#[allow(clippy::result_large_err, clippy::ptr_arg, clippy::borrowed_box)]
pub trait Answering {
    fn mint_permaflow(&self) -> core::result::Result<PermaflowId, Output>;
    fn edit_permaflow(
        &self,
        edit_permaflow: &EditPermaflow_Data,
    ) -> core::result::Result<PermaflowId, Output>;
    fn send(&self, send: &Send_Data) -> core::result::Result<RequestId, Output>;
    fn send_permaflow(
        &self,
        send_permaflow: &SendPermaflow_Data,
    ) -> core::result::Result<RequestId, Output>;
    fn send_flow(
        &self,
        send_flow: &SendFlow_Data,
    ) -> core::result::Result<RequestId, Output>;
    fn send_several(
        &self,
        sending_vector: &alloc::vec::Vec<Sending>,
    ) -> core::result::Result<alloc::vec::Vec<Reached>, Output>;
    fn interrupt(
        &self,
        interrupt: &Interrupt_Data,
    ) -> core::result::Result<RequestId, Output>;
    fn remind(&self, remind: &Remind_Data) -> core::result::Result<RequestId, Output>;
    fn start(
        &self,
        address: &crate::address::Address,
    ) -> core::result::Result<FlowId, Output>;
    fn start_with(
        &self,
        start_with: &StartWith_Data,
    ) -> core::result::Result<FlowId, Output>;
    fn take_down(
        &self,
        address: &crate::address::Address,
    ) -> core::result::Result<FlowId, Output>;
    fn refresh(
        &self,
        address: &crate::address::Address,
    ) -> core::result::Result<FlowId, Output>;
    fn refresh_with(
        &self,
        refresh_with: &RefreshWith_Data,
    ) -> core::result::Result<FlowId, Output>;
    fn harness_reset(
        &self,
        address: &crate::address::Address,
    ) -> core::result::Result<FlowId, Output>;
    fn keep(&self, keep: &Keep_Data) -> core::result::Result<(), Output>;
    fn read(
        &self,
        address: &crate::address::Address,
    ) -> core::result::Result<Permaflow, Output>;
    fn read_permaflow(
        &self,
        permaflow_id: &PermaflowId,
    ) -> core::result::Result<Permaflow, Output>;
    fn metaflows(
        &self,
    ) -> core::result::Result<alloc::vec::Vec<crate::address::Address>, Output>;
    fn metaflows_with_ids(
        &self,
    ) -> core::result::Result<alloc::vec::Vec<Listing>, Output>;
    fn report(&self, report: &Report_Data) -> core::result::Result<FlowId, Output>;
    fn harness_up(
        &self,
        target: &signal_curriculum_nexus::Target,
    ) -> core::result::Result<alloc::vec::Vec<FlowId>, Output>;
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
            Input::MintPermaflow => {
                nexus.mint_permaflow().map_or_else(|refusal| refusal, Output::Minted)
            }
            Input::EditPermaflow(carried) => {
                nexus
                    .edit_permaflow(carried)
                    .map_or_else(|refusal| refusal, Output::Edited)
            }
            Input::Send(carried) => {
                nexus.send(carried).map_or_else(|refusal| refusal, Output::Sent)
            }
            Input::SendPermaflow(carried) => {
                nexus
                    .send_permaflow(carried)
                    .map_or_else(|refusal| refusal, Output::SentToPermaflow)
            }
            Input::SendFlow(carried) => {
                nexus
                    .send_flow(carried)
                    .map_or_else(|refusal| refusal, Output::SentToFlow)
            }
            Input::SendSeveral(carried) => {
                nexus
                    .send_several(carried)
                    .map_or_else(|refusal| refusal, Output::SentSeveral)
            }
            Input::Interrupt(carried) => {
                nexus
                    .interrupt(carried)
                    .map_or_else(|refusal| refusal, Output::Interrupted)
            }
            Input::Remind(carried) => {
                nexus.remind(carried).map_or_else(|refusal| refusal, Output::Reminded)
            }
            Input::Start(carried) => {
                nexus.start(carried).map_or_else(|refusal| refusal, Output::Started)
            }
            Input::StartWith(carried) => {
                nexus
                    .start_with(carried)
                    .map_or_else(|refusal| refusal, Output::StartedWith)
            }
            Input::TakeDown(carried) => {
                nexus
                    .take_down(carried)
                    .map_or_else(|refusal| refusal, Output::TakenDown)
            }
            Input::Refresh(carried) => {
                nexus.refresh(carried).map_or_else(|refusal| refusal, Output::Refreshed)
            }
            Input::RefreshWith(carried) => {
                nexus
                    .refresh_with(carried)
                    .map_or_else(|refusal| refusal, Output::RefreshedWith)
            }
            Input::HarnessReset(carried) => {
                nexus
                    .harness_reset(carried)
                    .map_or_else(|refusal| refusal, Output::Reopened)
            }
            Input::Keep(carried) => {
                nexus.keep(carried).map_or_else(|refusal| refusal, |()| Output::Kept)
            }
            Input::Read(carried) => {
                nexus.read(carried).map_or_else(|refusal| refusal, Output::Permaflow)
            }
            Input::ReadPermaflow(carried) => {
                nexus
                    .read_permaflow(carried)
                    .map_or_else(|refusal| refusal, Output::PermaflowRead)
            }
            Input::Metaflows => {
                nexus.metaflows().map_or_else(|refusal| refusal, Output::Listed)
            }
            Input::MetaflowsWithIds => {
                nexus
                    .metaflows_with_ids()
                    .map_or_else(|refusal| refusal, Output::ListedWithIds)
            }
            Input::Report(carried) => {
                nexus.report(carried).map_or_else(|refusal| refusal, Output::Reported)
            }
            Input::HarnessUp(carried) => {
                nexus.harness_up(carried).map_or_else(|refusal| refusal, Output::Resumed)
            }
        }
    }
}
#[rustfmt::skip]
pub const DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
    ::signal::ContractDigest(-1604298880981607051i64),
    &[::nexus::DIGEST, ::signal_curriculum_nexus::DIGEST],
);
#[rustfmt::skip]
impl ::signal::Contracted for Input {
    const CONTRACT_DIGEST: ::signal::ContractDigest = DIGEST;
}
#[rustfmt::skip]
impl ::signal::Greeting for Input {
    const GREETING: ::signal::ContractDigest = DIGEST;
}
