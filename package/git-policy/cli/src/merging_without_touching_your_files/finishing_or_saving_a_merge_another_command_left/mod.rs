//! Finishes or discards a merge whose process died,
//! saves a merge the checkout could not take when it was made so that the next command lands it,
//! and carries the person's own bytes back into every path a merge touched.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `merge_isolation_recovery_install_changed_after_judging.rs`:
//!   the refusal for a merge whose files changed after it judged them.
//! - `merge_isolation_recovery_install.rs`:
//!   the write of a merge into the index and the worktree,
//!   and what it does when the checkout changed under it.
//! - `merge_isolation_recovery_steps.rs`:
//!   the steps shared by the recovery of an interrupted merge and the settling of a moved branch.
//! - `merge_isolation_recovery_reads.rs`:
//!   what the recovery of a merge reads to decide whose checkout this is and whether it began.
//! - `checking_whether_a_merge_landed_in_the_branch.rs`:
//!   whether a merge whose commit and carried work a record names is already in the branch.
//! - `merge_isolation_handing_over_finished_merges.rs`:
//!   the push record a merge's branch owes before the merge's record goes,
//!   and the hand-over of every merge a recovery put on its branch.
//! - `merge_isolation_recovery_cleanup.rs`:
//!   the records and side refs a settled merge leaves behind:
//!   the dropping of the ref that kept a capture,
//!   the dropping of a side ref and then of the record,
//!   and the refusal that carries whether it began.
//! - `merge_isolation_moved_head_entries.rs`:
//!   what the moved head holds for the merge's paths,
//!   and the ending of a merge that left nothing of itself in the checkout.
//! - `merge_isolation_moved.rs`:
//!   the settling of an isolated merge whose branch moved while it was prepared or applied.
//! - `merge_isolation_recovery_carry.rs`:
//!   the person's own work a merge carries,
//!   across the two moves a recovery can make.
//! - `merge_isolation_recovery_a_merge_the_branch_already_names.rs`:
//!   the settle of a merge the branch already names:
//!   the person's own work in its paths is merged with it,
//!   and the record goes only once every byte of theirs is back.
//! - `merge_isolation_keep_a_saved_merge_on_a_side_ref.rs`:
//!   keeping a saved merge's commit on a side reference,
//!   so the record that names it outlives garbage collection.
//! - `merge_isolation_recovery_put_back_saving.rs`:
//!   keeping a merge on a side ref before its install is put back,
//!   and what its record and side ref say.
//! - `merge_isolation_recovery_put_back.rs`:
//!   putting a merge's install back when a reference lock refuses the branch write.
//! - `merge_isolation_recovery_put_back_before_settle.rs`:
//!   finishing an interrupted putting back before any lock wait.
//! - `merge_isolation_recovery_complete.rs`:
//!   finishing a merge from its record:
//!   the install and the branch move,
//!   with the checks it needs.
//! - `merge_isolation_recovery_the_evidence_of_an_install.rs`:
//!   what this worktree already holds of a merge,
//!   read once before anything can refuse,
//!   and whether it says the merge began.
//! - `merge_isolation_recovery_a_checkout_for_another_branch.rs`:
//!   what a recovery does when this worktree has another branch checked out:
//!   a merge nothing installed is discarded,
//!   and one with something in this checkout is refused.
//! - `merge_isolation_recovery_the_merge_tree_made_again.rs`:
//!   the merge tree a later command computes for a parked merge,
//!   rebuilding built files when a parked merge conflicts only on them.
//! - `merge_isolation_recovery_saved_merge_helpers.rs`:
//!   the small answers about a commit object's bytes and the note a decision logs.
//! - `merge_isolation_recovery_saved_merge_made_again.rs`:
//!   a parked merge made again on the head the branch now names.
//! - `merge_isolation_recovery_parked_conflict.rs`:
//!   what a later command does with a merge parked because it conflicted:
//!   drop it when its branch is gone or already contained,
//!   and land it once the branch merges cleanly.
//! - `stopped_merge_git_runs.rs`:
//!   real Git run for a stopped merge beside staged files,
//!   and the listings read from it.
//! - `merge_isolation_recovery_a_branch_that_moved.rs`:
//!   what a recovery does when the branch is not at the commit the merge was computed on.
//! - `merge_isolation_recovery_settle_awaiting.rs`:
//!   the awaited settling of a merge known not to be running,
//!   from the same evidence the synchronous face reads.
//! - `merge_isolation_recovery.rs`:
//!   the faces that reach the settling,
//!   and recovery of an isolated merge whose process died.
//! - `merge_isolation_recovery_records_saved_twice.rs`:
//!   the first record of a saved merge that still stands beside the saved one,
//!   removed before either is settled.
//! - `merge_isolation_recovery_records.rs`:
//!   the intent records a recovery walks,
//!   and the settling of each one nobody owns any more.
//! - `merge_isolation_apply_save.rs`:
//!   the merge a command saves for a later one:
//!   its commit on a side ref,
//!   the record that names it,
//!   and the line the person reads.
//! - `merge_isolation_save_behind_an_installing_merge.rs`:
//!   the merge a command saves because another merge is installing in the same worktree.
//! - `merge_isolation_recovery_before_the_merge.rs`:
//!   the merges a dead process left,
//!   finished or discarded before this merge reads the checkout.
//! - `stopped_merge_put_in_place.rs`:
//!   the private Git directory of such a merge and the steps that put it into the worktree.
//! - `stopped_merge_left_by_a_dead_process.rs`:
//!   what a later command finishes or discards of such a merge.
//! - `stopped_merge_claim_the_name.rs`:
//!   the claim of the worktree's one name for such a merge,
//!   and the removal of what never claimed it.
//! - `stopped_merge_take_the_index_lock.rs`:
//!   the taking of the worktree's index lock for such a merge.
//! - `merge_stopped_on_a_conflict_beside_staged_work.rs`:
//!   a conflicting merge stopped in the worktree as Git stops one,
//!   beside files staged that it does not write.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // finishing_or_saving_a_merge_another_command_left/index.ts: one `export * from './file'` per module below.
//! ```
/// What the moved head holds for the merge's paths,
/// and the ending of a merge that left nothing of itself in the checkout.
pub mod merge_isolation_moved_head_entries;

