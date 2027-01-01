//! The translator, beside the Nexus.

use std::io;
use std::thread::{sleep, spawn};
use std::time::Duration;

use flow_emission::tuning::{Harness, Tuning, Way};
use flow_emission::{Beginning, Emission, FLOW_ID, Life, Living};
use rustix::net::sockopt::socket_peercred;
use signal_flow::{Call, FlowId, Input, Output};
use translator::{Translating, Worded};
use translator_contract::{
    CLASSIC_STOCK_LIMITS as LIMITS, Connection, Dialing, NEXUS, NEXUS_META, PROGRAMS, Resting,
    Serving, TRANSLATOR, TRANSLATOR_META, TUNING,
};

fn main() -> io::Result<()> {
    let tuning: Tuning = PROGRAMS.read()?;
    spawn(move || tuning.announce());
    let served =
        TRANSLATOR
            .with_limits(LIMITS)
            .serve(|stream| match stream.brings_signal()? {
                true => stream.emit::<Emission>(),
                false => stream.call(),
            })?;
    TRANSLATOR_META.with_limits(LIMITS).serve(|stream| {
        stream.carry::<meta_signal_flow::Input, meta_signal_flow::Output>(&NEXUS_META)
    })?;
    TUNING
        .with_limits(LIMITS)
        .serve(|stream| stream.tune::<Tuning>())?;
    served.join().map_err(|_| io::Error::other("translator"))
}

trait Announcing {
    /// Tells the Nexus of each Herdr that starts, for as long as this translator is
    /// there: what was in the one before is gone. A Nexus that is not there asks
    /// that itself as it starts.
    fn announce(&self);
}

impl Announcing for Tuning {
    fn announce(&self) {
        let in_panes = |harness: &&Harness| matches!(harness.way, Way::Pane(_));
        let pause = Duration::from_millis(self.hooking.pause.0.unsigned_abs());
        loop {
            let Ok(life) = Life::of(&self.herdr) else {
                sleep(pause);
                continue;
            };
            for harness in self.harness_vector.iter().filter(in_panes) {
                let _ = NEXUS.with_limits(LIMITS).ask::<Output>(&Call {
                    flow_id_option: None,
                    input: Input::HarnessUp(harness.target.clone()),
                });
            }
            let _ = life.ends();
        }
    }
}

trait Calling {
    /// The flow this comes from, as its environment names it.
    fn flow(&self) -> Option<FlowId>;

    /// Carries an input, with the flow it is from. A harness that many flows
    /// are in has one environment for all: its hook names the session.
    fn call(self) -> io::Result<()>;
}

impl Calling for Connection {
    fn flow(&self) -> Option<FlowId> {
        let process = socket_peercred(self).ok()?.pid.as_raw_nonzero();
        let environment = std::fs::read(format!("/proc/{process}/environ")).ok()?;
        environment.split(|byte| *byte == 0).find_map(|variable| {
            let (name, value) = std::str::from_utf8(variable).ok()?.split_once('=')?;
            (name == FLOW_ID).then(|| FlowId(value.to_owned()))
        })
    }

    fn call(self) -> io::Result<()> {
        let flow_id_option = self.flow();
        let answer = match self.read_request::<Input>()? {
            Ok(input) => {
                let session = match &input {
                    Input::Report(report) => Some(report.session_id.flow()),
                    _ => None,
                };
                let flow_id_option = flow_id_option.or(session);
                let answer = NEXUS.with_limits(self.limits()).ask::<Output>(&Call {
                    flow_id_option,
                    input,
                });
                answer.map_or_else(|unobserved| unobserved.word(), |output| output.word())
            }
            Err(error) => error.word(),
        };
        self.write_text(&answer)
    }
}
