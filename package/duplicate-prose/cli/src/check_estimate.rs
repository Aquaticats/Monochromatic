//! What:
//!     Prints what a check of a change would embed and score,
//!     with the touched place count,
//!     the missing texts and the pairs still without answers,
//!     without reading a key or writing anything.
//! Why:
//!     A person sees the upper cost before the command spends money.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // checkEstimate.ts
//! // writeCheckEstimate(output, listed, touched, missing, databaseFile, threads): void
//! ```

/// Import the named check threshold.
/// What:
///     `CHECK_SECOND_MODEL_THRESHOLD` is 0.55 from the plan;
///     its sibling `CHECK_SHOW_THRESHOLD` is the showing cut-off.
/// Why:
///     The estimate prints the threshold the second model reads from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CHECK_SECOND_MODEL_THRESHOLD } from './check_settings.ts';
/// ```
use crate::check_settings::CHECK_SECOND_MODEL_THRESHOLD;
/// Import the summary line writers.
/// What:
///     `write_summary_line` writes one line with the check write-failure message,
///     and `flush_summary` flushes buffered bytes;
///     their sibling `write_missing_estimate` belongs to the embedding module.
/// Why:
///     The estimate uses the same standard-output failure wording as the other commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { flushSummary, writeSummaryLine } from './commandOutput.ts';
/// ```
use crate::command_output::{
    flush_summary,
    write_summary_line,
};
/// Import the missing-text and estimate helpers.
/// What:
///     `MissingText` is one text without a stored vector,
///     and `write_missing_estimate` prints the count,
///     tokens and dollars for them;
///     their siblings are the vector requests.
/// Why:
///     The check estimate reuses the embedding step's own estimate wording and price table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeMissingEstimate, type MissingText } from './embeddings.ts';
/// ```
use crate::embeddings::{
    MissingText,
    write_missing_estimate,
};
/// Import the reranker model names and endpoint contract.
/// What:
///     `RERANK_LITE_MODEL`,
///     `RERANK_INSTRUCTED_MODEL` and `RERANK_INSTRUCTION_ONCE` name what is asked;
///     their siblings are the request limits.
/// Why:
///     The estimate shapes the same two model phases the real check sends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RERANK_INSTRUCTED_MODEL, RERANK_INSTRUCTION_ONCE, RERANK_LITE_MODEL } from './rerank_api.ts';
/// ```
use crate::rerank_api::{
    RERANK_INSTRUCTED_MODEL,
    RERANK_INSTRUCTION_ONCE,
    RERANK_LITE_MODEL,
};
/// Import the steps from the listed places to candidate pairs.
/// What:
///     `build_place_index` loads the stored vectors
///     and `leave_out_tracking` shortens the list while keeping the touched indexes;
///     their siblings are the search and real scoring steps.
/// Why:
///     The estimate needs the same pair count the real check would score.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { computeCandidatePairsForPlaces } from './scoring_candidates.ts';
/// ```
use crate::scoring_candidates::compute_candidate_pairs_for_places;
/// Import the scoring index steps.
/// What:
///     `ListedPlaces` holds the one place list,
///     `build_place_index` loads stored vectors,
///     and `leave_out_tracking` shortens the list while keeping touched indexes;
///     their siblings are the request planners.
/// Why:
///     The estimate needs the same pair count the real check would score.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildPlaceIndex, leaveOutTracking, type ListedPlaces } from './scoring_index.ts';
/// ```
use crate::scoring_index::{
    ListedPlaces,
    build_place_index,
    leave_out_tracking,
};
/// Import the request planners and token sum.
/// What:
///     `plan_lite_directions` finds missing first-model directions,
///     `build_phase_tasks` groups them into requests,
///     and `tasks_estimated_tokens` sums their estimate;
///     their siblings are the instructed direction planners.
/// Why:
///     Estimate and real run plan the same requests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildPhaseTasks, planLiteDirections, tasksEstimatedTokens } from './scoring_requests.ts';
/// ```
use crate::scoring_requests::{
    build_phase_tasks,
    plan_lite_directions,
    tasks_estimated_tokens,
};
/// Import the setup helpers.
/// What:
///     `plan_instructed_reading` plans missing second-model directions,
///     and `price_description` formats a price line;
///     their siblings are the equal-text score rows.
/// Why:
///     The estimate prints the second model's upper bound with the same threshold rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { planInstructedReading, priceDescription } from './scoring_setup.ts';
/// ```
use crate::scoring_setup::{
    plan_instructed_reading,
    price_description,
};
/// Import the SQLite store.
/// What:
///     `VectorStore::open_existing_read_only` reads committed scores without writing the file;
///     its sibling `prepare_score_lookup` reads one directional score.
/// Why:
///     An estimate must leave the database byte for byte as it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VectorStore } from './vector_store.ts';
/// ```
use crate::vector_store::VectorStore;
/// Import the price lookup and dollar conversion.
/// What:
///     `price_for` returns a model's price row and `cost_us_dollars` converts tokens to dollars;
///     their sibling `MODEL_PRICES` is the whole table.
/// Why:
///     Both model estimates use the same table and conversion as the real run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { costUsDollars, priceFor } from './voyage_api.ts';
/// ```
use crate::voyage_api::{
    cost_us_dollars,
    price_for,
};
/// Import the writer trait so tests can pass a memory buffer.
/// What:
///     `Write` is the trait of anything that accepts bytes and reports write failures;
///     its sibling `BufWriter` adds a buffer around another writer.
/// Why:
///     The entry point writes to standard output or to a test buffer through the same code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: NodeJS.WritableStream.
/// ```
use std::io::Write;
/// Import the borrowed path type for the database file.
/// What:
///     `Path` borrows a file-system path;
///     its sibling `PathBuf` owns one.
/// Why:
///     The estimate reads the database path the caller resolved without owning it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string paths.
/// ```
use std::path::Path;

