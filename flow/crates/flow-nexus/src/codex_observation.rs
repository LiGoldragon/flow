//! The receiving Nexus observes Codex standing without enrolling the
//! observed thread in a native responder.
use crate::codex::{
    CodexAdapter, OpensCodexStatusConnection, ReadsThreadStanding, ReceivesCodexStatusCues,
    ResponderSignal, SubscriptionEnd,
};
use crate::codex_authority::ReadsCodexAuthority;
use crate::event_wait::{AnnouncesOnce, AwaitsDescriptors, NameWatch, WatchesName};
use crate::generated::memory::SeatStanding;
use crate::send_tool::AwaitsAppServerSocket;
use crate::socket_link::{ObservesSocketLinks, RetargetsExistingLink};
use crate::store::metaflow::SleepsMetaflows;
use crate::store::metaflow_watch::WatchesMetaflows;
use crate::store::recipient_retries::{ObservedCodexSeat, RecordsCodexObservations};
use crate::store::socket_links::ConfiguresSocketLinks;
use crate::store::{
    AnnouncesLaunchChanges, LaunchChanges, NamesLiveFlow, ReadsFlowRoles, ReadsFlowRows,
};
use crate::{HoldsStopRequest, RunningNexus};
use flow_ethos::socket_link::NamesSocketLink;
use signal_flow::{
    Address, EndpointSelection, FlowLifecycle, FlowNode, HarnessKind, RouteReadiness,
};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc,
};
use std::thread::Scope;
use std::time::Duration;

#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
struct Endpoint {
    socket: String,
    client: PathBuf,
    timeout: Duration,
}

