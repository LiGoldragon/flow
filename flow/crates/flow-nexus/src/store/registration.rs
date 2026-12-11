//! Register records the proof already read from the running harness. A
//! receiving Memory does not displace a different local seat or announce a
//! launch. It is written before the stable path can reach it.

use super::*;
use crate::{
    binding::ChecksProcessIdentity,
    generated::memory::{
        VisitorLinkDevice, VisitorLinkInode, VisitorLinkTarget, VisitorRegistration,
    },
    registering::{ObservedRegistration, RegistrationKind, RegistrationPresence},
    socket_link::RetargetsExistingLink,
    store::{down::RecordsDown, metaflow::SleepsMetaflows, unregistration::ParksUnregisteredSeats},
};
use sema_engine::AtomicCommit;

pub(crate) trait RecordsRegistration {
    #[cfg(test)]
    fn record_and_retarget(
        &self,
        faculty: &Faculty,
        observed: ObservedRegistration,
        target: &Path,
    ) -> Result<signal_flow::FlowId, String> {
        self.record_running_registration(faculty, observed, target, RegistrationKind::Owner)
    }

    fn record_running_registration(
        &self,
        faculty: &Faculty,
        observed: ObservedRegistration,
        target: &Path,
        kind: RegistrationKind,
    ) -> Result<signal_flow::FlowId, String>;

    fn visitor_registration(&self, id: &str) -> Result<Option<VisitorRegistration>, StoreError>;
    fn visitor_process_present(&self, registration: &VisitorRegistration) -> Option<bool>;
    /// The flow whose visitor registration names the nearest ancestor of
    /// `process` (the process itself first, then at most `ancestry_limit`
    /// processes in all), reading every visitor row once.
    /// None when no ancestor is a registered visitor's process, or when the
    /// nearest such ancestor is named by more than one registration.
    fn visitor_of_process(
        &self,
        process: &Process,
        ancestry_limit: usize,
    ) -> Result<Option<signal_flow::FlowId>, StoreError>;
}

/// A visitor's recorded process, compared with a live one. The process
/// id and start token are compared here; its user, host and boot are
/// proved by `visitor_process_present`.
trait NamesVisitorProcess {
    fn is_process(&self, process: &Process) -> bool;
}

impl NamesVisitorProcess for VisitorRegistration {
    fn is_process(&self, process: &Process) -> bool {
        let proof = &self.native_owner_proof;
        proof.process_id.0 == process.pid.0
            && proof
                .process_start_token
                .0
                .parse::<i64>()
                .is_ok_and(|started| started == process.started.0)
    }
}

