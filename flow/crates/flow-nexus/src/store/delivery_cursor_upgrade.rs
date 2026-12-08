//! The Memory 0.78 wrote, read and upgraded in place by 0.79.
//!
//! 0.79 drops `delivery_cursor` from `SendAcceptance`, so three stored
//! families change layout: the deliver calls, which hold an acceptance; the
//! ordinary Send outcomes, whose `Accepted` outcome holds one; and the send
//! tool's calls, whose `Accepted` outcome holds one. Each declares its 0.78
//! identity as a predecessor and is upgraded on open, row by row, before
//! anything is registered: every row and every field is kept, the
//! acceptance's cursor alone is dropped. The stamp is the caller's: 0.80 stamps
//! once, after this step and its own.
//! The records below are the 0.78 shapes, built from the current component
//! types wherever the bytes are the same.

use super::logical_delivery::{DeclaresLogicalDeliveryTables, LogicalDeliveryTables};
use super::refusal_shape_upgrade::frozen::DeliveryState092;
use super::send_call::{DescribesSendCallTable, KeysToolCall};
use super::send_outcome::{DeclaresSendOutcomeTables, SendOutcomeTables, StoredSendOutcome};
use super::{FlowStore, StoreError};
use crate::generated::memory::{DeliverCall, NexusVersion, Sender};
use crate::generated::send_tool::{
    Accepted_Data, Archived_Data, ContentSha256, Kept_Data, LegacyUnknown_Data, SendCall,
    SendOutcome, SendRefusal, Target, ToolCallKey,
};
use rkyv::{Archive, Deserialize as RkyvDeserialize, Serialize as RkyvSerialize};
use sema_engine::{
    Decision, Engine, EngineRecord, MemoryDefinition, MemoryUpgrades, MemoryVersion, RecordKey,
    SchemaHash, UpgradeFrom, UpgradeOutcome,
};
use signal_flow::{DeliveryCursor, SendAcceptance, SentBy};

pub(super) const DELIVER_CALL_SCHEMA_V1: &str = "flow-nexus-deliver-call-v1";
pub(super) const SEND_CALL_SCHEMA_V9: &str = "flow-nexus-send-call-v9";
pub(super) const SEND_OUTCOME_SCHEMA_V9: &str = "flow-nexus-send-outcome-v9";

/// A send acceptance as 0.78 stored it, with its cursor.
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct SendAcceptanceBeforeNoCursor {
    pub(crate) delivery_id: flow_ethos::DeliveryId,
    pub(crate) request_id: flow_ethos::RequestId,
    pub(crate) delivery_cursor: DeliveryCursor,
    pub(crate) delivery_state: DeliveryState092,
}

impl From<SendAcceptanceBeforeNoCursor> for SendAcceptance {
    fn from(before: SendAcceptanceBeforeNoCursor) -> Self {
        Self {
            delivery_id: before.delivery_id,
            request_id: before.request_id,
            delivery_state: before.delivery_state.into(),
        }
    }
}

/// Declares one 0.78 record: its key and its identity.
macro_rules! before_no_cursor {
    ($record:ident, $version:expr, $label:expr, |$value:ident| $key:expr) => {
        impl EngineRecord for $record {
            fn record_key(&self) -> RecordKey {
                let $value = self;
                RecordKey::new($key)
            }
        }
        impl MemoryDefinition for $record {
            fn memory_version() -> MemoryVersion {
                MemoryVersion::new($version)
            }
            fn schema_hash() -> SchemaHash {
                SchemaHash::for_label($label)
            }
        }
    };
}

/// A Deliver call as 0.78 stored it.
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct DeliverCallBeforeNoCursor {
    pub(crate) deliver_key: signal_flow::DeliverKey,
    pub(crate) sender: Sender,
    pub(crate) request_digest: meta_signal_flow::RequestDigest,
    pub(crate) send_acceptance: SendAcceptanceBeforeNoCursor,
}
before_no_cursor!(
    DeliverCallBeforeNoCursor,
    1,
    DELIVER_CALL_SCHEMA_V1,
    |row| {
        use super::logical_delivery::KeysDeliverCalls;
        row.deliver_key.deliver_call_record_key().to_owned_string()
    }
);

impl UpgradeFrom<DeliverCallBeforeNoCursor> for DeliverCall {
    type Refusal = std::convert::Infallible;
    fn upgrade_from(before: DeliverCallBeforeNoCursor) -> Decision<Self, Self::Refusal> {
        Decision::Ready(DeliverCall {
            deliver_key: before.deliver_key,
            sender: before.sender,
            request_digest: before.request_digest,
            send_acceptance: before.send_acceptance.into(),
        })
    }
}

/// An ordinary Send's outcome as 0.78 stored it.
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) enum OrdinarySendOutcomeBeforeNoCursor {
    Accepted(SendAcceptanceBeforeNoCursor),
    Refused(signal_flow::Refusal),
    PriorAdmission(meta_signal_flow::PriorSendOutcome),
    Sent(signal_flow::SendReceipt),
    Failed(signal_flow::SendFailure),
    Kept(flow_ethos::RequestId),
}

