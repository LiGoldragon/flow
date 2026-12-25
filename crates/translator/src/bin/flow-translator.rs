use flow_translator::FlowTranslator;
use nexus_exchange::SocketPaths;
use signal_flow::FlowNexus;
use translator_serving::{BootstrapReading, TranslatorBootstrap, TranslatorServing};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bootstrap = TranslatorBootstrap::read_standard_input()?;
    let socket = SocketPaths::<FlowNexus>::from(&bootstrap.place).translator;
    match TranslatorServing::serve(FlowTranslator { socket }, bootstrap)? {}
}
