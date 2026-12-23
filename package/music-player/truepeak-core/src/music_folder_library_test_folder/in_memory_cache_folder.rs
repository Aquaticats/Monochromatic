//! In-memory cache folder holding files,
//! bytes and modification times with one fault per operation.
//!
//! What:
//! `InMemoryCache` wraps a shared `CacheState` behind one `Mutex`,
//! stores every cache file as bytes in memory,
//! and answers the same `CacheFolder` calls the desktop and Android cache folders answer.
//! Why:
//! the shared library logic can then be tested for every list,
//! open,
//! create,
//! read and delete branch in memory,
//! including an injected fault at each operation and a clock the test controls.

/// Import the positioned-file trait the fixture's open handles implement.
/// What:
///     `RecordFile` is the small trait with `len`,
/// `read_exact_at`,
/// `write_all_at`,
/// `set_len` and `sync_all` that the reader and writer call.
/// Why:
///     implementing the real trait proves the shared format works over any open file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RecordFile } from "../appended_records";
/// ```
use crate::appended_records::{
    FileKind,
    RecordFile,
    parse_file_name,
};

/// Import the cache file entry shape and the cache-folder trait this fixture implements.
/// What:
///     `CacheFileEntry` is one listed file's name,
/// size and modification time;
/// `CacheFolder` is the shared interface the library drives.
/// Why:
///     implementing the real trait proves the shared library works over any cache folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CacheFileEntry, CacheFolder } from "../music_folder_library";
/// ```
use crate::music_folder_library::{
    CacheFileEntry,
    CacheFolder,
};

/// Import the fault queue and the fault names this folder fires.
/// What:
///     `Fault` names each operation that can fail once,
/// and `Faults` holds the armed ones with the error they answer.
/// Why:
///     a test arms a cache fault here,
/// and the folder asks the shared queue before each operation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Fault, Faults } from "./faults";
/// ```
use super::faults::{
    Fault,
    Faults,
};

/// Import the hash table that maps a file name to its stored file.
/// What:
///     `HashMap` is the standard hash table (siblings:
/// `BTreeMap`,
/// which keeps keys sorted,
/// and `Vec` of pairs,
/// which is slower to look up).
/// Why:
///     a cache file is opened or removed by its exact name,
/// which a hash table does in constant time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A Map<string, Uint8Array> from the standard library
/// ```
use std::collections::HashMap;

/// Import the borrowed and owned OS string types that file names are.
/// What:
///     `OsStr` is a borrowed file name and `OsString` its owned counterpart (siblings:
/// `str` and `String`,
/// which require valid UTF-8).
/// Why:
///     cache file names are OS strings,
/// so a fixture over them must accept every OS name as the real folders do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // File names are strings in TypeScript
/// ```
use std::ffi::{
    OsStr,
    OsString,
};

/// Import the error type and kind that folder and file operations return.
/// What:
///     `io::Result` and `io::Error` carry an injected fault or a missing-file error.
/// Why:
///     the `CacheFolder` and `RecordFile` traits already return `io::Result`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Errors are thrown in TypeScript
/// ```
use std::io;

/// Import the shared-pointer and mutex pair that make the in-memory state thread-safe.
/// What:
///     `Arc` is a reference-counted pointer shared across owners (siblings:
/// `Rc`,
/// which is single-threaded,
/// and `Box`,
/// which has one owner);
/// `Mutex` lets one owner lock the state at a time.
/// Why:
///     the fixture clones handles and shares its file bytes and clock through these locks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No locks are needed in single-threaded TypeScript
/// ```
use std::sync::{
    Arc,
    Mutex,
};

/// What:
/// `InMemoryCache` is one in-memory cache folder that tests clone and share.
/// Why:
/// cloning the handle shares the same files and clock,
/// so a test can read the cache state through a second handle after the library acted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InMemoryCache = { state: CacheState };
/// ```
#[derive(Clone)]
pub(crate) struct InMemoryCache {
    /// The shared state behind its mutex.
    pub(crate) state: Arc<Mutex<CacheState>>,
}

