// What: Equality, refusal, sharing, concurrency and scale tests for replacing, clearing and
//       path-swapping the parts-backed Search index.
// Why:  The desktop service and the Android surface need these operations on immutable parts;
//       these tests keep each published snapshot equal to a whole index and the oracle,
//       prove every writer refuses a lost race and prove the path swap shares unchanged titles and buckets.
use std::hint::black_box;
use std::sync::Arc;
use std::sync::Barrier;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::thread;
use std::time::{
    Duration,
    Instant,
};

use super::{
    prepare_clear,
    prepare_replace_library,
    prepare_replace_paths,
};
use crate::scale_library_tests;
use crate::search_index::SearchIndex;
use crate::search_index_batch::prepare_batch;
use crate::search_index_parts::{
    SearchIndexParts,
    append_next,
};
use crate::search_results::SearchState;
use crate::search_results::oracle::oracle_search_library;
use crate::track::Track;
use crate::track_entries::file_name_of;
use monochromatic_waiting_in_tests::A_HANG;

// What: The desktop feed's batch size, used for the 100-part layout.
// Why: One of the two app batch sizes the round compares.
const DESKTOP_FEED_BATCH: usize = 10_000;
// What: The Android loader's batch size, used for the 16-part layout.
// Why: The other app batch size the round compares.
const ANDROID_BATCH: usize = 65_536;

