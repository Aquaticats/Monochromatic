//! Git wrapper latency measurements.
//!
//! Compares adjacent wrapper and native Git calls.
//! The program name and service words come from the linked wrapper.
//! See the accepted comparison and removal protocol in `doc/planning/git-policy-cli-typescript-to-rust.md`.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
///  The pure order statistics and paired-round calculations of one scenario.
/// Why:
///  The report and the commit judge share these calculations without touching Git or clocks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { median, percentile95, medianAbsoluteDeviation, summary, pairedRounds, pairedDeltas, pairedDeltaSummary } from './native-perf-statistics.ts';
/// ```
pub mod latency_statistics;

/// What:
///  The pure scenario report shape and aggregation from successful samples.
/// Why:
///  The benchmark output and the fixture corpus use one report record and calculation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { scenarioReport } from './native-perf-measure.ts';
/// ```
pub mod latency_scenario_report;

/// What:
///  The two latency requirements and the pure judge over finished reports.
/// Why:
///  Forwarded p95 and per-round commit bounds stay testable without a live wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { judge, commitDeltaBound } from './native-perf-judge.ts';
/// ```
pub mod latency_judging;

/// What:
///  The printed report and violation lines with JavaScript one-decimal rounding.
/// Why:
///  The printed evidence and verdict messages must match the recorded fixture text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { reportLine, violationLine } from './native-perf-lines.ts';
/// ```
pub mod latency_report_lines;

/// What:
///  The benchmark verdict errors and the failed-samples-before-bounds decision.
/// Why:
///  Callers classify each failure without parsing its message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { assertPerfVerdict } from './native-perf-verdict.ts';
/// ```
pub mod latency_verdict;

/// What:
///  The ordered per-run record of failed samples and scenario reports.
/// Why:
///  The verdict and JSON document read one run's results in scenario order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { record, recorded } from './native-perf-record.ts';
/// ```
pub mod latency_recording;

/// What:
///  The shared failure type of the service measurement port.
/// Why:
///  Custom messages,
///  command failures,
///  I/O and sample-set rejections stay distinguishable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw new Error(message); throw new NativeVerificationError(message);
/// ```
pub mod measure_git_error;

/// What:
///  One captured command run through the shared program watcher.
/// Why:
///  Git,
///  signing,
///  copy,
///  eviction and service commands cross no shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { runCommand } from './native-verification-process.ts';
/// ```
pub mod measure_git_command;

/// What:
///  Path resolution and JavaScript number parsing for program options and edits.
/// Why:
///  Flags and paths behave like the reference `resolve` and `Number`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { resolve } from 'node:path'; const samples = Number(values.samples);
/// ```
pub mod measure_git_paths;

/// What:
///  Ordered JSON values and JavaScript-style number writing.
/// Why:
///  Evidence keys keep insertion order and whole numbers print without `.0`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse(line); JSON.stringify(document, undefined, 2);
/// ```
pub mod measure_git_json;

/// What:
///  The UTC ISO 8601 timestamp of the report document.
/// Why:
///  The document's date matches `new Date().toISOString()`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // new Date().toISOString()
/// ```
pub mod measure_git_timestamp;

/// What:
///  The forwarded Git read scenarios in measurement order.
/// Why:
///  Scenario names and arguments are part of the captured reference behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { forwarded } from './native-perf-scenarios.ts';
/// ```
pub mod measure_git_scenarios;

/// What:
///  Git processes,
///  fixtures,
///  signing setup and timed samples.
/// Why:
///  Direct and wrapped runs share one environment and command builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { straceArguments, environment, timed, setup, repository, enableSshSigning } from './native-perf-git.ts';
/// ```
pub mod measure_git_git;

/// What:
///  Shaped fixture repositories and page-cache eviction.
/// Why:
///  A measurement's commit scenarios run on reflink copies with the reference hooks and fresh index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { shapedRepository, evictRepositoryCache, makeFixture } from './native-perf-shape.ts';
/// ```
pub mod measure_git_shape;

/// What:
///  Paired direct-versus-wrapped sampling for one scenario.
/// Why:
///  Alternating rounds,
///  preparation,
///  failures and report construction stay testable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { measure } from './native-perf-measure.ts';
/// ```
pub mod measure_git_measure;

/// What:
///  Tracked files,
///  new files and local rules edits for commit samples.
/// Why:
///  Commit samples edit the requested file count with injected random text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { sampleEditsOf } from './native-perf-shape.ts';
/// ```
pub mod measure_git_sample_edits;

/// What:
///  Commit timing records and service landing lines collected before cleanup.
/// Why:
///  The report document keeps the evidence beside its timings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { collectEvidence, parseRecords } from './native-perf-evidence.ts';
/// ```
pub mod measure_git_evidence;

/// What:
///  Scratch tree removal after processes holding it end.
/// Why:
///  Detached Git maintenance never races recursive removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { findHolders, removeScratchRoot } from './native-perf-scratch.ts';
/// ```
pub mod measure_git_scratch;

/// What:
///  The scratch root with the wrapper copy,
///  home and tool links.
/// Why:
///  Samples run a stable copied wrapper inside a private fixture tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { makeRoot } from './native-perf-root.ts';
/// ```
pub mod measure_git_root;

/// What:
///  Commit service startup,
///  listening wait and stop.
/// Why:
///  Each wrapped commit repository gets one service in the run's runtime directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { makeService } from './native-perf-service.ts';
/// ```
pub mod measure_git_service;

/// What:
///  The service answer check and throwaway signing key.
/// Why:
///  Wrapped commits verify service reachability and sign with a disposable key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { assertServiceAnswers, makeSigningKey } from './native-perf-service.ts';
/// ```
pub mod measure_git_service_checks;

/// What:
///  The JSON report document and its JavaScript-style number messages.
/// Why:
///  The output artifact keeps the captured field and number order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const document = { schemaVersion: 3, ... }; JSON.stringify(document, undefined, 2);
/// ```
pub mod measure_git_document;

/// What:
///  The latency program's flags and validated options.
/// Why:
///  Clap parses the existing flags and validation keeps the captured rejection messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { parseArgs } from 'node:util';
/// ```
pub mod measure_git_options;

/// The two signed repositories share one temporary key pair.
mod measure_git_signed_pair;

/// Every scenario a run asks for is measured one after the other,
/// with the commit services they need.
mod measure_git_every_scenario;

/// What:
///  The latency program's orchestration with injected clocks and random sources.
/// Why:
///  Fixtures,
///  services,
///  scenarios,
///  evidence,
///  cleanup and document stay testable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './native-perf.ts';
/// ```
pub mod measure_git_program;
