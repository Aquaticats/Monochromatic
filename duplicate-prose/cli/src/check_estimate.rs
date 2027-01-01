//! What:
//!     Prints what a check of a change would embed and score,
//!     with the touched place count,
//!     the missing texts and the three steps of the method,
//!     without reading a key or writing anything.
//! Why:
//!     A person sees the upper cost before the command spends money,
//!     named the same way `score --estimate` names its three steps.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // checkEstimate.ts
//! // writeCheckEstimate(output, listed, touched, missing, databaseFile, threads): void
//! ```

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
///     `RERANK_LITE_MODEL` and `RERANK_INSTRUCTED_MODEL` name the two models;
///     their siblings are the request limits and instructions.
/// Why:
///     The estimate looks up each step's model price and shapes the same three phases the real check sends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RERANK_INSTRUCTED_MODEL, RERANK_LITE_MODEL } from './rerank_api.ts';
/// ```
use crate::rerank_api::{
    RERANK_INSTRUCTED_MODEL,
    RERANK_LITE_MODEL,
};
/// Import the steps from the listed places to candidate pairs.
/// What:
///     `compute_candidate_pairs_for_places` searches only the touched places' neighbours;
///     its sibling `compute_candidate_pairs` searches every place for `score`.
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
/// Import the three phase planners.
/// What:
///     `plan_lite_phase`,
///     `plan_instructed_phase` and `plan_statement_phase` build each step's tasks,
///     counts and costs;
///     their siblings are the request builders.
/// Why:
///     The estimate prints each of the three steps with the same names and numbers a score estimate uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { planInstructedPhase, planLitePhase, planStatementPhase, type PhasePlan } from './scoring_plan.ts';
/// ```
use crate::scoring_plan::{
    PhasePlan,
    plan_instructed_phase,
    plan_lite_phase,
    plan_statement_phase,
};
/// Import the three-step summary writer.
/// What:
///     `write_score_summary` prints each step with its pair count,
///     tokens and US dollars;
///     its sibling is the real run's spent summary.
/// Why:
///     The check estimate names its steps exactly as `score --estimate` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeScoreSummary } from './scoringSummary.ts';
/// ```
use crate::scoring_summary::write_score_summary;
/// Import the shared statement index builder.
/// What:
///     `build_statement_index` cuts every place into statements once and shares equal texts;
///     its sibling is the statement planner.
/// Why:
///     The estimate must count the same step 5 statement directions the real check would ask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildStatementIndex, type StatementIndex } from './statementIndex.ts';
/// ```
use crate::statement_index::{
    StatementIndex,
    build_statement_index,
};
/// Import the price lookup.
/// What:
///     `price_for` returns a model's price row;
///     its sibling `cost_us_dollars` converts tokens to dollars.
/// Why:
///     Both step costs use the same price table as the real run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { priceFor } from './voyage_api.ts';
/// ```
use crate::voyage_api::price_for;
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
///     the candidate pair totals and the three steps' upper costs.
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
    let statements: StatementIndex = build_statement_index(&index);
    // `usize` counts equal-text pairs, which need no request.
    let mut identical_pairs: usize = 0;
    for pair in pairs.iter() {
        let first_hash = index.positions[pair.first].text_sha256;
        let second_hash = index.positions[pair.second].text_sha256;
        if first_hash == second_hash {
            identical_pairs += 1;
        }
    }
    let lite_phase: PhasePlan = plan_lite_phase(database_file, &index, pairs.as_slice(), "check")?;
    let instructed_phase: PhasePlan =
        plan_instructed_phase(database_file, &index, pairs.as_slice(), true, "check")?;
    let statement_phase: PhasePlan = plan_statement_phase(
        database_file,
        &index,
        &statements,
        pairs.as_slice(),
        true,
        "check",
    )?;
    write_score_summary(
        output,
        pairs.len(),
        identical_pairs,
        &lite_phase,
        &instructed_phase,
        &statement_phase,
        lite_price,
        instructed_price,
    )?;
    flush_summary(output, "check")?;
    return Ok(());
}
