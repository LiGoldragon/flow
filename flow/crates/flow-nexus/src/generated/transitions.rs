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
pub struct Caused {
    pub seat: crate::generated::overriding::Seat,
    pub cause: crate::generated::memory::Cause,
    pub moment: crate::generated::memory::Moment,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Before(pub crate::generated::turn_ledger::ThreadStanding);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct After(pub crate::generated::turn_ledger::ThreadStanding);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Stepped_Data {
    pub before: Before,
    pub after: After,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Measured_Data {
    pub thread_standing: crate::generated::turn_ledger::ThreadStanding,
    pub tokens: signal_flow::Tokens,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum CodexReport {
    Stepped(Stepped_Data),
    Measured(Measured_Data),
    Closed,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ClaudeReport {
    pub flow_id: signal_flow::FlowId,
    pub hook_event: signal_flow::Event,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ReportedEvent {
    pub flow_id: signal_flow::FlowId,
    pub event: crate::generated::memory::Event,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct CodexFlowReport {
    pub flow_id: signal_flow::FlowId,
    pub codex_report: CodexReport,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct AskedFlow(pub signal_flow::FlowId);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum TransitionWrite {
    Appended(crate::generated::memory::Flow),
    Opened(crate::generated::memory::Flow),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum ReceiptTurn {
    Running,
    Ended,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Arrival {
    pub caused: Caused,
    pub receipt_turn: ReceiptTurn,
}
#[rustfmt::skip]
pub trait LeadsToState {
    fn leads_to(
        &self,
        input: core::option::Option<meta_signal_flow::generated::signal::State>,
    ) -> core::option::Option<meta_signal_flow::generated::signal::State>;
}
#[rustfmt::skip]
pub trait TypesCodexReport {
    fn codex_event(
        &self,
        input: core::option::Option<signal_flow::Tokens>,
    ) -> core::option::Option<crate::generated::memory::Event>;
}
#[rustfmt::skip]
pub trait RecordsTransitions {
    fn record_caused(
        &self,
        input: Caused,
    ) -> core::result::Result<
        core::option::Option<crate::generated::memory::Transition>,
        crate::store::StoreError,
    >;
    fn arrivals(
        &self,
        input: alloc::vec::Vec<Arrival>,
    ) -> core::result::Result<
        alloc::vec::Vec<TransitionWrite>,
        crate::store::StoreError,
    >;
    fn state_of(
        &self,
        input: AskedFlow,
    ) -> core::result::Result<
        core::option::Option<meta_signal_flow::generated::signal::State>,
        crate::store::StoreError,
    >;
}
#[rustfmt::skip]
pub trait ReportsEvents {
    fn claude_event(
        &self,
        input: ClaudeReport,
    ) -> core::option::Option<crate::generated::memory::Event>;
    fn report_event(&self, input: ReportedEvent) -> bool;
    fn report_codex(&self, input: CodexFlowReport) -> bool;
}
#[rustfmt::skip]
const _: () = {
    fn assert_cause_leadstostate<T: LeadsToState>() {}
    let _ = assert_cause_leadstostate::<crate::generated::memory::Cause>;
};
#[rustfmt::skip]
const _: () = {
    fn assert_caused_leadstostate<T: LeadsToState>() {}
    let _ = assert_caused_leadstostate::<Caused>;
};
#[rustfmt::skip]
const _: () = {
    fn assert_arrival_leadstostate<T: LeadsToState>() {}
    let _ = assert_arrival_leadstostate::<Arrival>;
};
#[rustfmt::skip]
const _: () = {
    fn assert_codexreport_typescodexreport<T: TypesCodexReport>() {}
    let _ = assert_codexreport_typescodexreport::<CodexReport>;
};
#[rustfmt::skip]
const _: () = {
    fn assert_flowstore_recordstransitions<T: RecordsTransitions>() {}
    let _ = assert_flowstore_recordstransitions::<crate::store::FlowStore>;
};
#[rustfmt::skip]
const _: () = {
    fn assert_runningnexus_reportsevents<T: ReportsEvents>() {}
    let _ = assert_runningnexus_reportsevents::<crate::RunningNexus>;
};
#[rustfmt::skip]
pub const DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
    ::signal::ContractDigest(-4978509439226194612i64),
    &[
        ::signal_flow::DIGEST,
        ::meta_signal_flow::DIGEST,
        crate::generated::starter::DIGEST,
        ::meta_signal_flow::generated::signal::DIGEST,
        crate::generated::turn_ledger::DIGEST,
    ],
);
