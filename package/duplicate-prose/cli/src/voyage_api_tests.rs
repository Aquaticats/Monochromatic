//! What:
//!     Unit controls for the shared Voyage contract:
//!     price lookup,
//!     token estimate,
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
///     `super::*` brings the constants and private functions into this test module.
/// Why:
///     These tests call the same validation and pricing code the commands call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as voyageApi from './voyage_api.ts';
/// ```
use super::*;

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
    let price: &ModelPrice =
        price_for(VOYAGE_MODEL, "embed").expect("the named model has a price");
    assert_eq!(price.model, VOYAGE_MODEL);
    assert_eq!(price.us_dollars_per_million_tokens, 0.12);
    assert_eq!(price.source_url, "https://docs.voyageai.com/docs/pricing");
    assert_eq!(price.read_on, "2026-12-26");
}

/// What:
///     Checks the two reranker models have their recorded prices and sources.
/// Why:
///     Both rerank models' cost rows must rest on the pricing page read on 2026-12-26.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the reranker models have their recorded prices', () => { ... });
/// ```
#[test]
fn reranker_models_have_their_recorded_prices() {
    let lite: &ModelPrice =
        price_for("rerank-3-lite", "score").expect("the lite reranker has a price");
    assert_eq!(lite.us_dollars_per_million_tokens, 0.02);
    assert_eq!(lite.source_url, "https://docs.voyageai.com/docs/pricing");
    assert_eq!(lite.read_on, "2026-12-26");
    let instructed: &ModelPrice =
        price_for("rerank-2.5", "score").expect("the instructed reranker has a price");
    assert_eq!(instructed.us_dollars_per_million_tokens, 0.05);
    assert_eq!(
        instructed.source_url,
        "https://docs.voyageai.com/docs/pricing"
    );
    assert_eq!(instructed.read_on, "2026-12-26");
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
    let error: String = price_for("model-without-price", "embed")
        .expect_err("a missing price must be refused");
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
