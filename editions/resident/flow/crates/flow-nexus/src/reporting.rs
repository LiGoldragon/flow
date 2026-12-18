//! A harness event reaches Flow as `Report.{ FlowId Event }`, sent by the
//! flow's hook through the Flow CLI. It is one Operation, Record.Harness,
//! which appends the event to the events Flow's Memory holds for that flow.
//! A FlowId Flow does not hold is refused as `Refused.UnknownFlow`, never
//! adopted. The owner reads the events back over the meta socket with
//! `ReadEvents`. A `Stopped` event, once answered, lets a launch waiting on
//! it send its next part; when it names the flow's registered session and
//! that session's transcript, it is the flow's turn end: the hand-overs
//! that turn took settle on their receipts, then its rest is recorded, so
//! the rest is the flow's last transition; it writes the flow's context
//! size, and may drain its queue. A `PromptSubmitted` event
//! in the flow's registered session is the seat's word that it took a
//! prompt, which a writer that typed into its pane waits for
//! (`submission`); whose digest is exactly the request a hand-over typed is
//! that request's receipt, and settles it (`after_report`). An event naming
//! another session is kept and acts on nothing.
//!
//! A Claude session /clear ends is a session change, not an exit: its
//! `Cleared` is kept and records nothing else, the flow stays live and its
//! pane open. The `Started` that follows it names the harness's new
//! session, and the flow is rebound to that session; its FlowId stays.

use crate::RunningNexus;
use crate::store::current_seat::RecordsCurrentSeats;
use crate::store::events::RecordsSeatReports;

use crate::generated::transitions::{ClaudeReport, ReportedEvent, ReportsEvents};
use crate::harness_reset::{FencesSeatEvents, SeatWitness};

use crate::store::AnnouncesLaunchChanges;
use crate::store::events::RecordsHarnessEvents;
use crate::store::events::{ProjectsHarnessEventMetadata, RecordedHarnessEvent};
use crate::store::metaflow::SleepsMetaflows;
use crate::store::queue_delivery::{AccountsQueueDelivery, ShowsQueueDelivery};
use crate::store::{ReadsFlowRows, RebindsNativeSession};
use crate::waking::{
    CorrelatesNativeEvents, QueuesSimplifiedAnswers, SimplifiedAnswer, SleepsAndWakesSeats,
};
use meta_signal_flow::{
    EventsRead_Data, QueueDeliveriesRead_Data, QueueDeliveryResolution, QueueDeliveryResolved_Data,
    QueueResolutionRecord, ReadEventsRejected_Data, ReadQueueDeliveriesRejected_Data,
    ResolveQueueDeliveryRejection, ResolverIdentity,
};
use signal_flow::{Address, Event, FlowId, Output, Report_Data};

pub enum ReportAttribution {
    Unattributed,
    Attributed(Option<SeatWitness>),
}

pub trait RecordsReports {
    fn report(&self, report: Report_Data) -> Output {
        self.report_with_attribution(report).0
    }
    /// Captures the incarnation while the report is recorded, not after
    /// the caller's response may have blocked.
    fn report_with_attribution(&self, report: Report_Data) -> (Output, ReportAttribution);
    /// What a recorded report sets going once it is answered: a `Stopped`
    /// flow's context size is written, and its resting seat is handed its
    /// oldest queued request or sleeps when nothing waits for it (see
    /// `waking`). Runs after the
    /// hook has its answer, so the harness never waits on it. A report that
    /// names no harness acts only for a flow no restart bound or holds (see
    /// `harness_reset`).
    #[cfg(test)]
    fn after_report(&self, flow_id: &FlowId, event: &Event);
    /// What a report sets going once its caller was attributed to the
    /// flow's bound seat.
    fn after_attributed_report(
        &self,
        flow_id: &FlowId,
        event: &Event,
        witness: Option<&SeatWitness>,
    );
    fn read_events(&self, flow_id: FlowId) -> meta_signal_flow::Output;
    /// The owner's resolution of one Uncertain hand-over, recorded with the
    /// requesting peer, the reason and the time. Never run by Flow itself.
    fn resolve_queue_delivery(
        &self,
        resolution: QueueDeliveryResolution,
        resolver: ResolverIdentity,
    ) -> meta_signal_flow::Output;
    /// Every hand-over of the metaflow's queue that did not settle, with
    /// its standing: what an Uncertain one waits on is readable here.
    fn read_queue_deliveries(&self, address: Address) -> meta_signal_flow::Output;
}

