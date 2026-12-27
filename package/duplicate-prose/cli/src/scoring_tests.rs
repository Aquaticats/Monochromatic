//! What:
//!     Unit controls for the score command's pure request shaping and named settings.
//! Why:
//!     They check the rerank token formula,
//!     the 1000-document and 600000-token splits,
//!     the threshold,
//!     and the equal-text rows without a server or database.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // scoring.test.ts
//! ```

/// Import everything the parent module defines,
/// including its private helpers.
/// What:
///     `super::*` brings the score entry point and helpers into this test module.
/// Why:
///     These tests call the same request shaping the command calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as scoring from './scoring.ts';
/// ```
use super::*;
/// Import the once instruction the score steps store.
/// What:
///     `RERANK_INSTRUCTION_ONCE` is the instruction in front of both `once` queries;
///     its sibling `RERANK_INSTRUCTION_SAYS` belongs to step 5.
/// Why:
///     The equal-text row test checks the exact instruction key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RERANK_INSTRUCTION_ONCE } from './rerankApi.ts';
/// ```
use crate::rerank_api::RERANK_INSTRUCTION_ONCE;
/// Import the rerank limit constants the split test names directly.
/// What:
///     `MAX_RERANK_DOCUMENTS_PER_REQUEST` is 1000 and `MAX_RERANK_TOKENS_PER_REQUEST` is 600000.
/// Why:
///     The expected ranges derive from the provider's named limits rather than literals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MAX_RERANK_DOCUMENTS_PER_REQUEST, MAX_RERANK_TOKENS_PER_REQUEST } from './rerank_api.ts';
/// ```
use crate::rerank_api::{
    MAX_RERANK_DOCUMENTS_PER_REQUEST,
    MAX_RERANK_TOKENS_PER_REQUEST,
};
/// Import the place index types for the task-building check.
/// What:
///     `PlaceIndex` and `PlacePosition` carry the facts the planner reads.
/// Why:
///     One small in-memory index checks query grouping without files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PlaceIndex, PlacePosition } from './scoring_index.ts';
/// ```
use crate::scoring_index::{
    PlaceIndex,
    PlacePosition,
};
/// Import the request shaping helpers from the planning module.
/// What:
///     `request_estimated_tokens`,
/// `split_document_ranges` and `build_phase_tasks` shape requests,
///     and `split_document_ranges` returns the half-open document ranges.
/// Why:
///     The split test calls the same code the command calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { requestEstimatedTokens, splitDocumentRanges } from './scoring_requests.ts';
/// ```
use crate::scoring_requests::{
    build_phase_tasks,
    request_estimated_tokens,
    split_document_ranges,
};
/// Import the vector width constant.
/// What:
///     `VOYAGE_VECTOR_WIDTH` is 1024.
/// Why:
///     The empty vector collection must have the model's width.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VOYAGE_VECTOR_WIDTH } from './voyage_api.ts';
/// ```
use crate::voyage_api::VOYAGE_VECTOR_WIDTH;
/// Import the vector collection to make the empty index's vectors field.
/// What:
///     `Vectors::with_capacity(width, 0)` makes an empty collection of the model width.
/// Why:
///     Task building never searches vectors but the index type carries one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Vectors } from '@monochromatic-dev/nearest-vectors-core';
/// ```
use monochromatic_nearest_vectors::Vectors;

/// What:
///     Checks the score command's named settings hold the plan's values.
/// Why:
///     The method for places fixes ten neighbours and 0.5 similarity,
///     and the plan fixes 0.62 for the first pass and 0.54 for the second,
///     four search threads and twelve requests at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the score settings match the accepted plan', () => { ... });
/// ```
#[test]
fn the_score_settings_match_the_accepted_plan() {
    assert_eq!(crate::scoring_settings::NEAREST_NEIGHBOURS_PER_PLACE, 10);
    assert_eq!(crate::scoring_settings::MINIMUM_CANDIDATE_SIMILARITY, 0.5);
    assert_eq!(crate::scoring_settings::DEFAULT_SEARCH_THREADS, 4);
    assert_eq!(
        crate::scoring_settings::SECOND_MODEL_THRESHOLD,
        crate::place_rule::PLACE_RULE_FIRST_PASS_LITE_AT_LEAST
    );
    assert_eq!(crate::place_rule::PLACE_RULE_FIRST_PASS_LITE_AT_LEAST, 0.62);
    assert_eq!(crate::place_rule::PLACE_RULE_SECOND_PASS_AT_LEAST, 0.54);
    assert_eq!(crate::scoring_settings::DEFAULT_REQUESTS_AT_ONCE, 12);
    assert_eq!(crate::scoring_settings::IDENTICAL_TEXT_SCORE, 1.0);
    assert_eq!(
        crate::scoring_settings::SCORE_COMMIT_BATCH_WAIT,
        std::time::Duration::from_secs(1)
    );
}

