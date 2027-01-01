//! Decides whether one worktree is clean enough to copy from:
//! reads its Git directory and index,
//! compares every tracked file with the commit's tree by stat data or by content,
//! matches the attribute lines that could change a file's bytes,
//! and asks Git which untracked files its ignore rules cover.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `worktree_attributes.rs`:
//!   git's attribute-file lexer and pattern matcher over raw bytes,
//! - `worktree_clean_content_attribute_sources.rs`:
//!   the environment and attribute files a content check reads,
//!   and the attributes that convert content.
//! - `worktree_clean_stat_verdicts.rs`:
//!   what a clean check says about one tracked file:
//!   refusals,
//!   recorded stat data and the metadata verdict.
//! - `worktree_clean_untracked_scan.rs`:
//!   the one question the index of a worktree cannot answer:
//!   whether an untracked file is one Git ignores.
//! - `worktree_clean_content_file_helpers.rs`:
//!   the file-state comparison,
//!   streaming SHA-256,
//!   and the change refusal the guarded read uses.
//! - `worktree_clean_content.rs`:
//!   the decision,
//!   by content and without a Git process,
//!   whether a tracked file that its index entry's stat data cannot vouch for (a racily clean entry,
//!   a stale stat) still equals the committed blob.
//! - `worktree_clean_content_stable_reading.rs`:
//!   the guarded read of one tracked file,
//!   and the large-file pointer comparison.
//! - `worktree_clean_tree_walk_held_paths.rs`:
//!   the directory chain a walk keeps,
//!   and the read of one tracked file's stat fields below a held root.
//! - `worktree_clean_tree_walk_by_content.rs`:
//!   the walks that judge a tracked file by its content where the stat data cannot vouch for it.
//! - `worktree_clean_tree_walk.rs`:
//!   the walks of tracked files against the index's recorded stat data,
//!   by metadata or by content.
//! - `worktree_clean_state.rs`:
//!   what a clean check reads before it judges:
//!   the marks of an operation in progress,
//!   what `HEAD` names,
//!   the index with its stat fields and the commit's tree.
//! - `worktree_clean_tracked_proof.rs`:
//!   the tracked-file proof:
//!   every tracked file unchanged by its stat data or by its content,
//!   and the first entry a reset cannot undo.
//! - `worktree_clean_tree_matches_a_branch_commit.rs`:
//!   the tree Git builds from an indexless worktree,
//!   and whether a commit a branch reaches holds that tree.
//! - `worktree_clean_tree_without_index.rs`:
//!   whether a worktree whose registration holds no index is the clean checkout of `HEAD` or a commit a branch reaches,
//!   and the extra non-ignored files of that state.
//! - `worktree_clean.rs`:
//!   whether a worktree is clean enough to copy from or to remove without asking Git,
//!   proven in process.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // deciding_whether_one_worktree_is_clean_enough_to_copy_from/index.ts: one `export * from './file'` per module below.
//! ```
/// Whether a worktree is clean enough to copy from or to remove without asking Git,
/// proven in process.
#[cfg(target_os = "linux")]
pub mod worktree_clean;

/// What a clean check reads before it judges:
/// the marks of an operation in progress,
/// what `HEAD` names,
/// the index with its stat fields and the commit's tree.
#[cfg(target_os = "linux")]
pub mod worktree_clean_state;

/// The tracked-file proof:
/// every tracked file unchanged by its stat data or by its content,
/// and the first entry a reset cannot undo.
#[cfg(target_os = "linux")]
pub mod worktree_clean_tracked_proof;

/// The tree Git builds from an indexless worktree,
/// and whether a commit a branch reaches holds that tree.
#[cfg(target_os = "linux")]
pub mod worktree_clean_tree_matches_a_branch_commit;

/// Whether a worktree whose registration holds no index is the clean checkout of `HEAD` or a commit a branch reaches,
/// and the extra non-ignored files of that state.
#[cfg(target_os = "linux")]
pub mod worktree_clean_tree_without_index;

/// What a clean check says about one tracked file:
/// refusals,
/// recorded stat data and the metadata verdict.
#[cfg(target_os = "linux")]
pub mod worktree_clean_stat_verdicts;

/// The one question the index of a worktree cannot answer:
/// whether an untracked file is one Git ignores.
#[cfg(target_os = "linux")]
pub mod worktree_clean_untracked_scan;

/// The directory chain a walk keeps,
/// and the read of one tracked file's stat fields below a held root.
#[cfg(target_os = "linux")]
pub mod worktree_clean_tree_walk_held_paths;

/// The walks that judge a tracked file by its content where the stat data cannot vouch for it.
#[cfg(target_os = "linux")]
pub mod worktree_clean_tree_walk_by_content;

/// The walks of tracked files against the index's recorded stat data,
/// by metadata or by content.
#[cfg(target_os = "linux")]
pub mod worktree_clean_tree_walk;

pub mod worktree_attributes;

/// The file-state comparison,
/// streaming SHA-256,
/// and the change refusal the guarded read uses.
pub(crate) mod worktree_clean_content_file_helpers;

pub mod worktree_clean_content;

/// The guarded read of one tracked file,
/// and the large-file pointer comparison.
mod worktree_clean_content_stable_reading;

/// The environment and attribute files a content check reads,
/// and the attributes that convert content.
#[cfg(target_os = "linux")]
pub mod worktree_clean_content_attribute_sources;
