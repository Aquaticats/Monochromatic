//! What:
//!  The borrowed values every step of one guest snapshot schedule run reads.
//! Why:
//!  Steps need the selected backend,
//!  the package root used for snapshot copy and the host environment,
//!  and one typed record keeps their parameters short.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // backend, packageRoot and process.env are module-level values in the driver.
//! ```

/// Import the selected backend record.
/// What:
///     `GuestBackend` holds the backend's argument words and hostname rule;
///     the sibling `GuestBackendKind` holds only the tag.
/// Why:
///     Every step names the backend on its `mvm` calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestBackend = { kind, mvmArgumentWords, hostnameOf, ... };
/// ```
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;

/// Import the borrowed path type for the package root.
/// What:
///     `Path` is a borrowed filesystem path view;
///     the sibling `PathBuf` would own a copy the run does not need.
/// Why:
///     Snapshot copying reads entries below the repository package folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from 'node:path';
/// ```
use std::path::Path;

/// Import the environment record that provider record reads take.
/// What:
///     `CheckGuestSnapshotScheduleEnvironment` holds a home path and optional
///     provider record override;
///     the sibling process environment would leak real user state.
/// Why:
///     Tests need a disposable home while production uses the process values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { home: string; providerRecordsOverride?: string };
/// ```
use crate::check_guest_snapshot_schedule_environment::CheckGuestSnapshotScheduleEnvironment;

/// What:
///  The borrowed values one run's steps read.
///  Each field borrows for the run's lifetime because the caller owns the
///  backend,
///  paths and environment.
/// Why:
///  Passing one context record keeps every step signature short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunContext = { backend: GuestBackend; packageRoot: string; environment: NodeJS.ProcessEnv };
/// ```
#[derive(Clone, Copy)]
pub struct CheckGuestSnapshotScheduleRunContext<'context> {
    /// The backend selected from the command line or environment.
    pub backend: &'context GuestBackend,
    /// The repository package root whose wrapper entries a snapshot copies.
    pub package_root: &'context Path,
    /// The host home and provider record override values.
    pub environment: &'context CheckGuestSnapshotScheduleEnvironment,
}
