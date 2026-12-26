//! Before the first start: the Settings of the Nexus and the Tuning of its
//! translator, from their datoms.

use std::io;

use flow_emission::tuning::Tuning;
use meta_signal_flow::{SETTINGS, Settings};
use translator::Compiling;
use translator_contract::PROGRAMS;

fn main() -> io::Result<()> {
    SETTINGS.compile::<Settings>("settings.datom")?;
    PROGRAMS.compile::<Tuning>("programs.datom")
}
