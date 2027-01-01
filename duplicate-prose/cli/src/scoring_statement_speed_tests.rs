//! What:
//!     Times planning the step 5 statement questions at two pair counts in turns
//!     and fails when the time grows much faster than the pair count.
//! Why:
//!     The score command plans every statement direction of every qualifying pair before sending one request;
//!     a quadratic dedup or grouping would pass correctness tests and slow a full repository run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // scoring-statement-speed.unit.test.ts
//! ```

/// Import the shared hash helper for distinct place hashes.
/// What:
///     `hash_of_text` gives each generated place and statement its real text digest;
///     its sibling is the database key layout.
/// Why:
///     The planner deduplicates by real statement and place hashes as a real run does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hashOfText } from './embeddings.ts';
/// ```
use crate::embeddings::hash_of_text;
/// Import the model name and `says` instruction the generated tasks carry.
/// What:
///     `RERANK_LITE_MODEL` names the step 5 model and `RERANK_INSTRUCTION_SAYS` its instruction;
///     their siblings are the other model and the `once` instruction.
/// Why:
///     The timed task builder sets the same model and instruction a real run sends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RERANK_INSTRUCTION_SAYS, RERANK_LITE_MODEL } from './rerankApi.ts';
/// ```
use crate::rerank_api::{
    RERANK_INSTRUCTION_SAYS,
    RERANK_LITE_MODEL,
};
/// Import the place index and statement index types.
/// What:
///     `PlaceIndex` holds place texts and token estimates,
///     and `StatementIndex` shares each statement once;
///     their siblings are the candidate pair and place position records.
/// Why:
///     Planning reads both indexes and copies no statement text per pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PlaceIndex } from './scoringIndex.ts';
/// import { buildStatementIndex, type StatementIndex } from './statementIndex.ts';
/// ```
use crate::scoring_index::{
    CandidatePair,
    PlaceIndex,
    PlacePosition,
};
/// Import the statement index builder.
/// What:
///     `build_statement_index` cuts every generated place into statements before timing starts;
///     its sibling `statements_of_place` cuts one place.
/// Why:
///     The timed planner reads the shared statement index the score command builds once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildStatementIndex } from './statementIndex.ts';
/// ```
use crate::statement_index::{
    StatementIndex,
    build_statement_index,
};
/// Import the statement planner and task builder the timed work calls.
/// What:
///     `plan_statement_directions` finds missing statement directions and `build_statement_tasks` groups them;
///     their siblings are the place direction planners.
/// Why:
///     The speed test times the same planning work the score command does for every qualifying pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { planStatementDirections, buildStatementTasks } from './statementPlan.ts';
/// ```
use crate::statement_plan::{
    build_statement_tasks,
    plan_statement_directions,
};
/// Import the vector width constant.
/// What:
///     `VOYAGE_VECTOR_WIDTH` is the width every stored vector has;
///     its sibling is the model name.
/// Why:
///     The empty vector collection needs a nonzero width.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VOYAGE_VECTOR_WIDTH } from './voyageApi.ts';
/// ```
use crate::voyage_api::VOYAGE_VECTOR_WIDTH;
/// Import the vector collection for the empty index.
/// What:
///     `Vectors::with_capacity(width, 0)` makes an empty collection of the model width;
///     its sibling in the crate is the stored vector block.
/// Why:
///     Planning reads no vectors but the place index type carries one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Vectors } from '@monochromatic-dev/nearest-vectors-core';
/// ```
use monochromatic_nearest_vectors::Vectors;
/// Import the shared linear growth measurement.
/// What:
///     `assert_time_grows_linearly` times a function at two input sizes in turns on the thread's
///     processor clock and fails when the larger input took more than eight times the smaller
///     for four times the input;
///     its sibling is the repository's measured spread record.
/// Why:
///     It is the repository's helper for a function over large input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { expectLinearTimeGrowth } from '@monochromatic-dev/test-harness-core-expect';
/// ```
use monochromatic_time_growth_with_input_size::assert_time_grows_linearly;
/// Import the hiding of a value from the optimizer.
/// What:
///     `black_box(value)` returns its argument while telling the compiler to assume it is observed;
///     its sibling in the crate is the same helper in other speed tests.
/// Why:
///     A computed plan nobody reads could be skipped and look infinitely fast.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use std::hint::black_box;

/// What:
///     How many pairs one series starts with.
/// Why:
///     The helper doubles the first size until one run takes 250 microseconds;
///     this count starts close enough that a few doublings suffice in a release build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_PAIR_COUNT = 100;
/// ```
const FIRST_PAIR_COUNT: usize = 100;

/// What:
///     How many statements each generated place holds.
/// Why:
///     The brief records about seventeen statements per place after the second step,
///     so the test times realistic per-pair work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STATEMENTS_PER_PLACE = 17;
/// ```
const STATEMENTS_PER_PLACE: usize = 17;

