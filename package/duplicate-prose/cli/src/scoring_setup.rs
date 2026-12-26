//! What:
//!     Setup helpers of the score command:
//!     formatting prices,
//!     building equal-text score rows and planning instructed directions.
//! Why:
//!     The score entry point stays short while these helpers own their own imports.

use std::collections::HashSet;

use crate::rerank_api::{
    RERANK_INSTRUCTION,
    RERANK_INSTRUCTED_MODEL,
    RERANK_LITE_MODEL,
};
use crate::rerank_store::StoredScore;
use crate::scoring_index::{
    CandidatePair,
    PassageIndex,
};
use crate::scoring_requests::plan_instructed_directions;
use crate::scoring_settings::IDENTICAL_TEXT_SCORE;
use crate::vector_store::VectorStore;
use crate::voyage_api::ModelPrice;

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
        price.model,
        price.us_dollars_per_million_tokens,
        price.source_url,
        price.read_on
    );
}

/// What:
///     Builds the free score rows of every equal-text pair's hash.
/// Why:
///     Two passages with the same text in different files get score 1 without a request,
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
            instruction: "",
            query_sha256: *hash,
            document_sha256: *hash,
            score: IDENTICAL_TEXT_SCORE,
        });
        scores.push(StoredScore {
            model: RERANK_INSTRUCTED_MODEL,
            instruction: RERANK_INSTRUCTION,
            query_sha256: *hash,
            document_sha256: *hash,
            score: IDENTICAL_TEXT_SCORE,
        });
    }
    return scores;
}

/// What:
///     Plans the missing directions of one model phase on a fresh read-only connection.
/// Why:
///     The estimate and the real run read stored scores without holding a second writer connection,
///     and a version 1 file answers `None` for every score.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planInstructed(storePath, index, pairs, includeUnknown): [number, number][]
/// ```
pub(crate) fn plan_instructed_reading(
    database_file: &std::path::Path,
    index: &PassageIndex,
    pairs: &[CandidatePair],
    include_unknown: bool,
) -> Result<Vec<(usize, usize)>, String> {
    // `open_existing_read_only` reads committed scores without writing the file.
    let store: Option<VectorStore> =
        VectorStore::open_existing_read_only(database_file, "score")?;
    match store.as_ref() {
        Some(open) => {
            let mut lite_lookup = open.prepare_score_lookup()?;
            let mut instructed_lookup = open.prepare_score_lookup()?;
            return plan_instructed_directions(
                index,
                pairs,
                lite_lookup.as_mut(),
                instructed_lookup.as_mut(),
                RERANK_LITE_MODEL,
                RERANK_INSTRUCTED_MODEL,
                RERANK_INSTRUCTION,
                include_unknown,
            );
        }
        None => {
            return plan_instructed_directions(
                index,
                pairs,
                None,
                None,
                RERANK_LITE_MODEL,
                RERANK_INSTRUCTED_MODEL,
                RERANK_INSTRUCTION,
                include_unknown,
            );
        }
    }
}
