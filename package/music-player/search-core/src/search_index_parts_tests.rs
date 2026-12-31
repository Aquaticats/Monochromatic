// What: Parity tests for the parts-backed shared Search index.
//       A library cut into immutable parts at several sizes must produce the same SearchState as one whole SearchIndex
//       of the same tracks and as the replaced matcher oracle, for one-, two-, three-and-more-character queries, misses,
//       folder matches, ties across parts and more matches than the result limit.
// Why:  The owner chose immutable parts on 2026-12-20 and the second reader found that the measuring program never
//       checked the parts search against a whole index; these tests are the equality guard.
use std::hint::black_box;
use std::time::{
    Duration,
    Instant,
};

use super::*;
use crate::scale_library_tests;
use crate::search_index::SearchIndex;
use crate::search_index_batch::prepare_batch;
use crate::search_results::oracle::oracle_search_library;
use crate::search_results::{
    SEARCH_RESULT_LIMIT,
    SearchResultKind,
    SearchState,
};
use crate::track::Track;

// What: The desktop feed's batch size.
// Why: One of the two batch sizes the apps use; a library just over it splits into two parts.
const DESKTOP_FEED_BATCH: usize = 10_000;
// What: The Android loader's batch size.
// Why: The other app batch size; a library just over it splits into two parts.
const ANDROID_BATCH: usize = 65_536;

// What: Generated library names, deterministic and varied enough for matching, folders, accents and ties.
// Why: Equality must hold on realistic names, not only hand-picked ones.
fn generated_names(count: usize) -> Vec<String> {
    // Folder names cover Latin, accented, kana and the Unfiled rule.
    const FOLDERS: &[&str] = &[
        "Camellia",
        "Café",
        "藍月",
        "Kaleidoscope",
        "Kalimba",
        "Mötley",
        "Zed",
    ];
    // Titles cover one-, two- and more-character matches, accents and equal lengths.
    const TITLES: &[&str] = &[
        "Kalimba Song",
        "Kalorama",
        "Kale",
        "カラス",
        "kalamata",
        "Kal",
        "Camera",
        "Live at Kal",
        "Quiet Rain",
        "Éclat",
    ];
    // Build one unique display path per position.
    let mut names: Vec<String> = Vec::with_capacity(count);
    for position in 0..count {
        // Every so often add the root-level track that lists the root group as a folder.
        if position % 257 == 0 && position > 0 {
            names.push("Unfiled/".to_string());
            continue;
        }
        // Pick a folder and a title from the fixed lists.
        let folder: &str = FOLDERS[position % FOLDERS.len()];
        let album: usize = (position / 17) % 12;
        let title: &str = TITLES[(position / 5) % TITLES.len()];
        // Keep a loose root track for part of the library and a dot-prefixed Unfiled folder for part of it.
        if position % 97 == 0 {
            names.push(format!("Root {position:07} {title}.flac"));
        } else if folder == "Café" && position % 2 == 0 {
            names.push(format!(
                "./Unfiled {position:07}/Album {album:02}/{title}.flac"
            ));
        } else if folder == "藍月" && position % 2 == 0 {
            names.push(format!("./Unfiled/Dot {position:07} {title}.flac"));
        } else if folder == "Kaleidoscope" && position % 3 == 0 {
            names.push(format!("Unfiled/Real {position:07} {title}.flac"));
        } else {
            names.push(format!(
                "{folder}/Album {album:02}/{position:07} {title}.flac"
            ));
        }
    }
    return names;
}

// What: Tracks with library URIs for the oracle search.
// Why: The oracle takes Track values while the index takes display paths.
fn tracks_of(names: &[String]) -> Vec<Track> {
    return names
        .iter()
        .enumerate()
        .map(|(position, name)| {
            return Track {
                uri: format!("u{position}"),
                display_path: name.clone(),
            };
        })
        .collect();
}

// What: A whole index built from all names in one batch.
// Why: The parts search must equal one whole index of the same tracks.
fn whole_index_of(names: &[String]) -> SearchIndex {
    let mut whole: SearchIndex = SearchIndex::new(1);
    whole.append(prepare_batch(names));
    return whole;
}

// What: Appends names to a parts index in the given cyclic batch sizes, expecting the current count each time.
// Why: Every part boundary in the tests is produced by the same public append a real caller uses.
fn fill_parts(
    parts: &SearchIndexParts,
    names: &[String],
    sizes: &[usize],
) {
    // Walk the names in cycles of the requested batch sizes.
    let mut position: usize = 0;
    let mut size_index: usize = 0;
    while position < names.len() {
        let wanted: usize = sizes[size_index % sizes.len()];
        assert!(wanted > 0, "batch sizes must be positive");
        let end: usize = (position + wanted).min(names.len());
        let accepted: bool = parts.append(1, position, prepare_batch(&names[position..end]));
        assert!(
            accepted,
            "append at {position} with expected count {position} must be accepted"
        );
        position = end;
        size_index += 1;
    }
}

