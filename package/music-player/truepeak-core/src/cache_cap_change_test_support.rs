//! Shared fixtures and checks for the cache cap-change tests (behind `service`).
//!
//! What:
//! These helpers create disposable libraries with saved records,
//! queue records,
//! and check each generation's split and the library cap total.
//! Why:
//! The open-page,
//! preload,
//! unsaved,
//! older-generation,
//! locked,
//! and one-megabyte tests share one fixture path.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // cache_cap_change_test_support.ts
//! ```

/// Import the secret key type used by the seeded caches.
/// What:
///     `Key` is the 32-byte library secret the cache check file accepts.
/// Why:
///     Reopening a seeded cache with the same secret opens its existing stores without a keystore.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Key = Uint8Array; // 32 bytes
/// ```
use crate::cache_derive::Key;
/// Import the listed-file and unlock-result types from the cache flow.
/// What:
///     `Listed` describes one audio file's listing row;
///     `Opened` tells how the library secret was recovered.
/// Why:
///     The tests build synthetic listing rows and check which unlock path opened the stores.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Listed, Opened } from "./cache_flow.ts";
/// ```
use crate::cache_flow::{
    Cache,
    Listed,
    Opened,
};
/// Import the library and keystore answer types under test.
/// What:
///     `Library` is the multi-generation cache root;
///     `Answer` is the platform keystore answer it unlocks with.
/// Why:
///     The tests change the cap on an open library and check both its generations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Answer, Library } from "./cache_library.ts";
/// ```
use crate::cache_library::{
    Answer,
    Library,
};
/// Import the decision type and kind stored in seeded measurements.
/// What:
///     `Decision` is one stored gain decision;
///     `DecisionKind` marks it final.
/// Why:
///     The seeded rows carry a final measurement so lookups answer as measured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Decision, DecisionKind } from "./decision.ts";
/// ```
use crate::decision::{
    Decision,
    DecisionKind,
};
/// Import the cache identity type keying the synthetic stores.
/// What:
///     `CacheIdentity` is the tuple of policy,
/// meter,
/// decoder,
/// and schema identifiers.
/// Why:
///     Every seeded store uses one fixed identity.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CacheIdentity } from "./policy.ts";
/// ```
use crate::policy::CacheIdentity;
/// Import the shared test scratch-root helper.
/// What:
///     `scratch_root` returns the build directory's test-scratch folder.
/// Why:
///     Test fixtures stay under the build directory instead of `/tmp`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { scratchRoot } from "./test_scratch.ts";
/// ```
use crate::test_scratch::scratch_root;
/// Import filesystem helpers for creating and removing fixture folders.
/// What:
///     `fs` creates and removes the disposable scratch directories.
/// Why:
///     Each test owns a fresh folder and removes it on drop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import fs from "node:fs";
/// ```
use std::fs;
/// Import the path types naming fixture roots.
/// What:
///     `Path` is a borrowed filesystem path;
///     `PathBuf` is an owned growable path.
/// Why:
///     The scratch guard owns one `PathBuf` and lends it to the cache API as `&Path`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the atomic counter that makes each fixture folder name unique.
/// What:
///     `AtomicU64` is a shared integer updated atomically;
///     `Ordering` states the memory ordering,
/// relaxed being enough for a unique number.
/// Why:
///     Tests in one process run as threads and must not share a fixture folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let scratchSeq = 0;
/// ```
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};

/// The fixed cache identity every fixture store uses.
/// What:
///     `TEST_ID` is one policy,
/// meter,
/// decoder,
/// and schema identity tuple.
/// Why:
///     The tests care about caps and records,
/// not policy identity changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEST_ID = { policyId: 1, meterId: 2, decoderStackId: 3, schemaVersion: 2 };
/// ```
pub(crate) const TEST_ID: CacheIdentity = CacheIdentity {
    policy_id: 1,
    meter_id: 2,
    decoder_stack_id: 3,
    schema_version: 2,
};

