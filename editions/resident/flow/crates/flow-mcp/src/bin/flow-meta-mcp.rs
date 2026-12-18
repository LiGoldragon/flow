//! flow-meta-mcp: the flow_meta tool, for the Flow Nexus's meta Signal.
//! Run as `flow-meta-mcp <meta-socket>`.

use flow_mcp::{nexus::Meta, run, server::Tool};
use std::process::ExitCode;

fn main() -> ExitCode {
    run::<Meta>(Tool::FlowMeta)
}
