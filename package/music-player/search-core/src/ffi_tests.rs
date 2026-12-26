//! Tests for the UniFFI surface of the shared Search index.
//!
//! What:
//! They check the exported object's append,
//! replacement,
//! clear,
//! search,
//! generation,
//! track count and memory methods,
//! the UTF-16 highlight conversion,
//! the five answer states,
//! the free `search_terms` and `folder_order_keys` functions,
//! and that two callers racing on the expected track count both publish through the retry.
//! Why:
//! the surface is the Kotlin-facing contract on top of the parts index,
//! and these tests prove each method follows the plan's meaning without a concurrency lock.

use std::sync::Arc;
use std::sync::Barrier;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use std::thread;

use super::{
    SearchAnswer,
    SearchRow,
    SharedSearchIndex,
    Utf16Range,
    answer_of,
    folder_order_keys,
    search_terms,
    utf16_ranges,
};
use crate::search_matcher::SearchHighlight;
use crate::search_results::{
    SearchResult,
    SearchResultKind,
    SearchState,
};

/// What:
/// `rows` extracts the rows of a results answer.
/// Why:
/// most tests assert on rows and want a failure naming the unexpected state otherwise.
fn rows(answer: SearchAnswer) -> Vec<SearchRow> {
    return match answer {
        SearchAnswer::Results {
            items,
            ..
        } => items,
        other => panic!("expected results, got {other:?}"),
    };
}

/// What:
/// `index_with_one_track` builds a surface index holding one generated synthetic path under generation one.
/// Why:
/// tests that only need a populated index share this setup without touching any real library.
fn index_with_one_track() -> Arc<SharedSearchIndex> {
    let index: Arc<SharedSearchIndex> = SharedSearchIndex::new(1);
    let paths: Vec<String> = vec!["Generated Folder/01 Generated Song.flac".to_string()];
    assert!(index.append(1, paths), "the generated path appends");
    return index;
}

#[test]
fn appends_in_order_and_checks_the_generation() {
    let index: Arc<SharedSearchIndex> = SharedSearchIndex::new(7);
    assert!(
        index.append(
            7,
            vec!["Generated Folder/01 General Title.flac".to_string()]
        ),
        "the first append for generation seven succeeds"
    );
    assert!(
        !index.append(8, vec!["Other Folder/02 Other Title.flac".to_string()]),
        "a stale generation is refused"
    );
    assert!(
        index.append(7, vec!["Other Folder/02 Later Night.flac".to_string()]),
        "the current generation accepts the next batch"
    );
    assert_eq!(index.track_count(), 2, "both accepted tracks are counted");
    let found: Vec<SearchRow> = rows(index.search("night".to_string()));
    assert_eq!(
        found[0].index_in_library,
        Some(1),
        "the second track reports its library position as a signed Int"
    );
    assert_eq!(
        found[0].kind,
        SearchResultKind::Track,
        "a track row says track"
    );
    assert_eq!(
        found[0].name, "02 Later Night",
        "the generated title crosses unchanged"
    );
    assert_eq!(
        found[0].parent_context.as_deref(),
        Some("Other Folder"),
        "the folder path crosses as parent context"
    );
    assert_eq!(
        found[0].folder_name, "Other Folder",
        "the owning folder crosses"
    );
    assert_eq!(
        found[0].name_highlights,
        vec![Utf16Range {
            start: 9,
            end: 14
        }],
        "the match is highlighted"
    );
}

#[test]
fn stale_append_leaves_the_library_unchanged() {
    let index: Arc<SharedSearchIndex> = index_with_one_track();
    let before: SearchAnswer = index.search("generated".to_string());
    assert!(
        !index.append(0, vec!["Stale Folder/99 Stale Track.flac".to_string()]),
        "a stale append returns false"
    );
    assert_eq!(index.generation(), 1, "the generation is unchanged");
    assert_eq!(index.track_count(), 1, "the track count is unchanged");
    assert_eq!(
        index.search("generated".to_string()),
        before,
        "the existing search answer is unchanged"
    );
    assert!(
        matches!(
            index.search("stale".to_string()),
            SearchAnswer::NoMatch { .. }
        ),
        "the refused track is not searchable"
    );
}

