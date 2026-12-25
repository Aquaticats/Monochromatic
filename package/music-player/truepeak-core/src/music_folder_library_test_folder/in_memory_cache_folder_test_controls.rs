//! Test-facing constructors,
//! fault controls and observers of the in-memory cache folder.

/// Import the fault queue and the fault names tests arm.
use super::faults::{
    Fault,
    Faults,
};
/// Import the cache state and stored-file shapes the controls act on.
use super::in_memory_cache_folder::{
    CacheState,
    FolderCounts,
    FolderCountsSnapshot,
    InMemoryCache,
    StoredFile,
};
/// Import the noted steps of a session.
use super::steps::{
    Journal,
    Step,
};
/// Import the hash table used to start an empty cache state.
use std::collections::HashMap;
/// Import the owned OS string type file names are.
use std::ffi::OsString;
/// Import the shared pointers,
/// locks and atomic ordering the controls use.
use std::sync::{
    Arc,
    Mutex,
    atomic::Ordering,
};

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
                takes_no_additions: false,
                note_steps: true,
                counts: Arc::new(FolderCounts::default()),
            })),
        };
    }

    /// A folder like `new`,
    /// but its journal records no whole-file copies for each write.
    /// Why:
    ///     a million-song in-memory file would copy itself on every appended record in the journal.
    pub(crate) fn new_without_steps() -> InMemoryCache {
        let made = InMemoryCache::new();
        made.state.lock().expect("cache state").note_steps = false;
        return made;
    }

    /// Resets the counters of what the folder is asked for.
    pub(crate) fn reset_counts(&self) {
        let counts = self.state.lock().expect("cache state").counts.clone();
        counts.lists.store(0, Ordering::SeqCst);
        counts.open_reads.store(0, Ordering::SeqCst);
        counts.open_appends.store(0, Ordering::SeqCst);
        counts.creates.store(0, Ordering::SeqCst);
        counts.reads.store(0, Ordering::SeqCst);
        counts.read_bytes.store(0, Ordering::SeqCst);
        counts.writes.store(0, Ordering::SeqCst);
        counts.write_bytes.store(0, Ordering::SeqCst);
        counts.syncs.store(0, Ordering::SeqCst);
    }

    /// What the folder was asked for since the counters were reset.
    pub(crate) fn counted(&self) -> FolderCountsSnapshot {
        let counts = self.state.lock().expect("cache state").counts.clone();
        return FolderCountsSnapshot {
            lists: counts.lists.load(Ordering::SeqCst),
            open_reads: counts.open_reads.load(Ordering::SeqCst),
            open_appends: counts.open_appends.load(Ordering::SeqCst),
            creates: counts.creates.load(Ordering::SeqCst),
            reads: counts.reads.load(Ordering::SeqCst),
            read_bytes: counts.read_bytes.load(Ordering::SeqCst),
            writes: counts.writes.load(Ordering::SeqCst),
            write_bytes: counts.write_bytes.load(Ordering::SeqCst),
            syncs: counts.syncs.load(Ordering::SeqCst),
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
        self.state
            .lock()
            .expect("cache state")
            .faults
            .lock()
            .expect("faults")
            .push(fault);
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

    /// Refuses from now on every addition to a file,
    /// and every read through a handle a new file is written by.
    pub(crate) fn take_no_additions(&self) {
        self.state.lock().expect("cache state").takes_no_additions = true;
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

    /// The steps noted since the start.
    pub(crate) fn journal(&self) -> Vec<Step> {
        return self
            .state
            .lock()
            .expect("cache state")
            .journal
            .lock()
            .expect("journal")
            .clone();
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