// What: Compares one query across parts, the whole index and the oracle.
// Why: Every equality check must hold against both references at once.
fn assert_parts_equal(
    parts: &SearchIndexParts,
    whole: &SearchIndex,
    tracks: &[Track],
    query: &str,
    context: &str,
) {
    let expected_whole: SearchState = whole.search(query);
    let expected_oracle: SearchState = oracle_search_library(query, tracks, true);
    let actual: SearchState = parts.search(query);
    assert_eq!(
        actual, expected_whole,
        "{context}: parts differ from the whole index for {query:?}"
    );
    assert_eq!(
        actual, expected_oracle,
        "{context}: parts differ from the oracle for {query:?}"
    );
}

// What: Compares one query on the forced parallel parts path against the sequential parts path, the whole index and the oracle.
// Why:  The small parity libraries never reach the production threshold, so a low threshold proves the parallel parts path itself.
fn assert_parallel_parts_equal(
    parts: &SearchIndexParts,
    whole: &SearchIndex,
    tracks: &[Track],
    query: &str,
    context: &str,
) {
    let expected_whole: SearchState = whole.search(query);
    let expected_oracle: SearchState = oracle_search_library(query, tracks, true);
    let sequential: SearchState = parts.search_with(query, usize::MAX);
    let parallel: SearchState = parts.search_with(query, 1);
    assert_eq!(
        parallel, sequential,
        "{context}: parallel parts differ from sequential parts for {query:?}"
    );
    assert_eq!(
        parallel, expected_whole,
        "{context}: parallel parts differ from the whole index for {query:?}"
    );
    assert_eq!(
        parallel, expected_oracle,
        "{context}: parallel parts differ from the oracle for {query:?}"
    );
}

// What: A direct check that both apps' parts index finds a word after any sign between words,
//       and a word opened by an apostrophe, while keeping an apostrophe after a letter inside its word.
// Why:  Issue #7340 reported `roll` missing in `Rock&Roll` and `two` missing in `One+Two`,
//       and the parts index is the search path the desktop and Android apps use.
#[test]
fn parts_search_finds_words_after_signs_and_apostrophes_opening_words() {
    let names: Vec<String> = vec!["Rock&Roll.flac".to_string(), "One+Two.flac".to_string()];
    let parts: SearchIndexParts = SearchIndexParts::new(1);
    assert!(parts.append(1, 0, prepare_batch(&names)));
    for (query, expected) in [("roll", vec!["Rock&Roll"]), ("two", vec!["One+Two"])] {
        let state: SearchState = parts.search(query);
        let result_names: Vec<&str> = match &state {
            SearchState::Results {
                items,
                ..
            } => items.iter().map(|item| return item.name.as_str()).collect(),
            other => panic!("expected results for {query:?}, got {other:?}"),
        };
        assert_eq!(result_names, expected, "parts search {query:?}");
    }
    let mut apostrophe_names: Vec<String> = Vec::new();
    for apostrophe in ['\'', '\u{2018}', '\u{2019}', '\u{02BC}'] {
        apostrophe_names.push(format!("Don{apostrophe}t.flac"));
        apostrophe_names.push(format!("{apostrophe}Till I Collapse.flac"));
        apostrophe_names.push(format!("{apostrophe}Round Midnight.flac"));
        apostrophe_names.push(format!("Rock {apostrophe}n{apostrophe} Roll.flac"));
    }
    let apostrophe_parts: SearchIndexParts = SearchIndexParts::new(1);
    assert!(apostrophe_parts.append(1, 0, prepare_batch(&apostrophe_names)));
    let state: SearchState = apostrophe_parts.search("t");
    let result_names: Vec<&str> = match &state {
        SearchState::Results {
            items,
            ..
        } => items.iter().map(|item| return item.name.as_str()).collect(),
        other => panic!("expected results for \"t\", got {other:?}"),
    };
    let mut sorted_actual: Vec<&str> = result_names;
    sorted_actual.sort_unstable();
    let mut sorted_expected: Vec<&str> = vec![
        "'Till I Collapse",
        "‘Till I Collapse",
        "’Till I Collapse",
        "ʼTill I Collapse",
    ];
    sorted_expected.sort_unstable();
    assert_eq!(
        sorted_actual, sorted_expected,
        "an apostrophe after a letter keeps Don't whole while opening Till"
    );
    for (query, expected) in [
        (
            "till",
            vec![
                "'Till I Collapse",
                "‘Till I Collapse",
                "’Till I Collapse",
                "ʼTill I Collapse",
            ],
        ),
        (
            "round",
            vec![
                "'Round Midnight",
                "‘Round Midnight",
                "’Round Midnight",
                "ʼRound Midnight",
            ],
        ),
        (
            "n",
            vec![
                "Rock 'n' Roll",
                "Rock ‘n‘ Roll",
                "Rock ’n’ Roll",
                "Rock ʼnʼ Roll",
            ],
        ),
    ] {
        let state: SearchState = apostrophe_parts.search(query);
        let result_names: Vec<&str> = match &state {
            SearchState::Results {
                items,
                ..
            } => items.iter().map(|item| return item.name.as_str()).collect(),
            other => panic!("expected results for {query:?}, got {other:?}"),
        };
        let mut sorted_expected: Vec<&str> = expected;
        sorted_expected.sort_unstable();
        let mut sorted_actual: Vec<&str> = result_names;
        sorted_actual.sort_unstable();
        assert_eq!(sorted_actual, sorted_expected, "parts search {query:?}");
    }
}