impl RecordsReports for RunningNexus {
    fn report_with_attribution(&self, report: Report_Data) -> (Output, ReportAttribution) {
        use crate::generated::memory::{Event as StateReport, SeatActivity};
        use crate::store::current_seat::SeatEvent;
        use crate::store::events::EventRecording;
        let Report_Data {
            flow_id,
            event,
            process_option,
        } = report;
        let result = self.store.record_seat_report(&flow_id.0, event, |event| {
            if !self.report_acts(&flow_id.0, process_option.as_ref()) {
                return (None, ReportAttribution::Unattributed);
            }
            let witness = self.seat_witness(&flow_id.0);
            if !self.witness_holds(&flow_id.0, witness.as_ref()) {
                return (None, ReportAttribution::Unattributed);
            }
            let typed = self.claude_event(ClaudeReport {
                flow_id: flow_id.clone(),
                hook_event: event.clone(),
            });
            let state_event = match typed {
                Some(StateReport::Working(_)) => Some(SeatEvent::Activity(SeatActivity::Working)),
                Some(StateReport::Idle(_)) => Some(match event {
                    Event::Stopped(stop) => SeatEvent::Stopped(stop.background_work.clone()),
                    _ => SeatEvent::Activity(SeatActivity::Resting),
                }),
                Some(StateReport::Ended) => Some(SeatEvent::Ended),
                _ => None,
            };
            (state_event, ReportAttribution::Attributed(witness))
        });
        match result {
            Ok((EventRecording::Recorded, Some(attribution))) => (Output::Reported, attribution),
            Ok((EventRecording::UnknownFlow, _)) => (
                Output::Refused(signal_flow::Refusal::Unknown(
                    signal_flow::Unknown_Data::FlowId(flow_id),
                )),
                ReportAttribution::Unattributed,
            ),
            // signal-flow 9.0.0 names no persistence refusal for Report.
            _ => {
                eprintln!("flow-nexus: Report for {} was not recorded", flow_id.0);
                (
                    Output::Refused(signal_flow::Refusal::Unknown(
                        signal_flow::Unknown_Data::FlowId(flow_id),
                    )),
                    ReportAttribution::Unattributed,
                )
            }
        }
    }

    #[cfg(test)]
    fn after_report(&self, flow_id: &FlowId, event: &Event) {
        let witness = self.seat_witness(&flow_id.0);
        if self.report_acts(&flow_id.0, None) {
            self.after_attributed_report(flow_id, event, witness.as_ref());
        } else {
            eprintln!(
                "flow-nexus: a report for flow {flow_id} names no harness of its bound seat; it acts on nothing",
                flow_id = flow_id.0
            );
        }
    }