impl From<OrdinarySendOutcomeBeforeNoCursor> for meta_signal_flow::OrdinarySendOutcome {
    fn from(before: OrdinarySendOutcomeBeforeNoCursor) -> Self {
        match before {
            OrdinarySendOutcomeBeforeNoCursor::Accepted(acceptance) => {
                Self::Accepted(acceptance.into())
            }
            OrdinarySendOutcomeBeforeNoCursor::Refused(refusal) => Self::Refused(refusal),
            OrdinarySendOutcomeBeforeNoCursor::PriorAdmission(prior) => Self::PriorAdmission(prior),
            OrdinarySendOutcomeBeforeNoCursor::Sent(receipt) => Self::Sent(receipt),
            OrdinarySendOutcomeBeforeNoCursor::Failed(failure) => Self::Failed(failure),
            OrdinarySendOutcomeBeforeNoCursor::Kept(request_id) => Self::Kept(request_id),
        }
    }
}

/// An ordinary Send's outcome record as 0.78 stored it.
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct SendOutcomeRecordBeforeNoCursor {
    pub(crate) send_outcome_id: meta_signal_flow::SendOutcomeId,
    pub(crate) process_option: Option<signal_flow::Process>,
    pub(crate) sent_by: SentBy,
    pub(crate) address_option: Option<signal_flow::Address>,
    pub(crate) request_digest: meta_signal_flow::RequestDigest,
    pub(crate) ordinary_send_outcome: OrdinarySendOutcomeBeforeNoCursor,
}

/// The ordinary Send outcome row as 0.78 stored it.
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct StoredSendOutcomeBeforeNoCursor {
    pub(crate) send_outcome_record: SendOutcomeRecordBeforeNoCursor,
}
before_no_cursor!(
    StoredSendOutcomeBeforeNoCursor,
    9,
    SEND_OUTCOME_SCHEMA_V9,
    |row| row.send_outcome_record.send_outcome_id.clone().0
);

impl UpgradeFrom<StoredSendOutcomeBeforeNoCursor> for StoredSendOutcome {
    type Refusal = std::convert::Infallible;
    fn upgrade_from(before: StoredSendOutcomeBeforeNoCursor) -> Decision<Self, Self::Refusal> {
        let record = before.send_outcome_record;
        Decision::Ready(StoredSendOutcome {
            send_outcome_record: meta_signal_flow::SendOutcomeRecord {
                send_outcome_id: record.send_outcome_id,
                process_option: record.process_option,
                sent_by: record.sent_by,
                address_option: record.address_option,
                request_digest: record.request_digest,
                ordinary_send_outcome: record.ordinary_send_outcome.into(),
            },
        })
    }
}

/// An accepted send tool call's outcome as 0.78 stored it.
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct AcceptedBeforeNoCursor {
    pub(crate) sent_by: SentBy,
    pub(crate) target: Target,
    pub(crate) send_acceptance: SendAcceptanceBeforeNoCursor,
}

/// A send tool call's outcome as 0.78 stored it.
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) enum SendToolOutcomeBeforeNoCursor {
    Accepted(AcceptedBeforeNoCursor),
    LegacyUnknown(LegacyUnknown_Data),
    Archived(Archived_Data),
    Refused(SendRefusal),
    Kept(Kept_Data),
    Down(Target),
}

/// A send tool call as 0.78 stored it.
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct SendCallBeforeNoCursor {
    pub(crate) tool_call_key: ToolCallKey,
    pub(crate) content_sha256: ContentSha256,
    pub(crate) send_outcome: SendToolOutcomeBeforeNoCursor,
}
before_no_cursor!(SendCallBeforeNoCursor, 9, SEND_CALL_SCHEMA_V9, |row| row
    .tool_call_key
    .record_key_text());

impl UpgradeFrom<SendCallBeforeNoCursor> for SendCall {
    type Refusal = std::convert::Infallible;
    fn upgrade_from(before: SendCallBeforeNoCursor) -> Decision<Self, Self::Refusal> {
        let send_outcome = match before.send_outcome {
            SendToolOutcomeBeforeNoCursor::Accepted(accepted) => {
                SendOutcome::Accepted(Accepted_Data {
                    sent_by: accepted.sent_by,
                    target: accepted.target,
                    send_acceptance: accepted.send_acceptance.into(),
                })
            }
            SendToolOutcomeBeforeNoCursor::LegacyUnknown(legacy) => {
                SendOutcome::LegacyUnknown(legacy)
            }
            SendToolOutcomeBeforeNoCursor::Archived(archived) => SendOutcome::Archived(archived),
            SendToolOutcomeBeforeNoCursor::Refused(refusal) => SendOutcome::Refused(refusal),
            SendToolOutcomeBeforeNoCursor::Kept(kept) => SendOutcome::Kept(kept),
            SendToolOutcomeBeforeNoCursor::Down(target) => SendOutcome::Down(target),
        };
        Decision::Ready(SendCall {
            tool_call_key: before.tool_call_key,
            content_sha256: before.content_sha256,
            send_outcome,
        })
    }
}

