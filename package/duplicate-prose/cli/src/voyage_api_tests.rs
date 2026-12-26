//! What:
//!     Unit controls for the Voyage contract:
//!     price lookup,
//!     token estimate,
//!     response validation,
//!     too-large detection and retry waits.
//! Why:
//!     They check each rule on the smallest input with no server or database.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // voyage_api.test.ts
//! ```

/// Import everything the parent module defines,
/// including its private helpers.
/// What:
///     `super::*` brings the constants,
/// structs and private functions into this test module.
/// Why:
///     These tests call the same validation and pricing code the command calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as voyageApi from './voyage_api.ts';
/// ```
use super::*;

/// Import the serializer derive for the test answer structs.
/// What:
///     `Serialize` is the trait behind the derive that writes a test response as JSON.
/// Why:
///     The tests build valid and malformed answers without `serde_json::json!`,
/// whose expansion calls the banned `Result::unwrap`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.stringify(record).
/// ```
use serde::Serialize;

/// What:
///     One test answer item with its index and embedding.
/// Why:
///     The helper builds answers with chosen indexes,
///     including duplicates and out-of-range ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TestItem = { index: number; embedding: number[] };
/// ```
#[derive(Serialize)]
struct TestItem<'a> {
    /// The index this test answer claims for the vector.
    index: usize,
    /// The borrowed vector numbers of this test item.
    embedding: &'a [f32],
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
///     The serializer writes the same fields Voyage's answer carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TestResponse = { data: TestItem[]; usage: TestUsage };
/// ```
#[derive(Serialize)]
struct TestResponse<'a> {
    /// The answer items in the order the test lists them.
    data: Vec<TestItem<'a>>,
    /// The usage section of this test answer.
    usage: TestUsage,
}

/// What:
///     Builds a response JSON body with chosen indexes and vectors.
/// Why:
///     Each validation test needs a valid answer with one field changed to be wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function responseBody(entries: [number, number[]][], totalTokens: number): string {
///   return JSON.stringify({ data: entries.map(([index, embedding]) => ({ index, embedding })), usage: { total_tokens: totalTokens } });
/// }
/// ```
fn response_body(
    entries: &[(usize, &[f32])],
    total_tokens: u64,
) -> String {
    let items: Vec<TestItem<'_>> = entries
        .iter()
        .map(|(index, embedding)| {
            return TestItem {
                index: *index,
                embedding,
            };
        })
        .collect();
    let response: TestResponse<'_> = TestResponse {
        data: items,
        usage: TestUsage {
            total_tokens,
        },
    };
    return serde_json::to_string(&response).expect("a response body serializes");
}

/// What:
///     A valid `voyage-4-large` embedding for test answers.
/// Why:
///     The width must come from the named constant,
///     not a repeated literal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unitVector(): number[] {
///   return Array.from({ length: VOYAGE_VECTOR_WIDTH }, (_, index) => (index === 0 ? 1 : 0));
/// }
/// ```
fn unit_vector() -> Vec<f32> {
    let mut values: Vec<f32> = vec![0.0; VOYAGE_VECTOR_WIDTH];
    values[0] = 1.0;
    return values;
}

/// What:
///     Checks the price table has the model's row with its source and read date.
/// Why:
///     The cost estimate and stored rows must rest on the named price table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('voyage-4-large has its recorded price and source', () => { ... });
/// ```
#[test]
fn voyage_large_has_its_recorded_price_and_source() {
    let price: &ModelPrice = price_for(VOYAGE_MODEL).expect("the named model has a price");
    assert_eq!(price.model, VOYAGE_MODEL);
    assert_eq!(price.us_dollars_per_million_tokens, 0.12);
    assert_eq!(price.source_url, "https://docs.voyageai.com/docs/pricing");
    assert_eq!(price.read_on, "2026-12-26");
}

/// What:
///     Checks a model without a table row is refused by name.
/// Why:
///     A missing price must stop the run rather than count as zero dollars.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a model without a price is an error naming the model', () => { ... });
/// ```
#[test]
fn a_model_without_a_price_is_refused_by_name() {
    let error: String =
        price_for("model-without-price").expect_err("a missing price must be refused");
    assert!(error.contains("model-without-price"));
    assert!(error.contains("no price is recorded"));
    assert!(error.contains("run duplicate-prose embed again"));
}

/// What:
///     Checks the token estimate rounds up by characters and gives tiny text one token.
/// Why:
///     The printed estimate and batching depend on one predictable rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('token estimate rounds up and never returns zero', () => { ... });
/// ```
#[test]
fn token_estimate_rounds_up_and_never_returns_zero() {
    assert_eq!(estimated_tokens_for_text("a"), 1);
    assert_eq!(
        estimated_tokens_for_text("abcd"),
        4usize.div_ceil(ESTIMATED_CHARS_PER_TOKEN)
    );
    assert_eq!(
        estimated_tokens_for_text("ééééé"),
        5usize.div_ceil(ESTIMATED_CHARS_PER_TOKEN)
    );
}

