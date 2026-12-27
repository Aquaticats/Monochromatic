//! What:
//!     Setup helpers of the score command:
//!     formatting prices and building equal-text score rows.
//! Why:
//!     The score entry point stays short while these helpers own their own imports.

/// Import the reranker model names and instructions.
/// What:
///     `RERANK_LITE_MODEL` and `RERANK_INSTRUCTED_MODEL` name the two models,
///     and `RERANK_INSTRUCTION_ONCE` is the instruction in front of both step 3 and step 4 queries;
///     their sibling `RERANK_INSTRUCTION_SAYS` belongs to step 5.
/// Why:
///     The equal-text rows and instructed direction plan need these exact keys.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RERANK_INSTRUCTION_ONCE, RERANK_INSTRUCTED_MODEL, RERANK_LITE_MODEL } from './rerank_api.ts';
/// ```
use crate::rerank_api::{
    RERANK_INSTRUCTED_MODEL,
    RERANK_INSTRUCTION_ONCE,
    RERANK_LITE_MODEL,
};
/// Import one directional score row.
/// What:
///     `StoredScore` holds model,
///     instruction and both text hashes with the score;
///     its sibling `RerankAnswerRecord` holds a paid request's rows.
/// Why:
///     Equal-text pairs write free score rows of this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StoredScore } from './rerank_store.ts';
/// ```
use crate::rerank_store::StoredScore;
/// Import the equal-text score.
/// What:
///     `IDENTICAL_TEXT_SCORE` is 1;
///     its sibling `SECOND_MODEL_THRESHOLD` is the same 0.62 setting.
/// Why:
///     Equal texts in different files get this score without asking Voyage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { IDENTICAL_TEXT_SCORE } from './scoring_settings.ts';
/// ```
use crate::scoring_settings::IDENTICAL_TEXT_SCORE;
/// Import one model's price row.
/// What:
///     `ModelPrice` carries the model name,
///     dollar price and its source;
///     its sibling `MODEL_PRICES` is the whole table.
/// Why:
///     The price description formatter reads each field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ModelPrice } from './voyage_api.ts';
/// ```
use crate::voyage_api::ModelPrice;
/// Import the set that deduplicates equal-text hashes.
/// What:
///     `HashSet` keeps unique keys with no order;
///     its siblings `BTreeSet` keeps sorted order and `Vec` keeps duplicates.
/// Why:
///     Several equal-text pairs can share one text hash and need one free-score row per model.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Set<string>().
/// ```
use std::collections::HashSet;

/// What:
///     Formats one model's price with its source and read date for a summary line.
/// Why:
///     Both the first and second model estimate lines must name where the price came from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function priceDescription(price: ModelPrice): string {
///   return `${price.model} at ${price.usDollarsPerMillionTokens} US dollars per million tokens, ${price.sourceUrl}, read on ${price.readOn}`;
/// }
/// ```
pub(crate) fn price_description(price: &ModelPrice) -> String {
    return format!(
        "{} at {} US dollars per million tokens, {}, read on {}",
        price.model, price.us_dollars_per_million_tokens, price.source_url, price.read_on
    );
}

/// What:
///     Builds the free score rows of every equal-text pair's hash.
/// Why:
///     Two places with the same text in different files get score 1 without a request,
///     and both model averages are kept in the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function identicalTextScores(hashes: Iterable<Uint8Array>): StoredScore[] {
///   return [...hashes].flatMap((hash) => [liteRow(hash), instructedRow(hash)]);
/// }
/// ```
pub(crate) fn identical_text_scores(hashes: &HashSet<[u8; 32]>) -> Vec<StoredScore> {
    // `Vec::with_capacity` reserves two rows for each distinct equal text hash.
    let mut scores: Vec<StoredScore> = Vec::with_capacity(hashes.len() * 2);
    for hash in hashes {
        scores.push(StoredScore {
            model: RERANK_LITE_MODEL,
            instruction: RERANK_INSTRUCTION_ONCE,
            query_sha256: *hash,
            document_sha256: *hash,
            score: IDENTICAL_TEXT_SCORE,
        });
        scores.push(StoredScore {
            model: RERANK_INSTRUCTED_MODEL,
            instruction: RERANK_INSTRUCTION_ONCE,
            query_sha256: *hash,
            document_sha256: *hash,
            score: IDENTICAL_TEXT_SCORE,
        });
    }
    return scores;
}
