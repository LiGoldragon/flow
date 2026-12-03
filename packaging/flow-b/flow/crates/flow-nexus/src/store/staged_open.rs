//! An open that adds a store's families lands whole or not at all.
//!
//! The first running open of a configuration-only store adds the running
//! families. Sema Engine lands each new family registration in a write
//! transaction of its own, and offers no transaction that spans families;
//! that open is therefore several commits. It runs first on a copy beside
//! the store, and only when that open has succeeded does the copy replace
//! the store, by one rename. A refusal, an error or a crash before the
//! rename leaves the store byte for byte as it was; after it, the store
//! holds every running family.

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use redb::{ReadableDatabase as _, ReadableTable as _, ReadableTableMetadata as _};
use sema_engine::TableRegistration;

use super::{FLOW_STATE_TABLE_NAME, OLD_STATE, SchemaHash};
use super::{FlowStore, RUNNING_TABLES, ReadsFlowMemory, SEMA_CATALOG_TABLE, StoreError};

/// A copy of the store an open adds families to in place of the store itself.
///
/// While it stands it holds the store's whole-file lock, the lock every
/// redb open of the store also takes, so no other open reads or writes the
/// store under it. Dropped without landing, it removes its copy.
pub(crate) struct StagedOpen {
    store: PathBuf,
    copy: PathBuf,
    exclusion: Option<File>,
    keeps_copy: bool,
}

pub(crate) trait StagesOpen: Sized {
    /// Runs `open` on a staged copy when a running open of `store` would
    /// add families to it, and lands the copy over the store once `open`
    /// has returned. `None` when the store is absent or already holds every
    /// running family; the store is then opened in place alone.
    fn run<T>(
        store: &Path,
        open: impl FnOnce(&Path) -> Result<T, StoreError>,
    ) -> Result<Option<T>, StoreError>;

    /// Stages a copy when a running open of `store` would add families.
    fn begin(store: &Path) -> Result<Option<Self>, StoreError>;
    fn begin_for(store: &Path, running: bool) -> Result<Option<Self>, StoreError>;
    fn run_configuration<T>(
        store: &Path,
        open: impl FnOnce(&Path) -> Result<T, StoreError>,
    ) -> Result<Option<T>, StoreError>;
    fn finish<T>(self, open: impl FnOnce(&Path) -> Result<T, StoreError>) -> Result<T, StoreError>;
    fn upgrade_observation(store: &Path) -> Result<Option<String>, StoreError>;
    fn report_paths(store: &Path) -> Result<(PathBuf, PathBuf), StoreError>;

    fn copy(&self) -> &Path;

    /// Removes the copies a crash left beside `store`. The caller holds the
    /// store's whole-file lock, so no live staging open owns one.
    fn sweep(
        store: &Path,
        failed: &dyn Fn(&str, &dyn std::fmt::Display) -> StoreError,
    ) -> Result<(), StoreError>;

    fn copy_prefix(store: &Path) -> Result<String, StoreError>;

    /// Replaces the store with the opened copy in one rename.
    fn land(self) -> Result<(), StoreError>;
}

impl StagesOpen for StagedOpen {
    fn run<T>(
        store: &Path,
        open: impl FnOnce(&Path) -> Result<T, StoreError>,
    ) -> Result<Option<T>, StoreError> {
        let Some(staged) = Self::begin(store)? else {
            return Ok(None);
        };
        staged.finish(open).map(Some)
    }

    fn run_configuration<T>(
        store: &Path,
        open: impl FnOnce(&Path) -> Result<T, StoreError>,
    ) -> Result<Option<T>, StoreError> {
        if !FlowStore::recognize_flow_memory(store)? {
            return Ok(None);
        }
        Self::begin_for(store, false)?
            .map(|staged| staged.finish(open))
            .transpose()
    }

