#[cfg(test)]
use datom_codec::{Actualizing, Potential};
use datom_codec::{Budget, Datomizable};
use flow_ethos::place::{NamesPlaceSockets, PlaceSockets};
use flow_meta::Invocation;
use flow_meta::written_before::{CallsAt, Invocation138, MetaCall, ReadsMetaInput};
use flow_place::{CliEnvironment, ReadsCliEnvironment, ResolvesCliPlace};
use meta_signal_flow::{Input, Output};
use protos::{Compactable, Protosizable, ReaderBudget};
use std::{
    env,
    io::{Read, Write},
    os::unix::net::UnixStream,
};

struct FlowMetaClient;

/// The CLI is `flow-meta '<Input>'`: it takes the datom and nothing
/// else. The place name is the Flow configuration's,
/// `$XDG_CONFIG_HOME/nexus/flow-nexus.datom`, the same file `flow`
/// reads; the place is read from that place's place file,
/// `$XDG_CONFIG_HOME/nexus/<place>/flow-nexus.signal`, and the meta socket
/// lies in the Runtime it holds. With no place file the CLI is refused,
/// naming it; no place is typed.
trait ParsesMetaCommand {
    fn parse_command(
        &self,
        arguments: impl Iterator<Item = String>,
        place: &dyn ResolvesCliPlace,
    ) -> Result<MetaCall, String>;
}
/// A connected meta peer settles its contract before sending a query.
trait GreetsMetaNexus {
    fn greet_meta(&mut self) -> Result<(), String>;
    /// The same, in the contract `C`.
    fn greet_meta_as<C: signal::Contracted>(&mut self) -> Result<(), String>;
}
trait CallsMetaNexus {
    /// Sends one query and hands each reply frame on: one, or for
    /// ObserveConfiguration every frame until the Nexus ends the exchange.
    fn call(&self, invocation: &Invocation, each: &mut dyn FnMut(Output)) -> Result<(), String>;
}
#[cfg(test)]
trait ParsesMetaDatom {
    fn parse_datom<T: datom_codec::Composing>(source: String, subject: &str) -> Result<T, String>;
}

#[cfg(test)]
impl ParsesMetaDatom for FlowMetaClient {
    fn parse_datom<T: datom_codec::Composing>(source: String, subject: &str) -> Result<T, String> {
        let mut budget = Budget {
            remaining: 65_536,
            reader: ReaderBudget::try_from(65_536).expect("a constant reader budget"),
            depth: 0,
            maximum_depth: 1_024,
        };
        Potential::<T>::from(source)
            .actualize(&mut budget)
            .map_err(|error| format!("invalid {subject} datom: {error:?}"))
    }
}

impl ParsesMetaCommand for FlowMetaClient {
    fn parse_command(
        &self,
        mut arguments: impl Iterator<Item = String>,
        place: &dyn ResolvesCliPlace,
    ) -> Result<MetaCall, String> {
        let usage = || {
            "usage: flow-meta '<one inline Input datom>'; the place is the one $XDG_CONFIG_HOME/nexus/flow-nexus.datom names, read from its place file".to_owned()
        };
        let (Some(source), None) = (arguments.next(), arguments.next()) else {
            return Err(usage());
        };
        let runtime = place.place_runtime()?;
        let mut budget = Budget {
            remaining: 65_536,
            reader: ReaderBudget::try_from(65_536).expect("a constant reader budget"),
            depth: 0,
            maximum_depth: 1_024,
        };
        let query = source.meta_input(&mut budget)?;
        Ok(query.call_at(flow_ethos::MetaSocketPath(
            PlaceSockets::meta_in(&runtime)
                .to_string_lossy()
                .into_owned(),
        )))
    }
}

impl GreetsMetaNexus for UnixStream {
    fn greet_meta(&mut self) -> Result<(), String> {
        self.greet_meta_as::<Input>()
    }

