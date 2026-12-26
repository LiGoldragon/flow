//! What a flow has of its own in the directory: the link to the translator's
//! socket, which its hook and its MCP server follow anew at each call, and its
//! system prompt.

use std::fs;
use std::io;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf, absolute};

use signal_curriculum_nexus::SystemText;
use signal_flow::FlowId;
use translator_contract::TRANSLATOR;

use crate::tuning::Directory;

/// The variables a flow is told its identifier and its link by.
pub const FLOW_ID: &str = "FLOW_ID";
pub const FLOW_SOCKET: &str = "FLOW_SOCKET";

pub trait Linking {
    fn socket_link(&self, flow: &FlowId) -> PathBuf;

    fn system_prompt(&self, flow: &FlowId) -> PathBuf;

    fn keep(&self, flow: &FlowId, text: &SystemText) -> io::Result<()>;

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

    fn keep(&self, flow: &FlowId, text: &SystemText) -> io::Result<()> {
        fs::create_dir_all(&self.0)?;
        symlink(absolute(TRANSLATOR.0)?, self.socket_link(flow))?;
        fs::write(self.system_prompt(flow), &text.0)
    }

    fn clear(&self, flow: &FlowId) {
        for file in [self.socket_link(flow), self.system_prompt(flow)] {
            if let Err(error) = fs::remove_file(&file) {
                eprintln!("{}: {error}", file.display());
            }
        }
    }
}