impl RecordsRegistration for FlowStore {
    fn record_running_registration(
        &self,
        faculty: &Faculty,
        observed: ObservedRegistration,
        target: &Path,
        kind: RegistrationKind,
    ) -> Result<signal_flow::FlowId, String> {
        let state_error = |error: StoreError| error.to_string();
        let _gate = self
            .transitions_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let ObservedRegistration {
            binding,
            node,
            link,
        } = observed;
        let id = node.flow_id.clone();
        if !binding.process_identity.is_live_process()
            || !binding
                .process_identity
                .works_in(&binding.working_directory.0)
        {
            return Err("the observed pane process changed".into());
        }
        if !super::faculties::AdmitsIncarnationModel::admits_native_model(
            self,
            faculty,
            &id.0,
            &binding.model_name.0,
        )
        .map_err(state_error)?
            || self.down(faculty).map_err(state_error)?.is_some()
        {
            return Err("the receiving faculty no longer admits the observed seat".into());
        }

        let role = CallerIdentity {
            flow_id: id.clone(),
            faculty: binding.faculty.clone(),
            model_name: binding.model_name.clone(),
        };
        let process_proof = || {
            let environment = self
                .native_owner_environment()
                .ok_or("native process provenance is unreadable")?;
            NativeOwnerProof::from_binding(&binding, &environment)
                .ok_or("the pane has no exact process provenance")
        };
        let visitor = if kind == RegistrationKind::Visitor {
            if link.target() == target {
                return Err("the visitor link must name its other Nexus".into());
            }
            let (target, device, inode) =
                link.visitor_stamp().map_err(|error| error.to_string())?;
            Some(VisitorRegistration {
                visitor_link_target: VisitorLinkTarget(target),
                visitor_link_device: VisitorLinkDevice(device),
                visitor_link_inode: VisitorLinkInode(inode),
                native_owner_proof: process_proof()?,
            })
        } else {
            None
        };
        let prior = self.stored_metaflow(faculty).map_err(state_error)?;
        let previous = self.flow_node(&id.0).map_err(state_error)?;
        let prior_role = self.role(&id.0).map_err(state_error)?;
        let parked = self.parked_owner(faculty).map_err(state_error)?;
        if self
            .parked_flow(&id)
            .map_err(state_error)?
            .is_some_and(|row| row.faculty != *faculty || row.session.0 != node.session_id.0)
            || self
                .parked_native(&node.session_id.0)
                .map_err(state_error)?
                .is_some_and(|row| row.faculty != *faculty || row.flow_id != id)
        {
            return Err("this native seat is parked at another binding".into());
        }
        if let Some(visitor) = &visitor
            && parked.is_none()
            && self
                .visitor_registration(&id.0)
                .map_err(state_error)?
                .as_ref()
                == Some(visitor)
            && previous.as_ref() == Some(&node)
            && prior_role.as_ref() == Some(&role)
            && prior
                .as_ref()
                .is_some_and(|row| row.metaflow.state == MetaflowState::Awake(id.clone()))
        {
            return Ok(id);
        }
        if link.target() == target && parked.is_none() {
            // The already-completed operation is idempotent; a link alone is
            // not proof that the receiving Memory knows the right seat.
            let exact = previous.as_ref().is_some_and(|previous| {
                previous.session_id == node.session_id
                    && previous.harness_kind == node.harness_kind
                    && previous.herdr_route_selection == node.herdr_route_selection
                    && previous.flow_lifecycle == FlowLifecycle::Active
            }) && prior_role.as_ref() == Some(&role)
                && prior
                    .as_ref()
                    .is_some_and(|prior| prior.metaflow.state == MetaflowState::Awake(id.clone()));
            return if exact {
                link.retarget(target).map_err(|error| error.to_string())?;
                Ok(id)
            } else {
                Err("the link already names this Nexus without the exact existing binding".into())
            };
        }
        if previous.is_some()
            || prior_role.is_some()
            || self
                .metaflow_awake_as(&id.0)
                .map_err(state_error)?
                .is_some()
            || prior
                .as_ref()
                .is_some_and(|prior| prior.metaflow.state != MetaflowState::Asleep)
            || self
                .down_has_competing_launch(faculty)
                .map_err(state_error)?
        {
            return Err("the receiving Memory already has a competing flow".into());
        }

        let signal_flow::HerdrRouteSelection::Available(route) = node.herdr_route_selection else {
            return Err("the registered seat does not have an exact Herdr route".into());
        };
        if self.parked_route(&route).map_err(state_error)?
            && !parked.as_ref().is_some_and(|row| {
                row.flow_id == id
                    && row.session.0 == node.session_id.0
                    && row.route.as_ref() == Some(&route)
            })
        {
            return Err("the observed pane is reserved for a parked binding".into());
        }
        let record = FlowRecord {
            flow_id: id.clone(),
            flow_type: signal_flow::FlowType(format!(
                "{}:{}",
                FlowStore::faculty_record_key(&role.faculty),
                role.model_name.0
            )),
            origin: node.origin,
            session_id_option: Some(node.session_id),
            harness_kind: node.harness_kind,
            endpoint_selection: node.endpoint_selection,
            flow_lifecycle: FlowLifecycle::Active,
            generation: parked
                .as_ref()
                .filter(|row| row.flow_id == id)
                .map_or(Generation(1), |row| row.generation),
        };
        let mut metaflow = prior
            .as_ref()
            .map(|prior| prior.metaflow.clone())
            .unwrap_or_else(|| Metaflow {
                faculty: faculty.clone(),
                state: MetaflowState::Asleep,
                past: flow_ethos::Past(vec![]),
                queue: flow_ethos::Queue(vec![]),
            });
        metaflow.state = MetaflowState::Awake(id.clone());
        metaflow.past.0.retain(|old| old != &id);
        let commit = self
            .engine
            .begin_atomic_commit()
            .assert(self.flows, record)
            .assert(
                self.herdr_routes,
                FlowHerdrRouteRecord {
                    flow_id: id.clone(),
                    herdr_route: route,
                },
            )
            .assert(
                self.roles,
                StoredRole {
                    caller_identity: role,
                    visitor_registration_option: visitor.clone(),
                },
            );
        let commit = if visitor.is_none() {
            commit.assert(
                self.native_owner_proofs,
                NativeOwnerProofRecord {
                    flow_id: id.clone(),
                    native_owner_proof: process_proof()?,
                },
            )
        } else {
            commit
        };
        let commit = if prior.is_some() {
            commit.mutate(self.metaflows, StoredMetaflow { metaflow })
        } else {
            commit.assert(self.metaflows, StoredMetaflow { metaflow })
        };
        let commit = if let Some(parked) = &parked {
            commit.retract(self.unregistered_seats, parked.record_key())
        } else {
            commit
        };
        self.commit_flow_bindings(commit).map_err(state_error)?;
        if visitor.is_some() {
            return Ok(id);
        }
        if let Err(error) = link.retarget(target) {
            // Restore this exact draft, never a foreign or previous seat.
            let key = RecordKey::new(id.0.clone());
            let undo = self
                .engine
                .begin_atomic_commit()
                .retract(self.flows, key.clone())
                .retract(self.herdr_routes, key.clone())
                .retract(self.roles, key.clone())
                .retract(self.native_owner_proofs, key);
            let undo = if let Some(prior) = prior {
                undo.mutate(self.metaflows, prior)
            } else {
                undo.retract(
                    self.metaflows,
                    RecordKey::new(FlowStore::faculty_record_key(faculty)),
                )
            };
            let undo = if let Some(parked) = parked {
                undo.assert(self.unregistered_seats, parked)
            } else {
                undo
            };
            self.commit_flow_bindings(undo).map_err(|undo| format!("socket link refused ({error}); receiving Memory could not restore its exact prior rows: {undo}"))?;
            return Err(format!("socket link refused: {error}"));
        }
        Ok(id)
    }

