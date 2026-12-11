//! The upgrade of a 0.97 Matrix, tested: the identities it moves, and the
//! crossings written by hand where the pin-move corpus does not reach them.
//! The corpus (tests/unit/pin_move_corpus.rs) crosses a row of every
//! upgraded family it holds, as 0.97 recorded it, to the row 0.98 writes.

use super::*;
use flow_ethos::{Domain, Faculty, OpenEnum as _, Role};
use rkyv::api::high::HighValidator;

/// One row as 0.97 archived it, read as its frozen type, crossed and
/// archived as 0.98 holds it.
pub(crate) fn cross_archived_row<Old>(bytes: &[u8], context: &Context) -> Result<Vec<u8>, Refusal>
where
    Old: Crosses + rkyv::Archive,
    Old::Archived: rkyv::Deserialize<Old, HighDeserializer<rancor::Error>>
        + for<'validation> CheckBytes<HighValidator<'validation, rancor::Error>>,
    Old::Current: for<'serializer> rkyv::Serialize<
            rkyv::api::high::HighSerializer<
                rkyv::util::AlignedVec,
                rkyv::ser::allocator::ArenaHandle<'serializer>,
                rancor::Error,
            >,
        >,
{
    let old = rkyv::from_bytes::<Old, rancor::Error>(bytes)?;
    let current = old.crosses(context)?;
    Ok(rkyv::to_bytes::<rancor::Error>(&current)?.to_vec())
}

fn old_address(topic: &str) -> old_ethos::Address {
    old_ethos::Address {
        aspect: old_ethos::Aspect::Mind,
        topic: old_ethos::Topic(topic.into()),
        model: old_ethos::Model::Sol,
    }
}

fn design_system() -> Faculty {
    Faculty {
        role: Role::Design,
        domain: Domain::System,
    }
}

/// Each family moves once for the faculty key and, if it held minted words,
/// once more for their spelling. The identity it moves to
/// is the one the store names for its table: the upgrade writes what the
/// open recognizes.
#[test]
fn every_upgraded_family_moves_to_the_current_version_and_identity_the_store_names() {
    let identities = upgraded_identities();
    assert_eq!(identities.len(), 51, "the families the upgrade converts");
    for identity in identities {
        let (_, current) = FlowStore::current_flow_family_identity(identity.table)
            .unwrap_or_else(|| panic!("{} has no current identity", identity.table));
        assert!(
            identity.current_hash == current,
            "{} is written under another identity than the store names",
            identity.table
        );
        assert!(
            identity.current_version
                == MemoryVersion::new(
                    u64::from(identity.former_version)
                        + 1
                        + u64::from(
                            super::super::minted_word_upgrade::TABLES.contains(&identity.table)
                        ),
                ),
            "{} does not advance once per format change",
            identity.table
        );
        assert!(
            identity.former_hash != identity.current_hash,
            "{} keeps its identity",
            identity.table
        );
    }
}

/// A hold of an Address becomes the hold of the faculty the directory
/// names, its flow kept.
#[test]
fn a_hold_crosses_to_the_faculty_the_directory_names() {
    let context = Context::from_directory([(old_address("design"), design_system())]);
    let hold = frozen::AddressHold {
        flow_id: ::predecessor_signal_flow::FlowId("flow-h".into()),
        address: old_address("design"),
        metaflow_option: None,
    };
    let crossed = hold.crosses(&context).expect("a held address crosses");
    assert_eq!(crossed.faculty, design_system());
    assert_eq!(crossed.flow_id.0, "flow-h");
}

/// A row whose Address no faculty held is dropped, not carried and not
/// a refusal of the upgrade.
#[test]
fn a_hold_of_an_address_no_faculty_held_drops_its_row() {
    let context = Context::from_directory([(old_address("design"), design_system())]);
    let hold = frozen::AddressHold {
        flow_id: ::predecessor_signal_flow::FlowId("flow-h".into()),
        address: old_address("elsewhere"),
        metaflow_option: None,
    };
    let refusal = hold.crosses(&context).expect_err("no faculty held it");
    assert!(refusal.drops_the_row());
}

