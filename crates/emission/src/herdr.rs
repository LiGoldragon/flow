//! The way into a harness by its pane in Herdr, each step a request on the
//! socket of its session. The words here are Herdr's own: its methods, their
//! parameters, and what it answers.

use std::fs::{read, read_link, read_to_string};
use std::io::{self, BufRead, BufReader, Write};
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::process::Command;
use std::thread::sleep;
use std::time::{Duration, Instant};

use nexus::Unobserved;
use rustix::fs::{FlockOperation, Mode, OFlags, flock, open};
use rustix::io::ioctl_fionread;
use rustix::process::Pid;
use rustix::termios::{
    LocalModes, OptionalActions, SpecialCodeIndex, Termios, tcgetattr, tcsetattr,
};
use serde_json::{Value, from_str, json};
use signal_flow::{FlowId, PaneId, Refusal, SessionId};
use translator::Worded;

use crate::emit::Harnessing;
use crate::harness::Starting;
use crate::life::{Life, Living};
use crate::line::{self, Attaching};
use crate::link::{FLOW_ID, Linking, Place};
use crate::served::{Threading, Threads};
use crate::session::Beginning;
use crate::tuning::{
    Herdr, Holding, HookProgram, Interrupting, Keys, Menu, Pane_Data, Pasted, Repeated_Data,
    Served, Sign, Stay, Tuning,
};
use crate::{Close, Ending, Open, Opened, Prompt, Put, Reaching, Seat, Still, Title};

/// What it says of a harness the living is asked something in, or has a menu
/// open in.
const BLOCKED: &str = "agent_blocked";

/// What is said here of one of which Herdr knows nothing yet: it was started just now,
/// or Herdr reads its rules anew. A menu of his may be open there.
const UNKNOWN: &str = "agent_unknown";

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

/// The letters of a thread's identifier that the title of a window on it shows.
const TITLED: usize = 29;

/// A harness reached in its pane, by these keys.
pub struct Paned<'tuning> {
    pub tuning: &'tuning Tuning,
    pub keys: &'tuning Pane_Data,
}

