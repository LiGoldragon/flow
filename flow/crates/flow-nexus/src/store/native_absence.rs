//! Durable affirmative evidence that a refused launch never crossed its
//! harness's native start boundary. A missing opened-thread or Binding row
//! cannot substitute for that observation.

use super::opened_thread::RecordsOpenedThreads;
use super::writer_version::StampsWrites as _;
use super::*;
use signal_flow::{HerdrPaneBinding, LaunchRequestId, NativeLaunchStage};

pub(super) const TABLE: &str = "flow_nexus_native_absences";
pub(super) const FAMILY: &str = "flow-nexus-native-absence";
pub(super) const SCHEMA: &str = "flow-nexus-native-absence-v3";

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq)]
pub(crate) enum NativeAbsence {
    ClaudeShellNotSubmitted,
    CodexThreadNotOpened,
}

trait ClassifiesNativeAbsence {
    fn harness(&self) -> HarnessKind;
    fn fits_refusal(&self, rejection: &StartRejection) -> bool;
}

impl ClassifiesNativeAbsence for NativeAbsence {
    fn harness(&self) -> HarnessKind {
        match self {
            Self::ClaudeShellNotSubmitted => HarnessKind::Claude,
            Self::CodexThreadNotOpened => HarnessKind::Codex,
        }
    }

    fn fits_refusal(&self, rejection: &StartRejection) -> bool {
        match self {
            Self::ClaudeShellNotSubmitted => {
                matches!(
                    rejection,
                    StartRejection::HarnessSpawnRefused(refusal)
                        if refusal.opened_thread_option.is_none()
                ) || matches!(
                    rejection,
                    StartRejection::NativeLaunchRefused(refusal)
                        if refusal.native_launch_stage == NativeLaunchStage::Spawn
                )
            }
            Self::CodexThreadNotOpened => matches!(
                rejection,
                StartRejection::NativeLaunchRefused(refusal)
                    if refusal.native_launch_stage == NativeLaunchStage::CodexThread
            ),
        }
    }
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq)]
pub(crate) struct NativeAbsenceRecord {
    pub(crate) request: LaunchRequestId,
    pub(crate) proof: NativeAbsence,
    pub(crate) intent: NativeLaunchIntent,
    pub(crate) pane: HerdrPaneBinding,
    pub(crate) pane_done: bool,
    pub(crate) rejection: StartRejection,
}

pub(super) trait MatchesNativeAbsenceOutcome {
    fn matches_outcome(&self, outcome: &LaunchOutcome) -> bool;
}

impl MatchesNativeAbsenceOutcome for NativeAbsenceRecord {
    fn matches_outcome(&self, outcome: &LaunchOutcome) -> bool {
        match outcome {
            LaunchOutcome::StartRejected(refusal)
            | LaunchOutcome::ReplaceRejected(ReplaceRejection::LaunchRefused(refusal)) => {
                refusal == &self.rejection
            }
            _ => false,
        }
    }
}

pub(crate) trait DescribesNativeAbsenceTable {
    fn descriptor() -> TableDescriptor<NativeAbsenceRecord>;
}

impl DescribesNativeAbsenceTable for NativeAbsenceRecord {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            TableName::new(TABLE),
            FamilyName::new(FAMILY),
            Self::schema_hash(),
        )
        .with_predecessor::<super::feature_name_upgrade::frozen::NativeAbsenceRecordBefore>()
        .with_predecessor::<super::refusal_shape_upgrade::frozen::NativeAbsenceRecord092>()
    }
}

impl EngineRecord for NativeAbsenceRecord {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.request.0.clone())
    }
}

impl MemoryDefinition for NativeAbsenceRecord {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(3)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(SCHEMA)
    }
}

pub(crate) trait KeepsNativeAbsence {
    fn begin_native_absence(
        &self,
        request: &LaunchRequestId,
        proof: NativeAbsence,
        rejection: StartRejection,
    ) -> Result<NativeAbsenceRecord, StoreError>;
    fn native_absence(
        &self,
        request: &LaunchRequestId,
    ) -> Result<Option<NativeAbsenceRecord>, StoreError>;
    /// Candidate rows for recovery. Re-read under exact launch ownership
    /// with `native_absence` before using a row as authority.
    fn native_absences(&self) -> Result<Vec<NativeAbsenceRecord>, StoreError>;
    fn finish_native_absence_pane(
        &self,
        request: &LaunchRequestId,
    ) -> Result<Option<NativeAbsenceRecord>, StoreError>;
    fn completed_native_absence(&self, request: &LaunchRequestId) -> Result<bool, StoreError>;
}

