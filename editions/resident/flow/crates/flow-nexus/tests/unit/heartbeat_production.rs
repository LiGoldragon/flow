use super::NexusFixture;
use crate::heartbeat::{DeliveryPurpose, RunsHeartbeat};
use crate::store::logical_delivery::RecordsLogicalDeliveries;
use crate::store::metaflow::{SeedsMetaflow, SleepsMetaflows};
use crate::store::{StoredHeartbeatStanding, TracksHeartbeat};
use flow_ethos::Metaflow;
use signal_flow::{Address, Aspect, DeliveryState, Message, Model, Request, SentBy};

trait HeartbeatFixture {
    fn recipient(topic: &str) -> Address;
    fn seed(&self, address: &Address, state: flow_ethos::State);
    fn ordinary(&self, address: &Address, body: &str) -> flow_ethos::DeliveryId;
    fn standing(&self, address: &Address) -> StoredHeartbeatStanding;
}

impl HeartbeatFixture for NexusFixture {
    fn recipient(topic: &str) -> Address {
        Address {
            aspect: Aspect::Field,
            topic: flow_ethos::Topic(topic.into()),
            model: Model::Sol,
        }
    }

    fn seed(&self, address: &Address, state: flow_ethos::State) {
        self.nexus.store.seed_metaflow(Metaflow {
            address: address.clone(),
            state,
            past: flow_ethos::Past(Vec::new()),
            queue: flow_ethos::Queue(Vec::new()),
        });
    }

    fn ordinary(&self, address: &Address, body: &str) -> flow_ethos::DeliveryId {
        let signal_flow::PrivateSendResponse::SendAccepted(accepted) = self
            .nexus
            .store
            .accept_logical_delivery(
                address,
                SentBy::Flow,
                flow_ethos::Delivery::Wake,
                Message::Soft(Request::Notice(body.into())),
                None,
            )
            .expect("ordinary delivery is admitted")
        else {
            panic!("ordinary delivery accepted")
        };
        accepted.delivery_id
    }

    fn standing(&self, address: &Address) -> StoredHeartbeatStanding {
        self.nexus
            .store
            .heartbeat_standings()
            .unwrap()
            .into_iter()
            .find(|row| row.address == *address)
            .expect("recipient standing")
    }
}

#[test]
fn durable_worker_path_is_quiet_coalesces_and_excludes_its_own_traffic() {
    let fixture = NexusFixture::new();
    let awake = NexusFixture::recipient("heartbeatAwake");
    let sleeping = NexusFixture::recipient("heartbeatSleeping");
    let unknown = NexusFixture::recipient("heartbeatUnknown");
    fixture.seed(
        &awake,
        flow_ethos::State::Awake(flow_ethos::FlowId("awake-flow".into())),
    );
    fixture.seed(&sleeping, flow_ethos::State::Asleep);

    let evidence = fixture
        .nexus
        .heartbeat_evidence(&[awake.clone(), sleeping, unknown])
        .unwrap();
    assert_eq!(
        evidence
            .recipients
            .iter()
            .map(|(address, _)| address)
            .collect::<Vec<_>>(),
        vec![&awake],
        "only a running recipient has authoritative own evidence"
    );

    fixture.nexus.sync_heartbeat(std::slice::from_ref(&awake));
    assert!(
        fixture
            .nexus
            .store
            .metaflow(&awake)
            .unwrap()
            .unwrap()
            .queue
            .0
            .is_empty()
    );
    fixture.nexus.heartbeat_tick(std::slice::from_ref(&awake));
    fixture.nexus.heartbeat_tick(std::slice::from_ref(&awake));
    assert!(fixture.nexus.store.delivery_purposes().unwrap().is_empty());

    fixture.ordinary(&awake, "ordinary one");
    fixture.nexus.heartbeat_tick(std::slice::from_ref(&awake));
    let purposes = fixture.nexus.store.delivery_purposes().unwrap();
    assert_eq!(
        purposes
            .iter()
            .filter(|row| row.delivery_purpose == DeliveryPurpose::Ordinary)
            .count(),
        1
    );
    assert_eq!(
        purposes
            .iter()
            .filter(|row| row.delivery_purpose == DeliveryPurpose::Heartbeat)
            .count(),
        1
    );
    let first_heartbeat = fixture.standing(&awake).delivery_id_option.unwrap();
    let after_generated = fixture
        .nexus
        .heartbeat_evidence(std::slice::from_ref(&awake))
        .unwrap();
    assert_eq!(after_generated.recipients[0].1.ordinary_messages_sent, 1);
    assert_eq!(after_generated.recipients[0].1.ordinary_queue_length, 1);

    fixture.nexus.heartbeat_tick(std::slice::from_ref(&awake));
    assert_eq!(fixture.nexus.store.delivery_purposes().unwrap().len(), 2);
    fixture.ordinary(&awake, "ordinary two");
    fixture.nexus.heartbeat_tick(std::slice::from_ref(&awake));
    let coalesced = fixture.standing(&awake);
    assert_eq!(
        coalesced.delivery_id_option.as_ref(),
        Some(&first_heartbeat)
    );
    assert_eq!(
        coalesced.latest_sent,
        crate::generated::memory::LatestSent(2)
    );
    assert_eq!(fixture.nexus.store.delivery_purposes().unwrap().len(), 3);

    fixture
        .nexus
        .store
        .transition_logical_delivery(
            &first_heartbeat,
            DeliveryState::Failed(signal_flow::Refusal::Direct("terminal fixture".into())),
        )
        .unwrap();
    fixture.nexus.heartbeat_tick(std::slice::from_ref(&awake));
    let followup = fixture.standing(&awake).delivery_id_option.unwrap();
    assert_ne!(followup, first_heartbeat);
    assert_eq!(fixture.nexus.store.delivery_purposes().unwrap().len(), 4);

    fixture
        .nexus
        .store
        .transition_logical_delivery(
            &followup,
            DeliveryState::Failed(signal_flow::Refusal::Direct("terminal fixture".into())),
        )
        .unwrap();
    fixture.nexus.heartbeat_tick(std::slice::from_ref(&awake));
    assert_eq!(fixture.nexus.store.delivery_purposes().unwrap().len(), 4);

    let mut unknown_receipt = fixture.standing(&awake);
    unknown_receipt.delivery_id_option = Some(flow_ethos::DeliveryId(101));
    fixture
        .nexus
        .store
        .replace_heartbeat_standings(vec![unknown_receipt])
        .unwrap();
    fixture.ordinary(&awake, "ordinary three");
    fixture.nexus.heartbeat_tick(std::slice::from_ref(&awake));
    let held = fixture.standing(&awake);
    assert_eq!(held.delivery_id_option, Some(flow_ethos::DeliveryId(101)));
    assert_eq!(held.latest_sent, crate::generated::memory::LatestSent(3));
    assert_eq!(fixture.nexus.store.delivery_purposes().unwrap().len(), 5);
}

