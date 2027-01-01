use std::io;
use std::process::ExitCode;
use std::thread::sleep;
use std::time::Duration;

use flow_emission::tuning::{Telling, Told};
use flow_translator::{Given, OwnSocket, Reaching, Reporting};
use nexus::Unobserved;
use serde_json::Value;
use signal_flow::{Event, Input, Output, Refusal, Report_Data};
use translator::Worded;

/// Reports what the harness told on standard input, or tells its thread that
/// it was opened again. What the Nexus answers is only told, and holds the
/// harness up in nothing; but where the flow is not opened there again yet, which
/// this ends with a 3 for: it is given all of it once it is.
fn main() -> io::Result<ExitCode> {
    let telling = Telling::given()?;
    if let Told::Reopened(said) = &telling.told {
        println!("{said}");
    }
    let harness: Value = serde_json::from_reader(io::stdin())?;
    if let Some(report) = harness.report(&telling.told) {
        let own = OwnSocket::of_process();
        let own = own.or_else(|_| OwnSocket::of_session(&report.session_id))?;
        let answer = own.told(report, &telling)?;
        eprintln!("{answer}");
        if answer == Output::Refused(Refusal::Unbegun).word() {
            return Ok(ExitCode::from(3));
        }
    }
    Ok(ExitCode::SUCCESS)
}

trait Trying {
    /// What this is answered, told again where nobody was there to be told; and,
    /// what the harness was given, also where no answer came: it is given again if
    /// it was not heard of, and is heard of twice as if once.
    fn told(&self, report: Report_Data, telling: &Telling) -> io::Result<String>;
}

impl Trying for OwnSocket {
    fn told(&self, report: Report_Data, telling: &Telling) -> io::Result<String> {
        let mut unheard = vec![Unobserved::Unsubmitted.word()];
        if matches!(report.event, Event::Prompted(_)) {
            unheard.push(Unobserved::Unanswered.word());
        }
        let (request, mut tries) = (Input::Report(report).word(), telling.times.0);
        loop {
            let answer = self.answered(&request);
            let heard = |answer: &String| !unheard.contains(answer);
            if tries <= 0 || answer.as_ref().map_or(true, heard) {
                return answer;
            }
            tries -= 1;
            sleep(Duration::from_millis(telling.pause.0.unsigned_abs()));
        }
    }
}
