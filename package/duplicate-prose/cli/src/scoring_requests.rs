//! What:
//!     Turns candidate pairs and stored scores into the rerank requests still to ask:
//!     which directions are missing,
//!     which pairs pass the second model's threshold,
//!     and how documents fit under Voyage's rerank request limits.
//! Why:
//!     One module owns the direction rule,
//!     the request token formula and the grouping by query,
//!     so the estimate and the real run shape identical requests.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // scoringRequests.ts
//! export function planLiteDirections(index, pairs, lookup): LitePlan
//! export function planInstructedDirections(index, pairs, liteLookup, instructedLookup, includeUnknown): number[][]
//! export function buildPhaseTasks(index, directions, model, instruction): RerankTask[]
//! ```

/// Import the map that groups directions by query and the set of questions already planned.
/// What:
///     `HashMap` keeps unique query keys with no order;
///     its sibling `BTreeMap` keeps sorted order.
///     `HashSet` keeps unique values,
///     and its `insert` answers whether a value is new.
/// Why:
///     Grouping missing directions by query gives one request list per query passage.
///     A text that stands in several files would otherwise be asked,
///     and paid for,
///     once for each of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Map<number, number[]>() and new Set<string>().
/// ```
use std::collections::{
    HashMap,
    HashSet,
};

/// Import the rerank request limits.
/// What:
///     `MAX_RERANK_DOCUMENTS_PER_REQUEST` is 1000 and `MAX_RERANK_TOKENS_PER_REQUEST` is 600000.
///     `MAX_RERANK_QUERY_TOKENS` is 8000.
/// Why:
///     Splitting uses exactly the provider's per-request limits,
///     and a query over its own limit is marked to be shortened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MAX_RERANK_DOCUMENTS_PER_REQUEST, MAX_RERANK_QUERY_TOKENS, MAX_RERANK_TOKENS_PER_REQUEST } from './rerank_api.ts';
/// ```
use crate::rerank_api::{
    MAX_RERANK_DOCUMENTS_PER_REQUEST,
    MAX_RERANK_QUERY_TOKENS,
    MAX_RERANK_TOKENS_PER_REQUEST,
};
/// Import the stored-score lookup type.
/// What:
///     `ScoreLookup::score` answers one stored directional score or `None`.
/// Why:
///     The direction plans ask the database only for keys of candidate pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScoreLookup } from './rerank_store.ts';
/// ```
use crate::rerank_store::ScoreLookup;
/// Import the passage index and candidate pair types.
/// What:
///     `PassageIndex` supplies positions,
///     hashes and token estimates;
///     `CandidatePair` names the two passage indexes of one pair.
/// Why:
///     Every plan reads the same indexed facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CandidatePair, PassageIndex } from './scoring_index.ts';
/// ```
use crate::scoring_index::{
    CandidatePair,
    PassageIndex,
};
/// Import the two reranker settings and the shared token estimator.
/// What:
///     `SECOND_MODEL_THRESHOLD` is 0.65 and `IDENTICAL_TEXT_SCORE` is 1,
///     and `estimated_tokens_for_text` estimates the instruction's tokens.
/// Why:
///     The direction plan applies the plan's threshold and never asks for equal-text pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { IDENTICAL_TEXT_SCORE, SECOND_MODEL_THRESHOLD } from './scoring_settings.ts';
/// import { estimatedTokensForText } from './voyage_api.ts';
/// ```
use crate::scoring_settings::SECOND_MODEL_THRESHOLD;
/// Import the shared token estimator.
/// What:
///     `estimated_tokens_for_text` estimates one text's Voyage tokens from its character count.
/// Why:
///     An instructed query adds the instruction's estimated tokens to the passage estimate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { estimatedTokensForText } from './voyage_api.ts';
/// ```
use crate::voyage_api::estimated_tokens_for_text;

/// What:
///     The result of checking which first-model directions are missing.
/// Why:
///     The real run asks those directions,
///     while the estimate prints how many pairs and requests they make.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LitePlan = { directions: [number, number][]; pairsMissingLite: number };
/// ```
pub(crate) struct LitePlan {
    /// Missing directions as query passage index and document passage index.
    pub directions: Vec<(usize, usize)>,
    /// How many non-equal pairs lack at least one first-model direction.
    pub pairs_missing_lite: usize,
}