    fn after_attributed_report(
        &self,
        flow_id: &FlowId,
        event: &Event,
        witness: Option<&SeatWitness>,
    ) {
        if !self.witness_holds(&flow_id.0, witness) {
            return;
        }
        // A foreign Stop remains raw audit. It is not a cue to reconcile,
        // submit, announce a turn end, or spend work owed by the bound seat.
        if let Event::Stopped(stop) = event
            && !self.correlated_stop(&flow_id.0, stop)
        {
            return;
        }
        if let Ok(Some(node)) = self.store.flow_node(&flow_id.0) {
            crate::seat_observation::ObservesCurrentSeats::observe_returning_source(self, &node);
        }
        if matches!(
            self.store.current_seat(&flow_id.0),
            Err(_) | Ok(crate::store::current_seat::CurrentSeatRead::NoRecord)
        ) {
            return;
        }
        // A prompt the flow's own session took is first the seat's word of
        // a submission: a writer that typed it waits for it, holding the
        // gate the settlement below takes, so it is witnessed before
        // anything here waits.
        if let Event::PromptSubmitted(prompt) = event
            && self.correlated_prompt(&flow_id.0, prompt)
            && let Some(session) = prompt
                .native_session_id_option
                .as_ref()
                .map(|value| value.0.as_str())
        {
            use crate::submission::{SeatSubmission, WitnessesSubmissions};
            self.seat_submissions.witness(
                session,
                SeatSubmission::Prompt(prompt.prompt_sha256.clone().0),
            );
        }
        if let Event::Started(Some(session)) = event {
            self.follow_cleared_session(flow_id, &session.0);
        }
        // Every report of a Claude flow has its transcript read for a
        // compaction its harness made on its own; SessionStart follows one
        // at once.
        crate::compacting::WatchesCompactions::watch_claude_compactions(self, &flow_id.0);
        // Receipt settlement and a reported transition belong to one
        // dispatch: a Soft admission must see the committed native rest
        // only after the previous turn's receipt has settled.
        let committed_rest = if matches!(event, Event::ToolUsed(_)) {
            false
        } else {
            let _turn = self
                .dispatch_gate
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            self.witness_holds(&flow_id.0, witness)
                && self
                    .claude_event(ClaudeReport {
                        flow_id: flow_id.clone(),
                        hook_event: event.clone(),
                    })
                    .is_some_and(|typed| {
                        let rests = matches!(typed, crate::generated::memory::Event::Idle(_));
                        self.report_event(ReportedEvent {
                            flow_id: flow_id.clone(),
                            event: typed,
                        }) && rests
                    })
        };
        // A resume at rest needs no second Stop for its queued work.
        if committed_rest
            && matches!(event, Event::Started(_))
            && let Ok(Some(metaflow)) = self.store.metaflow_awake_as(&flow_id.0)
        {
            self.drain_awake(&metaflow.address);
        }
        match event {
            // A prompt the flow's own session took was its writer's word
            // above, and settles nothing more.
            Event::PromptSubmitted(_) => {}
            // The flow's own Claude session ended: it has exited, its locks
            // go with it, and a Maintained metaflow is owed its successor.
            // Observe's Gone remains the fallback for an exit no hook
            // reports.
            Event::Ended(session) => {
                let own = self
                    .store
                    .flow_node(&flow_id.0)
                    .ok()
                    .flatten()
                    .is_some_and(|node| {
                        node.harness_kind == signal_flow::HarnessKind::Claude
                            && !node.session_id.0.is_empty()
                            && session.as_ref().map(|session| session.0.as_str())
                                == Some(node.session_id.0.as_str())
                    });
                if own {
                    crate::observe_agent::RecordsWitnessedExit::exited_as_witnessed_by(
                        self, &flow_id.0, witness,
                    );
                } else {
                    eprintln!(
                        "flow-nexus: flow {flow_id} reported a session end not its own: {session:?}",
                        flow_id = flow_id.0
                    );
                }
            }
            Event::Stopped(stop) => {
                // A launch sending its first message in parts waits on a
                // Stop before its next part.
                self.store.launch_changes.announce();
                if self.correlated_stop(&flow_id.0, stop) {
                    // A Stop in the flow's own session ends a turn, whatever
                    // background work it names.
                    crate::turn_ends::RecordsTurnEnd::turn_ended(self, &flow_id.0);
                    // A simplified seat's answer is read from its own
                    // transcript once its input is received there: the
                    // payloads typed into it were settled above, before the
                    // rest, since the prompt's hook may have reported before
                    // Claude wrote its user row.
                    let answer = {
                        let _turn = self
                            .dispatch_gate
                            .lock()
                            .unwrap_or_else(|poisoned| poisoned.into_inner());
                        self.queue_simplified_answer(&flow_id.0)
                    };
                    let later = "it is looked for again at the seat's next rest or drain";
                    match &answer {
                        SimplifiedAnswer::NoneOwed => {}
                        SimplifiedAnswer::Queued { recipient, .. } => eprintln!(
                            "flow-nexus: simplified answer of {flow_id} queued to {:?} {} {:?}",
                            recipient.aspect,
                            recipient.topic.0,
                            recipient.model,
                            flow_id = flow_id.0
                        ),
                        SimplifiedAnswer::Kept { .. } => eprintln!(
                            "flow-nexus: simplified answer of {flow_id} kept for its caller",
                            flow_id = flow_id.0
                        ),
                        SimplifiedAnswer::InputUnreceived { .. } => eprintln!(
                            "flow-nexus: simplified answer of {flow_id} not queued at its Stop: its input is not yet Delivered; {later}",
                            flow_id = flow_id.0
                        ),
                        SimplifiedAnswer::TurnUnanswered { .. } => eprintln!(
                            "flow-nexus: simplified answer of {flow_id} not queued at its Stop: its transcript shows no ended answer; {later}",
                            flow_id = flow_id.0
                        ),
                        SimplifiedAnswer::Undelivered { .. } => eprintln!(
                            "flow-nexus: simplified answer of {flow_id} refused by the store: its recipient is unknown or its receipt changed; {later}",
                            flow_id = flow_id.0
                        ),
                        SimplifiedAnswer::StoreRefused => eprintln!(
                            "flow-nexus: simplified answer of {flow_id} not queued at its Stop: the store refused; {later}",
                            flow_id = flow_id.0
                        ),
                    }
                    if committed_rest
                        && let Some(session) = &stop.native_session_id_option
                        && matches!(
                            self.settle_native_rest(&flow_id.0, &session.0),
                            crate::waking::AtStop::Kept(crate::waking::KeptAtStop::NotResting(_))
                        )
                    {
                        use crate::rest_watching::RemembersPendingRest;
                        self.remember_pending_rest(&flow_id.0, &session.0);
                    }
                } else {
                    eprintln!(
                        "flow-nexus: a Stop reported for flow {flow_id} names session {:?}, not its own; it settles nothing",
                        stop.native_session_id_option,
                        flow_id = flow_id.0
                    );
                }
            }
            // A cleared session is not an exit: the harness goes on in the
            // session the next Started names.
            Event::ToolUsed(_) => {
                use crate::store::context::NamesFlowModel;
                use crate::store::context_warnings::ReadsContextWarningConfiguration;
                let observes = match self.store.flow_model(&flow_id.0) {
                    Ok(Some(model)) => {
                        matches!(self.store.context_warning_policy(&model), Ok(Some(_)))
                    }
                    Ok(None) | Err(_) => false,
                };
                if observes {
                    crate::context_warnings::ObservesClaudeContext::observe_claude_context(
                        self, &flow_id.0,
                    );
                }
                if let Some(typed) = self.claude_event(ClaudeReport {
                    flow_id: flow_id.clone(),
                    hook_event: event.clone(),
                }) {
                    self.report_event(ReportedEvent {
                        flow_id: flow_id.clone(),
                        event: typed,
                    });
                }
            }
            Event::Started(_) | Event::Cleared(_) => {}
        }
    }