/// What:
/// `CacheState` is the mutable content of one in-memory cache folder.
/// Why:
/// one mutex guards the files,
/// clock and fault queue together,
/// so a listing or an opening sees one consistent folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CacheState = { files: Map<string, StoredFile>; clock: bigint; faults: Faults; reads: string[]; deletes: number; nextTemp: bigint };
/// ```
pub(crate) struct CacheState {
    /// The stored files by their exact names.
    pub(crate) files: HashMap<OsString, Arc<Mutex<StoredFile>>>,
    /// The shared counter every write advances to give the file a modification time.
    pub(crate) clock: Arc<Mutex<i128>>,
    /// The fault queue behind its own mutex.
    pub(crate) faults: Arc<Mutex<Faults>>,
    /// The names opened for reading,
    /// in the order they were opened.
    pub(crate) reads: Vec<String>,
    /// How many files were deleted.
    pub(crate) deletes: usize,
    /// The number the next temporary file name uses.
    pub(crate) next_temp: u64,
    /// Every step since the start.
    pub(crate) journal: Journal,
    /// Number the next new file gets.
    pub(crate) next_id: u64,
}

/// What:
/// `StoredFile` is one cache file's bytes and modification time in memory.
/// Why:
/// a listing reads the time and length while reading and writing use the bytes,
/// so both live behind one lock per file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StoredFile = { bytes: Uint8Array; modifiedNanos: bigint };
/// ```
/// What one write,
/// sync or name change did,
/// for replaying a power loss.
#[derive(Clone)]
pub(crate) enum Step {
    /// A file appeared under `name`,
    /// as number `file`.
    Created { name: OsString, file: u64 },
    /// A file got another name.
    Renamed { from: OsString, to: OsString },
    /// A name was removed.
    Deleted { name: OsString },
    /// The folder was forced to the disk:
    /// every name change so far stays.
    FolderForced,
    /// The content of `file` became `bytes`,
    /// not yet forced to the disk.
    Wrote { file: u64, bytes: Vec<u8> },
    /// The content of `file` was forced to the disk.
    Forced { file: u64 },
}

/// The steps since recording started,
/// shared with the file handles.
pub(crate) type Journal = Arc<Mutex<Vec<Step>>>;

pub(crate) struct StoredFile {
    /// Number telling this file from every other,
    /// whatever its name.
    pub(crate) id: u64,
    /// The file's whole content.
    pub(crate) bytes: Vec<u8>,
    /// The clock value at the file's last write,
    /// which a listing reports as the modification time.
    pub(crate) modified_nanos: i128,
}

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
struct InMemoryRecordFile {
    /// The stored file this handle reads and writes.
    file: Arc<Mutex<StoredFile>>,
    /// The shared clock advanced on each write.
    clock: Arc<Mutex<i128>>,
    /// The fault queue shared with the folder.
    faults: Arc<Mutex<Faults>>,
    /// Whether this handle belongs to the temporary file being written anew.
    is_new: bool,
    /// Where writes and forces are noted.
    journal: Journal,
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
            self.faults.lock().expect("faults").maybe(Fault::ReadBackNew)?;
        }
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
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "offset overflow"));
        };
        // What:     An end past the stored bytes is an unexpected-end-of-file error named "short in-memory read".
        // Why:      the reader learns a record was cut short instead of panicking on the slice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (end > guard.bytes.length) throw new Error("short in-memory read");
        // ```
        if end > guard.bytes.len() {
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "short in-memory read"));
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
            self.faults.lock().expect("faults").maybe(Fault::AppendWrite)?;
        }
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
        self.journal.lock().expect("journal").push(Step::Wrote { file: guard.id, bytes: guard.bytes.clone() });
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
        self.file.lock().expect("file").bytes.resize(length as usize, 0);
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
        let fault = if self.is_new { Fault::SyncNew } else { Fault::AppendSync };
        self.faults.lock().expect("faults").maybe(fault)?;
        let id: u64 = self.file.lock().expect("file").id;
        self.journal.lock().expect("journal").push(Step::Forced { file: id });
        return Ok(());
    }
}

