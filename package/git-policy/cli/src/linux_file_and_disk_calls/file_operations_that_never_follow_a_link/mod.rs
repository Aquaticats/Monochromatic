//! File operations relative to an open folder that never follow a link.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `removing_a_folder_tree_below_a_held_parent_folder.rs`:
//!   removal of a directory tree beneath a held parent handle,
//!   never following a link.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // file_operations_that_never_follow_a_link/index.ts: one `export * from './file'` per module below.
//! ```
/// Removal of a directory tree beneath a held parent handle,
/// never following a link.
#[cfg(target_os = "linux")]
pub mod removing_a_folder_tree_below_a_held_parent_folder;
