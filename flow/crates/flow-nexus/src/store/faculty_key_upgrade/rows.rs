//! The crossings of the rows the store modules declare by hand, and of the
//! one generated row whose key is held in its own field. Each is a row of
//! 0.97 as the row of 0.98 its module declares.

use super::context::{Context, Crosses, Refusal, cross};
use super::frozen;
use crate::generated::memory::TurnEndRecord;
use crate::store::turn_end::KeysFacultyTurnEnd as _;
use crate::store::{
    down, force_assign, launch_no_pane, launch_reservation_owner, native_absence,
    responder_authority, unbegun_launch, unregistration,
};

impl Crosses for frozen::DownRecord {
    type Current = down::DownRecord;

    fn crosses(&self, context: &Context) -> Result<Self::Current, Refusal> {
        Ok(down::DownRecord {
            faculty: self.address.crosses(context)?,
            flow_id: cross(&self.flow_id)?,
            process: cross(&self.process)?,
            phase: cross(&self.phase)?,
            crystals: self.crystals.clone(),
        })
    }
}

impl Crosses for frozen::ImplicitDownStart {
    type Current = down::ImplicitDownStart;

    fn crosses(&self, context: &Context) -> Result<Self::Current, Refusal> {
        Ok(down::ImplicitDownStart {
            faculty: self.address.crosses(context)?,
            request: cross(&self.request)?,
        })
    }
}

impl Crosses for frozen::UnregisteredSeat {
    type Current = unregistration::UnregisteredSeat;

    fn crosses(&self, context: &Context) -> Result<Self::Current, Refusal> {
        Ok(unregistration::UnregisteredSeat {
            faculty: self.address.crosses(context)?,
            flow_id: cross(&self.flow_id)?,
            session: cross(&self.session)?,
            generation: cross(&self.generation)?,
            route: cross(&self.route)?,
        })
    }
}

/// The responder's authority holds its own flow's identity, which 0.97 gave
/// an Aspect: the faculty is the one the row's Address named.
impl Crosses for frozen::ResponderAuthority {
    type Current = responder_authority::ResponderAuthority;

    fn crosses(&self, context: &Context) -> Result<Self::Current, Refusal> {
        let faculty = self.address.crosses(context)?;
        Ok(responder_authority::ResponderAuthority {
            flow_id: cross(&self.flow_id)?,
            faculty: faculty.clone(),
            generation: cross(&self.generation)?,
            role: signal_flow::CallerIdentity {
                flow_id: cross(&self.role.flow_id)?,
                faculty,
                model_name: cross(&self.role.model_name)?,
            },
            route: cross(&self.route)?,
            process: cross(&self.process)?,
            endpoint: cross(&self.endpoint)?,
        })
    }
}

/// A forced seat's fields are private to the module that declares it, so the
/// row crosses through a mirror of its 0.98 declaration, read as the row.
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
struct ForcedSeatMirror {
    flow_id: signal_flow::FlowId,
    assignments: Vec<AssignmentAuditMirror>,
}

#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)]
struct AssignmentAuditMirror {
    faculty: flow_ethos::Faculty,
    route: signal_flow::HerdrRoute,
    transition_index: u64,
    caller: meta_signal_flow::ResolverIdentity,
}

impl Crosses for frozen::ForcedSeat {
    type Current = force_assign::ForcedSeat;

    fn crosses(&self, context: &Context) -> Result<Self::Current, Refusal> {
        let assignments = self
            .assignments
            .iter()
            .map(|audit| {
                Ok(AssignmentAuditMirror {
                    faculty: audit.address.crosses(context)?,
                    route: cross(&audit.route)?,
                    transition_index: audit.transition_index,
                    caller: cross(&audit.caller)?,
                })
            })
            .collect::<Result<Vec<_>, Refusal>>()?;
        cross(&ForcedSeatMirror {
            flow_id: cross(&self.flow_id)?,
            assignments,
        })
    }
}

impl Crosses for frozen::LaunchClaimAttempt {
    type Current = launch_reservation_owner::LaunchClaimAttempt;

    fn crosses(&self, context: &Context) -> Result<Self::Current, Refusal> {
        Ok(launch_reservation_owner::LaunchClaimAttempt {
            request: cross(&self.request)?,
            native_session_id: cross(&self.native_session_id)?,
            flows_root: self.flows_root.clone(),
            phase: cross(&self.phase)?,
            refusal: self.refusal.crosses(context)?,
        })
    }
}

impl Crosses for frozen::LaunchNoPaneRecord {
    type Current = launch_no_pane::LaunchNoPaneRecord;

    fn crosses(&self, context: &Context) -> Result<Self::Current, Refusal> {
        Ok(launch_no_pane::LaunchNoPaneRecord {
            request: cross(&self.request)?,
            evidence: cross(&self.evidence)?,
            intent: cross(&self.intent)?,
            replacement: cross(&self.replacement)?,
            rejection: self.rejection.crosses(context)?,
        })
    }
}

impl Crosses for frozen::NativeAbsenceRecord {
    type Current = native_absence::NativeAbsenceRecord;

    fn crosses(&self, context: &Context) -> Result<Self::Current, Refusal> {
        Ok(native_absence::NativeAbsenceRecord {
            request: cross(&self.request)?,
            proof: cross(&self.proof)?,
            intent: cross(&self.intent)?,
            pane: cross(&self.pane)?,
            pane_done: self.pane_done,
            rejection: self.rejection.crosses(context)?,
        })
    }
}

impl Crosses for frozen::UnbegunLaunch {
    type Current = unbegun_launch::UnbegunLaunch;

    fn crosses(&self, context: &Context) -> Result<Self::Current, Refusal> {
        Ok(unbegun_launch::UnbegunLaunch {
            profile: self.profile.crosses(context)?,
            origin: cross(&self.origin)?,
            source: cross(&self.source)?,
        })
    }
}

/// A turn end is held under its own key, which says where it is held: the
/// last turn end of an Address is held under `address/…`, of a faculty under
/// `faculty/…`; the last of a harness is held under the harness's key, which
/// is no name.
impl Crosses for frozen::TurnEndRecord {
    type Current = TurnEndRecord;

    fn crosses(&self, context: &Context) -> Result<Self::Current, Refusal> {
        let turn_end: signal_flow::TurnEnd = self.turn_end.crosses(context)?;
        let key = if self.turn_end_key.0.starts_with("address/") {
            turn_end.faculty.turn_end_key()
        } else {
            self.turn_end_key.0.clone()
        };
        Ok(TurnEndRecord {
            turn_end_key: crate::generated::memory::TurnEndKey(key),
            turn_end,
        })
    }
}
