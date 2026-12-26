use std::io;

use flow_translator::{OwnSocket, Reaching};

/// `flow <datom>`: says it to the socket FLOW_SOCKET names, and prints the
/// answer.
fn main() -> io::Result<()> {
    let said = std::env::args().nth(1).unwrap_or_default();
    println!("{}", OwnSocket::of_process()?.answered(&said)?);
    Ok(())
}
