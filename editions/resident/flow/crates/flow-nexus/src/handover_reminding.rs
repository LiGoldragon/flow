//! Scheduling decisions for handover warning reminders.
//!
//! This module has no privileged delivery path. Callers hand its returned
//! message to ordinary logical admission, exactly as any other Notice.

use crate::store::handover_reminders::{HandoverReminder, HandoverReminderRules};
use meta_signal_flow::RefreshMode;

/// One due reminder is admitted through the ordinary delivery machinery.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandoverReminderNotice {
    pub address: signal_flow::Address,
    pub text: String,
    pub generation: i64,
}

pub trait DecidesHandoverReminder {
    /// Returns the notice only at or after its due instant. The caller must
    /// durably advance the row after successful ordinary admission.
    fn notice_if_due(&self, now: i64) -> Option<HandoverReminderNotice>;
    /// Anchors every repeat to the first warning moment, not to delivery time.
    fn advanced_due(&self) -> Option<i64>;
    fn advanced(&self) -> Option<HandoverReminder>;
}
/// The investigated faculty identifies whose configured warning this is.
trait AttributesHandoverWarning {
    fn attributed_warning(&self, text: &str) -> String;
}

impl AttributesHandoverWarning for flow_ethos::Faculty {
    fn attributed_warning(&self, text: &str) -> String {
        use datom_codec::Datomizable;
        use protos::{Compactable, Protosizable};
        format!(
            "{}\n{text}",
            self.datomize(Vec::new()).protosize().compact()
        )
    }
}

impl DecidesHandoverReminder for HandoverReminder {
    fn notice_if_due(&self, now: i64) -> Option<HandoverReminderNotice> {
        (self.sent.0 == 0 && now >= self.next_due.0).then(|| HandoverReminderNotice {
            address: self.address.clone(),
            text: self.reminder_text.clone().0,
            generation: self.handover_generation.0,
        })
    }
    fn advanced_due(&self) -> Option<i64> {
        self.next_due().ok()
    }
    fn advanced(&self) -> Option<HandoverReminder> {
        let mut next = self.clone();
        next.sent = crate::generated::memory::Sent(next.sent.0.checked_add(1)?);
        next.next_due = crate::generated::memory::NextDue(next.next_due().ok()?);
        Some(next)
    }
}

/// The complete observation needed to open or close one warning window.
/// The live flow supplies this from its latest Stop and current handover row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandoverWindowObservation {
    pub address: signal_flow::Address,
    pub generation: i64,
    pub model_name: String,
    pub refresh_threshold: i64,
    pub warning_share_left: i64,
    pub context_tokens: i64,
    pub current_flow_id: String,
    pub touched_flow_id: Option<String>,
    /// Result of the authoritative `HoldsHandovers::handover_green` check.
    pub green: bool,
    pub reminder_text: String,
}

pub trait DiscoversHandoverWindow {
    fn warning_window_opens(&self) -> bool;
    fn warning_window_is_current(&self) -> bool;
}
impl DiscoversHandoverWindow for HandoverWindowObservation {
    fn warning_window_opens(&self) -> bool {
        HandoverReminder::warning_open(
            self.refresh_threshold,
            self.warning_share_left,
            self.context_tokens,
        ) && self.context_tokens >= 0
    }
    fn warning_window_is_current(&self) -> bool {
        self.warning_window_opens() && !self.green
    }
}

/// Runtime capability used by the reminder tick. The caller supplies the
/// clock so retry/reopen tests can exercise exact boundaries without sleeping.
/// Warning eligibility is separate from authority to launch a successor.
trait PermitsHandoverWarnings {
    fn handover_warning_mode(
        &self,
        address: &signal_flow::Address,
    ) -> Result<Option<RefreshMode>, crate::store::StoreError>;
}

