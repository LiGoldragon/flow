use std::fs::File;
use std::io;
use std::process::ExitCode;
use std::thread::sleep;
use std::time::Duration;

use flow_emission::Answered;
use flow_emission::tuning::{Telling, Told};
use flow_translator::{Given, OwnSocket, Reaching, Reporting};
use nexus::Unobserved;
use rustix::stdio::dup2_stdout;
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
    /// What this is answered. Where nobody was there to be told it is left for when
    /// somebody is, for the harness may end first, and this with it; what the harness was
    /// given also where no answer came, for it is heard twice as if once. Whether it is to
    /// begin with that is waited for.
    fn told(&self, report: Report_Data, telling: &Telling) -> io::Result<String>;
}

impl Trying for OwnSocket {
    fn told(&self, report: Report_Data, telling: &Telling) -> io::Result<String> {
        let begins = matches!(report.event, Event::Prompted(_));
        let mut unheard = vec![Unobserved::Unsubmitted.word()];
        if !matches!(report.event, Event::Stopped(_)) {
            unheard.push(Unobserved::Unanswered.word());
        }
        let request = Input::Report(report).word();
        let answer = self.answered(&request)?;
        if !unheard.contains(&answer) {
            return Ok(answer);
        }
        let mut left = self.leave(&request)?;
        // All it had to say is said: who waits for that alone goes on.
        let nowhere = File::options().write(true).open("/dev/null");
        let _ = nowhere.map(dup2_stdout);
        for _ in 0..telling.times.0 {
            if !begins {
                break;
            }
            sleep(Duration::from_millis(telling.pause.0.unsigned_abs()));
            if let Some(answer) = left.answer()? {
                return Ok(answer);
            }
        }
        Ok(answer)
    }
}
