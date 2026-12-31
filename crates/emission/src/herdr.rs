//! The way into a harness by its pane in Herdr, each step a request on the
//! socket of its session. The words here are Herdr's own: its methods, their
//! parameters, and what it answers.

use std::fs::{read_link, read_to_string};
use std::io::{BufRead, BufReader, Write};
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::process::Command;
use std::thread::sleep;
use std::time::{Duration, Instant};

use nexus::Unobserved;
use rustix::fs::{FlockOperation, Mode, OFlags, flock, open};
use rustix::io::ioctl_fionread;
use rustix::termios::{
    LocalModes, OptionalActions, SpecialCodeIndex, Termios, tcgetattr, tcsetattr,
};
use serde_json::{Value, from_str, json};
use signal_flow::{FlowId, PaneId, Refusal};
use translator::Worded;

use crate::emit::Harnessing;
use crate::harness::Starting;
use crate::link::Linking;
use crate::session::Beginning;
use crate::tuning::{
    Herdr, Holding, HookProgram, Interrupting, Keys, Pane_Data, Repeated_Data, Sign, Tuning,
};
use crate::{Close, Ending, Open, Opened, Prompt, Put, Reaching, Seat, Still};

/// What it says of a harness the living is asked something in, or has a menu
/// open in.
const BLOCKED: &str = "agent_blocked";

/// What is said here of one whose harness reads no keys: he writes his line in
/// his own editor. No key is pressed there.
const LENT: &str = "pane_lent";

/// What is said here of one whose harness has something that waits, where the keys
/// that the message needs would take that.
const TAKEN: &str = "pane_taken";

/// What it says of a pane where only the shell is left.
const GONE: &str = "agent_not_running";

/// A paste, as a terminal sends it, and Enter.
const PASTE: [&str; 2] = ["\u{1b}[200~", "\u{1b}[201~\r"];

/// A harness reached in its pane, by these keys.
pub struct Paned<'tuning> {
    pub tuning: &'tuning Tuning,
    pub keys: &'tuning Pane_Data,
}