/// What one family's upgrade came to: whether rows were upgraded.
pub(crate) trait SettlesUpgrade {
    fn settled(self, family: &str) -> Result<bool, StoreError>;
}

impl<Current, Refusal: std::fmt::Debug> SettlesUpgrade for UpgradeOutcome<Current, Refusal> {
    fn settled(self, family: &str) -> Result<bool, StoreError> {
        match self {
            UpgradeOutcome::Upgraded(_) => Ok(true),
            UpgradeOutcome::AlreadyCurrent(_) => Ok(false),
            UpgradeOutcome::Refused(refusal) => Err(StoreError::DeliveryCursorUpgrade(format!(
                "{family} refused: {refusal:?}"
            ))),
            UpgradeOutcome::Failed(failure) => Err(StoreError::DeliveryCursorUpgrade(format!(
                "{family} failed: {failure:?}"
            ))),
        }
    }
}

/// Whether a store holds a family under one 0.78 identity.
pub(super) trait HoldsFamilyBefore {
    fn holds_family_before<Before: MemoryDefinition>(&self) -> bool;
}

impl HoldsFamilyBefore for Engine {
    fn holds_family_before<Before: MemoryDefinition>(&self) -> bool {
        self.list_tables()
            .iter()
            .any(|table| table.identity().schema_hash() == Before::schema_hash())
    }
}

/// The 0.78 identity of a family 0.79 changed, by its table: what a store
/// 0.78 wrote holds there and 0.79 opens.
pub(crate) trait NamesIdentityBeforeNoCursor {
    fn identity_before_no_cursor(table_key: &str) -> Option<(&'static str, SchemaHash)>;
}

impl NamesIdentityBeforeNoCursor for FlowStore {
    fn identity_before_no_cursor(table_key: &str) -> Option<(&'static str, SchemaHash)> {
        let (family, label) = match table_key {
            "flow_nexus_deliver_calls" => ("flow-nexus-deliver-call", DELIVER_CALL_SCHEMA_V1),
            "flow_nexus_send_calls" => (super::send_call::SEND_CALL_FAMILY, SEND_CALL_SCHEMA_V9),
            "flow_nexus_send_outcomes" => {
                (super::send_outcome::OUTCOME_FAMILY, SEND_OUTCOME_SCHEMA_V9)
            }
            _ => return None,
        };
        Some((family, SchemaHash::for_label(label)))
    }
}

/// Whether a Flow version wrote the 0.78 format, the last that stored an
/// acceptance's cursor.
pub(crate) trait WroteAcceptanceCursor {
    fn wrote_acceptance_cursor(&self) -> bool;
}

impl WroteAcceptanceCursor for NexusVersion {
    fn wrote_acceptance_cursor(&self) -> bool {
        (self.major.0, self.subversion.0) == (0, 78)
    }
}

/// Upgrades every family 0.79 changes that the store holds at its 0.78
/// identity. The stamp is the caller's: 0.80 stamps once, after this step and
/// its own.
pub(crate) trait UpgradesBeforeNoCursor {
    fn upgrade_before_no_cursor(engine: &mut Engine) -> Result<(), StoreError>;
}

impl UpgradesBeforeNoCursor for FlowStore {
    fn upgrade_before_no_cursor(engine: &mut Engine) -> Result<(), StoreError> {
        if engine.holds_family_before::<DeliverCallBeforeNoCursor>() {
            engine
                .upgrade_table::<DeliverCallBeforeNoCursor, DeliverCall>(
                    LogicalDeliveryTables::descriptors().deliver_calls,
                )
                .settled("the deliver calls")?;
        }
        if engine.holds_family_before::<StoredSendOutcomeBeforeNoCursor>() {
            engine
                .upgrade_table::<StoredSendOutcomeBeforeNoCursor, StoredSendOutcome>(
                    SendOutcomeTables::descriptors().outcomes,
                )
                .settled("the send outcomes")?;
        }
        if engine.holds_family_before::<SendCallBeforeNoCursor>() {
            engine
                .upgrade_table::<SendCallBeforeNoCursor, SendCall>(SendCall::descriptor())
                .settled("the send calls")?;
        }
        Ok(())
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::super::refusal_shape_upgrade::frozen::RetryCause092;
    use super::super::writer_version::VersionsState as _;
    use super::*;
    use crate::generated::memory::{Major, Revision, Subversion};
    use crate::generated::send_tool::{CallId, ThreadId, TurnId};
    use crate::store::{
        ConfigurationOnlyStore, ConfiguresOnlyStore, FLOW_SCHEMA_VERSION, OpensFlowStore,
        SEMA_CATALOG_TABLE,
    };
    use crate::store::{FlowStoreState, STATE_KEY};
    use rkyv::rancor::Error;
    use sema_engine::QueryPlan;
    use sema_engine::{
        Assertion, EngineOpen, FamilyName, SchemaVersion, TableDescriptor, TableName,
    };
    use signal_flow::Address;

    /// One sample of each 0.78 row, archived by the real 0.78 build, at
    /// flow a36cb36d (Flow 0.78.1) with signal-flow 5141bf4 and register-meta
    /// 4530588: the throwaway test `pin_0_78_bytes` built these values and
    /// printed the bytes, as hex.
    const DELIVER_CALL_0_78: &str = "6469676573742d70696e6e732d70696effff1f000000000000000173656e646572ffff058a000000dcffffff92100000000000007271397affffffff591b00000000000002000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000";
    const SEND_OUTCOME_0_78: &str = "73656e642d6f7574636f6d652d70696e726563697069656e746469676573742d70696e90000000ddffffff01e11000000000000006120f0000000000000173656e646572ffff05010189000000c7ffffff058a000000c7ffffff0092100000000000007271397affffffff591b00000000000002000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000";
    const SEND_CALL_0_78: &str = "7468726561642d70696e726563697069656e748a000000edffffff7475726e2d70696e63616c6c2d70696e7368612d70696eff00000173656e646572ffff050189000000caffffff0592100000000000007271397affffffff591b00000000000002000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000";

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|byte| format!("{byte:02x}")).collect()
    }