#[test]
fn two_callers_racing_on_the_track_count_both_publish() {
    let index: Arc<SharedSearchIndex> = SharedSearchIndex::new(1);
    let barrier = Barrier::new(2);
    let callers: AtomicU64 = AtomicU64::new(0);
    let (left_ok, right_ok) = thread::scope(|scope| {
        let left_index = &index;
        let left_barrier = &barrier;
        let left_caller = &callers;
        let left = scope.spawn(move || {
            let number: u64 = left_caller.fetch_add(1, Ordering::AcqRel);
            let paths: Vec<String> = vec![format!("Left Folder/{number} Left Track.flac")];
            left_barrier.wait();
            return left_index.append(1, paths);
        });
        let right_index = &index;
        let right_barrier = &barrier;
        let right_caller = &callers;
        let right = scope.spawn(move || {
            let number: u64 = right_caller.fetch_add(1, Ordering::AcqRel);
            let paths: Vec<String> = vec![format!("Right Folder/{number} Right Track.flac")];
            right_barrier.wait();
            return right_index.append(1, paths);
        });
        let left_ok = left.join().expect("left caller finishes");
        let right_ok = right.join().expect("right caller finishes");
        return (left_ok, right_ok);
    });
    assert!(
        left_ok,
        "the left caller publishes after retrying the count"
    );
    assert!(
        right_ok,
        "the right caller publishes after retrying the count"
    );
    assert_eq!(
        index.track_count(),
        2,
        "both racing callers' tracks are in the library"
    );
    assert!(
        matches!(
            index.search("left".to_string()),
            SearchAnswer::Results { .. }
        ),
        "the left track is searchable"
    );
    assert!(
        matches!(
            index.search("right".to_string()),
            SearchAnswer::Results { .. }
        ),
        "the right track is searchable"
    );
}

#[test]
fn replace_paths_swaps_folders_and_keeps_titles() {
    let index: Arc<SharedSearchIndex> = SharedSearchIndex::new(1);
    let old_paths: Vec<String> = vec![
        "Old Folder/01 Generated Song.flac".to_string(),
        "Old Folder/02 Generated Tune.flac".to_string(),
    ];
    assert!(index.append(1, old_paths), "the two generated paths append");
    let new_paths: Vec<String> = vec![
        "New Folder/01 Generated Song.flac".to_string(),
        "New Folder/02 Generated Tune.flac".to_string(),
    ];
    assert!(
        index.replace_paths(1, new_paths.clone()),
        "a path swap keeping titles succeeds"
    );
    let found: Vec<SearchRow> = rows(index.search("song".to_string()));
    let track: &SearchRow = found
        .iter()
        .find(|row| return row.name == "01 Generated Song")
        .expect("the track remains");
    assert_eq!(
        track.folder_name, "New Folder",
        "the track reports its new top-level folder"
    );
    assert!(
        rows(index.search("new".to_string()))
            .iter()
            .any(|row| return row.name == "New Folder"),
        "the new folder is a result"
    );
    assert!(
        !matches!(
            index.search("old".to_string()),
            SearchAnswer::Results { .. }
        ),
        "the old folder is gone"
    );
    let changed_title: Vec<String> = vec![
        "New Folder/01 Generated Other.flac".to_string(),
        "New Folder/02 Generated Tune.flac".to_string(),
    ];
    assert!(
        !index.replace_paths(1, changed_title),
        "a changed title is refused"
    );
    assert!(
        !index.replace_paths(1, vec!["New Folder/01 Generated Song.flac".to_string()]),
        "a changed count is refused"
    );
    let stale_paths: Vec<String> = vec![
        "A/01 Generated Song.flac".to_string(),
        "A/02 Generated Tune.flac".to_string(),
    ];
    assert!(
        !index.replace_paths(2, stale_paths),
        "a stale generation is refused"
    );
    assert!(
        index.replace_paths(1, new_paths),
        "the unchanged paths still swap after refusals"
    );
}

