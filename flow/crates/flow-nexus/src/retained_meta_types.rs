//! The typed projections of the types the retained meta contracts, 0.118 and
//! 0.138, hold a faculty's name in, and that both declare identically but for
//! the name: a Role carrying its Domain where the current contract has a
//! Faculty. Each retained entrance invokes these once, with its crate's name,
//! so the types of each crate are projected by their own impls; none is
//! archived as another's bytes. A name is read and written by the leaves of
//! `faculty_crossing`, and what holds none crosses by archive.
//!
//! The invoking module names the current meta contract `current`.

/// A permaflow's rename, `Rename.{ Target Role }`: the new name is a Role
/// carrying its Domain in the retained declaration, and the Faculty `faculty`
/// of the current one. It is the one field that was renamed, so the type is
/// written by hand.
macro_rules! project_meta_name_types {
    ($old:ident, $contract:literal) => {
        impl $crate::retained_ordinary::ProjectsToCurrent for $old::Rename_Data {
            type Current = current::Rename_Data;
            fn to_current(
                &self,
            ) -> Result<current::Rename_Data, $crate::retained_ordinary::ProjectionFailure> {
                Ok(current::Rename_Data {
                    target: $crate::retained_ordinary::ProjectsToCurrent::to_current(&self.target)?,
                    faculty: $crate::faculty_crossing::JournalsFormerName::journal_former_name(
                        &self.role, $contract,
                    )?,
                })
            }
        }
        impl $crate::retained_ordinary::ProjectsToOld<$old::Rename_Data> for current::Rename_Data {
            fn to_old(
                &self,
            ) -> Result<$old::Rename_Data, $crate::retained_ordinary::ProjectionFailure> {
                Ok($old::Rename_Data {
                    target: $crate::retained_ordinary::ProjectsToOld::to_old(&self.target)?,
                    role: $crate::faculty_crossing::BecomesFormerName::former_name(&self.faculty)?,
                })
            }
        }
        $crate::retained_ordinary::project_crossing!(both; struct $old::NextModel_Data => current::NextModel_Data {
            typed: [target];
            crossed: [model];
        });
        $crate::retained_ordinary::project_crossing!(both; struct $old::NextCodexServer_Data => current::NextCodexServer_Data {
            typed: [target];
            crossed: [codex_server_option];
        });
        $crate::retained_ordinary::project_type!(outputs; newtype $old::DeclaredName => current::DeclaredName);
        $crate::retained_ordinary::project_type!(outputs; newtype $old::HeldName => current::HeldName);
        $crate::retained_ordinary::project_crossing!(outputs; struct $old::DeclaredNameDiffers => current::DeclaredNameDiffers {
            typed: [declared_name, held_name];
            crossed: [address];
        });
        $crate::retained_ordinary::project_type!(outputs; newtype $old::Directory => current::Directory);
        $crate::retained_ordinary::project_crossing!(outputs; struct $old::FacultyDirectory => current::FacultyDirectory {
            typed: [directory];
            crossed: [added_roles, added_domains, default_server];
        });
        $crate::retained_ordinary::project_type!(outputs; newtype $old::ConfiguredMetaflows => current::ConfiguredMetaflows);
    };
}
pub(crate) use project_meta_name_types;

/// The message a peer types or vets, `DeliveryRequest`, down to the Reading
/// that names who it is from. The invoking module names the retained
/// ordinary contract's Reading types by projecting them itself.
macro_rules! project_meta_delivery_types {
    ($old:ident) => {
        $crate::retained_ordinary::project_crossing!(inputs; enum $old::Content => current::Content {
            unit: [];
            typed: [Waking];
            crossed: [Text, Living];
            old_only: [];
            cur_only: [];
        });
        $crate::retained_ordinary::project_crossing!(inputs; struct $old::Letter => current::Letter {
            typed: [content];
            crossed: [visible_sender];
        });
        $crate::retained_ordinary::project_crossing!(inputs; enum $old::Message => current::Message {
            unit: [];
            typed: [HardAbrupt, MiddleAbrupt, Soft];
            crossed: [];
            old_only: [];
            cur_only: [];
        });
        $crate::retained_ordinary::project_crossing!(inputs; struct $old::DeliveryRequest => current::DeliveryRequest {
            typed: [message];
            crossed: [typing_idempotency_key, flow_id];
        });
    };
}
pub(crate) use project_meta_delivery_types;