impl Harnessing for Paned<'_> {
    /// The pane's shell shows its prompt before the harness is started: a line
    /// typed before that is cut at 4,095 characters.
    fn open(&self, open: &Open) -> Result<Opened, Refusal> {
        let tuning = self.tuning;
        let herdr = &tuning.herdr;
        let (session, nowhere) = (&open.session_id, PaneId(String::new()));
        let (flow, said) = match &open.current_option {
            Some(current) => (current.flow_id.clone(), &current.pane_id),
            None => (session.flow(), &nowhere),
        };
        let start = open.start(tuning, &flow, session)?;
        self.shut(&flow, said)?;
        tuning
            .directory
            .keep(&flow, &open.system_text)
            .map_err(|error| Refusal::Unmade(error.to_string()))?;
        let workspace = json!({
            "cwd": open.root_option.as_ref().unwrap_or(&tuning.root).0,
            "label": open.address.word(),
            "env": start.variables,
        });
        let agent = json!({
            "name": flow.agent(),
            "kind": open.target.word().to_lowercase(),
            "args": start.arguments,
        });
        let pane_id = herdr.pane(workspace)?;
        let placed = tuning.directory.place(&flow, &pane_id);
        placed
            .map_err(|error| Refusal::Unmade(error.to_string()))
            .and_then(|()| Ok(herdr.start(&pane_id, agent)?))
            .inspect_err(|_| {
                let _ = herdr.close(&pane_id);
            })?;
        Ok(Opened {
            flow_id: flow,
            session_id: session.clone(),
            pane_id,
        })
    }

    fn prompt(&self, prompt: &Prompt, text: String) -> Result<Put, Refusal> {
        let (herdr, seat) = (&self.tuning.herdr, &prompt.seat);
        let (flow, pane) = (&seat.flow_id, self.pane(&seat.flow_id, &seat.pane_id));
        let free = herdr.free(flow);
        let menu = free.as_ref().is_err_and(|said| said.is(BLOCKED));
        let (cut, is_ahead) = match &self.keys.interrupting {
            Interrupting::Ahead(cut) => (cut, true),
            Interrupting::Within(cut) | Interrupting::Repeated(Repeated_Data { keys: cut, .. }) => {
                (cut, false)
            }
        };
        let ready = match prompt.reaching {
            Reaching::Interrupting if free.is_ok() && !is_ahead => Ok(cut.typed()),
            Reaching::Interrupting if free.is_ok() || menu => herdr.stop(flow, &pane, &cut.typed()),
            _ => free,
        };
        let told = ready.and_then(|within| {
            let tell = || self.tell(&pane, &within, &text);
            if within.is_empty() {
                return tell();
            }
            match tell() {
                Err(said) if said.is(TAKEN) => {
                    self.stop_waiting(&pane)?;
                    tell()
                }
                told => {
                    let _ = self.stop_waiting(&pane);
                    told
                }
            }
        });
        match told {
            Ok(()) => Ok(Put::Submitted),
            Err(said) if said.gone() => Ok(Put::Gone),
            Err(said) if [BLOCKED, LENT, TAKEN].iter().any(|code| said.is(code)) => {
                Ok(Put::Blocked)
            }
            Err(said) => Err(said.into()),
        }
    }

    /// It rests once it is idle and has been so for a while: Herdr sees the end
    /// of a turn some moments before that of a harness which was killed, and
    /// the beginning of one some moments after it. Of his editor it sees
    /// nothing, and of a turn no more while that is open, nor for a moment
    /// after.
    fn rest(&self, seat: &Seat) -> Result<Still, Refusal> {
        let (herdr, flow) = (&self.tuning.herdr, &seat.flow_id);
        let still = herdr.stillness.0;
        // A terminal that a translator which ended had kept is let go by this,
        // also where the turn goes on.
        let _ = herdr.free(flow);
        loop {
            let idle = json!({ "target": flow.agent(), "until": ["idle", "done"] });
            let stirs = json!({
                "target": flow.agent(),
                "until": ["working", "blocked", "unknown"],
                "timeout_ms": still,
            });
            let free = || herdr.free(flow).is_ok();
            let mut was_free = false;
            let ended = herdr.waited("agent.wait", idle, i64::MAX).and_then(|_| {
                was_free = free();
                herdr.waited("agent.wait", stirs, still)
            });
            match ended {
                Ok(_) => {}
                Err(said) if said.is("timeout") => {
                    if was_free && free() {
                        return Ok(Still::Resting);
                    }
                }
                Err(said) if said.gone() => return Ok(Still::Gone),
                Err(said) => return Err(said.into()),
            }
        }
    }

    fn close(&self, close: &Close) -> Result<(), Refusal> {
        let seat = &close.seat;
        self.shut(&seat.flow_id, &seat.pane_id)?;
        if close.ending == Ending::Held {
            return Ok(());
        }
        let mut words = self.keys.over.0.iter().map(|word| &word.0);
        if let Some(program) = words.next() {
            let mut program = Command::new(program);
            let done = program.args(words).arg(&seat.session_id.0).status();
            if !done.is_ok_and(|done| done.success()) {
                eprintln!("{} is over, and {program:?} is not done", seat.flow_id.0);
            }
        }
        Ok(())
    }
}

trait Told {
    /// Types a message in a pane, with these keys next to those before it.
    fn tell(&self, pane: &PaneId, within: &str, text: &str) -> Result<(), Said>;

    /// Types this in a terminal that is kept, all of it given at once.
    fn give(&self, pane: &PaneId, holding: &Holding, parts: &[&str]) -> Result<(), Said>;

    /// Puts his line away where a long paste is in it, and gives the keys that make
    /// one line then of that and what is set aside; or else those that Gather.
    fn join(&self, pane: &PaneId, holding: &Holding, terminal: &Terminal) -> Result<String, Said>;

    /// Interrupts the harness where something waits in it: that is what it begins on
    /// then. It may have begun on what waited there before, and the message waits
    /// behind that; while the hook of a prompt runs, all of it would be put into his
    /// line. That stays as it is.
    fn stop_waiting(&self, pane: &PaneId) -> Result<(), Said>;
}

