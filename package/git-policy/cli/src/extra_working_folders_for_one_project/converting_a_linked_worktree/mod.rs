//! Converts a linked worktree into a btrfs subvolume with a journal.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `worktree_convert_arguments.rs`:
//!   the grammar of `git monochromatic-git-policy-cli convert-worktree-to-subvolume`.
//! - `worktree_convert_compare.rs`:
//!   the read-only comparison of the old tree of a conversion with the installed one.
//! - `worktree_convert_filled_stages.rs`:
//!   what a conversion does about a stage container another command is filling below the tree it would swap or delete.
//! - `worktree_convert_remove.rs`:
//!   the removal of the old tree of a conversion beneath a pinned descriptor.
//! - `worktree_convert_candidate.rs`:
//!   the worktree a conversion might change,
//!   read from its `.git` file and the registration that file names,
//!   without starting Git:
//!   its canonical root,
//!   its administrative and common directories,
//!   and the exact bytes of its `.git` file.
//! - `worktree_convert_leftover_stage_record.rs`:
//!   the record,
//!   beside a worktree,
//!   of the objects one conversion may leave at its converting name.
//! - `worktree_convert_unrecorded_stage.rs`:
//!   the empty stage a conversion created and did not record,
//!   and whether the object at the converting name is it.
//! - `worktree_convert_verdict_and_options.rs`:
//!   what one conversion answers,
//!   and what the command asks of it.
//! - `worktree_convert_job.rs`:
//!   one conversion's job:
//!   its candidate,
//!   its converting sibling and its journal,
//!   the stage it makes sure of,
//!   and Git's index lock that it holds.
//! - `worktree_convert_swap_and_removal.rs`:
//!   the swap of the copy into the worktree's place,
//!   the index refresh,
//!   and the removal of the old tree.
//! - `worktree_convert_phases.rs`:
//!   the copy phase of one worktree conversion and its proof.
//! - `worktree_convert_abandon.rs`:
//!   undoing a conversion that did not reach its swap.
//! - `worktree_convert.rs`:
//!   converting a linked worktree that is an ordinary directory into a btrfs subvolume at the same path,
//!   resumably.
//! - `worktree_convert_budget.rs`:
//!   how many conversions one run runs at once,
//!   from the bytes one holds and the ceiling the filesystem's work sets.
//! - `worktree_convert_targets.rs`:
//!   what one run covers and how its worktrees are laid into lanes.
//! - `worktree_convert_each_worktree.rs`:
//!   one worktree's conversion as a job of the blocking pool inside the runner's task.
//! - `worktree_convert_report.rs`:
//!   the lines a run says as its conversions finish,
//!   in input order,
//!   and how many of each kind there were.
//! - `worktree_convert_run_awaiting.rs`:
//!   the run on the runtime:
//!   every worktree a task,
//!   each conversion a job of the blocking pool,
//!   and the summary the run ends with.
//! - `worktree_convert_command.rs`:
//!   `git monochromatic-git-policy-cli convert-worktree-to-subvolume`:
//!   the worktrees to cover and the report.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // converting_a_linked_worktree/index.ts: one `export * from './file'` per module below.
//! ```
/// The record,
/// beside a worktree,
/// of the objects one conversion may leave at its converting name.
pub mod worktree_convert_leftover_stage_record;

/// What one conversion answers,
/// and what the command asks of it.
#[cfg(target_os = "linux")]
pub mod worktree_convert_verdict_and_options;

/// Undoing a conversion that did not reach its swap.
#[cfg(target_os = "linux")]
pub mod worktree_convert_abandon;

/// Converting a linked worktree that is an ordinary directory into a btrfs subvolume at the same path,
/// resumably.
#[cfg(target_os = "linux")]
pub mod worktree_convert;

/// The worktree a conversion might change,
/// read from its `.git` file and the registration that file names,
/// without starting Git.
#[cfg(target_os = "linux")]
pub mod worktree_convert_candidate;

/// One conversion's job:
/// its candidate,
/// its converting sibling and its journal,
/// the stage it makes sure of,
/// and Git's index lock that it holds.
#[cfg(target_os = "linux")]
pub mod worktree_convert_job;

/// The copy phase of one worktree conversion and its proof.
#[cfg(target_os = "linux")]
pub mod worktree_convert_phases;

/// The swap of the copy into the worktree's place,
/// the index refresh,
/// and the removal of the old tree.
#[cfg(target_os = "linux")]
pub mod worktree_convert_swap_and_removal;

/// What a conversion does about a stage container another command is filling below the tree it would swap or delete.
#[cfg(target_os = "linux")]
pub mod worktree_convert_filled_stages;

/// The empty stage a conversion created and did not record,
/// and whether the object at the converting name is it.
#[cfg(target_os = "linux")]
pub mod worktree_convert_unrecorded_stage;

/// The read-only comparison of the old tree of a conversion with the installed one.
#[cfg(target_os = "linux")]
pub mod worktree_convert_compare;

/// The removal of the old tree of a conversion beneath a pinned descriptor.
#[cfg(target_os = "linux")]
pub mod worktree_convert_remove;

/// The grammar of `git monochromatic-git-policy-cli convert-worktree-to-subvolume`.
pub mod worktree_convert_arguments;

/// How many conversions one run of `convert-worktree-to-subvolume` runs at once.
#[cfg(target_os = "linux")]
pub mod worktree_convert_budget;

/// What one run of `convert-worktree-to-subvolume` covers,
/// and how its worktrees are laid into lanes.
#[cfg(target_os = "linux")]
pub mod worktree_convert_targets;

/// One worktree's conversion as a job of the blocking pool inside the runner's task.
#[cfg(target_os = "linux")]
pub mod worktree_convert_each_worktree;

/// The lines a run of `convert-worktree-to-subvolume` says as its conversions finish,
/// in input order.
#[cfg(target_os = "linux")]
pub mod worktree_convert_report;

/// The run of `convert-worktree-to-subvolume` on the runtime,
/// with what it needs besides the line sink.
#[cfg(target_os = "linux")]
pub mod worktree_convert_run_awaiting;

/// `git monochromatic-git-policy-cli convert-worktree-to-subvolume`:
/// the worktrees to cover and the report.
#[cfg(target_os = "linux")]
pub mod worktree_convert_command;