/// What:
///     Plans the missing first-model directions for every non-equal candidate pair.
/// Why:
///     A stored direction is never asked again,
///     equal texts get their score of 1 without a request,
///     and each missing direction is grouped later by its query.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planLiteDirections(index: PassageIndex, pairs: CandidatePair[], lookup?: ScoreLookup): LitePlan
/// ```
pub(crate) fn plan_lite_directions(
    index: &PassageIndex,
    pairs: &[CandidatePair],
    mut lookup: Option<&mut ScoreLookup<'_>>,
    lite_model: &str,
) -> Result<LitePlan, String> {
    // `Vec::new()` collects each missing (query, document) passage pair.
    let mut directions: Vec<(usize, usize)> = Vec::new();
    // `HashSet` keeps each question once: which text is asked about which other one.
    let mut planned: HashSet<([u8; 32], [u8; 32])> = HashSet::new();
    // `pairs_missing_lite` counts pairs whose first-model average is not fully stored.
    let mut pairs_missing_lite: usize = 0;
    for pair in pairs {
        let first_hash = index.positions[pair.first].text_sha256;
        let second_hash = index.positions[pair.second].text_sha256;
        if first_hash == second_hash {
            // Equal texts in different files get score 1 without a Voyage request.
            continue;
        }
        let forward: Option<f64> = match lookup.as_deref_mut() {
            Some(active) => active.score(lite_model, "", &first_hash, &second_hash)?,
            None => None,
        };
        let backward: Option<f64> = match lookup.as_deref_mut() {
            Some(active) => active.score(lite_model, "", &second_hash, &first_hash)?,
            None => None,
        };
        if forward.is_none() || backward.is_none() {
            pairs_missing_lite += 1;
            // `insert` answers false for texts already planned, which stand in more than one file.
            if forward.is_none() && planned.insert((first_hash, second_hash)) {
                directions.push((pair.first, pair.second));
            }
            if backward.is_none() && planned.insert((second_hash, first_hash)) {
                directions.push((pair.second, pair.first));
            }
        }
    }
    return Ok(LitePlan {
        directions,
        pairs_missing_lite,
    });
}

/// What:
///     Plans the missing second-model directions for pairs whose first-model average is high enough.
/// Why:
///     Only pairs from the named threshold up reach the second model,
///     with its instruction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planInstructedDirections(index, pairs, liteLookup, instructedLookup, liteModel, instructedModel, instruction, includeUnknown): [number, number][]
/// ```
pub(crate) fn plan_instructed_directions(
    index: &PassageIndex,
    pairs: &[CandidatePair],
    mut lite_lookup: Option<&mut ScoreLookup<'_>>,
    mut instructed_lookup: Option<&mut ScoreLookup<'_>>,
    lite_model: &str,
    instructed_model: &str,
    instruction: &str,
    include_unknown: bool,
) -> Result<Vec<(usize, usize)>, String> {
    // `Vec::new()` collects each missing second-model direction.
    let mut directions: Vec<(usize, usize)> = Vec::new();
    // `HashSet` keeps each question once: which text is asked about which other one.
    let mut planned: HashSet<([u8; 32], [u8; 32])> = HashSet::new();
    for pair in pairs {
        let first_hash = index.positions[pair.first].text_sha256;
        let second_hash = index.positions[pair.second].text_sha256;
        if first_hash == second_hash {
            continue;
        }
        let forward_lite: Option<f64> = match lite_lookup.as_deref_mut() {
            Some(active) => active.score(lite_model, "", &first_hash, &second_hash)?,
            None => None,
        };
        let backward_lite: Option<f64> = match lite_lookup.as_deref_mut() {
            Some(active) => active.score(lite_model, "", &second_hash, &first_hash)?,
            None => None,
        };
        let qualifies: bool = match (forward_lite, backward_lite) {
            (Some(forward), Some(backward)) => {
                let average: f64 = (forward + backward) / 2.0;
                average >= SECOND_MODEL_THRESHOLD
            }
            _ => include_unknown,
        };
        if !qualifies {
            continue;
        }
        let forward_instructed: Option<f64> = match instructed_lookup.as_deref_mut() {
            Some(active) => {
                active.score(instructed_model, instruction, &first_hash, &second_hash)?
            }
            None => None,
        };
        let backward_instructed: Option<f64> = match instructed_lookup.as_deref_mut() {
            Some(active) => {
                active.score(instructed_model, instruction, &second_hash, &first_hash)?
            }
            None => None,
        };
        // The same check as for the first model: one question for each two texts.
        if forward_instructed.is_none() && planned.insert((first_hash, second_hash)) {
            directions.push((pair.first, pair.second));
        }
        if backward_instructed.is_none() && planned.insert((second_hash, first_hash)) {
            directions.push((pair.second, pair.first));
        }
    }
    return Ok(directions);
}

/// What:
///     One rerank request's model,
///     instruction,
///     query passage and document passages.
/// Why:
///     Workers need the passage indexes to load the texts and build the cost row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RerankTask = { model: string; instruction: string; queryPassage: number; documentPassages: number[]; shorten: boolean };
/// ```
pub(crate) struct RerankTask {
    /// The reranker model name for this request.
    pub model: &'static str,
    /// The instruction in front of the query,
    /// empty for the first model.
    pub instruction: &'static str,
    /// Passage index of the one query.
    pub query_passage: usize,
    /// Passage indexes of the documents compared with the query.
    pub document_passages: Vec<usize>,
    /// Whether Voyage may read only the first part of the query,
    /// because the whole of it is longer than its rerankers take.
    pub shorten: bool,
}

/// What:
///     Estimates one query's tokens including any instruction prefix.
/// Why:
///     Rerank request splitting and the printed estimate count the query tokens the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function queryEstimatedTokens(index, queryPassage, instruction): number {
///   return index.positions[queryPassage].estimatedTokens + (instruction ? estimatedTokensForText(instruction) : 0);
/// }
/// ```
pub(crate) fn query_estimated_tokens(
    index: &PassageIndex,
    query_passage: usize,
    instruction: &str,
) -> usize {
    let base: usize = index.positions[query_passage].estimated_tokens;
    if instruction.is_empty() {
        return base;
    }
    return base.saturating_add(estimated_tokens_for_text(instruction));
}

