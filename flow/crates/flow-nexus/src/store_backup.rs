//! The store's backup, made before its Matrix format is upgraded.
//!
//! A Flow opens a store an older format wrote by upgrading it in place, and
//! an earlier Flow refuses what a later one stamped, so an upgrade cannot be
//! rolled back. Before the open, the daemon reads the store's stamp, and a
//! store of an older format is copied, never over a file, to the directory a
//! place option declares, and the copy is verified byte for byte.

use crate::generated::memory::{FlowStoreState, NexusVersion};
use crate::store::writer_version::{NamesMatrixFormat, ReadsStampedWriter, VersionsState};
use crate::store::{FlowStore, StoreError};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

/// Why the daemon is not to start, as the backup finds it. Nothing is
/// written but the one partial copy this step made and removed.
#[derive(Debug, thiserror::Error)]
pub enum StoreBackupRefusal {
    #[error("{0}")]
    Unread(#[from] StoreError),
    #[error(
        "the store {store} is stamped {stamped} and this Flow {running} upgrades it, which no earlier Flow can undo; declare the directory its backup is copied to in {declaration}: one datom, an absolute path, for example /var/backups/flow"
    )]
    NoDirectory {
        store: String,
        stamped: String,
        running: String,
        declaration: String,
    },
    #[error(
        "the store backup directory {directory} (declared in {declaration}) is not a directory; the Nexus does not make it"
    )]
    DirectoryAbsent {
        directory: String,
        declaration: String,
    },
    #[error(
        "the backup {backup} exists and differs from the store {store}; it is left as it is, and the Nexus overwrites no backup"
    )]
    BackupDiffers { store: String, backup: String },
    #[error("the backup {backup} of the store {store} could not be made: {reason}")]
    NotCopied {
        store: String,
        backup: String,
        reason: String,
    },
    #[error(
        "the backup {backup} of the store {store} differs from it; the partial copy is removed and the store is untouched"
    )]
    NotVerified { store: String, backup: String },
}

/// The store a daemon is about to open, and where its backup goes.
pub struct StoreBackup {
    store: PathBuf,
    directory: Option<PathBuf>,
    /// The file that declares `directory`, named when none is declared.
    declaration: PathBuf,
}

pub trait BuildsStoreBackup: Sized {
    fn new(store: PathBuf, directory: Option<PathBuf>, declaration: PathBuf) -> Self;
}

impl BuildsStoreBackup for StoreBackup {
    fn new(store: PathBuf, directory: Option<PathBuf>, declaration: PathBuf) -> Self {
        Self {
            store,
            directory,
            declaration,
        }
    }
}

pub trait BacksUpStore {
    /// Ok when no backup is needed, or when one is made and verified.
    fn back_up_before_upgrade(&self) -> Result<(), StoreBackupRefusal>;
}

trait NamesNexusVersion {
    fn dotted(&self) -> String;
    fn backup_file_name(&self) -> String;
}

impl NamesNexusVersion for NexusVersion {
    fn dotted(&self) -> String {
        format!("{}.{}.{}", self.major.0, self.subversion.0, self.revision.0)
    }

    fn backup_file_name(&self) -> String {
        format!("flow-{}.sema", self.dotted())
    }
}

trait ComparesFiles {
    /// Whether the files hold the same bytes, read back in chunks.
    fn holds_same_bytes_as(&self, other: &Path) -> std::io::Result<bool>;
}

impl ComparesFiles for Path {
    fn holds_same_bytes_as(&self, other: &Path) -> std::io::Result<bool> {
        const CHUNK: usize = 1 << 20;
        let (mut first, mut second) = (std::fs::File::open(self)?, std::fs::File::open(other)?);
        if first.metadata()?.len() != second.metadata()?.len() {
            return Ok(false);
        }
        let (mut left, mut right) = (vec![0_u8; CHUNK], vec![0_u8; CHUNK]);
        loop {
            let read = first.read(&mut left)?;
            if read == 0 {
                return Ok(second.read(&mut right)? == 0);
            }
            second.read_exact(&mut right[..read])?;
            if left[..read] != right[..read] {
                return Ok(false);
            }
        }
    }
}

trait CopiesStoreBackup {
    fn back_up_for(&self, running: &NexusVersion) -> Result<(), StoreBackupRefusal>;

    /// The store's bytes into a file that did not exist, synced. A copy that
    /// fails once the file exists is removed: it is this step's own.
    fn copy_without_overwriting(&self, backup: &Path) -> std::io::Result<()>;
}

