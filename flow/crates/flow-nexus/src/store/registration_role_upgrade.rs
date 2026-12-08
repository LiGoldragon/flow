//! The registration role as Flow 0.86 stored it, before visitor registration.
//!
//! The role family gains one optional visitor registration. Every role written
//! by the accepted 0.86-format chain maps exactly to a non-visitor role. The
//! family is upgraded before it is registered; an unauthored writer or family
//! identity is rejected by the read-only recognizer.

use super::{FLOW_ROLE_TABLE_NAME, FlowStore, StoreError};
use crate::generated::memory::{NexusVersion, StoredRole};
use rkyv::{Archive, Deserialize as RkyvDeserialize, Serialize as RkyvSerialize};
use sema_engine::{
    Decision, Engine, EngineRecord, FamilyName, MemoryDefinition, MemoryUpgrades, MemoryVersion,
    RecordKey, SchemaHash, TableDescriptor, UpgradeFrom, UpgradeOutcome,
};
use signal_flow::CallerIdentity;

pub(crate) const ROLE_FAMILY: &str = "flow-nexus-role";
pub(crate) const ROLE_SCHEMA_V1: &str = "flow-nexus-role-v1";
pub(crate) const ROLE_SCHEMA_V2: &str = "flow-nexus-role-v2";

/// One registration role as the accepted 0.86-format writers stored it.
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct StoredRoleBeforeVisitor {
    pub(crate) caller_identity: CallerIdentity,
}

impl EngineRecord for StoredRoleBeforeVisitor {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.caller_identity.flow_id.clone().0)
    }
}

impl MemoryDefinition for StoredRoleBeforeVisitor {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(ROLE_SCHEMA_V1)
    }
}

impl MemoryDefinition for StoredRole {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(2)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(ROLE_SCHEMA_V2)
    }
}

impl UpgradeFrom<StoredRoleBeforeVisitor> for StoredRole {
    type Refusal = std::convert::Infallible;

    fn upgrade_from(before: StoredRoleBeforeVisitor) -> Decision<Self, Self::Refusal> {
        Decision::Ready(Self {
            caller_identity: before.caller_identity,
            visitor_registration_option: None,
        })
    }
}

/// The role table at its current identity, with the exact 0.86 predecessor.
pub(crate) trait DescribesRegistrationRoleTable {
    fn registration_role_descriptor() -> TableDescriptor<StoredRole>;
}

impl DescribesRegistrationRoleTable for FlowStore {
    fn registration_role_descriptor() -> TableDescriptor<StoredRole> {
        TableDescriptor::new(
            FLOW_ROLE_TABLE_NAME,
            FamilyName::new(ROLE_FAMILY),
            StoredRole::schema_hash(),
        )
        .with_predecessor::<StoredRoleBeforeVisitor>()
    }
}

/// The role family identity written before visitor registration was stored.
pub(crate) trait NamesIdentityBeforeRegistrationRole {
    fn identity_before_registration_role(table_key: &str) -> Option<(&'static str, SchemaHash)>;
}

impl NamesIdentityBeforeRegistrationRole for FlowStore {
    fn identity_before_registration_role(table_key: &str) -> Option<(&'static str, SchemaHash)> {
        (table_key == FLOW_ROLE_TABLE_NAME.as_str())
            .then(|| (ROLE_FAMILY, StoredRoleBeforeVisitor::schema_hash()))
    }
}

/// Whether a writer belongs to the exact accepted chain that wrote role v1.
pub(crate) trait WroteBeforeRegistrationRole {
    fn wrote_before_registration_role(&self) -> bool;
}

impl WroteBeforeRegistrationRole for NexusVersion {
    fn wrote_before_registration_role(&self) -> bool {
        matches!(
            (self.major.0, self.subversion.0),
            (0, 78) | (0, 79) | (0, 80) | (0, 81) | (0, 86)
        )
    }
}

trait SettlesRegistrationRoleUpgrade {
    fn settled(self) -> Result<(), StoreError>;
}

impl<Refusal: std::fmt::Debug> SettlesRegistrationRoleUpgrade
    for UpgradeOutcome<StoredRole, Refusal>
{
    fn settled(self) -> Result<(), StoreError> {
        match self {
            UpgradeOutcome::Upgraded(_) | UpgradeOutcome::AlreadyCurrent(_) => Ok(()),
            UpgradeOutcome::Refused(refusal) => Err(StoreError::RegistrationRoleUpgrade(format!(
                "the registration roles refused: {refusal:?}"
            ))),
            UpgradeOutcome::Failed(failure) => Err(StoreError::RegistrationRoleUpgrade(format!(
                "the registration roles failed: {failure:?}"
            ))),
        }
    }
}

/// Upgrades role v1, when present, before the role family is registered.
pub(crate) trait UpgradesBeforeRegistrationRole {
    fn upgrade_before_registration_role(engine: &mut Engine) -> Result<(), StoreError>;
}

impl UpgradesBeforeRegistrationRole for FlowStore {
    fn upgrade_before_registration_role(engine: &mut Engine) -> Result<(), StoreError> {
        if engine.list_tables().iter().any(|table| {
            let identity = table.identity();
            identity.table_name() == FLOW_ROLE_TABLE_NAME.as_str()
                && identity.family().as_str() == ROLE_FAMILY
                && identity.schema_hash() == StoredRoleBeforeVisitor::schema_hash()
        }) {
            engine
                .upgrade_table::<StoredRoleBeforeVisitor, StoredRole>(
                    Self::registration_role_descriptor(),
                )
                .settled()?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generated::memory::{Major, Revision, Subversion};

    #[test]
    fn accepted_086_role_becomes_a_non_visitor_role() {
        let before = StoredRoleBeforeVisitor {
            caller_identity: CallerIdentity {
                flow_id: flow_ethos::FlowId("visitor-free".into()),
                aspect: flow_ethos::Aspect::Mind,
                model_name: flow_ethos::ModelName("gpt-sol".into()),
            },
        };
        let upgraded = match StoredRole::upgrade_from(before) {
            Decision::Ready(upgraded) => upgraded,
            Decision::Refused(never) => match never {},
        };
        assert_eq!(upgraded.caller_identity.flow_id.0, "visitor-free");
        assert_eq!(upgraded.visitor_registration_option, None);
    }

    #[test]
    fn only_the_authored_predecessor_chain_wrote_role_v1() {
        let version = |subversion| NexusVersion {
            major: Major(0),
            subversion: Subversion(subversion),
            revision: Revision(0),
        };
        for accepted in [78, 79, 80, 81, 86] {
            assert!(version(accepted).wrote_before_registration_role());
        }
        for refused in [77, 82, 85, 87] {
            assert!(!version(refused).wrote_before_registration_role());
        }
    }
}
