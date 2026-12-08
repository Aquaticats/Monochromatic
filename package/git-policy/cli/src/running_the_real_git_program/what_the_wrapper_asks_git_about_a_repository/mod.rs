//! Asks Git where the repository is and which worktree a command targets.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `asking_git_which_worktree_this_is.rs`:
//!   repository and worktree identity as reported by real Git.
//! - `git_directory_of_a_pointer_file.rs`:
//!   the Git directory a worktree's `.git` pointer file names,
//!   read by Git's own rule for that file.
//! - `where_the_real_index_lives.rs`:
//!   the landing location a forwarded index writer coordinates with:
//!   the real index and the registry.
//! - `worktree_command_facts.rs`:
//!   the plain facts of one worktree command that several folders pass around.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // what_the_wrapper_asks_git_about_a_repository/index.ts: one `export * from './file'` per module below.
//! ```
/// The Git directory a worktree's `.git` pointer file names,
/// read by Git's own rule for that file.
pub mod git_directory_of_a_pointer_file;

/// The landing location a forwarded index writer coordinates with:
///  the real index and the registry.
pub mod where_the_real_index_lives;

/// Repository and worktree identity as reported by real Git.
pub mod asking_git_which_worktree_this_is;

/// The plain facts of one worktree command that several folders pass around:
///  what a forwarded run must copy,
///  and the plans of a `git worktree add` and a `git worktree remove`.
pub mod worktree_command_facts;
