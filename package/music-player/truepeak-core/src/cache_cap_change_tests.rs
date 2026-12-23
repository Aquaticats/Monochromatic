//! Tests for changing the memory cap of an open peak-cache library (behind `service`).
//!
//! What:
//! These tests lower and raise the cap with an open page,
//! a filled preload,
//! unsaved records,
//! an older generation,
//! a locked cache,
//! and a one-megabyte cap,
//! checking that the total stays inside the cap after every change.
//! Why:
//! The settings screen can change the memory limit while the app runs;
//! a lower cap must evict at once without losing unsaved records and a higher one must be filled later.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // cache_cap_change.unit.test.ts
//! ```

/// Import the budget helper used to compute expected splits and chosen one-megabyte caps.
/// What:
///     `cache_budget` splits a cap into store shares and converts whole MB choices to bytes.
/// Why:
///     The tests compare each generation's open split with the split of its share of the new cap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as cacheBudget from "./cache_budget.ts";
/// ```
use crate::cache_budget;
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
/// Import the preload outcome type.
/// What:
///     `PreloadOutcome` names all-held, budget-full, more-left, and locked results.
/// Why:
///     The locked-cache test checks preload still reports locked after a cap change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PreloadOutcome } from "./cache_store.ts";
/// ```
use crate::cache_store::PreloadOutcome;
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
///     `CacheIdentity` is the tuple of policy, meter, decoder, and schema identifiers.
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
///     `Ordering` states the memory ordering, relaxed being enough for a unique number.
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
///     `TEST_ID` is one policy, meter, decoder, and schema identity tuple.
/// Why:
///     The tests care about caps and records, not policy identity changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEST_ID = { policyId: 1, meterId: 2, decoderStackId: 3, schemaVersion: 2 };
/// ```
const TEST_ID: CacheIdentity = CacheIdentity {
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
struct ScratchDir(PathBuf);

/// Methods of the disposable scratch directory.
impl ScratchDir {
    /// Create a unique empty fixture directory for `label`.
    /// What:
    ///     `ScratchDir::new` combines the scratch root with the label, process id, and sequence number.
    /// Why:
    ///     Two tests with the same label still get separate folders.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(label: string): ScratchDir { const dir = join(scratchRoot(), `cap-${label}-${pid}-${seq++}`); mkdirSync(dir, { recursive: true }); return new ScratchDir(dir); }
    /// ```
    fn new(label: &str) -> ScratchDir {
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
    fn path(&self) -> &Path {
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

/// Build listing rows in one folder with distinct names, sizes, and timestamps.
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
fn rows(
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
fn decision() -> Decision {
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

/// Enqueue name, measurement, and stat records for every row.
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
fn enqueue_records(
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
        let content_options: Vec<Option<u128>> =
            contents.iter().map(|content| return Some(*content)).collect();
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

/// Open a seeded cache, unlock it with a fixed secret, save its records, and drop it.
/// What:
///     `seed_generation` writes saved records for `view` into a fresh library root and relocks it.
/// Why:
///     The cap-change tests need records on disk and a cold chunk cache in the reopened library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function seedGeneration(root: Path, view: Listed[], cap: number, transient: number, secret: Key): void { ... }
/// ```
fn seed_generation(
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
fn assert_cache_within_split(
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
///     The brief requires the total never to exceed the cap after each change, for both generations too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertLibraryWithinCap(library: Library, cap: number, label: string): void { ... }
/// ```
fn assert_library_within_cap(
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

/// Lowering then raising the cap with an open page evicts, keeps the page working, and refills.
/// What:
///     `lowering_then_raising_the_cap_with_an_open_page_evicts_and_refills` opens a page,
///     lowers the cap below the page's room,
///     reads the page again,
///     raises the cap,
///     preloads all records,
///     and checks the page lookup afterwards reads no file.
/// Why:
///     An open page must stay usable across a lower cap, and a higher cap must fill on preload.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// lib.lookupPage(page); lib.setCap(low, transientLow); lib.lookupPage(page); lib.setCap(old, transientOld);
/// expect(lib.preload()).toBe("allHeld"); expect(lib.storeReads()).toBe(beforeLookup);
/// ```
#[test]
fn lowering_then_raising_the_cap_with_an_open_page_evicts_and_refills() {
    // What:     Create the fixture directory and listing rows for a saved library.
    // Why:      The test needs records on disk and an open page in memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratch = new ScratchDir("open-page"); const view = rows("Album", 2000, 0);
    // ```
    let scratch = ScratchDir::new("open-page");
    let view: Vec<Listed> = rows("Album", 2000, 0);
    // What:     Choose the old and lowered caps and their transient budgets.
    // Why:      The lower cap is small enough to evict part of the open page's chunks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const capOld = 512 << 10; const transientOld = 1 << 20; const capLow = 64 << 10; const transientLow = 16 << 10;
    // ```
    let cap_old: usize = 512 << 10;
    let transient_old: usize = 1 << 20;
    let cap_low: usize = 64 << 10;
    let transient_low: usize = 16 << 10;
    // What:     Seed the cache with saved records, then reopen it with a cold memory cache.
    // Why:      A cold reopen starts with no cached chunks so the open page is what fills them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // seedGeneration(scratch.path(), view, capOld, transientOld, secret);
    // const lib = Library::open(scratch.path(), TEST_ID, capOld, transientOld);
    // ```
    let secret: Key = [0x11_u8; 32];
    seed_generation(scratch.path(), &view, cap_old, transient_old, secret);
    let mut library: Library =
        Library::open(scratch.path(), TEST_ID, cap_old, transient_old).expect("library reopens");
    // What:     Unlock the reopened generation with the same fixed secret.
    // Why:      The existing check file accepts the secret and opens the record stores empty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(library.unlock(view, Answer::Opened(secret), ...).opened).toBe(Opened.Keystore);
    // ```
    let reopened = library
        .unlock(&view, Answer::Opened(secret), &mut |_| return None)
        .expect("library unlocks");
    assert_eq!(reopened.opened, Opened::TimeLock);
    // What:     Look up a page of rows to open its chunks in memory.
    // Why:      These cached chunks are the open page the cap change must handle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const page = view.slice(0, 300); const [found] = library.lookupPage(page);
    // ```
    let page: &[Listed] = &view[..300];
    let (found_open, _open_clusters): (Vec<Option<crate::cache_flow::Track>>, Vec<u64>) =
        library.lookup_page(page).expect("open page lookup");
    assert!(
        found_open
            .iter()
            .all(|item| return item.is_some_and(|track| return track.measured.is_some())),
        "open page rows resolve before the change"
    );
    assert!(library.cache().test_held_bytes() > 0, "open page cached chunks");
    assert_library_within_cap(&library, cap_old, "after open page");
    // What:     Lower the cap and its transient budget while the library stays open.
    // Why:      A lower cap must evict at once to get the resident total back under the new cap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // library.setCap(capLow, transientLow);
    // ```
    library.set_cap(cap_low, transient_low).expect("lower cap");
    assert_eq!(library.test_cap(), cap_low);
    assert_library_within_cap(&library, cap_low, "after lowering with open page");
    // What:     Look up the same page under the lowered cap.
    // Why:      Page reads still work after eviction; the rows are read again from disk if needed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [foundLow] = library.lookupPage(page); expect(foundLow.every((row) => row?.measured)).toBe(true);
    // ```
    let (found_low, _low_clusters): (Vec<Option<crate::cache_flow::Track>>, Vec<u64>) =
        library.lookup_page(page).expect("page lookup under lower cap");
    assert!(
        found_low
            .iter()
            .all(|item| return item.is_some_and(|track| return track.measured.is_some())),
        "open page rows resolve under the lower cap"
    );
    // What:     Capture the resident bytes then raise the cap back to its old value.
    // Why:      Raising the cap must evict nothing, so the held bytes stay exactly the same.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const heldLow = library.cache().heldBytes(); library.setCap(capOld, transientOld);
    // expect(library.cache().heldBytes()).toBe(heldLow);
    // ```
    let held_low: usize = library.cache().test_held_bytes();
    library.set_cap(cap_old, transient_old).expect("raise cap");
    assert_eq!(
        library.cache().test_held_bytes(),
        held_low,
        "raising the cap evicts nothing"
    );
    assert_eq!(
        library.cache().test_store_transient_bytes(),
        (transient_old, transient_old),
        "raising the cap updates both store transient budgets"
    );
    // What:     Preload slices until every size+time record is held.
    // Why:      The higher cap's new room is filled only by these preload calls.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let outcome = library.preload(); while (outcome === "moreLeft") outcome = library.preload();
    // expect(outcome).toBe("allHeld");
    // ```
    let mut outcome = library.preload().expect("first preload after raise");
    let mut slices: usize = 1;
    while outcome == PreloadOutcome::MoreLeft {
        outcome = library.preload().expect("next preload slice");
        slices += 1;
        assert!(slices < 1000, "preload reached an end");
    }
    assert_eq!(outcome, PreloadOutcome::AllHeld);
    assert!(
        library.cache().test_held_bytes() > held_low,
        "preload filled room the raised cap added"
    );
    assert_library_within_cap(&library, cap_old, "after preload under raised cap");
    // What:     Look up the open page again and compare store reads before and after.
    // Why:      Preloaded records must answer without touching a file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const before = library.storeReads(); library.lookupPage(page); expect(library.storeReads()).toEqual(before);
    // ```
    let reads_before: (u64, u64, u64) = library.store_reads();
    let (found_after, _after_clusters): (Vec<Option<crate::cache_flow::Track>>, Vec<u64>) =
        library.lookup_page(page).expect("page lookup after preload");
    assert!(
        found_after
            .iter()
            .all(|item| return item.is_some_and(|track| return track.measured.is_some())),
        "open page rows resolve after preload"
    );
    assert_eq!(
        library.store_reads(),
        reads_before,
        "a lookup after preload reads no file"
    );
}

/// Lowering the cap with a filled preload evicts and a raised cap waits for preload to refill.
/// What:
///     `lowering_and_raising_the_cap_with_a_filled_preload_evicts_then_refills` fills the cache to its budget,
///     lowers the cap,
///     raises it to one megabyte,
///     and checks no raise eviction and that preload grows the cache to all held.
/// Why:
///     The brief requires a lower cap to evict at once and a higher one to be filled by later preload calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fill(); const held = heldBytes(); setCap(low); expect(heldBytes() <= low); setCap(high);
/// expect(heldBytes()).toBe(lowHeld); preloadAll(); expect(heldBytes() > lowHeld);
/// ```
#[test]
fn lowering_and_raising_the_cap_with_a_filled_preload_evicts_then_refills() {
    // What:     Create many saved rows and fill the reloaded cache to its old preload budget.
    // Why:      A filled preload gives visible resident bytes to evict and later refill.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratch = new ScratchDir("filled-preload"); const view = rows("Album", 6000, 0);
    // ```
    let scratch = ScratchDir::new("filled-preload");
    let view: Vec<Listed> = rows("Album", 6000, 0);
    // What:     Pick the old, lowered, and raised caps and their transient budgets.
    // Why:      The old cap fills partially, the lower cap evicts, and the one-MB cap fits every record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const capOld = 256 << 10; const capLow = 64 << 10; const capHigh = 1 << 20;
    // ```
    let cap_old: usize = 256 << 10;
    let transient_old: usize = 64 << 10;
    let cap_low: usize = 64 << 10;
    let transient_low: usize = 16 << 10;
    let cap_high: usize = 1 << 20;
    let transient_high: usize = 256 << 10;
    // What:     Seed and reopen the cache with a cold memory cache.
    // Why:      Preload then reads the saved size+time records into the budget as far as it fits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // seedGeneration(scratch.path(), view, capOld, transientOld, [0x12; 32]); const library = reopen(...);
    // ```
    let secret: Key = [0x12_u8; 32];
    seed_generation(scratch.path(), &view, cap_old, transient_old, secret);
    let mut library: Library =
        Library::open(scratch.path(), TEST_ID, cap_old, transient_old).expect("library reopens");
    let reopened = library
        .unlock(&view, Answer::Opened(secret), &mut |_| return None)
        .expect("library unlocks");
    assert_eq!(reopened.opened, Opened::TimeLock);
    // What:     Preload slices until the old budget is full.
    // Why:      The filled preload must hold as many records as fit and stop at the budget.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let outcome = library.preload(); while (outcome === "moreLeft") outcome = library.preload();
    // expect(outcome).toBe("budgetFull");
    // ```
    let mut fill_outcome = library.preload().expect("first preload");
    let mut fill_slices: usize = 1;
    while fill_outcome == PreloadOutcome::MoreLeft {
        fill_outcome = library.preload().expect("next preload slice");
        fill_slices += 1;
        assert!(fill_slices < 1000, "preload reaches its budget");
    }
    assert_eq!(fill_outcome, PreloadOutcome::BudgetFull);
    let held_filled: usize = library.cache().test_held_bytes();
    assert!(held_filled > 0, "preload held chunks");
    assert_library_within_cap(&library, cap_old, "after filling preload");
    // What:     Lower the cap while the preload is full.
    // Why:      Oldest-used chunks must leave at once until the new cap holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // library.setCap(capLow, transientLow); expect(heldBytes()).toBeLessThanOrEqual(capLow);
    // ```
    library.set_cap(cap_low, transient_low).expect("lower cap");
    let held_low: usize = library.cache().test_held_bytes();
    assert!(held_low <= cap_low && held_low < held_filled, "lower cap evicted chunks");
    assert_library_within_cap(&library, cap_low, "after lowering filled preload");
    // What:     Raise the cap to one megabyte and check nothing was evicted.
    // Why:      A higher cap evicts nothing and only makes room for later preload calls.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // library.setCap(capHigh, transientHigh); expect(heldBytes()).toBe(heldLow);
    // ```
    library.set_cap(cap_high, transient_high).expect("raise cap");
    assert_eq!(
        library.cache().test_held_bytes(),
        held_low,
        "raising the cap evicts nothing"
    );
    // What:     Preload until every record is held under the raised cap.
    // Why:      The next preload calls must fill the room the higher cap added.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let outcome = library.preload(); while (outcome === "moreLeft") outcome = library.preload();
    // expect(outcome).toBe("allHeld"); expect(heldBytes() > heldLow).toBe(true);
    // ```
    let mut raise_outcome = library.preload().expect("first preload after raise");
    let mut raise_slices: usize = 1;
    while raise_outcome == PreloadOutcome::MoreLeft {
        raise_outcome = library.preload().expect("next preload slice after raise");
        raise_slices += 1;
        assert!(raise_slices < 1000, "preload finishes under raised cap");
    }
    assert_eq!(raise_outcome, PreloadOutcome::AllHeld);
    assert!(
        library.cache().test_held_bytes() > held_low,
        "preload filled the raised cap's room"
    );
    assert_library_within_cap(&library, cap_high, "after refilling preload");
}

/// Lowering the cap saves unsaved records that exceed their new share.
/// What:
///     `lowering_the_cap_saves_unsaved_records_over_their_new_share` queues records without saving,
///     lowers the cap below their new unsaved share,
///     and checks they were saved and resolve from a fresh reopen.
/// Why:
///     A lower cap must not lose unsaved records; it saves them when they no longer fit the new share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// enqueue(120 rows); expect(unsavedBytes() > split(low).unsaved).toBe(true);
/// setCap(low); expect(unsavedBytes()).toBe(0); reopen(); expect(lookup(rows)).toBeMeasured();
/// ```
#[test]
fn lowering_the_cap_saves_unsaved_records_over_their_new_share() {
    // What:     Create listing rows and open a fresh library at a larger cap.
    // Why:      The queued records start under an old unsaved share and must be saved by the lower one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratch = new ScratchDir("unsaved"); const view = rows("Album", 120, 0);
    // ```
    let scratch = ScratchDir::new("unsaved");
    let view: Vec<Listed> = rows("Album", 120, 0);
    // What:     Pick the old and lowered caps and their transient budgets.
    // Why:      The lowered unsaved share is much smaller than the queued record bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const capOld = 512 << 10; const capLow = 64 << 10;
    // ```
    let cap_old: usize = 512 << 10;
    let transient_old: usize = 1 << 20;
    let cap_low: usize = 64 << 10;
    let transient_low: usize = 16 << 10;
    // What:     Open and unlock a fresh library and queue rows without saving them.
    // Why:      The queued bytes must stay in memory until the cap change decides to save them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const library = Library::open(scratch.path(), TEST_ID, capOld, transientOld);
    // library.unlock(view, Answer::Opened(secret), ...); enqueueRecords(library, view, 0, false);
    // ```
    let secret: Key = [0x13_u8; 32];
    let mut library: Library =
        Library::open(scratch.path(), TEST_ID, cap_old, transient_old).expect("library opens");
    let unlocked = library
        .unlock(&view, Answer::Opened(secret), &mut |_| return None)
        .expect("library unlocks");
    assert_eq!(unlocked.opened, Opened::Keystore);
    let _contents: Vec<u128> = enqueue_records(&mut library, &view, 0, false);
    // What:     Check the queued records exceed the lower cap's unsaved share but fit the old one.
    // Why:      This proves the lower cap's new share triggers the save.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(library.cache().unsavedBytes()).toBeGreaterThan(cacheBudget.split(capLow).unsaved);
    // expect(library.cache().unsavedBytes()).toBeLessThanOrEqual(cacheBudget.split(capOld).unsaved);
    // ```
    let unsaved_before: usize = library.cache().unsaved_bytes();
    assert!(
        unsaved_before > cache_budget::split(cap_low).unsaved,
        "queued records exceed the lowered unsaved share"
    );
    assert!(
        unsaved_before <= cache_budget::split(cap_old).unsaved,
        "queued records fit the old unsaved share"
    );
    // What:     Raise the cap first and check the queued records stay untouched in memory.
    // Why:      A higher cap evicts nothing and must not drop unsaved records either.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const capHigh = 1 << 20; const transientHigh = 256 << 10;
    // library.setCap(capHigh, transientHigh); expect(library.cache().unsavedBytes()).toBe(unsavedBefore);
    // ```
    let cap_high: usize = 1 << 20;
    let transient_high: usize = 256 << 10;
    library
        .set_cap(cap_high, transient_high)
        .expect("raise cap with unsaved records");
    assert_eq!(
        library.cache().unsaved_bytes(),
        unsaved_before,
        "raising the cap keeps unsaved records queued"
    );
    assert_library_within_cap(&library, cap_high, "after raise with unsaved records");
    // What:     Lower the cap and check the unsaved queue was flushed to disk.
    // Why:      Saving keeps the records instead of dropping them when their share shrinks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // library.setCap(capLow, transientLow); expect(library.cache().unsavedBytes()).toBe(0);
    // ```
    library.set_cap(cap_low, transient_low).expect("lower cap saves unsaved records");
    assert_eq!(
        library.cache().unsaved_bytes(),
        0,
        "unsaved records were saved by the lower cap"
    );
    assert_library_within_cap(&library, cap_low, "after saving unsaved records");
    // What:     Drop the library and reopen it to verify the saved records resolve.
    // Why:      A reopen reads records from disk only, proving they were not lost.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // drop(library); const reopened = Library::open(...); reopened.unlock(...); const [found] = reopened.lookupPage(view);
    // ```
    drop(library);
    let mut reopened: Library =
        Library::open(scratch.path(), TEST_ID, cap_low, transient_low).expect("library reopens");
    let unlock_reopened = reopened
        .unlock(&view, Answer::Opened(secret), &mut |_| return None)
        .expect("reopened library unlocks");
    assert_eq!(unlock_reopened.opened, Opened::Keystore);
    let (found_saved, _saved_clusters): (Vec<Option<crate::cache_flow::Track>>, Vec<u64>) =
        reopened.lookup_page(&view).expect("lookup saved records");
    assert!(
        found_saved
            .iter()
            .all(|item| return item.is_some_and(|track| return track.measured.is_some())),
        "saved records resolve after reopen"
    );
}

/// Lowering and raising the cap updates both generations with their existing shares.
/// What:
///     `lowering_and_raising_the_cap_updates_an_older_generation_share` creates two open generations,
///     opens a page in the older one,
///     lowers the cap,
///     checks both generation splits and budgets,
///     then raises the cap and checks the older generation evicted nothing.
/// Why:
///     The library splits a cap seven eighths to the current generation and one eighth to the older one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// twoGenerationsOpen(); lookupInOlder(); setCap(low); expect(olderSplit).toEqual(split(low / 8));
/// const held = older.heldBytes(); setCap(old); expect(older.heldBytes()).toBe(held);
/// ```
#[test]
fn lowering_and_raising_the_cap_updates_an_older_generation_share() {
    // What:     Create two folders and choose the old and lowered library caps.
    // Why:      The older generation holds one eighth of the cap and must take its new share.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratch = new ScratchDir("older-gen"); const viewA = rows("Album A", 200, 0); const viewB = rows("Album B", 80, 5000);
    // const capOld = 512 << 10; const capLow = 64 << 10;
    // ```
    let scratch = ScratchDir::new("older-gen");
    let view_a: Vec<Listed> = rows("Album A", 200, 0);
    let view_b: Vec<Listed> = rows("Album B", 80, 5000);
    let cap_old: usize = 512 << 10;
    let transient_old: usize = 1 << 20;
    let cap_low: usize = 64 << 10;
    let transient_low: usize = 16 << 10;
    // What:     Seed generation one with folder A and a fixed secret.
    // Why:      It later becomes the older generation holding one eighth of the cap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // seedGeneration(scratch.path(), viewA, capOld, transientOld, [0x14; 32]);
    // ```
    seed_generation(scratch.path(), &view_a, cap_old, transient_old, [0x14_u8; 32]);
    // What:     Open a second library and unlock folder B with an unreachable keystore.
    // Why:      A never-seen folder starts generation two beside generation one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lib2 = Library::open(...); const u2 = lib2.unlock(viewB, Answer::Unreachable, ...);
    // expect(u2.opened).toBe(Opened.New); expect(lib2.generations()).toBe(2);
    // ```
    {
        let mut second: Library =
            Library::open(scratch.path(), TEST_ID, cap_old, transient_old).expect("second library opens");
        let unlocked_second = second
            .unlock(&view_b, Answer::Unreachable, &mut |_| return None)
            .expect("second library unlocks");
        assert_eq!(unlocked_second.opened, Opened::New);
        assert_eq!(second.generations(), 2);
        // What:     Queue and save folder B's records and lock store in generation two.
        // Why:      A later reopen opens generation two first through its folder time lock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // enqueueRecords(second, viewB, 1000, true); second.save();
        // ```
        let _contents_b: Vec<u128> = enqueue_records(&mut second, &view_b, 1000, true);
        second.save().expect("second library saves");
    }
    // What:     Reopen the library and open both generations through their time locks.
    // Why:      Both generations must be open so the cap change reaches their stores.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const library = Library::open(...); library.unlock(viewB, Unreachable); const ua = library.unlock(viewA, Unreachable);
    // expect(ua.previousOpen).toBe(true);
    // ```
    let mut library: Library =
        Library::open(scratch.path(), TEST_ID, cap_old, transient_old).expect("library reopens");
    let unlocked_b = library
        .unlock(&view_b, Answer::Unreachable, &mut |_| return None)
        .expect("generation two unlocks");
    assert_eq!(unlocked_b.opened, Opened::TimeLock);
    let unlocked_a = library
        .unlock(&view_a, Answer::Unreachable, &mut |_| return None)
        .expect("generation one unlocks");
    assert!(unlocked_a.previous_open, "older generation opened");
    assert_eq!(library.generations(), 2);
    // What:     Open a page in the older generation through folder A's fall-through lookup.
    // Why:      This fills some older-generation chunks so lowering can be seen to resize its stores.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pageA = viewA.slice(0, 150); const [foundA] = library.lookupPage(pageA); expect(foundA.every(measured)).toBe(true);
    // ```
    let page_a: &[Listed] = &view_a[..150];
    let (found_a, _clusters_a): (Vec<Option<crate::cache_flow::Track>>, Vec<u64>) =
        library.lookup_page(page_a).expect("older generation page lookup");
    assert!(
        found_a
            .iter()
            .all(|item| return item.is_some_and(|track| return track.measured.is_some())),
        "older generation rows resolve"
    );
    let older_held_before: usize = library.test_generations()[1].1.test_held_bytes();
    assert!(older_held_before > 0, "older generation cached page chunks");
    assert_library_within_cap(&library, cap_old, "before lowering two generations");
    // What:     Lower the library cap while both generations stay open.
    // Why:      Both generations must take their split of the new cap immediately.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // library.setCap(capLow, transientLow);
    // ```
    library.set_cap(cap_low, transient_low).expect("lower cap on two generations");
    let previous_low: usize = cap_low / 8;
    let current_low: usize = cap_low - previous_low;
    // What:     Check each generation got its own split of the lowered cap and its transient budget.
    // Why:      A cap change must never leave the older generation with its old room.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(gens[0].split).toEqual(split(currentLow)); expect(gens[1].split).toEqual(split(previousLow));
    // expect(gens[1].storeTransientBytes()).toEqual([transientLow, transientLow]);
    // ```
    let generations = library.test_generations();
    assert_eq!(generations[0].1.test_split(), cache_budget::split(current_low));
    assert_eq!(generations[1].1.test_split(), cache_budget::split(previous_low));
    assert_eq!(
        generations[0].1.test_store_transient_bytes(),
        (transient_low, transient_low)
    );
    assert_eq!(
        generations[1].1.test_store_transient_bytes(),
        (transient_low, transient_low)
    );
    assert_library_within_cap(&library, cap_low, "after lowering two generations");
    // What:     Look up folder A again through the older generation under the lower cap.
    // Why:      Falling through to the older generation still works after its stores were resized.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [foundLow] = library.lookupPage(pageA); expect(foundLow.every((row) => row?.measured)).toBe(true);
    // ```
    let (found_a_low, _clusters_a_low): (Vec<Option<crate::cache_flow::Track>>, Vec<u64>) =
        library
            .lookup_page(page_a)
            .expect("older generation lookup under lower cap");
    assert!(
        found_a_low
            .iter()
            .all(|item| return item.is_some_and(|track| return track.measured.is_some())),
        "older generation rows resolve under the lower cap"
    );
    // What:     Capture the older generation's held bytes and raise the cap back.
    // Why:      Raising must evict nothing from either generation while restoring both splits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const olderHeld = library.testGenerations()[1][1].heldBytes(); library.setCap(capOld, transientOld);
    // expect(library.testGenerations()[1][1].heldBytes()).toBe(olderHeld);
    // ```
    let older_held_low: usize = library.test_generations()[1].1.test_held_bytes();
    library.set_cap(cap_old, transient_old).expect("raise cap on two generations");
    assert_eq!(
        library.test_generations()[1].1.test_held_bytes(),
        older_held_low,
        "raising the cap evicts nothing from the older generation"
    );
    let generations_up = library.test_generations();
    assert_eq!(
        generations_up[1].1.test_split(),
        cache_budget::split(cap_old / 8)
    );
    assert_library_within_cap(&library, cap_old, "after raising two generations");
}

/// A cap change on a locked cache is kept for the stores unlocked later.
/// What:
///     `cap_change_on_a_locked_cache_keeps_the_new_cap_for_unlock` changes caps before unlock,
///     checks preload still reports locked,
///     then unlocks and checks the stores opened with the last cap and transient budget.
/// Why:
///     The cache can be locked while the settings screen changes the memory limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lib = Library::open(...); lib.setCap(low); lib.setCap(high);
/// expect(lib.preload()).toBe("locked"); lib.unlock(...); expect(lib.cache().split).toEqual(split(high));
/// ```
#[test]
fn cap_change_on_a_locked_cache_keeps_the_new_cap_for_unlock() {
    // What:     Create a fixture directory, listing rows, and a locked library.
    // Why:      No secret is supplied yet, so the generation has no open record stores.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratch = new ScratchDir("locked"); const view = rows("Album", 100, 0);
    // const lib = Library::open(scratch.path(), TEST_ID, 1 << 20, 256 << 10);
    // ```
    let scratch = ScratchDir::new("locked");
    let view: Vec<Listed> = rows("Album", 100, 0);
    let mut library: Library = Library::open(scratch.path(), TEST_ID, 1 << 20, 256 << 10)
        .expect("locked library opens");
    // What:     Check preload reports locked before any cap change.
    // Why:      This is the locked-cache baseline the change must preserve.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(library.preload()).toBe("locked");
    // ```
    assert_eq!(
        library.preload().expect("locked preload"),
        PreloadOutcome::Locked
    );
    // What:     Lower and then raise the cap while the cache stays locked.
    // Why:      The last cap and its transient budget must be kept for the later unlock.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // library.setCap(256 << 10, 64 << 10); library.setCap(1 << 20, 4 << 20);
    // ```
    let cap_low: usize = 256 << 10;
    let transient_low: usize = 64 << 10;
    let cap_high: usize = 1 << 20;
    let transient_high: usize = 4 << 20;
    library.set_cap(cap_low, transient_low).expect("lower locked cap");
    assert_eq!(library.test_cap(), cap_low);
    assert_eq!(library.cache().test_split(), cache_budget::split(cap_low));
    assert_eq!(library.cache().test_store_cache_bytes(), (0, 0));
    assert_eq!(library.cache().test_store_transient_bytes(), (0, 0));
    library.set_cap(cap_high, transient_high).expect("raise locked cap");
    assert_eq!(library.test_cap(), cap_high);
    assert_eq!(library.cache().test_split(), cache_budget::split(cap_high));
    // What:     Check preload still reports locked and no bytes are held.
    // Why:      A locked cache has no stores to fill after the cap changes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(library.preload()).toBe("locked"); expect(library.cache().heldBytes()).toBe(0);
    // ```
    assert_eq!(
        library.preload().expect("preload still locked"),
        PreloadOutcome::Locked
    );
    assert_eq!(library.cache().test_held_bytes(), 0);
    // What:     Unlock the library now and check the opened stores use the kept cap.
    // Why:      The stores must open with the last cap's split and transient budget.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unlocked = library.unlock(view, Answer::Opened(secret), ...); expect(unlocked.opened).toBe(Opened.Keystore);
    // expect(library.cache().split).toEqual(split(capHigh)); expect(library.cache().storeTransientBytes()).toEqual([transientHigh, transientHigh]);
    // ```
    let unlocked = library
        .unlock(&view, Answer::Opened([0x15_u8; 32]), &mut |_| return None)
        .expect("locked library unlocks");
    assert_eq!(unlocked.opened, Opened::Keystore);
    assert_eq!(
        library.cache().test_split(),
        cache_budget::split(cap_high)
    );
    let (ids_bytes, measure_bytes): (usize, usize) = library.cache().test_store_cache_bytes();
    assert!(ids_bytes > 0 && measure_bytes > 0, "stores opened with budgets");
    assert_eq!(
        library.cache().test_store_transient_bytes(),
        (transient_high, transient_high)
    );
    assert_library_within_cap(&library, cap_high, "after unlocking with kept cap");
}

/// A one-megabyte cap supports page reads, lookups, saves, merges, and preload.
/// What:
///     `one_megabyte_cap_supports_page_reads_lookups_saves_merges_and_preload` saves ten batches into a
///     one-MB library so a merge runs,
///     relocks it,
///     reads a page,
///     preloads all records in small slices,
///     and checks a later lookup reads no file.
/// Why:
///     One MB is the smallest size a person may choose and every cache operation must still work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cap = chosenCap(1); open(); for (10 batches) { enqueue(); save(); } relock();
/// lookupPage(page); preloadUntilAllHeld(); expect(lookupReads).toBe(0);
/// ```
#[test]
fn one_megabyte_cap_supports_page_reads_lookups_saves_merges_and_preload() {
    // What:     Take the one-MB chosen cap and its corresponding transient budget.
    // Why:      The test uses the same value the settings screen produces for one MB.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cap = cacheBudget.chosenCap(1); const transient = cap / 4;
    // ```
    let cap: usize = cache_budget::chosen_cap(1);
    assert_eq!(cap, 1 << 20);
    let transient: usize = cap / 4;
    // What:     Create a fixture directory and rows to save across several batches.
    // Why:      Ten saves trigger the store's tier merge while staying easily inside one MB.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratch = new ScratchDir("one-megabyte"); const view = rows("Album", 300, 0);
    // ```
    let scratch = ScratchDir::new("one-megabyte");
    let view: Vec<Listed> = rows("Album", 300, 0);
    // What:     Open and unlock a fresh library at the one-MB cap.
    // Why:      Every later operation runs against this smallest allowed cap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const library = Library::open(scratch.path(), TEST_ID, cap, transient);
    // library.unlock(view, Answer::Opened(secret), ...);
    // ```
    let mut library: Library = Library::open(scratch.path(), TEST_ID, cap, transient)
        .expect("one-megabyte library opens");
    let unlocked = library
        .unlock(&view, Answer::Opened([0x16_u8; 32]), &mut |_| return None)
        .expect("one-megabyte library unlocks");
    assert_eq!(unlocked.opened, Opened::Keystore);
    // What:     Compute page clusters for the whole listing once.
    // Why:      Every batch resolves and writes measurements against the same clusters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const clusters = library.clusters(view);
    // ```
    let clusters: Vec<u64> = library.clusters(&view);
    // What:     Save ten batches of thirty rows each.
    // Why:      Repeated saves exercise segment writing and trigger a tier merge inside one MB.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let batch = 0; batch < 10; batch++) { for (30 rows) resolve/putMeasurement; library.save(); }
    // ```
    let batch_rows: usize = 30;
    for batch in 0..10_usize {
        let start: usize = batch * batch_rows;
        for index in start..start + batch_rows {
            let content: u128 = (index + 1) as u128;
            library
                .resolve(&view, &clusters, index, content)
                .expect("resolve row in batch");
            library.put_measurement(&view, &clusters, index, content, decision(), 0);
        }
        library.save().expect("save batch");
        assert_library_within_cap(&library, cap, "after save batch at one MB");
    }
    // What:     Check the saves merged segments below the ten separate saves.
    // Why:      The one-MB test must exercise the merge path, not only segment appends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(library.cache().measureSegments()).toBeLessThan(10);
    // ```
    assert!(
        library.cache().test_measure_segments() < 10,
        "saves merged segments under one MB"
    );
    // What:     Relock the folder so its lock store is opened under the one-MB split.
    // Why:      Relocking covers the lock store path and its locks-share budget at one MB.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const contents = view.map((_, index) => BigInt(index + 1)); library.relock(view, view.map(() => true), contents.map(Some));
    // ```
    let contents: Vec<Option<u128>> = (0..view.len())
        .map(|index| return Some((index + 1) as u128))
        .collect();
    let fresh: Vec<bool> = vec![true; view.len()];
    library.relock(&view, &fresh, &contents).expect("relock at one MB");
    // What:     Set a small read size so page reads and preload use several bounded slices.
    // Why:      This exercises slice handling under the smallest cap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // library.setReadSize(4 << 10);
    // ```
    library.set_read_size(4 << 10);
    // What:     Look up a page of rows at the one-MB cap.
    // Why:      Page reads and lookups must resolve measured rows at one MB.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const page = view.slice(0, 40); const [found] = library.lookupPage(page);
    // expect(found.every((row) => row?.measured)).toBe(true);
    // ```
    let page: &[Listed] = &view[..40];
    let (found_page, _page_clusters): (Vec<Option<crate::cache_flow::Track>>, Vec<u64>) =
        library.lookup_page(page).expect("page lookup at one MB");
    assert!(
        found_page
            .iter()
            .all(|item| return item.is_some_and(|track| return track.measured.is_some())),
        "page rows resolve at one MB"
    );
    // What:     Preload slices until every size+time record is held.
    // Why:      At one MB all 300 records still fit and preload must reach all-held.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let outcome = library.preload(); while (outcome === "moreLeft") outcome = library.preload();
    // expect(outcome).toBe("allHeld");
    // ```
    let mut outcome = library.preload().expect("first preload at one MB");
    let mut preload_calls: usize = 1;
    while outcome == PreloadOutcome::MoreLeft {
        outcome = library.preload().expect("next preload slice at one MB");
        preload_calls += 1;
        assert!(preload_calls < 10_000, "preload finishes at one MB");
    }
    assert_eq!(outcome, PreloadOutcome::AllHeld);
    assert_library_within_cap(&library, cap, "after preload at one MB");
    // What:     Look up every saved row again with the saved clusters and check preload left records cached.
    // Why:      The preloaded records must answer without any store read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const before = library.storeReads(); const after = library.lookup(view, clusters);
    // expect(after.every((row) => row?.measured)).toBe(true); expect(library.storeReads()).toEqual(before);
    // ```
    let reads_before: (u64, u64, u64) = library.store_reads();
    let found_after: Vec<Option<crate::cache_flow::Track>> = library
        .lookup(&view, &clusters)
        .expect("lookup after preload at one MB");
    assert!(
        found_after
            .iter()
            .all(|item| return item.is_some_and(|track| return track.measured.is_some())),
        "saved rows resolve after preload at one MB"
    );
    assert_eq!(
        library.store_reads(),
        reads_before,
        "preloaded records read no file at one MB"
    );
}