impl Told for Paned<'_> {
    fn tell(&self, pane: &PaneId, within: &str, text: &str) -> Result<(), Said> {
        let (herdr, keys, [open, enter]) = (&self.tuning.herdr, self.keys, PASTE);
        let (before, after) = (keys.before.0.typed(), keys.after.0.typed());
        let (before, after) = (format!("{before}{within}{open}"), format!("{enter}{after}"));
        let Some(holding) = &keys.holding_option else {
            return herdr.write(pane, &format!("{before}{text}{after}"));
        };
        let terminal = herdr.reads(&pane.0)?;
        // The key of his editor lends the terminal only some moments later: so
        // it is kept as the harness has nothing of his in hand. And one that is
        // interrupted while the hook of a prompt runs puts that prompt back into
        // his line.
        let hook = &self.tuning.hooking.hook_program;
        let is_ready =
            || terminal.settles(holding.lasts()) && (within.is_empty() || !terminal.is_in(hook));
        let (mut gather, kept) = loop {
            let gather = holding.gathers(herdr, pane, &terminal)?;
            if !is_ready() {
                continue;
            }
            let kept = terminal.keep()?;
            if is_ready() {
                break (gather, kept);
            }
            holding.dams(herdr, pane, &terminal)?;
        };
        if !gather.is_empty() {
            gather = self.join(pane, holding, &terminal).or_else(|said| {
                holding.dams(herdr, pane, &terminal)?;
                Err(said)
            })?;
            self.give(pane, holding, &[&gather])?;
        }
        let his = holding.sees(herdr, pane, &terminal)?;
        let his = holding.edge.0.within(&his) + &herdr.styled(pane)?;
        let stay = holding.stays.0.iter().find(|stay| stay.sign.is_in(&his));
        self.give(pane, holding, &[&before, text, &after])?;
        // It is told by now, whatever else becomes of the pane.
        if let Ok(true) = holding.waits(herdr, pane, &kept, stay.is_some()) {
            let mut back = holding.gathers(herdr, pane, kept.0).unwrap_or_default();
            if back.is_empty() {
                back = stay.map(|stay| stay.back.0.typed()).unwrap_or_default();
            }
            let _ = self.give(pane, holding, &[&back]);
            let _ = holding.waits(herdr, pane, &kept, false);
        }
        drop(kept);
        let gather = holding.gathers(herdr, pane, &terminal);
        let _ = gather.and_then(|gather| herdr.write(pane, &gather));
        Ok(())
    }

    fn give(&self, pane: &PaneId, holding: &Holding, parts: &[&str]) -> Result<(), Said> {
        let torn = holding.torn.0.typed();
        let parts = [SPARE, &torn].into_iter().chain(parts.iter().copied());
        let parts: String = parts.map(Parted::parted).collect();
        self.tuning.herdr.write(pane, &parts)
    }

    fn join(&self, pane: &PaneId, holding: &Holding, terminal: &Terminal) -> Result<String, Said> {
        let (herdr, pasted) = (&self.tuning.herdr, &holding.pasted);
        let his = holding.edge.0.within(&herdr.window(pane)?);
        if !pasted.names.0.iter().any(|name| name.is_in(&his)) {
            return Ok(holding.gather.0.typed());
        }
        if self.keys.interrupting.waits_in(&herdr.styled(pane)?) {
            return Err(TAKEN.said("something waits in the harness"));
        }
        self.give(pane, holding, &[&pasted.away.0.typed()])?;
        for _ in 0..holding.longest.0 {
            if holding.edge.0.within(&holding.sees(herdr, pane, terminal)?) != his {
                return Ok(pasted.join.0.typed());
            }
        }
        Ok(holding.gather.0.typed())
    }

    fn stop_waiting(&self, pane: &PaneId) -> Result<(), Said> {
        let (herdr, interrupting) = (&self.tuning.herdr, &self.keys.interrupting);
        let (Interrupting::Repeated(repeated), Some(holding)) =
            (interrupting, &self.keys.holding_option)
        else {
            return Ok(());
        };
        let terminal = herdr.reads(&pane.0)?;
        let hook = &self.tuning.hooking.hook_program;
        let waits = || holding.shows(herdr, pane, &terminal, &repeated.sign);
        if waits()? {
            terminal.passes(hook, holding.lasts_at_most());
            if waits()? {
                herdr.write(pane, &repeated.keys.typed())?;
                terminal.passes(hook, holding.lasts_at_most());
            }
        }
        Ok(())
    }
}

trait Signed {
    fn is_in(&self, window: &str) -> bool;

    /// What a window has between the last two of it, and in the row of the last.
    fn within(&self, window: &str) -> String;
}

impl Signed for Sign {
    fn is_in(&self, window: &str) -> bool {
        window.contains(&self.0.typed())
    }

    fn within(&self, window: &str) -> String {
        let edge = self.0.typed();
        let mut parts = window.rsplit(&edge);
        let row = parts.next().and_then(|last| last.lines().next());
        let within = parts.next().unwrap_or_default();
        format!("{within}{}", row.unwrap_or_default())
    }
}