impl PermitsHandoverWarnings for crate::RunningNexus {
    fn handover_warning_mode(
        &self,
        address: &signal_flow::Address,
    ) -> Result<Option<RefreshMode>, crate::store::StoreError> {
        use crate::store::metaflow_declaration::ReadsMetaflowDeclarations;
        use crate::store::successor::ReadsContinuity;
        if self.store.continuity(address)? == meta_signal_flow::Continuity::OneShot {
            return Ok(None);
        }
        self.store.refresh_mode(address).map(Some)
    }
}

pub trait RemindsHandoverCallers {
    fn send_due_handover_reminders(&self, now: i64);
}

impl RemindsHandoverCallers for crate::RunningNexus {
    fn send_due_handover_reminders(&self, now: i64) {
        use crate::store::ManagesMetaflowState;
        use crate::store::context::{NamesFlowModel, RecordsContextSize};
        use crate::store::context_warnings::ReadsContextWarningConfiguration;
        use crate::store::handover::HoldsHandovers;
        use crate::store::handover_configuration::ReadsHandoverConfiguration;
        use crate::store::handover_reminders::{
            HandoverReminderRules, OpensHandoverReminder, SchedulesHandoverReminders,
        };
        use crate::store::logical_delivery::RecordsLogicalDeliveries;
        use crate::waking::SleepsAndWakesSeats;
        use meta_signal_flow::HandoverPoliciesConfiguration;
        use signal_flow::{Message, Request};
        // Discover warning windows from every awake metaflow before reading
        // due rows. All inputs are durable Memory observations.
        let Ok(metaflows) = self.store.list_metaflows() else {
            return;
        };
        let Ok(configuration) = self.store.handover_policies() else {
            return;
        };
        let HandoverPoliciesConfiguration::Configured(policies) = configuration else {
            return;
        };
        {
            // The Stop path and the timer worker discover schedules alike.
            // Serializing discovery with notice admission prevents an
            // earlier absent read from replacing an admitted schedule.
            let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
            for metaflow in metaflows {
                let flow_ethos::State::Awake(flow_id) = metaflow.state else {
                    continue;
                };
                let Ok(Some(mode)) = self.handover_warning_mode(&metaflow.address) else {
                    continue;
                };
                let manual = mode == RefreshMode::Manual;
                let Ok(Some(model_name)) = self.store.flow_model(&flow_id.0) else {
                    continue;
                };
                if !manual && !matches!(self.store.context_warning_policy(&model_name), Ok(None)) {
                    continue;
                }
                let Some(policy) = policies.iter().find(|p| p.model_name.0 == model_name) else {
                    continue;
                };
                let Ok(Some(refresh)) = self.store.configured_threshold(&model_name) else {
                    continue;
                };
                let Ok(Some(tokens)) = self.store.context_size(&flow_id.0) else {
                    continue;
                };
                let Ok(live) = self
                    .store
                    .ensure_live_handover(&metaflow.address, &flow_id.0)
                else {
                    continue;
                };
                let generation = live.handover_generation;
                let Ok(green) = self.store.handover_green(
                    &metaflow.address,
                    &flow_id.0,
                    refresh.refresh_threshold.0,
                ) else {
                    continue;
                };
                let existing = self
                    .store
                    .handover_reminder(&metaflow.address, generation.0)
                    .ok()
                    .flatten();
                // Keep the durable once-only witness for this flow, including
                // when its warning window closes and later opens again.
                if existing
                    .as_ref()
                    .is_some_and(|reminder| reminder.sent.0 > 0)
                {
                    continue;
                }
                if !manual && green {
                    if existing.is_some() {
                        let _ = self
                            .store
                            .close_handover_reminder(&metaflow.address, generation.0);
                    }
                    continue;
                }
                let due = if manual {
                    tokens >= refresh.refresh_threshold.0
                } else {
                    HandoverReminder::warning_open(
                        refresh.refresh_threshold.0,
                        policy.warning_share_left.0,
                        tokens,
                    )
                };
                if !due {
                    if existing.is_some() {
                        let _ = self
                            .store
                            .close_handover_reminder(&metaflow.address, generation.0);
                    }
                    continue;
                }
                if existing.is_none() {
                    let Ok(reminder) = HandoverReminder::open_handover_reminder(
                        metaflow.address.clone(),
                        generation.0,
                        model_name,
                        now,
                        policy.every_minutes.0,
                        policy.reminder_text.0.clone(),
                    ) else {
                        continue;
                    };
                    let _ = self.store.hold_handover_reminder(reminder);
                }
            }
        }
        let Ok(due) = self.store.due_handover_reminders(now) else {
            return;
        };
        for mut reminder in due {
            let mode = match self.handover_warning_mode(&reminder.address) {
                Ok(Some(mode)) => mode,
                Ok(None) => {
                    let _ = self
                        .store
                        .close_handover_reminder(&reminder.address, reminder.handover_generation.0);
                    continue;
                }
                Err(_) => continue,
            };
            let manual = mode == RefreshMode::Manual;
            let Ok(Some(live)) = self.store.handover_memory(&reminder.address) else {
                continue;
            };
            if live.handover_generation != reminder.handover_generation
                || live.flow_id_option.is_none()
            {
                let _ = self
                    .store
                    .close_handover_reminder(&reminder.address, reminder.handover_generation.0);
                continue;
            }
            let Some(flow_id) = live.flow_id_option.as_ref() else {
                continue;
            };
            let Ok(Some(model_name)) = self.store.flow_model(&flow_id.0) else {
                continue;
            };
            let Ok(Some(refresh)) = self.store.configured_threshold(&model_name) else {
                continue;
            };
            let Ok(Some(tokens)) = self.store.context_size(&flow_id.0) else {
                continue;
            };
            let Some(policy) = policies.iter().find(|p| p.model_name.0 == model_name) else {
                continue;
            };
            if manual {
                if tokens < refresh.refresh_threshold.0 {
                    continue;
                }
            } else if !matches!(self.store.context_warning_policy(&model_name), Ok(None))
                || !HandoverReminder::warning_open(
                    refresh.refresh_threshold.0,
                    policy.warning_share_left.0,
                    tokens,
                )
            {
                continue;
            }

            // A pending schedule is durable, but the warning's wording is
            // the current policy, not the words that originally opened it.
            reminder.reminder_text = policy.reminder_text.clone();
            let source = reminder.address.clone();
            let admit = |address, message, advanced| {
                let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
                if !matches!(self.handover_warning_mode(&source), Ok(Some(current)) if current == mode)
                {
                    return false;
                }
                matches!(
                    self.store
                        .accept_handover_reminder(address, message, advanced),
                    Ok(signal_flow::PrivateSendResponse::SendAccepted(_))
                )
            };

            if let Some(base) = reminder.notice_if_due(now) {
                let Some(mut advanced) = reminder.advanced() else {
                    continue;
                };
                if manual {
                    // The investigator's own admission is due immediately.
                    advanced.next_due = reminder.next_due;
                }
                let accepted = admit(
                    &source,
                    Message::MiddleAbrupt(Request::Notice(base.text)),
                    advanced.clone(),
                );
                if !accepted {
                    continue;
                }
                self.wake_due(reminder.address.clone());
                reminder = advanced;
            }
            if manual && reminder.sent.0 == 1 {
                use crate::store::faculties::ReadsFaculties;
                let Ok(Some(investigator)) = self.store.configured_investigator() else {
                    continue;
                };
                if investigator == reminder.address {
                    continue;
                }
                let Ok(Some(faculty)) = self.store.faculty_name(&reminder.address) else {
                    continue;
                };
                let Some(advanced) = reminder.advanced() else {
                    continue;
                };
                if admit(
                    &investigator,
                    Message::Soft(Request::Notice(
                        faculty.attributed_warning(&reminder.reminder_text.0),
                    )),
                    advanced,
                ) {
                    self.wake_due(investigator);
                }
            }
        }
    }
}
