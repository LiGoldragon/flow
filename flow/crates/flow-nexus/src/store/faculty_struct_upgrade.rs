//! The Memory 0.95 wrote, read and upgraded in place by 0.96.
//!
//! Before 0.96 a faculty's name was a `Role`, an open enum whose variants
//! carry a `Domain`, `Design.System`. 0.96 names it a `Faculty` of two fields,
//! `{ Design System }`, with `Role` and `Domain` payloadless, so the two
//! families that hold a name change layout: the faculty directory, whose rows
//! hold a `FacultyDirectoryEntry`, and the permaflow declarations, whose rows
//! hold a `ConfigureMetaflow`. Each declares its former identity as a
//! predecessor and is upgraded on open, row by row, before anything is
//! registered: every row and every field is kept, and each name crosses word
//! by word, through `faculty_crossing`. The stamp is the caller's.
//!
//! The permaflow declarations name two predecessors: v10, which 0.78 and
//! 0.79 wrote and whose own step converts straight to the current record, and
//! v11, which 0.80 to 0.95 wrote and this step converts. A descriptor holds
//! every predecessor it declares, and each upgrade names the one it takes.
//!
//! The faculty settings, one row of the words added to the two enums, do not
//! change: their registry holds `OpenEnumVariants<Role>` and
//! `OpenEnumVariants<Domain>`, which store only the added words.
//!
//! The records below are the layouts of 0.95 and before, which hold the
//! types of the frozen crates.

use super::delivery_cursor_upgrade::HoldsFamilyBefore as _;
use super::faculties::{self, StoredFaculty};
use super::metaflow_declaration::{self, StoredMetaMetaflowConfiguration};
use super::{FlowStore, ReadsFlowMemory as _, StoreError};
use crate::faculty_crossing::{BecomesFaculty as _, NameRefused};
use crate::generated::memory::NexusVersion;
use crate::retained_ordinary::cross;
use ::meta_signal_flow_138 as meta_0_138;
use flow_ethos::{FacultyDirectoryEntry, Former};
use retained_flow_ethos_role_names as role_names;
use rkyv::{Archive, Deserialize as RkyvDeserialize, Serialize as RkyvSerialize};
use sema_engine::{
    Decision, Engine, EngineRecord, MemoryDefinition, MemoryUpgrades, MemoryVersion, RecordKey,
    SchemaHash, UpgradeFrom, UpgradeOutcome,
};

pub(crate) const FACULTIES_SCHEMA_V1: &str = "flow-nexus-meta-faculties-v1";
pub(crate) const METAFLOW_CONFIGURATION_SCHEMA_V11: &str =
    "flow-nexus-meta-metaflow-configuration-v11";

/// Why a row of 0.95 does not become a row of 0.96.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum FacultyStructRefusal {
    /// A word of a name that the current open enums refuse.
    Name(NameRefused),
    /// A field that does not cross by its archive.
    Unreadable(String),
}

impl From<NameRefused> for FacultyStructRefusal {
    fn from(refused: NameRefused) -> Self {
        Self::Name(refused)
    }
}

impl From<rkyv::rancor::Error> for FacultyStructRefusal {
    fn from(error: rkyv::rancor::Error) -> Self {
        Self::Unreadable(error.to_string())
    }
}

// ---- the faculty directory, v1 ----

/// One faculty as the directory held it through 0.95, v1: its name a Role
/// carrying its Domain, and every name it had before, in Former.
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq)]
pub(crate) struct StoredFacultyV1 {
    pub(crate) entry: role_names::FacultyDirectoryEntry,
}

impl EngineRecord for StoredFacultyV1 {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.entry.faculty_id.0.as_str())
    }
}

impl MemoryDefinition for StoredFacultyV1 {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(1)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(FACULTIES_SCHEMA_V1)
    }
}

/// A row of the former directory as the current one.
trait BecomesCurrentFaculty {
    fn current_faculty(&self) -> Result<StoredFaculty, FacultyStructRefusal>;
}

