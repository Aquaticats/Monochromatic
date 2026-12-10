//! Reads the Git directory a worktree's .git pointer file names,
//! by Git's own rule for that file:
//! the eight bytes it checks,
//! every carriage return and line feed it strips at the end,
//! and a directory name that is no text.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `git_directory_of_a_pointer_file.rs`:
//!   the Git directory a worktree's `.git` pointer file names,
//!   read by Git's own rule for that file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reading_the_git_directory_a_pointer_file_names/index.ts: one `export * from './file'` per module below.
//! ```
/// The Git directory a worktree's `.git` pointer file names,
/// read by Git's own rule for that file.
pub mod git_directory_of_a_pointer_file;