// ---- the crossings written by hand, where the pin-move corpus does not
// reach: every row of the corpus names a faculty the directory holds, and
// its every flow ran as one ----

use ::predecessor_signal_flow as old_signal;

fn old_at(aspect: old_ethos::Aspect, topic: &str, model: old_ethos::Model) -> old_ethos::Address {
    old_ethos::Address {
        aspect,
        topic: old_ethos::Topic(topic.into()),
        model,
    }
}

fn faculty_of(role: Role, domain: &str) -> Faculty {
    Faculty {
        role,
        domain: Domain::named(domain, ()).expect("a domain word"),
    }
}

/// The variant a value's Debug text begins with.
fn variant_name(value: &impl std::fmt::Debug) -> String {
    format!("{value:?}")
        .chars()
        .take_while(|letter| letter.is_ascii_alphanumeric() || *letter == '_')
        .collect()
}

/// A sender is attribution, not what its row is about: one whose Address no
/// faculty held reads as unknown and its row stays; the senders that were
/// no Address stay as they were.
#[test]
fn a_sender_no_faculty_held_reads_as_unknown_and_its_row_stays() {
    let context = Context::from_directory([(old_address("design"), design_system())]);
    for (old, current) in [
        (
            old_ethos::SentBy::Sender(old_address("design")),
            flow_ethos::SentBy::Sender(design_system()),
        ),
        (
            old_ethos::SentBy::Sender(old_address("elsewhere")),
            flow_ethos::SentBy::Unknown,
        ),
        (old_ethos::SentBy::Unknown, flow_ethos::SentBy::Unknown),
        (old_ethos::SentBy::Flow, flow_ethos::SentBy::Flow),
        (old_ethos::SentBy::Unbound, flow_ethos::SentBy::Unbound),
    ] {
        assert_eq!(old.crosses(&context), Ok(current), "{old:?}");
    }
}

/// The aspects the Nexus configuration named become every faculty whose
/// Address had one of them, once each, in the directory's order; an aspect
/// no faculty had adds none.
#[test]
fn the_aspects_of_the_nexus_become_their_faculties_once_in_directory_order() {
    use old_ethos::{Aspect, Model};
    let code = faculty_of(Role::Code, "gardening");
    let operation = faculty_of(Role::Operation, "System");
    let context = Context::from_directory([
        (old_at(Aspect::Mind, "garden", Model::Sol), code.clone()),
        (
            old_at(Aspect::Psyche, "design", Model::Fable),
            design_system(),
        ),
        (old_at(Aspect::Mind, "garden", Model::Opus), code.clone()),
        (old_at(Aspect::Field, "run", Model::Luna), operation.clone()),
    ]);
    let crossed = old_ethos::MetaAspects(vec![Aspect::Psyche, Aspect::Mind])
        .crosses(&context)
        .expect("aspects cross");
    assert_eq!(crossed.0, vec![code, design_system()]);
    let context = Context::from_directory([(old_address("design"), design_system())]);
    let crossed = old_ethos::MetaAspects(vec![Aspect::Field])
        .crosses(&context)
        .expect("aspects cross");
    assert!(
        crossed.0.is_empty(),
        "no faculty had the aspect: {crossed:?}"
    );
}

/// A caller's identity names the faculty its flow ran as; a caller whose
/// flow no row of the Matrix names drops its row.
#[test]
fn a_caller_of_a_flow_no_row_names_drops_its_row() {
    let mut context = Context::from_directory([(old_address("design"), design_system())]);
    context.remember_flow("flow-known", design_system());
    let caller = |flow: &str| old_signal::CallerIdentity {
        flow_id: old_ethos::FlowId(flow.into()),
        aspect: old_ethos::Aspect::Psyche,
        model_name: old_ethos::ModelName("opus".into()),
    };
    let known = caller("flow-known")
        .crosses(&context)
        .expect("a known flow crosses");
    assert_eq!(known.faculty, design_system());
    assert_eq!(known.flow_id.0, "flow-known");
    assert_eq!(known.model_name.0, "opus");
    let refusal = caller("flow-gone")
        .crosses(&context)
        .expect_err("no row names the flow");
    assert_eq!(refusal, Refusal::UnknownFlow("flow-gone".into()));
    assert!(refusal.drops_the_row());
}

