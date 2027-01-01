//! What a hook had to tell while nobody was there to hear it. It is left beside the
//! link of its flow, and told before that flow is looked at again, and before all else
//! that is told of it: what the living entered is held before its harness is opened
//! anew, without it, and what was answered since is over.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use nexus::Unobserved;
use signal_flow::{Call, FlowId, Input, Output, Refusal};
use translator::Worded;
use translator_contract::{CLASSIC_STOCK_LIMITS, Dialing, NEXUS};

use crate::link::Linking;
use crate::tuning::Directory;

/// How the name of what is left ends.
const LEFT: &str = "left";

/// Who tells of a flow does so alone, for one comes after the other.
static TELLING: Mutex<BTreeMap<String, Arc<Mutex<()>>>> = Mutex::new(BTreeMap::new());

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
        let mut left: Vec<_> = paths.filter(is_left).collect();
        left.sort();
        Ok(left)
    }
}

pub trait Relaying {
    /// Tells the Nexus what is left of this flow, and takes away what it has then.
    fn relay(&self, flow: &FlowId);

    /// The same, and then this report of it. Where that is left too, as its hook asks
    /// once more, it is told in its place, and not again.
    fn report(&self, flow: &FlowId, report: Input) -> Result<Output, Unobserved>;
}

impl Relaying for Directory {
    fn relay(&self, flow: &FlowId) {
        let telling = flow.telling();
        let _alone = telling.lock().unwrap_or_else(PoisonError::into_inner);
        let _ = self.told(flow, None);
    }

    fn report(&self, flow: &FlowId, report: Input) -> Result<Output, Unobserved> {
        let telling = flow.telling();
        let _alone = telling.lock().unwrap_or_else(PoisonError::into_inner);
        match self.told(flow, Some(&report))? {
            Some(answer) => Ok(answer),
            None => flow.tells(report),
        }
    }
}

trait Telling {
    fn telling(&self) -> Arc<Mutex<()>>;

    /// What the Nexus answers to this, of this flow.
    fn tells(&self, input: Input) -> Result<Output, Unobserved>;
}

impl Telling for FlowId {
    fn telling(&self) -> Arc<Mutex<()>> {
        let mut all = TELLING.lock().unwrap_or_else(PoisonError::into_inner);
        all.entry(self.0.clone()).or_default().clone()
    }

    fn tells(&self, input: Input) -> Result<Output, Unobserved> {
        NEXUS.with_limits(CLASSIC_STOCK_LIMITS).ask(&Call {
            flow_id_option: Some(self.clone()),
            input,
        })
    }
}

trait Told {
    /// Tells what is left of this flow, and gives what this was answered, where it is of
    /// that. Where nobody hears one, none that comes after it is told.
    fn told(&self, flow: &FlowId, this: Option<&Input>) -> Result<Option<Output>, Unobserved>;
}

impl Told for Directory {
    fn told(&self, flow: &FlowId, this: Option<&Input>) -> Result<Option<Output>, Unobserved> {
        let mut of_this = None;
        for left in self.socket_link(flow).left().unwrap_or_default() {
            let request = fs::read_to_string(&left).unwrap_or_default();
            let Ok(input) = Input::read(&request) else {
                continue;
            };
            let is_this = this == Some(&input);
            let answer = flow.tells(input);
            let answer = answer.map_err(|_| Unobserved::Unsubmitted)?;
            if let Output::Reported(_) | Output::Refused(Refusal::Unbegun) = answer {
                let _ = fs::remove_file(left);
            }
            if is_this {
                of_this = Some(answer);
            }
        }
        Ok(of_this)
    }
}
