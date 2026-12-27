//! What:
//!  Judges that a broad keystroke,
//!  a narrow keystroke and building a library's index do work that grows with the library no faster than the library does.
//! Why:
//!  D184 holds that a time decides nothing in the ordinary suite,
//!  because the machines that run it are shared and loaded unpredictably.
//!  These operations are judged by counted work instead:
//!  normalized titles tested,
//!  postings recorded or copied,
//!  and text entries copied,
//!  all counted in test builds only.
//!  The two sizes are the owner's 4,100-track library and four times it,
//!  so one pass lands near four and work repeated for every pair of entries near sixteen.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // search-speed.unit.test.ts
//! ```

/// Import the deterministic generated-library builder the crate's other scale tests use.
/// What:
///     `build_library` makes the relative names of a synthetic library with real artist,
/// album and title shapes.
/// Why:
///     this test must use the crate's one generator and must not invent a second one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { build_library } from './scale_library_tests';
/// ```
use crate::scale_library_tests;
/// Import the test-only work counters and the record they fill.
/// What:
///     `Counts` holds the three counts of one operation,
///     and `counts` and `reset` read and clear this thread's counters.
/// Why:
///     each operation starts from zero and is compared with the same operation at four times the library size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { counts, reset, type Counts } from './search_counted_work';
/// ```
use crate::search_counted_work::{
    Counts,
    counts,
    reset,
};
/// Import the whole index whose first one-character search nobody has answered yet.
/// What:
///     `SearchIndex` is the append-only index with a per-character answer cache.
/// Why:
///     a one-character keystroke is expensive on a fresh whole index,
///     and its answer is kept after the first search.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SearchIndex } from './search_index';
/// ```
use crate::search_index::SearchIndex;
/// Import the batch preparation that normalizes paths before an index receives them.
/// What:
///     `prepare_batch` turns a slice of display paths into a `PreparedBatch`.
/// Why:
///     the apps prepare every batch before appending it,
///     and building the test library must go through the same work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { prepare_batch } from './search_index_batch';
/// ```
use crate::search_index_batch::prepare_batch;
/// Import the parts-backed index both music players search.
/// What:
///     `SearchIndexParts` holds the library as immutable parts behind one snapshot.
/// Why:
///     its search is the keystroke path the desktop and Android players run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SearchIndexParts } from './search_index_parts';
/// ```
use crate::search_index_parts::SearchIndexParts;
/// Import the search result states whose rows this test checks.
/// What:
///     `SearchState` is the answer a query returns,
///     either results with rows or an empty or no-match state.
/// Why:
///     a query with no matching rows would test no title work and must fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SearchState } from './search_results';
/// ```
use crate::search_results::SearchState;
/// Import the title helper that reads one track's displayed title from its path.
/// What:
///     `track_title_for` returns the file name without its last extension.
/// Why:
///     the narrow query is a word taken from a real generated title,
///     so it matches the generated libraries at both sizes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { track_title_for } from './track_entries';
/// ```
use crate::track_entries::track_title_for;

/// What:
///  The number of generated artists of the smaller library,
///  and the tracks each artist holds.
/// Why:
///  forty-one artists of one hundred tracks make the owner's 4,100-track library,
///  the size the crate's measurements call the owner's library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SMALL_ARTISTS = 41;
/// const TRACKS_PER_ARTIST = 100;
/// ```
const SMALL_ARTISTS: usize = 41;
const TRACKS_PER_ARTIST: usize = 100;

/// What:
///  How many times the larger library holds as many tracks as the smaller one.
/// Why:
///  four times the input makes one pass grow near four and repeated work near sixteen,
///  and the limit of eight sits between them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIBRARY_GROWTH = 4;
/// ```
const LIBRARY_GROWTH: usize = 4;

/// What:
///  The highest count allowed at the larger library for four times the tracks.
/// Why:
///  a linear count lands near four,
///  while work done for every pair of entries lands near sixteen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HIGHEST_PASSING_GROWTH = 8;
/// ```
const HIGHEST_PASSING_GROWTH: usize = 8;

/// What:
///  The batch size the desktop scan stream appends.
/// Why:
///  the app's real append size is what a person waits for while the library is built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const APPEND_BATCH = 5_000;
/// ```
const APPEND_BATCH: usize = 5_000;

/// What:
///  The one-character broad query,
///  the same character the crate's own measurements time.
/// Why:
///  it matches a large share of the generated library and fills the result list at both sizes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BROAD_QUERY = 'k';
/// ```
const BROAD_QUERY: &str = "k";