/// The last turn end of an Address, held under `address/…`, is held under
/// its faculty's key; the last of a harness keeps the harness's key. A turn
/// end of an Address no faculty held drops its row.
#[test]
fn a_turn_end_held_under_an_address_is_held_under_its_faculty() {
    use crate::store::turn_end::KeysFacultyTurnEnd as _;
    let context = Context::from_directory([(old_address("design"), design_system())]);
    let turn_end = |address: old_ethos::Address| old_signal::TurnEnd {
        address,
        harness_kind: old_ethos::HarnessKind::Claude,
        flow_id: old_ethos::FlowId("flow-t".into()),
        observed_at: old_signal::ObservedAt(5),
    };
    let held = |key: &str, address: old_ethos::Address| frozen::TurnEndRecord {
        turn_end_key: frozen::TurnEndKey(key.into()),
        turn_end: turn_end(address),
    };
    let by_address = held("address/Mind:design:Sol", old_address("design"))
        .crosses(&context)
        .expect("a mapped turn end crosses");
    assert_eq!(by_address.turn_end_key.0, design_system().turn_end_key());
    assert_eq!(by_address.turn_end.faculty, design_system());
    assert_eq!(by_address.turn_end.flow_id.0, "flow-t");
    assert_eq!(by_address.turn_end.observed_at.0, 5);
    let by_harness = held("harness/claude", old_address("design"))
        .crosses(&context)
        .expect("a harness's turn end crosses");
    assert_eq!(by_harness.turn_end_key.0, "harness/claude");
    let refusal = held("address/Mind:elsewhere:Sol", old_address("elsewhere"))
        .crosses(&context)
        .expect_err("no faculty held the address");
    assert!(refusal.drops_the_row());
}

/// The name a refusal is read by at 0.98: its own, but for the refusals 0.98
/// took away: a refused topic, and an answer to the wrong kind of request,
/// which 0.98, tracking no request's kind, refuses as unresolved.
fn read_as(name: &str) -> &str {
    match name {
        "TopicRefused" | "WrongAnswer" => "Unresolved",
        other => other,
    }
}

/// Every refusal 0.98 renumbered, as 0.97 stored it, crosses to the refusal
/// of the name it had; read unconverted, every one after the refusal 0.98
/// took away names another refusal or does not read, which is why its
/// family is upgraded and not read as it stands.
fn crosses_by_name<Old, Current>(refusals: Vec<Old>, context: &Context)
where
    Old: Crosses<Current = Current>
        + std::fmt::Debug
        + for<'serializer> rkyv::Serialize<
            rkyv::api::high::HighSerializer<
                rkyv::util::AlignedVec,
                rkyv::ser::allocator::ArenaHandle<'serializer>,
                rancor::Error,
            >,
        >,
    Current: std::fmt::Debug + rkyv::Archive,
    Current::Archived: rkyv::Deserialize<Current, HighDeserializer<rancor::Error>>
        + for<'validation> CheckBytes<HighValidator<'validation, rancor::Error>>,
{
    let mut after_the_removed = false;
    let mut renumbered = 0;
    for old in refusals {
        let name = variant_name(&old);
        let crossed = old.crosses(context).expect("a refusal crosses");
        assert_eq!(
            variant_name(&crossed),
            read_as(&name),
            "{old:?} crosses by its name"
        );
        if after_the_removed {
            let bytes = rkyv::to_bytes::<rancor::Error>(&old).expect("a refusal archives");
            let unconverted = rkyv::from_bytes::<Current, rancor::Error>(&bytes);
            assert!(
                unconverted
                    .as_ref()
                    .map_or(true, |misread| variant_name(misread) != name),
                "{name} reads unconverted as itself: {unconverted:?}"
            );
            renumbered += 1;
        }
        after_the_removed |= name == "TopicRefused";
    }
    assert!(renumbered >= 4, "the refusals after the one 0.98 took away");
}

