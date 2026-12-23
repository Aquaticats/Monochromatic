//! Git wrapper end-to-end tests.
//!
//! Replays a fixed concurrent schedule and verifies child effects against the wrapper's command definitions.
//! See the accepted comparison and removal protocol in `doc/planning/git-policy-cli-typescript-to-rust.md`.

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
pub mod seeded_random_javascript_text;
/// What:
///  JavaScript number spelling and whitespace trimming for seed validation and parsing.
/// Why:
///  Captured error messages and seed text follow ECMAScript number and trim rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // String(value); text.trim();
/// ```
pub(crate) mod seeded_random_number_text;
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
pub mod commit_invariants_verdict;

/// What:
///  JavaScript array slice endpoint rules shared by the trace replay planners.
/// Why:
///  Content editing and window selection both follow `Array.prototype.slice` clamping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Array.prototype.slice(start, end)
/// ```
pub(crate) mod trace_replay_array_slice;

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
pub mod trace_replay_execution;

/// What:
///  Test-only reading of the committed trace-schedule reference corpus.
/// Why:
///  Fixture-driven tests share one parser for captures,
///  typed boundary records and expected windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test fixture JSON readers
/// ```
#[cfg(test)]
pub(crate) mod trace_replay_fixture_reading;

/// What:
///  Test-only parsing of fixture trace shapes and planned operations.
/// Why:
///  Captured trace rows become the typed boundary and plan records tests compare against.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test fixture record JSON readers
/// ```
#[cfg(test)]
pub(crate) mod trace_replay_fixture_records;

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
pub mod concurrent_process;

/// What:
///  The command record and failure text shared by the concurrent process runner.
/// Why:
///  The public boundary re-exports these types and internal modules build commands from them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommandSpec = Readonly<{ command: string; args: readonly string[]; cwd: string; env: NodeJS.ProcessEnv; input?: string }>;
/// ```
pub(crate) mod concurrent_process_command;

/// What:
///  The process-wide registry of unsettled process groups and the group kill helper.
/// Why:
///  `killActiveGroups` stops every group the suite started when a scenario times out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const activeGroups = new Set<() => void>();
/// ```
pub(crate) mod concurrent_process_active_groups;

/// What:
///  The captured child result and the one-shot settlement state shared by waiters.
/// Why:
///  `outcome()` and marker waits read the same settlement result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = (async function settle() { ... })();
/// ```
pub(crate) mod concurrent_process_settlement;

/// What:
///  The starting function,
///  running handle and settlement capture of the concurrent process runner.
/// Why:
///  It starts one command through the shared supervisor in its own process group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// startProcess(spec);
/// ```
pub(crate) mod concurrent_process_start;

/// What:
///  The run helpers over the concurrent process runner.
/// Why:
///  `runProcess`,
///  `runChecked` and `runBytes` share one captured result and error message shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runChecked(spec); runBytes(spec); runProcess(spec);
/// ```
pub(crate) mod concurrent_process_commands;

/// What:
///  The marker file and optional text helpers for scenario waits.
/// Why:
///  Hook barriers wait for markers and logs that may not exist yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// waitForMarker({ path, timeoutMs, isSettled });
/// ```
pub(crate) mod concurrent_process_markers;

/// What:
///  The scenario repository option and ready-repository records.
/// Why:
///  Setup and workloads read one typed field set with TypeScript's field names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './repository-model-fixture.ts'
/// ```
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
pub mod concurrent_worker_foreign_commit;

/// What:
///  Shared fixture reading and recording stand-ins for the concurrent worker tests.
/// Why:
///  The launch,
///  foreign commit and worktree sidecar tests read the same captured references.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test-only fixture helpers
/// ```
#[cfg(test)]
pub(crate) mod concurrent_worker_test_support;

/// What:
///  The recording process stand-in for the concurrent worker launch tests.
/// Why:
///  Captured launch cases need deterministic exits,
///  held starts and refusal without a wrapper service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // recording process stand-in
/// ```
#[cfg(test)]
pub(crate) mod concurrent_worker_recording_process;

/// What:
///  Construction of the recording process stand-in from one captured case.
/// Why:
///  Launch and foreign tests parse fixture head answers and responses in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // recording stand-in configured from a captured case
/// ```
#[cfg(test)]
pub(crate) mod concurrent_worker_recording_input;

/// What:
///  Replay of captured foreign commit cases against the recording stand-in.
/// Why:
///  The foreign commit test checks arguments,
///  environments and ledger records from one shared assertion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // foreign commit fixture assertions
/// ```
#[cfg(test)]
pub(crate) mod concurrent_worker_foreign_replay;

/// What:
///  The repository boundary and typed reads used by concurrent observation.
/// Why:
///  Observation modules depend on one typed seam instead of concrete Git and service ports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioRepository } from './repository-fixture.ts';
/// ```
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
pub mod concurrent_observations_observation_fixture;

/// What:
///  Test-only typed loading of the concurrent observation fixture corpus.
/// Why:
///  Observation controls share one parser for captured reads,
///  inputs and expected values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync('fixtures/concurrent-observations/observation_cases.json', 'utf8'))
/// ```
#[cfg(test)]
pub(crate) mod concurrent_observations_fixture_cases;

/// What:
///  Test-only replay of sibling leftover classification and push-rejection checks.
/// Why:
///  The read trait supplies those sibling checks to the observation fixture controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { classifyLeftovers } from './leftover-fixture.ts';
/// ```
#[cfg(test)]
pub(crate) mod concurrent_observations_fixture_pure_reads;

/// What:
///  Test-only replay of the observation read trait over captured fixture reads.
/// Why:
///  Observation logic runs against the durable TypeScript corpus without starting Git or services.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new FixtureReads(case.reads)
/// ```
#[cfg(test)]
pub(crate) mod concurrent_observations_fixture_reads;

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
pub mod concurrent_git_read_target;

/// What:
///  Reads Git's mount-point and root-folder not-a-repository sentences as one statement.
/// Why:
///  Recorded fixture errors keep the form captured on one file system layout
///  while another machine prints the other form.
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
pub mod scenario_neighbor_edits_adjacent_expectations;

/// What:
///  Test-only materialization of the captured Git read repository recipe.
/// Why:
///  Real Git read cases run against one deterministic disposable repository with symbolic commit names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // fixture recipe builder for fixtures/concurrent-git-read/git-read-cases.json
/// ```
#[cfg(test)]
pub(crate) mod concurrent_git_read_test_repository;

/// What:
///  Test-only repository recipe materialization for the captured Git read fixtures.
/// Why:
///  The materializer builds the captured history and environment through the shared watched runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // fixture recipe builder for fixtures/concurrent-git-read/git-read-cases.json
/// ```
#[cfg(test)]
pub(crate) mod concurrent_git_read_test_repository_recipe;

/// Use the concurrent process tracker for repository setup and attach the scenario's workers and service.
/// The service,
/// process,
/// repository and worker modules define the interfaces used here.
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
pub mod scenario_kept_evidence_settle;

/// What:
///  Test-only recipe execution for the kept-evidence Git fixture.
/// Why:
///  The committed recipe data rebuilds the disposable history and refs shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // fixture recipe builder for fixtures/scenario-kept-evidence/git_cases.json
/// ```
#[cfg(test)]
pub(crate) mod scenario_kept_evidence_git_recipe;