/// What:
///  `library_of` builds the generated library of `artists` artists of one hundred tracks each.
/// Why:
///  both sizes must come from the crate's one generator and hold the expected number of tracks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function libraryOf(artists: number): SyntheticLibrary { return build_library(artists, 100); }
/// ```
fn library_of(artists: usize) -> scale_library_tests::SyntheticLibrary {
    // Build the synthetic library with the fixed track count per artist.
    let library: scale_library_tests::SyntheticLibrary =
        scale_library_tests::build_library(artists, TRACKS_PER_ARTIST);
    // The generated library must hold exactly the expected number of tracks.
    assert_eq!(
        library.names.len(),
        artists * TRACKS_PER_ARTIST,
        "the generated library holds every expected track"
    );
    return library;
}

/// What:
///  `build_parts_counted` builds one parts index from `names` in app batches and answers the counts it did.
/// Why:
///  building the index is one of the operations a person waits for,
///  and its counts must cover batch preparation,
///  part appends and any tail merge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildPartsCounted(names: string[]): [SearchIndexParts, Counts] {
///   reset(); const index = SearchIndexParts.new(1); /* append batches */ return [index, counts()];
/// }
/// ```
fn build_parts_counted(names: &[String]) -> (SearchIndexParts, Counts) {
    // Start counting from nothing for this library build.
    reset();
    // Start with an empty parts index of library generation one.
    let index: SearchIndexParts = SearchIndexParts::new(1);
    // Track the count the next append must name and where the batch starts.
    let mut expected_tracks: usize = 0;
    let mut position: usize = 0;
    while position < names.len() {
        // Take the next app-sized batch and prepare it before timing or counting the append.
        let end: usize = (position + APPEND_BATCH).min(names.len());
        let batch = prepare_batch(&names[position..end]);
        // Append the batch and require the parts index to accept it.
        let accepted: bool = index.append(1, expected_tracks, batch);
        assert!(
            accepted,
            "the parts index accepts the batch at track {expected_tracks}"
        );
        // Advance to the next batch and the new expected track count.
        expected_tracks += end - position;
        position = end;
    }
    // Every generated name must be in the built index.
    assert_eq!(
        index.track_count(),
        names.len(),
        "the built parts index holds every generated name"
    );
    // Read the counts this build made before returning.
    let build_counts: Counts = counts();
    return (index, build_counts);
}

/// What:
///  `whole_index_of` builds a fresh whole index from every name in one batch.
/// Why:
///  a broad keystroke on a fresh whole index is the uncached first search whose work grows with the bucket.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wholeIndexOf(names: string[]): SearchIndex {
///   const index = new SearchIndex(1); index.append(prepareBatch(names)); return index;
/// }
/// ```
fn whole_index_of(names: &[String]) -> SearchIndex {
    // Start an empty whole index of library generation one.
    let mut index: SearchIndex = SearchIndex::new(1);
    // Append every name in one prepared batch, outside the operation being counted.
    index.append(prepare_batch(names));
    return index;
}

/// What:
///  `narrow_query_of` takes one word of a real generated title from `names`.
/// Why:
///  a several-character query tests a narrower search than one letter,
///  and taking it from the shared artist's title makes it match both library sizes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function narrowQueryOf(names: string[]): string { /* first title word of four or more letters */ }
/// ```
fn narrow_query_of(names: &[String]) -> String {
    // Visit the first generated title that belongs to an artist folder.
    for name in names {
        // Root-level loose tracks have no folder segment and are skipped.
        if !name.contains('/') {
            continue;
        }
        // Read the displayed title of this generated track.
        let title: String = track_title_for(name);
        // Pick the first word of the title long enough to be a narrow query.
        for word in title.split_whitespace() {
            // A word of four or more characters is narrower than one letter.
            if word.chars().count() >= 4 {
                // Return the owned word as the query.
                return word.to_string();
            }
        }
    }
    // A library without a title word this long means the generator changed and the test lost its query.
    panic!("the generated library holds a title word of four or more characters");
}

/// What:
///  `result_rows` counts the result rows of one search state.
/// Why:
///  a query that matched no tracks would time or count almost nothing and prove nothing about keystrokes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resultRows(state: SearchState): number {
///   return state.kind === 'results' ? state.items.length : 0;
/// }
/// ```
fn result_rows(state: &SearchState) -> usize {
    // Only a results state carries rows; every other state carries none.
    return match state {
        SearchState::Results {
            items,
            ..
        } => items.len(),
        _ => 0,
    };
}

