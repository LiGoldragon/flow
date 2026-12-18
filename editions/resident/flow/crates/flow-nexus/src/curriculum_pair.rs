//! The greeted Curriculum 0.16.0 edge. Production uses one contract;
//! the legacy context fixtures do not decide the greeting or selector meaning.
use crate::context::{
    ComposesContext, ContextRequest, CurriculumComposer, ModuleStanding, OpensCurriculumComposer,
    ResolvesModule, Textual, VerifiedContext,
};
use crate::herdr::SpansMilliseconds as _;
use crate::live::{HoldsLiveValue, Live};
use crate::store::{FlowStore, faculties::ReadsFaculties};
use sha2::{Digest, Sha256};
use signal::{
    Contracted, Delivery, Dispatch, FrameCapacity, FrameReading, FrameWriting, HandshakeReceipt,
    Restorable, Signal, Signalizable,
};
use signal_curriculum_pair as wire;
use signal_flow::{ContextRefusal, HarnessKind};
use std::{borrow::Cow, collections::HashSet, os::unix::net::UnixStream, sync::Arc};

/// The current Faculty directory, not the historical Address words, names
/// the caller on every composition. An absent row is not a name.
pub(crate) struct PairedCurriculum {
    transport: CurriculumComposer,
    faculties: Arc<FlowStore>,
}

pub(crate) trait OpensPairedCurriculum {
    fn at(
        socket: impl Textual,
        faculties: Arc<FlowStore>,
        wait: Arc<Live<crate::generated::emission::Milliseconds>>,
    ) -> Self;
}

impl OpensPairedCurriculum for PairedCurriculum {
    fn at(
        socket: impl Textual,
        faculties: Arc<FlowStore>,
        wait: Arc<Live<crate::generated::emission::Milliseconds>>,
    ) -> Self {
        let mut transport = CurriculumComposer::at(socket);
        transport.exchange_wait = wait;
        Self {
            transport,
            faculties,
        }
    }
}

impl std::fmt::Debug for PairedCurriculum {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PairedCurriculum")
            .field("socket", &self.transport.socket)
            .finish_non_exhaustive()
    }
}

trait ExchangesCurriculum {
    fn exchange(self, composer: &CurriculumComposer) -> Result<wire::Output, String>;
}

impl ExchangesCurriculum for wire::Input {
    fn exchange(self, composer: &CurriculumComposer) -> Result<wire::Output, String> {
        let mut stream =
            UnixStream::connect(&composer.socket).map_err(|error| error.to_string())?;
        let wait = composer.exchange_wait.current().duration();
        stream
            .set_read_timeout(Some(wait))
            .and_then(|_| stream.set_write_timeout(Some(wait)))
            .map_err(|error| error.to_string())?;
        let capacity = FrameCapacity::from(crate::emission::CURRICULUM_ANSWER_FRAME_LIMIT);
        let greeting = <Self as Contracted>::greeting();
        let digest = <Self as Contracted>::contract_digest();
        let greet = Dispatch::<Self>::Greet(greeting)
            .signalize()
            .map_err(|error| error.to_string())?;
        stream
            .write_frame(&greet, capacity)
            .map_err(|error| error.to_string())?;
        let response = stream
            .read_frame(capacity)
            .map_err(|error| error.to_string())?;
        match Signal::<Delivery<wire::Output>>::from(Vec::<u8>::from(response))
            .restore()
            .map_err(|error| error.to_string())?
        {
            Delivery::Greeted(HandshakeReceipt::Greeted(accepted)) if accepted == digest => {}
            other => return Err(format!("Curriculum greeting not accepted: {other:?}")),
        }
        let query = Dispatch::Query(self)
            .signalize()
            .map_err(|error| error.to_string())?;
        stream
            .write_frame(&query, capacity)
            .map_err(|error| error.to_string())?;
        let response = stream
            .read_frame(capacity)
            .map_err(|error| error.to_string())?;
        match Signal::<Delivery<wire::Output>>::from(Vec::<u8>::from(response))
            .restore()
            .map_err(|error| error.to_string())?
        {
            Delivery::Answer(answer) => Ok(answer),
            _ => Err("Curriculum exchange did not answer the query".into()),
        }
    }
}