/// The settling of an isolated merge whose branch moved while it was prepared or applied.
pub mod merge_isolation_moved;

/// Recovery of an isolated merge whose process died.
pub mod merge_isolation_recovery_settle_awaiting;

/// The faces that reach the settling of a failed merge,
/// and recovery of an isolated merge whose process died.
pub mod merge_isolation_recovery;

/// The intent records a recovery walks,
/// and what a command is told about each.
pub mod merge_isolation_recovery_records;

/// The first record of a saved merge that a kill or an earlier release left beside the saved one.
pub mod merge_isolation_recovery_records_saved_twice;

/// The push of every merge a recovery put on its branch.
pub mod merge_isolation_handing_over_finished_merges;

/// The person's own work a merge carries,
/// across the two moves a recovery can make.
pub mod merge_isolation_recovery_carry;

/// Putting a merge's install back when a reference lock refuses the branch write.
pub mod merge_isolation_recovery_put_back_before_settle;

pub mod merge_isolation_recovery_put_back_saving;

pub mod merge_isolation_recovery_put_back;

/// The steps shared by the recovery of an interrupted merge and the settling of a moved branch.
pub mod merge_isolation_recovery_steps;

/// The write of a merge into the index and the worktree,
/// and what it does when the checkout changed under it.
pub mod merge_isolation_recovery_install_changed_after_judging;

pub mod merge_isolation_recovery_install;

/// Finishing a merge from its record:
/// the install and the branch move,
/// with the checks it needs.
pub mod merge_isolation_recovery_complete;

/// The settle of a merge the branch already names:
/// the person's own work in its paths is merged with it,
/// and the record goes only once every byte of theirs is back.
pub mod merge_isolation_recovery_a_merge_the_branch_already_names;

/// What this worktree already holds of a merge,
/// read once before anything can refuse,
/// and whether it says the merge began.
pub mod merge_isolation_recovery_the_evidence_of_an_install;

/// What a recovery does when this worktree has another branch checked out:
/// a merge nothing installed is discarded,
/// and one with something in this checkout is refused.
pub mod merge_isolation_recovery_a_checkout_for_another_branch;

/// What a recovery does when the branch is not at the commit the merge was computed on.
pub mod merge_isolation_recovery_a_branch_that_moved;

/// The merge tree a later command computes for a saved or parked merge,
/// rebuilding built files when a parked merge conflicts only on them.
pub mod merge_isolation_recovery_the_merge_tree_made_again;

/// A parked merge made again on the head the branch now names.
pub mod merge_isolation_recovery_saved_merge_helpers;

pub mod merge_isolation_recovery_saved_merge_made_again;

/// What a later command does with a merge parked because it conflicted.
pub mod merge_isolation_recovery_parked_conflict;

/// What the recovery of a merge reads to decide whose checkout this is and whether it began.
pub mod merge_isolation_recovery_reads;

/// Whether a merge whose commit and carried work a record names is already in the branch.
pub mod checking_whether_a_merge_landed_in_the_branch;

/// The records and side refs a settled merge leaves behind,
/// and the refusal that carries whether it began.
pub mod merge_isolation_recovery_cleanup;

/// The merges a dead process left,
/// finished or discarded before this merge reads the checkout.
pub mod merge_isolation_recovery_before_the_merge;
pub mod merge_stopped_on_a_conflict_beside_staged_work;
/// The claim of the one name a worktree has for a stopped merge beside staged files.
pub mod stopped_merge_claim_the_name;
/// Real Git run for a stopped merge beside staged files.
pub mod stopped_merge_git_runs;
/// What a dead process left of a stopped merge beside staged files.
pub mod stopped_merge_left_by_a_dead_process;
/// The steps that put a stopped merge beside staged files in place.
pub mod stopped_merge_put_in_place;
/// The taking of the worktree's index lock for a stopped merge beside staged files.
mod stopped_merge_take_the_index_lock;

/// Keeping a saved merge's commit on a side reference.
pub mod merge_isolation_keep_a_saved_merge_on_a_side_ref;

/// The merge a command saves for a later one:
/// its commit on a side ref,
/// the record that names it,
/// and the line the person reads.
pub mod merge_isolation_apply_save;

/// The merge a command saves because another merge is installing in the same worktree.
pub mod merge_isolation_save_behind_an_installing_merge;
