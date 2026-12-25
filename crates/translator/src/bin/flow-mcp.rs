use flow_translator::{Own, Reaching, Serving, Tool, ToolReading, ToolServer};

/// The one argument is the Tool, as its datom.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let server = ToolServer {
        tool: Tool::read(&std::env::args().nth(1).unwrap_or_default())?,
        own: Own::of_process()?,
    };
    server.serve(std::io::stdin().lock(), std::io::stdout().lock())?;
    Ok(())
}
