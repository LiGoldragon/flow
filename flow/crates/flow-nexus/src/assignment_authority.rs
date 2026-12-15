//! Revocable authority for an address's launch/restart/refresh. Dispatch
//! serializes admission; this gate serializes bounded writes or submission,
//! never a harness reply. A nested start cannot take a fresh authority.

use crate::store::force_assign::CommittedAssignment;
use signal_flow::Address;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::{
    Arc, Mutex, Weak,
    atomic::{AtomicBool, Ordering},
};

#[derive(Default)]
pub(crate) struct EffectEpochs {
    address_epochs: Arc<Mutex<Epochs>>,
    configuration: Mutex<()>,
}

type Epochs = HashMap<Address, Weak<AtomicBool>>;

#[derive(Clone, Debug)]
pub(crate) struct EffectAuthority {
    epochs: Arc<Mutex<Epochs>>,
    address: Address,
    revoked: Arc<AtomicBool>,
}

thread_local! {
    static ACTIVE: RefCell<Option<EffectAuthority>> = const { RefCell::new(None) };
}

pub(crate) struct EffectScope(Option<EffectAuthority>);

impl Drop for EffectScope {
    fn drop(&mut self) {
        ACTIVE.with(|active| active.replace(self.0.take()));
    }
}

pub(crate) trait OrdersAssignmentEffects {
    /// Serialize changes to the configuration used to derive an assignment.
    fn configuring(&self) -> std::sync::MutexGuard<'_, ()>;
    fn enter(&self, address: &Address) -> EffectScope;
    /// Hold the effect admission gate only across a local store change.
    /// A live epoch, or a competing step holding the gate, gives no fence.
    fn when_unassigned<T>(&self, address: &Address, commit: impl FnOnce() -> T) -> Option<T>;
    fn assign<E>(
        &self,
        address: &Address,
        commit: impl FnOnce() -> Result<CommittedAssignment, E>,
    ) -> Result<meta_signal_flow::ForceAssigned_Data, E>;
    /// Holds the epoch gate across `work`, which revokes the epoch of the
    /// Address a permaflow leaves once its move has committed.
    fn fencing<T>(&self, work: impl FnOnce(&mut EpochFence<'_>) -> T) -> T;
}

/// The epoch gate, held while a permaflow moves to another Address.
pub(crate) struct EpochFence<'a>(std::sync::MutexGuard<'a, Epochs>);

pub(crate) trait RevokesAddressEpoch {
    /// Revokes the authority of `address`: no later submission passes it.
    fn revoke(&mut self, address: &Address);
}

impl RevokesAddressEpoch for EpochFence<'_> {
    fn revoke(&mut self, address: &Address) {
        if let Some(epoch) = self.0.remove(address).and_then(|epoch| epoch.upgrade()) {
            epoch.store(true, Ordering::Release);
        }
    }
}

impl OrdersAssignmentEffects for EffectEpochs {
    /// ForceAssign derives an identity using the model that stands when it
    /// commits. Configure acquires this before (never under) dispatch, so
    /// an unrelated launch or native wait need not join that ordering.
    fn configuring(&self) -> std::sync::MutexGuard<'_, ()> {
        self.configuration.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn enter(&self, address: &Address) -> EffectScope {
        let inherited = EffectAuthority::current().filter(|current| {
            current.address == *address && Arc::ptr_eq(&self.address_epochs, &current.epochs)
        });
        inherited
            .unwrap_or_else(|| {
                let mut epochs = self
                    .address_epochs
                    .lock()
                    .unwrap_or_else(|e| e.into_inner());
                epochs.retain(|_, epoch| epoch.strong_count() != 0);
                let revoked = epochs
                    .get(address)
                    .and_then(Weak::upgrade)
                    .unwrap_or_else(|| {
                        let epoch = Arc::new(AtomicBool::new(false));
                        epochs.insert(address.clone(), Arc::downgrade(&epoch));
                        epoch
                    });
                EffectAuthority {
                    epochs: Arc::clone(&self.address_epochs),
                    address: address.clone(),
                    revoked,
                }
            })
            .enter()
    }

    fn when_unassigned<T>(&self, address: &Address, commit: impl FnOnce() -> T) -> Option<T> {
        let epochs = self.address_epochs.try_lock().ok()?;
        if epochs
            .get(address)
            .is_some_and(|epoch| epoch.strong_count() != 0)
        {
            return None;
        }
        Some(commit())
    }

