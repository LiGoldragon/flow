//! Prove a marked Matrix on an isolated repair overlay before letting redb
//! rebuild the allocator of the held inode. That repair grants no custody.

use std::{
    io,
    ops::Bound,
    os::unix::fs::FileExt as _,
    sync::atomic::{AtomicBool, Ordering},
};

use redb::{StorageBackend as _, backends::FileBackend};
use sema_engine::{CommitLogEntry, DeltaKind};

use super::*;

const COMMIT_LOG: redb::TableDefinition<u64, &[u8]> =
    redb::TableDefinition::new("__sema_engine_commit_log");

// Part of the pinned redb 4.3.0 on-disk format, not a RepairSession contract.
const REDB_MAGIC: &[u8] = b"redb\x1a\n\xa9\r\n";
const REDB_RECOVERY_REQUIRED: u8 = 1 << 1;
// The two u32 counters recalculated from file length by read_header.
type RegionCounts = [u8; 2 * size_of::<u32>()];
const REDB_REGION_COUNTS: std::ops::Range<usize> = 24..24 + size_of::<RegionCounts>();

pub(in crate::store) trait RepairsOwnedSeal {
    fn recover_owned_seal(&self, local_socket: &str) -> Result<SwitchView, StoreError>;
    fn reject_unclean_marked(&self) -> Result<(), StoreError>;
}

impl RepairsOwnedSeal for Path {
    fn recover_owned_seal(&self, local_socket: &str) -> Result<SwitchView, StoreError> {
        self.recover_with(local_socket, |_| {})
    }

    fn reject_unclean_marked(&self) -> Result<(), StoreError> {
        let file = Arc::new(MatrixFile::open(self)?);
        let locked = LockedRecovery::open(file.clone(), self)?;
        let (simulated, _) = locked.simulate()?;
        let read = simulated.begin_read().map_err(StoreError::switch_image)?;
        read.reject_marked()?;
        file.verify_at(self)
    }
}

trait RecoversHeldMatrix {
    fn recover_with(
        &self,
        local_socket: &str,
        after_repair: impl FnOnce(&redb::Database),
    ) -> Result<SwitchView, StoreError>;
}

impl RecoversHeldMatrix for Path {
    fn recover_with(
        &self,
        local_socket: &str,
        after_repair: impl FnOnce(&redb::Database),
    ) -> Result<SwitchView, StoreError> {
        let file = Arc::new(MatrixFile::open(self)?);
        match redb::ReadOnlyDatabase::open(file.pinned_path()) {
            Err(redb::DatabaseError::RepairAborted) => (),
            Err(redb::DatabaseError::DatabaseAlreadyOpen) => {
                return Err(StoreError::SwitchTakeUncertain);
            }
            Err(error) => return Err(StoreError::switch_image(error)),
            Ok(database) => {
                let read = database.begin_read().map_err(StoreError::switch_image)?;
                let checked = Inspection::read_checkpoint(file.clone(), &read)?;
                file.verify_at(self)?;
                return checked.custody.view(local_socket);
            }
        }

        let locked = LockedRecovery::open(file.clone(), self)?;
        let (simulated, layout_repaired) = locked.simulate()?;
        let before = {
            let read = simulated.begin_read().map_err(StoreError::switch_image)?;
            let checked = Inspection::read_checkpoint(file.clone(), &read)?;
            let handoff = match &checked.custody {
                Custody::Open => {
                    // This is a classification, not a repair of the live DB.
                    file.verify_at(self)?;
                    return Ok(SwitchView::Open);
                }
                Custody::Sealed(handoff) | Custody::Taken(handoff) | Custody::Unsealed(handoff) => {
                    handoff
                }
            };
            if handoff.incumbent_socket != local_socket && handoff.successor_socket != local_socket
            {
                return Err(StoreError::SwitchPlaceMismatch);
            }
            if layout_repaired {
                return Err(StoreError::switch_image(
                    "Seal-marked Matrix requires more than allocator repair",
                ));
            }
            AuditedCheckpoint::read(checked, &read)?
        };
        drop(simulated);
        file.verify_at(self)?;

        let repaired = locked.repair()?;
        after_repair(&repaired);
        let read = repaired.begin_read().map_err(StoreError::switch_image)?;
        let after = Inspection::read_checkpoint(file.clone(), &read)?;
        if !before.matches(&after, &read)? {
            return Err(StoreError::switch_image(
                "audited checkpoint changed during allocator repair",
            ));
        }
        file.verify_at(self)?;
        after.custody.view(local_socket)
    }
}

