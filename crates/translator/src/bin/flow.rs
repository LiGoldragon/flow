use std::process::ExitCode;

use signal_flow::FlowNexus;
use translator_client::{TextCommand, TextInvocation, TextLane};

fn main() -> ExitCode {
    TextInvocation::run::<FlowNexus>(TextLane::PublicText, std::env::args().skip(1))
}
