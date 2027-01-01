//! What a hook had to tell while nobody was there to hear it. It is left beside the
//! link of its flow, and told before that flow is looked at again, and before all else
//! that is told of it: what the living entered is held before its harness is opened
//! anew, without it, and what was answered since is over.

use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::{self, Read, Seek, Write};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use nexus::Unobserved;
use signal_flow::{Call, FlowId, Input, Left, Output, Refusal};
use translator::Worded;
use translator_contract::{CLASSIC_STOCK_LIMITS, Dialing, NEXUS};

use crate::alone::{Alone, Taking};
use crate::link::Linking;
use crate::shown::Hearing;
use crate::tuning::Directory;

/// How the name of what is left ends.
const LEFT: &str = "left";

static TELLING: Alone = Alone::nobody();

/// The link of a flow.
pub trait Leaving {
    /// Leaves this request beside it: what is left later comes later.
    fn leave(&self, request: &str) -> io::Result<Held>;

    /// What is left beside it, in that order.
    fn left(&self) -> io::Result<Vec<PathBuf>>;

    /// When this was left.
    fn left_at(&self) -> Option<Left>;
}

/// One that is left, open still to who left it.
pub struct Held(File);

pub trait Answered {
    /// What it was answered, once it is told: it is there no more then.
    fn answer(&mut self) -> io::Result<Option<String>>;
}

impl Answered for Held {
    fn answer(&mut self) -> io::Result<Option<String>> {
        if self.0.metadata()?.nlink() > 0 {
            return Ok(None);
        }
        let mut answer = String::new();
        self.0.rewind()?;
        self.0.read_to_string(&mut answer)?;
        Ok(Some(answer))
    }
}

impl Leaving for Path {
    fn leave(&self, request: &str) -> io::Result<Held> {
        let since = SystemTime::now().duration_since(UNIX_EPOCH);
        let at = since.map_err(io::Error::other)?.as_nanos().to_string();
        let (written, left) = (self.with_extension(&at), format!("{at}.{LEFT}"));
        let mut file = File::options();
        let file = file.read(true).write(true).create(true).truncate(true);
        let mut file = file.open(&written)?;
        file.write_all(request.as_bytes())?;
        fs::rename(written, self.with_extension(left))?;
        Ok(Held(file))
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

    fn left_at(&self) -> Option<Left> {
        let at = self.file_stem().map(Path::new)?.extension()?;
        at.to_str()?.parse().ok().map(Left)
    }
}

pub trait Relaying {
    /// Tells the Nexus what is left of every flow.
    fn relay_all(&self);

    /// Tells it what is left of this flow, and takes away what it has then. Nobody else
    /// tells that, so each is told once.
    fn relay(&self, flow: &FlowId);

    /// The same, and then this report of it.
    fn report(&self, flow: &FlowId, report: Input) -> Result<Output, Unobserved>;
}

impl Relaying for Directory {
    fn relay_all(&self) {
        let entries = fs::read_dir(&self.0).into_iter().flatten().flatten();
        let names = entries.filter_map(|entry| entry.file_name().into_string().ok());
        let left = names.filter(|name| name.ends_with(LEFT));
        let flows = left.filter_map(|name| Some(name.split_once('.')?.0.to_owned()));
        for flow in flows.collect::<BTreeSet<_>>() {
            self.relay(&FlowId(flow));
        }
    }

    fn relay(&self, flow: &FlowId) {
        let _ = TELLING.alone(flow, || self.told(flow));
    }

    fn report(&self, flow: &FlowId, report: Input) -> Result<Output, Unobserved> {
        TELLING.alone(flow, || {
            self.told(flow)?;
            flow.tells(None, report)
        })
    }
}

trait Telling {
    /// What the Nexus answers to this, of this flow, and when it was left.
    fn tells(&self, left: Option<Left>, input: Input) -> Result<Output, Unobserved>;
}

impl Telling for FlowId {
    fn tells(&self, left: Option<Left>, input: Input) -> Result<Output, Unobserved> {
        NEXUS.with_limits(CLASSIC_STOCK_LIMITS).ask(&Call {
            flow_id_option: Some(self.clone()),
            left_option: left,
            input: input.heard(),
        })
    }
}

trait Told {
    /// Tells what is left of this flow. Where nobody hears one, none that comes after it
    /// is told.
    fn told(&self, flow: &FlowId) -> Result<(), Unobserved>;
}

impl Told for Directory {
    fn told(&self, flow: &FlowId) -> Result<(), Unobserved> {
        for left in self.socket_link(flow).left().unwrap_or_default() {
            let request = fs::read_to_string(&left).unwrap_or_default();
            let Ok(input) = Input::read(&request) else {
                continue;
            };
            let answer = flow.tells(left.left_at(), input);
            let answer = answer.map_err(|_| Unobserved::Unsubmitted)?;
            if let Output::Reported(_) | Output::Refused(Refusal::Unbegun) = answer {
                // Its hook may wait for that, and has it open.
                let _ = fs::write(&left, answer.word());
                let _ = fs::remove_file(left);
            }
        }
        Ok(())
    }
}
