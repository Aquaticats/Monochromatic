//! What:
//!  Declares the concurrent scenario suite and its workloads and fixtures.
//! Why:
//!  Keeping these scenario declarations in one list leaves the crate root inside the code-line budget.
//!  Every module keeps its own file in this folder and its path attribute names it.
//!
//! Unapproved and non-final:
//!  an agent round moved these declarations out of `lib.rs` to stay inside the code-line budget.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export * from "./module_list_of_the_concurrent_scenarios_and_workloads";
//! ```

/// What:
///  JavaScript text held as exact UTF-16 code units,
///  including unpaired surrogates.
/// Why:
///  Seeded labels may contain lone surrogates that Rust valid Unicode strings cannot hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JavaScriptText = readonly number[];
/// ```
#[path = "seeded_random_javascript_text.rs"]
pub mod seeded_random_javascript_text;

/// What:
///  The replayable Mulberry32 generator,
///  FNV-1a child-seed derivation and seed text parsing.
/// Why:
///  One printed seed must replay every scenario decision and match the TypeScript oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createSeededRandom, deriveSeed, parseSeed } from './seeded-random-fixture.ts';
/// ```
#[path = "seeded_random.rs"]
pub mod seeded_random;

/// What:
///  Seeded start offsets,
///  interleaved operation schedules and fault timing.
/// Why:
///  Concurrent workloads draw their schedules from the seeded source in a fixed order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { planStartOffsets, interleaveSequences, planFaultOffset } from './seeded-schedule-fixture.ts';
/// ```
#[path = "seeded_schedule.rs"]
pub mod seeded_schedule;

/// What:
///  The shared Git guest check child-home rule.
/// Why:
///  Every guest driver hands its real children the named check home paths and no session bus,
///  or keeps their inherited environment when no check home is named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { environmentAGuestDriversChildIsGiven } from './bin/the-home-a-check-gives-its-children-for-tests.ts';
/// ```
#[path = "guest_check_home.rs"]
pub mod guest_check_home;

/// What:
///  Declares the scenario service configuration records and constants.
/// Why:
///  The lifecycle and its helpers share one mode word list,
///  fault variable,
///  timing and supplied inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SERVICE_MODE_WORDS } from './service-launch-fixture.ts';
/// ```
#[path = "concurrent_service_model.rs"]
pub mod concurrent_service_model;

/// What:
///  Computes the deterministic runtime,
///  socket,
///  journal and instance paths.
/// Why:
///  The scenario service and its controls must name one worktree and one directory the way TypeScript does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { scenarioRuntimeDirectory, instanceOf } from './service-fixture.ts';
/// ```
#[path = "concurrent_service_paths.rs"]
pub mod concurrent_service_paths;

/// What:
///  Probes the service socket and classifies absent connection failures.
/// Why:
///  Launch polls listening while lifecycle controls distinguish refusal from real errors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isAbsent, listening } from './service-connection-fixture.ts';
/// ```
#[path = "concurrent_service_connection.rs"]
pub mod concurrent_service_connection;

/// What:
///  Builds the service arguments,
///  environment and shared-supervisor launch.
/// Why:
///  The lifecycle delegates the supplied wrapper,
///  Git path,
///  fault switch and stderr capture to one module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnService } from './service-launch-fixture.ts';
/// ```
#[path = "concurrent_service_launch.rs"]
pub mod concurrent_service_launch;

/// What:
///  Holds the process records,
///  log captures,
///  exit notices and lockable lifecycle state.
/// Why:
///  The service lifecycle shares these typed records between sync reads and background exit waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const current = { child, log: '', ended, disposed: false };
/// ```
#[path = "concurrent_service_state.rs"]
pub mod concurrent_service_state;

/// What:
///  Implements the scenario commit service lifecycle over the real launched helper.
/// Why:
///  Scenarios need bind,
///  stall,
///  resume,
///  kill,
///  restart,
///  ensureRunning and disposal with shared logs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startScenarioService } from './service-fixture.ts';
/// ```
#[path = "concurrent_service.rs"]
pub mod concurrent_service;

/// What:
///  Adds the stall,
///  resume,
///  kill,
///  stop and wait-for-exit methods to the scenario service.
/// Why:
///  Signals travel through pinned pidfds and waits carry the configured stop deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// service.stall(); service.resume(); await service.kill();
/// ```
#[path = "concurrent_service_signals.rs"]
pub mod concurrent_service_signals;

/// What:
///  Declares the JavaScript number rules shared by the trace parsers and the limit check.
/// Why:
///  The reference implementation reads counts and sizes through `Number` and `Number.isSafeInteger`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { jsNumber, safeIntegerFromNumber } from './commit_shape_js_number.ts';
/// ```
#[path = "commit_shape_js_number.rs"]
pub mod commit_shape_js_number;

/// What:
///  Declares the `git log --raw --numstat -z` parser.
/// Why:
///  The miner and its malformed-input controls need the pure log parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseCommitShapeLog } from './commit-shape-log-fixture.ts';
/// ```
#[path = "commit_shape_log_parser.rs"]
pub mod commit_shape_log_parser;

/// What:
///  Declares the shared trace error type.
/// Why:
///  Blob sizes and the trace reader raise one named rejection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CommitShapeTraceError } from './commit-shape-trace-fixture.ts';
/// ```
#[path = "commit_shape_trace_error.rs"]
pub mod commit_shape_trace_error;

