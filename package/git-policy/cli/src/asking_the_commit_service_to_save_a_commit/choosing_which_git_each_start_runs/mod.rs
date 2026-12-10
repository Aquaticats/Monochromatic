//! Chooses the real Git a start runs: the search of PATH that skips this wrapper, the record the commit service leaves beside its socket, and the one resolution that falls back to that record and says why.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // choosing_which_git_each_start_runs/index.ts: one `export * from './file'` per module below.
//! ```
/// PATH resolution of the real Git executable.
pub mod real_git;

/// The record of the real Git a worktree's commit service runs,
/// beside the socket,
/// and the unit text an earlier release's service records it in,
/// both read as the fallback when `PATH` offers none.
pub mod real_git_record;

/// The one resolution of the real Git every start uses:
/// `PATH`,
/// then the Git a record names.
pub mod real_git_resolution;
