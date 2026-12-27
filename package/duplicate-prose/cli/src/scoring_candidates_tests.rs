//! What:
//!     Unit controls for candidate place selection:
//!     the ten-neighbour answer and the similarity floor.
//! Why:
//!     Both limits come from step 2 of "The method for places",
//!     in `doc/planning/finding-prose-that-says-the-same-thing-twice.md`,
//!     and only show on a synthetic vector collection without files or a server.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // scoring-candidates.test.ts
//! ```

/// Import the parent module's candidate functions and types.
/// What:
///     `super::*` brings `compute_candidate_pairs_for_places`,
/// `candidate_pairs_from_answers`,
/// `CandidatePair`,
/// `PlaceIndex` and `PlacePosition` into the test module.
/// Why:
///     These tests call the same search and pair builder the commands use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as candidates from './scoringCandidates.ts';
/// ```
use super::*;
/// Import the place position type the test index holds.
/// What:
///     `PlacePosition` holds one place's path id,
///     line,
///     titles,
///     paragraph lines,
///     text,
///     hash and token estimate;
///     its sibling `PlaceIndex` holds the whole list.
/// Why:
///     The candidate test builds a small index with one position per vector.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PlacePosition } from './scoringIndex.ts';
/// ```
use crate::scoring_index::PlacePosition;
/// Import the vector collection the search reads.
/// What:
///     `Vectors` stores float vectors as signed bytes and searches them;
///     its sibling `Neighbour` is one answer record.
/// Why:
///     The tests build a real collection so the search's own k and similarity answers drive the check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Vectors } from '@monochromatic-dev/nearest-vectors-core';
/// ```
use monochromatic_nearest_vectors::Vectors;

/// What:
///     Builds a two-number vector from its two values.
/// Why:
///     Two axes give cosine similarity one for identical directions and zero for perpendicular ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function axis(first: number, second: number): number[] {
///   return [first, second];
/// }
/// ```
fn axis(
    first: f32,
    second: f32,
) -> Vec<f32> {
    return vec![first, second];
}

/// What:
///     Builds one place index whose places each stand in their own file.
/// Why:
///     The search compares only places in different files,
///     so one file per place makes every held vector a candidate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function placeIndex(vectors: Vec<Vec<f32>>): PlaceIndex {
///   return { neverComparedPairs: [], paths: vectors.map((_, i) => `file${i}.md`), positions: ..., vectors: ..., vectorToPlace: ... };
/// }
/// ```
fn place_index(vectors: Vec<Vec<f32>>) -> PlaceIndex {
    // `Vec::new()` collects one repository path per place.
    let mut paths: Vec<String> = Vec::new();
    // `Vec::new()` collects one place position per vector.
    let mut positions: Vec<PlacePosition> = Vec::new();
    // `Vec::with_capacity` reserves one vector row for each input vector.
    let mut collection: Vectors =
        Vectors::with_capacity(2, vectors.len()).expect("the vector width is nonzero");
    for (index, vector) in vectors.iter().enumerate() {
        paths.push(format!("file{index}.md"));
        positions.push(PlacePosition {
            path_id: index,
            start_line: 1,
            titles: String::new(),
            paragraph_first_lines: vec![1],
            text: format!("place {index}"),
            text_sha256: [index as u8; 32],
            estimated_tokens: 1,
        });
        collection
            .add_f32(vector.as_slice())
            .expect("the test vector has two finite numbers");
    }
    // `collect` numbers each vector row as the place it belongs to.
    let vector_to_place: Vec<usize> = (0..vectors.len()).collect();
    return PlaceIndex {
        never_compared_pairs: Vec::new(),
        paths,
        positions,
        vectors: collection,
        vector_to_place,
    };
}

/// What:
///     Checks a chosen place gets exactly the ten nearest places from the search.
/// Why:
///     Step 2 of "The method for places" names ten nearest places in other files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('one place takes ten nearest neighbours', () => { ... });
/// ```
#[test]
fn a_chosen_place_takes_ten_nearest_neighbours() {
    let vector_count: usize = NEAREST_NEIGHBOURS_PER_PLACE + 2;
    // Every vector points the same way, so the tie order chooses the lowest indexes.
    let vectors: Vec<Vec<f32>> = (0..vector_count).map(|_| return axis(1.0, 0.0)).collect();
    let index: PlaceIndex = place_index(vectors);
    let pairs = compute_candidate_pairs_for_places(&index, &[0], 1)
        .expect("the search accepts one query and one thread");
    assert_eq!(pairs.len(), NEAREST_NEIGHBOURS_PER_PLACE);
    let seconds: Vec<usize> = pairs.iter().map(|pair| return pair.second).collect();
    let expected: Vec<usize> = (1..=NEAREST_NEIGHBOURS_PER_PLACE).collect();
    assert_eq!(seconds, expected);
}

/// What:
///     Checks a perpendicular neighbour below the similarity floor is not a candidate.
/// Why:
///     Step 2 keeps only neighbours with cosine similarity 0.5 or more;
///     the search itself answers its k nearest regardless of similarity.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a neighbour below the similarity floor is left out', () => { ... });
/// ```
#[test]
fn a_neighbour_below_the_similarity_floor_is_left_out() {
    let index: PlaceIndex = place_index(vec![axis(1.0, 0.0), axis(1.0, 0.0), axis(0.0, 1.0)]);
    let pairs = compute_candidate_pairs_for_places(&index, &[0], 1)
        .expect("the search accepts one query and one thread");
    assert_eq!(
        pairs,
        vec![CandidatePair {
            first: 0,
            second: 1,
        }]
    );
}

/// What:
///     Checks the floor includes a similarity exactly equal to it and drops one just below.
/// Why:
///     The plan says 0.5 or more,
///     so the boundary must keep equality.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the similarity floor includes equality', () => { ... });
/// ```
#[test]
fn the_similarity_floor_includes_equality() {
    let index: PlaceIndex = place_index(vec![axis(1.0, 0.0), axis(1.0, 0.0)]);
    let at_floor: Vec<Vec<Neighbour>> = vec![vec![Neighbour {
        index: 1,
        similarity: MINIMUM_CANDIDATE_SIMILARITY,
    }]];
    assert_eq!(
        candidate_pairs_from_answers(&index, &[0], at_floor.as_slice()),
        vec![CandidatePair {
            first: 0,
            second: 1,
        }]
    );
    let below_floor: Vec<Vec<Neighbour>> = vec![vec![Neighbour {
        index: 1,
        similarity: MINIMUM_CANDIDATE_SIMILARITY - f32::EPSILON,
    }]];
    assert!(candidate_pairs_from_answers(&index, &[0], below_floor.as_slice()).is_empty());
}