    fn address(topic: &str) -> Address {
        Address {
            aspect: signal_flow::Aspect::Mind,
            topic: flow_ethos::Topic(topic.into()),
            model: signal_flow::Model::Sol,
        }
    }

    fn acceptance() -> SendAcceptanceBeforeNoCursor {
        SendAcceptanceBeforeNoCursor {
            delivery_id: flow_ethos::DeliveryId(4242),
            request_id: flow_ethos::RequestId("rq9z".into()),
            delivery_cursor: DeliveryCursor(7001),
            delivery_state: DeliveryState092::Retryable(RetryCause092::HistoryAbsent),
        }
    }

    /// The acceptance as 0.79 holds it: every field but the cursor.
    fn acceptance_now() -> SendAcceptance {
        SendAcceptance {
            delivery_id: flow_ethos::DeliveryId(4242),
            request_id: flow_ethos::RequestId("rq9z".into()),
            delivery_state: signal_flow::DeliveryState::Retryable(
                signal_flow::RetryCause::HistoryAbsent,
            ),
        }
    }

    fn deliver_call() -> DeliverCallBeforeNoCursor {
        DeliverCallBeforeNoCursor {
            deliver_key: signal_flow::DeliverKey {
                namespace: signal_flow::Namespace("ns-pin".into()),
                counter: signal_flow::Counter(31),
            },
            sender: Sender(address("sender")),
            request_digest: meta_signal_flow::RequestDigest("digest-pin".into()),
            send_acceptance: acceptance(),
        }
    }

    fn deliver_call_now() -> DeliverCall {
        DeliverCall {
            deliver_key: signal_flow::DeliverKey {
                namespace: signal_flow::Namespace("ns-pin".into()),
                counter: signal_flow::Counter(31),
            },
            sender: Sender(address("sender")),
            request_digest: meta_signal_flow::RequestDigest("digest-pin".into()),
            send_acceptance: acceptance_now(),
        }
    }

    /// A second row, not an accepted-and-retryable one.
    fn second_deliver_call() -> (DeliverCallBeforeNoCursor, DeliverCall) {
        let mut before = deliver_call();
        before.deliver_key.counter = signal_flow::Counter(32);
        before.send_acceptance.delivery_cursor = DeliveryCursor(7002);
        before.send_acceptance.delivery_state = DeliveryState092::Queued;
        let mut now = deliver_call_now();
        now.deliver_key.counter = signal_flow::Counter(32);
        now.send_acceptance.delivery_state = signal_flow::DeliveryState::Queued;
        (before, now)
    }

    fn outcome_record(
        id: &str,
        ordinary: OrdinarySendOutcomeBeforeNoCursor,
    ) -> SendOutcomeRecordBeforeNoCursor {
        SendOutcomeRecordBeforeNoCursor {
            send_outcome_id: meta_signal_flow::SendOutcomeId(id.into()),
            process_option: Some(signal_flow::Process {
                pid: flow_ethos::generated::library::Pid(4321),
                started: flow_ethos::generated::library::Started(987654),
            }),
            sent_by: SentBy::Sender(address("sender")),
            address_option: Some(address("recipient")),
            request_digest: meta_signal_flow::RequestDigest("digest-pin".into()),
            ordinary_send_outcome: ordinary,
        }
    }

    fn outcome() -> StoredSendOutcomeBeforeNoCursor {
        StoredSendOutcomeBeforeNoCursor {
            send_outcome_record: outcome_record(
                "send-outcome-pin",
                OrdinarySendOutcomeBeforeNoCursor::Accepted(acceptance()),
            ),
        }
    }