/// The Send tool's refusal, stored in a send call's outcome: 0.98 took
/// TopicRefused away, and every refusal after it moved one place.
#[test]
fn every_send_tool_refusal_crosses_by_its_name() {
    use frozen::send_tool::{SendRefusal, Target, WrongAnswer_Data};
    let context = Context::from_directory([(old_address("design"), design_system())]);
    crosses_by_name::<SendRefusal, crate::generated::send_tool::SendRefusal>(
        vec![
            SendRefusal::UnknownTool,
            SendRefusal::Malformed,
            SendRefusal::ThreadUnowned,
            SendRefusal::FlowEnded,
            SendRefusal::NotAwake,
            SendRefusal::KeyReused,
            SendRefusal::UnknownRecipient(Target(old_address("design"))),
            SendRefusal::Held,
            SendRefusal::Oversized(old_signal::SendPayloadSize {
                actual_bytes: old_signal::ActualBytes(9),
                maximum_bytes: old_signal::MaximumBytes(8),
            }),
            SendRefusal::Store,
            SendRefusal::TopicRefused(old_ethos::Topic("design".into())),
            SendRefusal::Unresolved,
            SendRefusal::RequestIdSpaceFull,
            SendRefusal::RequestIdDrawsCollided,
            SendRefusal::WrongAnswer(WrongAnswer_Data {
                request_id: old_ethos::RequestId("r1".into()),
                request_kind: old_signal::RequestKind::Task,
            }),
        ],
        &context,
    );
}

/// The Nexus's refusal, stored in a send outcome and a failed delivery: 0.98
/// took TopicRefused away, and every refusal after it moved one place.
#[test]
fn every_nexus_refusal_crosses_by_its_name() {
    use old_signal::Refusal;
    let context = Context::from_directory([(old_address("design"), design_system())]);
    let lock = old_ethos::Lock {
        first_address: old_address("design"),
        second_address: old_address("design"),
        until: old_ethos::Until(9),
    };
    let process = old_ethos::Process {
        pid: old_ethos::Pid(7),
        started: old_ethos::Started(8),
    };
    crosses_by_name::<Refusal, signal_flow::Refusal>(
        vec![
            Refusal::Locked,
            Refusal::Held(lock.clone()),
            Refusal::Awake(old_ethos::FlowId("flow-a".into())),
            Refusal::Asleep,
            Refusal::Lapsed,
            Refusal::Unknown(old_signal::Unknown_Data::Lock(lock)),
            Refusal::NotConfigured,
            Refusal::NotMessage,
            Refusal::Taken(old_address("design")),
            Refusal::Unidentified(old_signal::SeatEvidence {
                seat_pane_option: None,
                pane_label_option: None,
                native_session_id_option: None,
                observed_at: old_signal::ObservedAt(3),
                process: process.clone(),
            }),
            Refusal::Store("store".into()),
            Refusal::NotSendServer(process),
            Refusal::Oversized(old_signal::SendPayloadSize {
                actual_bytes: old_signal::ActualBytes(9),
                maximum_bytes: old_signal::MaximumBytes(8),
            }),
            Refusal::Direct("direct".into()),
            Refusal::TopicRefused(old_ethos::Topic("design".into())),
            Refusal::Unresolved,
            Refusal::RequestIdSpaceFull,
            Refusal::RequestIdDrawsCollided,
            Refusal::MinutesRefused(old_signal::MinutesRefusal::Zero),
            Refusal::PermaflowHeld(old_address("design")),
            Refusal::HeldElsewhere(old_address("design")),
            Refusal::WrongAnswer(old_signal::Refusal_WrongAnswer_Data {
                request_id: old_ethos::RequestId("r1".into()),
                request_kind: old_signal::RequestKind::Task,
            }),
        ],
        &context,
    );
}