trait Waited {
    /// This window, with its colours, shows that something waits in the harness.
    fn waits_in(&self, styled: &str) -> bool;
}

impl Waited for Interrupting {
    fn waits_in(&self, styled: &str) -> bool {
        matches!(self, Self::Repeated(repeated) if repeated.sign.is_in(styled))
    }
}

/// What ends a part of a line, in a terminal that gives whole lines: it is not
/// given itself. No key of a keyboard sends it to a harness, nor is it one that
/// a terminal acts on by itself.
const PART: u8 = 0x1d;

/// The bytes of one line that such a terminal takes: what comes after them is
/// lost.
const FULL: u64 = 4095;

/// A paste of his that comes before the message can fill the terminal: then this
/// is lost, and the keys behind it, which come always, take away what is there of
/// the paste. Else they take away this.
const SPARE: &str = " ";

/// The letters of a part, of which each may have four bytes.
const LETTERS: usize = 1000;

/// A key that is one of several letters begins with this, and has fewer than so
/// many: a part does not end within it.
const ESCAPE: char = '\u{1b}';
const KEY: usize = 16;

/// What there has to be before one that is dammed gives anything: then all of
/// it, and nothing is lost.
const DAM: u8 = 255;

trait Parted {
    /// What such a terminal gives as this text, without what would end a part
    /// itself. After the end of a line there is nothing left to end: that would
    /// be the end of all that is typed.
    fn parted(self) -> String;
}

impl Parted for &str {
    fn parted(self) -> String {
        let part = char::from(PART);
        let end = |parted: &mut String| {
            if !parted.is_empty() && !parted.ends_with('\n') {
                parted.push(part);
            }
        };
        let (mut parted, mut room) = (String::new(), LETTERS);
        for letter in self.chars().filter(|letter| *letter != part) {
            if room == 0 || letter == ESCAPE && room < KEY {
                end(&mut parted);
                room = LETTERS;
            }
            parted.push(letter);
            room -= 1;
        }
        end(&mut parted);
        parted
    }
}

/// The terminal of a harness, and the process that reads it.
struct Terminal {
    file: OwnedFd,
    harness: u64,
}

/// For as long as what is typed in a terminal is kept in it: the harness is
/// given only what is parted, and once it has that, the terminal is dammed. All
/// else it reads afterwards, each key as it was pressed. The terminal is locked
/// as long: where one is kept and not locked, a translator ended in the midst.
struct Kept<'terminal>(&'terminal Terminal);

trait Keeping {
    /// How it is, while the harness reads its keys.
    fn modes(&self) -> Result<Termios, Said>;

    fn keep(&self) -> Result<Kept<'_>, Said>;

    /// Dams it: true, where it was full.
    fn dam(&self) -> Result<bool, Said>;

    /// Whether the harness has read all that it is given, and done with it: it
    /// sleeps. One that waits for a processor does not.
    fn is_done(&self) -> bool;

    /// Waits so long at most until it is done: to be kept wakes it for a moment.
    fn settles(&self, lasts: Duration) -> bool;

    /// Whether the harness runs this program.
    fn is_in(&self, hook: &HookProgram) -> bool;

    /// Waits so long at most until it runs this program, and then until it does no
    /// more.
    fn passes(&self, hook: &HookProgram, lasts: Duration);
}

impl Keeping for Terminal {
    fn modes(&self) -> Result<Termios, Said> {
        let gone = |_| GONE.said("the harness is gone");
        let modes = tcgetattr(&self.file).map_err(gone)?;
        match modes.is_lined() && !modes.is_kept() {
            true => Err(LENT.said("the harness reads no keys")),
            false => Ok(modes),
        }
    }

