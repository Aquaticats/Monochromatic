//! What:
//!     Plans the three steps of "The method for places" into rerank tasks,
//!     pair counts,
//!     estimated tokens and estimated US dollars.
//! Why:
//!     Score --estimate and the real run print the same numbers,
//!     and the real run asks only the directions its phase planner found missing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // scoringPlan.ts
//! // planLitePhase(databaseFile, index, pairs, command): PhasePlan
//! // planInstructedPhase(databaseFile, index, pairs, includeUnknown, command): PhasePlan
//! // planStatementPhase(databaseFile, index, statements, pairs, includeUnknown, command): PhasePlan
//! ```

/// Import what answers stored scores.
/// What:
///     `ScoreSource` is anything that answers a stored directional score or `None`,
///     the database file or a table read into memory.
/// Why:
///     The plan asks which scores are missing and does not care where they are read from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScoreSource } from './placeResult.ts';
/// ```
use crate::place_result::ScoreSource;
/// Import the rule threshold that lets a step 3 pair reach step 4.
/// What:
///     `PLACE_RULE_FIRST_PASS_LITE_AT_LEAST` is 0.62 from the worked rule;
///     its sibling `PLACE_RULE_SECOND_PASS_AT_LEAST` is 0.54 for step 4.
/// Why:
///     The second model is asked only for pairs whose higher step 3 score reaches this cut-off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PLACE_RULE_FIRST_PASS_LITE_AT_LEAST } from './placeRule.ts';
/// ```
use crate::place_rule::PLACE_RULE_FIRST_PASS_LITE_AT_LEAST;
/// Import the choice of how stored scores are read.
/// What:
///     `score_source_for` answers from memory for many pairs and from the file for a few.
/// Why:
///     A plan over the whole repository asks for hundreds of thousands of scores,
///     and one for a small change asks for a handful.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { scoreSourceFor } from './placeScores.ts';
/// ```
use crate::place_scores::score_source_for;
/// Import the rerank model names and instructions of all three steps.
/// What:
///     `RERANK_LITE_MODEL` and `RERANK_INSTRUCTED_MODEL` name the models,
///     `RERANK_INSTRUCTION_ONCE` is used by steps 3 and 4,
///     and `RERANK_INSTRUCTION_SAYS` is used by step 5;
///     their siblings are the request limits.
/// Why:
///     Every task builder and stored-score lookup uses these exact keys.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RERANK_INSTRUCTION_ONCE, RERANK_INSTRUCTION_SAYS, RERANK_INSTRUCTED_MODEL, RERANK_LITE_MODEL } from './rerankApi.ts';
/// ```
use crate::rerank_api::{
    RERANK_INSTRUCTED_MODEL,
    RERANK_INSTRUCTION_ONCE,
    RERANK_INSTRUCTION_SAYS,
    RERANK_LITE_MODEL,
};
/// Import the place and candidate pair records.
/// What:
///     `PlaceIndex` holds the listed places and `CandidatePair` names two place indexes;
///     their siblings are the statement and listed place records.
/// Why:
///     All three planners read place hashes and token estimates from the same index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CandidatePair, PlaceIndex } from './scoringIndex.ts';
/// ```
use crate::scoring_index::{
    CandidatePair,
    PlaceIndex,
};
/// Import the request planners and token sum.
/// What:
///     `plan_lite_directions` and `plan_instructed_directions` find missing directions,
///     `build_phase_tasks` groups them under Voyage limits,
///     and `tasks_estimated_tokens` sums each task's estimate;
///     their siblings are the statement direction planner and task builder.
/// Why:
///     The phase planner wraps the shared request shaping for both estimate and real runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildPhaseTasks, planInstructedDirections, planLiteDirections, tasksEstimatedTokens } from './scoringRequests.ts';
/// ```
use crate::scoring_requests::{
    RerankTask,
    build_phase_tasks,
    plan_instructed_directions,
    plan_lite_directions,
    tasks_estimated_tokens,
};
/// Import the shared statement index type.
/// What:
///     `StatementIndex` shares each distinct statement text once;
///     its sibling `PlaceIndex` holds whole place texts.
/// Why:
///     Step 5 planners and workers name statements by id in this index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { StatementIndex } from './statementIndex.ts';
/// ```
use crate::statement_index::StatementIndex;
/// Import the statement planner and task builder.
/// What:
///     `plan_statement_reading` checks which statement scores are missing,
///     and `build_statement_tasks` groups each statement's documents into requests;
///     their siblings are the place direction planners.
/// Why:
///     Step 5 has its own query kind and shared statement index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildStatementTasks, planStatementReading } from './statementPlan.ts';
/// ```
use crate::statement_plan::{
    build_statement_tasks,
    plan_statement_reading,
};
/// Import the open store for read-only score planning.
/// What:
///     `VectorStore::open_existing_read_only` opens the shared database without writing it;
///     its sibling `open_for_writing` also upgrades an older file.
/// Why:
///     An estimate leaves the database unchanged,
///     and a real run reads committed scores on a fresh connection after each phase.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VectorStore } from './vectorStore.ts';
/// ```
use crate::vector_store::VectorStore;
/// Import the Voyage price lookup and dollar conversion.
/// What:
///     `price_for` finds a model's price row and `cost_us_dollars` turns tokens into dollars;
///     their sibling `MODEL_PRICES` is the whole table.
/// Why:
///     Each step's estimate uses the same price table and conversion as a stored cost row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { costUsDollars, priceFor } from './voyageApi.ts';
/// ```
use crate::voyage_api::{
    cost_us_dollars,
    price_for,
};
/// Import the borrowed path type.
/// What:
///     `Path` borrows a file-system path;
///     its sibling `PathBuf` owns one.
/// Why:
///     Each planner reads the database file path the caller already resolved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string paths.
/// ```
use std::path::Path;