    fn outcome_now(ordinary: meta_signal_flow::OrdinarySendOutcome, id: &str) -> StoredSendOutcome {
        StoredSendOutcome {
            send_outcome_record: meta_signal_flow::SendOutcomeRecord {
                send_outcome_id: meta_signal_flow::SendOutcomeId(id.into()),
                process_option: Some(signal_flow::Process {
                    pid: flow_ethos::generated::library::Pid(4321),
                    started: flow_ethos::generated::library::Started(987654),
                }),
                sent_by: SentBy::Sender(address("sender")),
                address_option: Some(address("recipient")),
                request_digest: meta_signal_flow::RequestDigest("digest-pin".into()),
                ordinary_send_outcome: ordinary,
            },
        }
    }

    fn tool_call_key(call: &str) -> ToolCallKey {
        ToolCallKey {
            thread_id: ThreadId("thread-pin".into()),
            turn_id: TurnId("turn-pin".into()),
            call_id: CallId(call.into()),
        }
    }

    fn call() -> SendCallBeforeNoCursor {
        SendCallBeforeNoCursor {
            tool_call_key: tool_call_key("call-pin"),
            content_sha256: ContentSha256("sha-pin".into()),
            send_outcome: SendToolOutcomeBeforeNoCursor::Accepted(AcceptedBeforeNoCursor {
                sent_by: SentBy::Sender(address("sender")),
                target: Target(address("recipient")),
                send_acceptance: acceptance(),
            }),
        }
    }

    fn call_now() -> SendCall {
        SendCall {
            tool_call_key: tool_call_key("call-pin"),
            content_sha256: ContentSha256("sha-pin".into()),
            send_outcome: SendOutcome::Accepted(Accepted_Data {
                sent_by: SentBy::Sender(address("sender")),
                target: Target(address("recipient")),
                send_acceptance: acceptance_now(),
            }),
        }
    }

    /// The frozen archive is the bytes the real 0.78 build wrote, and those
    /// bytes read back as the frozen value.
    fn assert_pinned<Frozen>(frozen: &Frozen, pinned: &str)
    where
        Frozen: for<'a> rkyv::Serialize<
                rkyv::api::high::HighSerializer<
                    rkyv::util::AlignedVec,
                    rkyv::ser::allocator::ArenaHandle<'a>,
                    Error,
                >,
            > + rkyv::Archive
            + PartialEq
            + std::fmt::Debug,
        Frozen::Archived: rkyv::Deserialize<Frozen, rkyv::api::high::HighDeserializer<Error>>
            + for<'a> rkyv::bytecheck::CheckBytes<rkyv::api::high::HighValidator<'a, Error>>,
    {
        let archived = rkyv::to_bytes::<Error>(frozen).expect("the frozen value archives");
        assert_eq!(hex(archived.as_slice()), pinned);
        let pinned_bytes = (0..pinned.len())
            .step_by(2)
            .map(|at| u8::from_str_radix(&pinned[at..at + 2], 16).expect("pinned hex"))
            .collect::<Vec<_>>();
        let mut aligned = rkyv::util::AlignedVec::<16>::new();
        aligned.extend_from_slice(&pinned_bytes);
        let read = rkyv::from_bytes::<Frozen, Error>(&aligned)
            .expect("the pinned 0.78 bytes read as the frozen type");
        assert_eq!(&read, frozen);
    }

    #[test]
    fn the_frozen_deliver_call_archives_to_the_0_78_bytes() {
        assert_pinned(&deliver_call(), DELIVER_CALL_0_78);
    }

    #[test]
    fn the_frozen_send_outcome_archives_to_the_0_78_bytes() {
        assert_pinned(&outcome(), SEND_OUTCOME_0_78);
    }

    #[test]
    fn the_frozen_send_call_archives_to_the_0_78_bytes() {
        assert_pinned(&call(), SEND_CALL_0_78);
    }

    fn version(subversion: i64, revision: i64) -> NexusVersion {
        NexusVersion {
            major: Major(0),
            subversion: Subversion(subversion),
            revision: Revision(revision),
        }
    }

    /// The three row sets a store holds, as the frozen and the current
    /// types hold them: two rows each, the second not an accepted one.
    struct Rows {
        deliver_calls: (Vec<DeliverCallBeforeNoCursor>, Vec<DeliverCall>),
        outcomes: (Vec<StoredSendOutcomeBeforeNoCursor>, Vec<StoredSendOutcome>),
        calls: (Vec<SendCallBeforeNoCursor>, Vec<SendCall>),
    }