// ---- request tracking leaves 0.98 ----

/// Every request 0.97 held, as 0.98 holds it: a Task is its text alone, its
/// minutes dropped; every other request is as it was. A request crosses so
/// wherever a message holds it, a queued entry's among them.
#[test]
fn a_task_crosses_to_its_text_and_every_other_request_as_it_was() {
    let context = Context::from_directory([(old_address("design"), design_system())]);
    let request_id = || old_ethos::RequestId("r1".into());
    let current_id = || flow_ethos::RequestId("r1".into());
    let requests = [
        (
            old_ethos::Request::Order("do".into()),
            flow_ethos::Request::Order("do".into()),
        ),
        (
            old_ethos::Request::Question("why".into()),
            flow_ethos::Request::Question("why".into()),
        ),
        (
            old_ethos::Request::Living(old_ethos::Living_Data {
                context: old_ethos::Context("the drain".into()),
                verbatim: old_ethos::Verbatim("fix it".into()),
            }),
            flow_ethos::Request::Living(flow_ethos::Living_Data {
                context: flow_ethos::Context("the drain".into()),
                verbatim: flow_ethos::Verbatim("fix it".into()),
            }),
        ),
        (
            old_ethos::Request::Result(old_ethos::ResultPayload::Answered(
                old_ethos::ResultPayload_Answered_Data {
                    delivery_id: old_ethos::DeliveryId(4),
                    request_id: request_id(),
                    string: "done".into(),
                },
            )),
            flow_ethos::Request::Result(flow_ethos::ResultPayload::Answered(
                flow_ethos::ResultPayload_Answered_Data {
                    delivery_id: flow_ethos::DeliveryId(4),
                    request_id: current_id(),
                    string: "done".into(),
                },
            )),
        ),
        (
            old_ethos::Request::Notice("note".into()),
            flow_ethos::Request::Notice("note".into()),
        ),
        (
            old_ethos::Request::Task(old_ethos::AnswerableTask {
                minutes: old_ethos::Minutes(30),
                string: "task".into(),
            }),
            flow_ethos::Request::Task("task".into()),
        ),
        (
            old_ethos::Request::Done(old_ethos::DonePayload::Historical(
                old_ethos::Historical_Data {
                    delivery_id: old_ethos::DeliveryId(5),
                    string: "closed".into(),
                },
            )),
            flow_ethos::Request::Done(flow_ethos::DonePayload::Historical(
                flow_ethos::Historical_Data {
                    delivery_id: flow_ethos::DeliveryId(5),
                    string: "closed".into(),
                },
            )),
        ),
        (
            old_ethos::Request::Reminder(old_ethos::Reminder_Data {
                request_id: request_id(),
                string: "remember".into(),
            }),
            flow_ethos::Request::Reminder(flow_ethos::Reminder_Data {
                request_id: current_id(),
                string: "remember".into(),
            }),
        ),
    ];
    for (old, current) in requests {
        assert_eq!(old.crosses(&context), Ok(current.clone()), "{old:?}");
        let entry = old_ethos::QueueEntry {
            delivery_id: old_ethos::DeliveryId(9),
            request_id: request_id(),
            sent_by: old_ethos::SentBy::Sender(old_address("design")),
            delivery: old_ethos::Delivery::Wake,
            message: old_ethos::Message::MiddleAbrupt(old),
        };
        assert_eq!(
            entry.crosses(&context),
            Ok(flow_ethos::QueueEntry {
                delivery_id: flow_ethos::DeliveryId(9),
                request_id: current_id(),
                sent_by: flow_ethos::SentBy::Sender(design_system()),
                delivery: flow_ethos::Delivery::Wake,
                message: flow_ethos::Message::MiddleAbrupt(current),
            }),
            "{entry:?}"
        );
    }
}

