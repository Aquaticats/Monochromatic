//! One open handle over a file of the in-memory cache folder.

/// Import the faults a handle fires.
use super::faults::{
    Fault,
    Faults,
};
/// Import the stored file a handle acts on.
use super::in_memory_cache_folder::{
    FolderCounts,
    StoredFile,
};
/// Import the steps a handle notes.
use super::steps::{
    Journal,
    Step,
};
/// Import the trait the reader and writer call.
use crate::appended_records::RecordFile;
/// Import the I/O result and error types.
use std::io;
/// Import the atomic ordering the handle uses to count accesses.
use std::sync::atomic::Ordering;
/// Import the shared,
/// locked state.
use std::sync::{
    Arc,
    Mutex,
};

/// What:
/// `InMemoryRecordFile` is one open handle over a stored file.
/// Why:
/// the reader and writer act on a handle between its open and its drop,
/// and the handle's flags and shared clock give the same positioned access a real file gives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InMemoryRecordFile = { file: StoredFile; clock: bigint; faults: Faults; isNew: boolean };
/// ```
pub(super) struct InMemoryRecordFile {
    /// The stored file this handle reads and writes.
    pub(super) file: Arc<Mutex<StoredFile>>,
    /// The shared clock advanced on each write.
    pub(super) clock: Arc<Mutex<i128>>,
    /// The fault queue shared with the folder.
    pub(super) faults: Arc<Mutex<Faults>>,
    /// Whether this handle belongs to the temporary file being written anew.
    pub(super) is_new: bool,
    /// Whether reading through this handle fails,
    /// as on a file being written where files take no additions.
    pub(super) write_only: bool,
    /// Where writes and forces are noted.
    pub(super) journal: Journal,
    /// Whether writes and forces are noted.
    pub(super) note_steps: bool,
    /// What this handle is asked for.
    pub(super) counts: Arc<FolderCounts>,
}

/// What:
/// `impl RecordFile for InMemoryRecordFile` answers the positioned file calls over the stored bytes.
/// Why:
/// the appended-record reader and writer run unchanged against this handle,
/// so their offset and length rules are tested in memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class InMemoryRecordFile implements RecordFile { len(); readExactAt(buffer, offset); writeAllAt(bytes, offset); setLen(length); syncAll(); }
/// ```
impl RecordFile for InMemoryRecordFile {
    /// What:
    /// `fn len(&self) -> io::Result<u64>` reports the stored file's length in bytes.
    /// Why:
    /// the format reads the current file length before appending or checking a record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// len(): bigint { return BigInt(this.file.bytes.length); }
    /// ```
    fn len(&self) -> io::Result<u64> {
        // What:     Lock the stored file and return its byte count widened to `u64`. Tail expression.
        // Why:      the format counts lengths in unsigned 64-bit bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return BigInt(this.file.bytes.length);
        // ```
        return Ok(self.file.lock().expect("file").bytes.len() as u64);
    }

