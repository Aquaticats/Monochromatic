//! Cap-change tests for an open page and a filled preload (behind `service`).
//!
//! What:
//! These tests lower and raise an open library's cap while a page is open and while the preload is full.
//! Why:
//! A lower cap must evict at once without breaking page reads and a higher one must be filled by preload.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // cache_cap_change_open_page_preload.unit.test.ts
//! ```

/// Import the budget helper used for expected caps.
/// What:
///     `cache_budget` splits caps and converts whole MB choices.
/// Why:
///     The preload test raises to a one-megabyte cap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as cacheBudget from "./cache_budget.ts";
/// ```
use crate::cache_budget;
/// Import the shared cap-change test fixtures and checkers.
/// What:
///     `ScratchDir` owns a disposable folder,
///     `rows` and `seed_generation` build saved rows,
///     and `assert_library_within_cap` checks the cap total.
/// Why:
///     These tests share the on-disk fixture path with the other cap-change tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ScratchDir, TEST_ID, rows, seed_generation, assertLibraryWithinCap } from "./cache_cap_change_test_support.ts";
/// ```
use crate::cache_cap_change_test_support::{
    ScratchDir,
    TEST_ID,
    assert_library_within_cap,
    rows,
    seed_generation,
};
/// Import the secret key type used by the seeded caches.
/// What:
///     `Key` is the 32-byte library secret the check file accepts.
/// Why:
///     Reopening a seeded cache with the same secret opens its existing stores.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Key = Uint8Array; // 32 bytes
/// ```
use crate::cache_derive::Key;
/// Import the listing row and unlock-result types.
/// What:
///     `Listed` describes one audio file's listing row;
///     `Opened` tells how the library secret was recovered.
/// Why:
///     The tests build synthetic rows and check the unlock path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Listed, Opened } from "./cache_flow.ts";
/// ```
use crate::cache_flow::{
    Listed,
    Opened,
};
/// Import the library and keystore answer types under test.
/// What:
///     `Library` is the multi-generation cache root;
///     `Answer` is the platform keystore answer.
/// Why:
///     The tests change the cap on an open library.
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
///     The tests loop preload until all-held and check budget-full.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PreloadOutcome } from "./cache_store.ts";
/// ```
use crate::cache_store::PreloadOutcome;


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