/// What:
///  `assert_count_grows_linearly` fails unless `larger` is at least `smaller` and at most eight times it.
/// Why:
///  for four times the library,
///  a linear count lands near four and every-pair work near sixteen,
///  so the limit of eight separates them without measuring the machine's speed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertGrowsAtMost(what: string, smaller: number, larger: number) { /* assert */ }
/// ```
fn assert_count_grows_linearly(
    what: &str,
    smaller: usize,
    larger: usize,
) {
    // Both sizes must have done work, or a measurement of nothing would pass.
    assert!(
        smaller > 0,
        "{what}: the smaller library must do counted work, but the count was 0"
    );
    // The larger library includes the smaller one's generated names, so its count must not fall.
    assert!(
        larger >= smaller,
        "{what}: the count fell from {smaller} at the smaller library to {larger} at the larger one"
    );
    // For four times the tracks, work near one pass stays under eight and every-pair work does not.
    assert!(
        larger <= smaller * HIGHEST_PASSING_GROWTH,
        "{what}: the count grew from {smaller} to {larger}, more than {HIGHEST_PASSING_GROWTH} times for {LIBRARY_GROWTH} times the library"
    );
}

/// What:
///  `assert_no_title_tested_twice` fails when a keystroke tested more titles than the library has tracks.
/// Why:
///  growth alone does not see work that is a few hundred times too large at both sizes,
///  and a keystroke has no reason to look at one title twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertNoTitleTestedTwice(what: string, tracks: number, counts: Counts) { /* assert */ }
/// ```
fn assert_no_title_tested_twice(
    what: &str,
    tracks: usize,
    counted: &Counts,
) {
    // One pass over the whole library is the most a keystroke may do.
    assert!(
        counted.track_titles_tested <= tracks,
        "{what}: {} titles were tested in a library of {tracks} tracks, so some were tested more than once",
        counted.track_titles_tested
    );
}

/// What:
///  `print_counts` prints one machine-readable count line for the report.
/// Why:
///  the ordinary suite may print what it judged,
///  so a reader can see the counts at both sizes and how far apart they are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function printCounts(operation: string, tracks: number, counts: Counts) { console.log(...); }
/// ```
fn print_counts(
    operation: &str,
    tracks: usize,
    reported: &Counts,
) {
    // Print every count of this operation at this library size.
    println!(
        "speed-count operation={operation} tracks={tracks} track_titles_tested={} postings_recorded={} text_entries_copied={}",
        reported.track_titles_tested, reported.postings_recorded, reported.text_entries_copied,
    );
}

/// What:
///  Builds the parts index at both library sizes and requires its counted work to grow linearly.
/// Why:
///  building the index is what a person waits for when the library is opened or rescanned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('builds the index with work that grows with the library', () => { ... });
/// ```
#[test]
fn building_the_index_counts_work_that_grows_with_the_library() {
    // Build the smaller library and its parts index, keeping its counts.
    let small_library: scale_library_tests::SyntheticLibrary = library_of(SMALL_ARTISTS);
    let (small_index, small_counts): (SearchIndexParts, Counts) =
        build_parts_counted(&small_library.names);
    assert_eq!(small_index.track_count(), SMALL_ARTISTS * TRACKS_PER_ARTIST);
    print_counts("build", small_index.track_count(), &small_counts);
    // Build the library four times as large and its parts index, keeping its counts.
    let large_library: scale_library_tests::SyntheticLibrary =
        library_of(SMALL_ARTISTS * LIBRARY_GROWTH);
    let (large_index, large_counts): (SearchIndexParts, Counts) =
        build_parts_counted(&large_library.names);
    assert_eq!(
        large_index.track_count(),
        small_index.track_count() * LIBRARY_GROWTH
    );
    print_counts("build", large_index.track_count(), &large_counts);
    // Every counted kind of build work must grow no faster than the library.
    assert_count_grows_linearly(
        "building the index: postings recorded",
        small_counts.postings_recorded,
        large_counts.postings_recorded,
    );
    assert_count_grows_linearly(
        "building the index: text entries copied",
        small_counts.text_entries_copied,
        large_counts.text_entries_copied,
    );
    assert_count_grows_linearly(
        "building the index: titles ranked for held answers",
        small_counts.track_titles_tested,
        large_counts.track_titles_tested,
    );
}