    fn read_events(&self, flow_id: FlowId) -> meta_signal_flow::Output {
        match self.store.events(&flow_id.0) {
            Ok(Some(event_vector)) => meta_signal_flow::Output::EventsRead(EventsRead_Data {
                flow_id,
                harness_event_metadata_vector: event_vector
                    .iter()
                    .map(ProjectsHarnessEventMetadata::metadata)
                    .collect(),
            }),
            Ok(None) => {
                meta_signal_flow::Output::ReadEventsRejected(ReadEventsRejected_Data::UnknownFlow)
            }
            Err(_) => {
                meta_signal_flow::Output::ReadEventsRejected(ReadEventsRejected_Data::StoreRefused)
            }
        }
    }

    fn resolve_queue_delivery(
        &self,
        resolution: QueueDeliveryResolution,
        resolver: ResolverIdentity,
    ) -> meta_signal_flow::Output {
        let rejected = |rejection: meta_signal_flow::ResolveQueueDeliveryRejection| {
            meta_signal_flow::Output::ResolveQueueDeliveryRejected(
                crate::message_projection::ProjectsQueueRejection::visible_queue_rejection(
                    rejection,
                ),
            )
        };
        let Some(unix_seconds) = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .ok()
            .and_then(|elapsed| i64::try_from(elapsed.as_secs()).ok())
        else {
            return rejected(ResolveQueueDeliveryRejection::StoreRefused);
        };
        let record = QueueResolutionRecord {
            queue_resolution_outcome: resolution.queue_resolution_outcome.clone(),
            resolver_identity: resolver,
            queue_resolution_reason: resolution.queue_resolution_reason.clone(),
            unix_seconds: meta_signal_flow::UnixSeconds(unix_seconds),
        };
        match self
            .store
            .resolve_uncertain_delivery(&resolution.queue_attempt_id.0, record)
        {
            Ok(Ok(attempt)) => {
                eprintln!(
                    "flow-nexus: a queued delivery was resolved {:?} by the owner",
                    resolution.queue_resolution_outcome
                );
                meta_signal_flow::Output::QueueDeliveryResolved(QueueDeliveryResolved_Data {
                    address: attempt.address,
                    visible_queue_delivery_resolution:
                        crate::message_projection::ProjectsQueueResolution::visible_queue_resolution(
                            &resolution,
                        ),
                })
            }
            Ok(Err(refusal)) => rejected(refusal),
            Err(_) => rejected(ResolveQueueDeliveryRejection::StoreRefused),
        }
    }