/// What:
/// `impl InMemoryCache` holds the test-facing constructors and observers of the fixture.
/// Why:
/// tests build and inspect the folder through these calls without touching the locks or fault queue directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class InMemoryCache { new(); failOnce(fault); failWithEnospc(fault); clearFaults(); putRaw(name, bytes); names(); bytes(name); size(name); reads(); deletes(); }
/// ```
impl InMemoryCache {
    /// What:
    /// `fn new() -> InMemoryCache` builds an empty cache folder with clock at one and no armed fault.
    /// Why:
    /// every test starts from a clean folder whose modification times start at a known value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function newInMemoryCache(): InMemoryCache { return { files: new Map(), clock: 1n, faults: new Faults(), reads: [], deletes: 0, nextTemp: 1n }; }
    /// ```
    pub(crate) fn new() -> InMemoryCache {
        // What:     Build the shared state with empty files, clock one, an empty fault queue and the first temporary number. Tail expression.
        // Why:      the first write makes the clock two and the first temporary name uses number one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { state: { files: new Map(), clock: 1n, faults: new Faults(), reads: [], deletes: 0, nextTemp: 1n } };
        // ```
        return InMemoryCache {
            state: Arc::new(Mutex::new(CacheState {
                files: HashMap::new(),
                clock: Arc::new(Mutex::new(1)),
                faults: Arc::new(Mutex::new(Faults::new())),
                reads: Vec::new(),
                deletes: 0,
                next_temp: 1,
                journal: Arc::new(Mutex::new(Vec::new())),
                next_id: 1,
            })),
        };
    }

    /// What:
    /// `fn fail_once(&self, fault: Fault)` arms one fault to fire at the next matching cache operation.
    /// Why:
    /// a test can make one list,
    /// open,
    /// create or delete call fail without breaking the later ones.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// failOnce(fault: Fault): void { this.state.faults.list.push(fault); }
    /// ```
    pub(crate) fn fail_once(
        &self,
        fault: Fault,
    ) {
        // What:     Lock the cache state, clone the fault queue's handle and push the fault into it.
        // Why:      the queue sits behind its own lock inside the state, so pushing needs that second lock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.state.faults.push(fault);
        // ```
        self.state.lock().expect("cache state").faults.lock().expect("faults").push(fault);
    }

    /// What:
    /// `fn fail_with_enospc(&self, fault: Fault)` arms one fault that answers Linux's storage-full error.
    /// Why:
    /// the decision reads a no-space write error as a full drive,
    /// and the job of the fixture is to produce that error from a write.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// failWithEnospc(fault: Fault): void { this.state.faults.failWithEnospc(fault); }
    /// ```
    pub(crate) fn fail_with_enospc(
        &self,
        fault: Fault,
    ) {
        // What:     Lock the cache state and the fault queue, then arm the fault with the storage-full kind and number.
        // Why:      both locks wrap the fault change, as the previous direct field writes did.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const guard = this.state; guard.faults.failWithEnospc(fault);
        // ```
        let guard = self.state.lock().expect("cache state");
        let mut faults = guard.faults.lock().expect("faults");
        faults.fail_with_enospc(fault);
    }

    /// What:
    /// `fn clear_faults(&self)` disarms every waiting fault of this cache folder.
    /// Why:
    /// a test clears faults before asserting a step that must succeed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// clearFaults(): void { this.state.faults.clear(); }
    /// ```
    pub(crate) fn clear_faults(&self) {
        // What:     Clone the fault queue's handle out of the cache state and clear the queue.
        // Why:      the queue is its own mutex, so clearing it needs only that lock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const faults = this.state.faults; faults.clear();
        // ```
        let faults = self.state.lock().expect("cache state").faults.clone();
        let mut guard = faults.lock().expect("faults");
        guard.clear();
    }

    /// What:
    /// `fn put_raw(&self, name: &str, bytes: Vec<u8>) -> Arc<Mutex<StoredFile>>` stores a file under `name` with the clock's next time,
    /// returning its shared handle.
    /// Why:
    /// a test seeds a cache file with exact bytes without going through the writer,
    /// and keeps the handle to change its bytes or time later.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// putRaw(name: string, bytes: Uint8Array): StoredFile { const modified = ++clock; const file = { bytes, modifiedNanos: modified }; files.set(name, file); return file; }
    /// ```
    pub(crate) fn put_raw(
        &self,
        name: &str,
        bytes: Vec<u8>,
    ) -> Arc<Mutex<StoredFile>> {
        // What:     Lock the cache state while the file and its time are added.
        // Why:      the clock and file map change together.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const guard = this.state;
        // ```
        let mut guard = self.state.lock().expect("cache state");
        // What:     Block that advances the clock and reads its new value as the file's time.
        // Why:      the block ends the clock lock before the file goes into the map.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const modified = ++guard.clock;
        // ```
        let modified = {
            // What:     Clone the clock's shared handle out of the cache state.
            // Why:      the block ends the clock lock before the file goes into the map.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const clock = guard.clock;
            // ```
            let clock = guard.clock.clone();
            // What:     Lock the clock for the increment.
            // Why:      each stored file gets a strictly later time.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const clockGuard = clock;
            // ```
            let mut clock_guard = clock.lock().expect("clock");
            // What:     Advance the clock by one.
            // Why:      the new file's time differs from every earlier one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // clockGuard++;
            // ```
            *clock_guard += 1;
            // What:     Read the new clock value as this file's time. Tail expression of the block.
            // Why:      the caller sees the time the file was stored at.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return clockGuard;
            // ```
            *clock_guard
        };
        // What:     Wrap the bytes and time in a new stored file behind its own mutex.
        // Why:      open handles share the stored file through this lock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const file = { bytes, modifiedNanos: modified };
        // ```
        let id = guard.next_id;
        guard.next_id += 1;
        let file = Arc::new(Mutex::new(StoredFile {
            id,
            bytes,
            modified_nanos: modified,
        }));
        // What:     Put the file in the map under its OS name and keep a shared handle to return.
        // Why:      later listings and opens find it by name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // guard.files.set(name, file);
        // ```
        guard.files.insert(OsString::from(name), file.clone());
        // What:     Return the stored file's shared handle. Tail expression.
        // Why:      the caller can change its bytes or time after seeding it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return file;
        // ```
        return file;
    }

