//! Records an isolated merge and finishes or discards it if the process died.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `merge_isolation_recovery_place.rs`:
//!   where recovery runs Git:
//!   the real Git and its environment,
//!   the directory every command starts in,
//!   and the repository's common Git directory.
//! - `merge_isolation_recovery_record.rs`:
//!   the vocabulary a merge's recovery record is written in:
//!   what a recovery did with one record,
//!   what the checkout and the branch held when an index lock stopped it,
//!   why a merge stopped and whether anything of it was written,
//!   what came of writing its index entries and files,
//!   and the record of one merge that recovery visited.
//! - `merge_isolation_changes.rs`:
//!   the raw differences of an isolated merge and the worktree state of each changed path.
//! - `merge_isolation_journal.rs`:
//!   the durable intent record of an isolated merge,
//!   and whether the process that owns one still runs.
//! - `merge_isolation_recovery_refusals.rs`:
//!   the words a recovery refuses a merge with:
//!   each names the paths,
//!   the record and what the person can do.
//! - `merge_isolation_recovery_index_lock.rs`:
//!   whether the recovery of an interrupted merge may write the index now,
//!   and the clearing of a lock a killed Git left.
//! - `merge_isolation_recovery_install.rs`:
//!   the write of a merge into the index and the worktree,
//!   and what it does when the checkout changed under it.
//! - `merge_isolation_recovery_steps.rs`:
//!   the steps shared by the recovery of an interrupted merge and the settling of a moved branch.
//! - `merge_isolation_recovery_reads.rs`:
//!   what the recovery of a merge reads to decide whose checkout this is and whether it began.
//! - `merge_isolation_recovery_cleanup.rs`:
//!   the records and side refs a settled merge leaves behind:
//!   the dropping of the ref that kept a capture,
//!   the dropping of a side ref and then of the record,
//!   and the refusal that carries whether it began.
//! - `merge_isolation_moved.rs`:
//!   the settling of an isolated merge whose branch moved while it was prepared or applied.
//! - `merge_isolation_recovery_carry.rs`:
//!   the person's own work a merge carries,
//!   across the two moves a recovery can make.
//! - `merge_isolation_recovery_notice.rs`:
//!   the line a recovery writes when it changes the branch or keeps a saved merge.
//! - `merge_isolation_recovery_complete.rs`:
//!   finishing a merge from its record:
//!   the install and the branch move,
//!   with the checks it needs.
//! - `merge_isolation_recovery_a_merge_the_branch_already_names.rs`:
//!   the settle of a merge the branch already names:
//!   the person's own work in its paths is merged with it,
//!   and the record goes only once every byte of theirs is back.
//! - `merge_isolation_recovery_the_evidence_of_an_install.rs`:
//!   what this worktree already holds of a merge,
//!   read once before anything can refuse,
//!   and whether it says the merge began.
//! - `merge_isolation_recovery_a_checkout_for_another_branch.rs`:
//!   what a recovery does when this worktree has another branch checked out:
//!   a merge nothing installed is discarded,
//!   and one with something in this checkout is refused.
//! - `merge_isolation_recovery_saved_merge_made_again.rs`:
//!   the merge a command saved beside an open merge,
//!   made again on the head that merge concluded at.
//! - `merge_isolation_recovery_a_branch_that_moved.rs`:
//!   what a recovery does when the branch is not at the commit the merge was computed on.
//! - `merge_isolation_recovery.rs`:
//!   recovery of an isolated merge whose process died.
//! - `merge_isolation_recovery_records.rs`:
//!   the intent records a recovery walks,
//!   and the settling of each one nobody owns any more.
//! - `merge_isolation_apply_save.rs`:
//!   the merge a command saves for a later one:
//!   its commit on a side ref,
//!   the record that names it,
//!   and the line the person reads.
//! - `merge_isolation_recovery_before_the_merge.rs`:
//!   the merges a dead process left,
//!   finished or discarded before this merge reads the checkout.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // recovering_a_merge_that_was_cut_short/index.ts: one `export * from './file'` per module below.
//! ```
/// The settling of an isolated merge whose branch moved while it was prepared or applied.
pub mod merge_isolation_moved;

/// The vocabulary a merge's recovery record is written in.
pub mod merge_isolation_recovery_record;

/// The durable intent record of an isolated merge.
pub mod merge_isolation_journal;

/// The words a recovery refuses a merge with:
/// each names the paths,
/// the record and what the person can do.
pub mod merge_isolation_recovery_refusals;

/// The raw differences of an isolated merge and the worktree state of each changed path.
pub mod merge_isolation_changes;

/// Recovery of an isolated merge whose process died.
pub mod merge_isolation_recovery;

/// The intent records a recovery walks,
/// and what a command is told about each.
pub mod merge_isolation_recovery_records;

/// The person's own work a merge carries,
/// across the two moves a recovery can make.
pub mod merge_isolation_recovery_carry;

/// The steps shared by the recovery of an interrupted merge and the settling of a moved branch.
pub mod merge_isolation_recovery_steps;

/// Where recovery runs Git:
/// the real Git and its environment,
/// the directory every command starts in,
/// and the repository's common Git directory.
pub mod merge_isolation_recovery_place;

/// Whether the recovery of an interrupted merge may write the index now,
/// and the clearing of a lock a killed Git left.
pub mod merge_isolation_recovery_index_lock;

/// The write of a merge into the index and the worktree,
/// and what it does when the checkout changed under it.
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

/// The merge a wrapper saved beside an open merge,
/// made again on the head that merge concluded at.
pub mod merge_isolation_recovery_saved_merge_made_again;

/// What the recovery of a merge reads to decide whose checkout this is and whether it began.
pub mod merge_isolation_recovery_reads;

/// The records and side refs a settled merge leaves behind,
/// and the refusal that carries whether it began.
pub mod merge_isolation_recovery_cleanup;

/// The line a recovery writes when it changes the branch or keeps a saved merge.
pub mod merge_isolation_recovery_notice;

/// The merges a dead process left,
/// finished or discarded before this merge reads the checkout.
pub mod merge_isolation_recovery_before_the_merge;

/// The merge a command saves for a later one:
/// its commit on a side ref,
/// the record that names it,
/// and the line the person reads.
pub mod merge_isolation_apply_save;
