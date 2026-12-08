//! Asks Git where the repository is and which worktree a command targets.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `git_directory_of_a_pointer_file.rs`:
//!   the Git directory a worktree's `.git` pointer file names,
//!   read by Git's own rule for that file.
//! - `where_the_real_index_lives.rs`:
//!   the landing location a forwarded index writer coordinates with:
//!   the real index and the registry.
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
