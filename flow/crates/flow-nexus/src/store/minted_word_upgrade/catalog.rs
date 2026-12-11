//! The 0.98 families whose rows transitively held a faculty or its registry,
//! and the two whose rows held a typed effort.

use super::super::typed_effort::SpellsTypedEffort;
use super::*;

pub(super) trait ConvertsWordFamilies: Sized {
    fn convert_families(self, from_faculty_key: bool) -> Result<Self, StoreError>;
}

/// A permaflow's declaration as 0.98.4 held it: its typed effort is the
/// harness's spelling now, and every other field is re-archived.
fn metaflow_configuration_crossed(
    old: &frozen::operation_memory::StoredMetaMetaflowConfiguration,
) -> Result<crate::generated::memory::StoredMetaMetaflowConfiguration, rancor::Error> {
    let old = &old.configure_metaflow;
    Ok(crate::generated::memory::StoredMetaMetaflowConfiguration {
        configure_metaflow: meta_signal_flow::ConfigureMetaflow {
            faculty: rearchived(&old.faculty)?,
            model: old.model.clone(),
            root_option: old.root_option.clone(),
            leave_outs: old.leave_outs.clone(),
            system_modules: old.system_modules.clone(),
            prompt_modules: old.prompt_modules.clone(),
            flow_kind: old.flow_kind.clone(),
            tool_set: old.tool_set.clone(),
            continuity: old.continuity.clone(),
            refresh_mode: old.refresh_mode.clone(),
            purpose: old.purpose.clone(),
            records: old.records.clone(),
            effort: old.effort.spelled(),
        },
    })
}

/// One model's effort as 0.98.4 held it, typed: the harness's spelling now.
fn model_effort_crossed(
    old: &frozen::operation_memory::StoredModelEffort,
) -> Result<crate::generated::memory::StoredModelEffort, rancor::Error> {
    Ok(crate::generated::memory::StoredModelEffort {
        model_effort: meta_signal_flow::ModelEffort {
            model: rearchived(&old.model_effort.model)?,
            effort: old.model_effort.effort.spelled(),
        },
    })
}

macro_rules! families {
    (@cross $old:ty, $new:ty) => {
        (|old: &$old| rearchived::<$old, $new>(old)) as fn(&$old) -> Result<$new, rancor::Error>
    };
    (@cross $old:ty, $new:ty, finish $finish:path) => {
        (|old: &$old| rearchived::<$old, $new>(old).map($finish))
            as fn(&$old) -> Result<$new, rancor::Error>
    };
    (@cross $old:ty, $new:ty, cross $cross:path) => {
        $cross as fn(&$old) -> Result<$new, rancor::Error>
    };
    ($( $old:ty, $new:ty, $table:literal, $v:literal, $label:literal $(, $how:ident $path:path)?; )*) => {
        $(impl MemoryDefinition for $old {
            fn memory_version() -> MemoryVersion { MemoryVersion::new($v) }
            fn schema_hash() -> SchemaHash { SchemaHash::for_label($label) }
        })*

        impl ConvertsWordFamilies for MintedWordUpgrade<'_> {
            fn convert_families(mut self, from_faculty_key: bool) -> Result<Self, StoreError> {
                $(if !from_faculty_key || !super::super::faculty_key_upgrade::converts_family($table) {
                    self = self.convert::<$old,$new>($table, families!(@cross $old, $new $(, $how $path)?))?;
                })*
                Ok(self)
            }
        }

        #[cfg(test)]
        pub(in super::super) const TABLES: &[&str] = &[ $( $table, )* ];

        #[cfg(test)]
        #[test]
        fn declared_predecessors_are_the_previous_version_of_each_current_catalog_family() {
            let mut seen = std::collections::HashSet::new();
            $(assert!(seen.insert($table));
              assert_eq!(<$new as MemoryDefinition>::memory_version().value(), $v + 1, "{}", $table);
              let (_, registered) = FlowStore::current_flow_family_identity($table).expect($table);
              assert_eq!(registered, <$new as MemoryDefinition>::schema_hash(), "{}", $table);
              assert_ne!(registered, <$old as MemoryDefinition>::schema_hash(), "{}", $table);
            )*
        }

        #[cfg(test)]
        pub(in super::super) fn cross_archived(table: &str, bytes: &[u8]) -> Option<Result<Vec<u8>, rancor::Error>> {
            match table {
                $($table => Some((|| {
                    let old = rkyv::from_bytes::<$old, rancor::Error>(bytes)?;
                    let current = (families!(@cross $old, $new $(, $how $path)?))(&old)?;
                    Ok(rkyv::to_bytes::<rancor::Error>(&current)?.to_vec())
                })()),)*
                _ => None
            }
        }
    }
}