// What: The queries every generated library is checked with.
// Why: They cover one character, two, three and more, folder matches, misses and blank queries.
const GENERATED_QUERIES: &[&str] = &[
    "k",
    "ka",
    "kal",
    "kalimba",
    "kaleidoscope",
    "camellia",
    "café",
    "unfiled",
    "album 03",
    "Live",
    "カラス",
    "éclat",
    "qzxjvk",
    "  ",
    "",
];

// What: Every cut size of a generated library gives the whole index's and the oracle's answer.
// Why: One part, one track per part and uneven parts must all stay equal for every query shape.
#[test]
fn generated_libraries_cut_into_parts_match_the_whole_index_and_the_oracle() {
    let count: usize = if cfg!(debug_assertions) { 300 } else { 800 };
    let names: Vec<String> = generated_names(count);
    let tracks: Vec<Track> = tracks_of(&names);
    let whole: SearchIndex = whole_index_of(&names);
    // One part, one track per part, an uneven repeating cut, and the unequal and many-part shapes this round adds.
    let tenth: usize = count / 10;
    let twenty_fifth: usize = count / 25;
    let hundredth: usize = count / 100;
    let cuts: Vec<(&str, Vec<usize>)> = vec![
        ("one part", vec![names.len()]),
        ("one track per part", vec![1]),
        ("uneven parts", vec![1, 17, 3, 40, 2, 9]),
        (
            "one large part with one small one",
            vec![count - tenth, tenth],
        ),
        (
            "parts falling by a factor of four",
            vec![
                16 * twenty_fifth,
                4 * twenty_fifth,
                4 * twenty_fifth,
                twenty_fifth,
            ],
        ),
        ("many small parts", vec![hundredth; 100]),
    ];
    for (label, sizes) in cuts {
        // Build one parts index for this cut and check its count and generation.
        let parts: SearchIndexParts = SearchIndexParts::new(1);
        fill_parts(&parts, &names, &sizes);
        assert_eq!(parts.track_count(), names.len(), "{label}: track count");
        assert_eq!(parts.generation(), 1, "{label}: generation");
        for query in GENERATED_QUERIES {
            assert_parts_equal(&parts, &whole, &tracks, query, label);
        }
    }
}

// What: The two app batch sizes cut a generated library into parts that still equal the whole index and the oracle.
// Why: 10,000 and 65,536 names are the batch boundaries the desktop and Android feeds use.
#[test]
fn parts_at_the_two_app_batch_sizes_match_the_whole_index_and_the_oracle() {
    // A desktop-sized library just over one 10,000-name batch.
    let desktop_count: usize = DESKTOP_FEED_BATCH + 137;
    let desktop_names: Vec<String> = generated_names(desktop_count);
    let desktop_tracks: Vec<Track> = tracks_of(&desktop_names);
    let desktop_whole: SearchIndex = whole_index_of(&desktop_names);
    let desktop_parts: SearchIndexParts = SearchIndexParts::new(1);
    fill_parts(&desktop_parts, &desktop_names, &[DESKTOP_FEED_BATCH]);
    for query in ["k", "ka", "kal", "camellia", "qzxjvk"] {
        assert_parts_equal(
            &desktop_parts,
            &desktop_whole,
            &desktop_tracks,
            query,
            "desktop batch size",
        );
    }
    // An Android-sized library just over one 65,536-name batch.
    let android_count: usize = ANDROID_BATCH + 259;
    let android_names: Vec<String> = generated_names(android_count);
    let android_tracks: Vec<Track> = tracks_of(&android_names);
    let android_whole: SearchIndex = whole_index_of(&android_names);
    let android_parts: SearchIndexParts = SearchIndexParts::new(1);
    fill_parts(&android_parts, &android_names, &[ANDROID_BATCH]);
    for query in ["k", "ka", "kal", "camellia", "qzxjvk"] {
        assert_parts_equal(
            &android_parts,
            &android_whole,
            &android_tracks,
            query,
            "android batch size",
        );
    }
}

// What: Ties in the result order that fall in different parts still equal the whole index and the oracle.
// Why: Equal titles and equal lengths must break on the display path and then library position across part boundaries.
#[test]
fn ties_spanning_parts_match_the_whole_index_and_the_oracle() {
    // Four equal titles in different folders and one duplicate display path tie in the last key.
    let names: Vec<String> = vec![
        "B/x.flac".to_string(),
        "A/x.flac".to_string(),
        "C/x.flac".to_string(),
        "A/x.flac".to_string(),
        "D/x.flac".to_string(),
    ];
    let tracks: Vec<Track> = tracks_of(&names);
    let whole: SearchIndex = whole_index_of(&names);
    for sizes in [vec![1], vec![2, 1, 2], vec![3, 2]] {
        let parts: SearchIndexParts = SearchIndexParts::new(1);
        fill_parts(&parts, &names, &sizes);
        for query in ["x", "xa", "a", "b", "folder"] {
            assert_parts_equal(&parts, &whole, &tracks, query, "ties across parts");
        }
    }
}