    fn finish<T>(self, open: impl FnOnce(&Path) -> Result<T, StoreError>) -> Result<T, StoreError> {
        let before = Self::upgrade_observation(self.copy())?;
        let opened = open(self.copy())?;
        if !FlowStore::recognize_flow_memory(self.copy())? {
            return Err(StoreError::StateInvariant);
        }
        let Some(observation) = before else {
            self.land()?;
            return Ok(opened);
        };
        if Self::upgrade_observation(self.copy())?.is_some() {
            return Err(StoreError::StateInvariant);
        }
        let (pending, report) = Self::report_paths(&self.store)?;
        let directory = self
            .store
            .parent()
            .ok_or(StoreError::InvalidStorePath)?
            .to_owned();
        let fail = |e: std::io::Error| StoreError::StagedOpen(format!("upgrade report: {e}"));
        if std::fs::symlink_metadata(&report).is_ok() {
            return Err(StoreError::StagedOpen(format!(
                "report already exists: {}",
                report.display()
            )));
        }
        let mut writer = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&pending)
            .map_err(fail)?;
        writer
            .write_all(observation.as_bytes())
            .and_then(|()| writer.sync_all())
            .map_err(fail)?;
        File::open(&directory)
            .and_then(|file| file.sync_all())
            .map_err(fail)?;
        self.land()?;
        // After the store replacement a pending report is possible, but a
        // completed report is never published before the replacement lands.
        std::fs::hard_link(&pending, &report).map_err(fail)?;
        File::open(&directory)
            .and_then(|file| file.sync_all())
            .map_err(fail)?;
        std::fs::remove_file(&pending).map_err(fail)?;
        File::open(directory)
            .and_then(|file| file.sync_all())
            .map_err(fail)?;
        Ok(opened)
    }

    fn report_paths(store: &Path) -> Result<(PathBuf, PathBuf), StoreError> {
        let name = store
            .file_name()
            .ok_or(StoreError::InvalidStorePath)?
            .to_string_lossy();
        Ok((
            store.with_file_name(format!("{name}.upgrade.pending")),
            store.with_file_name(format!("{name}.upgrade")),
        ))
    }

    fn upgrade_observation(store: &Path) -> Result<Option<String>, StoreError> {
        let refuse = |error: &dyn std::fmt::Display| {
            StoreError::StagedOpen(format!("upgrade source catalog: {error}"))
        };
        let reader = redb::ReadOnlyDatabase::open(store).map_err(|error| refuse(&error))?;
        let snapshot = reader.begin_read().map_err(|error| refuse(&error))?;
        let catalog = snapshot
            .open_table(SEMA_CATALOG_TABLE)
            .map_err(|error| refuse(&error))?;
        let row = catalog
            .get(FLOW_STATE_TABLE_NAME.as_str())
            .map_err(|error| refuse(&error))?
            .ok_or(StoreError::StateInvariant)?;
        let registered = rkyv::from_bytes::<TableRegistration, rkyv::rancor::Error>(row.value())
            .map_err(|error| refuse(&error))?;
        if registered.identity().schema_hash() != SchemaHash::for_label(OLD_STATE) {
            return Ok(None);
        }
        let row_count = |name: &str| -> Result<u64, StoreError> {
            match snapshot.open_table(redb::TableDefinition::<String, &[u8]>::new(name)) {
                Ok(table) => table.len().map_err(|error| refuse(&error)),
                Err(redb::TableError::TableDoesNotExist(_)) => Ok(0),
                Err(error) => Err(refuse(&error)),
            }
        };
        let kinds = super::RUNNING_TABLES
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>();
        let mut report = format!(
            "PriorWriter.Unknown
Writer.{}
",
            env!("CARGO_PKG_VERSION")
        );
        for name in kinds {
            let present = catalog.get(name).map_err(|error| refuse(&error))?.is_some();
            if present {
                let rows = row_count(name)?;
                report.push_str(&format!(
                    "Family.{{ {name} Present.{rows} }}
"
                ));
            } else {
                report.push_str(&format!(
                    "Family.{{ {name} Absent }}
"
                ));
            }
        }
        for row in catalog.iter().map_err(|error| refuse(&error))? {
            let (name, _) = row.map_err(|error| refuse(&error))?;
            let name = name.value();
            if !super::RUNNING_TABLES.contains(&name) {
                let rows = row_count(name)?;
                report.push_str(&format!(
                    "Family.{{ {name} Present.{rows} }}
"
                ));
            }
        }
        Ok(Some(report))
    }

    fn begin(store: &Path) -> Result<Option<Self>, StoreError> {
        Self::begin_for(store, true)
    }

    fn begin_for(store: &Path, running: bool) -> Result<Option<Self>, StoreError> {
        let failed = |action: &str, error: &dyn std::fmt::Display| {
            StoreError::StagedOpen(format!("{action} {}: {error}", store.display()))
        };
        if !store.exists() {
            return Ok(None);
        }
        let (pending, _) = Self::report_paths(store)?;
        match std::fs::symlink_metadata(&pending) {
            Ok(_) => {
                return Err(StoreError::StagedOpen(format!(
                    "unfinished upgrade report {}; inspect before opening",
                    pending.display()
                )));
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(failed("cannot inspect upgrade report for", &error)),
        }
        let held = || StoreError::StoreHeld {
            path: store.display().to_string(),
        };
        // Every open clears the copies a crash left, whether or not it
        // adds families; the lock is released again before the store is read,
        // since a read opens the store under the same whole-file lock.
        {
            let exclusion = File::open(store).map_err(|error| failed("cannot open", &error))?;
            match exclusion.try_lock() {
                Ok(()) => {}
                Err(std::fs::TryLockError::WouldBlock) => return Err(held()),
                Err(error) => return Err(failed("cannot lock", &error)),
            }
            Self::sweep(store, &failed)?;
            // Released by name, not by closing: a descriptor a concurrent
            // fork still holds would keep the lock until its exec.
            exclusion
                .unlock()
                .map_err(|error| failed("cannot unlock", &error))?;
        }
        match redb::ReadOnlyDatabase::open(store) {
            Ok(reader) => {
                let needs_stage = if running {
                    FlowStore::families_pending(&reader)?
                } else {
                    drop(reader);
                    Self::upgrade_observation(store)?.is_some()
                };
                if !needs_stage {
                    return Ok(None);
                }
            }
            // A store left uncleanly cannot be read without repair; its copy
            // is repaired by the open that adds its families.
            Err(redb::DatabaseError::RepairAborted) => {}
            Err(redb::DatabaseError::DatabaseAlreadyOpen) => return Err(held()),
            Err(error) => return Err(failed("cannot read", &error)),
        }
        let exclusion = File::open(store).map_err(|error| failed("cannot open", &error))?;
        match exclusion.try_lock() {
            Ok(()) => {}
            Err(std::fs::TryLockError::WouldBlock) => return Err(held()),
            Err(error) => return Err(failed("cannot lock", &error)),
        }
        Self::sweep(store, &failed)?;
        let prefix = Self::copy_prefix(store)?;
        let directory = store.parent().ok_or(StoreError::InvalidStorePath)?;
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|elapsed| elapsed.as_nanos())
            .unwrap_or_default();
        let copy = directory.join(format!("{prefix}{}-{nanos}", std::process::id()));
        let staged = Self {
            store: store.to_path_buf(),
            copy,
            exclusion: Some(exclusion),
            keeps_copy: false,
        };
        std::fs::copy(store, &staged.copy).map_err(|error| failed("cannot copy", &error))?;
        Ok(Some(staged))
    }

    fn copy(&self) -> &Path {
        &self.copy
    }

    fn sweep(
        store: &Path,
        failed: &dyn Fn(&str, &dyn std::fmt::Display) -> StoreError,
    ) -> Result<(), StoreError> {
        let prefix = Self::copy_prefix(store)?;
        let directory = store.parent().ok_or(StoreError::InvalidStorePath)?;
        for entry in std::fs::read_dir(directory).map_err(|error| failed("cannot list", &error))? {
            let entry = entry.map_err(|error| failed("cannot list", &error))?;
            if entry.file_name().to_string_lossy().starts_with(&prefix) {
                std::fs::remove_file(entry.path())
                    .map_err(|error| failed("cannot remove a stale copy of", &error))?;
            }
        }
        Ok(())
    }

    fn copy_prefix(store: &Path) -> Result<String, StoreError> {
        let name = store.file_name().ok_or(StoreError::InvalidStorePath)?;
        Ok(format!(".{}.open-", name.to_string_lossy()))
    }

    fn land(mut self) -> Result<(), StoreError> {
        let failed = |action: &str, error: &dyn std::fmt::Display| {
            StoreError::StagedOpen(format!("{action} {}: {error}", self.store.display()))
        };
        File::open(&self.copy)
            .and_then(|copy| copy.sync_all())
            .map_err(|error| failed("cannot sync the opened copy of", &error))?;
        std::fs::rename(&self.copy, &self.store)
            .map_err(|error| failed("cannot replace", &error))?;
        self.keeps_copy = true;
        if let Some(directory) = self.store.parent() {
            File::open(directory)
                .and_then(|directory| directory.sync_all())
                .map_err(|error| failed("cannot sync the directory of", &error))?;
        }
        Ok(())
    }
}

