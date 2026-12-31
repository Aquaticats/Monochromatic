//! What:
//!  Reference-corpus tests for the removal-force guest driver port.
//! Why:
//!  Every captured TypeScript arm answer,
//!  script body and driver case is compared without Node or a real guest.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for each fixture case expect(port(testCase.input)).toEqual(testCase.expected);
//! ```

use monochromatic_empty_home as _;

/// Load the shared fixture support and case-replay modules.
/// What:
///     `check_guest_removal_force_support` owns fixture readers,
///     the inert fake runner and the three captured case runners.
/// Why:
///     One support module keeps this file short and each replay helper shared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as support from './removal-force-support.ts';
/// ```
mod check_guest_removal_force_support;

/// Import the captured arm answer replay.
/// What:
///     `run_arms_cases` compares the catalog,
///     selections,
///     filtersets and markers.
/// Why:
///     The arm table decides which guest tests run and which markers are required.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runArmsCases();
/// ```
use crate::check_guest_removal_force_support::check_guest_removal_force_arms_cases::run_arms_cases;

/// Import the captured script byte replay.
/// What:
///     `run_script_cases` compares the constants and every generated script.
/// Why:
///     The guest executes these exact shell texts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runScriptCases();
/// ```
use crate::check_guest_removal_force_support::check_guest_removal_force_script_cases::run_script_cases;

/// Import the captured driver case replay.
/// What:
///     `run_driver_cases` compares every driver outcome through the Rust CLI dispatch with the inert runner.
/// Why:
///     The driver's argument arrays,
///     logs,
///     errors and console lines are the main behavioral oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runDriverCases();
/// ```
use crate::check_guest_removal_force_support::check_guest_removal_force_driver_cases::run_driver_cases;

/// What:
///  Replay the captured arm catalog and selection answers.
/// Why:
///  The catalog and selection sentences pin `--arms` behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(selectedArms({ word })).toEqual(expected.arms);
/// ```
#[test]
fn check_guest_removal_force_arms_match_captured_cases() {
    run_arms_cases();
}

/// What:
///  Replay the captured script constants and script bodies.
/// Why:
///  Every script line and quote must match the TypeScript oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(buildScript({ fresh })).toBe(captured.buildScripts[fresh]);
/// ```
#[test]
fn check_guest_removal_force_scripts_match_captured_cases() {
    run_script_cases();
}

/// What:
///  Replay every captured driver command case.
/// Why:
///  The captured driver cases pin the driver's full observable behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of cases) expect(await run(testCase.input)).toEqual(testCase.expected);
/// ```
#[test]
fn check_guest_removal_force_driver_matches_captured_cases() {
    run_driver_cases();
}
