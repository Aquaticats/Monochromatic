//! Tests for reading one snapshot's generation,
//! track count and matching display paths.
//! They keep both reads equal to one whole `SearchIndex` across part cuts
//! and prove a changed path,
//! order or count is refused.
use super::*;
use crate::scale_library_tests::build_library;
use crate::search_index::SearchIndex;
use crate::search_index_batch::prepare_batch;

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
/// Build one whole index of `names` under `generation`.
/// Why:
/// the snapshot reads must agree with a whole index of the same tracks.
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
/// Read the generation,
/// track count and matching paths of parts libraries at several cuts.
/// Why:
/// both reads must report the same facts as one whole index and the matching path list.
#[test]
fn snapshot_reads_match_the_whole_index_across_part_cuts() {
    // Build one generated library and its whole-index reference under the same generation.
    let names: Vec<String> = build_library(4, 20).names;
    let whole: SearchIndex = whole_index_of(7, &names);
    let cuts: Vec<(&str, Vec<usize>)> = vec![
        ("one part", vec![names.len()]),
        ("one track per part", vec![1]),
        ("uneven parts", vec![1, 17, 3, 40, 2, 9]),
    ];
    for (label, sizes) in cuts {
        // Build the parts library for this cut.
        let parts: SearchIndexParts = SearchIndexParts::new(7);
        fill_parts(&parts, 7, &names, &sizes);
        // Both reads must report the whole index's generation and count.
        assert_eq!(
            parts.generation_and_track_count(),
            (whole.generation(), whole.track_count()),
            "{label}: generation and track count equal the whole index"
        );
        // Every track path of the whole index matches the parts snapshot in order.
        for (position, name) in names.iter().enumerate() {
            assert_eq!(
                whole.path(position),
                name.as_str(),
                "{label}: the generated list holds the whole index's path at {position}"
            );
        }
        assert_eq!(
            parts.matching_paths_generation(&names),
            Some(7),
            "{label}: the exact generated path list matches with the snapshot's generation"
        );
    }
}

/// What:
/// Ask for a matching path list with a changed path,
/// another order,
/// another count or an empty list.
/// Why:
/// only an exact list in the snapshot's library order may be adopted as the streamed library.
#[test]
fn matching_paths_generation_refuses_a_changed_order_or_count() {
    // Build a parts library from a generated list under a nonzero generation.
    let names: Vec<String> = build_library(3, 20).names;
    let parts: SearchIndexParts = SearchIndexParts::new(7);
    fill_parts(&parts, 7, &names, &[5, 1, 9]);
    // Change one path to another generated path with a different title.
    let mut changed: Vec<String> = names.clone();
    changed[1] = "Elsewhere/other.flac".to_string();
    assert_eq!(
        parts.matching_paths_generation(&changed),
        None,
        "a changed path is refused"
    );
    // Swap the first and last paths to test order,
    // or drop one path if the library is too short to swap.
    let mut reordered: Vec<String> = names.clone();
    if reordered.len() >= 2 {
        let last: usize = reordered.len() - 1;
        reordered.swap(0, last);
    } else {
        let _removed = reordered.pop();
    }
    assert_eq!(
        parts.matching_paths_generation(&reordered),
        None,
        "a different order or count is refused"
    );
    // A shorter and a longer list are refused.
    let mut shorter: Vec<String> = names.clone();
    let _removed = shorter.pop();
    assert_eq!(
        parts.matching_paths_generation(&shorter),
        None,
        "a shorter list is refused"
    );
    let mut longer: Vec<String> = names.clone();
    longer.push("Elsewhere/extra.flac".to_string());
    assert_eq!(
        parts.matching_paths_generation(&longer),
        None,
        "a longer list is refused"
    );
    // An empty snapshot matches only an empty list.
    let empty: SearchIndexParts = SearchIndexParts::new(11);
    let no_names: Vec<String> = Vec::new();
    assert_eq!(
        empty.generation_and_track_count(),
        (11, 0),
        "an empty snapshot reports its generation and zero tracks"
    );
    assert_eq!(
        empty.matching_paths_generation(&no_names),
        Some(11),
        "an empty list matches an empty snapshot"
    );
    let one_name: Vec<String> = vec!["Elsewhere/one.flac".to_string()];
    assert_eq!(
        empty.matching_paths_generation(&one_name),
        None,
        "one path does not match an empty snapshot"
    );
    // A non-empty snapshot refuses an empty list.
    assert_eq!(
        parts.matching_paths_generation(&no_names),
        None,
        "an empty list does not match a non-empty snapshot"
    );
}
