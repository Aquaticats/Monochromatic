//! What:
//!     Searches the stored passage vectors for candidate pairs:
//!     every passage's nearest neighbours for `score`,
//!     or only the chosen passages' neighbours for `check`.
//! Why:
//!     One search rule leaves out same-file and never-compared pairs,
//!     so both commands deduplicate and judge pairs the same way.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // scoringCandidates.ts
//! export function computeCandidatePairs(index: PassageIndex, threads: number): CandidatePair[]
//! export function computeCandidatePairsForPassages(index: PassageIndex, chosenPassages: number[], threads: number): CandidatePair[]
//! ```

/// Import the vector answer record.
/// What:
///     `Neighbour` is one answer entry with an index and similarity;
///     its siblings are the vector collection and its search error.
/// Why:
///     The pair builder reads each neighbour's vector index from this record.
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
///     `CandidatePair` names two passage indexes,
///     and `PassageIndex` holds their paths,
///     positions and vector rows;
///     their siblings are the listed passage and passage position records.
/// Why:
///     The search reads only the facts `build_passage_index` prepared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CandidatePair, PassageIndex } from './scoringIndex.ts';
/// ```
use crate::scoring_index::{
    CandidatePair,
    PassageIndex,
};
/// Import the named neighbour count.
/// What:
///     `NEAREST_NEIGHBOURS_PER_PASSAGE` is 5 from the accepted plan;
///     its siblings are the search thread default and second-model threshold.
/// Why:
///     Both searches take exactly the plan's number of nearest neighbours.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NEAREST_NEIGHBOURS_PER_PASSAGE } from './scoring_settings.ts';
/// ```
use crate::scoring_settings::NEAREST_NEIGHBOURS_PER_PASSAGE;

/// What:
///     Runs the nearest neighbour search and returns each unordered candidate pair once.
/// Why:
///     Same-file passages and configured never-compared pairs are left out by the search rule,
///     while equal-text passages in different files remain candidates to get their score of 1.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function computeCandidatePairs(index: PassageIndex, threads: number): CandidatePair[]
/// ```
pub(crate) fn compute_candidate_pairs(
    index: &PassageIndex,
    threads: usize,
) -> Result<Vec<CandidatePair>, String> {
    // `comparison_rule` builds the same-file and forbidden-pair check the chosen search uses.
    let rule = comparison_rule(index);
    let answers = index
        .vectors
        .nearest_all(NEAREST_NEIGHBOURS_PER_PASSAGE, rule, threads)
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
///     Runs the nearest neighbour search only for chosen passages.
/// Why:
///     A check of a change scores pairs with a touched passage and never compares two untouched passages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function computeCandidatePairsForPassages(index: PassageIndex, chosenPassages: number[], threads: number): CandidatePair[]
/// ```
pub(crate) fn compute_candidate_pairs_for_passages(
    index: &PassageIndex,
    chosen_passages: &[usize],
    threads: usize,
) -> Result<Vec<CandidatePair>, String> {
    if chosen_passages.is_empty() {
        return Ok(Vec::new());
    }
    // `vec![usize::MAX; ...]` maps every passage index to the vector row that holds its bytes.
    let mut row_of_passage: Vec<usize> = vec![usize::MAX; index.positions.len()];
    for (row, passage) in index.vector_to_passage.iter().enumerate() {
        row_of_passage[*passage] = row;
    }
    // `map` turns each chosen passage index into the vector row the search must query.
    let queries: Vec<usize> = chosen_passages
        .iter()
        .map(|passage| return row_of_passage[*passage])
        .collect();
    // `comparison_rule` keeps same-file and configured never-compared pairs out of the answer.
    let rule = comparison_rule(index);
    let answers = index
        .vectors
        .nearest_chosen(
            queries.as_slice(),
            NEAREST_NEIGHBOURS_PER_PASSAGE,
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
///     Builds the rule that allows comparing passages only across files that the settings permit.
/// Why:
///     Both the all-passage search and the chosen-passage search skip the same forbidden pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function comparisonRule(index: PassageIndex): (queryVector: number, candidateVector: number) => boolean
/// ```
fn comparison_rule(index: &PassageIndex) -> impl Fn(usize, usize) -> bool + Sync + '_ {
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
    let vector_to_passage = &index.vector_to_passage;
    // The closure borrows the path facts,
    // owns the forbidden set and runs on the search's worker threads.
    return move |query_vector: usize, candidate_vector: usize| -> bool {
        let query_passage: usize = vector_to_passage[query_vector];
        let candidate_passage: usize = vector_to_passage[candidate_vector];
        let query_path: usize = positions[query_passage].path_id;
        let candidate_path: usize = positions[candidate_passage].path_id;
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
///     Turns directed nearest-neighbour answers into sorted unordered passage pairs.
/// Why:
///     Worked from either direction,
///     a pair must be counted and scored once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function candidatePairsFromAnswers(index: PassageIndex, queries: number[], answers: Neighbour[][]): CandidatePair[]
/// ```
fn candidate_pairs_from_answers(
    index: &PassageIndex,
    queries: &[usize],
    answers: &[Vec<Neighbour>],
) -> Vec<CandidatePair> {
    let vector_to_passage = &index.vector_to_passage;
    // `Vec::new()` collects every directed answer pair before sorting removes duplicates.
    let mut pairs: Vec<CandidatePair> = Vec::new();
    for (query_position, neighbours) in answers.iter().enumerate() {
        let query_vector: usize = queries[query_position];
        let query_passage: usize = vector_to_passage[query_vector];
        for neighbour in neighbours {
            let candidate_passage: usize = vector_to_passage[neighbour.index];
            let (first, second): (usize, usize) = if query_passage < candidate_passage {
                (query_passage, candidate_passage)
            } else {
                (candidate_passage, query_passage)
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
