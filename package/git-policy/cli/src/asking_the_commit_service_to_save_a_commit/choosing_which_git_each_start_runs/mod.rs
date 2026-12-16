//! Chooses the real Git a start runs:
//! the search of PATH that skips this wrapper,
//! the record the commit service leaves beside its socket,
//! and the one resolution that falls back to that record and says why.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `real_git_record.rs`:
//!   the record of the real Git a worktree's commit service runs:
//!   one line beside the socket the service listens at,
//!   named `<instance>.git`,
//!   written by the server when it starts,
//!   and read by the wrapper where `PATH` offers no real Git.
//!
//! - `real_git.rs`:
//!   the candidates the search weighs,
//!   the verdict when none of them can act as Git,
//!   and the words that verdict is printed with.
//!
//! - `real_git_the_search_of_path.rs`:
//!   find the real Git executable on PATH without ever selecting this wrapper:
//!   the candidates in order,
//!   and the first one that is not this wrapper.
//!
//! - `real_git_resolution.rs`:
//!   the one resolution of the real Git that every start uses:
//!   the first real Git on `PATH`,
//!   otherwise the Git a worktree's commit service records beside its socket,
//!   or,
//!   for a service an earlier release's unit names,
//!   the Git that unit records,
//!   with a notice.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // choosing_which_git_each_start_runs/index.ts: one `export * from './file'` per module below.
//! ```
/// The candidates of the PATH search and the verdict when none of them can act as Git.
pub mod real_git;

/// PATH resolution of the real Git executable.
pub mod real_git_the_search_of_path;

/// The record of the real Git a worktree's commit service runs,
/// beside the socket,
/// and the unit text an earlier release's service records it in,
/// both read as the fallback when `PATH` offers none.
pub mod real_git_record;

/// The one resolution of the real Git every start uses:
/// `PATH`,
/// then the Git a record names.
pub mod real_git_resolution;