    fn keep(&self) -> Result<Kept<'_>, Said> {
        let gone = |_| GONE.said("the harness is gone");
        flock(&self.file, FlockOperation::LockExclusive).map_err(gone)?;
        let mut modes = self.modes()?;
        modes.local_modes |= LocalModes::ICANON;
        for index in [
            SpecialCodeIndex::VERASE,
            SpecialCodeIndex::VKILL,
            SpecialCodeIndex::VEOL,
            SpecialCodeIndex::VEOL2,
        ] {
            modes.special_codes[index] = 0;
        }
        modes.special_codes[SpecialCodeIndex::VEOF] = PART;
        tcsetattr(&self.file, OptionalActions::Now, &modes).map_err(gone)?;
        Ok(Kept(self))
    }

    fn dam(&self) -> Result<bool, Said> {
        let gone = |_| GONE.said("the harness is gone");
        let mut modes = self.modes()?;
        modes.local_modes -= LocalModes::ICANON;
        modes.special_codes[SpecialCodeIndex::VMIN] = DAM;
        tcsetattr(&self.file, OptionalActions::Now, &modes).map_err(gone)?;
        Ok(ioctl_fionread(&self.file).is_ok_and(|left| left >= FULL))
    }

    fn is_done(&self) -> bool {
        let state = read_to_string(format!("/proc/{}/stat", self.harness));
        let sleeps = |state: String| state.contains(") S ");
        let least = self
            .modes()
            .map_or(1, |modes| modes.special_codes[SpecialCodeIndex::VMIN]);
        ioctl_fionread(&self.file).is_ok_and(|left| left < u64::from(least))
            && state.map_or(true, sleeps)
    }

    fn settles(&self, lasts: Duration) -> bool {
        let told = Instant::now();
        while told.elapsed() < lasts {
            if self.is_done() {
                return true;
            }
        }
        false
    }

    fn is_in(&self, hook: &HookProgram) -> bool {
        let children = format!("/proc/{0}/task/{0}/children", self.harness);
        let children = read_to_string(children).unwrap_or_default();
        children.split_whitespace().any(|child| {
            let words = read_to_string(format!("/proc/{child}/cmdline"));
            let begins = |words: String| words.split('\0').any(|word| word.starts_with(&hook.0));
            words.is_ok_and(begins)
        })
    }

    fn passes(&self, hook: &HookProgram, lasts: Duration) {
        let told = Instant::now();
        while told.elapsed() < lasts && !self.is_in(hook) {}
        while self.is_in(hook) {}
    }
}

impl Drop for Kept<'_> {
    fn drop(&mut self) {
        let file = &self.0.file;
        if let Ok(mut modes) = tcgetattr(file)
            && modes.is_kept()
        {
            modes.local_modes -= LocalModes::ICANON;
            modes.special_codes[SpecialCodeIndex::VMIN] = 1;
            let _ = tcsetattr(file, OptionalActions::Now, &modes);
        }
    }
}

trait Moded {
    /// It gives whole lines: his editor has it, or another program, or it is
    /// kept.
    fn is_lined(&self) -> bool;

    /// It is kept, or dammed.
    fn is_kept(&self) -> bool;
}

impl Moded for Termios {
    fn is_lined(&self) -> bool {
        self.local_modes.contains(LocalModes::ICANON)
    }

    fn is_kept(&self) -> bool {
        match self.is_lined() {
            true => self.special_codes[SpecialCodeIndex::VEOF] == PART,
            false => self.special_codes[SpecialCodeIndex::VMIN] == DAM,
        }
    }
}

trait Held {
    /// How long a look lasts.
    fn lasts(&self) -> Duration;

    /// How long the Most of them last.
    fn lasts_at_most(&self) -> Duration;

    /// Whether the window, with its colours, shows this at so many Times on end.
    fn shows(
        &self,
        herdr: &Herdr,
        pane: &PaneId,
        terminal: &Terminal,
        sign: &Sign,
    ) -> Result<bool, Said>;

    /// What the window shows, at the next look at which its harness is done with
    /// what it was given.
    fn sees(&self, herdr: &Herdr, pane: &PaneId, terminal: &Terminal) -> Result<String, Said>;

    /// Whether the pane shows the Sign, at the next look at which its harness is
    /// done with what it was given.
    fn is_aside(&self, herdr: &Herdr, pane: &PaneId, terminal: &Terminal) -> Result<bool, Said>;

    /// The keys that gather what is set aside, where something is.
    fn gathers(&self, herdr: &Herdr, pane: &PaneId, terminal: &Terminal) -> Result<String, Said>;

    /// Waits until what was set aside is back, or no longer: so where something of
    /// his is in his line ahead of that, which is not brought back then. Then the
    /// terminal is dammed: not before, for what he pastes would come in ahead. For
    /// what stays aside it waits until the message is taken: it says whether that
    /// is so, and dams nothing then.
    fn waits(&self, herdr: &Herdr, pane: &PaneId, kept: &Kept, stays: bool) -> Result<bool, Said>;

