//! What:
//! The shadow step's module:
//! its items live in the split-out preparation,
//! preflight,
//! around-cargo and lockfile files,
//! re-exported here so callers keep their paths,
//! and its tests are declared beside them.
//! Why:
//! `shim.rs` decides whether to run cargo;
//! this module keeps the paths callers know while each part is a file a reader can follow alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // shadow-step.ts
//! export * from './shadow-step-preparation';
//! export * from './shadow-step-before-and-after-cargo';
//! ```

/// What the preparation of the step found,
/// split out of this module and re-exported so callers keep their paths.
pub use crate::shadow_step_preparation::{
    OwnedLockBaseFactory,
    Prepared,
    now_millis,
    prepare,
    start_dir,
    trust_base_setup,
};

/// What the shim is told to do,
/// and the decision from what the install step did,
/// split out of this module and re-exported so callers keep their paths.
pub use crate::shadow_step_preflight::{
    Preflight,
    preflight_of,
};

/// The steps before and after cargo,
/// split out of this module and re-exported so callers keep their paths.
pub use crate::shadow_step_before_and_after_cargo::{
    before_cargo,
    warn_after_cargo,
};

/// The manifest-change snapshot and restore,
/// split out of this module and re-exported so callers keep their paths.
pub use crate::shadow_step_manifest_change::{
    ManifestChangeLock,
    Snapshot,
    restore_and_recheck_manifest_change,
    snapshot_manifest_change_lock,
};

/// The unchecked-run lockfile snapshot and restore,
/// split out of this module and re-exported so callers keep their paths.
pub use crate::shadow_step_unchecked_run_lock::{
    UncheckedRunLock,
    restore_unchecked_run_lock,
    snapshot_unchecked_run_lock,
};

/// The `--locked` fallback for the user's command line,
/// split out of this module and re-exported so callers keep their paths.
pub use crate::shadow_step_offline_and_locked::with_locked;

/// Whether the wrapper's own cargo calls carry `--offline`,
/// split out of this module and re-exported so callers keep their paths.
pub(crate) use crate::shadow_step_offline_and_locked::wrapper_offline;

/// What:
/// `#[cfg(test)] mod shadow_step_ignore_guard_tests;` declares the tests in `src/shadow_step_ignore_guard_tests.rs`;
/// the attribute compiles it only for test builds.
/// Why:
/// They pin when `prepare` asks Git whether a crate directory is ignored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // shadow_step_ignore_guard_tests.test.ts, run by the test runner only
/// ```
/// `#[path]` keeps its file beside this one and named for what it holds.
#[cfg(test)]
#[path = "shadow_step_ignore_guard_tests.rs"]
mod shadow_step_ignore_guard_tests;

/// What:
/// `#[cfg(test)] mod shadow_step_tests;` declares the tests in `src/shadow_step_tests.rs`;
/// the attribute compiles it only for test builds (a TS test file that production code never imports).
/// Why:
/// Its header says:
/// "The unit tests of the fallback after a failed install step:"
/// so the behavior of `shadow_step` is pinned where a change shows up as a red test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // shadow_step_tests.test.ts, run by the test runner only
/// ```
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "shadow_step_tests.rs"]
mod shadow_step_tests;