    fn greet_meta_as<C: signal::Contracted>(&mut self) -> Result<(), String> {
        let greeting = C::greeting();
        let bytes =
            rkyv::to_bytes::<rkyv::rancor::Error>(&greeting).map_err(|error| error.to_string())?;
        self.write_all(&(bytes.len() as u32).to_be_bytes())
            .and_then(|_| self.write_all(&bytes))
            .map_err(|error| error.to_string())?;
        let mut length = [0; 4];
        self.read_exact(&mut length)
            .map_err(|error| error.to_string())?;
        let length = u32::from_be_bytes(length) as usize;
        if length > 1024 * 1024 {
            return Err("Signal frame exceeds 1 MiB".into());
        }
        let mut bytes = vec![0; length];
        self.read_exact(&mut bytes)
            .map_err(|error| error.to_string())?;
        let receipt = rkyv::from_bytes::<signal::HandshakeReceipt, rkyv::rancor::Error>(&bytes)
            .map_err(|error| error.to_string())?;
        match receipt {
            signal::HandshakeReceipt::Greeted(digest) if digest == greeting.contract_digest => {
                Ok(())
            }
            receipt => Err(format!("meta greeting refused: {receipt:?}")),
        }
    }
}

impl CallsMetaNexus for FlowMetaClient {
    fn call(&self, invocation: &Invocation, each: &mut dyn FnMut(Output)) -> Result<(), String> {
        let mut peer = UnixStream::connect(&invocation.meta_socket_path.0)
            .map_err(|error| error.to_string())?;
        peer.greet_meta()?;
        let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&invocation.input)
            .map_err(|error| error.to_string())?;
        peer.write_all(&(bytes.len() as u32).to_be_bytes())
            .map_err(|error| error.to_string())?;
        peer.write_all(&bytes).map_err(|error| error.to_string())?;
        let streams = invocation.input == Input::ObserveConfiguration;
        loop {
            let mut length = [0; 4];
            // A close between frames ends the observation; a close inside
            // the next prefix is an incomplete reply.
            let received = match peer.read(&mut length) {
                Ok(0) if streams => return Ok(()),
                Ok(received) => received,
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(error.to_string()),
            };
            peer.read_exact(&mut length[received..])
                .map_err(|error| error.to_string())?;
            let length = u32::from_be_bytes(length) as usize;
            if length > 1024 * 1024 {
                return Err("Signal frame exceeds 1 MiB".into());
            }
            let mut reply = vec![0; length];
            peer.read_exact(&mut reply)
                .map_err(|error| error.to_string())?;
            each(
                rkyv::from_bytes::<Output, rkyv::rancor::Error>(&reply)
                    .map_err(|error| error.to_string())?,
            );
            if !streams {
                return Ok(());
            }
        }
    }
}

/// A call written with a faculty's name in its form before Flow 0.96, made
/// in meta 0.138 at the Nexus's retained entrance of that form.
trait CallsMeta138 {
    /// Each reply is handed on as the text to print: in the current form
    /// where the reply crosses to the current Output by its archive, and in
    /// 0.138's own datom where it holds a name and does not cross.
    fn call_meta_138(
        &self,
        invocation: &Invocation138,
        each: &mut dyn FnMut(String),
    ) -> Result<(), String>;
}

impl CallsMeta138 for FlowMetaClient {
    fn call_meta_138(
        &self,
        invocation: &Invocation138,
        each: &mut dyn FnMut(String),
    ) -> Result<(), String> {
        use meta_signal_flow_138 as old;
        let mut peer = UnixStream::connect(&invocation.meta_socket_path.0)
            .map_err(|error| error.to_string())?;
        peer.greet_meta_as::<old::Input>()?;
        let streams = invocation.input == old::Input::ObserveConfiguration;
        peer.exchange_frames(&invocation.input, streams, &mut |reply: old::Output| {
            each(reply.textualized())
        })
    }
}

/// The print of a meta 0.138 reply: crossed to the current Output by its
/// archive, so it is printed as the current codec prints it. A reply that
/// holds a faculty's name does not cross, since a name has another layout in
/// the current flow-ethos, and is printed in 0.138's own codec.
trait TextualizesMeta138Reply {
    fn textualized(&self) -> String;
}

impl TextualizesMeta138Reply for meta_signal_flow_138::Output {
    fn textualized(&self) -> String {
        match rkyv::to_bytes::<rkyv::rancor::Error>(self)
            .map_err(|error| error.to_string())
            .and_then(|bytes| {
                rkyv::from_bytes::<Output, rkyv::rancor::Error>(&bytes)
                    .map_err(|error| error.to_string())
            }) {
            Ok(current) => current.datomize(vec![]).protosize().compact(),
            Err(_) => self.datomize(vec![]).protosize().compact(),
        }
    }
}

