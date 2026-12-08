//! The upgrade of a store 0.92 wrote: the nine families that hold a start
//! rejection are upgraded on open to the identities 0.93 gives them, with
//! every row kept; the recognizer admits the writer 0.92 and no other that
//! holds these identities.
//!
//! A frozen row is the 0.92 value; the current row beside it is written out
//! by hand, so that the test compares the upgrade with what the rule says
//! and not with itself.

use super::feature_name_upgrade::fixtures::{native_intent, pane, remove_tables, stamp, version};
use crate::generated::memory::{
    ArchivedCursor, CurrentLogicalDelivery, DeliverCall, DeliveryAdmission, LaunchOutcome,
    LogicalDeliveryEvent, NexusVersion, Replacement, Sender, StoredLaunchOutcome,
    StoredSendOutcome,
};
use crate::generated::send_tool::{
    Accepted_Data, ContentSha256, SendCall, SendOutcome, Target, ThreadId, ToolCallKey, TurnId,
};
use crate::generated::starter::LaunchedRecord;
use crate::herdr::launch::NoPaneEvidence;
use crate::store::launch_no_pane::{DescribesLaunchNoPaneTable as _, LaunchNoPaneRecord};
use crate::store::launch_reservation_owner::{
    ClaimAttemptPhase, DescribesLaunchClaimAttemptTable as _, LaunchClaimAttempt,
};
use crate::store::logical_delivery::{DeclaresLogicalDeliveryTables as _, LogicalDeliveryTables};
use crate::store::native_absence::{
    DescribesNativeAbsenceTable as _, NativeAbsence, NativeAbsenceRecord,
};
use crate::store::recovery_upgrade::DescribesLaunchOutcomeTables as _;
use crate::store::refusal_shape_upgrade::frozen::{
    Accepted092, CurrentLogicalDelivery092, DeliverCall092, DeliverySnapshot092, DeliveryState092,
    LaunchClaimAttempt092, LaunchNoPaneRecord092, LaunchOutcome092, LeaveOutRefusal092,
    LogicalDeliveryEvent092, NativeAbsenceRecord092, OrdinarySendOutcome092, ReplaceRejection092,
    RetryCause092, SendAcceptance092, SendCall092, SendOutcome092, SendOutcomeRecord092,
    StartRejection092, StoredLaunchOutcome092, StoredSendOutcome092, ToolCatalogRefusal092,
    Unenforceable092,
};
use crate::store::refusal_shape_upgrade::{
    NamesIdentityBeforeRefusalShape as _, WroteBeforeRefusalShape as _,
};
use crate::store::send_call::DescribesSendCallTable as _;
use crate::store::send_outcome::{DeclaresSendOutcomeTables as _, SendOutcomeTables};
use crate::store::writer_version::VersionsState as _;
use crate::store::{
    ConfigurationOnlyStore, ConfiguresOnlyStore as _, FLOW_SCHEMA_VERSION, FlowStore,
    FlowStoreState, OpensFlowStore as _, STATE_KEY, StoreError,
};
use sema_engine::{
    Assertion, Engine, EngineOpen, FamilyName, MemoryDefinition, QueryPlan, RecordKey, SchemaHash,
    SchemaVersion, TableDescriptor, TableName,
};
use signal_flow as current;
use std::collections::BTreeMap;

/// The nine tables, in the order the rows below are kept.
const TABLES: [&str; 9] = [
    "flow_nexus_launch_outcomes",
    "flow_nexus_launch_claim_attempts",
    "flow_nexus_launches_without_panes",
    "flow_nexus_native_absences",
    "flow_nexus_deliver_calls",
    "flow_nexus_send_outcomes",
    "flow_nexus_send_calls",
    "flow_nexus_logical_delivery_current",
    "flow_nexus_logical_delivery_events",
];

/// What 0.93 names each family: its version is in its label.
const CURRENT_LABELS: [(&str, &str); 9] = [
    (
        "flow_nexus_launch_outcomes",
        "flow-nexus-launch-outcome-v13",
    ),
    (
        "flow_nexus_launch_claim_attempts",
        "flow-nexus-launch-claim-attempt-v3",
    ),
    (
        "flow_nexus_launches_without_panes",
        "flow-nexus-launch-no-pane-v3",
    ),
    ("flow_nexus_native_absences", "flow-nexus-native-absence-v3"),
    ("flow_nexus_deliver_calls", "flow-nexus-deliver-call-v3"),
    ("flow_nexus_send_outcomes", "flow-nexus-send-outcome-v11"),
    ("flow_nexus_send_calls", "flow-nexus-send-call-v11"),
    (
        "flow_nexus_logical_delivery_current",
        "flow-nexus-logical-delivery-current-v9",
    ),
    (
        "flow_nexus_logical_delivery_events",
        "flow-nexus-logical-delivery-event-v8",
    ),
];

/// What 0.92 named each family.
const LABELS_092: [(&str, &str); 9] = [
    (
        "flow_nexus_launch_outcomes",
        "flow-nexus-launch-outcome-v12",
    ),
    (
        "flow_nexus_launch_claim_attempts",
        "flow-nexus-launch-claim-attempt-v2",
    ),
    (
        "flow_nexus_launches_without_panes",
        "flow-nexus-launch-no-pane-v2",
    ),
    ("flow_nexus_native_absences", "flow-nexus-native-absence-v2"),
    ("flow_nexus_deliver_calls", "flow-nexus-deliver-call-v2"),
    ("flow_nexus_send_outcomes", "flow-nexus-send-outcome-v10"),
    ("flow_nexus_send_calls", "flow-nexus-send-call-v10"),
    (
        "flow_nexus_logical_delivery_current",
        "flow-nexus-logical-delivery-current-v8",
    ),
    (
        "flow_nexus_logical_delivery_events",
        "flow-nexus-logical-delivery-event-v7",
    ),
];

