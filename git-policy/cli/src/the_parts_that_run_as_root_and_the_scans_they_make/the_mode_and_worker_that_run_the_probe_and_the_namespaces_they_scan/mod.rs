//! Holds the `start-probe` mode that enforces the one deadline and writes the finished record under `/run`,
//! the worker it forks to make the probe's mounts in a private namespace and report each arm on its status pipe,
//! and the scans those two make of this process's own mount namespace and of every other namespace that lists the probe's ZFS source.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `probe_namespace_scan.rs`:
//!   the scan's grouping,
//!   its source match and its two comparisons.
//! - `probe_worker_holder_scans.rs`:
//!   the two holder requests and the scans' comparisons.
//! - `probe_worker.rs`:
//!   what the fork hands the worker,
//!   and arms 1 to 5,
//!   the scans,
//!   arm 8's fork and the teardown.
//! - `probe_mode.rs`:
//!   the mode itself and its one deadline.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const status = gitWorktreeCloneMountHandler.run(['start-probe']); // the mode writes /run/git-worktree-clone-mount-probe/result
//! ```
/// The mode itself.
pub mod probe_mode;

/// The scan's grouping and its comparisons.
pub mod probe_namespace_scan;

/// The worker's arms.
pub mod probe_worker;

/// The two holder requests and the scans' comparisons.
pub mod probe_worker_holder_scans;

/// The mode the handler runs.
pub use probe_mode::ProbeMode;
