use std::fs;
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
    /// What this is answered, told again where nobody was there to be told. What the
    /// harness was given is told again also where no answer came, for it is heard twice
    /// as if once; and it is left for when somebody is there, for the harness may end
    /// first, and this with it.
    fn told(&self, report: Report_Data, telling: &Telling) -> io::Result<String>;
}

impl Trying for OwnSocket {
    fn told(&self, report: Report_Data, telling: &Telling) -> io::Result<String> {
        let is_given = match &report.event {
            Event::Prompted(given) | Event::Returned(given) => !given.is_empty(),
            Event::Stopped(_) => false,
        };
        let mut unheard = vec![Unobserved::Unsubmitted.word()];
        if is_given {
            unheard.push(Unobserved::Unanswered.word());
        }
        let (request, mut tries) = (Input::Report(report).word(), telling.times.0);
        let mut left = None;
        loop {
            let answer = self.answered(&request);
            if answer
                .as_ref()
                .is_ok_and(|answer| !unheard.contains(answer))
            {
                if let Some(left) = left {
                    let _ = fs::remove_file(left);
                }
                return answer;
            }
            if is_given && left.is_none() {
                left = self.leave(&request).ok();
            }
            if tries <= 0 || answer.is_err() {
                return answer;
            }
            tries -= 1;
            sleep(Duration::from_millis(telling.pause.0.unsigned_abs()));
        }
    }
}
