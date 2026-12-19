//! The admitted calls and producer threads of one serving incarnation.
//! Neither the listener nor the process is part of this epoch.

use crate::store::{
    delivery_retirement::SettlesRetiredDeliveries, recipient_retries::RetriesRecipients,
};
use crate::{ReportsDisputedClaims, RunningNexus, StopsNexus};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;

#[derive(Default)]
struct AdmissionState {
    admitted: usize,
    closed: bool,
}

/// Closing prevents a new lease; it does not end or undo an admitted call.
#[derive(Default)]
struct Admission {
    state: Mutex<AdmissionState>,
    joined: Condvar,
}

trait FencesAdmission {
    fn admit(self: &Arc<Self>) -> Option<CallLease>;
    fn close(&self);
    fn join(&self);
}

impl FencesAdmission for Admission {
    fn admit(self: &Arc<Self>) -> Option<CallLease> {
        let mut state = self.state.lock().unwrap_or_else(|p| p.into_inner());
        if state.closed {
            return None;
        }
        state.admitted += 1;
        Some(CallLease(Arc::clone(self)))
    }

    fn close(&self) {
        self.state.lock().unwrap_or_else(|p| p.into_inner()).closed = true;
    }

    fn join(&self) {
        let state = self.state.lock().unwrap_or_else(|p| p.into_inner());
        assert!(state.closed);
        drop(
            self.joined
                .wait_while(state, |state| state.admitted != 0)
                .unwrap_or_else(|p| p.into_inner()),
        );
    }
}

struct CallLease(Arc<Admission>);

impl Drop for CallLease {
    fn drop(&mut self) {
        let mut state = self.0.state.lock().unwrap_or_else(|p| p.into_inner());
        state.admitted -= 1;
        if state.admitted == 0 {
            self.0.joined.notify_all();
        }
    }
}

/// Field order drops the call's Nexus reference before reporting its exit.
pub(crate) struct AdmittedCall {
    pub(crate) nexus: Arc<RunningNexus>,
    _lease: CallLease,
}

pub(crate) struct ServingEpoch {
    nexus: Arc<RunningNexus>,
    admission: Arc<Admission>,
    producers: JoinHandle<()>,
}

#[derive(Clone, Copy)]
pub(crate) enum OpeningEpoch {
    Boot,
    Continued,
}

pub(crate) trait RunsEpoch {
    fn start(nexus: RunningNexus, opening: OpeningEpoch) -> Result<Self, String>
    where
        Self: Sized;
    fn admit(&self) -> Option<AdmittedCall>;
    fn cancel(&self);
    fn drain(self) -> Result<RunningNexus, String>;
}

impl RunsEpoch for ServingEpoch {
    fn start(nexus: RunningNexus, opening: OpeningEpoch) -> Result<Self, String> {
        if let OpeningEpoch::Continued = opening {
            use crate::store::delivery::RecordsDeliveries;
            use crate::store::logical_delivery::RecordsQueueWrites;
            nexus
                .store
                .recover_queue_writes()
                .map_err(|error| error.to_string())?;
            nexus
                .store
                .settle_interrupted_deliveries()
                .map_err(|error| error.to_string())?;
        }
        nexus.watch_recipient_retries().map_err(|e| e.to_string())?;
        nexus
            .watch_delivery_retirements()
            .map_err(|e| e.to_string())?;
        if let OpeningEpoch::Boot = opening {
            use crate::launching::{ReconcilesInterruptedLaunches, SweepsLaunchLeftovers};
            use crate::seat_observation::ObservesCurrentSeats;
            nexus.observe_takeover().map_err(|e| e.to_string())?;
            nexus.reconcile_interrupted_launches();
            nexus.sweep_launch_leftovers();
        }
        use crate::launching::ReportsIgnoredFlowTool;
        nexus.report_ignored_flow_tool();

        let nexus = Arc::new(nexus);
        let running = Arc::clone(&nexus);
        let producers = std::thread::spawn(move || running.serve_producers(opening));
        Ok(Self {
            nexus,
            admission: Arc::default(),
            producers,
        })
    }

    fn admit(&self) -> Option<AdmittedCall> {
        self.admission.admit().map(|lease| AdmittedCall {
            nexus: Arc::clone(&self.nexus),
            _lease: lease,
        })
    }

    fn cancel(&self) {
        self.admission.close();
        self.nexus.stop(&[]);
    }

    fn drain(self) -> Result<RunningNexus, String> {
        self.cancel();
        self.admission.join();
        self.producers
            .join()
            .map_err(|_| "Flow producer scope did not join".to_owned())?;
        Arc::try_unwrap(self.nexus)
            .map_err(|_| "an admitted Flow reference survived the epoch".to_owned())
    }
}

trait ServesEpochProducers {
    fn serve_producers(&self, opening: OpeningEpoch);
}

impl ServesEpochProducers for RunningNexus {
    fn serve_producers(&self, opening: OpeningEpoch) {
        use crate::codex_observation::ServesCodexObservations;
        use crate::heartbeat::RunsHeartbeat;
        use crate::reaping::ServesReapedPaneWatches;
        use crate::reminding::RemindsCallers;
        use crate::rest_watching::ServesRestObservations;
        use crate::seat_routes::ServesBoundRoutes;
        use crate::send_tool::ServesSendTool;
        use crate::waking::SleepsAndWakesSeats;

        std::thread::scope(|scope| {
            if let OpeningEpoch::Boot = opening {
                scope.spawn(|| self.report_disputed_claims());
            }
            scope.spawn(|| self.serve_recipient_retries());
            scope.spawn(|| self.serve_bound_routes());
            scope.spawn(|| self.serve_send_tool(scope));
            scope.spawn(|| self.serve_codex_observations(scope));
            scope.spawn(|| self.serve_reaped_pane_watches(scope));
            scope.spawn(|| self.serve_rest_observations(scope));
            scope.spawn(|| {
                if let OpeningEpoch::Boot = opening {
                    if let Err(error) = self.settle_stranded_deliveries() {
                        eprintln!(
                            "flow-nexus: startup retired delivery settlement failed: {error}"
                        );
                    }
                    self.recover_wakes();
                }
                self.settle_delivery_retirements();
            });
            scope.spawn(|| self.keep_reminding());
            scope.spawn(|| self.keep_heartbeating());
        });
    }
}

#[cfg(test)]
mod tests {
    use super::{Admission, FencesAdmission};
    use std::sync::{Arc, mpsc};

    #[test]
    fn an_admitted_call_joins_before_a_closed_epoch_is_drained() {
        let gate = Arc::<Admission>::default();
        let (entered, ready) = mpsc::channel();
        let (release, waiting) = mpsc::channel();
        std::thread::scope(|scope| {
            let caller_gate = &gate;
            scope.spawn(move || {
                let _call = caller_gate.admit().unwrap();
                entered.send(()).unwrap();
                waiting.recv().unwrap();
            });
            ready.recv().unwrap();
            gate.close();
            assert!(gate.admit().is_none());
            let (joined, drained) = mpsc::channel();
            let join_gate = &gate;
            scope.spawn(move || {
                join_gate.join();
                joined.send(()).unwrap();
            });
            assert!(matches!(drained.try_recv(), Err(mpsc::TryRecvError::Empty)));
            release.send(()).unwrap();
            drained.recv().unwrap();
            assert!(gate.admit().is_none());
        });
    }
}
