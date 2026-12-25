use flow_nexus::Running;
use nexus_serving::{BootstrapReading, NexusBootstrap};

/// The daemon reads its bootstrap from standard input, closes it, and serves.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bootstrap = NexusBootstrap::read_bootstrap(&mut std::io::stdin().lock())?;
    nix::unistd::close(0)?;
    bootstrap.run()
}