#[test]
fn refused_heartbeat_admission_retains_its_durable_baseline() {
    let fixture = NexusFixture::new();
    let absent = NexusFixture::recipient("heartbeatAbsent");
    let standing = StoredHeartbeatStanding {
        address: absent.clone(),
        baseline_awake: crate::generated::memory::BaselineAwake(1),
        baseline_working: crate::generated::memory::BaselineWorking(None),
        baseline_working_complete: crate::generated::memory::BaselineWorkingComplete(false),
        baseline_sent: crate::generated::memory::BaselineSent(2),
        baseline_queue: crate::generated::memory::BaselineQueue(3),
        latest_awake: crate::generated::memory::LatestAwake(4),
        latest_working: crate::generated::memory::LatestWorking(None),
        latest_working_complete: crate::generated::memory::LatestWorkingComplete(false),
        latest_sent: crate::generated::memory::LatestSent(5),
        latest_queue: crate::generated::memory::LatestQueue(6),
        delivery_id_option: None,
    };
    fixture
        .nexus
        .store
        .replace_heartbeat_standings(vec![standing.clone()])
        .unwrap();
    assert!(matches!(
        fixture.nexus.store.accept_logical_delivery_for(
            &absent,
            SentBy::Flow,
            flow_ethos::Delivery::Wake,
            Message::Soft(Request::Notice("heartbeat".into())),
            None,
            DeliveryPurpose::Heartbeat,
        ),
        Ok(signal_flow::PrivateSendResponse::Refused(_))
    ));
    assert_eq!(fixture.standing(&absent), standing);
}

#[test]
fn configuration_churn_preserves_an_unknown_outstanding_delivery() {
    let fixture = NexusFixture::new();
    let awake = NexusFixture::recipient("heartbeatReselected");
    fixture.seed(
        &awake,
        flow_ethos::State::Awake(flow_ethos::FlowId("awake-flow".into())),
    );
    fixture.nexus.sync_heartbeat(std::slice::from_ref(&awake));
    let mut standing = fixture.standing(&awake);
    standing.delivery_id_option = Some(flow_ethos::DeliveryId(101));
    fixture
        .nexus
        .store
        .replace_heartbeat_standings(vec![standing.clone()])
        .unwrap();

    fixture.nexus.sync_heartbeat(&[]);
    assert_eq!(fixture.standing(&awake), standing);
    fixture.nexus.sync_heartbeat(std::slice::from_ref(&awake));
    assert_eq!(fixture.standing(&awake), standing);
    fixture.nexus.heartbeat_tick(std::slice::from_ref(&awake));
    assert_eq!(fixture.standing(&awake), standing);
    assert!(fixture.nexus.store.delivery_purposes().unwrap().is_empty());
}

#[test]
fn a_heartbeat_settled_past_the_pane_frees_its_recipient_for_the_next() {
    for settled in [
        DeliveryState::Uncertain,
        DeliveryState::Read,
        DeliveryState::Archived,
        DeliveryState::Abandoned,
    ] {
        let fixture = NexusFixture::new();
        let awake = NexusFixture::recipient("heartbeatSettled");
        fixture.seed(
            &awake,
            flow_ethos::State::Awake(flow_ethos::FlowId("awake-flow".into())),
        );
        fixture.nexus.sync_heartbeat(std::slice::from_ref(&awake));
        fixture.ordinary(&awake, "ordinary one");
        fixture.nexus.heartbeat_tick(std::slice::from_ref(&awake));
        let first = fixture.standing(&awake).delivery_id_option.unwrap();
        fixture
            .nexus
            .store
            .transition_logical_delivery(&first, settled.clone())
            .unwrap();
        fixture.ordinary(&awake, "ordinary two");
        fixture.nexus.heartbeat_tick(std::slice::from_ref(&awake));
        let next = fixture.standing(&awake).delivery_id_option;
        assert!(
            next.is_some_and(|next| next != first),
            "{settled:?}: a heartbeat settled past the pane does not silence the recipient"
        );
    }
}
