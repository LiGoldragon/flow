use super::*;
use meta_signal_flow::{HerdrServer, HerdrServerRefusal};

pub(super) const TABLE: &str = "flow_nexus_meta_herdr_servers";
pub(super) const FAMILY: &str = "flow-nexus-meta-herdr-servers";
pub(super) const SCHEMA: &str = "flow-nexus-meta-herdr-servers-v1";

#[derive(Clone, Debug, PartialEq, Eq, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
pub(super) struct StoredHerdrServer(pub HerdrServer);

impl EngineRecord for StoredHerdrServer {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.0.herdr_session_name.0.clone())
    }
}

pub(super) trait DescribesHerdrServers {
    fn descriptor() -> TableDescriptor<StoredHerdrServer>;
}

impl DescribesHerdrServers for StoredHerdrServer {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            TableName::new(TABLE),
            FamilyName::new(FAMILY),
            SchemaHash::for_label(SCHEMA),
        )
    }
}

pub(crate) trait FencesHerdrServerEdits {
    /// Called under dispatch. Never retarget a session that can already
    /// carry a seat/launch effect, even if the proposed server is healthy.
    fn fence_herdr_server_edit(
        &self,
        current: &ConfigurationSnapshot,
        next: &[HerdrServer],
    ) -> Result<(), StoreError>;
}

impl FencesHerdrServerEdits for FlowStore {
    fn fence_herdr_server_edit(
        &self,
        current: &ConfigurationSnapshot,
        next: &[HerdrServer],
    ) -> Result<(), StoreError> {
        let old = &current.configured_herdr_servers.0;
        let differs = |session: &signal_flow::HerdrSessionName| {
            old.iter()
                .find(|entry| &entry.herdr_session_name == session)
                != next
                    .iter()
                    .find(|entry| &entry.herdr_session_name == session)
        };
        if differs(&current.configured_nexus.0.herdr_session_name)
            || self.flow_nodes()?.iter().any(|node| {
                matches!(&node.herdr_route_selection, HerdrRouteSelection::Available(route)
                    if differs(&route.herdr_session_name))
            })
            || self
                .engine
                .match_records(QueryPlan::all(self.launch_attempts))?
                .records()
                .iter()
                .any(|row| differs(&row.launch_attempt.launch_profile.herdr_session_name))
        {
            return Err(StoreError::HerdrServersRefused(
                HerdrServerRefusal::RouteInUse,
            ));
        }
        Ok(())
    }
}
