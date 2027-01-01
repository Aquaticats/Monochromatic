//! Replay the captured planted guard fixtures against the Rust port.
//!
//! What:
//!  Loads the committed table and run case files,
//!  runs the ported table checks,
//!  stale-target checker and planted runners through recorded inert hosts,
//!  and compares every normalized answer.
//! Why:
//!  The captured TypeScript behavior is the durable oracle for the port.

use monochromatic_empty_home as _;

/// Import fixture readers,
/// materializers and artifact snapshots.
///
/// What:
///     The support module provides JSON readers,
///     disposable scratch roots and artifact helpers.
///     Its sibling inline helpers in each case module would duplicate the harness.
/// Why:
///     all planted guard replay cases share one support file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { load_fixture, ... } from './planted_guards_test_support.ts';
/// ```
#[path = "planted_guards_cases/planted_guards_test_support.rs"]
mod planted_guards_test_support;

/// Import the inert recorded host for Podman and filesystem effects.
///
/// What:
///     The stand-in answers every call from each case's `standIn` record.
///     Its sibling the production host would run real Podman.
/// Why:
///     replay must not start a container or Podman.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // class RecordedStandInHost implements PlantedGuardHost
/// ```
#[path = "planted_guards_cases/planted_guards_stand_in_host_values.rs"]
mod planted_guards_stand_in_host_values;

/// Import the inert recorded host for Podman and filesystem effects.
///
/// What:
///     The stand-in answers every call from each case's `standIn` record.
///     Its sibling the production host would run real Podman.
/// Why:
///     replay must not start a container or Podman.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // class RecordedStandInHost implements PlantedGuardHost
/// ```
#[path = "planted_guards_cases/planted_guards_stand_in_host.rs"]
mod planted_guards_stand_in_host;

/// Replay the tables and stale-target cases.
///
/// What:
///     Runs the checks that compare family tables,
///     combined order,
///     the actual forty-five source matches and synthetic stale cases.
///     Its sibling a run-case module tests container behavior instead of table correctness.
/// Why:
///     stale entries must be reported before a campaign plants them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await describe({ name: 'plantedControls', children: [...] });
/// ```
#[path = "planted_guards_cases/planted_guards_tables_cases.rs"]
mod planted_guards_tables_cases;

/// Replay the single-control and serial planted runs.
///
/// What:
///     Runs every recorded case through the Rust runner with the inert host.
///     Its sibling table cases check definitions and stale targets.
/// Why:
///     calls,
///     artifacts,
///     console lines,
///     results and errors must match the capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await runPlantedControl(...); await runPlantedControls(...);
/// ```
#[path = "planted_guards_cases/planted_guards_run_cases.rs"]
mod planted_guards_run_cases;
