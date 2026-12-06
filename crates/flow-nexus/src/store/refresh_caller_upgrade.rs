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
    use super::super::successor::{DescribesSuccessorIntentTable as _, SuccessionCause, SuccessorIntent};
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
}
