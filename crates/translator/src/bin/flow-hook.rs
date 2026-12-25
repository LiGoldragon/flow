use flow_translator::{Hook, Own, Reaching, Read, Telling};
use serde_json::Value;
use signal_flow::Input;

/// Reports what the harness told on standard input. A failure is only told:
/// it holds the harness up in nothing.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let hook = Hook::from_argument()?;
    let told: Value = serde_json::from_reader(std::io::stdin())?;
    if let Some(report) = told.report(&hook.told) {
        Own::of_process()?.ask(Input::Report(report), &hook.answer_timeout)?;
    }
    Ok(())
}