/// What:
///     One step's tasks and the numbers the summary prints for it.
/// Why:
///     Score --estimate and the real run share the same plan,
///     pair count,
///     token total,
///     dollar total and upper-limit flag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PhasePlan = { tasks: RerankTask[]; pairsMissing: number; tokens: number; usDollars: number; upperLimit: boolean };
/// ```
pub(crate) struct PhasePlan {
    /// The requests this step still has to send.
    pub tasks: Vec<RerankTask>,
    /// How many pairs lack at least one score of this step.
    pub pairs_missing: usize,
    /// Summed estimated tokens of `tasks`.
    pub tokens: usize,
    /// The list price of `tokens` at this step's model price.
    pub us_dollars: f64,
    /// Whether missing earlier scores made `pairs_missing` an upper limit.
    pub upper_limit: bool,
}

/// What:
///     Converts one step's estimated token total into the unsigned value pricing needs.
/// Why:
///     A token total too large for `u64` must stop with a message naming the model instead of wrapping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tokensAsU64(tokens: number, model: string, command: string): bigint
/// ```
fn tokens_as_u64(
    tokens: usize,
    model: &str,
    command: &'static str,
) -> Result<u64, String> {
    // `u64::try_from` refuses a negative or too-wide value with an error.
    let converted: u64 = match u64::try_from(tokens) {
        Ok(value) => value,
        Err(error) => {
            return Err(format!(
                "the estimated {model} token count is too large: {error}; report this defect and run duplicate-prose {command} again"
            ));
        }
    };
    return Ok(converted);
}

/// What:
///     Plans the missing step 3 whole-place directions and their requests.
/// Why:
///     Step 3 asks rerank-3-lite with the `once` instruction in both directions for every non-equal pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planLitePhase(databaseFile: string, index: PlaceIndex, pairs: CandidatePair[], command: string): PhasePlan
/// ```
pub(crate) fn plan_lite_phase(
    database_file: &Path,
    index: &PlaceIndex,
    pairs: &[CandidatePair],
    command: &'static str,
) -> Result<PhasePlan, String> {
    let price = price_for(RERANK_LITE_MODEL, command)?;
    // `open_existing_read_only` reads committed scores without writing the database.
    let store: Option<VectorStore> = VectorStore::open_existing_read_only(database_file, command)?;
    let plan = match store.as_ref() {
        Some(open) => {
            // `Box` owns the chosen source and `as_mut` lends it to the plan.
            let mut source: Option<Box<dyn ScoreSource + '_>> =
                score_source_for(open, pairs.len())?;
            let lookup: Option<&mut dyn ScoreSource> = match source.as_mut() {
                Some(active) => Some(active.as_mut()),
                None => None,
            };
            plan_lite_directions(
                index,
                pairs,
                lookup,
                RERANK_LITE_MODEL,
                RERANK_INSTRUCTION_ONCE,
            )?
        }
        None => plan_lite_directions(
            index,
            pairs,
            None,
            RERANK_LITE_MODEL,
            RERANK_INSTRUCTION_ONCE,
        )?,
    };
    let tasks: Vec<RerankTask> = build_phase_tasks(
        index,
        plan.directions.as_slice(),
        RERANK_LITE_MODEL,
        RERANK_INSTRUCTION_ONCE,
    );
    let tokens: usize = tasks_estimated_tokens(index, tasks.as_slice());
    let tokens_u64: u64 = tokens_as_u64(tokens, RERANK_LITE_MODEL, command)?;
    let us_dollars: f64 = cost_us_dollars(tokens_u64, price);
    return Ok(PhasePlan {
        tasks,
        pairs_missing: plan.pairs_missing_lite,
        tokens,
        us_dollars,
        upper_limit: false,
    });
}