/// What:
///  Test-only materialization of the kept-evidence Git fixture recipe.
/// Why:
///  Git read cases run against one disposable repository with symbolic commit names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // fixture recipe builder for fixtures/scenario-kept-evidence/git_cases.json
/// ```
#[cfg(test)]
pub(crate) mod scenario_kept_evidence_git_fixture;

/// What:
///  Test-only command and normalization methods for the kept-evidence fixture.
/// Why:
///  Tests resolve commit tokens and normalize commit IDs and fixture paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // fixture handle methods for fixtures/scenario-kept-evidence/git_cases.json
/// ```
#[cfg(test)]
pub(crate) mod scenario_kept_evidence_git_normalize;

/// What:
///  Captured pure-case controls for the kept-evidence modules.
/// Why:
///  The TypeScript oracle pins names,
///  tokens,
///  parsers and judgement outputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // pure cases from fixtures/scenario-kept-evidence/pure_cases.json
/// ```
#[cfg(test)]
mod scenario_kept_evidence_pure_tests;

/// What:
///  Captured real-Git controls for the kept-evidence reads and settle wait.
/// Why:
///  The TypeScript oracle pins reference reads,
///  parsing and state transitions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // git cases from fixtures/scenario-kept-evidence/git_cases.json
/// ```
#[cfg(test)]
mod scenario_kept_evidence_git_tests;

/// What:
///  Rust source declaration guards for the kept-evidence constants.
/// Why:
///  The wrapper's Rust names and keep-line markers must match the fixture constants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // source readers from './scenario-phase-kill-fixture.unit.test.ts'
/// ```
#[cfg(test)]
mod scenario_kept_evidence_source_guard_tests;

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
pub mod scenario_file_hunks_expectations;

/// What:
///  Test-only fixture readers and recording barrier stand-in for the shared-file hunk tests.
/// Why:
///  Both hunk and expectation tests read the captured TypeScript corpus through the same typed records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test-only fixture helpers for fixtures/scenario-file-hunks
/// ```
#[cfg(test)]
pub(crate) mod scenario_file_hunks_test_support;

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
pub mod scenario_arrival_barrier_landing_kill;

/// What:
///  Test-only typed readers for the scenario arrival barrier reference fixtures.
/// Why:
///  Prepared barrier and landing kill tests compare typed records against the captured TypeScript corpus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile('fixtures/scenario-arrival-barrier/prepared_commit_barrier_cases.json', 'utf8'))
/// ```
#[cfg(test)]
pub(crate) mod scenario_arrival_barrier_reference_fixtures;

/// Launch queued commits through live workers and observe their service connection.
/// Uses the catalog queue,
/// repository,
/// worker and socket observation modules.
pub mod concurrent_live_queue;

/// What:
///  Conversions and filesystem helpers around the existing observation read ports.
/// Why:
///  The live reader keeps its trait methods short while reusing existing Git,
///  process and notice components.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // helper functions shared by the live observation reader
/// ```
pub(crate) mod scenario_live_observations_conversions;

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
pub mod scenario_live_observations_reader;

/// What:
///  Test-only typed records for the committed live observation reader fixture.
/// Why:
///  Tests load every captured case through named records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync('live_reader_cases.json', 'utf8'))
/// ```
#[cfg(test)]
pub(crate) mod scenario_live_observations_fixture_cases;

/// What:
///  Test-only fixture loading and disposable repository setup for the live reader controls.
/// Why:
///  The reader tests share one deterministic repository and normalization helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // materialize the captured repository recipe
/// ```
#[cfg(test)]
pub(crate) mod scenario_live_observations_fixture;

/// What:
///  Test-only replay of every captured read case against the live reader.
/// Why:
///  The fixture suite compares real Git,
///  process and filesystem evidence with the TypeScript oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of cases.treeBytes) { ... }
/// ```
#[cfg(test)]
pub(crate) mod scenario_live_observations_reader_read_steps;

/// What:
///  Test-only replay of the command,
///  worktree,
///  common-entry and pure decision cases.
/// Why:
///  The fixture suite compares process outcomes and filesystem reads with the TypeScript oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runProcess({ command, args, cwd, env });
/// ```
#[cfg(test)]
pub(crate) mod scenario_live_observations_reader_command_steps;

/// What:
///  Test-only replay of the notice,
///  leftover rejection and complete run observation cases.
/// Why:
///  These cases prove useful evidence and rejection through the live reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await observeRun({ repository, ledger, checks, expectations: [] });
/// ```
#[cfg(test)]
pub(crate) mod scenario_live_observations_reader_observation_steps;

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
pub mod workload_shared_edits;

/// What:
///  Test-only typed readers for the committed shared-file workload corpus and current-service reports.
/// Why:
///  The workload controls compare repository options,
///  seeded decisions,
///  expectations,
///  observations and rejections against the durable TypeScript oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile('fixtures/workload-shared-edits/workload_shared_edits_cases.json', 'utf8'))
/// ```
#[cfg(test)]
pub(crate) mod workload_shared_edits_reference_fixtures;

/// What:
///  Test-only recording process and service stand-ins for the shared-file workload flow controls.
/// Why:
///  The flow tests need marker writing,
///  configured exits and restart ordering without a live wrapper service or host Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // recording worker process and server stand-ins
/// ```
#[cfg(test)]
pub(crate) mod workload_shared_edits_recording_standins;

/// What:
///  Test-only repository construction and option conversion for the shared-file workload controls.
/// Why:
///  Fixture-driven flow tests share one disposable repository builder and synthetic attempt builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test-only workflow helpers
/// ```
#[cfg(test)]
pub(crate) mod workload_shared_edits_test_support;

/// What:
///  Repository options and workloads for the interleaved index writers and
///  replay degradation scenarios.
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
pub mod workload_index_and_degradation;

/// What:
///  Test-only typed readers for the workload index and replay degradation fixture.
/// Why:
///  The controls compare repository options,
///  ledger snapshots,
///  invocations and rejections through named records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile('fixtures/workload-index-and-degradation/workload-index-and-degradation.json', 'utf8'))
/// ```
#[cfg(test)]
pub(crate) mod workload_index_and_degradation_reference_fixtures;

/// What:
///  Test-only recording process stand-in for the workload index and replay degradation cases.
/// Why:
///  The captured cases run without Git or a wrapper service through one typed process boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // inert stand-in programs that answer from a mode file and log each invocation
/// ```
#[cfg(test)]
pub(crate) mod workload_index_and_degradation_recording_process;

/// What:
///  The typed service boundary and workload dispatch for service-death scenarios.
/// Why:
///  Production delegates to the live service while controls use an isolated stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // service methods called from the scenario workloads
/// ```
pub(crate) mod workload_service_death_operations;

/// What:
///  The phase-kill workload and its recovery commit helper.
/// Why:
///  Arms a service fault,
///  commits with two agents,
///  restarts and judges the kept references.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { recoverAndCommit } from './scenario-phase-kill-fixture.ts';
/// ```
pub(crate) mod workload_service_death_phase_kill;

/// What:
///  The external service-kill workloads.
/// Why:
///  Runs the seeded offset kill and the claimed after-commit work kills.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // killServiceAtOffset and killServiceDuringWork
/// ```
pub(crate) mod workload_service_death_service_kill;