// ---- the values, in 0.92's shape and in 0.93's ----

fn leave_out() -> current::LeaveOut {
    current::LeaveOut(flow_ethos::FeatureName("Bash".into()))
}

fn observation() -> current::ToolCatalogObservation {
    current::ToolCatalogObservation {
        declared_tools: current::DeclaredTools(vec!["send".into(), "read".into()]),
        fixed_tools: current::FixedTools(vec!["shell".into()]),
        observed_tools_option: Some(current::ObservedTools(vec!["send".into()])),
    }
}

/// A leave-out refusal as 0.92 stored it, and as 0.93 holds it.
fn leave_out_refusal() -> (StartRejection092, current::StartRejection) {
    (
        StartRejection092::LeaveOutRefused(LeaveOutRefusal092::UnknownFeature(leave_out())),
        current::StartRejection::LeaveOutRefused(current::LeaveOutRefusal(leave_out())),
    )
}

/// A tool-catalog refusal as 0.92 stored it, and as 0.93 holds it.
fn tool_catalog_refusal() -> (StartRejection092, current::StartRejection) {
    (
        StartRejection092::ToolCatalogRefused(ToolCatalogRefusal092::Unenforceable(
            Unenforceable092 {
                harness_kind: flow_ethos::HarnessKind::Codex,
                tool_catalog_observation: observation(),
            },
        )),
        current::StartRejection::ToolCatalogRefused(current::ToolCatalogRefusal {
            harness_kind: flow_ethos::HarnessKind::Codex,
            tool_catalog_observation: observation(),
        }),
    )
}

/// A rejection no refusal of the two is in: its bytes are what they were.
fn awake() -> (StartRejection092, current::StartRejection) {
    (
        StartRejection092::AddressAwake,
        current::StartRejection::AddressAwake,
    )
}

fn address(topic: &str) -> current::Address {
    current::Address {
        aspect: current::Aspect::Mind,
        topic: flow_ethos::Topic(topic.into()),
        model: current::Model::Sol,
    }
}

fn request(name: &str) -> current::LaunchRequestId {
    current::LaunchRequestId(name.into())
}

fn launched(name: &str) -> LaunchedRecord {
    LaunchedRecord {
        flow_id: flow_ethos::FlowId(format!("flow-{name}")),
        session_id: current::SessionId(format!("session-{name}")),
        origin: current::Origin::Flow(current::FlowOrigin {
            flow_id: flow_ethos::FlowId("origin".into()),
            session_id: current::SessionId("origin-session".into()),
        }),
    }
}

/// One row of each family, its 0.92 value and its 0.93 value.
struct Pair<Before, Now> {
    before: Before,
    now: Now,
}

#[derive(Default)]
struct Planted {
    outcomes: Vec<StoredLaunchOutcome092>,
    claims: Vec<LaunchClaimAttempt092>,
    no_panes: Vec<LaunchNoPaneRecord092>,
    absences: Vec<NativeAbsenceRecord092>,
    deliver_calls: Vec<DeliverCall092>,
    send_outcomes: Vec<StoredSendOutcome092>,
    send_calls: Vec<SendCall092>,
    currents: Vec<CurrentLogicalDelivery092>,
    events: Vec<LogicalDeliveryEvent092>,
}

#[derive(Default, Debug, PartialEq)]
struct Held {
    outcomes: Vec<StoredLaunchOutcome>,
    claims: Vec<LaunchClaimAttempt>,
    no_panes: Vec<LaunchNoPaneRecord>,
    absences: Vec<NativeAbsenceRecord>,
    deliver_calls: Vec<DeliverCall>,
    send_outcomes: Vec<StoredSendOutcome>,
    send_calls: Vec<SendCall>,
    currents: Vec<CurrentLogicalDelivery>,
    events: Vec<LogicalDeliveryEvent>,
}

fn acceptance(
    name: &str,
    cause: (StartRejection092, current::StartRejection),
) -> Pair<SendAcceptance092, current::SendAcceptance> {
    Pair {
        before: SendAcceptance092 {
            delivery_id: flow_ethos::DeliveryId(4242),
            request_id: flow_ethos::RequestId(name.into()),
            delivery_state: DeliveryState092::Retryable(RetryCause092::WakeRefused(cause.0)),
        },
        now: current::SendAcceptance {
            delivery_id: flow_ethos::DeliveryId(4242),
            request_id: flow_ethos::RequestId(name.into()),
            delivery_state: current::DeliveryState::Retryable(current::RetryCause::WakeRefused(
                cause.1,
            )),
        },
    }
}

fn snapshot(
    cursor: i64,
    cause: (StartRejection092, current::StartRejection),
) -> Pair<DeliverySnapshot092, current::DeliverySnapshot> {
    let sent_by = flow_ethos::SentBy::Sender(address("sender"));
    Pair {
        before: DeliverySnapshot092 {
            delivery_cursor: current::DeliveryCursor(cursor),
            delivery_id: flow_ethos::DeliveryId(cursor * 10),
            request_id: flow_ethos::RequestId(format!("rq-{cursor}")),
            sent_by: sent_by.clone(),
            address: address("recipient"),
            delivery_state: DeliveryState092::Retryable(RetryCause092::WakeRefused(cause.0)),
        },
        now: current::DeliverySnapshot {
            delivery_cursor: current::DeliveryCursor(cursor),
            delivery_id: flow_ethos::DeliveryId(cursor * 10),
            request_id: flow_ethos::RequestId(format!("rq-{cursor}")),
            sent_by,
            address: address("recipient"),
            delivery_state: current::DeliveryState::Retryable(current::RetryCause::WakeRefused(
                cause.1,
            )),
        },
    }
}

