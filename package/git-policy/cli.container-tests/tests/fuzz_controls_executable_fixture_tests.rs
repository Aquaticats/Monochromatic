//! What:
//!  Replays the committed fuzz controls executable reference corpus against the Rust executable and modules.
//! Why:
//!  Every captured process output,
//!  evidence file,
//!  cargo invocation,
//!  source and location resolution,
//!  and refusal must keep its TypeScript result before the old script is removed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // node fixture probe over package/git-policy/cli.fuzz/bin/planted-controls.ts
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
///  Shared fixture readers and normalization helpers.
/// Why:
///  Every case needs JSON field reads and disposable path placeholders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as support from './fuzz_controls_executable_support';
/// ```
#[path = "fuzz_controls_executable_cases/fuzz_controls_executable_support.rs"]
mod fuzz_controls_executable_support;

/// Current places of the captured plants.
#[path = "fuzz_controls_cases/captured_results_at_current_locations.rs"]
mod captured_results_at_current_locations;

/// What:
///  Fixture repository materialization and inert cargo setup.
/// Why:
///  Each case starts from a fresh repository-shaped tree and recorded stand-in outcomes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fixtureRepository from './fuzz_controls_executable_fixture_repository';
/// ```
#[path = "fuzz_controls_executable_cases/fuzz_controls_executable_fixture_repository.rs"]
mod fuzz_controls_executable_fixture_repository;

/// What:
///  Starting the copied executable and reading its evidence and invocations.
/// Why:
///  The replay compares real process streams and artifacts with the capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as binaryRun from './fuzz_controls_executable_binary_run';
/// ```
#[path = "fuzz_controls_executable_cases/fuzz_controls_executable_binary_run.rs"]
mod fuzz_controls_executable_binary_run;

/// What:
///  Replays all captured executable cases through the compiled binary.
/// Why:
///  The CLI invocation proof covers all named controls and rejections in isolated fixtures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './fuzz_controls_executable_cli_cases';
/// ```
#[path = "fuzz_controls_executable_cases/fuzz_controls_executable_cli_cases.rs"]
mod fuzz_controls_executable_cli_cases;

/// What:
///  Direct controls for location resolution,
///  argument collection,
///  error reporting and the output sink.
/// Why:
///  Every exported executable module has a named test beyond the process replay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './fuzz_controls_executable_location_cases';
/// ```
#[path = "fuzz_controls_executable_cases/fuzz_controls_executable_location_cases.rs"]
mod fuzz_controls_executable_module_cases;
