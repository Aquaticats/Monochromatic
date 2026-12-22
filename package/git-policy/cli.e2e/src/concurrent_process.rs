//! What:
//!  The public boundary of the concurrent suite's child-process runner and marker helpers.
//! Why:
//!  Scenario modules import one module path for command records,
//!  running handles,
//!  run helpers,
//!  active-group cleanup and marker waits.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { FixtureCommandError, killActiveGroups, pathExists, readOptionalText, runBytes, runChecked, runProcess, startProcess, waitForMarker } from './process-fixture.ts';
//! ```

/// Export the command record and captured command error.
/// What:
///     `CommandSpec` describes one child and `FixtureCommandError` keeps the TypeScript error shape.
/// Why:
///     Callers build commands and tests inspect the error class name and message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { CommandSpec } from './process-fixture.ts';
/// export { FixtureCommandError } from './process-fixture.ts';
/// ```
pub use crate::concurrent_process_command::{
    CommandSpec,
    FixtureCommandError,
};

/// Export the shared settled-process outcome record.
/// What:
///     `ProcessOutcome` is the ledger's process outcome type.
/// Why:
///     `runProcess` and `RunningProcess::outcome` return the shared record rather than a second copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { ProcessOutcome } from './process-fixture.ts';
/// ```
pub use crate::concurrent_report_ledger_model::ProcessOutcome;

/// Export the process-wide active group cleanup.
/// What:
///     `kill_active_groups` signals every unsettled group and returns the snapshot count.
/// Why:
///     A scenario timeout ends everything the runner started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { killActiveGroups } from './process-fixture.ts';
/// ```
pub use crate::concurrent_process_active_groups::kill_active_groups;

/// Export the running handle and start function.
/// What:
///     `RunningProcess` exposes `pid`,
/// `is_settled`,
/// `kill_group` and async `outcome`,
///     and `start_process` starts one group.
/// Why:
///     Fault injection needs the group handle before waiting for the outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { startProcess } from './process-fixture.ts';
/// export type { RunningProcess, CommandSpec, ProcessOutcome } from './process-fixture.ts';
/// ```
pub use crate::concurrent_process_start::{
    RunningProcess,
    start_process,
};

/// Export the three run helpers.
/// What:
///     `run_process`,
/// `run_checked` and `run_bytes` run one command to settlement.
/// Why:
///     Setup and observation commands share these boundaries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { runBytes, runChecked, runProcess } from './process-fixture.ts';
/// ```
pub use crate::concurrent_process_commands::{
    run_bytes,
    run_checked,
    run_process,
};

/// Export the marker wait result and helpers.
/// What:
///     `MarkerWait`,
/// `path_exists`,
/// `wait_for_marker` and `read_optional_text` observe marker files.
/// Why:
///     Hook barriers and log reads use these helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { pathExists, readOptionalText, waitForMarker } from './process-fixture.ts';
/// ```
pub use crate::concurrent_process_markers::{
    MarkerWait,
    path_exists,
    read_optional_text,
    wait_for_marker,
};