    /// What:
    /// `fn names(&self) -> Vec<String>` lists every stored file name in sorted order as lossy text.
    /// Why:
    /// tests assert which files exist after a write,
    /// rewrite or delete without depending on hash-map order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// names(): string[] { return [...this.files.keys()].map(String).sort(); }
    /// ```
    /// The steps noted since the start.
    pub(crate) fn journal(&self) -> Vec<Step> {
        return self.state.lock().expect("cache state").journal.lock().expect("journal").clone();
    }

    pub(crate) fn names(&self) -> Vec<String> {
        // What:     Lock the cache state while the names are copied out.
        // Why:      the map must not change under the collection.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const guard = this.state;
        // ```
        let guard = self.state.lock().expect("cache state");
        // What:     Map each key to its lossy text copy and collect the results into one owned list.
        // Why:      tests compare file names as text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let names = [...guard.files.keys()].map((name) => String(name));
        // ```
        let mut names: Vec<String> = guard
            .files
            .keys()
            .map(|name| return name.to_string_lossy().into_owned())
            .collect();
        // What:     Sort the names in ascending order.
        // Why:      hash-map order is arbitrary and a test must see a stable list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // names.sort();
        // ```
        names.sort();
        // What:     Return the sorted names. Tail expression.
        // Why:      the caller compares them with the expected files.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return names;
        // ```
        return names;
    }

    /// What:
    /// `fn bytes(&self, name: &str) -> Option<Vec<u8>>` returns a copy of one stored file's bytes,
    /// or `None` when absent.
    /// Why:
    /// tests compare the exact file content the library wrote.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bytes(name: string): Uint8Array | undefined { return this.files.get(name)?.bytes.slice(); }
    /// ```
    pub(crate) fn bytes(
        &self,
        name: &str,
    ) -> Option<Vec<u8>> {
        // What:     Lock the cache state while the file is looked up.
        // Why:      the map must not change under the lookup.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const guard = this.state;
        // ```
        let guard = self.state.lock().expect("cache state");
        // What:     Look the file up by its OS name; `?` answers `None` from the function when it is absent.
        // Why:      a test that expects a missing file gets `None`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const file = guard.files.get(name); if (file === undefined) return undefined;
        // ```
        let file = guard.files.get(&OsString::from(name))?;
        // What:     Lock the file and return a copy of its bytes in a present `Some`. Tail expression.
        // Why:      the copy outlives the locks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return file.bytes.slice();
        // ```
        return Some(file.lock().expect("file").bytes.clone());
    }

    /// What:
    /// `fn size(&self, name: &str) -> Option<u64>` returns one stored file's byte length,
    /// or `None` when absent.
    /// Why:
    /// tests assert a file's size after a rewrite or a delete without comparing its bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// size(name: string): bigint | undefined { return this.bytes(name)?.length; }
    /// ```
    pub(crate) fn size(
        &self,
        name: &str,
    ) -> Option<u64> {
        // What:     Read the file's bytes through `bytes` and map their length to `u64`. Tail expression.
        // Why:      the length is the size a listing would report.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bytes = this.bytes(name); return bytes === undefined ? undefined : BigInt(bytes.length);
        // ```
        return self.bytes(name).map(|bytes| return bytes.len() as u64);
    }

