//! What:
//!  Replays the committed `fixtures/latency-statistics` corpus against the pure Rust modules.
//! Why:
//!  Every captured value,
//!  error classification and rejected input is a durable oracle from the TypeScript source.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const fixture of fixtures) for (const testCase of fixture.cases) assert.deepEqual(run(testCase), testCase.expected);
//! ```

use monochromatic_empty_home as _;

/// Replay of `judge.json` against the pure requirement judge.
#[path = "latency_fixture_cases/judge.rs"]
mod judge;
/// Replay of `lines.json` against the printed report and violation lines.
#[path = "latency_fixture_cases/lines.rs"]
mod lines;
/// Replay of `record.json` against the ordered scenario recorder.
#[path = "latency_fixture_cases/record.rs"]
mod record;
/// Replay of `scenario-report.json` against the pure scenario report.
#[path = "latency_fixture_cases/scenario_report.rs"]
mod scenario_report;
/// Replay of `statistics.json` against the pure sample statistics.
#[path = "latency_fixture_cases/statistics.rs"]
mod statistics;
/// Shared JSON fixture reader and typed case input helpers.
#[path = "latency_fixture_cases/support.rs"]
mod support;
/// Replay of `verdict.json` against the verdict decision and errors.
#[path = "latency_fixture_cases/verdict.rs"]
mod verdict;
