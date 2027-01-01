//! What:
//!     The `score` command:
//!     it lists places,
//!     embeds the texts that have no vector yet,
//!     takes each place's nearest neighbours as candidate pairs,
//!     asks the three steps of "The method for places" for missing scores,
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
//! // scorePlaces(output: Writable, estimateOnly: boolean, threads: number, requestsAtOnce: number): void
//! ```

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

/// Import the summary output helpers shared with embed.
/// What:
///     `write_summary_line` writes one line with the command's write-failure message,
///     and `flush_summary` flushes buffered output before paid work.
/// Why:
///     Both commands' summaries behave the same when standard output is closed or full.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { flushSummary, writeSummaryLine } from './commandOutput.ts';
/// ```
use crate::command_output::{
    flush_summary,
    write_summary_line,
};
/// Import the embedding step that `embed` runs too.
/// What:
///     `write_missing_estimate` prints what the missing vectors cost,
///     `store_missing_vectors` asks for them and stores them,
///     `MissingText` is one such text and `EmbeddingCost` what all of them cost.
/// Why:
///     A run embeds the texts of its own list before it searches neighbours.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { storeMissingVectors, writeMissingEstimate, type EmbeddingCost, type MissingText } from './embeddings.ts';
/// ```
use crate::embeddings::{
    EmbeddingCost,
    MissingText,
    store_missing_vectors,
    write_missing_estimate,
};
/// Import the reranker model names and endpoint contract.
/// What:
///     `RERANK_LITE_MODEL` and `RERANK_INSTRUCTED_MODEL` name the two models,
///     and the rerank endpoint variable and URL name the address;
///     their siblings are the two instructions and request limits.
/// Why:
///     Prices and the endpoint are looked up by these names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RERANK_INSTRUCTED_MODEL, RERANK_LITE_MODEL, VOYAGE_RERANK_ENDPOINT_ENV, VOYAGE_RERANK_URL } from './rerankApi.ts';
/// ```
use crate::rerank_api::{
    RERANK_INSTRUCTED_MODEL,
    RERANK_LITE_MODEL,
    VOYAGE_RERANK_ENDPOINT_ENV,
    VOYAGE_RERANK_URL,
};
/// Import the score row and store types.
/// What:
///     `StoredScore` builds free equal-text score rows,
///     and `VectorStore` opens the database read-only or for writing.
/// Why:
///     The command reads stored scores to avoid paying twice and writes new scores.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StoredScore } from './rerankStore.ts';
/// import { VectorStore, databasePath } from './vectorStore.ts';
/// ```
use crate::rerank_store::StoredScore;
/// Import the candidate pair search.
/// What:
///     `compute_candidate_pairs` runs the nearest vector search and returns each unordered pair once;
///     its sibling `compute_candidate_pairs_for_places` searches only chosen places.
/// Why:
///     Steps 3 to 5 run on the candidate pairs this search finds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { computeCandidatePairs } from './scoringCandidates.ts';
/// ```
use crate::scoring_candidates::compute_candidate_pairs;
/// Import the scoring index steps.
/// What:
///     `ListedPlaces` holds the one place list,
///     `list_places` scans it,
///     `texts_without_vector` finds missing vectors,
///     `leave_out` shortens it for an estimate and `build_place_index` loads vectors;
///     their siblings are the search and request planners.
/// Why:
///     The run embeds and compares the same list without re-reading files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildPlaceIndex, leaveOut, listPlaces, textsWithoutVector, type ListedPlaces } from './scoringIndex.ts';
/// ```
use crate::scoring_index::{
    ListedPlaces,
    build_place_index,
    leave_out,
    list_places,
    texts_without_vector,
};
/// Import the three phase planners.
/// What:
///     `PhasePlan` holds one step's tasks and numbers,
///     `plan_lite_phase`,
///     `plan_instructed_phase` and `plan_statement_phase` build each step's plan;
///     their siblings are the request builders.
/// Why:
///     Estimate and real run print the same three-step summary and send the planned requests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { planInstructedPhase, planLitePhase, planStatementPhase, type PhasePlan } from './scoringPlan.ts';
/// ```
use crate::scoring_plan::{
    PhasePlan,
    plan_instructed_phase,
    plan_lite_phase,
    plan_statement_phase,
};
/// Import the score setup helpers.
/// What:
///     `identical_text_scores` builds free score rows,
///     and `price_description` formats a price line;
///     their sibling is the price table.
/// Why:
///     The score entry point reuses these named steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { identicalTextScores, priceDescription } from './scoringSetup.ts';
/// ```
use crate::scoring_setup::identical_text_scores;
/// Import the three-step summary writer.
/// What:
///     `write_score_summary` prints each step with its pair count,
///     tokens and US dollars;
///     its sibling is the score command's first bidder.
/// Why:
///     Score --estimate and the real run share one three-step summary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeScoreSummary } from './scoringSummary.ts';
/// ```
use crate::scoring_summary::{
    write_score_spent_summary,
    write_score_summary,
};
/// Import the runner that sends requests and stores batched answers.
/// What:
///     `RerankRunner` starts the writer thread,
///     runs worker phases and finishes with spent totals.
/// Why:
///     The command drives all three phases through one writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RerankRunner } from './scoringWorkers.ts';
/// ```
use crate::scoring_workers::RerankRunner;
/// Import the shared statement index builder.
/// What:
///     `build_statement_index` cuts every place into statements once and shares equal texts;
///     its sibling is the statement planner.
/// Why:
///     Step 5 must not copy a statement's text once per pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildStatementIndex, type StatementIndex } from './statementIndex.ts';
/// ```
use crate::statement_index::{
    StatementIndex,
    build_statement_index,
};
/// Import the open SQLite store and its path helper.
/// What:
///     `VectorStore` opens the database read-only or for writing,
///     and `database_path` finds `.duplicate-prose.local.dir/index.sqlite`.
/// Why:
///     The score command reads stored scores and writes new answers through this store.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VectorStore, databasePath } from './vectorStore.ts';
/// ```
use crate::vector_store::{
    VectorStore,
    database_path,
};
/// Import the Voyage price helpers.
/// What:
///     `price_for` returns a model's price row and `cost_us_dollars` turns tokens into dollars;
///     their sibling is the price table.
/// Why:
///     Estimates use the same price table and conversion as stored cost rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { priceFor } from './voyageApi.ts';
/// ```
use crate::voyage_api::price_for;
/// Import the shared key and endpoint readers.
/// What:
///     `read_api_key` reports both starts when the key is absent,
///     and `read_endpoint` applies the rerank endpoint override.
/// Why:
///     A real score run needs the key and the rerank address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readApiKey, readEndpoint } from './voyageConnection.ts';
/// ```
use crate::voyage_connection::{
    read_api_key,
    read_endpoint,
};

