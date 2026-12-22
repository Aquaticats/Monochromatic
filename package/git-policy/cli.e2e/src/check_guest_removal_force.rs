//! What:
//!  The reusable removal-force guest driver module:
//!  its arm catalog,
//!  script builders,
//!  clap grammar,
//!  options and backend resolution,
//!  run steps and CLI dispatch.
//! Why:
//!  The Rust binary and integration tests import one module that re-exports the
//!  driver's typed surface while the implementation stays in flat prefixed
//!  sibling modules.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { REMOVAL_FORCE_ARMS, armScript, buildScript, selectedArms } from './removal-force-guest.ts';
//! ```

/// Import the arm catalog and selection helpers for re-export.
/// What:
///     `RemovalForceArm`,
/// `REMOVAL_FORCE_ARMS`,
/// `filterset_of`,
/// `markers_of` and `selected_arms` form the arm table's public surface.
/// Why:
///     Callers read the catalog and compute selections through this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './removal-force-guest-arms.ts';
/// ```
pub use crate::check_guest_removal_force_arms::{
    REMOVAL_FORCE_ARMS,
    RemovalForceArm,
    filterset_of,
    markers_of,
    selected_arms,
};

/// Import the script constants and builders for re-export.
/// What:
///     `ARM_LOG`,
/// `CRATE_DIR`,
/// `SKIP_WORD`,
/// `ArmPool`,
/// `THE_POOLS`,
///     `arm_script` and `build_script` form the script module's public surface.
/// Why:
///     Callers and tests compare the exact scripts and constants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './removal-force-guest-arm-scripts.ts';
/// ```
pub use crate::check_guest_removal_force_arm_scripts::{
    ARM_LOG,
    ArmPool,
    CRATE_DIR,
    SKIP_WORD,
    THE_POOLS,
    arm_script,
    build_script,
};

/// Import the CLI dispatch and its environment and step types for re-export.
/// What:
///     `RemovalForceCliEnvironment`,
/// `RemovalForceStep`,
///     `run_removal_force_command` and `run_removal_force_cli` are the entry
///     points this module publishes.
/// Why:
///     The binary and caller tests run the same dispatch function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { options, build, arm, all } from './removal-force-guest.ts';
/// ```
pub use crate::check_guest_removal_force_cli::{
    RemovalForceCliEnvironment,
    RemovalForceStep,
    run_removal_force_cli,
    run_removal_force_command,
};

/// Import the clap command and parser for re-export.
/// What:
///     `RemovalForceCommand` and `parse_removal_force_command` expose the
///     documented command line grammar.
/// Why:
///     The binary parses with clap and tests cover rejected grammar inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { Options } from './removal-force-guest.ts';
/// ```
pub use crate::check_guest_removal_force_command::{
    RemovalForceCommand,
    parse_removal_force_command,
};

/// Import the options constants,
/// defaults and resolution for re-export.
/// What:
///     The timeout and log constants,
///     defaults,
///     path builders and resolved option records are this driver's options
///     surface.
/// Why:
///     The binary and tests read the same captured bounds and defaults.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { defaultLogDirectory } from './removal-force-guest.ts';
/// ```
pub use crate::check_guest_removal_force_options::{
    ARM_FINISH_MARGIN_MS,
    ARM_SHELL_LOG,
    ARM_TIMEOUT_MS,
    BUILD_FINISH_MARGIN_MS,
    BUILD_LOG,
    CRATE_BUILD_TIMEOUT_MS,
    DEFAULT_GUEST_NAME,
    DEFAULT_LOG_DIRECTORY_NAME,
    RUN_LABEL,
    RemovalForceOptions,
    ResolvedRemovalForceOptions,
    default_log_directory,
    package_root_above_crate,
    resolve_removal_force_options,
};

/// Import the reusable run context for re-export.
/// What:
///     `RemovalForceRun` holds one run's resolved values,
///     prepared marks and injected runner.
/// Why:
///     A caller that wants direct step methods builds this context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { build, arm, all } from './removal-force-guest.ts';
/// ```
pub use crate::check_guest_removal_force_steps::RemovalForceRun;
