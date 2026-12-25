use translator_serving::{PairReading, PairRunning, Pairing};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pair = Pairing::from_arguments(std::env::args().skip(1).collect())?;
    Pairing::launch(pair)?;
    Ok(())
}