// What: The Unfiled folder rule and the root-level group are merged across parts.
// Why: A folder named Unfiled becomes listed only when another part has a nested or prefixed track,
// and the root-level group becomes listed only when one part has a root track and another has an Unfiled/ root track.
#[test]
fn folder_rules_merge_across_parts_like_one_whole_index() {
    let names: Vec<String> = vec![
        "./Unfiled/Dot.flac".to_string(),
        "Plain.flac".to_string(),
        "Unfiled/Real.flac".to_string(),
        "Unfiled/".to_string(),
        "Other/カラ.flac".to_string(),
    ];
    let tracks: Vec<Track> = tracks_of(&names);
    let whole: SearchIndex = whole_index_of(&names);
    for sizes in [vec![1], vec![2, 1, 1, 1], vec![5], vec![1, 4]] {
        let parts: SearchIndexParts = SearchIndexParts::new(1);
        fill_parts(&parts, &names, &sizes);
        for query in ["unfiled", "plain", "other", "カラ", "dot", "real"] {
            assert_parts_equal(&parts, &whole, &tracks, query, "folder rules across parts");
        }
    }
}

// What: A tie of far more songs than the result limit, large enough to be ordered on several threads.
// Why:  Every title has one length and one tier, so only the collation and the path order them;
//       the rows must be the oracle's, which sorts every match.
#[test]
fn a_tie_too_large_for_one_thread_orders_as_the_oracle() {
    // Titles that differ in case and accent collate as equal, so their paths decide between them.
    let words: [&str; 4] = ["Track", "TRACK", "Tráck", "track"];
    let mut names: Vec<String> = Vec::new();
    for number in 0..40_000_usize {
        // The scramble makes the library order differ from the result order; the folders repeat titles.
        let title: usize = number.wrapping_mul(7_919) % 3_000;
        names.push(format!(
            "Folder {:03}/{} {title:04}.flac",
            number % 97,
            words[number % words.len()]
        ));
    }
    let tracks: Vec<Track> = tracks_of(&names);
    let whole: SearchIndex = whole_index_of(&names);
    let parts: SearchIndexParts = SearchIndexParts::new(1);
    fill_parts(&parts, &names, &[10_000]);
    for query in ["track", "tr", "t", "track 0001"] {
        assert_parts_equal(&parts, &whole, &tracks, query, "a large tie");
    }
}

// What: More matches than the result limit are cut in the same order across parts as on one whole index.
// Why: Truncation and the exact best five hundred must be equal when matches spread over parts and later parts hold stronger rows.
#[test]
fn more_matches_than_the_limit_span_parts_and_cut_equally() {
    // Seven hundred tracks all matching "x"; later parts hold shorter titles, so the best rows come from later parts.
    let mut names: Vec<String> = Vec::new();
    for number in 0..700_usize {
        let length: usize = 1 + (700 - number) / 10;
        let padding: String = "a".repeat(length);
        names.push(format!(
            "Folder {:02}/x{number:04}{padding}.flac",
            number % 13
        ));
    }
    let tracks: Vec<Track> = tracks_of(&names);
    let whole: SearchIndex = whole_index_of(&names);
    // Split the library so the stronger rows sit in later parts.
    let sizes: [usize; 4] = [50, 150, 200, 300];
    let parts: SearchIndexParts = SearchIndexParts::new(1);
    fill_parts(&parts, &names, &sizes);
    for query in ["x", "xa", "folder", "folder 12"] {
        assert_parts_equal(
            &parts,
            &whole,
            &tracks,
            query,
            "more matches than the limit",
        );
    }
    match parts.search("x") {
        SearchState::Results {
            items,
            truncated,
        } => {
            assert_eq!(
                items.len(),
                SEARCH_RESULT_LIMIT,
                "rows are capped at the limit"
            );
            assert!(truncated, "the cap cut a longer match list");
        }
        other => panic!("expected results, got {other:?}"),
    }
}

