//! What:
//!     Prints the score summary lines naming each of the three steps of the method for places,
//!     with each step's pair count,
//!     estimated tokens and estimated US dollars.
//! Why:
//!     Score --estimate and the real run show the same three-step summary,
//!     and a step whose earlier scores do not exist yet prints its numbers as an upper limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // scoringSummary.ts
//! // writeScoreSummary(output, pairs, identicalPairs, lite, instructed, statements, prices): void
//! ```

/// Import the summary line writer.
/// What:
///     `write_summary_line` writes one line with the score command's write-failure message;
///     its sibling `flush_summary` flushes buffered output.
/// Why:
///     Every score summary line uses the same closed-output diagnostic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeSummaryLine } from './commandOutput.ts';
/// ```
use crate::command_output::write_summary_line;
/// Import the phase plan record.
/// What:
///     `PhasePlan` holds one step's pair count,
///     tokens,
///     dollars and upper-limit flag;
///     its sibling is the statement plan it was built from.
/// Why:
///     The formatter reads only those numbers and never sends a request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PhasePlan } from './scoringPlan.ts';
/// ```
use crate::scoring_plan::PhasePlan;
/// Import the price description formatter and model price record.
/// What:
///     `price_description` formats a model's price with its source and read date,
///     and `ModelPrice` is one row of the price table;
///     their sibling `ModelPrice` is read by the formatter.
/// Why:
///     Every step line names where the price came from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { priceDescription } from './scoringSetup.ts';
/// import type { ModelPrice } from './voyageApi.ts';
/// ```
use crate::scoring_setup::price_description;
/// Import the model price record.
/// What:
///     `ModelPrice` carries one model's name,
///     dollar price and its source;
///     its sibling `MODEL_PRICES` is the whole table.
/// Why:
///     Each step summary names where its price came from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ModelPrice } from './voyageApi.ts';
/// ```
use crate::voyage_api::ModelPrice;
/// Import the writer trait so tests can call the formatter with a memory buffer.
/// What:
///     `Write` is the trait of anything that accepts bytes and reports write failures;
///     its sibling `BufWriter` adds a buffer around another writer.
/// Why:
///     The score entry point writes to standard output or a test buffer through the same code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: NodeJS.WritableStream.
/// ```
use std::io::Write;

/// What:
///     Builds one step's summary line from its plan and price row.
/// Why:
///     The three steps share one wording,
///     with the upper-limit phrase added only when earlier scores are missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stepLine(step: number, description: string, plan: PhasePlan, price: ModelPrice): string {
///   const atMost = plan.upperLimit ? ' at most' : '';
///   const note = plan.upperLimit ? ' (upper limit until the earlier scores exist)' : '';
///   return `step ${step} (${description}): pairs missing a score${atMost}: ${plan.pairsMissing}${note}, estimated tokens${atMost}: ${plan.tokens}, estimated US dollars${atMost}: ${plan.usDollars.toFixed(8)} (${priceDescription(price)})`;
/// }
/// ```
fn step_line(
    step: usize,
    description: &str,
    plan: &PhasePlan,
    price: &ModelPrice,
) -> String {
    let at_most: &str = if plan.upper_limit { " at most" } else { "" };
    let note: &str = if plan.upper_limit {
        " (upper limit until the earlier scores exist)"
    } else {
        ""
    };
    return format!(
        "step {step} ({description}): pairs missing a score{at_most}: {}{note}, estimated tokens{at_most}: {}, estimated US dollars{at_most}: {:.8} ({})",
        plan.pairs_missing,
        plan.tokens,
        plan.us_dollars,
        price_description(price)
    );
}

/// What:
///     Prints the pair totals and the three step summaries.
/// Why:
///     The estimate and the real run both need each step named with its pair count,
///     tokens and dollars,
///     and must say when a step's number is an upper limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeScoreSummary(output, pairs, identicalPairs, lite, instructed, statements, litePrice, instructedPrice): void
/// ```
pub(crate) fn write_score_summary<W: Write>(
    output: &mut W,
    pairs: usize,
    identical_pairs: usize,
    lite: &PhasePlan,
    instructed: &PhasePlan,
    statements: &PhasePlan,
    lite_price: &ModelPrice,
    instructed_price: &ModelPrice,
) -> Result<(), String> {
    write_summary_line(
        output,
        "score",
        format!("pairs to compare: {pairs}").as_str(),
    )?;
    write_summary_line(
        output,
        "score",
        format!("pairs with equal text: {identical_pairs}").as_str(),
    )?;
    let lite_line: String = step_line(1, "rerank-3-lite, once instruction", lite, lite_price);
    write_summary_line(output, "score", lite_line.as_str())?;
    let instructed_line: String = step_line(
        2,
        "rerank-2.5, once instruction",
        instructed,
        instructed_price,
    );
    write_summary_line(output, "score", instructed_line.as_str())?;
    let statement_line: String =
        step_line(3, "rerank-3-lite, says instruction", statements, lite_price);
    write_summary_line(output, "score", statement_line.as_str())?;
    return Ok(());
}

/// What:
///     Builds one step's spent-total line for the end of a real run.
/// Why:
///     Each step names its pair count and what that step actually spent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spentLine(step: number, description: string, pairs: number, tokens: number, usDollars: number): string {
///   return `step ${step} (${description}): ${pairs} pairs, ${tokens} tokens spent, ${usDollars.toFixed(8)} US dollars spent`;
/// }
/// ```
fn spent_line(
    step: usize,
    description: &str,
    pairs: usize,
    tokens: u64,
    us_dollars: f64,
) -> String {
    return format!(
        "step {step} ({description}): {pairs} pairs, {tokens} tokens spent, {us_dollars:.8} US dollars spent"
    );
}

/// What:
///     Prints each of the three steps with its pair count and what it actually spent.
/// Why:
///     The summary of a real score run names every step's pairs,
///     tokens and US dollars,
///     not only the run's totals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeScoreSpentSummary(output, litePairs, instructedPairs, statementPairs, stepTokens, stepUsDollars): void
/// ```
pub(crate) fn write_score_spent_summary<W: Write>(
    output: &mut W,
    lite_pairs: usize,
    instructed_pairs: usize,
    statement_pairs: usize,
    step_tokens: &[u64; 3],
    step_us_dollars: &[f64; 3],
) -> Result<(), String> {
    let lite_line: String = spent_line(
        1,
        "rerank-3-lite, once instruction",
        lite_pairs,
        step_tokens[0],
        step_us_dollars[0],
    );
    write_summary_line(output, "score", lite_line.as_str())?;
    let instructed_line: String = spent_line(
        2,
        "rerank-2.5, once instruction",
        instructed_pairs,
        step_tokens[1],
        step_us_dollars[1],
    );
    write_summary_line(output, "score", instructed_line.as_str())?;
    let statement_line: String = spent_line(
        3,
        "rerank-3-lite, says instruction",
        statement_pairs,
        step_tokens[2],
        step_us_dollars[2],
    );
    write_summary_line(output, "score", statement_line.as_str())?;
    return Ok(());
}
