//! Finds the Git folder and the shared Git folder of a command without starting Git.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `service_work_common_directory.rs`:
//!   the common Git directory a linked worktree's Git directory names,
//!   and whether it belongs to a repository with no main worktree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // finding_the_git_folders/index.ts: one `export * from './file'` per module below.
//! ```
/// The common Git directory a linked worktree's Git directory names,
/// and whether it belongs to a repository with no main worktree.
pub mod service_work_common_directory;
