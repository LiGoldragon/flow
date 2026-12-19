//! An unclean incumbent may rebuild redb's allocator, but may never
//! roll the Matrix back to a usable-looking Seal. Probe redb's own repair
//! against an isolated overlay of the locked file before allowing any repair.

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

/// redb 4.3.0's repair callback reports initial allocator repair, and
/// separately reports fallback from a checksum-invalid primary slot.
/// Only the former is permitted. The overlay independently refuses any
/// effective header rewrite before the repair callback (slot/layout repair).
const ALLOCATOR_REPAIR_START: f64 = 0.0;
const ALLOCATOR_RECOUNT: f64 = 0.6;
const ALLOCATOR_FREED_PAGES: f64 = 0.9;

pub(super) trait RepairsOwnedSeal {
    fn recover_owned_seal(&self, local_socket: &str) -> Result<Option<SealedHandoff>, StoreError>;
}

impl RepairsOwnedSeal for Path {
    fn recover_owned_seal(&self, local_socket: &str) -> Result<Option<SealedHandoff>, StoreError> {
        let file = Arc::new(MatrixFile::open(self)?);
        match redb::ReadOnlyDatabase::open(file.pinned_path()) {
            Err(redb::DatabaseError::RepairAborted) => (),
            Err(redb::DatabaseError::DatabaseAlreadyOpen) => {
                return Err(StoreError::SwitchTakeUncertain);
            }
            Err(error) => return Err(StoreError::switch_image(error)),
            Ok(_) => return Err(StoreError::SwitchTakeUncertain),
        }

        // The lock and the later redb open use clones of this same open file
        // description: no unlock, path traversal, or other writer between proof
        // and actual repair. The range lock excludes redb 4.3's split range
        // locks; flock also excludes earlier redb holders using their old lock.
        let original = File::options()
            .read(true)
            .write(true)
            .open(file.pinned_path())
            .map_err(StoreError::switch_image)?;
        original
            .try_lock()
            .map_err(|_| StoreError::SwitchTakeUncertain)?;
        let exclusion = FileBackend::new(original.try_clone().map_err(StoreError::switch_image)?)
            .map_err(StoreError::switch_image)?;
        if !exclusion
            .try_lock_range(Bound::Unbounded, Bound::Unbounded)
            .map_err(StoreError::switch_image)?
        {
            return Err(StoreError::SwitchTakeUncertain);
        }
        file.verify_at(self)?;

        let repair_started = Arc::new(AtomicBool::new(false));
        let simulated = redb::Database::builder()
            .set_repair_callback(repair_started.clone().allocator_only())
            .create_with_backend(RecoveryOverlay::new(
                original.try_clone().map_err(StoreError::switch_image)?,
                repair_started.clone(),
            )?)
            .map_err(StoreError::switch_image)?;
        if !repair_started.load(Ordering::Acquire) {
            return Err(StoreError::SwitchTakeUncertain);
        }
        let before = {
            let read = simulated.begin_read().map_err(StoreError::switch_image)?;
            let checked = Inspection::read_checkpoint(file.clone(), &read)?;
            let handoff = match checked.custody {
                Custody::Sealed(handoff) => handoff,
                Custody::Open => return Ok(None),
                _ => return Err(StoreError::SwitchAuthorityRequired),
            };
            if handoff.incumbent_socket != local_socket {
                return Err(StoreError::SwitchPlaceMismatch);
            }
            let receipt = read.final_seal_receipt(&handoff)?;
            (handoff, receipt, checked.catalog, checked.marker)
        };
        drop(simulated);
        file.verify_at(self)?;

        let repair_started = Arc::new(AtomicBool::new(false));
        let repaired = redb::Database::builder()
            .set_repair_callback(repair_started.clone().allocator_only())
            .create_file(original.try_clone().map_err(StoreError::switch_image)?)
            .map_err(StoreError::switch_image)?;
        if !repair_started.load(Ordering::Acquire) {
            return Err(StoreError::SwitchTakeUncertain);
        }
        let read = repaired.begin_read().map_err(StoreError::switch_image)?;
        let after = Inspection::read_checkpoint(file.clone(), &read)?;
        let Custody::Sealed(new) = after.custody else {
            return Err(StoreError::SwitchTakeUncertain);
        };
        let (handoff, receipt, catalog, marker) = before;
        if new != handoff
            || after.marker != marker
            || after.catalog != catalog
            || read.final_seal_receipt(&new)? != receipt
        {
            return Err(StoreError::SwitchTakeUncertain);
        }
        file.verify_at(self)?;
        Ok(Some(handoff))
    }
}

