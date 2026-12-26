//! A flow's harness, attended while it runs, and opened again on the same
//! conversation.

use std::time::{Duration, Instant};

use flow_emission::{Attend, Emission, Part};
use signal_flow::{Activity, BeforeAsk, FlowId, HandoverState, Permaflow, Refusal};

use crate::delivery::{Calling, Reaching};
use crate::index::{By, Continuing, Flows, Indexing, Taken};
use crate::launch::Launching;

pub trait Attending {
    /// Stays by the running flow, on a thread of its own, and opens it again
    /// where its harness fell, until it is taken down, followed or left.
    fn attend(&self, flow: &FlowId);

    /// Ends the running flow's harness and opens it again, on the same
    /// conversation. It is prompted once, with these parts, and to go on where
    /// its work was cut or something waits for it. One that does not come up
    /// is recorded as ended.
    fn reopen(&self, of: &Taken, parts: Vec<Part>) -> Result<FlowId, Refusal>;
}

impl Attending for Flows {
    fn attend(&self, flow: &FlowId) {
        let (flows, flow) = (self.clone(), flow.clone());
        std::thread::spawn(move || {
            let mut opened = None;
            while let Ok(settings) = flows.settings() {
                match flows.outlast(&flow, &mut opened) {
                    Ok(true) => {}
                    Ok(false) => return,
                    Err(refusal) => {
                        flows.note(Err(refusal));
                        let pause = settings.herdr.call_timeout.0;
                        std::thread::sleep(Duration::from_millis(pause as u64));
                    }
                }
            }
        });
    }

    fn reopen(&self, of: &Taken, mut parts: Vec<Part>) -> Result<FlowId, Refusal> {
        let current = of.row.running()?;
        let cut = match current.activity {
            Activity::Working | Activity::Mended | Activity::Waiting => true,
            Activity::Resting => !of.row.pending.0.is_empty(),
            Activity::Left => false,
        };
        self.close(current)?;
        let mut again = match self.open(&of.row, Some(current)) {
            Ok((again, _)) => again,
            Err(refusal) => {
                if let Refusal::Down(_) | Refusal::Herdr(_) = refusal {
                    self.end(of)?;
                }
                return Err(refusal);
            }
        };
        if cut {
            again.activity = Activity::Mended;
            parts.insert(0, Part::GoOn(self.settings()?.go_on));
        }
        if matches!(
            again.handover_state,
            HandoverState::Asked
                | HandoverState::AskAgain
                | HandoverState::AskedAtSize
                | HandoverState::AskAgainAtSize
        ) {
            again.handover_state = HandoverState::Unasked;
            again.before_ask = BeforeAsk(0);
        }
        let row = self.change(&of.row.permaflow_id, |row| {
            row.current_option = Some(again.clone());
            row.clone()
        })?;
        if current.activity == Activity::Left {
            self.attend(&again.flow_id);
        }
        if !parts.is_empty() && !self.prompt(&row, parts, Reaching::Sending)? {
            return Err(Refusal::Down(row.address()?.clone()));
        }
        Ok(again.flow_id)
    }
}

trait Outlasting {
    /// Waits until the running flow's harness is there no more, and opens it
    /// again where it fell: false where there is nothing more to attend. A
    /// flow that falls once more, at once or before its turn is over, is
    /// recorded as ended.
    fn outlast(&self, flow: &FlowId, opened: &mut Option<Instant>) -> Result<bool, Refusal>;
}

impl Outlasting for Flows {
    fn outlast(&self, flow: &FlowId, opened: &mut Option<Instant>) -> Result<bool, Refusal> {
        let herdr = self.settings()?.herdr;
        let start = Duration::from_millis(herdr.start_timeout.0 as u64);
        let running = |row: &Permaflow| {
            let current = row.current_option.clone();
            current.filter(|now| now.flow_id == *flow && now.activity != Activity::Left)
        };
        let row = match self.row(By::Flow(flow)) {
            Ok(row) => row,
            Err(Refusal::UnknownFlow(_)) => return Ok(false),
            Err(refusal) => return Err(refusal),
        };
        let find = |row: &Permaflow| {
            row.draining
                .0
                .iter()
                .find(|old| old.flow_id == *flow)
                .cloned()
        };
        let Some(before) = running(&row).or_else(|| find(&row)) else {
            return Ok(false);
        };
        let pane_id = before.pane_id.clone();
        self.made(Emission::Attend(Attend { herdr, pane_id }))?;
        let taken = self.taken(By::Permaflow(&row.permaflow_id))?;
        if let Some(old) = find(&taken.row) {
            self.finish(&taken, &old)?;
            return Ok(false);
        }
        let Some(now) = running(&taken.row) else {
            return Ok(false);
        };
        if now.pane_id == before.pane_id {
            let fell =
                |opened: Instant| now.activity == Activity::Mended || opened.elapsed() < start;
            if opened.is_some_and(fell) {
                self.end(&taken)?;
                return Ok(false);
            }
            self.reopen(&taken, Vec::new())?;
        }
        *opened = Some(Instant::now());
        Ok(true)
    }
}