/// What:
///     The fixed estimated token count of one generated place.
/// Why:
///     Realistic place sizes keep request splits in the same shape as real runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLACE_ESTIMATED_TOKENS = 300;
/// ```
const PLACE_ESTIMATED_TOKENS: usize = 300;

/// What:
///     Builds one place text with enough words in every statement to stay a statement.
/// Why:
///     The statement cutter glues statements under six words,
///     so each generated sentence has seven words and stays on its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function placeText(place: number): string {
///   return Array.from({ length: STATEMENTS_PER_PLACE }, (_, s) => `place${place}statement${s} one two three four five six.`).join(' ');
/// }
/// ```
fn place_text(place: usize) -> String {
    // `Vec::with_capacity` holds one generated sentence per statement.
    let mut sentences: Vec<String> = Vec::with_capacity(STATEMENTS_PER_PLACE);
    for statement in 0..STATEMENTS_PER_PLACE {
        sentences.push(format!(
            "place{place}statement{statement} one two three four five six."
        ));
    }
    return sentences.join(" ");
}

/// What:
///     Builds the place index,
///     shared statement index and candidate pairs for one timed run.
/// Why:
///     Rebuilding the input keeps memory growth out of the timed planner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function input(pairCount: number): [PlaceIndex, StatementIndex, CandidatePair[]] { ... }
/// ```
fn input(pair_count: usize) -> (PlaceIndex, StatementIndex, Vec<CandidatePair>) {
    let place_count: usize = pair_count * 2;
    // `Vec::with_capacity` reserves one path and one position per generated place.
    let mut paths: Vec<String> = Vec::with_capacity(place_count);
    let mut positions: Vec<PlacePosition> = Vec::with_capacity(place_count);
    for place in 0..place_count {
        let text: String = place_text(place);
        paths.push(format!("file{place}.md"));
        positions.push(PlacePosition {
            path_id: place,
            start_line: 1,
            titles: String::new(),
            paragraph_first_lines: vec![1],
            text_sha256: hash_of_text(text.as_str()),
            text,
            estimated_tokens: PLACE_ESTIMATED_TOKENS,
        });
    }
    let index: PlaceIndex = PlaceIndex {
        never_compared_pairs: Vec::new(),
        paths,
        positions,
        vectors: Vectors::with_capacity(VOYAGE_VECTOR_WIDTH, 0)
            .expect("the model width is nonzero"),
        vector_to_place: Vec::new(),
    };
    let statements: StatementIndex = build_statement_index(&index);
    // `Vec::with_capacity` reserves one pair per requested pair.
    let mut pairs: Vec<CandidatePair> = Vec::with_capacity(pair_count);
    for pair in 0..pair_count {
        pairs.push(CandidatePair {
            first: pair * 2,
            second: pair * 2 + 1,
        });
    }
    return (index, statements, pairs);
}

/// What:
///     Plans the statement directions and tasks for one generated input.
/// Why:
///     Both planning and grouping must stay linear,
///     and the plan is hidden from the optimizer so it is not skipped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planAll(value: [PlaceIndex, StatementIndex, CandidatePair[]]) {
///   const [index, statements, pairs] = value;
///   const plan = planStatementDirections(index, statements, pairs, undefined, true);
///   const tasks = buildStatementTasks(index, statements, plan.directions, RERANK_LITE_MODEL, RERANK_INSTRUCTION_SAYS);
///   blackBox(tasks);
/// }
/// ```
fn plan_all(value: &mut (PlaceIndex, StatementIndex, Vec<CandidatePair>)) {
    let (index, statements, pairs) = (&value.0, &value.1, &value.2);
    let plan = plan_statement_directions(index, statements, pairs.as_slice(), None, true)
        .expect("a plan without stored scores cannot fail");
    let tasks: Vec<crate::scoring_requests::RerankTask> = build_statement_tasks(
        index,
        statements,
        plan.directions.as_slice(),
        RERANK_LITE_MODEL,
        RERANK_INSTRUCTION_SAYS,
    );
    // `black_box` forces the plan and task list to be built before returning.
    black_box(tasks);
    // `black_box` also reads the pair count so the plan object is not dropped early.
    black_box(plan.pairs_missing_statement);
}

/// What:
///     Checks that planning the statement step grows linearly with the pair count.
/// Why:
///     The test runner discovers and runs this test,
///     and a quadratic statement planner would fail it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('statement planning time grows linearly', () => {
///   assertTimeGrowsLinearly('pairs to plan statements for', FIRST_PAIR_COUNT, input, planAll);
/// });
/// ```
#[test]
fn statement_planning_time_grows_linearly() {
    // The helper builds inputs through `input` and times `plan_all` at four times the pair count.
    assert_time_grows_linearly(
        "pairs to plan statement requests for",
        FIRST_PAIR_COUNT,
        |pair_count: usize| return input(pair_count),
        |value: &mut (PlaceIndex, StatementIndex, Vec<CandidatePair>)| plan_all(value),
    );
}