/// What:
///  Test-only readers and normalizers for the service-death workload fixtures.
/// Why:
///  Captured options,
///  workloads and rejections are compared through typed fixture records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync('fixtures/workload-service-death/repository_options.json', 'utf8'))
/// ```
#[cfg(test)]
pub(crate) mod workload_service_death_fixture;

/// What:
///  Shared state and disposable repository setup for service-death controls.
/// Why:
///  Workload controls replay captured decisions without a live wrapper or service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const world = { events: [], log: '', invocations: [], config };
/// ```
#[cfg(test)]
pub(crate) mod workload_service_death_fake_world;

/// What:
///  The recording process stand-in and queue launcher for service-death controls.
/// Why:
///  Captured launches and held queued commits run without real wrapper processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const process = recordingProcess();
/// ```
#[cfg(test)]
pub(crate) mod workload_service_death_fake_process;

/// What:
///  The recording service and real-Git stand-ins for service-death controls.
/// Why:
///  Captured service calls and kept-reference answers run without a live service or Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const service = recordingService(); const runner = recordingRealGit();
/// ```
#[cfg(test)]
pub(crate) mod workload_service_death_fake_adapters;

/// What:
///  Captured service-death repository options and metadata controls.
/// Why:
///  Pins the per-scenario generator forks,
///  seed bytes,
///  constants and unknown-name refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(repositoryOptions(random)).toEqual(captured.options)
/// ```
#[cfg(test)]
mod workload_service_death_options_tests;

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
pub mod workload_service_death;

/// What:
///  Captured accepted service-death workload controls.
/// Why:
///  Pins expectations,
///  ledgers,
///  digests and live report rows against the TypeScript oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await scenario.run(context)).toEqual(captured.ok)
/// ```
#[cfg(test)]
mod workload_service_death_cases_tests;

/// What:
///  Rejected service-death workload and queue controls.
/// Why:
///  Pins the captured negative paths and extra typed boundary refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await expect(run()).rejects.toThrow(captured.error.message)
/// ```
#[cfg(test)]
mod workload_service_death_rejection_tests;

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
pub mod workload_editors_and_hooks;

/// What:
///  Repository options for the amend and branch-switch scenarios.
/// Why:
///  Seed files and repository overrides are derived from each scenario's seeded fork.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { repositoryOptions, seedTexts } from './scenario-helper-fixture.ts';
/// ```
pub(crate) mod workload_amend_and_switch_repository_options;

/// What:
///  Adapts the injected process boundary to the repository command runner trait.
/// Why:
///  Existing real-Git setup and observation helpers issue commands through that trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runner = { run: (command) => process.start(command).then((r) => r.outcome) };
/// ```
pub(crate) mod workload_amend_and_switch_runner;

/// What:
///  The baseline amend and partially staged index workloads.
/// Why:
///  These two definitions rewrite history or commit an index entry without a landing race.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { amend, lintStaged } from './scenario-baseline-amend-fixture.ts';
/// ```
pub(crate) mod workload_amend_and_switch_baseline;

/// What:
///  The amend-during-commits workload with explicit-path bystanders.
/// Why:
///  One amend races three concurrent bystander commits on disjoint files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const amendDuringCommits = AMEND_SWITCH_SCENARIOS[0];
/// ```
pub(crate) mod workload_amend_and_switch_amend_during_commits;

/// What:
///  The branch-switch-during-commit workload.
/// Why:
///  A held commit must not land on the branch switched to while its editor is open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const branchSwitch = AMEND_SWITCH_SCENARIOS[1];
/// ```
pub(crate) mod workload_amend_and_switch_branch_switch;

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
pub mod workload_standard_commits;

/// Select repository setup and execution together for the live catalog.
mod concurrent_live_workloads;

/// Run the catalog with a real per-scenario service,
/// repository and observations.
pub mod concurrent_live_catalog;

/// What:
///  The fixed names,
///  paths,
///  bounds and marker lines of the managed-Git-lock guest driver.
/// Why:
///  Its steps and scripts share one set of words and paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CRATE_DIR, EXPECTED_MARKERS } from './managed-git-lock-guest.ts';
/// ```
pub mod check_guest_git_lock_constants;

/// What:
///  The three guest shell scripts the managed-Git-lock driver sends.
/// Why:
///  The captured reference corpus compares each script byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pool = ['set -eu', ...].join('\n');
/// ```
pub mod check_guest_git_lock_scripts;

/// What:
///  The line sink the managed-Git-lock driver writes progress and refusals to.
/// Why:
///  The binary prints as lines happen while tests collect the same lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(line); console.error(line);
/// ```
pub mod check_guest_git_lock_output;

/// What:
///  The pool,
///  arm,
///  recipe and whole-run steps of the managed-Git-lock guest driver.
/// Why:
///  Each step uses the shared guest execution and backend operations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await guest({ chosen, script, log, timeoutMilliseconds });
/// ```
pub mod check_guest_git_lock_steps;

/// What:
///  The managed-Git-lock driver's command line,
///  defaults,
///  log folder and step dispatch.
/// Why:
///  The runnable binary and its caller tests share this tested entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = guestDriverOptions({ argv, defaultName, defaultLogDir });
/// ```
pub mod check_guest_git_lock_cli;

/// What:
///  The settling-command guest driver's scripts,
///  bounds,
///  log names and evidence markers.
/// Why:
///  The TypeScript driver builds and judges its guest scripts from fixed text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './check_guest_settling_scripts.ts'
/// ```
pub mod check_guest_settling_scripts;

/// What:
///  The environment values the settling-command guest driver reads.
/// Why:
///  Tests pass a disposable case environment without changing process state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './check_guest_settling_environment.ts'
/// ```
pub mod check_guest_settling_environment;

/// What:
///  The backend words and guest hostname of one settling-command run.
/// Why:
///  The virtual provider's record decides its guest hostname.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './check_guest_settling_backend.ts'
/// ```
pub mod check_guest_settling_backend;

/// What:
///  The command line,
///  defaults and step words of the settling-command driver.
/// Why:
///  The Rust CLI parses flags with clap and reuses the shared guest options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './check_guest_settling_command.ts'
/// ```
pub mod check_guest_settling_command;

/// What:
///  The settling-command driver's run step.
/// Why:
///  The push,
///  build,
///  arm,
///  pull and marker checks compose the shared guest helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './check_guest_settling_run.ts'
/// ```
pub mod check_guest_settling_run;

/// What:
///  The settling-command driver's whole-run step set.
/// Why:
///  The shared lifecycle owns create,
///  prepare,
///  work and destroy order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './check_guest_settling_lifecycle.ts'
/// ```
pub mod check_guest_settling_lifecycle;

/// What:
///  The reusable entry point of the settling-command guest driver.
/// Why:
///  The binary and fixture tests share one backend resolution and dispatch path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './check_guest_settling_entry.ts'
/// ```
pub mod check_guest_settling_entry;

/// What:
///  The guest cancel-and-settle driver's constants,
///  paths and script text.
/// Why:
///  Scripts and defaults stay pure so captured cases can compare them exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as scripts from './cancel-and-settle-commands-guest.ts';
/// ```
mod check_guest_cancel_and_settle_scripts;

/// What:
///  The guest cancel-and-settle driver's option,
///  environment and backend resolution.
/// Why:
///  The shared guest option modules own parsing while this binding injects defaults and environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { options } from './mvm-guest-options.ts';
/// ```
mod check_guest_cancel_and_settle_options;

