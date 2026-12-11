//! Validate the opened generation before it gains any serving capability.
use super::*;
use std::collections::BTreeMap;

pub(crate) trait ChecksStartup {
    fn validate_startup(&mut self) -> Result<(), StoreError>;
    fn disputed_claims(&self) -> &BTreeMap<String, Vec<Faculty>>;
    fn disputed_claim(&self, flow: &str) -> Result<bool, StoreError>;
    fn disputed_faculty(&self, faculty: &Faculty) -> Result<Option<String>, StoreError>;
    fn disputed_pane(&self, session: &str, pane: &str) -> Result<Option<String>, StoreError>;
}

trait ChecksFamily {
    fn checked<T>(&self, table: TableReference<T>) -> Result<Vec<T>, StoreError>
    where
        T: sema_engine::EngineStoredRecord + Send + Sync + 'static,
        T::Archived: rkyv::Deserialize<T, rkyv::api::high::HighDeserializer<rkyv::rancor::Error>>
            + for<'a> rkyv::bytecheck::CheckBytes<
                rkyv::rancor::Strategy<
                    rkyv::validation::Validator<
                        rkyv::validation::archive::ArchiveValidator<'a>,
                        rkyv::validation::shared::SharedValidator,
                    >,
                    rkyv::rancor::Error,
                >,
            >;
}

impl ChecksFamily for FlowStore {
    fn checked<T>(&self, table: TableReference<T>) -> Result<Vec<T>, StoreError>
    where
        T: sema_engine::EngineStoredRecord + Send + Sync + 'static,
        T::Archived: rkyv::Deserialize<T, rkyv::api::high::HighDeserializer<rkyv::rancor::Error>>
            + for<'a> rkyv::bytecheck::CheckBytes<
                rkyv::rancor::Strategy<
                    rkyv::validation::Validator<
                        rkyv::validation::archive::ArchiveValidator<'a>,
                        rkyv::validation::shared::SharedValidator,
                    >,
                    rkyv::rancor::Error,
                >,
            >,
    {
        let rows = self
            .engine
            .storage_reader()
            .read(|read| table.sema_table().iter(read))
            .map_err(|error| {
                StoreError::StartupValidation(format!("{}: {error}", table.name().as_str()))
            })?;
        rows.into_iter()
            .map(|(key, record)| {
                if key == record.record_key().to_owned_string() {
                    Ok(record)
                } else {
                    Err(StoreError::StartupValidation(format!(
                        "{}: row {key:?} carries a different identity",
                        table.name().as_str()
                    )))
                }
            })
            .collect()
    }
}

