//! The crossings written by hand: the types that are, or stand for, an
//! Address, and the types whose 0.98 declaration is no rename of the 0.97
//! one. The generated crossings (`crossing.rs`) call these; the upgrade
//! calls the request id's directly.

use super::super::typed_effort::SpellsTypedEffort;
use super::context::{Context, Crosses, Refusal, cross};
use super::frozen;
use ::predecessor_flow_ethos as old_ethos;
use ::predecessor_meta_signal_flow as old_meta;
use ::predecessor_signal_flow as old_signal;

/// The Address, a faculty's three-field name, is the faculty the directory
/// says it named.
impl Crosses for old_ethos::Address {
    type Current = flow_ethos::Faculty;

    fn crosses(&self, context: &Context) -> Result<Self::Current, Refusal> {
        context.faculty_of(self)
    }
}

/// A sender that was an Address no faculty held reads as an unknown sender:
/// the record of who sent a message is attribution, not what the row is
/// about, so the row stays.
impl Crosses for old_ethos::SentBy {
    type Current = flow_ethos::SentBy;

    fn crosses(&self, context: &Context) -> Result<Self::Current, Refusal> {
        Ok(match self {
            old_ethos::SentBy::Sender(address) => match context.faculty_of(address) {
                Ok(faculty) => flow_ethos::SentBy::Sender(faculty),
                Err(_) => flow_ethos::SentBy::Unknown,
            },
            old_ethos::SentBy::Unknown => flow_ethos::SentBy::Unknown,
            old_ethos::SentBy::Flow => flow_ethos::SentBy::Flow,
            old_ethos::SentBy::Unbound => flow_ethos::SentBy::Unbound,
        })
    }
}

/// The aspects the Nexus configuration names become every faculty whose
/// Address had one of them.
impl Crosses for old_ethos::MetaAspects {
    type Current = flow_ethos::MetaFaculties;

    fn crosses(&self, context: &Context) -> Result<Self::Current, Refusal> {
        Ok(flow_ethos::MetaFaculties(
            context.faculties_of_aspects(&self.0),
        ))
    }
}

/// A caller's identity named its Aspect and its model; 0.98 names its
/// faculty, which the flow's own rows say.
impl Crosses for old_signal::CallerIdentity {
    type Current = signal_flow::CallerIdentity;

    fn crosses(&self, context: &Context) -> Result<Self::Current, Refusal> {
        Ok(signal_flow::CallerIdentity {
            faculty: context.faculty_of_flow(&self.flow_id.0)?,
            flow_id: cross(&self.flow_id)?,
            model_name: cross(&self.model_name)?,
        })
    }
}

/// A directory entry loses its Address: the faculty is its name now.
impl Crosses for old_ethos::FacultyDirectoryEntry {
    type Current = flow_ethos::FacultyDirectoryEntry;

    fn crosses(&self, _context: &Context) -> Result<Self::Current, Refusal> {
        Ok(flow_ethos::FacultyDirectoryEntry {
            faculty_id: cross(&self.faculty_id)?,
            faculty: cross(&self.faculty)?,
            former: cross(&self.former)?,
            model: cross(&self.model)?,
            codex_server_option: cross(&self.codex_server_option)?,
        })
    }
}

/// A permaflow's declaration names its faculty, as 0.97 already did beside
/// its Address; the Address's model is the declaration's model now, and its
/// typed effort is the harness's spelling of it.
impl Crosses for old_meta::ConfigureMetaflow {
    type Current = meta_signal_flow::ConfigureMetaflow;

    fn crosses(&self, _context: &Context) -> Result<Self::Current, Refusal> {
        Ok(meta_signal_flow::ConfigureMetaflow {
            faculty: cross(&self.faculty)?,
            model: cross(&self.address.model)?,
            root_option: cross(&self.root_option)?,
            leave_outs: cross(&self.leave_outs)?,
            system_modules: cross(&self.system_modules)?,
            prompt_modules: cross(&self.prompt_modules)?,
            flow_kind: cross(&self.flow_kind)?,
            tool_set: cross(&self.tool_set)?,
            continuity: cross(&self.continuity)?,
            refresh_mode: cross(&self.refresh_mode)?,
            purpose: cross(&self.purpose)?,
            records: cross(&self.records)?,
            effort: self.effort.spelled(),
        })
    }
}

/// The send tool's target is the faculty it addressed.
impl Crosses for frozen::send_tool::Target {
    type Current = flow_ethos::Faculty;

    fn crosses(&self, context: &Context) -> Result<Self::Current, Refusal> {
        context.faculty_of(&self.0)
    }
}

/// A request id's binding keeps its id and what it is bound to: the
/// delivery whose sender asked it, by which an answer reaches its asker, or
/// a reminder not yet sent. 0.98 tracks no request's state, so whether the
/// request was open, answered or closed is dropped.
impl Crosses for frozen::RequestIdBinding {
    type Current = crate::generated::memory::RequestIdBinding;

    fn crosses(&self, _context: &Context) -> Result<Self::Current, Refusal> {
        Ok(crate::generated::memory::RequestIdBinding {
            request_id: cross(&self.request_id)?,
            request_binding: cross(&self.request_binding)?,
        })
    }
}
