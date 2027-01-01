//! What a flow has of its own in the directory: the link to the translator's
//! socket, which its hook and its MCP server follow anew at each call, its
//! system prompt, and which pane it is in.

use std::fs;
use std::io;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf, absolute};

use signal_curriculum_nexus::SystemText;
use signal_flow::{FlowId, PaneId};
use translator_contract::TRANSLATOR;

use crate::tuning::Directory;

/// The variables a flow is told its identifier and its link by. A harness that
/// many flows are in is told the directory that the link of each is in.
pub const FLOW_ID: &str = "FLOW_ID";
pub const FLOW_SOCKET: &str = "FLOW_SOCKET";
pub const FLOW_DIRECTORY: &str = "FLOW_DIRECTORY";

pub trait Linking {
    fn socket_link(&self, flow: &FlowId) -> PathBuf;

    fn system_prompt(&self, flow: &FlowId) -> PathBuf;

    fn keep(&self, flow: &FlowId, text: &SystemText) -> io::Result<()>;

    /// Keeps which pane the flow is in, and under which label, as soon as there is
    /// one: whoever asked for it may never hear of it.
    fn place(&self, flow: &FlowId, pane: &PaneId, label: &str) -> io::Result<()>;

    /// Its pane and its label.
    fn pane(&self, flow: &FlowId) -> Option<(PaneId, String)>;

    /// Takes away what the flow had, where it is still there.
    fn clear(&self, flow: &FlowId);

    /// Takes away its system prompt alone.
    fn unprompt(&self, flow: &FlowId);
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

    fn place(&self, flow: &FlowId, pane: &PaneId, label: &str) -> io::Result<()> {
        let kept = format!("{}\n{label}", pane.0);
        fs::write(self.socket_link(flow).with_extension("pane"), kept)
    }

    fn pane(&self, flow: &FlowId) -> Option<(PaneId, String)> {
        let kept = fs::read_to_string(self.socket_link(flow).with_extension("pane")).ok()?;
        let (pane, label) = kept.split_once('\n').unwrap_or((&kept, ""));
        Some((PaneId(pane.to_owned()), label.to_owned()))
    }

    fn clear(&self, flow: &FlowId) {
        let _ = fs::remove_file(self.socket_link(flow));
        let _ = fs::remove_file(self.socket_link(flow).with_extension("pane"));
        self.unprompt(flow);
    }

    fn unprompt(&self, flow: &FlowId) {
        let _ = fs::remove_file(self.system_prompt(flow));
    }
}
