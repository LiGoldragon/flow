//! flow MCP: one MCP server beside each thread, started by its harness. The
//! thread calls its one tool with a flow datom; the server sends it to the
//! Flow Nexus inside a FromFlowId carrying the thread's FlowId, and returns
//! the answer as a datom. flow-meta MCP does the same for the meta Signal.

pub mod identity;
pub mod nexus;
pub mod server;

use identity::{CODEX_BINDINGS_VARIABLE, FLOW_ID_VARIABLE, Harness};
use nexus::{Contract, Nexus, Socket};
use server::{Server, Tool};
use std::{env, io, path::PathBuf, process::ExitCode};

/// Serves one tool on stdio until the harness closes it. The one argument is
/// the socket the Nexus serves that tool's Signal on.
pub fn run<C: Contract>(tool: Tool) -> ExitCode {
    let name = tool.name();
    let arguments = env::args().skip(1).collect::<Vec<_>>();
    let socket = match arguments.as_slice() {
        [socket] => Socket::Fixed(PathBuf::from(socket)),
        [flag, directory] if tool == Tool::Flow && flag == "--socket-links" => {
            Socket::FlowLinks(PathBuf::from(directory))
        }
        _ => {
            eprintln!("usage: {} <socket>", tool.server_name());
            if tool == Tool::Flow {
                eprintln!("       {} --socket-links <directory>", tool.server_name());
            }
            return ExitCode::from(2);
        }
    };
    let nexus = Nexus::<C> { ingress: &socket };
    let harness = Harness::at_start(
        env::var(FLOW_ID_VARIABLE).ok(),
        env::var(CODEX_BINDINGS_VARIABLE).ok(),
    );
    let mut server = Server::new(tool, &nexus, harness);
    match server.serve(io::stdin().lock(), io::stdout().lock()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{name}: {error}");
            ExitCode::FAILURE
        }
    }
}