// What: A snapshot grows by appends and matches the whole index and oracle after each batch.
// Why: A search must see every track of one consistent snapshot, with no stale or missing rows between appends.
#[test]
fn growing_parts_match_the_whole_index_and_the_oracle_after_each_append() {
    let names: Vec<String> = generated_names(180);
    let parts: SearchIndexParts = SearchIndexParts::new(9);
    let mut whole: SearchIndex = SearchIndex::new(9);
    let batch_sizes: [usize; 4] = [1, 23, 5, 41];
    let mut position: usize = 0;
    let mut batch_index: usize = 0;
    while position < names.len() {
        let end: usize = (position + batch_sizes[batch_index % batch_sizes.len()]).min(names.len());
        let batch: PreparedBatch = prepare_batch(&names[position..end]);
        // The whole index receives the same batch, and the parts index accepts it at the same count.
        whole.append(prepare_batch(&names[position..end]));
        assert!(
            parts.append(9, position, batch),
            "an append at {position} with expected count {position} is accepted"
        );
        position = end;
        batch_index += 1;
        let so_far: Vec<Track> = tracks_of(&names[..position]);
        assert_eq!(parts.track_count(), position, "track count after append");
        for query in ["k", "ka", "kal", "camellia", "unfiled", "qzxjvk", ""] {
            assert_parts_equal(
                &parts,
                &whole,
                &so_far,
                query,
                &format!("after {position} tracks"),
            );
        }
    }
    assert_eq!(
        parts.generation(),
        9,
        "the generation survives every append"
    );
}

// What: An append with a wrong expected track count is refused and changes nothing.
// Why: Two callers' appends could otherwise interleave batch by batch and shift every track's position with no error.
#[test]
fn append_refuses_a_wrong_expected_track_count_and_leaves_the_library_as_it_was() {
    let parts: SearchIndexParts = SearchIndexParts::new(7);
    // An empty library refuses a non-zero expected count.
    let first_batch: Vec<String> = vec!["Alpha/one.flac".to_string(), "Beta/two.flac".to_string()];
    assert!(
        !parts.append(7, 1, prepare_batch(&first_batch)),
        "a non-zero expected count on an empty library is refused"
    );
    assert_eq!(
        parts.track_count(),
        0,
        "the refused append leaves an empty library"
    );
    assert_eq!(parts.search("one"), SearchState::EmptyInventory);
    // The correct count is accepted.
    assert!(
        parts.append(7, 0, prepare_batch(&first_batch)),
        "the expected count zero is accepted on an empty library"
    );
    assert_eq!(
        parts.track_count(),
        2,
        "the accepted append adds both tracks"
    );
    let whole_two: SearchIndex = {
        let mut index: SearchIndex = SearchIndex::new(7);
        index.append(prepare_batch(&first_batch));
        index
    };
    let before: SearchState = parts.search("two");
    assert_eq!(
        before,
        whole_two.search("two"),
        "the accepted library searches as the whole index"
    );
    // A wrong count is refused and leaves count, generation and search answer unchanged.
    let stray: Vec<String> = vec!["Gamma/three.flac".to_string()];
    assert!(
        !parts.append(7, 1, prepare_batch(&stray)),
        "expected count one for two tracks is refused"
    );
    assert!(
        !parts.append(7, 3, prepare_batch(&stray)),
        "expected count three for two tracks is refused"
    );
    assert_eq!(
        parts.track_count(),
        2,
        "the count is unchanged after refusals"
    );
    assert_eq!(
        parts.generation(),
        7,
        "the generation is unchanged after refusals"
    );
    assert_eq!(
        parts.search("two"),
        before,
        "the search answer is unchanged after refusals"
    );
    assert_eq!(
        parts.search("three"),
        SearchState::NoMatch("three".to_string()),
        "the refused track is not searchable"
    );
    // The next append with the current count succeeds and searches as the whole index of three tracks.
    assert!(
        parts.append(7, 2, prepare_batch(&stray)),
        "expected count two is accepted after two tracks"
    );
    assert_eq!(parts.track_count(), 3, "the third track is added");
    let mut all: Vec<String> = first_batch;
    all.extend(stray);
    let whole_three: SearchIndex = whole_index_of(&all);
    for query in ["k", "alpha", "two", "three", "gamma"] {
        assert_eq!(
            parts.search(query),
            whole_three.search(query),
            "the library after the accepted append searches as the whole index for {query:?}"
        );
    }
}

// What: Two appends that both expect zero tracks let exactly one publish a part.
// Why: The compare-and-swap publishes one part against the old list, and the losing writer is refused on its recount.
#[test]
fn concurrent_appends_with_the_same_expected_count_let_one_part_win() {
    // Two different one-batch libraries, both expecting the empty library.
    let left: Vec<String> = vec!["Left/one.flac".to_string(), "Left/two.flac".to_string()];
    let right: Vec<String> = vec!["Right/three.flac".to_string()];
    let parts: SearchIndexParts = SearchIndexParts::new(1);
    // Start both writers together so they contend for the same old snapshot.
    let barrier = std::sync::Barrier::new(2);
    let (left_result, right_result) = std::thread::scope(|scope| {
        let left_parts = &parts;
        let left_batch = &left;
        let left_barrier = &barrier;
        let left_handle = scope.spawn(move || {
            left_barrier.wait();
            return left_parts.append(1, 0, prepare_batch(left_batch.as_slice()));
        });
        let right_parts = &parts;
        let right_batch = &right;
        let right_barrier = &barrier;
        let right_handle = scope.spawn(move || {
            right_barrier.wait();
            return right_parts.append(1, 0, prepare_batch(right_batch.as_slice()));
        });
        let right_result = right_handle.join().expect("right writer finishes");
        let left_result = left_handle.join().expect("left writer finishes");
        return (left_result, right_result);
    });
    assert_ne!(
        left_result, right_result,
        "exactly one writer publishes when both expect zero tracks"
    );
    let winning: &Vec<String> = if left_result { &left } else { &right };
    assert_eq!(
        parts.track_count(),
        winning.len(),
        "only the winning batch is in the library"
    );
    let whole: SearchIndex = whole_index_of(winning);
    for query in ["left", "right", "one", "three", "k"] {
        assert_eq!(
            parts.search(query),
            whole.search(query),
            "the library holds the winning batch for {query:?}"
        );
    }
}