struct LockedRecovery {
    // This is the sole lock owner. The repair backend borrows the already
    // locked description and does not acquire or release any locks itself.
    exclusion: FileBackend,
    original: File,
}

impl Drop for LockedRecovery {
    fn drop(&mut self) {
        // The description can outlive this guard in a clone or a forked
        // child that has yet to exec. Release both locks here, not at last
        // close, so the next ordinary open can acquire the writer.
        let _ = self.exclusion.close();
        let _ = self.original.unlock();
    }
}

trait HoldsRecovery: Sized {
    fn open(file: Arc<MatrixFile>, path: &Path) -> Result<Self, StoreError>;
    fn simulate(&self) -> Result<(redb::Database, bool), StoreError>;
    fn repair(&self) -> Result<redb::Database, StoreError>;
    fn clone_original(&self) -> Result<File, StoreError>;
    fn open_with_trace(
        storage: impl redb::StorageBackend,
        trace: Arc<RepairTrace>,
    ) -> Result<redb::Database, StoreError>;
}

impl HoldsRecovery for LockedRecovery {
    fn open(file: Arc<MatrixFile>, path: &Path) -> Result<Self, StoreError> {
        let original = File::options()
            .read(true)
            .write(true)
            .open(file.pinned_path())
            .map_err(StoreError::switch_image)?;
        let exclusion = FileBackend::new(original.try_clone().map_err(StoreError::switch_image)?)
            .map_err(StoreError::switch_image)?;
        original.try_lock().map_err(|error| match error {
            std::fs::TryLockError::WouldBlock => StoreError::SwitchTakeUncertain,
            std::fs::TryLockError::Error(error) => StoreError::switch_image(error),
        })?;
        let locked = Self {
            exclusion,
            original,
        };
        if !locked
            .exclusion
            .try_lock_range(Bound::Unbounded, Bound::Unbounded)
            .map_err(StoreError::switch_image)?
        {
            return Err(StoreError::SwitchTakeUncertain);
        }
        file.verify_at(path)?;
        Ok(locked)
    }

    fn simulate(&self) -> Result<(redb::Database, bool), StoreError> {
        let trace = Arc::new(RepairTrace {
            can_classify_layout_repair: true,
            ..RepairTrace::default()
        });
        let overlay = RecoveryOverlay::new(self.clone_original()?, trace.clone())?;
        let database = Self::open_with_trace(overlay, trace.clone())?;
        let layout_repaired = trace.layout_counts.lock().unwrap().is_some();
        Ok((database, layout_repaired))
    }

    fn repair(&self) -> Result<redb::Database, StoreError> {
        let trace = Arc::new(RepairTrace::default());
        let storage = HeldRecoveryFile {
            original: self.clone_original()?,
            trace: trace.clone(),
        };
        Self::open_with_trace(storage, trace)
    }

    fn clone_original(&self) -> Result<File, StoreError> {
        self.original.try_clone().map_err(StoreError::switch_image)
    }

    fn open_with_trace(
        storage: impl redb::StorageBackend,
        trace: Arc<RepairTrace>,
    ) -> Result<redb::Database, StoreError> {
        let observer = trace.clone();
        let database = redb::Database::builder()
            .set_repair_callback(move |_| observer.in_repair.store(true, Ordering::Release))
            .create_with_backend(storage)
            .map_err(StoreError::switch_image)?;
        let kept_primary = if trace.in_repair.load(Ordering::Acquire) {
            trace.retained_primary.load(Ordering::Acquire)
        } else {
            // An exact header republished without any callback means this
            // open loaded the existing allocator snapshot, not a rebuild.
            trace.republished_primary.load(Ordering::Acquire)
        };
        if !kept_primary {
            return Err(StoreError::switch_image(
                "redb did not demonstrate an allocator-only repair",
            ));
        }
        trace.retained_primary.store(true, Ordering::Release);
        Ok(database)
    }
}

#[derive(Debug, Default)]
struct RepairTrace {
    in_repair: AtomicBool,
    retained_primary: AtomicBool,
    republished_primary: AtomicBool,
    can_classify_layout_repair: bool,
    layout_counts: Mutex<Option<RegionCounts>>,
}

