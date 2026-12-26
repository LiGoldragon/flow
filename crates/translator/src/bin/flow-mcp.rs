use flow_emission::tuning::Tool;
use flow_translator::{Reaching, Read, Serving, ToolServer};
use translator_client::TextClient;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let server = ToolServer {
        tool: Tool::from_argument()?,
        client: TextClient::of_process()?,
    };
    server.serve(std::io::stdin().lock(), std::io::stdout().lock())?;
    Ok(())
}