/// What:
///     Runs `duplicate-prose score`,
///     printing the three-step summary,
///     scoring missing pairs with the planned rerank requests and storing every paid answer.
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
/// function scorePlaces(output: Writable, estimateOnly: boolean, threads: number, requestsAtOnce: number): void
/// ```
pub fn score_places<W: Write>(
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
    // Everything that follows uses this one list, whatever other sessions do to the files meanwhile.
    let listed: ListedPlaces = list_places()?;
    let missing: Vec<MissingText> =
        texts_without_vector(&listed, database_file.as_path(), "score")?;
    if !missing.is_empty() {
        write_missing_estimate(output, missing.as_slice(), "score")?;
    }
    let comparable: ListedPlaces = if estimate_only && !missing.is_empty() {
        write_summary_line(
            output,
            "score",
            "pairs of texts without a vector are not counted, because their neighbours are unknown",
        )?;
        leave_out(listed, missing.as_slice())
    } else {
        listed
    };
    flush_summary(output, "score")?;
    // The cost of the vectors joins the cost of the scores in the last lines of the run.
    let mut embedding_cost: EmbeddingCost = EmbeddingCost {
        tokens: 0,
        us_dollars: 0.0,
    };
    if !estimate_only && !missing.is_empty() {
        embedding_cost =
            store_missing_vectors(missing.as_slice(), database_file.as_path(), "score")?;
    }
    // `drop` frees the missing texts, which the list holds too.
    drop(missing);
    let index = build_place_index(comparable, "score")?;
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
    // A place without a near neighbour is in no pair,
    // so nothing would tell the report that it was looked at.
    // It gets the free score of a text with itself.
    let mut in_a_pair: Vec<bool> = vec![false; index.positions.len()];
    for pair in pairs.iter() {
        in_a_pair[pair.first] = true;
        in_a_pair[pair.second] = true;
    }
    for (place, position) in index.positions.iter().enumerate() {
        if !in_a_pair[place] {
            identical_hashes.insert(position.text_sha256);
        }
    }
    let statements: StatementIndex = build_statement_index(&index);
    let lite_phase: PhasePlan = plan_lite_phase(&database_file, &index, &pairs, "score")?;
    let instructed_summary: PhasePlan =
        plan_instructed_phase(&database_file, &index, &pairs, true, "score")?;
    let statement_summary: PhasePlan =
        plan_statement_phase(&database_file, &index, &statements, &pairs, true, "score")?;
    write_score_summary(
        output,
        pairs.len(),
        identical_pairs,
        &lite_phase,
        &instructed_summary,
        &statement_summary,
        lite_price,
        instructed_price,
    )?;
    flush_summary(output, "score")?;
    if estimate_only {
        return Ok(());
    }
    let key: String = read_api_key("score")?;
    let endpoint: String = read_endpoint("score", VOYAGE_RERANK_ENDPOINT_ENV, VOYAGE_RERANK_URL)?;
    let free_scores: Vec<StoredScore> = identical_text_scores(&identical_hashes);
    let store: VectorStore = VectorStore::open_for_writing(database_file.as_path(), "score")?;
    let runner = RerankRunner::new(store, endpoint, key, requests_at_once)?;
    if !free_scores.is_empty() {
        runner.send_free_scores(free_scores)?;
    }
    let lite_pairs: usize = lite_phase.pairs_missing;
    let mut instructed_pairs: usize = 0;
    let mut statement_pairs: usize = 0;
    let mut phase_error: Option<String> = None;
    if let Err(message) = runner.run_phase(lite_phase.tasks, &index, Some(&statements)) {
        phase_error = Some(message);
    }
    if phase_error.is_none()
        && let Err(message) = runner.flush()
    {
        phase_error = Some(message);
    }
    if phase_error.is_none() {
        match plan_instructed_phase(&database_file, &index, &pairs, false, "score") {
            Ok(instructed_phase) => {
                instructed_pairs = instructed_phase.pairs_missing;
                if let Err(message) =
                    runner.run_phase(instructed_phase.tasks, &index, Some(&statements))
                {
                    phase_error = Some(message);
                } else if let Err(message) = runner.flush() {
                    phase_error = Some(message);
                }
            }
            Err(message) => {
                phase_error = Some(message);
            }
        }
    }
    if phase_error.is_none() {
        match plan_statement_phase(&database_file, &index, &statements, &pairs, false, "score") {
            Ok(statement_phase) => {
                statement_pairs = statement_phase.pairs_missing;
                if let Err(message) =
                    runner.run_phase(statement_phase.tasks, &index, Some(&statements))
                {
                    phase_error = Some(message);
                }
            }
            Err(message) => {
                phase_error = Some(message);
            }
        }
    }
    let totals_result = runner.finish();
    if let Some(message) = phase_error {
        return Err(message);
    }
    let totals = totals_result?;
    write_score_spent_summary(
        output,
        lite_pairs,
        instructed_pairs,
        statement_pairs,
        &totals.step_tokens,
        &totals.step_us_dollars,
    )?;
    write_summary_line(
        output,
        "score",
        format!(
            "tokens spent: {}",
            totals.tokens.saturating_add(embedding_cost.tokens)
        )
        .as_str(),
    )?;
    write_summary_line(
        output,
        "score",
        format!(
            "US dollars spent: {:.8}",
            totals.us_dollars + embedding_cost.us_dollars
        )
        .as_str(),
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
