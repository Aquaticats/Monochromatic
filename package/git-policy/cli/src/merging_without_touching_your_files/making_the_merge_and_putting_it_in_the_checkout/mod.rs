//! Makes the merge the index would have refused:
//! reads the branch and the merge settings,
//! runs the checks on the paths it changes,
//! works out the merge tree,
//! hands on the message,
//! the capture of a person's work and the merge commit,
//! moves the checkout with Git's own two-way update,
//! which keeps every file the merge does not change,
//! and settles a step that stopped.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `merge_isolation_version_rises_tree.rs`:
//!   the scratch tree and private index that rewrite a merge tree with raised package manifests.
//! - `merge_isolation_version_rises_tracked_mode.rs`:
//!   the planner's mode for one candidate mode.
//! - `merge_isolation_version_rises.rs`:
//!   the version rises of registry packages whose shipped content changed in a merge on main.
//! - `merge_isolation_apply_moved.rs`:
//!   what a landed merge does when its branch moved while its own carry ran:
//!   the person's work is merged with the branch as it is now.
//! - `merge_isolation_apply_stops_moved_branch.rs`:
//!   the settle of the record of a round that met a moved branch,
//!   and that round's ending.
//! - `merge_isolation_apply_stops.rs`:
//!   what a step of an isolated merge that stopped means for the command's ending,
//!   and what a clear that met newer bytes does about them.
//! - `merge_isolation_apply_before_writing.rs`:
//!   what the start of an isolated merge's apply does when another live merge holds this worktree's install mark.
//! - `merge_isolation_apply_finished_report.rs`:
//!   the report an applied isolated merge ends with.
//! - `merge_isolation_apply_finishes_the_record.rs`:
//!   what an applied isolated merge writes down and drops once its carried work has ended.
//! - `merge_isolation_apply.rs`:
//!   the writing half of an isolated merge:
//!   the clear of the person's paths,
//!   Git's own update that puts the merge in the checkout,
//!   the carry of their work after it,
//!   and the report the command ends with.
//! - `merge_isolation_round_stop_beside_staged_files.rs`:
//!   the ending of a round whose conflict stops in the worktree beside staged files.
//! - `merge_isolation_round_writes.rs`:
//!   what one round of an isolated merge writes of its merge,
//!   once the paths it changes are judged:
//!   the message it carries,
//!   the capture of the person's own work,
//!   the merge commit,
//!   and the update that puts it in the checkout.
//! - `merge_isolation_round_tree_checks_after_the_rises.rs`:
//!   the checks that run on a merge tree after the version rises rewrite it.
//! - `saved_merge_made_again_questions.rs`:
//!   what the steps of making a saved merge again share.
//! - `saved_merge_made_again_commit.rs`:
//!   the merge commit of a saved merge worked out again on the moved target.
//! - `saved_merge_made_again_record.rs`:
//!   what becomes of the record after an attempt,
//!   and who is told.
//! - `saved_merge_made_again_capture.rs`:
//!   the captured work with every layer the branch already holds removed.
//! - `saved_merge_made_again_try_again.rs`:
//!   one saved merge whose target moved,
//!   made again from the typed name or left alone with its reason.
//! - `saved_merges_made_again_on_a_moved_target.rs`:
//!   a saved merge whose target moved,
//!   made again before recovery reads its record.
//! - `merge_isolation_round_waiting_for_a_forwarded_command.rs`:
//!   the wait for an open merge before a command this wrapper forwards to native Git.
//! - `merge_isolation_round_what_stands_in_front_of_the_merge.rs`:
//!   the merge shape,
//!   the open merge and an earlier held commit,
//!   all read before the round decides the merge.
//! - `merge_isolation_round_the_two_commits_and_the_editor.rs`:
//!   the two commits,
//!   the settings and the editor choice of one round.
//! - `a_held_commit_ahead_of_the_merge.rs`:
//!   finds a held commit of this branch whose lock still stands before a merge.
//! - `merge_isolation_round.rs`:
//!   one round of an isolated merge:
//!   the branch as it is now,
//!   the settings and the paths it changes,
//!   and the checks that stop it before anything is written.
//! - `merge_isolation.rs`:
//!   a true merge completed in isolation while the index holds staged changes,
//!   read as the entry every merge comes through and the rounds it makes again when the branch moved.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // making_the_merge_and_putting_it_in_the_checkout/index.ts: one `export * from './file'` per module below.
//! ```
/// The scratch tree and private index that rewrite a merge tree with raised package manifests.
pub(crate) mod merge_isolation_version_rises_tree;

/// The planner's mode for one candidate mode.
pub(crate) mod merge_isolation_version_rises_tracked_mode;

/// The version rises of registry packages whose shipped content changed in a merge on main.
pub(crate) mod merge_isolation_version_rises;

/// The ending of a round whose conflict stops in the worktree beside staged files.
pub mod merge_isolation_round_stop_beside_staged_files;

/// What one round of an isolated merge writes of its merge,
/// once the paths it changes are judged.
pub mod merge_isolation_round_writes;

/// A saved merge whose target moved,
/// made again before recovery reads its record.
pub mod saved_merges_made_again_on_a_moved_target;

/// What the steps of making a saved merge again share.
pub(crate) mod saved_merge_made_again_questions;

/// The merge commit of a saved merge worked out again on the moved target.
pub(crate) mod saved_merge_made_again_commit;

/// What becomes of the record of a saved merge after an attempt.
pub(crate) mod saved_merge_made_again_record;

/// The captured work with every layer the branch already holds removed.
pub(crate) mod saved_merge_made_again_capture;

/// One saved merge whose target moved,
/// made again from the typed name or left alone with its reason.
pub(crate) mod saved_merge_made_again_try_again;

/// The checks that run on a merge tree after the version rises rewrite it.
pub mod merge_isolation_round_tree_checks_after_the_rises;

/// The wait for an open merge before a command this wrapper forwards to native Git.
pub mod merge_isolation_round_waiting_for_a_forwarded_command;

/// What stands in front of the merge before it reads the branch's settings and paths.
pub mod merge_isolation_round_what_stands_in_front_of_the_merge;

/// The two commits,
/// the settings and the editor choice of one round.
pub(crate) mod merge_isolation_round_the_two_commits_and_the_editor;

/// Finds a held commit of this branch that still waits for a lock before a merge.
pub(crate) mod a_held_commit_ahead_of_the_merge;

/// One round of an isolated merge:
/// the branch as it is now,
/// the settings and the paths it changes,
/// and the checks that stop it before anything is written.
pub mod merge_isolation_round;

/// A true merge completed in isolation while the index holds staged changes,
/// read as the entry every merge comes through and the rounds it makes again when the branch moved.
pub mod merge_isolation;

/// What the start of an isolated merge's apply does when another live merge holds this worktree's install mark.
pub mod merge_isolation_apply_before_writing;

/// The report an applied isolated merge ends with.
pub mod merge_isolation_apply_finished_report;

/// What an applied isolated merge writes down and drops once its carried work has ended.
pub mod merge_isolation_apply_finishes_the_record;

/// The writing half of an isolated merge:
/// the clear of the person's paths,
/// Git's own update that puts the merge in the checkout,
/// the carry of their work after it,
/// and the report the command ends with.
pub mod merge_isolation_apply;

/// What a step of an isolated merge that stopped means for the command's ending,
/// and what a clear that met newer bytes does about them.
pub mod merge_isolation_apply_stops_moved_branch;

pub mod merge_isolation_apply_stops;

/// What a landed merge does when its branch moved while its own carry ran:
/// the person's work is merged with the branch as it is now.
pub mod merge_isolation_apply_moved;
