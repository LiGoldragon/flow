//! A harness's workspace trust, granted before every start of it.
//!
//! A harness may keep, in a file of its own, the workspaces its user has
//! trusted, and ask before it runs in any other: a question that would reach
//! the living in the launch pane. A harness's declaration
//! (Configure.WorkspaceTrust, store::workspace_trust) names that file, the
//! key path one workspace's trust stands under, with one segment standing for
//! the workspace (its trust root), the value the key holds when trusted, and
//! how the trust root of a launch directory is found. Before every start of a
//! harness with a declaration, Flow reads the file, merges the value in at
//! the key, making the objects on the way and keeping every other key and
//! value as read, writes the result to a temporary file beside it and
//! renames that over it, then reads the key back. A start whose key does not
//! read back as declared is refused, naming the file and the root, and never
//! meets the question; a file that is not JSON is refused and never
//! overwritten. A harness with no declaration has nothing read or written.
//! Nothing here names a harness: the file, the key and the value are the
//! declaration's.

use std::fs;
use std::io::{self, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;

use meta_signal_flow::{
    TrustFileLocation, TrustKey, TrustKeySegment, TrustRootRule, WorkspaceTrust,
    WorkspaceTrustDeclarationFault,
};
use serde_json::{Map, Value};
use signal_flow::{
    HarnessKind, SpawnRefusalCause, TrustFilePath, TrustRootPath, WorkspaceTrustFault,
    WorkspaceTrustRefusal,
};

use crate::RunningNexus;
use crate::herdr::launch::SpawnFailure;

/// Whether a declaration can be granted as it stands; Configure refuses one
/// that cannot.
pub(crate) trait ChecksWorkspaceTrust {
    /// FileNotPlaced: an Absolute file that is not absolute, or an UnderHome
    /// file that is empty or leaves the home. TrustRootNotOnce: a key path
    /// that names the trust root other than once. ValueNotJson: a value that
    /// is not JSON text.
    fn declaration_fault(&self) -> Option<WorkspaceTrustDeclarationFault>;
}

impl ChecksWorkspaceTrust for WorkspaceTrust {
    fn declaration_fault(&self) -> Option<WorkspaceTrustDeclarationFault> {
        let placed = match &self.trust_file_location {
            TrustFileLocation::Absolute(path) => Path::new(&path.0).is_absolute(),
            TrustFileLocation::UnderHome(path) => {
                !path.0.is_empty()
                    && Path::new(&path.0)
                        .components()
                        .all(|component| matches!(component, Component::Normal(_)))
            }
        };
        let roots = self
            .trust_key
            .0
            .iter()
            .filter(|segment| matches!(segment, TrustKeySegment::TrustRoot))
            .count();
        if !placed {
            Some(WorkspaceTrustDeclarationFault::FileNotPlaced)
        } else if roots != 1 {
            Some(WorkspaceTrustDeclarationFault::TrustRootNotOnce)
        } else if serde_json::from_str::<Value>(&self.trust_value.0).is_err() {
            Some(WorkspaceTrustDeclarationFault::ValueNotJson)
        } else {
            None
        }
    }
}

/// Where a declaration's trust file lies.
pub(crate) trait PlacesTrustFile {
    /// The declared absolute path, or the declared path under `home`, the
    /// Nexus's home.
    fn trust_file(&self, home: &Path) -> PathBuf;
}

impl PlacesTrustFile for TrustFileLocation {
    fn trust_file(&self, home: &Path) -> PathBuf {
        match self {
            TrustFileLocation::Absolute(path) => PathBuf::from(&path.0),
            TrustFileLocation::UnderHome(path) => home.join(&path.0),
        }
    }
}

/// Why no trust root was found, in the reader's own words, for the log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RootUnresolved(String);

/// The names git gives its own layout, read as git writes them: a
/// repository's root holds `.git`, a directory, or, in a linked worktree or a
/// submodule, a file naming its git directory; a linked worktree's git
/// directory names, in `commondir`, the main checkout's `.git`.
trait NamesGitLayout {
    const MARKER: &str = ".git";
    const GIT_DIRECTORY_LINE: &str = "gitdir:";
    const COMMON_DIRECTORY: &str = "commondir";
}

/// Git's on-disk layout, which is git's and no configuration's.
struct GitLayout;

impl NamesGitLayout for GitLayout {}

/// The trust root of a launch directory, found as its rule says.
pub(crate) trait FindsTrustRoot {
    /// The directory a start in `launch_directory` keys its trust on, as its
    /// shell names it: every link resolved.
    fn trust_root(&self, launch_directory: &Path) -> Result<PathBuf, RootUnresolved>;
}

impl FindsTrustRoot for TrustRootRule {
    fn trust_root(&self, launch_directory: &Path) -> Result<PathBuf, RootUnresolved> {
        let directory = fs::canonicalize(launch_directory)
            .map_err(|error| RootUnresolved(format!("{}: {error}", launch_directory.display())))?;
        match self {
            TrustRootRule::LaunchDirectory => Ok(directory),
            TrustRootRule::RepositoryMainCheckout => directory.main_checkout(),
        }
    }
}

/// The main checkout's root of the repository a directory lies in, read
/// from git's own files, without running git.
trait FindsMainCheckout {
    /// The nearest directory at or above this one that holds `.git`: a
    /// directory there makes it the root; a file there makes it a linked
    /// worktree's or a submodule's top (`linked_checkout`). Outside any
    /// repository, this directory itself.
    fn main_checkout(&self) -> Result<PathBuf, RootUnresolved>;
    /// A worktree's main checkout: the parent of the `.git` its git
    /// directory's `commondir` names. A git directory with no `commondir`
    /// (a submodule's) is its own repository's, rooted here.
    fn linked_checkout(&self, marker: &Path) -> Result<PathBuf, RootUnresolved>;
}

impl FindsMainCheckout for Path {
    fn main_checkout(&self) -> Result<PathBuf, RootUnresolved> {
        for candidate in self.ancestors() {
            let marker = candidate.join(GitLayout::MARKER);
            match fs::metadata(&marker) {
                Ok(metadata) if metadata.is_dir() => return Ok(candidate.to_path_buf()),
                Ok(_) => return candidate.linked_checkout(&marker),
                Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                Err(error) => {
                    return Err(RootUnresolved(format!("{}: {error}", marker.display())));
                }
            }
        }
        Ok(self.to_path_buf())
    }

    fn linked_checkout(&self, marker: &Path) -> Result<PathBuf, RootUnresolved> {
        let unreadable =
            |path: &Path, error: io::Error| RootUnresolved(format!("{}: {error}", path.display()));
        let text = fs::read_to_string(marker).map_err(|error| unreadable(marker, error))?;
        let named = text
            .lines()
            .next()
            .and_then(|line| line.strip_prefix(GitLayout::GIT_DIRECTORY_LINE))
            .map(str::trim)
            .filter(|named| !named.is_empty())
            .ok_or_else(|| {
                RootUnresolved(format!("{} names no git directory", marker.display()))
            })?;
        let git_directory = self.join(named);
        if !fs::metadata(&git_directory).is_ok_and(|metadata| metadata.is_dir()) {
            return Err(RootUnresolved(format!(
                "{} names {}, which is no git directory",
                marker.display(),
                git_directory.display()
            )));
        }
        let common_file = git_directory.join(GitLayout::COMMON_DIRECTORY);
        let common = match fs::read_to_string(&common_file) {
            Ok(common) => common,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok(self.to_path_buf());
            }
            Err(error) => return Err(unreadable(&common_file, error)),
        };
        let common_directory = git_directory.join(common.trim());
        let common = fs::canonicalize(&common_directory)
            .map_err(|error| unreadable(&common_directory, error))?;
        match (common.file_name(), common.parent()) {
            (Some(name), Some(root)) if name == GitLayout::MARKER => Ok(root.to_path_buf()),
            _ => Err(RootUnresolved(format!(
                "{} is no main checkout's git directory",
                common.display()
            ))),
        }
    }
}

