//! The translator, beside the Nexus.

use std::io;

use flow_emission::tuning::Tuning;
use flow_emission::{Beginning, Emission, FLOW_ID};
use rustix::net::sockopt::socket_peercred;
use signal_flow::{Call, FlowId, Input, Output};
use translator::{Translating, Worded};
use translator_contract::{
    CLASSIC_STOCK_LIMITS as LIMITS, Connection, Dialing, NEXUS, NEXUS_META, Serving, TRANSLATOR,
    TRANSLATOR_META, TUNING,
};

fn main() -> io::Result<()> {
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
