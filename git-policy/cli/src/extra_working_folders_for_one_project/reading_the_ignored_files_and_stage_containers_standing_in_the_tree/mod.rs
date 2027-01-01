//! Reads,
//! before the command acts on a tree,
//! which ignored entries only that worktree holds and which stage containers a live command is still filling,
//! so a removal keeps the person's own files and a conversion never steps into another command's work.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `worktree_copy_stages_being_filled.rs`:
//!   the stage containers a live command is filling that stand below a tree,
//!   read from the claims beside the journals.
//! - `an_ignored_file_unchanged_since_a_second.rs`:
//!   whether nothing changed a file of a worktree,
//!   or moved a folder above it,
//!   since the add's snapshot was taken.
//! - `worktree_landed_ignored_file_memory.rs`:
//!   the service's memory of regular-file comparisons,
//!   keyed by both files' identities,
//!   bounded and forgetting worktrees that are gone.
//! - `worktree_landed_ignored_file_comparisons.rs`:
//!   the remembered comparison and the fresh one a removal makes.
//! - `worktree_landed_ignored_kept_trash_files.rs`:
//!   the files a worktree add set aside into its trash because somebody wrote them during the fill,
//!   which count as work in the worktree as the ignored files do.
//! - `worktree_landed_ignored_files.rs`:
//!   the ignored entries of a landed worktree that nothing else in the repository holds,
//!   which keep it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reading_the_ignored_files_and_stage_containers_standing_in_the_tree/index.ts: one `export * from './file'` per module below.
//! ```
/// Whether nothing changed a file of a worktree,
/// or moved a folder above it,
/// since a given second.
pub(crate) mod an_ignored_file_unchanged_since_a_second;

/// The service's memory of regular-file comparisons,
/// keyed by both files' identities,
/// bounded and forgetting worktrees that are gone.
pub(crate) mod worktree_landed_ignored_file_memory;

/// The remembered comparison and the fresh one a removal makes.
pub(crate) mod worktree_landed_ignored_file_comparisons;

/// The files a worktree add set aside into its trash because somebody wrote them during the fill,
/// which count as work in the worktree as the ignored files do.
pub(crate) mod worktree_landed_ignored_kept_trash_files;

/// The ignored entries of a landed worktree that nothing else in the repository holds,
/// which keep it.
pub mod worktree_landed_ignored_files;

/// The stage containers a live command is filling that stand below a tree,
/// read from the claims beside the journals.
#[cfg(unix)]
pub mod worktree_copy_stages_being_filled;