    fn rows() -> Rows {
        let (second_before, second_now) = second_deliver_call();
        let refused = signal_flow::Refusal::Lapsed;
        let second_outcome = StoredSendOutcomeBeforeNoCursor {
            send_outcome_record: outcome_record(
                "send-outcome-two",
                OrdinarySendOutcomeBeforeNoCursor::Refused(refused.clone()),
            ),
        };
        let mut second_call = call();
        second_call.tool_call_key = tool_call_key("call-two");
        second_call.send_outcome = SendToolOutcomeBeforeNoCursor::Refused(SendRefusal::Held);
        let mut second_call_now = call_now();
        second_call_now.tool_call_key = tool_call_key("call-two");
        second_call_now.send_outcome = SendOutcome::Refused(SendRefusal::Held);
        Rows {
            deliver_calls: (
                vec![deliver_call(), second_before],
                vec![deliver_call_now(), second_now],
            ),
            outcomes: (
                vec![outcome(), second_outcome],
                vec![
                    outcome_now(
                        meta_signal_flow::OrdinarySendOutcome::Accepted(acceptance_now()),
                        "send-outcome-pin",
                    ),
                    outcome_now(
                        meta_signal_flow::OrdinarySendOutcome::Refused(refused),
                        "send-outcome-two",
                    ),
                ],
            ),
            calls: (vec![call(), second_call], vec![call_now(), second_call_now]),
        }
    }

    /// A running store as 0.78 left it: its three families under their 0.78
    /// identities holding `rows`, stamped with `writer`.
    pub(crate) fn plant_0_78_store(path: &std::path::Path, writer: NexusVersion) {
        plant_0_78_store_holding(
            path,
            writer,
            &crate::tests::feature_name_upgrade::fixtures::clean().0,
        );
    }

    /// The same, the eight families 0.79 changed held as 0.78 held them
    /// too: under their 0.79 identities, which 0.78 gave them, holding
    /// `contents`, with the three Codex tool group families, and none of
    /// the tables 0.80 added, and the registration role family as role v1.
    pub(crate) fn plant_0_78_store_holding(
        path: &std::path::Path,
        writer: NexusVersion,
        contents: &crate::tests::feature_name_upgrade::fixtures::Contents,
    ) {
        drop(ConfigurationOnlyStore::open(path).expect("a fresh store opens"));
        drop(crate::store::FlowStore::open_configured(path).expect("its running open"));
        crate::tests::feature_name_upgrade::fixtures::plant_closed_families(path, contents);
        {
            let database = redb::Database::open(path).expect("store opens directly");
            let write = database.begin_write().expect("catalog transaction starts");
            {
                let mut catalog = write.open_table(SEMA_CATALOG_TABLE).expect("catalog opens");
                for table in [
                    "flow_nexus_deliver_calls",
                    "flow_nexus_send_outcomes",
                    "flow_nexus_send_calls",
                ] {
                    catalog.remove(table).expect("the current family removes");
                }
            }
            for table in [
                "flow_nexus_deliver_calls",
                "flow_nexus_send_outcomes",
                "flow_nexus_send_calls",
            ] {
                let _ = write.delete_table(redb::TableDefinition::<String, &[u8]>::new(table));
            }
            write.commit().expect("catalog commits");
        }
        let mut engine = Engine::open(EngineOpen::new(
            path,
            SchemaVersion::new(FLOW_SCHEMA_VERSION),
        ))
        .expect("store opens");
        let deliver_calls = engine
            .register_table(TableDescriptor::<DeliverCallBeforeNoCursor>::new(
                TableName::new("flow_nexus_deliver_calls"),
                FamilyName::new("flow-nexus-deliver-call"),
                DeliverCallBeforeNoCursor::schema_hash(),
            ))
            .expect("the 0.78 deliver calls register");
        let outcomes = engine
            .register_table(TableDescriptor::<StoredSendOutcomeBeforeNoCursor>::new(
                TableName::new("flow_nexus_send_outcomes"),
                FamilyName::new("flow-nexus-send-outcome"),
                StoredSendOutcomeBeforeNoCursor::schema_hash(),
            ))
            .expect("the 0.78 send outcomes register");
        let calls = engine
            .register_table(TableDescriptor::<SendCallBeforeNoCursor>::new(
                TableName::new("flow_nexus_send_calls"),
                FamilyName::new("flow-nexus-send-call"),
                SendCallBeforeNoCursor::schema_hash(),
            ))
            .expect("the 0.78 send calls register");
        let rows = rows();
        for row in rows.deliver_calls.0 {
            engine
                .assert(Assertion::new(deliver_calls, row))
                .expect("row writes");
        }
        for row in rows.outcomes.0 {
            engine
                .assert(Assertion::new(outcomes, row))
                .expect("row writes");
        }
        for row in rows.calls.0 {
            engine
                .assert(Assertion::new(calls, row))
                .expect("row writes");
        }
        let state = engine
            .register_table(FlowStoreState::descriptor())
            .expect("state registers");
        let rows = engine
            .match_records(QueryPlan::key(state, RecordKey::new(STATE_KEY)))
            .expect("state reads");
        let stamped = FlowStoreState {
            next_flow_number: rows.records()[0].next_flow_number,
            nexus_version: writer,
        };
        engine
            .commit_atomic(engine.begin_atomic_commit().mutate(state, stamped))
            .expect("the 0.78 stamp writes");
    }

    /// What a store holds of the three families and its stamp, read apart
    /// from any Flow open: the current rows, whether each family is under its
    /// current identity, and the writer.
    struct Held {
        deliver_calls: Vec<DeliverCall>,
        outcomes: Vec<StoredSendOutcome>,
        calls: Vec<SendCall>,
        current_labels: bool,
        writer: NexusVersion,
    }

