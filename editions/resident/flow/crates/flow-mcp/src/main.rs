//! flow-mcp: the flow tool, for the Flow Nexus's regular Signal.
//! Run as `flow-mcp <ordinary-socket>`.

use flow_mcp::{nexus::Ordinary, run, server::Tool};
use std::process::ExitCode;

fn main() -> ExitCode {
    run::<Ordinary>(Tool::Flow)
}
