use std::io;

use flow_translator::{Given, OwnSocket, Reaching, Serving, ToolServer};

fn main() -> io::Result<()> {
    let server = ToolServer {
        tool: Given::given()?,
        own: OwnSocket::of_process()?,
    };
    server.serve(io::stdin().lock(), io::stdout().lock())
}