trait TracksAllocatorRepair {
    fn allocator_only(self) -> impl Fn(&mut redb::RepairSession) + 'static;
}

impl TracksAllocatorRepair for Arc<AtomicBool> {
    fn allocator_only(self) -> impl Fn(&mut redb::RepairSession) + 'static {
        move |progress| {
            if progress.progress() == ALLOCATOR_REPAIR_START {
                self.store(true, Ordering::Release);
            } else if progress.progress() != ALLOCATOR_RECOUNT
                && progress.progress() != ALLOCATOR_FREED_PAGES
            {
                progress.abort();
            }
        }
    }
}

trait ReadsFinalSealReceipt {
    fn final_seal_receipt(&self, handoff: &SealedHandoff) -> Result<CommitLogEntry, StoreError>;
}

impl ReadsFinalSealReceipt for redb::ReadTransaction {
    fn final_seal_receipt(&self, handoff: &SealedHandoff) -> Result<CommitLogEntry, StoreError> {
        let key = SwitchRecord::Sealed(handoff.clone()).record_key();
        let log = self
            .open_table(COMMIT_LOG)
            .map_err(StoreError::switch_image)?;
        let entry = log
            .get(handoff.marker.commit_sequence().value())
            .map_err(StoreError::switch_image)?
            .ok_or_else(|| StoreError::switch_image("the Seal has no audited final operation"))?;
        let entry = rkyv::from_bytes::<CommitLogEntry, rkyv::rancor::Error>(entry.value())
            .map_err(StoreError::switch_image)?;
        if entry.commit_sequence() != handoff.marker.commit_sequence()
            || entry.snapshot() != handoff.marker.snapshot()
            || !entry.operations().iter().any(|operation| {
                operation.table_name() == TABLE
                    && operation.key() == Some(&key)
                    && operation.operation() == DeltaKind::Assert.operation()
            })
        {
            return Err(StoreError::switch_image(
                "the final commit does not assert this Seal",
            ));
        }
        Ok(entry)
    }
}

#[derive(Debug)]
struct RecoveryOverlay {
    original: File,
    repair_started: Arc<AtomicBool>,
    data: Mutex<OverlayWrites>,
}

#[derive(Debug)]
struct OverlayWrites {
    source_length: u64,
    length: u64,
    segments: BTreeMap<u64, Vec<u8>>,
}

trait OverlaysRecovery: Sized {
    fn new(original: File, repair_started: Arc<AtomicBool>) -> Result<Self, StoreError>;
    fn locked_data(&self) -> std::sync::MutexGuard<'_, OverlayWrites>;
    fn unstable_checkpoint() -> io::Error;
}

impl OverlaysRecovery for RecoveryOverlay {
    fn new(original: File, repair_started: Arc<AtomicBool>) -> Result<Self, StoreError> {
        let length = original.metadata().map_err(StoreError::switch_image)?.len();
        if length == 0 {
            return Err(StoreError::switch_image(
                "cannot prove a checkpoint on an empty Matrix",
            ));
        }
        Ok(Self {
            original,
            repair_started,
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

    fn unstable_checkpoint() -> io::Error {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "redb needs to change the committed checkpoint before rebuilding the allocator",
        )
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
        if !self.repair_started.load(Ordering::Acquire) && data.length != length {
            return Err(Self::unstable_checkpoint());
        }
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
        if !self.repair_started.load(Ordering::Acquire) {
            let mut original = vec![0; bytes.len()];
            self.original.read_exact_at(&mut original, offset)?;
            if original != bytes {
                return Err(Self::unstable_checkpoint());
            }
            return Ok(());
        }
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
