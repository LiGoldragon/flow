//! The emissions, each one call of Herdr's command. The words here are
//! Herdr's own: its arguments, and the JSON it answers with.

use meta_signal_flow::{Effect, Herdr};
use nexus::Unobserved;
use serde_json::Value;
use signal_flow::{FlowId, PaneId};
use translator_contract::{
    Argument, Arguments, Emittable, ExitCode, Milliseconds, ProcessCall, Program, StandardInput,
    Timeout,
};

use crate::harness::Worded;
use crate::link::{FLOW_ID, FLOW_SOCKET, Linking};
use crate::{
    Close, Emission, Ending, Interrupt, Launch, Look, Open, Opened, Opening, Outcome, Part, Prompt,
    SessionId, Written,
};

impl Emittable for Emission {
    type Outcome = Outcome;

    fn emit(&self) -> Result<Outcome, Unobserved> {
        match self {
            Self::Open(open) => open.emit().map(Outcome::Opening),
            Self::Launch(launch) => launch.emit().map(Outcome::Launching),
            Self::Look(look) => look.emit().map(Outcome::Looking),
            Self::Prompt(prompt) => prompt.emit().map(Outcome::Prompting),
            Self::Interrupt(interrupt) => interrupt.emit().map(Outcome::Interrupting),
            Self::Close(close) => close.emit().map(Outcome::Closing),
        }
    }
}

impl Emittable for Open {
    type Outcome = Opening;

    fn emit(&self) -> Result<Opening, Unobserved> {
        let session = SessionId::drawn();
        let flow = FlowId(session.0[..6].to_owned());
        if let Err(error) = self.directory.link(&flow, &self.socket_path) {
            return Ok(Opening::Refused(error.to_string()));
        }
        let title = self.address.written();
        let mut words = vec!["workspace", "create", "--no-focus"];
        words.extend(["--cwd", &self.root.0, "--label", &title]);
        let mut variables = vec![
            format!("{FLOW_ID}={}", flow.0),
            format!(
                "{FLOW_SOCKET}={}",
                self.directory.socket_link(&flow).display()
            ),
        ];
        for effect in &self.effect_vector {
            if let Effect::Environment(variable) = effect {
                variables.push(format!(
                    "{}={}",
                    variable.variable_name.0, variable.variable_value.0
                ));
            }
        }
        words.extend(variables.iter().flat_map(|variable| ["--env", variable]));
        let called = self.herdr.call(&words, 0)?;
        let pane = match &called {
            Called::Made(answer) => answer
                .pointer("/result/root_pane/pane_id")
                .and_then(Value::as_str),
            _ => None,
        };
        if let Some(pane) = pane {
            return Ok(Opening::Opened(Opened {
                flow_id: flow,
                session_id: session,
                pane_id: PaneId(pane.to_owned()),
            }));
        }
        self.directory.clear(&flow);
        Ok(Opening::Refused(match called {
            Called::Made(answer) => answer.to_string(),
            Called::Gone(said) | Called::Refused(said) => said,
        }))
    }
}

/// Herdr answers once the harness is up and ready to be prompted.
impl Emittable for Launch {
    type Outcome = Ending;

    fn emit(&self) -> Result<Ending, Unobserved> {
        let flow = &self.flow_id;
        if let Err(error) = self.directory.write_prompt(flow, &self.system_text) {
            return Ok(Ending::Refused(error.to_string()));
        }
        let arguments = match self.words(&self.directory.system_prompt(flow)) {
            Ok(arguments) => arguments,
            Err(error) => return Ok(Ending::Refused(error.to_string())),
        };
        let name = format!("flow-{}", flow.0);
        let start = self.herdr.start_timeout.0;
        let timeout = start.to_string();
        let mut words = vec!["agent", "start", &name, "--kind", &self.harness_name.0];
        words.extend(["--pane", &self.pane_id.0, "--timeout", &timeout, "--"]);
        words.extend(arguments.iter().map(String::as_str));
        self.herdr.call(&words, start).map(Ending::from)
    }
}