/// What:
///     Estimates the tokens one rerank request counts.
/// Why:
///     Voyage counts query tokens times documents plus all document tokens,
///     and both splitting and `--estimate` use this formula.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function requestEstimatedTokens(queryTokens: number, documentTokens: number[]): number {
///   return queryTokens * documentTokens.length + documentTokens.reduce((a, b) => a + b, 0);
/// }
/// ```
pub(crate) fn request_estimated_tokens(
    query_tokens: usize,
    document_tokens: &[usize],
) -> usize {
    let document_sum: usize = document_tokens.iter().sum();
    return query_tokens
        .saturating_mul(document_tokens.len())
        .saturating_add(document_sum);
}

/// What:
///     Splits one query's documents into ranges under both rerank request limits.
/// Why:
///     Each request stays under 1000 documents and 600000 estimated tokens,
///     and a single over-limit document still forms a range so the server refusal can be reported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function split_document_ranges(queryTokens: number, documentTokens: number[]): [number, number][]
/// ```
pub(crate) fn split_document_ranges(
    query_tokens: usize,
    document_tokens: &[usize],
) -> Vec<(usize, usize)> {
    // `Vec::new()` holds each half-open range `[start, end)` of one request.
    let mut ranges: Vec<(usize, usize)> = Vec::new();
    // `start` is the first document index of the range being built.
    let mut start: usize = 0;
    // `document_sum` is the estimated token sum of documents already in this range.
    let mut document_sum: usize = 0;
    for (index, tokens) in document_tokens.iter().enumerate() {
        let count_after: usize = index - start + 1;
        let total_after: usize = query_tokens
            .saturating_mul(count_after)
            .saturating_add(document_sum)
            .saturating_add(*tokens);
        let too_many_documents: bool = count_after > MAX_RERANK_DOCUMENTS_PER_REQUEST;
        let too_many_tokens: bool = index > start && total_after > MAX_RERANK_TOKENS_PER_REQUEST;
        if too_many_documents || too_many_tokens {
            ranges.push((start, index));
            start = index;
            document_sum = 0;
        }
        document_sum = document_sum.saturating_add(*tokens);
    }
    if start < document_tokens.len() {
        ranges.push((start, document_tokens.len()));
    }
    return ranges;
}

/// What:
///     Groups missing directions by query and splits each query into request tasks.
/// Why:
///     One passage queries all passages it is compared with as documents,
///     under the provider's limits,
///     and equal-text pairs produce no direction so cost nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildPhaseTasks(index, directions, model, instruction): RerankTask[]
/// ```
pub(crate) fn build_phase_tasks(
    index: &PassageIndex,
    directions: &[(usize, usize)],
    model: &'static str,
    instruction: &'static str,
) -> Vec<RerankTask> {
    // `HashMap::new()` groups document passage indexes under each query passage.
    let mut by_query: HashMap<usize, Vec<usize>> = HashMap::new();
    // `Vec::new()` keeps the order queries first appear so task order is deterministic.
    let mut query_order: Vec<usize> = Vec::new();
    for (query, document) in directions {
        if !by_query.contains_key(query) {
            query_order.push(*query);
        }
        by_query.entry(*query).or_default().push(*document);
    }
    // `Vec::new()` holds one task per document range of each query.
    let mut tasks: Vec<RerankTask> = Vec::new();
    for query in query_order {
        let Some(documents) = by_query.get(&query) else {
            continue;
        };
        let query_tokens: usize = query_estimated_tokens(index, query, instruction);
        let document_tokens: Vec<usize> = documents
            .iter()
            .map(|passage| return index.positions[*passage].estimated_tokens)
            .collect();
        for (start, end) in split_document_ranges(query_tokens, document_tokens.as_slice()) {
            tasks.push(RerankTask {
                model,
                instruction,
                query_passage: query,
                document_passages: documents[start..end].to_vec(),
                shorten: query_tokens > MAX_RERANK_QUERY_TOKENS,
            });
        }
    }
    return tasks;
}

/// What:
///     Sums the estimated tokens of a list of rerank tasks.
/// Why:
///     `--estimate` prints the estimated tokens for every request it would send.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tasksEstimatedTokens(index, tasks): number
/// ```
pub(crate) fn tasks_estimated_tokens(
    index: &PassageIndex,
    tasks: &[RerankTask],
) -> usize {
    // `sum` adds each task's query-times-documents plus document tokens.
    let mut total: usize = 0;
    for task in tasks {
        let query_tokens: usize =
            query_estimated_tokens(index, task.query_passage, task.instruction);
        let document_tokens: Vec<usize> = task
            .document_passages
            .iter()
            .map(|passage| return index.positions[*passage].estimated_tokens)
            .collect();
        total = total.saturating_add(request_estimated_tokens(
            query_tokens,
            document_tokens.as_slice(),
        ));
    }
    return total;
}
