//! Finds the Git folder and the shared Git folder of a command without starting Git.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `common_directory_of_a_git_directory.rs`:
//!   the common Git directory a worktree's own Git directory belongs to,
//!   read from its `commondir` file.
//! - `ref_name.rs`:
//!   a reference name as the bytes Git printed,
//!   with the spelling each reader of it takes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // finding_the_git_folders/index.ts: one `export * from './file'` per module below.
//! ```
/// The common Git directory a worktree's own Git directory belongs to,
/// read from its `commondir` file.
pub mod common_directory_of_a_git_directory;

/// A reference name as the bytes Git printed,
/// with the spelling each reader of it takes.
pub mod ref_name;