/// Rows of every family: those that hold a leave-out refusal or a
/// tool-catalog refusal, and those that hold neither.
fn rows() -> (Planted, Held) {
    let mut planted = Planted::default();
    let mut held = Held::default();

    for (name, (before, now)) in [
        ("leave-out", leave_out_refusal()),
        ("tool-catalog", tool_catalog_refusal()),
        ("awake", awake()),
    ] {
        planted.outcomes.push(StoredLaunchOutcome092 {
            launch_request_id: request(name),
            launch_outcome: LaunchOutcome092::StartRejected(before.clone()),
        });
        held.outcomes.push(StoredLaunchOutcome {
            launch_request_id: request(name),
            launch_outcome: LaunchOutcome::StartRejected(now.clone()),
        });
        let replaced = format!("replace-{name}");
        planted.outcomes.push(StoredLaunchOutcome092 {
            launch_request_id: request(&replaced),
            launch_outcome: LaunchOutcome092::ReplaceRejected(ReplaceRejection092::LaunchRefused(
                before,
            )),
        });
        held.outcomes.push(StoredLaunchOutcome {
            launch_request_id: request(&replaced),
            launch_outcome: LaunchOutcome::ReplaceRejected(
                current::ReplaceRejection::LaunchRefused(now),
            ),
        });
    }
    planted.outcomes.push(StoredLaunchOutcome092 {
        launch_request_id: request("started"),
        launch_outcome: LaunchOutcome092::Started(launched("started")),
    });
    held.outcomes.push(StoredLaunchOutcome {
        launch_request_id: request("started"),
        launch_outcome: LaunchOutcome::Started(launched("started")),
    });

    for (name, refusal) in [
        ("claim-leave-out", Some(leave_out_refusal())),
        ("claim-tool-catalog", Some(tool_catalog_refusal())),
        ("claim-awake", Some(awake())),
        ("claim-none", None),
    ] {
        planted.claims.push(LaunchClaimAttempt092 {
            request: request(name),
            native_session_id: current::NativeSessionId(format!("native-{name}")),
            flows_root: "/flows".into(),
            phase: ClaimAttemptPhase::NotClaimed,
            refusal: refusal.clone().map(|pair| pair.0),
        });
        held.claims.push(LaunchClaimAttempt {
            request: request(name),
            native_session_id: current::NativeSessionId(format!("native-{name}")),
            flows_root: "/flows".into(),
            phase: ClaimAttemptPhase::NotClaimed,
            refusal: refusal.map(|pair| pair.1),
        });
    }

    for (name, evidence, (before, now)) in [
        (
            "no-pane-leave-out",
            NoPaneEvidence::InvalidRoot,
            leave_out_refusal(),
        ),
        (
            "no-pane-tool-catalog",
            NoPaneEvidence::RootNotUtf8,
            tool_catalog_refusal(),
        ),
        ("no-pane-awake", NoPaneEvidence::AssignedElsewhere, awake()),
    ] {
        let replacement = Replacement {
            launch_request_id: request(name),
            predecessor: crate::generated::memory::Predecessor("predecessor".into()),
        };
        planted.no_panes.push(LaunchNoPaneRecord092 {
            request: request(name),
            evidence: evidence.clone(),
            intent: native_intent(name, flow_ethos::HarnessKind::Claude),
            replacement: Some(replacement.clone()),
            rejection: before,
        });
        held.no_panes.push(LaunchNoPaneRecord {
            request: request(name),
            evidence,
            intent: native_intent(name, flow_ethos::HarnessKind::Claude),
            replacement: Some(replacement),
            rejection: now,
        });
    }

    for (name, proof, (before, now)) in [
        (
            "absence-leave-out",
            NativeAbsence::ClaudeShellNotSubmitted,
            leave_out_refusal(),
        ),
        (
            "absence-tool-catalog",
            NativeAbsence::CodexThreadNotOpened,
            tool_catalog_refusal(),
        ),
        (
            "absence-awake",
            NativeAbsence::CodexThreadNotOpened,
            awake(),
        ),
    ] {
        planted.absences.push(NativeAbsenceRecord092 {
            request: request(name),
            proof: proof.clone(),
            intent: native_intent(name, flow_ethos::HarnessKind::Codex),
            pane: pane(name),
            pane_done: true,
            rejection: before,
        });
        held.absences.push(NativeAbsenceRecord {
            request: request(name),
            proof,
            intent: native_intent(name, flow_ethos::HarnessKind::Codex),
            pane: pane(name),
            pane_done: true,
            rejection: now,
        });
    }

    for (counter, cause) in [
        (31, leave_out_refusal()),
        (32, tool_catalog_refusal()),
        (33, awake()),
    ] {
        let accepted = acceptance(&format!("deliver-{counter}"), cause);
        let key = current::DeliverKey {
            namespace: current::Namespace("ns".into()),
            counter: current::Counter(counter),
        };
        planted.deliver_calls.push(DeliverCall092 {
            deliver_key: key.clone(),
            sender: Sender(address("sender")),
            request_digest: meta_signal_flow::RequestDigest("digest".into()),
            send_acceptance: accepted.before,
        });
        held.deliver_calls.push(DeliverCall {
            deliver_key: key,
            sender: Sender(address("sender")),
            request_digest: meta_signal_flow::RequestDigest("digest".into()),
            send_acceptance: accepted.now,
        });
    }

    for (name, cause) in [
        ("outcome-leave-out", leave_out_refusal()),
        ("outcome-tool-catalog", tool_catalog_refusal()),
    ] {
        let accepted = acceptance(name, cause);
        for (suffix, before, now) in [
            (
                "accepted",
                OrdinarySendOutcome092::Accepted(accepted.before.clone()),
                meta_signal_flow::OrdinarySendOutcome::Accepted(accepted.now.clone()),
            ),
            (
                "kept",
                OrdinarySendOutcome092::Kept(flow_ethos::RequestId(name.into())),
                meta_signal_flow::OrdinarySendOutcome::Kept(flow_ethos::RequestId(name.into())),
            ),
        ] {
            let id = format!("{name}-{suffix}");
            planted.send_outcomes.push(StoredSendOutcome092 {
                send_outcome_record: SendOutcomeRecord092 {
                    send_outcome_id: meta_signal_flow::SendOutcomeId(id.clone()),
                    process_option: None,
                    sent_by: flow_ethos::SentBy::Sender(address("sender")),
                    address_option: Some(address("recipient")),
                    request_digest: meta_signal_flow::RequestDigest("digest".into()),
                    ordinary_send_outcome: before,
                },
            });
            held.send_outcomes.push(StoredSendOutcome {
                send_outcome_record: meta_signal_flow::SendOutcomeRecord {
                    send_outcome_id: meta_signal_flow::SendOutcomeId(id),
                    process_option: None,
                    sent_by: flow_ethos::SentBy::Sender(address("sender")),
                    address_option: Some(address("recipient")),
                    request_digest: meta_signal_flow::RequestDigest("digest".into()),
                    ordinary_send_outcome: now,
                },
            });
        }
    }

    for (name, cause) in [
        ("call-leave-out", leave_out_refusal()),
        ("call-tool-catalog", tool_catalog_refusal()),
    ] {
        let accepted = acceptance(name, cause);
        let key = || ToolCallKey {
            thread_id: ThreadId("thread".into()),
            turn_id: TurnId(format!("turn-{name}")),
            call_id: crate::generated::send_tool::CallId("call".into()),
        };
        planted.send_calls.push(SendCall092 {
            tool_call_key: key(),
            content_sha256: ContentSha256("sha".into()),
            send_outcome: SendOutcome092::Accepted(Accepted092 {
                sent_by: flow_ethos::SentBy::Sender(address("sender")),
                target: Target(address("recipient")),
                send_acceptance: accepted.before,
            }),
        });
        held.send_calls.push(SendCall {
            tool_call_key: key(),
            content_sha256: ContentSha256("sha".into()),
            send_outcome: SendOutcome::Accepted(Accepted_Data {
                sent_by: flow_ethos::SentBy::Sender(address("sender")),
                target: Target(address("recipient")),
                send_acceptance: accepted.now,
            }),
        });
    }
    planted.send_calls.push(SendCall092 {
        tool_call_key: ToolCallKey {
            thread_id: ThreadId("thread".into()),
            turn_id: TurnId("turn-down".into()),
            call_id: crate::generated::send_tool::CallId("call".into()),
        },
        content_sha256: ContentSha256("sha".into()),
        send_outcome: SendOutcome092::Down(Target(address("recipient"))),
    });
    held.send_calls.push(SendCall {
        tool_call_key: ToolCallKey {
            thread_id: ThreadId("thread".into()),
            turn_id: TurnId("turn-down".into()),
            call_id: crate::generated::send_tool::CallId("call".into()),
        },
        content_sha256: ContentSha256("sha".into()),
        send_outcome: SendOutcome::Down(Target(address("recipient"))),
    });

    for (cursor, cause) in [
        (1, leave_out_refusal()),
        (2, tool_catalog_refusal()),
        (3, awake()),
    ] {
        let current_snapshot = snapshot(cursor, cause.clone());
        planted.currents.push(CurrentLogicalDelivery092 {
            delivery_snapshot: current_snapshot.before,
            archived_cursor: ArchivedCursor(Some(current::DeliveryCursor(cursor))),
            delivery_admission: DeliveryAdmission::Ordinary,
        });
        held.currents.push(CurrentLogicalDelivery {
            delivery_snapshot: current_snapshot.now,
            archived_cursor: ArchivedCursor(Some(current::DeliveryCursor(cursor))),
            delivery_admission: DeliveryAdmission::Ordinary,
        });
        let event_snapshot = snapshot(cursor + 10, cause);
        planted.events.push(LogicalDeliveryEvent092 {
            delivery_snapshot: event_snapshot.before,
        });
        held.events.push(LogicalDeliveryEvent {
            delivery_snapshot: event_snapshot.now,
        });
    }
    (planted, held)
}