    /// Dams the terminal. A paste of his that was cut until then is taken away.
    fn dams(&self, herdr: &Herdr, pane: &PaneId, terminal: &Terminal) -> Result<(), Said>;
}

impl Held for Holding {
    fn lasts(&self) -> Duration {
        Duration::from_millis(self.look.0.unsigned_abs())
    }

    fn lasts_at_most(&self) -> Duration {
        Duration::from_millis((self.look.0 * self.most.0).unsigned_abs())
    }

    fn shows(
        &self,
        herdr: &Herdr,
        pane: &PaneId,
        terminal: &Terminal,
        sign: &Sign,
    ) -> Result<bool, Said> {
        for _ in 0..self.times.0 {
            self.sees(herdr, pane, terminal)?;
            if !sign.is_in(&herdr.styled(pane)?) {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn sees(&self, herdr: &Herdr, pane: &PaneId, terminal: &Terminal) -> Result<String, Said> {
        loop {
            sleep(self.lasts());
            if terminal.is_done() {
                return herdr.window(pane);
            }
        }
    }

    fn is_aside(&self, herdr: &Herdr, pane: &PaneId, terminal: &Terminal) -> Result<bool, Said> {
        Ok(self.sign.is_in(&self.sees(herdr, pane, terminal)?))
    }

    fn gathers(&self, herdr: &Herdr, pane: &PaneId, terminal: &Terminal) -> Result<String, Said> {
        for _ in 0..self.times.0 {
            if self.is_aside(herdr, pane, terminal)? {
                return Ok(self.gather.0.typed());
            }
        }
        Ok(String::new())
    }

    fn waits(&self, herdr: &Herdr, pane: &PaneId, kept: &Kept, stays: bool) -> Result<bool, Said> {
        let most = if stays { &self.longest.0 } else { &self.most.0 };
        let (mut left, mut was_aside, mut back, mut taken) = (*most, false, 0, 0);
        let (mut is_dammed, mut was_empty) = (false, false);
        while left > 0 && back < self.times.0 {
            let is_aside = self.is_aside(herdr, pane, kept.0)?;
            let is_empty = (is_aside || stays) && self.empty.0.is_in(&herdr.styled(pane)?);
            taken = if stays && is_empty { taken + 1 } else { 0 };
            if taken == self.times.0 {
                return Ok(true);
            }
            if is_aside && was_empty && !is_empty {
                left = 1;
            }
            was_empty |= is_empty;
            if !is_dammed && (!is_aside && !stays || left == 1) {
                is_dammed = true;
                self.dams(herdr, pane, kept.0)?;
            }
            left = if is_aside && !was_aside {
                self.longest.0
            } else {
                left - 1
            };
            was_aside |= is_aside;
            back = if was_aside && !is_aside { back + 1 } else { 0 };
        }
        Ok(false)
    }

    fn dams(&self, herdr: &Herdr, pane: &PaneId, terminal: &Terminal) -> Result<(), Said> {
        match terminal.dam()? {
            true => herdr.write(pane, &self.torn.0.typed()),
            false => Ok(()),
        }
    }
}

trait Shutting {
    /// The pane that is kept for a flow, or else the one it is said to be in.
    fn pane(&self, flow: &FlowId, said: &PaneId) -> PaneId;

    /// Closes the pane of this flow, if any, and takes away what it had.
    fn shut(&self, flow: &FlowId, said: &PaneId) -> Result<(), Refusal>;
}

impl Shutting for Paned<'_> {
    fn pane(&self, flow: &FlowId, said: &PaneId) -> PaneId {
        let kept = self.tuning.directory.pane(flow);
        kept.unwrap_or_else(|| said.clone())
    }

    fn shut(&self, flow: &FlowId, said: &PaneId) -> Result<(), Refusal> {
        let pane = self.pane(flow, said);
        if !pane.0.is_empty() {
            self.tuning.herdr.close(&pane)?;
        }
        self.tuning.directory.clear(flow);
        Ok(())
    }
}

/// The name Herdr has for a flow's harness, as long as that is there.
trait Named {
    fn agent(&self) -> String;
}

impl Named for FlowId {
    fn agent(&self) -> String {
        format!("flow-{}", self.0)
    }
}

/// What is written in the tuning as the inside of a JSON string: what a terminal
/// sends for these keys, or a window shows.
trait Typed {
    fn typed(&self) -> String;
}

impl Typed for str {
    fn typed(&self) -> String {
        from_str(&format!("\"{self}\"")).unwrap_or_else(|_| self.to_owned())
    }
}

impl Typed for Keys {
    fn typed(&self) -> String {
        let times = |times: i64| usize::try_from(times).unwrap_or_default();
        let keys = self.0.iter();
        keys.map(|key| key.pressed.0.typed().repeat(times(key.times.0)))
            .collect()
    }
}

/// What Herdr says where it does not do what it is asked.
enum Said {
    No { code: String, message: String },
    Unobserved(Unobserved),
}

trait Saying {
    /// The same, said here.
    fn said(&self, message: &str) -> Said;
}

impl Saying for str {
    fn said(&self, message: &str) -> Said {
        Said::No {
            code: self.to_owned(),
            message: message.to_owned(),
        }
    }
}

trait Judged {
    fn is(&self, code: &str) -> bool;

    /// There is no such harness, or no such pane.
    fn gone(&self) -> bool;
}

impl Judged for Said {
    fn is(&self, code: &str) -> bool {
        matches!(self, Self::No { code: said, .. } if said == code)
    }

    fn gone(&self) -> bool {
        [GONE, "agent_not_found", "pane_not_found"]
            .iter()
            .any(|code| self.is(code))
    }
}

impl From<Said> for Refusal {
    fn from(said: Said) -> Self {
        match said {
            Said::No { message, .. } => Self::Herdr(message),
            Said::Unobserved(unobserved) => Self::Unobserved(unobserved),
        }
    }
}

/// One request: a line of JSON, answered with a line.
trait Calling {
    fn call(&self, method: &str, given: Value) -> Result<Value, Said>;

    /// It may take this many milliseconds past those of every call.
    fn waited(&self, method: &str, given: Value, further: i64) -> Result<Value, Said>;

    /// The pane of a new workspace.
    fn pane(&self, workspace: Value) -> Result<PaneId, Said>;

    /// Starts this agent in that pane, and waits until it is up.
    fn start(&self, pane: &PaneId, agent: Value) -> Result<(), Said>;

    /// Types this in a pane, as one write: nothing else comes between.
    fn write(&self, pane: &PaneId, text: &str) -> Result<(), Said>;

    /// What a pane's window shows.
    fn window(&self, pane: &PaneId) -> Result<String, Said>;

    /// The last lines of a pane, with their colours.
    fn styled(&self, pane: &PaneId) -> Result<String, Said>;

    /// What is read of a pane so.
    fn shown(&self, read: Value) -> Result<String, Said>;

    /// Presses what interrupts a harness until it rests, or closes the menu
    /// that is open in it.
    fn stop(&self, flow: &FlowId, pane: &PaneId, cut: &str) -> Result<String, Said>;

    /// Whether a prompt can be typed there: then with no keys more.
    fn free(&self, flow: &FlowId) -> Result<String, Said>;

    /// Whether the harness of this pane is there, and reads its keys: gives its
    /// terminal.
    fn reads(&self, pane: &str) -> Result<Terminal, Said>;

    /// Closes a pane, where it is still there.
    fn close(&self, pane: &PaneId) -> Result<(), Said>;
}

impl Calling for Herdr {
    fn call(&self, method: &str, given: Value) -> Result<Value, Said> {
        self.waited(method, given, 0)
    }

    fn waited(&self, method: &str, given: Value, further: i64) -> Result<Value, Said> {
        let mut stream = UnixStream::connect(&self.socket_path.0)
            .map_err(|_| Said::Unobserved(Unobserved::Unsubmitted))?;
        let request = json!({ "id": "flow", "method": method, "params": given });
        let within = self.call_timeout.0.saturating_add(further);
        let within = Duration::from_millis(within.unsigned_abs());
        let mut said = String::new();
        let answered = stream
            .set_read_timeout(Some(within))
            .and_then(|()| stream.write_all(format!("{request}\n").as_bytes()))
            .and_then(|()| BufReader::new(stream).read_line(&mut said));
        let answer = answered.ok().and_then(|_| from_str::<Value>(&said).ok());
        let mut answer = answer.ok_or(Said::Unobserved(Unobserved::Unanswered))?;
        let Some(error) = answer.get("error") else {
            return Ok(answer["result"].take());
        };
        let word = |name: &str| error[name].as_str().unwrap_or_default().to_owned();
        Err(Said::No {
            code: word("code"),
            message: word("message"),
        })
    }

    fn pane(&self, workspace: Value) -> Result<PaneId, Said> {
        let made = self.call("workspace.create", workspace)?;
        let pane = made["root_pane"]["pane_id"].as_str();
        Ok(PaneId(pane.unwrap_or_default().to_owned()))
    }

    fn start(&self, pane: &PaneId, mut agent: Value) -> Result<(), Said> {
        let wait = self.start_timeout.0;
        let shown = json!({
            "pane_id": pane.0,
            "source": "visible",
            "match": { "type": "regex", "value": r"\S" },
            "timeout_ms": wait,
        });
        agent["pane_id"] = json!(pane.0);
        agent["timeout_ms"] = wait.into();
        let up = json!({ "target": pane.0, "timeout_ms": wait });
        self.waited("pane.wait_for_output", shown, wait)
            .and_then(|_| self.waited("agent.start", agent, wait))
            .and_then(|_| self.waited("agent.wait", up, wait))
            .map(drop)
    }

    fn write(&self, pane: &PaneId, text: &str) -> Result<(), Said> {
        if text.is_empty() {
            return Ok(());
        }
        let text = json!({ "pane_id": pane.0, "text": text });
        self.call("pane.send_text", text).map(drop)
    }

    fn window(&self, pane: &PaneId) -> Result<String, Said> {
        self.shown(json!({ "pane_id": pane.0, "source": "detection" }))
    }

    fn styled(&self, pane: &PaneId) -> Result<String, Said> {
        self.shown(json!({ "pane_id": pane.0, "source": "recent", "format": "ansi" }))
    }

    fn shown(&self, read: Value) -> Result<String, Said> {
        let shown = self.call("pane.read", read)?;
        let shown = shown["read"]["text"].as_str().unwrap_or_default();
        Ok(shown.to_owned())
    }

    fn stop(&self, flow: &FlowId, pane: &PaneId, cut: &str) -> Result<String, Said> {
        let rests = json!({
            "target": flow.agent(),
            "until": ["idle", "done"],
            "timeout_ms": self.stillness.0,
        });
        loop {
            self.write(pane, cut)?;
            match self.waited("agent.wait", rests.clone(), self.stillness.0) {
                Err(said) if said.is("timeout") => drop(self.free(flow)?),
                other => return other.and_then(|_| self.free(flow)),
            }
        }
    }

    fn free(&self, flow: &FlowId) -> Result<String, Said> {
        let there = self.call("agent.get", json!({ "target": flow.agent() }))?;
        let agent = &there["agent"];
        self.reads(agent["pane_id"].as_str().unwrap_or_default())?;
        if agent["agent_status"] == "blocked" {
            return Err(BLOCKED.said("the harness is blocked"));
        }
        Ok(String::new())
    }

    /// While it does not, its terminal gives whole lines, or another program
    /// reads that too. Where it is gone, only the shell is left.
    fn reads(&self, pane: &str) -> Result<Terminal, Said> {
        let there = self.call("pane.process_info", json!({ "pane_id": pane }))?;
        let there = &there["process_info"];
        let (harness, shell) = (&there["foreground_process_group_id"], &there["shell_pid"]);
        if harness == shell {
            return Err(GONE.said("the harness is gone"));
        }
        let terminal = |process: &Value| format!("/proc/{process}/fd/0");
        let own = read_link(terminal(harness)).ok();
        let others = there["foreground_processes"].as_array().into_iter();
        let mut others = others.flatten().map(|process| &process["pid"]);
        let is_shared = own.is_some()
            && others.any(|other| other != harness && read_link(terminal(other)).ok() == own);
        let flags = OFlags::RDONLY | OFlags::NOCTTY | OFlags::CLOEXEC;
        let gone = |_| GONE.said("the harness is gone");
        let file = open(terminal(harness), flags, Mode::empty()).map_err(gone)?;
        let harness = harness.as_u64().unwrap_or_default();
        let terminal = Terminal { file, harness };
        if is_shared {
            return Err(LENT.said("the harness reads no keys"));
        }
        let is_left = terminal.modes()?.is_kept()
            && flock(&terminal.file, FlockOperation::NonBlockingLockExclusive).is_ok();
        if is_left {
            drop(Kept(&terminal));
        }
        Ok(terminal)
    }

    fn close(&self, pane: &PaneId) -> Result<(), Said> {
        match self.call("pane.close", json!({ "pane_id": pane.0 })) {
            Err(said) if !said.gone() => Err(said),
            _ => Ok(()),
        }
    }
}
