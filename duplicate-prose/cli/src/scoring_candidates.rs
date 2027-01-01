//! What:
//!     Searches the stored place vectors for candidate pairs:
//!     every place's nearest neighbours for `score`,
//!     or only the chosen places' neighbours for `check`.
//! Why:
//!     One search rule leaves out same-file and never-compared pairs,
//!     so both commands deduplicate and judge pairs the same way.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // scoringCandidates.ts
//! export function computeCandidatePairs(index: PlaceIndex, threads: number): CandidatePair[]
//! export function computeCandidatePairsForPlaces(index: PlaceIndex, chosenPlaces: number[], threads: number): CandidatePair[]
//! ```

/// Import the vector answer record.
/// What:
///     `Neighbour` is one answer entry with an index and similarity;
///     its siblings are the vector collection and its search error.
/// Why:
///     The pair builder reads each neighbour's vector index and similarity from this record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Neighbour } from '@monochromatic-dev/nearest-vectors-core';
/// ```
use monochromatic_nearest_vectors::Neighbour;
/// Import the map and set types for forbidden path pairs.
/// What:
///     `HashMap` maps each path name to its id,
///     and `HashSet` holds forbidden id pairs;
///     their siblings are `BTreeMap` and `BTreeSet`,
///     which keep sorted order.
/// Why:
///     The comparison rule resolves settings pairs and checks them in constant time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Map() and new Set().
/// ```
use std::collections::{
    HashMap,
    HashSet,
};

/// Import the pair and index records from the scoring index.
/// What:
///     `CandidatePair` names two place indexes,
///     and `PlaceIndex` holds their paths,
///     positions and vector rows;
///     their siblings are the listed place and place position records.
/// Why:
///     The search reads only the facts `build_place_index` prepared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CandidatePair, PlaceIndex } from './scoringIndex.ts';
/// ```
use crate::scoring_index::{
    CandidatePair,
    PlaceIndex,
};
/// Import the named neighbour count and similarity floor.
/// What:
///     `NEAREST_NEIGHBOURS_PER_PLACE` is 10.
///     `MINIMUM_CANDIDATE_SIMILARITY` is 0.5.
///     Their siblings are the search thread default and second-model threshold.
/// Why:
///     Both come from step 2 of "The method for places",
///     in `doc/planning/finding-prose-that-says-the-same-thing-twice.md`.
///     That step takes the ten nearest places in other files,
///     and keeps only those with a similarity of 0.5 or more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MINIMUM_CANDIDATE_SIMILARITY, NEAREST_NEIGHBOURS_PER_PLACE } from './scoring_settings.ts';
/// ```
use crate::scoring_settings::{
    MINIMUM_CANDIDATE_SIMILARITY,
    NEAREST_NEIGHBOURS_PER_PLACE,
};

/// What:
///     Runs the nearest neighbour search and returns each unordered candidate pair once.
/// Why:
///     Same-file places and configured never-compared pairs are left out by the search rule,
///     while equal-text places in different files remain candidates to get their score of 1.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function computeCandidatePairs(index: PlaceIndex, threads: number): CandidatePair[]
/// ```
pub(crate) fn compute_candidate_pairs(
    index: &PlaceIndex,
    threads: usize,
) -> Result<Vec<CandidatePair>, String> {
    // `comparison_rule` builds the same-file and forbidden-pair check the chosen search uses.
    let rule = comparison_rule(index);
    // `nearest_all` answers the ten nearest other vectors per row with an index and similarity each,
    // and does not drop low similarities itself; the similarity floor is applied below.
    let answers = index
        .vectors
        .nearest_all(NEAREST_NEIGHBOURS_PER_PLACE, rule, threads)
        .map_err(|error| {
            return format!(
                "nearest neighbour search failed: {error}; check the --threads value and the stored vectors, then run duplicate-prose score again"
            );
        })?;
    // `collect` names every vector row as its own query for the all-vector search.
    let all_queries: Vec<usize> = (0..index.vectors.len()).collect();
    return Ok(candidate_pairs_from_answers(
        index,
        all_queries.as_slice(),
        answers.as_slice(),
    ));
}

