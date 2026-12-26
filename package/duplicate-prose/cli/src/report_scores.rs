//! What:
//!     Finds the candidate passage pairs,
//!     reads their stored rerank scores,
//!     and returns the pairs whose averaged `rerank-2.5` score reaches the report threshold.
//! Why:
//!     The report shows only pairs that scored high enough,
//!     and refuses to show a part when any candidate pair still lacks its score.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reportScores.ts
//! // scoreReportPairs(passages, neverComparedPairs, from, threads): ScoredPair[]
//! ```

/// Import the rerank model names,
/// instruction,
/// score lookup type and store path helper.
/// What:
///     `RERANK_LITE_MODEL` and `RERANK_INSTRUCTED_MODEL` name the two models,
///     `RERANK_INSTRUCTION` is the instruction in front of the second query,
///     `ScoreLookup` runs prepared score queries and `build_passage_index` loads the vectors.
/// Why:
///     The report reads the same stored score keys the score command wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RERANK_INSTRUCTION, RERANK_INSTRUCTED_MODEL, RERANK_LITE_MODEL } from './rerank_api.ts';
/// ```
use crate::rerank_api::{
    RERANK_INSTRUCTED_MODEL,
    RERANK_INSTRUCTION,
    RERANK_LITE_MODEL,
};
/// Import the passage index and candidate pair builders.
/// What:
///     `build_passage_index` scans passages and loads stored vectors,
///     and `compute_candidate_pairs` runs the nearest neighbour search.
/// Why:
///     The report uses the same candidate pairs the score command scored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildPassageIndex, computeCandidatePairs } from './scoring_index.ts';
/// ```
use crate::scoring_index::{
    PassageIndex,
    build_passage_index,
    compute_candidate_pairs,
};
/// Import the named score settings.
/// What:
///     `SECOND_MODEL_THRESHOLD` is the first model's cut-off for asking the second,
///     and `IDENTICAL_TEXT_SCORE` is the equal-text score;
///     their sibling `REPORT_THRESHOLD` is the report cut-off passed from the caller.
/// Why:
///     The report never repeats the plan's numbers and treats equal texts as score one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { IDENTICAL_TEXT_SCORE, SECOND_MODEL_THRESHOLD } from './scoring_settings.ts';
/// ```
use crate::scoring_settings::{
    IDENTICAL_TEXT_SCORE,
    SECOND_MODEL_THRESHOLD,
};
/// Import the open SQLite store and its path helper.
/// What:
///     `database_path` finds `.duplicate-prose.local.dir/index.sqlite`,
///     and `VectorStore` opens its stored scores read-only.
/// Why:
///     The report never writes and only looks up scores already paid for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VectorStore, databasePath } from './vector_store.ts';
/// ```
use crate::rerank_store::ScoreLookup;
/// Import the store that opens the database read-only.
/// What:
///     `VectorStore` opens `.duplicate-prose.local.dir/index.sqlite`;
///     its sibling `ScoreLookup` runs the prepared score query.
/// Why:
///     The report reads stored scores without writing the database.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VectorStore } from './vectorStore.ts';
/// ```
use crate::vector_store::{
    VectorStore,
    database_path,
};
/// Import the shared records.
/// What:
///     `ReportPassage` is one current passage and `ScoredPair` is one pair above the threshold;
///     their sibling `ReportGroup` gathers connected passages.
/// Why:
///     The scoring step reads passage facts and returns scored pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ReportPassage, ScoredPair } from './report_model.ts';
/// ```
use crate::report_model::{
    ReportPassage,
    ScoredPair,
};
/// Import the maps and sets that find equal-text pairs and skip forbidden file pairs.
/// What:
///     `HashMap` keys values with no order,
///     and `HashSet` keeps unique values;
///     their siblings `BTreeMap` and `BTreeSet` keep sorted order.
/// Why:
///     Equal texts are grouped by hash and forbidden file pairs are looked up for each pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Map() and new Set().
/// ```
use std::collections::{
    HashMap,
    HashSet,
};

