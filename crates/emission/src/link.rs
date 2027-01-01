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

/// Where a flow is: its pane, under which label, and in which life of the server that
/// holds its thread; none, where it is in the pane alone.
pub struct Place {
    pub pane: PaneId,
    pub label: String,
    pub life: String,
}

pub trait Linking {
    fn socket_link(&self, flow: &FlowId) -> PathBuf;

    fn system_prompt(&self, flow: &FlowId) -> PathBuf;

    fn keep(&self, flow: &FlowId, text: &SystemText) -> io::Result<()>;

    /// Keeps where the flow is as soon as that is there: whoever asked for it may never
    /// hear of it.
    fn place(&self, flow: &FlowId, place: &Place) -> io::Result<()>;

    fn placed(&self, flow: &FlowId) -> Option<Place>;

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

    fn place(&self, flow: &FlowId, place: &Place) -> io::Result<()> {
        let kept = [&place.pane.0, &place.label, &place.life].map(String::as_str);
        fs::write(
            self.socket_link(flow).with_extension("pane"),
            kept.join("\n"),
        )
    }

    fn placed(&self, flow: &FlowId) -> Option<Place> {
        let kept = fs::read_to_string(self.socket_link(flow).with_extension("pane")).ok()?;
        let mut kept = kept.split('\n').map(str::to_owned);
        let mut next = || kept.next().unwrap_or_default();
        Some(Place {
            pane: PaneId(next()),
            label: next(),
            life: next(),
        })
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
