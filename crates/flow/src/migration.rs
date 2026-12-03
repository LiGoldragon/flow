//! Route ordinary commands to one place; Current can first read new-place custody.
use flow::{
    Invocation,
    client::{CallsFlowNexus, CallsGreetedFlow, FlowClient},
};
use flow_place::incumbent::ReadsIncumbent;
use signal_flow::{Current_Data, Input, Output};
use std::path::Path;

pub(crate) trait RoutesInvocation {
    fn run(&self, invocation: Invocation, each: &mut dyn FnMut(Output)) -> Result<(), String>;
    fn own_process() -> Result<signal_flow::Process, String>;
}

impl RoutesInvocation for FlowClient {
    fn run(&self, invocation: Invocation, each: &mut dyn FnMut(Output)) -> Result<(), String> {
        let local_socket = &invocation.ordinary_socket_path.0;
        let path = Path::new(local_socket);
        let Some(incumbent) = path
            .parent()
            .ok_or("ordinary socket has no runtime directory")?
            .incumbent(path)?
        else {
            return self.call(&invocation, each);
        };
        let probe = |query| self.query_bounded(local_socket, incumbent.handshake_timeout, &query);
        // Current asks who holds the address, not who is calling. The
        // matched new daemon answers it without settlement or a wake.
        if matches!(&invocation.input, Input::Current(_)) {
            let local = probe(invocation.input.clone())
                .map_err(|error| format!("could not check Current at the new place: {error:?}"))?;
            match local {
                Output::Current(Current_Data::Awake(_)) | Output::Refused(_) => each(local),
                Output::Current(
                    Current_Data::Down | Current_Data::Unknown | Current_Data::Asleep,
                ) => {
                    // Only a definite absence of a new owner authorizes the
                    // incumbent's legacy Current. A completed local Down
                    // fences local starts; it doesn't fence an old owner.
                    let old = self
                        .query_bounded(
                            &incumbent.socket,
                            incumbent.handshake_timeout,
                            &invocation.input,
                        )
                        .map_err(|error| {
                            format!("could not check Current at the incumbent place: {error:?}")
                        })?;
                    match old {
                        Output::Current(Current_Data::Awake(_)) | Output::Refused(_) => each(old),
                        Output::Current(_) if local == Output::Current(Current_Data::Down) => {
                            each(local)
                        }
                        Output::Current(_) => each(old),
                        other => {
                            return Err(format!("unexpected incumbent Current reply: {other:?}"));
                        }
                    }
                }
                other => return Err(format!("unexpected new-place Current reply: {other:?}")),
            }
            return Ok(());
        }
        let held = match probe(Input::Identify(Self::own_process()?)) {
            Ok(Output::Identified(_)) => true,
            Ok(Output::Refused(signal_flow::Refusal::Unidentified(_))) => {
                // A contested/known-down address is never redirected to
                // another seat. Only an unknown recipient is the old side's.
                match &invocation.input {
                    Input::Send(send) => !matches!(
                        probe(Input::Current(send.address.clone())),
                        Ok(Output::Current(signal_flow::Current_Data::Unknown)) | Err(_)
                    ),
                    _ => false,
                }
            }
            // No requested input has been forwarded. An unavailable probe
            // can't imply admission of the real call.
            Err(_) => false,
            // A real refusal (including an ownership dispute) belongs to
            // the new place; don't turn it into an old-side mutation.
            Ok(response) => {
                each(response);
                return Ok(());
            }
        };
        if held && let Ok(peer) = self.greet_bounded(local_socket, incumbent.handshake_timeout) {
            peer.set_read_timeout(None)
                .map_err(|error| error.to_string())?;
            return self
                .call_greeted(peer, &invocation.input, each)
                .map_err(|error| {
                    format!("new-place request outcome uncertain; not retried: {error}")
                });
        }
        // This process connects to the old place itself: no relay can keep
        // the kernel process and pane attribution of an unmoved caller.
        self.call(
            &Invocation {
                ordinary_socket_path: flow_ethos::OrdinarySocketPath(incumbent.socket),
                input: invocation.input,
            },
            each,
        )
    }

    fn own_process() -> Result<signal_flow::Process, String> {
        let stat = std::fs::read_to_string("/proc/self/stat").map_err(|error| error.to_string())?;
        let (_, rest) = stat
            .rsplit_once(") ")
            .ok_or("could not read process birth")?;
        let started = rest
            .split_ascii_whitespace()
            .nth(19)
            .and_then(|field| field.parse::<i64>().ok())
            .ok_or("could not read process birth")?;
        Ok(signal_flow::Process {
            pid: flow_ethos::Pid(std::process::id().into()),
            started: flow_ethos::Started(started),
        })
    }
}
