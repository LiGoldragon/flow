//! The Memory 0.92 wrote, read and upgraded in place by 0.93.
//!
//! 0.93 declares the leave-out refusal and the tool-catalog refusal as
//! structs where 0.92 declared one-variant enums, so nine stored families
//! that hold a start rejection, at any depth, change layout: the launch
//! outcomes, the launch claim attempts, the launches without panes, the
//! native absences, the deliver calls, the ordinary Send outcomes, the send
//! tool's calls, and the logical deliveries' current rows and events. Each
//! declares its 0.92 identity as a predecessor, next to any it already
//! declared, and is upgraded on open, row by row, before anything is
//! registered: every row and every field is kept. The stamp is the caller's.
//! The records below are the 0.92 shapes, in `frozen`.

pub(crate) mod frozen;

use self::frozen::{
    CurrentLogicalDelivery092, DeliverCall092, LOGICAL_DELIVERY_CURRENT_SCHEMA_092,
    LOGICAL_DELIVERY_EVENT_SCHEMA_092, LaunchClaimAttempt092, LaunchNoPaneRecord092,
    LogicalDeliveryEvent092, NativeAbsenceRecord092, SendCall092, StoredLaunchOutcome092,
    StoredSendOutcome092,
};
use super::delivery_cursor_upgrade::HoldsFamilyBefore as _;
use super::launch_no_pane::{DescribesLaunchNoPaneTable, LaunchNoPaneRecord};
use super::launch_reservation_owner::{DescribesLaunchClaimAttemptTable, LaunchClaimAttempt};
use super::logical_delivery::{DeclaresLogicalDeliveryTables, LogicalDeliveryTables};
use super::native_absence::{DescribesNativeAbsenceTable, NativeAbsenceRecord};
use super::recovery_upgrade::DescribesLaunchOutcomeTables as _;
use super::send_call::DescribesSendCallTable as _;
use super::send_outcome::{DeclaresSendOutcomeTables, SendOutcomeTables};
use super::{FlowStore, StoreError};
use crate::generated::memory::{
    CurrentLogicalDelivery, DeliverCall, LogicalDeliveryEvent, NexusVersion, StoredLaunchOutcome,
    StoredSendOutcome,
};
use crate::generated::send_tool::SendCall;
use sema_engine::{Engine, MemoryUpgrades, SchemaHash, UpgradeOutcome};

