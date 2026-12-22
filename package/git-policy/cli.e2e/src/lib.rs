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
