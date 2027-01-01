//! Puts the corrected files a fix settled on into the worktree,
//! all of them or none:
//! proves each file still holds the bytes the fix read,
//! writes the corrected bytes into a journal inside the Git directory,
//! swaps them in,
//! and puts the displaced bytes back when a file changed under it.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `direct_fix_install_preparing.rs`:
//!   proving every selected file still holds the bytes the fix read,
//!   and writing the corrected bytes into its journal.
//! - `putting_corrections_into_the_private_index.rs`:
//!   installing a direct fix's corrections into the worktree,
//!   all or none.
//!
//! In TS you’d write (pseudocode):
//! ```ts
//! // putting_the_corrected_files_of_a_fix_into_the_worktree/index.ts: one `export * from './file'` per module below.
//! ```
/// Proving every selected file still holds the bytes the fix read,
///  and writing the corrected bytes into its journal.
pub mod direct_fix_install_preparing;

/// Installing a direct fix's corrections into the worktree,
///  all or none.
pub mod putting_corrections_into_the_private_index;