/// Lowering the cap also shrinks an `ids` cache that holds more than its new fair share.
/// What:
///     `lowering_the_cap_reduces_an_open_ids_cache_share_too` saves name-only rows,
///     caches their `ids` chunks through small lookups,
///     lowers the cap below the cached `ids` room,
///     and checks the `ids` budget and held chunks shrank into the new split.
/// Why:
///     The preload movement and a cap change must not leave the `ids` store with room from the old cap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// cacheNamesOnlyRows(); fillIdsCache(); const held = heldBytes(); setCap(low);
/// expect(idsBudget).toBeLessThanOrEqual(split(low).idsCache + split(low).sortFloor);
/// ```
#[test]
fn lowering_the_cap_reduces_an_open_ids_cache_share_too() {
    // What:     Create rows and open a fresh library at the larger cap.
    // Why:      These rows keep Name records in the ids store and no Stat records.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratch = new ScratchDir("ids-share"); const view = rows("Ids Album", 500, 0);
    // ```
    let scratch = ScratchDir::new("ids-share");
    let view: Vec<Listed> = rows("Ids Album", 500, 0);
    let cap_old: usize = 512 << 10;
    let transient_old: usize = 1 << 20;
    let cap_low: usize = 32 << 10;
    let transient_low: usize = 8 << 10;
    let secret: Key = [0x17_u8; 32];
    // What:     Open and unlock the library, then save Name records for every row.
    // Why:      Only the ids store gets records, so its chunks are the ones held and resized.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const library = Library::open(...); library.unlock(view, Answer::Opened(secret), ...);
    // for (const [index, row] of view.entries()) library.resolve(view, clusters, index, index + 1); library.save();
    // ```
    let mut library: Library =
        Library::open(scratch.path(), TEST_ID, cap_old, transient_old).expect("ids library opens");
    let unlocked = library
        .unlock(&view, Answer::Opened(secret), &mut |_| return None)
        .expect("ids library unlocks");
    assert_eq!(unlocked.opened, Opened::Keystore);
    let clusters: Vec<u64> = library.clusters(&view);
    for index in 0..view.len() {
        let content: u128 = (index + 1) as u128;
        library
            .resolve(&view, &clusters, index, content)
            .expect("resolve name-only row");
    }
    library.save().expect("save name-only rows");
    // What:     Reopen with a cold cache and look up each row alone to cache ids chunks.
    // Why:      One-row batch lookups load and cache the Name chunks in the ids store.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // drop(library); const cold = Library::open(...); cold.unlock(...);
    // for (let index = 0; index < view.length; index++) { const slice = view.slice(index, index + 1); cold.lookup(slice, cold.clusters(slice)); }
    // ```
    drop(library);
    let mut cold: Library =
        Library::open(scratch.path(), TEST_ID, cap_old, transient_old).expect("ids library reopens");
    let cold_unlocked = cold
        .unlock(&view, Answer::Opened(secret), &mut |_| return None)
        .expect("ids library unlocks again");
    assert_eq!(cold_unlocked.opened, Opened::Keystore);
    for index in 0..view.len() {
        let slice: &[Listed] = &view[index..index + 1];
        let one_clusters: Vec<u64> = cold.clusters(slice);
        let found: Vec<Option<crate::cache_flow::Track>> = cold
            .lookup(slice, &one_clusters)
            .expect("name lookup row");
        assert!(
            found[0].is_some_and(|track| return track.measured.is_none()),
            "name-only row resolves without a measurement"
        );
    }
    // What:     Check the held ids chunks exceed the lowered cap's fair ids share.
    // Why:      This makes the fair-share clamp on a lower cap observable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fairLow = split(capLow).idsCache + split(capLow).sortFloor; expect(cold.cache().heldBytes()).toBeGreaterThan(fairLow);
    // ```
    let low_split = cache_budget::split(cap_low);
    let fair_low: usize = low_split.ids_cache + low_split.sort_floor;
    assert!(
        cold.cache().test_held_bytes() > fair_low,
        "fixture holds more than the lowered fair ids share"
    );
    // What:     Lower the cap and check the ids budget, held chunks, and total fit the new split.
    // Why:      The old ids room must not survive a lower cap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // cold.setCap(capLow, transientLow); assertLibraryWithinCap(cold, capLow, "after lowering ids cache");
    // ```
    cold.set_cap(cap_low, transient_low).expect("lower cap with ids cache");
    assert_library_within_cap(&cold, cap_low, "after lowering ids cache");
    let (ids_low, _measure_low): (usize, usize) = cold.cache().test_store_cache_bytes();
    assert!(ids_low <= fair_low, "ids budget shrank to the new fair share");
}