/// What:
///  Declares blob ID collection and batch-check parsing.
/// Why:
///  The miner asks Git for every needed blob size in one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { collectBlobOids, parseBlobSizes } from './commit-shape-trace-fixture.ts';
/// ```
#[path = "commit_shape_blob_sizes.rs"]
pub mod commit_shape_blob_sizes;

/// What:
///  Declares the anonymized trace model and its one-commit-per-line writer.
/// Why:
///  The miner writes the trace format and the reader returns the same model.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { anonymizeCommitShapes, serializeCommitShapeTrace } from './commit-shape-trace-fixture.ts';
/// ```
#[path = "commit_shape_trace.rs"]
pub mod commit_shape_trace;

/// What:
///  Declares the trace reader and validator.
/// Why:
///  Formats kept in the repository are checked by both implementations on accepted and rejected inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { assertCommitShapeTrace } from './commit-shape-trace-fixture.ts';
/// ```
#[path = "commit_shape_trace_reader.rs"]
pub mod commit_shape_trace_reader;

/// What:
///  Declares the miner's option defaults and limit validation.
/// Why:
///  The CLI rejects bad `--limit` text with the captured `RangeError` message before reading Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseGeneratorOptions } from './commit-shape-trace-generator.ts';
/// ```
#[path = "commit_shape_miner_options.rs"]
pub mod commit_shape_miner_options;

/// What:
///  The observation records consumed by the pure concurrency invariant checker.
/// Why:
///  The checker reads typed content,
///  attempt,
///  auxiliary,
///  repository and violation records without touching Git or processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { RunObservation, Violation } from './invariant-model-fixture.ts';
/// ```
#[path = "commit_invariants_observation.rs"]
pub mod commit_invariants_observation;

/// What:
///  The pure invariant checker for one scenario run.
/// Why:
///  It turns a complete observation into ordered violations for the scenario verdict.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { checkInvariants, describeContent, sameContent } from './invariant-fixture.ts';
/// ```
#[path = "commit_invariants_checker.rs"]
pub mod commit_invariants_checker;

/// What:
///  The pure scenario verdict over invariant violations.
/// Why:
///  Ordinary scenarios and positive controls need separate pass decisions without starting a run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { judge } from './scenario-model-fixture-the-scenario-types.ts';
/// ```
#[path = "commit_invariants_verdict.rs"]
pub mod commit_invariants_verdict;

/// What:
///  The boundary records for committed trace changes that trace replay reads.
/// Why:
///  The commit-shape miner owns parsing and document validation;
///  replay modules consume these typed records only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CommitShape, CommitShapeTrace, ShapeChange } from './commit-shape-trace-fixture.ts';
/// ```
#[path = "trace_replay_committed_shapes.rs"]
pub mod trace_replay_committed_shapes;

/// What:
///  Deterministic synthetic text and binary content for trace replay.
/// Why:
///  Replayed files need canonical bytes and a seeded generator order matching TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as contentFixture from './content-fixture.ts';
/// ```
#[path = "trace_replay_content.rs"]
pub mod trace_replay_content;

/// What:
///  Seeded selection of replayable trace commits and trace path naming.
/// Why:
///  Replay windows are consecutive eligible commits chosen by one seeded draw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { selectTraceWindow, tracePath } from './trace-replay-fixture.ts';
/// ```
#[path = "trace_replay_window.rs"]
pub mod trace_replay_window;

/// What:
///  Pure planning of trace commits into operations and seed files.
/// Why:
///  Replay needs named paths,
///  staged additions,
///  selected commit paths and first-reference seeds in window order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { planTraceOperations } from './trace-replay-fixture.ts';
/// ```
#[path = "trace_replay_planning.rs"]
pub mod trace_replay_planning;

/// What:
///  Pure path claims and blocker decisions of trace execution.
/// Why:
///  Created paths,
///  removed paths and which claim signal to await are pure functions of planned operations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { blockerOf, createdPaths, removedPaths } from './trace-execution-fixture.ts';
/// ```
#[path = "trace_replay_execution.rs"]
pub mod trace_replay_execution;

/// What:
///  The scenario report and JSONL policy event records shared by the concurrent report formatter and event parser.
/// Why:
///  Captured fixtures and later invariant checkers read one typed field model.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioResult } from './scenario-model-fixture.ts';
/// import type { EventExtraction, PolicyEvent } from './jsonl-event-fixture.ts';
/// ```
#[path = "concurrent_report_model.rs"]
pub mod concurrent_report_model;

/// What:
///  The ledger records for worktree writes,
///  staging,
///  attempts and auxiliaries.
/// Why:
///  The ledger snapshot,
///  content digests and later invariant checks share it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptRecord, ContentState } from './ledger-fixture.ts';
/// ```
#[path = "concurrent_report_ledger_model.rs"]
pub mod concurrent_report_ledger_model;

/// What:
///  Plain-text formatting of scenario results,
///  summaries and pass verdicts.
/// Why:
///  Captured report cases pin status padding,
///  notes,
///  violations and detail lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { formatResult, summarize, runPassed } from './report-fixture.ts';
/// ```
#[path = "concurrent_report_report.rs"]
pub mod concurrent_report_report;

