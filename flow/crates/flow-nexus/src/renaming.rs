//! A Rename gives a faculty another name: a meta `Configure.Rename`, or an
//! Amend whose Change is a Name. The store moves every record to the new
//! name in one commit (`store::rekey`). Around it the Nexus keeps what it
//! holds in memory out of the way. From the check to the end there is no
//! hold or release, and no effect under way at either name. A rest or a
//! recipient retry kept at the old name is kept at the new one.

use crate::assignment_authority::OrdersAssignmentEffects;
use crate::rest_watching::MovesPendingRests;
use crate::send_tool::ServesLaunchCalls;
use crate::store::ConfigurationEdit;
use crate::store::faculties::ReadsFaculties;
use crate::store::recipient_retries::MovesRecipientRetries;
use crate::waking::FencesEffects;
use crate::{CommitsConfiguration, RunningNexus};
use meta_signal_flow::{ConfigureRefusal, Output, Refused_Data, StoreFailure};
use signal_flow::Faculty;

pub(crate) trait RenamesPermaflows {
    /// Commits `edit`, which gives the faculty `name` names, by its name or
    /// one it has had, the name `to`. Refused FacultyActing while an effect
    /// is under way at the name it leaves or at `to`.
    fn rename_permaflow(&self, edit: ConfigurationEdit, name: &Faculty, to: &Faculty) -> Output;
}

impl RenamesPermaflows for RunningNexus {
    fn rename_permaflow(&self, edit: ConfigurationEdit, name: &Faculty, to: &Faculty) -> Output {
        // Configure takes the configuration turn before the dispatch gate,
        // and a permaflow hold the manual control before it. Dispatch leaves
        // a Rename off the gate so that it takes all of them here, in that
        // order.
        let _configuration = self.store.effect_epochs.configuring();
        let _control = self.waking.control_manually();
        let _turn = self
            .dispatch_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let effects = self.waking.hold_effects();
        // The name the faculty bears now. The store refuses a name no
        // faculty answers to.
        let from = match self.store.resolve_faculty(name) {
            Ok(current) => current.unwrap_or_else(|| name.clone()),
            Err(error) => {
                return Output::Refused(Refused_Data::StoreRefused(StoreFailure(
                    error.to_string(),
                )));
            }
        };
        // A name given again moves nothing.
        if from != *to {
            let acting = [&from, to].into_iter().find(|faculty| {
                effects.at(faculty)
                    || self.restarting.effect_at(faculty)
                    || self.refreshing.effect_at(faculty)
                    || self.has_deferred_wake(faculty)
            });
            if let Some(faculty) = acting {
                return Output::ConfigureRefused(ConfigureRefusal::FacultyActing(faculty.clone()));
            }
        }
        let answer = self.commit_configuration(edit);
        if matches!(answer, Output::Configured(_)) {
            self.pending_rests.moves(&from, to);
            self.store.recipient_retries.moves(&from, to);
        }
        answer
    }
}
