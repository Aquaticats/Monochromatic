//! What:
//!     The `score` command:
//!     it lists passages and their stored vectors,
//!     takes each passage's nearest neighbours as candidate pairs,
//!     asks `rerank-3-lite` for missing directional scores in both directions,
//!     averages them,
//!     asks `rerank-2.5` with the plan's instruction for pairs from 0.55 up,
//!     and stores every paid answer and cost row.
//! Why:
//!     This is the one library entry point behind `duplicate-prose score`,
//!     reusing the embed command's client,
//!     prices,
//!     cost rows and messages while adding the neighbour search and rerankers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // scoring.ts
//! // scorePassages(output: Writable, estimateOnly: boolean, threads: number, requestsAtOnce: number): void
//! ```

/// Import the writer trait so the command can write its summary to standard output or a test buffer.
/// What:
///     `Write` is the trait of anything that accepts bytes and reports write failures;
///     its sibling `BufWriter` adds a buffer around another writer.
/// Why:
///     Taking any writer lets tests call the library and inspect the printed summary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: NodeJS.WritableStream.
/// ```
use std::io::Write;
/// Import the hash set that deduplicates equal-text hashes.
/// What:
///     `HashSet` keeps unique values with no order;
///     its siblings `BTreeSet` keeps sorted order and `Vec` keeps duplicates.
/// Why:
///     Several equal-text pairs can share one text hash and need one free-score row per model.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Set<string>().
/// ```
use std::collections::HashSet;