/// What:
///  The guest recipe binding for create,
///  prepare and destroy.
/// Why:
///  The shared recipe argument builder takes an injected path for disposable fixtures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGuestRecipeStep } from './mvm-guest-recipe-step.ts';
/// ```
mod check_guest_cancel_and_settle_recipe;

/// What:
///  The detached build and arm run step of the guest cancel-and-settle driver.
/// Why:
///  Shared detached script,
///  pull,
///  completion and arm log helpers own every command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await run({ chosen });
/// ```
mod check_guest_cancel_and_settle_run;

/// What:
///  Validation,
///  dispatch and whole-run lifecycle of the guest cancel-and-settle driver.
/// Why:
///  The TypeScript driver checks the step before creating its log folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await step(options);
/// ```
mod check_guest_cancel_and_settle_steps;

/// What:
///  The reusable guest cancel-and-settle driver module.
/// Why:
///  The CLI entry point and the captured reference tests share one implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { run } from './cancel-and-settle-commands-guest.ts';
/// ```
pub mod check_guest_cancel_and_settle;

/// What:
///  The deferred-origin guest driver's fixed guest scripts and required arm markers.
/// Why:
///  The build and arm scripts are one shared text the driver and its controls compare.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const build = [...].join('\n');
/// const arm = [...EXPECTED_MARKERS.map(marker => `grep ... ${shellQuote(marker)}`)].join('\n');
/// ```
pub mod check_guest_deferred_origin_script_text;

/// What:
///  The process environment facts and provider-aware guest script execution.
/// Why:
///  A virtual-provider guest's hostname comes from its concrete provider record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = executionBackendWordsWithProvider(backend, recordedProviderOf({ name }));
/// await guest({ chosen, script, log, timeoutMilliseconds });
/// ```
pub mod check_guest_deferred_origin_environment;

/// What:
///  The snapshot,
///  push,
///  build,
///  arm,
///  pull and marker-check steps of the driver.
/// Why:
///  The guest evidence must be produced and judged in the TypeScript driver's order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function run(chosen) { /* snapshot, push, guest build, guest arm, pull, verify */ }
/// ```
pub mod check_guest_deferred_origin_run;

/// What:
///  The clap command line of the deferred-origin guest driver.
/// Why:
///  Flags parse with clap while `--backend` keeps the shared resolver's refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = guestDriverOptions({ argv, defaultName, defaultLogDir });
/// ```
pub mod check_guest_deferred_origin_command;

/// What:
///  The reusable deferred-origin guest driver and its default paths.
/// Why:
///  The executable and the fixture controls exercise one validation and step order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = guestDriverOptions({ argv, defaultName: 'deferred-origin-check', defaultLogDir });
/// await mkdir(chosen.logDir, { recursive: true, mode: FOLDER_MODE });
/// await steps[chosen.step](chosen);
/// ```
pub mod check_guest_deferred_origin;

/// Fixed words,
/// time bounds,
/// claim markers and guest scripts of the Sanoid schedule guest driver.
/// Why:
/// The port keeps every TypeScript printed text and script in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from e2e/sanoid-coverage-guest.ts
/// ```
pub mod check_guest_snapshot_schedule_constants;

/// Command line options,
/// backend resolution,
/// default log folder and step word table of the Sanoid schedule guest driver.
/// Why:
/// The port keeps the shared legacy word scan and backend resolution order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // guestDriverOptions and guestBackend of the TypeScript driver
/// ```
pub mod check_guest_snapshot_schedule_options;

/// Host environment,
/// provider-aware guest script words,
/// one guest script run and the listing runner adapter.
/// Why:
/// A virtual-provider guest needs its recorded concrete provider for hostname.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // executionBackendWordsWithProvider and machineListing
/// ```
pub mod check_guest_snapshot_schedule_environment;

/// Borrowed backend,
/// package root and environment values one run's steps read.
/// Why:
/// One typed context record keeps every step signature short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // module-level backend, packageRoot and process.env
/// ```
pub mod check_guest_snapshot_schedule_context;

/// One shared standard-output writer for steps and the lifecycle reporter.
/// Why:
/// Both write one ordered stream through shared references.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(text);
/// ```
pub mod check_guest_snapshot_schedule_stdout;

/// The create step that reads the guest listing before asking the recipe.
/// Why:
/// An unreadable listing or a listed guest must create nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // async function create({ chosen })
/// ```
pub mod check_guest_snapshot_schedule_create_step;

/// The prepare,
/// build and arm steps of the Sanoid schedule guest driver.
/// Why:
/// Each runs one recipe or guest script and the arm judges its claim markers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // async functions prepare, build and arm
/// ```
pub mod check_guest_snapshot_schedule_guest_steps;

/// The destroy step,
/// shared all-run lifecycle and injected reporter of the driver.
/// Why:
/// The lifecycle keeps the TypeScript order and multiple-failure reporting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // async functions destroy and all, using runWholeGuestRun
/// ```
pub mod check_guest_snapshot_schedule_lifecycle;

/// The reusable top-level Sanoid schedule guest driver entry and failure type.
/// Why:
/// The executable and reference tests share one path from argv to output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // top-level module code of e2e/sanoid-coverage-guest.ts
/// ```
pub mod check_guest_snapshot_schedule_run;

// The slot-state guest driver modules, in dependency order:
// error,
// backend,
// snapshot,
// guest,
// output,
// build,
// markers,
// run,
// driver and cli.
// Each uses only modules above it or shared git-policy-cli-container-tests APIs.

/// What:
///  The typed errors one slot-state guest driver run returns.
/// Why:
///  Captured refusals compare the TypeScript class name beside the sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new GuestDriverError('...');
/// ```
pub mod check_guest_slot_move_error;

/// What:
///  Backend resolution,
///  virtual-provider words and host environment facts.
/// Why:
///  The driver resolves its backend before any step and reads provider records by guest name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// guestBackend(); providerRecordsFolder(); recordedProviderOf({ name });
/// ```
pub mod check_guest_slot_move_backend;

/// What:
///  Wrapper snapshot preparation into the run's log folder.
/// Why:
///  The guest build packs the same crate entries the container gate copies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await copyWrapperSnapshot({ context });
/// ```
pub mod check_guest_slot_move_snapshot;

/// What:
///  One guest script through `mvm exec` with provider-aware backend words.
/// Why:
///  The shared guest hook cannot apply a virtual provider record's hostname rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await guest({ chosen, script, log, timeoutMilliseconds });
/// ```
pub mod check_guest_slot_move_guest;

/// What:
///  The driver's standard output and standard error lines.
/// Why:
///  Tests capture the exact lines without replacing process streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(...); console.error(...);
/// ```
pub mod check_guest_slot_move_output;

/// What:
///  The detached arm-target build script,
///  bounds and log name.
/// Why:
///  The guest's build runs detached and reports its status line through its own log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await buildDetached({ chosen });
/// ```
pub mod check_guest_slot_move_build;

/// What:
///  The arm script and the marker lines a pulled arm log must hold.
/// Why:
///  A green arm that skipped itself or missed a line fails the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const arm = [...].join('\n');
/// ```
pub mod check_guest_slot_move_markers;

/// What:
///  The create,
///  prepare,
///  run,
///  destroy and all steps of the driver.
/// Why:
///  Each step keeps the TypeScript command order,
///  logs and failures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await run({ chosen });
/// ```
pub mod check_guest_slot_move_run;

