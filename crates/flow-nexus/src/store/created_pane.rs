//! Durable one-shot launch pane recording, reconciled from e41621a.
use super::writer_version::StampsWrites as _;
use super::*;
pub(crate) use crate::generated::memory::StoredLaunchPane;
use signal_flow::HerdrPaneBinding;

impl EngineRecord for StoredLaunchPane {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.herdr_pane_binding.launch_request_id.clone().0)
    }
}

/// Records the exact pane created for an intent before the harness is asked
/// to start. The ordinary record is one-shot; only an exact implicit Start
/// with positive pre-Spawn pane absence may consume it and record a replacement.
pub trait RecordsCreatedLaunchPane {
    fn record_created_launch_pane(&self, pane: HerdrPaneBinding) -> Result<bool, StoreError>;
    fn request_harness_start(
        &self,
        launch_request_id: &str,
    ) -> Result<Option<HerdrPaneBinding>, StoreError>;
    fn orphan_launch_pane(&self, launch_request_id: &str) -> Result<bool, StoreError>;
    /// Consume the authority of a positively absent pre-Spawn pane before a
    /// retry can Open. The caller holds the exact launch-effect lease.
    fn consume_absent_implicit_pane(&self, pane: &HerdrPaneBinding) -> Result<bool, StoreError>;
    /// The invocation that consumed the old pane may record the result of
    /// its one Open. A later invocation must not use the orphan as evidence.
    fn record_reopened_implicit_pane(
        &self,
        old: &HerdrPaneBinding,
        new: HerdrPaneBinding,
    ) -> Result<bool, StoreError>;
}

/// Reads only a recoverable created pane. An orphan remains durable but is
/// intentionally not returned as a candidate for another external attempt.
pub trait ReadsCreatedLaunchPane {
    fn recoverable_launch_pane(
        &self,
        launch_request_id: &str,
    ) -> Result<Option<HerdrPaneBinding>, StoreError>;
    /// The exact pane recorded for this request, including evidence that
    /// was marked not to be used for binding recovery. Not authority to close.
    fn recorded_launch_pane(
        &self,
        launch_request_id: &str,
    ) -> Result<Option<HerdrPaneBinding>, StoreError>;
    fn launch_pane_custody(
        &self,
        launch_request_id: &str,
    ) -> Result<Option<StoredLaunchPane>, StoreError>;
}

impl RecordsCreatedLaunchPane for FlowStore {
    fn record_created_launch_pane(&self, pane: HerdrPaneBinding) -> Result<bool, StoreError> {
        let Some(attempt) = self.stored_launch_attempt(&pane.launch_request_id.0)? else {
            return Ok(false);
        };
        if attempt.launch_attempt.launch_attempt_phase
            != LaunchAttemptPhase::NativeLaunchIntentRecorded
            || self
                .stored_launch_pane(&pane.launch_request_id.0)?
                .is_some()
        {
            return Ok(false);
        }
        #[cfg(test)]
        if crate::test_faults::InjectsCrashes::refused_now(
            &self.faults,
            crate::test_faults::RefusedWrite::CreatedLaunchPane,
        ) {
            return Err(StoreError::StateInvariant);
        }
        self.engine.assert(Assertion::new(
            self.launch_panes,
            StoredLaunchPane {
                herdr_pane_binding: pane,
                harness_start_requested: crate::generated::memory::HarnessStartRequested(false),
                orphaned: crate::generated::memory::Orphaned(false),
            },
        ))?;
        Ok(true)
    }

    fn request_harness_start(
        &self,
        launch_request_id: &str,
    ) -> Result<Option<HerdrPaneBinding>, StoreError> {
        let Some(mut stored) = self.stored_launch_pane(launch_request_id)? else {
            return Ok(None);
        };
        if stored.orphaned.0 || stored.harness_start_requested.0 {
            return Ok(None);
        }
        stored.harness_start_requested = crate::generated::memory::HarnessStartRequested(true);
        let pane = stored.herdr_pane_binding.clone();
        self.mutate_launch_pane(stored)?;
        Ok(Some(pane))
    }

    fn orphan_launch_pane(&self, launch_request_id: &str) -> Result<bool, StoreError> {
        let Some(mut stored) = self.stored_launch_pane(launch_request_id)? else {
            return Ok(false);
        };
        if stored.orphaned.0 {
            return Ok(true);
        }
        stored.orphaned = crate::generated::memory::Orphaned(true);
        self.mutate_launch_pane(stored)?;
        Ok(true)
    }

