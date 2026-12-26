use flow_emission::Written;
use flow_translator::FlowTuning;
use signal_flow::FlowNexus;
use translator_client::{
    AnswerPrinting, ConfigurationFile, ConfigurationLocating, Invoking, RefusalReporting,
    TextInvocation, TextLane,
};

/// Tunes the translator of the place `flow` speaks to.
fn main() -> Result<(), String> {
    let configuration =
        ConfigurationFile::of_process::<FlowNexus>().map_err(|refusal| refusal.written())?;
    let arguments = std::env::args().skip(1);
    TextInvocation::from_arguments::<FlowTuning>(TextLane::PublicText, arguments, &configuration)
        .map_err(|refusal| refusal.text::<FlowNexus>())?
        .print_answers()
        .map(drop)
        .map_err(|error| error.to_string())
}
