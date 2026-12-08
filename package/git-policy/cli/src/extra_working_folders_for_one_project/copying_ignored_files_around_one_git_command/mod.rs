//! Runs the ignored-file copy around one forwarded command.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `worktree_landed_ignored_files.rs`:
//!   the ignored entries of a landed worktree that nothing else in the repository holds,
//!   which keep it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // copying_ignored_files_around_one_git_command/index.ts: one `export * from './file'` per module below.
//! ```
/// The ignored entries of a landed worktree that nothing else in the repository holds,
/// which keep it.
pub mod worktree_landed_ignored_files;