/// A key path with its trust root segment named.
trait NamesTrustKey {
    /// Each segment's name: a Key's own, the trust root's path for the
    /// TrustRoot segment; None when that path is not UTF-8.
    fn names(&self, root: &Path) -> Option<Vec<String>>;
}

impl NamesTrustKey for TrustKey {
    fn names(&self, root: &Path) -> Option<Vec<String>> {
        self.0
            .iter()
            .map(|segment| match segment {
                TrustKeySegment::Key(name) => Some(name.clone()),
                TrustKeySegment::TrustRoot => root.to_str().map(str::to_owned),
            })
            .collect()
    }
}

/// The trust file's JSON, as read.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TrustDocument(Value);

pub(crate) trait EditsTrustDocument: Sized {
    /// The document a file's text holds: an absent file is an empty object,
    /// and a text that is not JSON is refused Unparsed.
    fn read(text: Option<&str>) -> Result<Self, WorkspaceTrustFault>;
    /// The value at `key`, if every segment of it is there.
    fn at(&self, key: &[String]) -> Option<&Value>;
    /// The document with `value` at `key`, each object on the way made where
    /// it is missing and every other key kept; a value on the way that is
    /// not an object is refused NotAnObject.
    fn with(self, key: &[String], value: Value) -> Result<Self, WorkspaceTrustFault>;
    fn text(&self) -> Result<String, WorkspaceTrustFault>;
}

impl EditsTrustDocument for TrustDocument {
    fn read(text: Option<&str>) -> Result<Self, WorkspaceTrustFault> {
        match text {
            None => Ok(Self(Value::Object(Map::new()))),
            Some(text) => serde_json::from_str(text)
                .map(Self)
                .map_err(|_| WorkspaceTrustFault::Unparsed),
        }
    }

