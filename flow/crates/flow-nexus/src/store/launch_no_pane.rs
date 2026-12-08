//! Affirmative proof that Open gave this attempt no pane custody. The
//! operation either stopped before workspace creation or reported a pane
//! already assigned to another address; neither permits native cleanup.
//! An absent pane row alone may conceal a successful, unstored Open.

use super::native_absence::KeepsNativeAbsence;
use super::opened_thread::RecordsOpenedThreads;
use super::writer_version::StampsWrites as _;
use super::*;
pub(crate) use crate::herdr::launch::NoPaneEvidence;
use signal_flow::{LaunchRequestId, NativeLaunchStage};

pub(super) const TABLE: &str = "flow_nexus_launches_without_panes";
pub(super) const FAMILY: &str = "flow-nexus-launch-no-pane";
pub(super) const SCHEMA: &str = "flow-nexus-launch-no-pane-v3";

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq)]
pub(crate) struct LaunchNoPaneRecord {
    pub(crate) request: LaunchRequestId,
    pub(crate) evidence: NoPaneEvidence,
    pub(crate) intent: NativeLaunchIntent,
    pub(crate) replacement: Option<Replacement>,
    pub(crate) rejection: StartRejection,
}

pub(crate) trait DescribesLaunchNoPaneTable {
    fn descriptor() -> TableDescriptor<LaunchNoPaneRecord>;
}

impl DescribesLaunchNoPaneTable for LaunchNoPaneRecord {
    fn descriptor() -> TableDescriptor<Self> {
        TableDescriptor::new(
            TableName::new(TABLE),
            FamilyName::new(FAMILY),
            Self::schema_hash(),
        )
        .with_predecessor::<super::feature_name_upgrade::frozen::LaunchNoPaneRecordBefore>()
        .with_predecessor::<super::refusal_shape_upgrade::frozen::LaunchNoPaneRecord092>()
    }
}

impl EngineRecord for LaunchNoPaneRecord {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.request.0.clone())
    }
}

impl MemoryDefinition for LaunchNoPaneRecord {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(3)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(SCHEMA)
    }
}

pub(super) trait MatchesLaunchNoPaneOutcome {
    fn matches_outcome(&self, outcome: &LaunchOutcome) -> bool;
}

impl MatchesLaunchNoPaneOutcome for LaunchNoPaneRecord {
    fn matches_outcome(&self, outcome: &LaunchOutcome) -> bool {
        match (self.replacement.is_some(), outcome) {
            (false, LaunchOutcome::StartRejected(refusal))
            | (true, LaunchOutcome::ReplaceRejected(ReplaceRejection::LaunchRefused(refusal))) => {
                refusal == &self.rejection
            }
            _ => false,
        }
    }
}

pub(crate) trait KeepsLaunchNoPane {
    fn begin_launch_no_pane(
        &self,
        request: &LaunchRequestId,
        evidence: NoPaneEvidence,
        rejection: StartRejection,
    ) -> Result<LaunchNoPaneRecord, StoreError>;
    fn launch_no_pane(
        &self,
        request: &LaunchRequestId,
    ) -> Result<Option<LaunchNoPaneRecord>, StoreError>;
    /// Recovery candidates only. Re-read by request under exact launch
    /// ownership before treating a record as authority.
    fn launches_without_panes(&self) -> Result<Vec<LaunchNoPaneRecord>, StoreError>;
    fn completed_launch_no_pane(&self, request: &LaunchRequestId) -> Result<bool, StoreError>;
}

trait ValidatesLaunchNoPane {
    fn validate_launch_no_pane(&self, row: &LaunchNoPaneRecord) -> Result<(), StoreError>;
}

impl ValidatesLaunchNoPane for FlowStore {
    fn validate_launch_no_pane(&self, row: &LaunchNoPaneRecord) -> Result<(), StoreError> {
        let request = &row.request.0;
        let Some(attempt) = self.launch_attempt(request)? else {
            return Err(StoreError::StateInvariant);
        };
        if attempt.launch_request_id != row.request
            || attempt.launch_profile.launch_request_id != row.request
            || attempt.launch_attempt_phase != LaunchAttemptPhase::NativeLaunchIntentRecorded
            || attempt.native_launch_intent_option.as_ref() != Some(&row.intent)
            || row.intent.launch_request_id != row.request
            || attempt.native_launch_binding_option.is_some()
            || attempt.registration_acknowledgement_option.is_some()
            || attempt.prompt_delivery_intent_option.is_some()
            || attempt.prompt_delivery_result_option.is_some()
            || !matches!(&row.rejection, StartRejection::NativeLaunchRefused(refusal)
                if refusal.native_launch_stage == NativeLaunchStage::Open)
            || self.recorded_launch_pane(request)?.is_some()
            || self.opened_thread(request)?.is_some()
            || self.native_absence(&row.request)?.is_some()
            || self.replacement(request)? != row.replacement
            || row.replacement.as_ref().is_some_and(|replacement| {
                replacement.launch_request_id != row.request
                    || !attempt
                        .launch_profile
                        .flow_id_option
                        .as_ref()
                        .is_some_and(|id| id.0 == replacement.predecessor.0)
            })
            || self
                .launch_outcome(request)?
                .is_some_and(|outcome| !row.matches_outcome(&outcome))
        {
            return Err(StoreError::StateInvariant);
        }
        Ok(())
    }
}

impl KeepsLaunchNoPane for FlowStore {
    fn begin_launch_no_pane(
        &self,
        request: &LaunchRequestId,
        evidence: NoPaneEvidence,
        rejection: StartRejection,
    ) -> Result<LaunchNoPaneRecord, StoreError> {
        if let Some(held) = self.launch_no_pane(request)? {
            return if held.evidence == evidence && held.rejection == rejection {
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
        if self.launch_outcome(&request.0)?.is_some() {
            return Err(StoreError::StateInvariant);
        }
        let row = LaunchNoPaneRecord {
            request: request.clone(),
            evidence,
            intent,
            replacement: self.replacement(&request.0)?,
            rejection,
        };
        self.validate_launch_no_pane(&row)?;
        self.engine
            .assert(Assertion::new(self.launches_without_panes, row.clone()))?;
        Ok(row)
    }

    fn launch_no_pane(
        &self,
        request: &LaunchRequestId,
    ) -> Result<Option<LaunchNoPaneRecord>, StoreError> {
        let read = self.engine.match_records(QueryPlan::key(
            self.launches_without_panes,
            RecordKey::new(request.0.clone()),
        ))?;
        match read.records() {
            [] => Ok(None),
            [row] if row.request == *request => {
                self.validate_launch_no_pane(row)?;
                Ok(Some(row.clone()))
            }
            _ => Err(StoreError::StateInvariant),
        }
    }

    fn launches_without_panes(&self) -> Result<Vec<LaunchNoPaneRecord>, StoreError> {
        Ok(self
            .engine
            .match_records(QueryPlan::all(self.launches_without_panes))?
            .records()
            .to_vec())
    }

    fn completed_launch_no_pane(&self, request: &LaunchRequestId) -> Result<bool, StoreError> {
        let Some(row) = self.launch_no_pane(request)? else {
            return Ok(false);
        };
        Ok(self
            .launch_outcome(&request.0)?
            .is_some_and(|outcome| row.matches_outcome(&outcome)))
    }
}