/// The identity 0.92 gave a family 0.93 changes, by its table: what a store
/// 0.92 wrote holds there and 0.93 opens.
pub(crate) trait NamesIdentityBeforeRefusalShape {
    fn identity_before_refusal_shape(table_key: &str) -> Option<(&'static str, SchemaHash)>;
}

impl NamesIdentityBeforeRefusalShape for FlowStore {
    fn identity_before_refusal_shape(table_key: &str) -> Option<(&'static str, SchemaHash)> {
        use super::{
            FLOW_LAUNCH_OUTCOME_TABLE_NAME, launch_no_pane, launch_reservation_owner,
            logical_delivery, native_absence, send_call, send_outcome,
        };
        let (family, label) = if table_key == FLOW_LAUNCH_OUTCOME_TABLE_NAME.as_str() {
            (
                "flow-nexus-launch-outcome",
                frozen::LAUNCH_OUTCOME_SCHEMA_092,
            )
        } else if table_key == launch_reservation_owner::CLAIM_TABLE {
            (
                launch_reservation_owner::CLAIM_FAMILY,
                frozen::LAUNCH_CLAIM_ATTEMPT_SCHEMA_092,
            )
        } else if table_key == launch_no_pane::TABLE {
            (launch_no_pane::FAMILY, frozen::LAUNCH_NO_PANE_SCHEMA_092)
        } else if table_key == native_absence::TABLE {
            (native_absence::FAMILY, frozen::NATIVE_ABSENCE_SCHEMA_092)
        } else if table_key == logical_delivery::DELIVER_CALL_TABLE_NAME.as_str() {
            (
                logical_delivery::DELIVER_CALL_FAMILY,
                frozen::DELIVER_CALL_SCHEMA_092,
            )
        } else if table_key == send_outcome::SEND_OUTCOME_TABLE_NAME.as_str() {
            (
                send_outcome::OUTCOME_FAMILY,
                frozen::SEND_OUTCOME_SCHEMA_092,
            )
        } else if table_key == send_call::SEND_CALL_TABLE_NAME.as_str() {
            (send_call::SEND_CALL_FAMILY, frozen::SEND_CALL_SCHEMA_092)
        } else if table_key == logical_delivery::CURRENT_TABLE_NAME.as_str() {
            (
                logical_delivery::CURRENT_FAMILY,
                LOGICAL_DELIVERY_CURRENT_SCHEMA_092,
            )
        } else if table_key == logical_delivery::EVENT_TABLE_NAME.as_str() {
            (
                logical_delivery::EVENT_FAMILY,
                LOGICAL_DELIVERY_EVENT_SCHEMA_092,
            )
        } else {
            return None;
        };
        Some((family, SchemaHash::for_label(label)))
    }
}

/// Whether a Flow version wrote the format whose refusals are one-variant
/// enums: 0.92, the only one before 0.93 whose families hold them under the
/// identities above and are not already upgraded by an earlier step.
pub(crate) trait WroteBeforeRefusalShape {
    fn wrote_before_refusal_shape(&self) -> bool;
}

impl WroteBeforeRefusalShape for NexusVersion {
    fn wrote_before_refusal_shape(&self) -> bool {
        matches!((self.major.0, self.subversion.0), (0, 92))
    }
}

/// What one family's upgrade came to.
trait SettlesRefusalShapeUpgrade {
    fn settled(self, family: &str) -> Result<(), StoreError>;
}

impl<Current, Refusal: std::fmt::Debug> SettlesRefusalShapeUpgrade
    for UpgradeOutcome<Current, Refusal>
{
    fn settled(self, family: &str) -> Result<(), StoreError> {
        match self {
            UpgradeOutcome::Upgraded(_) | UpgradeOutcome::AlreadyCurrent(_) => Ok(()),
            UpgradeOutcome::Refused(refusal) => Err(StoreError::RefusalShapeUpgrade(format!(
                "{family} refused: {refusal:?}"
            ))),
            UpgradeOutcome::Failed(failure) => Err(StoreError::RefusalShapeUpgrade(format!(
                "{family} failed: {failure:?}"
            ))),
        }
    }
}

/// Upgrades every family 0.93 changes that the store holds at its 0.92
/// identity. The gate is the identity a family is stored under, not the
/// stamp: a store 0.78 or 0.79 wrote holds some of these families at their
/// 0.92 identities beside others its own steps have just upgraded. Each
/// family goes to its current identity directly.
pub(crate) trait UpgradesBeforeRefusalShape {
    fn upgrade_before_refusal_shape(engine: &mut Engine) -> Result<(), StoreError>;
}

impl UpgradesBeforeRefusalShape for FlowStore {
    fn upgrade_before_refusal_shape(engine: &mut Engine) -> Result<(), StoreError> {
        if engine.holds_family_before::<StoredLaunchOutcome092>() {
            engine
                .upgrade_table::<StoredLaunchOutcome092, StoredLaunchOutcome>(
                    FlowStore::launch_outcome_descriptor(),
                )
                .settled("the launch outcomes")?;
        }
        if engine.holds_family_before::<LaunchClaimAttempt092>() {
            engine
                .upgrade_table::<LaunchClaimAttempt092, LaunchClaimAttempt>(
                    <LaunchClaimAttempt as DescribesLaunchClaimAttemptTable>::descriptor(),
                )
                .settled("the launch claim attempts")?;
        }
        if engine.holds_family_before::<LaunchNoPaneRecord092>() {
            engine
                .upgrade_table::<LaunchNoPaneRecord092, LaunchNoPaneRecord>(
                    <LaunchNoPaneRecord as DescribesLaunchNoPaneTable>::descriptor(),
                )
                .settled("the launches without panes")?;
        }
        if engine.holds_family_before::<NativeAbsenceRecord092>() {
            engine
                .upgrade_table::<NativeAbsenceRecord092, NativeAbsenceRecord>(
                    <NativeAbsenceRecord as DescribesNativeAbsenceTable>::descriptor(),
                )
                .settled("the native absences")?;
        }
        if engine.holds_family_before::<DeliverCall092>() {
            engine
                .upgrade_table::<DeliverCall092, DeliverCall>(
                    LogicalDeliveryTables::descriptors().deliver_calls,
                )
                .settled("the deliver calls")?;
        }
        if engine.holds_family_before::<StoredSendOutcome092>() {
            engine
                .upgrade_table::<StoredSendOutcome092, StoredSendOutcome>(
                    SendOutcomeTables::descriptors().outcomes,
                )
                .settled("the send outcomes")?;
        }
        if engine.holds_family_before::<SendCall092>() {
            engine
                .upgrade_table::<SendCall092, SendCall>(SendCall::descriptor())
                .settled("the send calls")?;
        }
        if engine.holds_family_before::<CurrentLogicalDelivery092>() {
            engine
                .upgrade_table::<CurrentLogicalDelivery092, CurrentLogicalDelivery>(
                    LogicalDeliveryTables::descriptors().current,
                )
                .settled("the logical deliveries")?;
        }
        if engine.holds_family_before::<LogicalDeliveryEvent092>() {
            engine
                .upgrade_table::<LogicalDeliveryEvent092, LogicalDeliveryEvent>(
                    LogicalDeliveryTables::descriptors().events,
                )
                .settled("the logical delivery events")?;
        }
        Ok(())
    }
}