    fn held(engine: &mut Engine) -> Held {
        let labels = engine
            .list_tables()
            .iter()
            .map(|table| {
                (
                    table.identity().table_name().to_owned(),
                    table.identity().schema_hash(),
                )
            })
            .collect::<std::collections::BTreeMap<_, _>>();
        let current_labels = labels["flow_nexus_deliver_calls"]
            == SchemaHash::for_label("flow-nexus-deliver-call-v3")
            && labels["flow_nexus_send_outcomes"]
                == SchemaHash::for_label("flow-nexus-send-outcome-v11")
            && labels["flow_nexus_send_calls"] == SchemaHash::for_label("flow-nexus-send-call-v11");
        let deliver_calls = engine
            .register_table(LogicalDeliveryTables::descriptors().deliver_calls)
            .expect("deliver calls register");
        let outcomes = engine
            .register_table(SendOutcomeTables::descriptors().outcomes)
            .expect("send outcomes register");
        let calls = engine
            .register_table(SendCall::descriptor())
            .expect("send calls register");
        let state = engine
            .register_table(FlowStoreState::descriptor())
            .expect("state registers");
        Held {
            deliver_calls: engine
                .match_records(QueryPlan::all(deliver_calls))
                .expect("reads")
                .records()
                .to_vec(),
            outcomes: engine
                .match_records(QueryPlan::all(outcomes))
                .expect("reads")
                .records()
                .to_vec(),
            calls: engine
                .match_records(QueryPlan::all(calls))
                .expect("reads")
                .records()
                .to_vec(),
            current_labels,
            writer: engine
                .match_records(QueryPlan::key(state, RecordKey::new(STATE_KEY)))
                .expect("state reads")
                .records()[0]
                .nexus_version
                .clone(),
        }
    }

    fn held_at(path: &std::path::Path) -> Held {
        let mut engine = Engine::open(EngineOpen::new(
            path,
            SchemaVersion::new(FLOW_SCHEMA_VERSION),
        ))
        .expect("store opens for reading");
        held(&mut engine)
    }

    /// Every row kept, every field equal but the dropped cursor, in any order.
    fn assert_kept(held: &Held) {
        let expected = rows();
        assert_eq!(held.deliver_calls.len(), expected.deliver_calls.1.len());
        for row in &expected.deliver_calls.1 {
            assert!(held.deliver_calls.contains(row), "{row:?}");
        }
        assert_eq!(held.outcomes.len(), expected.outcomes.1.len());
        for row in &expected.outcomes.1 {
            assert!(held.outcomes.contains(row), "{row:?}");
        }
        assert_eq!(held.calls.len(), expected.calls.1.len());
        for row in &expected.calls.1 {
            assert!(held.calls.contains(row), "{row:?}");
        }
    }

    /// A store of 0.78 opens in 0.79 upgraded: each family's every row is
    /// kept and equal but for the dropped cursor, the families sit under
    /// their current identities, and the store is stamped 0.80. A second
    /// open changes nothing.
    #[test]
    fn a_0_78_store_opens_upgraded_with_every_row_kept() {
        let directory = tempfile::tempdir().expect("temporary store directory");
        let path = directory.path().join("flow.sema");
        plant_0_78_store(&path, version(78, 1));
        drop(crate::store::FlowStore::open_configured(&path).expect("0.78 store opens"));
        let first = held_at(&path);
        assert_kept(&first);
        assert!(
            first.current_labels,
            "the families are under their 0.79 identities"
        );
        assert_eq!(first.writer, FlowStoreState::writer(), "stamped 0.80");
        let entries = std::fs::read_dir(directory.path()).expect("lists").count();
        assert_eq!(entries, 1, "no staged copy is left");
        drop(crate::store::FlowStore::open_configured(&path).expect("0.80 store reopens"));
        let second = held_at(&path);
        assert_kept(&second);
        assert!(second.current_labels);
        assert_eq!(second.writer, FlowStoreState::writer());
    }

    /// The step alone, on a raw engine and before any Flow write, upgrades
    /// the three families and leaves the stamp to the caller; run again it
    /// finds all current.
    #[test]
    fn the_step_alone_upgrades_the_three_families_and_leaves_the_stamp() {
        let directory = tempfile::tempdir().expect("temporary store directory");
        let path = directory.path().join("flow.sema");
        plant_0_78_store(&path, version(78, 0));
        let mut engine = Engine::open(EngineOpen::new(
            &path,
            SchemaVersion::new(FLOW_SCHEMA_VERSION),
        ))
        .expect("store opens");
        for _ in 0..2 {
            <FlowStore as UpgradesBeforeNoCursor>::upgrade_before_no_cursor(&mut engine)
                .expect("the step runs");
            let after = held(&mut engine);
            assert_kept(&after);
            assert!(after.current_labels);
            assert_eq!(after.writer, version(78, 0), "the stamp is the caller's");
        }
    }