/// Resolve the user's lowercase selector word against the ordinary contract's
/// admitted module catalog. `Modules` is the only kind inventory on this
/// ordinary edge, so don't infer a spelling from a known list or capitalization.
trait SelectsModuleKind {
    fn exact_kind(&self, selector_kind: &str) -> Option<wire::ModuleKind>;
}
impl SelectsModuleKind for [wire::Module] {
    fn exact_kind(&self, selector_kind: &str) -> Option<wire::ModuleKind> {
        let mut found: Option<&str> = None;
        for module in self {
            let spelling = module.module_identity.module_kind.0.as_str();
            if spelling.to_ascii_lowercase() != selector_kind {
                continue;
            }
            // Repeated catalog rows of one kind are ordinary. Two distinct
            // spellings with the same lowercase selector are not resolvable.
            if found.is_some_and(|prior| prior != spelling) {
                return None;
            }
            found = Some(spelling);
        }
        found.map(|spelling| wire::ModuleKind(spelling.to_owned()))
    }
}

pub(crate) trait SelectsModule {
    fn reference(&self, catalog: &[wire::Module]) -> Option<wire::ModuleReference>;
    fn well_formed(&self) -> bool;
}
impl SelectsModule for str {
    fn reference(&self, catalog: &[wire::Module]) -> Option<wire::ModuleReference> {
        let selector = ParsedSelector::from_text(self)?;
        Some(wire::ModuleReference {
            module_kind: catalog.exact_kind(selector.kind)?,
            module_subject: wire::ModuleSubject(selector.subject.into()),
            reference_version: selector.version,
        })
    }

    fn well_formed(&self) -> bool {
        ParsedSelector::from_text(self).is_some()
    }
}

/// The selector's syntax, before the catalog gives its kind a wire spelling.
struct ParsedSelector<'a> {
    kind: &'a str,
    subject: &'a str,
    version: wire::ReferenceVersion,
}

trait ParsesSelector<'a>: Sized {
    fn from_text(selector: &'a str) -> Option<Self>;
}

impl<'a> ParsesSelector<'a> for ParsedSelector<'a> {
    fn from_text(selector: &'a str) -> Option<Self> {
        let mut fields = selector.split(':');
        let selector_kind = fields.next()?;
        if selector_kind.is_empty()
            || !selector_kind
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        {
            return None;
        }
        let subject = fields.next()?;
        if subject.is_empty()
            || !subject
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        {
            return None;
        }
        let number = |part: &str| -> Option<i64> {
            if part.is_empty()
                || (part.len() > 1 && part.starts_with('0'))
                || !part.bytes().all(|b| b.is_ascii_digit())
            {
                return None;
            }
            part.parse().ok()
        };
        let versions = fields.next()?;
        if fields.next().is_some() {
            return None;
        }
        let mut parts = versions.split('.');
        let version = wire::Version(number(parts.next()?)?);
        let reference_version = match parts.next() {
            None => wire::ReferenceVersion::Single(version),
            Some(minor) => {
                let subversion = wire::Subversion(number(minor)?);
                match parts.next() {
                    None => wire::ReferenceVersion::Pair(wire::SubversionPrefix {
                        version,
                        subversion,
                    }),
                    Some(patch) => {
                        if parts.next().is_some() {
                            return None;
                        }
                        wire::ReferenceVersion::Exact(wire::Number {
                            version,
                            subversion,
                            revision: wire::Revision(number(patch)?),
                        })
                    }
                }
            }
        };
        Some(Self {
            kind: selector_kind,
            subject,
            version: reference_version,
        })
    }
}

trait MatchesPoint {
    fn matches(&self, found: &wire::ModuleIdentity) -> bool;
}
impl MatchesPoint for wire::ModuleReference {
    fn matches(&self, found: &wire::ModuleIdentity) -> bool {
        let number = &found.number;
        self.module_kind == found.module_kind
            && self.module_subject == found.module_subject
            && [number.version.0, number.subversion.0, number.revision.0]
                .into_iter()
                .all(|part| part >= 0)
            && match &self.reference_version {
                wire::ReferenceVersion::Single(major) => major == &number.version,
                wire::ReferenceVersion::Pair(prefix) => {
                    prefix.version == number.version && prefix.subversion == number.subversion
                }
                wire::ReferenceVersion::Exact(point) => point == number,
            }
    }
}

