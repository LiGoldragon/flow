//! Exact-owner recovery can carry a historically uncertain request only if
//! the incumbent was independently observed reading it in its own startup.

use crate::RunningNexus;
use crate::composition::RendersQueuedWork;
use crate::handover::FramesOpenRequests;
use crate::herdr::launch::{ObservesStartupWithLastPart, StartupProgress};
use crate::store::ReadsLaunchAttempt;
use crate::store::down::ExactOwnerRecovery;
use datom_codec::{Actualizing, Budget, Potential};
use flow_ethos::{FlowId, RequestId};
use signal_flow::{HarnessKind, LaunchAttemptPhase, PromptDeliveryResult, Reading, SessionId};

pub(crate) struct AuthenticatedStartupCarry {
    flow_id: FlowId,
    session: SessionId,
    readings: Vec<Reading>,
}

pub(crate) trait ProvesStartupCarry {
    fn proves(&self, recovery: &ExactOwnerRecovery, id: &RequestId, reading: &Reading) -> bool;
}

trait NamesReadingId {
    fn answerable_id(&self) -> Option<&RequestId>;
}

impl NamesReadingId for Reading {
    fn answerable_id(&self) -> Option<&RequestId> {
        match self {
            Self::Task(task) => Some(&task.request_id),
            Self::Question(question) => Some(&question.request_id),
            _ => None,
        }
    }
}

impl ProvesStartupCarry for AuthenticatedStartupCarry {
    fn proves(&self, recovery: &ExactOwnerRecovery, id: &RequestId, reading: &Reading) -> bool {
        if self.flow_id.0 != recovery.order.predecessor.0 || self.session != recovery.session {
            return false;
        }
        let mut matching = self
            .readings
            .iter()
            .filter(|carried| carried.answerable_id() == Some(id));
        matching.next() == Some(reading) && matching.next().is_none()
    }
}

trait ReadsStartupCarry {
    fn carried_readings(&self, predecessor: &FlowId) -> Option<Vec<Reading>>;
}

impl ReadsStartupCarry for str {
    fn carried_readings(&self, predecessor: &FlowId) -> Option<Vec<Reading>> {
        let frame = format!("{}\n", predecessor.open_requests_line());
        let delimited = format!("\n{frame}");
        let text = self
            .rsplit_once(delimited.as_str())
            .map(|(_, after)| after)
            .or_else(|| self.strip_prefix(frame.as_str()))?;

        // The reader cannot spend more steps than the authenticated text
        // has bytes. The maximum recursion here is bounded by the shape of
        // Reading (vector, variant, positional body and sender).
        let bound = text.len();
        let readings = Potential::<Vec<Reading>>::from(text.to_owned())
            .actualize(&mut Budget {
                remaining: i64::try_from(bound).ok()?,
                reader: protos::ReaderBudget::try_from(bound).ok()?,
                depth: 0,
                maximum_depth: 32,
            })
            .ok()?;
        (readings.as_slice().prompt_text() == text).then_some(readings)
    }
}

pub(crate) trait ObservesRecoveryCarry {
    fn recovery_carry(&self, recovery: &ExactOwnerRecovery) -> Option<AuthenticatedStartupCarry>;
}

impl ObservesRecoveryCarry for RunningNexus {
    fn recovery_carry(&self, recovery: &ExactOwnerRecovery) -> Option<AuthenticatedStartupCarry> {
        let owner = FlowId(recovery.order.predecessor.0.clone());
        let requests = self.store.launch_requests_bound_to(&owner.0).ok()?;
        let [request] = requests.as_slice() else {
            return None;
        };
        let attempt = self.store.launch_attempt(request).ok()??;
        if attempt.launch_attempt_phase != LaunchAttemptPhase::PromptObserved
            || attempt.launch_profile.address != recovery.order.address
        {
            return None;
        }
        let binding = attempt.native_launch_binding_option?;
        let intent = attempt.prompt_delivery_intent_option?;
        let PromptDeliveryResult::Observed(receipt) = attempt.prompt_delivery_result_option? else {
            return None;
        };
        let predecessor = attempt.launch_profile.flow_id_option?;
        if binding.harness_kind != HarnessKind::Codex
            || binding.flow_id != owner
            || binding.native_session_id.0 != recovery.session.0
            || intent.harness_kind != HarnessKind::Codex
            || intent.launch_request_id != binding.launch_request_id
            || intent.flow_id != binding.flow_id
            || intent.native_session_id != binding.native_session_id
            || intent.herdr_pane_binding != binding.herdr_pane_binding
            || intent.prompt_sha256 != attempt.prompt_sha256
        {
            return None;
        }
        let mut final_part = String::new();
        let StartupProgress::Received(readback) = self
            .herdr
            .observe_startup(&intent, Some(&mut final_part))
            .ok()?
        else {
            return None;
        };
        if readback != receipt {
            return None;
        }
        Some(AuthenticatedStartupCarry {
            flow_id: owner,
            session: recovery.session.clone(),
            readings: final_part.carried_readings(&predecessor)?,
        })
    }
}

#[cfg(test)]
pub(crate) trait FixturesStartupCarry {
    fn carried(recovery: &ExactOwnerRecovery, readings: Vec<Reading>) -> Self;
}

#[cfg(test)]
impl FixturesStartupCarry for AuthenticatedStartupCarry {
    fn carried(recovery: &ExactOwnerRecovery, readings: Vec<Reading>) -> Self {
        Self {
            flow_id: FlowId(recovery.order.predecessor.0.clone()),
            session: recovery.session.clone(),
            readings,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_carried_vector_retains_sender_id_kind_minutes_and_multiline_text() {
        let predecessor = FlowId("111111".into());
        let frame = predecessor.open_requests_line();
        let request_id = RequestId("a7pn".into());
        let reading = Reading::Task(signal_flow::Reading_Task_Data {
            message_sender: flow_ethos::MessageSender::Flow,
            request_id: request_id.clone(),
            minutes: flow_ethos::Minutes(42),
            string: "two\nlines".into(),
        });
        let datom = [reading].as_slice().prompt_text();
        let actual = format!("first part of the message\n\n{frame}\n{datom}");
        let reads = actual
            .carried_readings(&predecessor)
            .expect("carried vector");
        assert_eq!(reads.as_slice().prompt_text(), datom);
        assert_eq!(reads[0].answerable_id(), Some(&request_id));
        assert!(actual.carried_readings(&FlowId("222222".into())).is_none());
        assert!(
            format!("{actual}\nmore")
                .carried_readings(&predecessor)
                .is_none()
        );
        assert!(
            format!("{frame}\n{datom}{datom}")
                .carried_readings(&predecessor)
                .is_none()
        );
    }
}