    fn at(&self, key: &[String]) -> Option<&Value> {
        key.iter()
            .try_fold(&self.0, |node, segment| node.as_object()?.get(segment))
    }

    fn with(mut self, key: &[String], value: Value) -> Result<Self, WorkspaceTrustFault> {
        let (last, way) = key.split_last().ok_or(WorkspaceTrustFault::NotAnObject)?;
        let mut node = &mut self.0;
        for segment in way {
            node = node
                .as_object_mut()
                .ok_or(WorkspaceTrustFault::NotAnObject)?
                .entry(segment.clone())
                .or_insert_with(|| Value::Object(Map::new()));
        }
        node.as_object_mut()
            .ok_or(WorkspaceTrustFault::NotAnObject)?
            .insert(last.clone(), value);
        Ok(self)
    }

    fn text(&self) -> Result<String, WorkspaceTrustFault> {
        serde_json::to_string_pretty(&self.0).map_err(|_| WorkspaceTrustFault::Unwritten)
    }
}

/// The trust file as a grant reads and replaces it.
pub(crate) trait KeepsTrustFile {
    /// Its text; None while there is no file.
    fn read_trust_file(&self, file: &Path) -> io::Result<Option<String>>;
    /// `text` written to a temporary file beside it, then renamed over it.
    fn replace_trust_file(&self, file: &Path, text: &str) -> io::Result<()>;
}

/// The trust file on disk.
pub(crate) struct DiskTrustFile;