impl BecomesCurrentFaculty for StoredFacultyV1 {
    fn current_faculty(&self) -> Result<StoredFaculty, FacultyStructRefusal> {
        let old = &self.entry;
        Ok(StoredFaculty {
            entry: FacultyDirectoryEntry {
                faculty_id: cross!(&old.faculty_id),
                address: cross!(&old.address),
                faculty: old.role.faculty()?,
                former: Former(
                    old.former
                        .0
                        .iter()
                        .map(|role| role.faculty())
                        .collect::<Result<_, _>>()?,
                ),
                model: cross!(&old.model),
                codex_server_option: cross!(&old.codex_server_option),
            },
        })
    }
}

impl UpgradeFrom<StoredFacultyV1> for StoredFaculty {
    type Refusal = FacultyStructRefusal;

    fn upgrade_from(before: StoredFacultyV1) -> Decision<Self, Self::Refusal> {
        match before.current_faculty() {
            Ok(current) => Decision::Ready(current),
            Err(refusal) => Decision::Refused(refusal),
        }
    }
}

// ---- the permaflow declarations, v11 ----

/// One permaflow's declaration as 0.80 to 0.95 stored it, v11: its name a
/// Role carrying its Domain.
#[derive(Archive, RkyvSerialize, RkyvDeserialize, Debug, Clone, PartialEq)]
pub(crate) struct StoredMetaMetaflowConfigurationV11 {
    pub(crate) configure_metaflow: meta_0_138::ConfigureMetaflow,
}

/// The key a permaflow is stored under, from the Address as 0.95 archived it.
/// The engine keeps the key a row was stored under, so this is the key the
/// record names, never the one an upgrade writes.
trait KeysFormerAddress {
    fn address_key(&self) -> String;
}

impl KeysFormerAddress for role_names::Address {
    fn address_key(&self) -> String {
        rkyv::to_bytes::<rkyv::rancor::Error>(self)
            .and_then(|bytes| rkyv::from_bytes::<flow_ethos::Address, rkyv::rancor::Error>(&bytes))
            .map(|address| FlowStore::address_record_key(&address))
            .unwrap_or_default()
    }
}

impl EngineRecord for StoredMetaMetaflowConfigurationV11 {
    fn record_key(&self) -> RecordKey {
        RecordKey::new(self.configure_metaflow.address.address_key())
    }
}

impl MemoryDefinition for StoredMetaMetaflowConfigurationV11 {
    fn memory_version() -> MemoryVersion {
        MemoryVersion::new(11)
    }

    fn schema_hash() -> SchemaHash {
        SchemaHash::for_label(METAFLOW_CONFIGURATION_SCHEMA_V11)
    }
}

/// A declaration of 0.95 as the current one.
trait BecomesCurrentDeclaration {
    fn current_declaration(&self) -> Result<StoredMetaMetaflowConfiguration, FacultyStructRefusal>;
}

impl BecomesCurrentDeclaration for StoredMetaMetaflowConfigurationV11 {
    fn current_declaration(&self) -> Result<StoredMetaMetaflowConfiguration, FacultyStructRefusal> {
        let old = &self.configure_metaflow;
        Ok(StoredMetaMetaflowConfiguration {
            configure_metaflow: meta_signal_flow::ConfigureMetaflow {
                address: cross!(&old.address),
                faculty: old.role.faculty()?,
                root_option: cross!(&old.root_option),
                leave_outs: cross!(&old.leave_outs),
                system_modules: cross!(&old.system_modules),
                prompt_modules: cross!(&old.prompt_modules),
                flow_kind: cross!(&old.flow_kind),
                tool_set: cross!(&old.tool_set),
                continuity: cross!(&old.continuity),
                refresh_mode: cross!(&old.refresh_mode),
                purpose: cross!(&old.purpose),
                records: cross!(&old.records),
                effort: cross!(&old.effort),
            },
        })
    }
}

impl UpgradeFrom<StoredMetaMetaflowConfigurationV11> for StoredMetaMetaflowConfiguration {
    type Refusal = FacultyStructRefusal;

    fn upgrade_from(before: StoredMetaMetaflowConfigurationV11) -> Decision<Self, Self::Refusal> {
        match before.current_declaration() {
            Ok(current) => Decision::Ready(current),
            Err(refusal) => Decision::Refused(refusal),
        }
    }
}