    /// What:
    /// `fn read_exact_at(&self, buffer: &mut [u8], offset: u64) -> io::Result<()>` fills `buffer` from `offset`,
    /// firing an armed `ReadBackNew` fault on a new file first.
    /// Why:
    /// the writer reads a rewritten file back through this call and the reader streams through it,
    /// so both must see the stored bytes exactly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readExactAt(buffer: Uint8Array, offset: bigint): void { if (this.isNew) this.faults.maybe("readBackNew"); buffer.set(this.bytes.slice(offset, offset + buffer.length)); }
    /// ```
    fn read_exact_at(
        &self,
        buffer: &mut [u8],
        offset: u64,
    ) -> io::Result<()> {
        // What:     A handle for the new file fires an armed `ReadBackNew` fault before reading.
        // Why:      the branch where the read-back verification cannot read is reachable here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.isNew) this.faults.maybe("readBackNew");
        // ```
        if self.is_new {
            self.faults
                .lock()
                .expect("faults")
                .maybe(Fault::ReadBackNew)?;
        }
        if self.write_only {
            // Error 5 is "input/output error", what rclone's mount answered on 2026-12-24.
            return Err(io::Error::from_raw_os_error(5));
        }
        self.counts.reads.fetch_add(1, Ordering::SeqCst);
        self.counts
            .read_bytes
            .fetch_add(buffer.len() as u64, Ordering::SeqCst);
        // What:     Lock the stored file for the walk over its bytes.
        // Why:      the read takes the first and last byte index from one snapshot of the bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const guard = this.file;
        // ```
        let guard = self.file.lock().expect("file");
        // What:     `let start = offset as usize;` narrows the 64-bit offset to the platform's index size.
        // Why:      slice indexing takes a `usize` (siblings:
        // `u64`,
        // the length type the format uses).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const start = Number(offset);
        // ```
        let start = offset as usize;
        // What:     `start.checked_add(buffer.len())` computes the end index, answering `None` on overflow;
        //           the `let ... else` returns an unexpected-end-of-file error in that case.
        // Why:      an offset near the top of the range would wrap into a small index and read the wrong bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (start + buffer.length > Number.MAX_SAFE_INTEGER) throw new Error("offset overflow");
        // ```
        let Some(end) = start.checked_add(buffer.len()) else {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "offset overflow",
            ));
        };
        // What:     An end past the stored bytes is an unexpected-end-of-file error named "short in-memory read".
        // Why:      the reader learns a record was cut short instead of panicking on the slice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (end > guard.bytes.length) throw new Error("short in-memory read");
        // ```
        if end > guard.bytes.len() {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "short in-memory read",
            ));
        }
        // What:     Copy the stored bytes from `start` to `end` into the caller's buffer.
        // Why:      the caller receives exactly the bytes at that offset.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // buffer.set(guard.bytes.subarray(start, end));
        // ```
        buffer.copy_from_slice(&guard.bytes[start..end]);
        // What:     `Ok(())` reports the whole buffer was filled. Tail expression.
        // Why:      the caller can use the buffer as the record's bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }

    /// What:
    /// `fn write_all_at(&self, bytes: &[u8], offset: u64) -> io::Result<()>` writes `bytes` at `offset`,
    /// zero-filling any gap and advancing the shared clock.
    /// Why:
    /// the writer writes records at offsets and truncates through `set_len`,
    /// and the modification time must move on every write for listings to differ.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// writeAllAt(bytes: Uint8Array, offset: bigint): void { if (!this.isNew) this.faults.maybe("appendWrite"); this.bytes.set(bytes, offset); this.clock++; this.modifiedNanos = this.clock; }
    /// ```
    fn write_all_at(
        &self,
        bytes: &[u8],
        offset: u64,
    ) -> io::Result<()> {
        // What:     A handle for an existing file fires an armed `AppendWrite` fault first.
        // Why:      the branch where appending fails is reachable here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.isNew) this.faults.maybe("appendWrite");
        // ```
        if !self.is_new {
            self.faults
                .lock()
                .expect("faults")
                .maybe(Fault::AppendWrite)?;
        }
        self.counts.writes.fetch_add(1, Ordering::SeqCst);
        self.counts
            .write_bytes
            .fetch_add(bytes.len() as u64, Ordering::SeqCst);
        // What:     Lock the stored file while its bytes change.
        // Why:      the write fills a gap and copies the new bytes under one lock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const guard = this.file;
        // ```
        let mut guard = self.file.lock().expect("file");
        // What:     `let start = offset as usize;` narrows the 64-bit offset to an index.
        // Why:      slice indexing takes a `usize`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const start = Number(offset);
        // ```
        let start = offset as usize;
        // What:     When `start` lies past the current end, zero-fill the gap up to it.
        // Why:      a positioned write past the end leaves zeros between, as a real file does.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (start > guard.bytes.length) guard.bytes.fill(0, guard.bytes.length, start);
        // ```
        if start > guard.bytes.len() {
            guard.bytes.resize(start, 0);
        }
        // What:     Compute the end index of the bytes being written.
        // Why:      the buffer must grow to hold them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const end = start + bytes.length;
        // ```
        let end = start + bytes.len();
        // What:     When the new end lies past the current end, zero-fill up to it.
        // Why:      the slice being copied into must exist first.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (end > guard.bytes.length) guard.bytes.fill(0, guard.bytes.length, end);
        // ```
        if end > guard.bytes.len() {
            guard.bytes.resize(end, 0);
        }
        // What:     Copy the incoming bytes into the stored buffer at that range.
        // Why:      the file's content becomes what the caller wrote.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // guard.bytes.set(bytes, start);
        // ```
        guard.bytes[start..end].copy_from_slice(bytes);
        if self.note_steps {
            self.journal.lock().expect("journal").push(Step::Wrote {
                file: guard.id,
                bytes: guard.bytes.clone(),
            });
        }
        // What:     Lock the shared clock for the modification time.
        // Why:      every write advances it so a listing sees a new time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const clock = this.clock;
        // ```
        let mut clock = self.clock.lock().expect("clock");
        // What:     Advance the clock by one.
        // Why:      each write gives its file a strictly later time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // clock++;
        // ```
        *clock += 1;
        // What:     Store the clock value as the file's modification time.
        // Why:      a listing reports the time of the last write.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // guard.modifiedNanos = clock;
        // ```
        guard.modified_nanos = *clock;
        // What:     `Ok(())` reports the whole write was stored. Tail expression.
        // Why:      the caller can add the record to its pending list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }

    /// What:
    /// `fn set_len(&self, length: u64) -> io::Result<()>` cuts or extends the stored bytes to `length`,
    /// zero-filling an extension.
    /// Why:
    /// the writer truncates a damaged tail by setting the file length before appending a new record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setLen(length: bigint): void { this.bytes.length = Number(length); }
    /// ```
    fn set_len(
        &self,
        length: u64,
    ) -> io::Result<()> {
        // What:     Resize the stored bytes to `length`, filling any extension with zeros.
        // Why:      a shorter length cuts the tail and a longer one leaves zeros, as `ftruncate` does.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.file.bytes.length = Number(length);
        // ```
        self.file
            .lock()
            .expect("file")
            .bytes
            .resize(length as usize, 0);
        // What:     `Ok(())` reports the new length is in place. Tail expression.
        // Why:      the writer can go on with the shortened file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }

    /// What:
    /// `fn sync_all(&self) -> io::Result<()>` fires an armed `SyncNew` or `AppendSync` fault for this handle kind.
    /// Why:
    /// the writer forces each written file to disk,
    /// so a test can fail exactly that step for a new file or an appended one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// syncAll(): void { this.faults.maybe(this.isNew ? "syncNew" : "appendSync"); }
    /// ```
    fn sync_all(&self) -> io::Result<()> {
        // What:     A new file fires `SyncNew` and any other `AppendSync`; `?` returns the armed error early.
        // Why:      The writer forces a facts file, and a test can fail exactly that step.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.faults.maybe(this.isNew ? "syncNew" : "appendSync"); this.journal.push({ kind: "forced", file: this.file.id });
        // ```
        let fault = if self.is_new {
            Fault::SyncNew
        } else {
            Fault::AppendSync
        };
        self.faults.lock().expect("faults").maybe(fault)?;
        self.counts.syncs.fetch_add(1, Ordering::SeqCst);
        let id: u64 = self.file.lock().expect("file").id;
        if self.note_steps {
            self.journal.lock().expect("journal").push(Step::Forced {
                file: id,
            });
        }
        return Ok(());
    }
}
