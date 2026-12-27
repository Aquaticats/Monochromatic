//! Holds the names every trash file shares,
//! the directory a worktree's trash stands in,
//! the reference a trash work item carries and the name of the file a trash writes about itself,
//! with the record of a trash's manifest read back through the identity of the file it came from,
//! the exclude line that keeps a standing trash out of every `git add --all`,
//! the manifest a trash carries inside itself,
//! a trash waiting for the commit service,
//! and the manifest of what a leave-out made and moved,
//! as the identities a work item carries and the handler reads back.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `worktree_trash_exclude_line.rs`:
//!   the repository's own exclude line that keeps a standing trash out of every `git add --all`.
//! - `worktree_trash_manifest.rs`:
//!   what a snapshot's leave-out made and moved,
//!   with identities,
//!   as the text a work item carries.
//! - `the_names_and_the_manifest_of_the_trash.rs`:
//!   the names and the two records every trash file shares:
//!   the directory a worktree's trash stands in,
//!   the reference a trash work item carries,
//!   the file a trash writes about itself,
//!   that manifest read back with the identity of its file,
//!   and the trash waiting for the commit service.
//! - `worktree_trash_own_manifest.rs`:
//!   the manifest a trash carries inside itself,
//!   written before the swap publishes it,
//!   so a later pass can prove what the trash is without a record.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_names_a_trash_shares_and_the_manifest_it_records/index.ts: one `export * from './file'` per module below.
//! ```
/// The repository's own exclude line that keeps a standing trash out of every `git add --all`.
#[cfg(target_os = "linux")]
pub mod worktree_trash_exclude_line;

/// What a snapshot's leave-out made and moved,
/// with identities,
/// as the text a work item carries.
#[cfg(target_os = "linux")]
pub mod worktree_trash_manifest;

/// The names and the two records every trash file shares:
/// the directory a worktree's trash stands in,
/// the reference a trash work item carries,
/// the file a trash writes about itself,
/// that manifest read back,
/// and the trash waiting for the commit service.
#[cfg(target_os = "linux")]
pub mod the_names_and_the_manifest_of_the_trash;

/// The manifest a trash carries inside itself,
/// written before the swap publishes it,
/// so a later pass can prove what the trash is without a record.
#[cfg(target_os = "linux")]
pub mod worktree_trash_own_manifest;
