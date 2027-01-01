//! What:
//!     Library behind the `duplicate-prose` command:
//!     it reads the repository settings,
//!     lists tracked Markdown files,
//!     splits them into places,
//!     prints them as JSON Lines,
//!     embeds their texts with Voyage into one SQLite file,
//!     and scores their nearest pairs with Voyage's rerankers.
//! Why:
//!     Keeping the scan and embedding in a library lets integration tests and speed tests call the same code
//!     while the binary only parses arguments and reports errors.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export { embedPlaces, listPlaces, passagesOfMarkdown, MINIMUM_PASSAGE_WORDS } from './scan.ts';
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Declare the module that takes mail addresses out of passages.
/// What:
///     `mod addresses;` links `src/addresses.rs` into this crate as a private module.
/// Why:
///     Passage extraction calls it before any other step sees a passage's text.
mod addresses;
/// Declare the module that runs the check command.
/// What:
///     `mod check;` links `src/check.rs` into this crate as a private module.
/// Why:
///     The binary calls its entry point for the `check` subcommand.
mod check;
/// Declare the module that finds touched places against a base revision.
/// What:
///     `mod check_change;` links `src/check_change.rs` into this crate as a private module.
/// Why:
///     The check command compares changed files with the merge base through it.
mod check_change;
/// Declare the module that prints the check estimate.
/// What:
///     `mod check_estimate;` links `src/check_estimate.rs` into this crate as a private module.
/// Why:
///     `check --estimate` prints its counts and costs through it without a key or write.
mod check_estimate;
/// Declare the module that formats check pairs.
/// What:
///     `mod check_output;` links `src/check_output.rs` into this crate as a private module.
/// Why:
///     Plain text and JSON lines of the check share one formatter.
mod check_output;
/// Declare the module that filters shown check pairs.
/// What:
///     `mod check_pairs;` links `src/check_pairs.rs` into this crate as a private module.
/// Why:
///     The check command applies the showing cut-off and dismissals through it.
mod check_pairs;
/// Declare the module that holds the check command's named setting.
/// What:
///     `mod check_settings;` links `src/check_settings.rs` into this crate as a private module.
/// Why:
///     The default base revision lives in one named place.
mod check_settings;
/// Declare the module that writes command summary lines.
/// What:
///     `mod command_output;` links `src/command_output.rs` into this crate as a private module.
/// Why:
///     The embed and score commands share one summary writer.
#[path = "command_output.rs"]
mod command_output;
/// Declare the module that owns the embeddings endpoint answer shape.
/// What:
///     `mod embedding_api;` links `src/embedding_api.rs` into this crate as a private module.
/// Why:
///     The embed command sends its request through this module and tests validate its answer parser.
mod embedding_api;
/// Declare the module that embeds missing place texts with Voyage.
/// What:
///     `mod embeddings;` links `src/embeddings.rs` into this crate as a private module.
/// Why:
///     The binary calls its entry point for the `embed` subcommand and tests time its per-place work.
mod embeddings;
/// Declare the module that asks `file-enforcer outputs` for generated whole-file paths.
/// What:
///     `mod generated_paths;` links `src/generated_paths.rs` into this crate as a private module.
/// Why:
///     The output-line parser is needed by the listing and tested through its own sidecar.
mod generated_paths;
/// Declare the module that runs the place scan.
/// What:
///     `mod listing;` links `src/listing.rs` as a private module.
/// Why:
///     The scan needs settings,
/// generated paths,
/// tracked files and place extraction together.
mod listing;
/// Declare the module that extracts passages from one Markdown document.
/// What:
///     `mod passages;` links `src/passages.rs` as a private module.
/// Why:
///     Both the listing and the speed tests extract passages from source text.
mod passages;
/// Declare the module that cuts one Markdown document into places.
/// What:
///     `pub mod places;` links `src/places.rs` into this crate and exports its places interface.
/// Why:
///     Step 1 of the method for places needs places from one document,
///     and no caller in the binary uses it yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './places.ts';
/// ```
pub mod places;
/// Declare the module that formats one place of a repeat list.
/// What:
///     `mod shown_place;` links `src/shown_place.rs` into this crate as a private module.
/// Why:
///     Check and report will share the two plain-text lines of a place through it.
mod shown_place;