    fn consume_absent_implicit_pane(&self, pane: &HerdrPaneBinding) -> Result<bool, StoreError> {
        let _state = self
            .transitions_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let Some(mut stored) = self.pre_spawn_implicit_pane(pane)? else {
            return Ok(false);
        };
        if stored.orphaned.0 {
            return Ok(false);
        }
        stored.orphaned.0 = true;
        self.mutate_launch_pane(stored)?;
        Ok(true)
    }

    fn record_reopened_implicit_pane(
        &self,
        old: &HerdrPaneBinding,
        new: HerdrPaneBinding,
    ) -> Result<bool, StoreError> {
        let _state = self
            .transitions_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let Some(mut stored) = self.pre_spawn_implicit_pane(old)? else {
            return Ok(false);
        };
        if !stored.orphaned.0
            || new.launch_request_id != old.launch_request_id
            || new.herdr_session_name != old.herdr_session_name
            || new.herdr_agent_name != old.herdr_agent_name
        {
            return Ok(false);
        }
        #[cfg(test)]
        if crate::test_faults::InjectsCrashes::refused_now(
            &self.faults,
            crate::test_faults::RefusedWrite::CreatedLaunchPane,
        ) {
            return Err(StoreError::StateInvariant);
        }
        stored.herdr_pane_binding = new;
        stored.orphaned.0 = false;
        self.mutate_launch_pane(stored)?;
        Ok(true)
    }
}

impl ReadsCreatedLaunchPane for FlowStore {
    fn recoverable_launch_pane(
        &self,
        launch_request_id: &str,
    ) -> Result<Option<HerdrPaneBinding>, StoreError> {
        Ok(self
            .stored_launch_pane(launch_request_id)?
            .filter(|stored| stored.harness_start_requested.0 && !stored.orphaned.0)
            .map(|stored| stored.herdr_pane_binding))
    }
    fn recorded_launch_pane(
        &self,
        launch_request_id: &str,
    ) -> Result<Option<HerdrPaneBinding>, StoreError> {
        Ok(self
            .stored_launch_pane(launch_request_id)?
            .map(|row| row.herdr_pane_binding))
    }

    fn launch_pane_custody(
        &self,
        launch_request_id: &str,
    ) -> Result<Option<StoredLaunchPane>, StoreError> {
        self.stored_launch_pane(launch_request_id)
    }
}

trait StoresCreatedLaunchPane {
    fn stored_launch_pane(&self, id: &str) -> Result<Option<StoredLaunchPane>, StoreError>;
    fn mutate_launch_pane(&self, pane: StoredLaunchPane) -> Result<(), StoreError>;
    fn pre_spawn_implicit_pane(
        &self,
        pane: &HerdrPaneBinding,
    ) -> Result<Option<StoredLaunchPane>, StoreError>;
}

impl StoresCreatedLaunchPane for FlowStore {
    fn pre_spawn_implicit_pane(
        &self,
        pane: &HerdrPaneBinding,
    ) -> Result<Option<StoredLaunchPane>, StoreError> {
        use super::down::RecordsDown;
        use super::opened_thread::RecordsOpenedThreads;
        let request = &pane.launch_request_id;
        let Some(attempt) = self.launch_attempt(&request.0)? else {
            return Ok(None);
        };
        if attempt.launch_request_id != *request
            || attempt.launch_attempt_phase != LaunchAttemptPhase::NativeLaunchIntentRecorded
            || attempt.native_launch_binding_option.is_some()
            || attempt.launch_profile.herdr_session_name != pane.herdr_session_name
            || !self.implicit_down_start(&attempt.launch_profile.address, request)?
            || self.launch_outcome(&request.0)?.is_some()
            || self.opened_thread(&request.0)?.is_some()
        {
            return Ok(None);
        }
        Ok(self
            .stored_launch_pane(&request.0)?
            .filter(|row| !row.harness_start_requested.0 && row.herdr_pane_binding == *pane))
    }

    fn stored_launch_pane(
        &self,
        launch_request_id: &str,
    ) -> Result<Option<StoredLaunchPane>, StoreError> {
        let records = self
            .engine
            .match_records(QueryPlan::key(
                self.launch_panes,
                RecordKey::new(launch_request_id),
            ))?
            .records()
            .to_vec();
        match records.as_slice() {
            [] => Ok(None),
            [pane] => Ok(Some(pane.clone())),
            _ => Err(StoreError::StateInvariant),
        }
    }
    fn mutate_launch_pane(&self, pane: StoredLaunchPane) -> Result<(), StoreError> {
        self.engine.mutate_keyed(KeyedMutation::new(
            self.launch_panes,
            RecordKey::new(pane.herdr_pane_binding.launch_request_id.clone().0),
            pane,
        ))?;
        Ok(())
    }
}