impl ResolvesModule for PairedCurriculum {
    fn resolve_module(&self, identity: &signal_flow::ModuleIdentity) -> ModuleStanding {
        let Ok(wire::Output::Modules(catalog)) = wire::Input::Modules.exchange(&self.transport)
        else {
            return ModuleStanding::Unreachable;
        };
        let Some(reference) = identity.0.reference(&catalog) else {
            return ModuleStanding::Unknown;
        };
        match wire::Input::ResolveSources(vec![reference.clone()]).exchange(&self.transport) {
            Ok(wire::Output::SourcesResolved(rows))
                if rows
                    .iter()
                    .any(|row| reference.matches(&row.module_identity)) =>
            {
                ModuleStanding::Held
            }
            Ok(wire::Output::SourcesResolved(_))
            | Ok(wire::Output::Rejected(wire::Refusal::UnknownModule(_))) => {
                ModuleStanding::Unknown
            }
            _ => ModuleStanding::Unreachable,
        }
    }
}

trait SelectsMatchedStartup {
    fn matched_startup(
        &self,
        faculty: flow_ethos::Faculty,
        catalog: &[wire::Module],
    ) -> Result<wire::MatchedStartupSelection, ContextRefusal>;
}

impl SelectsMatchedStartup for ContextRequest {
    fn matched_startup(
        &self,
        faculty: flow_ethos::Faculty,
        catalog: &[wire::Module],
    ) -> Result<wire::MatchedStartupSelection, ContextRefusal> {
        use flow_ethos::faculty::OpenEnum as _;
        let mut declared_selector_vector = Vec::new();
        for (identities, place) in [
            (&self.system_modules.0, wire::StartupPlacement::System),
            (&self.prompt_modules.0, wire::StartupPlacement::User),
        ] {
            for identity in identities {
                identity
                    .0
                    .reference(catalog)
                    .ok_or_else(|| ContextRefusal::ModuleMissing(Some(identity.clone())))?;
                declared_selector_vector.push(wire::DeclaredSelector {
                    module_selector: wire::ModuleSelector(identity.0.clone()),
                    startup_placement: place.clone(),
                });
            }
        }
        Ok(wire::MatchedStartupSelection {
            caller_faculty: wire::CallerFaculty {
                faculty_role: wire::FacultyRole(faculty.role.variant_name().into()),
                faculty_domain: wire::FacultyDomain(faculty.domain.variant_name().into()),
            },
            target: match self.harness_kind {
                HarnessKind::Claude => wire::Target::Claude,
                HarnessKind::Codex => wire::Target::Codex,
            },
            declared_selector_vector,
            flow_id_vector: self
                .remembered_flows
                .0
                .iter()
                .map(|id| wire::FlowId(id.0.clone()))
                .collect(),
        })
    }
}

impl ComposesContext for PairedCurriculum {
    fn verified(&self, request: &ContextRequest) -> Result<VerifiedContext, ContextRefusal> {
        let faculty = self
            .faculties
            .faculty_name(&request.address)
            .map_err(|_| ContextRefusal::ComposerUnavailable)?
            .ok_or(ContextRefusal::MetaflowMismatch)?;
        let catalog = match wire::Input::Modules.exchange(&self.transport) {
            Ok(wire::Output::Modules(modules)) => modules,
            Ok(wire::Output::Rejected(reason)) => {
                return Err(ContextRefusal::ComposerRejected(format!("{reason:?}")));
            }
            Ok(_) => return Err(ContextRefusal::PayloadMismatch),
            Err(error) => {
                eprintln!("flow-nexus: Curriculum exchange: {error}");
                return Err(ContextRefusal::ComposerUnavailable);
            }
        };
        let asked = request.matched_startup(faculty, &catalog)?;
        match wire::Input::ComposeMatchedStartup(asked.clone()).exchange(&self.transport) {
            Ok(wire::Output::MatchedStartupComposed(answer)) => {
                answer.verified(request, &asked, &catalog)
            }
            Ok(wire::Output::Rejected(wire::Refusal::RecordMissing(_))) => {
                Err(ContextRefusal::RecordMissing)
            }
            Ok(wire::Output::Rejected(reason)) => {
                Err(ContextRefusal::ComposerRejected(format!("{reason:?}")))
            }
            Ok(_) => Err(ContextRefusal::PayloadMismatch),
            Err(error) => {
                eprintln!("flow-nexus: Curriculum exchange: {error}");
                Err(ContextRefusal::ComposerUnavailable)
            }
        }
    }

