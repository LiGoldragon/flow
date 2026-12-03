//! What Flow remembers of each flow's harness: the events its hooks
//! reported, in the order Flow recorded them, one row per flow keyed by its
//! FlowId (the vision's Memory `Flow.{ FlowId Voice State Vector<Event> }`,
//! the events half).
//!
//! An event is recorded only for a flow Flow holds: a FlowId with no flow
//! row is refused, never adopted (ruling 12 of flow f1c841). Flow holds a
//! flow from the moment Reserve claims its FlowId, before its harness
//! starts and so before it is registered: Reserve writes the flow's empty
//! events row, and that row is what lets the harness's first `Started`
//! land.
//!
//! 0.53.3 (signal-flow 57.0.0) gives a Stop the background work its harness
//! had in flight, and stores events under v5. The 0.53.2 -> 0.53.3 upgrade
//! converts every stored v4 row with the rest of that Memory, each Stop
//! carrying no background work: a v4 Stop was read as the flow's rest.
//! 0.54.6 records metadata alone under v6; both supported predecessors
//! upgrade before serving, preserving original keys and event ordering.

use super::writer_version::StampsWrites as _;
use super::{FlowStore, ReadsFlowStore, StoreError};
pub use crate::generated::memory::{FlowEvents, RecordedHarnessEvent, RecordedStop};
use crate::store::current_seat::RecordsCurrentSeats;
use sema_engine::{
    Assertion, EngineRecord, FamilyName, MemoryDefinition, MemoryVersion, QueryPlan, RecordKey,
    Retraction, SchemaHash, TableDescriptor, TableName, TableReference,
};
use signal_flow::Event;
use signal_flow::{FlowId, NativeSessionId, NativeStop, TranscriptPath};
use std::sync::Mutex;

pub(super) const FLOW_EVENT_TABLE_NAME: TableName = TableName::new("flow_nexus_flow_events");
pub(super) const FLOW_EVENT_FAMILY: &str = "flow-nexus-flow-events";
pub(super) const FLOW_EVENT_SCHEMA: &str = "flow-nexus-flow-events-v6";

/// The shared ingress boundary: transport is projected before a durable write.
pub trait ProjectsRecordedHarnessEvent {
    fn recorded(&self) -> RecordedHarnessEvent;
}

/// The Memory-to-wire boundary preserves metadata and order.
pub trait ProjectsHarnessEventMetadata {
    fn metadata(&self) -> meta_signal_flow::HarnessEventMetadata;
}

/// The content-free capability needed by one Stop correlation algorithm.
pub(crate) trait IdentifiesNativeStop {
    fn native_session(&self) -> Option<&NativeSessionId>;
    fn transcript_path(&self) -> Option<&TranscriptPath>;
}

impl IdentifiesNativeStop for NativeStop {
    fn native_session(&self) -> Option<&NativeSessionId> {
        self.native_session_id_option.as_ref()
    }
    fn transcript_path(&self) -> Option<&TranscriptPath> {
        self.transcript_path_option.as_ref()
    }
}

impl IdentifiesNativeStop for RecordedStop {
    fn native_session(&self) -> Option<&NativeSessionId> {
        self.native_session_id_option.as_ref()
    }
    fn transcript_path(&self) -> Option<&TranscriptPath> {
        self.transcript_path_option.as_ref()
    }
}

impl ProjectsRecordedHarnessEvent for Event {
    fn recorded(&self) -> RecordedHarnessEvent {
        match self {
            Self::Started(session) => RecordedHarnessEvent::Started(session.clone()),
            Self::ToolUsed(tool) => RecordedHarnessEvent::ToolUsed(tool.clone()),
            Self::Stopped(stop) => RecordedHarnessEvent::Stopped(RecordedStop {
                native_session_id_option: stop.native_session_id_option.clone(),
                transcript_path_option: stop.transcript_path_option.clone(),
                background_work: stop.background_work.clone(),
            }),
            Self::PromptSubmitted(prompt) => RecordedHarnessEvent::PromptSubmitted(prompt.clone()),
            Self::Ended(session) => RecordedHarnessEvent::Ended(session.clone()),
            Self::Cleared(session) => RecordedHarnessEvent::Cleared(session.clone()),
        }
    }
}