/// Declare the module that evaluates one place pair from stored scores.
/// What:
///     `pub mod place_result;` links `src/place_result.rs` into this crate as a public module.
/// Why:
///     Report,
///     check and integration tests read a pair's result through this one function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './placeResult.ts';
/// ```
pub mod place_result;
/// Declare the module that weighs the scores of two places into one result.
/// What:
///     `pub mod place_rule;` links `src/place_rule.rs` into this crate as a public module.
/// Why:
///     Step 6 of "The method for places" needs this rule,
///     and exporting it lets later report code call the same signals and result its tests check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // export * as placeRule from './placeRule.ts';
/// ```
pub mod place_rule;
/// Declare the module that loads the three score-step tables in one pass.
/// What:
///     `mod place_scores;` links `src/place_scores.rs` into this crate as a private module.
/// Why:
///     The report evaluates every candidate pair from one loaded score table rather than one query per statement.
mod place_scores;
/// Declare the module that runs the report command.
/// What:
///     `mod report;` links `src/report.rs` as a private module.
/// Why:
///     The binary calls its entry point for the `report` subcommand.
mod report;
/// Declare the module that formats report lines.
/// What:
///     `mod report_format;` links `src/report_format.rs` as a private module.
/// Why:
///     Plain text and JSON lines share one formatting step.
mod report_format;
/// Declare the module that builds group identifiers and folder distances.
/// What:
///     `mod report_group_identity;` links `src/report_group_identity.rs` as a private module.
/// Why:
///     Identifiers and folder distances are separate from the grouping rule.
mod report_group_identity;
/// Declare the module that groups scored pairs.
/// What:
///     `mod report_grouping;` links `src/report_grouping.rs` as a private module.
/// Why:
///     Pairs sharing a place become one ordered group there.
mod report_grouping;
/// Declare the module that reads dismissed group identifiers.
/// What:
///     `mod report_ignore;` links `src/report_ignore.rs` as a private module.
/// Why:
///     A bare dismissal or unreadable file must stop the report.
mod report_ignore;
/// Declare the module that holds report records.
/// What:
///     `mod report_model;` links `src/report_model.rs` as a private module.
/// Why:
///     The report steps share these records without importing one another's work.
mod report_model;
/// Declare the module that filters report groups by file or folder paths.
/// What:
///     `mod report_paths;` links `src/report_paths.rs` as a private module.
/// Why:
///     A person working on one package wants only groups with a place in its paths.
mod report_paths;
/// Declare the module that scans current places and checks vectors.
/// What:
///     `mod report_places;` links `src/report_places.rs` as a private module.
/// Why:
///     The report covers the places as they are now.
mod report_places;
/// Declare the module that finds scored report pairs.
/// What:
///     `mod report_scores;` links `src/report_scores.rs` as a private module.
/// Why:
///     The report reads stored rerank scores and refuses incomplete scores.
mod report_scores;
/// Declare the module that holds report settings.
/// What:
///     `mod report_settings;` links `src/report_settings.rs` as a private module.
/// Why:
///     Every report number lives in one named constant.
mod report_settings;
/// Declare the module that owns the rerank endpoint contract.
/// What:
///     `mod rerank_api;` links `src/rerank_api.rs` into this crate as a private module.
/// Why:
///     The score command sends rerank requests through its client and constants.
mod rerank_api;
/// Declare the module that runs the `score` command.
/// What:
///     `mod scoring;` links `src/scoring.rs` into this crate as a private module.
/// Why:
///     The binary calls its entry point for the `score` subcommand.
mod scoring;
/// Declare the module that searches candidate place pairs.
/// What:
///     `mod scoring_candidates;` links `src/scoring_candidates.rs` into this crate as a private module.
/// Why:
///     The score and check commands search vectors for pairs through it.
mod scoring_candidates;
/// Declare the module that builds the place index and candidate pairs.
/// What:
///     `mod scoring_index;` links `src/scoring_index.rs` into this crate as a private module.
/// Why:
///     The score command loads vectors as bytes and searches nearest neighbours through it.
mod scoring_index;
/// Declare the module that plans the three steps of the method for places.
/// What:
///     `mod scoring_plan;` links `src/scoring_plan.rs` into this crate as a private module.
/// Why:
///     Estimate and real score runs share one three-step phase planner.
mod scoring_plan;
/// Declare the module that plans missing directions and rerank request tasks.
/// What:
///     `mod scoring_requests;` links `src/scoring_requests.rs` into this crate as a private module.
/// Why:
///     The score command shapes both estimate and real requests through it.
mod scoring_requests;
/// Declare the module that holds the score command's named settings.
/// What:
///     `mod scoring_settings;` links `src/scoring_settings.rs` into this crate as a private module.
/// Why:
///     Every plan number lives in one named constant.
mod scoring_settings;
/// Declare the module that holds score setup helpers.
/// What:
///     `mod scoring_setup;` links `src/scoring_setup.rs` into this crate as a private module.
/// Why:
///     Price formatting and equal-text rows live beside the score entry point.
mod scoring_setup;
/// Declare the module that prints the three-step score summary.
/// What:
///     `mod scoring_summary;` links `src/scoring_summary.rs` into this crate as a private module.
/// Why:
///     Estimate and real score runs print the same step lines.
mod scoring_summary;
/// Declare the module that runs one score worker's tasks.
/// What:
///     `mod scoring_task;` links `src/scoring_task.rs` into this crate as a private module.
/// Why:
///     The worker loop sends the requests,
///     splits refusals and sends answers to the writer.
mod scoring_task;
/// Declare the module that runs rerank workers and the batching writer.
/// What:
///     `mod scoring_workers;` links `src/scoring_workers.rs` into this crate as a private module.
/// Why:
///     The score command sends several requests at once and stores their answers in batches.
mod scoring_workers;
/// Declare the module that batches rerank answers in one writer thread.
/// What:
///     `mod scoring_writer;` links `src/scoring_writer.rs` into this crate as a private module.
/// Why:
///     The score command commits several answers in one transaction at most one second apart.
mod scoring_writer;
/// Declare the module that reads and checks the settings file.
/// What:
///     `mod settings;` links `src/settings.rs` as a private module.
/// Why:
///     The listing calls its loader,
/// matcher and pair validation.
mod settings;
/// Declare the module that holds every place's statements once in a shared index.
/// What:
///     `mod statement_index;` links `src/statement_index.rs` into this crate as a private module.
/// Why:
///     Step 5 must not copy or token-estimate one statement per pair.
mod statement_index;
/// Declare the module that plans and groups step 5 statement questions.
/// What:
///     `mod statement_plan;` links `src/statement_plan.rs` into this crate as a private module.
/// Why:
///     Score plans missing statement scores and groups one statement's documents into requests.
mod statement_plan;
/// Declare the module that cuts a place's text into statements with word counts.
/// What:
///     `pub mod statements;` links `src/statements.rs` into this crate as a public module,
///     so its `Statement` record and `statements_of_place` function are reachable before another command calls them.
/// Why:
///     Step 5 of "The method for places" will ask each statement against the other place,
///     and the worked examples must be testable now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './statements.ts';
/// ```
pub mod statements;
/// Declare the module that lists tracked paths and recognizes Markdown files.
/// What:
///     `mod tracked_files;` links `src/tracked_files.rs` as a private module.
/// Why:
///     The listing reads only paths Git reports as tracked.
mod tracked_files;
/// Declare the module that keeps vectors and request costs in SQLite.
/// What:
///     `mod vector_store;` links `src/vector_store.rs` into this crate as a private module.
/// Why:
///     The embedding command reads stored hashes and records each answer's vectors and cost through it.
mod vector_store;
/// Declare the module that owns Voyage's model,
/// price,
/// limits and HTTP client.
/// What:
///     `mod voyage_api;` links `src/voyage_api.rs` into this crate as a private module.
/// Why:
///     The embedding command needs the client and tests read the public retry constant and names.
mod voyage_api;
/// Declare the module that reads the key and endpoint for both commands.
/// What:
///     `mod voyage_connection;` links `src/voyage_connection.rs` into this crate as a private module.
/// Why:
///     Both commands share the same key and endpoint messages.
mod voyage_connection;
/// Declare the module that holds the price of each Voyage model.
/// What:
///     `mod voyage_prices;` links `src/voyage_prices.rs` into this crate as a private module.
/// Why:
///     Embedding and reranking write down their costs from one price table.
mod voyage_prices;
/// Declare the module that holds shared Voyage refusal and retry helpers.
/// What:
///     `mod voyage_refusals;` links `src/voyage_refusals.rs` into this crate as a private module.
/// Why:
///     Embedding and reranking share too-large classification and retry waits.
mod voyage_refusals;

