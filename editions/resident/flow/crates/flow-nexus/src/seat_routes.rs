//! Bound routes hold their session stream even with no client observer.
//! An event invalidates transport ownership; only the native source can end
//! a seat. All validated Claude process descriptors share the same wait.
use crate::caller::KnowsHerdrServers;
use crate::claude::ReadsClaudeSessions;
use crate::claude_changes::{ClaudeDirectories, ReadsClaudeChanges};
use crate::event_wait::{AnnouncesOnce, AwaitsDescriptors, OpensExitDescriptor};
use crate::harness_reset::{FencesSeatEvents, SeatWitness};
use crate::herdr::LocatesNativeTranscripts;
use crate::herdr::session_stream::{ReadsSessionChanges, SessionCursor, SharesSessionStreams};
use crate::herdr::{PaneOwnership, ReadsHerdrPanes, ReadsHerdrRoster};
use crate::observe_agent::RecordsWitnessedExit;
use crate::seat_observation::ReadsNativeStanding;
use crate::store::current_seat::{CurrentSeatRead, RecordsCurrentSeats};
use crate::store::harness_reset::RecordsHarnessResets;
use crate::store::metaflow_watch::WatchesMetaflows;
use crate::store::recipient_retries::RetriesRecipients;
use crate::store::{AnnouncesLaunchChanges, LaunchChanges, ManagesMetaflowState, ReadsFlowRows};
use crate::{HoldsStopRequest, RunningNexus};
use std::collections::{BTreeMap, BTreeSet};
use std::os::fd::{AsFd, OwnedFd};
use std::path::PathBuf;

struct BoundTransport {
    seat: SeatWitness,
    socket: PathBuf,
    events: SessionCursor,
    ownership: PaneOwnership,
    writable: bool,
}
pub trait ServesBoundRoutes {
    fn serve_bound_routes(&self);
}
trait WatchesNativeProcess {
    fn watch_claude_process(
        &self,
        node: &signal_flow::FlowNode,
        seat: &SeatWitness,
    ) -> Option<OwnedFd>;
}
impl WatchesNativeProcess for RunningNexus {
    fn watch_claude_process(
        &self,
        node: &signal_flow::FlowNode,
        seat: &SeatWitness,
    ) -> Option<OwnedFd> {
        use crate::generated::memory::SeatStanding;
        use crate::store::current_seat::KnownSeat;
        if !matches!(
            self.store.current_seat(&node.flow_id.0),
            Ok(CurrentSeatRead::Known(KnownSeat {
                seat_standing: SeatStanding::Alive(_),
                ..
            }))
        ) {
            return None;
        }
        let session = &node.session_id.0;
        let registry = &self.herdr.claude_sessions;
        use crate::harness_reset::{ExitProof, ProcFs, ProvesExit};
        use crate::store::{FlowStore, ReadsFlowMemory};
        let opened = registry.session_process(session)?;
        if let Some(pid) = opened {
            let exact = || {
                registry.session_of(pid).as_deref() == Some(session)
                    && seat.birth.as_ref().is_none_or(|birth| {
                        FlowStore::process_identity_for_pid(pid).as_ref() == Some(birth)
                    })
            };
            if exact()
                && let Ok(fd) = pid.exit_descriptor()
                && exact()
            {
                return Some(fd);
            }
            if registry.session_process(session) != Some(None) {
                return None;
            }
        }
        if seat
            .birth
            .as_ref()
            .is_some_and(|birth| !matches!(birth.exit_proof(&ProcFs), ExitProof::Exited(_)))
        {
            return None;
        }
        self.exited_as_witnessed_by(&node.flow_id.0, Some(seat));
        None
    }
}

pub(crate) trait WatchesBoundPeers {
    fn watch_bound_peer(
        &self,
        address: &signal_flow::Address,
        id: &signal_flow::FlowId,
        process: &signal_flow::Process,
        kernel: &impl crate::harness_reset::ReadsProcessStatus,
    ) -> Option<OwnedFd>;
}
impl WatchesBoundPeers for RunningNexus {
    fn watch_bound_peer(
        &self,
        address: &signal_flow::Address,
        id: &signal_flow::FlowId,
        process: &signal_flow::Process,
        kernel: &impl crate::harness_reset::ReadsProcessStatus,
    ) -> Option<OwnedFd> {
        use crate::harness_reset::{ExitProof, ProvesExit};
        use crate::store::metaflow::EndsOrdinaryBinding;
        match process.exit_proof(kernel) {
            ExitProof::Running => {
                let fd = u32::try_from(process.pid.0).ok()?.exit_descriptor().ok();
                match process.exit_proof(kernel) {
                    ExitProof::Running => return fd,
                    ExitProof::Unproven(_) => return None,
                    ExitProof::Exited(_) => {}
                }
            }
            ExitProof::Unproven(_) => return None,
            ExitProof::Exited(_) => {}
        }
        let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
        if let Err(error) = self.store.end_bound_peer(address, id, process) {
            eprintln!("flow-nexus: could not settle ended ordinary binding: {error}");
        }
        None
    }
}

