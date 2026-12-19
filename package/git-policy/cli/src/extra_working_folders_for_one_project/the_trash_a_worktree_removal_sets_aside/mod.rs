//! The trash a worktree removal sets aside,
//! its manifest,
//! its ignore rule,
//! and the pass that empties it.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `worktree_trash_ignore_rule.rs`:
//!   whether Git ignores the place a snapshot's trash would be made at in one worktree.
//! - `worktree_trash_exclude_line.rs`:
//!   the repository's own exclude line that keeps a standing trash out of every `git add --all`.
//! - `worktree_trash_hand_over_words.rs`:
//!   the line a person reads about a trash handed to the commit service.
//! - `worktree_trash_hand_over_stays.rs`:
//!   who empties a trash that stays when the hand-over could not tell the commit service,
//!   and the words for it.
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
//! - `worktree_trash_sweep_containers_in_worktree_folders.rs`:
//!   the sweep of another command's stage containers inside a directory the leave-out moves whole,
//!   visiting only the folders that hold worktrees.
//! - `worktree_trash_set_aside_entries.rs`:
//!   the entries a snapshot's leave-out sets aside:
//!   where they go,
//!   how many of them were moved,
//!   and the checks its sweep applies to them.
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

/// The line a person reads about a trash handed to the commit service.
#[cfg(target_os = "linux")]
pub mod worktree_trash_hand_over_words;

/// Who empties a trash that stays when the hand-over could not tell the commit service,
/// and the words for it.
#[cfg(target_os = "linux")]
mod worktree_trash_hand_over_stays;

/// Handing a snapshot's trash to the commit service without waiting for it to be emptied.
#[cfg(target_os = "linux")]
pub mod worktree_trash_hand_over;

/// Whether Git ignores the place a snapshot's trash would be made at in one worktree.
#[cfg(target_os = "linux")]
pub mod worktree_trash_ignore_rule;

/// The manifest a trash carries inside itself,
/// written before the swap publishes it,
/// so a later pass can prove what the trash is without a record.
#[cfg(target_os = "linux")]
pub mod worktree_trash_own_manifest;