    fn visitor_registration(&self, id: &str) -> Result<Option<VisitorRegistration>, StoreError> {
        let rows = self
            .engine
            .match_records(QueryPlan::key(self.roles, RecordKey::new(id)))?;
        Ok(rows
            .records()
            .first()
            .and_then(|row| row.visitor_registration_option.clone()))
    }

    fn visitor_of_process(
        &self,
        process: &Process,
        ancestry_limit: usize,
    ) -> Result<Option<signal_flow::FlowId>, StoreError> {
        let rows = self.engine.match_records(QueryPlan::all(self.roles))?;
        let visitors = rows
            .records()
            .iter()
            .filter_map(|row| {
                row.visitor_registration_option
                    .as_ref()
                    .map(|registration| (&row.caller_identity.flow_id, registration))
            })
            .collect::<Vec<_>>();
        if visitors.is_empty() {
            return Ok(None);
        }
        for ancestor in FlowStore::process_lineage(process, ancestry_limit) {
            let named = visitors
                .iter()
                .filter(|(_, registration)| registration.is_process(&ancestor))
                .map(|(flow_id, _)| (*flow_id).clone())
                .collect::<Vec<_>>();
            match named.as_slice() {
                [] => continue,
                [flow_id] => return Ok(Some(flow_id.clone())),
                _ => return Ok(None),
            }
        }
        Ok(None)
    }

    fn visitor_process_present(&self, registration: &VisitorRegistration) -> Option<bool> {
        match registration
            .native_owner_proof
            .current_process_state(self.native_owner_environment().as_ref())
        {
            NativeOwnerState::Live => Some(true),
            NativeOwnerState::Dead => Some(false),
            NativeOwnerState::Unknown => None,
        }
    }
}

/// Rewrites a visitor's recorded start token, for tests of a process whose
/// pid is the registered one under another start.
#[cfg(test)]
pub(crate) trait SeedsVisitorStartToken {
    fn seed_visitor_start_token(&self, id: &str, token: &str);
}

#[cfg(test)]
impl SeedsVisitorStartToken for FlowStore {
    fn seed_visitor_start_token(&self, id: &str, token: &str) {
        let mut row = self
            .engine
            .match_records(QueryPlan::key(self.roles, RecordKey::new(id)))
            .expect("role read")
            .records()
            .first()
            .cloned()
            .expect("a visitor role");
        let registration = row
            .visitor_registration_option
            .as_mut()
            .expect("a visitor registration");
        registration.native_owner_proof.process_start_token =
            meta_signal_flow::ProcessStartToken(token.into());
        self.commit_flow_bindings(self.engine.begin_atomic_commit().mutate(self.roles, row))
            .expect("role rewritten");
    }
}