// ---- recognition and the open ----

/// The identity 0.95 gave a family 0.96 changes, by its table: what a store
/// 0.95 wrote holds there and 0.96 opens.
pub(crate) trait NamesIdentityBeforeFacultyStruct {
    fn identity_before_faculty_struct(table_key: &str) -> Option<(&'static str, SchemaHash)>;
}

impl NamesIdentityBeforeFacultyStruct for FlowStore {
    fn identity_before_faculty_struct(table_key: &str) -> Option<(&'static str, SchemaHash)> {
        let (family, label) = if table_key == faculties::TABLE {
            (faculties::FAMILY, FACULTIES_SCHEMA_V1)
        } else if table_key == metaflow_declaration::META_METAFLOW_CONFIGURATION_TABLE_NAME.as_str()
        {
            (
                metaflow_declaration::META_METAFLOW_CONFIGURATION_FAMILY,
                METAFLOW_CONFIGURATION_SCHEMA_V11,
            )
        } else {
            return None;
        };
        Some((family, SchemaHash::for_label(label)))
    }
}

/// Whether a Flow version wrote a format whose store may hold the faculty
/// directory as v1 or the permaflow declarations as v11: every writer the
/// open admits before 0.96. 0.78 and 0.79 wrote the directory as v1 and the
/// declarations as v10; 0.80, 0.81, 0.86, 0.92, 0.93, 0.94 and 0.95 wrote
/// both as v1 and v11. 0.82 to 0.85 and 0.87 to 0.91 are not admitted.
pub(crate) trait WroteBeforeFacultyStruct {
    fn wrote_before_faculty_struct(&self) -> bool;
}

impl WroteBeforeFacultyStruct for NexusVersion {
    fn wrote_before_faculty_struct(&self) -> bool {
        matches!(
            (self.major.0, self.subversion.0),
            (0, 78) | (0, 79) | (0, 80) | (0, 81) | (0, 86) | (0, 92) | (0, 93) | (0, 94) | (0, 95)
        )
    }
}

/// What one family's upgrade came to.
trait SettlesFacultyStructUpgrade {
    fn settled(self, family: &str) -> Result<(), StoreError>;
}

impl<Current, Refusal: std::fmt::Debug> SettlesFacultyStructUpgrade
    for UpgradeOutcome<Current, Refusal>
{
    fn settled(self, family: &str) -> Result<(), StoreError> {
        match self {
            UpgradeOutcome::Upgraded(_) | UpgradeOutcome::AlreadyCurrent(_) => Ok(()),
            UpgradeOutcome::Refused(refusal) => Err(StoreError::FacultyStructUpgrade(format!(
                "{family} refused: {refusal:?}"
            ))),
            UpgradeOutcome::Failed(failure) => Err(StoreError::FacultyStructUpgrade(format!(
                "{family} failed: {failure:?}"
            ))),
        }
    }
}

/// Upgrades each family 0.96 changes that the store holds at its 0.95
/// identity. The gate is the identity a family is stored under, not the
/// stamp: a store 0.78 or 0.79 wrote holds the directory at v1 beside
/// declarations its own step has just upgraded to the current identity
/// directly, which this step leaves as they are.
pub(crate) trait UpgradesBeforeFacultyStruct {
    fn upgrade_before_faculty_struct(engine: &mut Engine) -> Result<(), StoreError>;
}

impl UpgradesBeforeFacultyStruct for FlowStore {
    fn upgrade_before_faculty_struct(engine: &mut Engine) -> Result<(), StoreError> {
        use faculties::DescribesFacultyTables as _;
        use metaflow_declaration::DescribesMetaflowDeclarationTable as _;
        if engine.holds_family_before::<StoredFacultyV1>() {
            engine
                .upgrade_table::<StoredFacultyV1, StoredFaculty>(StoredFaculty::descriptor())
                .settled("the faculties")?;
        }
        if engine.holds_family_before::<StoredMetaMetaflowConfigurationV11>() {
            engine
                .upgrade_table::<StoredMetaMetaflowConfigurationV11, StoredMetaMetaflowConfiguration>(
                    StoredMetaMetaflowConfiguration::descriptor(),
                )
                .settled("the permaflow declarations")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generated::memory::{Major, Revision, Subversion};
    use flow_ethos::OpenEnum as _;

    fn version(subversion: i64) -> NexusVersion {
        NexusVersion {
            major: Major(0),
            subversion: Subversion(subversion),
            revision: Revision(0),
        }
    }

    /// A name as 0.95 wrote it: `Design.System`.
    fn former_name(role_word: &str, domain_word: &str) -> role_names::Role {
        role_names::Role::named(
            role_word,
            role_names::Domain::named(domain_word, ()).expect("a domain word"),
        )
        .expect("a role word")
    }

    fn faculty(role_word: &str, domain_word: &str) -> flow_ethos::Faculty {
        flow_ethos::Faculty {
            role: flow_ethos::Role::named(role_word, ()).expect("a role word"),
            domain: flow_ethos::Domain::named(domain_word, ()).expect("a domain word"),
        }
    }

    fn ready<Current, Refusal: std::fmt::Debug>(decision: Decision<Current, Refusal>) -> Current {
        match decision {
            Decision::Ready(current) => current,
            Decision::Refused(refusal) => panic!("the row is refused: {refusal:?}"),
        }
    }

    fn address() -> role_names::Address {
        role_names::Address {
            aspect: role_names::Aspect::Mind,
            topic: role_names::Topic("flowNexus".into()),
            model: role_names::Model::Sol,
        }
    }

    #[test]
    fn a_v1_faculty_becomes_its_two_field_name_with_its_former_names_crossed() {
        let before = StoredFacultyV1 {
            entry: role_names::FacultyDirectoryEntry {
                faculty_id: role_names::FacultyId("f-1".into()),
                address: address(),
                role: former_name("Design", "System"),
                former: role_names::Former(vec![
                    former_name("Code", "System"),
                    former_name("Review", "Gardening"),
                ]),
                model: role_names::Model::Fable,
                codex_server_option: Some(role_names::CodexServer::First),
            },
        };
        let after = ready(StoredFaculty::upgrade_from(before));
        assert_eq!(after.entry.faculty_id.0, "f-1");
        assert_eq!(after.entry.faculty, faculty("Design", "System"));
        assert_eq!(
            after.entry.former,
            Former(vec![
                faculty("Code", "System"),
                faculty("Review", "Gardening")
            ])
        );
        assert_eq!(
            after.entry.address,
            flow_ethos::Address {
                aspect: flow_ethos::Aspect::Mind,
                topic: flow_ethos::Topic("flowNexus".into()),
                model: flow_ethos::Model::Sol,
            }
        );
        assert_eq!(after.entry.model, flow_ethos::Model::Fable);
        assert_eq!(
            after.entry.codex_server_option,
            Some(flow_ethos::CodexServer::First)
        );
    }

    /// A declaration as 0.95 stored it, holding `name`: every other field is
    /// the current declaration's, crossed by its archive.
    fn declaration_before(
        name: role_names::Role,
    ) -> Result<meta_0_138::ConfigureMetaflow, rkyv::rancor::Error> {
        use meta_signal_flow as meta;
        use signal_flow as ordinary;
        Ok(meta_0_138::ConfigureMetaflow {
            address: cross!(&current_address()),
            role: name,
            root_option: Some(cross!(&meta::Root("/home/li/primary".into()))),
            leave_outs: cross!(&ordinary::LeaveOuts(vec![])),
            system_modules: cross!(&ordinary::SystemModules(vec![ordinary::ModuleIdentity(
                "spirit:core:0".into()
            )])),
            prompt_modules: cross!(&ordinary::PromptModules(vec![])),
            flow_kind: cross!(&ordinary::FlowKind::Regular),
            tool_set: cross!(&ordinary::ToolSet::Default),
            continuity: cross!(&meta::Continuity::Maintained),
            refresh_mode: cross!(&meta::RefreshMode::Automatic),
            purpose: cross!(&meta::Purpose("the work".into())),
            records: cross!(&meta::Records(vec![])),
            effort: cross!(&meta::Effort::Default),
        })
    }

    fn current_address() -> flow_ethos::Address {
        flow_ethos::Address {
            aspect: flow_ethos::Aspect::Mind,
            topic: flow_ethos::Topic("flowNexus".into()),
            model: flow_ethos::Model::Sol,
        }
    }

    #[test]
    fn a_v11_declaration_named_with_an_added_domain_becomes_the_faculty() {
        let before = StoredMetaMetaflowConfigurationV11 {
            configure_metaflow: declaration_before(former_name("Code", "Added"))
                .expect("the declaration crosses"),
        };
        assert_eq!(
            before.record_key(),
            RecordKey::new(FlowStore::address_record_key(&current_address()))
        );
        let after = ready(StoredMetaMetaflowConfiguration::upgrade_from(before));
        let declared = after.configure_metaflow;
        assert_eq!(declared.faculty, faculty("Code", "Added"));
        assert_eq!(declared.address, current_address());
        assert_eq!(declared.purpose.0, "the work");
        assert_eq!(
            declared.root_option,
            Some(meta_signal_flow::Root("/home/li/primary".into()))
        );
        assert_eq!(declared.system_modules.0[0].0, "spirit:core:0");
    }

    /// The faculty settings keep their v1 identity: the registry archives
    /// the words added, and no name.
    #[test]
    fn the_faculty_settings_archive_the_same_bytes_in_both_forms() {
        use flow_ethos::OpenEnumRegistering as _;
        let mut before = role_names::Registry::default();
        let mut now = flow_ethos::Registry::default();
        for word in ["Review", "Gardening"] {
            before.roles.add(word).expect("an added role");
            now.roles.add(word).expect("an added role");
        }
        before.domains.add("Gardening").expect("an added domain");
        now.domains.add("Gardening").expect("an added domain");
        let archived = |bytes: Result<_, rkyv::rancor::Error>| -> Vec<u8> {
            let bytes: rkyv::util::AlignedVec = bytes.expect("the registry archives");
            bytes.to_vec()
        };
        assert_eq!(
            archived(rkyv::to_bytes::<rkyv::rancor::Error>(&before)),
            archived(rkyv::to_bytes::<rkyv::rancor::Error>(&now))
        );
        assert_eq!(
            faculties::SETTINGS_SCHEMA,
            "flow-nexus-meta-faculty-settings-v1"
        );
    }

    #[test]
    fn the_accepted_writer_chain_is_every_writer_admitted_before_0_96() {
        for accepted in [78, 79, 80, 81, 86, 92, 93, 94, 95] {
            assert!(
                version(accepted).wrote_before_faculty_struct(),
                "0.{accepted} wrote the old form"
            );
        }
        for refused in [77, 82, 83, 84, 85, 87, 88, 89, 90, 91, 96, 97] {
            assert!(
                !version(refused).wrote_before_faculty_struct(),
                "0.{refused} did not"
            );
        }
    }

    #[test]
    fn the_frozen_records_hold_the_identities_0_95_gave() {
        for table in [
            faculties::TABLE,
            metaflow_declaration::META_METAFLOW_CONFIGURATION_TABLE_NAME.as_str(),
        ] {
            let (_, schema_hash) = FlowStore::identity_before_faculty_struct(table)
                .expect("the table has a 0.95 identity");
            let frozen = if table == faculties::TABLE {
                StoredFacultyV1::schema_hash()
            } else {
                StoredMetaMetaflowConfigurationV11::schema_hash()
            };
            assert_eq!(schema_hash, frozen);
        }
        assert!(FlowStore::identity_before_faculty_struct(faculties::SETTINGS_TABLE).is_none());
        assert_eq!(StoredFacultyV1::memory_version(), MemoryVersion::new(1));
        assert_eq!(StoredFaculty::memory_version(), MemoryVersion::new(2));
        assert_eq!(
            StoredMetaMetaflowConfigurationV11::memory_version(),
            MemoryVersion::new(11)
        );
        assert_eq!(
            StoredMetaMetaflowConfiguration::memory_version(),
            MemoryVersion::new(12)
        );
    }
}