    /// What:
    /// `fn reads(&self) -> Vec<String>` copies the names opened for reading so far.
    /// Why:
    /// tests assert that a launch reads only the device's own two files before showing the library.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reads(): string[] { return this.state.reads.slice(); }
    /// ```
    pub(crate) fn reads(&self) -> Vec<String> {
        // What:     Lock the cache state and clone the read-name list. Tail expression.
        // Why:      the caller gets its own copy after the lock is released.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.state.reads.slice();
        // ```
        return self.state.lock().expect("cache state").reads.clone();
    }

    /// What:
    /// `fn deletes(&self) -> usize` reports how many files were deleted.
    /// Why:
    /// tests assert that an old file is deleted only after the new one was written and read back.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// deletes(): number { return this.state.deletes; }
    /// ```
    pub(crate) fn deletes(&self) -> usize {
        // What:     Lock the cache state and read the delete counter. Tail expression.
        // Why:      the count proves whether a rewrite deleted the older file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.state.deletes;
        // ```
        return self.state.lock().expect("cache state").deletes;
    }
}

/// What:
/// `impl CacheFolder for InMemoryCache` answers the shared library's folder calls over the in-memory state.
/// Why:
/// the library cannot tell this fixture from the desktop or Android folder,
/// so the same tests cover every platform-independent branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class InMemoryCache implements CacheFolder { list(); openForRead(name); openForAppend(name); createNewFile(finalName, write); delete(name); }
/// ```
impl CacheFolder for InMemoryCache {
    /// What:
    /// `fn list(&self) -> io::Result<Vec<CacheFileEntry>>` fires an armed `List` fault and else returns one entry per stored file.
    /// Why:
    /// opening and taking over decide by names,
    /// sizes and times before opening any file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// list(): CacheFileEntry[] { this.faults.maybe("list"); return [...this.files].map(([name, f]) => ({ name, size: BigInt(f.bytes.length), modifiedNanos: f.modifiedNanos })); }
    /// ```
    fn list(&self) -> io::Result<Vec<CacheFileEntry>> {
        // What:     Lock the cache state while the entries are copied out.
        // Why:      every listed size and time must come from one snapshot of the folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const guard = this.state;
        // ```
        let guard = self.state.lock().expect("cache state");
        // What:     Fire an armed `List` fault; `?` returns that error early.
        // Why:      the branch where a folder cannot be listed is reachable here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // guard.faults.maybe("list");
        // ```
        guard.faults.lock().expect("faults").maybe(Fault::List)?;
        // What:     Start an empty growable list of entries.
        // Why:      each stored file adds its entry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const out: CacheFileEntry[] = [];
        // ```
        let mut out: Vec<CacheFileEntry> = Vec::new();
        // What:     Visit every stored file with its exact name.
        // Why:      a listing reports every file the folder holds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [name, file] of guard.files) { ... }
        // ```
        for (name, file) in &guard.files {
            // What:     Lock this one stored file while its size and time are read.
            // Why:      the bytes and time sit behind the file's own mutex.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const stored = file;
            // ```
            let stored = file.lock().expect("file");
            // What:     Add one entry with the name copy, the byte count and the modification time.
            // Why:      the caller compares these three facts with what it expects.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // out.push({ name: String(name), size: BigInt(stored.bytes.length), modifiedNanos: stored.modifiedNanos });
            // ```
            out.push(CacheFileEntry {
                name: name.clone(),
                size: stored.bytes.len() as u64,
                modified_nanos: stored.modified_nanos,
            });
        }
        // What:     `Ok(out)` wraps the entries in a success result. Tail expression.
        // Why:      the caller receives the snapshot it asked for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return out;
        // ```
        return Ok(out);
    }