/// One query written and its reply frames read, in whichever contract's
/// types the call was made.
trait ExchangesMetaFrames {
    fn exchange_frames<Query, Reply>(
        self,
        query: &Query,
        streams: bool,
        each: &mut dyn FnMut(Reply),
    ) -> Result<(), String>
    where
        Query: for<'a> rkyv::Serialize<
                rkyv::api::high::HighSerializer<
                    rkyv::util::AlignedVec,
                    rkyv::ser::allocator::ArenaHandle<'a>,
                    rkyv::rancor::Error,
                >,
            >,
        Reply: rkyv::Archive,
        Reply::Archived: for<'a> rkyv::bytecheck::CheckBytes<
                rkyv::api::high::HighValidator<'a, rkyv::rancor::Error>,
            > + rkyv::Deserialize<Reply, rkyv::api::high::HighDeserializer<rkyv::rancor::Error>>;
}

impl ExchangesMetaFrames for UnixStream {
    fn exchange_frames<Query, Reply>(
        mut self,
        query: &Query,
        streams: bool,
        each: &mut dyn FnMut(Reply),
    ) -> Result<(), String>
    where
        Query: for<'a> rkyv::Serialize<
                rkyv::api::high::HighSerializer<
                    rkyv::util::AlignedVec,
                    rkyv::ser::allocator::ArenaHandle<'a>,
                    rkyv::rancor::Error,
                >,
            >,
        Reply: rkyv::Archive,
        Reply::Archived: for<'a> rkyv::bytecheck::CheckBytes<
                rkyv::api::high::HighValidator<'a, rkyv::rancor::Error>,
            > + rkyv::Deserialize<Reply, rkyv::api::high::HighDeserializer<rkyv::rancor::Error>>,
    {
        let bytes =
            rkyv::to_bytes::<rkyv::rancor::Error>(query).map_err(|error| error.to_string())?;
        self.write_all(&(bytes.len() as u32).to_be_bytes())
            .map_err(|error| error.to_string())?;
        self.write_all(&bytes).map_err(|error| error.to_string())?;
        loop {
            let mut length = [0; 4];
            // A close between frames ends the observation; a close inside
            // the next prefix is an incomplete reply.
            let received = match self.read(&mut length) {
                Ok(0) if streams => return Ok(()),
                Ok(received) => received,
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(error.to_string()),
            };
            self.read_exact(&mut length[received..])
                .map_err(|error| error.to_string())?;
            let length = u32::from_be_bytes(length) as usize;
            if length > 1024 * 1024 {
                return Err("Signal frame exceeds 1 MiB".into());
            }
            let mut reply = vec![0; length];
            self.read_exact(&mut reply)
                .map_err(|error| error.to_string())?;
            each(
                rkyv::from_bytes::<Reply, rkyv::rancor::Error>(&reply)
                    .map_err(|error| error.to_string())?,
            );
            if !streams {
                return Ok(());
            }
        }
    }
}

