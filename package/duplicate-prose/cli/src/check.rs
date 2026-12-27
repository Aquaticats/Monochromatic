//! What:
//!     The `check` command:
//!     it reads the current places once,
//!     finds the places a change touches,
//!     embeds texts without a vector,
//!     searches the ten nearest neighbours of touched places only,
//!     scores those pairs with all three steps of the method for places,
//!     and prints the pairs from the shared rule cut-off up.
//! Why:
//!     A check shows which places of a change say what another file already says,
//!     reports them without ever blocking a commit,
//!     and reuses the stored answers of `embed` and `score`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // check.ts
//! // checkPlaces(output, base, json, estimateOnly, threads, requestsAtOnce): void
//! ```

/// Import the set of equal-text hashes.
/// What:
///     `HashSet` keeps unique values with no order;
///     its siblings are `BTreeSet` and `Vec`.
/// Why:
///     Several equal-text pairs share one text hash and need one free-score row per model.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Set<string>().
/// ```
use std::collections::HashSet;
/// Import the writer trait so tests can call the library with a memory buffer.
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

/// Import the touched-place finder.
/// What:
///     `touched_places` compares changed files with the merge base;
///     its sibling is the place scan.
/// Why:
///     The whole check works on the one listed place list and marks its touched positions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { touchedPlaces } from './checkChange.ts';
/// ```
use crate::check_change::touched_places;
/// Import the estimate writer.
/// What:
///     `write_check_estimate` prints the touched count,
///     missing texts and the three step costs;
///     its sibling is the real pair output.
/// Why:
///     `--estimate` stops after this output without a key or a write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeCheckEstimate } from './checkEstimate.ts';
/// ```
use crate::check_estimate::write_check_estimate;
/// Import the output writers.
/// What:
///     `write_no_touched` prints the empty-change line,
///     `write_checked` prints how much was checked and what it cost,
///     and `write_shown_pairs` prints the pairs.
/// Why:
///     Every check output line goes through these shared writers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeNoTouched, writeShownPairs } from './checkOutput.ts';
/// ```
use crate::check_output::{
    write_checked,
    write_no_touched,
    write_shown_pairs,
};
/// Import the shown-pair filter and place conversion.
/// What:
///     `shown_pairs` applies the shared rule cut-off and dismissals,
///     and `places_of_index` builds the report places for identifiers;
///     their siblings are the shared place rule settings.
/// Why:
///     The command prints only pairs the filter keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { placesOfIndex, shownPairs } from './checkPairs.ts';
/// ```
use crate::check_pairs::{
    places_of_index,
    shown_pairs,
};
/// Import the summary flush helper.
/// What:
///     `flush_summary` flushes the check output before the command ends;
///     its sibling is `write_summary_line`.
/// Why:
///     A closed pipe must report its failure before the command reports success.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { flushSummary } from './commandOutput.ts';
/// ```
use crate::command_output::flush_summary;
/// Import the embedding step that stores missing vectors.
/// What:
///     `store_missing_vectors` asks Voyage for the missing texts and stores each answer with its cost;
///     its siblings are `texts_without_vector` and the summary helpers.
/// Why:
///     One check command embeds what has no vector before it searches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { storeMissingVectors } from './embeddings.ts';
/// ```
use crate::embeddings::store_missing_vectors;
/// Import the read-only dismissal reader.
/// What:
///     `read_dismissals` reads `duplicate-prose.ignore.txt` and checks every line;
///     its sibling is the report's unmatched check.
/// Why:
///     Check and report share the same dismissal file and identifier rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readDismissals } from './reportIgnore.ts';
/// ```
use crate::report_ignore::read_dismissals;
/// Import the current place scan record.
/// What:
///     `CurrentPlaces` holds the checkout root,
///     the never-compared pairs and the report places;
///     its sibling is the report command.
/// Why:
///     Pair identifiers and dismissed report groups use the report's scan shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CurrentPlaces } from './reportPlaces.ts';
/// ```
use crate::report_places::CurrentPlaces;
/// Import the reranker endpoint contract.
/// What:
///     `VOYAGE_RERANK_ENDPOINT_ENV` and `VOYAGE_RERANK_URL` name the rerank address override and default;
///     their siblings are the model names and request limits.
/// Why:
///     The command sends the same rerank requests as `score`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VOYAGE_RERANK_ENDPOINT_ENV, VOYAGE_RERANK_URL } from './rerankApi.ts';
/// ```
use crate::rerank_api::{
    VOYAGE_RERANK_ENDPOINT_ENV,
    VOYAGE_RERANK_URL,
};
/// Import the steps from the listed places to candidate pairs.
/// What:
///     `compute_candidate_pairs_for_places` searches only the touched places' neighbours;
///     its sibling `compute_candidate_pairs` searches every place for `score`.
/// Why:
///     The run embeds and compares the same one list of places.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { computeCandidatePairsForPlaces } from './scoringCandidates.ts';
/// ```
use crate::scoring_candidates::compute_candidate_pairs_for_places;
/// Import the scoring index steps.
/// What:
///     `build_place_index` loads stored vectors,
///     `list_places` scans once and `texts_without_vector` finds missing texts;
///     their siblings are the request planners.
/// Why:
///     The run embeds and compares the same one list of places.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildPlaceIndex, listPlaces, textsWithoutVector } from './scoringIndex.ts';
/// ```
use crate::scoring_index::{
    build_place_index,
    list_places,
    texts_without_vector,
};
/// Import the three phase planners.
/// What:
///     `plan_lite_phase`,
///     `plan_instructed_phase` and `plan_statement_phase` find the missing directions of each step;
///     their siblings are the request builders.
/// Why:
///     The command asks the three steps of the method for places for the touched pairs only.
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
/// Import the score setup helper that builds free equal-text rows.
/// What:
///     `identical_text_scores` builds free score rows for equal texts;
///     its sibling `price_description` formats a price line.
/// Why:
///     Equal texts cost no request and stored answers are never asked again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { identicalTextScores } from './scoringSetup.ts';
/// ```
use crate::scoring_setup::identical_text_scores;
/// Import the worker and writer runner.
/// What:
///     `RerankRunner` sends requests on worker threads and commits answers in batches;
///     its sibling is the writer loop.
/// Why:
///     The check uses the same batched storage as `score`,
///     including cost rows.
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
/// Import the checkout root lookup.
/// What:
///     `repository_root` finds the checkout root from the current folder;
///     its sibling is `tracked_paths`.
/// Why:
///     Git commands,
///     the dismissal file and the database path all start at that root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { repositoryRoot } from './trackedFiles.ts';
/// ```
use crate::tracked_files::repository_root;
/// Import the SQLite store and its path helper.
/// What:
///     `VectorStore` opens the database read-only or for writing,
///     and `database_path` finds the main checkout's shared database;
///     their siblings are the stored score and vector types.
/// Why:
///     The check reads stored answers and stores the answers it pays for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VectorStore, databasePath } from './vectorStore.ts';
/// ```
use crate::vector_store::{
    VectorStore,
    database_path,
};
/// Import the Voyage key and endpoint readers.
/// What:
///     `read_api_key` names both ways to start the tool when the key is absent,
///     and `read_endpoint` applies the rerank endpoint override;
///     their siblings are the embedding endpoint helpers.
/// Why:
///     Only a check that sends a request reads the key.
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
///     Runs `duplicate-prose check`,
///     printing the touch count and costs for `--estimate`
///     or the shown pairs for a real run.
/// Why:
///     This is the one library entry point behind the command;
///     it only reports and exits with success however many pairs it shows.
///
/// # Errors
///
/// Returns a message naming the file,
/// command,
/// setting or Git failure and what to do when the scan,
/// change comparison,
/// database or Voyage request fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkPlaces(output, base, json, estimateOnly, threads, requestsAtOnce): void
/// ```
pub fn check_places<W: Write>(
    output: &mut W,
    base: &str,
    json: bool,
    estimate_only: bool,
    threads: usize,
    requests_at_once: usize,
) -> Result<(), String> {
    if threads == 0 {
        return Err(
            "--threads must be at least 1; pass a positive number, then run duplicate-prose check again"
                .to_string(),
        );
    }
    if requests_at_once == 0 {
        return Err(
            "--requests-at-once must be at least 1; pass a positive number, then run duplicate-prose check again"
                .to_string(),
        );
    }
    // `repository_root` finds the checkout root for Git, dismissals and the database path.
    let root = repository_root()?;
    // `list_places` reads every tracked Markdown file once and keeps that one place list.
    let listed = list_places()?;
    // `touched_places` marks the positions whose paragraphs the change brings to their file.
    let touched: Vec<usize> = touched_places(&listed, root.as_path(), base)?;
    if touched.is_empty() {
        // `write_no_touched` prints the one line that says the change touched no place.
        write_no_touched(output, json)?;
        flush_summary(output, "check")?;
        return Ok(());
    }
    let database_file = database_path()?;
    let missing = texts_without_vector(&listed, database_file.as_path(), "check")?;
    if estimate_only {
        return write_check_estimate(
            output,
            listed,
            touched.as_slice(),
            missing.as_slice(),
            database_file.as_path(),
            threads,
        );
    }
    // `read_dismissals` checks the dismissal file before any key or request is used.
    let dismissals: Vec<String> = read_dismissals(root.as_path())?;
    // The dollars of all requests of this run, for the first line of the output.
    let mut spent: f64 = 0.0;
    if !missing.is_empty() {
        // `store_missing_vectors` embeds every text without a vector and stores its cost row.
        spent +=
            store_missing_vectors(missing.as_slice(), database_file.as_path(), "check")?.us_dollars;
    }
    drop(missing);
    let index = build_place_index(listed, "check")?;
    let pairs = compute_candidate_pairs_for_places(&index, touched.as_slice(), threads)?;
    // `HashSet::new()` collects the distinct hashes of equal-text pairs.
    let mut identical_hashes: HashSet<[u8; 32]> = HashSet::new();
    for pair in pairs.iter() {
        let first_hash = index.positions[pair.first].text_sha256;
        let second_hash = index.positions[pair.second].text_sha256;
        if first_hash == second_hash {
            identical_hashes.insert(first_hash);
        }
    }
    let free_scores = identical_text_scores(&identical_hashes);
    let statements: StatementIndex = build_statement_index(&index);
    // The three phase plans answer both what the run must send and whether a key is needed.
    let lite_phase: PhasePlan =
        plan_lite_phase(database_file.as_path(), &index, pairs.as_slice(), "check")?;
    let pre_instructed: PhasePlan = plan_instructed_phase(
        database_file.as_path(),
        &index,
        pairs.as_slice(),
        false,
        "check",
    )?;
    let pre_statements: PhasePlan = plan_statement_phase(
        database_file.as_path(),
        &index,
        &statements,
        pairs.as_slice(),
        false,
        "check",
    )?;
    let needs_network: bool = !lite_phase.tasks.is_empty()
        || !pre_instructed.tasks.is_empty()
        || !pre_statements.tasks.is_empty();
    let needs_runner: bool = needs_network || !free_scores.is_empty();
    if needs_runner {
        // `read_api_key` is only needed when a worker will send a request.
        let key: String = if needs_network {
            read_api_key("check")?
        } else {
            String::new()
        };
        let endpoint: String =
            read_endpoint("check", VOYAGE_RERANK_ENDPOINT_ENV, VOYAGE_RERANK_URL)?;
        let store: VectorStore = VectorStore::open_for_writing(database_file.as_path(), "check")?;
        let runner = RerankRunner::new(store, endpoint, key, requests_at_once)?;
        if !free_scores.is_empty() {
            runner.send_free_scores(free_scores)?;
        }
        // `Option<String>` holds the first phase error until every worker and writer has stopped.
        let mut phase_error: Option<String> = None;
        if !lite_phase.tasks.is_empty() {
            if let Err(message) = runner.run_phase(lite_phase.tasks, &index, Some(&statements)) {
                phase_error = Some(message);
            }
            if phase_error.is_none()
                && let Err(message) = runner.flush()
            {
                phase_error = Some(message);
            }
        }
        if phase_error.is_none() {
            let instructed_result: Result<PhasePlan, String> = plan_instructed_phase(
                database_file.as_path(),
                &index,
                pairs.as_slice(),
                false,
                "check",
            );
            match instructed_result {
                Ok(instructed_phase) => {
                    if !instructed_phase.tasks.is_empty() {
                        if let Err(message) =
                            runner.run_phase(instructed_phase.tasks, &index, Some(&statements))
                        {
                            phase_error = Some(message);
                        } else if let Err(message) = runner.flush() {
                            phase_error = Some(message);
                        }
                    }
                }
                Err(message) => {
                    phase_error = Some(message);
                }
            }
        }
        if phase_error.is_none() {
            let statement_result: Result<PhasePlan, String> = plan_statement_phase(
                database_file.as_path(),
                &index,
                &statements,
                pairs.as_slice(),
                false,
                "check",
            );
            match statement_result {
                Ok(statement_phase) => {
                    if !statement_phase.tasks.is_empty()
                        && let Err(message) =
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
        spent += totals_result?.us_dollars;
    }
    // `places_of_index` builds the report places with the same indexes as the index positions.
    let places = places_of_index(&index);
    let current = CurrentPlaces {
        root,
        never_compared_pairs: index.never_compared_pairs.clone(),
        places,
    };
    let shown = shown_pairs(
        &index,
        pairs.as_slice(),
        touched.as_slice(),
        &current,
        dismissals.as_slice(),
        database_file.as_path(),
    )?;
    write_checked(output, touched.len(), shown.len(), spent, json)?;
    write_shown_pairs(output, &index, shown.as_slice(), json)?;
    flush_summary(output, "check")?;
    return Ok(());
}
