//! What:
//!  Shared readers,
//!  inert stand-ins and captured-case runners for the removal-force Rust
//!  tests.
//! Why:
//!  The fixture replay needs one disposable case setup,
//!  one fake runner and reporter,
//!  and one runner per fixture document while each test file stays short.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import * as support from './removal-force-support.ts';
//! ```

/// What:
///  In-memory program answers,
///  call recording and console transcript capture.
/// Why:
///  Driver replay starts no real program or guest command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FakeRunner, CapturedReporter } from './stand-in.ts';
/// ```
pub mod check_guest_removal_force_fake_runner;

/// What:
///  The disposable target-folder temporary directory helper.
/// Why:
///  Reference replay and binary caller tests share one automatic removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { freshCase } from './case-folder.ts';
/// ```
pub mod check_guest_removal_force_case_folder;

/// What:
///  Fixture parsing,
///  path normalization and disposable case directory setup.
/// Why:
///  All reference tests share the same placeholders and folder safety.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fixture, materializeText, normalizeValue } from './fixture-support.ts';
/// ```
pub mod check_guest_removal_force_fixture_support;

/// What:
///  The captured arm catalog and selection case replay.
/// Why:
///  One test calls this module to compare every arm answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runArmsCases } from './arms-cases.ts';
/// ```
pub mod check_guest_removal_force_arms_cases;

/// What:
///  The captured script constants and script text replay.
/// Why:
///  One test calls this module to compare every script byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runScriptCases } from './script-cases.ts';
/// ```
pub mod check_guest_removal_force_script_cases;

/// What:
///  The captured driver case replay through the CLI dispatch.
/// Why:
///  One test calls this module to compare every driver outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runDriverCases } from './driver-cases.ts';
/// ```
pub mod check_guest_removal_force_driver_cases;