impl KeepsTrustFile for DiskTrustFile {
    fn read_trust_file(&self, file: &Path) -> io::Result<Option<String>> {
        match fs::read_to_string(file) {
            Ok(text) => Ok(Some(text)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    /// A file that is a link is replaced where it points, so the link
    /// stays; the replacement keeps the replaced file's permissions, and a
    /// new file is its owner's alone.
    fn replace_trust_file(&self, file: &Path, text: &str) -> io::Result<()> {
        let target = match fs::canonicalize(file) {
            Ok(target) => target,
            Err(error) if error.kind() == io::ErrorKind::NotFound => file.to_path_buf(),
            Err(error) => return Err(error),
        };
        let directory = target
            .parent()
            .ok_or_else(|| io::Error::other("the trust file lies in no directory"))?;
        let mut beside = tempfile::NamedTempFile::new_in(directory)?;
        beside.write_all(text.as_bytes())?;
        match fs::metadata(&target) {
            Ok(metadata) => beside.as_file().set_permissions(metadata.permissions())?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
        beside.as_file().sync_all()?;
        beside.persist(&target).map_err(|error| error.error)?;
        fs::File::open(directory)?.sync_all()
    }
}

/// One declaration's trust, granted for one start.
pub(crate) trait GrantsTrust {
    /// Finds the trust root of `launch_directory`, writes the declared value
    /// at its key unless the file holds it already, and reads it back. The
    /// trust root that is the home itself is refused RootIsHome and nothing
    /// is written: a harness keeps no trust for its home.
    fn granted(
        &self,
        home: &Path,
        launch_directory: &Path,
        files: &dyn KeepsTrustFile,
    ) -> Result<(), WorkspaceTrustRefusal>;
}

impl GrantsTrust for WorkspaceTrust {
    fn granted(
        &self,
        home: &Path,
        launch_directory: &Path,
        files: &dyn KeepsTrustFile,
    ) -> Result<(), WorkspaceTrustRefusal> {
        let file = self.trust_file_location.trust_file(home);
        let refused = |root: &Path, fault: WorkspaceTrustFault| WorkspaceTrustRefusal {
            trust_file_path: TrustFilePath(file.display().to_string()),
            trust_root_path: TrustRootPath(root.display().to_string()),
            workspace_trust_fault: fault,
        };
        let logged = |root: &Path, fault: WorkspaceTrustFault, error: &dyn std::fmt::Display| {
            eprintln!(
                "flow-nexus: workspace trust in {} for {}: {fault:?}: {error}",
                file.display(),
                root.display()
            );
            refused(root, fault)
        };
        let root = self
            .trust_root_rule
            .trust_root(launch_directory)
            .map_err(|unresolved| {
                logged(
                    launch_directory,
                    WorkspaceTrustFault::RootUnresolved,
                    &unresolved.0,
                )
            })?;
        if fs::canonicalize(home).unwrap_or_else(|_| home.to_path_buf()) == root {
            return Err(refused(&root, WorkspaceTrustFault::RootIsHome));
        }
        let key = self
            .trust_key
            .names(&root)
            .ok_or_else(|| refused(&root, WorkspaceTrustFault::RootUnresolved))?;
        let value = serde_json::from_str::<Value>(&self.trust_value.0)
            .map_err(|error| logged(&root, WorkspaceTrustFault::ValueNotJson, &error))?;
        let read = files
            .read_trust_file(&file)
            .map_err(|error| logged(&root, WorkspaceTrustFault::Unreadable, &error))?;
        let document =
            TrustDocument::read(read.as_deref()).map_err(|fault| refused(&root, fault))?;
        if document.at(&key) != Some(&value) {
            let text = document
                .with(&key, value.clone())
                .and_then(|merged| merged.text())
                .map_err(|fault| refused(&root, fault))?;
            files
                .replace_trust_file(&file, &text)
                .map_err(|error| logged(&root, WorkspaceTrustFault::Unwritten, &error))?;
        }
        // Read back just before the start: a writer that replaced the file
        // since leaves the key as it left it.
        let read_back = files
            .read_trust_file(&file)
            .map_err(|error| logged(&root, WorkspaceTrustFault::ReadBackDiffers, &error))?;
        match TrustDocument::read(read_back.as_deref()) {
            Ok(document) if document.at(&key) == Some(&value) => Ok(()),
            _ => Err(refused(&root, WorkspaceTrustFault::ReadBackDiffers)),
        }
    }
}

/// The trust a harness's declaration asks for, before a start of it.
pub(crate) trait GrantsDeclaredTrust {
    /// With no declaration, nothing is read or written.
    fn granted_before_start(
        &self,
        home: &Path,
        launch_directory: &Path,
        files: &dyn KeepsTrustFile,
    ) -> Result<(), WorkspaceTrustRefusal>;
}

impl GrantsDeclaredTrust for Option<WorkspaceTrust> {
    fn granted_before_start(
        &self,
        home: &Path,
        launch_directory: &Path,
        files: &dyn KeepsTrustFile,
    ) -> Result<(), WorkspaceTrustRefusal> {
        match self {
            None => Ok(()),
            Some(declaration) => declaration.granted(home, launch_directory, files),
        }
    }
}

/// One grant at a time: two starts at once would each merge into the file
/// as they read it, and the later rename would drop the earlier key.
static TRUST_FILE_GRANTS: Mutex<()> = Mutex::new(());

/// The grant a start of a harness makes in its launch directory.
pub(crate) trait GrantsWorkspaceTrust {
    /// Ok when the harness declares no workspace trust or its key reads back
    /// as declared; a refusal is RefusedBeforeSubmit, WorkspaceUntrusted.
    fn grant_workspace_trust(
        &self,
        harness_kind: &HarnessKind,
        launch_directory: &Path,
    ) -> Result<(), SpawnFailure>;
}

impl GrantsWorkspaceTrust for RunningNexus {
    fn grant_workspace_trust(
        &self,
        harness_kind: &HarnessKind,
        launch_directory: &Path,
    ) -> Result<(), SpawnFailure> {
        use crate::store::workspace_trust::ReadsWorkspaceTrust;
        use crate::store::{DefaultConfiguration, ReadsAnchors};
        let declaration = self.store.workspace_trust(harness_kind).map_err(|error| {
            SpawnFailure::NotSubmitted(format!(
                "the workspace trust declaration could not be read: {error}"
            ))
        })?;
        if declaration.is_none() {
            return Ok(());
        }
        let home = DefaultConfiguration::from_environment().home;
        let _grant = TRUST_FILE_GRANTS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        declaration
            .granted_before_start(&home, launch_directory, &DiskTrustFile)
            .map_err(|refusal| {
                SpawnFailure::RefusedBeforeSubmit(SpawnRefusalCause::WorkspaceUntrusted(refusal))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use meta_signal_flow::generated::signal::Path as DeclaredPath;
    use std::cell::Cell;
    use std::os::unix::fs::MetadataExt;

    /// The declaration his Persona configuration would carry for Claude, as
    /// the meta socket reads it.
    const CLAUDE_DECLARATION: &str = "Configure.WorkspaceTrust.{ Claude UnderHome.«.claude.json» [ Key.«projects» TrustRoot Key.«hasTrustDialogAccepted» ] «true» RepositoryMainCheckout }";

    trait ReadsDeclaration {
        fn declaration(line: &str) -> WorkspaceTrust;
    }

    impl ReadsDeclaration for WorkspaceTrust {
        fn declaration(line: &str) -> WorkspaceTrust {
            use datom_codec::{Actualizing, Budget, Potential};
            let mut budget = Budget {
                remaining: 1 << 20,
                reader: protos::ReaderBudget::try_from(1 << 20).expect("a reader budget"),
                depth: 0,
                maximum_depth: 1024,
            };
            match Potential::<meta_signal_flow::Input>::from(line)
                .actualize(&mut budget)
                .unwrap_or_else(|error| panic!("{line}: {error:?}"))
            {
                meta_signal_flow::Input::Configure(
                    meta_signal_flow::ConfigurationChange::WorkspaceTrust(declared),
                ) => declared,
                other => panic!("{line} declares no workspace trust: {other:?}"),
            }
        }
    }

    fn claude() -> WorkspaceTrust {
        WorkspaceTrust::declaration(CLAUDE_DECLARATION)
    }

    fn in_launch_directory() -> WorkspaceTrust {
        WorkspaceTrust {
            trust_root_rule: TrustRootRule::LaunchDirectory,
            ..claude()
        }
    }

    /// A home and a launch directory beside it, both under a temporary
    /// directory.
    struct Place {
        _directory: tempfile::TempDir,
        home: PathBuf,
        work: PathBuf,
    }

    impl Place {
        fn new() -> Self {
            let directory = tempfile::tempdir().expect("a temporary directory");
            let root = fs::canonicalize(directory.path()).expect("the directory resolves");
            let home = root.join("home");
            let work = root.join("work");
            fs::create_dir_all(&home).expect("home");
            fs::create_dir_all(&work).expect("work");
            Self {
                _directory: directory,
                home,
                work,
            }
        }

        fn trust_file(&self) -> PathBuf {
            self.home.join(".claude.json")
        }

        fn work_key(&self) -> String {
            self.work.display().to_string()
        }

        fn written(&self) -> Value {
            serde_json::from_str(&fs::read_to_string(self.trust_file()).expect("the file reads"))
                .expect("the file is JSON")
        }
    }

    /// The trust file on disk, with every call counted.
    #[derive(Default)]
    struct CountedFiles {
        reads: Cell<usize>,
        replacements: Cell<usize>,
    }

    impl KeepsTrustFile for CountedFiles {
        fn read_trust_file(&self, file: &Path) -> io::Result<Option<String>> {
            self.reads.set(self.reads.get() + 1);
            DiskTrustFile.read_trust_file(file)
        }

        fn replace_trust_file(&self, file: &Path, text: &str) -> io::Result<()> {
            self.replacements.set(self.replacements.get() + 1);
            DiskTrustFile.replace_trust_file(file, text)
        }
    }

    /// The trust file with another writer behind Flow: each replacement is
    /// followed at once by the other writer's own copy, as it read the file
    /// before Flow wrote.
    struct OverwrittenFiles;

    impl KeepsTrustFile for OverwrittenFiles {
        fn read_trust_file(&self, file: &Path) -> io::Result<Option<String>> {
            DiskTrustFile.read_trust_file(file)
        }

        fn replace_trust_file(&self, file: &Path, text: &str) -> io::Result<()> {
            let before = DiskTrustFile.read_trust_file(file)?.unwrap_or_default();
            DiskTrustFile.replace_trust_file(file, text)?;
            DiskTrustFile.replace_trust_file(file, &before)
        }
    }

    #[test]
    fn the_claude_declaration_reads_as_one_value_and_is_whole() {
        let declared = claude();
        assert_eq!(declared.harness_kind, HarnessKind::Claude);
        assert_eq!(
            declared.trust_file_location,
            TrustFileLocation::UnderHome(DeclaredPath(".claude.json".into()))
        );
        assert_eq!(
            declared.trust_key.0,
            vec![
                TrustKeySegment::Key("projects".into()),
                TrustKeySegment::TrustRoot,
                TrustKeySegment::Key("hasTrustDialogAccepted".into()),
            ]
        );
        assert_eq!(declared.trust_value.0, "true");
        assert_eq!(
            declared.trust_root_rule,
            TrustRootRule::RepositoryMainCheckout
        );
        assert_eq!(declared.declaration_fault(), None);
    }

    #[test]
    fn a_declaration_that_cannot_be_granted_is_faulted() {
        let absolute_under_home = WorkspaceTrust {
            trust_file_location: TrustFileLocation::UnderHome(DeclaredPath(
                "/etc/trust.json".into(),
            )),
            ..claude()
        };
        let leaving_home = WorkspaceTrust {
            trust_file_location: TrustFileLocation::UnderHome(DeclaredPath("../trust.json".into())),
            ..claude()
        };
        let relative = WorkspaceTrust {
            trust_file_location: TrustFileLocation::Absolute(DeclaredPath("trust.json".into())),
            ..claude()
        };
        let no_root = WorkspaceTrust {
            trust_key: TrustKey(vec![TrustKeySegment::Key("projects".into())]),
            ..claude()
        };
        let two_roots = WorkspaceTrust {
            trust_key: TrustKey(vec![TrustKeySegment::TrustRoot, TrustKeySegment::TrustRoot]),
            ..claude()
        };
        let not_json = WorkspaceTrust {
            trust_value: meta_signal_flow::TrustValue("yes".into()),
            ..claude()
        };
        for (declared, fault) in [
            (
                absolute_under_home,
                WorkspaceTrustDeclarationFault::FileNotPlaced,
            ),
            (leaving_home, WorkspaceTrustDeclarationFault::FileNotPlaced),
            (relative, WorkspaceTrustDeclarationFault::FileNotPlaced),
            (no_root, WorkspaceTrustDeclarationFault::TrustRootNotOnce),
            (two_roots, WorkspaceTrustDeclarationFault::TrustRootNotOnce),
            (not_json, WorkspaceTrustDeclarationFault::ValueNotJson),
        ] {
            assert_eq!(declared.declaration_fault(), Some(fault));
        }
    }

    #[test]
    fn the_merge_keeps_every_other_key_and_value() {
        let place = Place::new();
        let before = serde_json::json!({
            "numStartups": 41,
            "oauthAccount": { "emailAddress": "someone@example.invalid", "scopes": ["a", "b"] },
            "projects": {
                "/elsewhere": { "hasTrustDialogAccepted": false, "allowedTools": ["Bash"] },
                place.work_key(): { "lastCost": 1.5, "mcpServers": {} }
            },
            "tipsHistory": null
        });
        fs::write(place.trust_file(), serde_json::to_string(&before).unwrap()).unwrap();
        in_launch_directory()
            .granted(&place.home, &place.work, &DiskTrustFile)
            .expect("the trust is granted");
        let mut expected = before.clone();
        expected["projects"][place.work_key()]["hasTrustDialogAccepted"] = Value::Bool(true);
        assert_eq!(place.written(), expected);
    }

    #[test]
    fn an_absent_file_is_made_with_the_objects_on_the_way() {
        let place = Place::new();
        in_launch_directory()
            .granted(&place.home, &place.work, &DiskTrustFile)
            .expect("the trust is granted");
        assert_eq!(
            place.written(),
            serde_json::json!({ "projects": { place.work_key(): { "hasTrustDialogAccepted": true } } })
        );
        assert_eq!(
            fs::metadata(place.trust_file()).unwrap().mode() & 0o777,
            0o600,
            "a new trust file is its owner's alone"
        );
    }

    #[test]
    fn an_existing_true_value_is_left_as_it_is() {
        let place = Place::new();
        // Written as no serializer here would write it: any rewrite shows.
        let text = format!(
            "{{\"zeta\":1,   \"projects\":{{\"{}\":{{\"hasTrustDialogAccepted\":true}}}},\"alpha\":[ ]}}\n",
            place.work_key()
        );
        fs::write(place.trust_file(), &text).unwrap();
        let inode = fs::metadata(place.trust_file()).unwrap().ino();
        let files = CountedFiles::default();
        in_launch_directory()
            .granted(&place.home, &place.work, &files)
            .expect("the trust is granted");
        assert_eq!(files.replacements.get(), 0);
        assert_eq!(fs::read_to_string(place.trust_file()).unwrap(), text);
        assert_eq!(fs::metadata(place.trust_file()).unwrap().ino(), inode);
    }

    #[test]
    fn a_file_that_is_not_json_is_refused_and_left_as_it_is() {
        let place = Place::new();
        let text = "{ \"projects\": ";
        fs::write(place.trust_file(), text).unwrap();
        assert_eq!(
            in_launch_directory().granted(&place.home, &place.work, &DiskTrustFile),
            Err(WorkspaceTrustRefusal {
                trust_file_path: TrustFilePath(place.trust_file().display().to_string()),
                trust_root_path: TrustRootPath(place.work_key()),
                workspace_trust_fault: WorkspaceTrustFault::Unparsed,
            })
        );
        assert_eq!(fs::read_to_string(place.trust_file()).unwrap(), text);
    }

    #[test]
    fn a_value_on_the_way_that_is_not_an_object_is_refused_and_left() {
        let place = Place::new();
        let text = "{\"projects\":[]}";
        fs::write(place.trust_file(), text).unwrap();
        assert_eq!(
            in_launch_directory()
                .granted(&place.home, &place.work, &DiskTrustFile)
                .map_err(|refusal| refusal.workspace_trust_fault),
            Err(WorkspaceTrustFault::NotAnObject)
        );
        assert_eq!(fs::read_to_string(place.trust_file()).unwrap(), text);
    }

    #[test]
    fn a_readback_that_fails_refuses_the_start() {
        let place = Place::new();
        fs::write(place.trust_file(), "{\"numStartups\":2}").unwrap();
        assert_eq!(
            in_launch_directory().granted(&place.home, &place.work, &OverwrittenFiles),
            Err(WorkspaceTrustRefusal {
                trust_file_path: TrustFilePath(place.trust_file().display().to_string()),
                trust_root_path: TrustRootPath(place.work_key()),
                workspace_trust_fault: WorkspaceTrustFault::ReadBackDiffers,
            })
        );
    }

    #[test]
    fn the_home_itself_is_refused_and_nothing_is_written() {
        let place = Place::new();
        assert_eq!(
            in_launch_directory()
                .granted(&place.home, &place.home, &DiskTrustFile)
                .map_err(|refusal| refusal.workspace_trust_fault),
            Err(WorkspaceTrustFault::RootIsHome)
        );
        assert!(!place.trust_file().exists());
    }

    #[test]
    fn no_declaration_means_no_read_and_no_write() {
        let place = Place::new();
        let files = CountedFiles::default();
        None::<WorkspaceTrust>
            .granted_before_start(&place.home, &place.work, &files)
            .expect("nothing is asked");
        assert_eq!((files.reads.get(), files.replacements.get()), (0, 0));
        assert_eq!(fs::read_dir(&place.home).unwrap().count(), 0);
        Some(in_launch_directory())
            .granted_before_start(&place.home, &place.work, &files)
            .expect("a declared trust is granted");
        assert_eq!(files.replacements.get(), 1);
    }

    /// A main checkout at `main`, with a linked worktree at `tree` whose
    /// `.git` names its git directory relatively, as `git worktree add
    /// --relative-paths` writes it.
    fn repository_with_worktree(place: &Place) -> (PathBuf, PathBuf) {
        let main = place.work.join("main");
        let tree = place.work.join("tree");
        let git_directory = main.join(".git/worktrees/tree");
        fs::create_dir_all(&git_directory).unwrap();
        fs::create_dir_all(tree.join("deep/er")).unwrap();
        fs::write(git_directory.join("commondir"), "../..\n").unwrap();
        fs::write(tree.join(".git"), "gitdir: ../main/.git/worktrees/tree\n").unwrap();
        fs::create_dir_all(main.join("src")).unwrap();
        (main, tree)
    }

    #[test]
    fn a_worktree_keys_its_trust_on_the_main_checkout() {
        let place = Place::new();
        let (main, tree) = repository_with_worktree(&place);
        let rule = TrustRootRule::RepositoryMainCheckout;
        assert_eq!(rule.trust_root(&tree.join("deep/er")), Ok(main.clone()));
        assert_eq!(rule.trust_root(&tree), Ok(main.clone()));
        assert_eq!(rule.trust_root(&main.join("src")), Ok(main.clone()));
        assert_eq!(
            TrustRootRule::LaunchDirectory.trust_root(&tree),
            Ok(tree.clone())
        );
        claude()
            .granted(&place.home, &tree.join("deep"), &DiskTrustFile)
            .expect("the trust is granted");
        assert_eq!(
            place.written(),
            serde_json::json!({ "projects": { main.display().to_string(): { "hasTrustDialogAccepted": true } } })
        );
    }

    #[test]
    fn a_submodule_and_a_directory_outside_any_repository_are_their_own_roots() {
        let place = Place::new();
        let (main, _) = repository_with_worktree(&place);
        let module = main.join("vendor/module");
        let module_git = main.join(".git/modules/module");
        fs::create_dir_all(&module_git).unwrap();
        fs::create_dir_all(module.join("lib")).unwrap();
        fs::write(
            module.join(".git"),
            format!("gitdir: {}\n", module_git.display()),
        )
        .unwrap();
        let rule = TrustRootRule::RepositoryMainCheckout;
        assert_eq!(rule.trust_root(&module.join("lib")), Ok(module));
        let outside = place.work.join("loose");
        fs::create_dir_all(&outside).unwrap();
        assert_eq!(rule.trust_root(&outside), Ok(outside));
    }

    #[test]
    fn a_worktree_whose_main_checkout_is_gone_is_refused_unresolved() {
        let place = Place::new();
        let (main, tree) = repository_with_worktree(&place);
        fs::write(
            main.join(".git/worktrees/tree/commondir"),
            "../../../moved/.git\n",
        )
        .unwrap();
        let orphan = place.work.join("orphan");
        fs::create_dir_all(&orphan).unwrap();
        fs::write(
            orphan.join(".git"),
            "gitdir: ../gone/.git/worktrees/orphan\n",
        )
        .unwrap();
        for launch_directory in [&tree, &orphan] {
            assert_eq!(
                claude()
                    .granted(&place.home, launch_directory, &DiskTrustFile)
                    .map_err(|refusal| refusal.workspace_trust_fault),
                Err(WorkspaceTrustFault::RootUnresolved)
            );
        }
        assert!(!place.trust_file().exists());
    }

    /// Through the meta socket: none is declared at first, and a start then
    /// writes nothing; a declaration is shown in the snapshot and granted at
    /// a start of its harness alone; one that cannot be granted is refused
    /// and the one held stays; Remove takes it away.
    #[test]
    fn the_meta_socket_configures_shows_and_removes_one_harness_s_trust() {
        use crate::Dispatches;
        use crate::store::ManagesMetaflowState;
        use meta_signal_flow::{ConfigurationChange, ConfigureRefusal, Input, Output, Removal};
        let fixture = crate::tests::configuring::ConfiguredStore::new();
        let nexus = fixture.open();
        let place = Place::new();
        let declared = WorkspaceTrust {
            trust_file_location: TrustFileLocation::Absolute(DeclaredPath(
                place.trust_file().display().to_string(),
            )),
            trust_root_rule: TrustRootRule::LaunchDirectory,
            ..claude()
        };
        let shown = || {
            nexus
                .store
                .configuration_snapshot()
                .expect("the snapshot reads")
                .expect("the Nexus is configured")
                .configured_workspace_trusts
                .0
        };
        assert!(shown().is_empty(), "no harness declares its trust at first");
        nexus
            .grant_workspace_trust(&HarnessKind::Claude, &place.work)
            .expect("nothing is asked of an undeclared harness");
        assert!(!place.trust_file().exists());

        let configure = ConfigurationChange::WorkspaceTrust(declared.clone());
        assert_eq!(
            nexus.dispatch_meta(Input::Configure(configure.clone())),
            Output::Configured(configure)
        );
        assert_eq!(shown(), vec![declared.clone()]);
        nexus
            .grant_workspace_trust(&HarnessKind::Codex, &place.work)
            .expect("nothing is asked of a harness that declares none");
        assert!(!place.trust_file().exists());
        nexus
            .grant_workspace_trust(&HarnessKind::Claude, &place.work)
            .expect("the declared trust is granted");
        assert_eq!(
            place.written(),
            serde_json::json!({ "projects": { place.work_key(): { "hasTrustDialogAccepted": true } } })
        );
        fs::write(place.trust_file(), "{ not json").unwrap();
        assert_eq!(
            nexus.grant_workspace_trust(&HarnessKind::Claude, &place.work),
            Err(SpawnFailure::RefusedBeforeSubmit(
                SpawnRefusalCause::WorkspaceUntrusted(WorkspaceTrustRefusal {
                    trust_file_path: TrustFilePath(place.trust_file().display().to_string()),
                    trust_root_path: TrustRootPath(place.work_key()),
                    workspace_trust_fault: WorkspaceTrustFault::Unparsed,
                })
            ))
        );

        let unwritable = WorkspaceTrust {
            trust_value: meta_signal_flow::TrustValue("yes".into()),
            ..declared.clone()
        };
        assert_eq!(
            nexus.dispatch_meta(Input::Configure(ConfigurationChange::WorkspaceTrust(
                unwritable
            ))),
            Output::ConfigureRefused(ConfigureRefusal::WorkspaceTrustRefused(
                WorkspaceTrustDeclarationFault::ValueNotJson
            ))
        );
        assert_eq!(shown(), vec![declared]);
        let removal = Removal::WorkspaceTrust(HarnessKind::Claude);
        assert_eq!(
            nexus.dispatch_meta(Input::Remove(removal.clone())),
            Output::Removed(removal)
        );
        assert!(shown().is_empty());
    }

    /// The refusal fits the archived room the 0.97 cause took, so a stored
    /// 0.97 refusal still reads byte for byte as this one.
    #[test]
    fn the_spawn_refusal_cause_keeps_its_archived_shape() {
        assert_eq!(
            std::mem::size_of::<rkyv::Archived<signal_flow::SpawnRefusalCause>>(),
            std::mem::size_of::<rkyv::Archived<predecessor_signal_flow::SpawnRefusalCause>>()
        );
        let old = predecessor_signal_flow::HarnessSpawnRefusal {
            spawn_refusal_cause: predecessor_signal_flow::SpawnRefusalCause::Herdr(
                predecessor_signal_flow::HerdrRefusal {
                    herdr_error_code_option: Some(predecessor_signal_flow::HerdrErrorCode(
                        "agent_start_failed".into(),
                    )),
                    herdr_error_message: predecessor_signal_flow::HerdrErrorMessage(
                        "the pane is gone".into(),
                    ),
                },
            ),
            opened_thread_option: None,
        };
        let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&old).expect("the old refusal writes");
        let read =
            rkyv::from_bytes::<signal_flow::HarnessSpawnRefusal, rkyv::rancor::Error>(&bytes)
                .expect("the old refusal reads as the current one");
        assert_eq!(
            read,
            signal_flow::HarnessSpawnRefusal {
                spawn_refusal_cause: SpawnRefusalCause::Herdr(signal_flow::HerdrRefusal {
                    herdr_error_code_option: Some(signal_flow::HerdrErrorCode(
                        "agent_start_failed".into(),
                    )),
                    herdr_error_message: signal_flow::HerdrErrorMessage("the pane is gone".into()),
                }),
                opened_thread_option: None,
            }
        );
        let untrusted = SpawnRefusalCause::WorkspaceUntrusted(WorkspaceTrustRefusal {
            trust_file_path: TrustFilePath("/a/very/long/path/to/the/trust/file.json".into()),
            trust_root_path: TrustRootPath("/a/very/long/path/to/the/trust/root".into()),
            workspace_trust_fault: WorkspaceTrustFault::ReadBackDiffers,
        });
        let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&untrusted).expect("the refusal writes");
        assert_eq!(
            rkyv::from_bytes::<SpawnRefusalCause, rkyv::rancor::Error>(&bytes)
                .expect("the refusal reads"),
            untrusted
        );
    }
}