/// What:
///     Prints the touched place count,
///     the missing texts and their cost,
///     and the candidate pair count with both models' upper costs.
/// Why:
///     This is the whole `duplicate-prose check --estimate` output
///     and it neither reads a key nor writes the database.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeCheckEstimate(output, listed, touched, missing, databaseFile, threads): void
/// ```
pub(crate) fn write_check_estimate<W: Write>(
    output: &mut W,
    listed: ListedPlaces,
    touched: &[usize],
    missing: &[MissingText],
    database_file: &Path,
    threads: usize,
) -> Result<(), String> {
    let lite_price = price_for(RERANK_LITE_MODEL, "check")?;
    let instructed_price = price_for(RERANK_INSTRUCTED_MODEL, "check")?;
    write_summary_line(
        output,
        "check",
        format!("touched places: {}", touched.len()).as_str(),
    )?;
    // `write_missing_estimate` prints the count, tokens and dollars of texts without a vector.
    write_missing_estimate(output, missing, "check")?;
    // The paired values keep the shorter place list and the map from old indexes to new ones.
    let comparable: ListedPlaces;
    let touched_kept: Vec<usize>;
    if missing.is_empty() {
        comparable = listed;
        // `.to_vec()` copies the touched indexes because the estimate takes the list by value.
        touched_kept = touched.to_vec();
    } else {
        write_summary_line(
            output,
            "check",
            "pairs of texts without a vector are not counted, because their neighbours are unknown",
        )?;
        let shortened: (ListedPlaces, Vec<usize>) = leave_out_tracking(listed, missing);
        comparable = shortened.0;
        // `Vec::new()` collects the touched places that still have a vector.
        let mut kept_touched: Vec<usize> = Vec::new();
        let mapping: &Vec<usize> = &shortened.1;
        for old_index in touched.iter() {
            let new_index: usize = mapping[*old_index];
            if new_index != usize::MAX {
                kept_touched.push(new_index);
            }
        }
        touched_kept = kept_touched;
    }
    let index = build_place_index(comparable, "check")?;
    let pairs = compute_candidate_pairs_for_places(&index, touched_kept.as_slice(), threads)?;
    // `usize` counts equal-text pairs, which need no request.
    let mut identical_pairs: usize = 0;
    for pair in pairs.iter() {
        let first_hash = index.positions[pair.first].text_sha256;
        let second_hash = index.positions[pair.second].text_sha256;
        if first_hash == second_hash {
            identical_pairs += 1;
        }
    }
    let lite_plan = {
        // `open_existing_read_only` reads stored scores without writing.
        let read_store: Option<VectorStore> =
            VectorStore::open_existing_read_only(database_file, "check")?;
        match read_store.as_ref() {
            Some(open) => {
                let mut lookup = open.prepare_score_lookup()?;
                plan_lite_directions(
                    &index,
                    pairs.as_slice(),
                    lookup.as_mut(),
                    RERANK_LITE_MODEL,
                    RERANK_INSTRUCTION_ONCE,
                )?
            }
            None => plan_lite_directions(
                &index,
                pairs.as_slice(),
                None,
                RERANK_LITE_MODEL,
                RERANK_INSTRUCTION_ONCE,
            )?,
        }
    };
    let lite_tasks = build_phase_tasks(
        &index,
        lite_plan.directions.as_slice(),
        RERANK_LITE_MODEL,
        RERANK_INSTRUCTION_ONCE,
    );
    let lite_tokens = tasks_estimated_tokens(&index, lite_tasks.as_slice());
    let lite_tokens_u64: u64 = u64::try_from(lite_tokens).map_err(|error| {
        return format!(
            "the estimated rerank-3-lite token count is too large: {error}; report this defect and run duplicate-prose check again"
        );
    })?;
    let lite_dollars = cost_us_dollars(lite_tokens_u64, lite_price);
    write_summary_line(
        output,
        "check",
        format!("pairs to compare: {}", pairs.len()).as_str(),
    )?;
    write_summary_line(
        output,
        "check",
        format!("pairs with equal text: {identical_pairs}").as_str(),
    )?;
    write_summary_line(
        output,
        "check",
        format!(
            "pairs without a rerank-3-lite score: {}",
            lite_plan.pairs_missing_lite
        )
        .as_str(),
    )?;
    write_summary_line(
        output,
        "check",
        format!("estimated rerank-3-lite tokens: {lite_tokens}").as_str(),
    )?;
    write_summary_line(
        output,
        "check",
        format!(
            "estimated rerank-3-lite US dollars: {lite_dollars:.8} ({})",
            price_description(lite_price)
        )
        .as_str(),
    )?;
    let instructed_plan = plan_instructed_reading(
        database_file,
        &index,
        pairs.as_slice(),
        CHECK_SECOND_MODEL_THRESHOLD,
        "check",
        true,
    )?;
    let instructed_tasks = build_phase_tasks(
        &index,
        instructed_plan.directions.as_slice(),
        RERANK_INSTRUCTED_MODEL,
        RERANK_INSTRUCTION_ONCE,
    );
    let instructed_tokens = tasks_estimated_tokens(&index, instructed_tasks.as_slice());
    let instructed_tokens_u64: u64 = u64::try_from(instructed_tokens).map_err(|error| {
        return format!(
            "the estimated rerank-2.5 token count is too large: {error}; report this defect and run duplicate-prose check again"
        );
    })?;
    let instructed_dollars = cost_us_dollars(instructed_tokens_u64, instructed_price);
    write_summary_line(
        output,
        "check",
        format!(
            "rerank-2.5 is asked only for pairs whose higher rerank-3-lite score is {CHECK_SECOND_MODEL_THRESHOLD} or more: at most {} directions",
            instructed_plan.directions.len()
        )
        .as_str(),
    )?;
    write_summary_line(
        output,
        "check",
        format!("estimated rerank-2.5 tokens at most: {instructed_tokens}").as_str(),
    )?;
    write_summary_line(
        output,
        "check",
        format!(
            "estimated rerank-2.5 US dollars at most: {instructed_dollars:.8} ({})",
            price_description(instructed_price)
        )
        .as_str(),
    )?;
    flush_summary(output, "check")?;
    return Ok(());
}