    /// What:
    /// `fn open_for_read(&self, name: &OsStr) -> io::Result<Box<dyn RecordFile>>` fires an armed `OpenRead` fault,
    /// records the read and hands back a handle over the named file.
    /// Why:
    /// tests check both the bytes the reader gets and which file names a launch read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// openForRead(name: string): RecordFile { this.faults.maybe("openRead"); const file = this.files.get(name); if (!file) throw notFound; this.reads.push(name); return handle(file, false); }
    /// ```
    fn open_for_read(
        &self,
        name: &OsStr,
    ) -> io::Result<Box<dyn RecordFile>> {
        // What:     Lock the cache state while the file is looked up and the read recorded.
        // Why:      the read list and file map change under one lock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const guard = this.state;
        // ```
        let mut guard = self.state.lock().expect("cache state");
        // What:     Fire an armed `OpenRead` fault; `?` returns that error early.
        // Why:      the branch where opening for reading fails is reachable here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // guard.faults.maybe("openRead");
        // ```
        guard.faults.lock().expect("faults").maybe(Fault::OpenRead)?;
        // What:     Look the file up by name and clone its shared handle, or answer not-found early.
        // Why:      the opened handle shares the stored file with the folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const file = guard.files.get(name)?.clone(); if (file === undefined) throw notFound;
        // ```
        let Some(file) = guard.files.get(name).cloned() else {
            return Err(io::Error::new(io::ErrorKind::NotFound, "no such in-memory file"));
        };
        // What:     Record the opened name as lossy text in the read list.
        // Why:      a test asserts which files the library opened for reading.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // guard.reads.push(String(name));
        // ```
        guard.reads.push(name.to_string_lossy().into_owned());
        // What:     Build a handle over the stored file with the shared clock and fault queue, marked as not new.
        // Why:      this handle belongs to an existing file, so its writes count as appends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const handle = { file, clock: guard.clock, faults: guard.faults, isNew: false };
        // ```
        let handle = InMemoryRecordFile {
            file,
            clock: guard.clock.clone(),
            faults: guard.faults.clone(),
            is_new: false,
            journal: guard.journal.clone(),
        };
        // What:     Box the handle behind the trait object the folder trait returns. Tail expression.
        // Why:      the library holds any open file through this one trait.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return handle;
        // ```
        return Ok(Box::new(handle));
    }

    /// What:
    /// `fn open_for_append(&self, name: &OsStr) -> io::Result<Box<dyn RecordFile>>` fires an armed `OpenAppend` fault
    /// and hands back a handle over the named existing file.
    /// Why:
    /// the library appends new records through this handle without reading the file first.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// openForAppend(name: string): RecordFile { this.faults.maybe("openAppend"); const file = this.files.get(name); if (!file) throw notFound; return handle(file, false); }
    /// ```
    fn open_for_append(
        &self,
        name: &OsStr,
    ) -> io::Result<Box<dyn RecordFile>> {
        // What:     Lock the cache state while the file is looked up.
        // Why:      the map must not change under the lookup.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const guard = this.state;
        // ```
        let guard = self.state.lock().expect("cache state");
        // What:     Fire an armed `OpenAppend` fault; `?` returns that error early.
        // Why:      the branch where opening for appending fails is reachable here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // guard.faults.maybe("openAppend");
        // ```
        guard.faults.lock().expect("faults").maybe(Fault::OpenAppend)?;
        // What:     Look the file up by name and clone its shared handle, or answer not-found early.
        // Why:      the opened handle shares the stored file with the folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const file = guard.files.get(name)?.clone(); if (file === undefined) throw notFound;
        // ```
        let Some(file) = guard.files.get(name).cloned() else {
            return Err(io::Error::new(io::ErrorKind::NotFound, "no such in-memory file"));
        };
        // What:     Build a handle over the stored file with the shared clock and fault queue, marked as not new.
        // Why:      this handle belongs to an existing file, so its writes count as appends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const handle = { file, clock: guard.clock, faults: guard.faults, isNew: false };
        // ```
        let handle = InMemoryRecordFile {
            file,
            clock: guard.clock.clone(),
            faults: guard.faults.clone(),
            is_new: false,
            journal: guard.journal.clone(),
        };
        // What:     Box the handle behind the trait object the folder trait returns. Tail expression.
        // Why:      the library holds any open file through this one trait.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return handle;
        // ```
        return Ok(Box::new(handle));
    }

