//! Answers two questions about names Git's own records carry:
//! which Git folder a worktree's own Git folder belongs to,
//! read from the `commondir` file and answered with the folder itself when a Git directory has none,
//! and a branch,
//! tag or other reference name kept as the bytes Git printed,
//! with the spelling a person reads and the one a command line takes.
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
//! // what_a_commondir_file_says_and_a_ref_name_as_git_printed_it/index.ts: one `export * from './file'` per module below.
//! ```
/// The common Git directory a worktree's own Git directory belongs to,
/// read from its `commondir` file.
pub mod common_directory_of_a_git_directory;

/// A reference name as the bytes Git printed,
/// with the spelling each reader of it takes.
pub mod ref_name;