#[cfg(test)]
pub(crate) trait InterruptsStagedOpen {
    /// Ends the staging as a crash would: the locks fall with the process
    /// and the copy stays, never landed.
    fn crash(self);
}

#[cfg(test)]
impl InterruptsStagedOpen for StagedOpen {
    fn crash(mut self) {
        self.keeps_copy = true;
    }
}

impl Drop for StagedOpen {
    fn drop(&mut self) {
        if !self.keeps_copy {
            let _ = std::fs::remove_file(&self.copy);
        }
        if let Some(exclusion) = self.exclusion.take() {
            let _ = exclusion.unlock();
        }
    }
}

trait ReadsPendingFamilies {
    fn families_pending(reader: &redb::ReadOnlyDatabase) -> Result<bool, StoreError>;
}

impl ReadsPendingFamilies for FlowStore {
    /// Whether a running open would write the catalog: a running table
    /// absent, or registered under an identity other than its current one.
    fn families_pending(reader: &redb::ReadOnlyDatabase) -> Result<bool, StoreError> {
        let failed = |error: &dyn std::fmt::Display| {
            StoreError::StagedOpen(format!("cannot read the family catalog: {error}"))
        };
        let read = reader.begin_read().map_err(|error| failed(&error))?;
        let catalog = read
            .open_table(SEMA_CATALOG_TABLE)
            .map_err(|error| failed(&error))?;
        let mut current = std::collections::BTreeSet::new();
        for entry in catalog.iter().map_err(|error| failed(&error))? {
            let (table_key, bytes) = entry.map_err(|error| failed(&error))?;
            let table_key = table_key.value();
            let registration =
                rkyv::from_bytes::<TableRegistration, rkyv::rancor::Error>(bytes.value())
                    .map_err(|error| failed(&error))?;
            let identity = registration.identity();
            let is_current = FlowStore::current_flow_family_identity(table_key).is_some_and(
                |(family, schema_hash)| {
                    identity.table_name() == table_key
                        && identity.family().as_str() == family
                        && identity.schema_hash() == schema_hash
                },
            );
            if is_current {
                current.insert(table_key.to_owned());
            }
        }
        Ok(RUNNING_TABLES.iter().any(|table| !current.contains(*table)))
    }
}