/// Re-export the check command entry point.
/// What:
///     `pub use` exposes `check_places` from the private check module at the crate root.
/// Why:
///     The binary and integration tests can run the check without process startup.
pub use check::check_places;
/// Re-export the named check setting.
/// What:
///     The default base revision is a public constant.
/// Why:
///     Tests and callers use the named setting instead of repeating `main`.
pub use check_settings::CHECK_DEFAULT_BASE;
/// Re-export the embedding command entry point.
/// What:
///     `pub use` exposes the function from the private embeddings module at the crate root.
/// Why:
///     The binary and integration tests can run the command without process startup.
pub use embeddings::embed_places;
/// Re-export the place record for tests and library callers.
/// What:
///     `pub use` exposes an item from a private module at the crate root.
/// Why:
///     The binary and integration tests print the listed places by name.
pub use listing::list_places;
/// Re-export the named minimum word count.
/// What:
///     `pub use` makes the threshold constant part of the public API.
/// Why:
///     Tests and future comparison steps should use the one named setting instead of repeating 12.
pub use passages::MINIMUM_PASSAGE_WORDS;
/// Re-export the passage extractor and its record.
/// What:
///     `pub use` marks both items as public at the crate root.
/// Why:
///     Callers can extract passages from text without touching the file system.
pub use passages::{
    Passage,
    passages_of_markdown,
};
/// Re-export the pair evaluation entry point and its records.
/// What:
///     `evaluate_place_pair` reads a pair's stored scores into its result,
///     and `PlacePairAnswer` tells missing,
///     equal and scored pairs apart.
/// Why:
///     Report,
///     check and integration tests evaluate pairs through one function.
pub use place_result::{
    PlacePairAnswer,
    PlacePairEvaluation,
    StatementHit,
    evaluate_stored_place_pair,
};
/// Re-export the place rule cut-off and people-score setting.
/// What:
///     `PLACE_RULE_SHOW_CUTOFF` holds both the result cut-off and the score it stands for,
///     and `PlaceRuleShowCutoff` is its record type.
/// Why:
///     Report and check will compare against the same named setting.
pub use place_rule::{
    PLACE_RULE_FIRST_PASS_LITE_AT_LEAST,
    PLACE_RULE_SECOND_PASS_AT_LEAST,
    PLACE_RULE_SHOW_CUTOFF,
    PlaceRuleShowCutoff,
    people_score_from_result,
};
/// Re-export the report command entry point.
/// What:
///     `pub use` exposes `report_places` from the private report module at the crate root.
/// Why:
///     The binary and integration tests can run the report without process startup.
pub use report::{
    DEFAULT_REPORT_FROM,
    report_places,
};
/// Re-export the named report settings.
/// What:
///     The folder bonus,
///     readable text length,
///     identifier width and ignore file name are public constants.
/// Why:
///     Tests and callers use the named settings instead of repeating the plan's numbers.
pub use report_settings::{
    DEFAULT_REPORT_LIMIT,
    FOLDER_DISTANCE_BONUS,
    GROUP_ID_HEX_DIGITS,
    IGNORE_FILE_NAME,
    REPORT_PASSAGE_TEXT_CHARS,
};
/// Re-export the rerank constants that tests and callers name directly.
/// What:
///     The two models,
///     the instruction,
///     the rerank endpoint variable and URL,
///     and both request limits are public constants.
/// Why:
///     Integration tests derive their expected request bodies and keys from these names.
pub use rerank_api::{
    MAX_RERANK_DOCUMENTS_PER_REQUEST,
    MAX_RERANK_QUERY_TOKENS,
    MAX_RERANK_TOKENS_PER_REQUEST,
    RERANK_INSTRUCTED_MODEL,
    RERANK_INSTRUCTION_ONCE,
    RERANK_INSTRUCTION_SAYS,
    RERANK_LITE_MODEL,
    VOYAGE_RERANK_ENDPOINT_ENV,
    VOYAGE_RERANK_URL,
};
/// Re-export the scoring command entry point.
/// What:
///     `pub use` exposes `score_places` from the private scoring module at the crate root.
/// Why:
///     The binary and integration tests can run the command without process startup.
pub use scoring::score_places;
/// Re-export the score command's named settings.
/// What:
///     The neighbour count,
///     thread default,
///     request default,
///     second-model threshold,
///     equal-text score and batch wait are public constants.
/// Why:
///     Tests and callers use the named settings instead of repeating the plan's numbers.
pub use scoring_settings::{
    DEFAULT_REQUESTS_AT_ONCE,
    DEFAULT_SEARCH_THREADS,
    IDENTICAL_TEXT_SCORE,
    MINIMUM_CANDIDATE_SIMILARITY,
    NEAREST_NEIGHBOURS_PER_PLACE,
    SCORE_COMMIT_BATCH_WAIT,
};
/// Re-export the rerank score store module at the crate root for the scoring modules.
/// What:
///     `pub(crate) use` lets sibling modules name `crate::rerank_store`;
///     its sibling `embedding_store` holds the embedding row methods.
/// Why:
///     The score planning and worker modules share the stored-score row types.
pub(crate) use vector_store::rerank_store;
/// Re-export the database names and schema version that tests and callers name directly.
/// What:
///     The hidden folder name,
/// database file name and schema version are public constants.
/// Why:
///     Integration tests create a newer database and inspect the file without repeating both strings.
pub use vector_store::{
    DATABASE_DIRECTORY,
    DATABASE_FILE_NAME,
    SCHEMA_VERSION,
};
/// Re-export the Voyage constants that tests and callers name directly.
/// What:
///     The API key variable,
/// endpoint override variable,
/// first retry wait,
/// most attempts,
/// model name and vector width are public constants.
/// Why:
///     Integration tests use the exact variable names and wait value rather than repeating literals.
pub use voyage_api::{
    VOYAGE_API_KEY_ENV,
    VOYAGE_ENDPOINT_ENV,
    VOYAGE_FIRST_RETRY_WAIT,
    VOYAGE_MAX_ATTEMPTS,
    VOYAGE_MODEL,
    VOYAGE_VECTOR_WIDTH,
    price_for,
};

