// The Matrix as it is stored, recorded for a pin move.
//
// One corpus of named values, one of the stored type of every typed Matrix table
// among them, is written two ways, as it is stored: the rkyv bytes the engine
// writes for a row, and the Datom text Flow prints where it stores text (the
// DeliverCall key, and the Deliver and Send requests whose SHA-256 is kept).
// The goldens under tests/fixtures/pin-move/ hold both, one line per entry:
// archived-0.98.txt and datom-0.98.txt at the pins the source stands at;
// archived-0.96.txt and datom-0.96.txt, kept as the record of 0.96 and 0.97
// (extended with the entry 0.97 added); archived-0.93.txt and datom-0.93.txt,
// kept as the record of 0.93 (extended with the entries 0.94, 0.95 and 0.97
// added, and the same bytes and text at the faculty names of 0.95); and
// archived-0.92.txt and datom-0.92.txt, kept as the record of 0.92, with
// archived-0.92-added.txt, the 0.92 bytes of the entries the corpus gained
// after that record was made. A move that changes an entry that is already
// recorded keeps the record before it and adds the goldens of the format it
// makes. The tests name every entry whose bytes or text differ between two
// records, and declare them; every row of a family a move upgrades is also
// read as its frozen record, upgraded and archived, and compared with the
// golden of the format after it.
//
// At 0.98 a faculty's name stands wherever a row held an Address. Each entry
// keeps the name it had in the record of 0.96, so it draws the words it drew
// there, and draws an Address's three words where it held one: the faculty
// that stands there is the one the corpus's directory names for that
// Address, and so the row the upgrade makes of the record's row. 0.98 also
// tracks no request: a Task draws the minutes it drew and drops them, a
// request id keeps its binding and drops its state, and the rows of the
// families that tracked requests are gone, as the upgrade drops them.
//
// FLOW_PIN_MOVE_CORPUS_WRITE=1 writes the 0.98 goldens; without it the test
// compares every entry and fails naming every one that differs.
//
// The module stands inside the store (see memory_bytes.rs), so the records
// whose fields only the store sees are built from here too.

use crate::generated::memory as m;
use crate::generated::send_tool as st;
use crate::generated::starter::{LaunchedRecord, ReplacedRecord};
use datom_codec::{Datomizable, OpenEnum, OpenEnumRegistering};
use flow_ethos as fe;
use meta_signal_flow as msf;
use protos::{Compactable, Protosizable};
use rkyv::rancor;
use signal_flow as sf;
use std::cell::Cell;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// The goldens of the pins this source stands at: flow-nexus 0.98.
const GOLDEN_ARCHIVED: &str = "archived-0.98.txt";
const GOLDEN_DATOM: &str = "datom-0.98.txt";
/// The record of 0.96, kept as it was written at the pins of 0.96 and
/// extended at 0.97 with the entry that format added: what the source
/// archived and printed at 0.96 and 0.97, a faculty's name an Address of
/// three fields wherever a row named one.
const RECORD_ARCHIVED_096: &str = "archived-0.96.txt";
const RECORD_DATOM_096: &str = "datom-0.96.txt";
/// The record of 0.93, kept as it was written at the pins of 0.93 and
/// extended at 0.94, 0.95 and 0.97 with the entries those formats added: what the
/// source archived and printed from 0.93 to 0.95, a faculty's name a Role
/// carrying its Domain.
const RECORD_ARCHIVED_093: &str = "archived-0.93.txt";
const RECORD_DATOM_093: &str = "datom-0.93.txt";
/// The record of 0.92, kept as it was written at the old pins: what the
/// source at 0.92 archived and printed, for the corpus it had.
const RECORD_ARCHIVED_092: &str = "archived-0.92.txt";
const RECORD_DATOM_092: &str = "datom-0.92.txt";
/// The 0.92 bytes of the entries the corpus gained after the record was
/// made, archived by the frozen 0.92 types 0.93 to 0.97 kept, which archived
/// as 0.92 did.
const RECORD_ADDED_ARCHIVED_092: &str = "archived-0.92-added.txt";
const WRITE_VARIABLE: &str = "FLOW_PIN_MOVE_CORPUS_WRITE";

/// Strings that exercise the printer, in the order the corpus hands them out:
/// empty, a plain word, words with spaces, each delimiter alone, an unbalanced
/// guillemet each way, a backslash, a newline, and all of them together.
const TEXTS: [&str; 14] = [
    "",
    "plain",
    "two words here",
    "paren ( and ) pair",
    "double ⟦ bracket ⟧ pair",
    "guillemet « and » pair",
    "brace { and } pair",
    "square [ and ] with dot . end",
    "line one\nline two",
    "unbalanced « open",
    "unbalanced » close",
    "back\\slash and \"quote\"",
    "all ( ) ⟦ ⟧ « » { } [ ] . together",
    "x",
];

const NUMBERS: [i64; 8] = [0, 1, 7, 255, 65_536, 1_800_000_000, -1, i64::MAX];