/// What:
///     Plans the missing step 4 whole-place directions and their requests.
/// Why:
///     Step 4 asks rerank-2.5 with the same `once` instruction for pairs whose higher step 3 score is 0.62 or more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planInstructedPhase(databaseFile, index, pairs, includeUnknown, command): PhasePlan
/// ```
pub(crate) fn plan_instructed_phase(
    database_file: &Path,
    index: &PlaceIndex,
    pairs: &[CandidatePair],
    include_unknown: bool,
    command: &'static str,
) -> Result<PhasePlan, String> {
    let price = price_for(RERANK_INSTRUCTED_MODEL, command)?;
    // `open_existing_read_only` reads committed scores without writing the database.
    let store: Option<VectorStore> = VectorStore::open_existing_read_only(database_file, command)?;
    let plan = match store.as_ref() {
        Some(open) => {
            // `Box` owns the chosen source and `as_mut` lends it to the plan.
            let mut source: Option<Box<dyn ScoreSource + '_>> =
                score_source_for(open, pairs.len())?;
            let lookup: Option<&mut dyn ScoreSource> = match source.as_mut() {
                Some(active) => Some(active.as_mut()),
                None => None,
            };
            plan_instructed_directions(
                index,
                pairs,
                lookup,
                RERANK_LITE_MODEL,
                RERANK_INSTRUCTED_MODEL,
                RERANK_INSTRUCTION_ONCE,
                PLACE_RULE_FIRST_PASS_LITE_AT_LEAST,
                include_unknown,
            )?
        }
        None => plan_instructed_directions(
            index,
            pairs,
            None,
            RERANK_LITE_MODEL,
            RERANK_INSTRUCTED_MODEL,
            RERANK_INSTRUCTION_ONCE,
            PLACE_RULE_FIRST_PASS_LITE_AT_LEAST,
            include_unknown,
        )?,
    };
    let tasks: Vec<RerankTask> = build_phase_tasks(
        index,
        plan.directions.as_slice(),
        RERANK_INSTRUCTED_MODEL,
        RERANK_INSTRUCTION_ONCE,
    );
    let tokens: usize = tasks_estimated_tokens(index, tasks.as_slice());
    let tokens_u64: u64 = tokens_as_u64(tokens, RERANK_INSTRUCTED_MODEL, command)?;
    let us_dollars: f64 = cost_us_dollars(tokens_u64, price);
    return Ok(PhasePlan {
        tasks,
        pairs_missing: plan.pairs_missing_instructed,
        tokens,
        us_dollars,
        upper_limit: plan.upper_limit,
    });
}

/// What:
///     Plans the missing step 5 statement directions and their requests.
/// Why:
///     Step 5 asks rerank-3-lite with the `says` instruction for every statement of each pair that passed step 4.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planStatementPhase(databaseFile, index, statements, pairs, includeUnknown, command): PhasePlan
/// ```
pub(crate) fn plan_statement_phase(
    database_file: &Path,
    index: &PlaceIndex,
    statements: &StatementIndex,
    pairs: &[CandidatePair],
    include_unknown: bool,
    command: &'static str,
) -> Result<PhasePlan, String> {
    let price = price_for(RERANK_LITE_MODEL, command)?;
    let plan = plan_statement_reading(
        database_file,
        index,
        statements,
        pairs,
        command,
        include_unknown,
    )?;
    let tasks: Vec<RerankTask> = build_statement_tasks(
        index,
        statements,
        plan.directions.as_slice(),
        RERANK_LITE_MODEL,
        RERANK_INSTRUCTION_SAYS,
    );
    let tokens: usize = tasks_estimated_tokens(index, tasks.as_slice());
    let tokens_u64: u64 = tokens_as_u64(tokens, RERANK_LITE_MODEL, command)?;
    let us_dollars: f64 = cost_us_dollars(tokens_u64, price);
    return Ok(PhasePlan {
        tasks,
        pairs_missing: plan.pairs_missing_statement,
        tokens,
        us_dollars,
        upper_limit: plan.upper_limit,
    });
}