impl ProjectsHarnessEventMetadata for RecordedHarnessEvent {
    fn metadata(&self) -> meta_signal_flow::HarnessEventMetadata {
        use meta_signal_flow::{HarnessEventMetadata, StopMetadata};
        match self {
            Self::Started(session) => HarnessEventMetadata::Started(session.clone()),
            Self::ToolUsed(tool) => HarnessEventMetadata::ToolUsed(tool.clone()),
            Self::Stopped(stop) => HarnessEventMetadata::Stopped(StopMetadata {
                native_session_id_option: stop.native_session_id_option.clone(),
                transcript_path_option: stop.transcript_path_option.clone(),
                background_work: stop.background_work.clone(),
            }),
            Self::PromptSubmitted(prompt) => HarnessEventMetadata::PromptSubmitted(prompt.clone()),
            Self::Ended(session) => HarnessEventMetadata::Ended(session.clone()),
            Self::Cleared(session) => HarnessEventMetadata::Cleared(session.clone()),
        }
    }
}

impl EngineRecord for FlowEvents {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.flow_id.0.clone())
    }
}

impl MemoryDefinition for FlowEvents {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(6)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(FLOW_EVENT_SCHEMA)
    }
}

pub(super) trait DescribesEventTable {
    fn descriptor() -> TableDescriptor<FlowEvents>;
}

impl DescribesEventTable for FlowEvents {
    fn descriptor() -> TableDescriptor<FlowEvents> {
        TableDescriptor::new(
            FLOW_EVENT_TABLE_NAME,
            FamilyName::new(FLOW_EVENT_FAMILY),
            SchemaHash::for_label(FLOW_EVENT_SCHEMA),
        )
        .with_predecessor::<super::request_id_upgrade::PriorFlowEvents>()
        .with_predecessor::<super::event_upgrade::FlowEventsV5>()
    }
}

/// The events table, and the hold that makes each append one
/// read-and-write: a harness may report two tool uses at once, and neither
/// may be lost.
pub struct EventTables {
    pub(super) events: TableReference<FlowEvents>,
    pub(super) append_gate: Mutex<()>,
}

pub trait RegistersEventTables: Sized {
    fn register(engine: &mut sema_engine::Engine) -> Result<Self, StoreError>;
}

impl RegistersEventTables for EventTables {
    fn register(engine: &mut sema_engine::Engine) -> Result<Self, StoreError> {
        let events = engine.register_table(<FlowEvents as DescribesEventTable>::descriptor())?;
        Ok(Self {
            events,
            append_gate: Mutex::new(()),
        })
    }
}

/// What recording one event did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventRecording {
    Recorded,
    /// No flow row carries this FlowId; nothing was written.
    UnknownFlow,
}

pub trait RecordsHarnessEvents {
    /// Holds a flow whose FlowId Reserve claimed: its events row, empty,
    /// unless it already has one.
    fn hold_reserved_flow(&self, flow_id: &str) -> Result<(), StoreError>;
    /// Lets go of a flow Reserve held whose launch was refused: its events
    /// row is retracted unless the flow was registered. Releasing a flow
    /// Flow does not hold changes nothing.
    fn release_reserved_flow(&self, flow_id: &str) -> Result<(), StoreError>;
    /// Appends one event to the flow's events, if Flow holds the flow.
    fn record_event(&self, flow_id: &str, event: Event) -> Result<EventRecording, StoreError>;
    /// The flow's events, oldest first; `None` when Flow does not hold the
    /// flow, an empty vector when it holds it and nothing was reported.
    fn events(&self, flow_id: &str) -> Result<Option<Vec<RecordedHarnessEvent>>, StoreError>;
}