/// What:
///  JSONL policy event extraction and the stream and exit contract checker.
/// Why:
///  Wrapper stderr interleaves Git output with events and captured rejected inputs pin malformed lines,
///  missing fields and every violation rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkExitConsistency, extractPolicyEvents } from './jsonl-event-fixture.ts';
/// ```
#[path = "concurrent_report_jsonl_events.rs"]
pub mod concurrent_report_jsonl_events;

/// What:
///  Content digests,
///  ledger snapshots and canonical workload digests.
/// Why:
///  Captured ledger cases pin absent and present content and replay digests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { contentOf, createLedger, workloadDigest } from './ledger-fixture.ts';
/// ```
#[path = "concurrent_report_ledger.rs"]
pub mod concurrent_report_ledger;

/// What:
///  Work-record listing,
///  branch digests,
///  claims,
///  placements and branch-tip reads.
/// Why:
///  The concurrent harness observes durable after-commit work records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pushBranchSuffix, pushRecordId, workRecordPlacements } from './work-record-fixture.ts';
/// ```
#[path = "concurrent_report_work_record.rs"]
pub mod concurrent_report_work_record;

/// What:
///  Bounded waiting for push records and branch movement.
/// Why:
///  Observation returns record,
///  settled or timeout within a fixed deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitForBranchMove, waitForPushRecord } from './work-record-fixture.ts';
/// ```
#[path = "concurrent_report_work_record_wait.rs"]
pub mod concurrent_report_work_record_wait;

/// What:
///  The environment snapshot and defaults the hook and editor helper executables read.
/// Why:
///  Typed environment reads keep helper behavior testable with fixture values and an injected clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.env and process.cwd()
/// ```
#[path = "commit_helper_program_environment.rs"]
pub mod commit_helper_program_environment;

/// What:
///  Marker files and bounded release waits shared by the hook and editor helpers.
/// Why:
///  Holds and releases pin interleavings and both programs share the same polling and timeout rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // markers/token.point and its hold and release files
/// ```
#[path = "commit_helper_marker_barrier.rs"]
pub mod commit_helper_marker_barrier;

/// What:
///  Hook config names,
///  registration arguments and helper program installation.
/// Why:
///  The concurrent suite registers config hooks and installs its three executable helpers per scenario.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './hook-program-fixture.ts'
/// ```
#[path = "commit_helper_hook_program.rs"]
pub mod commit_helper_hook_program;

/// What:
///  The hook helper executable's recorded behavior.
/// Why:
///  Git runs it as a config hook and its log,
///  markers,
///  trailer and lint-staged sequence are captured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // HOOK_PROGRAM
/// ```
#[path = "commit_helper_hook_that_records_and_can_hold.rs"]
pub mod commit_helper_hook_that_records_and_can_hold;

/// What:
///  The options that make a commit open the scripted editor.
/// Why:
///  Scenarios pass `-e` and `GIT_EDITOR`,
///  optionally with the trailer flag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './editor-attempt-fixture.ts'
/// ```
#[path = "commit_helper_editor_attempt.rs"]
pub mod commit_helper_editor_attempt;

/// What:
///  The holding editor helper executable's recorded behavior.
/// Why:
///  Git runs it as `GIT_EDITOR` and it holds or times out before writing the message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // HOLDING_EDITOR_PROGRAM
/// ```
#[path = "commit_helper_editor_that_holds_until_released.rs"]
pub mod commit_helper_editor_that_holds_until_released;

/// What:
///  The scripted editor helper executable's recorded behavior.
/// Why:
///  Git runs it as `GIT_EDITOR` and it marks two points while rewriting the message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // SCRIPTED_EDITOR_PROGRAM
/// ```
#[path = "commit_helper_editor_that_marks_two_points.rs"]
pub mod commit_helper_editor_that_marks_two_points;

/// What:
///  Expectations that configured hooks are not run and warn on every commit.
/// Why:
///  The suite holds the no-external-hook contract with a canary log and warning events.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './hooks-ignored-fixture.ts'
/// ```
#[path = "commit_helper_hooks_ignored.rs"]
pub mod commit_helper_hooks_ignored;

/// What:
///  The public boundary of the concurrent suite's child-process runner and marker helpers.
/// Why:
///  Scenario modules import command records,
///  running handles,
///  run helpers,
///  active-group cleanup and marker waits from one module path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startProcess } from './process-fixture.ts';
/// ```
#[path = "concurrent_process.rs"]
pub mod concurrent_process;

/// What:
///  The scenario repository option and ready-repository records.
/// Why:
///  Setup and workloads read one typed field set with TypeScript's field names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './repository-model-fixture.ts'
/// ```
#[path = "concurrent_repository_model.rs"]
pub mod concurrent_repository_model;

/// What:
///  The exact repository command record and async runner trait.
/// Why:
///  Repository setup crosses the injected command runner boundary without shell text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './process-fixture.ts': CommandSpec and runChecked
/// ```
#[path = "concurrent_repository_command.rs"]
pub mod concurrent_repository_command;

/// What:
///  Wrapper selection parsing and ELF executable verification.
/// Why:
///  The suite must place and verify the native wrapper that shadows real Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './wrapper-selection-fixture.ts'
/// ```
#[path = "concurrent_repository_wrapper_selection.rs"]
pub mod concurrent_repository_wrapper_selection;