impl ServesBoundRoutes for RunningNexus {
    fn serve_bound_routes(&self) {
        let changes = LaunchChanges::default();
        if let Err(error) = self.store.watch_native_rests(changes.clone()) {
            eprintln!("flow-nexus: cannot observe bound routes: {error}");
            return;
        }
        self.herdr.session_streams.announce_to(changes.clone());
        use crate::event_wait::{NameWatch, WatchesName};
        use std::sync::{
            Arc,
            atomic::{AtomicBool, Ordering},
        };
        let projects = self
            .herdr
            .native_transcript_root(&signal_flow::HarnessKind::Claude, "", "")
            .ok();
        let registry = self.herdr.claude_sessions.directory.clone();
        let roots_changed = Arc::new(AtomicBool::new(true));
        // These parent/name witnesses are independent of the directory reader:
        // failure of that reader can never leave a bad fd in the wait set.
        let _root_watches: Vec<_> = projects
            .iter()
            .chain(std::iter::once(&registry))
            .filter_map(|path| {
                let ready = roots_changed.clone();
                let events = changes.clone();
                NameWatch::arm(
                    path,
                    Box::new(move || {
                        ready.store(true, Ordering::Release);
                        events.announce();
                        true
                    }),
                )
                .map_err(|e| eprintln!("flow-nexus: cannot watch native source name: {e}"))
                .ok()
            })
            .collect();
        let mut directories = None;
        let mut native_seats = BTreeMap::new();
        let mut views = BTreeMap::<String, BoundTransport>::new();
        while !self.stopping.requested() {
            let changed = match changes.next_descriptor() {
                Ok(changed) => changed,
                Err(error) => {
                    eprintln!("flow-nexus: bound routes stop: no change descriptor: {error}");
                    return;
                }
            };
            let reopened = roots_changed.swap(false, Ordering::AcqRel);
            if reopened {
                directories = projects.as_ref().and_then(|path| {
                    ClaudeDirectories::watch(path.clone(), registry.clone())
                        .map_err(|e| eprintln!("flow-nexus: cannot arm Claude directories: {e}"))
                        .ok()
                });
            }
            let native = match directories.as_mut().map(ReadsClaudeChanges::changes) {
                Some(Ok(mut records)) => {
                    records.topology |= reopened;
                    Some(records)
                }
                Some(Err(error)) => {
                    eprintln!("flow-nexus: lost native change reader: {error}");
                    directories = None;
                    None
                }
                None => None,
            };
            let mut present_native = BTreeSet::new();
            let sessions = self.herdr.herdr_sessions().map(|items| {
                items
                    .into_iter()
                    .map(|item| (item.name, item.socket))
                    .collect::<BTreeMap<_, _>>()
            });
            if let Some(sessions) = &sessions {
                self.herdr
                    .session_streams
                    .retain_listed(&sessions.values().cloned().collect());
            }
            let mut present = BTreeSet::new();
            let mut processes = Vec::new();
            let seats = match self.store.list_metaflows() {
                Ok(seats) => seats,
                Err(error) => {
                    // One unreadable listing does not end the only watcher of
                    // every seat. The next announced change reads again, with
                    // the native sources reopened so no change read here is
                    // lost.
                    eprintln!(
                        "flow-nexus: bound routes could not list metaflows: {error}; reading again at the next change"
                    );
                    roots_changed.store(true, Ordering::Release);
                    if let Err(error) =
                        [self.stopping.descriptor(), changed.descriptor()].ready(None)
                    {
                        eprintln!(
                            "flow-nexus: bound routes stop: cannot wait for a change: {error}"
                        );
                        return;
                    }
                    continue;
                }
            };
            for seat in seats {
                let flow_ethos::State::Awake(id) = seat.state else {
                    continue;
                };
                let node = match self.store.flow_node(&id.0) {
                    Ok(Some(node)) => node,
                    Ok(None) => {
                        if let Ok(Some(peer)) = self.store.bound_process(&seat.address)
                            && let Some(fd) = self.watch_bound_peer(
                                &seat.address,
                                &id,
                                &peer,
                                &crate::harness_reset::ProcFs,
                            )
                        {
                            processes.push(fd);
                        }
                        continue;
                    }
                    Err(_) => continue,
                };
                if node.flow_lifecycle != signal_flow::FlowLifecycle::Active {
                    continue;
                }
                if node.harness_kind == signal_flow::HarnessKind::Claude
                    && let Some(changes) = &native
                {
                    present_native.insert(id.0.clone());
                    let identity = (
                        node.session_id.clone(),
                        self.store.seat_birth(&id.0).ok().flatten(),
                    );
                    let first = native_seats.get(&id.0) != Some(&identity);
                    if first
                        || changes.topology
                        || changes.registry
                        || changes.sessions.contains(&node.session_id.0)
                    {
                        let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
                        if matches!(self.store.harness_reset_record(&id.0), Ok(None))
                            && self.store.flow_node(&id.0).ok().flatten() == Some(node.clone())
                            && self.store.seat_birth(&id.0).ok().flatten() == identity.1
                        {
                            let native_birth = || {
                                use crate::harness_reset::{ExitProof, ProcFs, ProvesExit};
                                use crate::store::{FlowStore, ReadsFlowMemory};
                                let pid = self
                                    .herdr
                                    .claude_sessions
                                    .session_process(&node.session_id.0)??;
                                let process = FlowStore::process_identity_for_pid(pid)?;
                                if process.exit_proof(&ProcFs) != ExitProof::Running
                                    || self.herdr.claude_sessions.session_of(pid).as_deref()
                                        != Some(node.session_id.0.as_str())
                                    || identity
                                        .1
                                        .as_ref()
                                        .is_some_and(|birth| birth.process != process)
                                {
                                    return None;
                                }
                                Some(process)
                            };
                            let before = native_birth();
                            let observed = before
                                .as_ref()
                                .and_then(|_| self.read_native_standing(&node))
                                .filter(|_| before == native_birth());
                            // Ending a known process goes through the witnessed
                            // exit path below; file changes convey activity.
                            if before.is_none()
                                && self
                                    .herdr
                                    .claude_sessions
                                    .session_process(&node.session_id.0)
                                    == Some(None)
                            {
                                // A newly observable missing seat gets its terminal
                                // record. An existing Alive seat keeps its row until
                                // the fenced native exit below can settle its duties.
                                if matches!(
                                    self.store.current_seat(&id.0),
                                    Ok(CurrentSeatRead::NoRecord)
                                ) {
                                    let _ = self.store.establish_observation(
                                        &id.0,
                                        crate::generated::memory::SeatStanding::Ended,
                                    );
                                }
                            } else {
                                let _ = self.store.record_observation(&id.0, observed);
                            }
                        }
                    }
                    native_seats.insert(id.0.clone(), identity);
                }
                let Some(witness) = self.seat_witness(&id.0) else {
                    continue;
                };
                if node.harness_kind == signal_flow::HarnessKind::Claude
                    && let Some(fd) = self.watch_claude_process(&node, &witness)
                {
                    processes.push(fd);
                }
                let route = &witness.route;
                let Some(socket) = sessions
                    .as_ref()
                    .and_then(|list| list.get(&route.herdr_session_name.0))
                    .cloned()
                else {
                    continue;
                };
                if views
                    .get(&id.0)
                    .is_none_or(|v| v.seat != witness || v.socket != socket)
                {
                    let Ok(events) = self
                        .herdr
                        .session_streams
                        .follow(&socket, Some(&route.herdr_pane_id.0))
                    else {
                        continue;
                    };
                    views.insert(
                        id.0.clone(),
                        BoundTransport {
                            seat: witness,
                            socket,
                            events,
                            ownership: PaneOwnership::Unknown,
                            writable: false,
                        },
                    );
                }
                present.insert(id.0.clone());
                let view = views.get_mut(&id.0).unwrap();
                if let Some(connected) = view.events.take_transport_change() {
                    // A reused pane gives Foreign. Loss, or even a known
                    // transport absence, never writes Ended or archives a thread.
                    view.ownership = if connected {
                        self.herdr.pane_ownership(&node)
                    } else {
                        PaneOwnership::Unknown
                    };
                    let writable = view.ownership == PaneOwnership::Owned
                        && self.herdr.route_is_available(&node);
                    if writable && !view.writable {
                        self.route_ready(&seat.address, &id.0);
                    }
                    view.writable = writable;
                }
            }
            native_seats.retain(|id, _| present_native.contains(id));
            views.retain(|id, _| present.contains(id));
            let mut descriptors = vec![self.stopping.descriptor(), changed.descriptor()];
            if let Some(source) = &directories {
                descriptors.push(source.descriptor.as_fd());
            }
            descriptors.extend(processes.iter().map(AsFd::as_fd));
            if let Err(error) = descriptors.ready(None) {
                eprintln!("flow-nexus: bound routes stop: cannot wait for a change: {error}");
                return;
            }
        }
    }
}