pub(super) trait ReadsEventRow {
    fn event_row(&self, flow_id: &str) -> Result<Option<FlowEvents>, StoreError>;
}

impl ReadsEventRow for FlowStore {
    fn event_row(&self, flow_id: &str) -> Result<Option<FlowEvents>, StoreError> {
        let records = self
            .engine
            .match_records(QueryPlan::key(
                self.event_tables.events,
                RecordKey::new(flow_id),
            ))?
            .records()
            .to_vec();
        match records.as_slice() {
            [] => Ok(None),
            [row] => Ok(Some(row.clone())),
            _ => Err(StoreError::StateInvariant),
        }
    }
}

pub(crate) trait RecordsSeatReports {
    fn record_seat_report<R>(
        &self,
        flow_id: &str,
        event: Event,
        attribute: impl FnOnce(&Event) -> (Option<super::current_seat::SeatEvent>, R),
    ) -> Result<(EventRecording, Option<R>), StoreError>;
}

impl RecordsSeatReports for FlowStore {
    fn record_seat_report<R>(
        &self,
        flow_id: &str,
        event: Event,
        attribute: impl FnOnce(&Event) -> (Option<super::current_seat::SeatEvent>, R),
    ) -> Result<(EventRecording, Option<R>), StoreError> {
        let _append = self
            .event_tables
            .append_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let row = self.event_row(flow_id)?;
        if row.is_none() && self.flow(flow_id)?.is_none() {
            return Ok((EventRecording::UnknownFlow, None));
        }
        let _state = self
            .transitions_gate
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        // Attribution and the seat event are one state-writer cut. The
        // callback must read only; Adopt and Restart take this same gate
        // when they commit a new incarnation.
        let (state_event, attribution) = attribute(&event);
        let event = event.recorded();
        let commit = self.engine.begin_atomic_commit();
        let commit = match row {
            Some(mut row) => {
                row.recorded_harness_event_vector.push(event);
                commit.mutate(self.event_tables.events, row)
            }
            None => commit.assert(
                self.event_tables.events,
                FlowEvents {
                    flow_id: FlowId(flow_id.into()),
                    recorded_harness_event_vector: vec![event],
                },
            ),
        };
        let commit = match state_event {
            Some(state_event) => self.stage_current_event(commit, flow_id, state_event)?,
            None => commit,
        };
        #[cfg(test)]
        {
            use crate::test_faults::{InjectsCrashes, RefusedWrite};
            if self.faults.refused_now(RefusedWrite::SeatReport) {
                return Err(StoreError::StateInvariant);
            }
        }
        self.engine.commit_atomic(commit)?;
        Ok((EventRecording::Recorded, Some(attribution)))
    }
}

impl RecordsHarnessEvents for FlowStore {
    fn record_event(&self, flow_id: &str, event: Event) -> Result<EventRecording, StoreError> {
        Ok(self.record_seat_report(flow_id, event, |_| (None, ()))?.0)
    }

    fn events(&self, flow_id: &str) -> Result<Option<Vec<RecordedHarnessEvent>>, StoreError> {
        match self.event_row(flow_id)? {
            Some(row) => Ok(Some(row.recorded_harness_event_vector)),
            None if self.flow(flow_id)?.is_some() => Ok(Some(Vec::new())),
            None => Ok(None),
        }
    }

    fn hold_reserved_flow(&self, flow_id: &str) -> Result<(), StoreError> {
        let _append = self
            .event_tables
            .append_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if self.event_row(flow_id)?.is_none() {
            self.engine.assert(Assertion::new(
                self.event_tables.events,
                FlowEvents {
                    flow_id: FlowId(flow_id.into()),
                    recorded_harness_event_vector: Vec::new(),
                },
            ))?;
        }
        Ok(())
    }

