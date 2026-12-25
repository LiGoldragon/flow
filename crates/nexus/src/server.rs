//! The Flow Nexus's sockets, served by the serving every Nexus shares.

use std::collections::HashMap;
use std::convert::Infallible;
use std::error::Error;
use std::sync::Arc;
use std::time::Duration;

use meta_signal_flow::Answerable as _;
use nexus_exchange::{MemoryPlacing, Named, SocketPaths, ValidAdmission};
use nexus_serving::{
    ConnectionServing, EmissionLane, Listeners, Listening, MetaAnswering, MetaConnection,
    MetaServing, NexusBootstrap, PeerAdmitting, PublicConnection, PublicServing, Reply,
    SubscriptionClosing, TransportBounded,
};
use shared_translator::Caller;
use signal_flow::{Answerable as _, FlowId, FlowNexus, Input, Output, call};
use tokio::runtime::Builder;
use tokio::sync::Mutex;

use crate::answering::Asked;
use crate::delivery::Calling;
use crate::index::{Flows, Held};
use crate::matrix::{Matrix, Remembering};
use crate::reminder::Reminding;

/// The public socket keeps nobody out.
pub struct Admitting;

impl PeerAdmitting for Admitting {
    type Authority = ();

    fn translator() {}

    fn peer(&self, _caller: &Caller) {}
}

/// The transport the public socket is served within.
pub struct Transport(ValidAdmission);

impl TransportBounded for Transport {
    fn transport_timeout(&self) -> Duration {
        self.0.deadline
    }

    fn frame_capacity(&self) -> signal::FrameCapacity {
        signal::FrameCapacity::from(self.0.frame_capacity)
    }
}

/// The public socket's bodies: each input, with the flow it is from.
#[derive(Clone)]
pub struct Public {
    flows: Flows,
    transport: Arc<Transport>,
}

impl PublicServing for Public {
    type Component = FlowNexus;
    type Query = call::Input;
    type Response = call::Output;
    type Output = Output;
    type State = Infallible;
    type Change = Infallible;
    type Configuration = Transport;
    type Authority = ();
    type Grant = Option<FlowId>;
    type Input = Input;

    fn configuration(&self) -> Option<Arc<Transport>> {
        Some(Arc::clone(&self.transport))
    }

    fn admitted(
        &self,
        _authority: &(),
        _caller: &Caller,
        query: call::Input,
    ) -> Option<(Option<FlowId>, Input)> {
        let call::Input::FromFlowId(from) = query;
        Some((from.flow_id_option, from.query))
    }

    fn answer(
        &self,
        caller: Option<FlowId>,
        input: Input,
        _configuration: Arc<Transport>,
    ) -> Reply<Output, Infallible, Infallible> {
        let output = input.answer(&Asked {
            flows: self.flows.clone(),
            caller,
        });
        // Ethos Zero pairs inputs and outputs positionally. Both launch forms
        // name the same result on the public surface.
        Reply::Once(match output {
            Output::StartedWith(flow) => Output::Started(flow),
            Output::RefreshedWith(flow) => Output::Refreshed(flow),
            other => other,
        })
    }

    fn carried(&self, _grant: &Option<FlowId>, _closing: &Arc<SubscriptionClosing>) -> bool {
        true
    }

    fn answered(output: Output) -> call::Output {
        call::Output::Answered(output)
    }

    fn subscribed(frame: signal::Frame<Infallible, Infallible>) -> Output {
        match frame {
            signal::Frame::Opened(never)
            | signal::Frame::Lagged(never)
            | signal::Frame::Changed(never) => match never {},
        }
    }
}

/// The meta socket's bodies.
impl MetaAnswering for Flows {
    type Component = FlowNexus;
    type Query = meta_signal_flow::Input;
    type Response = meta_signal_flow::Output;
    type State = Infallible;
    type Change = Infallible;

    fn answer(
        &self,
        query: meta_signal_flow::Input,
    ) -> Reply<meta_signal_flow::Output, Infallible, Infallible> {
        Reply::Once(match query.answer(self) {
            meta_signal_flow::Output::RenewedWith(flow) => meta_signal_flow::Output::Renewed(flow),
            other => other,
        })
    }

    fn subscribed(frame: signal::Frame<Infallible, Infallible>) -> meta_signal_flow::Output {
        match frame {
            signal::Frame::Opened(never)
            | signal::Frame::Lagged(never)
            | signal::Frame::Changed(never) => match never {},
        }
    }
}

pub trait Running {
    /// Opens the Matrix, binds the two sockets and serves them, each
    /// connection on the runtime, until a listener fails for good.
    fn run(self) -> Result<(), Box<dyn Error>>;
}

impl Running for NexusBootstrap {
    fn run(self) -> Result<(), Box<dyn Error>> {
        let admission = ValidAdmission::try_from(&self.admission)?;
        let paths = SocketPaths::<FlowNexus>::from(&self.place);
        let matrix = self.place.memory_path(FlowNexus::name());
        let flows = Flows(Arc::new(Held {
            matrix: Mutex::new(Matrix::open(&matrix)?),
            turns: Mutex::new(HashMap::new()),
            translator: EmissionLane::from(paths.translator),
            admission,
        }));
        let listeners = Arc::new(Listeners::<FlowNexus>::bind(
            &self.place,
            admission,
            self.peer_identity,
        )?);
        listeners.publish_public(listeners.stage_public()?);
        let runtime = Builder::new_multi_thread().enable_all().build()?;

        let meta = Arc::clone(&listeners);
        let answering = Arc::new(flows.clone());
        let serving = runtime.handle().clone();
        std::thread::spawn(move || {
            while let Ok(stream) = meta.accept_meta() {
                serving.spawn(MetaConnection::<Flows>::serve(
                    stream,
                    Arc::clone(&answering),
                    meta.admission(),
                ));
            }
            std::process::exit(1);
        });

        flows.note(flows.resume());
        let public = Public {
            flows,
            transport: Arc::new(Transport(admission)),
        };
        loop {
            let accepted = listeners.accept_public(&Admitting)?;
            runtime.spawn(PublicConnection::<Public>::serve(
                accepted.stream,
                (),
                public.clone(),
                Arc::clone(&public.transport),
            ));
        }
    }
}
