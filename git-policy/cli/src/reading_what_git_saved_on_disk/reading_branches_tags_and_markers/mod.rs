//! Reads branches,
//! tags and the markers of a merge or rebase in progress.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `operation_in_progress.rs`:
//!   the operation in progress and the conflicted paths.
//! - `ref_file_answers.rs`:
//!   files-backend ref reads that answer without a Git process or decline.
//! - `refs_in_files.rs`:
//!   in-process repository reads:
//!   the files ref storage,
//!   one ref by name,
//!   a symbolic chain and the list of all refs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reading_branches_tags_and_markers/index.ts: one `export * from './file'` per module below.
//! ```
/// The operation in progress and the conflicted paths.
pub mod operation_in_progress;

/// Files-backend ref reads that answer without a Git process or decline.
pub mod ref_file_answers;

/// In-process repository reads:
/// the files ref storage,
/// one ref by name,
/// a symbolic chain and the list of all refs.
#[cfg(unix)]
pub mod refs_in_files;