trait ChecksRepairTrace {
    fn check_write(&self, file: &File, offset: u64, bytes: &[u8]) -> io::Result<()>;
    fn check_resize(&self, old: u64, new: u64) -> io::Result<()>;
    fn unstable_checkpoint() -> io::Error;
}

impl ChecksRepairTrace for RepairTrace {
    // RepairSession has no typed repair kind. The notification only bounds
    // the start of the work; its floating-point estimate is not evidence.
    // In the pinned redb 4.3.0, read_header republishes the header *before*
    // the callback; only a classification overlay may accept corrections
    // to layout counts, and neither mode accepts a slot change. At
    // the end of do_repair, clear_recovery_required flushes the header
    // *before* redb writes its allocator-repair commit. Its only possible
    // difference from the original header is clearing the recovery bit.
    // A checksum fallback changes the slot selector and fails the check.
    fn check_write(&self, file: &File, offset: u64, bytes: &[u8]) -> io::Result<()> {
        if self.retained_primary.load(Ordering::Acquire) {
            return Ok(());
        }
        let mut original = vec![0; bytes.len()];
        file.read_exact_at(&mut original, offset)?;
        let header = offset == 0 && original.starts_with(REDB_MAGIC);
        let mut layout_counts = self.layout_counts.lock().unwrap();
        if !self.in_repair.load(Ordering::Acquire) {
            if let Some(counts) = *layout_counts
                && header
            {
                original
                    .get_mut(REDB_REGION_COUNTS)
                    .ok_or_else(Self::unstable_checkpoint)?
                    .copy_from_slice(&counts);
            }
            if self.can_classify_layout_repair
                && header
                && original != bytes
                && let (Some(previous), Some(current)) = (
                    original.get_mut(REDB_REGION_COUNTS),
                    bytes.get(REDB_REGION_COUNTS),
                )
            {
                previous.copy_from_slice(current);
                if original == bytes {
                    *layout_counts = Some(current.try_into().unwrap());
                }
            }
            if header && self.republished_primary.load(Ordering::Acquire) {
                let flags = original
                    .get_mut(REDB_MAGIC.len())
                    .ok_or_else(Self::unstable_checkpoint)?;
                *flags |= REDB_RECOVERY_REQUIRED;
            }
            return if original == bytes {
                if header {
                    self.republished_primary.store(true, Ordering::Release);
                }
                Ok(())
            } else {
                Err(Self::unstable_checkpoint())
            };
        }
        if !header {
            return Err(Self::unstable_checkpoint());
        }
        if let Some(counts) = *layout_counts {
            original
                .get_mut(REDB_REGION_COUNTS)
                .ok_or_else(Self::unstable_checkpoint)?
                .copy_from_slice(&counts);
        }
        let flags = original
            .get_mut(REDB_MAGIC.len())
            .ok_or_else(Self::unstable_checkpoint)?;
        *flags &= !REDB_RECOVERY_REQUIRED;
        if original != bytes {
            return Err(Self::unstable_checkpoint());
        }
        self.retained_primary.store(true, Ordering::Release);
        Ok(())
    }

    fn check_resize(&self, old: u64, new: u64) -> io::Result<()> {
        if old != new && !self.retained_primary.load(Ordering::Acquire) {
            return Err(Self::unstable_checkpoint());
        }
        Ok(())
    }

    fn unstable_checkpoint() -> io::Error {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "redb needs to change the committed checkpoint before rebuilding the allocator",
        )
    }
}

#[derive(Debug)]
struct HeldRecoveryFile {
    original: File,
    trace: Arc<RepairTrace>,
}

impl redb::StorageBackend for HeldRecoveryFile {
    fn len(&self) -> io::Result<u64> {
        Ok(self.original.metadata()?.len())
    }

    fn read(&self, offset: u64, out: &mut [u8]) -> io::Result<()> {
        self.original.read_exact_at(out, offset)
    }

    fn set_len(&self, length: u64) -> io::Result<()> {
        self.trace.check_resize(self.len()?, length)?;
        self.original.set_len(length)
    }

    fn sync_data(&self) -> io::Result<()> {
        self.original.sync_data()
    }

    fn write(&self, offset: u64, bytes: &[u8]) -> io::Result<()> {
        self.trace.check_write(&self.original, offset, bytes)?;
        self.original.write_all_at(bytes, offset)
    }
}