    #[cfg(test)]
    fn compose(
        &self,
        _: &ContextRequest,
    ) -> Result<signal_curriculum_nexus::StartupComposition, ContextRefusal> {
        Err(ContextRefusal::PayloadMismatch)
    }
}

trait NamesAuthoredSource {
    fn naming_source<'a>(
        &self,
        source: &'a wire::SourceRelativePath,
    ) -> Cow<'a, wire::SourceRelativePath>;
}

impl NamesAuthoredSource for wire::ModuleIdentity {
    fn naming_source<'a>(
        &self,
        source: &'a wire::SourceRelativePath,
    ) -> Cow<'a, wire::SourceRelativePath> {
        // Preserve provenance verbatim. Only the name renderer sees the
        // version basename of an exact kind/subject_version.md source.
        let grouped_version = || {
            let (kind, file) = source.0.split_once('/')?;
            if kind != self.module_kind.0.to_ascii_lowercase()
                || source.0.chars().any(char::is_control)
            {
                return None;
            }
            let version_file = file
                .strip_prefix(self.module_subject.0.as_str())?
                .strip_prefix('_')?;
            version_file
                .strip_suffix(".md")?
                .bytes()
                .all(|byte| byte.is_ascii_digit() || byte == b'.')
                .then_some(version_file)
        };
        match grouped_version() {
            Some(version_file) => Cow::Owned(wire::SourceRelativePath(version_file.into())),
            None => Cow::Borrowed(source),
        }
    }
}

trait VerifiesMatchedStartup {
    fn verified(
        self,
        request: &ContextRequest,
        asked: &wire::MatchedStartupSelection,
        catalog: &[wire::Module],
    ) -> Result<VerifiedContext, ContextRefusal>;
}

trait ChecksMatchedPrelude {
    fn matched_prelude<'a>(
        &self,
        ordered: impl IntoIterator<Item = (&'a wire::ModuleIdentity, String)>,
    ) -> Option<&str>;
}

impl ChecksMatchedPrelude for str {
    fn matched_prelude<'a>(
        &self,
        ordered: impl IntoIterator<Item = (&'a wire::ModuleIdentity, String)>,
    ) -> Option<&str> {
        use wire::markdown::{SEGMENT_SEPARATOR, prelude};
        let prefix = prelude(&[]);
        let (ids, _) = self.strip_prefix(&prefix)?.split_once(SEGMENT_SEPARATOR)?;
        let mut ids_in_order = ids.split(", ");
        for (identity, source_id) in ordered {
            let declared = ids_in_order.next()?;
            // The declaration may be Single.N even when the source file
            // spells the same concrete point as N.0.0. A selector that
            // ranges over other points is not a concrete prelude label.
            let singleton = identity.number.subversion.0 == 0
                && identity.number.revision.0 == 0
                && source_id.strip_suffix(".0.0") == Some(declared);
            if source_id != declared && !singleton {
                return None;
            }
        }
        if ids_in_order.next().is_some() {
            return None;
        }
        self.get(..prefix.len() + ids.len())
    }
}