impl ChecksStartup for FlowStore {
    fn validate_startup(&mut self) -> Result<(), StoreError> {
        macro_rules! families {
            ($($($field:ident).+),+ $(,)?) => { $( drop(self.checked(self.$($field).+)?); )+ };
        }
        families!(
            state,
            configuration,
            runtime_configuration,
            flows,
            native_owner_proofs,
            metaflow_processes,
            metaflow_locks,
            herdr_routes,
            launch_attempts,
            launch_panes,
            launch_outcomes,
            pending_reaps,
            pending_handovers,
            replacements,
            roles,
            down_permaflows,
            implicit_down_starts,
            event_tables.events,
            context_sizes,
            warning_progress,
            faculty_holds,
            opened_threads,
            send_calls,
            launch_cleanups,
            native_absences,
            launches_without_panes,
            launch_reservation_owners,
            launch_claim_attempts,
            unbegun_launches,
            compactions,
            successor_intents,
            ordered_replacements,
            undecodable_frames,
            turn_ends,
            caller_only.registrations,
            caller_only.returns,
            scheduled_reminders,
            fresh_launch_cohorts,
            current_seats,
            forced_seats,
            revoked_launches,
            flow_transitions,
            hold,
            permaflow_holds,
            launch_start_permits,
            held_launches,
            heartbeat_standings,
            restarts,
            seat_births,
            handovers,
            handover_reminders,
            attempt_memberships.memberships,
            attempt_memberships.built,
            meta_configuration_tables.handover,
            meta_configuration_tables.nexus,
            meta_configuration_tables.models,
            meta_configuration_tables.model_efforts,
            meta_configuration_tables.thresholds,
            meta_configuration_tables.send_servers,
            meta_configuration_tables.metaflows,
            meta_configuration_tables.investigation,
            meta_configuration_tables.request_policy,
            meta_configuration_tables.harness_flags,
            meta_configuration_tables.heartbeat,
            meta_configuration_tables.protected_faculties,
            meta_configuration_tables.presentation_faculties,
            meta_configuration_tables.harness_hook,
            meta_configuration_tables.turn_retention,
            meta_configuration_tables.waits,
            meta_configuration_tables.ancestry,
            meta_configuration_tables.readiness,
            meta_configuration_tables.codex_cold_resumes,
            meta_configuration_tables.codex_child_poll,
            meta_configuration_tables.codex_app_server_timeout,
            meta_configuration_tables.curriculum_answer_limit,
            meta_configuration_tables.flow_mcp_server_name,
            meta_configuration_tables.remembering_depth,
            delivery_tables.deliveries,
            delivery_tables.pane_leases,
            delivery_tables.configuration,
            queue_delivery.counter,
            queue_delivery.requests,
            queue_delivery.attempts,
            send_outcomes.counter,
            send_outcomes.outcomes,
            logical_deliveries.counter,
            logical_deliveries.current,
            logical_deliveries.events,
            logical_deliveries.simplified_replies,
            logical_deliveries.dry_seats,
            logical_deliveries.purposes,
            logical_deliveries.request_ids,
            logical_deliveries.deliver_calls,
            logical_deliveries.store_identity,
        );
        let mut claims: BTreeMap<String, Vec<Faculty>> = BTreeMap::new();
        for row in self.checked(self.metaflows)? {
            let metaflow = row.metaflow;
            if let flow_ethos::State::Awake(id) = metaflow.state {
                claims.entry(id.0).or_default().push(metaflow.faculty);
            }
        }
        claims.retain(|_, faculties| faculties.len() > 1);
        self.disputed_claims = claims;
        Ok(())
    }

    fn disputed_claims(&self) -> &BTreeMap<String, Vec<Faculty>> {
        &self.disputed_claims
    }

    fn disputed_claim(&self, flow: &str) -> Result<bool, StoreError> {
        if !self.disputed_claims.contains_key(flow) {
            return Ok(false);
        }
        let rows = self.engine.match_records(QueryPlan::all(self.metaflows))?;
        Ok(rows
            .records()
            .iter()
            .filter(|row| {
                matches!(
                    &row.metaflow.state, flow_ethos::State::Awake(id) if id.0 == flow
                )
            })
            .take(2)
            .count()
            == 2)
    }

    fn disputed_faculty(&self, faculty: &Faculty) -> Result<Option<String>, StoreError> {
        let rows = self.engine.match_records(QueryPlan::key(
            self.metaflows,
            RecordKey::new(Self::faculty_record_key(faculty)),
        ))?;
        if let [row] = rows.records()
            && let flow_ethos::State::Awake(id) = &row.metaflow.state
            && self.disputed_claim(&id.0)?
        {
            return Ok(Some(id.0.clone()));
        }
        Ok(None)
    }

    fn disputed_pane(&self, session: &str, pane: &str) -> Result<Option<String>, StoreError> {
        if self.disputed_claims.is_empty() {
            return Ok(None);
        }
        let rows = self
            .engine
            .match_records(QueryPlan::all(self.herdr_routes))?;
        for row in rows.records() {
            if row.herdr_route.herdr_session_name.0 == session
                && row.herdr_route.herdr_pane_id.0 == pane
                && self.disputed_claim(&row.flow_id.0)?
            {
                return Ok(Some(row.flow_id.0.clone()));
            }
        }
        Ok(None)
    }
}