/// What:
///     Runs the nearest neighbour search only for chosen places.
/// Why:
///     A check of a change scores pairs with a touched place and never compares two untouched places.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function computeCandidatePairsForPlaces(index: PlaceIndex, chosenPlaces: number[], threads: number): CandidatePair[]
/// ```
pub(crate) fn compute_candidate_pairs_for_places(
    index: &PlaceIndex,
    chosen_places: &[usize],
    threads: usize,
) -> Result<Vec<CandidatePair>, String> {
    if chosen_places.is_empty() {
        return Ok(Vec::new());
    }
    // `vec![usize::MAX; ...]` maps every place index to the vector row that holds its bytes.
    let mut row_of_place: Vec<usize> = vec![usize::MAX; index.positions.len()];
    for (row, place) in index.vector_to_place.iter().enumerate() {
        row_of_place[*place] = row;
    }
    // `map` turns each chosen place index into the vector row the search must query.
    let queries: Vec<usize> = chosen_places
        .iter()
        .map(|place| return row_of_place[*place])
        .collect();
    // `comparison_rule` keeps same-file and configured never-compared pairs out of the answer.
    let rule = comparison_rule(index);
    // `nearest_chosen` answers the ten nearest other vectors per query with an index and similarity each,
    // and the similarity floor is applied below while turning answers into pairs.
    let answers = index
        .vectors
        .nearest_chosen(
            queries.as_slice(),
            NEAREST_NEIGHBOURS_PER_PLACE,
            rule,
            threads,
        )
        .map_err(|error| {
            return format!(
                "nearest neighbour search failed: {error}; check the --threads value and the stored vectors, then run duplicate-prose check again"
            );
        })?;
    return Ok(candidate_pairs_from_answers(
        index,
        queries.as_slice(),
        answers.as_slice(),
    ));
}

/// What:
///     Builds the rule that allows comparing places only across files that the settings permit.
/// Why:
///     Both the all-place search and the chosen-place search skip the same forbidden pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function comparisonRule(index: PlaceIndex): (queryVector: number, candidateVector: number) => boolean
/// ```
fn comparison_rule(index: &PlaceIndex) -> impl Fn(usize, usize) -> bool + Sync + '_ {
    // `HashMap::new()` maps each path name to its id so settings pairs can be resolved.
    let mut path_ids: HashMap<&str, usize> = HashMap::new();
    for (path_id, path) in index.paths.iter().enumerate() {
        path_ids.insert(path.as_str(), path_id);
    }
    // `HashSet::new()` holds the unordered path-id pairs that must never be compared.
    let mut forbidden: HashSet<(usize, usize)> = HashSet::new();
    for pair in index.never_compared_pairs.iter() {
        let Some(first_id) = path_ids.get(pair[0].as_str()) else {
            continue;
        };
        let Some(second_id) = path_ids.get(pair[1].as_str()) else {
            continue;
        };
        let ordered: (usize, usize) = if first_id < second_id {
            (*first_id, *second_id)
        } else {
            (*second_id, *first_id)
        };
        forbidden.insert(ordered);
    }
    let positions = &index.positions;
    let vector_to_place = &index.vector_to_place;
    // The closure borrows the path facts,
    // owns the forbidden set and runs on the search's worker threads.
    return move |query_vector: usize, candidate_vector: usize| -> bool {
        let query_place: usize = vector_to_place[query_vector];
        let candidate_place: usize = vector_to_place[candidate_vector];
        let query_path: usize = positions[query_place].path_id;
        let candidate_path: usize = positions[candidate_place].path_id;
        if query_path == candidate_path {
            return false;
        }
        let ordered: (usize, usize) = if query_path < candidate_path {
            (query_path, candidate_path)
        } else {
            (candidate_path, query_path)
        };
        return !forbidden.contains(&ordered);
    };
}

/// What:
///     Turns directed nearest-neighbour answers into sorted unordered place pairs,
///     keeping only answers whose similarity reaches the named floor.
/// Why:
///     Worked from either direction,
///     a pair must be counted and scored once,
///     and the search library returns its nearest neighbours regardless of how low their similarity is,
///     so the floor is checked here where each answer's similarity is in view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function candidatePairsFromAnswers(index: PlaceIndex, queries: number[], answers: Neighbour[][]): CandidatePair[]
/// ```
fn candidate_pairs_from_answers(
    index: &PlaceIndex,
    queries: &[usize],
    answers: &[Vec<Neighbour>],
) -> Vec<CandidatePair> {
    let vector_to_place = &index.vector_to_place;
    // `Vec::new()` collects every directed answer pair before sorting removes duplicates.
    let mut pairs: Vec<CandidatePair> = Vec::new();
    for (query_position, neighbours) in answers.iter().enumerate() {
        let query_vector: usize = queries[query_position];
        let query_place: usize = vector_to_place[query_vector];
        for neighbour in neighbours {
            let similarity: f32 = neighbour.similarity;
            if similarity < MINIMUM_CANDIDATE_SIMILARITY {
                continue;
            }
            let candidate_place: usize = vector_to_place[neighbour.index];
            let (first, second): (usize, usize) = if query_place < candidate_place {
                (query_place, candidate_place)
            } else {
                (candidate_place, query_place)
            };
            pairs.push(CandidatePair {
                first,
                second,
            });
        }
    }
    pairs.sort_unstable();
    pairs.dedup();
    return pairs;
}

/// What:
///     The unit controls of candidate selection that need no files or server.
/// Why:
///     They pin the named neighbour count and similarity floor through the real search.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // scoring-candidates.test.ts
/// ```
#[cfg(test)]
#[path = "scoring_candidates_tests.rs"]
mod tests;