/// What:
///  Real Git execution and sequential configuration writers.
/// Why:
///  Fixture setup bypasses the wrapper for bootstrap and observation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './real-git-fixture.ts'
/// ```
#[path = "concurrent_repository_real_git.rs"]
pub mod concurrent_repository_real_git;

/// What:
///  Seeded remote and repository creation with signing and config hooks.
/// Why:
///  Scenario setup materialises exact seed files and requested extras.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './repository-setup-fixture.ts'
/// ```
#[path = "concurrent_repository_setup.rs"]
pub mod concurrent_repository_setup;

/// What:
///  Creation of a ready scenario repository with injectable service and helpers.
/// Why:
///  One call assembles paths,
///  environments and options for a scenario workload.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './repository-fixture.ts'
/// ```
#[path = "concurrent_repository_fixture.rs"]
pub mod concurrent_repository_fixture;

/// What:
///  The typed process boundary for the concurrent worker fixtures.
/// Why:
///  Worker starts,
///  settlement,
///  kills and checked reads go through one trait with a shared-supervisor implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './process-fixture.ts'
/// ```
#[path = "concurrent_worker_process.rs"]
pub mod concurrent_worker_process;

/// What:
///  The production process boundary built on the shared supervisor.
/// Why:
///  The worker's real starts,
///  queries and kills use the repository's process library through the typed trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process-fixture.ts implementation
/// ```
#[path = "concurrent_worker_supervised_process.rs"]
pub mod concurrent_worker_supervised_process;

/// What:
///  The typed repository metadata the concurrent worker fixtures read.
/// Why:
///  Worker code depends on the seven fields it uses instead of a sibling scenario model.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // ScenarioRepository fields used by worker-fixture.ts
/// ```
#[path = "concurrent_worker_repository.rs"]
pub mod concurrent_worker_repository;

/// What:
///  The editor options that drive a worker commit attempt.
/// Why:
///  The worker consumes the captured editor helper's arguments and environment map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './editor-attempt-fixture.ts'
/// ```
#[path = "concurrent_worker_editor_attempt.rs"]
pub mod concurrent_worker_editor_attempt;

/// What:
///  Worktree writes and reads,
///  index entry capture and attempt tokens.
/// Why:
///  The concurrent worker records worktree intent and captures selected content before launch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './worker-fixture.ts'
/// ```
#[path = "concurrent_worker_worktree.rs"]
pub mod concurrent_worker_worktree;

/// What:
///  Commit attempt launch,
///  settlement with ledger updates and auxiliary wrapper commands.
/// Why:
///  The concurrent suite records every commit attempt and auxiliary wrapper command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './worker-fixture.ts'
/// ```
#[path = "concurrent_worker_attempt_launch.rs"]
pub mod concurrent_worker_attempt_launch;

/// What:
///  Starting a foreign real-Git commit that bypasses the wrapper.
/// Why:
///  The suite injects a real-Git commit that holds the index lock through its editor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './foreign-commit-fixture.ts'
/// ```
#[path = "concurrent_worker_foreign_commit.rs"]
pub mod concurrent_worker_foreign_commit;

/// What:
///  The repository boundary and typed reads used by concurrent observation.
/// Why:
///  Observation modules depend on one typed seam instead of concrete Git and service ports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioRepository } from './repository-fixture.ts';
/// ```
#[path = "concurrent_observations_repository_reads.rs"]
pub mod concurrent_observations_repository_reads;

/// What:
///  Leftover references and entries,
///  staged index differences and amends of published history.
/// Why:
///  Run observation reports transaction state,
///  index drift and non-fast-forward history from real Git facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { findLeftovers, findStagedDifferences, findAmendedPublished } from './observation-fixture-the-observations.ts';
/// ```
#[path = "concurrent_observations_the_observations.rs"]
pub mod concurrent_observations_the_observations;

/// What:
///  Attempt contents,
///  acceptable merges,
///  later captures and settled push-record counts.
/// Why:
///  Attempt observation measures landed bytes against captured and merged content.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { acceptableContents, laterCaptureContents, settledPushRecords } from './observation-attempt-fixture-the-attempt-parts.ts';
/// ```
#[path = "concurrent_observations_attempt_fixture_the_attempt_parts.rs"]
pub mod concurrent_observations_attempt_fixture_the_attempt_parts;

/// What:
///  One attempt observation from its ledger record,
///  history and hook checks.
/// Why:
///  Each attempt's landings,
///  event contract and rejection surfacing feed the run observation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { observeAttempt } from './observation-attempt-fixture.ts';
/// ```
#[path = "concurrent_observations_attempt_fixture.rs"]
pub mod concurrent_observations_attempt_fixture;

/// What:
///  The complete observation of one scenario run.
/// Why:
///  It assembles settled work,
///  attempts,
///  auxiliaries,
///  worktree,
///  staged,
///  leftover and fsck records for the invariant checker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { observeRun } from './observation-fixture.ts';
/// ```
#[path = "concurrent_observations_observation_fixture.rs"]
pub mod concurrent_observations_observation_fixture;