impl Harnessing for Paned<'_> {
    /// The pane's shell shows its prompt before the harness is started: a line
    /// typed before that is cut at 4,095 characters.
    ///
    /// Where a server holds its thread, that is opened there before, and the pane is a
    /// window on it. The line to the server is there until the window is: a thread that
    /// nobody has open is opened anew by who comes next, without what it was opened with.
    fn open(&self, open: &Open) -> Result<Opened, Refusal> {
        let tuning = self.tuning;
        let herdr = &tuning.herdr;
        let current = open.current_option.as_ref();
        let (flow, said) = match current {
            Some(current) => (current.flow_id.clone(), &current.pane_id),
            None => (open.session_id.flow(), &PaneId(String::new())),
        };
        let mut session = open.session_id.clone();
        let mut start = open.start(tuning, &flow, &session)?;
        let served = self.keys.served_option.as_ref();
        let mut threads = served.map(Attaching::attached).transpose()?;
        let label = open.address.word();
        let is_shut = self.shut(&flow, said, &session, &label)?;
        let unmade = |error: io::Error| Refusal::Unmade(error.to_string());
        let directory = &tuning.directory;
        directory.keep(&flow, &open.system_text).map_err(unmade)?;
        let root = &open.root_option.as_ref().unwrap_or(&tuning.root).0;
        if let Some(threads) = &mut threads {
            if current.is_some() {
                threads.stop(&session)?;
                if is_shut {
                    threads.unload(&session)?;
                }
            }
            start.request["cwd"] = json!(root);
            session = threads.open(start.request, &label)?;
            start = open.start(tuning, &flow, &session)?;
        }
        let workspace = json!({ "cwd": root, "label": label, "env": start.variables });
        let agent = json!({
            "name": flow.agent(),
            "kind": open.target.word().to_lowercase(),
            "args": start.arguments,
        });
        let pane_id = herdr.pane(workspace)?;
        let place = Place {
            pane: pane_id.clone(),
            label,
            life: threads
                .as_ref()
                .map_or_else(String::new, |threads| threads.life.clone()),
        };
        let placed = directory.place(&flow, &place);
        placed
            .map_err(unmade)
            .and_then(|()| Ok(herdr.start(&pane_id, agent)?))
            .and_then(|()| match served {
                Some(served) => Ok(herdr.titled(&pane_id, &session, served)?),
                None => Ok(()),
            })
            .inspect_err(|_| {
                let _ = herdr.close(&pane_id);
            })?;
        Ok(Opened {
            flow_id: flow,
            session_id: session,
            pane_id,
        })
    }

    fn prompt(&self, prompt: &Prompt, text: String) -> Result<Put, Refusal> {
        let (herdr, seat) = (&self.tuning.herdr, &prompt.seat);
        if let Some(served) = &self.keys.served_option {
            let life = served.attached()?.life;
            if !self.is_seated(seat, &life)? {
                return Ok(Put::Gone);
            }
        }
        let (flow, pane) = (&seat.flow_id, self.pane(&seat.flow_id, &seat.pane_id));
        let free = match herdr.free(flow) {
            Err(said) if said.is(UNKNOWN) => herdr.knows(flow).and_then(|()| herdr.free(flow)),
            free => free,
        };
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
            Err(said)
                if [BLOCKED, UNKNOWN, LENT, TAKEN]
                    .iter()
                    .any(|code| said.is(code)) =>
            {
                Ok(Put::Blocked)
            }
            Err(said) => Err(said.into()),
        }
    }

    /// It rests once it is idle and has been so for a while: Herdr sees the end
    /// of a turn some moments before that of a harness which was killed, and
    /// the beginning of one some moments after it. Of his editor it sees
    /// nothing, and of a turn no more while that is open, nor for a moment
    /// after. Of a thread that a server holds, that says it itself, whatever the window
    /// shows, for as long as that is there.
    fn rest(&self, seat: &Seat) -> Result<Still, Refusal> {
        let (herdr, flow) = (&self.tuning.herdr, &seat.flow_id);
        let still = herdr.stillness.0;
        // A terminal that a translator which ended had kept is let go by this,
        // also where the turn goes on.
        let _ = herdr.free(flow);
        if let Some(served) = &self.keys.served_option {
            let mut threads = served.attached()?;
            let stillness = Duration::from_millis(still.unsigned_abs());
            if !self.is_of(flow, &threads.life) {
                return Ok(Still::Cut);
            }
            let still = match herdr.life(&self.pane(flow, &seat.pane_id), flow)? {
                Some(window) => threads.rests(&seat.session_id, stillness, &window),
                None => Ok(Still::Gone),
            };
            // Its turn ends with its window, as that of every other harness does.
            let still = still.and_then(|still| match still {
                Still::Gone => threads.stop(&seat.session_id).map(|()| still),
                still => Ok(still),
            });
            return match still {
                Err(line::Said::Lost(_)) => Ok(Still::Gone),
                still => Ok(still?),
            };
        }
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
        let kept = self.tuning.directory.placed(&seat.flow_id);
        let label = kept.map_or_else(String::new, |place| place.label);
        let is_shut = self.shut(&seat.flow_id, &seat.pane_id, &seat.session_id, &label)?;
        if close.ending == Ending::Held {
            return Ok(());
        }
        if let Some(served) = &self.keys.served_option
            && let Ok(mut threads) = served.attach()
        {
            threads.stop(&seat.session_id)?;
            if is_shut {
                threads.unload(&seat.session_id)?;
            }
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

    fn find(&self, seats: &[&Seat]) -> Result<Vec<Seat>, Refusal> {
        let mut found = Vec::new();
        let seated = |seat: &Seat| Seat {
            pane_id: self.pane(&seat.flow_id, &seat.pane_id),
            ..seat.clone()
        };
        if let Some(served) = &self.keys.served_option {
            let Ok(Threads { life, .. }) = served.attach() else {
                return Ok(found);
            };
            for seat in seats {
                if self.is_seated(seat, &life)? {
                    found.push(seated(seat));
                }
            }
            return Ok(found);
        }
        for seat in seats {
            match self.tuning.herdr.free(&seat.flow_id) {
                Err(Said::Unobserved(Unobserved::Unsubmitted)) => {}
                Err(said) if said.gone() => {}
                Err(said @ Said::Unobserved(_)) => return Err(said.into()),
                _ => found.push(seated(seat)),
            }
        }
        Ok(found)
    }

    fn title(&self, title: &Title) -> Result<Put, Refusal> {
        let (seat, directory) = (&title.seat, &self.tuning.directory);
        let Some(mut place) = directory.placed(&seat.flow_id) else {
            return Ok(Put::Gone);
        };
        place.label = title.address.word();
        match self.tuning.herdr.label(&place.pane, &place.label) {
            Err(said) if said.gone() => return Ok(Put::Gone),
            labelled => labelled?,
        }
        let kept = directory.place(&seat.flow_id, &place);
        kept.map_err(|error| Refusal::Unmade(error.to_string()))?;
        let Some(naming) = &self.keys.naming_option else {
            return Ok(Put::Received);
        };
        let order = Prompt {
            seat: seat.clone(),
            reaching: Reaching::Sending,
            part_vector: Vec::new(),
        };
        self.prompt(&order, format!("{}{}", naming.0, place.label))
    }
}

trait Told {
    /// Types a message in a pane, with these keys next to those before it.
    fn tell(&self, pane: &PaneId, within: &str, text: &str) -> Result<(), Said>;

    /// Keeps the terminal, and says whether something is set aside.
    fn keep<'terminal>(
        &self,
        pane: &PaneId,
        holding: &Holding,
        terminal: &'terminal Terminal,
        is_cut: bool,
    ) -> Result<(Kept<'terminal>, bool), Said>;

    /// Types this in a terminal that is kept, all of it given at once, and before it
    /// what he has typed since. A paste of his that is open then is ended, and one
    /// that is cut taken away.
    fn give(
        &self,
        pane: &PaneId,
        holding: &Holding,
        terminal: &Terminal,
        parts: &[&str],
        since: Since,
    ) -> Result<(), Said>;

    /// Puts his line away where a long paste is in it, and gives the keys that make
    /// one line then of that and what is set aside; or else these, which would leave a
    /// paste its name alone.
    fn join(
        &self,
        pane: &PaneId,
        holding: &Holding,
        terminal: &Terminal,
        keys: &Keys,
    ) -> Result<(), Said>;

    /// Brings back what he had in his line, which the harness does not by itself.
    fn brings_back(
        &self,
        pane: &PaneId,
        holding: &Holding,
        terminal: &Terminal,
        stay: Option<&Stay>,
    ) -> Result<(), Said>;

    /// His line, with all that he has typed until then in it: the terminal is dammed,
    /// and nothing more is given before the next keys. One who types on and on has so
    /// many Times.
    fn line(&self, pane: &PaneId, holding: &Holding, terminal: &Terminal) -> Result<String, Said>;

    /// Gives what he has typed since by itself, and dams the terminal again.
    fn lets(&self, holding: &Holding, terminal: &Terminal) -> Result<Left, Said>;

    /// These keys, which interrupt the harness, and those around them that leave it
    /// taking letters where it did: as it does once he has typed nothing for a while,
    /// and that is given with them. He may have ended a prompt, and it waits for the
    /// hook of it, as Keep. One who types on and on has so many Times.
    fn cuts(
        &self,
        pane: &PaneId,
        holding: &Holding,
        terminal: &Terminal,
        cut: &str,
        his: &His,
    ) -> Result<String, Said>;

    /// The same, as it does now.
    fn cuts_now(
        &self,
        pane: &PaneId,
        holding: &Holding,
        terminal: &Terminal,
        cut: &str,
        his: &His,
    ) -> Result<String, Said>;

    /// Whether something is set aside, and a menu over his line hides the sign of it.
    /// The menu is away for that long.
    fn is_aside_under_menu(
        &self,
        pane: &PaneId,
        holding: &Holding,
        terminal: &Terminal,
    ) -> Result<bool, Said>;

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
        let Some(holding) = &keys.holding_option else {
            let message = format!("{before}{within}{open}{text}{enter}{after}");
            return herdr.write(pane, &message);
        };
        let terminal = herdr.reads(&pane.0)?;
        let (kept, has_aside) = self.keep(pane, holding, &terminal, !within.is_empty())?;
        if has_aside || self.is_aside_under_menu(pane, holding, &terminal)? {
            let joined = self.join(pane, holding, &terminal, &holding.gather.0);
            joined.or_else(|said| {
                holding.dams(herdr, pane, &terminal)?;
                Err(said)
            })?;
        }
        let window = holding.sees(herdr, pane, &terminal)?;
        holding.dams(herdr, pane, &terminal)?;
        let his = holding.edge.0.within(&window);
        let his = his + &herdr.styled(pane)?;
        let stay = holding.stays.0.iter().find(|stay| stay.sign.is_in(&his));
        let (cut, since) = match within.is_empty() {
            true => (String::new(), Since::Ahead),
            false => {
                let cut = self.cuts(pane, holding, &terminal, within, &His::Away)?;
                (cut, Since::With)
            }
        };
        let (before, after) = (format!("{before}{cut}{open}"), enter.to_owned() + &after);
        let message = [before.as_str(), text, &after];
        self.give(pane, holding, &terminal, &message, since)?;
        // It is told by now, whatever else becomes of the pane.
        let is_aside = stay.is_some_and(|stay| stay.back.0.0.is_empty());
        if let Ok(true) = holding.waits(herdr, pane, &kept, text, stay.is_some(), is_aside) {
            let _ = self.brings_back(pane, holding, &terminal, stay);
            let _ = holding.waits(herdr, pane, &kept, "", false, true);
        }
        drop(kept);
        if let Ok(true) = holding.has_aside(herdr, pane, &terminal)
            && let Ok(_kept) = terminal.keep()
        {
            let _ = self.join(pane, holding, &terminal, &holding.gather.0);
            let _ = holding.dams(herdr, pane, &terminal);
        }
        Ok(())
    }

    /// The key of his editor lends the terminal only some moments later: so it is
    /// kept as the harness has nothing of his in hand. And one that is interrupted
    /// while the hook of a prompt runs puts that prompt back into his line.
    fn keep<'terminal>(
        &self,
        pane: &PaneId,
        holding: &Holding,
        terminal: &'terminal Terminal,
        is_cut: bool,
    ) -> Result<(Kept<'terminal>, bool), Said> {
        let (herdr, hook) = (&self.tuning.herdr, &self.tuning.hooking.hook_program);
        let is_ready = || {
            let settles = terminal.settles(holding.lasts())?;
            Ok::<_, Said>(settles && (!is_cut || !terminal.is_in(hook)))
        };
        loop {
            let has_aside = holding.has_aside(herdr, pane, terminal)?;
            if !is_ready()? {
                continue;
            }
            let kept = terminal.keep()?;
            if is_ready()? {
                return Ok((kept, has_aside));
            }
        }
    }

    fn give(
        &self,
        pane: &PaneId,
        holding: &Holding,
        terminal: &Terminal,
        parts: &[&str],
        since: Since,
    ) -> Result<(), Said> {
        let left = match since {
            Since::Ahead => self.lets(holding, terminal)?,
            Since::With => Left::Nothing,
        };
        terminal.hold()?;
        // A paste that comes just now fills it: the first of these is lost then, but
        // for the end of its part, and what is behind that is not.
        let (ended, ends) = (holding.ends(&Left::Nothing), holding.ends(&left));
        let ahead = [ended.as_str(), &ends];
        let parts = ahead.into_iter().chain(parts.iter().copied());
        let parts: String = parts.map(Parted::parted).collect();
        self.tuning.herdr.write(pane, &parts)
    }

    fn is_aside_under_menu(
        &self,
        pane: &PaneId,
        holding: &Holding,
        terminal: &Terminal,
    ) -> Result<bool, Said> {
        let herdr = &self.tuning.herdr;
        let has_menu = || {
            let window = holding.sees(herdr, pane, terminal)?;
            Ok::<_, Said>(holding.has_menu(&window))
        };
        if !has_menu()? {
            return Ok(false);
        }
        let (uncover, cover) = (&holding.menu.uncover, &holding.menu.cover);
        self.give(pane, holding, terminal, &[&uncover.0.typed()], Since::Ahead)?;
        for _ in 0..holding.times.0 {
            if !has_menu()? {
                break;
            }
        }
        let is_aside = holding.is_aside(herdr, pane, terminal);
        self.give(pane, holding, terminal, &[&cover.0.typed()], Since::With)?;
        // Until the harness has read these, they would be taken for a paste of his that
        // is too long for the terminal.
        holding.sees(herdr, pane, terminal)?;
        is_aside
    }

    fn join(
        &self,
        pane: &PaneId,
        holding: &Holding,
        terminal: &Terminal,
        keys: &Keys,
    ) -> Result<(), Said> {
        let (herdr, pasted) = (&self.tuning.herdr, &holding.pasted);
        let his = self.line(pane, holding, terminal)?;
        if !pasted.is_in(&his) {
            let keys = holding.joins(&his, keys);
            return self.give(pane, holding, terminal, &[&keys], Since::With);
        }
        if self.keys.interrupting.waits_in(&herdr.styled(pane)?) {
            return Err(TAKEN.said("something waits in the harness"));
        }
        let away = pasted.away.0.typed();
        self.give(pane, holding, terminal, &[&away], Since::With)?;
        // Those put a space ahead of it, and may take its first sign away: that alone is
        // not yet another line.
        let bare = |line: &str| line.split_whitespace().collect::<String>();
        let rest = |line: &str| bare(line).chars().skip(1).collect::<String>();
        for _ in 0..holding.longest.0 {
            let now = holding.edge.0.within(&holding.sees(herdr, pane, terminal)?);
            if rest(&now) != rest(&his) {
                let join = holding.joins(&now, &pasted.join.0);
                return self.give(pane, holding, terminal, &[&join], Since::With);
            }
        }
        let keys = holding.joins(&his, keys);
        self.give(pane, holding, terminal, &[&keys], Since::Ahead)
    }

    fn brings_back(
        &self,
        pane: &PaneId,
        holding: &Holding,
        terminal: &Terminal,
        stay: Option<&Stay>,
    ) -> Result<(), Said> {
        let is_aside = holding.has_aside(&self.tuning.herdr, pane, terminal)?;
        let is_pasted = holding.pasted.is_in(&self.line(pane, holding, terminal)?);
        if is_aside {
            self.join(pane, holding, terminal, &holding.restore.0)?;
        }
        let keys = stay.map(|stay| match is_pasted {
            true => stay.whole.0.typed(),
            false if is_aside => String::new(),
            false => stay.back.0.typed(),
        });
        let keys = keys.unwrap_or_default();
        self.give(pane, holding, terminal, &[&keys], Since::With)
    }

    fn line(&self, pane: &PaneId, holding: &Holding, terminal: &Terminal) -> Result<String, Said> {
        let herdr = &self.tuning.herdr;
        let (mut window, mut left) = (String::new(), Left::Some);
        for _ in 0..holding.times.0 {
            let was_cut = matches!(left, Left::Cut);
            if was_cut | matches!(self.lets(holding, terminal)?, Left::Cut) {
                herdr.write(pane, &holding.ends(&Left::Cut))?;
            }
            // A long paste goes through a dam, and is in his line some moments before it
            // is to be seen there: held, it is in the terminal still.
            terminal.hold()?;
            window = holding.sees(herdr, pane, terminal)?;
            left = terminal.dam(Duration::ZERO)?;
            if let Left::Nothing = left {
                break;
            }
        }
        Ok(holding.edge.0.within(&window))
    }

    fn lets(&self, holding: &Holding, terminal: &Terminal) -> Result<Left, Said> {
        loop {
            match terminal.dam(holding.lasts())? {
                Left::Some => {
                    terminal.free()?;
                    while !terminal.settles(holding.lasts())? {}
                }
                left => return Ok(left),
            }
        }
    }

    fn cuts(
        &self,
        pane: &PaneId,
        holding: &Holding,
        terminal: &Terminal,
        cut: &str,
        his: &His,
    ) -> Result<String, Said> {
        let hook = &self.tuning.hooking.hook_program;
        for _ in 0..holding.times.0 {
            self.lets(holding, terminal)?;
            terminal.passes(hook, holding.lasts_at_times());
            if let Left::Some = terminal.dam(holding.lasts())? {
                continue;
            }
            let cut = self.cuts_now(pane, holding, terminal, cut, his)?;
            if !matches!(terminal.dam(holding.lasts())?, Left::Some) {
                return Ok(cut);
            }
        }
        self.cuts_now(pane, holding, terminal, cut, his)
    }

    fn cuts_now(
        &self,
        pane: &PaneId,
        holding: &Holding,
        terminal: &Terminal,
        cut: &str,
        his: &His,
    ) -> Result<String, Said> {
        let (herdr, menu, lettered) = (&self.tuning.herdr, &holding.menu, &holding.lettered);
        let around = |cut: &str| {
            let styled = match his {
                His::Away => None,
                His::Alone | His::Beside => Some(herdr.styled(pane)?),
            };
            let is_later = styled.is_some_and(|styled| !menu.is_first(&styled));
            let (off, on) = match is_later {
                true => (menu.off.0.typed(), menu.on.0.typed()),
                false => Default::default(),
            };
            let (shut, reopen) = (menu.shut.0.typed(), menu.reopen.0.typed());
            Ok(format!("{off}{shut}{cut}{reopen}{on}"))
        };
        let mut window = holding.sees(herdr, pane, terminal)?;
        let has_menu = holding.has_menu(&window);
        let mut stir = if holding.empty.0.is_in(&herdr.styled(pane)?) {
            Some(lettered.wake.0.typed())
        } else if !has_menu && !matches!(his, His::Beside) {
            Some(lettered.stir.0.typed())
        } else {
            None
        };
        let is_under = |sign: &Sign, window: &str| sign.is_under(&holding.edge.0, window);
        for _ in 0..holding.times.0 {
            if is_under(&lettered.sign, &window) {
                let (leave, enter) = (lettered.leave.0.typed(), lettered.enter.0.typed());
                return around(&format!("{leave}{cut}{enter}"));
            }
            let mut shown = lettered.shown.0.iter();
            if shown.any(|sign| is_under(sign, &window)) {
                return around(cut);
            }
            if let Some(stir) = stir.take() {
                self.give(pane, holding, terminal, &[&stir], Since::Ahead)?;
            }
            window = holding.sees(herdr, pane, terminal)?;
            holding.dams(herdr, pane, terminal)?;
        }
        // It is not to be seen which way it is. Where it took letters, his cursor is
        // another after these, and what takes away what is typed there would take his.
        Ok(cut.to_owned())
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
        if !holding.shows(herdr, pane, &terminal, &repeated.sign)? {
            return Ok(());
        }
        terminal.passes(hook, holding.lasts_at_most());
        let (kept, has_aside) = self.keep(pane, holding, &terminal, true)?;
        let his = if has_aside { His::Beside } else { His::Alone };
        let cut = self.cuts(pane, holding, &terminal, &repeated.keys.typed(), &his)?;
        let waits = interrupting.waits_in(&herdr.styled(pane)?);
        if waits {
            self.give(pane, holding, &terminal, &[&cut], Since::With)?;
            holding.sees(herdr, pane, &terminal)?;
        }
        holding.dams(herdr, pane, &terminal)?;
        drop(kept);
        if waits {
            terminal.passes(hook, holding.lasts_at_most());
        }
        Ok(())
    }
}

