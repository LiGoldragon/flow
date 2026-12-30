use std::io;

use flow_emission::tuning::Told;
use flow_translator::{Given, OwnSocket, Reaching, Telling};
use serde_json::Value;
use signal_flow::Input;
use translator::Worded;

/// Reports what the harness told on standard input, or tells its thread that
/// it was opened again. What the Nexus answers is only told: it holds the
/// harness up in nothing.
fn main() -> io::Result<()> {
    let told = Told::given()?;
    if let Told::Reopened(said) = &told {
        println!("{said}");
    }
    let harness: Value = serde_json::from_reader(io::stdin())?;
    if let Some(report) = harness.report(&told) {
        let own = OwnSocket::of_process();
        let own = own.or_else(|_| OwnSocket::of_session(&report.session_id))?;
        eprintln!("{}", own.answered(&Input::Report(report).word())?);
    }
    Ok(())
}
