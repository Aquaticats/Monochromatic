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
///     Grouping missing directions by query gives one request list per query place.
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

/// Import what answers stored scores.
/// What:
///     `ScoreSource` is anything that answers a stored directional score or `None`,
///     the database file or a table read into memory.
/// Why:
///     The plan asks which scores are missing and does not care where they are read from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScoreSource } from './placeResult.ts';
/// ```
use crate::place_result::ScoreSource;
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
/// Import the place index and candidate pair types.
/// What:
///     `PlaceIndex` supplies positions,
///     hashes and token estimates;
///     `CandidatePair` names the two place indexes of one pair.
/// Why:
///     Every plan reads the same indexed facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CandidatePair, PlaceIndex } from './scoring_index.ts';
/// ```
use crate::scoring_index::{
    CandidatePair,
    PlaceIndex,
};
/// Import the shared token estimator.
/// What:
///     `estimated_tokens_for_text` estimates one text's Voyage tokens from its character count.
/// Why:
///     An instructed query adds the instruction's estimated tokens to the place estimate.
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
    /// Missing directions as query place index and document place index.
    pub directions: Vec<(usize, usize)>,
    /// How many non-equal pairs lack at least one first-model direction.
    pub pairs_missing_lite: usize,
}

/// What:
///     The result of checking which second-model directions are missing.
/// Why:
///     The real run asks only these directions,
///     while the estimate prints how many pairs they make and whether the count is an upper limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InstructedPlan = { directions: [number, number][]; pairsMissingInstructed: number; upperLimit: boolean };
/// ```
pub(crate) struct InstructedPlan {
    /// Missing directions as query place index and document place index.
    pub directions: Vec<(usize, usize)>,
    /// How many qualifying pairs lack at least one second-model direction.
    pub pairs_missing_instructed: usize,
    /// Whether missing first-model scores made this plan an upper limit of what may be asked.
    pub upper_limit: bool,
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
/// function planLiteDirections(index: PlaceIndex, pairs: CandidatePair[], lookup: ScoreLookup | undefined, liteModel: string, instruction: string): LitePlan
/// ```
pub(crate) fn plan_lite_directions(
    index: &PlaceIndex,
    pairs: &[CandidatePair],
    mut lookup: Option<&mut dyn ScoreSource>,
    lite_model: &str,
    instruction: &str,
) -> Result<LitePlan, String> {
    // `Vec::new()` collects each missing (query, document) place pair.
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
            Some(active) => {
                active.stored_score(lite_model, instruction, &first_hash, &second_hash)?
            }
            None => None,
        };
        let backward: Option<f64> = match lookup.as_deref_mut() {
            Some(active) => {
                active.stored_score(lite_model, instruction, &second_hash, &first_hash)?
            }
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
/// function planInstructedDirections(index, pairs, lookup, liteModel, instructedModel, instruction, threshold, includeUnknown): InstructedPlan
/// ```
pub(crate) fn plan_instructed_directions(
    index: &PlaceIndex,
    pairs: &[CandidatePair],
    mut lookup: Option<&mut dyn ScoreSource>,
    lite_model: &str,
    instructed_model: &str,
    instruction: &str,
    threshold: f64,
    include_unknown: bool,
) -> Result<InstructedPlan, String> {
    // `Vec::new()` collects each missing second-model direction.
    let mut directions: Vec<(usize, usize)> = Vec::new();
    // `HashSet` keeps each question once: which text is asked about which other one.
    let mut planned: HashSet<([u8; 32], [u8; 32])> = HashSet::new();
    // `usize` counts pairs that lack at least one second-model direction.
    let mut pairs_missing_instructed: usize = 0;
    // `bool` records whether missing first-model scores made any pair's qualification unknown.
    let mut upper_limit: bool = false;
    for pair in pairs {
        let first_hash = index.positions[pair.first].text_sha256;
        let second_hash = index.positions[pair.second].text_sha256;
        if first_hash == second_hash {
            continue;
        }
        let forward_lite: Option<f64> = match lookup.as_deref_mut() {
            Some(active) => {
                active.stored_score(lite_model, instruction, &first_hash, &second_hash)?
            }
            None => None,
        };
        let backward_lite: Option<f64> = match lookup.as_deref_mut() {
            Some(active) => {
                active.stored_score(lite_model, instruction, &second_hash, &first_hash)?
            }
            None => None,
        };
        let lite_pass: Option<bool> = match (forward_lite, backward_lite) {
            (Some(forward), Some(backward)) => Some(forward.max(backward) >= threshold),
            _ => None,
        };
        if lite_pass == Some(false) {
            continue;
        }
        if lite_pass.is_none() {
            upper_limit = true;
            if !include_unknown {
                continue;
            }
        }
        let forward_instructed: Option<f64> = match lookup.as_deref_mut() {
            Some(active) => {
                active.stored_score(instructed_model, instruction, &first_hash, &second_hash)?
            }
            None => None,
        };
        let backward_instructed: Option<f64> = match lookup.as_deref_mut() {
            Some(active) => {
                active.stored_score(instructed_model, instruction, &second_hash, &first_hash)?
            }
            None => None,
        };
        let mut pair_missing: bool = false;
        // The same check as for the first model: one question for each two texts.
        if forward_instructed.is_none() {
            pair_missing = true;
            if planned.insert((first_hash, second_hash)) {
                directions.push((pair.first, pair.second));
            }
        }
        if backward_instructed.is_none() {
            pair_missing = true;
            if planned.insert((second_hash, first_hash)) {
                directions.push((pair.second, pair.first));
            }
        }
        if pair_missing {
            pairs_missing_instructed += 1;
        }
    }
    return Ok(InstructedPlan {
        directions,
        pairs_missing_instructed,
        upper_limit,
    });
}

/// What:
///     One rerank request's model,
///     instruction,
///     query place and document places.
/// Why:
///     Workers need the place indexes to load the texts and build the cost row.
///
/// What:
///     Which text of the run is the query of one rerank task.
/// Why:
///     Steps 3 and 4 query a whole place,
///     while step 5 queries one statement of the statement index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RerankQuery = { kind: 'place'; place: number } | { kind: 'statement'; statement: number };
/// ```
#[derive(Clone, Copy, Debug)]
pub(crate) enum RerankQuery {
    /// The query is the whole text of this place index.
    Place(
        /// The place index whose text is the query.
        usize,
    ),
    /// The query is this statement id in the statement index.
    Statement(
        /// The statement id whose text is the query.
        usize,
    ),
}

/// What:
///     One rerank request's model,
///     instruction,
///     query,
///     query token estimate and document places.
/// Why:
///     Workers need the query identity and the document places to load the texts and build the cost row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RerankTask = { model: string; instruction: string; query: RerankQuery; queryTokens: number; documentPlaces: number[]; shorten: boolean };
/// ```
pub(crate) struct RerankTask {
    /// The reranker model name for this request.
    pub model: &'static str,
    /// The instruction in front of the query.
    pub instruction: &'static str,
    /// Which text the request asks about.
    pub query: RerankQuery,
    /// The estimated token count of the query including any instruction prefix.
    pub query_tokens: usize,
    /// Place indexes of the documents compared with the query.
    pub document_places: Vec<usize>,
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
/// function queryEstimatedTokens(index, queryPlace, instruction): number {
///   return index.positions[queryPlace].estimatedTokens + (instruction ? estimatedTokensForText(instruction) : 0);
/// }
/// ```
pub(crate) fn query_estimated_tokens(
    index: &PlaceIndex,
    query_place: usize,
    instruction: &str,
) -> usize {
    let base: usize = index.positions[query_place].estimated_tokens;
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
///     One place queries all places it is compared with as documents,
///     under the provider's limits,
///     and equal-text pairs produce no direction so cost nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildPhaseTasks(index, directions, model, instruction): RerankTask[]
/// ```
pub(crate) fn build_phase_tasks(
    index: &PlaceIndex,
    directions: &[(usize, usize)],
    model: &'static str,
    instruction: &'static str,
) -> Vec<RerankTask> {
    // `HashMap::new()` groups document place indexes under each query place.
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
            .map(|place| return index.positions[*place].estimated_tokens)
            .collect();
        for (start, end) in split_document_ranges(query_tokens, document_tokens.as_slice()) {
            tasks.push(RerankTask {
                model,
                instruction,
                query: RerankQuery::Place(query),
                query_tokens,
                document_places: documents[start..end].to_vec(),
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
    index: &PlaceIndex,
    tasks: &[RerankTask],
) -> usize {
    // `sum` adds each task's query-times-documents plus document tokens.
    let mut total: usize = 0;
    for task in tasks {
        let document_tokens: Vec<usize> = task
            .document_places
            .iter()
            .map(|place| return index.positions[*place].estimated_tokens)
            .collect();
        total = total.saturating_add(request_estimated_tokens(
            task.query_tokens,
            document_tokens.as_slice(),
        ));
    }
    return total;
}