/// What:
///  Typed readers for the concurrent-leftovers reference fixtures.
/// Why:
///  The captured TypeScript cases are the durable oracle for the leftover,
///  connection and barrier controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile('fixtures/concurrent-leftovers/leftover_cases.json', 'utf8'))
/// ```
#[cfg(test)]
#[path = "concurrent_leftovers_fixture.rs"]
pub mod concurrent_leftovers_fixture;

/// What:
///  Classifies leftover Git administration state into exact root identities.
/// Why:
///  The observation reports specific leftovers such as `.git/index.lock`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { classifyLeftovers } from './leftover-fixture.ts';
/// ```
#[path = "concurrent_leftovers.rs"]
pub mod concurrent_leftovers;

/// What:
///  Ages abandoned commit scratch trees and waits for their collection.
/// Why:
///  The scenario dates killed client trees past the production grace before the sweep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ageAbandonedScratchTrees, waitForScratchTreesCollected } from './leftover-fixture.ts';
/// ```
#[path = "concurrent_leftovers_scratch_age.rs"]
pub mod concurrent_leftovers_scratch_age;

/// What:
///  Observes a wrapper client's open socket while it waits for the commit service.
/// Why:
///  An open socket proves preparation ended without a program running inside the wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { holdsSocket, waitForConnection } from './client-connection-fixture.ts';
/// ```
#[path = "concurrent_leftovers_connection.rs"]
pub mod concurrent_leftovers_connection;

/// What:
///  Arms and releases hook barriers and waits for markers or settlement.
/// Why:
///  Scenarios pin interleavings with the same marker files the helpers use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { holdAt, releaseAt, reached, settleWithin } from './barrier-fixture.ts';
/// ```
#[path = "concurrent_leftovers_barrier.rs"]
pub mod concurrent_leftovers_barrier;

/// What:
///  Git version comparison and replay plumbing skip decisions.
/// Why:
///  Catalog metadata drives which scenarios run on the Git under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './git-version-fixture.ts'
/// ```
#[path = "concurrent_catalog_git_version.rs"]
pub mod concurrent_catalog_git_version;

/// What:
///  Scenario outcome predicates,
///  expectations and amend landing verdicts.
/// Why:
///  The runner and workloads accept landing,
///  conflicts,
///  bounded retries and prunes by these pure rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './scenario-outcome-fixture.ts' and './scenario-expectation-fixture.ts'
/// ```
#[path = "concurrent_catalog_scenario_outcome.rs"]
pub mod concurrent_catalog_scenario_outcome;

/// What:
///  The amend landing expectation read path over the observation read boundary.
/// Why:
///  It turns real repository reads and the existing pure verdict into one named expectation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './scenario-expectation-fixture.ts'
/// ```
#[path = "scenario_expectations.rs"]
pub mod scenario_expectations;

/// What:
///  Scenario catalog entry types,
///  context and run constants.
/// Why:
///  Metadata stays separate from workload and repository dispatch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './scenario-model-fixture-the-scenario-types.ts'
/// ```
#[path = "concurrent_catalog_scenario_types.rs"]
pub mod concurrent_catalog_scenario_types;

/// What:
///  The real concurrent scenario catalog and filter validation.
/// Why:
///  Names and metadata are committed data checked against saved reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './scenario-catalog-fixture.ts'
/// ```
#[path = "concurrent_catalog_scenario_catalog.rs"]
pub mod concurrent_catalog_scenario_catalog;

/// What:
///  The typed runtime seam and clock used by the scenario lifecycle.
/// Why:
///  Repository,
///  service and workload behavior stays behind one trait for deterministic controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // scenario runtime and clock interfaces
/// ```
#[path = "concurrent_catalog_scenario_runtime.rs"]
pub mod concurrent_catalog_scenario_runtime;

/// What:
///  Scenario result builders for success and failure report fields.
/// Why:
///  Duration rounding,
///  error results and failed attempt notes stay shared and deterministic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // scenario result builders
/// ```
#[path = "concurrent_catalog_scenario_results.rs"]
pub mod concurrent_catalog_scenario_results;

/// What:
///  The typed runtime seam and scenario lifecycle runner.
/// Why:
///  Timeout,
///  observation,
///  verdict and report fields live here while workloads stay injected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './scenario-model-fixture.ts'
/// ```
#[path = "concurrent_catalog_scenario_lifecycle.rs"]
pub mod concurrent_catalog_scenario_lifecycle;

/// What:
///  Queued-attempt expectations and start helper.
/// Why:
///  Frozen-service interleavings check which commits connected before resuming.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './scenario-queue-fixture.ts'
/// ```
#[path = "concurrent_catalog_scenario_queue.rs"]
pub mod concurrent_catalog_scenario_queue;

/// What:
///  Saved report verification against the concurrent catalog.
/// Why:
///  Missing,
///  duplicate and skip-mismatched rows are refused without workload dispatch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // saved seed report comparison
/// ```
#[path = "concurrent_catalog_report_verification.rs"]
pub mod concurrent_catalog_report_verification;

/// What:
///  The concurrent suite consumer entry and helper functions.
/// Why:
///  The executable binding supplies a concrete workload runner and reads terminal report text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './concurrent-e2e-consumer.ts'
/// ```
#[path = "concurrent_catalog_consumer.rs"]
pub mod concurrent_catalog_consumer;

