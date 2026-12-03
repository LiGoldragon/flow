//! The cleanup of a refused Codex launch, including an interrupted launch
//! an earlier Nexus left after opening its thread. Its refusal is kept;
//! its cleanup is a separate record with a step for the thread (replayed
//! calls answered, the thread accounted for and archived) and a step for
//! what it left in Herdr (its pane and any flow it registered taken down).
//! Each step is Done only once it succeeded, so a start that finds a step
//! Pending resumes it, whatever the launch's settlement. The row is written
//! before the launch is settled, keyed by the launch request, in its own
//! table.

use super::writer_version::StampsWrites as _;
use super::*;
pub(crate) use crate::generated::memory::{CleanupStep, LaunchCleanup};

pub(super) const LAUNCH_CLEANUP_TABLE_NAME: TableName =
    TableName::new("flow_nexus_launch_cleanups");
pub(super) const LAUNCH_CLEANUP_FAMILY: &str = "flow-nexus-launch-cleanup";
pub(super) const LAUNCH_CLEANUP_SCHEMA: &str = "flow-nexus-launch-cleanup-v1";

/// The parts of a launch's cleanup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CleanupPart {
    /// The thread: its replayed calls answered, it accounted for and
    /// archived.
    Thread,
    /// What it left in Herdr: its pane closed or gone, any flow it
    /// registered recorded Stopped.
    Pane,
}

impl EngineRecord for LaunchCleanup {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.launch_request_id.0.clone())
    }
}

/// Whether a cleanup is finished.
pub trait CompletesCleanup {
    fn is_complete(&self) -> bool;
    fn step(&self, part: CleanupPart) -> CleanupStep;
}

impl CompletesCleanup for LaunchCleanup {
    fn is_complete(&self) -> bool {
        self.thread_step == crate::generated::memory::ThreadStep(CleanupStep::Done)
            && self.pane_step == crate::generated::memory::PaneStep(CleanupStep::Done)
    }

    fn step(&self, part: CleanupPart) -> CleanupStep {
        match part {
            CleanupPart::Thread => self.thread_step.0.clone(),
            CleanupPart::Pane => self.pane_step.0.clone(),
        }
    }
}

pub(super) trait DescribesLaunchCleanupTable {
    fn descriptor() -> TableDescriptor<LaunchCleanup>;
}

impl DescribesLaunchCleanupTable for LaunchCleanup {
    fn descriptor() -> TableDescriptor<LaunchCleanup> {
        TableDescriptor::new(
            LAUNCH_CLEANUP_TABLE_NAME,
            FamilyName::new(LAUNCH_CLEANUP_FAMILY),
            SchemaHash::for_label(LAUNCH_CLEANUP_SCHEMA),
        )
    }
}

pub(crate) trait KeepsLaunchCleanups {
    /// The cleanup of a launch: the one held, else a new one with every
    /// step Pending, written before it is returned.
    fn begin_launch_cleanup(
        &self,
        launch_request_id: &str,
        native_session_id: &str,
    ) -> Result<LaunchCleanup, StoreError>;
    /// The cleanup of a launch, when one was begun.
    fn launch_cleanup(&self, launch_request_id: &str) -> Result<Option<LaunchCleanup>, StoreError>;
    /// Completion is proof only for the exact durable opened thread.
    fn completed_opened_cleanup(&self, launch_request_id: &str) -> Result<bool, StoreError>;
    /// Isolated fixture for an incumbent terminal row written before
    /// this implementation also persisted its cleanup plan.
    #[cfg(test)]
    fn forget_launch_cleanup_for_fixture(&self, request: &str) -> Result<(), StoreError>;
    /// Records one step of a begun cleanup Done; the cleanup as it stands.
    fn finish_cleanup_step(
        &self,
        launch_request_id: &str,
        part: CleanupPart,
    ) -> Result<Option<LaunchCleanup>, StoreError>;
}

impl KeepsLaunchCleanups for FlowStore {
    fn begin_launch_cleanup(
        &self,
        launch_request_id: &str,
        native_session_id: &str,
    ) -> Result<LaunchCleanup, StoreError> {
        use super::opened_thread::RecordsOpenedThreads;
        if self.opened_thread(launch_request_id)?.as_deref() != Some(native_session_id)
            || self.thread_launch(native_session_id)?.as_deref() != Some(launch_request_id)
        {
            return Err(StoreError::StateInvariant);
        }
        if let Some(held) = self.launch_cleanup(launch_request_id)? {
            return if held.native_session_id.0 == native_session_id {
                Ok(held)
            } else {
                Err(StoreError::StateInvariant)
            };
        }
        let cleanup = LaunchCleanup {
            launch_request_id: signal_flow::LaunchRequestId(launch_request_id.to_owned()),
            native_session_id: signal_flow::NativeSessionId(native_session_id.to_owned()),
            thread_step: crate::generated::memory::ThreadStep(CleanupStep::Pending),
            pane_step: crate::generated::memory::PaneStep(CleanupStep::Pending),
        };
        self.engine
            .assert(Assertion::new(self.launch_cleanups, cleanup.clone()))?;
        Ok(cleanup)
    }

    fn launch_cleanup(&self, launch_request_id: &str) -> Result<Option<LaunchCleanup>, StoreError> {
        let records = self
            .engine
            .match_records(QueryPlan::key(
                self.launch_cleanups,
                RecordKey::new(launch_request_id),
            ))?
            .records()
            .to_vec();
        match records.as_slice() {
            [] => Ok(None),
            [cleanup] => Ok(Some(cleanup.clone())),
            _ => Err(StoreError::StateInvariant),
        }
    }

    fn completed_opened_cleanup(&self, launch_request_id: &str) -> Result<bool, StoreError> {
        use super::opened_thread::RecordsOpenedThreads;
        let Some(cleanup) = self.launch_cleanup(launch_request_id)? else {
            return Ok(false);
        };
        Ok(cleanup.is_complete()
            && self.opened_thread(launch_request_id)?.as_deref()
                == Some(cleanup.native_session_id.0.as_str())
            && self.thread_launch(&cleanup.native_session_id.0)?.as_deref()
                == Some(launch_request_id))
    }

    #[cfg(test)]
    fn forget_launch_cleanup_for_fixture(&self, request: &str) -> Result<(), StoreError> {
        self.engine.commit_atomic(
            self.engine
                .begin_atomic_commit()
                .retract(self.launch_cleanups, RecordKey::new(request)),
        )?;
        Ok(())
    }

    fn finish_cleanup_step(
        &self,
        launch_request_id: &str,
        part: CleanupPart,
    ) -> Result<Option<LaunchCleanup>, StoreError> {
        let Some(mut cleanup) = self.launch_cleanup(launch_request_id)? else {
            return Ok(None);
        };
        if cleanup.step(part) == CleanupStep::Done {
            return Ok(Some(cleanup));
        }
        match part {
            CleanupPart::Thread => {
                cleanup.thread_step = crate::generated::memory::ThreadStep(CleanupStep::Done)
            }
            CleanupPart::Pane => {
                cleanup.pane_step = crate::generated::memory::PaneStep(CleanupStep::Done)
            }
        }
        self.engine.mutate_keyed(KeyedMutation::new(
            self.launch_cleanups,
            RecordKey::new(launch_request_id),
            cleanup.clone(),
        ))?;
        Ok(Some(cleanup))
    }
}