// What: A compiled check that the shared parts index can cross threads as UniFFI will require.
// Why: The whole shape exists to be shared between app threads without a concurrency guard.
#[test]
fn shared_parts_index_is_send_and_sync() {
    // This function only compiles when its type parameter is both Send and Sync.
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<SearchIndexParts>();
}

// What: A forced parallel parts scan with fewer parts than scan threads equals the sequential scan, the whole index and the oracle.
// Why:  With one, two or three parts some workers must shrink or disappear rather than invent empty groups or drop a part.
#[test]
fn parallel_parts_scan_with_fewer_parts_than_threads_matches_the_whole_index_and_the_oracle() {
    let names: Vec<String> = generated_names(600);
    let tracks: Vec<Track> = tracks_of(&names);
    let whole: SearchIndex = whole_index_of(&names);
    for sizes in [vec![600], vec![350, 250], vec![200, 200, 200]] {
        let parts: SearchIndexParts = SearchIndexParts::new(1);
        fill_parts(&parts, &names, &sizes);
        for query in ["ka", "kal", "kaleidoscope", "café", "カラス"] {
            assert_parallel_parts_equal(&parts, &whole, &tracks, query, "fewer parts than threads");
        }
    }
}

// What: A forced parallel parts scan with one large part among many small ones equals the sequential scan, the whole index and the oracle.
// Why:  One large part at the start, middle or end must join its group with every small part around it without losing candidates.
#[test]
fn parallel_parts_scan_with_one_large_part_among_many_small_ones_matches_the_whole_index_and_the_oracle()
 {
    let names: Vec<String> = generated_names(650);
    let tracks: Vec<Track> = tracks_of(&names);
    let whole: SearchIndex = whole_index_of(&names);
    let mut large_first: Vec<usize> = vec![600];
    large_first.extend(vec![1; 50]);
    let mut large_last: Vec<usize> = vec![1; 50];
    large_last.push(600);
    let mut large_middle: Vec<usize> = vec![1; 25];
    large_middle.push(600);
    large_middle.extend(vec![1; 25]);
    for sizes in [large_first, large_last, large_middle] {
        let parts: SearchIndexParts = SearchIndexParts::new(1);
        fill_parts(&parts, &names, &sizes);
        for query in ["ka", "kal", "kaleidoscope"] {
            assert_parallel_parts_equal(
                &parts,
                &whole,
                &tracks,
                query,
                "one large part among many small ones",
            );
        }
    }
}

// What: A forced parallel parts scan over one large part with one small one, four parts falling by a factor of four and many small parts
//       equals the sequential scan, the whole index and the oracle.
// Why:  The multi-threaded scan shares candidate work instead of part count, so it splits a large part and groups small parts without changing results.
#[test]
fn parallel_parts_scan_with_unequal_and_many_parts_matches_the_whole_index_and_the_oracle() {
    let names: Vec<String> = generated_names(600);
    let tracks: Vec<Track> = tracks_of(&names);
    let whole: SearchIndex = whole_index_of(&names);
    let twenty_fifth: usize = names.len() / 25;
    let shapes: Vec<(&str, Vec<usize>)> = vec![
        ("one large part with one small one", vec![540, 60]),
        (
            "parts falling by a factor of four",
            vec![
                16 * twenty_fifth,
                4 * twenty_fifth,
                4 * twenty_fifth,
                twenty_fifth,
            ],
        ),
        ("many small parts", vec![names.len() / 100; 100]),
    ];
    for (label, sizes) in shapes {
        let parts: SearchIndexParts = SearchIndexParts::new(1);
        fill_parts(&parts, &names, &sizes);
        for query in ["ka", "kal", "kaleidoscope", "café", "カラス"] {
            assert_parallel_parts_equal(&parts, &whole, &tracks, query, label);
        }
    }
}