    fn release_reserved_flow(&self, flow_id: &str) -> Result<(), StoreError> {
        let _append = self
            .event_tables
            .append_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if self.flow(flow_id)?.is_none() && self.event_row(flow_id)?.is_some() {
            self.engine.retract(Retraction::new(
                self.event_tables.events,
                RecordKey::new(flow_id),
            ))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{EventRecording, ProjectsRecordedHarnessEvent, RecordsHarnessEvents};
    use crate::store::{FlowStore, OpensFlowStore, RegistersFlowIdentity};
    use signal_flow::{
        EndpointSelection, Event, FlowLifecycle, FlowNode, FlowOrigin, HarnessKind, HerdrRoute,
        HerdrRouteSelection, Origin,
    };

    fn node() -> FlowNode {
        FlowNode {
            flow_id: flow_ethos::FlowId("5a4d0b".into()),
            session_id: signal_flow::SessionId("c0ffee00-0000-4000-8000-000000000001".into()),
            harness_kind: HarnessKind::Claude,
            endpoint_selection: EndpointSelection::Unavailable,
            herdr_route_selection: HerdrRouteSelection::Available(HerdrRoute {
                herdr_session_name: signal_flow::HerdrSessionName("sandbox".into()),
                herdr_agent_name: signal_flow::HerdrAgentName("sandbox-claude".into()),
                herdr_pane_id: signal_flow::HerdrPaneId("w1:p1".into()),
                herdr_terminal_id: signal_flow::HerdrTerminalId("term-1".into()),
            }),
            origin: Origin::Flow(FlowOrigin {
                flow_id: flow_ethos::FlowId("5a4d0b".into()),
                session_id: signal_flow::SessionId("c0ffee00-0000-4000-8000-000000000001".into()),
            }),
            flow_lifecycle: FlowLifecycle::Active,
        }
    }

    fn stop() -> Event {
        Event::Stopped(signal_flow::NativeStop {
            native_session_id_option: Some(signal_flow::NativeSessionId(
                "c0ffee00-0000-4000-8000-000000000001".into(),
            )),
            transcript_path_option: Some(signal_flow::TranscriptPath("/t/c0ffee00.jsonl".into())),
            last_assistant_message_option: signal_flow::LastAssistantMessageOption(None),
            background_work: signal_flow::BackgroundWork(vec![]),
        })
    }

    /// A start naming its session, a tool use, a turn end, a cleared
    /// session and the start of the session after it.
    fn events() -> Vec<Event> {
        vec![
            Event::Started(Some(signal_flow::NativeSessionId(
                "c0ffee00-0000-4000-8000-000000000001".into(),
            ))),
            Event::ToolUsed("Bash".into()),
            stop(),
            Event::Cleared(Some(signal_flow::NativeSessionId(
                "c0ffee00-0000-4000-8000-000000000001".into(),
            ))),
            Event::Started(Some(signal_flow::NativeSessionId(
                "c0ffee00-0000-4000-8000-000000000002".into(),
            ))),
        ]
    }

    /// The events are the flow's Memory: kept in report order, kept across
    /// a reopen of the store, and never made for a flow Flow does not hold.
    #[test]
    fn a_flow_keeps_its_reported_events_in_order_across_a_reopen() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("flow.sema");
        {
            let store = FlowStore::open(&path).unwrap();
            assert!(matches!(
                store.register_flow(node()).unwrap(),
                crate::store::FlowRegistration::Registered(_)
            ));
            assert_eq!(store.events("5a4d0b").unwrap(), Some(vec![]));
            for event in events() {
                assert_eq!(
                    store.record_event("5a4d0b", event).unwrap(),
                    EventRecording::Recorded
                );
            }
            assert_eq!(
                store.record_event("0a0a0a", Event::Started(None)).unwrap(),
                EventRecording::UnknownFlow
            );
        }
        let store = FlowStore::open(&path).unwrap();
        assert_eq!(
            store.events("5a4d0b").unwrap(),
            Some(
                events()
                    .iter()
                    .map(ProjectsRecordedHarnessEvent::recorded)
                    .collect()
            )
        );
        assert_eq!(store.events("0a0a0a").unwrap(), None);
    }

    /// A held flow whose launch was refused is let go: reports for it are
    /// refused again, and the release lasts across a reopen. A registered
    /// flow keeps its events.
    #[test]
    fn a_released_reserved_flow_is_no_longer_held() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("flow.sema");
        {
            let store = FlowStore::open(&path).unwrap();
            store.hold_reserved_flow("0b0b0b").unwrap();
            assert_eq!(store.events("0b0b0b").unwrap(), Some(vec![]));
            store.release_reserved_flow("0b0b0b").unwrap();
            assert_eq!(store.events("0b0b0b").unwrap(), None);
            assert_eq!(
                store.record_event("0b0b0b", Event::Started(None)).unwrap(),
                EventRecording::UnknownFlow
            );
            store.release_reserved_flow("0b0b0b").unwrap();
            assert!(matches!(
                store.register_flow(node()).unwrap(),
                crate::store::FlowRegistration::Registered(_)
            ));
            store.record_event("5a4d0b", Event::Started(None)).unwrap();
            store.release_reserved_flow("5a4d0b").unwrap();
        }
        let store = FlowStore::open(&path).unwrap();
        assert_eq!(store.events("0b0b0b").unwrap(), None);
        assert_eq!(
            store.events("5a4d0b").unwrap(),
            Some(vec![Event::Started(None).recorded()])
        );
    }
    #[test]
    fn every_assistant_payload_is_removed_before_append_and_after_reopen() {
        use super::{ReadsEventRow, RecordedHarnessEvent, RecordedStop};
        use crate::store::AppliesFlowQuery;
        use signal_flow::{
            BackgroundTask, BackgroundTaskId, BackgroundTaskKind, BackgroundTaskStatus,
            BackgroundWork, Description, NativeSessionId, TranscriptPath,
        };
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("events.sema");
        let work = BackgroundWork(vec![BackgroundTask {
            background_task_id: BackgroundTaskId("job".into()),
            background_task_kind: BackgroundTaskKind::Other("future-kind".into()),
            background_task_status: BackgroundTaskStatus("running".into()),
            description: Description("metadata description".into()),
        }]);
        let expected = RecordedHarnessEvent::Stopped(RecordedStop {
            native_session_id_option: Some(NativeSessionId("session".into())),
            transcript_path_option: Some(TranscriptPath("/t/session".into())),
            background_work: work.clone(),
        });
        let marker = "assistant-only-marker-雪";
        let payloads = [
            None,
            Some(String::new()),
            Some(marker.into()),
            Some(marker.repeat(16_384)),
        ];
        {
            let store = FlowStore::open(&path).unwrap();
            store.register_flow(node()).unwrap();
            for payload in payloads {
                let event = Event::Stopped(signal_flow::NativeStop {
                    native_session_id_option: Some(NativeSessionId("session".into())),
                    transcript_path_option: Some(TranscriptPath("/t/session".into())),
                    last_assistant_message_option: signal_flow::LastAssistantMessageOption(payload),
                    background_work: work.clone(),
                });
                store.record_event("5a4d0b", event.clone()).unwrap();
                assert_eq!(
                    store
                        .apply(signal_flow::Input::Report(signal_flow::Report_Data {
                            flow_id: signal_flow::FlowId("5a4d0b".into()),
                            process_option: None,
                            event,
                        }))
                        .unwrap(),
                    signal_flow::Output::Reported
                );
                let row = store.event_row("5a4d0b").unwrap().unwrap();
                assert_eq!(row.recorded_harness_event_vector.last(), Some(&expected));
                let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&row).unwrap();
                assert!(
                    !archive
                        .windows(marker.len())
                        .any(|bytes| bytes == marker.as_bytes())
                );
            }
        }
        let store = FlowStore::open(&path).unwrap();
        let row = store.event_row("5a4d0b").unwrap().unwrap();
        assert_eq!(row.recorded_harness_event_vector, vec![expected; 8]);
        let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&row).unwrap();
        assert!(
            !archive
                .windows(marker.len())
                .any(|bytes| bytes == marker.as_bytes())
        );
    }
}
