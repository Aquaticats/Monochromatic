//! The trash a worktree removal sets aside, its manifest, its ignore rule, and the pass that empties it.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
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
//! - `worktree_trash_ignore_rule.rs`:
//!   whether Git ignores the place a snapshot's trash would be made at in one worktree.
//! - `worktree_trash_exclude_line.rs`:
//!   the repository's own exclude line that keeps a standing trash out of every `git add --all`.
//! - `worktree_trash_hand_over.rs`:
//!   handing a snapshot's trash to the commit service without waiting for it to be emptied.
//! - `worktree_trash_own_manifest.rs`:
//!   the manifest a trash carries inside itself,
//!   written before the swap publishes it,
//!   so a later pass can prove what the trash is without a record.
//! - `worktree_trash_set_aside.rs`:
//!   the trash directory one snapshot's leave-out made and holds open,
//!   the one the stand-in step puts a whole worktree folder into,
//!   the two ways it is made or opened again,
//!   and the moves in and out of it.
//! - `worktree_trash_set_aside_entries.rs`:
//!   the entries a snapshot's leave-out sets aside:
//!   where they go,
//!   how many of them were moved,
//!   and the sweep of another command's stage containers before the rename.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_trash_a_worktree_removal_sets_aside/index.ts: one `export * from './file'` per module below.
//! ```
/// The trash a step sets directories aside into,
/// its two ways of being made or opened again,
/// and the moves in and out of it.
#[cfg(target_os = "linux")]
pub mod worktree_trash_set_aside;

/// The repository's own exclude line that keeps a standing trash out of every `git add --all`.
#[cfg(target_os = "linux")]
pub mod worktree_trash_exclude_line;

/// Handing a snapshot's trash to the commit service without waiting for it to be emptied.
#[cfg(target_os = "linux")]
pub mod worktree_trash_hand_over;

/// Whether Git ignores the place a snapshot's trash would be made at in one worktree.
#[cfg(target_os = "linux")]
pub mod worktree_trash_ignore_rule;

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
