//! Cap-change test for the smallest one-megabyte cap (behind `service`).
//!
//! What:
//! This test saves several batches into a one-megabyte library so a merge runs,
//! then relocks,
//! reads a page,
//! preloads all records in slices,
//! and checks a later lookup reads no file.
//! Why:
//! One MB is the smallest size a person may choose and every cache operation must still work.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // cache_cap_change_one_megabyte.unit.test.ts
//! ```

/// Import the budget helper that produces the one-megabyte chosen cap.
/// What:
///     `cache_budget::chosen_cap(1)` is the one-MB cap used by the test.
/// Why:
///     The test uses the same value the settings screen produces for one MB.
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
///     `decision` builds a stored measurement,
///     and `assert_library_within_cap` checks the cap total.
/// Why:
///     The one-megabyte test shares the on-disk fixture path with the other cap-change tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ScratchDir, TEST_ID, rows, decision, assertLibraryWithinCap } from "./cache_cap_change_test_support.ts";
/// ```
use crate::cache_cap_change_test_support::{
    ScratchDir,
    TEST_ID,
    assert_library_within_cap,
    decision,
    rows,
};
/// Import the listing row and unlock-result types.
/// What:
///     `Listed` describes one audio file's listing row;
///     `Opened` tells how the library secret was recovered.
/// Why:
///     The test builds synthetic rows and checks the fresh unlock path.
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
///     The test opens one fresh library at the one-megabyte cap.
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
///     The test loops preload until all records are held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PreloadOutcome } from "./cache_store.ts";
/// ```
use crate::cache_store::PreloadOutcome;

/// A one-megabyte cap supports page reads,
/// lookups,
/// saves,
/// merges,
/// and preload.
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
    let mut library: Library =
        Library::open(scratch.path(), TEST_ID, cap, transient).expect("one-megabyte library opens");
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
    library
        .relock(&view, &fresh, &contents)
        .expect("relock at one MB");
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
