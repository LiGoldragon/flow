//! What a flow has of its own in the directory: the link to the Nexus's
//! socket, which its hook and its MCP server follow anew at each call, and its
//! system prompt.

use std::fs;
use std::io;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use meta_signal_flow::{Directory, SocketPath};
use signal_curriculum_nexus::SystemText;
use signal_flow::FlowId;

/// The variables a flow is told its identifier and its link by.
pub const FLOW_ID: &str = "FLOW_ID";
pub const FLOW_SOCKET: &str = "FLOW_SOCKET";

pub trait Linking {
    fn socket_link(&self, flow: &FlowId) -> PathBuf;

    fn system_prompt(&self, flow: &FlowId) -> PathBuf;

    fn link(&self, flow: &FlowId, socket: &SocketPath) -> io::Result<()>;

    fn write_prompt(&self, flow: &FlowId, text: &SystemText) -> io::Result<()>;

    /// Takes away what the flow had.
    fn clear(&self, flow: &FlowId);
}

impl Linking for Directory {
    fn socket_link(&self, flow: &FlowId) -> PathBuf {
        Path::new(&self.0).join(&flow.0).with_extension("sock")
    }

    fn system_prompt(&self, flow: &FlowId) -> PathBuf {
        Path::new(&self.0).join(&flow.0).with_extension("md")
    }

    fn link(&self, flow: &FlowId, socket: &SocketPath) -> io::Result<()> {
        fs::create_dir_all(&self.0)?;
        symlink(&socket.0, self.socket_link(flow))
    }

    fn write_prompt(&self, flow: &FlowId, text: &SystemText) -> io::Result<()> {
        fs::write(self.system_prompt(flow), &text.0)
    }

    fn clear(&self, flow: &FlowId) {
        let _ = fs::remove_file(self.socket_link(flow));
        let _ = fs::remove_file(self.system_prompt(flow));
    }
}