    /// No new submission can pass during a successful assignment write.
    /// On failure the old authority still holds.
    fn assign<E>(
        &self,
        address: &Address,
        commit: impl FnOnce() -> Result<CommittedAssignment, E>,
    ) -> Result<meta_signal_flow::ForceAssigned_Data, E> {
        let mut epochs = self
            .address_epochs
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let CommittedAssignment {
            answer,
            superseded_reset,
        } = commit()?;
        for affected in std::iter::once(address)
            .chain(&answer.vacated.0)
            .chain(superseded_reset.as_ref())
        {
            if let Some(epoch) = epochs.remove(affected).and_then(|epoch| epoch.upgrade()) {
                epoch.store(true, Ordering::Release);
            }
        }
        Ok(answer)
    }

    fn fencing<T>(&self, work: impl FnOnce(&mut EpochFence<'_>) -> T) -> T {
        let mut fence = EpochFence(
            self.address_epochs
                .lock()
                .unwrap_or_else(|e| e.into_inner()),
        );
        work(&mut fence)
    }
}

pub(crate) trait ClosesRevokedSpare {
    fn close_revoked_spare(&self, pane: &signal_flow::HerdrPaneBinding);
}

impl ClosesRevokedSpare for crate::RunningNexus {
    /// An exact receipt from Open is the only exception to revocation.
    /// A second assignment cannot enter between the Store check and
    /// submission of Close. The native waiting happens after that guard.
    fn close_revoked_spare(&self, pane: &signal_flow::HerdrPaneBinding) {
        use crate::emission::{AddressesHerdrSession, EmitsHerdrCommand, ReadsProcessReply};
        use crate::generated::emission::{HerdrCommand, HerdrSessionCommand};
        use crate::herdr::ReadsNamedPane;
        use crate::store::force_assign::PlacesForcedSeats;
        if !EffectAuthority::revoked() {
            return;
        }
        let _detached = EffectAuthority::detached();
        let seat_pane = signal_flow::SeatPane {
            herdr_session_name: pane.herdr_session_name.clone(),
            herdr_pane_id: pane.herdr_pane_id.clone(),
        };
        let crate::herdr::PaneRoute::Shown(route) = self.herdr.named_pane_route(&seat_pane) else {
            return;
        };
        if route.herdr_terminal_id != pane.herdr_terminal_id {
            return;
        }
        let closed = HerdrCommand::in_session(
            &pane.herdr_session_name,
            HerdrSessionCommand::ClosePane(pane.herdr_pane_id.clone()),
        )
        .emit_with_spawner(&self.herdr, |command| {
            let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
            if !matches!(self.store.pane_is_unseated(&route), Ok(true)) {
                return Err(std::io::Error::other("pane is no longer a proved spare"));
            }
            command.spawn()
        });
        if !closed.succeeded() {
            eprintln!("flow-nexus: revoked operation left its pane; spare close was not proved");
        }
    }
}

pub(crate) trait StewardsAddressAuthority: Sized {
    fn current() -> Option<Self>;
    fn enter(self) -> EffectScope;
    fn detached() -> EffectScope;
    fn is_revoked(&self) -> bool;
    fn revoked() -> bool;
    fn owns(address: &Address) -> bool;
    fn while_current<T>(work: impl FnOnce() -> T) -> Option<T>;
    fn spawn(command: &mut std::process::Command) -> std::io::Result<std::process::Child>;
    fn admit() -> bool;
}

impl StewardsAddressAuthority for EffectAuthority {
    fn current() -> Option<Self> {
        ACTIVE.with(|active| active.borrow().clone())
    }

    fn enter(self) -> EffectScope {
        EffectScope(ACTIVE.with(|active| active.replace(Some(self))))
    }

    /// Used only by the proved-spare close path. Ordinary teardown must
    /// remain fenced even when the launch's failure appears recoverable.
    fn detached() -> EffectScope {
        EffectScope(ACTIVE.with(|active| active.replace(None)))
    }

    fn is_revoked(&self) -> bool {
        self.revoked.load(Ordering::Acquire)
    }

    fn revoked() -> bool {
        Self::current().is_some_and(|scope| scope.is_revoked())
    }

    fn owns(address: &Address) -> bool {
        Self::current().is_some_and(|scope| scope.address == *address && !scope.is_revoked())
    }

    fn while_current<T>(work: impl FnOnce() -> T) -> Option<T> {
        let Some(scope) = Self::current() else {
            return Some(work());
        };
        let _gate = scope.epochs.lock().unwrap_or_else(|e| e.into_inner());
        (!scope.revoked.load(Ordering::Acquire)).then(work)
    }

    fn spawn(command: &mut std::process::Command) -> std::io::Result<std::process::Child> {
        Self::while_current(|| command.spawn())
            .unwrap_or_else(|| Err(std::io::Error::other("address authority superseded")))
    }

    /// Admit a write to the app-server at the request boundary. The
    /// transport may block while writing one frame; the admitted step is
    /// allowed to finish but cannot send its next frame.
    fn admit() -> bool {
        Self::while_current(|| ()).is_some()
    }
}