fn main() {
    let client = FlowMetaClient;
    match client
        .parse_command(env::args().skip(1), &CliEnvironment::of_process())
        .and_then(|call| match call {
            MetaCall::Current(invocation) => client.call(&invocation, &mut |reply| {
                println!("{}", reply.datomize(vec![]).protosize().compact())
            }),
            MetaCall::Meta138(invocation) => {
                client.call_meta_138(&invocation, &mut |reply| println!("{reply}"))
            }
        }) {
        Ok(()) => {}
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{FlowMetaClient, ParsesMetaCommand};
    use flow_meta::Invocation;
    use flow_meta::written_before::MetaCall;

    trait ParsesTestQuery {
        fn parse_query(
            &self,
            arguments: impl Iterator<Item = String>,
        ) -> Result<meta_signal_flow::Input, String>;
    }

    impl ParsesTestQuery for FlowMetaClient {
        fn parse_query(
            &self,
            mut arguments: impl Iterator<Item = String>,
        ) -> Result<meta_signal_flow::Input, String> {
            let Some(query) = arguments.next() else {
                return Err("missing fixture".into());
            };
            if arguments.next().is_some() {
                return Err("extra fixture".into());
            }
            match self.parse_command([query].into_iter(), &FixedPlace)? {
                MetaCall::Current(Invocation { input, .. }) => Ok(input),
                MetaCall::Meta138(_) => Err("read in the form of Flow 0.95".into()),
            }
        }
    }

    /// The place a test's configuration names, read from no file.
    struct FixedPlace;

    impl flow_place::ResolvesCliPlace for FixedPlace {
        fn place_runtime(&self) -> Result<std::path::PathBuf, String> {
            Ok("/run/user/test/nexus/main".into())
        }
    }
    use datom_codec::Datomizable;
    use meta_signal_flow::{ConfigurationChange, ConfigureNexus, Input};
    use protos::{Compactable, Protosizable};

    #[test]
    fn configuration_uses_the_current_typed_nexus_change() {
        let endpoint = || meta_signal_flow::CodexEndpoint {
            client_path: flow_ethos::ClientPath("/opt/codex".into()),
            home: flow_ethos::Home("/tmp/codex".into()),
            control_socket_path: flow_ethos::ControlSocketPath("/tmp/codex.sock".into()),
            model_name_vector: vec![flow_ethos::ModelName("fixture".into())],
        };
        let nexus = ConfigureNexus {
            source_root: flow_ethos::SourceRoot("/source".into()),
            first_codex_endpoint: endpoint(),
            second_codex_endpoint: endpoint(),
            harness_profiles: flow_ethos::HarnessProfiles(vec![]),
            meta_aspects: flow_ethos::MetaAspects(vec![meta_signal_flow::Aspect::Psyche]),
            message_nexus_path_option: Some(flow_ethos::MessageNexusPath(
                "/run/message.sock".into(),
            )),

            message_nexus_binary_option: Some(flow_ethos::MessageNexusBinary(
                "/opt/message-nexus".into(),
            )),

            curriculum_nexus_path: meta_signal_flow::CurriculumNexusPath(
                "/fixture/curriculum.sock".into(),
            ),
            lease: flow_ethos::Lease(60),
            presentation_prompt_option: None,
            herdr_session_name: signal_flow::HerdrSessionName("new-seat".into()),
            herdr_config_root: meta_signal_flow::HerdrConfigRoot("/fixture/herdr-root".into()),
        };
        let query = Input::Configure(ConfigurationChange::Nexus(nexus.clone()));
        let datom = query.datomize(vec![]).protosize().compact();
        let client = FlowMetaClient;
        let Input::Configure(ConfigurationChange::Nexus(actual)) = client
            .parse_query([datom.clone()].into_iter())
            .expect("typed Nexus Configure")
        else {
            panic!("wrong configuration variant")
        };
        assert_eq!(actual, nexus);
        assert!(
            client
                .parse_query([datom, "extra".into()].into_iter())
                .is_err()
        );
        // Sockets belong to the place. The removed fragment wire type
        // cannot silently be lowered into a different Nexus contract.
        assert!(client.parse_query(["{ [] }".into()].into_iter()).is_err());
        assert!(
            client
                .parse_query(["configure-files".into(), "/tmp/old".into()].into_iter())
                .is_err()
        );
    }

    #[test]
    fn a_family_declaration_is_one_inline_datom_carrying_the_whole_family() {
        let client = FlowMetaClient;
        let datom = "Configure.Metaflows.[ { { Field core Astra } { Operation CoreAstra } None [ AgentsMd SkillListing ] [ spirit:core:0 ] [] Regular Default OneShot Automatic «» [] Default } { { Psyche flow Opus } { Design FlowOpus } None [ SkillTool WorkflowTool ClaudeMd ] [ spirit:core:0 ] [] Regular Default OneShot Automatic «» [] Default } ]";
        let query = client
            .parse_query([datom.to_owned()].into_iter())
            .expect("Metaflows declaration parses");
        let Input::Configure(ConfigurationChange::Metaflows(metaflows)) = &query else {
            panic!("a Metaflows declaration must stay one Configure query")
        };
        assert_eq!(metaflows.len(), 2);
        assert_eq!(
            metaflows[0].leave_outs.0,
            [
                signal_flow::LeaveOut(flow_ethos::FeatureName("AgentsMd".to_string())),
                signal_flow::LeaveOut(flow_ethos::FeatureName("SkillListing".to_string()))
            ]
        );
        assert_eq!(query.datomize(vec![]).protosize().compact(), datom);
        // The leave-out family is gone: a permaflow carries its own.
        assert!(
            client
                .parse_query(
                    [
                        "Configure.LeaveOuts.[ { { Psyche flow Opus } Claude [ SkillTool ClaudeMd ] } ]"
                            .to_owned()
                    ]
                    .into_iter()
                )
                .is_err()
        );
        // One value of one permaflow is one inline datom too.
        let amend = "Configure.Amend.{ { Code FlowZero } Add.LeaveOut.GitInstructions }";
        let query = client
            .parse_query([amend.to_owned()].into_iter())
            .expect("Amend parses");
        assert!(matches!(
            &query,
            Input::Configure(ConfigurationChange::Amend(_))
        ));
        assert_eq!(query.datomize(vec![]).protosize().compact(), amend);
        // Reconfigure is not a request: Configure.Nexus replaces the Nexus.
        assert!(
            client
                .parse_query(["Reconfigure.{ /home/li/primary }".to_owned()].into_iter())
                .is_err()
        );
    }

    /// The text of a call as the current form fails to read it.
    fn current_form_error(text: &str) -> String {
        use datom_codec::{Actualizing, Budget, Potential};
        let mut budget = Budget {
            remaining: 65_536,
            reader: protos::ReaderBudget::try_from(65_536).expect("a constant reader budget"),
            depth: 0,
            maximum_depth: 1_024,
        };
        let error = Potential::<Input>::from(text.to_owned())
            .actualize(&mut budget)
            .expect_err("the current form does not read it");
        format!("invalid Flow meta Input: {error:?}")
    }

    #[test]
    fn the_form_of_flow_0_95_is_read_as_meta_0_138() {
        let client = FlowMetaClient;
        let old_text = "Configure.Amend.{ Code.FlowZero Add.LeaveOut.GitInstructions }";
        let MetaCall::Meta138(invocation) = client
            .parse_command([old_text.to_owned()].into_iter(), &FixedPlace)
            .expect("the form of Flow 0.95 reads")
        else {
            panic!("not read as meta 0.138");
        };
        assert_eq!(
            invocation.meta_socket_path,
            flow_ethos::MetaSocketPath("/run/user/test/nexus/main/flow-meta.sock".into())
        );
        // It is the frozen contract's own Input, and its own codec writes the
        // text back.
        assert!(matches!(
            &invocation.input,
            meta_signal_flow_138::Input::Configure(
                meta_signal_flow_138::ConfigurationChange::Amend(_)
            )
        ));
        assert_eq!(
            invocation.input.datomize(vec![]).protosize().compact(),
            old_text
        );
        // The current form of the same call is read as current.
        assert!(matches!(
            client.parse_command(
                ["Configure.Amend.{ { Code FlowZero } Add.LeaveOut.GitInstructions }".to_owned()]
                    .into_iter(),
                &FixedPlace
            ),
            Ok(MetaCall::Current(_))
        ));
    }

    #[test]
    fn a_text_in_neither_form_reports_the_current_forms_error() {
        let client = FlowMetaClient;
        for text in [
            "Configure.Amend.{",
            "Configure.Amend.{ Code Add.LeaveOut.X }",
            "Nonsense",
        ] {
            let Err(error) = client.parse_command([text.to_owned()].into_iter(), &FixedPlace)
            else {
                panic!("{text} reads");
            };
            assert_eq!(error, current_form_error(text), "{text}");
        }
    }

    /// One meta 0.138 exchange against a fixture Nexus that greets as 0.138
    /// and answers `reply`: the query it read, and the text printed.
    fn exchange_in_0_138(
        input: meta_signal_flow_138::Input,
        reply: meta_signal_flow_138::Output,
    ) -> (meta_signal_flow_138::Input, Vec<String>) {
        use super::CallsMeta138;
        use flow_meta::written_before::Invocation138;
        use signal::Contracted;
        use std::io::{Read, Write};
        let directory = tempfile::tempdir().unwrap();
        let socket = directory.path().join("meta.sock");
        let listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
        let server = std::thread::spawn(move || {
            let (mut peer, _) = listener.accept().unwrap();
            let mut length = [0_u8; 4];
            peer.read_exact(&mut length).unwrap();
            let mut frame = vec![0_u8; u32::from_be_bytes(length) as usize];
            peer.read_exact(&mut frame).unwrap();
            let greeting =
                rkyv::from_bytes::<signal::Handshake, rkyv::rancor::Error>(&frame).unwrap();
            let receipt = rkyv::to_bytes::<rkyv::rancor::Error>(
                &meta_signal_flow_138::Input::receipt(&greeting),
            )
            .unwrap();
            peer.write_all(&(receipt.len() as u32).to_be_bytes())
                .unwrap();
            peer.write_all(&receipt).unwrap();
            peer.read_exact(&mut length).unwrap();
            let mut query = vec![0_u8; u32::from_be_bytes(length) as usize];
            peer.read_exact(&mut query).unwrap();
            let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&reply).unwrap();
            peer.write_all(&(bytes.len() as u32).to_be_bytes()).unwrap();
            peer.write_all(&bytes).unwrap();
            rkyv::from_bytes::<meta_signal_flow_138::Input, rkyv::rancor::Error>(&query).unwrap()
        });
        let invocation = Invocation138 {
            meta_socket_path: flow_ethos::MetaSocketPath(socket.to_string_lossy().into_owned()),
            input,
        };
        let mut printed = Vec::new();
        FlowMetaClient
            .call_meta_138(&invocation, &mut |text| printed.push(text))
            .unwrap();
        (server.join().unwrap(), printed)
    }

    #[test]
    fn a_call_in_0_138_greets_as_0_138_and_prints_a_name_free_reply_in_the_current_form() {
        let (read, printed) = exchange_in_0_138(
            meta_signal_flow_138::Input::Hold,
            meta_signal_flow_138::Output::Held,
        );
        assert_eq!(read, meta_signal_flow_138::Input::Hold);
        // The current codec prints the equal current reply, word for word.
        assert_eq!(
            printed,
            vec![
                meta_signal_flow::Output::Held
                    .datomize(vec![])
                    .protosize()
                    .compact()
            ]
        );
    }

    #[test]
    fn renew_and_restart_are_the_meta_surface_s_own() {
        // The meta surface renews an Address, the override panel's input at
        // its root, and restarts a flow, a protected Address's included.
        let client = FlowMetaClient;
        assert_eq!(
            client
                .parse_query(["Renew.{ Mind flow Sol }".to_owned()].into_iter())
                .expect("Renew parses"),
            Input::Renew(signal_flow::Address {
                aspect: signal_flow::Aspect::Mind,
                topic: flow_ethos::Topic("flow".into()),
                model: signal_flow::Model::Sol,
            })
        );
        for gone in [
            "Refresh.{ Mind flow Sol }",
            "Override.Renew.{ Mind flow Sol }",
        ] {
            assert!(
                client.parse_query([gone.to_owned()].into_iter()).is_err(),
                "{gone} is no meta input: Renew stands at the root"
            );
        }
    }

    #[test]
    fn meta_harness_reset_is_a_faculty_and_legacy_text_is_not_forwarded() {
        let client = FlowMetaClient;
        assert!(matches!(
            client.parse_command(
                ["HarnessReset.{ Design System }".to_owned()].into_iter(),
                &FixedPlace
            ),
            Ok(MetaCall::Current(Invocation {
                input: Input::HarnessReset(_),
                ..
            }))
        ));
        for retired in ["Restart.c1a0de", "HarnessReset.c1a0de"] {
            assert!(
                client
                    .parse_command([retired.to_owned()].into_iter(), &FixedPlace)
                    .is_err()
            );
        }
    }

    #[test]
    fn type_message_is_one_inline_datom_carrying_a_typed_message() {
        let client = FlowMetaClient;
        let Input::TypeMessage(request) = client
            .parse_query(
                ["TypeMessage.{ m-7f3a2c:7d41e0:0 7d41e0 Soft.{ Notification Text.«Stage 1 is deployed; run the tier tests.» } }".into()]
                    .into_iter(),
            )
            .expect("TypeMessage datom parses")
        else {
            panic!("TypeMessage datom must stay a TypeMessage query")
        };
        assert_eq!(
            request.typing_idempotency_key,
            meta_signal_flow::TypingIdempotencyKey("m-7f3a2c:7d41e0:0".into())
        );
        assert_eq!(request.flow_id, flow_ethos::FlowId("7d41e0".into()));
        assert!(matches!(
            request.message,
            meta_signal_flow::Message::Soft(_)
        ));
    }

    #[test]
    fn thirty_one_printed_metaflows_roundtrip_without_head_whitespace() {
        use super::ParsesMetaDatom;
        use meta_signal_flow::{ConfigurationSnapshot, ConfigureMetaflow, Output};
        use signal_flow::{Address, Aspect, FlowKind, Model, ToolSet};
        let endpoint = || meta_signal_flow::CodexEndpoint {
            client_path: flow_ethos::ClientPath("/opt/codex".into()),
            home: flow_ethos::Home("/tmp/codex".into()),
            control_socket_path: flow_ethos::ControlSocketPath("/tmp/codex.sock".into()),
            model_name_vector: vec![flow_ethos::ModelName("fixture".into())],
        };
        let rows: Vec<_> = (0..31)
            .map(|index| ConfigureMetaflow {
                faculty: flow_ethos::Faculty {
                    role: flow_ethos::Role::Code,
                    domain: <flow_ethos::Domain as flow_ethos::OpenEnum>::named(
                        &format!("Printer{index}"),
                        (),
                    )
                    .unwrap(),
                },
                effort: meta_signal_flow::Effort::Default,
                root_option: None,
                leave_outs: signal_flow::LeaveOuts(match index % 2 {
                    0 => vec![],
                    _ => vec![signal_flow::LeaveOut(flow_ethos::FeatureName(
                        "AgentsMd".to_string(),
                    ))],
                }),
                address: Address {
                    aspect: Aspect::Mind,
                    topic: flow_ethos::Topic(format!("printer{index}")),
                    model: Model::Sol,
                },
                system_modules: signal_flow::SystemModules(vec![signal_flow::ModuleIdentity(
                    "spirit:core:0".into(),
                )]),
                prompt_modules: signal_flow::PromptModules(vec![]),
                flow_kind: FlowKind::Regular,
                tool_set: match index % 3 {
                    0 => ToolSet::Default,
                    1 => ToolSet::Explicit(vec![]),
                    _ => ToolSet::Explicit(vec!["Bash".into(), "ToolSearch".into()]),
                },
                continuity: meta_signal_flow::Continuity::OneShot,
                refresh_mode: meta_signal_flow::RefreshMode::Automatic,
                purpose: meta_signal_flow::Purpose(format!("Prints page {index}.")),
                records: meta_signal_flow::Records(vec![]),
            })
            .collect();
        let snapshot = ConfigurationSnapshot {
            configured_codex_endpoints: meta_signal_flow::ConfiguredCodexEndpoints(Vec::new()),
            configured_codex_endpoint_selections:
                meta_signal_flow::ConfiguredCodexEndpointSelections(Vec::new()),
            configured_default_codex_endpoint: meta_signal_flow::ConfiguredDefaultCodexEndpoint(
                None,
            ),
            configured_model_efforts: meta_signal_flow::ConfiguredModelEfforts(vec![]),
            configured_nexus: meta_signal_flow::ConfiguredNexus(ConfigureNexus {
                source_root: flow_ethos::SourceRoot("/source".into()),
                first_codex_endpoint: endpoint(),
                second_codex_endpoint: endpoint(),
                harness_profiles: flow_ethos::HarnessProfiles(vec![]),
                meta_aspects: flow_ethos::MetaAspects(vec![Aspect::Psyche]),
                message_nexus_path_option: Some(flow_ethos::MessageNexusPath(
                    "/run/message.sock".into(),
                )),

                message_nexus_binary_option: Some(flow_ethos::MessageNexusBinary(
                    "/opt/message-nexus".into(),
                )),

                curriculum_nexus_path: meta_signal_flow::CurriculumNexusPath(
                    "/fixture/curriculum.sock".into(),
                ),
                lease: flow_ethos::Lease(60),
                presentation_prompt_option: None,
                herdr_session_name: signal_flow::HerdrSessionName("new-seat".into()),
                herdr_config_root: meta_signal_flow::HerdrConfigRoot("/fixture/herdr-root".into()),
            }),
            configured_models: meta_signal_flow::ConfiguredModels(vec![]),
            configured_thresholds: meta_signal_flow::ConfiguredThresholds(vec![]),
            configured_send_servers: meta_signal_flow::ConfiguredSendServers(vec![]),
            configured_metaflows: meta_signal_flow::ConfiguredMetaflows(rows.clone()),
            configured_harness_flags: meta_signal_flow::ConfiguredHarnessFlags(vec![]),
            configured_investigation: meta_signal_flow::ConfiguredInvestigation(None),
            configured_default_minutes: meta_signal_flow::ConfiguredDefaultMinutes(
                flow_ethos::Minutes(30),
            ),
            configured_heartbeat: meta_signal_flow::ConfiguredHeartbeat(None),
            configured_protected_addresses: meta_signal_flow::ConfiguredProtectedAddresses(vec![]),
            configured_handover_policies: meta_signal_flow::ConfiguredHandoverPolicies(
                meta_signal_flow::HandoverPoliciesConfiguration::Unconfigured,
            ),
            configured_handover_archive: meta_signal_flow::ConfiguredHandoverArchive(
                meta_signal_flow::HandoverArchiveConfiguration::Unconfigured,
            ),
            configured_handover_count: meta_signal_flow::ConfiguredHandoverCount(
                meta_signal_flow::HandoverCountConfiguration::Unconfigured,
            ),
            configured_publication_deadline: meta_signal_flow::ConfiguredPublicationDeadline(
                meta_signal_flow::Duration(60_000),
            ),
            configured_counters: meta_signal_flow::ConfiguredCounters(
                meta_signal_flow::ConfigureCounters {
                    logical_delivery: meta_signal_flow::LogicalDelivery(1),
                    queue_attempt: meta_signal_flow::QueueAttempt(3),
                    send_outcome: meta_signal_flow::SendOutcome(1),
                },
            ),
            configured_request_id_draws: meta_signal_flow::ConfiguredRequestIdDraws(
                meta_signal_flow::DrawBound(64),
            ),
            configured_announcement_tries: meta_signal_flow::ConfiguredAnnouncementTries(
                meta_signal_flow::TryBound(3),
            ),
            configured_harness_hook: meta_signal_flow::ConfiguredHarnessHook(
                meta_signal_flow::HarnessHookConfiguration::Unconfigured,
            ),
            configured_context_warning_policies: meta_signal_flow::ConfiguredContextWarningPolicies(
                vec![],
            ),
            configured_harness_hook_events: meta_signal_flow::ConfiguredHarnessHookEvents(vec![]),
            successor_recovery_text: meta_signal_flow::SuccessorRecoveryText(String::new()),
            configured_ended_turn_retention: meta_signal_flow::ConfiguredEndedTurnRetention(
                meta_signal_flow::TurnRetentionBound(64),
            ),
            configured_waits: meta_signal_flow::ConfiguredWaits(
                [
                    (meta_signal_flow::WaitName::AgentStart, 30_000),
                    (meta_signal_flow::WaitName::PaneReady, 5_000),
                    (meta_signal_flow::WaitName::HerdrReply, 30_000),
                    (meta_signal_flow::WaitName::CurriculumExchange, 30_000),
                    (meta_signal_flow::WaitName::PaneTitle, 10_000),
                    (meta_signal_flow::WaitName::AgentRest, 30_000),
                    (meta_signal_flow::WaitName::PromptSubmission, 5_000),
                    (meta_signal_flow::WaitName::PaneRender, 1_000),
                ]
                .into_iter()
                .map(|(wait_name, milliseconds)| meta_signal_flow::StepWait {
                    wait_name,
                    duration: meta_signal_flow::Duration(milliseconds),
                })
                .collect(),
            ),
            configured_ancestry_limit: meta_signal_flow::ConfiguredAncestryLimit(
                meta_signal_flow::AncestorBound(64),
            ),
            configured_readiness_lines: meta_signal_flow::ConfiguredReadinessLines(
                meta_signal_flow::LineBound(50),
            ),
            task_reminder_text: meta_signal_flow::TaskReminderText(
                "The task to {faculty} has no Done after {minutes} minutes.".into(),
            ),
        };
        let printed = Output::Configuration(snapshot)
            .datomize(vec![])
            .protosize()
            .compact();
        assert!(!printed.contains("Explicit. ["), "{printed}");
        let Output::Configuration(parsed) =
            FlowMetaClient::parse_datom::<Output>(printed, "printed configuration").unwrap()
        else {
            panic!("wrong response")
        };
        let query = Input::Configure(ConfigurationChange::Metaflows(
            parsed.configured_metaflows.0,
        ));
        let text = query.datomize(vec![]).protosize().compact();
        let client = FlowMetaClient;
        let Input::Configure(ConfigurationChange::Metaflows(actual)) =
            client.parse_query([text].into_iter()).unwrap()
        else {
            panic!("wrong configure")
        };
        assert_eq!(actual, rows);
    }
}