/// One variant of an enum under test: its name, and how it is built from the
/// words an entry draws.
type Case<Variant> = (&'static str, fn(&Words) -> Variant);

/// The strings and numbers one entry draws, in turn. Each entry starts at a
/// place its own name fixes, so adding an entry moves no other entry's values.
struct Words {
    text: Cell<usize>,
    number: Cell<usize>,
    pick: Cell<usize>,
}

impl Words {
    fn named(name: &str) -> Self {
        let start = name.bytes().fold(17usize, |sum, byte| {
            sum.wrapping_mul(31).wrapping_add(byte as usize)
        });
        Self {
            text: Cell::new(start % TEXTS.len()),
            number: Cell::new(start % NUMBERS.len()),
            pick: Cell::new(start % 7),
        }
    }

    fn text(&self) -> String {
        let at = self.text.get();
        self.text.set(at + 1);
        TEXTS[at % TEXTS.len()].to_owned()
    }

    fn number(&self) -> i64 {
        let at = self.number.get();
        self.number.set(at + 1);
        NUMBERS[at % NUMBERS.len()]
    }

    fn flag(&self) -> bool {
        self.pick(2) == 0
    }

    fn pick(&self, of: usize) -> usize {
        let at = self.pick.get();
        self.pick.set(at + 1);
        at % of
    }
}

/// What the engine does to a row: the same call and configuration
/// (memory-engine/src/engine.rs, `versioned_record_payload`).
trait ArchivesRow:
    Sized
    + for<'a> rkyv::Serialize<
        rkyv::api::high::HighSerializer<
            rkyv::util::AlignedVec,
            rkyv::ser::allocator::ArenaHandle<'a>,
            rancor::Error,
        >,
    >
{
    fn archived_hex(&self) -> String {
        let bytes = rkyv::to_bytes::<rancor::Error>(self).expect("the row archives");
        bytes.iter().map(|byte| format!("{byte:02x}")).collect()
    }
}

impl<Row> ArchivesRow for Row where
    Row: for<'a> rkyv::Serialize<
            rkyv::api::high::HighSerializer<
                rkyv::util::AlignedVec,
                rkyv::ser::allocator::ArenaHandle<'a>,
                rancor::Error,
            >,
        >
{
}

/// The text Flow stores: logical_delivery.rs, metaflow.rs and sending.rs print
/// every value this way.
trait PrintsStoredText: Datomizable {
    fn stored_text(&self) -> String {
        self.datomize(Vec::new()).protosize().compact()
    }
}

impl<Value> PrintsStoredText for Value where Value: Datomizable {}

/// A value of the real type, got through the bytes of a mirror of its
/// layout: for a record whose fields only its own module sees.
trait ReadsMirror {
    fn from_mirror<Mirror: ArchivesRow>(mirror: &Mirror) -> Self;
}

impl<Real> ReadsMirror for Real
where
    Real: rkyv::Archive,
    Real::Archived: rkyv::Deserialize<Real, rkyv::api::high::HighDeserializer<rancor::Error>>
        + for<'a> rkyv::bytecheck::CheckBytes<rkyv::api::high::HighValidator<'a, rancor::Error>>,
{
    fn from_mirror<Mirror: ArchivesRow>(mirror: &Mirror) -> Self {
        let bytes = rkyv::to_bytes::<rancor::Error>(mirror).expect("the mirror archives");
        rkyv::from_bytes::<Real, rancor::Error>(&bytes).expect("the mirror reads as the record")
    }
}

struct Entry {
    name: String,
    archived: Option<String>,
    datom: Option<String>,
}

#[derive(Default)]
struct Corpus {
    entries: Vec<Entry>,
}

impl Corpus {
    fn add(&mut self, name: &str, archived: Option<String>, datom: Option<String>) {
        assert!(
            !name.contains(' '),
            "an entry's name holds no space: {name}"
        );
        assert!(
            !self.entries.iter().any(|entry| entry.name == name),
            "two entries are named {name}"
        );
        self.entries.push(Entry {
            name: name.to_owned(),
            archived,
            datom,
        });
    }

    /// A row that has bytes and no Datom codec.
    fn row<Row: ArchivesRow>(&mut self, name: &str, build: impl FnOnce(&Words) -> Row) {
        let row = build(&Words::named(name));
        self.add(name, Some(row.archived_hex()), None);
    }

    /// A row that has bytes and Datom text.
    fn row_text<Row: ArchivesRow + Datomizable>(
        &mut self,
        name: &str,
        build: impl FnOnce(&Words) -> Row,
    ) {
        let row = build(&Words::named(name));
        self.add(name, Some(row.archived_hex()), Some(row.stored_text()));
    }

    /// A value that is only text where Flow stores it.
    fn text<Value: Datomizable>(&mut self, name: &str, build: impl FnOnce(&Words) -> Value) {
        let value = build(&Words::named(name));
        self.add(name, None, Some(value.stored_text()));
    }
}

// ---- the small values the records are made of ----

/// The roles and domains of the corpus's faculties: the role by the Aspect a
/// 0.97 Address held (Psyche, Mind, Field), the domain by its model (Fable,
/// Opus, Sonnet, Haiku, Astra, Sol, Luna, Terra). Fixed words and added
/// words both stand among them.
const ROLE_WORDS: [&str; 3] = ["Design", "Code", "Assistance"];
const DOMAIN_WORDS: [&str; 8] = [
    "System", "Opus", "Sonnet", "Haiku", "Astra", "Sol", "Luna", "Terra",
];

/// The faculty the corpus's directory names for the Address of `aspect` and
/// `model`, whatever its topic.
fn directory_faculty(aspect: usize, model: usize) -> fe::Faculty {
    faculty(ROLE_WORDS[aspect], DOMAIN_WORDS[model])
}

/// A faculty's name where 0.97 held an Address: drawn as the Address was,
/// its aspect, its topic and its model, so every value after it draws what
/// it drew in the record of 0.96; the name is the one the directory gives
/// that Address.
fn faculty_at(words: &Words) -> fe::Faculty {
    let aspect = words.pick(3);
    let _topic = words.text();
    let model = words.pick(8);
    directory_faculty(aspect, model)
}

/// The model of an Address drawn as `faculty_at` draws it: what 0.98 keeps
/// of an Address a declaration held beside its faculty.
fn model_at(words: &Words) -> fe::Model {
    let _aspect = words.pick(3);
    let _topic = words.text();
    [
        fe::Model::Fable,
        fe::Model::Opus,
        fe::Model::Sonnet,
        fe::Model::Haiku,
        fe::Model::Astra,
        fe::Model::Sol,
        fe::Model::Luna,
        fe::Model::Terra,
    ][words.pick(8)]
    .clone()
}

/// The faculty every flow of the corpus ran as, by its flow id: what the
/// directory's flows say of it.
fn flow_faculty(flow_id: &fe::FlowId) -> fe::Faculty {
    let at = TEXTS
        .iter()
        .position(|text| *text == flow_id.0)
        .expect("a flow id of the corpus is one of its texts");
    faculty("Audit", DOMAIN_WORDS[at % DOMAIN_WORDS.len()])
}

/// The faculties of the Addresses of the given aspects, once each, in the
/// directory's order: what a 0.97 MetaAspects names.
fn faculties_of_aspects(aspects: &[usize]) -> fe::MetaFaculties {
    fe::MetaFaculties(
        aspects
            .iter()
            .flat_map(|aspect| {
                (0..DOMAIN_WORDS.len()).map(|model| directory_faculty(*aspect, model))
            })
            .collect(),
    )
}

fn flow_id(words: &Words) -> fe::FlowId {
    fe::FlowId(words.text())
}

fn request_id(words: &Words) -> fe::RequestId {
    fe::RequestId(words.text())
}

fn delivery_id(words: &Words) -> fe::DeliveryId {
    fe::DeliveryId(words.number())
}

fn process(words: &Words) -> fe::Process {
    fe::Process {
        pid: fe::Pid(words.number()),
        started: fe::Started(words.number()),
    }
}

fn launch_request_id(words: &Words) -> sf::LaunchRequestId {
    sf::LaunchRequestId(words.text())
}

fn native_session_id(words: &Words) -> sf::NativeSessionId {
    sf::NativeSessionId(words.text())
}

fn harness_kind(words: &Words) -> fe::HarnessKind {
    [fe::HarnessKind::Codex, fe::HarnessKind::Claude][words.pick(2)].clone()
}

fn sent_by(words: &Words) -> fe::SentBy {
    fe::SentBy::Sender(faculty_at(words))
}

fn herdr_route(words: &Words) -> sf::HerdrRoute {
    sf::HerdrRoute {
        herdr_session_name: sf::HerdrSessionName(words.text()),
        herdr_agent_name: sf::HerdrAgentName(words.text()),
        herdr_pane_id: sf::HerdrPaneId(words.text()),
        herdr_terminal_id: sf::HerdrTerminalId(words.text()),
    }
}

fn herdr_pane_binding(words: &Words) -> sf::HerdrPaneBinding {
    sf::HerdrPaneBinding {
        launch_request_id: launch_request_id(words),
        herdr_session_name: sf::HerdrSessionName(words.text()),
        herdr_agent_name: sf::HerdrAgentName(words.text()),
        herdr_workspace_id: sf::HerdrWorkspaceId(words.text()),
        herdr_pane_id: sf::HerdrPaneId(words.text()),
        herdr_terminal_id: sf::HerdrTerminalId(words.text()),
    }
}

fn origin(words: &Words) -> sf::Origin {
    sf::Origin::Flow(sf::FlowOrigin {
        flow_id: flow_id(words),
        session_id: sf::SessionId(words.text()),
    })
}

fn launched_record(words: &Words) -> LaunchedRecord {
    LaunchedRecord {
        flow_id: flow_id(words),
        session_id: sf::SessionId(words.text()),
        origin: origin(words),
    }
}

fn replaced_record(words: &Words) -> ReplacedRecord {
    ReplacedRecord {
        flow_id: flow_id(words),
        launched_record: launched_record(words),
    }
}

fn launch_profile(words: &Words) -> sf::LaunchProfile {
    sf::LaunchProfile {
        launch_request_id: launch_request_id(words),
        system_modules: sf::SystemModules(vec![
            sf::ModuleIdentity(words.text()),
            sf::ModuleIdentity(words.text()),
        ]),
        prompt_modules: sf::PromptModules(vec![sf::ModuleIdentity(words.text())]),
        remembering: sf::Remembering::Custom(vec![flow_id(words), flow_id(words)]),
        faculty: faculty_at(words),
        model_name: fe::ModelName(words.text()),
        effort: sf::Effort(words.text()),
        flow_id_option: Some(flow_id(words)),
        herdr_session_name: sf::HerdrSessionName(words.text()),
        leave_outs_option: Some(sf::LeaveOuts(vec![sf::LeaveOut(fe::FeatureName(
            words.text(),
        ))])),
        flow_kind: sf::FlowKind::Simplified,
        tool_set: sf::ToolSet::Explicit(vec![words.text(), words.text()]),
        instruction_prompt: sf::InstructionPrompt(words.text()),
    }
}

fn native_launch_intent(words: &Words) -> sf::NativeLaunchIntent {
    sf::NativeLaunchIntent {
        launch_request_id: launch_request_id(words),
        prompt_sha256: sf::PromptSha256(words.text()),
        system_prompt_sha256: sf::SystemPromptSha256(words.text()),
        harness_kind: harness_kind(words),
        model_name: fe::ModelName(words.text()),
        effort: sf::Effort(words.text()),
        prompt_sha256_vector: vec![sf::PromptSha256(words.text())],
    }
}

fn native_launch_binding(words: &Words) -> sf::NativeLaunchBinding {
    sf::NativeLaunchBinding {
        launch_request_id: launch_request_id(words),
        flow_id: flow_id(words),
        native_session_id: native_session_id(words),
        harness_kind: harness_kind(words),
        herdr_pane_binding: herdr_pane_binding(words),
    }
}

fn prompt_delivery_intent(words: &Words) -> sf::PromptDeliveryIntent {
    sf::PromptDeliveryIntent {
        launch_request_id: launch_request_id(words),
        prompt_sha256: sf::PromptSha256(words.text()),
        flow_id: flow_id(words),
        native_session_id: native_session_id(words),
        harness_kind: harness_kind(words),
        model_name: fe::ModelName(words.text()),
        effort: sf::Effort(words.text()),
        prompt_sha256_vector: vec![sf::PromptSha256(words.text())],
        parts_submitted: sf::PartsSubmitted(words.number()),
        stops_reported: sf::StopsReported(words.number()),
        leave_outs: sf::LeaveOuts(vec![sf::LeaveOut(fe::FeatureName(words.text()))]),
        herdr_pane_binding: herdr_pane_binding(words),
        native_transcript_boundary: sf::NativeTranscriptBoundary::Existing(
            sf::NativeTranscriptCursor {
                native_session_id: native_session_id(words),
                harness_kind: harness_kind(words),
                transcript_device: sf::TranscriptDevice(words.text()),
                transcript_inode: sf::TranscriptInode(words.text()),
                transcript_byte_offset: sf::TranscriptByteOffset(words.number()),
                transcript_prefix_sha256: sf::TranscriptPrefixSha256(words.text()),
            },
        ),
    }
}

fn native_target_receipt(words: &Words) -> sf::NativeTargetReceipt {
    sf::NativeTargetReceipt {
        launch_request_id: launch_request_id(words),
        prompt_sha256: sf::PromptSha256(words.text()),
        flow_id: flow_id(words),
        native_session_id: native_session_id(words),
        native_turn_id: sf::NativeTurnId(words.text()),
        receipt_sha256: sf::ReceiptSha256(words.text()),
        model_name: fe::ModelName(words.text()),
        effort: sf::Effort(words.text()),
        prompt_sha256_vector: vec![sf::PromptSha256(words.text())],
    }
}

fn launch_attempt(words: &Words) -> sf::LaunchAttempt {
    sf::LaunchAttempt {
        launch_request_id: launch_request_id(words),
        launch_profile: launch_profile(words),
        prompt_sha256: sf::PromptSha256(words.text()),
        origin: origin(words),
        launch_attempt_phase: sf::LaunchAttemptPhase::PromptAmbiguous,
        native_launch_intent_option: Some(native_launch_intent(words)),
        native_launch_binding_option: Some(native_launch_binding(words)),
        registration_acknowledgement_option: Some(sf::RegistrationAcknowledgement {
            launch_request_id: launch_request_id(words),
            flow_id: flow_id(words),
            native_session_id: native_session_id(words),
            herdr_pane_binding: herdr_pane_binding(words),
        }),
        prompt_delivery_intent_option: Some(prompt_delivery_intent(words)),
        prompt_delivery_result_option: Some(sf::PromptDeliveryResult::Observed(
            native_target_receipt(words),
        )),
    }
}

fn native_receipt(words: &Words) -> sf::NativeReceipt {
    sf::NativeReceipt {
        harness_kind: harness_kind(words),
        native_session_id: native_session_id(words),
        native_prompt_id: sf::NativePromptId(words.text()),
    }
}

fn lock(words: &Words) -> fe::Lock {
    fe::Lock {
        first_faculty: faculty_at(words),
        second_faculty: faculty_at(words),
        until: fe::Until(words.number()),
    }
}

fn queue_entry(words: &Words) -> fe::QueueEntry {
    fe::QueueEntry {
        delivery_id: delivery_id(words),
        request_id: request_id(words),
        sent_by: sent_by(words),
        delivery: fe::Delivery::Wake,
        message: fe::Message::MiddleAbrupt(fe::Request::Order(words.text())),
    }
}

fn metaflow(words: &Words) -> fe::Metaflow {
    fe::Metaflow {
        faculty: faculty_at(words),
        state: fe::State::Awake(flow_id(words)),
        past: fe::Past(vec![flow_id(words), flow_id(words)]),
        queue: fe::Queue(vec![queue_entry(words)]),
    }
}

fn queue_evidence(words: &Words) -> msf::QueueEvidence {
    msf::QueueEvidence::Logical(queue_entry(words))
}

fn legacy_queue_evidence(words: &Words) -> msf::QueueEvidence {
    msf::QueueEvidence::Legacy(msf::QueueEvidence_Legacy_Data {
        sent_by: sent_by(words),
        request: fe::Request::Living(fe::Living_Data {
            context: fe::Context(words.text()),
            verbatim: fe::Verbatim(words.text()),
        }),
    })
}

fn delivery_snapshot(words: &Words, delivery_state: sf::DeliveryState) -> sf::DeliverySnapshot {
    sf::DeliverySnapshot {
        delivery_cursor: sf::DeliveryCursor(words.number()),
        delivery_id: delivery_id(words),
        request_id: request_id(words),
        sent_by: sent_by(words),
        faculty: faculty_at(words),
        delivery_state,
    }
}

fn send_acceptance(words: &Words) -> sf::SendAcceptance {
    sf::SendAcceptance {
        delivery_id: delivery_id(words),
        request_id: request_id(words),
        delivery_state: sf::DeliveryState::Delivered(native_receipt(words)),
    }
}

fn process_identity(words: &Words) -> msf::ProcessIdentity {
    msf::ProcessIdentity {
        process_id: msf::ProcessId(words.number()),
        process_user_id: msf::ProcessUserId(words.number()),
        process_start_token: msf::ProcessStartToken(words.text()),
    }
}

fn resolver_identity(words: &Words) -> msf::ResolverIdentity {
    msf::ResolverIdentity {
        process_identity: process_identity(words),
        flow_id_option: Some(flow_id(words)),
    }
}

fn native_owner_proof(words: &Words) -> m::NativeOwnerProof {
    m::NativeOwnerProof {
        process_id: msf::ProcessId(words.number()),
        process_user_id: msf::ProcessUserId(words.number()),
        process_start_token: msf::ProcessStartToken(words.text()),
        host_id: m::HostId(words.text()),
        boot_id: m::BootId(words.text()),
        harness_kind: harness_kind(words),
        native_session_id: native_session_id(words),
    }
}

fn caller_identity(words: &Words) -> sf::CallerIdentity {
    let flow_id = flow_id(words);
    sf::CallerIdentity {
        faculty: flow_faculty(&flow_id),
        flow_id,
        model_name: fe::ModelName(words.text()),
    }
}

fn codex_endpoint(words: &Words) -> fe::CodexEndpoint {
    fe::CodexEndpoint {
        client_path: fe::ClientPath(words.text()),
        home: fe::Home(words.text()),
        control_socket_path: fe::ControlSocketPath(words.text()),
        model_name_vector: vec![fe::ModelName(words.text()), fe::ModelName(words.text())],
    }
}

fn harness_profile(words: &Words) -> fe::HarnessProfile {
    fe::HarnessProfile {
        harness_kind: harness_kind(words),
        command_sigil_vector: vec![fe::CommandSigil(words.text())],
        interrupt_keys: fe::InterruptKeys(vec![fe::KeyName(words.text())]),
        submit_keys: fe::SubmitKeys(vec![fe::KeyName(words.text()), fe::KeyName(words.text())]),
    }
}

fn effort(words: &Words) -> msf::Effort {
    match words.pick(3) {
        0 => msf::Effort::Default,
        1 => msf::Effort::Fable(msf::FableEffort::High),
        _ => msf::Effort::Sol(msf::SolEffort::Ultra),
    }
}

fn configure_nexus(words: &Words) -> msf::ConfigureNexus {
    msf::ConfigureNexus {
        source_root: fe::SourceRoot(words.text()),
        first_codex_endpoint: codex_endpoint(words),
        second_codex_endpoint: codex_endpoint(words),
        harness_profiles: fe::HarnessProfiles(vec![harness_profile(words)]),
        meta_faculties: faculties_of_aspects(&[0, 1]),
        message_nexus_path_option: Some(fe::MessageNexusPath(words.text())),
        message_nexus_binary_option: Some(fe::MessageNexusBinary(words.text())),
        curriculum_nexus_path: msf::CurriculumNexusPath(words.text()),
        lease: fe::Lease(words.number()),
        presentation_prompt_option: Some(msf::PresentationPrompt(words.text())),
        herdr_session_name: sf::HerdrSessionName(words.text()),
        herdr_config_root: msf::HerdrConfigRoot(words.text()),
    }
}

/// A faculty name: its role word and its domain word, each added or fixed.
fn faculty(role_word: &str, domain_word: &str) -> fe::Faculty {
    fe::Faculty {
        role: fe::Role::named(role_word, ()).expect("a role word"),
        domain: fe::Domain::named(domain_word, ()).expect("a domain word"),
    }
}

fn configure_metaflow(words: &Words) -> msf::ConfigureMetaflow {
    msf::ConfigureMetaflow {
        // The Address 0.97 declared beside the faculty: its model is the
        // declaration's model now.
        model: model_at(words),
        faculty: faculty("Review", "Gardening"),
        root_option: Some(msf::Root(words.text())),
        leave_outs: sf::LeaveOuts(vec![sf::LeaveOut(fe::FeatureName(words.text()))]),
        system_modules: sf::SystemModules(vec![sf::ModuleIdentity(words.text())]),
        prompt_modules: sf::PromptModules(vec![sf::ModuleIdentity(words.text())]),
        flow_kind: sf::FlowKind::Regular,
        tool_set: sf::ToolSet::Explicit(vec![words.text()]),
        continuity: msf::Continuity::Maintained,
        refresh_mode: msf::RefreshMode::Manual,
        purpose: msf::Purpose(words.text()),
        records: msf::Records(vec![msf::RecordPath(words.text())]),
        effort: effort(words),
    }
}

fn background_work(words: &Words) -> sf::BackgroundWork {
    sf::BackgroundWork(vec![sf::BackgroundTask {
        background_task_id: sf::BackgroundTaskId(words.text()),
        background_task_kind: sf::BackgroundTaskKind::Other(words.text()),
        background_task_status: sf::BackgroundTaskStatus(words.text()),
        description: sf::Description(words.text()),
    }])
}

fn section(words: &Words) -> sf::Section {
    sf::Section {
        title: sf::Title(words.text()),
        description: sf::Description(words.text()),
        body: sf::Body(words.text()),
    }
}

fn touch(words: &Words) -> sf::Touch {
    sf::Touch::Known(sf::Known_Data {
        flow_id: flow_id(words),
        tokens: sf::Tokens(words.number()),
        timestamp: sf::Timestamp(words.number()),
    })
}

fn seat_evidence(words: &Words) -> sf::SeatEvidence {
    sf::SeatEvidence {
        seat_pane_option: Some(sf::SeatPane {
            herdr_session_name: sf::HerdrSessionName(words.text()),
            herdr_pane_id: sf::HerdrPaneId(words.text()),
        }),
        pane_label_option: Some(sf::PaneLabel(words.text())),
        native_session_id_option: Some(native_session_id(words)),
        observed_at: sf::ObservedAt(words.number()),
        process: process(words),
    }
}

fn native_delivery_receipt(words: &Words) -> m::NativeDeliveryReceipt {
    m::NativeDeliveryReceipt {
        native_request_id: m::NativeRequestId(words.number()),
        thread_id: m::ThreadId(words.text()),
        turn_id: m::TurnId(words.text()),
        native_receipt_text: m::NativeReceiptText(words.text()),
    }
}

fn queue_resolution_record(words: &Words) -> msf::QueueResolutionRecord {
    msf::QueueResolutionRecord {
        queue_resolution_outcome: msf::QueueResolutionOutcome::Delivered,
        resolver_identity: resolver_identity(words),
        queue_resolution_reason: msf::QueueResolutionReason(words.text()),
        unix_seconds: msf::UnixSeconds(words.number()),
    }
}

fn sendable_requests(words: &Words) -> Vec<(&'static str, sf::SendableRequest)> {
    vec![
        ("Order", sf::SendableRequest::Order(words.text())),
        ("Question", sf::SendableRequest::Question(words.text())),
        (
            "Living",
            sf::SendableRequest::Living(sf::SendableRequest_Living_Data {
                context: fe::Context(words.text()),
                verbatim: fe::Verbatim(words.text()),
            }),
        ),
        (
            "Result",
            sf::SendableRequest::Result(sf::SendableRequest_Result_Data {
                request_id: request_id(words),
                string: words.text(),
            }),
        ),
        ("Notice", sf::SendableRequest::Notice(words.text())),
        (
            "Task",
            // The minutes the record's Task drew, which 0.98 drops: drawn
            // still, so every later word is the one the record holds.
            sf::SendableRequest::Task({
                words.number();
                words.text()
            }),
        ),
        (
            "Done",
            sf::SendableRequest::Done(sf::SendableRequest_Done_Data {
                request_id: request_id(words),
                string: words.text(),
            }),
        ),
    ]
}

// ---- the rejections and the outcomes stored by their variants ----

/// Every variant of StartRejection, named by an exhaustive match so a variant
/// the corpus lacks does not compile.
fn start_rejections(words: &Words) -> Vec<(&'static str, sf::StartRejection)> {
    let rejections = vec![
        sf::StartRejection::CompositionRefused(
            sf::CompositionRefusal::RecoveryPredecessorMismatch(
                sf::RecoveryPredecessorMismatch_Data {
                    first_faculty: faculty_at(words),
                    second_faculty: faculty_at(words),
                    first_flow_id: flow_id(words),
                    second_flow_id: flow_id(words),
                    third_flow_id: flow_id(words),
                },
            ),
        ),
        sf::StartRejection::MalformedHarnessFlags(sf::HarnessFlagsRefusal::TrailingEscape),
        sf::StartRejection::LaunchRequestConflict,
        sf::StartRejection::LaunchPersistenceRefused,
        sf::StartRejection::NativeLaunchRefused(sf::NativeLaunchRefusal {
            native_launch_stage: sf::NativeLaunchStage::Spawn,
            native_launch_failure: sf::NativeLaunchFailure::NativeSessionMissing,
        }),
        sf::StartRejection::BindingRefused(sf::BindingRefusal::NotReady),
        sf::StartRejection::RegistrationRefused(sf::RegistrationRefusal::NativeTarget(
            sf::NativeTargetRefusal::PaneMismatch,
        )),
        sf::StartRejection::IntentPersistenceRefused,
        sf::StartRejection::OriginUnavailable,
        sf::StartRejection::FacultyAwake,
        sf::StartRejection::ContextRefused(sf::ContextRefusal::ComposerRejected(words.text())),
        sf::StartRejection::LeaveOutRefused(sf::LeaveOutRefusal(sf::LeaveOut(fe::FeatureName(
            words.text(),
        )))),
        sf::StartRejection::HarnessSpawnRefused(sf::HarnessSpawnRefusal {
            spawn_refusal_cause: sf::SpawnRefusalCause::Herdr(sf::HerdrRefusal {
                herdr_error_code_option: Some(sf::HerdrErrorCode(words.text())),
                herdr_error_message: sf::HerdrErrorMessage(words.text()),
            }),
            opened_thread_option: Some(sf::OpenedThread {
                native_session_id: native_session_id(words),
                first_turn: sf::FirstTurn::Unanswered,
                thread_archive: sf::ThreadArchive::ArchiveRefused,
            }),
        }),
        sf::StartRejection::ModelRefused(sf::ModelRefusal::Differs(fe::ModelName(words.text()))),
        sf::StartRejection::Undeclared,
    ];
    // The rejection 0.98 took away, named as the record of 0.96 named it and
    // drawing what it drew: the row 0.98 makes of it holds the rejection it
    // is read as.
    let topic_refused = {
        let _topic = words.text();
        sf::StartRejection::Undeclared
    };
    let rest = vec![
        sf::StartRejection::ToolCatalogRefused(tool_catalog_refusal(words)),
        sf::StartRejection::ParkedLaunchDropped,
        sf::StartRejection::StartRequired,
    ];
    let mut named: Vec<(&'static str, sf::StartRejection)> =
        rejections.into_iter().map(named_rejection).collect();
    named.push(("TopicRefused", topic_refused));
    named.extend(rest.into_iter().map(named_rejection));
    named
}

/// A start rejection with the name the corpus enters it by: its variant's,
/// as the record of 0.96 named it.
fn named_rejection(rejection: sf::StartRejection) -> (&'static str, sf::StartRejection) {
    let name = match &rejection {
        sf::StartRejection::CompositionRefused(_) => "CompositionRefused",
        sf::StartRejection::MalformedHarnessFlags(_) => "MalformedHarnessFlags",
        sf::StartRejection::LaunchRequestConflict => "LaunchRequestConflict",
        sf::StartRejection::LaunchPersistenceRefused => "LaunchPersistenceRefused",
        sf::StartRejection::NativeLaunchRefused(_) => "NativeLaunchRefused",
        sf::StartRejection::BindingRefused(_) => "BindingRefused",
        sf::StartRejection::RegistrationRefused(_) => "RegistrationRefused",
        sf::StartRejection::IntentPersistenceRefused => "IntentPersistenceRefused",
        sf::StartRejection::OriginUnavailable => "OriginUnavailable",
        sf::StartRejection::FacultyAwake => "AddressAwake",
        sf::StartRejection::ContextRefused(_) => "ContextRefused",
        sf::StartRejection::LeaveOutRefused(_) => "LeaveOutRefused",
        sf::StartRejection::HarnessSpawnRefused(_) => "HarnessSpawnRefused",
        sf::StartRejection::ModelRefused(_) => "ModelRefused",
        sf::StartRejection::Undeclared => "Undeclared",
        sf::StartRejection::ToolCatalogRefused(_) => "ToolCatalogRefused",
        sf::StartRejection::ParkedLaunchDropped => "ParkedLaunchDropped",
        sf::StartRejection::StartRequired => "StartRequired",
    };
    (name, rejection)
}

fn tool_catalog_refusal(words: &Words) -> sf::ToolCatalogRefusal {
    sf::ToolCatalogRefusal {
        harness_kind: harness_kind(words),
        tool_catalog_observation: sf::ToolCatalogObservation {
            declared_tools: sf::DeclaredTools(vec![words.text(), words.text()]),
            fixed_tools: sf::FixedTools(vec![words.text()]),
            observed_tools_option: Some(sf::ObservedTools(vec![words.text()])),
        },
    }
}

/// The two start rejections whose archived layout the move changes: the
/// leave-out refusal and the tool-catalog refusal each hold a type declared
/// another way.
const MOVED_REFUSALS: [&str; 2] = ["LeaveOutRefused", "ToolCatalogRefused"];

fn moved_rejection(words: &Words, variant: &str) -> sf::StartRejection {
    start_rejections(words)
        .into_iter()
        .find(|(name, _)| *name == variant)
        .expect("the variant is built")
        .1
}

/// A delivery state retrying after a wake refused for the moved refusal.
fn wake_refused_state(words: &Words, variant: &str) -> sf::DeliveryState {
    sf::DeliveryState::Retryable(sf::RetryCause::WakeRefused(moved_rejection(words, variant)))
}

fn wake_refused_acceptance(words: &Words, variant: &str) -> sf::SendAcceptance {
    sf::SendAcceptance {
        delivery_id: delivery_id(words),
        request_id: request_id(words),
        delivery_state: wake_refused_state(words, variant),
    }
}

fn replace_rejections(words: &Words) -> Vec<(&'static str, sf::ReplaceRejection)> {
    vec![
        ("PredecessorAbsent", sf::ReplaceRejection::PredecessorAbsent),
        (
            "UnknownPredecessor",
            sf::ReplaceRejection::UnknownPredecessor,
        ),
        (
            "PredecessorStopped",
            sf::ReplaceRejection::PredecessorStopped,
        ),
        (
            "LaunchRefused",
            sf::ReplaceRejection::LaunchRefused(sf::StartRejection::ToolCatalogRefused(
                tool_catalog_refusal(words),
            )),
        ),
        ("Locked", sf::ReplaceRejection::Locked),
    ]
}

/// Every variant of RestartRefusal, named by an exhaustive match.
fn restart_refusals(words: &Words) -> Vec<(&'static str, sf::RestartRefusal)> {
    let refusals = vec![
        sf::RestartRefusal::UnknownFlow(flow_id(words)),
        sf::RestartRefusal::NoHeldSession(flow_id(words)),
        sf::RestartRefusal::TranscriptAbsent(flow_id(words)),
        sf::RestartRefusal::Busy(flow_id(words)),
        sf::RestartRefusal::CloseRefused(flow_id(words)),
        sf::RestartRefusal::ResumeRefused(sf::ResumeRefused_Data {
            flow_id: flow_id(words),
            string: words.text(),
        }),
        sf::RestartRefusal::Interrupted(flow_id(words)),
        sf::RestartRefusal::Unsupported(flow_id(words)),
        sf::RestartRefusal::Asleep(flow_id(words)),
        sf::RestartRefusal::ToolCatalogRefused(sf::ToolCatalogRefused_Data {
            flow_id: flow_id(words),
            tool_catalog_refusal: tool_catalog_refusal(words),
        }),
    ];
    refusals
        .into_iter()
        .map(|refusal| {
            let name = match &refusal {
                sf::RestartRefusal::UnknownFlow(_) => "UnknownFlow",
                sf::RestartRefusal::NoHeldSession(_) => "NoHeldSession",
                sf::RestartRefusal::TranscriptAbsent(_) => "TranscriptAbsent",
                sf::RestartRefusal::Busy(_) => "Busy",
                sf::RestartRefusal::CloseRefused(_) => "CloseRefused",
                sf::RestartRefusal::ResumeRefused(_) => "ResumeRefused",
                sf::RestartRefusal::Interrupted(_) => "Interrupted",
                sf::RestartRefusal::Unsupported(_) => "Unsupported",
                sf::RestartRefusal::Asleep(_) => "Asleep",
                sf::RestartRefusal::ToolCatalogRefused(_) => "ToolCatalogRefused",
            };
            (name, refusal)
        })
        .collect()
}

/// Every variant of the stored launch outcome except the two that carry a
/// rejection, which the corpus enters by each of theirs.
fn launch_outcomes(words: &Words) -> Vec<(&'static str, m::LaunchOutcome)> {
    vec![
        ("Started", m::LaunchOutcome::Started(launched_record(words))),
        (
            "Replaced",
            m::LaunchOutcome::Replaced(replaced_record(words)),
        ),
        (
            "ReapPending",
            m::LaunchOutcome::ReapPending(replaced_record(words)),
        ),
        (
            "HandoverPending",
            m::LaunchOutcome::HandoverPending(launched_record(words)),
        ),
        (
            "HandoverSuperseded",
            m::LaunchOutcome::HandoverSuperseded(m::SupersededHandover {
                faculty: faculty_at(words),
                handover_owner: sf::HandoverOwner(flow_id(words)),
                launched_record: launched_record(words),
                successor: sf::Successor(flow_id(words)),
            }),
        ),
    ]
}

fn delivery_states(words: &Words) -> Vec<(&'static str, sf::DeliveryState)> {
    vec![
        ("Queued", sf::DeliveryState::Queued),
        ("Attempting", sf::DeliveryState::Attempting),
        (
            "Retryable",
            sf::DeliveryState::Retryable(sf::RetryCause::WakeRefused(
                sf::StartRejection::FacultyAwake,
            )),
        ),
        ("Uncertain", sf::DeliveryState::Uncertain),
        (
            "Delivered",
            sf::DeliveryState::Delivered(native_receipt(words)),
        ),
        ("Read", sf::DeliveryState::Read),
        (
            "Failed",
            sf::DeliveryState::Failed(sf::Refusal::Held(lock(words))),
        ),
        ("Withdrawn", sf::DeliveryState::Withdrawn),
        ("Archived", sf::DeliveryState::Archived),
        ("Abandoned", sf::DeliveryState::Abandoned),
    ]
}

fn queue_delivery_attempt(words: &Words, phase: m::QueueDeliveryPhase) -> m::QueueDeliveryAttempt {
    m::QueueDeliveryAttempt {
        queue_request_id: msf::QueueRequestId(words.text()),
        queue_attempt_id: msf::QueueAttemptId(words.text()),
        native_request_id: m::NativeRequestId(words.number()),
        flow_id: flow_id(words),
        thread_id: m::ThreadId(words.text()),
        harness_kind: harness_kind(words),
        native_history_anchor: m::NativeHistoryAnchor::ClaudeTranscript(
            m::NativeTranscriptCursor {
                device: m::Device(words.number()),
                inode: m::Inode(words.number()),
                offset: m::Offset(words.number()),
            },
        ),
        faculty: faculty_at(words),
        queue_evidence: queue_evidence(words),
        queue_delivery_phase: phase,
    }
}

fn queue_delivery_phases(words: &Words) -> Vec<(&'static str, m::QueueDeliveryPhase)> {
    vec![
        ("Prepared", m::QueueDeliveryPhase::Prepared),
        (
            "Uncertain",
            m::QueueDeliveryPhase::Uncertain(Some(msf::Undecided::Ambiguous)),
        ),
        (
            "ReceiptRecorded",
            m::QueueDeliveryPhase::ReceiptRecorded(native_delivery_receipt(words)),
        ),
        (
            "Settled",
            m::QueueDeliveryPhase::Settled(native_delivery_receipt(words)),
        ),
        (
            "Read",
            m::QueueDeliveryPhase::Read(m::Read_Data {
                answer: m::Answer(words.text()),
                late_receipt: m::LateReceipt(Some(native_delivery_receipt(words))),
            }),
        ),
        (
            "Absent",
            m::QueueDeliveryPhase::Absent(m::AbsenceRecord {
                absence_proof: msf::AbsenceProof::HistoryAbsent,
                observation: m::Observation(words.text()),
            }),
        ),
        (
            "Resolved",
            m::QueueDeliveryPhase::Resolved(queue_resolution_record(words)),
        ),
        (
            "Abandoned",
            m::QueueDeliveryPhase::Abandoned(msf::AbandonmentRecord {
                abandonment_cause: msf::AbandonmentCause::Owner(resolver_identity(words)),
                queue_resolution_reason: msf::QueueResolutionReason(words.text()),
                unix_seconds: msf::UnixSeconds(words.number()),
            }),
        ),
    ]
}

// ---- the corpus ----

/// The tables' names without the prefix every one carries, the first segment
/// of every entry that stands for a table.
fn corpus() -> Corpus {
    let mut corpus = Corpus::default();
    core_tables(&mut corpus);
    launch_tables(&mut corpus);
    seat_and_override_tables(&mut corpus);
    delivery_tables(&mut corpus);
    flow_state_tables(&mut corpus);
    meta_configuration_tables(&mut corpus);
    faculty_records(&mut corpus);
    stored_text_requests(&mut corpus);
    codex_endpoint_tables(&mut corpus);
    corpus
}

fn core_tables(corpus: &mut Corpus) {
    corpus.row_text("state/value", |words| m::FlowStoreState {
        next_flow_number: m::NextFlowNumber(words.number()),
        nexus_version: m::NexusVersion {
            major: m::Major(0),
            subversion: m::Subversion(92),
            revision: m::Revision(words.number()),
        },
    });
    corpus.row_text("flows/value", |words| m::FlowRecord {
        flow_id: flow_id(words),
        flow_type: sf::FlowType(words.text()),
        origin: origin(words),
        session_id_option: Some(sf::SessionId(words.text())),
        harness_kind: harness_kind(words),
        endpoint_selection: sf::EndpointSelection::Available(sf::Available_Data {
            endpoint_path: sf::EndpointPath(words.text()),
            route_readiness: sf::RouteReadiness::Parked,
        }),
        flow_lifecycle: sf::FlowLifecycle::Exited,
        generation: m::Generation(words.number()),
    });
    corpus.row_text("native_owner_proofs/value", |words| {
        m::NativeOwnerProofRecord {
            flow_id: flow_id(words),
            native_owner_proof: native_owner_proof(words),
        }
    });
    corpus.row("codex_responder_authority/value", |words| {
        let flow_id = flow_id(words);
        let faculty = faculty_at(words);
        let generation = m::Generation(words.number());
        // The authority's own identity names the faculty its row names.
        let role = sf::CallerIdentity {
            faculty: faculty.clone(),
            ..caller_identity(words)
        };
        super::super::responder_authority::ResponderAuthority {
            flow_id,
            faculty,
            generation,
            role,
            route: herdr_route(words),
            process: native_owner_proof(words),
            endpoint: sf::EndpointPath(words.text()),
        }
    });
    corpus.row("codex_server_pin/value", |words| {
        super::super::codex_server_pin::CodexServerPin {
            launch_request_id: launch_request_id(words),
            codex_server: fe::CodexServer::Second,
            client_path: fe::ClientPath(words.text()),
            home: fe::Home(words.text()),
            control_socket_path: fe::ControlSocketPath(words.text()),
        }
    });
    corpus.row("codex_thread_configuration/value", |words| {
        use super::super::codex_thread_configuration::{
            CodexConfigurationEntry, CodexThreadConfigurationRow,
        };
        CodexThreadConfigurationRow {
            native_session_id: native_session_id(words),
            entries: vec![
                CodexConfigurationEntry {
                    key: words.text(),
                    value: words.text(),
                },
                CodexConfigurationEntry {
                    key: words.text(),
                    value: words.text(),
                },
            ],
        }
    });
    corpus.row_text("metaflows/Awake", |words| m::StoredMetaflow {
        metaflow: metaflow(words),
    });
    corpus.row_text("metaflows/Asleep", |words| m::StoredMetaflow {
        metaflow: fe::Metaflow {
            state: fe::State::Asleep,
            ..metaflow(words)
        },
    });
    corpus.row_text("metaflow_processes/value", |words| {
        m::StoredMetaflowProcess {
            process: process(words),
            faculty: faculty_at(words),
        }
    });
    corpus.row_text("metaflow_locks/value", |words| m::StoredMetaflowLock {
        lock: lock(words),
    });
    corpus.row_text("configuration/value", |words| m::FlowStoreConfiguration {
        ordinary_socket_path: fe::OrdinarySocketPath(words.text()),
        meta_socket_path: fe::MetaSocketPath(words.text()),
    });
    corpus.row_text("runtime_configuration/value", |words| {
        m::RuntimeConfiguration {
            source_root: fe::SourceRoot(words.text()),
            stable_codex: m::StableCodex(codex_endpoint(words)),
            next_codex: m::NextCodex(codex_endpoint(words)),
        }
    });
    corpus.row_text("herdr_routes/value", |words| m::FlowHerdrRouteRecord {
        flow_id: flow_id(words),
        herdr_route: herdr_route(words),
    });
    corpus.row_text("roles/without_visitor", |words| m::StoredRole {
        caller_identity: caller_identity(words),
        visitor_registration_option: None,
    });
    corpus.row_text("roles/with_visitor", |words| m::StoredRole {
        caller_identity: caller_identity(words),
        visitor_registration_option: Some(m::VisitorRegistration {
            visitor_link_target: m::VisitorLinkTarget(words.text()),
            visitor_link_device: m::VisitorLinkDevice(words.number()),
            visitor_link_inode: m::VisitorLinkInode(words.number()),
            native_owner_proof: native_owner_proof(words),
        }),
    });
}

fn launch_tables(corpus: &mut Corpus) {
    corpus.row_text("launch_attempts/value", |words| m::StoredLaunchAttempt {
        launch_attempt: launch_attempt(words),
    });
    corpus.row_text("launch_panes/value", |words| m::StoredLaunchPane {
        herdr_pane_binding: herdr_pane_binding(words),
        harness_start_requested: m::HarnessStartRequested(words.flag()),
        orphaned: m::Orphaned(words.flag()),
    });
    // The stored launch outcome, one value per variant, each rejection inside
    // the variant that carries it.
    for (variant, _) in launch_outcomes(&Words::named("launch_outcomes")) {
        corpus.row_text(&format!("launch_outcomes/{variant}"), |words| {
            let outcome = launch_outcomes(words)
                .into_iter()
                .find(|(name, _)| *name == variant)
                .expect("the variant is built")
                .1;
            m::StoredLaunchOutcome {
                launch_request_id: launch_request_id(words),
                launch_outcome: outcome,
            }
        });
    }
    for (variant, _) in start_rejections(&Words::named("launch_outcomes")) {
        corpus.row_text(
            &format!("launch_outcomes/StartRejected/{variant}"),
            |words| {
                let rejection = start_rejections(words)
                    .into_iter()
                    .find(|(name, _)| *name == variant)
                    .expect("the variant is built")
                    .1;
                m::StoredLaunchOutcome {
                    launch_request_id: launch_request_id(words),
                    launch_outcome: m::LaunchOutcome::StartRejected(rejection),
                }
            },
        );
    }
    for (variant, _) in replace_rejections(&Words::named("launch_outcomes")) {
        corpus.row_text(
            &format!("launch_outcomes/ReplaceRejected/{variant}"),
            |words| {
                let rejection = replace_rejections(words)
                    .into_iter()
                    .find(|(name, _)| *name == variant)
                    .expect("the variant is built")
                    .1;
                m::StoredLaunchOutcome {
                    launch_request_id: launch_request_id(words),
                    launch_outcome: m::LaunchOutcome::ReplaceRejected(rejection),
                }
            },
        );
    }
    corpus.row_text("replacements/value", |words| m::Replacement {
        launch_request_id: launch_request_id(words),
        predecessor: m::Predecessor(words.text()),
    });
    corpus.row_text("pending_reaps/LaunchSuccessor", |words| m::PendingReap {
        predecessor: m::Predecessor(words.text()),
        launch_request_id: launch_request_id(words),
        faculty: faculty_at(words),
        reap_standing: sf::ReapStanding::HandoverRefused(sf::HandoverCloseRefusal::Owner(
            sf::HandoverOwnerRefusal::Live(flow_id(words)),
        )),
        reap_responsibility: m::ReapResponsibility::LaunchSuccessor,
    });
    corpus.row_text("pending_reaps/TakenOver", |words| m::PendingReap {
        predecessor: m::Predecessor(words.text()),
        launch_request_id: launch_request_id(words),
        faculty: faculty_at(words),
        reap_standing: sf::ReapStanding::Owed,
        reap_responsibility: m::ReapResponsibility::TakenOver(m::Responsible(flow_id(words))),
    });
    corpus.row_text("pending_reaps/AddressHeld", |words| m::PendingReap {
        predecessor: m::Predecessor(words.text()),
        launch_request_id: launch_request_id(words),
        faculty: faculty_at(words),
        reap_standing: sf::ReapStanding::CloseRefused,
        reap_responsibility: m::ReapResponsibility::FacultyHeld,
    });
    corpus.row_text("pending_handovers/value", |words| m::PendingHandover {
        faculty: faculty_at(words),
        handover_owner: sf::HandoverOwner(flow_id(words)),
        successor: sf::Successor(flow_id(words)),
        launch_request_id: launch_request_id(words),
        handover_close_refusal: sf::HandoverCloseRefusal::Owner(sf::HandoverOwnerRefusal::Missing(
            flow_id(words),
        )),
    });
    corpus.row_text("launch_cleanups/value", |words| m::LaunchCleanup {
        launch_request_id: launch_request_id(words),
        native_session_id: native_session_id(words),
        thread_step: m::ThreadStep(m::CleanupStep::Done),
        pane_step: m::PaneStep(m::CleanupStep::Pending),
    });
    corpus.row_text("launch_opened_threads/value", |words| {
        m::OpenedLaunchThread {
            launch_request_id: launch_request_id(words),
            native_session_id: native_session_id(words),
        }
    });
    corpus.row_text("ordered_replacements/Refresh", |words| {
        m::OrderedReplacement {
            faculty: faculty_at(words),
            predecessor: m::Predecessor(words.text()),
            replacement_order: m::ReplacementOrder::Refresh(m::RefreshCaller::FacultyFlow(
                flow_id(words),
            )),
        }
    });
    corpus.row_text("ordered_replacements/RefreshElsewhere", |words| {
        m::OrderedReplacement {
            faculty: faculty_at(words),
            predecessor: m::Predecessor(words.text()),
            replacement_order: m::ReplacementOrder::Refresh(m::RefreshCaller::Elsewhere(origin(
                words,
            ))),
        }
    });
    corpus.row_text("ordered_replacements/Launch", |words| {
        m::OrderedReplacement {
            faculty: faculty_at(words),
            predecessor: m::Predecessor(words.text()),
            replacement_order: m::ReplacementOrder::Launch(Box::new(m::OrderedLaunch {
                launch_profile: launch_profile(words),
                origin: origin(words),
                prompt_sha256: m::PromptSha256(words.text()),
            })),
        }
    });
    corpus.row_text("ordered_replacements/Restart", |words| {
        m::OrderedReplacement {
            faculty: faculty_at(words),
            predecessor: m::Predecessor(words.text()),
            replacement_order: m::ReplacementOrder::Restart,
        }
    });
    corpus.row("unbegun_launches/value", |words| {
        super::super::unbegun_launch::UnbegunLaunch {
            profile: launch_profile(words),
            origin: origin(words),
            source: super::super::unbegun_launch::UnbegunOrigin::Ordered,
        }
    });
    {
        use super::super::launch_reservation_owner::{ClaimAttemptPhase, LaunchClaimAttempt};
        let phases: [Case<ClaimAttemptPhase>; 5] = [
            ("Begun", |_| ClaimAttemptPhase::Begun),
            ("Held", |words| ClaimAttemptPhase::Held(flow_id(words))),
            ("Returning", |words| {
                ClaimAttemptPhase::Returning(flow_id(words))
            }),
            ("Returned", |words| {
                ClaimAttemptPhase::Returned(flow_id(words))
            }),
            ("NotClaimed", |_| ClaimAttemptPhase::NotClaimed),
        ];
        for (variant, phase) in phases {
            corpus.row(&format!("launch_claim_attempts/{variant}"), |words| {
                LaunchClaimAttempt {
                    request: launch_request_id(words),
                    native_session_id: native_session_id(words),
                    flows_root: words.text(),
                    phase: phase(words),
                    refusal: (variant == "NotClaimed").then_some(sf::StartRejection::FacultyAwake),
                }
            });
        }
        // A claim attempt refused by each of the two refusals the move reshapes.
        for refused in MOVED_REFUSALS {
            corpus.row(&format!("launch_claim_attempts/{refused}"), |words| {
                LaunchClaimAttempt {
                    request: launch_request_id(words),
                    native_session_id: native_session_id(words),
                    flows_root: words.text(),
                    phase: ClaimAttemptPhase::NotClaimed,
                    refusal: Some(moved_rejection(words, refused)),
                }
            });
        }
        corpus.row("launch_reservation_owners/value", |words| {
            super::super::launch_reservation_owner::LaunchReservationOwner {
                request: launch_request_id(words),
                flow_id: flow_id(words),
                native_session_id: native_session_id(words),
                flows_root: words.text(),
                lane_released: words.flag(),
            }
        });
    }
    {
        use super::super::launch_no_pane::{LaunchNoPaneRecord, NoPaneEvidence};
        let evidence = [
            ("InvalidRoot", NoPaneEvidence::InvalidRoot),
            ("RootNotUtf8", NoPaneEvidence::RootNotUtf8),
            (
                "WorkspaceProcessUnstarted",
                NoPaneEvidence::WorkspaceProcessUnstarted,
            ),
            ("AssignedElsewhere", NoPaneEvidence::AssignedElsewhere),
        ];
        for (variant, evidence) in evidence {
            corpus.row(&format!("launches_without_panes/{variant}"), |words| {
                LaunchNoPaneRecord {
                    request: launch_request_id(words),
                    evidence,
                    intent: native_launch_intent(words),
                    replacement: Some(m::Replacement {
                        launch_request_id: launch_request_id(words),
                        predecessor: m::Predecessor(words.text()),
                    }),
                    rejection: sf::StartRejection::ToolCatalogRefused(tool_catalog_refusal(words)),
                }
            });
        }
        // Every row above holds the tool-catalog refusal; this one the other.
        corpus.row("launches_without_panes/LeaveOutRefused", |words| {
            LaunchNoPaneRecord {
                request: launch_request_id(words),
                evidence: NoPaneEvidence::InvalidRoot,
                intent: native_launch_intent(words),
                replacement: None,
                rejection: moved_rejection(words, "LeaveOutRefused"),
            }
        });
    }
    {
        use super::super::native_absence::{NativeAbsence, NativeAbsenceRecord};
        for (variant, proof) in [
            (
                "ClaudeShellNotSubmitted",
                NativeAbsence::ClaudeShellNotSubmitted,
            ),
            ("CodexThreadNotOpened", NativeAbsence::CodexThreadNotOpened),
        ] {
            corpus.row(&format!("native_absences/{variant}"), |words| {
                NativeAbsenceRecord {
                    request: launch_request_id(words),
                    proof,
                    intent: native_launch_intent(words),
                    pane: herdr_pane_binding(words),
                    pane_done: words.flag(),
                    rejection: sf::StartRejection::FacultyAwake,
                }
            });
        }
        for refused in MOVED_REFUSALS {
            corpus.row(&format!("native_absences/{refused}"), |words| {
                NativeAbsenceRecord {
                    request: launch_request_id(words),
                    proof: NativeAbsence::ClaudeShellNotSubmitted,
                    intent: native_launch_intent(words),
                    pane: herdr_pane_binding(words),
                    pane_done: words.flag(),
                    rejection: moved_rejection(words, refused),
                }
            });
        }
    }
    corpus.row_text("fresh_launch_cohorts/value", |words| m::FreshLaunchCohort {
        faculty: faculty_at(words),
        launch_request_id: launch_request_id(words),
        delivery_id_vector: vec![delivery_id(words), delivery_id(words)],
    });
    corpus.row("launch_effect_pins/value", |words| {
        super::super::harness_features::StoredLaunchEffectsPin {
            launch_request_id: words.text(),
            effects: vec![
                fe::Effect::Flag(words.text()),
                fe::Effect::Environment(fe::Environment_Data {
                    environment_name: fe::EnvironmentName(words.text()),
                    environment_value: fe::EnvironmentValue(words.text()),
                }),
                fe::Effect::Setting(fe::Setting_Data {
                    setting_name: fe::SettingName(words.text()),
                    setting_value: fe::SettingValue(words.text()),
                }),
            ],
        }
    });
    let phases: Vec<Case<msf::RestartPhase>> = vec![
        ("Closing", |_| msf::RestartPhase::Closing),
        ("Closed", |_| msf::RestartPhase::Closed),
        ("Opening", |_| msf::RestartPhase::Opening),
        ("Spawning", |words| {
            msf::RestartPhase::Spawning(herdr_pane_binding(words))
        }),
        ("Failed", |words| {
            msf::RestartPhase::Failed(msf::RestartFailure::ResumeRefused(words.text()))
        }),
        ("Interrupted", |words| {
            msf::RestartPhase::Interrupted(Some(herdr_pane_binding(words)))
        }),
    ];
    for (variant, phase) in phases {
        corpus.row_text(&format!("restarts/{variant}"), |words| m::StoredRestart {
            restart_record: msf::RestartRecord {
                flow_id: flow_id(words),
                native_session_id: native_session_id(words),
                faculty: faculty_at(words),
                old_seat: msf::OldSeat {
                    herdr_route: herdr_route(words),
                    process_option: Some(process(words)),
                },
                restart_phase: phase(words),
                attempts: msf::Attempts(words.number()),
            },
        });
    }
    // Not stored as a record of its own: the refusal a restart is answered
    // with. Entered bare, one value per variant.
    for (variant, _) in restart_refusals(&Words::named("restart_refusal")) {
        corpus.add_text_and_bytes_of(&format!("restart_refusal/{variant}"), variant);
    }
}

impl Corpus {
    /// A bare RestartRefusal of the named variant: bytes and text, in no table.
    fn add_text_and_bytes_of(&mut self, name: &str, variant: &str) {
        let words = Words::named(name);
        let refusal = restart_refusals(&words)
            .into_iter()
            .find(|(candidate, _)| *candidate == variant)
            .expect("the variant is built")
            .1;
        self.add(
            name,
            Some(refusal.archived_hex()),
            Some(refusal.stored_text()),
        );
    }
}

fn seat_and_override_tables(corpus: &mut Corpus) {
    corpus.row_text("seat_births/value", |words| m::SeatBirth {
        flow_id: flow_id(words),
        herdr_route: herdr_route(words),
        process: process(words),
    });
    corpus.row_text("current_seats/Alive", |words| m::CurrentSeat {
        flow_id: flow_id(words),
        seat_standing_option: Some(m::SeatStanding::Alive(m::SeatActivity::Working)),
        state_revision: m::StateRevision(words.number()),
        background_work: background_work(words),
    });
    corpus.row_text("current_seats/Ended", |words| m::CurrentSeat {
        flow_id: flow_id(words),
        seat_standing_option: Some(m::SeatStanding::Ended),
        state_revision: m::StateRevision(words.number()),
        background_work: sf::BackgroundWork(Vec::new()),
    });
    {
        // The records whose fields only force_assign.rs sees are built by the
        // bytes of a mirror of the layout, and archived as the real type.
        #[derive(rkyv::Archive, rkyv::Serialize)]
        struct AssignmentAuditMirror {
            faculty: fe::Faculty,
            route: sf::HerdrRoute,
            transition_index: u64,
            caller: msf::ResolverIdentity,
        }
        #[derive(rkyv::Archive, rkyv::Serialize)]
        struct ForcedSeatMirror {
            flow_id: fe::FlowId,
            assignments: Vec<AssignmentAuditMirror>,
        }
        #[derive(rkyv::Archive, rkyv::Serialize)]
        struct RevokedLaunchMirror(sf::LaunchRequestId);
        corpus.row("forced_seats/value", |words| {
            super::super::force_assign::ForcedSeat::from_mirror(&ForcedSeatMirror {
                flow_id: flow_id(words),
                assignments: vec![
                    AssignmentAuditMirror {
                        faculty: faculty_at(words),
                        route: herdr_route(words),
                        transition_index: 3,
                        caller: resolver_identity(words),
                    },
                    AssignmentAuditMirror {
                        faculty: faculty_at(words),
                        route: herdr_route(words),
                        transition_index: u64::MAX,
                        caller: resolver_identity(words),
                    },
                ],
            })
        });
        corpus.row("revoked_launches/value", |words| {
            super::super::force_assign::RevokedLaunch::from_mirror(&RevokedLaunchMirror(
                launch_request_id(words),
            ))
        });
    }
    for (variant, phase) in [
        ("TakingDown", super::super::down::DownPhase::TakingDown),
        ("Down", super::super::down::DownPhase::Down),
        (
            "Starting",
            super::super::down::DownPhase::Starting(sf::LaunchRequestId("start-request".into())),
        ),
    ] {
        corpus.row(&format!("down_permaflows/{variant}"), |words| {
            super::super::down::DownRecord {
                faculty: faculty_at(words),
                flow_id: Some(flow_id(words)),
                process: Some(process(words)),
                phase,
                crystals: words.text(),
            }
        });
    }
    corpus.row("implicit_down_starts/value", |words| {
        super::super::down::ImplicitDownStart {
            faculty: faculty_at(words),
            request: launch_request_id(words),
        }
    });
    corpus.row("unregistered_seats/value", |words| {
        super::super::unregistration::UnregisteredSeat {
            faculty: faculty_at(words),
            flow_id: flow_id(words),
            session: native_session_id(words),
            generation: m::Generation(words.number()),
            route: Some(herdr_route(words)),
        }
    });
    corpus.row_text("caller_only_registrations/Admitted", |words| {
        m::CallerOnlyRegistration {
            flow_id: flow_id(words),
            faculty: faculty_at(words),
            caller_only_standing: m::CallerOnlyStanding::Admitted,
        }
    });
    corpus.row_text("caller_only_registrations/Removed", |words| {
        m::CallerOnlyRegistration {
            flow_id: flow_id(words),
            faculty: faculty_at(words),
            caller_only_standing: m::CallerOnlyStanding::Removed,
        }
    });
    corpus.row_text("pull_only_returns/value", |words| m::PullOnlyReturn {
        request_id: request_id(words),
        flow_id: flow_id(words),
        faculty: faculty_at(words),
    });
    corpus.row_text("flow_transitions/value", |words| {
        let causes = vec![
            m::Cause::Reported(m::Event::Started),
            m::Cause::Reported(m::Event::Working(sf::Tokens(words.number()))),
            m::Cause::Reported(m::Event::Idle(sf::Tokens(words.number()))),
            m::Cause::Reported(m::Event::Compacting),
            m::Cause::Reported(m::Event::Ended),
            m::Cause::CoolingDue,
            m::Cause::Arrived(request_id(words)),
            m::Cause::Crystallized(m::Onward::Continuing(m::NextAct(words.text()))),
            m::Cause::Crystallized(m::Onward::Resting),
            m::Cause::Overridden,
        ];
        let states = [
            msf::State::Acting,
            msf::State::Resting,
            msf::State::Crystallizing,
            msf::State::Asleep,
            msf::State::Down,
        ];
        m::Flow {
            flow_id: flow_id(words),
            faculty: faculty_at(words),
            transition_vector: causes
                .into_iter()
                .enumerate()
                .map(|(at, cause)| m::Transition {
                    state: states[at % states.len()].clone(),
                    cause,
                    moment: m::Moment(words.number()),
                })
                .collect(),
        }
    });
    corpus.row_text("hold/value", |words| m::StoredHold {
        moment: m::Moment(words.number()),
    });
    corpus.row_text("permaflow_holds/value", |words| m::StoredPermaflowHold {
        faculty: faculty_at(words),
    });
    corpus.row_text("held_launches/value", |words| m::StoredHeldLaunch {
        launch_request_id: launch_request_id(words),
        held_launch_position: m::HeldLaunchPosition(words.number()),
    });
    corpus.row_text("launch_start_permits/value", |words| {
        m::StoredLaunchStartPermit {
            launch_request_id: launch_request_id(words),
        }
    });
}

fn delivery_tables(corpus: &mut Corpus) {
    corpus.row_text("deliveries/value", |words| m::StoredDelivery {
        delivery: msf::Delivery {
            typing_idempotency_key: msf::TypingIdempotencyKey(words.text()),
            flow_id: flow_id(words),
            interrupt_witness: msf::InterruptWitness::Observed,
            delivery_grade: msf::DeliveryGrade::Presented,
        },
    });
    for (variant, step) in [
        ("Acquired", m::LeaseStep::Acquired),
        ("Interrupted", m::LeaseStep::Interrupted),
        ("Placed", m::LeaseStep::Placed),
        ("Submitted", m::LeaseStep::Submitted),
    ] {
        corpus.row_text(&format!("pane_leases/{variant}"), |words| m::PaneLease {
            typing_idempotency_key: msf::TypingIdempotencyKey(words.text()),
            flow_id: flow_id(words),
            herdr_pane_id: sf::HerdrPaneId(words.text()),
            lease_step: step,
        });
    }
    corpus.row_text("delivery_configuration/value", |words| {
        m::DeliveryConfiguration {
            harness_profile_vector: vec![harness_profile(words), harness_profile(words)],
            meta_faculties: faculties_of_aspects(&[2]),
            message_nexus_path_option: Some(fe::MessageNexusPath(words.text())),
        }
    });
    corpus.row_text("queue_delivery_counter/value", |words| m::DeliveryCounter {
        next_request: m::NextRequest(words.number()),
        next_attempt: m::NextAttempt(words.number()),
    });
    for (variant, state) in [
        ("Queued", m::RequestState::Queued),
        ("Settled", m::RequestState::Settled),
        ("Unsent", m::RequestState::Unsent),
        ("Parked", m::RequestState::Parked),
        ("InFlight", m::RequestState::InFlight),
    ] {
        corpus.row_text(&format!("queue_delivery_requests/{variant}"), |words| {
            m::StoredDeliveryRequest {
                queue_request_id: msf::QueueRequestId(words.text()),
                faculty: faculty_at(words),
                queue_evidence: queue_evidence(words),
                request_state: state,
            }
        });
    }
    corpus.row_text("queue_delivery_requests/LegacyEvidence", |words| {
        m::StoredDeliveryRequest {
            queue_request_id: msf::QueueRequestId(words.text()),
            faculty: faculty_at(words),
            queue_evidence: legacy_queue_evidence(words),
            request_state: m::RequestState::Queued,
        }
    });
    for (variant, _) in queue_delivery_phases(&Words::named("queue_delivery_attempts")) {
        corpus.row_text(&format!("queue_delivery_attempts/{variant}"), |words| {
            let phase = queue_delivery_phases(words)
                .into_iter()
                .find(|(name, _)| *name == variant)
                .expect("the phase is built")
                .1;
            queue_delivery_attempt(words, phase)
        });
    }
    corpus.row_text("queue_delivery_attempts/CodexAnchor", |words| {
        let mut attempt = queue_delivery_attempt(words, m::QueueDeliveryPhase::Prepared);
        attempt.native_history_anchor = m::NativeHistoryAnchor::CodexTurns(Some(words.text()));
        attempt
    });
    corpus.row_text("queue_attempt_memberships/ByLogicalDelivery", |words| {
        m::AttemptMembership::ByLogicalDelivery(m::ByLogicalDelivery_Data {
            delivery_id: delivery_id(words),
            queue_attempt_id: msf::QueueAttemptId(words.text()),
        })
    });
    for (variant, build) in [
        (
            // Named as the record of 0.96 named it, so it draws what it drew.
            "ByAddress",
            m::AttemptMembership::ByFaculty as fn(m::FacultyAttempt) -> m::AttemptMembership,
        ),
        ("Unsettled", m::AttemptMembership::Unsettled),
        ("Unfinished", m::AttemptMembership::Unfinished),
    ] {
        corpus.row_text(&format!("queue_attempt_memberships/{variant}"), |words| {
            build(m::FacultyAttempt {
                faculty: faculty_at(words),
                queue_attempt_id: msf::QueueAttemptId(words.text()),
            })
        });
    }
    corpus.row_text("queue_attempt_membership_built/value", |words| {
        m::AttemptMembershipBuilt {
            indexed_attempts: m::IndexedAttempts(words.number()),
        }
    });
    // send_calls, one per outcome of the Send tool.
    let tool_call_key = |words: &Words| st::ToolCallKey {
        thread_id: st::ThreadId(words.text()),
        turn_id: st::TurnId(words.text()),
        call_id: st::CallId(words.text()),
    };
    for variant in ["Accepted", "LegacyUnknown", "Archived", "Kept", "Down"] {
        corpus.row_text(&format!("send_calls/{variant}"), |words| {
            let outcome = match variant {
                "Accepted" => st::SendOutcome::Accepted(st::Accepted_Data {
                    sent_by: sent_by(words),
                    faculty: faculty_at(words),
                    send_acceptance: send_acceptance(words),
                }),
                "LegacyUnknown" => st::SendOutcome::LegacyUnknown(st::LegacyUnknown_Data {
                    sent_by: sent_by(words),
                    faculty: faculty_at(words),
                }),
                "Archived" => st::SendOutcome::Archived(st::Archived_Data {
                    sent_by: sent_by(words),
                    faculty: faculty_at(words),
                }),
                "Kept" => st::SendOutcome::Kept(st::Kept_Data {
                    sent_by: sent_by(words),
                    request_id: request_id(words),
                }),
                _ => st::SendOutcome::Down(faculty_at(words)),
            };
            st::SendCall {
                tool_call_key: tool_call_key(words),
                content_sha256: st::ContentSha256(words.text()),
                send_outcome: outcome,
            }
        });
    }
    let refusals: Vec<Case<st::SendRefusal>> = vec![
        ("UnknownTool", |_| st::SendRefusal::UnknownTool),
        ("Malformed", |_| st::SendRefusal::Malformed),
        ("ThreadUnowned", |_| st::SendRefusal::ThreadUnowned),
        ("FlowEnded", |_| st::SendRefusal::FlowEnded),
        ("NotAwake", |_| st::SendRefusal::NotAwake),
        ("KeyReused", |_| st::SendRefusal::KeyReused),
        ("UnknownRecipient", |words| {
            st::SendRefusal::UnknownRecipient(faculty_at(words))
        }),
        ("Held", |_| st::SendRefusal::Held),
        ("Oversized", |words| {
            st::SendRefusal::Oversized(sf::SendPayloadSize {
                actual_bytes: sf::ActualBytes(words.number()),
                maximum_bytes: sf::MaximumBytes(words.number()),
            })
        }),
        ("Store", |_| st::SendRefusal::Store),
        // The refusal 0.98 took away, named as the record of 0.96 named it
        // and drawing what it drew: the row 0.98 makes of it holds the
        // refusal it is read as.
        ("TopicRefused", |words| {
            let _topic = words.text();
            st::SendRefusal::Unresolved
        }),
        ("Unresolved", |_| st::SendRefusal::Unresolved),
        ("RequestIdSpaceFull", |_| {
            st::SendRefusal::RequestIdSpaceFull
        }),
        ("RequestIdDrawsCollided", |_| {
            st::SendRefusal::RequestIdDrawsCollided
        }),
    ];
    for (variant, refusal) in refusals {
        corpus.row_text(&format!("send_calls/Refused/{variant}"), |words| {
            st::SendCall {
                tool_call_key: tool_call_key(words),
                content_sha256: st::ContentSha256(words.text()),
                send_outcome: st::SendOutcome::Refused(refusal(words)),
            }
        });
    }
    corpus.row_text("send_outcome_counter/value", |words| {
        m::SendOutcomeCounter {
            next_id: m::NextId(words.number()),
        }
    });
    let outcomes: Vec<Case<msf::OrdinarySendOutcome>> = vec![
        ("Accepted", |words| {
            msf::OrdinarySendOutcome::Accepted(send_acceptance(words))
        }),
        ("Refused", |words| {
            msf::OrdinarySendOutcome::Refused(sf::Refusal::Taken(faculty_at(words)))
        }),
        ("PriorAdmission", |_| {
            msf::OrdinarySendOutcome::PriorAdmission(msf::PriorSendOutcome::Delivered)
        }),
        ("Sent", |words| {
            msf::OrdinarySendOutcome::Sent(sf::SendReceipt {
                delivery_id: delivery_id(words),
                request_id: request_id(words),
            })
        }),
        ("Failed", |words| {
            msf::OrdinarySendOutcome::Failed(sf::SendFailure::Admitted(
                sf::SendFailure_Admitted_Data {
                    delivery_id: delivery_id(words),
                    request_id: request_id(words),
                    send_failure_reason: sf::SendFailureReason::NotSent(words.text()),
                },
            ))
        }),
        ("Kept", |words| {
            msf::OrdinarySendOutcome::Kept(request_id(words))
        }),
    ];
    for (variant, outcome) in outcomes {
        corpus.row_text(&format!("send_outcomes/{variant}"), |words| {
            m::StoredSendOutcome {
                send_outcome_record: msf::SendOutcomeRecord {
                    send_outcome_id: msf::SendOutcomeId(words.text()),
                    process_option: Some(process(words)),
                    sent_by: sent_by(words),
                    faculty_option: Some(faculty_at(words)),
                    request_digest: msf::RequestDigest(words.text()),
                    ordinary_send_outcome: outcome(words),
                },
            }
        });
    }
    corpus.row_text("logical_delivery_counter/value", |words| {
        m::LogicalDeliveryCounter {
            next_cursor: m::NextCursor(words.number()),
        }
    });
    for (variant, _) in delivery_states(&Words::named("logical_delivery_current")) {
        corpus.row_text(&format!("logical_delivery_current/{variant}"), |words| {
            let state = delivery_states(words)
                .into_iter()
                .find(|(name, _)| *name == variant)
                .expect("the state is built")
                .1;
            m::CurrentLogicalDelivery {
                delivery_snapshot: delivery_snapshot(words, state),
                archived_cursor: m::ArchivedCursor(Some(sf::DeliveryCursor(words.number()))),
                delivery_admission: m::DeliveryAdmission::Ordinary,
            }
        });
    }
    corpus.row_text("logical_delivery_current/Message", |words| {
        m::CurrentLogicalDelivery {
            delivery_snapshot: delivery_snapshot(words, sf::DeliveryState::Queued),
            archived_cursor: m::ArchivedCursor(None),
            delivery_admission: m::DeliveryAdmission::Message,
        }
    });
    corpus.row_text("logical_delivery_current/HistoricalUnknown", |words| {
        m::CurrentLogicalDelivery {
            delivery_snapshot: delivery_snapshot(words, sf::DeliveryState::Queued),
            archived_cursor: m::ArchivedCursor(None),
            delivery_admission: m::DeliveryAdmission::HistoricalUnknown,
        }
    });
    corpus.row_text("logical_delivery_events/value", |words| {
        m::LogicalDeliveryEvent {
            delivery_snapshot: delivery_snapshot(words, sf::DeliveryState::Read),
        }
    });
    corpus.row_text("simplified_reply_bindings/value", |words| {
        m::SimplifiedReplyBinding {
            flow_id: flow_id(words),
            input_delivery_id: m::InputDeliveryId(delivery_id(words)),
            source: m::Source(faculty_at(words)),
            recipient: m::Recipient(faculty_at(words)),
            completed: m::Completed(words.flag()),
        }
    });
    for (variant, purpose) in [
        ("Ordinary", m::DeliveryPurpose::Ordinary),
        ("Heartbeat", m::DeliveryPurpose::Heartbeat),
    ] {
        corpus.row_text(&format!("logical_delivery_purposes/{variant}"), |words| {
            m::LogicalDeliveryPurpose {
                delivery_id: delivery_id(words),
                faculty: faculty_at(words),
                delivery_purpose: purpose,
            }
        });
    }
    {
        use super::super::logical_delivery::{DrySeat, DrySeatStanding};
        for (variant, standing) in [
            ("Available", DrySeatStanding::Available),
            (
                "Claimed",
                DrySeatStanding::Claimed {
                    delivery_id: fe::DeliveryId(5),
                    delivery_ids: vec![fe::DeliveryId(5), fe::DeliveryId(6)],
                },
            ),
            ("Consumed", DrySeatStanding::Consumed(fe::DeliveryId(9))),
            ("Invalidated", DrySeatStanding::Invalidated),
        ] {
            corpus.row(&format!("dry_seats/{variant}"), |words| DrySeat {
                flow_id: flow_id(words),
                launch_request_id: launch_request_id(words),
                native_session_id: native_session_id(words),
                standing,
            });
        }
    }
    // The record of 0.96 holds a request id in each state 0.97 tracked it
    // in; 0.98 tracks none and holds the binding alone, which each crosses
    // to.
    for state in ["Open", "Answered", "Kept", "Cancelled", "Closed", "Unsent"] {
        corpus.row_text(&format!("request_ids/{state}"), |words| {
            m::RequestIdBinding {
                request_id: request_id(words),
                request_binding: m::RequestBinding::Delivered(delivery_id(words)),
            }
        });
    }
    corpus.row_text("request_ids/Scheduled", |words| m::RequestIdBinding {
        request_id: request_id(words),
        request_binding: m::RequestBinding::Scheduled,
    });
    corpus.row_text("deliver_calls/value", |words| m::DeliverCall {
        deliver_key: deliver_key(words),
        sender: m::Sender(faculty_at(words)),
        request_digest: msf::RequestDigest(words.text()),
        send_acceptance: send_acceptance(words),
    });
    // The delivery states that hold each of the two refusals the move
    // reshapes, in every row that embeds a delivery state.
    for refused in MOVED_REFUSALS {
        corpus.row_text(&format!("deliver_calls/WakeRefused/{refused}"), |words| {
            m::DeliverCall {
                deliver_key: deliver_key(words),
                sender: m::Sender(faculty_at(words)),
                request_digest: msf::RequestDigest(words.text()),
                send_acceptance: wake_refused_acceptance(words, refused),
            }
        });
        corpus.row_text(
            &format!("send_outcomes/Accepted/WakeRefused/{refused}"),
            |words| m::StoredSendOutcome {
                send_outcome_record: msf::SendOutcomeRecord {
                    send_outcome_id: msf::SendOutcomeId(words.text()),
                    process_option: Some(process(words)),
                    sent_by: sent_by(words),
                    faculty_option: Some(faculty_at(words)),
                    request_digest: msf::RequestDigest(words.text()),
                    ordinary_send_outcome: msf::OrdinarySendOutcome::Accepted(
                        wake_refused_acceptance(words, refused),
                    ),
                },
            },
        );
        corpus.row_text(
            &format!("send_calls/Accepted/WakeRefused/{refused}"),
            |words| st::SendCall {
                tool_call_key: tool_call_key(words),
                content_sha256: st::ContentSha256(words.text()),
                send_outcome: st::SendOutcome::Accepted(st::Accepted_Data {
                    sent_by: sent_by(words),
                    faculty: faculty_at(words),
                    send_acceptance: wake_refused_acceptance(words, refused),
                }),
            },
        );
        corpus.row_text(
            &format!("logical_delivery_current/Retryable/WakeRefused/{refused}"),
            |words| m::CurrentLogicalDelivery {
                delivery_snapshot: delivery_snapshot(words, wake_refused_state(words, refused)),
                archived_cursor: m::ArchivedCursor(Some(sf::DeliveryCursor(words.number()))),
                delivery_admission: m::DeliveryAdmission::Ordinary,
            },
        );
        corpus.row_text(
            &format!("logical_delivery_events/WakeRefused/{refused}"),
            |words| m::LogicalDeliveryEvent {
                delivery_snapshot: delivery_snapshot(words, wake_refused_state(words, refused)),
            },
        );
    }
    corpus.row_text("store_identity/value", |words| m::StoredStoreIdentity {
        store_identity: sf::StoreIdentity(words.text()),
    });
    corpus.row_text("scheduled_reminders/value", |words| m::ScheduledReminder {
        request_id: request_id(words),
        faculty: faculty_at(words),
        sent_by: sent_by(words),
        due: m::Due(words.number()),
        text: m::Text(words.text()),
    });
}

fn deliver_key(words: &Words) -> sf::DeliverKey {
    sf::DeliverKey {
        namespace: sf::Namespace(words.text()),
        counter: sf::Counter(words.number()),
    }
}

fn flow_state_tables(corpus: &mut Corpus) {
    corpus.row_text("flow_events/value", |words| m::FlowEvents {
        flow_id: flow_id(words),
        recorded_harness_event_vector: vec![
            m::RecordedHarnessEvent::Started(Some(native_session_id(words))),
            m::RecordedHarnessEvent::ToolUsed(words.text()),
            m::RecordedHarnessEvent::Stopped(m::RecordedStop {
                native_session_id_option: Some(native_session_id(words)),
                transcript_path_option: Some(sf::TranscriptPath(words.text())),
                background_work: background_work(words),
            }),
            m::RecordedHarnessEvent::PromptSubmitted(sf::NativePrompt {
                native_session_id_option: None,
                prompt_id_option: Some(sf::PromptId(words.text())),
                prompt_sha256: sf::PromptSha256(words.text()),
            }),
            m::RecordedHarnessEvent::Ended(None),
            m::RecordedHarnessEvent::Cleared(Some(native_session_id(words))),
        ],
    });
    corpus.row_text("flow_context_sizes/value", |words| m::FlowContextSize {
        flow_id: flow_id(words),
        tokens: sf::Tokens(words.number()),
    });
    corpus.row_text("address_holds/with_metaflow", |words| m::FacultyHold {
        flow_id: flow_id(words),
        faculty: faculty_at(words),
        metaflow_option: Some(metaflow(words)),
    });
    corpus.row_text("address_holds/without_metaflow", |words| m::FacultyHold {
        flow_id: flow_id(words),
        faculty: faculty_at(words),
        metaflow_option: None,
    });
    for (variant, investigation) in [
        ("Started", m::Investigation::Started(TEXTS[8].to_owned())),
        ("Queued", m::Investigation::Queued),
        ("NotConfigured", m::Investigation::NotConfigured),
        ("Refused", m::Investigation::Refused(TEXTS[12].to_owned())),
    ] {
        corpus.row_text(&format!("compactions/{variant}"), |words| m::Compaction {
            flow_id: flow_id(words),
            boundary: m::Boundary(words.text()),
            faculty_option: Some(faculty_at(words)),
            investigation,
        });
    }
    let causes: Vec<Case<m::SuccessionCause>> = vec![
        ("Refresh", |_| m::SuccessionCause::Refresh),
        ("Exit", |_| m::SuccessionCause::Exit),
        ("Ordered", |words| {
            m::SuccessionCause::Ordered(m::RefreshCaller::FacultyFlow(flow_id(words)))
        }),
        ("Replace", |_| m::SuccessionCause::Replace),
        ("EmergencyRefreshWithoutHandover", |words| {
            m::SuccessionCause::EmergencyRefreshWithoutHandover(
                m::EmergencyRefreshWithoutHandover_Data {
                    flow_id: flow_id(words),
                    transcript_path_option: Some(sf::TranscriptPath(words.text())),
                },
            )
        }),
    ];
    for (variant, cause) in causes {
        corpus.row_text(&format!("successor_intents/{variant}"), |words| {
            m::SuccessorIntent {
                faculty: faculty_at(words),
                predecessor: m::Predecessor(words.text()),
                succession_cause: cause(words),
                launch_request_id: launch_request_id(words),
            }
        });
    }
    corpus.row_text("turn_ends/value", |words| m::TurnEndRecord {
        turn_end_key: m::TurnEndKey(words.text()),
        turn_end: sf::TurnEnd {
            faculty: faculty_at(words),
            harness_kind: harness_kind(words),
            flow_id: flow_id(words),
            observed_at: sf::ObservedAt(words.number()),
        },
    });
    corpus.row_text("undecodable_frames/value", |words| m::UndecodableRecord {
        undecodable_key: m::UndecodableKey(words.text()),
        undecodable_frame: sf::UndecodableFrame {
            flow_id_option: Some(flow_id(words)),
            seat_evidence: seat_evidence(words),
        },
    });
    corpus.row_text("handovers/value", |words| m::HandoverMemory {
        faculty: faculty_at(words),
        section_vector: vec![section(words), section(words)],
        touch_option: Some(touch(words)),
        handover_generation: sf::HandoverGeneration(words.number()),
        flow_id_option: Some(flow_id(words)),
        closed_handover_vector: vec![m::ClosedHandover {
            handover_generation: sf::HandoverGeneration(words.number()),
            predecessor: m::Predecessor(words.text()),
            successor: sf::Successor(flow_id(words)),
            section_vector: vec![section(words)],
            touch_option: Some(sf::Touch::Unknown),
        }],
    });
    corpus.row_text("handover_reminders/value", |words| m::HandoverReminder {
        faculty: faculty_at(words),
        handover_generation: sf::HandoverGeneration(words.number()),
        model_name: fe::ModelName(words.text()),
        opened_at: m::OpenedAt(words.number()),
        next_due: m::NextDue(words.number()),
        sent: m::Sent(words.number()),
        every_minutes: msf::EveryMinutes(words.number()),
        reminder_text: msf::ReminderText(words.text()),
    });
    corpus.row_text("heartbeat_standings/value", |words| {
        m::StoredHeartbeatStanding {
            faculty: faculty_at(words),
            baseline_awake: m::BaselineAwake(words.number()),
            baseline_working: m::BaselineWorking(Some(words.number())),
            baseline_working_complete: m::BaselineWorkingComplete(words.flag()),
            baseline_sent: m::BaselineSent(words.number()),
            baseline_queue: m::BaselineQueue(words.number()),
            latest_awake: m::LatestAwake(words.number()),
            latest_working: m::LatestWorking(None),
            latest_working_complete: m::LatestWorkingComplete(words.flag()),
            latest_sent: m::LatestSent(words.number()),
            latest_queue: m::LatestQueue(words.number()),
            delivery_id_option: Some(delivery_id(words)),
        }
    });
    corpus.row_text("context_warning_policies/value", |words| {
        m::StoredContextWarningPolicy {
            model_name: fe::ModelName(words.text()),
            context_warning_limit: msf::ContextWarningLimit {
                limit_basis: msf::LimitBasis::ProvisionalPolicy,
                warning_tokens: msf::WarningTokens(words.number()),
                context_boundary_evidence: msf::ContextBoundaryEvidence {
                    harness_kind: harness_kind(words),
                    harness_version: msf::HarnessVersion(words.text()),
                    transcript_path: sf::TranscriptPath(words.text()),
                    boundary_identity: msf::BoundaryIdentity(words.text()),
                    coverage_gap: msf::CoverageGap(words.text()),
                },
            },
            context_usage_projection: msf::ContextUsageProjection::ClaudeCompletedInputWithCache,
            warning_boundary_vector: vec![
                msf::WarningBoundary {
                    warning_stage: msf::WarningStage::Early,
                    remaining_percent: msf::RemainingPercent(words.number()),
                    warning_priority: msf::WarningPriority::Soft,
                    warning_text: msf::WarningText(words.text()),
                },
                msf::WarningBoundary {
                    warning_stage: msf::WarningStage::Emergency,
                    remaining_percent: msf::RemainingPercent(words.number()),
                    warning_priority: msf::WarningPriority::HardAbrupt,
                    warning_text: msf::WarningText(words.text()),
                },
            ],
        }
    });
    corpus.row_text("harness_hook_events/value", |_| {
        m::StoredHarnessHookEvents(vec![
            msf::HarnessHookEvent::SessionStart,
            msf::HarnessHookEvent::PostToolUse,
            msf::HarnessHookEvent::UserPromptSubmit,
            msf::HarnessHookEvent::Stop,
            msf::HarnessHookEvent::SessionEnd,
        ])
    });
    corpus.row_text("context_warning_progress/value", |words| {
        m::ContextWarningProgress {
            flow_id: flow_id(words),
            warning_stage_progress_vector: vec![
                m::WarningStageProgress {
                    warning_stage: msf::WarningStage::Early,
                    warning_stage_state: m::WarningStageState::Unreached,
                },
                m::WarningStageProgress {
                    warning_stage: msf::WarningStage::Middle,
                    warning_stage_state: m::WarningStageState::Passed,
                },
                m::WarningStageProgress {
                    warning_stage: msf::WarningStage::Emergency,
                    warning_stage_state: m::WarningStageState::Admitted(delivery_id(words)),
                },
            ],
        }
    });
}

fn meta_configuration_tables(corpus: &mut Corpus) {
    corpus.row_text("meta_nexus_configuration/value", |words| {
        m::StoredMetaNexusConfiguration {
            configure_nexus: configure_nexus(words),
        }
    });
    corpus.row_text("meta_model_configuration/value", |words| {
        m::StoredMetaModelConfiguration {
            configure_model: msf::ConfigureModel {
                model: fe::Model::Sonnet,
                native: msf::Native(words.text()),
            },
        }
    });
    corpus.row_text("model_effort/value", |_| m::StoredModelEffort {
        model_effort: msf::ModelEffort {
            model: fe::Model::Astra,
            effort: msf::Effort::Astra(msf::AstraEffort::Ultra),
        },
    });
    corpus.row_text("meta_model_threshold_configuration/value", |words| {
        m::StoredMetaThresholdConfiguration {
            configure_threshold: msf::ConfigureThreshold {
                model_name: fe::ModelName(words.text()),
                refresh_threshold: msf::RefreshThreshold(words.number()),
            },
        }
    });
    corpus.row_text("meta_send_server_configuration/value", |words| {
        m::StoredMetaSendServerConfiguration {
            configure_send_server: msf::ConfigureSendServer {
                codex_app_server_binary: msf::CodexAppServerBinary(words.text()),
                mcp_send_server_binary: msf::McpSendServerBinary(words.text()),
            },
        }
    });
    corpus.row_text("meta_metaflow_configuration/value", |words| {
        m::StoredMetaMetaflowConfiguration {
            configure_metaflow: configure_metaflow(words),
        }
    });
    corpus.row_text("meta_investigation_configuration/value", |words| {
        m::StoredMetaInvestigationConfiguration {
            faculty: faculty_at(words),
        }
    });
    corpus.row_text("meta_request_policy_configuration/value", |words| {
        m::StoredMetaRequestPolicyConfiguration {
            draw_bound: msf::DrawBound(words.number()),
            try_bound: msf::TryBound(words.number()),
        }
    });
    corpus.row_text("meta_harness_flags_configuration/value", |words| {
        m::StoredMetaHarnessFlagsConfiguration {
            configure_harness_flags: msf::ConfigureHarnessFlags {
                faculty: faculty_at(words),
                harness_flag_text: msf::HarnessFlagText(words.text()),
            },
        }
    });
    corpus.row_text("meta_heartbeat_configuration/value", |words| {
        m::StoredMetaHeartbeatConfiguration {
            heartbeat_config: msf::HeartbeatConfig {
                heartbeat_period_seconds: msf::HeartbeatPeriodSeconds(words.number()),
                heartbeat_recipients: msf::HeartbeatRecipients(vec![
                    faculty_at(words),
                    faculty_at(words),
                ]),
            },
        }
    });
    corpus.row_text("meta_harness_hook_configuration/value", |words| {
        m::StoredMetaHarnessHookConfiguration {
            path: msf::generated::signal::Path(words.text()),
        }
    });
    corpus.row_text("meta_turn_retention_configuration/value", |words| {
        m::StoredMetaTurnRetentionConfiguration {
            turn_retention_bound: msf::TurnRetentionBound(words.number()),
        }
    });
    for (name, wait_name) in [
        (
            "meta_wait_configuration/AgentStart",
            msf::WaitName::AgentStart,
        ),
        (
            "meta_wait_configuration/PaneReady",
            msf::WaitName::PaneReady,
        ),
        (
            "meta_wait_configuration/HerdrReply",
            msf::WaitName::HerdrReply,
        ),
        (
            "meta_wait_configuration/CurriculumExchange",
            msf::WaitName::CurriculumExchange,
        ),
        (
            "meta_wait_configuration/PaneTitle",
            msf::WaitName::PaneTitle,
        ),
        (
            "meta_wait_configuration/AgentRest",
            msf::WaitName::AgentRest,
        ),
        (
            "meta_wait_configuration/PromptSubmission",
            msf::WaitName::PromptSubmission,
        ),
        (
            "meta_wait_configuration/PaneRender",
            msf::WaitName::PaneRender,
        ),
    ] {
        corpus.row_text(name, |words| m::StoredMetaWaitConfiguration {
            step_wait: msf::StepWait {
                wait_name: wait_name.clone(),
                duration: msf::Duration(words.number()),
            },
        });
    }
    corpus.row_text("meta_ancestry_configuration/value", |words| {
        m::StoredMetaAncestryConfiguration {
            ancestor_bound: msf::AncestorBound(words.number()),
        }
    });
    corpus.row_text("meta_readiness_configuration/value", |words| {
        m::StoredMetaReadinessConfiguration {
            line_bound: msf::LineBound(words.number()),
        }
    });
    corpus.row_text("meta_protected_address_configuration/value", |words| {
        m::StoredMetaProtectedFacultyConfiguration {
            faculty: faculty_at(words),
        }
    });
    corpus.row_text("meta_presentation_faculty_configuration/value", |words| {
        m::StoredMetaPresentationFacultyConfiguration {
            faculty: faculty_at(words),
        }
    });
    {
        use super::super::workspace_trust::StoredWorkspaceTrust;
        use msf::generated::signal::Path;
        corpus.row("meta_workspace_trust_configuration/UnderHome", |words| {
            StoredWorkspaceTrust {
                workspace_trust: msf::WorkspaceTrust {
                    harness_kind: harness_kind(words),
                    trust_file_location: msf::TrustFileLocation::UnderHome(Path(words.text())),
                    trust_key: msf::TrustKey(vec![
                        msf::TrustKeySegment::Key(words.text()),
                        msf::TrustKeySegment::TrustRoot,
                        msf::TrustKeySegment::Key(words.text()),
                    ]),
                    trust_value: msf::TrustValue(words.text()),
                    trust_root_rule: msf::TrustRootRule::LaunchDirectory,
                },
            }
        });
        corpus.row("meta_workspace_trust_configuration/Absolute", |words| {
            StoredWorkspaceTrust {
                workspace_trust: msf::WorkspaceTrust {
                    harness_kind: harness_kind(words),
                    trust_file_location: msf::TrustFileLocation::Absolute(Path(words.text())),
                    trust_key: msf::TrustKey(vec![msf::TrustKeySegment::TrustRoot]),
                    trust_value: msf::TrustValue(words.text()),
                    trust_root_rule: msf::TrustRootRule::RepositoryMainCheckout,
                },
            }
        });
    }
    {
        use super::super::mcp_servers::StoredMcpServer;
        corpus.row("meta_mcp_server_configuration/value", |words| {
            StoredMcpServer {
                mcp_server: msf::McpServer {
                    mcp_server_name: msf::McpServerName(words.text()),
                    mcp_server_command: msf::McpServerCommand(words.text()),
                    mcp_server_arguments: msf::McpServerArguments(vec![
                        words.text(),
                        words.text(),
                    ]),
                    mcp_server_environment: msf::McpServerEnvironment(vec![words.text()]),
                },
            }
        });
        use super::super::codex_pacing::{
            StoredCodexAppServerTimeout, StoredCodexChildPoll, StoredCodexColdResumes,
        };
        corpus.row("meta_codex_cold_resumes_configuration/value", |words| {
            StoredCodexColdResumes {
                resume_bound: msf::ResumeBound(words.number()),
            }
        });
        corpus.row("meta_codex_child_poll_configuration/value", |words| {
            StoredCodexChildPoll {
                duration: msf::Duration(words.number()),
            }
        });
        corpus.row(
            "meta_codex_app_server_timeout_configuration/value",
            |words| StoredCodexAppServerTimeout {
                duration: msf::Duration(words.number()),
            },
        );
        use super::super::curriculum_answer_limit::StoredCurriculumAnswerLimit;
        use super::super::flow_mcp_server_name::StoredFlowMcpServerName;
        corpus.row(
            "meta_curriculum_answer_limit_configuration/value",
            |words| StoredCurriculumAnswerLimit {
                byte_bound: msf::ByteBound(words.number()),
            },
        );
        corpus.row(
            "meta_flow_mcp_server_name_configuration/value",
            |words| StoredFlowMcpServerName {
                mcp_server_name: msf::McpServerName(words.text()),
            },
        );
    }
    corpus.row_text("meta_handover_configuration/value", |words| {
        m::StoredHandoverConfiguration {
            handover_policies_configuration: msf::HandoverPoliciesConfiguration::Configured(vec![
                msf::HandoverPolicy {
                    model_name: fe::ModelName(words.text()),
                    warning_share_left: msf::WarningShareLeft(words.number()),
                    reminder_text: msf::ReminderText(words.text()),
                    every_minutes: msf::EveryMinutes(words.number()),
                },
            ]),
            handover_archive_configuration: msf::HandoverArchiveConfiguration::Configured(
                msf::generated::signal::Path(words.text()),
            ),
            handover_count_configuration: msf::HandoverCountConfiguration::Configured(
                words.number(),
            ),
            duration: msf::Duration(words.number()),
            successor_recovery_text: msf::SuccessorRecoveryText(words.text()),
        }
    });
    corpus.row_text("meta_handover_configuration/unconfigured", |words| {
        m::StoredHandoverConfiguration {
            handover_policies_configuration: msf::HandoverPoliciesConfiguration::Unconfigured,
            handover_archive_configuration: msf::HandoverArchiveConfiguration::Unconfigured,
            handover_count_configuration: msf::HandoverCountConfiguration::Unconfigured,
            duration: msf::Duration(words.number()),
            successor_recovery_text: msf::SuccessorRecoveryText(words.text()),
        }
    });
    {
        use super::super::socket_links::StoredSocketLinks;
        #[derive(rkyv::Archive, rkyv::Serialize)]
        struct StoredSocketLinksMirror {
            directory: Option<String>,
            ordinary_mcp: Option<String>,
        }
        corpus.row("meta_socket_link_configuration/default", |_| {
            StoredSocketLinks::default()
        });
        corpus.row("meta_socket_link_configuration/set", |words| {
            StoredSocketLinks::from_mirror(&StoredSocketLinksMirror {
                directory: Some(words.text()),
                ordinary_mcp: Some(words.text()),
            })
        });
    }
    corpus.row("meta_harness_features/value", |words| {
        super::super::harness_features::StoredHarnessFeatures {
            harness: harness_features(words),
        }
    });
    corpus.text("meta_harness_features/harness_text", harness_features);
    for (variant, priority) in [
        ("MiddleAbrupt", msf::PlainPriority::MiddleAbrupt),
        ("Soft", msf::PlainPriority::Soft),
    ] {
        corpus.row(&format!("meta_plain_send_priority/{variant}"), |_| {
            super::super::plain_send_priority::StoredPlainSendPriority { priority }
        });
    }
}

fn harness_features(words: &Words) -> fe::HarnessFeatures {
    fe::HarnessFeatures {
        harness_name: fe::HarnessName(words.text()),
        feature_vector: vec![
            fe::Feature {
                feature_name: fe::FeatureName(words.text()),
                effect_vector: vec![
                    fe::Effect::Flag(words.text()),
                    fe::Effect::Environment(fe::Environment_Data {
                        environment_name: fe::EnvironmentName(words.text()),
                        environment_value: fe::EnvironmentValue(words.text()),
                    }),
                ],
            },
            fe::Feature {
                feature_name: fe::FeatureName(words.text()),
                effect_vector: vec![fe::Effect::Setting(fe::Setting_Data {
                    setting_name: fe::SettingName(words.text()),
                    setting_value: fe::SettingValue(words.text()),
                })],
            },
        ],
    }
}

/// The faculty records, and the Role, Domain and VariantName they store: a
/// fixed and an added word of each.
fn faculty_records(corpus: &mut Corpus) {
    use super::super::faculties::{StoredFaculty, StoredFacultySettings};
    let entry = |words: &Words, faculty: fe::Faculty| {
        let faculty_id = fe::FacultyId(words.text());
        // The Address 0.97 held beside the faculty, drawn and let go: the
        // faculty is the entry's name now.
        let _address = faculty_at(words);
        fe::FacultyDirectoryEntry {
            faculty_id,
            faculty,
            former: fe::Former(vec![
                faculty_of("Code", "System"),
                faculty_of("Review", "System"),
            ]),
            model: fe::Model::Fable,
            codex_server_option: Some(fe::CodexServer::First),
        }
    };
    for (variant, role_word, domain_word) in [
        ("fixed_role_fixed_domain", "Design", "System"),
        ("fixed_role_added_domain", "Design", "Gardening"),
        ("added_role_fixed_domain", "Review", "System"),
        ("added_role_added_domain", "Review", "Gardening"),
    ] {
        corpus.row(&format!("meta_faculties/{variant}"), |words| {
            StoredFaculty {
                entry: entry(words, faculty_of(role_word, domain_word)),
            }
        });
        corpus.row_text(&format!("faculty_role/{variant}"), |_| {
            faculty_of(role_word, domain_word)
        });
    }
    corpus.text("meta_faculties/entry_text", |words| {
        entry(words, faculty_of("Review", "Gardening"))
    });
    for word in ["System", "Gardening", "Design", "Review"] {
        corpus.row_text(&format!("faculty_variant_name/{word}"), |_| {
            word.parse::<fe::VariantName>().expect("a variant name")
        });
    }
    for (variant, domain) in [
        ("fixed", fe::Domain::System),
        (
            "added",
            fe::Domain::named("Gardening", ()).expect("a variant name"),
        ),
    ] {
        corpus.row_text(&format!("faculty_domain/{variant}"), |_| domain);
    }
    // The registry, the words added to each enum, and the variants of each.
    let registry = || {
        let mut registry = fe::Registry::default();
        registry.roles.add("Review").expect("a role is added");
        registry.roles.add("Audition").expect("a role is added");
        registry
            .domains
            .add("Gardening")
            .expect("a domain is added");
        registry
    };
    corpus.row("faculty_registry/empty", |_| fe::Registry::default());
    corpus.row("faculty_registry/added", |_| registry());
    corpus.row("faculty_variants_role/added", |_| registry().roles);
    corpus.row("faculty_variants_domain/added", |_| registry().domains);
    #[derive(rkyv::Archive, rkyv::Serialize)]
    struct StoredFacultySettingsMirror {
        registry: fe::Registry,
        default_codex_server: Option<fe::CodexServer>,
    }
    corpus.row("meta_faculty_settings/empty", |_| {
        StoredFacultySettings::default()
    });
    corpus.row("meta_faculty_settings/added", |_| {
        StoredFacultySettings::from_mirror(&StoredFacultySettingsMirror {
            registry: registry(),
            default_codex_server: Some(fe::CodexServer::Second),
        })
    });
}

fn faculty_of(role_word: &str, domain_word: &str) -> fe::Faculty {
    faculty(role_word, domain_word)
}

/// The Datom text Flow keeps: the DeliverCall key, and the Deliver and Send
/// requests whose SHA-256 is stored.
fn stored_text_requests(corpus: &mut Corpus) {
    corpus.text("deliver_key/value", deliver_key);
    corpus.text("deliver_key/empty_namespace", |_| sf::DeliverKey {
        namespace: sf::Namespace(String::new()),
        counter: sf::Counter(1),
    });
    for (variant, _) in sendable_requests(&Words::named("deliver_request")) {
        corpus.text(&format!("deliver_request/Soft/{variant}"), |words| {
            let request = sendable_requests(words)
                .into_iter()
                .find(|(name, _)| *name == variant)
                .expect("the request is built")
                .1;
            sf::Deliver_Data {
                lock: lock(words),
                deliver_key: deliver_key(words),
                sendable_message: sf::SendableMessage::Soft(request),
            }
        });
        corpus.text(&format!("send_request/Soft/{variant}"), |words| {
            let request = sendable_requests(words)
                .into_iter()
                .find(|(name, _)| *name == variant)
                .expect("the request is built")
                .1;
            sf::SendRequest {
                faculty: faculty_at(words),
                sendable_message: sf::SendableMessage::Soft(request),
            }
        });
    }
    corpus.text("deliver_request/HardAbrupt/Order", |words| {
        sf::Deliver_Data {
            lock: lock(words),
            deliver_key: deliver_key(words),
            sendable_message: sf::SendableMessage::HardAbrupt(sf::SendableRequest::Order(
                words.text(),
            )),
        }
    });
    corpus.text("deliver_request/MiddleAbrupt/Order", |words| {
        sf::Deliver_Data {
            lock: lock(words),
            deliver_key: deliver_key(words),
            sendable_message: sf::SendableMessage::MiddleAbrupt(sf::SendableRequest::Order(
                words.text(),
            )),
        }
    });
    corpus.text("send_request/HardAbrupt/Order", |words| sf::SendRequest {
        faculty: faculty_at(words),
        sendable_message: sf::SendableMessage::HardAbrupt(sf::SendableRequest::Order(words.text())),
    });
    corpus.text("send_request/MiddleAbrupt/Order", |words| sf::SendRequest {
        faculty: faculty_at(words),
        sendable_message: sf::SendableMessage::MiddleAbrupt(sf::SendableRequest::Order(
            words.text(),
        )),
    });
}

/// The endpoint identities added at 0.98.5. Keep these at the end so the
/// recorded order of the preexisting rows does not change.
fn codex_endpoint_tables(corpus: &mut Corpus) {
    use super::super::codex_endpoint_settings::StoredCodexEndpointSetting;
    use super::super::codex_server_pin::CodexEndpointPin;

    let named = |words: &Words| msf::CodexEndpointKey::Named(msf::CodexEndpointName(words.text()));
    let keys: [Case<msf::CodexEndpointKey>; 2] = [
        ("Legacy", |_| msf::CodexEndpointKey::Legacy(fe::CodexServer::Second)),
        ("Named", named),
    ];
    for (case, key) in keys {
        corpus.row(&format!("codex_endpoint_pin/{case}"), |words| CodexEndpointPin {
            launch_request_id: launch_request_id(words),
            key: key(words),
            client_path: fe::ClientPath(words.text()),
            home: fe::Home(words.text()),
            control_socket_path: fe::ControlSocketPath(words.text()),
        });
    }
    corpus.row("meta_codex_endpoint_settings/Upsert", |words| {
        StoredCodexEndpointSetting::Endpoint(named(words), Some(codex_endpoint(words)))
    });
    corpus.row("meta_codex_endpoint_settings/Removed", |_| {
        StoredCodexEndpointSetting::Endpoint(
            msf::CodexEndpointKey::Legacy(fe::CodexServer::First),
            None,
        )
    });
    corpus.row("meta_codex_endpoint_settings/Faculty", |words| {
        StoredCodexEndpointSetting::Faculty(fe::FacultyId(words.text()), Some(named(words)))
    });
    corpus.row("meta_codex_endpoint_settings/DefaultCleared", |_| {
        StoredCodexEndpointSetting::Default(None)
    });
}

// ---- the goldens ----

fn golden_directory() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/pin-move")
}

/// One line: a datom text holds no line break and no bare backslash.
fn escaped_to_one_line(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

fn lines_of(entries: &[Entry], value: impl Fn(&Entry) -> Option<String>) -> Vec<(String, String)> {
    entries
        .iter()
        .filter_map(|entry| value(entry).map(|value| (entry.name.clone(), value)))
        .collect()
}

fn golden_text(lines: &[(String, String)]) -> String {
    lines
        .iter()
        .map(|(name, value)| format!("{name} {value}\n"))
        .collect()
}

fn read_golden(file: &str) -> Result<BTreeMap<String, String>, String> {
    let path = golden_directory().join(file);
    let text = std::fs::read_to_string(&path)
        .map_err(|error| format!("{} cannot be read: {error}", path.display()))?;
    Ok(text
        .lines()
        .map(|line| match line.split_once(' ') {
            Some((name, value)) => (name.to_owned(), value.to_owned()),
            None => (line.to_owned(), String::new()),
        })
        .collect())
}

/// Every entry that differs, as `file name: what`.
fn differences(file: &str, lines: &[(String, String)]) -> Vec<String> {
    let golden = match read_golden(file) {
        Ok(golden) => golden,
        Err(error) => return vec![format!("{file}: {error}")],
    };
    let mut found = Vec::new();
    for (name, value) in lines {
        match golden.get(name) {
            None => found.push(format!("{file}: {name} is new")),
            Some(recorded) if recorded != value => found.push(format!(
                "{file}: {name} differs\n    recorded: {}\n    now:      {}",
                shortened(recorded),
                shortened(value)
            )),
            Some(_) => {}
        }
    }
    let now: std::collections::BTreeSet<&String> = lines.iter().map(|(name, _)| name).collect();
    for name in golden.keys() {
        if !now.contains(name) {
            found.push(format!("{file}: {name} is gone"));
        }
    }
    found
}

fn shortened(value: &str) -> String {
    const LIMIT: usize = 400;
    if value.chars().count() <= LIMIT {
        value.to_owned()
    } else {
        let head: String = value.chars().take(LIMIT).collect();
        format!("{head}... ({} characters)", value.chars().count())
    }
}

/// The table names every entry of a table begins with.
fn tables_covered(entries: &[Entry]) -> std::collections::BTreeSet<String> {
    entries
        .iter()
        .filter_map(|entry| entry.name.split('/').next())
        .map(|first| format!("flow_nexus_{first}"))
        .collect()
}

#[test]
fn the_matrix_stored_at_the_pins_is_as_recorded() {
    let corpus = corpus();
    let archived = lines_of(&corpus.entries, |entry| entry.archived.clone());
    let datom = lines_of(&corpus.entries, |entry| {
        entry.datom.as_deref().map(escaped_to_one_line)
    });
    if std::env::var(WRITE_VARIABLE).as_deref() == Ok("1") {
        let directory = golden_directory();
        std::fs::create_dir_all(&directory).expect("the golden directory is made");
        std::fs::write(directory.join(GOLDEN_ARCHIVED), golden_text(&archived))
            .expect("the archived golden is written");
        std::fs::write(directory.join(GOLDEN_DATOM), golden_text(&datom))
            .expect("the datom golden is written");
        return;
    }
    let mut found = differences(GOLDEN_ARCHIVED, &archived);
    found.extend(differences(GOLDEN_DATOM, &datom));
    assert!(
        found.is_empty(),
        "{} entries differ from the recorded Matrix (set {WRITE_VARIABLE}=1 to record again):\n{}",
        found.len(),
        found.join("\n")
    );
}

/// The entries whose archived bytes the move changes, each declared: the
/// rows that hold the leave-out refusal or the tool-catalog refusal at any
/// depth, and the bare restart refusals, whose archived enum is one byte
/// narrower now that its widest variant is. No other entry may differ.
const CHANGED_BYTES: [&str; 32] = [
    "launch_outcomes/StartRejected/LeaveOutRefused",
    "launch_outcomes/StartRejected/ToolCatalogRefused",
    "launch_outcomes/ReplaceRejected/LaunchRefused",
    "launches_without_panes/InvalidRoot",
    "launches_without_panes/RootNotUtf8",
    "launches_without_panes/WorkspaceProcessUnstarted",
    "launches_without_panes/AssignedElsewhere",
    "restart_refusal/UnknownFlow",
    "restart_refusal/NoHeldSession",
    "restart_refusal/TranscriptAbsent",
    "restart_refusal/Busy",
    "restart_refusal/CloseRefused",
    "restart_refusal/ResumeRefused",
    "restart_refusal/Interrupted",
    "restart_refusal/Unsupported",
    "restart_refusal/Asleep",
    "restart_refusal/ToolCatalogRefused",
    // The entries the corpus gained for the move, each holding a moved refusal.
    "launch_claim_attempts/LeaveOutRefused",
    "launch_claim_attempts/ToolCatalogRefused",
    "launches_without_panes/LeaveOutRefused",
    "native_absences/LeaveOutRefused",
    "native_absences/ToolCatalogRefused",
    "deliver_calls/WakeRefused/LeaveOutRefused",
    "deliver_calls/WakeRefused/ToolCatalogRefused",
    "send_outcomes/Accepted/WakeRefused/LeaveOutRefused",
    "send_outcomes/Accepted/WakeRefused/ToolCatalogRefused",
    "send_calls/Accepted/WakeRefused/LeaveOutRefused",
    "send_calls/Accepted/WakeRefused/ToolCatalogRefused",
    "logical_delivery_current/Retryable/WakeRefused/LeaveOutRefused",
    "logical_delivery_current/Retryable/WakeRefused/ToolCatalogRefused",
    "logical_delivery_events/WakeRefused/LeaveOutRefused",
    "logical_delivery_events/WakeRefused/ToolCatalogRefused",
];

/// The entries whose Datom text the move changes: the two refusals print
/// without the variant head they had as enums.
const CHANGED_TEXT: [&str; 4] = [
    "launch_outcomes/StartRejected/LeaveOutRefused",
    "launch_outcomes/StartRejected/ToolCatalogRefused",
    "launch_outcomes/ReplaceRejected/LaunchRefused",
    "restart_refusal/ToolCatalogRefused",
];

/// The entries the corpus gained for the move: none was in the record of 0.92.
const ADDED_ENTRIES: [&str; 15] = [
    "launch_claim_attempts/LeaveOutRefused",
    "launch_claim_attempts/ToolCatalogRefused",
    "launches_without_panes/LeaveOutRefused",
    "native_absences/LeaveOutRefused",
    "native_absences/ToolCatalogRefused",
    "deliver_calls/WakeRefused/LeaveOutRefused",
    "deliver_calls/WakeRefused/ToolCatalogRefused",
    "send_outcomes/Accepted/WakeRefused/LeaveOutRefused",
    "send_outcomes/Accepted/WakeRefused/ToolCatalogRefused",
    "send_calls/Accepted/WakeRefused/LeaveOutRefused",
    "send_calls/Accepted/WakeRefused/ToolCatalogRefused",
    "logical_delivery_current/Retryable/WakeRefused/LeaveOutRefused",
    "logical_delivery_current/Retryable/WakeRefused/ToolCatalogRefused",
    "logical_delivery_events/WakeRefused/LeaveOutRefused",
    "logical_delivery_events/WakeRefused/ToolCatalogRefused",
];

/// The entries the corpus gained at 0.94 for the launch waits, the
/// ancestry limit and a Codex thread's launch configuration, three families
/// no earlier Matrix holds.
const ADDED_AT_0_94: [&str; 4] = [
    "meta_wait_configuration/AgentStart",
    "meta_wait_configuration/PaneReady",
    "meta_ancestry_configuration/value",
    "codex_thread_configuration/value",
];

/// The entries the corpus gained at 0.95 for the six waits after the first
/// two and the readiness line window, a wait family's rows and a family no
/// earlier Matrix holds.
const ADDED_AT_0_95: [&str; 7] = [
    "meta_wait_configuration/HerdrReply",
    "meta_wait_configuration/CurriculumExchange",
    "meta_wait_configuration/PaneTitle",
    "meta_wait_configuration/AgentRest",
    "meta_wait_configuration/PromptSubmission",
    "meta_wait_configuration/PaneRender",
    "meta_readiness_configuration/value",
];

/// The entry the corpus gained at 0.97 for the text of a Task's reminder, a
/// family no earlier Matrix holds.
const ADDED_AT_0_97: [&str; 1] = ["meta_task_reminder_configuration/value"];

/// The 0.92 record: the bytes the source archived at the old pins, and those
/// of the entries gained since, as the frozen 0.92 types archive them.
fn record_092() -> BTreeMap<String, String> {
    let mut record = read_golden(RECORD_ARCHIVED_092).expect("the record of 0.92 is kept");
    record.extend(read_golden(RECORD_ADDED_ARCHIVED_092).expect("the added 0.92 bytes are kept"));
    record
}

fn names(declared: &[&str]) -> std::collections::BTreeSet<String> {
    declared.iter().map(|name| (*name).to_owned()).collect()
}

/// The corpus at the move differs from the record of 0.92 in the declared
/// entries and no other: every Role, Domain and Registry entry, the
/// DeliverCall key and every digest are as they were, and nothing is gone.
#[test]
fn the_0_92_record_and_the_0_93_goldens_differ_in_exactly_the_declared_entries() {
    let record = record_092();
    let now = read_golden(RECORD_ARCHIVED_093).expect("the 0.93 archived golden is recorded");
    let differing: std::collections::BTreeSet<String> = now
        .iter()
        .filter(|(name, bytes)| record.get(*name).is_some_and(|before| before != *bytes))
        .map(|(name, _)| name.clone())
        .collect();
    assert_eq!(
        differing,
        names(&CHANGED_BYTES),
        "the entries whose bytes differ"
    );
    let gone: Vec<&String> = record
        .keys()
        .filter(|name| !now.contains_key(*name))
        .collect();
    assert!(gone.is_empty(), "entries gone from the corpus: {gone:?}");
    let base = read_golden(RECORD_ARCHIVED_092).expect("the record of 0.92 is kept");
    let new: std::collections::BTreeSet<String> = now
        .keys()
        .filter(|name| !base.contains_key(*name))
        .cloned()
        .collect();
    let expected_new: std::collections::BTreeSet<String> = names(&ADDED_ENTRIES)
        .union(&names(&ADDED_AT_0_94))
        .cloned()
        .collect::<std::collections::BTreeSet<String>>()
        .union(&names(&ADDED_AT_0_95))
        .cloned()
        .collect::<std::collections::BTreeSet<String>>()
        .union(&names(&ADDED_AT_0_97))
        .cloned()
        .collect();
    assert_eq!(new, expected_new, "the entries the corpus gained");

    let text_before = read_golden(RECORD_DATOM_092).expect("the 0.92 datom record is kept");
    let text_now = read_golden(RECORD_DATOM_093).expect("the 0.93 datom golden is recorded");
    let differing_text: std::collections::BTreeSet<String> = text_now
        .iter()
        .filter(|(name, text)| text_before.get(*name).is_some_and(|before| before != *text))
        .map(|(name, _)| name.clone())
        .collect();
    assert_eq!(
        differing_text,
        names(&CHANGED_TEXT),
        "the entries whose text differs"
    );
    let gone_text: Vec<&String> = text_before
        .keys()
        .filter(|name| !text_now.contains_key(*name))
        .collect();
    assert!(
        gone_text.is_empty(),
        "entries gone from the text: {gone_text:?}"
    );
    let new_text: std::collections::BTreeSet<String> = text_now
        .keys()
        .filter(|name| !text_before.contains_key(*name))
        .cloned()
        .collect();
    let expected_new_text: std::collections::BTreeSet<String> = ADDED_ENTRIES
        .iter()
        .chain(ADDED_AT_0_94.iter())
        .chain(ADDED_AT_0_95.iter())
        .chain(ADDED_AT_0_97.iter())
        .filter(|name| text_now.contains_key(**name))
        .map(|name| (*name).to_owned())
        .collect();
    assert_eq!(new_text, expected_new_text, "the entries that gained text");
    assert_eq!(
        new_text.len(),
        21,
        "ten of the entries added for the move, the three of 0.94, the seven of 0.95 and the one of 0.97 have text"
    );
}

/// The corpus holds a row of the stored type of every typed table the running
/// store registers.
#[test]
fn the_corpus_holds_every_typed_table() {
    let corpus = corpus();
    let covered = tables_covered(&corpus.entries);
    let registered: std::collections::BTreeSet<String> = super::super::RUNNING_TABLES
        .iter()
        .chain(super::super::CONFIGURATION_ONLY_TABLES)
        .map(|name| (*name).to_owned())
        .collect();
    let missing: Vec<&String> = registered.difference(&covered).collect();
    assert!(
        missing.is_empty(),
        "tables with no entry in the corpus: {missing:?}"
    );
}

/// The entries whose archived bytes the move to 0.96 changes, each declared:
/// a faculty's name is a Faculty of two fields where it was a Role carrying
/// its Domain. A Role and a Domain that are both fixed words, or both added
/// ones, or an added role with a fixed domain, archive to the same bytes in
/// either form; a fixed role with an added domain does not. No other entry
/// may differ: the registry of added words, the variant names and every
/// other family are as they were.
const CHANGED_BYTES_096: [&str; 2] = [
    "meta_faculties/fixed_role_added_domain",
    "faculty_role/fixed_role_added_domain",
];

/// The entries whose Datom text the move to 0.96 changes: a name prints as
/// `{ Design System }` where it printed `Design.System`, wherever it is held.
const CHANGED_TEXT_096: [&str; 6] = [
    "meta_metaflow_configuration/value",
    "faculty_role/fixed_role_fixed_domain",
    "faculty_role/fixed_role_added_domain",
    "faculty_role/added_role_fixed_domain",
    "faculty_role/added_role_added_domain",
    "meta_faculties/entry_text",
];

/// The corpus at 0.96 differs from the record of 0.93 to 0.95 in the declared
/// entries and no other, and no entry is gone or new.
#[test]
fn the_0_93_record_and_the_0_96_goldens_differ_in_exactly_the_declared_entries() {
    for (record, golden, declared, what) in [
        (
            RECORD_ARCHIVED_093,
            RECORD_ARCHIVED_096,
            &CHANGED_BYTES_096[..],
            "bytes",
        ),
        (
            RECORD_DATOM_093,
            RECORD_DATOM_096,
            &CHANGED_TEXT_096[..],
            "text",
        ),
    ] {
        let before = read_golden(record).expect("the record of 0.93 is kept");
        let now = read_golden(golden).expect("the record of 0.96 is kept");
        let differing: std::collections::BTreeSet<String> = now
            .iter()
            .filter(|(name, value)| before.get(*name).is_some_and(|was| was != *value))
            .map(|(name, _)| name.clone())
            .collect();
        assert_eq!(
            differing,
            names(declared),
            "the entries whose {what} differ"
        );
        let gone: Vec<&String> = before
            .keys()
            .filter(|name| !now.contains_key(*name))
            .collect();
        assert!(gone.is_empty(), "entries gone from the {what}: {gone:?}");
        let new: Vec<&String> = now
            .keys()
            .filter(|name| !before.contains_key(*name))
            .collect();
        assert!(new.is_empty(), "entries new in the {what}: {new:?}");
    }
}

// ---- the move to 0.98: a faculty's name where a row held an Address ----

use super::super::faculty_key_upgrade::context::Context;
use super::super::faculty_key_upgrade::{cross_archived, retired_tables, upgraded_identities};
use ::predecessor_flow_ethos as before;

/// The directory the record's rows cross by: every Address an entry of the
/// record of 0.96 can hold, each aspect with each topic and each model,
/// naming the faculty `faculty_at` draws for it; and every flow id, with
/// the faculty `flow_faculty` gives it.
fn corpus_directory() -> Context {
    let aspects = [
        before::Aspect::Psyche,
        before::Aspect::Mind,
        before::Aspect::Field,
    ];
    let models = [
        before::Model::Fable,
        before::Model::Opus,
        before::Model::Sonnet,
        before::Model::Haiku,
        before::Model::Astra,
        before::Model::Sol,
        before::Model::Luna,
        before::Model::Terra,
    ];
    let mut entries = Vec::new();
    for (aspect_at, aspect) in aspects.iter().enumerate() {
        for topic in TEXTS {
            for (model_at, model) in models.iter().enumerate() {
                entries.push((
                    before::Address {
                        aspect: aspect.clone(),
                        topic: before::Topic(topic.to_owned()),
                        model: model.clone(),
                    },
                    directory_faculty(aspect_at, model_at),
                ));
            }
        }
    }
    let mut directory = Context::from_directory(entries);
    for text in TEXTS {
        directory.remember_flow(text, flow_faculty(&fe::FlowId(text.to_owned())));
    }
    directory
}

fn unhexed(hex: &str) -> Vec<u8> {
    (0..hex.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&hex[at..at + 2], 16).expect("hex"))
        .collect()
}

fn hexed(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The table of an entry, as the store names it, when it is a family the
/// move to 0.98 upgrades.
fn upgraded_table(name: &str) -> Option<&'static str> {
    let table = format!("flow_nexus_{}", name.split('/').next()?);
    upgraded_identities()
        .into_iter()
        .map(|identity| identity.table)
        .find(|upgraded| *upgraded == table)
}

/// The entries outside the families 0.98 upgrades whose archived bytes the
/// move changes, each declared: values held in no table of their own. Every
/// row of a family the move does not upgrade is the bytes it was, which is
/// what lets 0.98 read it unconverted.
const CHANGED_BYTES_098: [&str; 0] = [];

/// The entries outside the families 0.98 upgrades whose Datom text the move
/// changes: the Deliver and Send requests whose SHA-256 a row keeps, which
/// print a faculty's name where they printed an Address. A digest 0.97 kept
/// is carried as it was: it names the request 0.97 admitted.
const CHANGED_TEXT_098: [&str; 18] = [
    "deliver_request/HardAbrupt/Order",
    "deliver_request/MiddleAbrupt/Order",
    "deliver_request/Soft/Done",
    "deliver_request/Soft/Living",
    "deliver_request/Soft/Notice",
    "deliver_request/Soft/Order",
    "deliver_request/Soft/Question",
    "deliver_request/Soft/Result",
    "deliver_request/Soft/Task",
    "send_request/HardAbrupt/Order",
    "send_request/MiddleAbrupt/Order",
    "send_request/Soft/Done",
    "send_request/Soft/Living",
    "send_request/Soft/Notice",
    "send_request/Soft/Order",
    "send_request/Soft/Question",
    "send_request/Soft/Result",
    "send_request/Soft/Task",
];

/// The entries the corpus gained at 0.98: the family of the faculty a
/// presentation goes to and the workspace trust declarations, at 0.98.1
/// the further MCP servers, at 0.98.2 a Codex restart's cold resumes and
/// child poll and the Codex app-server timeout, and at 0.98.4 the
/// Curriculum answer limit and the name Flow's own MCP server stands under.
/// 0.98.5 adds the endpoint settings and pins, also absent from older Matrices.
const ADDED_AT_0_98: [&str; 15] = [
    "meta_presentation_faculty_configuration/value",
    "meta_workspace_trust_configuration/UnderHome",
    "meta_workspace_trust_configuration/Absolute",
    "meta_mcp_server_configuration/value",
    "meta_codex_cold_resumes_configuration/value",
    "meta_codex_child_poll_configuration/value",
    "meta_codex_app_server_timeout_configuration/value",
    "meta_curriculum_answer_limit_configuration/value",
    "meta_flow_mcp_server_name_configuration/value",
    "codex_endpoint_pin/Legacy",
    "codex_endpoint_pin/Named",
    "meta_codex_endpoint_settings/Upsert",
    "meta_codex_endpoint_settings/Removed",
    "meta_codex_endpoint_settings/Faculty",
    "meta_codex_endpoint_settings/DefaultCleared",
];

/// The entries the corpus lost at 0.98: the rows of the request tracking
/// families 0.98 retires, whose rows the upgrade drops.
const RETIRED_AT_0_98: [&str; 6] = [
    "closed_requests/Delivered",
    "closed_requests/Scheduled",
    "kept_answers/value",
    "reminders/value",
    "meta_default_minutes_configuration/value",
    "meta_task_reminder_configuration/value",
];

/// The entries the corpus gained at 0.98 that have Datom text: the
/// workspace trust, MCP server, Codex pacing, Curriculum answer limit and
/// Flow MCP server name rows, and the endpoint settings and pins have no Datom codec.
const ADDED_TEXT_AT_0_98: [&str; 1] = ["meta_presentation_faculty_configuration/value"];

/// The corpus at 0.98 differs from the record of 0.96 and 0.97 only in rows
/// of the families the move upgrades and in the declared entries; the
/// entries gone are the rows of the retired families, and the new entries
/// are the declared ones.
#[test]
fn the_0_96_record_and_the_0_98_goldens_differ_only_where_the_move_upgrades() {
    for (record, golden, declared, added, what) in [
        (
            RECORD_ARCHIVED_096,
            GOLDEN_ARCHIVED,
            &CHANGED_BYTES_098[..],
            &ADDED_AT_0_98[..],
            "bytes",
        ),
        (
            RECORD_DATOM_096,
            GOLDEN_DATOM,
            &CHANGED_TEXT_098[..],
            &ADDED_TEXT_AT_0_98[..],
            "text",
        ),
    ] {
        let before = read_golden(record).expect("the record of 0.96 is kept");
        let now = read_golden(golden).expect("the 0.98 golden is recorded");
        let differing: std::collections::BTreeSet<String> = now
            .iter()
            .filter(|(name, value)| before.get(*name).is_some_and(|was| was != *value))
            .filter(|(name, _)| upgraded_table(name).is_none())
            .map(|(name, _)| name.clone())
            .collect();
        assert_eq!(
            differing,
            names(declared),
            "the entries outside the upgraded families whose {what} differ"
        );
        let gone: std::collections::BTreeSet<String> = before
            .keys()
            .filter(|name| !now.contains_key(*name))
            .cloned()
            .collect();
        assert_eq!(
            gone,
            names(&RETIRED_AT_0_98),
            "the entries gone from the {what}"
        );
        let new: std::collections::BTreeSet<String> = now
            .keys()
            .filter(|name| !before.contains_key(*name))
            .cloned()
            .collect();
        assert_eq!(new, names(added), "the entries new in the {what}");
    }
}

/// The entries gone at 0.98 are every row the record of 0.96 holds of a
/// family the upgrade retires, and only those.
#[test]
fn the_entries_gone_at_0_98_are_the_rows_of_the_retired_families() {
    let retired: std::collections::BTreeSet<String> = retired_tables()
        .into_iter()
        .map(|table| table.to_owned())
        .collect();
    let record = read_golden(RECORD_ARCHIVED_096).expect("the record of 0.96 is kept");
    let rows_of_retired: std::collections::BTreeSet<String> = record
        .keys()
        .filter(|name| {
            name.split('/')
                .next()
                .is_some_and(|first| retired.contains(&format!("flow_nexus_{first}")))
        })
        .cloned()
        .collect();
    assert_eq!(rows_of_retired, names(&RETIRED_AT_0_98));
}

/// Every row of every family the move upgrades, read from the bytes the
/// record of 0.96 holds for it as its frozen 0.97 record and crossed by the
/// corpus's directory, is the bytes of the 0.98 golden: the upgrade turns
/// each row 0.97 wrote into the row 0.98 writes, a refusal 0.98 renumbered
/// read by the name it had, not by its place.
#[test]
fn every_row_of_the_upgraded_families_crosses_to_its_0_98_golden() {
    let record = read_golden(RECORD_ARCHIVED_096).expect("the record of 0.96 is kept");
    let golden = read_golden(GOLDEN_ARCHIVED).expect("the 0.98 archived golden is recorded");
    let directory = corpus_directory();
    let mut tables = std::collections::BTreeSet::new();
    let mut found = Vec::new();
    let mut moved = 0;
    for (name, old_hex) in &record {
        let Some(table) = upgraded_table(name) else {
            continue;
        };
        tables.insert(table);
        let crossed = cross_archived(table, &unhexed(old_hex), &directory)
            .expect("an upgraded table crosses");
        match crossed {
            Ok(bytes) => {
                let now = hexed(&bytes);
                if golden.get(name) != Some(&now) {
                    found.push(format!(
                        "{name}: the row 0.97 wrote crosses to\n    {}\n  where 0.98 writes\n    {}",
                        shortened(&now),
                        golden.get(name).map_or("nothing".to_owned(), |hex| shortened(hex))
                    ));
                }
                if &now != old_hex {
                    moved += 1;
                }
            }
            Err(refusal) => found.push(format!("{name}: the crossing refuses: {refusal}")),
        }
    }
    assert!(
        found.is_empty(),
        "{} rows do not cross to their 0.98 golden:\n{}",
        found.len(),
        found.join("\n")
    );
    let corpus_tables: std::collections::BTreeSet<&'static str> = upgraded_identities()
        .into_iter()
        .map(|identity| identity.table)
        .filter(|table| tables_covered(&corpus().entries).contains(*table))
        .collect();
    assert_eq!(
        tables, corpus_tables,
        "every upgraded family the corpus holds is crossed"
    );
    assert!(moved > 0, "the move changes the rows that held an Address");
}