impl From<&CodexAdapter> for Endpoint {
    fn from(adapter: &CodexAdapter) -> Self {
        Self {
            socket: adapter.socket.clone(),
            client: adapter.executable.clone(),
            timeout: adapter.timeout,
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
struct ObservedSeat {
    node: FlowNode,
    address: Address,
    link_path: PathBuf,
    kind: ObservedCodexSeat,
}

struct EndpointObservation {
    adapter: CodexAdapter,
    seats: BTreeMap<String, ObservedSeat>,
}

#[derive(Default)]
struct ObservationPlan {
    endpoints: BTreeMap<Endpoint, EndpointObservation>,
    links: BTreeSet<PathBuf>,
}

struct EndpointObserver {
    seats: BTreeMap<String, ObservedSeat>,
    signals: mpsc::Sender<ResponderSignal>,
    active: Arc<AtomicBool>,
}

impl Drop for EndpointObserver {
    fn drop(&mut self) {
        self.active.store(false, Ordering::Release);
        let _ = self.signals.send(ResponderSignal::Stop);
    }
}

pub trait ServesCodexObservations {
    fn serve_codex_observations<'scope, 'env>(&'env self, scope: &'scope Scope<'scope, 'env>);
}

pub(crate) trait SelectsPassiveCodexSeats {
    /// The committed seat has an exact local link and a witnessed endpoint,
    /// but not permission to enroll a mutating send-tool responder.
    fn observes_codex_passively(&self, node: &FlowNode) -> bool;
}

trait PlansCodexObservations {
    fn observation_plan(&self) -> Result<ObservationPlan, crate::store::StoreError>;
    fn passive_seat(&self, node: &FlowNode) -> Option<ObservedSeat>;
    fn observation_adapter(&self, node: &FlowNode) -> Option<CodexAdapter>;
    fn observed_seat_still_matches(&self, seat: &ObservedSeat, endpoint: &Endpoint) -> bool;
}

impl SelectsPassiveCodexSeats for RunningNexus {
    fn observes_codex_passively(&self, node: &FlowNode) -> bool {
        self.passive_seat(node).is_some()
    }
}

impl PlansCodexObservations for RunningNexus {
    fn observation_plan(&self) -> Result<ObservationPlan, crate::store::StoreError> {
        // Register commits its row and switches the link under this same
        // gate. A Memory announcement alone proves neither completed step.
        let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
        let mut plan = ObservationPlan::default();
        let nodes = self.store.flow_nodes()?;
        let directory = self.store.launch_sockets()?.directory;
        let mut sessions = BTreeMap::new();
        for node in &nodes {
            if node.harness_kind == HarnessKind::Codex && node.flow_lifecycle.is_live() {
                *sessions
                    .entry(node.session_id.0.as_str())
                    .or_insert(0_usize) += 1;
            }
        }
        for node in &nodes {
            if node.harness_kind != HarnessKind::Codex
                || node.flow_lifecycle != FlowLifecycle::Active
                || !matches!(
                    &node.endpoint_selection,
                    EndpointSelection::Available(endpoint)
                        if endpoint.route_readiness == RouteReadiness::Ready
                )
                || sessions.get(node.session_id.0.as_str()) != Some(&1)
            {
                continue;
            }
            if let Some(path) = directory
                .as_deref()
                .and_then(|directory| node.flow_id.socket_link_in(directory))
            {
                // The other Nexus changes this link outside our Memory.
                plan.links.insert(path);
            }
            if let Some(seat) = self.passive_seat(node)
                && let Some(adapter) = self.observation_adapter(node)
            {
                plan.endpoints
                    .entry(Endpoint::from(&adapter))
                    .or_insert_with(|| EndpointObservation {
                        adapter,
                        seats: BTreeMap::new(),
                    })
                    .seats
                    .insert(node.session_id.0.clone(), seat);
            }
        }
        Ok(plan)
    }

    fn passive_seat(&self, node: &FlowNode) -> Option<ObservedSeat> {
        if node.harness_kind != HarnessKind::Codex
            || node.flow_lifecycle != FlowLifecycle::Active
            || node.session_id.0.is_empty()
            || !matches!(
                &node.endpoint_selection,
                EndpointSelection::Available(endpoint)
                    if endpoint.route_readiness == RouteReadiness::Ready
            )
            || self.may_resume_codex(node).ok()?
        {
            return None;
        }
        let sockets = self.store.launch_sockets().ok()?;
        let link_path = node.flow_id.socket_link_in(sockets.directory.as_deref()?)?;
        let link = sockets.existing_link(&node.flow_id).ok()?;
        use crate::registering::{ObservesForeignRegistration, RegistrationPresence};
        let kind = if link.target() == self.herdr.ordinary_socket {
            ObservedCodexSeat::Registered
        } else if self.registration_presence(&node.flow_id).ok()? == RegistrationPresence::Visitor {
            ObservedCodexSeat::Visitor
        } else {
            return None;
        };
        let awake = self.store.metaflow_awake_as(&node.flow_id.0).ok()??;
        Some(ObservedSeat {
            node: node.clone(),
            address: awake.address,
            link_path,
            kind,
        })
    }

    fn observation_adapter(&self, node: &FlowNode) -> Option<CodexAdapter> {
        let EndpointSelection::Available(observed) = &node.endpoint_selection else {
            return None;
        };
        let role = self.store.role(&node.flow_id.0).ok()??;
        let adapter = crate::codex::PlacesCodexThreads::flow_codex_adapter(
            self,
            &node.flow_id.0,
            &role.model_name.0,
        )
        .ok()?;
        (observed.endpoint_path.0 == adapter.socket).then_some(adapter)
    }

    fn observed_seat_still_matches(&self, seat: &ObservedSeat, endpoint: &Endpoint) -> bool {
        self.store
            .flow_node(&seat.node.flow_id.0)
            .ok()
            .flatten()
            .and_then(|node| self.passive_seat(&node))
            .as_ref()
            == Some(seat)
            && self
                .observation_adapter(&seat.node)
                .as_ref()
                .is_some_and(|current| &Endpoint::from(current) == endpoint)
    }
}

trait FollowsCodexEndpoint {
    fn follow_codex_endpoint(
        &self,
        plan: EndpointObservation,
        active: &AtomicBool,
        signals: mpsc::Sender<ResponderSignal>,
        inbox: mpsc::Receiver<ResponderSignal>,
    );
    fn read_observed_codex_seat(
        &self,
        seat: &ObservedSeat,
        adapter: &CodexAdapter,
        endpoint: &Endpoint,
        active: &AtomicBool,
    );
}

impl FollowsCodexEndpoint for RunningNexus {
    fn follow_codex_endpoint(
        &self,
        plan: EndpointObservation,
        active: &AtomicBool,
        signals: mpsc::Sender<ResponderSignal>,
        inbox: mpsc::Receiver<ResponderSignal>,
    ) {
        let endpoint = Endpoint::from(&plan.adapter);
        let mut generation = 0_u64;
        while active.load(Ordering::Acquire) && !self.stopping.requested() {
            let Some(next) = generation.checked_add(1) else {
                return;
            };
            generation = next;
            let watch = Self::socket_watch(&plan.adapter, generation, &signals);
            let mut connection = match plan
                .adapter
                .open_status_connection(generation, &signals, &inbox)
            {
                Ok(connection) => connection,
                Err(SubscriptionEnd::Stopped | SubscriptionEnd::WorkEnded) => return,
                Err(SubscriptionEnd::Failed(error)) => {
                    eprintln!(
                        "flow-nexus: passive Codex connection {}: {error}",
                        endpoint.socket
                    );
                    if Self::stopped_before_appearance(&inbox, generation) {
                        return;
                    }
                    continue;
                }
            };
            drop(watch);
            // Subscribe before the baseline read so a racing transition is
            // queued, then let each exact status cue trigger a new read.
            for seat in plan.seats.values() {
                self.read_observed_codex_seat(seat, &plan.adapter, &endpoint, active);
            }
            loop {
                match connection.next_status_cue(&inbox) {
                    Ok(thread) => {
                        if let Some(seat) = plan.seats.get(&thread) {
                            self.read_observed_codex_seat(seat, &plan.adapter, &endpoint, active);
                        }
                    }
                    Err(SubscriptionEnd::Stopped | SubscriptionEnd::WorkEnded) => return,
                    // An open connection ended. Once reconnect immediately;
                    // after a failed connection wait on the socket name.
                    Err(SubscriptionEnd::Failed(_)) => break,
                }
            }
        }
    }

    fn read_observed_codex_seat(
        &self,
        seat: &ObservedSeat,
        adapter: &CodexAdapter,
        endpoint: &Endpoint,
        active: &AtomicBool,
    ) {
        let still_holds = || {
            active.load(Ordering::Acquire)
                && !self.stopping.requested()
                && self.observed_seat_still_matches(seat, endpoint)
        };
        {
            let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
            if !still_holds() {
                return;
            }
        }
        // An absent or unreadable thread is not a new working/resting
        // observation. Never run a stop, resume or delivery operation on this
        // path. What follows the commit is the Memory's: a visitor's seat
        // change retries its queue (its rest reaches this Nexus only here), a
        // registered thread's schedules nothing.
        let Ok(standing @ SeatStanding::Alive(_)) =
            adapter.thread_standing(&seat.node.session_id.0)
        else {
            return;
        };
        let _turn = self.dispatch_gate.lock().unwrap_or_else(|e| e.into_inner());
        if still_holds()
            && let Err(error) =
                self.store
                    .record_codex_observation(&seat.node.flow_id.0, standing, seat.kind)
        {
            eprintln!("flow-nexus: could not record Codex observation: {error}");
        }
    }
}

impl ServesCodexObservations for RunningNexus {
    fn serve_codex_observations<'scope, 'env>(&'env self, scope: &'scope Scope<'scope, 'env>) {
        let changes = LaunchChanges::default();
        if let Err(error) = self.store.watch_codex_observations(changes.clone()) {
            eprintln!("flow-nexus: could not watch Codex observations: {error}");
            return;
        }
        let mut observers = BTreeMap::<Endpoint, EndpointObserver>::new();
        let mut links = BTreeMap::<PathBuf, NameWatch>::new();
        while !self.stopping.requested() {
            let (Ok(changed), Ok(configured)) = (
                changes.next_descriptor(),
                self.configuration_changes.next_descriptor(),
            ) else {
                return;
            };
            let plan = self.observation_plan().unwrap_or_else(|error| {
                eprintln!("flow-nexus: could not select passive Codex seats: {error}");
                ObservationPlan::default()
            });
            links.retain(|path, _| plan.links.contains(path));
            for link in plan.links {
                if links.contains_key(&link) {
                    continue;
                }
                let wakes = changes.clone();
                if let Ok(watch) = NameWatch::arm(
                    &link,
                    Box::new(move || {
                        wakes.announce();
                        true
                    }),
                ) {
                    links.insert(link, watch);
                    // Recheck after arming: the target may have changed
                    // between selection and opening this directory watch.
                    changes.announce();
                }
            }
            observers.retain(|endpoint, observer| {
                plan.endpoints
                    .get(endpoint)
                    .is_some_and(|next| next.seats == observer.seats)
            });
            for (endpoint, next) in plan.endpoints {
                if observers.contains_key(&endpoint) {
                    continue;
                }
                let (signals, inbox) = mpsc::channel();
                let active = Arc::new(AtomicBool::new(true));
                observers.insert(
                    endpoint,
                    EndpointObserver {
                        seats: next.seats.clone(),
                        signals: signals.clone(),
                        active: active.clone(),
                    },
                );
                scope.spawn(move || self.follow_codex_endpoint(next, &active, signals, inbox));
            }
            if [
                self.stopping.descriptor(),
                changed.descriptor(),
                configured.descriptor(),
            ]
            .ready(None)
            .is_err()
            {
                return;
            }
        }
    }
}