/// A request id keeps its binding, by which an answer reaches its asker,
/// whatever state 0.97 held it in; the state is dropped.
#[test]
fn a_request_id_keeps_its_binding_and_drops_its_state() {
    use crate::generated::memory as current;
    let context = Context::default();
    for closure in [
        frozen::RequestClosure::Open,
        frozen::RequestClosure::Answered(old_signal::DeliveryId(3)),
        frozen::RequestClosure::Kept,
        frozen::RequestClosure::Cancelled,
        frozen::RequestClosure::Closed,
        frozen::RequestClosure::Unsent,
    ] {
        for (binding, kept) in [
            (
                frozen::RequestBinding::Delivered(old_signal::DeliveryId(7)),
                current::RequestBinding::Delivered(signal_flow::DeliveryId(7)),
            ),
            (
                frozen::RequestBinding::Scheduled,
                current::RequestBinding::Scheduled,
            ),
        ] {
            let old = frozen::RequestIdBinding {
                request_id: old_signal::RequestId("ab12".into()),
                request_binding: binding,
                request_closure: closure.clone(),
            };
            assert_eq!(
                old.crosses(&context),
                Ok(current::RequestIdBinding {
                    request_id: signal_flow::RequestId("ab12".into()),
                    request_binding: kept,
                }),
                "{old:?}"
            );
        }
    }
}

/// The families the upgrade retires are the ones the store names as
/// retired, each under the identity 0.97 gave it, and none is a family 0.98
/// writes.
#[test]
fn the_retired_families_are_the_ones_the_store_names_retired() {
    use super::super::retired_families::NamesRetiredRequestTrackingFamilies as _;
    let mut upgraded: Vec<&str> = retired_tables();
    let mut named = FlowStore::retired_request_tracking_tables();
    upgraded.sort_unstable();
    named.sort_unstable();
    assert_eq!(upgraded, named);
    for table in named {
        let identity = FlowStore::retired_request_tracking_identity(table)
            .unwrap_or_else(|| panic!("{table} has a retired identity"));
        assert_eq!(
            FlowStore::current_flow_family_identity(table),
            Some(identity),
            "{table} is recognized under its retired identity"
        );
        assert!(
            !super::super::RUNNING_TABLES.contains(&table)
                && !super::super::CONFIGURATION_ONLY_TABLES.contains(&table),
            "{table} is no family 0.98 writes"
        );
    }
}

/// The row key of a 0.97 row the fixture below writes.
impl EngineRecord for frozen::RequestIdBinding {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.request_id.0.clone())
    }
}

impl EngineRecord for frozen::StoredMetaDefaultMinutesConfiguration {
    fn record_key(&self) -> RecordKey {
        RecordKey::new("value")
    }
}

impl EngineRecord for frozen::StoredMetaTaskReminderConfiguration {
    fn record_key(&self) -> RecordKey {
        RecordKey::new("value")
    }
}

/// A Matrix as a 0.97 writer left it, written family by family: its state,
/// its request ids, and the two retired configuration families, each with
/// rows.
struct FormerMatrix {
    directory: tempfile::TempDir,
}

impl FormerMatrix {
    fn path(&self) -> std::path::PathBuf {
        self.directory.path().join("flow.sema")
    }