/// What:
///     Checks the rerank request token formula adds query-times-documents and document tokens.
/// Why:
///     Voyage's limit and the request split both depend on this exact formula.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the rerank token formula matches the provider definition', () => { ... });
/// ```
#[test]
fn the_rerank_token_formula_matches_the_provider_definition() {
    assert_eq!(request_estimated_tokens(10, &[3, 4]), 10 * 2 + 3 + 4);
}

/// What:
///     Checks document ranges split at the document and token limits.
/// Why:
///     Sending more than 1000 documents or 600000 estimated tokens would exceed Voyage's rerank limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('document ranges split at the rerank limits', () => { ... });
/// ```
#[test]
fn document_ranges_split_at_the_rerank_limits() {
    let too_many: Vec<usize> = vec![1; MAX_RERANK_DOCUMENTS_PER_REQUEST + 1];
    let document_ranges: Vec<(usize, usize)> = split_document_ranges(1, too_many.as_slice());
    assert_eq!(
        document_ranges,
        vec![
            (0, MAX_RERANK_DOCUMENTS_PER_REQUEST),
            (
                MAX_RERANK_DOCUMENTS_PER_REQUEST,
                MAX_RERANK_DOCUMENTS_PER_REQUEST + 1
            )
        ]
    );
    let heavy_tokens: usize = MAX_RERANK_TOKENS_PER_REQUEST * 3 / 4;
    let heavy: Vec<usize> = vec![heavy_tokens, heavy_tokens, heavy_tokens];
    let token_ranges: Vec<(usize, usize)> = split_document_ranges(1, heavy.as_slice());
    assert_eq!(token_ranges, vec![(0, 1), (1, 2), (2, 3)]);
    let over: Vec<usize> = vec![MAX_RERANK_TOKENS_PER_REQUEST + 1, 1];
    let over_ranges: Vec<(usize, usize)> = split_document_ranges(1, over.as_slice());
    assert_eq!(over_ranges, vec![(0, 1), (1, 2)]);
    assert!(split_document_ranges(1, &[]).is_empty());
}

/// What:
///     Checks equal-text pairs produce one score 1 row for each model.
/// Why:
///     Equal texts in different files cost nothing and keep both model averages in the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('equal texts produce a score 1 row for both models', () => { ... });
/// ```
#[test]
fn equal_texts_produce_a_score_one_row_for_both_models() {
    let mut hashes: HashSet<[u8; 32]> = HashSet::new();
    hashes.insert([7u8; 32]);
    let rows: Vec<StoredScore> = identical_text_scores(&hashes);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].model, RERANK_LITE_MODEL);
    assert_eq!(rows[0].instruction, RERANK_INSTRUCTION_ONCE);
    assert_eq!(rows[0].score, crate::scoring_settings::IDENTICAL_TEXT_SCORE);
    assert_eq!(rows[1].model, RERANK_INSTRUCTED_MODEL);
    assert_eq!(rows[1].instruction, RERANK_INSTRUCTION_ONCE);
    assert_eq!(rows[1].score, crate::scoring_settings::IDENTICAL_TEXT_SCORE);
    assert_eq!(rows[0].query_sha256, [7u8; 32]);
    assert_eq!(rows[0].document_sha256, [7u8; 32]);
}

/// What:
///     Checks directions for one query group into one request list with the model and instruction.
/// Why:
///     ONE place is the query and the places it is compared with are documents in one request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('directions group by query with model and instruction', () => { ... });
/// ```
#[test]
fn directions_group_by_query_with_model_and_instruction() {
    let mut positions: Vec<PlacePosition> = Vec::new();
    for index in 0..3usize {
        positions.push(PlacePosition {
            path_id: index,
            start_line: 1,
            titles: String::new(),
            paragraph_first_lines: vec![1],
            text: String::new(),
            text_sha256: [index as u8; 32],
            estimated_tokens: 10,
        });
    }
    let index = PlaceIndex {
        never_compared_pairs: Vec::new(),
        paths: vec!["a.md".to_string(), "b.md".to_string(), "c.md".to_string()],
        positions,
        vectors: Vectors::with_capacity(VOYAGE_VECTOR_WIDTH, 0)
            .expect("the model width is nonzero"),
        vector_to_place: Vec::new(),
    };
    let tasks = build_phase_tasks(
        &index,
        &[(0, 1), (0, 2), (2, 0)],
        RERANK_INSTRUCTED_MODEL,
        RERANK_INSTRUCTION_ONCE,
    );
    assert_eq!(tasks.len(), 2);
    assert!(matches!(
        tasks[0].query,
        crate::scoring_requests::RerankQuery::Place(0)
    ));
    assert_eq!(tasks[0].document_places, vec![1, 2]);
    assert_eq!(tasks[0].model, RERANK_INSTRUCTED_MODEL);
    assert_eq!(tasks[0].instruction, RERANK_INSTRUCTION_ONCE);
    assert!(matches!(
        tasks[1].query,
        crate::scoring_requests::RerankQuery::Place(2)
    ));
    assert_eq!(tasks[1].document_places, vec![0]);
}
