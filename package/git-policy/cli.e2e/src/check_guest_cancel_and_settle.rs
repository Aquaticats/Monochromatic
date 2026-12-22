//! What:
//!  Reusable Rust port of the guest cancel-and-settle driver.
//! Why:
//!  The driver's option resolution,
//!  path defaults,
//!  script text,
//!  recipe binding,
//!  detached build and arm run,
//!  and whole-run lifecycle are shared by the
//!  `check_guest_cancel_and_settle` executable and captured reference tests.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { options, run, all, steps } from './cancel-and-settle-commands-guest.ts';
//! ```

/// Re-export the driver constants,
/// default paths and script text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './check_guest_cancel_and_settle_scripts';
/// ```
pub use crate::check_guest_cancel_and_settle_scripts::{
    ARM_FINISH_MARGIN_MS,
    ARM_LOG,
    ARM_PULL_LOG,
    ARM_SHELL_LOG,
    ARM_TIMEOUT_MS,
    ARMS,
    BUILD_FINISH_MARGIN_MS,
    BUILD_LOG,
    CHECKOUT,
    CRATE_BUILD_TIMEOUT_MS,
    CRATE_DIR,
    DEFAULT_GUEST_NAME,
    DEFAULT_LOG_DIRECTORY_NAME,
    EXPECTED_MARKERS,
    FIXTURE_ROOT,
    OPENZFS_PATH,
    OPENZFS_PREFIX,
    POOL,
    SKIP_WORD,
    arm_script,
    build_script,
    default_log_dir,
    expected_markers,
    guest_recipe_driver_path,
    package_root_from_manifest,
};

/// Re-export option,
/// environment and backend resolution.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './check_guest_cancel_and_settle_options';
/// ```
pub use crate::check_guest_cancel_and_settle_options::{
    CHECK_HOME_ENV_VAR,
    DriverEnvironment,
    DriverInvocation,
    ProcessEnvironment,
    driver_backend_words,
    driver_options_from_command,
    make_log_folder,
    parse_driver_command,
    resolve_driver_invocation,
};

/// Re-export the guest recipe step binding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { runRecipeStep } from './check_guest_cancel_and_settle_recipe';
/// ```
pub use crate::check_guest_cancel_and_settle_recipe::run_recipe_step;

/// Re-export the detached build and arm run step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { run } from './check_guest_cancel_and_settle_run';
/// ```
pub use crate::check_guest_cancel_and_settle_run::run_guest_commands;

/// Re-export step validation,
/// dispatch and lifecycle entry points.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './check_guest_cancel_and_settle_steps';
/// ```
pub use crate::check_guest_cancel_and_settle_steps::{
    DRIVER_LABEL,
    dispatch_driver_step,
    run_driver,
    validate_step_and_make_log_folder,
};