impl CopiesStoreBackup for StoreBackup {
    fn back_up_for(&self, running: &NexusVersion) -> Result<(), StoreBackupRefusal> {
        let Some(stamped) = FlowStore::stamped_writer(&self.store)? else {
            return Ok(());
        };
        let older =
            (stamped.major.0, stamped.subversion.0) < (running.major.0, running.subversion.0);
        if stamped.shares_format_with(running) || !older {
            return Ok(());
        }
        let store = self.store.display().to_string();
        let Some(directory) = &self.directory else {
            return Err(StoreBackupRefusal::NoDirectory {
                store,
                stamped: stamped.dotted(),
                running: running.dotted(),
                declaration: self.declaration.display().to_string(),
            });
        };
        if !directory.is_dir() {
            return Err(StoreBackupRefusal::DirectoryAbsent {
                directory: directory.display().to_string(),
                declaration: self.declaration.display().to_string(),
            });
        }
        let backup = directory.join(stamped.backup_file_name());
        let shown = backup.display().to_string();
        match self.copy_without_overwriting(&backup) {
            Ok(()) => {
                if !self.store.holds_same_bytes_as(&backup).unwrap_or(false) {
                    let _ = std::fs::remove_file(&backup);
                    return Err(StoreBackupRefusal::NotVerified {
                        store,
                        backup: shown,
                    });
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                match self.store.holds_same_bytes_as(&backup) {
                    Ok(true) => eprintln!(
                        "flow-nexus: the backup {shown} already holds the store {store} byte for byte: an earlier attempt's verified backup"
                    ),
                    Ok(false) => {
                        return Err(StoreBackupRefusal::BackupDiffers {
                            store,
                            backup: shown,
                        });
                    }
                    Err(error) => {
                        return Err(StoreBackupRefusal::NotCopied {
                            store,
                            backup: shown,
                            reason: format!("the existing backup cannot be compared: {error}"),
                        });
                    }
                }
            }
            Err(error) => {
                return Err(StoreBackupRefusal::NotCopied {
                    store,
                    backup: shown,
                    reason: error.to_string(),
                });
            }
        }
        eprintln!(
            "flow-nexus: the store {store} stamped {} is backed up to {shown} and verified; this Flow {} upgrades it",
            stamped.dotted(),
            running.dotted()
        );
        Ok(())
    }

    fn copy_without_overwriting(&self, backup: &Path) -> std::io::Result<()> {
        let mut source = std::fs::File::open(&self.store)?;
        let mut target = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(backup)?;
        let copied = std::io::copy(&mut source, &mut target)
            .and_then(|_| target.flush())
            .and_then(|()| target.sync_all());
        if copied.is_err() {
            drop(target);
            let _ = std::fs::remove_file(backup);
        }
        copied
    }
}

impl BacksUpStore for StoreBackup {
    fn back_up_before_upgrade(&self) -> Result<(), StoreBackupRefusal> {
        self.back_up_for(&FlowStoreState::writer())
    }
}

#[cfg(test)]
mod tests {
    use super::{
        BacksUpStore, BuildsStoreBackup, NamesNexusVersion, StoreBackup, StoreBackupRefusal,
    };
    use crate::generated::memory::FlowStoreState;
    use crate::generated::memory::{Major, NexusVersion, Revision, Subversion};
    use crate::store::writer_version::{ReadsStampedWriter, StampsWriterForTest, VersionsState};
    use crate::store::{ConfigurationOnlyStore, ConfiguresOnlyStore, FlowStore};
    use std::path::PathBuf;

    struct Fixture {
        directory: tempfile::TempDir,
    }

    fn version(major: i64, subversion: i64, revision: i64) -> NexusVersion {
        NexusVersion {
            major: Major(major),
            subversion: Subversion(subversion),
            revision: Revision(revision),
        }
    }

    impl Fixture {
        /// A store of this format, stamped as `stamp` says, or not made.
        fn new(stamp: Option<NexusVersion>) -> Self {
            let fixture = Self {
                directory: tempfile::tempdir().expect("temporary directory"),
            };
            if let Some(stamp) = stamp {
                drop(ConfigurationOnlyStore::open(&fixture.store()).expect("a fresh store opens"));
                FlowStore::stamp_writer(&fixture.store(), stamp);
            }
            std::fs::create_dir(fixture.backups()).expect("the backup directory");
            fixture
        }

        fn store(&self) -> PathBuf {
            self.directory.path().join("flow.sema")
        }

        fn backups(&self) -> PathBuf {
            self.directory.path().join("backups")
        }

        fn declaration(&self) -> PathBuf {
            self.directory
                .path()
                .join("flow-nexus-store-backup-directory.datom")
        }

        fn backup(&self, directory: Option<PathBuf>) -> StoreBackup {
            StoreBackup::new(self.store(), directory, self.declaration())
        }

        fn backups_made(&self) -> Vec<String> {
            let mut names = std::fs::read_dir(self.backups())
                .expect("the backup directory reads")
                .map(|entry| {
                    entry
                        .expect("entry")
                        .file_name()
                        .to_string_lossy()
                        .into_owned()
                })
                .collect::<Vec<_>>();
            names.sort();
            names
        }
    }

    #[test]
    fn an_older_stamp_with_a_directory_gives_a_verified_copy_named_for_the_stamp() {
        let fixture = Fixture::new(Some(version(0, 94, 10)));
        let before = std::fs::read(fixture.store()).expect("the store reads");
        fixture
            .backup(Some(fixture.backups()))
            .back_up_before_upgrade()
            .expect("the backup is made");
        assert_eq!(fixture.backups_made(), ["flow-0.94.10.sema"]);
        assert_eq!(
            std::fs::read(fixture.backups().join("flow-0.94.10.sema")).expect("backup reads"),
            before
        );
        assert_eq!(
            std::fs::read(fixture.store()).expect("store rereads"),
            before
        );
        assert_eq!(
            FlowStore::stamped_writer(&fixture.store())
                .expect("the stamp reads")
                .map(|stamp| stamp.dotted()),
            Some("0.94.10".to_owned())
        );
    }

