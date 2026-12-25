use flow_emission::Written;
use flow_translator::{Reaching, Read, Telling};
use meta_signal_flow::Told;
use serde_json::Value;
use signal_flow::Input;
use translator_client::{TextClient, TextRequesting};

/// Reports what the harness told on standard input, or tells its thread that
/// it was opened again. A failure is only told: it holds the harness up in
/// nothing.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let told = Told::from_argument()?;
    if let Told::Reopened(said) = &told {
        println!("{said}");
    }
    let harness: Value = serde_json::from_reader(std::io::stdin())?;
    if let Some(report) = harness.report(&told) {
        TextClient::of_process()?.request(&Input::Report(report).written())?;
    }
    Ok(())
}
