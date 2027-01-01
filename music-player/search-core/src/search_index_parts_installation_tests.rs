//! Tests for installing a Search library built on the side into another parts index.
//! They keep the installed library equal to one whole `SearchIndex` and to the oracle across part cuts,
//! prove the built library's parts are shared rather than copied,
//! and prove an empty built library clears the library under the generation given.
use std::sync::Arc;

use super::*;
use crate::scale_library_tests::build_library;
use crate::search_index::SearchIndex;
use crate::search_index_batch::prepare_batch;
use crate::search_results::SearchState;
use crate::search_results::oracle::oracle_search_library;
use crate::track::Track;

/// What:
/// The queries every installed library is checked with.
/// Why:
/// they cover one character,
/// two and three characters,
/// folder results and a miss.
const QUERIES: &[&str] = &["a", "ka", "kal", "loose", "qzxjvk", ""];

#[test]
fn a_side_library_installs_only_over_the_number_it_was_checked_against() {
    let live: SearchIndexParts = SearchIndexParts::new(3);
    let built: SearchIndexParts = SearchIndexParts::new(0);
    assert!(
        built.append(0, 0, prepare_batch(&["Rock/song.flac"])),
        "the side append lands"
    );
    assert!(
        !live.replace_library_from_parts_over(2, 4, &built),
        "another library stands where 2 was expected"
    );
    assert_eq!(
        (live.generation(), live.track_count()),
        (3, 0),
        "a refusal changes nothing"
    );
    assert!(
        live.replace_library_from_parts_over(3, 4, &built),
        "the expected library is replaced"
    );
    assert_eq!(
        (live.generation(), live.track_count()),
        (4, 1),
        "the side library is live"
    );
}

/// What:
/// `tracks_of` builds the oracle's track records from generated display paths.
/// Why:
/// the oracle takes `Track` values while the index takes display paths.
fn tracks_of(names: &[String]) -> Vec<Track> {
    return names
        .iter()
        .enumerate()
        .map(|(position, name)| {
            return Track {
                uri: format!("uri{position}"),
                display_path: name.clone(),
            };
        })
        .collect();
}

/// What:
/// `whole_index_of` builds one whole index of `names` under `generation`.
/// Why:
/// every installed parts library must answer exactly as one whole index of the same tracks.
fn whole_index_of(
    generation: u64,
    names: &[String],
) -> SearchIndex {
    let mut whole: SearchIndex = SearchIndex::new(generation);
    if !names.is_empty() {
        whole.append(prepare_batch(names));
    }
    return whole;
}

/// What:
/// `fill_parts` appends `names` to `parts` in cyclic batch sizes under `generation`,
/// expecting the current track count each time.
/// Why:
/// every part boundary comes from the public append a real caller uses.
fn fill_parts(
    parts: &SearchIndexParts,
    generation: u64,
    names: &[String],
    sizes: &[usize],
) {
    // Walk the names in cycles of the requested batch sizes.
    let mut position: usize = 0;
    let mut size_index: usize = 0;
    while position < names.len() {
        // Take the next batch size from the cycle.
        let wanted: usize = sizes[size_index % sizes.len()];
        assert!(wanted > 0, "batch sizes must be positive");
        // End this batch at the next boundary or the end of the names.
        let end: usize = (position + wanted).min(names.len());
        // Append the prepared slice at its library position.
        let accepted: bool =
            parts.append(generation, position, prepare_batch(&names[position..end]));
        assert!(
            accepted,
            "append at {position} with generation {generation} must be accepted"
        );
        position = end;
        size_index += 1;
    }
}

/// What:
/// `folder_queries` takes up to two top-level folder names from `names`.
/// Why:
/// a query that matches a folder checks the snapshot's merged folder table beside track results.
fn folder_queries(names: &[String]) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for name in names {
        let Some((folder, _rest)) = name.split_once('/') else {
            continue;
        };
        if folder.is_empty() || found.iter().any(|seen| return seen == folder) {
            continue;
        }
        found.push(folder.to_string());
        if found.len() == 2 {
            break;
        }
    }
    return found;
}

