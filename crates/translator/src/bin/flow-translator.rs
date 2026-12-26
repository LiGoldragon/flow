use flow_emission::{OWN, Own};
use flow_translator::{FlowTranslator, FlowTuning, Tunable};
use nexus_exchange::{MemoryPlacing, Named, SocketPaths};
use nexus_serving::{OwnedListener, SocketBinding};
use signal_flow::FlowNexus;
use translator_serving::{BootstrapReading, TranslatorBootstrap, TranslatorServing};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bootstrap = TranslatorBootstrap::read_standard_input()?;
    let own = OWN.get_or_init(|| Own {
        tuning: bootstrap.place.memory_path(FlowTuning::name()),
        socket: SocketPaths::<FlowNexus>::from(&bootstrap.place).translator,
    });
    let socket = SocketPaths::<FlowTuning>::from(&bootstrap.place).translator;
    let tuning = OwnedListener::bind(socket)?;
    std::thread::spawn(move || {
        let ended = tuning.listener().serve(own);
        eprintln!("{ended:?}");
        std::process::exit(1);
    });
    match TranslatorServing::serve(FlowTranslator, bootstrap)? {}
}