impl VerifiesMatchedStartup for wire::MatchedStartupComposition {
    fn verified(
        self,
        request: &ContextRequest,
        asked: &wire::MatchedStartupSelection,
        catalog: &[wire::Module],
    ) -> Result<VerifiedContext, ContextRefusal> {
        let digest = |text: &str| format!("{:x}", Sha256::digest(text.as_bytes()));
        let system = &self.system_parts.0;
        let user = &self.user_parts.0;
        if self.matched_startup_selection != *asked
            || digest(&self.records_text.0) != self.records_payload_sha256.0
            || (asked.flow_id_vector.is_empty() && !self.records_text.0.is_empty())
            || self.selector_mapping_vector.len() != asked.declared_selector_vector.len()
        {
            return Err(ContextRefusal::PayloadMismatch);
        }
        let mut identities = HashSet::new();
        let mut order = HashSet::new();
        let mut check = |parts: &[wire::NativePart],
                         place: wire::StartupPlacement,
                         payload: &str|
         -> Option<Vec<String>> {
            use wire::markdown::{AuthoredModuleName, SEGMENT_SEPARATOR};
            let naming_sources: Vec<_> = parts
                .iter()
                .map(|part| {
                    let row = &part.context_provenance;
                    row.module_identity.naming_source(&row.source_relative_path)
                })
                .collect();
            let names: Vec<_> = parts
                .iter()
                .zip(&naming_sources)
                .map(|(part, source)| {
                    AuthoredModuleName::from_source(
                        &part.context_provenance.module_identity,
                        source,
                    )
                })
                .collect::<Option<_>>()?;
            let opening = match parts.first() {
                Some(first) => {
                    first
                        .native_part_text
                        .0
                        .matched_prelude(parts.iter().zip(&names).map(|(part, name)| {
                            (&part.context_provenance.module_identity, name.id())
                        }))?
                }
                None => "",
            };
            let mut out = Vec::with_capacity(parts.len());
            let mut total = Sha256::new();
            let mut prior = None;
            for (index, (part, name)) in parts.iter().zip(names).enumerate() {
                let row = &part.context_provenance;
                let ordinal = usize::try_from(part.composition_ordinal.0).ok()?;
                if row.integer != i64::try_from(index).ok()?
                    || row.startup_placement != place
                    || !identities.insert(row.module_identity.clone())
                    || ordinal >= system.len().checked_add(user.len())?
                    || !order.insert(ordinal)
                    || prior.is_some_and(|last| last >= ordinal)
                    || digest(&part.native_part_text.0) != part.native_part_sha256.0
                {
                    return None;
                }
                prior = Some(ordinal);
                let wire::ContextRendering::Markdown(segment) = &row.context_rendering else {
                    return None;
                };
                let text = &part.native_part_text.0;
                let segment_text = if index == 0 {
                    text.strip_prefix(opening)?
                } else {
                    text
                };
                let segment_text = segment_text.strip_prefix(SEGMENT_SEPARATOR)?;
                if digest(segment_text) != segment.segment_sha256.0
                    || i64::try_from(segment_text.len()).ok()? != segment.segment_byte_length.0
                    || !segment_text
                        .starts_with(&name.opening(segment.rendered_description_option.as_ref())?)
                {
                    return None;
                }
                total.update(text.as_bytes());
                out.push(text.clone());
            }
            (format!("{:x}", total.finalize()) == payload).then_some(out)
        };
        let system_text = check(
            system,
            wire::StartupPlacement::System,
            &self.system_payload_sha256.0,
        )
        .ok_or(ContextRefusal::PayloadMismatch)?
        .concat();
        let user_segments = check(
            user,
            wire::StartupPlacement::User,
            &self.user_payload_sha256.0,
        )
        .ok_or(ContextRefusal::PayloadMismatch)?;
        for (ordinal, (selector, mapping)) in asked
            .declared_selector_vector
            .iter()
            .zip(&self.selector_mapping_vector)
            .enumerate()
        {
            if usize::try_from(mapping.selector_ordinal.0).ok() != Some(ordinal)
                || mapping.startup_placement != selector.startup_placement
            {
                return Err(ContextRefusal::PayloadMismatch);
            }
            let parts = match selector.startup_placement {
                wire::StartupPlacement::System => system,
                wire::StartupPlacement::User => user,
            };
            let part = usize::try_from(mapping.placement_ordinal.0)
                .ok()
                .and_then(|index| parts.get(index))
                .ok_or(ContextRefusal::PayloadMismatch)?;
            if !selector
                .module_selector
                .0
                .reference(catalog)
                .is_some_and(|reference| {
                    reference.matches(&part.context_provenance.module_identity)
                })
            {
                return Err(ContextRefusal::ModuleMissing(Some(
                    signal_flow::ModuleIdentity(selector.module_selector.0.clone()),
                )));
            }
        }
        Ok(VerifiedContext {
            address: request.address.clone(),
            system_text,
            user_segments,
            records_text: self.records_text.0,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use signal::ContractDigest;
    use std::os::unix::net::UnixListener;

    fn catalog_module(kind: &str, subject: &str) -> wire::Module {
        wire::Module {
            module_identity: wire::ModuleIdentity {
                module_kind: wire::ModuleKind(kind.into()),
                module_subject: wire::ModuleSubject(subject.into()),
                number: wire::Number {
                    version: wire::Version(0),
                    subversion: wire::Subversion(0),
                    revision: wire::Revision(0),
                },
            },
            module_file: wire::ModuleFile(format!("{kind}:{subject}:0.0.0.md")),
        }
    }

    #[test]
    fn grouped_source_spelling_is_checked_before_rendering() {
        use wire::markdown::AuthoredModuleName;

        let mut point = catalog_module("Vision", "field-notes").module_identity;
        point.number.subversion.0 = 1;
        point.number.revision.0 = 2;
        for path in [
            "vision/field-notes_0.1.2.md",
            "vision:field-notes:0.1.2.md",
            "vision/field-notes/0.1.2.md",
        ] {
            let source = wire::SourceRelativePath(path.into());
            let naming = point.naming_source(&source);
            let name = AuthoredModuleName::from_source(&point, &naming).unwrap();
            assert_eq!(name.id(), "vision:field-notes:0.1.2");
            assert!(name.opening(None).unwrap().starts_with("# { Vision "));
            assert_eq!(source.0, path);
        }
        for path in [
            "Vision/field-notes_0.1.2.md",
            "intent/field-notes_0.1.2.md",
            "vision/field_0.1.2.md",
            "vision/field-notes-extra_0.1.2.md",
            "vision/field-notes_0.1.3.md",
            "vision/field-notes_0.01.2.md",
            "vision/field-notes_0.md",
            "vision/field-notes_vision:field-notes:0.1.2.md",
            "vision/field-notes/nested_0.1.2.md",
            "vision/../field-notes_0.1.2.md",
            "vision//field-notes_0.1.2.md",
            "/vision/field-notes_0.1.2.md",
            "field-notes_0.1.2.md",
        ] {
            let source = wire::SourceRelativePath(path.into());
            let naming = point.naming_source(&source);
            assert!(
                AuthoredModuleName::from_source(&point, &naming).is_none(),
                "{path}"
            );
        }

        let singleton = catalog_module("Vision", "field-notes").module_identity;
        let path = wire::SourceRelativePath("vision/field-notes_0.md".into());
        let naming = singleton.naming_source(&path);
        let name = AuthoredModuleName::from_source(&singleton, &naming).unwrap();
        assert_eq!(name.id(), "vision:field-notes:0");
        assert!(
            name.opening(None)
                .unwrap()
                .starts_with("# { Vision field-notes 0.0.0 }")
        );
    }

    #[test]
    fn matched_prelude_accepts_the_singleton_label_of_a_flat_source() {
        use wire::markdown::{AuthoredModuleName, SEGMENT_SEPARATOR, prelude};

        let module = |subject: &str, subversion, revision| wire::ModuleIdentity {
            module_kind: wire::ModuleKind("Knowledge".into()),
            module_subject: wire::ModuleSubject(subject.into()),
            number: wire::Number {
                version: wire::Version(0),
                subversion: wire::Subversion(subversion),
                revision: wire::Revision(revision),
            },
        };
        let offload = module("offload", 0, 0);
        let offload_path = wire::SourceRelativePath("knowledge:offload:0.0.0.md".into());
        let offload_name = AuthoredModuleName::from_source(&offload, &offload_path).unwrap();
        let search = module("search", 0, 0);
        let search_path = wire::SourceRelativePath("knowledge:search:0.0.0.md".into());
        let search_name = AuthoredModuleName::from_source(&search, &search_path).unwrap();
        let expected = || [(&offload, offload_name.id()), (&search, search_name.id())];
        let opening = |labels: &[&str]| {
            prelude(
                &labels
                    .iter()
                    .map(|label| (*label).to_owned())
                    .collect::<Vec<_>>(),
            )
        };
        for label in ["knowledge:offload:0", "knowledge:offload:0.0.0"] {
            let before_segment = opening(&[label, "knowledge:search:0.0.0"]);
            let text = format!("{before_segment}{SEGMENT_SEPARATOR}module segment");
            assert_eq!(
                text.matched_prelude(expected()),
                Some(before_segment.as_str())
            );
        }
        for labels in [
            vec!["knowledge:offload:0"],
            vec![
                "knowledge:offload:0",
                "knowledge:search:0",
                "knowledge:search:0",
            ],
            vec!["knowledge:search:0", "knowledge:offload:0"],
            vec!["knowledge:offload:0", "knowledge:offload:0"],
            vec!["knowledge:offload:0", "vision:search:0"],
            vec!["knowledge:offload:0", "knowledge:search:0.0"],
            vec!["knowledge:offload:0", "knowledge:search:00"],
        ] {
            let text = format!("{}{SEGMENT_SEPARATOR}module segment", opening(&labels));
            assert_eq!(text.matched_prelude(expected()), None, "{labels:?}");
        }
        assert_eq!(
            opening(&["knowledge:offload:0", "knowledge:search:0"]).matched_prelude(expected()),
            None,
            "the separator is part of the framing"
        );
        let abbreviated = format!(
            "{}{SEGMENT_SEPARATOR}module segment",
            opening(&["knowledge:offload:0"])
        );
        for (subversion, revision) in [(0, 1), (1, 0)] {
            let identity = module("offload", subversion, revision);
            let source = format!("knowledge:offload:0.{subversion}.{revision}");
            assert_eq!(abbreviated.matched_prelude([(&identity, source)]), None);
        }
    }

    #[test]
    fn selectors_match_major_prefix_and_exact_point_without_aliasing_bad_numbers() {
        let catalog = [catalog_module("Rationale", "known")];
        let point = wire::ModuleIdentity {
            module_kind: wire::ModuleKind("Rationale".into()),
            module_subject: wire::ModuleSubject("decision".into()),
            number: wire::Number {
                version: wire::Version(0),
                subversion: wire::Subversion(1),
                revision: wire::Revision(2),
            },
        };
        for selected in ["0", "0.1", "0.1.2"] {
            assert!(
                format!("rationale:decision:{selected}")
                    .reference(&catalog)
                    .unwrap()
                    .matches(&point)
            );
        }
        for selected in ["1", "0.2", "0.1.0"] {
            assert!(
                !format!("rationale:decision:{selected}")
                    .reference(&catalog)
                    .unwrap()
                    .matches(&point)
            );
        }
        for invalid in ["00", "0.01", "0.1.02", "0.1.2.3", "0:", "-1"] {
            assert!(
                format!("rationale:decision:{invalid}")
                    .reference(&catalog)
                    .is_none()
            );
        }
    }

    #[test]
    fn selector_kinds_use_one_exact_admitted_spelling_without_guessing_or_false_ambiguity() {
        let admitted = [
            catalog_module("Vision", "north"),
            catalog_module("Vision", "south"),
            catalog_module("Skill", "tooling"),
        ];
        let vision = "vision:flow:0".reference(&admitted).unwrap();
        assert_eq!(vision.module_kind, wire::ModuleKind("Vision".into()));
        assert!("skill:tool:0".reference(&admitted).is_some());
        assert!("unknown:flow:0".reference(&admitted).is_none());

        let point = wire::ModuleIdentity {
            module_kind: wire::ModuleKind("Vision".into()),
            module_subject: wire::ModuleSubject("flow".into()),
            number: wire::Number {
                version: wire::Version(0),
                subversion: wire::Subversion(0),
                revision: wire::Revision(0),
            },
        };
        assert!(vision.matches(&point));
        let wrong_case = wire::ModuleIdentity {
            module_kind: wire::ModuleKind("vision".into()),
            ..point.clone()
        };
        assert!(
            !vision.matches(&wrong_case),
            "wire kinds are exact, not folded"
        );

        let ambiguous = [
            catalog_module("Vision", "north"),
            catalog_module("VISION", "south"),
        ];
        assert!("vision:flow:0".reference(&ambiguous).is_none());
    }

    #[test]
    fn unexpected_curriculum_greeting_sends_no_query() {
        let home = tempfile::tempdir().unwrap();
        let socket = home.path().join("curriculum.sock");
        let listener = UnixListener::bind(&socket).unwrap();
        let composer = CurriculumComposer::at(socket.to_str().unwrap());
        std::thread::scope(|scope| {
            let peer = scope.spawn(|| {
                let (mut stream, _) = listener.accept().unwrap();
                let capacity = FrameCapacity::from(crate::emission::CURRICULUM_ANSWER_FRAME_LIMIT);
                let request = stream.read_frame(capacity).unwrap();
                assert!(matches!(
                    Signal::<Dispatch<wire::Input>>::from(Vec::<u8>::from(request)).restore().unwrap(),
                    Dispatch::Greet(greeting) if greeting.contract_digest == wire::Input::contract_digest()
                ));
                let refusal = Delivery::<wire::Output>::Greeted(
                    HandshakeReceipt::ContractMismatch(ContractDigest(0))
                ).signalize().unwrap();
                stream.write_frame(&refusal, capacity).unwrap();
                assert!(stream.read_frame(capacity).is_err(), "no query crosses a refused greeting");
            });
            let refused = wire::Input::ResolveSources(vec![])
                .exchange(&composer)
                .unwrap_err();
            assert!(refused.contains("Curriculum greeting not accepted"));
            peer.join().unwrap();
        });
    }
}