/// What:
///  Backend resolution,
///  log folder,
///  step dispatch and final line of one request.
/// Why:
///  The binary and tests run the same typed driver body.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await step(chosen);
/// ```
pub mod check_guest_slot_move_driver;

/// What:
///  Clap command line,
///  default name and log folder of the driver binary.
/// Why:
///  The runnable binary keeps the TypeScript flags and defaults.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// guestDriverOptions({ argv, defaultName, defaultLogDir });
/// ```
pub mod check_guest_slot_move_cli;

/// What:
///  The shutdown-unmount guest arm's two script texts,
///  markers and shared names.
/// Why:
///  The driver's guest build and arm checks use the captured script module
///  byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildScript, armScript, EXPECTED_MARKERS } from './shutdown-unmount-guest-scripts.ts';
/// ```
pub mod check_guest_shutdown_unmount_scripts;

/// What:
///  The bridge from the shared guest program runner to the shared machine
///  listing runner.
/// Why:
///  The create step asks the listing question through the one runner every
///  other step uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await machineListing({ chosen, backend });
/// ```
pub mod check_guest_shutdown_unmount_listing_bridge;

/// What:
///  The shutdown-unmount guest driver's run step:
///  pool script,
///  snapshot push,
///  detached build and arm scripts and the pulled arm-log checks.
/// Why:
///  The standalone run step and the whole-run work step share these commands
///  and marker checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { run } from './shutdown-unmount-run.ts';
/// ```
pub mod check_guest_shutdown_unmount_run;

/// What:
///  The reusable shutdown-unmount guest driver and its command-line entry.
/// Why:
///  The binary and the captured-case tests run the same create,
///  prepare,
///  run,
///  destroy and all step sequence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runDriver } from './driver.ts';
/// ```
pub mod check_guest_shutdown_unmount_driver;

/// What:
///  The seven removal-lineage arms,
///  their nextest command lines and marker list.
/// Why:
///  The arm table is the one source for the guest script and the log check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { REMOVAL_LINEAGE_ARMS, armCommandLine } from './removal-lineage-proof-guest-arms-fixture.ts';
/// ```
pub mod check_guest_removal_lineage_arm_table;

/// What:
///  Nextest arm outcomes and the pulled-log refusal naming every red arm.
/// Why:
///  An arm log is judged by both its printed claims and nextest's own status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { armOutcomeIn, requireTheArmsLines } from './removal-lineage-proof-guest-arms-fixture.ts';
/// ```
pub mod check_guest_removal_lineage_arm_log;

/// What:
///  The guest build and arm scripts as remote shell command data.
/// Why:
///  Every pool,
///  variable and marker the guest scripts name lives in one module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildScript, armScript } from './removal-lineage-proof-guest-arm-scripts.ts';
/// ```
pub mod check_guest_removal_lineage_arm_scripts;

/// What:
///  The removal-lineage driver defaults,
///  paths,
///  step words and recipe create,
///  prepare and destroy bindings.
/// Why:
///  The CLI and whole-run step set share one default folder and refusal text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // removal-lineage-proof-guest.ts constants and recipe steps
/// ```
pub mod check_guest_removal_lineage_driver;

/// What:
///  The removal-lineage run step over the shared guest host and script operations.
/// Why:
///  Snapshot push,
///  detached build,
///  arm script and pulled-log judging follow the captured order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function run({ chosen }): Promise<void>;
/// ```
pub mod check_guest_removal_lineage_run;

/// What:
///  The removal-lineage CLI selection,
///  backend-first validation and step dispatch.
/// Why:
///  The binary stays thin while the reusable selection and whole-run lifecycle stay tested.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // removal-lineage-proof-guest.ts command line
/// ```
pub mod check_guest_removal_lineage_cli;

/// What:
///  The removal-force guest arm catalog and its selection helpers.
/// Why:
///  The driver and tests name the same arms,
///  filtersets and marker lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { REMOVAL_FORCE_ARMS, filtersetOf, markersOf, selectedArms } from './removal-force-guest-arms.ts';
/// ```
pub mod check_guest_removal_force_arms;

/// What:
///  The removal-force guest build and arm shell scripts and constants.
/// Why:
///  The guest files and captured script cases compare this exact text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ARM_LOG, CRATE_DIR, THE_POOLS, armScript, buildScript } from './removal-force-guest-arm-scripts.ts';
/// ```
pub mod check_guest_removal_force_arm_scripts;

/// What:
///  The clap grammar for the removal-force guest driver.
/// Why:
///  The binary parses its documented step and flags through one typed command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // argv: [step, '--name', guest, '--log-dir', folder, '--fresh', '--keep-guest', '--arms', list, '--backend', kind]
/// ```
pub mod check_guest_removal_force_command;

/// What:
///  The removal-force driver constants,
///  defaults,
///  options and backend-followed-by-arm resolution.
/// Why:
///  The port keeps the captured timeouts,
///  guest name,
///  log paths and validation order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const backend = guestBackend();
/// const options = options();
/// ```
pub mod check_guest_removal_force_options;

/// What:
///  The removal-force driver's build,
///  arm,
///  recipe and whole-run steps over one injected runner.
/// Why:
///  The steps call the shared guest operations and stay testable without a
///  real guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await build({ chosen });
/// await arm({ chosen });
/// await runWholeGuestRun({ label, chosen, keepGuest, steps });
/// ```
pub mod check_guest_removal_force_steps;

/// What:
///  The removal-force driver CLI dispatch and its environment record.
/// Why:
///  Callers and tests exercise validation,
///  folder creation and step order without process-wide state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const backend = guestBackend();
/// const runOptions = options();
/// await mkdir(runOptions.logDir, { recursive: true, mode: FOLDER_MODE });
/// await step(runOptions);
/// ```
pub mod check_guest_removal_force_cli;

/// What:
///  The reusable removal-force guest driver facade.
/// Why:
///  Callers and the binary import one module that re-exports the driver's
///  arm catalog,
///  scripts,
///  options,
///  steps and CLI entry points.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { REMOVAL_FORCE_ARMS, armScript, buildScript, selectedArms } from './removal-force-guest.ts';
/// ```
pub mod check_guest_removal_force;

/// What:
///  Typed failures of the forced-act guest driver.
/// Why:
///  The captured cases compare the JavaScript class name and message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class GuestDriverError extends Error {}
/// ```
pub mod check_guest_forced_act_error;

/// What:
///  Markers,
///  bounds,
///  guest paths and libtest build constants.
/// Why:
///  The driver,
///  arms and captured cases share one declaration per value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXPECTED_MARKERS = [...] as const;
/// ```
pub mod check_guest_forced_act_constants;

/// What:
///  The two guest arm scripts that start the pushed libtest binary.
/// Why:
///  No guest compiles the crate and every marker and refusal stays in the script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// armScript({ name, markers });
/// ```
pub mod check_guest_forced_act_arm_scripts;

/// What:
///  The container build log's libtest executable reader.
/// Why:
///  `cargo zigbuild` reports its test target through JSON artifact lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// executableOf({ buildLog, logName });
/// ```
pub mod check_guest_forced_act_libtest_artifact;

/// What:
///  Runner adapters for guest scripts,
///  pulls and markers.
/// Why:
///  The forced-act steps reuse the shared guest helpers with one runner seam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await guest({ chosen, script, log, timeoutMilliseconds });
/// ```
pub mod check_guest_forced_act_execution;