// What: A forced parallel parts scan where some parts have no matching tracks equals the sequential scan, the whole index and the oracle.
// Why:  A part may have no bucket key for a term or a bucket with no match, and both must leave its group's candidates empty without shifting another part.
#[test]
fn parallel_parts_scan_when_a_part_has_no_match_matches_the_whole_index_and_the_oracle() {
    let names: Vec<String> = vec![
        "Zed/one.flac".to_string(),
        "Quiet/rain.flac".to_string(),
        "Kaleidoscope/kalimba.flac".to_string(),
        "Kalorama/kale.flac".to_string(),
        "Camera/camera.flac".to_string(),
        "Kazoo/kazoo.flac".to_string(),
    ];
    let tracks: Vec<Track> = tracks_of(&names);
    let whole: SearchIndex = whole_index_of(&names);
    let sizes: [usize; 4] = [2, 2, 1, 1];
    let parts: SearchIndexParts = SearchIndexParts::new(1);
    fill_parts(&parts, &names, &sizes);
    for query in ["ka", "kal", "camera", "café"] {
        assert_parallel_parts_equal(&parts, &whole, &tracks, query, "a part has no match");
    }
}

// What: A folder result and a track result with equal keys sort by kind across parts.
// Why: Selection breaks the last tie by folder before track, and the kind flag must survive part offsets.
#[test]
fn a_folder_precedes_an_equal_track_across_parts_matches_the_whole_index() {
    let names: Vec<String> = vec!["Cam.flac".to_string(), "Cam/Other.flac".to_string()];
    let tracks: Vec<Track> = tracks_of(&names);
    let whole: SearchIndex = whole_index_of(&names);
    let parts: SearchIndexParts = SearchIndexParts::new(1);
    fill_parts(&parts, &names, &[1]);
    assert_parts_equal(
        &parts,
        &whole,
        &tracks,
        "cam",
        "folder before equal track across parts",
    );
    match parts.search("cam") {
        SearchState::Results {
            items,
            ..
        } => {
            assert_eq!(
                items[0].kind,
                SearchResultKind::Folder,
                "folder result is first"
            );
            assert_eq!(
                items[1].kind,
                SearchResultKind::Track,
                "track result follows"
            );
        }
        other => panic!("expected results, got {other:?}"),
    }
}

// What: The median of a list of finite timings.
// Why: The measurement summarizes repeated pairs by their middle value rather than one outlier.
fn median_f64(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    let middle: usize = values.len() / 2;
    if values.len() % 2 == 1 {
        return values[middle];
    }
    return (values[middle - 1] + values[middle]) / 2.0;
}

// What: Builds a parts index from one whole library cut into the given consecutive part sizes.
// Why: Every measured shape is produced by the public append a real caller uses, and the sizes must cover every name exactly once.
fn parts_with_sizes(
    names: &[String],
    sizes: &[usize],
) -> SearchIndexParts {
    let expected_total: usize = sizes.iter().sum();
    assert_eq!(
        expected_total,
        names.len(),
        "the part sizes cover every name of the library"
    );
    let parts: SearchIndexParts = SearchIndexParts::new_with_merge_set_size(1, None);
    let mut position: usize = 0;
    for &size in sizes {
        let end: usize = position + size;
        assert!(
            parts.append(1, position, prepare_batch(&names[position..end])),
            "the parts index accepts the part of {size} names at {position}"
        );
        position = end;
    }
    assert_eq!(
        parts.track_count(),
        names.len(),
        "the parts index holds every name"
    );
    return parts;
}