trait ValidatesNativeAbsence {
    fn validate_native_absence(&self, row: &NativeAbsenceRecord) -> Result<(), StoreError>;
}

impl ValidatesNativeAbsence for FlowStore {
    fn validate_native_absence(&self, row: &NativeAbsenceRecord) -> Result<(), StoreError> {
        let request = &row.request.0;
        let Some(attempt) = self.launch_attempt(request)? else {
            return Err(StoreError::StateInvariant);
        };
        if attempt.launch_request_id != row.request
            || attempt.launch_profile.launch_request_id != row.request
            || attempt.launch_attempt_phase != LaunchAttemptPhase::NativeLaunchIntentRecorded
            || attempt.native_launch_intent_option.as_ref() != Some(&row.intent)
            || attempt.native_launch_binding_option.is_some()
            || attempt.registration_acknowledgement_option.is_some()
            || attempt.prompt_delivery_intent_option.is_some()
            || attempt.prompt_delivery_result_option.is_some()
            || row.intent.launch_request_id != row.request
            || row.intent.harness_kind != row.proof.harness()
            || !row.proof.fits_refusal(&row.rejection)
            || self.opened_thread(request)?.is_some()
            || row.pane.launch_request_id != row.request
            || self.recorded_launch_pane(request)?.as_ref() != Some(&row.pane)
            || (row.pane_done && self.recoverable_launch_pane(request)?.is_some())
            || self
                .launch_outcome(request)?
                .is_some_and(|outcome| !row.matches_outcome(&outcome))
        {
            return Err(StoreError::StateInvariant);
        }
        Ok(())
    }
}

impl KeepsNativeAbsence for FlowStore {
    fn begin_native_absence(
        &self,
        request: &LaunchRequestId,
        proof: NativeAbsence,
        rejection: StartRejection,
    ) -> Result<NativeAbsenceRecord, StoreError> {
        if let Some(held) = self.native_absence(request)? {
            return if held.proof == proof && held.rejection == rejection {
                Ok(held)
            } else {
                Err(StoreError::StateInvariant)
            };
        }
        let Some(intent) = self
            .launch_attempt(&request.0)?
            .and_then(|attempt| attempt.native_launch_intent_option)
        else {
            return Err(StoreError::StateInvariant);
        };
        let Some(pane) = self.recoverable_launch_pane(&request.0)? else {
            return Err(StoreError::StateInvariant);
        };
        if self.launch_outcome(&request.0)?.is_some() {
            return Err(StoreError::StateInvariant);
        }
        let row = NativeAbsenceRecord {
            request: request.clone(),
            proof,
            intent,
            pane,
            pane_done: false,
            rejection,
        };
        self.validate_native_absence(&row)?;
        self.engine
            .assert(Assertion::new(self.native_absences, row.clone()))?;
        Ok(row)
    }

    fn native_absence(
        &self,
        request: &LaunchRequestId,
    ) -> Result<Option<NativeAbsenceRecord>, StoreError> {
        let read = self.engine.match_records(QueryPlan::key(
            self.native_absences,
            RecordKey::new(request.0.clone()),
        ))?;
        match read.records() {
            [] => Ok(None),
            [row] if row.request == *request => {
                self.validate_native_absence(row)?;
                Ok(Some(row.clone()))
            }
            _ => Err(StoreError::StateInvariant),
        }
    }

    fn native_absences(&self) -> Result<Vec<NativeAbsenceRecord>, StoreError> {
        Ok(self
            .engine
            .match_records(QueryPlan::all(self.native_absences))?
            .records()
            .to_vec())
    }

    fn finish_native_absence_pane(
        &self,
        request: &LaunchRequestId,
    ) -> Result<Option<NativeAbsenceRecord>, StoreError> {
        let Some(mut row) = self.native_absence(request)? else {
            return Ok(None);
        };
        if !row.pane_done {
            row.pane_done = true;
            self.validate_native_absence(&row)?;
            self.engine.mutate_keyed(KeyedMutation::new(
                self.native_absences,
                RecordKey::new(request.0.clone()),
                row.clone(),
            ))?;
        }
        Ok(Some(row))
    }

    fn completed_native_absence(&self, request: &LaunchRequestId) -> Result<bool, StoreError> {
        let Some(row) = self.native_absence(request)? else {
            return Ok(false);
        };
        Ok(row.pane_done
            && self
                .launch_outcome(&request.0)?
                .is_some_and(|outcome| row.matches_outcome(&outcome)))
    }
}
