//! A held permaflow at rest moves to another Address (`Readdress`). The
//! store writes the move in one commit; around it the Nexus keeps what it
//! holds in memory out of the way: no hold or release, and no effect of
//! the permaflow under way at either Address, from the check to the end,
//! and a rest still bound to the old Address bound to the new one.

use crate::RunningNexus;
use crate::assignment_authority::OrdersAssignmentEffects;
use crate::rest_watching::MovesPendingRests;
use crate::send_tool::ServesLaunchCalls;
use crate::store::AnnouncesLaunchChanges;
use crate::store::readdress::{ReaddressesFaculties, RefusesReaddress};
use crate::waking::FencesEffects;
use crate::waking::ReadsHeldEffects;
use meta_signal_flow::{Readdress_Data, ReaddressRefusal, Readdressed_Data};
use signal_flow::Address;

pub(crate) trait ReaddressesPermaflows {
    fn readdress_permaflow(
        &self,
        readdress: &Readdress_Data,
    ) -> Result<Readdressed_Data, ReaddressRefusal>;
}

impl ReaddressesPermaflows for RunningNexus {
    fn readdress_permaflow(
        &self,
        readdress: &Readdress_Data,
    ) -> Result<Readdressed_Data, ReaddressRefusal> {
        // Configure takes the configuration turn before dispatch; so does
        // a move, which writes the declaration.
        let _configuration = self.store.effect_epochs.configuring();
        let _control = self.waking.control_manually();
        let _turn = self
            .dispatch_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let effects = self.waking.hold_effects();
        let at_rest = |from: &Address, to: &Address| {
            [from, to].into_iter().all(|address| {
                !effects.at(address)
                    && !self.harness_reset.effect_at(address)
                    && !self.refreshing.effect_at(address)
                    && !self.has_deferred_wake(address)
            })
        };
        let moved = self
            .store
            .readdress(&readdress.target, &readdress.address, &at_rest)
            .map_err(RefusesReaddress::refused)??;
        self.pending_rests
            .moves(&moved.first_address, &moved.second_address);
        self.configuration_changes.announce();
        Ok(moved)
    }
}
