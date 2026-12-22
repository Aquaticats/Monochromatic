//! Git wrapper latency measurements.
//!
//! Compares adjacent wrapper and native Git calls.
//! The program name and service words come from the linked wrapper.
//! See the accepted comparison and removal protocol in
//! `doc/planning/git-policy-cli-typescript-to-rust.md`.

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
