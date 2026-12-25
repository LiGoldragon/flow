use flow_translator::FlowTranslator;
use translator_serving::{BootstrapReading, TranslatorBootstrap, TranslatorServing};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bootstrap = TranslatorBootstrap::read_standard_input()?;
    match TranslatorServing::serve(FlowTranslator, bootstrap)? {}
}
