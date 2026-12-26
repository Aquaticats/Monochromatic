//! What:
//!     Unit controls for the Voyage rerank answer validation and instruction.
//! Why:
//!     They check reordered answers,
//!     wrong counts and indexes without a server.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // rerank_api.test.ts
//! ```

/// Import everything the parent module defines,
/// including its private helpers.
/// What:
///     `super::*` brings `parse_rerank_response` and `ParsedRerank` into this test module.
/// Why:
///     These tests call the same validation the score command calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as rerankApi from './rerank_api.ts';
/// ```
use super::*;
/// Import the serializer derive for the test answer structs.
/// What:
///     `Serialize` is the trait behind the derive that writes a test response as JSON.
/// Why:
///     The tests build answers in any order without the banned `serde_json::json!`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.stringify(record).
/// ```
use serde::Serialize;

/// What:
///     One test score entry with its index and score.
/// Why:
///     The helper builds answers with chosen indexes and returned order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TestItem = { index: number; relevance_score: number };
/// ```
#[derive(Serialize)]
struct TestItem {
    /// The index this test answer claims for the document.
    index: usize,
    /// The relevance score this test item reports.
    relevance_score: f64,
}

/// What:
///     The usage section of a test answer.
/// Why:
///     Every valid test response needs a token total for the cost row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TestUsage = { total_tokens: number };
/// ```
#[derive(Serialize)]
struct TestUsage {
    /// The token total this test answer reports.
    total_tokens: u64,
}

/// What:
///     One complete test answer body.
/// Why:
///     The serializer writes the same fields Voyage's rerank answer carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TestResponse = { data: TestItem[]; usage: TestUsage };
/// ```
#[derive(Serialize)]
struct TestResponse {
    /// The answer items in the order the test lists them.
    data: Vec<TestItem>,
    /// The usage section of this test answer.
    usage: TestUsage,
}

/// What:
///     Builds a rerank response JSON body with chosen entries.
/// Why:
///     Each validation test needs a valid answer with one field changed to be wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function responseBody(entries: [number, number][], totalTokens: number): string {
///   return JSON.stringify({ data: entries.map(([index, score]) => ({ index, relevance_score: score })), usage: { total_tokens: totalTokens } });
/// }
/// ```
fn response_body(
    entries: &[(usize, f64)],
    total_tokens: u64,
) -> String {
    let items: Vec<TestItem> = entries
        .iter()
        .map(|(index, score)| {
            return TestItem {
                index: *index,
                relevance_score: *score,
            };
        })
        .collect();
    let response: TestResponse = TestResponse {
        data: items,
        usage: TestUsage {
            total_tokens,
        },
    };
    return serde_json::to_string(&response).expect("a response body serializes");
}

/// What:
///     Checks a reordered answer still returns scores in request document order.
/// Why:
///     Voyage sorts results by descending score,
///     so each score must be placed by its `index`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a valid response parses with its scores and tokens', () => { ... });
/// ```
#[test]
fn a_reordered_response_parses_in_request_order() {
    let entries: Vec<(usize, f64)> = vec![(1, 0.25), (0, 0.75)];
    let body: String = response_body(entries.as_slice(), 37);
    let parsed: ParsedRerank = parse_rerank_response(body.as_str(), 2, "score")
        .expect("a reordered response parses");
    assert_eq!(parsed.scores, vec![0.75, 0.25]);
    assert_eq!(parsed.tokens, 37);
}

/// What:
///     Checks an answer with the wrong number of scores is refused with both counts.
/// Why:
///     Pairing scores with the wrong document hashes would store wrong results under a paid answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a response with the wrong count is refused', () => { ... });
/// ```
#[test]
fn a_response_with_the_wrong_count_is_refused() {
    let entries: Vec<(usize, f64)> = vec![(0, 0.5)];
    let body: String = response_body(entries.as_slice(), 10);
    let error: String = parse_rerank_response(body.as_str(), 2, "score")
        .expect_err("a count of one for two documents is wrong");
    assert!(error.contains("returned 1 rerank scores for 2 documents"));
    assert!(error.contains("run duplicate-prose score again"));
}

/// What:
///     Checks duplicate and out-of-range indexes and non-finite scores are refused.
/// Why:
///     A response that does not name each requested document once cannot be paired with its hash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('bad indexes and scores are refused', () => { ... });
/// ```
#[test]
fn duplicate_and_out_of_range_indexes_are_refused() {
    let duplicated: Vec<(usize, f64)> = vec![(0, 0.5), (0, 0.25)];
    let duplicated_body: String = response_body(duplicated.as_slice(), 2);
    let duplicate_error: String = parse_rerank_response(duplicated_body.as_str(), 2, "score")
        .expect_err("a repeated index is refused");
    assert!(duplicate_error.contains("index 0 more than once"));
    let out_of_range: Vec<(usize, f64)> = vec![(2, 0.5)];
    let out_of_range_body: String = response_body(out_of_range.as_slice(), 2);
    let range_error: String = parse_rerank_response(out_of_range_body.as_str(), 1, "score")
        .expect_err("an index past the count is refused");
    assert!(range_error.contains("rerank index 2 for 1 documents"));
    let non_finite: Vec<(usize, f64)> = vec![(0, f64::NAN)];
    let non_finite_body: String = response_body(non_finite.as_slice(), 2);
    let finite_error: String = parse_rerank_response(non_finite_body.as_str(), 1, "score")
        .expect_err("a non-finite score is refused");
    assert!(finite_error.contains("non-finite rerank score"));
}

/// What:
///     Checks the accepted instruction text and the reranker limits are the planned values.
/// Why:
///     The instruction is part of each stored score key and the limits shape every request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the rerank instruction and limits match the accepted plan', () => { ... });
/// ```
#[test]
fn the_instruction_and_limits_match_the_accepted_plan() {
    assert_eq!(
        RERANK_INSTRUCTION,
        "Relevant means that the document states the same idea or gives the same instruction as the text, in any wording, so that one of the two could be deleted. A document that only shares the topic is not relevant.\nText: "
    );
    assert_eq!(MAX_RERANK_DOCUMENTS_PER_REQUEST, 1000);
    assert_eq!(MAX_RERANK_TOKENS_PER_REQUEST, 600_000);
    assert_eq!(RERANK_LITE_MODEL, "rerank-3-lite");
    assert_eq!(RERANK_INSTRUCTED_MODEL, "rerank-2.5");
    assert_eq!(
        VOYAGE_RERANK_ENDPOINT_ENV,
        "DUPLICATE_PROSE_VOYAGE_RERANK_ENDPOINT"
    );
}
