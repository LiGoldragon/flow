//! A session's identifier, and the FlowId in it.

use signal_flow::{FlowId, SessionId};

/// What the identifiers that Hermes draws begin with.
const LOCAL: &str = "local-";

/// A session's identifier: a version 4 UUID, whose beginning is the FlowId.
pub trait Drawing {
    fn drawn() -> Self;
}

impl Drawing for SessionId {
    fn drawn() -> Self {
        let mut bytes = [0u8; 16];
        rustix::rand::getrandom(&mut bytes, rustix::rand::GetRandomFlags::empty())
            .expect("the kernel gives sixteen bytes at random");
        bytes[6] = bytes[6] & 0x0f | 0x40;
        bytes[8] = bytes[8] & 0x3f | 0x80;
        let digits: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
        let groups = [0..8, 8..12, 12..16, 16..20, 20..32].map(|group| &digits[group]);
        Self(groups.join("-"))
    }
}

pub trait Beginning {
    /// The FlowId: what the identifier begins with, past the word before it.
    fn flow(&self) -> FlowId;
}

impl Beginning for SessionId {
    fn flow(&self) -> FlowId {
        let digits = self.0.strip_prefix(LOCAL).unwrap_or(&self.0);
        FlowId(digits.chars().take(6).collect())
    }
}