/// Import the summary output helpers shared with embed.
/// What:
///     `write_summary_line` writes one line with the command's write-failure message,
///     and `flush_summary` flushes before paid work.
/// Why:
///     Both commands' summaries behave the same when standard output is closed or full.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { flushSummary, writeSummaryLine } from './command_output.ts';
/// ```
use crate::command_output::{
    flush_summary,
    write_summary_line,
};
/// Import the rerank contract constants and settings.
/// What:
///     The two model names,
///     the instruction,
///     the rerank endpoint variable and default URL,
///     and the shared threshold and score constants name every value the command uses.
/// Why:
///     The command reads every model name,
///     threshold and instruction from one named place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RERANK_INSTRUCTION, RERANK_INSTRUCTED_MODEL, RERANK_LITE_MODEL, VOYAGE_RERANK_ENDPOINT_ENV, VOYAGE_RERANK_URL } from './rerank_api.ts';
/// import { IDENTICAL_TEXT_SCORE, SECOND_MODEL_THRESHOLD } from './scoring_settings.ts';
/// ```
use crate::rerank_api::{
    RERANK_INSTRUCTION,
    RERANK_INSTRUCTED_MODEL,
    RERANK_LITE_MODEL,
    VOYAGE_RERANK_ENDPOINT_ENV,
    VOYAGE_RERANK_URL,
};
/// Import the named settings and the second model threshold.
/// What:
///     `IDENTICAL_TEXT_SCORE` is the score of equal texts,
///     and `SECOND_MODEL_THRESHOLD` is named in the printed estimate.
/// Why:
///     The command never repeats the plan's literals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { IDENTICAL_TEXT_SCORE, DEFAULT_REQUESTS_AT_ONCE, DEFAULT_SEARCH_THREADS, SECOND_MODEL_THRESHOLD } from './scoring_settings.ts';
/// ```
use crate::scoring_settings::{
    IDENTICAL_TEXT_SCORE,
    SECOND_MODEL_THRESHOLD,
};
/// Import the passage index and candidate pair builders.
/// What:
///     `build_passage_index` scans passages and loads stored vectors,
///     while `compute_candidate_pairs` runs the nearest vector search.
/// Why:
///     The score command starts from the same listed passages as `passages` and `embed`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildPassageIndex, computeCandidatePairs } from './scoring_index.ts';
/// ```
use crate::scoring_index::{
    build_passage_index,
    compute_candidate_pairs,
};
/// Import the direction plans and task builders.
/// What:
///     `plan_lite_directions` and `plan_instructed_directions` find missing directions,
///     `build_phase_tasks` groups them under Voyage limits,
///     and `tasks_estimated_tokens` sums the estimate.
/// Why:
///     The command reuses the same plans in estimate and real runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildPhaseTasks, planInstructedDirections, planLiteDirections, tasksEstimatedTokens } from './scoring_requests.ts';
/// ```
use crate::scoring_requests::{
    build_phase_tasks,
    plan_instructed_directions,
    plan_lite_directions,
    tasks_estimated_tokens,
};
/// Import the runner that sends requests and stores batched answers.
/// What:
///     `RerankRunner` starts the writer thread,
///     runs worker phases and finishes with spent totals.
/// Why:
///     The command drives both model phases through one writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RerankRunner } from './scoring_workers.ts';
/// ```
use crate::scoring_workers::RerankRunner;
/// Import the score row and store types.
/// What:
///     `StoredScore` builds free equal-text score rows,
///     and `VectorStore` opens the database read-only or for writing.
/// Why:
///     The command reads stored scores to avoid paying twice and writes new scores.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StoredScore } from './rerank_store.ts';
/// import { VectorStore, databasePath } from './vector_store.ts';
/// ```
use crate::rerank_store::StoredScore;
use crate::vector_store::{
    VectorStore,
    database_path,
};
/// Import the Voyage price helpers and constant.
/// What:
///     `price_for` returns a model's price row and `cost_us_dollars` turns tokens into dollars;
///     `setup` names the endpoint and key readers.
/// Why:
///     Estimates and stored cost rows use the same price table and conversion as embed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { costUsDollars, priceFor } from './voyage_api.ts';
/// import { readApiKey, readEndpoint } from './voyage_connection.ts';
/// ```
use crate::voyage_api::{
    cost_us_dollars,
    price_for,
};
use crate::voyage_connection::{
    read_api_key,
    read_endpoint,
};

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
fn price_description(price: &crate::voyage_api::ModelPrice) -> String {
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
fn identical_text_scores(hashes: &HashSet<[u8; 32]>) -> Vec<StoredScore> {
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
fn plan_instructed_reading(
    database_file: &std::path::Path,
    index: &crate::scoring_index::PassageIndex,
    pairs: &[crate::scoring_index::CandidatePair],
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

/// What:
///     Runs `duplicate-prose score`,
///     printing the estimate,
///     scoring missing pairs with both rerankers and storing every paid answer.
/// Why:
///     This is the one library entry point behind the command.
///
/// # Errors
///
/// Returns a message naming the file,
/// command,
/// status or setting and what to do on any failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scorePassages(output: Writable, estimateOnly: boolean, threads: number, requestsAtOnce: number): void
/// ```
pub fn score_passages<W: Write>(
    output: &mut W,
    estimate_only: bool,
    threads: usize,
    requests_at_once: usize,
) -> Result<(), String> {
    if threads == 0 {
        return Err(
            "--threads must be at least 1; pass a positive number, then run duplicate-prose score again"
                .to_string(),
        );
    }
    if requests_at_once == 0 {
        return Err(
            "--requests-at-once must be at least 1; pass a positive number, then run duplicate-prose score again"
                .to_string(),
        );
    }
    let lite_price = price_for(RERANK_LITE_MODEL, "score")?;
    let instructed_price = price_for(RERANK_INSTRUCTED_MODEL, "score")?;
    let database_file = database_path()?;
    let index = build_passage_index("score")?;
    let pairs = compute_candidate_pairs(&index, threads)?;
    // `HashSet::new()` collects the distinct hashes of equal-text pairs.
    let mut identical_hashes: HashSet<[u8; 32]> = HashSet::new();
    let mut identical_pairs: usize = 0;
    for pair in pairs.iter() {
        let first_hash = index.positions[pair.first].text_sha256;
        let second_hash = index.positions[pair.second].text_sha256;
        if first_hash == second_hash {
            identical_pairs += 1;
            identical_hashes.insert(first_hash);
        }
    }
    // `open_existing_read_only` gives the score lookup without writing.
    let lite_plan = {
        let read_store: Option<VectorStore> =
            VectorStore::open_existing_read_only(database_file.as_path(), "score")?;
        match read_store.as_ref() {
            Some(open) => {
                let mut lookup = open.prepare_score_lookup()?;
                plan_lite_directions(&index, &pairs, lookup.as_mut(), RERANK_LITE_MODEL)?
            }
            None => plan_lite_directions(&index, &pairs, None, RERANK_LITE_MODEL)?,
        }
    };
    let lite_tasks = build_phase_tasks(&index, &lite_plan.directions, RERANK_LITE_MODEL, "");
    let lite_tokens = tasks_estimated_tokens(&index, &lite_tasks);
    let lite_tokens_u64: u64 = u64::try_from(lite_tokens).map_err(|error| {
        return format!(
            "the estimated rerank-3-lite token count is too large: {error}; report this defect and run duplicate-prose score again"
        );
    })?;
    let lite_dollars = cost_us_dollars(lite_tokens_u64, lite_price);
    write_summary_line(
        output,
        "score",
        format!("pairs to compare: {}", pairs.len()).as_str(),
    )?;
    write_summary_line(
        output,
        "score",
        format!("pairs with equal text: {identical_pairs}").as_str(),
    )?;
    write_summary_line(
        output,
        "score",
        format!(
            "pairs without a rerank-3-lite score: {}",
            lite_plan.pairs_missing_lite
        )
        .as_str(),
    )?;
    write_summary_line(
        output,
        "score",
        format!("estimated rerank-3-lite tokens: {lite_tokens}").as_str(),
    )?;
    write_summary_line(
        output,
        "score",
        format!(
            "estimated rerank-3-lite US dollars: {lite_dollars:.8} ({})",
            price_description(lite_price)
        )
        .as_str(),
    )?;
    if estimate_only {
        let instructed_directions = plan_instructed_reading(
            database_file.as_path(),
            &index,
            &pairs,
            true,
        )?;
        let instructed_tasks = build_phase_tasks(
            &index,
            &instructed_directions,
            RERANK_INSTRUCTED_MODEL,
            RERANK_INSTRUCTION,
        );
        let instructed_tokens = tasks_estimated_tokens(&index, &instructed_tasks);
        let instructed_tokens_u64: u64 = u64::try_from(instructed_tokens).map_err(|error| {
            return format!(
                "the estimated rerank-2.5 token count is too large: {error}; report this defect and run duplicate-prose score again"
            );
        })?;
        let instructed_dollars = cost_us_dollars(instructed_tokens_u64, instructed_price);
        write_summary_line(
            output,
            "score",
            format!(
                "rerank-2.5 is asked only for pairs whose rerank-3-lite average is {SECOND_MODEL_THRESHOLD} or more: at most {} directions",
                instructed_directions.len()
            )
            .as_str(),
        )?;
        write_summary_line(
            output,
            "score",
            format!("estimated rerank-2.5 tokens at most: {instructed_tokens}").as_str(),
        )?;
        write_summary_line(
            output,
            "score",
            format!(
                "estimated rerank-2.5 US dollars at most: {instructed_dollars:.8} ({})",
                price_description(instructed_price)
            )
            .as_str(),
        )?;
        flush_summary(output, "score")?;
        return Ok(());
    }
    flush_summary(output, "score")?;
    let key: String = read_api_key("score")?;
    let endpoint: String = read_endpoint(
        "score",
        VOYAGE_RERANK_ENDPOINT_ENV,
        VOYAGE_RERANK_URL,
    )?;
    let free_scores: Vec<StoredScore> = identical_text_scores(&identical_hashes);
    let store: VectorStore = VectorStore::open_for_writing(database_file.as_path(), "score")?;
    let runner = RerankRunner::new(store, endpoint, key, requests_at_once)?;
    if !free_scores.is_empty() {
        runner.send_free_scores(free_scores)?;
    }
    let mut phase_error: Option<String> = None;
    if let Err(message) = runner.run_phase(lite_tasks, &index) {
        phase_error = Some(message);
    }
    if phase_error.is_none() {
        if let Err(message) = runner.flush() {
            phase_error = Some(message);
        }
    }
    if phase_error.is_none() {
        // Phase A's committed answers are now visible to this fresh read-only lookup.
        let instructed_directions = plan_instructed_reading(
            database_file.as_path(),
            &index,
            &pairs,
            false,
        )?;
        let instructed_tasks = build_phase_tasks(
            &index,
            &instructed_directions,
            RERANK_INSTRUCTED_MODEL,
            RERANK_INSTRUCTION,
        );
        if let Err(message) = runner.run_phase(instructed_tasks, &index) {
            phase_error = Some(message);
        }
    }
    let totals_result = runner.finish();
    if let Some(message) = phase_error {
        return Err(message);
    }
    let totals = totals_result?;
    write_summary_line(output, "score", format!("tokens spent: {}", totals.tokens).as_str())?;
    write_summary_line(
        output,
        "score",
        format!("US dollars spent: {:.8}", totals.us_dollars).as_str(),
    )?;
    flush_summary(output, "score")?;
    return Ok(());
}

/// What:
///     The unit controls of the score command's request shaping.
/// Why:
///     They check splits,
///     formulas and settings without a server or database.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // scoring.test.ts
/// ```
#[cfg(test)]
#[path = "scoring_tests.rs"]
mod tests;