    /// What:
    /// `fn create_new_file(&self, final_name: &OsStr, write: &mut dyn FnMut(&mut dyn RecordFile) -> io::Result<()>) -> io::Result<()>`
    /// makes a temporary file,
    /// runs `write` on its handle,
    /// and renames it to `final_name` when that name is unused.
    /// Why:
    /// the library writes each rewritten file whole under a temporary name,
    /// forces it,
    /// and moves it onto an unused numbered name,
    /// and each of those steps has a fault here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// createNewFile(finalName: string, write: (file: RecordFile) => void): void {
    ///   this.faults.maybe("createTemp");
    ///   const temp = `.${finalName}.${this.nextTemp++}.tmp`;
    ///   this.files.set(temp, empty());
    ///   this.faults.maybe("writeNew");
    ///   write(handle(temp, true));
    ///   this.faults.maybe("renameNew");
    ///   if (this.files.has(finalName)) throw alreadyExists;
    ///   this.files.set(finalName, this.files.get(temp)!); this.files.delete(temp);
    ///   this.faults.maybe("afterRename");
    /// }
    /// ```
    fn create_new_file(
        &self,
        final_name: &OsStr,
        write: &mut dyn FnMut(&mut dyn RecordFile) -> io::Result<()>,
    ) -> io::Result<()> {
        // What:     Lock the cache state for the whole create-and-rename sequence.
        // Why:      the temporary file and the rename must be one consistent change to the folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const guard = this.state;
        // ```
        let mut guard = self.state.lock().expect("cache state");
        // What:     Fire an armed `CreateTemp` fault; `?` returns that error early.
        // Why:      the branch where the temporary file cannot be made is reachable here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // guard.faults.maybe("createTemp");
        // ```
        guard.faults.lock().expect("faults").maybe(Fault::CreateTemp)?;
        // What:     Take the next temporary number and advance the counter.
        // Why:      each temporary name is distinct so no earlier one is overwritten.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const tempIndex = guard.nextTemp++;
        // ```
        let temp_index = guard.next_temp;
        // What:     Advance the next temporary number by one.
        // Why:      the next call must use a new temporary name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // guard.nextTemp += 1n;
        // ```
        guard.next_temp += 1;
        // What:     Build the ignored temporary name from the final name's lossy text and the number.
        // Why:      the library never lists or opens this name,
        //           and a leftover temporary file is harmless.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const tempName = `.${String(finalName)}.${tempIndex}.tmp`;
        // ```
        let temp_name: OsString = OsString::from(format!(".{}.{}.tmp", final_name.to_string_lossy(), temp_index));
        // What:     Refuse when a file with the temporary name already exists.
        // Why:      the temporary name must be fresh so its bytes start empty.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (guard.files.has(tempName)) throw alreadyExists;
        // ```
        if guard.files.contains_key(&temp_name) {
            return Err(io::Error::new(io::ErrorKind::AlreadyExists, "temp exists"));
        }
        // What:     Clone the clock's shared handle for the new file's time and its handle.
        // Why:      writes to the temporary file advance the same folder clock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const clock = guard.clock;
        // ```
        let clock = guard.clock.clone();
        // What:     Block that advances the clock and reads its new value as the temporary file's time.
        // Why:      the block ends the clock lock before the file goes into the map.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const modified = ++clock;
        // ```
        let modified = {
            // What:     Lock the clock for the increment.
            // Why:      each stored file gets a strictly later time.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const clockGuard = clock;
            // ```
            let mut clock_guard = clock.lock().expect("clock");
            // What:     Advance the clock by one.
            // Why:      the new file's time differs from every earlier one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // clockGuard++;
            // ```
            *clock_guard += 1;
            // What:     Read the new clock value as the temporary file's time. Tail expression of the block.
            // Why:      a listing of the temporary file would report this time.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return clockGuard;
            // ```
            *clock_guard
        };
        // What:     Make the empty temporary file behind its own mutex.
        // Why:      the writer fills it through an open handle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const tempFile = { bytes: new Uint8Array(), modifiedNanos: modified };
        // ```
        let id = guard.next_id;
        guard.next_id += 1;
        guard.journal.lock().expect("journal").push(Step::Created { name: temp_name.clone(), file: id });
        let temp_file = Arc::new(Mutex::new(StoredFile {
            id,
            bytes: Vec::new(),
            modified_nanos: modified,
        }));
        // What:     Put the temporary file in the map under its temporary name.
        // Why:      an open handle is built from the stored file, not from the map.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // guard.files.set(tempName, tempFile);
        // ```
        guard.files.insert(temp_name.clone(), temp_file.clone());
        // What:     Fire an armed `WriteNew` fault; `?` returns that error early.
        // Why:      the branch where the first write into a new file fails is reachable here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // guard.faults.maybe("writeNew");
        // ```
        guard.faults.lock().expect("faults").maybe(Fault::WriteNew)?;
        // What:     Build a handle over the temporary file marked as new.
        // Why:      a new handle fires the read-back and sync-new faults.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const handle = { file: tempFile, clock, faults: guard.faults, isNew: true };
        // ```
        let handle = InMemoryRecordFile {
            file: temp_file,
            clock,
            faults: guard.faults.clone(),
            is_new: true,
            journal: guard.journal.clone(),
        };
        // What:     Box the handle and run the caller's write function on it, keeping the result.
        // Why:      the caller writes the whole new file through this one handle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const writeResult = write(handle);
        // ```
        let write_result = {
            // What:     Box the handle behind the trait object the callback expects.
            // Why:      the callback takes any open file through the trait.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const boxed = handle;
            // ```
            let mut boxed: Box<dyn RecordFile> = Box::new(handle);
            // What:     Call the write function and keep its result. Tail expression of the block.
            // Why:      the result decides whether the rename goes ahead.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return write(boxed);
            // ```
            write(boxed.as_mut())
        };
        // What:     `?` returns any error the callback answered.
        // Why:      a failed write must leave the temporary file unrenamed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // writeResult;
        // ```
        write_result?;
        // What:     Fire an armed `RenameNew` fault; `?` returns that error early.
        // Why:      the branch where the rename fails is reachable here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // guard.faults.maybe("renameNew");
        // ```
        guard.faults.lock().expect("faults").maybe(Fault::RenameNew)?;
        // What:     Refuse when a file with the final name already exists.
        // Why:      the rename must land on a name nobody uses.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (guard.files.has(finalName)) throw alreadyExists;
        // ```
        if guard.files.contains_key(final_name) {
            return Err(io::Error::new(io::ErrorKind::AlreadyExists, "final exists"));
        }
        // What:     Take the temporary file out of the map, or answer not-found early.
        // Why:      the rename moves the same stored file to the final name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const file = guard.files.get(tempName); if (file === undefined) throw notFound;
        // ```
        let Some(file) = guard.files.remove(&temp_name) else {
            return Err(io::Error::new(io::ErrorKind::NotFound, "temp vanished"));
        };
        // What:     Put that stored file in the map under the final name.
        // Why:      the complete new file now answers to `final_name`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // guard.files.set(finalName, file);
        // ```
        guard.files.insert(final_name.to_os_string(), file);
        {
            let mut journal = guard.journal.lock().expect("journal");
            journal.push(Step::Renamed { from: temp_name.clone(), to: final_name.to_os_string() });
            // As `DesktopCacheFolder` does: the folder is forced after a facts file is renamed.
            if parse_file_name(final_name).is_some_and(|parsed| return parsed.kind == FileKind::Facts) {
                journal.push(Step::FolderForced);
            }
        }
        // What:     Fire an armed `AfterRename` fault; `?` returns that error early.
        // Why:      the branch after the rename is reachable here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // guard.faults.maybe("afterRename");
        // ```
        guard.faults.lock().expect("faults").maybe(Fault::AfterRename)?;
        // What:     `Ok(())` reports the new file is in place. Tail expression.
        // Why:      the library reads the file back next.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }

    /// What:
    /// `fn delete(&self, name: &OsStr) -> io::Result<()>` fires an armed `Delete` fault,
    /// removes the named file and counts the deletion.
    /// Why:
    /// a rewrite deletes the older numbered file only after the new one was read back,
    /// and each of those steps is asserted here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// delete(name: string): void { this.faults.maybe("delete"); if (!this.files.delete(name)) throw notFound; this.deletes++; }
    /// ```
    fn delete(
        &self,
        name: &OsStr,
    ) -> io::Result<()> {
        // What:     Lock the cache state for the fault check and the removal.
        // Why:      the map and delete count change under one lock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const guard = this.state;
        // ```
        let mut guard = self.state.lock().expect("cache state");
        // What:     Fire an armed `Delete` fault; `?` returns that error early.
        // Why:      the branch where deleting an old file fails is reachable here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // guard.faults.maybe("delete");
        // ```
        guard.faults.lock().expect("faults").maybe(Fault::Delete)?;
        // What:     Remove the file by name; an absent name answers not-found early.
        // Why:      deleting a file that is not there is a failure the library must see.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!guard.files.delete(name)) throw notFound;
        // ```
        if guard.files.remove(name).is_none() {
            return Err(io::Error::new(io::ErrorKind::NotFound, "no such in-memory file"));
        }
        // What:     Count this successful deletion by one.
        // Why:      a test asserts whether a rewrite deleted the older file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // guard.deletes++;
        // ```
        guard.deletes += 1;
        guard.journal.lock().expect("journal").push(Step::Deleted { name: name.to_os_string() });
        // What:     `Ok(())` reports the file is gone. Tail expression.
        // Why:      the library can go on with its next step.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }
}