    #[test]
    fn an_existing_equal_backup_is_accepted() {
        let fixture = Fixture::new(Some(version(0, 93, 15)));
        let backup = fixture.backups().join("flow-0.93.15.sema");
        std::fs::copy(fixture.store(), &backup).expect("an earlier attempt's copy");
        let backup_before = std::fs::metadata(&backup)
            .and_then(|metadata| metadata.modified())
            .expect("modified time");
        fixture
            .backup(Some(fixture.backups()))
            .back_up_before_upgrade()
            .expect("an equal backup is accepted");
        assert_eq!(fixture.backups_made(), ["flow-0.93.15.sema"]);
        assert_eq!(
            std::fs::metadata(&backup)
                .and_then(|metadata| metadata.modified())
                .expect("modified time"),
            backup_before
        );
    }

    #[test]
    fn an_existing_different_backup_is_refused_and_kept() {
        let fixture = Fixture::new(Some(version(0, 94, 10)));
        let backup = fixture.backups().join("flow-0.94.10.sema");
        std::fs::write(&backup, b"another store's bytes").expect("a different backup");
        let before = std::fs::read(fixture.store()).expect("the store reads");
        let refusal = fixture
            .backup(Some(fixture.backups()))
            .back_up_before_upgrade()
            .expect_err("a different backup is refused");
        assert!(matches!(refusal, StoreBackupRefusal::BackupDiffers { .. }));
        let report = refusal.to_string();
        assert!(report.contains(&backup.display().to_string()), "{report}");
        assert!(
            report.contains(&fixture.store().display().to_string()),
            "{report}"
        );
        assert_eq!(
            std::fs::read(&backup).expect("backup rereads"),
            b"another store's bytes"
        );
        assert_eq!(
            std::fs::read(fixture.store()).expect("store rereads"),
            before
        );
    }

    #[test]
    fn no_configured_directory_is_refused_naming_the_file_to_declare() {
        let fixture = Fixture::new(Some(version(0, 94, 10)));
        let before = std::fs::read(fixture.store()).expect("the store reads");
        let refusal = fixture
            .backup(None)
            .back_up_before_upgrade()
            .expect_err("no directory is refused");
        assert!(matches!(refusal, StoreBackupRefusal::NoDirectory { .. }));
        let report = refusal.to_string();
        assert!(
            report.contains(&fixture.declaration().display().to_string()),
            "{report}"
        );
        assert!(fixture.backups_made().is_empty());
        assert_eq!(
            std::fs::read(fixture.store()).expect("store rereads"),
            before
        );
    }

    #[test]
    fn a_missing_directory_is_refused_and_not_made() {
        let fixture = Fixture::new(Some(version(0, 94, 10)));
        let missing = fixture.directory.path().join("absent");
        let refusal = fixture
            .backup(Some(missing.clone()))
            .back_up_before_upgrade()
            .expect_err("a missing directory is refused");
        assert!(matches!(
            refusal,
            StoreBackupRefusal::DirectoryAbsent { .. }
        ));
        assert!(refusal.to_string().contains(&missing.display().to_string()));
        assert!(!missing.exists());
        let file = fixture.directory.path().join("a-file");
        std::fs::write(&file, b"").expect("a file");
        assert!(matches!(
            fixture.backup(Some(file)).back_up_before_upgrade(),
            Err(StoreBackupRefusal::DirectoryAbsent { .. })
        ));
    }

    #[test]
    fn the_same_format_or_a_newer_one_or_no_store_makes_no_copy_and_needs_no_directory() {
        let running = FlowStoreState::writer();
        for stamp in [
            version(running.major.0, running.subversion.0, 0),
            running.clone(),
            version(running.major.0, running.subversion.0 + 1, 0),
        ] {
            let fixture = Fixture::new(Some(stamp.clone()));
            fixture
                .backup(None)
                .back_up_before_upgrade()
                .unwrap_or_else(|error| panic!("{}: {error}", stamp.dotted()));
            assert!(fixture.backups_made().is_empty(), "{}", stamp.dotted());
        }
        let absent = Fixture::new(None);
        absent
            .backup(None)
            .back_up_before_upgrade()
            .expect("an absent store needs no backup");
        assert!(!absent.store().exists());
    }

    #[test]
    fn a_file_that_is_no_store_needs_no_backup_and_is_left_for_the_open_to_refuse() {
        let fixture = Fixture::new(None);
        std::fs::write(fixture.store(), b"foreign bytes").expect("foreign file");
        fixture
            .backup(None)
            .back_up_before_upgrade()
            .expect("the open refuses it");
        assert_eq!(
            std::fs::read(fixture.store()).expect("rereads"),
            b"foreign bytes"
        );
    }
}
