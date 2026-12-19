//! The colocated socket pair belongs to the process. Only an open serving
//! epoch owns a Matrix writer and may run admissions or native producers.
use crate::{
    AnnouncesReadiness, AttachesFlowMatrix, Connection, HoldsStopRequest, OpensRunningNexus,
    PreparedConnection, PreparesConnection, Readiness, RunningNexus, ServesConnection,
    ServesPreparedConnection, Stopping, TerminationSignals, WatchesTerminationSignals,
    event_wait::{AnnouncesOnce, AwaitsDescriptors},
    generated::emission::FixedMcpPair,
    place::{LaysOutPlace, Place},
    placed_socket::{PlacedSocket, PlacesSocket},
    socket_link::{FindsSwitchLinks, MovesSwitchLinks},
    store::{
        AnnouncesLaunchChanges, FlowStore, LaunchChanges, StoreError,
        socket_links::ConfiguresSocketLinks,
        switch::{CustodiesFlowMatrix, SealedHandoff, SwitchView},
    },
    store_backup::{BacksUpStore, StoreBackup, StoreBackupRefusal},
    switch_epoch::{OpeningEpoch, RunsEpoch, ServingEpoch},
};
use meta_signal_flow::{
    CurriculumNexusPath, Input, MatrixPath, Output, SocketPath, SwitchRefused_Data as Refusal,
};
use std::{
    fs,
    os::unix::{
        fs::FileTypeExt,
        net::{SocketAddr, UnixListener, UnixStream},
    },
    path::{Path, PathBuf},
    sync::{
        Mutex, MutexGuard,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

/// When present in a place's configuration, these are the only Matrix
/// and Curriculum locations this passive successor accepts.
#[derive(Clone, Debug, datom_codec::Composing)]
pub struct SuccessorPlace {
    matrix: MatrixPath,
    curriculum: CurriculumNexusPath,
}

pub(crate) trait ValidatesSuccessorPlace {
    fn valid(&self) -> bool;
}

impl ValidatesSuccessorPlace for SuccessorPlace {
    fn valid(&self) -> bool {
        Path::new(&self.matrix.0).is_absolute()
            && Path::new(&self.curriculum.0).is_absolute()
            && SocketAddr::from_pathname(&self.curriculum.0).is_ok()
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ProcessFailure {
    #[error("{0}")]
    Store(#[from] StoreError),
    #[error("{0}")]
    Other(String),
}

pub struct FlowProcess {
    place: Place,
    matrix: PathBuf,
    ordinary: PathBuf,
    ordinary_words: String,
    meta: PathBuf,
    receipt_wait: Duration,
    fixed_mcp: Option<FixedMcpPair>,
    successor: Option<SuccessorPlace>,
    phase: Mutex<Phase>,
    changed: LaunchChanges,
    stopping: Stopping,
    failed: AtomicBool,
}

enum Phase {
    Passive,
    Changing,
    Serving(ServingEpoch),
    Sealed(SealedHandoff),
    /// A durable Unseal succeeded but its reverse move did not finish.
    Returning(SealedHandoff, Box<FlowStore>),
    Unavailable(String),
}

pub trait ServesFlowProcess {
    fn run(
        place: Place,
        receipt_wait: Duration,
        fixed_mcp: Option<FixedMcpPair>,
        successor: Option<SuccessorPlace>,
        backup: Option<StoreBackup>,
        signals: &TerminationSignals,
    ) -> Result<(), ProcessFailure>;
}

impl ServesFlowProcess for FlowProcess {
    fn run(
        place: Place,
        receipt_wait: Duration,
        fixed_mcp: Option<FixedMcpPair>,
        successor: Option<SuccessorPlace>,
        backup: Option<StoreBackup>,
        signals: &TerminationSignals,
    ) -> Result<(), ProcessFailure> {
        let matrix = successor.as_ref().map_or_else(
            || place.store(),
            |declared| PathBuf::from(&declared.matrix.0),
        );
        let ordinary = place.ordinary_socket();
        let ordinary_words = ordinary
            .to_str()
            .ok_or(StoreError::SwitchPlaceMismatch)?
            .to_owned();
        let meta = place.meta_socket();
        let process = Self {
            place,
            matrix,
            ordinary,
            ordinary_words,
            meta,
            receipt_wait,
            fixed_mcp,
            successor,
            phase: Mutex::new(Phase::Passive),
            changed: LaunchChanges::default(),
            stopping: Stopping::default(),
            failed: AtomicBool::new(false),
        };
        // Both surfaces exist before a passive B inspects its declaration.
        let ordinary = PlacedSocket::at(&process.ordinary)
            .and_then(|socket| socket.claim())
            .map_err(ProcessFailure::Other)?;
        let result = match PlacedSocket::at(&process.meta).and_then(|socket| socket.claim()) {
            Ok(meta) => {
                let result = process.serve_pair(ordinary, meta, backup, signals);
                let _ = fs::remove_file(&process.meta);
                result
            }
            Err(error) => Err(ProcessFailure::Other(error)),
        };
        let _ = fs::remove_file(&process.ordinary);
        result
    }
}

trait ServesPlacedPair {
    fn serve_pair(
        &self,
        ordinary: UnixListener,
        meta: UnixListener,
        backup: Option<StoreBackup>,
        signals: &TerminationSignals,
    ) -> Result<(), ProcessFailure>;
    fn listen(&self, listener: UnixListener, ordinary: bool) -> Result<(), String>;
    fn request_stop(&self);
    fn serve(&self, request: PreparedConnection) -> Result<(), String>;
    fn open_initial(&self, backup: Option<StoreBackup>) -> Result<Phase, ProcessFailure>;
    fn continue_from(&self, store: FlowStore) -> Result<ServingEpoch, String>;
    fn phase(&self) -> MutexGuard<'_, Phase>;
    fn publish(&self, phase: Phase);
}

impl ServesPlacedPair for FlowProcess {
    fn serve_pair(
        &self,
        ordinary: UnixListener,
        meta: UnixListener,
        backup: Option<StoreBackup>,
        signals: &TerminationSignals,
    ) -> Result<(), ProcessFailure> {
        self.publish(self.open_initial(backup)?);
        if let Err(error) = Readiness::announce_ready() {
            eprintln!("flow-nexus: readiness not announced: {error}");
        }
        std::thread::scope(|scope| {
            scope.spawn(|| {
                if signals.watch(&self.stopping) {
                    self.request_stop();
                }
            });
            let serve = |listener, ordinary| {
                if let Err(error) = self.listen(listener, ordinary) {
                    eprintln!("flow-nexus: {error}");
                    self.failed.store(true, Ordering::SeqCst);
                    self.request_stop();
                }
            };
            scope.spawn(move || serve(ordinary, true));
            serve(meta, false);
        });
        let phase = std::mem::replace(&mut *self.phase(), Phase::Passive);
        if let Phase::Serving(epoch) = phase {
            drop(epoch.drain().map_err(ProcessFailure::Other)?);
        }
        if self.failed.load(Ordering::SeqCst) {
            Err(ProcessFailure::Other("Flow listener failed".into()))
        } else {
            Ok(())
        }
    }

    fn listen(&self, listener: UnixListener, ordinary: bool) -> Result<(), String> {
        std::thread::scope(|scope| {
            while !self.stopping.requested() {
                let (peer, _) = listener
                    .accept()
                    .inspect_err(|_| self.request_stop())
                    .map_err(|error| error.to_string())?;
                if self.stopping.requested() {
                    break;
                }
                scope.spawn(move || {
                    let result = Connection::accepted(peer)
                        .and_then(|connection| {
                            if ordinary {
                                connection.prepare_ordinary()
                            } else {
                                connection.prepare_meta()
                            }
                        })
                        .and_then(|prepared| self.serve(prepared));
                    if let Err(error) = result {
                        eprintln!("flow-nexus: connection dropped: {error}");
                    }
                });
            }
            Ok(())
        })
    }

    fn request_stop(&self) {
        self.stopping.request();
        self.changed.announce();
        if let Phase::Serving(epoch) = &*self.phase() {
            epoch.cancel();
        }
        for path in [&self.ordinary, &self.meta] {
            let _ = UnixStream::connect(path);
        }
    }

    fn serve(&self, request: PreparedConnection) -> Result<(), String> {
        if let Some(input) = request.meta_switch_input() {
            if self.stopping.requested() {
                return Ok(());
            }
            let output = self.switch(input);
            return request.reply_meta(output);
        }
        loop {
            if self.stopping.requested() {
                return Ok(());
            }
            let changed = self
                .changed
                .next_descriptor()
                .map_err(|error| error.to_string())?;
            // An admitted call carries the epoch all the way through its
            // response and its post-reply effects, never just dispatch.
            let phase = self.phase();
            match &*phase {
                Phase::Serving(epoch) => {
                    let Some(call) = epoch.admit() else { continue };
                    drop(phase);
                    return request.serve_admitted(&call.nexus);
                }
                Phase::Sealed(handoff) | Phase::Returning(handoff, _) => {
                    let route = handoff.successor_socket.clone();
                    drop(phase);
                    if !request.is_current() {
                        return Ok(());
                    }
                    return if request.is_ordinary() {
                        request.reply_ordinary(signal_flow::Output::Moved(signal_flow::SocketPath(
                            route,
                        )))
                    } else {
                        request.reply_meta(Output::Moved(SocketPath(route)))
                    };
                }
                Phase::Unavailable(error) => {
                    let error = error.clone();
                    drop(phase);
                    if !request.is_current() {
                        return Ok(());
                    }
                    return if request.is_ordinary() {
                        request.reply_ordinary(signal_flow::Output::Refused(
                            signal_flow::Refusal::Store(error),
                        ))
                    } else {
                        request.reply_meta(Output::Refused(
                            meta_signal_flow::Refused_Data::StoreRefused(
                                meta_signal_flow::StoreFailure(error),
                            ),
                        ))
                    };
                }
                Phase::Passive | Phase::Changing => {}
            }
            drop(phase);
            let ready = [
                request.peer_descriptor(),
                changed.descriptor(),
                self.stopping.descriptor(),
            ]
            .ready(None)
            .map_err(|error| error.to_string())?;
            if ready[0] || ready[2] {
                return Ok(());
            }
        }
    }

    fn open_initial(&self, backup: Option<StoreBackup>) -> Result<Phase, ProcessFailure> {
        let view = match self.matrix.try_exists() {
            Ok(false) => SwitchView::Open,
            Ok(true) => match FlowStore::switch_view(&self.matrix, &self.ordinary_words) {
                Ok(view) => view,
                Err(StoreError::SwitchNotSealed | StoreError::SwitchTakeUncertain)
                    if self.successor.is_some() =>
                {
                    return Ok(Phase::Passive);
                }
                Err(StoreError::SwitchTakeUncertain) => {
                    match FlowStore::recover_switch_owner(&self.matrix, &self.ordinary_words) {
                        Ok(Some(handoff)) => SwitchView::Sealed(handoff),
                        Ok(None) => SwitchView::Open,
                        Err(error) => {
                            eprintln!("flow-nexus: incumbent Matrix remains fenced: {error}");
                            return Ok(Phase::Unavailable(error.to_string()));
                        }
                    }
                }
                Err(error) => return Err(error.into()),
            },
            Err(error) => return Err(ProcessFailure::Other(error.to_string())),
        };
        match view {
            SwitchView::Open if self.successor.is_some() => Ok(Phase::Passive),
            SwitchView::Sealed(handoff) if handoff.successor_socket == self.ordinary_words => {
                Ok(Phase::Passive)
            }
            SwitchView::Sealed(handoff) | SwitchView::Taken(handoff) => Ok(Phase::Sealed(handoff)),
            SwitchView::Owned(handoff) => {
                let store = FlowStore::open_switch_owner(&self.matrix, &self.ordinary_words)?;
                if handoff.incumbent_socket == self.ordinary_words
                    && let Err(error) = handoff.to_incumbent()
                {
                    eprintln!("flow-nexus: Unseal links still need restoration: {error}");
                    return Ok(Phase::Returning(handoff, Box::new(store)));
                }
                self.continue_from(store)
                    .map(Phase::Serving)
                    .map_err(ProcessFailure::Other)
            }
            SwitchView::Open => {
                if let Some(backup) = backup {
                    match backup.back_up_before_upgrade() {
                        Ok(()) => {}
                        Err(StoreBackupRefusal::Unread(error)) => return Err(error.into()),
                        Err(error) => return Err(ProcessFailure::Other(error.to_string())),
                    }
                }
                let nexus = RunningNexus::open_serving(
                    &self.place,
                    self.receipt_wait,
                    self.fixed_mcp.clone(),
                )?;
                ServingEpoch::start(nexus, OpeningEpoch::Boot)
                    .map(Phase::Serving)
                    .map_err(ProcessFailure::Other)
            }
        }
    }

    fn continue_from(&self, store: FlowStore) -> Result<ServingEpoch, String> {
        let mut nexus = RunningNexus::attach_matrix(
            &self.place,
            store,
            self.receipt_wait,
            Some(self.place.runtime_directory()),
            self.successor
                .as_ref()
                .map(|place| place.curriculum.clone()),
        )
        .map_err(|error| error.to_string())?;
        nexus.fixed_mcp_pair = self.fixed_mcp.clone();
        ServingEpoch::start(nexus, OpeningEpoch::Continued)
    }

    fn phase(&self) -> MutexGuard<'_, Phase> {
        self.phase.lock().unwrap_or_else(|error| error.into_inner())
    }

    fn publish(&self, phase: Phase) {
        // A stop may have raced with construction of the new epoch.
        let mut current = self.phase();
        if self.stopping.requested()
            && let Phase::Serving(epoch) = &phase
        {
            epoch.cancel();
        }
        *current = phase;
        drop(current);
        self.changed.announce();
    }
}

trait SwitchesCustody {
    fn switch(&self, input: &Input) -> Output;
    fn seal(&self, route: &SocketPath) -> Output;
    fn unseal(&self) -> Output;
    fn take(&self, matrix: &MatrixPath) -> Output;
    fn after_seal_failure(&self, error: &StoreError) -> Phase;
    fn finalize(&self, epoch: ServingEpoch, route: &SocketPath) -> Output;
    fn resume(&self, store: FlowStore, success: Output) -> Output;
    fn resolve_unseal(&self, handoff: SealedHandoff, store: FlowStore) -> Output;
    fn matrix_datom(&self) -> MatrixPath;
}

impl SwitchesCustody for FlowProcess {
    fn switch(&self, input: &Input) -> Output {
        match input {
            Input::Seal(route) => self.seal(route),
            Input::Unseal => self.unseal(),
            Input::Take(matrix) => self.take(matrix),
            _ => Output::SwitchRefused(Refusal::NotSealed),
        }
    }

    fn seal(&self, route: &SocketPath) -> Output {
        let target = Path::new(&route.0);
        if route.0 == self.ordinary_words
            || !target.is_absolute()
            || SocketAddr::from_pathname(target).is_err()
            || !fs::symlink_metadata(target).is_ok_and(|meta| meta.file_type().is_socket())
        {
            return StoreError::SwitchPlaceMismatch.switch_reply();
        }
        let phase = {
            let mut phase = self.phase();
            match &*phase {
                Phase::Serving(_) => (),
                Phase::Sealed(handoff) if handoff.successor_socket == route.0 => (),
                Phase::Changing => return Output::SwitchRefused(Refusal::TakeUncertain),
                _ => return Output::SwitchRefused(Refusal::NotSealed),
            }
            // Remove the epoch under the same lock that admits serving
            // calls. No newly decoded call can obtain a lease.
            std::mem::replace(&mut *phase, Phase::Changing)
        };
        match phase {
            Phase::Serving(epoch) => self.finalize(epoch, route),
            Phase::Sealed(handoff) => {
                let result = FlowStore::complete_seal(&self.matrix, &self.ordinary_words, &handoff);
                self.publish(Phase::Sealed(handoff));
                result.map_or_else(
                    |error| error.switch_reply(),
                    |()| Output::Sealed(self.matrix_datom()),
                )
            }
            _ => unreachable!("the phase was selected under its lock"),
        }
    }

    fn finalize(&self, epoch: ServingEpoch, route: &SocketPath) -> Output {
        let nexus = match epoch.drain() {
            Ok(nexus) => nexus,
            Err(detail) => {
                eprintln!("flow-nexus: Seal could not join its epoch: {detail}");
                let error = StoreError::SwitchTakeUncertain;
                self.publish(self.after_seal_failure(&error));
                return error.switch_reply();
            }
        };
        let store = nexus.store.clone();
        drop(nexus);
        let result = (|| {
            let paths = store
                .launch_sockets()?
                .switch_link_paths(&self.ordinary)
                .map_err(|error| StoreError::SwitchImage(error.to_string()))?;
            store.seal(&self.matrix, &self.ordinary_words, &route.0, paths)
        })();
        let (phase, output) = match result {
            Ok(handoff) => {
                // Keep the same writer until the link moves have finished.
                let output = handoff.to_successor().map_or_else(
                    |error| {
                        eprintln!("flow-nexus: Seal link move stopped: {error}");
                        Output::SwitchRefused(Refusal::LinksUnmoved)
                    },
                    |()| Output::Sealed(self.matrix_datom()),
                );
                drop(store);
                (Phase::Sealed(handoff), output)
            }
            Err(error) => {
                drop(store);
                (self.after_seal_failure(&error), error.switch_reply())
            }
        };
        self.publish(phase);
        output
    }

    fn unseal(&self) -> Output {
        let phase = {
            let mut phase = self.phase();
            match &*phase {
                Phase::Sealed(_) | Phase::Returning(_, _) => (),
                Phase::Changing => return Output::SwitchRefused(Refusal::TakeUncertain),
                _ => return Output::SwitchRefused(Refusal::NotSealed),
            }
            std::mem::replace(&mut *phase, Phase::Changing)
        };
        match phase {
            Phase::Sealed(handoff) => {
                match FlowStore::unseal(&self.matrix, &self.ordinary_words, &handoff) {
                    Ok(store) => self.resolve_unseal(handoff, store),
                    Err(error) => {
                        self.publish(Phase::Sealed(handoff));
                        error.switch_reply()
                    }
                }
            }
            Phase::Returning(handoff, store) => self.resolve_unseal(handoff, *store),
            _ => unreachable!("the phase was selected under its lock"),
        }
    }

    fn take(&self, matrix: &MatrixPath) -> Output {
        {
            let mut phase = self.phase();
            match &*phase {
                Phase::Passive => {}
                Phase::Sealed(handoff) | Phase::Returning(handoff, _) => {
                    return Output::Moved(SocketPath(handoff.successor_socket.clone()));
                }
                Phase::Changing | Phase::Unavailable(_) => {
                    return Output::SwitchRefused(Refusal::TakeUncertain);
                }
                Phase::Serving(_) if self.successor.is_some() => {
                    return Output::SwitchRefused(Refusal::TakenAlready);
                }
                Phase::Serving(_) => return Output::SwitchRefused(Refusal::NotSealed),
            }
            if self
                .successor
                .as_ref()
                .is_none_or(|declared| &declared.matrix != matrix)
            {
                return StoreError::SwitchPlaceMismatch.switch_reply();
            }
            *phase = Phase::Changing;
        }
        match FlowStore::take(&self.matrix, &self.ordinary_words) {
            Ok(store) => self.resume(store, Output::Taken),
            Err(error) => {
                self.publish(Phase::Passive);
                error.switch_reply()
            }
        }
    }

    fn after_seal_failure(&self, error: &StoreError) -> Phase {
        if let Ok(SwitchView::Sealed(handoff)) =
            FlowStore::switch_view(&self.matrix, &self.ordinary_words)
        {
            return Phase::Sealed(handoff);
        }
        Phase::Unavailable(error.to_string())
    }

    fn resume(&self, store: FlowStore, success: Output) -> Output {
        match self.continue_from(store) {
            Ok(epoch) => {
                self.publish(Phase::Serving(epoch));
                success
            }
            Err(error) => {
                eprintln!("flow-nexus: Matrix acquired, serving not resumed: {error}");
                self.publish(Phase::Unavailable(error));
                Output::SwitchRefused(Refusal::TakeUncertain)
            }
        }
    }

    fn resolve_unseal(&self, handoff: SealedHandoff, store: FlowStore) -> Output {
        if let Err(error) = handoff.to_incumbent() {
            eprintln!("flow-nexus: Unseal link move stopped: {error}");
            self.publish(Phase::Returning(handoff, Box::new(store)));
            Output::SwitchRefused(Refusal::LinksUnmoved)
        } else {
            self.resume(store, Output::Unsealed)
        }
    }

    fn matrix_datom(&self) -> MatrixPath {
        MatrixPath(self.matrix.to_string_lossy().into_owned())
    }
}

trait RepliesToSwitch {
    fn switch_reply(&self) -> Output;
}

impl RepliesToSwitch for StoreError {
    fn switch_reply(&self) -> Output {
        use meta_signal_flow::{Refused_Data, StoreFailure};
        match self {
            Self::SwitchNotSealed => Output::SwitchRefused(Refusal::NotSealed),
            Self::SwitchTakenAlready => Output::SwitchRefused(Refusal::TakenAlready),
            Self::SwitchTakeUncertain => Output::SwitchRefused(Refusal::TakeUncertain),
            Self::SwitchLinksUnmoved => Output::SwitchRefused(Refusal::LinksUnmoved),
            other => Output::Refused(Refused_Data::StoreRefused(StoreFailure(other.to_string()))),
        }
    }
}
