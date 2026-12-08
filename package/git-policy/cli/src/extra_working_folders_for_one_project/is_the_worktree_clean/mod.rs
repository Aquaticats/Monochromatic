//! Decides without Git whether a worktree is clean enough to copy from or remove.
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
//! - `worktree_clean_content.rs`:
//!   the decision,
//!   by content and without a Git process,
//!   whether a tracked file that its index entry's stat data cannot vouch for (a racily clean entry,
//! - `worktree_clean_content_attribute_file_identity.rs`:
//!   which file a name holds,
//!   as its device and inode.
//! - `worktree_clean_content_attribute_bytes.rs`:
//!   the bytes of one attributes file,
//!   up to the room the caller's bound leaves.
//! - `worktree_clean_content_attribute_reading.rs`:
//!   the reading of one attributes file,
//!   at an absolute path or below the root.
//! - `worktree_clean_content_attribute_configuration.rs`:
//!   where Git takes the attributes files that apply whatever the path is.
//! - `worktree_clean_content_attributes.rs`:
//!   which attribute files apply to one path,
//!   and what the decision does with the answer.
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
//! - `worktree_clean.rs`:
//!   whether a worktree is clean enough to copy from or to remove without asking Git,
//!   proven in process.
//! - `worktree_clean_a_removals_proof.rs`:
//!   the cleanliness proof a removal makes,
//!   which reads through the marks of a bisect and a stopped rebase and judges a worktree whose
//!   `HEAD` names no commit by what that state leaves readable.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // is_the_worktree_clean/index.ts: one `export * from './file'` per module below.
//! ```
/// Whether a worktree is clean enough to copy from or to remove without asking Git,
/// proven in process.
#[cfg(target_os = "linux")]
pub mod worktree_clean;

/// The cleanliness proof a removal makes,
/// which reads through the marks of a bisect and a stopped rebase and judges a worktree whose
/// `HEAD` names no commit by what that state leaves readable.
#[cfg(target_os = "linux")]
pub mod worktree_clean_a_removals_proof;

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

pub mod worktree_clean_content;

/// Which file a name holds,
/// as its device and inode.
pub mod worktree_clean_content_attribute_file_identity;

/// The bytes of one attributes file,
/// up to the room the caller's bound leaves.
pub mod worktree_clean_content_attribute_bytes;

/// The reading of one attributes file,
/// at an absolute path or below the root.
pub mod worktree_clean_content_attribute_reading;

/// Where Git takes the attributes files that apply whatever the path is.
pub mod worktree_clean_content_attribute_configuration;

/// Which attribute files apply to one path,
/// and what the decision does with the answer.
pub mod worktree_clean_content_attributes;

/// The environment and attribute files a content check reads,
/// and the attributes that convert content.
#[cfg(target_os = "linux")]
pub mod worktree_clean_content_attribute_sources;
