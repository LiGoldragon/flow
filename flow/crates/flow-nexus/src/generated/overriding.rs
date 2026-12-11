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
pub enum Subject {
    Named(signal_flow::FlowId),
    Permaflow(signal_flow::Faculty),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Seat {
    pub flow_id: signal_flow::FlowId,
    pub faculty: signal_flow::Faculty,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Transitioned {
    pub seat: Seat,
    pub transition: crate::generated::memory::Transition,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Holding {
    Held(crate::generated::memory::Moment),
    Acting,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum FacultyLease {
    Wake,
    Effect,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct CodexThread(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for CodexThread {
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
pub enum TurnInterruption {
    Rested,
    Interrupted,
    PaneUnreadable,
    KeysRefused,
    AppServerRefused(alloc::string::String),
    StoreRefused(alloc::string::String),
}
#[rustfmt::skip]
pub trait NamesFaculty {
    fn faculty(&self) -> signal_flow::Faculty;
}
#[rustfmt::skip]
pub trait ParkedLaunch {
    fn launch(&self) -> signal_flow::ComposedLaunch;
    fn origin(&self) -> signal_flow::Origin;
    fn attempt(&self) -> signal_flow::LaunchAttempt;
}
#[rustfmt::skip]
pub trait HeldLaunch {
    fn request_id(&self) -> signal_flow::LaunchRequestId;
}
#[rustfmt::skip]
pub trait RemembersOverrides {
    fn record_transition(
        &self,
        input: Transitioned,
    ) -> core::result::Result<bool, crate::store::StoreError>;
    fn transitions(
        &self,
    ) -> core::result::Result<
        alloc::vec::Vec<crate::generated::memory::Flow>,
        crate::store::StoreError,
    >;
    fn holding(&self) -> core::result::Result<Holding, crate::store::StoreError>;
    fn switch(
        &self,
        input: Holding,
    ) -> core::result::Result<bool, crate::store::StoreError>;
    fn permaflow_held<N: NamesFaculty>(
        &self,
        input: N,
    ) -> core::result::Result<bool, crate::store::StoreError>;
    fn hold_permaflow<N: NamesFaculty>(
        &self,
        input: N,
    ) -> core::result::Result<bool, crate::store::StoreError>;
    fn release_permaflow<N: NamesFaculty>(
        &self,
        input: N,
    ) -> core::result::Result<bool, crate::store::StoreError>;
    fn forget_flow(
        &self,
        input: Transitioned,
    ) -> core::result::Result<bool, crate::store::StoreError>;
    fn seat(
        &self,
        input: Subject,
    ) -> core::result::Result<core::option::Option<Seat>, crate::store::StoreError>;
    fn seats(
        &self,
    ) -> core::result::Result<alloc::vec::Vec<Seat>, crate::store::StoreError>;
}
#[rustfmt::skip]
pub trait HeedsOverrides {
    fn held(&self) -> bool;
    fn permaflow_held<N: NamesFaculty>(&self, input: N) -> bool;
    fn state_now(
        &self,
        input: Seat,
    ) -> core::option::Option<meta_signal_flow::generated::signal::State>;
    fn seat_named(
        &self,
        input: Subject,
    ) -> core::result::Result<Seat, meta_signal_flow::generated::signal::Output>;
    fn record_override(
        &self,
        input: Transitioned,
    ) -> core::result::Result<bool, meta_signal_flow::generated::signal::Output>;
    fn record_named(
        &self,
        input: Subject,
    ) -> core::result::Result<bool, meta_signal_flow::generated::signal::Output>;
    fn record_every_seat(
        &self,
    ) -> core::result::Result<bool, meta_signal_flow::generated::signal::Output>;
}
#[rustfmt::skip]
pub trait SerializesPermaflowEffects {
    fn effect<N: NamesFaculty>(&self, input: N) -> crate::waking::WakingLease;
}
#[rustfmt::skip]
pub trait SerializesPermaflowHolds {
    fn establish_permaflow_hold<N: NamesFaculty>(
        &self,
        input: N,
    ) -> core::result::Result<bool, crate::store::StoreError>;
}
#[rustfmt::skip]
pub trait AdmitsPermaflowControl {
    fn machine_control(
        &self,
        input: Subject,
    ) -> core::result::Result<
        core::option::Option<crate::waking::WakingLease>,
        meta_signal_flow::generated::signal::Output,
    >;
    fn ordinary_control(
        &self,
        input: Subject,
    ) -> core::result::Result<
        core::option::Option<crate::waking::WakingLease>,
        signal_flow::Output,
    >;
}
#[rustfmt::skip]
pub trait ParksHeldLaunches {
    fn park_held_launch<N: ParkedLaunch>(
        &self,
        input: N,
    ) -> core::result::Result<
        signal_flow::LaunchAttemptReservation,
        crate::store::StoreError,
    >;
    fn held_launches(
        &self,
    ) -> core::result::Result<
        alloc::vec::Vec<crate::generated::memory::StoredHeldLaunch>,
        crate::store::StoreError,
    >;
    fn marked_held_launch<N: HeldLaunch>(
        &self,
        input: N,
    ) -> core::result::Result<bool, crate::store::StoreError>;
}
#[rustfmt::skip]
pub trait RecoverableRestart {
    fn record(&self) -> meta_signal_flow::generated::signal::RestartRecord;
}
#[rustfmt::skip]
pub trait RecoversRecordedRestarts {
    fn recover_restart<N: RecoverableRestart>(&self, input: N) -> bool;
}
#[rustfmt::skip]
pub trait ResumesPermaflowWork {
    fn resume_permaflow<N: NamesFaculty>(&self, input: N) -> bool;
}
#[rustfmt::skip]
pub trait ResumesPermaflowCleanup {
    fn resume_permaflow_cleanup<N: NamesFaculty>(&self, input: N) -> bool;
}
#[rustfmt::skip]
pub trait ResumesHeldLaunches {
    fn resume_held_launches<N: NamesFaculty>(&self, input: N) -> bool;
}
#[rustfmt::skip]
pub trait LaunchAttemptCarrying {
    fn carried_launch_attempt(&self) -> signal_flow::LaunchAttempt;
}
#[rustfmt::skip]
pub trait RecognizesInterruptedLaunches {
    fn launch_is_interrupted<N: LaunchAttemptCarrying>(
        &self,
        input: N,
    ) -> core::result::Result<bool, crate::store::StoreError>;
}
#[rustfmt::skip]
pub trait DescribesOverrideTable {
    fn descriptor() -> crate::foreign::TableDescriptor<Self>
    where
        Self: Sized;
}
#[rustfmt::skip]
pub trait EntersByOverride {
    fn overridden(&self) -> crate::generated::memory::Transition;
}
#[rustfmt::skip]
pub trait InterruptsRunningTurns {
    fn interrupt_running_turn(&self, input: Seat) -> TurnInterruption;
}
#[rustfmt::skip]
pub trait InterruptsCodexThreads {
    fn interrupt_thread(
        &self,
        input: CodexThread,
    ) -> core::result::Result<TurnInterruption, crate::codex::CodexAdapterUnavailable>;
}
#[rustfmt::skip]
const _: () = {
    fn assert_launchattempt_launchattemptcarrying<T: LaunchAttemptCarrying>() {}
    let _ = assert_launchattempt_launchattemptcarrying::<signal_flow::LaunchAttempt>;
};
#[rustfmt::skip]
const _: () = {
    fn assert_flowstore_remembersoverrides<T: RemembersOverrides>() {}
    let _ = assert_flowstore_remembersoverrides::<crate::store::FlowStore>;
    fn assert_flowstore_parksheldlaunches<T: ParksHeldLaunches>() {}
    let _ = assert_flowstore_parksheldlaunches::<crate::store::FlowStore>;
    fn assert_flowstore_recognizesinterruptedlaunches<T: RecognizesInterruptedLaunches>() {}
    let _ = assert_flowstore_recognizesinterruptedlaunches::<crate::store::FlowStore>;
};
#[rustfmt::skip]
const _: () = {
    fn assert_runningnexus_heedsoverrides<T: HeedsOverrides>() {}
    let _ = assert_runningnexus_heedsoverrides::<crate::RunningNexus>;
    fn assert_runningnexus_serializespermaflowholds<T: SerializesPermaflowHolds>() {}
    let _ = assert_runningnexus_serializespermaflowholds::<crate::RunningNexus>;
    fn assert_runningnexus_admitspermaflowcontrol<T: AdmitsPermaflowControl>() {}
    let _ = assert_runningnexus_admitspermaflowcontrol::<crate::RunningNexus>;
    fn assert_runningnexus_resumesheldlaunches<T: ResumesHeldLaunches>() {}
    let _ = assert_runningnexus_resumesheldlaunches::<crate::RunningNexus>;
    fn assert_runningnexus_resumespermaflowwork<T: ResumesPermaflowWork>() {}
    let _ = assert_runningnexus_resumespermaflowwork::<crate::RunningNexus>;
    fn assert_runningnexus_resumespermaflowcleanup<T: ResumesPermaflowCleanup>() {}
    let _ = assert_runningnexus_resumespermaflowcleanup::<crate::RunningNexus>;
    fn assert_runningnexus_recoversrecordedrestarts<T: RecoversRecordedRestarts>() {}
    let _ = assert_runningnexus_recoversrecordedrestarts::<crate::RunningNexus>;
    fn assert_runningnexus_interruptsrunningturns<T: InterruptsRunningTurns>() {}
    let _ = assert_runningnexus_interruptsrunningturns::<crate::RunningNexus>;
};
#[rustfmt::skip]
const _: () = {
    fn assert_wakingmetaflows_serializespermafloweffects<T: SerializesPermaflowEffects>() {}
    let _ = assert_wakingmetaflows_serializespermafloweffects::<
        crate::waking::WakingMetaflows,
    >;
};
#[rustfmt::skip]
const _: () = {
    fn assert_faculty_namesfaculty<T: NamesFaculty>() {}
    let _ = assert_faculty_namesfaculty::<signal_flow::Faculty>;
};
#[rustfmt::skip]
const _: () = {
    fn assert_codexadapter_interruptscodexthreads<T: InterruptsCodexThreads>() {}
    let _ = assert_codexadapter_interruptscodexthreads::<crate::codex::CodexAdapter>;
};
#[rustfmt::skip]
const _: () = {
    fn assert_flow_describesoverridetable<T: DescribesOverrideTable>() {}
    let _ = assert_flow_describesoverridetable::<crate::generated::memory::Flow>;
};
#[rustfmt::skip]
const _: () = {
    fn assert_storedhold_describesoverridetable<T: DescribesOverrideTable>() {}
    let _ = assert_storedhold_describesoverridetable::<
        crate::generated::memory::StoredHold,
    >;
};
#[rustfmt::skip]
const _: () = {
    fn assert_storedpermaflowhold_describesoverridetable<T: DescribesOverrideTable>() {}
    let _ = assert_storedpermaflowhold_describesoverridetable::<
        crate::generated::memory::StoredPermaflowHold,
    >;
};
#[rustfmt::skip]
const _: () = {
    fn assert_storedheldlaunch_describesoverridetable<T: DescribesOverrideTable>() {}
    let _ = assert_storedheldlaunch_describesoverridetable::<
        crate::generated::memory::StoredHeldLaunch,
    >;
    fn assert_storedheldlaunch_heldlaunch<T: HeldLaunch>() {}
    let _ = assert_storedheldlaunch_heldlaunch::<
        crate::generated::memory::StoredHeldLaunch,
    >;
};
#[rustfmt::skip]
const _: () = {
    fn assert_launchreservation_parkedlaunch<T: ParkedLaunch>() {}
    let _ = assert_launchreservation_parkedlaunch::<
        crate::generated::operation::LaunchReservation,
    >;
};
#[rustfmt::skip]
const _: () = {
    fn assert_restartrecord_recoverablerestart<T: RecoverableRestart>() {}
    let _ = assert_restartrecord_recoverablerestart::<
        meta_signal_flow::generated::signal::RestartRecord,
    >;
};
#[rustfmt::skip]
const _: () = {
    fn assert_launchrequestid_heldlaunch<T: HeldLaunch>() {}
    let _ = assert_launchrequestid_heldlaunch::<signal_flow::LaunchRequestId>;
};
#[rustfmt::skip]
const _: () = {
    fn assert_state_entersbyoverride<T: EntersByOverride>() {}
    let _ = assert_state_entersbyoverride::<meta_signal_flow::generated::signal::State>;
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