    fn written() -> Self {
        use super::super::writer_version::VersionsState as _;
        use crate::generated::memory::{Major, NextFlowNumber, NexusVersion, Revision, Subversion};
        let matrix = Self {
            directory: tempfile::tempdir().expect("a temporary Matrix directory"),
        };
        let mut engine = Engine::open(EngineOpen::new(
            matrix.path(),
            SchemaVersion::new(FLOW_SCHEMA_VERSION),
        ))
        .expect("the Matrix opens");
        let state = engine
            .register_table(FlowStoreState::descriptor())
            .expect("the state registers");
        engine
            .assert(sema_engine::Assertion::new(
                state,
                FlowStoreState {
                    next_flow_number: NextFlowNumber(3),
                    nexus_version: NexusVersion {
                        major: Major(0),
                        subversion: Subversion(97),
                        revision: Revision(1),
                    },
                },
            ))
            .expect("the state is written");
        let request_ids = engine
            .register_table(TableDescriptor::<frozen::RequestIdBinding>::new(
                TableName::new("flow_nexus_request_ids"),
                FamilyName::new("flow-nexus-request-id"),
                <frozen::RequestIdBinding as MemoryDefinition>::schema_hash(),
            ))
            .expect("the request ids register as 0.97 gave them");
        for (id, binding, closure) in [
            (
                "ab12",
                frozen::RequestBinding::Delivered(old_signal::DeliveryId(7)),
                frozen::RequestClosure::Answered(old_signal::DeliveryId(8)),
            ),
            (
                "cd34",
                frozen::RequestBinding::Scheduled,
                frozen::RequestClosure::Open,
            ),
        ] {
            engine
                .assert(sema_engine::Assertion::new(
                    request_ids,
                    frozen::RequestIdBinding {
                        request_id: old_signal::RequestId(id.into()),
                        request_binding: binding,
                        request_closure: closure,
                    },
                ))
                .expect("a request id is written");
        }
        let retired = |table: &'static str| {
            use super::super::retired_families::NamesRetiredRequestTrackingFamilies as _;
            let (family, schema_hash) =
                FlowStore::retired_request_tracking_identity(table).expect("a retired family");
            (TableName::new(table), FamilyName::new(family), schema_hash)
        };
        let (table, family, schema_hash) = retired("flow_nexus_meta_default_minutes_configuration");
        let minutes = engine
            .register_table(TableDescriptor::<
                frozen::StoredMetaDefaultMinutesConfiguration,
            >::new(table, family, schema_hash))
            .expect("the default minutes register");
        engine
            .assert(sema_engine::Assertion::new(
                minutes,
                frozen::StoredMetaDefaultMinutesConfiguration {
                    minutes: old_ethos::Minutes(30),
                },
            ))
            .expect("the default minutes are written");
        let (table, family, schema_hash) = retired("flow_nexus_meta_task_reminder_configuration");
        let reminder_text = engine
            .register_table(
                TableDescriptor::<frozen::StoredMetaTaskReminderConfiguration>::new(
                    table,
                    family,
                    schema_hash,
                ),
            )
            .expect("the reminder text registers");
        engine
            .assert(sema_engine::Assertion::new(
                reminder_text,
                frozen::StoredMetaTaskReminderConfiguration {
                    task_reminder_text: ::predecessor_meta_signal_flow::TaskReminderText(
                        "remind".into(),
                    ),
                },
            ))
            .expect("the reminder text is written");
        matrix
    }
}

