//! Cap-change tests for unsaved records,
//! older generations,
//! and a locked cache (behind `service`).
//!
//! What:
//! These tests lower and raise the cap with queued unsaved records,
//! with two open generations sharing the cap,
//! and before the cache is unlocked.
//! Why:
//! A cap change must save unsaved records over their new share,
//! split both generations with their existing shares,
//! and keep the new cap for a later unlock.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // cache_cap_change_unsaved_older_locked.unit.test.ts
//! ```

/// Import the budget helper used for expected splits and unsaved shares.
/// What:
///     `cache_budget` splits caps and reports each store share.
/// Why:
///     The tests compare generation splits and the unsaved share against the helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as cacheBudget from "./cache_budget.ts";
/// ```
use crate::cache_budget;
/// Import the shared cap-change test fixtures and checkers.
/// What:
///     `ScratchDir` owns a disposable folder,
///     `rows` builds listing rows,
///     `enqueue_records` queues records,
///     `seed_generation` seeds one generation,
///     and `assert_library_within_cap` checks the cap total.
/// Why:
///     These tests share the on-disk fixture path with the other cap-change tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ScratchDir, TEST_ID, rows, enqueueRecords, seedGeneration, assertLibraryWithinCap } from "./cache_cap_change_test_support.ts";
/// ```
use crate::cache_cap_change_test_support::{
    ScratchDir,
    TEST_ID,
    assert_library_within_cap,
    enqueue_records,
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
///     The tests build synthetic rows and check which unlock path opened stores.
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
///     The tests change caps on open and locked libraries and unlock two generations.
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
///     `PreloadOutcome` names all-held,
/// budget-full,
/// more-left,
/// and locked results.
/// Why:
///     The locked-cache test checks preload still reports locked after a cap change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PreloadOutcome } from "./cache_store.ts";
/// ```
use crate::cache_store::PreloadOutcome;

/// Lowering the cap saves unsaved records that exceed their new share.
/// What:
///     `lowering_the_cap_saves_unsaved_records_over_their_new_share` queues records without saving,
///     lowers the cap below their new unsaved share,
///     and checks they were saved and resolve from a fresh reopen.
/// Why:
///     A lower cap must not lose unsaved records;
/// it saves them when they no longer fit the new share.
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
    library
        .set_cap(cap_low, transient_low)
        .expect("lower cap saves unsaved records");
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
    seed_generation(
        scratch.path(),
        &view_a,
        cap_old,
        transient_old,
        [0x14_u8; 32],
    );
    // What:     Open a second library and unlock folder B with an unreachable keystore.
    // Why:      A never-seen folder starts generation two beside generation one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lib2 = Library::open(...); const u2 = lib2.unlock(viewB, Answer::Unreachable, ...);
    // expect(u2.opened).toBe(Opened.New); expect(lib2.generations()).toBe(2);
    // ```
    {
        let mut second: Library = Library::open(scratch.path(), TEST_ID, cap_old, transient_old)
            .expect("second library opens");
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
    let (found_a, _clusters_a): (Vec<Option<crate::cache_flow::Track>>, Vec<u64>) = library
        .lookup_page(page_a)
        .expect("older generation page lookup");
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
    library
        .set_cap(cap_low, transient_low)
        .expect("lower cap on two generations");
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
    assert_eq!(
        generations[0].1.test_split(),
        cache_budget::split(current_low)
    );
    assert_eq!(
        generations[1].1.test_split(),
        cache_budget::split(previous_low)
    );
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
    let (found_a_low, _clusters_a_low): (Vec<Option<crate::cache_flow::Track>>, Vec<u64>) = library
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
    library
        .set_cap(cap_old, transient_old)
        .expect("raise cap on two generations");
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

/// A failed save in one generation does not keep the other from its new share.
/// What:
///     Two generations are open,
///     the current one holds unsaved records over its new share,
///     and its folder is gone,
///     so its save fails while the cap is lowered.
/// Why:
///     A full or read-only disk must not leave the older generation with the room of the old cap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => library.setCap(capLow, transientLow)).toThrow();
/// expect(generations[1].split).toEqual(split(capLow / 8));
/// ```
#[test]
fn a_failed_save_while_lowering_still_gives_the_older_generation_its_new_share() {
    // What:     Seed generation one, then start generation two beside it with a folder it never saw.
    // Why:      The older generation comes second in the loop, after the one whose save fails.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // seedGeneration(root, viewA, capOld, transientOld, secret); second.unlock(viewB, Answer.Unreachable);
    // ```
    let scratch = ScratchDir::new("failed-save");
    let view_a: Vec<Listed> = rows("Album A", 200, 0);
    let view_b: Vec<Listed> = rows("Album B", 120, 5000);
    let cap_old: usize = 512 << 10;
    let transient_old: usize = 1 << 20;
    let cap_low: usize = 64 << 10;
    let transient_low: usize = 16 << 10;
    seed_generation(
        scratch.path(),
        &view_a,
        cap_old,
        transient_old,
        [0x15_u8; 32],
    );
    let mut library: Library =
        Library::open(scratch.path(), TEST_ID, cap_old, transient_old).expect("library opens");
    let unlocked = library
        .unlock(&view_b, Answer::Unreachable, &mut |_| return None)
        .expect("library unlocks");
    assert_eq!(unlocked.opened, Opened::New);
    assert_eq!(library.generations(), 2);
    // What:     Queue records in the current generation and check they are over its lowered share.
    // Why:      Only then does lowering the cap try to save.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // enqueueRecords(library, viewB, 1000, false);
    // ```
    let _contents: Vec<u128> = enqueue_records(&mut library, &view_b, 1000, false);
    let previous_low: usize = cap_low / 8;
    let current_low: usize = cap_low - previous_low;
    assert!(library.cache().unsaved_bytes() > cache_budget::split(current_low).unsaved);
    // What:     Take the current generation's folder away.
    // Why:      Writing the new segment then fails, as it does on a disk that is full or gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rmSync(join(root, `gen-${number.toString(16).padStart(16, '0')}`), { recursive: true });
    // ```
    let current_number: u64 = library.test_generations()[0].0;
    std::fs::remove_dir_all(scratch.path().join(format!("gen-{current_number:016x}")))
        .expect("remove the current generation's folder");
    let lowered = library.set_cap(cap_low, transient_low);
    assert!(lowered.is_err(), "the failed save is reported");
    // What:     Check both generations took their share of the lowered cap.
    // Why:      The older one is what a loop that stops at the error leaves behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(generations.map(([, cache]) => cache.split)).toEqual([split(currentLow), split(previousLow)]);
    // ```
    let generations = library.test_generations();
    assert_eq!(
        generations[0].1.test_split(),
        cache_budget::split(current_low)
    );
    assert_eq!(
        generations[1].1.test_split(),
        cache_budget::split(previous_low)
    );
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
    let mut library: Library =
        Library::open(scratch.path(), TEST_ID, 1 << 20, 256 << 10).expect("locked library opens");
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
    library
        .set_cap(cap_low, transient_low)
        .expect("lower locked cap");
    assert_eq!(library.test_cap(), cap_low);
    assert_eq!(library.cache().test_split(), cache_budget::split(cap_low));
    assert_eq!(library.cache().test_store_cache_bytes(), (0, 0));
    assert_eq!(library.cache().test_store_transient_bytes(), (0, 0));
    library
        .set_cap(cap_high, transient_high)
        .expect("raise locked cap");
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
    assert_eq!(library.cache().test_split(), cache_budget::split(cap_high));
    let (ids_bytes, measure_bytes): (usize, usize) = library.cache().test_store_cache_bytes();
    assert!(
        ids_bytes > 0 && measure_bytes > 0,
        "stores opened with budgets"
    );
    assert_eq!(
        library.cache().test_store_transient_bytes(),
        (transient_high, transient_high)
    );
    assert_library_within_cap(&library, cap_high, "after unlocking with kept cap");
}