#[test]
fn highlights_cross_in_utf16_units() {
    let index: Arc<SharedSearchIndex> = SharedSearchIndex::new(1);
    // U+1D11E (musical G clef) is two UTF-16 units and one Rust char.
    let paths: Vec<String> =
        vec!["Generated Folder/\u{1D11E} Clef Generated Song.flac".to_string()];
    assert!(
        index.append(1, paths),
        "the generated path with a supplementary character appends"
    );
    let found: Vec<SearchRow> = rows(index.search("song".to_string()));
    let track: &SearchRow = found
        .iter()
        .find(|row| return row.name.ends_with("Song"))
        .expect("the track is found");
    // "𝄞 Clef Generated Song": "Song" starts at character 17 but UTF-16 unit 18.
    assert_eq!(
        track.name_highlights,
        vec![Utf16Range {
            start: 18,
            end: 22
        }],
        "the highlight is shifted by the supplementary character's extra UTF-16 unit"
    );
}

#[test]
fn clear_starts_a_new_library() {
    let index: Arc<SharedSearchIndex> = index_with_one_track();
    assert!(
        index.clear(2),
        "clear publishes an empty library under generation two"
    );
    assert_eq!(index.generation(), 2, "the new generation is visible");
    assert_eq!(
        index.track_count(),
        0,
        "the cleared library holds no tracks"
    );
    assert!(
        matches!(
            index.search("generated".to_string()),
            SearchAnswer::EmptyInventory
        ),
        "searching the cleared library reports an empty inventory"
    );
    assert!(
        !index.append(1, vec!["Old Library/01 Late Track.flac".to_string()]),
        "an append for the old generation is refused"
    );
}

#[test]
fn a_delayed_replacement_cannot_roll_the_library_generation_back() {
    // Android can allocate a generation before a second caller crosses JNI and publishes first.
    let index: Arc<SharedSearchIndex> = index_with_one_track();
    let delayed = index.generation() + 1;
    let newer = delayed + 1;
    assert!(
        index.replace_library(newer, vec!["New/song.flac".to_string()]),
        "the newer call wins"
    );
    assert!(
        !index.replace_library(delayed, Vec::new()),
        "the delayed writer must retry"
    );
    assert!(
        !index.replace_library(newer, Vec::new()),
        "live URI slots cannot be reused"
    );
    assert_eq!(
        index.generation(),
        newer,
        "the generation still matches the URI snapshot"
    );
    assert_eq!(index.track_count(), 1, "the winning library stays intact");
}

#[test]
fn replace_library_swaps_in_a_new_generation() {
    let index: Arc<SharedSearchIndex> = index_with_one_track();
    let new_paths: Vec<String> = vec![
        "New Library/01 Generated Tune.flac".to_string(),
        "New Library/02 Generated Air.flac".to_string(),
    ];
    assert!(
        index.replace_library(2, new_paths),
        "the replacement library publishes"
    );
    assert_eq!(
        index.generation(),
        2,
        "the replacement carries generation two"
    );
    assert_eq!(
        index.track_count(),
        2,
        "the replacement holds its two tracks"
    );
    assert!(
        !index.append(1, vec!["Late Library/03 Late Track.flac".to_string()]),
        "an append for the old library is refused"
    );
    assert!(
        matches!(
            index.search("song".to_string()),
            SearchAnswer::NoMatch { .. }
        ),
        "the old library's track is no longer found"
    );
    let found: Vec<SearchRow> = rows(index.search("tune".to_string()));
    assert_eq!(
        found[0].name, "01 Generated Tune",
        "the new library's track is searchable"
    );
    assert!(
        index.heap_bytes() > 0,
        "the populated index reports heap bytes"
    );
}

#[test]
fn empty_index_reports_zero_tracks_and_empty_query_state() {
    let index: Arc<SharedSearchIndex> = SharedSearchIndex::new(3);
    assert_eq!(index.generation(), 3, "a new index keeps its generation");
    assert_eq!(index.track_count(), 0, "a new index holds no tracks");
    assert!(
        matches!(
            index.search("generated".to_string()),
            SearchAnswer::EmptyInventory
        ),
        "an empty index reports an empty inventory"
    );
    assert_eq!(
        index.heap_bytes(),
        0,
        "an empty index counts no part or folder storage"
    );
}

