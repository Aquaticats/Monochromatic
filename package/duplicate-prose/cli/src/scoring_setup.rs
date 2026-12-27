//! What:
//!     Setup helpers of the score command:
//!     formatting prices,
//!     building equal-text score rows and planning instructed directions.
//! Why:
//!     The score entry point stays short while these helpers own their own imports.

/// Import the reranker model names and instruction.
/// What:
///     `RERANK_LITE_MODEL` and `RERANK_INSTRUCTED_MODEL` name the two models,
///     and `RERANK_INSTRUCTION` is the instruction in front of the second query;
///     their sibling `RERANK_LITE_MODEL` is used first.
/// Why:
///     The equal-text rows and instructed direction plan need these exact keys.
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
/// Import the passage index and candidate pair types.
/// What:
///     `CandidatePair` names two passage indexes,
///     and `PassageIndex` supplies hashes and positions;
///     their sibling `PassagePosition` holds one passage's facts.
/// Why:
///     Planning instructed directions reads candidate pairs from the index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CandidatePair, PassageIndex } from './scoring_index.ts';
/// ```
use crate::scoring_index::{
    CandidatePair,
    PassageIndex,
};
/// Import the instructed direction planner.
/// What:
///     `plan_instructed_directions` finds missing second-model directions above the threshold.
/// Why:
///     The setup helper wraps it with the shared model names and instruction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { planInstructedDirections } from './scoring_requests.ts';
/// ```
use crate::scoring_requests::plan_instructed_directions;
/// Import the equal-text score.
/// What:
///     `IDENTICAL_TEXT_SCORE` is 1;
///     its sibling `SECOND_MODEL_THRESHOLD` is 0.65.
/// Why:
///     Equal texts in different files get this score without asking Voyage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { IDENTICAL_TEXT_SCORE } from './scoring_settings.ts';
/// ```
use crate::scoring_settings::IDENTICAL_TEXT_SCORE;
/// Import the open SQLite store.
/// What:
///     `VectorStore` opens the database read-only for score planning;
///     its sibling `ScoreLookup` runs the prepared score query.
/// Why:
///     The planner opens a fresh read-only connection to see committed scores.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VectorStore } from './vector_store.ts';
/// ```
use crate::vector_store::VectorStore;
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
///     and a version 1 or 2 file answers `None` for every score.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planInstructed(storePath, index, pairs, threshold, command, includeUnknown): [number, number][]
/// ```
pub(crate) fn plan_instructed_reading(
    database_file: &std::path::Path,
    index: &PassageIndex,
    pairs: &[CandidatePair],
    threshold: f64,
    command: &'static str,
    include_unknown: bool,
) -> Result<Vec<(usize, usize)>, String> {
    // `open_existing_read_only` reads committed scores without writing the file.
    let store: Option<VectorStore> = VectorStore::open_existing_read_only(database_file, command)?;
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
                threshold,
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
                threshold,
                include_unknown,
            );
        }
    }
}