trait Signed {
    fn is_in(&self, window: &str) -> bool;

    /// What a window has between the last two of it, and in the row of the last.
    fn within(&self, window: &str) -> String;

    /// This stands in what a window has after the last edge.
    fn is_under(&self, edge: &Sign, window: &str) -> bool;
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

    fn is_under(&self, edge: &Sign, window: &str) -> bool {
        let under = window.rsplit(&edge.0.typed()).next();
        under.is_some_and(|under| self.is_in(under))
    }
}

trait Named {
    /// His line has one of the Names.
    fn is_in(&self, his: &str) -> bool;
}

impl Named for Pasted {
    fn is_in(&self, his: &str) -> bool {
        self.names.0.iter().any(|name| name.is_in(his))
    }
}

trait Led {
    /// His cursor is the First in his line, in this window with its colours.
    fn is_first(&self, styled: &str) -> bool;
}

impl Led for Menu {
    fn is_first(&self, styled: &str) -> bool {
        self.firsts.0.iter().any(|first| first.is_in(styled))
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

/// Where his line is as the keys come that interrupt a harness.
enum His {
    /// Put away by the keys before those: another is there, with nothing in it.
    Away,
    Alone,
    /// Beside what is set aside.
    Beside,
}

/// How what he has typed since is given.
enum Since {
    /// By itself, ahead: so his line is whole between two gives, and what is given
    /// with the end of a paste would be of that.
    Ahead,
    /// With it. What brings his line back, which is away, takes it, and an Enter of
    /// his is an end of a line in it: by itself, it would be a message. And what
    /// interrupts is of the way in which he left his keys just before.
    With,
}

/// What is in a terminal as it is dammed.
enum Left {
    Nothing,
    Some,
    /// As much as it takes, where it held whole lines: the rest of it is lost.
    Cut,
}

trait Keeping {
    /// How it is, while the harness reads its keys.
    fn modes(&self) -> Result<Termios, Said>;

    fn keep(&self) -> Result<Kept<'_>, Said>;

    /// Has it give whole lines: what comes then is kept, and what is too much for it
    /// is lost.
    fn hold(&self) -> Result<(), Said>;

    /// Dams it, and says what is in it so long after: what comes then is kept, too,
    /// but what is too much for it is given. A long paste comes in several pieces.
    fn dam(&self, lasts: Duration) -> Result<Left, Said>;

    /// Has it give all as it comes.
    fn free(&self) -> Result<(), Said>;

    /// Whether the harness has read all that it is given, and done with it: it
    /// sleeps. One that waits for a processor does not. In a terminal that was hung up,
    /// as its Herdr ended, it is gone.
    fn is_done(&self) -> Result<bool, Said>;

    /// Waits so long at most until it is done: to be kept wakes it for a moment.
    fn settles(&self, lasts: Duration) -> Result<bool, Said>;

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
        self.dam(Duration::ZERO)?;
        Ok(Kept(self))
    }

    fn hold(&self) -> Result<(), Said> {
        let gone = |_| GONE.said("the harness is gone");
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
        tcsetattr(&self.file, OptionalActions::Now, &modes).map_err(gone)
    }

    fn dam(&self, lasts: Duration) -> Result<Left, Said> {
        let gone = |_| GONE.said("the harness is gone");
        let mut modes = self.modes()?;
        let was_held = modes.is_lined();
        modes.local_modes -= LocalModes::ICANON;
        modes.special_codes[SpecialCodeIndex::VMIN] = DAM;
        tcsetattr(&self.file, OptionalActions::Now, &modes).map_err(gone)?;
        let left = || ioctl_fionread(&self.file).map_err(gone);
        if was_held && left()? >= FULL {
            return Ok(Left::Cut);
        }
        sleep(lasts);
        Ok(match left()? {
            0 => Left::Nothing,
            _ => Left::Some,
        })
    }

    fn free(&self) -> Result<(), Said> {
        let gone = |_| GONE.said("the harness is gone");
        let mut modes = self.modes()?;
        modes.local_modes -= LocalModes::ICANON;
        modes.special_codes[SpecialCodeIndex::VMIN] = 1;
        tcsetattr(&self.file, OptionalActions::Now, &modes).map_err(gone)
    }

    fn is_done(&self) -> Result<bool, Said> {
        let state = read_to_string(format!("/proc/{}/stat", self.harness));
        let sleeps = |state: String| state.contains(") S ");
        // One that is held gives each part of a line that is ended, however short: what
        // it would take if it were dammed says nothing then.
        let least = self.modes().map_or(1, |modes| match modes.is_lined() {
            true => 1,
            false => modes.special_codes[SpecialCodeIndex::VMIN],
        });
        let gone = |_| GONE.said("the harness is gone");
        let left = ioctl_fionread(&self.file).map_err(gone)?;
        Ok(left < u64::from(least) && state.map_or(true, sleeps))
    }

    fn settles(&self, lasts: Duration) -> Result<bool, Said> {
        let told = Instant::now();
        while told.elapsed() < lasts {
            if self.is_done()? {
                return Ok(true);
            }
        }
        Ok(false)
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
        if self.0.modes().is_ok_and(|modes| modes.is_kept()) {
            let _ = self.0.free();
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

    /// How long so many Times of them last.
    fn lasts_at_times(&self) -> Duration;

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

    /// Whether something is set aside.
    fn has_aside(&self, herdr: &Herdr, pane: &PaneId, terminal: &Terminal) -> Result<bool, Said>;

    /// Whether a Menu is open: it stands above his line.
    fn has_menu(&self, window: &str) -> bool;

    /// Waits until what was set aside is back, or no longer: so where something of
    /// his is in his line ahead of that, which is not brought back then. Then the
    /// terminal is dammed: not before, for what he pastes would come in ahead. For
    /// what stays aside it waits until the message is taken: it says whether that
    /// is so, and dams nothing then. Where something was aside already it need not
    /// be seen so first: the harness may have brought it back by itself by then.
    fn waits(
        &self,
        herdr: &Herdr,
        pane: &PaneId,
        kept: &Kept,
        text: &str,
        stays: bool,
        was_aside: bool,
    ) -> Result<bool, Said>;

    /// This, or the name of a paste, stands in this line.
    fn has(&self, line: &str, text: &str) -> bool;

    /// What clears this line, as the window shows it, and then these keys.
    fn joins(&self, line: &str, keys: &Keys) -> String;

    /// The keys that end a paste of his, and take one that is cut away.
    fn ends(&self, left: &Left) -> String;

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

    fn lasts_at_times(&self) -> Duration {
        Duration::from_millis((self.look.0 * self.times.0).unsigned_abs())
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
            if terminal.is_done()? {
                return herdr.window(pane);
            }
        }
    }

    fn is_aside(&self, herdr: &Herdr, pane: &PaneId, terminal: &Terminal) -> Result<bool, Said> {
        Ok(self.sign.is_in(&self.sees(herdr, pane, terminal)?))
    }

    fn has_aside(&self, herdr: &Herdr, pane: &PaneId, terminal: &Terminal) -> Result<bool, Said> {
        for _ in 0..self.times.0 {
            if self.is_aside(herdr, pane, terminal)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn has_menu(&self, window: &str) -> bool {
        let above = window.rsplitn(3, &self.edge.0.0.typed()).nth(2);
        let row = above.and_then(|above| above.rsplit('\n').next());
        let word = row.and_then(|row| row.find(|letter: char| !letter.is_whitespace()));
        word.is_some_and(|word| i64::try_from(word).is_ok_and(|word| word < self.menu.indent.0))
    }

    fn waits(
        &self,
        herdr: &Herdr,
        pane: &PaneId,
        kept: &Kept,
        text: &str,
        stays: bool,
        mut was_aside: bool,
    ) -> Result<bool, Said> {
        let mut told: Option<String> = None;
        let most = if stays || was_aside {
            self.longest.0
        } else {
            self.most.0
        };
        let (mut left, mut back, mut taken) = (most, 0, 0);
        let (mut is_dammed, mut was_empty) = (false, false);
        while left > 0 && back < self.times.0 {
            let window = self.sees(herdr, pane, kept.0)?;
            let is_aside = self.sign.is_in(&window);
            let is_empty = (is_aside || stays) && self.empty.0.is_in(&herdr.styled(pane)?);
            taken = if stays && is_empty { taken + 1 } else { 0 };
            if taken == self.times.0 {
                return Ok(true);
            }
            let line = window.rsplit(&self.edge.0.0.typed()).nth(1);
            let line = line.unwrap_or_default().trim_end();
            // The message stood there, or never did as this looked, and stands there no
            // more: this is his already.
            let is_his = !text.is_empty()
                && match &told {
                    Some(told) => !line.contains(told.as_str()),
                    None => !self.has(line, text),
                };
            if is_aside && !is_empty && (was_empty || is_his) {
                left = 1;
            }
            if is_aside && !is_empty && !is_his {
                told.get_or_insert_with(|| line.to_owned());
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
        if !is_dammed {
            self.dams(herdr, pane, kept.0)?;
        }
        Ok(false)
    }

    fn has(&self, line: &str, text: &str) -> bool {
        let bare = |text: &str| text.split_whitespace().collect::<String>();
        let begins = text.lines().next().unwrap_or_default();
        self.pasted.is_in(line) || bare(line).contains(&bare(begins))
    }

    fn joins(&self, line: &str, keys: &Keys) -> String {
        let (clear, rows) = (&self.clear, i64::try_from(line.lines().count()));
        let most = match (self.pasted.is_in(line), rows) {
            (false, Ok(rows)) => clear.per_row.0.saturating_mul(rows.max(1)),
            _ => i64::MAX,
        };
        clear.keys.typed_at_most(most) + &keys.typed()
    }

    fn ends(&self, left: &Left) -> String {
        let ended = self.ended.0.typed();
        match left {
            Left::Cut => ended + &self.torn.0.typed(),
            Left::Nothing | Left::Some => ended,
        }
    }

    fn dams(&self, herdr: &Herdr, pane: &PaneId, terminal: &Terminal) -> Result<(), Said> {
        match terminal.dam(self.lasts())? {
            Left::Cut => herdr.write(pane, &self.ends(&Left::Cut)),
            Left::Nothing | Left::Some => Ok(()),
        }
    }
}

trait Shutting {
    /// The pane that is kept for a flow, or else the one it is said to be in.
    fn pane(&self, flow: &FlowId, said: &PaneId) -> PaneId;

    /// Closes the pane of this flow, if any, and what Herdr brought back in its place, by
    /// this label or the one it had: a shell alone, of nobody's. Takes away what it had.
    /// What the living has beside it is his. The name of a pane is not enough: a Herdr
    /// that was killed may have given it once more. A window that is on another thread
    /// than this is his, too: that is left, and false is said.
    fn shut(
        &self,
        flow: &FlowId,
        said: &PaneId,
        session: &SessionId,
        label: &str,
    ) -> Result<bool, Refusal>;

    /// Whether a flow's thread was opened in this life of its server.
    fn is_of(&self, flow: &FlowId, life: &str) -> bool;

    /// Whether the window of a flow is there, on its thread, in this life of the server.
    fn is_seated(&self, seat: &Seat, life: &str) -> Result<bool, Said>;
}

impl Shutting for Paned<'_> {
    fn pane(&self, flow: &FlowId, said: &PaneId) -> PaneId {
        let kept = self.tuning.directory.placed(flow);
        kept.map_or_else(|| said.clone(), |place| place.pane)
    }

    fn shut(
        &self,
        flow: &FlowId,
        said: &PaneId,
        session: &SessionId,
        label: &str,
    ) -> Result<bool, Refusal> {
        let herdr = &self.tuning.herdr;
        let own = herdr.named(flow)?.unwrap_or_else(|| self.pane(flow, said));
        let kept = self.tuning.directory.placed(flow);
        let is_window = kept.as_ref().is_some_and(|place| !place.life.is_empty());
        let had = kept.map(|place| place.label).filter(|had| had != label);
        let mut panes = herdr.labelled(label)?;
        if let Some(had) = had {
            panes.append(&mut herdr.labelled(&had)?);
        }
        for pane in panes {
            let is_shell = || herdr.reads(&pane.0).is_err_and(|said| said.gone());
            if herdr.whose(&pane)?.is_none() && is_shell() {
                herdr.close(&pane)?;
            }
        }
        let mut is_his = false;
        if herdr.whose(&own)?.is_some_and(|whose| whose == *flow) {
            is_his = is_window && herdr.is_on(&own, session)? == Some(false);
            match is_his {
                true => herdr.unname(&own)?,
                false => herdr.close(&own)?,
            }
        }
        self.tuning.directory.clear(flow);
        Ok(!is_his)
    }

    fn is_of(&self, flow: &FlowId, life: &str) -> bool {
        let kept = self.tuning.directory.placed(flow);
        kept.is_some_and(|place| place.life == life)
    }

    fn is_seated(&self, seat: &Seat, life: &str) -> Result<bool, Said> {
        let pane = self.pane(&seat.flow_id, &seat.pane_id);
        let is_on = || self.tuning.herdr.is_on(&pane, &seat.session_id);
        Ok(self.is_of(&seat.flow_id, life) && is_on()? == Some(true))
    }
}

/// The name Herdr has for a flow's harness, as long as that is there.
trait Agent {
    fn agent(&self) -> String;
}

impl Agent for FlowId {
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
        self.typed_at_most(i64::MAX)
    }
}

trait Pressed {
    /// The same, with none of them more than so many times.
    fn typed_at_most(&self, most: i64) -> String;
}

impl Pressed for Keys {
    fn typed_at_most(&self, most: i64) -> String {
        let times = |times: i64| usize::try_from(times.min(most)).unwrap_or_default();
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

    /// Waits until the window of this pane is on this thread.
    fn titled(&self, pane: &PaneId, session: &SessionId, served: &Served) -> Result<(), Said>;

    /// Whether the window of this pane is on this thread, where a harness is there: its
    /// title begins with its state, and then has what begins the thread's identifier.
    fn is_on(&self, pane: &PaneId, session: &SessionId) -> Result<Option<bool>, Said>;

    /// The harness of this pane, where it is there, and the pane is this flow's.
    fn life(&self, pane: &PaneId, flow: &FlowId) -> Result<Option<Life>, Said>;

    /// The pane whose harness has this flow's name, whichever is kept for it.
    fn named(&self, flow: &FlowId) -> Result<Option<PaneId>, Said>;

    /// Takes the name from a harness: it is no flow's.
    fn unname(&self, pane: &PaneId) -> Result<(), Said>;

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

    /// Waits until Herdr knows how a flow stands, for as long as one may take to start.
    fn knows(&self, flow: &FlowId) -> Result<(), Said>;

    /// Whether the harness of this pane is there, and reads its keys: gives its
    /// terminal.
    fn reads(&self, pane: &str) -> Result<Terminal, Said>;

    /// Closes a pane, where it is still there.
    fn close(&self, pane: &PaneId) -> Result<(), Said>;

    /// The flow that a pane was made for, by the environment of its shell: one that
    /// Herdr brought back has none.
    fn whose(&self, pane: &PaneId) -> Result<Option<FlowId>, Said>;

    /// Gives the workspace that this pane was made with this label.
    fn label(&self, pane: &PaneId, label: &str) -> Result<(), Said>;

    /// The pane that each workspace of this label was made with. What is split off
    /// beside it, or is in another tab, has another number: Herdr gives none twice in
    /// one workspace.
    fn labelled(&self, label: &str) -> Result<Vec<PaneId>, Said>;
}

impl Calling for Herdr {
    fn call(&self, method: &str, given: Value) -> Result<Value, Said> {
        self.waited(method, given, 0)
    }

    fn waited(&self, method: &str, given: Value, further: i64) -> Result<Value, Said> {
        // It is made before: where it is not there as Herdr first looks for it, that
        // sleeps a tenth of a second, and what he types goes in ahead.
        let request = json!({ "id": "flow", "method": method, "params": given });
        let request = format!("{request}\n");
        let mut stream = UnixStream::connect(&self.socket_path.0)
            .map_err(|_| Said::Unobserved(Unobserved::Unsubmitted))?;
        let within = self.call_timeout.0.saturating_add(further);
        let within = Duration::from_millis(within.unsigned_abs());
        let mut said = String::new();
        let answered = stream
            .set_read_timeout(Some(within))
            .and_then(|()| stream.write_all(request.as_bytes()))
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

    fn titled(&self, pane: &PaneId, session: &SessionId, served: &Served) -> Result<(), Said> {
        let pause = Duration::from_millis(served.pause.0.unsigned_abs());
        let end = Instant::now() + Duration::from_millis(self.start_timeout.0.unsigned_abs());
        while self.is_on(pane, session)? != Some(true) {
            if Instant::now() > end {
                return Err(GONE.said("the harness shows another thread"));
            }
            sleep(pause);
        }
        Ok(())
    }

    fn is_on(&self, pane: &PaneId, session: &SessionId) -> Result<Option<bool>, Said> {
        let there = match self.call("agent.get", json!({ "target": pane.0 })) {
            Err(said) if said.gone() => return Ok(None),
            there => there?,
        };
        let title = there["agent"]["terminal_title"].as_str();
        let begins: String = session.0.chars().take(TITLED).collect();
        Ok(Some(title.is_some_and(|title| title.contains(&begins))))
    }

    fn life(&self, pane: &PaneId, flow: &FlowId) -> Result<Option<Life>, Said> {
        if self.whose(pane)?.is_none_or(|whose| whose != *flow) {
            return Ok(None);
        }
        let there = self.call("pane.process_info", json!({ "pane_id": pane.0 }))?;
        let there = &there["process_info"];
        let harness = &there["foreground_process_group_id"];
        let harness = Some(harness).filter(|harness| **harness != there["shell_pid"]);
        let harness = harness.and_then(|harness| Pid::from_raw(harness.as_i64()?.try_into().ok()?));
        Ok(harness.and_then(|harness| Life::of_process(harness).ok()))
    }

    fn named(&self, flow: &FlowId) -> Result<Option<PaneId>, Said> {
        match self.call("agent.get", json!({ "target": flow.agent() })) {
            Err(said) if said.gone() => Ok(None),
            there => Ok(there?["agent"]["pane_id"]
                .as_str()
                .map(|pane| PaneId(pane.to_owned()))),
        }
    }

    fn unname(&self, pane: &PaneId) -> Result<(), Said> {
        let unnamed = json!({ "target": pane.0 });
        self.call("agent.rename", unnamed).map(drop)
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
        match agent["agent_status"].as_str() {
            Some("blocked") => Err(BLOCKED.said("the harness is blocked")),
            Some("unknown") => Err(UNKNOWN.said("Herdr does not know how the harness stands")),
            _ => Ok(String::new()),
        }
    }

    fn knows(&self, flow: &FlowId) -> Result<(), Said> {
        let wait = self.start_timeout.0;
        let known = json!({
            "target": flow.agent(),
            "until": ["idle", "done", "working", "blocked"],
            "timeout_ms": wait,
        });
        match self.waited("agent.wait", known, wait) {
            Err(said) if !said.is("timeout") => Err(said),
            _ => Ok(()),
        }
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

    fn whose(&self, pane: &PaneId) -> Result<Option<FlowId>, Said> {
        let there = match self.call("pane.process_info", json!({ "pane_id": pane.0 })) {
            Err(said) if said.gone() => return Ok(None),
            there => there?,
        };
        let shell = &there["process_info"]["shell_pid"];
        let environment = read(format!("/proc/{shell}/environ"));
        let flow = environment.ok().and_then(|variables| {
            let variables = String::from_utf8_lossy(&variables);
            let mut variables = variables
                .split('\0')
                .filter_map(|word| word.split_once('='));
            let (_, flow) = variables.find(|(name, _)| *name == FLOW_ID)?;
            Some(FlowId(flow.to_owned()))
        });
        Ok(flow)
    }

    fn label(&self, pane: &PaneId, label: &str) -> Result<(), Said> {
        let there = self.call("pane.get", json!({ "pane_id": pane.0 }))?;
        let workspace = &there["pane"]["workspace_id"];
        let labelled = json!({ "workspace_id": workspace, "label": label });
        self.call("workspace.rename", labelled).map(drop)
    }

    fn labelled(&self, label: &str) -> Result<Vec<PaneId>, Said> {
        let listed = self.call("workspace.list", json!({}))?;
        let workspaces = listed["workspaces"].as_array().into_iter().flatten();
        let labelled = workspaces.filter(|workspace| workspace["label"] == label);
        let ids = labelled.filter_map(|workspace| workspace["workspace_id"].as_str());
        Ok(ids.map(|id| PaneId(format!("{id}:p1"))).collect())
    }
}