    /// The configuration-only open upgrades a running store of 0.78 as the
    /// running open does, so that it is not left 0.79 over 0.78 identities.
    #[test]
    fn the_configuration_open_upgrades_a_0_78_store_too() {
        let directory = tempfile::tempdir().expect("temporary store directory");
        let path = directory.path().join("flow.sema");
        plant_0_78_store(&path, version(78, 1));
        drop(ConfigurationOnlyStore::open(&path).expect("0.78 store opens"));
        let after = held_at(&path);
        assert_kept(&after);
        assert!(after.current_labels);
        assert_eq!(after.writer, FlowStoreState::writer());
    }

    /// A store of an earlier writer than 0.78 is refused as another format,
    /// even holding the three families under their 0.78 identities, and
    /// left byte for byte with no copy beside it.
    #[test]
    fn a_store_before_0_78_holding_0_78_identities_is_refused_and_left_byte_for_byte() {
        let directory = tempfile::tempdir().expect("temporary store directory");
        let path = directory.path().join("flow.sema");
        plant_0_78_store(&path, version(77, 4));
        let before = std::fs::read(&path).expect("store reads");
        let entries = std::fs::read_dir(directory.path()).expect("lists").count();
        let refused = |error: Option<StoreError>| match error {
            Some(StoreError::OtherMatrixFormat { writer, .. }) => {
                assert_eq!(writer, Some(version(77, 4)));
            }
            other => panic!("an earlier writer is refused as another format: {other:?}"),
        };
        refused(ConfigurationOnlyStore::open(&path).err());
        refused(crate::store::FlowStore::open_configured(&path).err());
        assert_eq!(std::fs::read(&path).expect("store rereads"), before);
        assert_eq!(
            std::fs::read_dir(directory.path()).expect("lists").count(),
            entries
        );
    }

    /// A store of 0.79's own format holding a family under a 0.78 identity
    /// is refused as one holding an earlier identity, and left byte for byte.
    #[test]
    fn a_0_79_store_holding_0_78_identities_is_refused_and_left_byte_for_byte() {
        let directory = tempfile::tempdir().expect("temporary store directory");
        let path = directory.path().join("flow.sema");
        plant_0_78_store(&path, FlowStoreState::writer());
        let before = std::fs::read(&path).expect("store reads");
        let refused = |error: Option<StoreError>| match error {
            Some(StoreError::UnrecognizedMemory { reason, .. }) => {
                assert!(reason.contains("flow_nexus_send_calls"), "{reason}");
            }
            other => panic!("an earlier identity is refused: {other:?}"),
        };
        refused(ConfigurationOnlyStore::open(&path).err());
        refused(crate::store::FlowStore::open_configured(&path).err());
        assert_eq!(std::fs::read(&path).expect("store rereads"), before);
    }

    /// A store of 0.78 holding any other earlier identity than the three
    /// families' is still refused, and left byte for byte.
    #[test]
    fn a_0_78_store_holding_another_earlier_identity_is_refused_and_left_byte_for_byte() {
        #[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Debug, Clone)]
        struct EarlierRow {
            key: String,
        }
        impl EngineRecord for EarlierRow {
            fn record_key(&self) -> RecordKey {
                RecordKey::new(self.key.clone())
            }
        }
        let directory = tempfile::tempdir().expect("temporary store directory");
        let path = directory.path().join("flow.sema");
        plant_0_78_store(&path, version(78, 1));
        {
            let database = redb::Database::open(&path).expect("store opens directly");
            let write = database.begin_write().expect("catalog transaction starts");
            {
                let mut catalog = write.open_table(SEMA_CATALOG_TABLE).expect("catalog opens");
                catalog
                    .remove("flow_nexus_flow_events")
                    .expect("the current family removes");
            }
            let _ = write.delete_table(redb::TableDefinition::<String, &[u8]>::new(
                "flow_nexus_flow_events",
            ));
            write.commit().expect("catalog commits");
        }
        {
            let mut engine = Engine::open(EngineOpen::new(
                &path,
                SchemaVersion::new(FLOW_SCHEMA_VERSION),
            ))
            .expect("store opens");
            engine
                .register_table(TableDescriptor::<EarlierRow>::new(
                    TableName::new("flow_nexus_flow_events"),
                    FamilyName::new(super::super::events::FLOW_EVENT_FAMILY),
                    SchemaHash::for_label("flow-nexus-flow-events-v5"),
                ))
                .expect("the earlier events family registers");
        }
        let before = std::fs::read(&path).expect("store reads");
        let refused = |error: Option<StoreError>| match error {
            Some(StoreError::UnrecognizedMemory { reason, .. }) => {
                assert!(reason.contains("flow_nexus_flow_events"), "{reason}");
                assert!(!reason.contains("flow_nexus_send_calls"), "{reason}");
            }
            other => panic!("another earlier identity is refused: {other:?}"),
        };
        refused(ConfigurationOnlyStore::open(&path).err());
        refused(crate::store::FlowStore::open_configured(&path).err());
        assert_eq!(std::fs::read(&path).expect("store rereads"), before);
    }
}