/// What:
///  Building,
///  packing and pushing the libtest binary.
/// Why:
///  Both arms start the round's own binary instead of compiling in the guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await buildTheLibtestBinary({ chosen });
/// await pushTheLibtestBinary({ chosen });
/// ```
pub mod check_guest_forced_act_libtest_binary;

/// What:
///  The `user-manager` measurement step.
/// Why:
///  It reads the kernel's answers around a locked holder's manager stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await measureTheStop(chosen);
/// ```
pub mod check_guest_forced_act_measurement;

/// What:
///  The `stops-report` step for a caller-named machine.
/// Why:
///  It runs the stop's arm phase and copies its log as evidence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runTheStopsReportPhase(chosen);
/// ```
pub mod check_guest_forced_act_stops_report;

/// What:
///  The step parser,
///  shared defaults and extra recipe flags.
/// Why:
///  The driver keeps its CLI flags while clap validates their grammar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = guestDriverOptions({ argv, defaultName, defaultLogDir });
/// ```
pub mod check_guest_forced_act_cli_options;

/// What:
///  The driver's steps,
///  whole-run lifecycle and marker checks.
/// Why:
///  This is the reusable core behind the forced-act guest executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await steps[chosen.step](chosen);
/// ```
pub mod check_guest_forced_act_driver;

/// What:
///  The whole-run lifecycle and ten-step dispatch of the forced-act driver.
/// Why:
///  The build runs beside create,
///  prepare,
///  work and destroy and every step
///  name reaches its operation through one typed dispatch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await steps[chosen.step](chosen);
/// ```
pub mod check_guest_forced_act_step_dispatch;

/// What:
///  Source-reading guards for the driver's markers and the arm's phases.
/// Why:
///  A phase drift fails without a guest round,
///  in both directions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// driverMarkers(source);
/// phasesNoMarkerNames({ phases, markers });
/// ```
pub mod check_guest_forced_act_marker_source;

/// What:
///  Source-reading guards for the arm scripts and libtest helper facts.
/// Why:
///  Both scripts keep the pushed binary launch,
///  SKIPPED refusal and marker greps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// scriptOf({ scripts, opens, closes });
/// declaredPathOf({ helper, name });
/// ```
pub mod check_guest_forced_act_script_source;

/// What:
///  Step 21 guest driver names,
///  bounds,
///  marker list and default folders.
/// Why:
///  The scripts and tests share one typed set of constants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fixture from './step-21-arms/step-21-fixture.ts';
/// ```
pub mod check_guest_zfs_step_21_constants;

/// What:
///  The shell scripts of the step 21 guest arms.
/// Why:
///  The tool install,
///  build,
///  pool and arm scripts must match the captured TypeScript text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// installTheTools({ chosen });
/// ```
pub mod check_guest_zfs_step_21_arms;

/// What:
///  The concrete command binding over the shared guest helpers.
/// Why:
///  The driver starts detached scripts,
///  pulls logs,
///  writes stamps and hashes the archive through one runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await startDetachedGuestScript(...); await pullGuestLog(...);
/// ```
pub mod check_guest_zfs_step_21_commands;

/// What:
///  The detached tool,
///  build,
///  pool and arms steps of the step 21 guest driver.
/// Why:
///  They start detached scripts and judge their status or pulled arm log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await startDetachedGuestScript({ chosen, script, log });
/// ```
pub mod check_guest_zfs_step_21_arm_steps;

/// What:
///  The step 21 driver's seven step implementations and lifecycle.
/// Why:
///  The binary and fixture tests share one dispatch over the shared runner seam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const steps = new Map([['create', create], ...]);
/// ```
pub mod check_guest_zfs_step_21_steps;

/// What:
///  The step 21 driver's clap command selection and backend resolution.
/// Why:
///  The flags,
///  defaults and backend Error sentences stay shared with the captured cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = options({ argumentsRead: runArguments({ argv }) });
/// guestBackend();
/// ```
pub mod check_guest_zfs_step_21_cli;

/// What:
///  The fixed guest paths,
///  pools,
///  log names,
///  markers and timeouts of the step 22 measurement driver.
/// Why:
///  The driver and its arms share the captured constants in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fixture from './e2e/step-22-arms/measurement-fixture.ts';
/// ```
pub mod measure_guest_zfs_step_22_constants;

/// What:
///  The host-side reader of a mounted guest share's logs.
/// Why:
///  A backend that mounts the shared folder lets this host read and discard logs directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sharedFile, lastLineWithText, pullSharedLog, discardSharedLog } from './e2e/step-22-arms/host-shared-log.ts';
/// ```
pub mod measure_guest_zfs_step_22_host_shared_log;

/// What:
///  The step 22 driver's virtual provider record folder and backend hostname resolution.
/// Why:
///  Those facts decide what hostname the virtual-provider arms export.
///  The check-home child environment and share home live in `guest_check_home`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { recordedProviderOf } from './bin/mvm-guest-backend.ts';
/// ```
pub mod measure_guest_zfs_step_22_environment;

/// What:
///  Backend-specific log readers and the detached script step of step 22.
/// Why:
///  Mounted and guest-asking backends need different readers and discards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { detachedStep, readersOfOneRun } from './e2e/step-22-arms/detached-step.ts';
/// ```
pub mod measure_guest_zfs_step_22_detached_step;

/// What:
///  The crate build,
///  pool,
///  measurement and holder-scan arms of step 22.
/// Why:
///  Each arm is one detached script with its own log,
///  markers and bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildInGuest } from './e2e/step-22-arms/crate-build.ts';
/// ```
pub mod measure_guest_zfs_step_22_arms;

/// What:
///  The reusable step 22 guest measurement driver and its command line.
/// Why:
///  The binary and tests share one driver dispatch over the shared guest operations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './e2e/zfs-step-22-measurements-guest.ts';
/// ```
pub mod measure_guest_zfs_step_22;

/// What:
///  The adoption guest fixture constants,
///  paths,
///  bounds and marker lines.
/// Why:
///  Every adoption arm,
///  its driver and its detached callers read one copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { expectedMarkers } from './adoption-guests/adoption-fixture.ts';
/// ```
pub mod check_guest_adoption_fixture;

/// What:
///  The adoption guest driver's command line options and recipe image words.
/// Why:
///  The driver keeps its own template and kernel flags with the shared scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = options({ argumentsRead: runArguments({ argv }) });
/// ```
pub mod check_guest_adoption_options;

/// What:
///  The resolved backend record and backend words one adoption run uses.
/// Why:
///  The arms need the provider-resolved hostname beside the backend's commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const backend = guestBackend();
/// ```
pub mod check_guest_adoption_backend;

/// What:
///  The holder-scan and snapdir guest scripts as pure builders.
/// Why:
///  Their unit controls and the arm drivers read the same script text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const script = holderScanScript({ chosen, log, backend });
/// ```
pub mod check_guest_adoption_scripts;

/// What:
///  Concrete bindings for one guest script,
///  a detached step and a pulled log.
/// Why:
///  The adoption arms and other guest drivers reuse the shared operations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pulled = await detachedStep({ chosen, script, log, timeoutMilliseconds, finishTimeoutMilliseconds });
/// ```
pub mod check_guest_adoption_detached;