/// What:
///  The real-Git read target and the minimal runner trait.
/// Why:
///  Observation runs real Git by absolute path with an isolated complete environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RealGitTarget } from './real-git-fixture.ts';
/// ```
#[path = "concurrent_git_read_target.rs"]
pub mod concurrent_git_read_target;

/// What:
///  Reads Git's mount-point and root-folder not-a-repository sentences as one statement.
/// Why:
///  Recorded fixture errors keep the form captured on one file system layout
///  while another machine prints the other form.
#[path = "git_not_a_repository_sentence.rs"]
pub mod git_not_a_repository_sentence;

/// What:
///  Read-only real-Git history,
///  tree,
///  ancestry,
///  chain and merge queries.
/// Why:
///  Observation and landed scope checks read actual commits and blob bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { changedPaths, firstParentChain, isAncestor, mergeOnto, readHistory, stateOf, treeBytes } from './git-read-fixture.ts';
/// ```
#[path = "concurrent_git_read_history.rs"]
pub mod concurrent_git_read_history;

/// What:
///  Landed commit lookup by the attempt token in a commit message.
/// Why:
///  Editor and kill scenarios ask which commit carries an attempt token.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { landedCommit } from './landed-commit-fixture.ts';
/// ```
#[path = "concurrent_git_read_landed_commit.rs"]
pub mod concurrent_git_read_landed_commit;

/// What:
///  Whether an auto-push rejection reached the person.
/// Why:
///  Observation checks the attempt stderr and later wrapped command stderr.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rejectionReachedPerson } from './push-rejection-fixture.ts';
/// ```
#[path = "concurrent_git_read_push_rejection.rs"]
pub mod concurrent_git_read_push_rejection;

/// What:
///  Show service push failure notices to one wrapped command.
/// Why:
///  A refused push notice reaches a later wrapped command's stderr.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { showPushNotices } from './push-notice-fixture.ts';
/// ```
#[path = "concurrent_git_read_push_notice.rs"]
pub mod concurrent_git_read_push_notice;

/// What:
///  Adjacent-edit content for one shared file in the subsumption scenario.
/// Why:
///  The second agent edits next to a first agent's prepared edit,
///  so its captured bytes hold both edits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { adjacentEditContent } from './subsumption-adjacent-edits-fixture.ts';
/// ```
#[path = "scenario_neighbor_edits_adjacent_edits.rs"]
pub mod scenario_neighbor_edits_adjacent_edits;

/// What:
///  Expectations of the adjacent-edit subsumption scenario.
/// Why:
///  Both edits must land,
///  each attempt must capture its intended content and the tip must hold the second agent's bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { adjacentExpectations } from './subsumption-adjacent-edits-expectations-fixture.ts';
/// ```
#[path = "scenario_neighbor_edits_adjacent_expectations.rs"]
pub mod scenario_neighbor_edits_adjacent_expectations;

/// Use the concurrent process tracker for repository setup and attach the scenario's workers and service.
/// The service,
/// process,
/// repository and worker modules define the interfaces used here.
#[path = "concurrent_live_repository.rs"]
pub mod concurrent_live_repository;

/// What:
///  Repository option defaults and deterministic seed file synthesis.
/// Why:
///  Scenario repository builders share the TypeScript helper's defaults and seed bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { seedTexts, repositoryOptions } from './scenario-helper-fixture.ts';
/// ```
#[path = "scenario_worker_plans_repository_options.rs"]
pub mod scenario_worker_plans_repository_options;

/// What:
///  Disjoint worker plans,
///  file rewrites and sequential or concurrent commit workers.
/// Why:
///  Concurrent scenario workloads start,
///  finish and run explicit-path workers through these typed helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { disjointPlans, rewritePaths, startWorkers, finishAll } from './scenario-helper-fixture.ts';
/// ```
#[path = "scenario_worker_plans_workers.rs"]
pub mod scenario_worker_plans_workers;

/// What:
///  Public entry point for the scenario helper port.
/// Why:
///  Scenario definitions import seed files,
///  repository options,
///  plans and worker helpers from one module matching the TypeScript helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { repositoryOptions, disjointPlans, runDisjointWorkers } from './scenario-helper-fixture.ts';
/// ```
#[path = "scenario_worker_plans.rs"]
pub mod scenario_worker_plans;

/// What:
///  Constants shared by the scenario preparation steps.
/// Why:
///  Setup commits disable the same hook event list and trace replay uses one change cap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ALL_HOOK_EVENTS, TRACE_MAX_CHANGES } from './scenario-setup-fixture.ts';
/// ```
#[path = "scenario_preparation_constants.rs"]
pub mod scenario_preparation_constants;

/// What:
///  Runs staging commands one after another on one queue.
/// Why:
///  Two staging commands never overlap the shared index lock,
///  and a failed command still releases the next turn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runInStagingOrder } from './staging-one-at-a-time-fixture.ts';
/// ```
#[path = "scenario_preparation_staging_queue.rs"]
pub mod scenario_preparation_staging_queue;

/// What:
///  Seeds trace replay paths with real Git before the replay window.
/// Why:
///  Scenario setup writes synthesized seed files,
///  stages them,
///  commits with hooks disabled and pushes the seed commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { seedTracePaths } from './scenario-setup-fixture.ts';
/// ```
#[path = "scenario_preparation_trace_seeding.rs"]
pub mod scenario_preparation_trace_seeding;