families! {
    frozen::operation_memory::AttemptMembership, crate::generated::memory::AttemptMembership, "flow_nexus_queue_attempt_memberships", 2, "flow-nexus-queue-attempt-membership-v2";
    frozen::operation_memory::CallerOnlyRegistration, crate::generated::memory::CallerOnlyRegistration, "flow_nexus_caller_only_registrations", 2, "flow-nexus-caller-only-registration-v2";
    frozen::operation_memory::Compaction, crate::generated::memory::Compaction, "flow_nexus_compactions", 3, "flow-nexus-compaction-v3";
    frozen::operation_memory::CurrentLogicalDelivery, crate::generated::memory::CurrentLogicalDelivery, "flow_nexus_logical_delivery_current", 10, "flow-nexus-logical-delivery-current-v10";
    frozen::operation_memory::DeliverCall, crate::generated::memory::DeliverCall, "flow_nexus_deliver_calls", 4, "flow-nexus-deliver-call-v4";
    frozen::operation_memory::DeliveryConfiguration, crate::generated::memory::DeliveryConfiguration, "flow_nexus_delivery_configuration", 3, "flow-nexus-delivery-configuration-v3";
    frozen::operation_memory::FacultyHold, crate::generated::memory::FacultyHold, "flow_nexus_address_holds", 9, "flow-nexus-address-hold-v9";
    frozen::operation_memory::Flow, crate::generated::memory::Flow, "flow_nexus_flow_transitions", 2, "flow-nexus-flow-transitions-v2";
    frozen::operation_memory::FreshLaunchCohort, crate::generated::memory::FreshLaunchCohort, "flow_nexus_fresh_launch_cohorts", 2, "flow-nexus-fresh-launch-cohort-v2";
    frozen::operation_memory::HandoverMemory, crate::generated::memory::HandoverMemory, "flow_nexus_handovers", 3, "flow-nexus-handover-v3";
    frozen::operation_memory::HandoverReminder, crate::generated::memory::HandoverReminder, "flow_nexus_handover_reminders", 2, "flow-nexus-handover-reminder-v2";
    frozen::operation_memory::LogicalDeliveryEvent, crate::generated::memory::LogicalDeliveryEvent, "flow_nexus_logical_delivery_events", 9, "flow-nexus-logical-delivery-event-v9";
    frozen::operation_memory::LogicalDeliveryPurpose, crate::generated::memory::LogicalDeliveryPurpose, "flow_nexus_logical_delivery_purposes", 3, "flow-nexus-logical-delivery-purpose-v3";
    frozen::operation_memory::OrderedReplacement, crate::generated::memory::OrderedReplacement, "flow_nexus_ordered_replacements", 4, "flow-nexus-ordered-replacement-v4";
    frozen::operation_memory::PendingHandover, crate::generated::memory::PendingHandover, "flow_nexus_pending_handovers", 2, "flow-nexus-pending-handover-v2";
    frozen::operation_memory::PendingReap, crate::generated::memory::PendingReap, "flow_nexus_pending_reaps", 3, "flow-nexus-pending-reap-v3";
    frozen::operation_memory::PullOnlyReturn, crate::generated::memory::PullOnlyReturn, "flow_nexus_pull_only_returns", 2, "flow-nexus-pull-only-return-v2";
    frozen::operation_memory::QueueDeliveryAttempt, crate::generated::memory::QueueDeliveryAttempt, "flow_nexus_queue_delivery_attempts", 12, "flow-nexus-queue-delivery-attempt-v12";
    frozen::operation_memory::ScheduledReminder, crate::generated::memory::ScheduledReminder, "flow_nexus_scheduled_reminders", 2, "flow-nexus-scheduled-reminder-v2";
    frozen::operation_memory::SimplifiedReplyBinding, crate::generated::memory::SimplifiedReplyBinding, "flow_nexus_simplified_reply_bindings", 3, "flow-nexus-simplified-reply-binding-v3";
    frozen::operation_memory::StoredDeliveryRequest, crate::generated::memory::StoredDeliveryRequest, "flow_nexus_queue_delivery_requests", 10, "flow-nexus-queue-delivery-request-v10";
    frozen::operation_memory::StoredHeartbeatStanding, crate::generated::memory::StoredHeartbeatStanding, "flow_nexus_heartbeat_standings", 3, "flow-nexus-heartbeat-standing-v3";
    frozen::operation_memory::StoredLaunchAttempt, crate::generated::memory::StoredLaunchAttempt, "flow_nexus_launch_attempts", 7, "flow-nexus-launch-attempt-v7";
    frozen::operation_memory::StoredLaunchOutcome, crate::generated::memory::StoredLaunchOutcome, "flow_nexus_launch_outcomes", 14, "flow-nexus-launch-outcome-v14";
    frozen::operation_memory::StoredMetaHarnessFlagsConfiguration, crate::generated::memory::StoredMetaHarnessFlagsConfiguration, "flow_nexus_meta_harness_flags_configuration", 3, "flow-nexus-meta-harness-flags-configuration-v3";
    frozen::operation_memory::StoredMetaHeartbeatConfiguration, crate::generated::memory::StoredMetaHeartbeatConfiguration, "flow_nexus_meta_heartbeat_configuration", 3, "flow-nexus-meta-heartbeat-configuration-v3";
    frozen::operation_memory::StoredMetaInvestigationConfiguration, crate::generated::memory::StoredMetaInvestigationConfiguration, "flow_nexus_meta_investigation_configuration", 3, "flow-nexus-meta-investigation-configuration-v3";
    frozen::operation_memory::StoredMetaMetaflowConfiguration, crate::generated::memory::StoredMetaMetaflowConfiguration, "flow_nexus_meta_metaflow_configuration", 13, "flow-nexus-meta-metaflow-configuration-v13", cross metaflow_configuration_crossed;
    frozen::operation_memory::StoredMetaNexusConfiguration, crate::generated::memory::StoredMetaNexusConfiguration, "flow_nexus_meta_nexus_configuration", 7, "flow-nexus-meta-nexus-configuration-v7";
    frozen::operation_memory::StoredMetaPresentationFacultyConfiguration, crate::generated::memory::StoredMetaPresentationFacultyConfiguration, "flow_nexus_meta_presentation_faculty_configuration", 1, "flow-nexus-meta-presentation-faculty-configuration-v1";
    frozen::operation_memory::StoredMetaProtectedFacultyConfiguration, crate::generated::memory::StoredMetaProtectedFacultyConfiguration, "flow_nexus_meta_protected_address_configuration", 2, "flow-nexus-meta-protected-address-configuration-v2";
    frozen::operation_memory::StoredMetaflow, crate::generated::memory::StoredMetaflow, "flow_nexus_metaflows", 10, "flow-nexus-metaflow-v10";
    frozen::operation_memory::StoredMetaflowLock, crate::generated::memory::StoredMetaflowLock, "flow_nexus_metaflow_locks", 3, "flow-nexus-metaflow-lock-v3";
    frozen::operation_memory::StoredMetaflowProcess, crate::generated::memory::StoredMetaflowProcess, "flow_nexus_metaflow_processes", 3, "flow-nexus-metaflow-process-v3";
    frozen::operation_memory::StoredModelEffort, crate::generated::memory::StoredModelEffort, "flow_nexus_model_effort", 2, "flow-nexus-model-effort-v2", cross model_effort_crossed;
    frozen::operation_memory::StoredPermaflowHold, crate::generated::memory::StoredPermaflowHold, "flow_nexus_permaflow_holds", 2, "flow-nexus-permaflow-holds-v2";
    frozen::operation_memory::StoredRestart, crate::generated::memory::StoredRestart, "flow_nexus_restarts", 2, "flow-nexus-restart-v2";
    frozen::operation_memory::StoredRole, crate::generated::memory::StoredRole, "flow_nexus_roles", 3, "flow-nexus-role-v3";
    frozen::operation_memory::StoredSendOutcome, crate::generated::memory::StoredSendOutcome, "flow_nexus_send_outcomes", 12, "flow-nexus-send-outcome-v12";
    frozen::operation_memory::SuccessorIntent, crate::generated::memory::SuccessorIntent, "flow_nexus_successor_intents", 6, "flow-nexus-successor-intent-v6";
    frozen::operation_memory::TurnEndRecord, crate::generated::memory::TurnEndRecord, "flow_nexus_turn_ends", 2, "flow-nexus-turn-end-v2", finish RebuildsTurnEndKey::with_current_key;
    frozen::operation_send_tool::SendCall, crate::generated::send_tool::SendCall, "flow_nexus_send_calls", 12, "flow-nexus-send-call-v12";
    frozen::store_down::DownRecord, crate::store::down::DownRecord, "flow_nexus_down_permaflows", 2, "flow-nexus-down-permaflow-v2";
    frozen::store_down::ImplicitDownStart, crate::store::down::ImplicitDownStart, "flow_nexus_implicit_down_starts", 2, "flow-nexus-implicit-down-start-v2";
    frozen::store_faculties::StoredFaculty, crate::store::faculties::StoredFaculty, "flow_nexus_meta_faculties", 3, "flow-nexus-meta-faculties-v3";
    frozen::store_faculties::StoredFacultySettings, crate::store::faculties::StoredFacultySettings, "flow_nexus_meta_faculty_settings", 1, "flow-nexus-meta-faculty-settings-v1";
    frozen::store_force_assign::ForcedSeat, crate::store::force_assign::ForcedSeat, "flow_nexus_forced_seats", 2, "flow-nexus-forced-seat-v2";
    frozen::store_launch_no_pane::LaunchNoPaneRecord, crate::store::launch_no_pane::LaunchNoPaneRecord, "flow_nexus_launches_without_panes", 4, "flow-nexus-launch-no-pane-v4";
    frozen::store_launch_reservation_owner::LaunchClaimAttempt, crate::store::launch_reservation_owner::LaunchClaimAttempt, "flow_nexus_launch_claim_attempts", 4, "flow-nexus-launch-claim-attempt-v4";
    frozen::store_native_absence::NativeAbsenceRecord, crate::store::native_absence::NativeAbsenceRecord, "flow_nexus_native_absences", 4, "flow-nexus-native-absence-v4";
    frozen::store_responder_authority::ResponderAuthority, crate::store::responder_authority::ResponderAuthority, "flow_nexus_codex_responder_authority", 2, "flow-nexus-codex-responder-authority-v2";
    frozen::store_unbegun_launch::UnbegunLaunch, crate::store::unbegun_launch::UnbegunLaunch, "flow_nexus_unbegun_launches", 3, "flow-nexus-unbegun-launch-v3";
    frozen::store_unregistration::UnregisteredSeat, crate::store::unregistration::UnregisteredSeat, "flow_nexus_unregistered_seats", 2, "flow-nexus-unregistered-seat-v2";
}
