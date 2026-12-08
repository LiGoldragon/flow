//! The ordered-replacement family's schema label as 0.56.x wrote it (v1),
//! which the recognition of a store still names, and the round trip of the
//! current format.

/// The ordered-replacement family's schema label until a Refresh recorded
/// its caller.
pub(crate) const ORDERED_REPLACEMENT_SCHEMA_V1: &str = "flow-nexus-ordered-replacement-v1";

#[cfg(test)]
mod tests {
    use super::super::ordered_replacement::{
        DescribesOrderedReplacementTable as _, OrderedReplacement, ReplacementOrder,
    };
    use super::super::successor::{
        DescribesSuccessorIntentTable as _, SuccessionCause, SuccessorIntent,
    };
    use crate::generated::memory::{Predecessor, RefreshCaller};
    use sema_engine::{Assertion, Engine, EngineOpen, QueryPlan, SchemaVersion};
    use signal_flow::{Address, LaunchRequestId};

    fn address(topic: &str) -> Address {
        Address {
            aspect: signal_flow::Aspect::Mind,
            topic: flow_ethos::Topic(topic.into()),
            model: signal_flow::Model::Sol,
        }
    }

    /// A record of the current format keeps its caller in every layout the
    /// family can hold: queued Refresh and the succession it causes, each
    /// caller kind, written and read back whole.
    #[test]
    fn a_current_refresh_and_its_succession_read_back_with_each_caller_kind() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("refresh-callers-current.sema");
        let callers = [
            RefreshCaller::AddressFlow(signal_flow::FlowId("flow-own".into())),
            RefreshCaller::Elsewhere(signal_flow::Origin::Unbound),
            RefreshCaller::Elsewhere(signal_flow::Origin::Flow(signal_flow::FlowOrigin {
                flow_id: signal_flow::FlowId("flow-other".into()),
                session_id: signal_flow::SessionId("session-other".into()),
            })),
        ];
        let orders: Vec<OrderedReplacement> = callers
            .iter()
            .enumerate()
            .map(|(index, caller)| OrderedReplacement {
                address: address(&format!("order{index}")),
                predecessor: Predecessor(format!("flow-{index}")),
                replacement_order: ReplacementOrder::Refresh(caller.clone()),
            })
            .collect();
        let intents: Vec<SuccessorIntent> = callers
            .iter()
            .enumerate()
            .map(|(index, caller)| SuccessorIntent {
                address: address(&format!("intent{index}")),
                predecessor: Predecessor(format!("flow-{index}")),
                succession_cause: SuccessionCause::Ordered(caller.clone()),
                launch_request_id: LaunchRequestId(format!("launch-{index}")),
            })
            .collect();
        {
            let mut engine = Engine::open(EngineOpen::new(&path, SchemaVersion::new(1))).unwrap();
            let order_table = engine
                .register_table(OrderedReplacement::descriptor())
                .unwrap();
            let intent_table = engine
                .register_table(SuccessorIntent::descriptor())
                .unwrap();
            for order in &orders {
                engine
                    .assert(Assertion::new(order_table, order.clone()))
                    .unwrap();
            }
            for intent in &intents {
                engine
                    .assert(Assertion::new(intent_table, intent.clone()))
                    .unwrap();
            }
        }
        let mut engine = Engine::open(EngineOpen::new(&path, SchemaVersion::new(1))).unwrap();
        let order_table = engine
            .register_table(OrderedReplacement::descriptor())
            .unwrap();
        let intent_table = engine
            .register_table(SuccessorIntent::descriptor())
            .unwrap();
        let mut read_orders = engine
            .match_records(QueryPlan::all(order_table))
            .unwrap()
            .records()
            .to_vec();
        read_orders.sort_by(|left, right| left.address.topic.0.cmp(&right.address.topic.0));
        let mut read_intents = engine
            .match_records(QueryPlan::all(intent_table))
            .unwrap()
            .records()
            .to_vec();
        read_intents.sort_by(|left, right| left.address.topic.0.cmp(&right.address.topic.0));
        assert_eq!(read_orders, orders);
        assert_eq!(read_intents, intents);
    }

    // The refusals the refresh-caller upgrade asserted through the real
    // openers, bound now to the guard that runs before any writable open:
    // a store this format wrote that still holds the ordered replacements
    // as v1, or the successor intents as v3 or v4, is refused by every real
    // opener, twice, before any write: its bytes and a staged-copy sentinel
    // beside it stay as they were. Nothing upgrades either family.

    use super::super::StoreError;
    use super::super::archived_layouts::{
        DescribesArchivedTable as _, OrderedReplacementV1, ReplacementOrderV1, SuccessionCauseV3,
        SuccessionCauseV4, SuccessorIntentV3, SuccessorIntentV4,
    };

    fn order_v1(topic: &str, flow: &str, order: ReplacementOrderV1) -> OrderedReplacementV1 {
        OrderedReplacementV1 {
            address: address(topic),
            predecessor: Predecessor(flow.into()),
            replacement_order: order,
        }
    }

    /// The identity the earlier successor-intent family stands under.
    #[derive(Debug, Clone, Copy)]
    enum EarlierIntents {
        V3,
        V4,
    }

    /// A store holding the ordered replacements as v1 and the successor
    /// intents under an earlier identity, rows as written then.
    fn store_before(
        path: &std::path::Path,
        orders: &[OrderedReplacementV1],
        intents: &[(&str, &str, &str)],
        earlier: EarlierIntents,
    ) {
        let mut engine = Engine::open(EngineOpen::new(path, SchemaVersion::new(1))).unwrap();
        let order_table = engine
            .register_table(OrderedReplacementV1::descriptor())
            .unwrap();
        for order in orders {
            engine
                .assert(Assertion::new(order_table, order.clone()))
                .unwrap();
        }
        match earlier {
            EarlierIntents::V3 => {
                let table = engine
                    .register_table(SuccessorIntentV3::descriptor())
                    .unwrap();
                for (topic, flow, request) in intents {
                    engine
                        .assert(Assertion::new(
                            table,
                            SuccessorIntentV3 {
                                address: address(topic),
                                predecessor: Predecessor((*flow).into()),
                                succession_cause: SuccessionCauseV3::Ordered,
                                launch_request_id: LaunchRequestId((*request).into()),
                            },
                        ))
                        .unwrap();
                }
            }
            EarlierIntents::V4 => {
                let table = engine
                    .register_table(SuccessorIntentV4::descriptor())
                    .unwrap();
                for (topic, flow, request) in intents {
                    engine
                        .assert(Assertion::new(
                            table,
                            SuccessorIntentV4 {
                                address: address(topic),
                                predecessor: Predecessor((*flow).into()),
                                succession_cause: SuccessionCauseV4::Ordered,
                                launch_request_id: LaunchRequestId((*request).into()),
                            },
                        ))
                        .unwrap();
                }
            }
        }
    }

    /// Carries the earlier registrations and their archived rows into a
    /// complete Flow store this format wrote, running no open of it.
    fn graft_predecessor_families(source: &std::path::Path, target: &std::path::Path) {
        use redb::{ReadableDatabase as _, ReadableTable as _};
        let source = redb::ReadOnlyDatabase::open(source).unwrap();
        let read = source.begin_read().unwrap();
        let catalog = read.open_table(super::super::SEMA_CATALOG_TABLE).unwrap();
        let target = redb::Database::open(target).unwrap();
        let write = target.begin_write().unwrap();
        for name in [
            super::super::ordered_replacement::ORDERED_REPLACEMENT_TABLE_NAME.as_str(),
            super::super::successor::SUCCESSOR_INTENT_TABLE_NAME.as_str(),
        ] {
            let registration = catalog.get(name).unwrap().unwrap();
            write
                .open_table(super::super::SEMA_CATALOG_TABLE)
                .unwrap()
                .insert(name, registration.value())
                .unwrap();
            let definition = redb::TableDefinition::<String, &[u8]>::new(name);
            write.delete_table(definition).unwrap();
            let source_rows = match read.open_table(definition) {
                Ok(rows) => rows,
                Err(redb::TableError::TableDoesNotExist(_)) => continue,
                Err(error) => panic!("cannot read predecessor family: {error}"),
            };
            let mut target_rows = write.open_table(definition).unwrap();
            for row in source_rows.iter().unwrap() {
                let (key, bytes) = row.unwrap();
                target_rows.insert(key.value(), bytes.value()).unwrap();
            }
        }
        write.commit().unwrap();
    }

    type FlowMemoryOpener = fn(&std::path::Path) -> Result<(), StoreError>;

    fn real_openers() -> [(&'static str, FlowMemoryOpener); 3] {
        use super::super::FlowStore;
        use super::super::{ConfigurationOnlyStore, ConfiguresOnlyStore as _, OpensFlowStore as _};
        [
            ("open_configured", |path| {
                FlowStore::open_configured(path).map(drop)
            }),
            ("open_configured_in_place", |path| {
                FlowStore::open_configured_in_place(path).map(drop)
            }),
            ("ConfigurationOnlyStore::open", |path| {
                ConfigurationOnlyStore::open(path).map(drop)
            }),
        ]
    }

    /// Each real opener refuses the store as unrecognized, naming both
    /// earlier families, twice, and the store's bytes and the sentinel stay
    /// as they were after each refusal.
    fn assert_refused_before_any_write(path: &std::path::Path, case: &str) {
        use super::super::staged_open::{StagedOpen, StagesOpen as _};
        let sentinel = path.with_file_name(format!(
            "{}guard-sentinel",
            StagedOpen::copy_prefix(path).unwrap()
        ));
        std::fs::write(&sentinel, b"the guard precedes staging cleanup").unwrap();
        let before = std::fs::read(path).unwrap();
        for (opener, open) in real_openers() {
            for _ in 0..2 {
                match open(path) {
                    Err(StoreError::UnrecognizedMemory { reason, .. })
                        if reason.contains(
                            super::super::ordered_replacement::ORDERED_REPLACEMENT_TABLE_NAME
                                .as_str(),
                        ) && reason.contains(
                            super::super::successor::SUCCESSOR_INTENT_TABLE_NAME.as_str(),
                        ) => {}
                    other => panic!("{case}: {opener} refuses before writing, not {other:?}"),
                }
                assert_eq!(
                    std::fs::read(path).unwrap(),
                    before,
                    "{case}: {opener} leaves every registration, row and marker byte for byte"
                );
                assert_eq!(
                    std::fs::read(&sentinel).unwrap(),
                    b"the guard precedes staging cleanup",
                    "{case}: {opener} cleans no staged copy"
                );
            }
        }
    }

    /// Queued v1 refreshes, an Ordered succession with no caller, and both:
    /// the store holding them is refused before any write, whichever
    /// earlier identity its successor intents stand under.
    #[test]
    fn real_openers_refuse_every_historical_refresh_before_any_write() {
        for earlier in [EarlierIntents::V3, EarlierIntents::V4] {
            for (case, orders, intents) in [
                (
                    "queued only",
                    vec![
                        order_v1("queuedFirst", "flow-q1", ReplacementOrderV1::Refresh),
                        order_v1("queuedSecond", "flow-q2", ReplacementOrderV1::Refresh),
                    ],
                    Vec::new(),
                ),
                (
                    "ordered only",
                    Vec::new(),
                    vec![("owedOrdered", "flow-s1", "launch-s1")],
                ),
                (
                    "combined",
                    vec![
                        order_v1("queuedFirst", "flow-q1", ReplacementOrderV1::Refresh),
                        order_v1("queuedSecond", "flow-q2", ReplacementOrderV1::Refresh),
                        order_v1("restarted", "flow-r1", ReplacementOrderV1::Restart),
                    ],
                    vec![("owedOrdered", "flow-s1", "launch-s1")],
                ),
            ] {
                let fixture = crate::tests::configuring::ConfiguredStore::new();
                let directory = tempfile::tempdir().unwrap();
                let predecessor = directory.path().join("predecessor.sema");
                store_before(&predecessor, &orders, &intents, earlier);
                graft_predecessor_families(&predecessor, fixture.path());
                assert_refused_before_any_write(fixture.path(), &format!("{case}, {earlier:?}"));
            }
        }
    }

    /// A row of either earlier family that does not decode is never
    /// reached: the store is refused at its catalog, before any write.
    #[test]
    fn real_openers_preserve_historical_row_decode_failures_without_writing() {
        for name in [
            super::super::ordered_replacement::ORDERED_REPLACEMENT_TABLE_NAME.as_str(),
            super::super::successor::SUCCESSOR_INTENT_TABLE_NAME.as_str(),
        ] {
            let fixture = crate::tests::configuring::ConfiguredStore::new();
            let directory = tempfile::tempdir().unwrap();
            let predecessor = directory.path().join("predecessor.sema");
            store_before(&predecessor, &[], &[], EarlierIntents::V4);
            graft_predecessor_families(&predecessor, fixture.path());
            {
                let database = redb::Database::open(fixture.path()).unwrap();
                let write = database.begin_write().unwrap();
                write
                    .open_table(redb::TableDefinition::<String, &[u8]>::new(name))
                    .unwrap()
                    .insert("corrupt".to_owned(), b"invalid archive".as_slice())
                    .unwrap();
                write.commit().unwrap();
            }
            assert_refused_before_any_write(fixture.path(), &format!("corrupt row in {name}"));
        }
    }
}