/// What:
///     Checks the index matches the current passages and then scores every candidate pair.
/// Why:
///     A file changed between the two scans would misalign indexes,
///     and a missing score must stop the run and name the command that stores it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scoreReportPairs(passages, from, threads): ScoredPair[] // throws when a score is missing
/// ```
pub(crate) fn score_report_pairs(
    passages: &[ReportPassage],
    from: f64,
    threads: usize,
) -> Result<Vec<ScoredPair>, String> {
    // `build_passage_index` scans the listed passages again and loads every stored vector.
    let index: PassageIndex = build_passage_index("report")?;
    verify_index_matches(&index, passages)?;
    // `compute_candidate_pairs` runs the nearest neighbour search and returns each pair once.
    let candidate_pairs = compute_candidate_pairs(&index, threads)?;
    // `database_path` finds the database whose score rows are looked up.
    let database_file = database_path()?;
    // `open_existing_read_only` reads scores without changing the file.
    let store: Option<VectorStore> =
        VectorStore::open_existing_read_only(database_file.as_path(), "report")?;
    // `None` means the database has no score table yet, so every non-equal pair lacks a score.
    let mut lookup: Option<ScoreLookup<'_>> = match store.as_ref() {
        Some(open) => open.prepare_score_lookup()?,
        None => None,
    };
    // `Vec::new()` collects scored pairs above the threshold.
    let mut scored: Vec<ScoredPair> = Vec::new();
    // `Vec::new()` collects examples of pairs that still lack a required score.
    let mut missing: Vec<String> = Vec::new();
    // `usize` counts every pair missing a score, even past the listed examples.
    let mut missing_count: usize = 0;
    for pair in candidate_pairs.iter() {
        let first: &ReportPassage = &passages[pair.first];
        let second: &ReportPassage = &passages[pair.second];
        // Two passages with the same text in different files score one without asking Voyage.
        if first.text_sha256 == second.text_sha256 {
            scored.push(ScoredPair {
                first: pair.first,
                second: pair.second,
                score: IDENTICAL_TEXT_SCORE,
            });
            continue;
        }
        let lite_ab: Option<f64> = match lookup.as_mut() {
            Some(prepared) => prepared.score(
                RERANK_LITE_MODEL,
                "",
                &first.text_sha256,
                &second.text_sha256,
            )?,
            None => None,
        };
        let lite_ba: Option<f64> = match lookup.as_mut() {
            Some(prepared) => prepared.score(
                RERANK_LITE_MODEL,
                "",
                &second.text_sha256,
                &first.text_sha256,
            )?,
            None => None,
        };
        let (Some(score_ab), Some(score_ba)) = (lite_ab, lite_ba) else {
            missing_count += 1;
            if missing.len() < 10 {
                missing.push(format!(
                    "{}:{} and {}:{}",
                    first.path, first.start_line, second.path, second.start_line
                ));
            }
            continue;
        };
        let lite_average: f64 = (score_ab + score_ba) / 2.0;
        if lite_average < SECOND_MODEL_THRESHOLD {
            continue;
        }
        let instructed_ab: Option<f64> = match lookup.as_mut() {
            Some(prepared) => prepared.score(
                RERANK_INSTRUCTED_MODEL,
                RERANK_INSTRUCTION,
                &first.text_sha256,
                &second.text_sha256,
            )?,
            None => None,
        };
        let instructed_ba: Option<f64> = match lookup.as_mut() {
            Some(prepared) => prepared.score(
                RERANK_INSTRUCTED_MODEL,
                RERANK_INSTRUCTION,
                &second.text_sha256,
                &first.text_sha256,
            )?,
            None => None,
        };
        let (Some(instructed_a), Some(instructed_b)) = (instructed_ab, instructed_ba) else {
            missing_count += 1;
            if missing.len() < 10 {
                missing.push(format!(
                    "{}:{} and {}:{}",
                    first.path, first.start_line, second.path, second.start_line
                ));
            }
            continue;
        };
        let average: f64 = (instructed_a + instructed_b) / 2.0;
        if average >= from {
            scored.push(ScoredPair {
                first: pair.first,
                second: pair.second,
                score: average,
            });
        }
    }
    if missing_count > 0 {
        let more: usize = missing_count.saturating_sub(missing.len());
        let more_text: String = if more > 0 {
            format!(" and {more} more")
        } else {
            String::new()
        };
        let subject: String = if missing_count == 1 {
            "1 candidate passage pair has no stored rerank score".to_string()
        } else {
            format!("{missing_count} candidate passage pairs have no stored rerank score")
        };
        return Err(format!(
            "{subject} ({}{more_text}); run duplicate-prose score to store the scores, then run duplicate-prose report again",
            missing.join(", ")
        ));
    }
    add_equal_text_pairs(&index, &mut scored);
    return Ok(dedupe_scored_pairs(scored));
}

