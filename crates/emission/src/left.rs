//! What a hook had to tell while nobody was there to hear it. It is left beside the
//! link of its flow, and told before that flow is looked at again: what the living
//! entered is then held before its harness is opened anew, without it.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use signal_flow::{Call, FlowId, Input, Output, Refusal};
use translator::Worded;
use translator_contract::{CLASSIC_STOCK_LIMITS, Dialing, NEXUS};

use crate::link::Linking;
use crate::tuning::Directory;

/// How the name of what is left ends.
const LEFT: &str = "left";

/// Each that is left is told by one alone: told late, it would be taken for what the
/// harness has that was opened since.
static TELLING: Mutex<()> = Mutex::new(());

/// The link of a flow.
pub trait Leaving {
    /// Leaves this request beside it, and gives where: what is left later comes later.
    fn leave(&self, request: &str) -> io::Result<PathBuf>;

    /// What is left beside it, in that order.
    fn left(&self) -> io::Result<Vec<PathBuf>>;
}

impl Leaving for Path {
    fn leave(&self, request: &str) -> io::Result<PathBuf> {
        let since = SystemTime::now().duration_since(UNIX_EPOCH);
        let at = since.map_err(io::Error::other)?.as_nanos().to_string();
        let (written, left) = (self.with_extension(&at), format!("{at}.{LEFT}"));
        let left = self.with_extension(left);
        fs::write(&written, request)?;
        fs::rename(written, &left)?;
        Ok(left)
    }

    fn left(&self) -> io::Result<Vec<PathBuf>> {
        let flow = self.with_extension("");
        let flow = format!("{}.", flow.display());
        let entries = fs::read_dir(self.parent().unwrap_or(self))?;
        let is_left = |path: &PathBuf| {
            path.extension().is_some_and(|ending| ending == LEFT)
                && path.to_str().is_some_and(|path| path.starts_with(&flow))
        };
        let paths = entries.filter_map(|entry| Some(entry.ok()?.path()));
        let mut left: Vec<PathBuf> = paths.filter(is_left).collect();
        left.sort();
        Ok(left)
    }
}

pub trait Relaying {
    /// Tells the Nexus what is left of this flow, and takes away what it has then.
    fn relay(&self, flow: &FlowId);
}

impl Relaying for Directory {
    fn relay(&self, flow: &FlowId) {
        let _one = TELLING.lock().unwrap_or_else(PoisonError::into_inner);
        for left in self.socket_link(flow).left().unwrap_or_default() {
            let request = fs::read_to_string(&left).unwrap_or_default();
            let Ok(input) = Input::read(&request) else {
                continue;
            };
            let answer = NEXUS.with_limits(CLASSIC_STOCK_LIMITS).ask(&Call {
                flow_id_option: Some(flow.clone()),
                input,
            });
            if let Ok(Output::Reported(_) | Output::Refused(Refusal::Unbegun)) = answer {
                let _ = fs::remove_file(left);
            }
        }
    }
}