/// Lowering the cap clamps a measurement cache whose page chunks exceed the new measurement budget.
/// What:
///     `lowering_the_cap_clamps_old_measurement_page_chunks_to_the_new_budget` preloads all saved stat chunks,
///     looks up rows whose timestamp changed so their measurement chunks are cached too,
///     lowers the cap so the old held bytes exceed the new largest measurement budget,
///     and checks both stores take budgets inside the new split.
/// Why:
///     A cap change must not let cached measurement pages keep more room than the new split allows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// preloadAll(); cacheMeasurePages(); expect(measureHeld > newMaxMeasure).toBe(true);
/// setCap(low); assertLibraryWithinCap(low); expect(measureBudget <= newMaxMeasure).toBe(true);
/// ```
#[test]
fn lowering_the_cap_clamps_old_measurement_page_chunks_to_the_new_budget() {
    // What:     Create saved rows at the old cap, preload them, and reopen with a cold cache.
    // Why:      Preload holds every stat chunk before page lookups add measurement-array chunks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratch = new ScratchDir("measure-clamp"); const view = rows("Album", 600, 0);
    // ```
    let scratch = ScratchDir::new("measure-clamp");
    let view: Vec<Listed> = rows("Album", 600, 0);
    let cap_old: usize = 1 << 20;
    let transient_old: usize = 256 << 10;
    let cap_low: usize = 64 << 10;
    let transient_low: usize = 16 << 10;
    let secret: Key = [0x18_u8; 32];
    seed_generation(scratch.path(), &view, cap_old, transient_old, secret);
    let mut library: Library =
        Library::open(scratch.path(), TEST_ID, cap_old, transient_old).expect("clamp library opens");
    let unlocked = library
        .unlock(&view, Answer::Opened(secret), &mut |_| return None)
        .expect("clamp library unlocks");
    assert_eq!(unlocked.opened, Opened::TimeLock);
    // What:     Preload slices until every saved stat record is held.
    // Why:      This fills the measurement cache to the stat records' cost.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let outcome = library.preload(); while (outcome === "moreLeft") outcome = library.preload(); expect(outcome).toBe("allHeld");
    // ```
    let mut outcome = library.preload().expect("first clamp preload");
    let mut slices: usize = 1;
    while outcome == PreloadOutcome::MoreLeft {
        outcome = library.preload().expect("next clamp preload slice");
        slices += 1;
        assert!(slices < 10_000, "clamp preload finishes");
    }
    assert_eq!(outcome, PreloadOutcome::AllHeld);
    // What:     Shift every row's timestamp and look up each row alone.
    // Why:      The stat record misses while the name and measurement hit, caching measurement-array chunks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shifted = view.map((row) => ({ ...row, mtimeNs: row.mtimeNs + 1 }));
    // for (const row of shifted) { const slice = [row]; library.lookup(slice, library.clusters(slice)); }
    // ```
    let mut shifted: Vec<Listed> = view.clone();
    for file in &mut shifted {
        file.mtime_ns += 1;
    }
    for index in 0..shifted.len() {
        let slice: &[Listed] = &shifted[index..index + 1];
        let one_clusters: Vec<u64> = library.clusters(slice);
        let found: Vec<Option<crate::cache_flow::Track>> = library
            .lookup(slice, &one_clusters)
            .expect("shifted timestamp lookup");
        assert!(
            found[0].is_some_and(|track| return track.measured.is_some()),
            "shifted row still resolves its measurement"
        );
    }
    // What:     Check the held measurement bytes exceed the lowered cap's largest measurement budget.
    // Why:      This makes the clamp on the measurement budget observable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lowSplit = split(capLow); const maxMeasureLow = lowSplit.idsCache + lowSplit.measureCache + lowSplit.sortFloor - Math.min(lowSplit.idsCache, 64 * 1024);
    // expect(library.cache().measureHeldBytes()).toBeGreaterThan(maxMeasureLow);
    // ```
    let low_split = cache_budget::split(cap_low);
    let chunk_low: usize = low_split.ids_cache + low_split.measure_cache + low_split.sort_floor;
    let max_measure_low: usize = chunk_low.saturating_sub(low_split.ids_cache.min(64 << 10));
    assert!(
        library.cache().test_measure_held_bytes() > max_measure_low,
        "fixture holds more measurement bytes than the lowered cap's max measurement budget"
    );
    // What:     Lower the cap and check both stores fit their new budgets and the cap total.
    // Why:      The checked-in clamp keeps cached measurement pages inside the new measurement budget.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // library.setCap(capLow, transientLow); assertLibraryWithinCap(library, capLow, "after clamping measurement pages");
    // ```
    library.set_cap(cap_low, transient_low).expect("lower cap with measurement pages");
    assert_library_within_cap(&library, cap_low, "after clamping measurement pages");
}