// What: Generated library names covering Latin, accented, kana, folders, root tracks and ties.
// Why: Equality must hold on realistic names, not only hand-picked ones.
fn generated_names(count: usize) -> Vec<String> {
    const FOLDERS: &[&str] = &[
        "Camellia",
        "Café",
        "藍月",
        "Kaleidoscope",
        "Kalimba",
        "Mötley",
        "Zed",
    ];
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
    let mut names: Vec<String> = Vec::with_capacity(count);
    for position in 0..count {
        if position % 257 == 0 && position > 0 {
            names.push("Unfiled/".to_string());
            continue;
        }
        let folder: &str = FOLDERS[position % FOLDERS.len()];
        let album: usize = (position / 17) % 12;
        let title: &str = TITLES[(position / 5) % TITLES.len()];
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

// What: Builds tracks with deterministic URIs from display paths for the oracle.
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

// What: Builds one whole index from all names in a single batch under generation one.
// Why: Every parts equality check compares with a whole index built fresh from the same tracks.
fn whole_index_of(names: &[String]) -> SearchIndex {
    let mut whole: SearchIndex = SearchIndex::new(1);
    if !names.is_empty() {
        whole.append(prepare_batch(names));
    }
    return whole;
}

// What: Fills a parts index with names under the given generation in cyclic batch sizes, expecting the current count.
// Why: Every part boundary in the tests is produced by the same public append a real caller uses.
fn fill_parts_in_generation(
    parts: &SearchIndexParts,
    generation: u64,
    names: &[String],
    sizes: &[usize],
) {
    let mut position: usize = 0;
    let mut size_index: usize = 0;
    while position < names.len() {
        let wanted: usize = sizes[size_index % sizes.len()];
        assert!(wanted > 0, "batch sizes must be positive");
        let end: usize = (position + wanted).min(names.len());
        let accepted: bool =
            parts.append(generation, position, prepare_batch(&names[position..end]));
        assert!(
            accepted,
            "append at {position} with generation {generation} and expected count {position} must be accepted"
        );
        position = end;
        size_index += 1;
    }
}

// What: Fills a parts index under generation one in cyclic batch sizes.
// Why: Most tests build their library in the default generation and only replacement changes it.
fn fill_parts(
    parts: &SearchIndexParts,
    names: &[String],
    sizes: &[usize],
) {
    fill_parts_in_generation(parts, 1, names, sizes);
}

// What: Builds paths that move every track to a new folder while keeping its file name and title.
// Why: A path swap whose folders all change proves folder tables follow the new paths across part boundaries.
fn moved_folder_names(names: &[String]) -> Vec<String> {
    return names
        .iter()
        .enumerate()
        .map(|(position, name)| {
            let file: &str = file_name_of(name);
            return match position % 11 {
                0 => format!("Unfiled/{file}"),
                1 => format!("Renamed{:02}/Album/{file}", position % 3),
                2 => file.to_string(),
                3 => format!("./Unfiled/Album/{file}"),
                _ => format!("Moved{:02}/{file}", position % 4),
            };
        })
        .collect();
}

// What: The queries every generated library is checked with.
// Why: They cover one character, two, three and more, folders, misses and blank queries.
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

// What: Queries that include the old and new folder names after a moved-folder swap.
// Why: A stale folder table shows either an old folder or a missing new one.
fn moved_folder_queries() -> Vec<String> {
    let mut queries: Vec<String> = GENERATED_QUERIES
        .iter()
        .map(|query| return query.to_string())
        .collect();
    for extra in ["moved00", "moved01", "renamed00", "renamed01", "renamed02"] {
        queries.push(extra.to_string());
    }
    return queries;
}

// What: Compares one query over parts, a whole index and the oracle.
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

// What: An append with a stale generation is refused beside the wrong track count and changes nothing.
// Why: A feeder of a replaced library must not land its late batch in the new generation.
#[test]
fn append_refuses_a_stale_generation_and_leaves_the_library_as_it_was() {
    let parts: SearchIndexParts = SearchIndexParts::new(5);
    let first: Vec<String> = vec!["Alpha/one.flac".to_string(), "Beta/two.flac".to_string()];
    assert!(
        parts.append(5, 0, prepare_batch(&first)),
        "an append with the current generation and count is accepted"
    );
    let before: SearchState = parts.search("two");
    let stray: Vec<String> = vec!["Gamma/three.flac".to_string()];
    assert!(
        !parts.append(4, 2, prepare_batch(&stray)),
        "a stale generation with the right track count is refused"
    );
    assert!(
        !parts.append(5, 1, prepare_batch(&stray)),
        "a stale count in the current generation is refused"
    );
    assert_eq!(
        parts.generation(),
        5,
        "a refused append keeps the generation"
    );
    assert_eq!(
        parts.track_count(),
        2,
        "a refused append keeps the track count"
    );
    assert_eq!(
        parts.search("two"),
        before,
        "a refused append keeps the search answer"
    );
    assert_eq!(
        parts.search("three"),
        SearchState::NoMatch("three".to_string()),
        "the refused track is not searchable"
    );
}

// What: A replacement library cut into parts at several sizes searches as a fresh whole index and the oracle.
// Why: Replacing a library must publish the same tracks, folders, ordering and one-character answers.
#[test]
fn replace_library_matches_fresh_index_and_oracle_across_part_cuts() {
    let count: usize = if cfg!(debug_assertions) { 200 } else { 400 };
    let old_names: Vec<String> = generated_names(count);
    let new_names: Vec<String> = generated_names(count + 60)
        .iter()
        .enumerate()
        .map(|(position, name)| return format!("Replaced{:02}/{name}", position % 5))
        .collect();
    let new_tracks: Vec<Track> = tracks_of(&new_names);
    let whole_new: SearchIndex = whole_index_of(&new_names);
    let cuts: Vec<(&str, Vec<usize>)> = vec![
        ("one part", vec![old_names.len()]),
        ("one track per part", vec![1]),
        ("uneven parts", vec![1, 17, 3, 40, 2, 9]),
    ];
    for (label, sizes) in cuts {
        let parts: SearchIndexParts = SearchIndexParts::new(1);
        fill_parts(&parts, &old_names, &sizes);
        assert!(
            parts.replace_library(9, &new_names),
            "{label}: replacing the library publishes"
        );
        assert_eq!(
            parts.generation(),
            9,
            "{label}: the new generation is published"
        );
        assert_eq!(
            parts.track_count(),
            new_names.len(),
            "{label}: the new track count"
        );
        for query in GENERATED_QUERIES {
            assert_parts_equal(&parts, &whole_new, &new_tracks, query, label);
        }
    }
}

// What: Replacing with no tracks publishes an empty library that searches as a fresh empty index.
// Why: A rescan that finds nothing must still split no tracks and answer EmptyInventory.
#[test]
fn replace_library_with_no_paths_clears_the_library_under_the_new_generation() {
    let parts: SearchIndexParts = SearchIndexParts::new(1);
    let names: Vec<String> = vec!["Alpha/one.flac".to_string(), "Beta/two.flac".to_string()];
    fill_parts(&parts, &names, &[1]);
    let empty: Vec<String> = Vec::new();
    assert!(
        parts.replace_library(12, &empty),
        "replacing with an empty library publishes"
    );
    assert_eq!(parts.generation(), 12);
    assert_eq!(parts.track_count(), 0);
    assert_eq!(parts.search("alpha"), SearchState::EmptyInventory);
    assert_eq!(parts.search("  "), SearchState::EmptyQuery);
}

// What: A search racing replace_library sees the old library whole or the new one whole, never empty or mixed.
// Why: Replacing builds beside the old library and publishes in one step so the Search page never flickers empty.
#[test]
fn a_search_during_replace_library_sees_the_old_or_new_library_whole() {
    let count: usize = if cfg!(debug_assertions) { 1200 } else { 2500 };
    let old_names: Vec<String> = (0..count)
        .map(|position| return format!("Old{:02}/Track {position:05}.flac", position % 7))
        .collect();
    let new_names: Vec<String> = (0..count)
        .map(|position| return format!("New{:02}/Track {position:05}.flac", position % 5))
        .collect();
    let old_whole: SearchIndex = whole_index_of(&old_names);
    let new_whole: SearchIndex = whole_index_of(&new_names);
    let old_state: SearchState = old_whole.search("track");
    let new_state: SearchState = new_whole.search("track");
    assert_ne!(
        old_state, new_state,
        "the two libraries answer the query differently"
    );
    let parts: SearchIndexParts = SearchIndexParts::new(1);
    fill_parts(&parts, &old_names, &[300]);
    let (ready_tx, ready_rx) = mpsc::channel::<()>();
    let (observed_tx, observed_rx) = mpsc::channel::<bool>();
    let stop = AtomicBool::new(false);
    thread::scope(|scope| {
        let reader_parts = &parts;
        let reader_stop = &stop;
        let reader_old = &old_state;
        let reader_new = &new_state;
        let reader = scope.spawn(move || {
            assert_eq!(reader_parts.search("track"), *reader_old, "the reader starts on the old library");
            let _ready_sent = ready_tx.send(());
            while !reader_stop.load(Ordering::Acquire) {
                let state: SearchState = reader_parts.search("track");
                let is_old: bool = state == *reader_old;
                let is_new: bool = state == *reader_new;
                assert!(
                    is_old || is_new,
                    "a search between replacements saw neither the old nor the new whole library: {state:?}"
                );
                let _observed_sent = observed_tx.send(is_new);
            }
        });
        ready_rx
            .recv_timeout(A_HANG)
            .expect("the reader starts on the old library");
        let rounds: u64 = 8;
        for round in 0..rounds {
            let want_new: bool = round % 2 == 0;
            let target: &Vec<String> = if want_new { &new_names } else { &old_names };
            assert!(
                parts.replace_library(2 + round, target),
                "round {round}: replace_library publishes from the only writer"
            );
            let deadline: Instant = Instant::now() + A_HANG;
            loop {
                let remaining: Duration = deadline.saturating_duration_since(Instant::now());
                let seen_new: bool = observed_rx
                    .recv_timeout(remaining)
                    .expect("the reader observes the newly published library");
                if seen_new == want_new {
                    break;
                }
            }
        }
        stop.store(true, Ordering::Release);
        reader.join().expect("the reader finishes");
    });
}

// What: Clear publishes an empty library under the generation given on every part layout and matches a fresh empty index and the oracle.
// Why: Cleared libraries must report the new generation and answer the two empty states like a fresh index.
#[test]
fn clear_publishes_an_empty_library_under_the_generation_given() {
    let names: Vec<String> = generated_names(120);
    let empty_tracks: Vec<Track> = Vec::new();
    let cuts: Vec<(&str, Vec<usize>)> = vec![
        ("one part", vec![names.len()]),
        ("one track per part", vec![1]),
        ("uneven parts", vec![1, 17, 3, 40, 2, 9]),
    ];
    for (label, sizes) in cuts {
        let parts: SearchIndexParts = SearchIndexParts::new(1);
        fill_parts(&parts, &names, &sizes);
        assert!(parts.clear(77), "{label}: clear publishes");
        assert_eq!(
            parts.generation(),
            77,
            "{label}: the generation given is published"
        );
        assert_eq!(parts.track_count(), 0, "{label}: no track remains");
        let whole: SearchIndex = SearchIndex::new(77);
        for query in GENERATED_QUERIES {
            assert_parts_equal(&parts, &whole, &empty_tracks, query, label);
        }
    }
}

// What: A path swap moving tracks between folders matches a fresh index and the oracle on several part cuts.
// Why: Titles and buckets stay while paths, folder tables and one-character answers follow the new paths.
#[test]
fn path_swap_matches_fresh_index_and_oracle_across_part_cuts_and_folder_moves() {
    let count: usize = if cfg!(debug_assertions) { 300 } else { 800 };
    let old_names: Vec<String> = generated_names(count);
    let new_names: Vec<String> = moved_folder_names(&old_names);
    let new_tracks: Vec<Track> = tracks_of(&new_names);
    let whole_new: SearchIndex = whole_index_of(&new_names);
    let cuts: Vec<(&str, Vec<usize>)> = vec![
        ("one part", vec![old_names.len()]),
        ("one track per part", vec![1]),
        ("uneven parts", vec![1, 17, 3, 40, 2, 9]),
    ];
    for (label, sizes) in cuts {
        let parts: SearchIndexParts = SearchIndexParts::new(1);
        fill_parts(&parts, &old_names, &sizes);
        for character in ["a", "e", "k", "é"] {
            let _warmed = parts.search(character);
        }
        assert!(
            parts.replace_paths(1, &new_names),
            "{label}: the path swap publishes"
        );
        assert_eq!(
            parts.generation(),
            1,
            "{label}: a path swap keeps the generation"
        );
        assert_eq!(
            parts.track_count(),
            new_names.len(),
            "{label}: a path swap keeps the track count"
        );
        for query in moved_folder_queries() {
            assert_parts_equal(&parts, &whole_new, &new_tracks, &query, label);
        }
    }
}

// What: A swap that moves folders across part boundaries matches a fresh index and the oracle.
// Why: A track's new folder may exist only in another part's old range, so each part's folder table must be rebuilt.
#[test]
fn path_swap_crossing_part_boundaries_matches_fresh_index_and_oracle() {
    let old_names: Vec<String> = vec![
        "Alpha/a.flac".to_string(),
        "Alpha/b.flac".to_string(),
        "Beta/c.flac".to_string(),
        "Beta/d.flac".to_string(),
        "Gamma/e.flac".to_string(),
    ];
    let new_names: Vec<String> = vec![
        "Beta/a.flac".to_string(),
        "Gamma/b.flac".to_string(),
        "Alpha/c.flac".to_string(),
        "Beta/d.flac".to_string(),
        "Gamma/e.flac".to_string(),
    ];
    let new_tracks: Vec<Track> = tracks_of(&new_names);
    let whole_new: SearchIndex = whole_index_of(&new_names);
    for sizes in [vec![5], vec![1], vec![2, 2, 1], vec![2, 1, 2]] {
        let parts: SearchIndexParts = SearchIndexParts::new(1);
        fill_parts(&parts, &old_names, &sizes);
        assert!(
            parts.replace_paths(1, &new_names),
            "a swap across part boundaries publishes"
        );
        for query in ["alpha", "beta", "gamma", "a", "b", "c", "d", "e", "flac"] {
            assert_parts_equal(
                &parts,
                &whole_new,
                &new_tracks,
                query,
                "crossing part boundaries",
            );
        }
    }
}

// What: A path swap refuses a stale generation, another count and a changed title, leaving the library as it was.
// Why: All three refusals must leave generation, count, paths, folders and search answers untouched.
#[test]
fn path_swap_refuses_a_stale_generation_another_count_and_a_changed_title() {
    let old_names: Vec<String> = generated_names(90);
    let new_names: Vec<String> = moved_folder_names(&old_names);
    let parts: SearchIndexParts = SearchIndexParts::new(4);
    fill_parts_in_generation(&parts, 4, &old_names, &[1, 17, 3, 40, 2, 9]);
    let before_states: Vec<SearchState> = ["alpha", "unfiled", "moved00", "kal", "qzxjvk"]
        .iter()
        .map(|query| return parts.search(query))
        .collect();
    assert!(
        !parts.replace_paths(3, &new_names),
        "a stale generation is refused"
    );
    let too_short: Vec<String> = new_names[..new_names.len() - 1].to_vec();
    let mut too_long: Vec<String> = new_names.clone();
    too_long.push("Moved00/extra.flac".to_string());
    assert!(
        !parts.replace_paths(4, &too_short),
        "a shorter path list is refused"
    );
    assert!(
        !parts.replace_paths(4, &too_long),
        "a longer path list is refused"
    );
    let mut changed_title: Vec<String> = new_names.clone();
    changed_title[0] = "Moved00/renamed title.flac".to_string();
    assert!(
        !parts.replace_paths(4, &changed_title),
        "a changed title is refused"
    );
    assert_eq!(parts.generation(), 4, "refusals keep the generation");
    assert_eq!(
        parts.track_count(),
        old_names.len(),
        "refusals keep the track count"
    );
    let after_states: Vec<SearchState> = ["alpha", "unfiled", "moved00", "kal", "qzxjvk"]
        .iter()
        .map(|query| return parts.search(query))
        .collect();
    assert_eq!(
        after_states, before_states,
        "refusals keep every search answer"
    );
    assert!(
        parts.replace_paths(4, &new_names),
        "the valid swap is accepted after the refusals"
    );
    let new_tracks: Vec<Track> = tracks_of(&new_names);
    let whole_new: SearchIndex = whole_index_of(&new_names);
    for query in moved_folder_queries() {
        assert_parts_equal(&parts, &whole_new, &new_tracks, &query, "after refusals");
    }
}

// What: A path swap of an empty library with an empty path list is accepted and leaves it empty.
// Why: Zero tracks match zero new paths and no title can change.
#[test]
fn path_swap_on_an_empty_library_is_accepted() {
    let parts: SearchIndexParts = SearchIndexParts::new(5);
    let no_paths: Vec<String> = Vec::new();
    assert!(parts.replace_paths(5, &no_paths), "an empty swap publishes");
    assert_eq!(parts.generation(), 5);
    assert_eq!(parts.track_count(), 0);
    assert_eq!(parts.search("cam"), SearchState::EmptyInventory);
    let one_path: Vec<String> = vec!["A/one.flac".to_string()];
    assert!(
        !parts.replace_paths(5, &one_path),
        "one path for no tracks is refused"
    );
}

// What: A swapped part shares its titles and buckets with the part it replaces instead of copying them.
// Why: The path swap must keep the shared storage pointer and rebuild only paths and folder tables.
#[test]
fn path_swap_shares_titles_and_buckets_with_the_replaced_part() {
    let old_names: Vec<String> = generated_names(120);
    let new_names: Vec<String> = moved_folder_names(&old_names);
    let parts: SearchIndexParts = SearchIndexParts::new(1);
    fill_parts(&parts, &old_names, &[1, 17, 3, 40]);
    let old_snapshot = Arc::clone(&*parts.snapshot.load());
    assert!(
        parts.replace_paths(1, &new_names),
        "the path swap publishes"
    );
    let new_snapshot = Arc::clone(&*parts.snapshot.load());
    assert_eq!(
        new_snapshot.parts.len(),
        old_snapshot.parts.len(),
        "the swap keeps the number of parts"
    );
    for (old_part, new_part) in old_snapshot.parts.iter().zip(new_snapshot.parts.iter()) {
        assert!(
            Arc::ptr_eq(&old_part.storage.shared, &new_part.storage.shared),
            "each new part shares the old part's title and bucket storage"
        );
    }
    assert_eq!(
        new_snapshot.shared_heap_bytes(),
        old_snapshot.shared_heap_bytes(),
        "shared titles and buckets keep the same heap size"
    );
    assert!(
        new_snapshot.non_shared_heap_bytes() < new_snapshot.heap_bytes(),
        "the new snapshot holds new paths and folders beside the shared storage"
    );
}

// What: One prepared write of each kind, with the library it expects and the generation it publishes.
// Why: The writer races compare two operations prepared against the same snapshot, so one publication wins.
struct PreparedWrite {
    next: super::IndexSnapshot,
    names: Vec<String>,
    generation: u64,
}

// What: The four writer operations that can meet on one snapshot.
// Why: Every pair of writers is raced by one helper and named by its own test.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WriterKind {
    Append,
    ReplaceLibrary,
    ReplacePaths,
    Clear,
}

// What: Prepares one operation's next snapshot against the snapshot the writer read.
// Why: The race helper sends both writers' prepared snapshots to one compare-and-swap each.
fn prepared_write(
    kind: WriterKind,
    read: &super::IndexSnapshot,
    base_names: &[String],
    side: u64,
) -> PreparedWrite {
    return match kind {
        WriterKind::Append => {
            let extra: Vec<String> = vec![format!("Appended{side}/Track {side}.flac")];
            let mut names: Vec<String> = base_names.to_vec();
            names.extend(extra.iter().cloned());
            let next = append_next(read, 1, read.track_count, prepare_batch(&extra))
                .expect("the append expects the read snapshot's generation and count");
            PreparedWrite {
                next,
                names,
                generation: 1,
            }
        }
        WriterKind::ReplaceLibrary => {
            let names: Vec<String> = vec![
                format!("Replaced{side}/Track {side}.flac"),
                format!("Replaced{side}/Other {side}.flac"),
            ];
            let generation: u64 = 10 + side;
            let next = prepare_replace_library(generation, &names);
            PreparedWrite {
                next,
                names,
                generation,
            }
        }
        WriterKind::ReplacePaths => {
            let names: Vec<String> = base_names
                .iter()
                .map(|name| return format!("Swapped{side}/{}", file_name_of(name)))
                .collect();
            let next = prepare_replace_paths(read, 1, &names)
                .expect("the swapped paths keep every title and the count");
            PreparedWrite {
                next,
                names,
                generation: 1,
            }
        }
        WriterKind::Clear => {
            let generation: u64 = 20 + side;
            let next = prepare_clear(generation);
            PreparedWrite {
                next,
                names: Vec::new(),
                generation,
            }
        }
    };
}

// What: Races two writers prepared against one snapshot and asserts exactly one publishes its whole library.
// Why: Every writer must compare with the snapshot it read, so two simultaneous writers leave one refused.
fn assert_writer_pair_publishes_one(
    kind_first: WriterKind,
    kind_second: WriterKind,
    label: &str,
) {
    let base_names: Vec<String> = vec![
        "Alpha/a.flac".to_string(),
        "Alpha/b.flac".to_string(),
        "Beta/c.flac".to_string(),
        "Beta/d.flac".to_string(),
        "Gamma/e.flac".to_string(),
    ];
    let parts: SearchIndexParts = SearchIndexParts::new(1);
    fill_parts(&parts, &base_names, &[3, 2]);
    let read = Arc::clone(&*parts.snapshot.load());
    let first: PreparedWrite = prepared_write(kind_first, &read, &base_names, 1);
    let second: PreparedWrite = prepared_write(kind_second, &read, &base_names, 2);
    let first_next = first.next;
    let second_next = second.next;
    let barrier = Barrier::new(2);
    let (first_published, second_published) = thread::scope(|scope| {
        let first_parts = &parts;
        let first_read = Arc::clone(&read);
        let first_barrier = &barrier;
        let first_handle = scope.spawn(move || {
            first_barrier.wait();
            return first_parts.publish_snapshot(&first_read, first_next);
        });
        let second_parts = &parts;
        let second_read = Arc::clone(&read);
        let second_barrier = &barrier;
        let second_handle = scope.spawn(move || {
            second_barrier.wait();
            return second_parts.publish_snapshot(&second_read, second_next);
        });
        let second_published: bool = second_handle.join().expect("the second writer finishes");
        let first_published: bool = first_handle.join().expect("the first writer finishes");
        return (first_published, second_published);
    });
    assert_ne!(
        first_published, second_published,
        "{label}: exactly one writer publishes against the snapshot it read"
    );
    let winner_names: &Vec<String> = if first_published {
        &first.names
    } else {
        &second.names
    };
    let winner_generation: u64 = if first_published {
        first.generation
    } else {
        second.generation
    };
    assert_eq!(
        parts.generation(),
        winner_generation,
        "{label}: the winning writer's generation is published"
    );
    assert_eq!(
        parts.track_count(),
        winner_names.len(),
        "{label}: the winning writer's tracks are published"
    );
    let winner_whole: SearchIndex = whole_index_of(winner_names);
    let winner_tracks: Vec<Track> = tracks_of(winner_names);
    for query in [
        "alpha", "beta", "gamma", "appended", "replaced", "swapped", "track", "a",
    ] {
        assert_parts_equal(&parts, &winner_whole, &winner_tracks, query, label);
    }
}

// What: Two appends with the same expected count prepared against one snapshot let one publish and refuse the other.
// Why: The compare-and-swap publishes one part against the old list and refuses the losing writer.
#[test]
fn concurrent_appends_prepared_against_one_snapshot_let_one_publish() {
    assert_writer_pair_publishes_one(WriterKind::Append, WriterKind::Append, "append and append");
}

// What: An append and a library replacement let one publish and refuse the other.
// Why: Both writers compare with the snapshot they read, so one publication wins.
#[test]
fn concurrent_append_and_replace_library_let_one_publish() {
    assert_writer_pair_publishes_one(
        WriterKind::Append,
        WriterKind::ReplaceLibrary,
        "append and replace_library",
    );
}

// What: An append and a path swap let one publish and refuse the other.
// Why: Both writers compare with the snapshot they read, so one publication wins.
#[test]
fn concurrent_append_and_replace_paths_let_one_publish() {
    assert_writer_pair_publishes_one(
        WriterKind::Append,
        WriterKind::ReplacePaths,
        "append and replace_paths",
    );
}

// What: An append and a clear let one publish and refuse the other.
// Why: Both writers compare with the snapshot they read, so one publication wins.
#[test]
fn concurrent_append_and_clear_let_one_publish() {
    assert_writer_pair_publishes_one(WriterKind::Append, WriterKind::Clear, "append and clear");
}

// What: Two library replacements let one publish and refuse the other.
// Why: Both writers compare with the snapshot they read, so one publication wins.
#[test]
fn concurrent_replace_libraries_let_one_publish() {
    assert_writer_pair_publishes_one(
        WriterKind::ReplaceLibrary,
        WriterKind::ReplaceLibrary,
        "replace_library and replace_library",
    );
}

// What: A library replacement and a path swap let one publish and refuse the other.
// Why: Both writers compare with the snapshot they read, so one publication wins.
#[test]
fn concurrent_replace_library_and_replace_paths_let_one_publish() {
    assert_writer_pair_publishes_one(
        WriterKind::ReplaceLibrary,
        WriterKind::ReplacePaths,
        "replace_library and replace_paths",
    );
}

// What: A library replacement and a clear let one publish and refuse the other.
// Why: Both writers compare with the snapshot they read, so one publication wins.
#[test]
fn concurrent_replace_library_and_clear_let_one_publish() {
    assert_writer_pair_publishes_one(
        WriterKind::ReplaceLibrary,
        WriterKind::Clear,
        "replace_library and clear",
    );
}

// What: Two path swaps let one publish and refuse the other.
// Why: Both writers compare with the snapshot they read, so one publication wins.
#[test]
fn concurrent_replace_paths_let_one_publish() {
    assert_writer_pair_publishes_one(
        WriterKind::ReplacePaths,
        WriterKind::ReplacePaths,
        "replace_paths and replace_paths",
    );
}

// What: A path swap and a clear let one publish and refuse the other.
// Why: Both writers compare with the snapshot they read, so one publication wins.
#[test]
fn concurrent_replace_paths_and_clear_let_one_publish() {
    assert_writer_pair_publishes_one(
        WriterKind::ReplacePaths,
        WriterKind::Clear,
        "replace_paths and clear",
    );
}

// What: Two clears let one publish and refuse the other.
// Why: Both writers compare with the snapshot they read, so one publication wins.
#[test]
fn concurrent_clears_let_one_publish() {
    assert_writer_pair_publishes_one(WriterKind::Clear, WriterKind::Clear, "clear and clear");
}

// What: Builds a same-byte-length path swap of the scale library's names that keeps every title.
// Why: Equal path lengths make the swap to the new paths and back cost the same, so alternating rounds compare fairly.
fn equal_length_swapped_names(names: &[String]) -> Vec<String> {
    return names
        .iter()
        .map(|name| {
            let Some((folder, rest)) = name.split_once('/') else {
                return name.clone();
            };
            let Some(first) = folder.chars().next() else {
                return name.clone();
            };
            let replacement: &str = match first.len_utf8() {
                1 if first == 'X' => "Y",
                1 => "X",
                2 if first == 'é' => "è",
                2 => "é",
                3 if first == 'あ' => "い",
                3 => "あ",
                _ => "X",
            };
            return format!("{replacement}{}/{}", &folder[first.len_utf8()..], rest);
        })
        .collect();
}

// What: Times the path swap at one million generated names in 16 and 100 parts against the whole index's swap,
//       and prints the memory held while old and new both exist.
// Why:  A person compares the immutable-parts swap with the whole index's swap at the scale the apps load;
//       it is ignored by default because it builds a million names and allocates hundreds of megabytes.
#[test]
#[ignore = "builds a million generated names; run alone in release to compare parts and whole-index path swaps"]
fn path_swap_against_whole_index_at_one_million_tracks() {
    let library = scale_library_tests::build_library(1000, 1000);
    let names: Vec<String> = library.names;
    assert_eq!(names.len(), 1_000_000, "one million generated names");
    let new_names: Vec<String> = equal_length_swapped_names(&names);
    assert_eq!(
        names.iter().map(String::len).sum::<usize>(),
        new_names.iter().map(String::len).sum::<usize>(),
        "the swapped names have the same total byte length"
    );
    // Build the whole index once from the Android batch size, as the earlier measurement does.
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
    // Build the parts layouts the round measures: 16 parts and 100 parts.
    let parts16: SearchIndexParts = SearchIndexParts::new_with_merge_set_size(1, None);
    let mut position: usize = 0;
    for chunk in names.chunks(ANDROID_BATCH) {
        assert!(
            parts16.append(1, position, prepare_batch(chunk)),
            "16 parts accepts the batch at {position}"
        );
        position += chunk.len();
    }
    let parts100: SearchIndexParts = SearchIndexParts::new_with_merge_set_size(1, None);
    position = 0;
    for chunk in names.chunks(DESKTOP_FEED_BATCH) {
        assert!(
            parts100.append(1, position, prepare_batch(chunk)),
            "100 parts accepts the batch at {position}"
        );
        position += chunk.len();
    }
    assert_eq!(
        parts16.track_count(),
        names.len(),
        "16 parts holds every name"
    );
    assert_eq!(
        parts100.track_count(),
        names.len(),
        "100 parts holds every name"
    );
    let rounds: usize = 6;
    let rotations: [[usize; 3]; 3] = [[0, 1, 2], [2, 0, 1], [1, 2, 0]];
    for round in 0..rounds {
        let want_new: bool = round % 2 == 0;
        let target: &Vec<String> = if want_new { &new_names } else { &names };
        for arm_index in rotations[round % rotations.len()] {
            match arm_index {
                0 => {
                    let started: Instant = Instant::now();
                    let old_heap: usize = whole.heap_bytes();
                    let replacement = whole
                        .prepare_replacement(target)
                        .expect("the swapped names keep every title");
                    let both_heap: usize = old_heap + replacement.heap_bytes();
                    assert!(
                        whole.apply_replacement(replacement),
                        "the whole index swap applies"
                    );
                    let elapsed: Duration = started.elapsed();
                    let after_heap: usize = whole.heap_bytes();
                    black_box(&whole);
                    println!(
                        "swap arm=whole round={round} target={} time_ms={:.3} old_heap={old_heap} both_heap={both_heap} after_heap={after_heap}",
                        if want_new { "new" } else { "old" },
                        elapsed.as_secs_f64() * 1000.0,
                    );
                }
                1 | 2 => {
                    let parts: &SearchIndexParts =
                        if arm_index == 1 { &parts16 } else { &parts100 };
                    let label: &str = if arm_index == 1 {
                        "parts16"
                    } else {
                        "parts100"
                    };
                    let started: Instant = Instant::now();
                    let read = Arc::clone(&*parts.snapshot.load());
                    let old_heap: usize = read.heap_bytes();
                    let next = prepare_replace_paths(&read, 1, target)
                        .expect("the swapped names keep every title and count");
                    let both_heap: usize = old_heap + next.non_shared_heap_bytes();
                    assert!(
                        parts.publish_snapshot(&read, next),
                        "{label}: the parts path swap publishes"
                    );
                    // Release the old snapshot as a writer with no readers does, matching the whole index freeing its old paths.
                    drop(read);
                    let elapsed: Duration = started.elapsed();
                    let after_heap: usize = parts.heap_bytes();
                    black_box(parts);
                    println!(
                        "swap arm={label} round={round} target={} time_ms={:.3} old_heap={old_heap} both_heap={both_heap} after_heap={after_heap}",
                        if want_new { "new" } else { "old" },
                        elapsed.as_secs_f64() * 1000.0,
                    );
                }
                _ => panic!("unexpected arm index {arm_index}"),
            }
        }
    }
    // All three arms end on the same library; compare a few queries once after the timed rounds.
    for query in ["k", "ka", "kal", "Beltekli", "qzxjvk"] {
        let expected: SearchState = whole.search(query);
        assert_eq!(
            parts16.search(query),
            expected,
            "16 parts matches the whole index for {query:?}"
        );
        assert_eq!(
            parts100.search(query),
            expected,
            "100 parts matches the whole index for {query:?}"
        );
    }
}
