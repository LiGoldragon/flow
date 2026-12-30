//! What a flow reaches its Nexus with: its command, its hook and its MCP
//! server.

mod hook;
mod mcp;
mod own;

pub use hook::Reporting;
pub use mcp::{Serving, ToolServer};
pub use own::{Given, OwnSocket, Reaching};