struct AuditedCheckpoint {
    inspection: Inspection,
    last_commit: Vec<u8>,
}

trait AuditsCheckpoint: Sized {
    fn read(inspection: Inspection, read: &redb::ReadTransaction) -> Result<Self, StoreError>;
    fn matches(&self, after: &Inspection, read: &redb::ReadTransaction)
    -> Result<bool, StoreError>;
}

impl AuditsCheckpoint for AuditedCheckpoint {
    fn read(inspection: Inspection, read: &redb::ReadTransaction) -> Result<Self, StoreError> {
        let log = read
            .open_table(COMMIT_LOG)
            .map_err(StoreError::switch_image)?;
        let (key, last) = log
            .last()
            .map_err(StoreError::switch_image)?
            .ok_or_else(|| StoreError::switch_image("Matrix has no audited final commit"))?;
        if key.value() != inspection.marker.commit_sequence().value() {
            return Err(StoreError::switch_image(
                "the last audited commit is not the Matrix marker",
            ));
        }
        CommitLogEntry::decode_receipt(last.value(), inspection.marker)?;
        let (handoff, resolution) = match &inspection.custody {
            Custody::Open => return Err(StoreError::SwitchAuthorityRequired),
            Custody::Sealed(handoff) => (handoff, None),
            Custody::Taken(handoff) => (handoff, Some(SwitchRecord::Taken(handoff.clone()))),
            Custody::Unsealed(handoff) => (handoff, Some(SwitchRecord::Unsealed(handoff.clone()))),
        };
        log.assert_receipt(handoff.marker, SwitchRecord::Sealed(handoff.clone()))?;
        if let Some(resolution) = resolution {
            log.assert_receipt(handoff.marker.next_committed()?, resolution)?;
        }
        Ok(Self {
            inspection,
            last_commit: last.value().to_vec(),
        })
    }

    fn matches(
        &self,
        after: &Inspection,
        read: &redb::ReadTransaction,
    ) -> Result<bool, StoreError> {
        if after.marker != self.inspection.marker
            || after.custody != self.inspection.custody
            || after.catalog != self.inspection.catalog
        {
            return Ok(false);
        }
        let log = read
            .open_table(COMMIT_LOG)
            .map_err(StoreError::switch_image)?;
        let last = log.last().map_err(StoreError::switch_image)?;
        Ok(last.is_some_and(|(key, receipt)| {
            key.value() == after.marker.commit_sequence().value()
                && receipt.value() == self.last_commit
        }))
    }
}

trait DecodesAuditedReceipt: Sized {
    fn decode_receipt(bytes: &[u8], marker: DatabaseMarker) -> Result<Self, StoreError>;
}

impl DecodesAuditedReceipt for CommitLogEntry {
    fn decode_receipt(bytes: &[u8], marker: DatabaseMarker) -> Result<Self, StoreError> {
        let entry = rkyv::from_bytes::<CommitLogEntry, rkyv::rancor::Error>(bytes)
            .map_err(StoreError::switch_image)?;
        if entry.commit_sequence() != marker.commit_sequence()
            || entry.snapshot() != marker.snapshot()
        {
            return Err(StoreError::switch_image(
                "the audited receipt differs from its Matrix marker",
            ));
        }
        Ok(entry)
    }
}

trait AuditsCustodyReceipt {
    fn assert_receipt(
        &self,
        marker: DatabaseMarker,
        record: SwitchRecord,
    ) -> Result<(), StoreError>;
}

impl AuditsCustodyReceipt for redb::ReadOnlyTable<u64, &'static [u8]> {
    fn assert_receipt(
        &self,
        marker: DatabaseMarker,
        record: SwitchRecord,
    ) -> Result<(), StoreError> {
        let key = record.record_key();
        let bytes = self
            .get(marker.commit_sequence().value())
            .map_err(StoreError::switch_image)?
            .ok_or_else(|| StoreError::switch_image("the custody record has no audited commit"))?;
        let entry = CommitLogEntry::decode_receipt(bytes.value(), marker)?;
        if !entry.operations().iter().any(|operation| {
            operation.table_name() == TABLE
                && operation.key() == Some(&key)
                && operation.operation() == DeltaKind::Assert.operation()
        }) {
            return Err(StoreError::switch_image(
                "the audited commit does not assert this custody record",
            ));
        }
        Ok(())
    }
}

