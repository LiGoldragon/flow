//! The translator, beside the Nexus.

use std::io;
use std::thread::{scope, sleep, spawn};
use std::time::Duration;

use flow_emission::tuning::{Harness, SocketPath, Tuning, Way};
use flow_emission::{Beginning, Declared, Emission, FLOW_ID, Life, Living, Relaying};
use rustix::net::sockopt::socket_peercred;
use signal_flow::{Call, FlowId, Input, Output};
use translator::{Translating, Worded};
use translator_contract::{
    CLASSIC_STOCK_LIMITS as LIMITS, Connection, Dialing, NEXUS, NEXUS_META, PROGRAMS, Resting,
    Serving, TRANSLATOR, TRANSLATOR_META, TUNING,
};

fn main() -> io::Result<()> {
    let tuning: Tuning = PROGRAMS.read()?;
    let directory = tuning.directory.clone();
    spawn(move || directory.relay_all());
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
    /// Tells the Nexus of each Herdr that starts, and of each server that holds the
    /// threads of a harness, for as long as this translator is there: what was in the
    /// one before is gone. A Nexus that is not there asks that itself as it starts.
    fn announce(&self);

    /// The same, of the one on this socket, in which these harnesses are.
    fn announces(&self, socket: &SocketPath, harnesses: &[&Harness]);
}

impl Announcing for Tuning {
    fn announce(&self) {
        let harnesses = self.harness_vector.iter();
        let panes = harnesses.filter_map(|harness| match &harness.way {
            Way::Pane(pane) => Some((harness, &pane.served_option)),
            Way::Gateway(_) => None,
        });
        let (in_panes, served): (Vec<_>, Vec<_>) = panes.unzip();
        scope(|scope| {
            for (harness, served) in in_panes.iter().zip(served) {
                if let Some(served) = served {
                    scope.spawn(move || self.announces(&served.socket_path, &[harness]));
                }
            }
            self.announces(&self.herdr.socket_path, &in_panes);
        });
    }

    fn announces(&self, socket: &SocketPath, harnesses: &[&Harness]) {
        let pause = Duration::from_millis(self.hooking.pause.0.unsigned_abs());
        loop {
            let Ok(life) = Life::of(socket) else {
                sleep(pause);
                continue;
            };
            for harness in harnesses {
                let _ = NEXUS.with_limits(LIMITS).ask::<Output>(&Call {
                    flow_id_option: None,
                    left_option: None,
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
                let is_report = session.is_some();
                let flow_id_option = flow_id_option.or(session);
                let answer = match (&flow_id_option, Tuning::held()) {
                    (Some(flow), Ok(tuning)) if is_report => tuning.directory.report(flow, input),
                    _ => NEXUS.with_limits(self.limits()).ask::<Output>(&Call {
                        flow_id_option,
                        left_option: None,
                        input,
                    }),
                };
                answer.map_or_else(|unobserved| unobserved.word(), |output| output.word())
            }
            Err(error) => error.word(),
        };
        self.write_text(&answer)
    }
}