/// Declare the speed test of the report's grouping.
/// What:
///     `mod report_speed_tests;` compiles `src/report_speed_tests.rs` only in tests on Unix,
///     where the helper's processor clock exists.
/// Why:
///     The report groups every pair of the repository at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // report-speed.unit.test.ts
/// ```
#[cfg(all(test, unix))]
mod report_speed_tests;

/// Declare the speed test of the per-place embedding preparation.
/// What:
///     `mod embeddings_speed_tests;` compiles `src/embeddings_speed_tests.rs` only in tests on Unix,
///     where the helper's processor clock exists.
/// Why:
///     Every crate this repository builds has an automatic test of how fast its work is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // embeddings-speed.unit.test.ts
/// ```
#[cfg(all(test, unix))]
#[path = "embeddings_speed_tests.rs"]
mod embeddings_speed_tests;
/// Declare the speed test of passage extraction.
/// What:
///     `mod passages_speed_tests;` compiles `src/passages_speed_tests.rs` only in tests on Unix,
///     where the helper's processor clock exists.
/// Why:
///     Every crate this repository builds has an automatic test of how fast its work is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // passages-speed.unit.test.ts
/// ```
#[cfg(all(test, unix))]
#[path = "passages_speed_tests.rs"]
mod passages_speed_tests;
/// Declare the speed test of place extraction.
/// What:
///     `mod places_speed_tests;` compiles `src/places_speed_tests.rs` only in tests on Unix,
///     where the helper's processor clock exists.
/// Why:
///     Every crate this repository builds has an automatic test of how fast its work is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // places-speed.unit.test.ts
/// ```
#[cfg(all(test, unix))]
#[path = "places_speed_tests.rs"]
mod places_speed_tests;
/// Declare the speed test of grouping rerank directions into requests.
/// What:
///     `mod scoring_speed_tests;` compiles `src/scoring_speed_tests.rs` only in tests on Unix,
///     where the helper's processor clock exists.
/// Why:
///     Every crate this repository builds has an automatic test of how fast its work is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // scoring-speed.unit.test.ts
/// ```
#[cfg(all(test, unix))]
#[path = "scoring_speed_tests.rs"]
mod scoring_speed_tests;
/// Declare the speed test of planning the statement step.
/// What:
///     `mod scoring_statement_speed_tests;` compiles `src/scoring_statement_speed_tests.rs` only in tests on Unix,
///     where the helper's processor clock exists.
/// Why:
///     Every crate this repository builds has an automatic test of how fast its work is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // scoring-statement-speed.unit.test.ts
/// ```
#[cfg(all(test, unix))]
#[path = "scoring_statement_speed_tests.rs"]
mod scoring_statement_speed_tests;
/// Declare the speed test of cutting a place into statements.
/// What:
///     `mod statements_speed_tests;` compiles `src/statements_speed_tests.rs` only in tests on Unix,
///     where the helper's processor clock exists.
/// Why:
///     Every crate this repository builds has an automatic test of how fast its work is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // statements-speed.unit.test.ts
/// ```
#[cfg(all(test, unix))]
#[path = "statements_speed_tests.rs"]
mod statements_speed_tests;