#[derive(Debug)]
struct RecoveryOverlay {
    original: File,
    trace: Arc<RepairTrace>,
    data: Mutex<OverlayWrites>,
}

#[derive(Debug)]
struct OverlayWrites {
    source_length: u64,
    length: u64,
    segments: BTreeMap<u64, Vec<u8>>,
}

trait OverlaysRecovery: Sized {
    fn new(original: File, trace: Arc<RepairTrace>) -> Result<Self, StoreError>;
    fn locked_data(&self) -> std::sync::MutexGuard<'_, OverlayWrites>;
}

impl OverlaysRecovery for RecoveryOverlay {
    fn new(original: File, trace: Arc<RepairTrace>) -> Result<Self, StoreError> {
        let length = original.metadata().map_err(StoreError::switch_image)?.len();
        if length == 0 {
            return Err(StoreError::switch_image(
                "cannot prove a checkpoint on an empty Matrix",
            ));
        }
        Ok(Self {
            original,
            trace,
            data: Mutex::new(OverlayWrites {
                source_length: length,
                length,
                segments: BTreeMap::new(),
            }),
        })
    }

    fn locked_data(&self) -> std::sync::MutexGuard<'_, OverlayWrites> {
        self.data
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl redb::StorageBackend for RecoveryOverlay {
    fn len(&self) -> io::Result<u64> {
        Ok(self.locked_data().length)
    }

    fn read(&self, offset: u64, out: &mut [u8]) -> io::Result<()> {
        let data = self.locked_data();
        let end = data.span_end(offset, out.len())?;
        let original_part = end.min(data.source_length).saturating_sub(offset) as usize;
        self.original
            .read_exact_at(&mut out[..original_part], offset)?;
        out[original_part..].fill(0);
        for (&at, bytes) in data.segments.range(data.first_overlap(offset)..end) {
            let lo = offset.max(at);
            let hi = end.min(at + bytes.len() as u64);
            if lo < hi {
                out[(lo - offset) as usize..(hi - offset) as usize]
                    .copy_from_slice(&bytes[(lo - at) as usize..(hi - at) as usize]);
            }
        }
        Ok(())
    }

    fn set_len(&self, length: u64) -> io::Result<()> {
        let mut data = self.locked_data();
        self.trace.check_resize(data.length, length)?;
        if length < data.length {
            data.source_length = data.source_length.min(length);
            data.segments.split_off(&length);
            if let Some(mut tail) = data.segments.last_entry() {
                let keep = length.saturating_sub(*tail.key());
                if keep < tail.get().len() as u64 {
                    tail.get_mut().truncate(keep as usize);
                }
            }
        }
        data.length = length;
        Ok(())
    }

    fn sync_data(&self) -> io::Result<()> {
        Ok(())
    }

    fn write(&self, offset: u64, bytes: &[u8]) -> io::Result<()> {
        let mut data = self.locked_data();
        let end = data.span_end(offset, bytes.len())?;
        self.trace.check_write(&self.original, offset, bytes)?;
        data.replace(offset, end, bytes);
        Ok(())
    }
}

trait WritesRecoveryOverlay {
    fn first_overlap(&self, offset: u64) -> u64;
    fn replace(&mut self, start: u64, end: u64, bytes: &[u8]);
    fn span_end(&self, offset: u64, len: usize) -> io::Result<u64>;
}

impl WritesRecoveryOverlay for OverlayWrites {
    fn first_overlap(&self, offset: u64) -> u64 {
        self.segments
            .range(..offset)
            .next_back()
            .filter(|(at, segment)| **at + segment.len() as u64 > offset)
            .map_or(offset, |(&at, _)| at)
    }

    fn replace(&mut self, start: u64, end: u64, bytes: &[u8]) {
        if bytes.is_empty() {
            return;
        }
        let earliest = self.first_overlap(start);
        let mut later = self.segments.split_off(&end);
        for (offset, segment) in self.segments.split_off(&earliest) {
            if offset < start {
                self.segments
                    .insert(offset, segment[..(start - offset) as usize].to_vec());
            }
            if offset + segment.len() as u64 > end {
                later.insert(end, segment[(end - offset) as usize..].to_vec());
            }
        }
        self.segments.insert(start, bytes.to_vec());
        self.segments.append(&mut later);
    }