impl Emittable for Look {
    type Outcome = Ending;

    fn emit(&self) -> Result<Ending, Unobserved> {
        self.herdr
            .call(&["agent", "get", &self.pane_id.0], 0)
            .map(Ending::from)
    }
}

impl Emittable for Prompt {
    type Outcome = Ending;

    fn emit(&self) -> Result<Ending, Unobserved> {
        let parts: Vec<String> = self.part_vector.iter().map(Rendering::text).collect();
        self.herdr
            .call(
                &["agent", "prompt", &self.pane_id.0, &parts.join("\n\n")],
                0,
            )
            .map(Ending::from)
    }
}

impl Emittable for Interrupt {
    type Outcome = Ending;

    fn emit(&self) -> Result<Ending, Unobserved> {
        let mut words = vec!["agent", "send-keys", &self.pane_id.0];
        words.extend(self.keys.0.iter().map(|key| &*key.0));
        self.herdr.call(&words, 0).map(Ending::from)
    }
}

impl Emittable for Close {
    type Outcome = Ending;

    fn emit(&self) -> Result<Ending, Unobserved> {
        let closed = self.herdr.call(&["pane", "close", &self.pane_id.0], 0)?;
        self.directory.clear(&self.flow_id);
        Ok(closed.into())
    }
}

/// What a flow reads of a part.
trait Rendering {
    fn text(&self) -> String;
}

impl Rendering for Part {
    fn text(&self) -> String {
        match self {
            Self::UserText(text) => text.0.clone(),
            Self::Delivered(delivered) => delivered.written(),
            part => part.written(),
        }
    }
}

/// How Herdr answered: what it said of a call it made, or why it made none.
enum Called {
    Made(Value),
    Gone(String),
    Refused(String),
}

impl From<Called> for Ending {
    fn from(called: Called) -> Self {
        match called {
            Called::Made(_) => Self::Made,
            Called::Gone(_) => Self::Gone,
            Called::Refused(said) => Self::Refused(said),
        }
    }
}

/// One call of Herdr's command, in the session the settings name. It may take
/// this many milliseconds past those of every call.
trait Calling {
    fn call(&self, words: &[&str], further: i64) -> Result<Called, Unobserved>;
}

impl Calling for Herdr {
    fn call(&self, words: &[&str], further: i64) -> Result<Called, Unobserved> {
        let session = ["--session", &self.session_name.0];
        let returned = ProcessCall {
            program: Program(self.program.0.clone()),
            arguments: Arguments(
                session
                    .iter()
                    .chain(words)
                    .map(|word| Argument((*word).to_owned()))
                    .collect(),
            ),
            standard_input: StandardInput::Null,
            timeout: Timeout(Milliseconds(self.call_timeout.0 + further)),
        }
        .emit()?;
        if returned.ending == translator_contract::Ending::Exited(ExitCode(0)) {
            let answer = serde_json::from_str(&returned.standard_output.0);
            return Ok(Called::Made(answer.unwrap_or_default()));
        }
        let said = returned.standard_error.0;
        let fault: Value = serde_json::from_str(&said).unwrap_or_default();
        let gone = fault
            .pointer("/error/code")
            .and_then(Value::as_str)
            .is_some_and(|code| code.ends_with("_not_found"));
        Ok(if gone {
            Called::Gone(said)
        } else {
            Called::Refused(said)
        })
    }
}

/// A session's identifier: a version 4 UUID, whose beginning is the FlowId.
trait Drawing {
    fn drawn() -> Self;
}

impl Drawing for SessionId {
    fn drawn() -> Self {
        let mut bytes = [0u8; 16];
        rustix::rand::getrandom(&mut bytes, rustix::rand::GetRandomFlags::empty())
            .expect("the kernel gives sixteen bytes at random");
        bytes[6] = bytes[6] & 0x0f | 0x40;
        bytes[8] = bytes[8] & 0x3f | 0x80;
        let digits: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
        let groups = [0..8, 8..12, 12..16, 16..20, 20..32].map(|group| &digits[group]);
        Self(groups.join("-"))
    }
}
