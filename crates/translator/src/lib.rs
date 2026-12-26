//! The Flow Nexus's translator, and what a flow reaches it with: its hook and
//! its MCP server.

mod hook;
mod mcp;
mod own;
mod read;
mod translator;
mod tuning;

pub use hook::Telling;
pub use mcp::{Serving, ToolServer};
pub use own::Reaching;
pub use read::Read;
pub use translator::FlowTranslator;
pub use tuning::{FlowTuning, Tunable};
