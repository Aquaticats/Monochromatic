//! Reads branches, tags and the markers of a merge or rebase in progress.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `operation_in_progress.rs`:
//!   the operation in progress and the conflicted paths.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reading_branches_tags_and_markers/index.ts: one `export * from './file'` per module below.
//! ```
/// The operation in progress and the conflicted paths.
pub mod operation_in_progress;