/// What:
///  The adoption,
///  store and killed-writer arm.
/// Why:
///  The guest runs its nextest filterset and the host judges its markers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pulled = await runTheAdoption({ chosen });
/// ```
pub mod check_guest_adoption_adoption_arm;

/// What:
///  The snapshot push and guest crate build for the three suites.
/// Why:
///  The adoption,
///  add and batch suites read fixed guest folders and logs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await buildInGuest({ chosen });
/// ```
pub mod check_guest_adoption_crate_build;

/// What:
///  The store dataset setup and publication-fsync probe.
/// Why:
///  The store arms need the ZFS dataset and the probe's two markers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await storeDataset({ chosen });
/// ```
pub mod check_guest_adoption_store_dataset;

/// What:
///  The delegation attempt arm.
/// Why:
///  Its fixed attempt order and markers answer the delegated-grant question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pulled = await delegation({ chosen });
/// ```
pub mod check_guest_adoption_delegation_arm;

/// What:
///  The holder-scan arm driver.
/// Why:
///  It runs the shared holder-scan script and judges the pulled log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pulled = await holderScanArms({ chosen });
/// ```
pub mod check_guest_adoption_holder_scan_arm;

/// What:
///  The snapdir property matrix arm.
/// Why:
///  It runs the snapdir script and refuses a log that lacks its markers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pulled = await snapdirMatrix({ chosen });
/// ```
pub mod check_guest_adoption_snapdir_arm;

/// What:
///  The plan step 8 sweep arm.
/// Why:
///  Its markers and measurements prove every sweep sub-case ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pulled = await sweepArms({ chosen });
/// ```
pub mod check_guest_adoption_sweep_arm;

/// What:
///  The plan step 9 unmount arm.
/// Why:
///  Its staging and kill markers prove every unmount case ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pulled = await unmountArms({ chosen });
/// ```
pub mod check_guest_adoption_unmount_arm;

/// What:
///  The adoption guest driver's step dispatch and whole-run lifecycle.
/// Why:
///  The entry keeps the command line's order,
///  log creation and destroy rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runTheStep(chosen);
/// ```
pub mod check_guest_adoption_driver;

/// What:
///  Fixed constants,
///  guest scripts and required log lines of the ZFS doctor driver.
/// Why:
///  The driver,
///  its binary and the reference tests share one copy of every word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GREEN_MARKERS } from './doctor-zfs-route-guest-required-log-lines.ts';
/// ```
pub mod check_guest_doctor_constants;

/// What:
///  Command line options,
///  step words and backend resolution of the ZFS doctor driver.
/// Why:
///  The driver keeps the shared first-occurrence flag scan and backend rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = guestDriverOptions({ argv, defaultName, defaultLogDir });
/// ```
pub mod check_guest_doctor_options;

/// What:
///  Host environment and provider-aware guest script words for the ZFS doctor driver.
/// Why:
///  A virtual-provider guest answers on the hostname its current record names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// backend.hostnameOf(chosen.name);
/// ```
pub mod check_guest_doctor_environment;

/// What:
///  Borrowed values every ZFS doctor step reads.
/// Why:
///  One context record keeps every step signature short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // module-level backend, packageRoot and process.env
/// ```
pub mod check_guest_doctor_context;

/// What:
///  One shared standard-output writer for ZFS doctor claims and lifecycle lines.
/// Why:
///  The arm step and whole-run reporter write one ordered stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(text);
/// ```
pub mod check_guest_doctor_stdout;

/// What:
///  Concrete bindings of the ZFS doctor driver over the shared guest operations.
/// Why:
///  Snapshot push,
///  recipe steps and detached scripts use shared infrastructure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await startDetachedGuestScript({ chosen, script, log, timeoutMilliseconds, nameCheck });
/// ```
pub mod check_guest_doctor_commands;

/// What:
///  The create,
///  prepare,
///  build,
///  arm and destroy steps of the ZFS doctor driver.
/// Why:
///  Each step preserves the TypeScript command order,
///  logs and refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await create(chosen); await prepare(chosen); await build(chosen); await arm(chosen);
/// ```
pub mod check_guest_doctor_steps;

/// What:
///  Whole-run lifecycle,
///  reporter and all step of the ZFS doctor driver.
/// Why:
///  The shared lifecycle destroys the guest after refusals and keeps it on request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runWholeGuestRun({ label: 'ZFS doctor guest', chosen, keepGuest, steps });
/// ```
pub mod check_guest_doctor_lifecycle;

/// What:
///  Reusable entry point,
///  failure type and validation of the ZFS doctor driver.
/// Why:
///  The binary and reference tests share one argv-to-output path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await steps[chosen.step](chosen);
/// ```
pub mod check_guest_doctor_run;

/// What:
///  The lost-event guest fixture constants,
///  paths and marker lines.
/// Why:
///  Every lost-event arm and the driver read one copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { expectedArmMarkers, judgeArguments } from './lost-event-arms/zed-arms.ts';
/// ```
pub mod check_guest_lost_events_fixture;

/// What:
///  The lost-event guest driver's command line options.
/// Why:
///  The driver keeps its own archive flag with the shared scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = options({ argumentsRead: runArguments({ argv }) });
/// ```
pub mod check_guest_lost_events_options;

/// What:
///  The lost-event case script,
///  judge command and pulled arm log.
/// Why:
///  The driver and tests judge the same markers and script text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pulled = await pullArmLog({ chosen });
/// ```
pub mod check_guest_lost_events_zed_arms;

/// What:
///  The trusted test archive check and guest installation.
/// Why:
///  The lost-event guest needs one verified executable and its digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const binary = await checkGuestTest({ chosen, archive, directory });
/// ```
pub mod check_guest_lost_events_prebuilt_guest_test;

/// What:
///  The lost-event guest driver's step dispatch and whole-run lifecycle.
/// Why:
///  The entry keeps the archive check,
///  arm ordering and destroy rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runTheStep(chosen);
/// ```
pub mod check_guest_lost_events_driver;

/// What:
///  The propagation guest driver's constants,
///  marker list,
///  default paths and time bounds.
/// Why:
///  The driver's scripts and cases share these values with the reused
///  adoption fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXPECTED_MARKERS = ['PROPAGATION fixture guest=', ...];
/// ```
pub mod check_guest_propagation_fixture;

/// What:
///  The propagation guest driver's two exact guest shell scripts.
/// Why:
///  The detached step quotes them into its captured `.step.sh` files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const script = ['set -eu', ...].join('\n');
/// ```
pub mod check_guest_propagation_scripts;

/// What:
///  The propagation driver's step words,
///  validation and shared options.
/// Why:
///  The TypeScript driver validates a step before making its log folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const step = steps[chosen.step];
/// ```
pub mod check_guest_propagation_options;

/// What:
///  The propagation guest driver's build and arm work inside the guest.
/// Why:
///  Both scripts run detached and share the guest operations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await build(chosen); await run(chosen);
/// ```
pub mod check_guest_propagation_guest_work;

/// What:
///  The propagation guest driver's four-step whole-run lifecycle.
/// Why:
///  Creation,
///  preparation,
///  build and run,
///  destruction and multiple-failure reporting follow the shared rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runWholeGuestRun({ label, chosen, keepGuest, steps });
/// ```
pub mod check_guest_propagation_whole_run;

/// What:
///  The propagation guest driver's step dispatch and entry body.
/// Why:
///  The binary and tests call this reusable body over the shared supervisor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await step(chosen);
/// ```
pub mod check_guest_propagation_driver;

