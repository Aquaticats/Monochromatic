//! Tests for putting leading folders back onto the paths of a parts index.
use super::*;
use crate::search_index_batch::prepare_batch;

/// What:
/// `fed` appends each of `batches` as one part of a fresh index under generation 7.
/// Why:
/// the rewrite must keep library order across parts.
fn fed(batches: &[&[&str]]) -> SearchIndexParts {
    let index: SearchIndexParts = SearchIndexParts::new(7);
    for batch in batches {
        assert!(
            index.append(7, index.track_count(), prepare_batch(batch)),
            "a current append is accepted"
        );
    }
    return index;
}

#[test]
fn lengthened_paths_answer_as_an_index_fed_with_them() {
    let short: SearchIndexParts = fed(&[&["Rock/song.flac", "loose.flac"], &["Pop/tune.flac"]]);
    assert!(
        short.prefix_paths(7, "Music"),
        "the live library is lengthened"
    );
    let long: SearchIndexParts = fed(&[
        &["Music/Rock/song.flac", "Music/loose.flac"],
        &["Music/Pop/tune.flac"],
    ]);
    for query in ["m", "music", "rock", "song", "tune", "loose"] {
        assert_eq!(
            short.search(query),
            long.search(query),
            "answer for {query}"
        );
    }
    assert_eq!(short.generation(), 7, "the library keeps its number");
}

#[test]
fn a_replaced_library_is_not_lengthened() {
    let index: SearchIndexParts = fed(&[&["Rock/song.flac"]]);
    let before = index.search("song");
    assert!(
        !index.prefix_paths(6, "Music"),
        "a stale generation is refused"
    );
    assert_eq!(index.search("song"), before, "a refusal changes nothing");
}