/// What:
///  Checks a broad fresh keystroke and a narrow keystroke at both library sizes against counted work.
/// Why:
///  these are the keystrokes that answer the search field,
///  and a broad one-letter answer is expensive only on a fresh index and kept afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('answers keystrokes with work that grows with the library', () => { ... });
/// ```
#[test]
fn keystrokes_count_work_that_grows_with_the_library() {
    // Build the smaller library and both the parts index the apps search and a fresh whole index.
    let small_library: scale_library_tests::SyntheticLibrary = library_of(SMALL_ARTISTS);
    let (small_parts, _small_build_counts): (SearchIndexParts, Counts) =
        build_parts_counted(&small_library.names);
    let small_whole: SearchIndex = whole_index_of(&small_library.names);
    // Build the library four times as large and the same two index shapes.
    let large_library: scale_library_tests::SyntheticLibrary =
        library_of(SMALL_ARTISTS * LIBRARY_GROWTH);
    let (large_parts, _large_build_counts): (SearchIndexParts, Counts) =
        build_parts_counted(&large_library.names);
    let large_whole: SearchIndex = whole_index_of(&large_library.names);

    // Count the first one-letter search on each fresh whole index, whose answer cache is empty.
    reset();
    let small_broad: SearchState = small_whole.search(BROAD_QUERY);
    let small_broad_counts: Counts = counts();
    print_counts(
        "broad_fresh_whole",
        small_whole.track_count(),
        &small_broad_counts,
    );
    reset();
    let large_broad: SearchState = large_whole.search(BROAD_QUERY);
    let large_broad_counts: Counts = counts();
    print_counts(
        "broad_fresh_whole",
        large_whole.track_count(),
        &large_broad_counts,
    );
    // The broad query must return rows at both sizes, or it tested almost no title.
    assert!(
        result_rows(&small_broad) > 0,
        "the broad query matches at the smaller library"
    );
    assert!(
        result_rows(&large_broad) > 0,
        "the broad query matches at the larger library"
    );
    assert_count_grows_linearly(
        "a broad keystroke on a fresh whole index",
        small_broad_counts.track_titles_tested,
        large_broad_counts.track_titles_tested,
    );
    assert_no_title_tested_twice(
        "a broad keystroke on the smaller fresh whole index",
        small_whole.track_count(),
        &small_broad_counts,
    );
    assert_no_title_tested_twice(
        "a broad keystroke on the larger fresh whole index",
        large_whole.track_count(),
        &large_broad_counts,
    );
    // The second identical search must read the kept answer and test no title again.
    reset();
    let repeated_small: SearchState = small_whole.search(BROAD_QUERY);
    let repeated_small_counts: Counts = counts();
    reset();
    let repeated_large: SearchState = large_whole.search(BROAD_QUERY);
    let repeated_large_counts: Counts = counts();
    assert_eq!(
        repeated_small_counts.track_titles_tested, 0,
        "the kept broad answer ranks no track on the smaller whole index"
    );
    assert_eq!(
        repeated_large_counts.track_titles_tested, 0,
        "the kept broad answer ranks no track on the larger whole index"
    );
    assert_eq!(
        repeated_small, small_broad,
        "the kept smaller answer matches the first answer"
    );
    assert_eq!(
        repeated_large, large_broad,
        "the kept larger answer matches the first answer"
    );

    // A broad one-letter search on the parts index reads its held answer and ranks no track either.
    reset();
    let parts_broad_small: SearchState = small_parts.search(BROAD_QUERY);
    let parts_broad_small_counts: Counts = counts();
    print_counts(
        "broad_held_parts",
        small_parts.track_count(),
        &parts_broad_small_counts,
    );
    reset();
    let parts_broad_large: SearchState = large_parts.search(BROAD_QUERY);
    let parts_broad_large_counts: Counts = counts();
    print_counts(
        "broad_held_parts",
        large_parts.track_count(),
        &parts_broad_large_counts,
    );
    assert_eq!(
        parts_broad_small_counts.track_titles_tested, 0,
        "the held broad parts answer ranks no track at the smaller library"
    );
    assert_eq!(
        parts_broad_large_counts.track_titles_tested, 0,
        "the held broad parts answer ranks no track at the larger library"
    );
    assert_eq!(
        result_rows(&parts_broad_small),
        result_rows(&parts_broad_large)
    );

    // Take one narrow query from the shared first artist's title and run it at both library sizes.
    let narrow_query: String = narrow_query_of(&small_library.names);
    reset();
    let narrow_small: SearchState = small_parts.search(&narrow_query);
    let narrow_small_counts: Counts = counts();
    print_counts(
        "narrow_parts",
        small_parts.track_count(),
        &narrow_small_counts,
    );
    reset();
    let narrow_large: SearchState = large_parts.search(&narrow_query);
    let narrow_large_counts: Counts = counts();
    print_counts(
        "narrow_parts",
        large_parts.track_count(),
        &narrow_large_counts,
    );
    // A narrow query that matches nothing would not test the search work.
    assert!(
        result_rows(&narrow_small) > 0,
        "the narrow query {narrow_query:?} matches at the smaller library"
    );
    assert!(
        result_rows(&narrow_large) > 0,
        "the narrow query {narrow_query:?} matches at the larger library"
    );
    assert_count_grows_linearly(
        "a narrow keystroke on the parts index",
        narrow_small_counts.track_titles_tested,
        narrow_large_counts.track_titles_tested,
    );
    assert_no_title_tested_twice(
        "a narrow keystroke on the smaller parts index",
        small_parts.track_count(),
        &narrow_small_counts,
    );
    assert_no_title_tested_twice(
        "a narrow keystroke on the larger parts index",
        large_parts.track_count(),
        &narrow_large_counts,
    );
}