/// What:
///  Commits a token-free setup change with real Git for amend baselines.
/// Why:
///  Amend scenarios need a published base commit and its commit ID.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { commitAmendBase } from './scenario-setup-fixture.ts';
/// ```
#[path = "scenario_preparation_amend_base.rs"]
pub mod scenario_preparation_amend_base;

/// What:
///  Stages new bytes for a path and leaves a different tail in the worktree.
/// Why:
///  Index commit baselines need a staged blob distinct from worktree bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stagePartially } from './scenario-setup-fixture.ts';
/// ```
#[path = "scenario_preparation_partial_staging.rs"]
pub mod scenario_preparation_partial_staging;

/// What:
///  The reference namespaces,
///  pruning words and timing values of the kept-evidence fixture.
/// Why:
///  The kept-reference readers and judgement share one set of constants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './scenario-kept-reference-fixture.ts'
/// ```
#[path = "scenario_kept_evidence_constants.rs"]
pub mod scenario_kept_evidence_constants;

/// What:
///  The typed records of the kept-evidence fixture and judge.
/// Why:
///  Parsers,
///  reads and judgement exchange explicit reference and pruning shapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // types from './scenario-kept-reference-fixture.ts' and './scenario-kept-reference-judge-fixture.ts'
/// ```
#[path = "scenario_kept_evidence_types.rs"]
pub mod scenario_kept_evidence_types;

/// What:
///  Kept reference name recognition and attempt-token extraction.
/// Why:
///  Judgement accepts only numbered kept names and one allowed agent token.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './scenario-kept-reference-judge-fixture.ts'
/// ```
#[path = "scenario_kept_evidence_names_and_tokens.rs"]
pub mod scenario_kept_evidence_names_and_tokens;

/// What:
///  Reader for the pruned kept reference JSON lines log.
/// Why:
///  Pruning records are matched and rejected with the TypeScript messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // parsePrunedKeptReferences from './scenario-kept-reference-fixture.ts'
/// ```
#[path = "scenario_kept_evidence_pruned_log.rs"]
pub mod scenario_kept_evidence_pruned_log;

/// What:
///  Readers for the service's kept-reference recovery lines.
/// Why:
///  The recovered identity comes from service stderr rather than final state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // parseKeptRecoveryLog from './scenario-kept-reference-fixture.ts'
/// ```
#[path = "scenario_kept_evidence_recovery_log.rs"]
pub mod scenario_kept_evidence_recovery_log;

/// What:
///  The kept-reference judgement for service phase-kill scenarios.
/// Why:
///  Recovered commits must be kept,
///  readable,
///  carry one agent token and be pruned only with reachability support.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './scenario-kept-reference-judge-fixture.ts'
/// ```
#[path = "scenario_kept_evidence_judge.rs"]
pub mod scenario_kept_evidence_judge;

/// What:
///  Real-Git reads of kept references,
///  pruning records,
///  reachability and recovered subjects.
/// Why:
///  Scenarios read the live scenario repository through the shared runner seam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // reads from './scenario-kept-reference-fixture.ts'
/// ```
#[path = "scenario_kept_evidence_reads.rs"]
pub mod scenario_kept_evidence_reads;

/// What:
///  The bounded wait for kept references to settle after a branch reaches one.
/// Why:
///  Final kept state is read after the pruning pass has had time to act.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // settledKeptReferences from './scenario-kept-reference-fixture.ts'
/// ```
#[path = "scenario_kept_evidence_settle.rs"]
pub mod scenario_kept_evidence_settle;

/// What:
///  Independent hunk preparations for two agents editing one shared file.
/// Why:
///  The shared-file scenarios need the base lines,
///  each agent's hunk and the combined text both hunks produce.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './shared-file-hunk-fixture.ts'
/// ```
#[path = "scenario_file_hunks.rs"]
pub mod scenario_file_hunks;

/// What:
///  Expectations of the shared-file hunk scenario pair.
/// Why:
///  Far-apart hunks must both land while overlapping hunks leave the first landing and report a conflict.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './shared-file-hunk-expectations-fixture.ts'
/// ```
#[path = "scenario_file_hunks_expectations.rs"]
pub mod scenario_file_hunks_expectations;

/// What:
///  Settlement waits for after-commit work and claim recovery observation.
/// Why:
///  Scenarios wait for service work and read what a killed service held on a run's work records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { settleServiceWork } from './service-settle-fixture.ts';
/// import { claimsAtKill } from './scenario-claim-recovery-fixture.ts';
/// ```
#[path = "scenario_claim_settlement.rs"]
pub mod scenario_claim_settlement;

/// What:
///  Preparation-phase barrier that creates marker directories,
///  starts held commits and releases them.
/// Why:
///  Shared-file and adjacent-edit scenarios prepare two agents against one base before either lands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startPreparedAttempt, releasePreparedAttempt } from './prepared-commit-barrier-fixture.ts';
/// ```
#[path = "scenario_arrival_barrier_prepared_commit.rs"]
pub mod scenario_arrival_barrier_prepared_commit;

/// What:
///  Expectations that agents reached the preparation marker and captured their intended bytes.
/// Why:
///  Scenario workloads judge preparation independence and compared captures with these records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { preparedAttemptsExpectation, capturedTextExpectation } from './prepared-commit-barrier-fixture.ts';
/// ```
#[path = "scenario_arrival_barrier_expectations.rs"]
pub mod scenario_arrival_barrier_expectations;