pub(crate) trait WithdrawsLocalRegistration {
    fn withdraw_if_foreign(
        &self,
        faculty: &Faculty,
        presence: impl Fn(&signal_flow::FlowId) -> Result<RegistrationPresence, StoreError>,
    ) -> Result<RegistrationPresence, StoreError>;
}

impl WithdrawsLocalRegistration for FlowStore {
    fn withdraw_if_foreign(
        &self,
        faculty: &Faculty,
        presence: impl Fn(&signal_flow::FlowId) -> Result<RegistrationPresence, StoreError>,
    ) -> Result<RegistrationPresence, StoreError> {
        let _gate = self
            .transitions_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let Some(mut row) = self.stored_metaflow(faculty)? else {
            return Ok(RegistrationPresence::Local);
        };
        let id = match &row.metaflow.state {
            MetaflowState::Awake(id) => match presence(id)? {
                RegistrationPresence::Foreign => id.clone(),
                other => return Ok(other),
            },
            MetaflowState::Asleep => {
                // Keep historical queues from waking a faculty the old
                // Nexus has withdrawn, without another ownership marker.
                let Some(last) = row.metaflow.past.0.last() else {
                    return Ok(RegistrationPresence::Local);
                };
                let read = presence(last)?;
                // A visitor whose end this Nexus recorded before reading it
                // gone keeps its registration and its link past its process.
                // They are withdrawn now, as an Awake visitor's are, and the
                // faculty is read again.
                let Some(visitor) = self
                    .visitor_registration(&last.0)?
                    .filter(|_| read == RegistrationPresence::Foreign)
                else {
                    return Ok(read);
                };
                self.commit_flow_bindings(
                    self.stage_withdrawal(self.engine.begin_atomic_commit(), last)?,
                )?;
                self.remove_withdrawn_visitor_link(last, &visitor);
                return presence(last);
            }
        };
        let visitor = self.visitor_registration(&id.0)?;
        let update = self.stage_withdrawal(self.engine.begin_atomic_commit(), &id)?;
        let withdrawn = id.clone();
        row.metaflow.state = MetaflowState::Asleep;
        row.metaflow.past.0.retain(|old| old != &id);
        row.metaflow.past.0.push(id);
        self.commit_flow_bindings(update.mutate(self.metaflows, row))?;
        if let Some(visitor) = visitor {
            self.remove_withdrawn_visitor_link(&withdrawn, &visitor);
        }
        self.metaflow_changes.announce();
        Ok(RegistrationPresence::Foreign)
    }
}

/// What withdrawing one flow from this Nexus takes away: its rows, staged
/// together, and after their commit its visitor link.
trait StagesWithdrawal {
    fn stage_withdrawal(
        &self,
        update: AtomicCommit,
        id: &signal_flow::FlowId,
    ) -> Result<AtomicCommit, StoreError>;
    /// The visitor's own link goes with it; a failure here never undoes the
    /// withdrawal.
    fn remove_withdrawn_visitor_link(
        &self,
        withdrawn: &signal_flow::FlowId,
        visitor: &VisitorRegistration,
    );
}

impl StagesWithdrawal for FlowStore {
    fn stage_withdrawal(
        &self,
        mut update: AtomicCommit,
        id: &signal_flow::FlowId,
    ) -> Result<AtomicCommit, StoreError> {
        use super::responder_authority::StagesResponderAuthority;
        let key = RecordKey::new(id.0.clone());
        if self.flow(&id.0)?.is_some() {
            update = update.retract(self.flows, key.clone());
        }
        if self.herdr_route(&id.0)?.is_some() {
            update = update.retract(self.herdr_routes, key.clone());
        }
        if self.role(&id.0)?.is_some() {
            update = update.retract(self.roles, key.clone());
        }
        if self.native_owner_proof_record(&id.0)?.is_some() {
            update = update.retract(self.native_owner_proofs, key);
        }
        self.stage_authority_revocation(update, &id.0)
    }

    fn remove_withdrawn_visitor_link(
        &self,
        withdrawn: &signal_flow::FlowId,
        visitor: &VisitorRegistration,
    ) {
        use super::socket_links::ConfiguresSocketLinks;
        use crate::socket_link::RemovesVisitorLink;
        if let Err(error) = self
            .launch_sockets()
            .map_err(|error| error.to_string())
            .and_then(|sockets| {
                sockets
                    .remove_visitor_link(withdrawn, visitor)
                    .map_err(|error| error.to_string())
            })
        {
            eprintln!(
                "flow-nexus: could not remove the withdrawn visitor link of {}: {error}",
                withdrawn.0
            );
        }
    }
}