    fn read_queue_deliveries(&self, address: Address) -> meta_signal_flow::Output {
        let rejected = |rejection| meta_signal_flow::Output::ReadQueueDeliveriesRejected(rejection);
        match self.store.metaflow(&address) {
            Ok(Some(_)) => {}
            Ok(None) => return rejected(ReadQueueDeliveriesRejected_Data::UnknownAddress),
            Err(_) => return rejected(ReadQueueDeliveriesRejected_Data::StoreRefused),
        }
        let Ok(attempts) = self.store.unsettled_deliveries(&address) else {
            return rejected(ReadQueueDeliveriesRejected_Data::StoreRefused);
        };
        let visible_queue_delivery_vector = attempts
            .into_iter()
            .filter_map(ShowsQueueDelivery::queue_delivery)
            .map(|attempt| {
                crate::message_projection::ProjectsQueueDelivery::visible_queue_delivery(
                    &attempt, &address,
                )
            })
            .collect();
        meta_signal_flow::Output::QueueDeliveriesRead(QueueDeliveriesRead_Data {
            address,
            visible_queue_delivery_vector,
        })
    }
}

/// A Claude flow whose harness goes on in a new session after /clear.
trait FollowsClearedSession {
    /// A `Started` naming `session` that follows the flow's own `Cleared`
    /// rebinds the live Claude flow to `session`: the last start or end
    /// reported before it is the clear of the session the flow is bound
    /// to. Any other start rebinds nothing.
    fn follow_cleared_session(&self, flow_id: &FlowId, session: &str);
}

impl FollowsClearedSession for RunningNexus {
    fn follow_cleared_session(&self, flow_id: &FlowId, session: &str) {
        let Ok(Some(node)) = self.store.flow_node(&flow_id.0) else {
            return;
        };
        if node.harness_kind != signal_flow::HarnessKind::Claude
            || node.session_id.0.is_empty()
            || node.session_id.0 == session
        {
            return;
        }
        let Ok(Some(events)) = self.store.events(&flow_id.0) else {
            return;
        };
        let cleared_own = events
            .iter()
            .rev()
            .skip(1)
            .find_map(|earlier| match earlier {
                RecordedHarnessEvent::Cleared(cleared) => Some(
                    cleared.as_ref().map(|cleared| cleared.0.as_str())
                        == Some(node.session_id.0.as_str()),
                ),
                RecordedHarnessEvent::Started(_) | RecordedHarnessEvent::Ended(_) => Some(false),
                RecordedHarnessEvent::ToolUsed(_)
                | RecordedHarnessEvent::Stopped(_)
                | RecordedHarnessEvent::PromptSubmitted(_) => None,
            })
            .unwrap_or(false);
        if !cleared_own {
            return;
        }
        match self
            .store
            .rebind_native_session(&flow_id.0, &node.session_id.0, session)
        {
            Ok(true) => crate::compacting::WatchesCompactions::session_rebound(self, &flow_id.0),
            Ok(false) => {}
            Err(error) => eprintln!(
                "flow-nexus: flow {flow_id} was not rebound to its new session {session}: {error:?}",
                flow_id = flow_id.0
            ),
        }
    }
}