// What: Builds the one-million-name generated library in the shapes this round measures beside one whole index,
//       then times the five queries in alternating arm order, with a whole-index control repeat in each pair,
//       and prints each pair plus its shape-and-query summary of ratio range and difference against the control's spread.
// Why:  A person compares searches over parts of unequal or many sizes with the whole index at the scale the apps load,
//       the control repeat shows the spread an unchanged arm has in the same round,
//       and the test is ignored by default because it builds a million names and allocates hundreds of megabytes.
#[test]
#[ignore = "builds a million generated names; run alone in release to compare parts with the whole index"]
fn parts_search_against_whole_index_at_one_million_tracks() {
    // The crate's scale generator makes 1,000 artists of 1,000 tracks.
    let library = scale_library_tests::build_library(1000, 1000);
    let names: Vec<String> = library.names;
    assert_eq!(names.len(), 1_000_000, "one million generated names");
    // Build the whole index once from the 65,536-name batches, so every part shape shares the same control.
    let mut whole: SearchIndex = SearchIndex::new(1);
    let path_bytes: usize = names.iter().map(String::len).sum();
    whole.reserve(names.len(), path_bytes, path_bytes / 2);
    for chunk in names.chunks(ANDROID_BATCH) {
        whole.append(prepare_batch(chunk));
    }
    assert_eq!(
        whole.track_count(),
        names.len(),
        "the whole index holds every name"
    );
    // The shapes this round compares: one part, one large part with one small one, four unequal size tiers,
    // and equal parts at 16, 100 and 400.
    let shapes: Vec<(&str, Vec<usize>)> = vec![
        ("one-part", vec![1_000_000]),
        ("one-large-one-small", vec![990_000, 10_000]),
        ("four-size-tiers", vec![640_000, 160_000, 160_000, 40_000]),
        ("16-equal-parts", vec![62_500; 16]),
        ("100-equal-parts", vec![10_000; 100]),
        ("400-equal-parts", vec![2_500; 400]),
    ];
    // The five queries the crate's parts measurement compares, including one with no match.
    let queries: [&str; 5] = ["k", "ka", "kal", "Beltekli", "qzxjvk"];
    let rounds: usize = 5;
    // Alternate which arm runs first in each pair across every query, round and shape.
    let mut order_toggle: bool = false;
    for (label, sizes) in shapes {
        // Build this shape's parts from the same names at the requested sizes.
        let parts: SearchIndexParts = parts_with_sizes(&names, &sizes);
        assert_eq!(
            parts.track_count(),
            names.len(),
            "{label}: the parts index holds every name"
        );
        // Each query keeps its paired timings so the shape-and-query summary can be printed after the rounds.
        let mut pairs_by_query: Vec<Vec<(f64, f64, f64)>> = vec![Vec::new(); queries.len()];
        for round in 0..rounds {
            for (query_index, query) in queries.iter().enumerate() {
                // Alternate which arm runs first in each pair.
                order_toggle = !order_toggle;
                let whole_first: bool = order_toggle;
                let (whole_time, control_time, parts_time, whole_state, parts_state) =
                    if whole_first {
                        let started_whole: Instant = Instant::now();
                        let whole_state = black_box(whole.search(query));
                        let whole_time: Duration = started_whole.elapsed();
                        let started_control: Instant = Instant::now();
                        let _control_state = black_box(whole.search(query));
                        let control_time: Duration = started_control.elapsed();
                        let started_parts: Instant = Instant::now();
                        let parts_state = black_box(parts.search(query));
                        let parts_time: Duration = started_parts.elapsed();
                        (
                            whole_time,
                            control_time,
                            parts_time,
                            whole_state,
                            parts_state,
                        )
                    } else {
                        let started_parts: Instant = Instant::now();
                        let parts_state = black_box(parts.search(query));
                        let parts_time: Duration = started_parts.elapsed();
                        let started_whole: Instant = Instant::now();
                        let whole_state = black_box(whole.search(query));
                        let whole_time: Duration = started_whole.elapsed();
                        let started_control: Instant = Instant::now();
                        let _control_state = black_box(whole.search(query));
                        let control_time: Duration = started_control.elapsed();
                        (
                            whole_time,
                            control_time,
                            parts_time,
                            whole_state,
                            parts_state,
                        )
                    };
                assert_eq!(
                    parts_state, whole_state,
                    "{label} round {round}: parts and the whole index answer {query:?} the same"
                );
                let whole_ms: f64 = whole_time.as_secs_f64() * 1000.0;
                let control_ms: f64 = control_time.as_secs_f64() * 1000.0;
                let parts_ms: f64 = parts_time.as_secs_f64() * 1000.0;
                pairs_by_query[query_index].push((whole_ms, control_ms, parts_ms));
                println!(
                    "pair shape={label} parts={} round={round} query={query:?} order={} whole_ms={whole_ms:.3} control_ms={control_ms:.3} parts_ms={parts_ms:.3} rows={}",
                    sizes.len(),
                    if whole_first {
                        "whole-first"
                    } else {
                        "parts-first"
                    },
                    match &parts_state {
                        SearchState::Results {
                            items,
                            ..
                        } => items.len(),
                        _ => 0,
                    }
                );
            }
        }
        // Summarize each query's ratios and paired difference against the spread the repeated whole-index control shows.
        for (query_index, query) in queries.iter().enumerate() {
            let pairs: &Vec<(f64, f64, f64)> = &pairs_by_query[query_index];
            let ratios: Vec<f64> = pairs
                .iter()
                .map(|&(whole_ms, _, parts_ms)| return parts_ms / whole_ms)
                .collect();
            let ratio_min: f64 = ratios.iter().copied().fold(f64::INFINITY, f64::min);
            let ratio_max: f64 = ratios.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let ratio_median: f64 = median_f64(ratios);
            let differences: Vec<f64> = pairs
                .iter()
                .map(|&(whole_ms, _, parts_ms)| return parts_ms - whole_ms)
                .collect();
            let difference_median: f64 = median_f64(differences);
            let control_differences: Vec<f64> = pairs
                .iter()
                .map(|&(whole_ms, control_ms, _)| return control_ms - whole_ms)
                .collect();
            let control_min: f64 = control_differences
                .iter()
                .copied()
                .fold(f64::INFINITY, f64::min);
            let control_max: f64 = control_differences
                .iter()
                .copied()
                .fold(f64::NEG_INFINITY, f64::max);
            let control_spread: f64 = control_max - control_min;
            let clears_control_spread: bool = difference_median.abs() > control_spread;
            println!(
                "summary shape={label} parts={} query={query:?} pairs={} median_ratio={ratio_median:.3} ratio_min={ratio_min:.3} ratio_max={ratio_max:.3} median_diff_ms={difference_median:.3} control_spread_ms={control_spread:.3} clears_control_spread={clears_control_spread}",
                sizes.len(),
                pairs.len()
            );
        }
    }
}