/// What:
///     Checks a valid answer returns vectors in request order and the reported tokens.
/// Why:
///     Validation must not reject the normal answer shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a valid response parses with its vectors and tokens', () => { ... });
/// ```
#[test]
fn a_valid_response_parses_with_its_vectors_and_tokens() {
    let embeddings: Vec<Vec<f32>> = vec![unit_vector(), unit_vector()];
    let entries: Vec<(usize, &[f32])> =
        vec![(0, embeddings[0].as_slice()), (1, embeddings[1].as_slice())];
    let body: String = response_body(entries.as_slice(), 37);
    let parsed: ParsedEmbedding =
        parse_embedding_response(body.as_str(), 2).expect("valid response parses");
    assert_eq!(parsed.vectors.len(), 2);
    assert_eq!(parsed.vectors[0].len(), VOYAGE_VECTOR_WIDTH);
    assert_eq!(parsed.tokens, 37);
}

/// What:
///     Checks an answer with the wrong number of embeddings is refused with both counts.
/// Why:
///     Pairing vectors with the wrong text hashes would store wrong vectors under a paid answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a response with the wrong count is refused', () => { ... });
/// ```
#[test]
fn a_response_with_the_wrong_count_is_refused() {
    let embeddings: Vec<Vec<f32>> = vec![unit_vector()];
    let entries: Vec<(usize, &[f32])> = vec![(0, embeddings[0].as_slice())];
    let body: String = response_body(entries.as_slice(), 10);
    let error: String = parse_embedding_response(body.as_str(), 2)
        .expect_err("a count of one for two texts is wrong");
    assert!(error.contains("returned 1 embeddings for 2 texts"));
    assert!(error.contains("run duplicate-prose embed again"));
}

/// What:
///     Checks an answer with a vector of the wrong width is refused with both widths.
/// Why:
///     `Vectors::add_f32` would refuse the width later,
///     but the error must name the API's answer and index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a response with the wrong width is refused', () => { ... });
/// ```
#[test]
fn a_response_with_the_wrong_width_is_refused() {
    let mut short_embedding: Vec<f32> = unit_vector();
    // `pop()` removes the last number, making the width one short of VOYAGE_VECTOR_WIDTH.
    short_embedding.pop();
    let embeddings: Vec<Vec<f32>> = vec![short_embedding];
    let entries: Vec<(usize, &[f32])> = vec![(0, embeddings[0].as_slice())];
    let body: String = response_body(entries.as_slice(), 10);
    let error: String =
        parse_embedding_response(body.as_str(), 1).expect_err("a short vector is wrong");
    assert!(error.contains("returned 1023 numbers"));
    assert!(error.contains("where 1024 are expected"));
    assert!(error.contains("run duplicate-prose embed again"));
}

/// What:
///     Checks duplicate and out-of-range indexes in an answer are refused.
/// Why:
///     A response that does not name each requested text once cannot be paired with its hash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('duplicate and out-of-range indexes are refused', () => { ... });
/// ```
#[test]
fn duplicate_and_out_of_range_indexes_are_refused() {
    let embedding: Vec<f32> = unit_vector();
    let duplicated_entries: Vec<(usize, &[f32])> =
        vec![(0, embedding.as_slice()), (0, embedding.as_slice())];
    let duplicated_body: String = response_body(duplicated_entries.as_slice(), 2);
    let duplicate_error: String = parse_embedding_response(duplicated_body.as_str(), 2)
        .expect_err("a repeated index is refused");
    assert!(duplicate_error.contains("index 0 more than once"));
    let out_of_range_entries: Vec<(usize, &[f32])> = vec![(2, embedding.as_slice())];
    let out_of_range_body: String = response_body(out_of_range_entries.as_slice(), 2);
    let range_error: String = parse_embedding_response(out_of_range_body.as_str(), 1)
        .expect_err("an index past the count is refused");
    assert!(range_error.contains("embedding index 2 for 1 texts"));
}

/// What:
///     Checks the documented Voyage too-large refusals are classified as split signals while other 400s are not.
/// Why:
///     The stand-in body uses the documented error-code description from https://docs.voyageai.com/docs/error-codes,
///     read on 2026-12-26;
///     this check tests our classifier,
///     not Voyage itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('too-large refusals are told apart from other refusals', () => { ... });
/// ```
#[test]
fn too_large_refusals_are_told_apart_from_other_refusals() {
    assert!(is_too_large_refusal(413, ""));
    let documented_batch: &str = r#"{"detail":"Batch size is too large"}"#;
    assert!(is_too_large_refusal(400, documented_batch));
    let documented_tokens: &str =
        r#"{"detail":"Total number of tokens in the batch exceeds the limit"}"#;
    assert!(is_too_large_refusal(400, documented_tokens));
    let bad_json: &str = r#"{"detail":"The request body is not a valid JSON"}"#;
    assert!(!is_too_large_refusal(400, bad_json));
    assert!(!is_too_large_refusal(404, documented_batch));
}

/// What:
///     Checks retry waits double from the named first wait.
/// Why:
///     The 429 test measures the real first wait,
///     so this control pins its relation to the constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('retry waits double from the first wait', () => { ... });
/// ```
#[test]
fn retry_waits_double_from_the_first_wait() {
    assert_eq!(retry_wait_after(0), VOYAGE_FIRST_RETRY_WAIT);
    assert_eq!(retry_wait_after(1), VOYAGE_FIRST_RETRY_WAIT * 2);
    assert_eq!(retry_wait_after(2), VOYAGE_FIRST_RETRY_WAIT * 4);
}