    fn span_end(&self, offset: u64, len: usize) -> io::Result<u64> {
        let end = offset
            .checked_add(len as u64)
            .filter(|end| *end <= self.length)
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "beyond the Matrix repair overlay",
                )
            })?;
        Ok(end)
    }
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use super::*;

    const A: &str = "/owner-recovery/a.sock";
    const B: &str = "/owner-recovery/b.sock";
    const OUTSIDER: &str = "/owner-recovery/outsider.sock";
    const CHILD_MATRIX: &str = "FLOW_TEST_OWNER_RECOVERY_MATRIX";
    const CHILD_CUSTODY: &str = "FLOW_TEST_OWNER_RECOVERY_CUSTODY";

    #[test]
    fn crash_child() {
        let Some(matrix) = std::env::var_os(CHILD_MATRIX).map(PathBuf::from) else {
            return;
        };
        let custody = std::env::var(CHILD_CUSTODY).unwrap();
        if custody == "reloaded" {
            let _writer = redb::Database::open(&matrix).unwrap();
            std::process::exit(0);
        }
        if custody == "seeded" {
            let _store =
                FlowStore::open_seeded(&matrix, &fixture_defaults(matrix.parent().unwrap()))
                    .unwrap();
            std::process::exit(0);
        }
        let incumbent = FlowStore::open_configured(&matrix).unwrap();
        match custody.as_str() {
            "open" => (),
            "sealed" => {
                incumbent.seal(&matrix, A, B, Vec::new()).unwrap();
            }
            "taken" => {
                let handoff = incumbent.seal(&matrix, A, B, Vec::new()).unwrap();
                drop(incumbent);
                let curriculum = meta_signal_flow::CurriculumNexusPath(
                    "/owner-recovery/b-curriculum.sock".to_owned(),
                );
                let successor = FlowStore::take(&matrix, B, curriculum).unwrap();
                // The latest audited commit need not be the Take.
                let table = TableReference::new(META_NEXUS_CONFIGURATION_TABLE_NAME);
                let rows = successor
                    .engine
                    .match_records(QueryPlan::<StoredMetaNexusConfiguration>::all(table))
                    .unwrap();
                let mut row = rows.records()[0].clone();
                row.configure_nexus.herdr_session_name =
                    signal_flow::HerdrSessionName("owner-recovery-after-take".into());
                let commit = successor.engine.begin_atomic_commit().mutate(table, row);
                let receipt = successor.engine.commit_counter(commit).unwrap();
                assert_eq!(
                    receipt.marker(),
                    handoff
                        .marker
                        .next_committed()
                        .unwrap()
                        .next_committed()
                        .unwrap()
                );
                std::process::exit(0);
            }
            "unsealed" => {
                let handoff = incumbent.seal(&matrix, A, B, Vec::new()).unwrap();
                drop(incumbent);
                let _returned = FlowStore::unseal(&matrix, A, &handoff).unwrap();
                std::process::exit(0);
            }
            phase => panic!("invalid recovery fixture: {phase}"),
        }
        // Die without letting redb mark the allocator clean.
        std::process::exit(0);
    }

    fn crashed(custody: &str) -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let matrix = dir.path().join("matrix.redb");
        if custody == "reloaded" {
            drop(FlowStore::open_seeded(&matrix, &fixture_defaults(dir.path())).unwrap());
        } else if custody != "seeded" {
            let config = ConfigurationOnlyStore::open_in_place(&matrix).unwrap();
            if custody == "taken" {
                configure_for_take(dir.path(), &config);
            }
            drop(config);
        }
        let module = module_path!().split_once("::").unwrap().1;
        let child = Command::new(std::env::current_exe().unwrap())
            .arg("--exact")
            .arg(format!("{module}::crash_child"))
            .env(CHILD_MATRIX, &matrix)
            .env(CHILD_CUSTODY, custody)
            .output()
            .unwrap();
        assert!(child.status.success(), "{child:?}");
        assert!(matches!(
            redb::ReadOnlyDatabase::open(&matrix),
            Err(redb::DatabaseError::RepairAborted)
        ));
        (dir, matrix)
    }

    fn configure_for_take(dir: &Path, config: &ConfigurationOnlyStore) {
        let defaults = fixture_defaults(dir);
        let settings = defaults.configuration();
        config
            .configure_change(meta_signal_flow::ConfigurationChange::Nexus(
                meta_signal_flow::ConfigureNexus {
                    source_root: flow_ethos::SourceRoot(settings.source_root),
                    first_codex_endpoint: settings.stable_codex,
                    second_codex_endpoint: settings.next_codex,
                    harness_profiles: flow_ethos::HarnessProfiles(settings.harness_profile_vector),
                    meta_aspects: flow_ethos::MetaAspects(settings.meta_aspects),
                    message_nexus_path_option: None,
                    message_nexus_binary_option: None,
                    curriculum_nexus_path: meta_signal_flow::CurriculumNexusPath(
                        "/owner-recovery/a-curriculum.sock".into(),
                    ),
                    lease: flow_ethos::Lease(60),
                    presentation_prompt_option: None,
                    herdr_session_name: signal_flow::HerdrSessionName("owner-recovery".into()),
                    herdr_config_root: meta_signal_flow::HerdrConfigRoot(
                        dir.join("herdr").to_string_lossy().into_owned(),
                    ),
                },
            ))
            .unwrap();
    }

    fn fixture_defaults(dir: &Path) -> DefaultConfiguration {
        DefaultConfiguration {
            home: dir.join("home"),
            runtime_directory: dir.join("runtime"),
        }
    }

    #[test]
    fn either_declared_place_repairs_only_the_exact_sealed_image() {
        for repairer in [A, B] {
            let (dir, matrix) = crashed("sealed");
            let exact = std::fs::read(&matrix).unwrap();
            let copy = dir.path().join("copy.redb");
            std::fs::copy(&matrix, &copy).unwrap();
            assert!(matches!(
                copy.recover_owned_seal(repairer),
                Err(StoreError::SwitchPlaceMismatch)
            ));
            assert!(matches!(
                matrix.recover_owned_seal(OUTSIDER),
                Err(StoreError::SwitchPlaceMismatch)
            ));
            assert!(matches!(
                matrix.reject_unclean_marked(),
                Err(StoreError::SwitchAuthorityRequired)
            ));
            assert_eq!(std::fs::read(&copy).unwrap(), exact);
            assert_eq!(std::fs::read(&matrix).unwrap(), exact);

            let repaired = matrix.recover_owned_seal(repairer).unwrap();
            assert!(matches!(repaired, SwitchView::Sealed(_)));
            assert_eq!(FlowStore::switch_view(&matrix, A).unwrap(), repaired);
            assert_eq!(FlowStore::switch_view(&matrix, B).unwrap(), repaired);
        }
    }

    #[test]
    fn repair_does_not_give_authority_to_the_other_place() {
        let (_dir, taken) = crashed("taken");
        assert!(matches!(
            taken.recover_owned_seal(A).unwrap(),
            SwitchView::Taken(_)
        ));
        assert!(matches!(
            FlowStore::switch_view(&taken, B).unwrap(),
            SwitchView::Owned(_)
        ));

        let (_dir, unsealed) = crashed("unsealed");
        assert!(matches!(
            unsealed.recover_owned_seal(B),
            Err(StoreError::SwitchNotSealed)
        ));
        assert!(matches!(
            FlowStore::switch_view(&unsealed, A).unwrap(),
            SwitchView::Owned(_)
        ));
    }

    #[test]
    fn a_crashed_never_sealed_matrix_is_only_classified() {
        for (custody, seeded) in [("open", false), ("seeded", true), ("reloaded", true)] {
            let (dir, matrix) = crashed(custody);
            let exact = std::fs::read(&matrix).unwrap();
            assert_eq!(matrix.recover_owned_seal(A).unwrap(), SwitchView::Open);
            matrix.reject_unclean_marked().unwrap();
            assert_eq!(std::fs::read(&matrix).unwrap(), exact);
            let store = if seeded {
                FlowStore::open_seeded(&matrix, &fixture_defaults(dir.path()))
            } else {
                FlowStore::open_configured(&matrix)
            };
            drop(store.unwrap());
            assert_eq!(
                FlowStore::switch_view(&matrix, A).unwrap(),
                SwitchView::Open
            );
        }
    }

    #[test]
    fn releasing_recovery_unlocks_even_if_the_description_survives() {
        let (_dir, matrix) = crashed("open");
        let file = Arc::new(MatrixFile::open(&matrix).unwrap());
        let held = LockedRecovery::open(file, &matrix).unwrap();
        // A clone holds the same open file description as an inherited
        // descriptor would across fork and before exec.
        let inherited = held.clone_original().unwrap();
        assert!(matches!(
            redb::Database::open(&matrix),
            Err(redb::DatabaseError::DatabaseAlreadyOpen)
        ));
        drop(held);
        drop(redb::Database::open(&matrix).unwrap());
        assert!(inherited.metadata().is_ok());
    }

    #[test]
    fn recovery_does_not_open_while_another_writer_is_held() {
        let dir = tempfile::tempdir().unwrap();
        let matrix = dir.path().join("matrix.redb");
        drop(ConfigurationOnlyStore::open_in_place(&matrix).unwrap());
        let writer = FlowStore::open_configured(&matrix).unwrap();
        writer.seal(&matrix, A, B, Vec::new()).unwrap();
        assert!(matches!(
            matrix.recover_owned_seal(B),
            Err(StoreError::SwitchTakeUncertain)
        ));
        drop(writer);
    }

    #[test]
    fn an_open_fallback_is_not_evidence_of_a_never_sealed_matrix() {
        let (dir, matrix) = crashed("sealed");
        let mut bytes = std::fs::read(&matrix).unwrap();
        // redb 4.3.0's super-header selects one of two 128-byte commit
        // slots. Make its primary slot fail validation and enable fallback.
        let flags = &mut bytes[REDB_MAGIC.len()];
        let primary = usize::from(*flags & 1);
        *flags &= !(1 << 2);
        bytes[64 + primary * 128 + 16] ^= 1;
        std::fs::write(&matrix, &bytes).unwrap();
        let ordinary = dir.path().join("ordinary-fallback.redb");
        std::fs::write(&ordinary, &bytes).unwrap();
        let fallback = redb::Database::open(&ordinary).unwrap();
        fallback.begin_read().unwrap().reject_marked().unwrap();

        assert!(matches!(
            matrix.recover_owned_seal(B),
            Err(StoreError::SwitchImage(_))
        ));
        assert!(matches!(
            matrix.reject_unclean_marked(),
            Err(StoreError::SwitchImage(_))
        ));
        assert!(matches!(
            FlowStore::open_configured(&matrix),
            Err(StoreError::SwitchImage(_))
        ));
        assert_eq!(std::fs::read(&matrix).unwrap(), bytes);
    }

    #[test]
    fn stale_region_counts_do_not_prevent_classifying_an_open_image() {
        for custody in ["open", "sealed"] {
            let (_dir, matrix) = crashed(custody);
            let mut bytes = std::fs::read(&matrix).unwrap();
            bytes[REDB_REGION_COUNTS].fill(0);
            std::fs::write(&matrix, &bytes).unwrap();
            if custody == "open" {
                assert_eq!(matrix.recover_owned_seal(A).unwrap(), SwitchView::Open);
                matrix.reject_unclean_marked().unwrap();
                assert_eq!(std::fs::read(&matrix).unwrap(), bytes);
                drop(FlowStore::open_configured(&matrix).unwrap());
            } else {
                assert!(matches!(
                    matrix.recover_owned_seal(B),
                    Err(StoreError::SwitchImage(_))
                ));
                assert_eq!(std::fs::read(&matrix).unwrap(), bytes);
            }
        }
    }

    #[test]
    fn repair_rejects_a_different_final_audited_commit_at_the_same_marker() {
        let (_dir, matrix) = crashed("sealed");
        let result = matrix.recover_with(B, |repaired| {
            let read = repaired.begin_read().unwrap();
            let marker = read.matrix_marker().unwrap();
            drop(read);
            // Alter only the audited receipt, not the Matrix marker,
            // catalog, or Seal. Checking just those would miss the change.
            let forged = CommitLogEntry::single(
                marker.commit_sequence(),
                marker.snapshot(),
                sema_engine::CommitLogOperation::new(
                    DeltaKind::Assert.operation(),
                    TableName::new("different-audited-effect"),
                    None,
                ),
            );
            let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&forged).unwrap();
            let txn = repaired.begin_write().unwrap();
            txn.open_table(COMMIT_LOG)
                .unwrap()
                .insert(marker.commit_sequence().value(), bytes.as_slice())
                .unwrap();
            txn.commit().unwrap();
        });
        assert!(
            matches!(result, Err(StoreError::SwitchImage(_))),
            "{result:?}"
        );
    }
}
