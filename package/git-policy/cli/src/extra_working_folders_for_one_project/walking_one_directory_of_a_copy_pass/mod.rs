//! Walks one directory of the pass that makes a copy match its source:
//! opens the destination,
//! lists the source,
//! deletes what the deletion pass removes,
//! hands each source entry to the step that copies it,
//! and forgets a folder that held only another command's stage container.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `subvolume_sync_directory_visit.rs`:
//!   the walk of one directory of a tree pass,
//!   and the test-only callback a control installs at it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // walking_one_directory_of_a_copy_pass/index.ts: one `export * from './file'` per module below.
//! ```
/// The walk of one directory of a tree pass,
/// and the test-only callback a control installs at it.
#[cfg(target_os = "linux")]
pub mod subvolume_sync_directory_visit;