/// What:
///  Kill of a committing agent at the instant its commit landed.
/// Why:
///  The sigkill-after-landing scenario freezes the service on a branch move and kills the still-alive agent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { killWhenLanded } from './landing-kill-fixture.ts';
/// ```
#[path = "scenario_arrival_barrier_landing_kill.rs"]
pub mod scenario_arrival_barrier_landing_kill;

/// Launch queued commits through live workers and observe their service connection.
/// Uses the catalog queue,
/// repository,
/// worker and socket observation modules.
#[path = "concurrent_live_queue.rs"]
pub mod concurrent_live_queue;

/// What:
///  The live observation reader over real Git,
///  process,
///  filesystem and notice components.
/// Why:
///  `observe_run` accepts this reader for a finished scenario repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // observation-fixture.ts repository reads
/// ```
#[path = "scenario_live_observations_reader.rs"]
pub mod scenario_live_observations_reader;

/// What:
///  Concurrent foreign-lock and hooked-repository scenario workloads.
/// Why:
///  The foreign-unproven and hooked scenarios dispatch repository options and
///  run sequencing through their Rust equivalents.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HOOKED_SCENARIOS } from './scenario-hooked-fixture.ts';
/// import { FOREIGN_UNPROVEN_SCENARIOS } from './scenario-foreign-unproven-fixture.ts';
/// ```
#[path = "workload_foreign_and_hooked.rs"]
pub mod workload_foreign_and_hooked;

/// What:
///  Repository options and workload execution for the shared-file scenario pair and adjacent-edit subsumption scenario.
/// Why:
///  The port must preserve the seeded repository bytes and the two-agent prepare,
///  release,
///  replay and expectation sequence of the TypeScript definitions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SHARED_FILE_SCENARIOS } from './scenario-shared-file-fixture.ts';
/// import { SUBSUMPTION_SCENARIOS } from './scenario-subsumption-fixture.ts';
/// ```
#[path = "workload_shared_edits.rs"]
pub mod workload_shared_edits;

/// What:
///  Repository options and workloads for the interleaved index writers and replay degradation scenarios.
/// Why:
///  Lifecycle dispatches those three TypeScript scenarios by name through one module
///  that keeps their seeded decisions,
///  actions and expectations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { INDEX_WRITER_SCENARIOS } from './scenario-index-writer-fixture.ts';
/// import { REPLAY_DEGRADATION_SCENARIOS } from './scenario-replay-degradation-fixture.ts';
/// ```
#[path = "workload_index_and_degradation.rs"]
pub mod workload_index_and_degradation;

/// What:
///  Service-death scenario definitions,
///  repository options and run entry.
/// Why:
///  Ports the phase-kill and service-kill scenario fixtures onto the shared Rust helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PHASE_KILL_SCENARIOS } from './scenario-phase-kill-fixture.ts';
/// import { SERVICE_KILL_SCENARIOS } from './scenario-service-kill-fixture.ts';
/// ```
#[path = "workload_service_death.rs"]
pub mod workload_service_death;

/// What:
///  Workspace for the editor,
///  configured hook,
///  SSH signing and checker baseline workloads.
/// Why:
///  The Rust catalog runner consumes their repository options and actual commit operations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BASELINE_EDITOR_SCENARIOS } from './scenario-baseline-editor-fixture.ts';
/// import { BASELINE_HOOK_SCENARIOS } from './scenario-baseline-hook-fixture.ts';
/// ```
#[path = "workload_editors_and_hooks.rs"]
pub mod workload_editors_and_hooks;

/// What:
///  Public entry points for the amend and branch-switch workloads.
/// Why:
///  The lifecycle dispatches these four scenario names to their repository options and actual runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BASELINE_AMEND_SCENARIOS } from './scenario-baseline-amend-fixture.ts';
/// import { AMEND_SWITCH_SCENARIOS } from './scenario-amend-switch-fixture.ts';
/// ```
#[path = "workload_amend_and_switch.rs"]
pub mod workload_amend_and_switch;

/// What:
///  The client death and lock-gc concurrent commit scenario workloads.
/// Why:
///  Five SIGKILL scenarios and two repository interference scenarios need seeded options and typed execution.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SIGKILL_SCENARIOS } from './scenario-sigkill-fixture.ts';
/// import { LOCK_GC_SCENARIOS } from './scenario-lock-gc-fixture.ts';
/// ```
#[path = "workload_client_death.rs"]
pub mod workload_client_death;

/// What:
///  The standard commit workloads for explicit paths,
///  index commits and trace replay.
/// Why:
///  The concurrent catalog runtime calls these repository option and workload entries
///  for the baseline commit and concurrent path scenario groups.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BASELINE_COMMIT_SCENARIOS } from './scenario-baseline-commit-fixture.ts';
/// import { CONCURRENT_PATH_SCENARIOS, MAX_JITTER_MS } from './scenario-concurrent-paths-fixture.ts';
/// ```
#[path = "workload_standard_commits.rs"]
pub mod workload_standard_commits;

/// Run the catalog with a real per-scenario service,
/// repository and observations.
#[path = "concurrent_live_catalog.rs"]
pub mod concurrent_live_catalog;
