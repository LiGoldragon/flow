use flow_emission::Written;
use flow_emission::tuning::Told;
use flow_translator::{Reaching, Read, Telling};
use serde_json::Value;
use signal_flow::Input;
use translator_client::TextClient;

/// Reports what the harness told on standard input, or tells its thread that
/// it was opened again. What the Nexus answers is only told: it holds the
/// harness up in nothing.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let told = Told::from_argument()?;
    if let Told::Reopened(said) = &told {
        println!("{said}");
    }
    let harness: Value = serde_json::from_reader(std::io::stdin())?;
    if let Some(report) = harness.report(&told) {
        let report = Input::Report(report).written();
        eprintln!("{}", TextClient::of_process()?.answered(&report)?);
    }
    Ok(())
}
