//! A value, read from its datom.

use datom_codec::Composing;
use shared_translator::decode;
use translator_serving::{Budgeting, ValidTextBudget};

pub trait Read: Sized {
    fn read(text: &str) -> Result<Self, String>;

    /// From the one argument this command was given.
    fn from_argument() -> Result<Self, String> {
        Self::read(&std::env::args().nth(1).unwrap_or_default())
    }
}

impl<Value: Composing> Read for Value {
    fn read(text: &str) -> Result<Self, String> {
        decode(text, &mut ValidTextBudget::MAXIMUM.budget()).map_err(|error| format!("{error:?}"))
    }
}