/// A Matrix 0.97 left is upgraded in one commit: its request ids carried
/// under the identity 0.98 gives them, each keeping its binding, and the
/// retired families' rows dropped, each family left registered, empty,
/// under its 0.97 identity. The Matrix is stamped 0.98, so a second open
/// upgrades nothing.
#[test]
fn a_0_97_matrix_carries_its_request_ids_and_drops_its_retired_families() {
    use super::super::writer_version::{ReadsStampedWriter as _, VersionsState as _};
    use crate::generated::memory as current;
    let matrix = FormerMatrix::written();
    let report = FlowStore::upgrade_before_faculty_key(&matrix.path())
        .expect("the upgrade commits")
        .expect("a 0.97 Matrix is upgraded");
    assert_eq!(report.carried, vec![("flow_nexus_request_ids", 2)]);
    assert!(report.dropped.is_empty(), "{:?}", report.dropped);
    assert_eq!(
        report.retired,
        vec![
            ("flow_nexus_meta_default_minutes_configuration", 1),
            ("flow_nexus_meta_task_reminder_configuration", 1),
        ]
    );
    let mut engine = Engine::open(EngineOpen::new(
        matrix.path(),
        SchemaVersion::new(FLOW_SCHEMA_VERSION),
    ))
    .expect("the upgraded Matrix opens");
    let (family, schema_hash) = FlowStore::current_flow_family_identity("flow_nexus_request_ids")
        .expect("the request ids have an identity");
    let request_ids = engine
        .register_table(TableDescriptor::<current::RequestIdBinding>::new(
            TableName::new("flow_nexus_request_ids"),
            FamilyName::new(family),
            schema_hash,
        ))
        .expect("the request ids are held under the identity 0.98 gives them");
    let mut held = engine
        .match_records(QueryPlan::all(request_ids))
        .expect("the request ids read")
        .records()
        .to_vec();
    held.sort_by(|left, right| left.request_id.0.cmp(&right.request_id.0));
    assert_eq!(
        held,
        vec![
            current::RequestIdBinding {
                request_id: signal_flow::RequestId("ab12".into()),
                request_binding: current::RequestBinding::Delivered(signal_flow::DeliveryId(7)),
            },
            current::RequestIdBinding {
                request_id: signal_flow::RequestId("cd34".into()),
                request_binding: current::RequestBinding::Scheduled,
            },
        ]
    );
    {
        use super::super::retired_families::NamesRetiredRequestTrackingFamilies as _;
        let (family, schema_hash) = FlowStore::retired_request_tracking_identity(
            "flow_nexus_meta_default_minutes_configuration",
        )
        .expect("a retired family");
        let minutes = engine
            .register_table(TableDescriptor::<
                frozen::StoredMetaDefaultMinutesConfiguration,
            >::new(
                TableName::new("flow_nexus_meta_default_minutes_configuration"),
                FamilyName::new(family),
                schema_hash,
            ))
            .expect("the retired family keeps its 0.97 identity");
        assert!(
            engine
                .match_records(QueryPlan::all(minutes))
                .expect("the retired family reads")
                .records()
                .is_empty(),
            "the retired family is empty"
        );
    }
    drop(engine);
    let writer = FlowStore::stamped_writer(&matrix.path())
        .expect("the stamp reads")
        .expect("the Matrix is stamped");
    assert_eq!(writer, FlowStoreState::writer());
    assert_eq!(
        FlowStore::upgrade_before_faculty_key(&matrix.path()).expect("a 0.98 Matrix opens"),
        None,
        "a Matrix 0.98 stamped is not upgraded again"
    );
}

/// A store of this format that holds the retired families, empty, under
/// the identities 0.97 gave them, as the upgrade leaves one, is recognized
/// and opens.
#[test]
fn a_store_that_keeps_the_retired_families_is_recognized() {
    use super::super::retired_families::NamesRetiredRequestTrackingFamilies as _;
    use super::super::{ConfigurationOnlyStore, ConfiguresOnlyStore as _};
    let directory = tempfile::tempdir().expect("a temporary store directory");
    let path = directory.path().join("flow.sema");
    drop(ConfigurationOnlyStore::open(&path).expect("a fresh store opens"));
    {
        let mut engine = Engine::open(EngineOpen::new(
            &path,
            SchemaVersion::new(FLOW_SCHEMA_VERSION),
        ))
        .expect("the store opens");
        for table in FlowStore::retired_request_tracking_tables() {
            let (family, schema_hash) =
                FlowStore::retired_request_tracking_identity(table).expect("a retired family");
            engine
                .register_table(TableDescriptor::<frozen::Predecessor>::new(
                    TableName::new(table),
                    FamilyName::new(family),
                    schema_hash,
                ))
                .expect("the retired family registers");
        }
    }
    drop(
        ConfigurationOnlyStore::open(&path).expect("the store keeping the retired families opens"),
    );
}