/// The process-wide counter giving each fixture folder a unique suffix.
/// What:
///     `SCRATCH_SEQ` counts scratch directories created in this test process.
/// Why:
///     Parallel tests must not collide on one fixture directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let SCRATCH_SEQ = 0n;
/// ```
static SCRATCH_SEQ: AtomicU64 = AtomicU64::new(0);

/// A disposable directory under the crate's test scratch root.
/// What:
///     `ScratchDir` owns one unique directory and removes it when dropped.
///     `PathBuf` (sibling `&Path`) owns the path so the guard can delete it after the test.
/// Why:
///     Each cap-change test needs its own on-disk cache and must leave no files behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ScratchDir { path: string; [Symbol.dispose]() { fs.rmSync(this.path, { recursive: true }); } }
/// ```
pub(crate) struct ScratchDir(
    /// What:
    ///     `PathBuf` (sibling `&Path`) is the owned path of the disposable directory.
    /// Why:
    ///     The guard owns the path so it can remove the directory when dropped.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// path: string;
    /// ```
    PathBuf,
);

/// Methods of the disposable scratch directory.
impl ScratchDir {
    /// Create a unique empty fixture directory for `label`.
    /// What:
    ///     `ScratchDir::new` combines the scratch root with the label,
    /// process id,
    /// and sequence number.
    /// Why:
    ///     Two tests with the same label still get separate folders.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(label: string): ScratchDir { const dir = join(scratchRoot(), `cap-${label}-${pid}-${seq++}`); mkdirSync(dir, { recursive: true }); return new ScratchDir(dir); }
    /// ```
    pub(crate) fn new(label: &str) -> ScratchDir {
        // What:     Take the next unique sequence number for this process.
        // Why:      It keeps parallel tests' fixture names apart.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const seq = SCRATCH_SEQ.fetchAdd(1, "relaxed");
        // ```
        let seq: u64 = SCRATCH_SEQ.fetch_add(1, Ordering::Relaxed);
        // What:     Read the current process id for the fixture folder name.
        // Why:      Two test processes sharing a build target folder must not collide either.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pid = process.pid;
        // ```
        let pid: u32 = std::process::id();
        // What:     Build the owned fixture path under the build directory's scratch root.
        // Why:      The cache stores create their files under this directory only.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const dir = path.join(scratchRoot(), `cap-${label}-${pid}-${seq}`);
        // ```
        let dir: PathBuf = scratch_root().join(format!("cap-{label}-{pid}-{seq}"));
        // What:     Remove any stale folder at the same path.
        // Why:      A crashed earlier run must not leave records that change this test.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // fs.rmSync(dir, { recursive: true, force: true });
        // ```
        let _ = fs::remove_dir_all(&dir);
        // What:     Create the fresh empty fixture directory.
        // Why:      The library open expects its root to exist or be creatable.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // fs.mkdirSync(dir, { recursive: true });
        // ```
        fs::create_dir_all(&dir).expect("create scratch directory");
        // What:     Wrap the owned path in the guard that cleans it on drop.
        // Why:      The test borrows the path through the guard.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new ScratchDir(dir);
        // ```
        return ScratchDir(dir);
    }

    /// Borrow the fixture directory path.
    /// What:
    ///     `path` returns the owned scratch path as a borrowed `Path`.
    /// Why:
    ///     The library and cache open methods take a borrowed root path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// path(): string { return this.dir; }
    /// ```
    pub(crate) fn path(&self) -> &Path {
        // What:     Borrow the inner path value without transferring ownership.
        // Why:      The guard still owns and later removes it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.dir;
        // ```
        return &self.0;
    }
}

