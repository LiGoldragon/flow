//! The bodies of the translator: each input carried with the flow it is from,
//! and each emission emitted.

use std::path::PathBuf;

use flow_emission::{Emission, FLOW_ID, Opener, Outcome, Written};
use nexus::Unobserved;
use shared_translator::Caller;
use signal_flow::{FlowId, FlowNexus, Input, Output, call};
use translator_contract::Emittable;
use translator_serving::{
    EmissionAnswering, MetaTranslating, NexusFailure, PublicTranslating, Translator,
};

pub struct FlowTranslator {
    /// Where it reads the text of every request: a flow's link leads there.
    pub socket: PathBuf,
}

impl Translator for FlowTranslator {
    type Component = FlowNexus;
}

impl PublicTranslating for FlowTranslator {
    type PublicInput = Input;
    type PublicOutput = Output;
    type PublicCall = call::Input;
    type PublicResponse = call::Output;

    fn public_call(caller: Caller, query: Input) -> call::Input {
        call::Input::FromFlowId(call::FromFlowId_Data {
            flow_id_option: caller.flow(),
            query,
        })
    }

    fn public_answered(response: call::Output) -> Result<Output, NexusFailure> {
        let call::Output::Answered(output) = response;
        Ok(output)
    }
}

impl MetaTranslating for FlowTranslator {
    type MetaInput = meta_signal_flow::Input;
    type MetaOutput = meta_signal_flow::Output;
    type MetaCall = meta_signal_flow::Input;
    type MetaResponse = meta_signal_flow::Output;

    fn meta_call(_caller: Caller, input: meta_signal_flow::Input) -> meta_signal_flow::Input {
        input
    }

    fn meta_answered(
        response: meta_signal_flow::Output,
    ) -> Result<meta_signal_flow::Output, NexusFailure> {
        Ok(response)
    }
}

impl EmissionAnswering for FlowTranslator {
    type Emission = Emission;
    type Outcome = Outcome;

    fn emitted(&self, emission: Emission) -> Result<Outcome, Unobserved> {
        Ok(match emission {
            Emission::Compose(compose) => Outcome::Composing(compose.emit()?),
            Emission::Open(open) => {
                let (open, socket) = (&open, &*self.socket);
                Outcome::Opening(Opener { open, socket }.emit()?)
            }
            Emission::Attend(attend) => Outcome::Attending(attend.emit()?),
            Emission::Prompt(prompt) => Outcome::Prompting(prompt.emit()?),
            Emission::Close(close) => Outcome::Closing(close.emit()?),
            Emission::ReadHandover(read) => Outcome::Reading(read.emit()?),
            Emission::Note(refusal) => {
                eprintln!("{}", refusal.written());
                Outcome::Noted
            }
        })
    }
}

/// The flow a command is called in, as its environment names it.
trait Flowing {
    fn flow(&self) -> Option<FlowId>;
}

impl Flowing for Caller {
    fn flow(&self) -> Option<FlowId> {
        let environment = std::fs::read(format!("/proc/{}/environ", self.process_id.0)).ok()?;
        environment.split(|byte| *byte == 0).find_map(|variable| {
            let (name, value) = std::str::from_utf8(variable).ok()?.split_once('=')?;
            (name == FLOW_ID).then(|| FlowId(value.to_owned()))
        })
    }
}
