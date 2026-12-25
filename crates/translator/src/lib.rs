//! The Flow Nexus's translator, and what a flow reaches the Nexus with: its
//! hook and its MCP server.

#[rustfmt::skip]
#[path = "generated/tool.rs"]
mod generated;
mod hook;
mod mcp;
mod own;
mod translator;

pub use generated::Tool;
pub use hook::Telling;
pub use mcp::{Serving, ToolReading, ToolServer};
pub use own::{Own, Reaching};
pub use translator::FlowTranslator;
