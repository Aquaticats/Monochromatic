//! Runs the Git LFS step before a push a person typed:
//! the check that git-lfs can start,
//! the plan of what the upload sends,
//! and the upload itself,
//! with the caller's own streams.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `lfs_interactive.rs`:
//!   the Git LFS step before a push the caller typed:
//!   pre-check,
//!   plan and upload with the caller's streams.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // running_the_typed_push_upload_on_the_persons_own_terminal/index.ts: one `export * from './file'` per module below.
//! ```
/// The Git LFS step before a push the caller typed:
/// pre-check,
/// plan and upload with the caller's streams.
pub mod lfs_interactive;