/// Remove the fixture directory when the guard drops.
/// What:
///     `Drop for ScratchDir` deletes the directory tree after each test.
/// Why:
///     Test fixtures must not accumulate or leak between runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [Symbol.dispose]() { fs.rmSync(this.dir, { recursive: true, force: true }); }
/// ```
impl Drop for ScratchDir {
    /// Delete the fixture directory tree.
    /// What:
    ///     `drop` removes the scratch folder and ignores an already-missing path.
    /// Why:
    ///     The destructor must not panic during unwinding.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fs.rmSync(this.dir, { recursive: true, force: true });
    /// ```
    fn drop(&mut self) {
        // What:     Delete the directory tree recursively and ignore removal errors.
        // Why:      Cleanup runs on passing and panicking tests alike.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // fs.rmSync(this.dir, { recursive: true, force: true });
        // ```
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Build listing rows in one folder with distinct names,
/// sizes,
/// and timestamps.
/// What:
///     `rows` returns `count` synthetic `Listed` files starting at `first` index.
///     `usize` (sibling `u32`) holds the row count and index without casts.
/// Why:
///     Saved size+time and measurement records for these rows need to be distinct per row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rows(folder: string, count: number, first: number): Listed[] { ... }
/// ```
pub(crate) fn rows(
    folder: &str,
    count: usize,
    first: usize,
) -> Vec<Listed> {
    // What:     Map each offset to one listed row with unique size and timestamps.
    // Why:      The cache derives record IDs from these fields, so each row must differ.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Array.from({ length: count }, (_, offset) => { ... });
    // ```
    return (0..count)
        .map(|offset| {
            let index: usize = first + offset;
            return Listed {
                folder: vec![folder.to_string()],
                name: format!("track-{index:05}.flac"),
                size: 1_000_000 + index as u64,
                mtime_ns: 1_700_000_000_000_000_000_i128 + index as i128 * 1_000_000,
                btime_ns: None,
            };
        })
        .collect();
}

/// Build one final gain decision for seeded rows.
/// What:
///     `decision` returns a full-scan exact decision with gain 0.5.
/// Why:
///     Seeded rows need a final stored measurement so lookups report them as measured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decision(): Decision { return { gain: 0.5, kind: FullScanExact, measuredPeak: 0.9, durationSecs: 210.5 }; }
/// ```
pub(crate) fn decision() -> Decision {
    // What:     Return one final decision value with a fixed gain.
    // Why:      The tests only check that rows resolve as measured.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { gain: 0.5, kind: "fullScanExact", measuredPeak: 0.9, durationSecs: 210.5 };
    // ```
    return Decision {
        gain: 0.5,
        kind: DecisionKind::FullScanExact,
        measured_peak: 0.9,
        duration_secs: 210.5,
    };
}

/// Enqueue name,
/// measurement,
/// and stat records for every row.
/// What:
///     `enqueue_records` calls `resolve` and `put_measurement` for each listed row,
///     then optionally relocks the whole folder,
///     and returns the content IDs used.
/// Why:
///     The tests need saved or unsaved records and a lock store without repeating the loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function enqueueRecords(lib: Library, view: Listed[], firstContent: number, relock: boolean): u128[] { ... }
/// ```
pub(crate) fn enqueue_records(
    library: &mut Library,
    view: &[Listed],
    first_content: usize,
    relock: bool,
) -> Vec<u128> {
    // What:     Compute the page clusters the cache derives from the listed rows.
    // Why:      Resolve and measurement writes take clusters alongside the row index.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const clusters = library.clusters(view);
    // ```
    let clusters: Vec<u64> = library.clusters(view);
    // What:     Collect each row's content ID and whether it is fresh for a later relock.
    // Why:      Both the resolve call and the optional lock rebuild need them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const contents: u128[] = []; const fresh: boolean[] = [];
    // ```
    let mut contents: Vec<u128> = Vec::with_capacity(view.len());
    let mut fresh: Vec<bool> = Vec::with_capacity(view.len());
    // What:     Walk every row and queue its name, measurement, and stat records.
    // Why:      The tests vary whether these records stay unsaved or get saved afterwards.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < view.length; index++) { ... }
    // ```
    for index in 0..view.len() {
        // What:     Give this row a unique content ID.
        // Why:      Measurement records are keyed by content ID so rows must differ.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const content = BigInt(firstContent + index + 1);
        // ```
        let content: u128 = (first_content + index + 1) as u128;
        // What:     Queue the name record and look up any measurement for this row.
        // Why:      A resolved row gets its content ID stored so later lookups find its stat record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // library.resolve(view, clusters, index, content);
        // ```
        library
            .resolve(view, &clusters, index, content)
            .expect("resolve row");
        // What:     Queue a final measurement record and its companion stat record.
        // Why:      Lookups then report the row as measured.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // library.putMeasurement(view, clusters, index, content, decision(), 0);
        // ```
        library.put_measurement(view, &clusters, index, content, decision(), 0);
        contents.push(content);
        fresh.push(true);
    }
    // What:     Rebuild the folder lock store when the caller asks.
    // Why:      Time-lock unlocking and lock-share checks need the saved lock records.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (relock) library.relock(view, fresh, contents.map(Some));
    // ```
    if relock {
        let content_options: Vec<Option<u128>> = contents
            .iter()
            .map(|content| return Some(*content))
            .collect();
        library
            .relock(view, &fresh, &content_options)
            .expect("relock folder");
    }
    // What:     Return the content IDs used so callers can refer to the rows.
    // Why:      The one-megabyte test builds its own relock list from these IDs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return contents;
    // ```
    return contents;
}

/// Open a seeded cache,
/// unlock it with a fixed secret,
/// save its records,
/// and drop it.
/// What:
///     `seed_generation` writes saved records for `view` into a fresh library root and relocks it.
/// Why:
///     The cap-change tests need records on disk and a cold chunk cache in the reopened library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function seedGeneration(root: Path, view: Listed[], cap: number, transient: number, secret: Key): void { ... }
/// ```
pub(crate) fn seed_generation(
    root: &Path,
    view: &[Listed],
    cap: usize,
    transient: usize,
    secret: Key,
) {
    // What:     Open the fixture library at its initial cap.
    // Why:      The seeded stores get splits from this cap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const library = Library::open(root, TEST_ID, cap, transient);
    // ```
    let mut library: Library =
        Library::open(root, TEST_ID, cap, transient).expect("seed library opens");
    // What:     Unlock the new generation with the fixed secret.
    // Why:      A fresh store accepts the secret and opens its record stores for writing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // library.unlock(view, Answer::Opened(secret), ...);
    // ```
    let unlocked = library
        .unlock(view, Answer::Opened(secret), &mut |_| return None)
        .expect("seed library unlocks");
    assert_eq!(unlocked.opened, Opened::Keystore);
    // What:     Queue name, measurement, and stat records for every row and relock them.
    // Why:      Reopened caches need saved records and time locks for both lookup and older-generation unlock.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // enqueueRecords(library, view, 0, true);
    // ```
    let _contents: Vec<u128> = enqueue_records(&mut library, view, 0, true);
    // What:     Save the queued records as segments.
    // Why:      A cold reopen has an empty memory cache and reads these records from disk.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // library.save();
    // ```
    library.save().expect("seed library saves");
}

/// Check one open cache stays inside its split budgets and unsaved share.
/// What:
///     `assert_cache_within_split` checks the store budget sum,
///     lock store sizes,
///     actual held bytes,
///     and unsaved bytes against the cache's current split.
/// Why:
///     The brief requires the total never to exceed the cap after each cap change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertCacheWithinSplit(cache: Cache, label: string): void { ... }
/// ```
pub(crate) fn assert_cache_within_split(
    cache: &Cache,
    label: &str,
) {
    // What:     Read the cache's current split and configured store sizes.
    // Why:      The configured budgets and held bytes must both fit the new split.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const split = cache.testSplit(); const [ids, measure] = cache.testStoreCacheBytes();
    // ```
    let split = cache.test_split();
    let (ids_bytes, measure_bytes): (usize, usize) = cache.test_store_cache_bytes();
    // What:     Check both record stores' configured sizes fit the combined chunk budget.
    // Why:      The preload movement stays inside ids share plus measure share plus sort floor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(ids + measure <= split.idsCache + split.measureCache + split.sortFloor).toBe(true);
    // ```
    let chunk_budget: usize = split.ids_cache + split.measure_cache + split.sort_floor;
    assert!(
        ids_bytes + measure_bytes <= chunk_budget,
        "{label}: store budgets {} exceed chunk budget {chunk_budget}",
        ids_bytes + measure_bytes
    );
    // What:     Check neither record store kept a budget larger than the movement rule allows.
    // Why:      A cap change must not leave one store with room from the old cap that the new split cannot pay.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(idsBytes).toBeLessThanOrEqual(split.idsCache + split.sortFloor);
    // expect(measureBytes).toBeLessThanOrEqual(chunkBudget - Math.min(split.idsCache, 64 * 1024));
    // ```
    let fair_ids_budget: usize = split.ids_cache + split.sort_floor;
    assert!(
        ids_bytes <= fair_ids_budget,
        "{label}: ids budget {ids_bytes} exceeds fair ids budget {fair_ids_budget}"
    );
    let max_measure_budget: usize = chunk_budget.saturating_sub(split.ids_cache.min(64 << 10));
    assert!(
        measure_bytes <= max_measure_budget,
        "{label}: measure budget {measure_bytes} exceeds max measure budget {max_measure_budget}"
    );
    // What:     Check every open lock store took the locks share.
    // Why:      Lock stores are part of the cap and must not keep an old cap's room.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const size of cache.testLockCacheBytes()) expect(size).toBe(split.locksCache);
    // ```
    for lock_size in cache.test_lock_cache_bytes() {
        assert_eq!(lock_size, split.locks_cache, "{label}: lock cache size");
    }
    // What:     Check held chunks fit the configured budgets and unsaved records fit their share.
    // Why:      Actual occupancy must stay inside the split, not just the configured limits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(cache.heldBytes() <= ids + measure + split.locksCache).toBe(true);
    // expect(cache.unsavedBytes() <= split.unsaved).toBe(true);
    // ```
    let held: usize = cache.test_held_bytes();
    assert!(
        held <= ids_bytes + measure_bytes + split.locks_cache,
        "{label}: held {held} exceeds configured budgets"
    );
    assert!(
        cache.unsaved_bytes() <= split.unsaved,
        "{label}: unsaved {} exceeds unsaved share {}",
        cache.unsaved_bytes(),
        split.unsaved
    );
}

/// Check every retained generation stays inside the library cap.
/// What:
///     `assert_library_within_cap` checks each generation against its split and sums held plus unsaved
///     bytes across all generations against `cap`.
/// Why:
///     The brief requires the total never to exceed the cap after each change,
/// for both generations too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertLibraryWithinCap(library: Library, cap: number, label: string): void { ... }
/// ```
pub(crate) fn assert_library_within_cap(
    library: &Library,
    cap: usize,
    label: &str,
) {
    // What:     Start a running total over every retained generation.
    // Why:      Two generations' shares together must stay inside the single library cap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let total = 0;
    // ```
    let mut total: usize = 0;
    // What:     Check each generation's split budgets and add its held and unsaved bytes.
    // Why:      A single generation over its split would make the library total over the cap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [, cache] of library.testGenerations()) { assertCacheWithinSplit(cache, label); total += cache.heldBytes() + cache.unsavedBytes(); }
    // ```
    for (_number, cache) in library.test_generations() {
        assert_cache_within_split(cache, label);
        total += cache.test_held_bytes() + cache.unsaved_bytes();
    }
    // What:     Assert the summed held and unsaved bytes do not exceed the library cap.
    // Why:      This is the brief's total-never-above-cap check after a change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(total).toBeLessThanOrEqual(cap);
    // ```
    assert!(total <= cap, "{label}: total {total} exceeds cap {cap}");
}