/// What:
///     Adds every pair of equal-text passages in different files that is allowed to be compared.
/// Why:
///     Equal texts in different files are reported with score one
///     even when the nearest-neighbour search did not include every pair among many copies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addEqualTextPairs(index, scored): void {
///   // group passage indexes by text hash, then add allowed cross-file pairs with score 1
/// }
/// ```
fn add_equal_text_pairs(
    index: &PassageIndex,
    scored: &mut Vec<ScoredPair>,
) {
    // `HashMap::new()` maps each path name to its id so settings pairs can be resolved.
    let mut path_ids: HashMap<&str, usize> = HashMap::new();
    for (path_id, path) in index.paths.iter().enumerate() {
        path_ids.insert(path.as_str(), path_id);
    }
    // `HashSet::new()` holds the ordered path-id pairs that must never be compared.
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
    // `HashMap::new()` groups passage indexes by the hash of their text.
    let mut by_hash: HashMap<[u8; 32], Vec<usize>> = HashMap::new();
    for (passage_index, position) in index.positions.iter().enumerate() {
        by_hash.entry(position.text_sha256).or_default().push(passage_index);
    }
    for bucket in by_hash.values() {
        for left in 0..bucket.len() {
            for right in (left + 1)..bucket.len() {
                let first: usize = bucket[left];
                let second: usize = bucket[right];
                let first_path: usize = index.positions[first].path_id;
                let second_path: usize = index.positions[second].path_id;
                if first_path == second_path {
                    continue;
                }
                let ordered: (usize, usize) = if first_path < second_path {
                    (first_path, second_path)
                } else {
                    (second_path, first_path)
                };
                if forbidden.contains(&ordered) {
                    continue;
                }
                scored.push(ScoredPair {
                    first,
                    second,
                    score: IDENTICAL_TEXT_SCORE,
                });
            }
        }
    }
}

/// What:
///     Keeps one entry per unordered pair,
///     with the higher score if the pair was added twice.
/// Why:
///     An equal-text pair can arrive both from the candidate search and from the equal-text buckets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dedupeScoredPairs(pairs): ScoredPair[] // sort by (first, second), keep max score
/// ```
fn dedupe_scored_pairs(mut pairs: Vec<ScoredPair>) -> Vec<ScoredPair> {
    pairs.sort_unstable_by(|left, right| {
        return left
            .first
            .cmp(&right.first)
            .then_with(|| return left.second.cmp(&right.second));
    });
    // `Vec::new()` builds one entry per unique pair.
    let mut unique: Vec<ScoredPair> = Vec::new();
    for pair in pairs {
        if let Some(last) = unique.last_mut()
            && last.first == pair.first
            && last.second == pair.second
        {
            if pair.score > last.score {
                last.score = pair.score;
            }
            continue;
        }
        unique.push(pair);
    }
    return unique;
}

/// What:
///     Checks the vector index built from the second scan lines up with the first scan's passages.
/// Why:
///     A file changed between scans would pair the wrong passages or bytes;
///     refusing with a rerun message keeps the report from showing mixed facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function verifyIndexMatches(index, passages): void
/// ```
fn verify_index_matches(
    index: &PassageIndex,
    passages: &[ReportPassage],
) -> Result<(), String> {
    if index.positions.len() != passages.len() {
        return Err(format!(
            "the listed passages changed during the report ({} then {}); run duplicate-prose report again when no other program edits the Markdown files",
            passages.len(),
            index.positions.len()
        ));
    }
    for (position_index, position) in index.positions.iter().enumerate() {
        let expected: &ReportPassage = &passages[position_index];
        let path: &str = index.paths[position.path_id].as_str();
        if path != expected.path
            || position.start_line != expected.start_line
            || position.text_sha256 != expected.text_sha256
        {
            return Err(format!(
                "{}: passage at line {} changed during the report; run duplicate-prose report again when no other program edits the Markdown files",
                expected.path, expected.start_line
            ));
        }
    }
    return Ok(());
}