// ---- planting a store as 0.92 wrote it ----

fn plant_rows<Row>(engine: &mut Engine, table: &'static str, rows: &[Row])
where
    Row: sema_engine::EngineRecord
        + MemoryDefinition
        + Clone
        + Send
        + Sync
        + 'static
        + rkyv::Archive
        + for<'a> rkyv::Serialize<
            rkyv::api::high::HighSerializer<
                rkyv::util::AlignedVec,
                rkyv::ser::allocator::ArenaHandle<'a>,
                rkyv::rancor::Error,
            >,
        >,
    Row::Archived: rkyv::Deserialize<Row, rkyv::api::high::HighDeserializer<rkyv::rancor::Error>>
        + for<'a> rkyv::bytecheck::CheckBytes<rkyv::api::high::HighValidator<'a, rkyv::rancor::Error>>,
{
    let (family, schema_hash) = FlowStore::identity_before_refusal_shape(table)
        .unwrap_or_else(|| panic!("{table} has a 0.92 identity"));
    let reference = engine
        .register_table(TableDescriptor::<Row>::new(
            TableName::new(table),
            FamilyName::new(family),
            schema_hash,
        ))
        .expect("the 0.92 family registers");
    for row in rows {
        engine
            .assert(Assertion::new(reference, row.clone()))
            .expect("row writes");
    }
}

/// Puts the given families of a store into the shape 0.92 wrote: under their
/// 0.92 identities, holding `planted`.
fn replant(path: &std::path::Path, tables: &[&str], planted: &Planted) {
    remove_tables(path, tables);
    let mut engine = Engine::open(EngineOpen::new(
        path,
        SchemaVersion::new(FLOW_SCHEMA_VERSION),
    ))
    .expect("store opens");
    for table in tables {
        match *table {
            "flow_nexus_launch_outcomes" => plant_rows(&mut engine, TABLES[0], &planted.outcomes),
            "flow_nexus_launch_claim_attempts" => {
                plant_rows(&mut engine, TABLES[1], &planted.claims)
            }
            "flow_nexus_launches_without_panes" => {
                plant_rows(&mut engine, TABLES[2], &planted.no_panes)
            }
            "flow_nexus_native_absences" => plant_rows(&mut engine, TABLES[3], &planted.absences),
            "flow_nexus_deliver_calls" => {
                plant_rows(&mut engine, TABLES[4], &planted.deliver_calls)
            }
            "flow_nexus_send_outcomes" => {
                plant_rows(&mut engine, TABLES[5], &planted.send_outcomes)
            }
            "flow_nexus_send_calls" => plant_rows(&mut engine, TABLES[6], &planted.send_calls),
            "flow_nexus_logical_delivery_current" => {
                plant_rows(&mut engine, TABLES[7], &planted.currents)
            }
            "flow_nexus_logical_delivery_events" => {
                plant_rows(&mut engine, TABLES[8], &planted.events)
            }
            other => panic!("{other} is not one of the nine families"),
        }
    }
}

/// Puts a store the current Flow just made into the shape 0.92 wrote: the
/// nine families under their 0.92 identities holding `planted`. The writer
/// is stamped as given.
fn plant_0_92_store(path: &std::path::Path, writer: NexusVersion, planted: &Planted) {
    drop(ConfigurationOnlyStore::open(path).expect("a fresh store opens"));
    drop(FlowStore::open_configured(path).expect("its running open"));
    replant(path, &TABLES, planted);
    stamp(path, writer);
}

/// The identity of each family and the writer, read without registering a
/// family, so that a store not yet upgraded reads too.
fn state_at(path: &std::path::Path) -> (NexusVersion, BTreeMap<String, SchemaHash>) {
    let mut engine = Engine::open(EngineOpen::new(
        path,
        SchemaVersion::new(FLOW_SCHEMA_VERSION),
    ))
    .expect("store opens for reading");
    let labels = engine
        .list_tables()
        .iter()
        .map(|table| {
            (
                table.identity().table_name().to_owned(),
                table.identity().schema_hash(),
            )
        })
        .collect();
    let state = engine
        .register_table(FlowStoreState::descriptor())
        .expect("state registers");
    let writer = engine
        .match_records(QueryPlan::key(state, RecordKey::new(STATE_KEY)))
        .expect("state reads")
        .records()[0]
        .nexus_version
        .clone();
    (writer, labels)
}

/// The rows of the nine families as 0.93 holds them.
fn held_at(path: &std::path::Path) -> Held {
    let mut engine = Engine::open(EngineOpen::new(
        path,
        SchemaVersion::new(FLOW_SCHEMA_VERSION),
    ))
    .expect("store opens for reading");
    macro_rules! rows {
        ($descriptor:expr) => {{
            let table = engine
                .register_table($descriptor)
                .expect("a current family registers");
            engine
                .match_records(QueryPlan::all(table))
                .expect("reads")
                .records()
                .to_vec()
        }};
    }
    Held {
        outcomes: rows!(FlowStore::launch_outcome_descriptor()),
        claims: rows!(LaunchClaimAttempt::descriptor()),
        no_panes: rows!(LaunchNoPaneRecord::descriptor()),
        absences: rows!(NativeAbsenceRecord::descriptor()),
        deliver_calls: rows!(LogicalDeliveryTables::descriptors().deliver_calls),
        send_outcomes: rows!(SendOutcomeTables::descriptors().outcomes),
        send_calls: rows!(SendCall::descriptor()),
        currents: rows!(LogicalDeliveryTables::descriptors().current),
        events: rows!(LogicalDeliveryTables::descriptors().events),
    }
}

fn assert_same_rows<Row: PartialEq + std::fmt::Debug>(
    family: &str,
    held: &[Row],
    expected: &[Row],
) {
    assert_eq!(held.len(), expected.len(), "{family}: {held:?}");
    for row in expected {
        assert!(held.contains(row), "{family} lacks {row:?}; holds {held:?}");
    }
}

fn assert_same_held(held: &Held, expected: &Held) {
    assert_same_rows("launch outcomes", &held.outcomes, &expected.outcomes);
    assert_same_rows("claim attempts", &held.claims, &expected.claims);
    assert_same_rows("launches without panes", &held.no_panes, &expected.no_panes);
    assert_same_rows("native absences", &held.absences, &expected.absences);
    assert_same_rows(
        "deliver calls",
        &held.deliver_calls,
        &expected.deliver_calls,
    );
    assert_same_rows(
        "send outcomes",
        &held.send_outcomes,
        &expected.send_outcomes,
    );
    assert_same_rows("send calls", &held.send_calls, &expected.send_calls);
    assert_same_rows("logical deliveries", &held.currents, &expected.currents);
    assert_same_rows("logical delivery events", &held.events, &expected.events);
}

type Open = fn(&std::path::Path) -> Option<StoreError>;

fn openers() -> [(&'static str, Open); 2] {
    [
        ("the configuration open", |path| {
            ConfigurationOnlyStore::open(path).err()
        }),
        ("the running open", |path| {
            FlowStore::open_configured(path).err()
        }),
    ]
}

fn assert_labels(labels: &BTreeMap<String, SchemaHash>, expected: &[(&str, &str)]) {
    for (table, label) in expected {
        assert_eq!(labels[*table], SchemaHash::for_label(label), "{table}");
    }
}

// ---- the tests ----

/// A store 0.92 wrote is accepted, and each open upgrades its nine families
/// to the identities 0.93 gives them, every row kept and the leave-out
/// refusal and tool-catalog refusal read in the shape 0.92 wrote. The running
/// open stamps 0.93; a reopen changes nothing.
#[test]
fn a_store_0_92_wrote_is_upgraded_by_each_open_and_stamped_0_93_by_the_running_one() {
    for (opener, open) in openers() {
        let (planted, expected) = rows();
        let directory = tempfile::tempdir().expect("temporary store directory");
        let path = directory.path().join("flow.sema");
        plant_0_92_store(&path, version(92, 0), &planted);
        let (writer, labels) = state_at(&path);
        assert_eq!(writer, version(92, 0));
        assert_labels(&labels, &LABELS_092);

        assert!(open(&path).is_none(), "{opener}: the 0.92 store opens");
        let (_, labels) = state_at(&path);
        assert_labels(&labels, &CURRENT_LABELS);
        assert_same_held(&held_at(&path), &expected);

        assert!(
            FlowStore::open_configured(&path).is_ok(),
            "{opener}: the running open follows"
        );
        let (writer, labels) = state_at(&path);
        assert_eq!(writer, FlowStoreState::writer(), "{opener}: stamped 0.93");
        assert_labels(&labels, &CURRENT_LABELS);
        let first = held_at(&path);
        assert_same_held(&first, &expected);

        assert!(FlowStore::open_configured(&path).is_ok());
        assert!(open(&path).is_none());
        let (writer_again, labels_again) = state_at(&path);
        assert_eq!(writer_again, writer, "{opener}: a reopen stamps nothing");
        assert_eq!(
            labels_again, labels,
            "{opener}: a reopen changes no identity"
        );
        assert_eq!(held_at(&path), first, "{opener}: a reopen changes no row");
    }
}

/// A store 0.92 wrote that holds none of the rows a refusal changes opens as
/// well, its families still taken to their new identities.
#[test]
fn an_empty_0_92_store_takes_the_new_identities() {
    let directory = tempfile::tempdir().expect("temporary store directory");
    let path = directory.path().join("flow.sema");
    plant_0_92_store(&path, version(92, 3), &Planted::default());
    assert!(FlowStore::open_configured(&path).is_ok());
    let (writer, labels) = state_at(&path);
    assert_eq!(writer, FlowStoreState::writer());
    assert_labels(&labels, &CURRENT_LABELS);
    assert_same_held(&held_at(&path), &Held::default());
}

/// The five delivery and logical families 0.79 wrote are already under their
/// 0.92 identities beside the eight launch families it wrote under its own:
/// the launch step takes the one set and this step the other, in one open,
/// each family straight to its current identity, and the stamp is 0.93 once.
#[test]
fn a_store_0_79_wrote_takes_the_launch_step_and_then_this_one() {
    use super::feature_name_upgrade::fixtures::{clean, plant_0_79_store};
    const DELIVERY: [&str; 5] = [
        "flow_nexus_deliver_calls",
        "flow_nexus_send_outcomes",
        "flow_nexus_send_calls",
        "flow_nexus_logical_delivery_current",
        "flow_nexus_logical_delivery_events",
    ];
    for (opener, open) in openers() {
        let (contents, upgraded) = clean();
        let (planted, expected) = rows();
        let directory = tempfile::tempdir().expect("temporary store directory");
        let path = directory.path().join("flow.sema");
        plant_0_79_store(&path, version(79, 1), &contents);
        replant(&path, &DELIVERY, &planted);
        let (writer, labels) = state_at(&path);
        assert_eq!(writer, version(79, 1));
        assert_eq!(
            labels["flow_nexus_send_calls"],
            SchemaHash::for_label("flow-nexus-send-call-v10"),
            "{opener}: the delivery families are under their 0.92 identities"
        );
        assert_eq!(
            labels["flow_nexus_launch_outcomes"],
            SchemaHash::for_label("flow-nexus-launch-outcome-v11"),
            "{opener}: the launch families are under their 0.79 identities"
        );

        assert!(open(&path).is_none(), "{opener}: the 0.79 store opens");
        let (writer, labels) = state_at(&path);
        assert_eq!(writer, FlowStoreState::writer(), "{opener}: stamped once");
        assert_labels(&labels, &CURRENT_LABELS);
        let held = held_at(&path);
        assert_same_rows("launch outcomes", &held.outcomes, &upgraded.outcomes);
        assert_same_rows("claim attempts", &held.claims, &upgraded.claims);
        assert_same_rows("launches without panes", &held.no_panes, &upgraded.no_panes);
        assert_same_rows("native absences", &held.absences, &upgraded.absences);
        assert_same_rows(
            "deliver calls",
            &held.deliver_calls,
            &expected.deliver_calls,
        );
        assert_same_rows(
            "send outcomes",
            &held.send_outcomes,
            &expected.send_outcomes,
        );
        assert_same_rows("send calls", &held.send_calls, &expected.send_calls);
        assert_same_rows("logical deliveries", &held.currents, &expected.currents);
        assert_same_rows("logical delivery events", &held.events, &expected.events);
        assert!(open(&path).is_none());
        assert_eq!(held_at(&path), held, "{opener}: a reopen changes nothing");
    }
}

/// A store 0.78 wrote holds its logical delivery families under their 0.92
/// identities as well: its own delivery step runs, and then this one.
#[test]
fn a_store_0_78_wrote_takes_both_delivery_steps() {
    use crate::store::delivery_cursor_upgrade::tests::plant_0_78_store;
    for (opener, open) in openers() {
        let (planted, expected) = rows();
        let directory = tempfile::tempdir().expect("temporary store directory");
        let path = directory.path().join("flow.sema");
        plant_0_78_store(&path, version(78, 1));
        replant(
            &path,
            &[
                "flow_nexus_logical_delivery_current",
                "flow_nexus_logical_delivery_events",
            ],
            &planted,
        );
        assert!(open(&path).is_none(), "{opener}: the 0.78 store opens");
        let (writer, labels) = state_at(&path);
        assert_eq!(writer, FlowStoreState::writer(), "{opener}: stamped once");
        assert_labels(&labels, &CURRENT_LABELS);
        let held = held_at(&path);
        assert_same_rows("logical deliveries", &held.currents, &expected.currents);
        assert_same_rows("logical delivery events", &held.events, &expected.events);
    }
}

/// Only the writer 0.92 holds these identities unupgraded: the recognizer's
/// predicate names it and no neighbour.
#[test]
fn only_the_writer_0_92_wrote_the_families_at_their_0_92_identities() {
    assert!(version(92, 0).wrote_before_refusal_shape());
    assert!(version(92, 5).wrote_before_refusal_shape());
    for refused in [
        78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 93, 94,
    ] {
        assert!(
            !version(refused, 0).wrote_before_refusal_shape(),
            "0.{refused}"
        );
    }
}

fn directory_inventory(path: &std::path::Path) -> Vec<(String, u64)> {
    let mut entries = std::fs::read_dir(path.parent().expect("a store has a directory"))
        .expect("lists")
        .map(|entry| {
            let entry = entry.expect("entry");
            (
                entry.file_name().to_string_lossy().into_owned(),
                entry.metadata().expect("metadata").len(),
            )
        })
        .collect::<Vec<_>>();
    entries.sort();
    entries
}

/// A store stamped 0.93 that holds a family under its 0.92 identity is not
/// an authored store: nothing upgrades the family, and each open refuses it,
/// naming every such family, before anything is written.
#[test]
fn a_store_stamped_0_93_holding_a_0_92_identity_is_refused_before_any_write() {
    for (opener, open) in openers() {
        let (planted, _) = rows();
        let directory = tempfile::tempdir().expect("temporary store directory");
        let path = directory.path().join("flow.sema");
        plant_0_92_store(&path, FlowStoreState::writer(), &planted);
        let before = std::fs::read(&path).expect("store reads");
        let inventory = directory_inventory(&path);
        let refused = open(&path);
        match &refused {
            Some(StoreError::UnrecognizedMemory { reason, .. }) => {
                for table in TABLES {
                    assert!(reason.contains(table), "{opener}: {table} in {reason}");
                }
            }
            other => panic!("{opener}: refused as unrecognized, not {other:?}"),
        }
        assert_eq!(
            std::fs::read(&path).expect("store rereads"),
            before,
            "{opener} wrote nothing"
        );
        assert_eq!(
            directory_inventory(&path),
            inventory,
            "{opener} left no copy or sidecar"
        );
    }
}

/// The writers between 0.86 and 0.92 that are not authored stay refused as
/// other formats, read-only, as do 0.82 to 0.85: only 0.92 is added.
#[test]
fn the_writers_0_82_to_0_85_and_0_87_to_0_91_stay_refused_before_any_write() {
    for subversion in [82, 83, 84, 85, 87, 88, 89, 90, 91] {
        for (opener, open) in openers() {
            let (planted, _) = rows();
            let directory = tempfile::tempdir().expect("temporary store directory");
            let path = directory.path().join("flow.sema");
            plant_0_92_store(&path, version(subversion, 0), &planted);
            let before = std::fs::read(&path).expect("store reads");
            match open(&path) {
                Some(StoreError::OtherMatrixFormat { writer, .. }) => {
                    assert_eq!(writer, Some(version(subversion, 0)));
                }
                other => {
                    panic!("0.{subversion} {opener}: refused as another format, not {other:?}")
                }
            }
            assert_eq!(
                std::fs::read(&path).expect("store rereads"),
                before,
                "0.{subversion} {opener} wrote nothing"
            );
        }
    }
}

/// A store of 0.92 holds families the 0.93 frozen records name, by table.
#[test]
fn the_frozen_records_hold_the_0_92_identities() {
    for (table, label) in LABELS_092 {
        let (_, schema_hash) = FlowStore::identity_before_refusal_shape(table)
            .unwrap_or_else(|| panic!("{table} has a 0.92 identity"));
        assert_eq!(schema_hash, SchemaHash::for_label(label), "{table}");
    }
    assert!(FlowStore::identity_before_refusal_shape("flow_nexus_roles").is_none());
    assert_eq!(
        StoredLaunchOutcome092::schema_hash(),
        SchemaHash::for_label("flow-nexus-launch-outcome-v12")
    );
    assert_eq!(
        StoredLaunchOutcome092::memory_version(),
        sema_engine::MemoryVersion::new(12)
    );
    // Each current family has moved on to the identity after it.
    for (table, label) in CURRENT_LABELS {
        let (_, schema_hash) = FlowStore::identity_before_refusal_shape(table).expect("named");
        assert_ne!(schema_hash, SchemaHash::for_label(label), "{table}");
    }
}

/// Every variant of the 0.92 start rejection becomes the variant of its name,
/// the two refusals in their new shape and the other seventeen as they were.
/// The match has no catch-all: a variant added to either does not compile.
#[test]
fn every_start_rejection_0_92_wrote_becomes_the_rejection_of_its_name() {
    use StartRejection092 as Then;
    use current::StartRejection as Now;
    let everything = vec![
        (
            Then::CompositionRefused(current::CompositionRefusal::InvalidModelName),
            Now::CompositionRefused(current::CompositionRefusal::InvalidModelName),
        ),
        (
            Then::MalformedHarnessFlags(current::HarnessFlagsRefusal::TrailingEscape),
            Now::MalformedHarnessFlags(current::HarnessFlagsRefusal::TrailingEscape),
        ),
        (Then::LaunchRequestConflict, Now::LaunchRequestConflict),
        (
            Then::LaunchPersistenceRefused,
            Now::LaunchPersistenceRefused,
        ),
        (
            Then::NativeLaunchRefused(current::NativeLaunchRefusal {
                native_launch_stage: current::NativeLaunchStage::Spawn,
                native_launch_failure: current::NativeLaunchFailure::NativeSessionMissing,
            }),
            Now::NativeLaunchRefused(current::NativeLaunchRefusal {
                native_launch_stage: current::NativeLaunchStage::Spawn,
                native_launch_failure: current::NativeLaunchFailure::NativeSessionMissing,
            }),
        ),
        (
            Then::BindingRefused(current::BindingRefusal::NotReady),
            Now::BindingRefused(current::BindingRefusal::NotReady),
        ),
        (
            Then::RegistrationRefused(current::RegistrationRefusal::NativeTarget(
                current::NativeTargetRefusal::PaneMismatch,
            )),
            Now::RegistrationRefused(current::RegistrationRefusal::NativeTarget(
                current::NativeTargetRefusal::PaneMismatch,
            )),
        ),
        (
            Then::IntentPersistenceRefused,
            Now::IntentPersistenceRefused,
        ),
        (Then::OriginUnavailable, Now::OriginUnavailable),
        (Then::AddressAwake, Now::AddressAwake),
        (
            Then::ContextRefused(current::ContextRefusal::MetaflowMismatch),
            Now::ContextRefused(current::ContextRefusal::MetaflowMismatch),
        ),
        leave_out_refusal(),
        (
            Then::HarnessSpawnRefused(current::HarnessSpawnRefusal {
                spawn_refusal_cause: current::SpawnRefusalCause::ControlCharacter,
                opened_thread_option: None,
            }),
            Now::HarnessSpawnRefused(current::HarnessSpawnRefusal {
                spawn_refusal_cause: current::SpawnRefusalCause::ControlCharacter,
                opened_thread_option: None,
            }),
        ),
        (
            Then::ModelRefused(current::ModelRefusal::Unconfigured),
            Now::ModelRefused(current::ModelRefusal::Unconfigured),
        ),
        (Then::Undeclared, Now::Undeclared),
        (
            Then::TopicRefused(flow_ethos::Topic("topic".into())),
            Now::TopicRefused(flow_ethos::Topic("topic".into())),
        ),
        tool_catalog_refusal(),
        (Then::ParkedLaunchDropped, Now::ParkedLaunchDropped),
        (Then::StartRequired, Now::StartRequired),
    ];
    assert_eq!(everything.len(), 19);
    let mut named = std::collections::BTreeSet::new();
    for (before, now) in everything {
        let name = match &before {
            Then::CompositionRefused(_) => "CompositionRefused",
            Then::MalformedHarnessFlags(_) => "MalformedHarnessFlags",
            Then::LaunchRequestConflict => "LaunchRequestConflict",
            Then::LaunchPersistenceRefused => "LaunchPersistenceRefused",
            Then::NativeLaunchRefused(_) => "NativeLaunchRefused",
            Then::BindingRefused(_) => "BindingRefused",
            Then::RegistrationRefused(_) => "RegistrationRefused",
            Then::IntentPersistenceRefused => "IntentPersistenceRefused",
            Then::OriginUnavailable => "OriginUnavailable",
            Then::AddressAwake => "AddressAwake",
            Then::ContextRefused(_) => "ContextRefused",
            Then::LeaveOutRefused(_) => "LeaveOutRefused",
            Then::HarnessSpawnRefused(_) => "HarnessSpawnRefused",
            Then::ModelRefused(_) => "ModelRefused",
            Then::Undeclared => "Undeclared",
            Then::TopicRefused(_) => "TopicRefused",
            Then::ToolCatalogRefused(_) => "ToolCatalogRefused",
            Then::ParkedLaunchDropped => "ParkedLaunchDropped",
            Then::StartRequired => "StartRequired",
        };
        assert!(named.insert(name), "{name} is entered twice");
        assert_eq!(Now::from(before), now, "{name}");
    }
}

/// The start rejection keeps its archived width, so that every value that
/// holds neither refusal keeps its bytes and only the two refusals' values
/// move: the sizes of the archived rejection and delivery state are equal
/// in 0.92's declaration and 0.93's.
#[test]
fn the_archived_start_rejection_keeps_its_width() {
    use std::mem::size_of;
    type Before = <StartRejection092 as rkyv::Archive>::Archived;
    type Now = <current::StartRejection as rkyv::Archive>::Archived;
    assert_eq!(size_of::<Before>(), size_of::<Now>());
    type BeforeState = <DeliveryState092 as rkyv::Archive>::Archived;
    type NowState = <current::DeliveryState as rkyv::Archive>::Archived;
    assert_eq!(size_of::<BeforeState>(), size_of::<NowState>());
}

/// The one-variant 0.92 refusals archive one byte wider than the structs that
/// replace them: a value read through the wrong one is not the value.
#[test]
fn a_refusal_read_through_the_wrong_shape_is_not_itself() {
    let (before, now) = tool_catalog_refusal();
    let old_bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&before).expect("0.92 archives");
    let new_bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&now).expect("0.93 archives");
    assert_ne!(old_bytes.as_slice(), new_bytes.as_slice());
    let read = rkyv::from_bytes::<StartRejection092, rkyv::rancor::Error>(&old_bytes)
        .expect("0.92 bytes read as 0.92");
    assert_eq!(read, before);
    assert_eq!(current::StartRejection::from(read), now);
}