/// What:
/// Replace a parts library with another parts library built on the side at several part cuts.
/// Why:
/// the installed library must equal one whole index and the oracle for every query,
/// share the built parts,
/// leave the built library unchanged and publish the new generation.
#[test]
fn replace_library_from_parts_matches_fresh_index_and_oracle_across_part_cuts() {
    // Build the old library and the new generated library in distinct shapes.
    let old_names: Vec<String> = build_library(3, 20).names;
    let new_names: Vec<String> = build_library(8, 50).names;
    let whole_new: SearchIndex = whole_index_of(9, &new_names);
    let tracks: Vec<Track> = tracks_of(&new_names);
    let mut queries: Vec<String> = QUERIES
        .iter()
        .map(|query| return query.to_string())
        .collect();
    queries.extend(folder_queries(&new_names));
    // Try the built library as one part,
    // as one track per part and as uneven parts.
    let cuts: Vec<(&str, Vec<usize>)> = vec![
        ("one part", vec![new_names.len()]),
        ("one track per part", vec![1]),
        ("uneven parts", vec![1, 17, 3, 40, 2, 9]),
    ];
    for (label, sizes) in cuts {
        // Build the library that will be installed.
        let built: SearchIndexParts = SearchIndexParts::new(5);
        fill_parts(&built, 5, &new_names, &sizes);
        let built_before = Arc::clone(&*built.snapshot.load());
        // Build the old live library that the installation replaces.
        let live: SearchIndexParts = SearchIndexParts::new(1);
        fill_parts(&live, 1, &old_names, &[7]);
        assert!(
            live.replace_library_from_parts(9, &built),
            "{label}: the side-built library is installed"
        );
        assert_eq!(
            live.generation(),
            9,
            "{label}: the new generation is published"
        );
        assert_eq!(
            live.track_count(),
            new_names.len(),
            "{label}: the new track count is published"
        );
        assert_eq!(
            built.generation(),
            5,
            "{label}: the built library keeps its generation"
        );
        assert_eq!(
            built.track_count(),
            new_names.len(),
            "{label}: the built library keeps its tracks"
        );
        let built_after = Arc::clone(&*built.snapshot.load());
        assert!(
            Arc::ptr_eq(&built_before, &built_after),
            "{label}: the built library's snapshot did not change"
        );
        let installed = Arc::clone(&*live.snapshot.load());
        assert_eq!(
            installed.parts.len(),
            built_after.parts.len(),
            "{label}: the installed snapshot has the built part list"
        );
        for (installed_part, built_part) in installed.parts.iter().zip(built_after.parts.iter()) {
            assert!(
                Arc::ptr_eq(installed_part, built_part),
                "{label}: the installed snapshot shares every built part"
            );
        }
        for query in &queries {
            let expected_whole: SearchState = whole_new.search(query);
            let expected_oracle: SearchState = oracle_search_library(query, &tracks, true);
            let actual: SearchState = live.search(query);
            assert_eq!(
                actual, expected_whole,
                "{label}: installed parts differ from the whole index for {query:?}"
            );
            assert_eq!(
                actual, expected_oracle,
                "{label}: installed parts differ from the oracle for {query:?}"
            );
        }
    }
}

/// What:
/// Install an empty side-built library over a non-empty one.
/// Why:
/// a rescan that finds no tracks must clear the library under the new generation and answer like a fresh index.
#[test]
fn replace_library_from_parts_with_no_paths_clears_to_empty_under_the_generation() {
    // Build a live library with some tracks.
    let names: Vec<String> = build_library(2, 20).names;
    let live: SearchIndexParts = SearchIndexParts::new(1);
    fill_parts(&live, 1, &names, &[3]);
    // Install the empty library built on the side under a new generation.
    let built: SearchIndexParts = SearchIndexParts::new(0);
    assert!(
        live.replace_library_from_parts(12, &built),
        "the empty built library is installed"
    );
    assert_eq!(live.generation(), 12, "the new generation is published");
    assert_eq!(live.track_count(), 0, "no track remains");
    let fresh: SearchIndex = SearchIndex::new(12);
    for query in QUERIES {
        assert_eq!(
            live.search(query),
            fresh.search(query),
            "the cleared library answers {query:?} like a fresh empty index"
        );
    }
    assert_eq!(
        built.generation(),
        0,
        "the built empty library keeps its generation"
    );
}
