//! What a metaflow subscriber reads and waits on. The metaflows a caller
//! sees are each Awake one and each asleep one still declared; they change
//! with a metaflow's row or a metaflow's declaration. Memory announces both:
//! the engine delivers each committed change of either table to a sink, in
//! the committing thread once the commit is made, and the sink advances
//! `metaflow_changes`. Nothing re-reads on a timer.

use super::metaflow_declaration::{ReadsMetaflowDeclarations, StoredMetaMetaflowConfiguration};
use super::writer_version::GatesDurableWriterOperations as _;
use super::{
    AnnouncesLaunchChanges, FlowStore, LaunchChanges, ManagesMetaflowState, StoreError,
    StoredMetaflow,
};
use flow_ethos::{Metaflow, State};
use sema_engine::{
    QueryPlan, SinkError, SubscriptionDeliveryMode, SubscriptionEvent, SubscriptionSink,
};
use std::sync::Arc;

/// Advances the count at each change the engine delivers to it.
struct MetaflowChangeSink {
    changes: LaunchChanges,
}

impl<RecordValue> SubscriptionSink<RecordValue> for MetaflowChangeSink {
    fn delivery_mode(&self) -> SubscriptionDeliveryMode {
        SubscriptionDeliveryMode::Inline
    }

    fn deliver(&self, event: SubscriptionEvent<RecordValue>) -> Result<(), SinkError> {
        if let SubscriptionEvent::Delta(_) = event {
            self.changes.announce();
        }
        Ok(())
    }
}

pub trait WatchesMetaflows {
    /// Has Memory announce `metaflow_changes` at each commit that changes a
    /// metaflow's row or its declaration. Subscribed once per store, at its
    /// first metaflow subscriber, for the store's life: the engine keeps
    /// every subscription it is given.
    fn watch_metaflows(&self) -> Result<(), StoreError>;
    /// Announces changes that can invalidate a pending native rest.
    fn watch_native_rests(&self, changes: LaunchChanges) -> Result<(), StoreError>;
    /// Announces committed changes in the exact active Codex binding.
    fn watch_codex_observations(&self, changes: LaunchChanges) -> Result<(), StoreError>;

    /// The metaflows as `Metaflows` lists them: each Awake one, and each
    /// asleep one still declared. An undeclared sleeping row is history,
    /// not an Address an ordinary caller can launch; its past is kept but
    /// not listed.
    fn available_metaflows(&self) -> Result<Vec<Metaflow>, StoreError>;
}

impl WatchesMetaflows for FlowStore {
    fn watch_metaflows(&self) -> Result<(), StoreError> {
        let mut watched = self
            .metaflow_watch
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if *watched {
            return Ok(());
        }
        let sink = Arc::new(MetaflowChangeSink {
            changes: self.metaflow_changes.clone(),
        });
        let rows: Arc<dyn SubscriptionSink<StoredMetaflow>> = sink.clone();
        self.engine
            .subscribe_durably(QueryPlan::all(self.metaflows), rows)?;
        let declarations: Arc<dyn SubscriptionSink<StoredMetaMetaflowConfiguration>> = sink;
        self.engine.subscribe_durably(
            QueryPlan::all(self.meta_configuration_tables.metaflows),
            declarations,
        )?;
        self.engine.subscribe_durably(
            QueryPlan::all(self.current_seats),
            Arc::new(MetaflowChangeSink {
                changes: self.launch_changes.clone(),
            }),
        )?;
        *watched = true;
        Ok(())
    }

    fn watch_native_rests(&self, changes: LaunchChanges) -> Result<(), StoreError> {
        let sink = Arc::new(MetaflowChangeSink { changes });
        self.engine
            .subscribe_durably(QueryPlan::all(self.flows), sink.clone())?;
        self.engine
            .subscribe_durably(QueryPlan::all(self.metaflows), sink.clone())?;
        self.engine
            .subscribe_durably(QueryPlan::all(self.current_seats), sink.clone())?;
        self.engine
            .subscribe_durably(QueryPlan::all(self.metaflow_processes), sink.clone())?;
        self.engine
            .subscribe_durably(QueryPlan::all(self.seat_births), sink)?;
        Ok(())
    }

    fn watch_codex_observations(&self, changes: LaunchChanges) -> Result<(), StoreError> {
        let sink = Arc::new(MetaflowChangeSink { changes });
        self.engine
            .subscribe_durably(QueryPlan::all(self.flows), sink.clone())?;
        self.engine
            .subscribe_durably(QueryPlan::all(self.herdr_routes), sink.clone())?;
        self.engine
            .subscribe_durably(QueryPlan::all(self.metaflows), sink.clone())?;
        self.engine
            .subscribe_durably(QueryPlan::all(self.roles), sink.clone())?;
        self.engine
            .subscribe_durably(QueryPlan::all(self.native_owner_proofs), sink.clone())?;
        self.engine
            .subscribe_durably(QueryPlan::all(self.codex_responder_authority), sink.clone())?;
        self.engine.subscribe_durably(
            QueryPlan::all(self.meta_configuration_tables.socket_links),
            sink,
        )?;
        Ok(())
    }

    fn available_metaflows(&self) -> Result<Vec<Metaflow>, StoreError> {
        let mut available = Vec::new();
        for metaflow in self.list_metaflows()? {
            if matches!(metaflow.state, State::Awake(_))
                || self.metaflow_declaration(&metaflow.address)?.is_some()
            {
                available.push(metaflow);
            }
        }
        Ok(available)
    }
}