#[test]
fn picker_keys_preserve_input_positions_and_primary_ties() {
    let names = ["aA", "a~", "É", "e", "aA"];
    let expected = names.map(crate::folder_rail::collation_key);
    let keys = folder_order_keys(Vec::from(names.map(String::from)));
    assert_eq!(keys, expected, "every position gets its own shared key");
    assert!(
        folder_order_keys(Vec::new()).is_empty(),
        "empty groups have no keys"
    );
}

#[test]
fn search_terms_splits_and_normalizes_generated_queries() {
    assert_eq!(
        search_terms("  Generated   Tune ".to_string()),
        vec!["generated".to_string(), "tune".to_string()],
        "the free function splits on whitespace and lowercases"
    );
    assert!(
        search_terms(String::new()).is_empty(),
        "an empty query has no terms"
    );
    assert!(
        search_terms("   ".to_string()).is_empty(),
        "a blank query has no terms"
    );
}

#[test]
fn answer_conversion_covers_every_state() {
    assert_eq!(
        answer_of(SearchState::EmptyQuery),
        SearchAnswer::EmptyQuery,
        "empty query crosses"
    );
    assert_eq!(
        answer_of(SearchState::EmptyInventory),
        SearchAnswer::EmptyInventory,
        "empty inventory crosses"
    );
    assert_eq!(
        answer_of(SearchState::Unavailable),
        SearchAnswer::Unavailable,
        "unavailable crosses"
    );
    assert_eq!(
        answer_of(SearchState::NoMatch("  Generated Query ".to_string())),
        SearchAnswer::NoMatch {
            query: "  Generated Query ".to_string()
        },
        "no match carries its query unchanged"
    );
    let state: SearchState = SearchState::Results {
        items: vec![SearchResult {
            kind: SearchResultKind::Folder,
            name: "Generated Folder".to_string(),
            parent_context: None,
            index_in_library: None,
            name_in_library: String::new(),
            folder_name: "Generated Folder".to_string(),
            tier: 0,
            name_highlights: vec![SearchHighlight {
                start: 0,
                end: 9,
            }],
            parent_highlights: vec![SearchHighlight {
                start: 0,
                end: 3,
            }],
        }],
        truncated: true,
    };
    let converted: SearchAnswer = answer_of(state);
    let SearchAnswer::Results {
        items,
        truncated,
    } = converted
    else {
        panic!("expected results, got {converted:?}");
    };
    assert!(truncated, "the truncation flag crosses");
    assert_eq!(items.len(), 1, "one row crosses");
    assert_eq!(
        items[0].index_in_library, None,
        "a folder has no library position"
    );
    assert_eq!(
        items[0].parent_context, None,
        "a folder has no parent context"
    );
    assert!(
        items[0].parent_highlights.is_empty(),
        "a folder ignores parent highlights"
    );
}

#[test]
fn utf16_ranges_handles_empty_ascii_and_non_ascii_text() {
    assert!(
        utf16_ranges("Generated Text", &[]).is_empty(),
        "an empty highlight list converts to an empty list"
    );
    let ascii: Vec<Utf16Range> = utf16_ranges(
        "Generated Text",
        &[SearchHighlight {
            start: 10,
            end: 14,
        }],
    );
    assert_eq!(
        ascii,
        vec![Utf16Range {
            start: 10,
            end: 14
        }],
        "ASCII offsets are unchanged"
    );
    let non_ascii: Vec<Utf16Range> = utf16_ranges(
        "\u{1D11E} Generated",
        &[SearchHighlight {
            start: 2,
            end: 9,
        }],
    );
    assert_eq!(
        non_ascii,
        vec![Utf16Range {
            start: 3,
            end: 10
        }],
        "a supplementary character adds one UTF-16 unit to later offsets"
    );
    let clamped: Vec<Utf16Range> = utf16_ranges(
        "\u{1D11E} Generated",
        &[SearchHighlight {
            start: -1,
            end: 100,
        }],
    );
    assert_eq!(
        clamped,
        vec![Utf16Range {
            start: 0,
            end: 12
        }],
        "out-of-range offsets clamp to the start or end of the text"
    );
}

#[test]
fn surface_object_is_send_and_sync() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<SharedSearchIndex>();
}
