//! What:
//!  Completes the benchmark measurement controls with captured baseline replay,
//!  derived judge cases,
//!  the judge-to-line chain and the pending first scratch removal.
//! Why:
//!  The earlier pure and service fixture suites left these recorded TypeScript
//!  controls without equivalent Rust proof before the TypeScript source retires.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await describe({ name: judge.name, children: [ ... ] });
//! await describe({ name: removeScratchRoot.name, children: [ ... ] });
//! ```

use monochromatic_empty_home as _;

/// Derived scenario report,
/// judge,
/// report line and violation line cases.
#[path = "timing_and_scratch_controls/derived_judge_cases.rs"]
mod derived_judge_cases;
/// Captured paired delta and summary cases.
#[path = "timing_and_scratch_controls/derived_statistics.rs"]
mod derived_statistics;
/// Shared reading of the committed complete measurement control fixtures.
#[path = "timing_and_scratch_controls/fixture_support.rs"]
mod fixture_support;
/// The captured over-bound judge case feeding the printed violation line.
#[path = "timing_and_scratch_controls/judge_violation_line_chain.rs"]
mod judge_violation_line_chain;
/// Replay of the recorded baseline through the report aggregation and judge.
#[path = "timing_and_scratch_controls/recorded_baseline.rs"]
mod recorded_baseline;
/// The pending first scratch removal against a detached writer this test owns.
#[path = "timing_and_scratch_controls/scratch_pending_removal.rs"]
mod scratch_pending_removal;
