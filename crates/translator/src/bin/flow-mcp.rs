use flow_translator::{Own, Reaching, Read, Serving, Tool, ToolServer};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let server = ToolServer {
        tool: Tool::from_argument()?,
        own: Own::of_process()?,
    };
    server.serve(std::io::stdin().lock(), std::io::stdout().lock())?;
    Ok(())
}
