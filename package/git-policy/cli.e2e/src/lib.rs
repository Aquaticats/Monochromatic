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
