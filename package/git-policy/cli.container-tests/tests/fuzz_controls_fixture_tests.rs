//! What:
//!  Replays the committed fuzz controls reference corpus against the Rust port.
//! Why:
//!  Every captured plant table,
//!  edit refusal,
//!  outcome verdict,
//!  evidence artifact and invocation must keep its result before the old TypeScript is removed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // node fixture probe over package/git-policy/cli.fuzz/bin/planted-controls.ts and running-the-generator-controls-in-a-copy.ts
//! ```

use monochromatic_empty_home as _;

/// The recorded crates a replay declares in its made-up repository.
#[path = "recorded_wrapper_crates/mod.rs"]
mod recorded_wrapper_crates;

/// What:
///  The waits-logs-and-checksums crate a made-up planted repository names.
/// Why:
///  The worktree_copy_owner plant edits that crate,
///  which the recorded wrapper crate table predates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { declareWaitsLogsAndChecksumsCrate } from './fuzz-controls-planted-fixture-crates';
/// ```
#[path = "fuzz_controls_cases/fuzz_controls_planted_fixture_crates.rs"]
mod fuzz_controls_planted_fixture_crates;

/// What:
///  Shared fixture readers,
///  disposable folders and placeholder normalization for every fuzz controls replay test.
/// Why:
///  Each case needs its own fresh fixture tree under the package build directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as support from './fuzz_controls_support';
/// ```
#[path = "fuzz_controls_cases/fuzz_controls_support.rs"]
mod fuzz_controls_support;

/// Current places of the captured plants.
#[path = "fuzz_controls_cases/captured_results_at_current_locations.rs"]
mod captured_results_at_current_locations;

/// What:
///  Disposable fixture repository materialization and stand-in cargo program setup.
/// Why:
///  Planted replays build a fresh repository copy and record every stand-in invocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as supportFixtures from './fuzz_controls_support_fixtures';
/// ```
#[path = "fuzz_controls_cases/fuzz_controls_support_fixtures.rs"]
mod fuzz_controls_support_fixtures;

/// What:
///  Replays the captured plant tables,
///  edit cases and sequential plant application.
/// Why:
///  These tests hold the plant order and exact text-edit rules to the TypeScript capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './fuzz_controls_plants_and_edits.ts';
/// ```
#[path = "fuzz_controls_cases/fuzz_controls_plants_and_edits.rs"]
mod fuzz_controls_plants_and_edits;

/// What:
///  Replays the captured controls outcomes,
///  runner invocations and deadline refusal.
/// Why:
///  These tests hold nextest line parsing and the runner contract to the capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './fuzz_controls_outcomes.ts';
/// ```
#[path = "fuzz_controls_cases/fuzz_controls_outcomes.rs"]
mod fuzz_controls_outcomes;

/// What:
///  Replays the captured planted-control scenarios and input copy checks.
/// Why:
///  These tests hold evidence files,
///  console lines and copy refusals to the capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './fuzz_controls_workflow.ts';
/// ```
#[path = "fuzz_controls_cases/fuzz_controls_workflow.rs"]
mod fuzz_controls_workflow;

/// What:
///  Exercises the top-level workflow entry and direct refusal branches.
/// Why:
///  These tests hold root cleanup,
///  evidence retention and every typed failure path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './fuzz_controls_workflow_errors.ts';
/// ```
#[path = "fuzz_controls_cases/fuzz_controls_workflow_errors.rs"]
mod fuzz_controls_workflow_errors;
