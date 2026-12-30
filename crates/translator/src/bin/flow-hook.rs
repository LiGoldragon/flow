use std::io;
use std::thread::sleep;
use std::time::Duration;

use flow_emission::tuning::{Telling, Told};
use flow_translator::{Given, OwnSocket, Reaching, Reporting};
use nexus::Unobserved;
use serde_json::Value;
use signal_flow::Input;
use translator::Worded;

/// Reports what the harness told on standard input, or tells its thread that
/// it was opened again. What the Nexus answers is only told: it holds the
/// harness up in nothing.
fn main() -> io::Result<()> {
    let telling = Telling::given()?;
    if let Told::Reopened(said) = &telling.told {
        println!("{said}");
    }
    let harness: Value = serde_json::from_reader(io::stdin())?;
    if let Some(report) = harness.report(&telling.told) {
        let own = OwnSocket::of_process();
        let own = own.or_else(|_| OwnSocket::of_session(&report.session_id))?;
        eprintln!("{}", own.told(&Input::Report(report).word(), &telling)?);
    }
    Ok(())
}

trait Trying {
    /// What this request is answered, tried again where nobody was there to be
    /// asked: nothing was done of it then.
    fn told(&self, request: &str, telling: &Telling) -> io::Result<String>;
}

impl Trying for OwnSocket {
    fn told(&self, request: &str, telling: &Telling) -> io::Result<String> {
        let mut tries = telling.times.0;
        loop {
            let answer = self.answered(request);
            let submitted = |answer: &String| *answer != Unobserved::Unsubmitted.word();
            if tries <= 0 || answer.as_ref().map_or(true, submitted) {
                return answer;
            }
            tries -= 1;
            sleep(Duration::from_millis(telling.pause.0.unsigned_abs()));
        }
    }
}