/// What:
///  Fixed names,
///  paths,
///  bounds,
///  markers and log readers of the start-probe
///  guest driver.
/// Why:
///  Every arm and the driver read the same captured values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fixture from './start-probe-arms/probe-fixture.ts';
/// ```
pub mod check_guest_start_probe_fixture;

/// What:
///  Command line options and known step words of the start-probe driver.
/// Why:
///  The shared four flags plus `--no-build` keep the captured defaults
///  and refusal sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = options({ argumentsRead: runArguments({ argv }) });
/// ```
pub mod check_guest_start_probe_options;

/// What:
///  The shared probe script header and the fixture arms' scripts.
/// Why:
///  Every arm starts from the same exported shell state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// probeScript({ lines });
/// ```
pub mod check_guest_start_probe_scripts_base;

/// What:
///  The green arm script.
/// Why:
///  The script asserts every probe claim from its record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const script = [...].join('\n');
/// ```
pub mod check_guest_start_probe_scripts_green;

/// What:
///  The no-configuration arm script.
/// Why:
///  The script proves a missing configuration passes and a renamed dataset
///  blocks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// probeScript({ lines: [...] });
/// ```
pub mod check_guest_start_probe_scripts_no_configuration;

/// What:
///  The M1 key control scripts.
/// Why:
///  The unloaded-key and read-write controls have fixed guest scripts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// probeScript({ lines: [...recordLineAssertion, ...] });
/// ```
pub mod check_guest_start_probe_scripts_keys;

/// What:
///  The M2 table and transaction-group control script.
/// Why:
///  The controls check the mount table and committed txg rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// probeScript({ lines: [...] });
/// ```
pub mod check_guest_start_probe_scripts_table;

/// What:
///  The M3 kill matrix script.
/// Why:
///  The matrix kills each hold point and requires the next run to pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// probeScript({ lines: [...] });
/// ```
pub mod check_guest_start_probe_scripts_kill;

/// What:
///  The M7 scan arm script.
/// Why:
///  The arms check held,
///  late and pinned-empty namespaces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// probeScript({ lines: [...] });
/// ```
pub mod check_guest_start_probe_scripts_scan;

/// What:
///  The gate-skip and M9 busy-refusal scripts.
/// Why:
///  One checks a skipped record and the other an EBUSY refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// probeScript({ lines: [...] });
/// ```
pub mod check_guest_start_probe_scripts_refusals;

/// What:
///  The timings and boot-first arm scripts.
/// Why:
///  Both alternate the probe with its disabled control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// probeScript({ lines: [...] });
/// ```
pub mod check_guest_start_probe_scripts_timings;

/// What:
///  The guest crate build script.
/// Why:
///  It builds the shipped and raised-deadline releases from the snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const script = [...].join('\n');
/// ```
pub mod check_guest_start_probe_scripts_build;

/// What:
///  The start-probe arm functions.
/// Why:
///  Each builds its script and sends it through the reviewed guest binding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await guest({ chosen, script, log, timeoutMilliseconds });
/// ```
pub mod check_guest_start_probe_arms;

/// What:
///  The boot-first timing arm,
///  reboot command and readiness polls.
/// Why:
///  The wait is injectable so tests observe the poll sequence without sleep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await timingsBootFirst({ chosen });
/// ```
pub mod check_guest_start_probe_timings;

/// What:
///  The guest crate build and its detached wait refusal.
/// Why:
///  The build reports the pulled log tail or the wait refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await buildInGuest({ chosen });
/// ```
pub mod check_guest_start_probe_build;

/// What:
///  Every arm order and the whole-run create,
///  prepare,
///  work and destroy lifecycle.
/// Why:
///  The whole run builds the handler,
///  runs every arm and destroys the guest
///  even after work refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runWholeGuestRun({ label, chosen, keepGuest, steps });
/// ```
pub mod check_guest_start_probe_whole_run;

/// What:
///  The start-probe driver's step dispatch and log proof.
/// Why:
///  It keeps the captured step order,
///  log creation and marker checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runTheStep(chosen);
/// ```
pub mod check_guest_start_probe_driver;

/// What:
///  The start-probe driver's command line selection.
/// Why:
///  Backend resolution,
///  clap parsing and defaults keep the captured order
///  and sentences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = options({ argumentsRead: runArguments({ argv }) });
/// guestBackend();
/// ```
pub mod check_guest_start_probe_cli;

/// The checkout boot driver's fixed names,
/// paths,
/// bounds and markers.
pub mod check_guest_checkout_boot_constants;

/// The checkout boot driver's command line,
/// defaults and backend resolution.
pub mod check_guest_checkout_boot_options;

/// The layout,
/// install and record guest scripts.
pub mod check_guest_checkout_boot_layout_scripts;

/// The build,
/// harness and single test guest scripts.
pub mod check_guest_checkout_boot_build_scripts;

/// The boot arm's environment,
/// questions and failing-provider scripts.
pub mod check_guest_checkout_boot_boot_scripts;

/// The unit,
/// underlay,
/// snapdir and refusal arm scripts.
pub mod check_guest_checkout_boot_arm_scripts;

/// The native-binary,
/// built-removal and shutdown arm scripts.
pub mod check_guest_checkout_boot_guest_test_arms;

/// The root-copy changeover rehearsal scripts.
pub mod check_guest_checkout_boot_changeover_scripts;

/// One migration step record.
pub mod check_guest_checkout_boot_migration_step;

/// The migration boot plan save and restore commands.
pub mod check_guest_checkout_boot_migration_boot_plan;

/// The migration checkout switch and rollback commands.
pub mod check_guest_checkout_boot_migration_switch;

/// The migration layout script and shell header.
pub mod check_guest_checkout_boot_migration_layout;

/// The driver's line and lifecycle reporter.
pub mod check_guest_checkout_boot_reporter;

/// The concrete bindings over the shared guest operations.
pub mod check_guest_checkout_boot_guest_ops;

/// The boot questions and reboot answer.
pub mod check_guest_checkout_boot_boot_answer;

/// The doctor report's claim commands and markers.
pub mod check_guest_checkout_boot_migration_doctor_claims;

/// The migration doctor report reading and planted faults.
pub mod check_guest_checkout_boot_migration_doctor;

/// The migration unmounted covered-entry reading.
pub mod check_guest_checkout_boot_migration_unmounted;

/// The migration page's step table.
pub mod check_guest_checkout_boot_migration_table;

/// The layout step's guest script call.
pub mod check_guest_checkout_boot_layout;

/// The build,
/// install and record steps.
pub mod check_guest_checkout_boot_build;

/// The boot plan arms and failing-provider boots.
pub mod check_guest_checkout_boot_boot;

/// The root-copy changeover rehearsal.
pub mod check_guest_checkout_boot_changeover;

/// The shutdown stop-line arm.
pub mod check_guest_checkout_boot_shutdown;

/// The migration and rollback runner.
pub mod check_guest_checkout_boot_migration;

/// The step 19 arms other than boot,
/// changeover,
/// migration and shutdown.
pub mod check_guest_checkout_boot_arms;

/// The ordered arm run and non-`all` step dispatch.
pub mod check_guest_checkout_boot_steps;

/// The whole-run lifecycle and shared reporter.
pub mod check_guest_checkout_boot_all_run;

/// The checkout boot guest driver entry.
pub mod check_guest_checkout_boot_driver;
