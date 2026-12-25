use flow_translator::{AnswerTimeout, Own, Reaching, Read, Telling};
use serde_json::Value;
use signal_flow::Input;

/// Reports what the harness told on standard input. A failure is only told:
/// it holds the harness up in nothing.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let told: Value = serde_json::from_reader(std::io::stdin())?;
    if let Some(event) = told.event() {
        let timeout = AnswerTimeout::from_argument()?;
        Own::of_process()?.ask(Input::Report(event), &timeout)?;
    }
    Ok(())
}
