//! Holds what a merge made in isolation leaves and the words around it:
//! the raw difference of its two commits read against each worktree path,
//! the durable intent record,
//! the vocabulary of what a recovery did,
//! the place Git runs from,
//! the wait for the index lock,
//! and the refusal and notice sentences.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `merge_isolation_recovery_place.rs`:
//!   where recovery runs Git:
//!   the real Git and its environment,
//!   the directory every command starts in,
//!   and the repository's common Git directory.
//! - `merge_isolation_changes.rs`:
//!   the raw differences of an isolated merge and the worktree state of each changed path.
//! - `merge_isolation_journal_conflict.rs`:
//!   the conflict paths and last-conflict marker of a merge parked because it conflicts.
//! - `merge_isolation_journal_owner_liveness.rs`:
//!   whether the owner of a merge intent record still runs.
//! - `merge_record_names.rs`:
//!   which names in the merge record folder are records and which are claim siblings.
//! - `merge_isolation_install_marker.rs`:
//!   the sibling marker that says an install of one merge record began and has not finished.
//! - `merge_isolation_journal.rs`:
//!   the durable intent record of an isolated merge,
//!   and whether the process that owns one still runs.
//! - `merge_isolation_recovery_record.rs`:
//!   the vocabulary a merge's recovery record is written in:
//!   what a recovery did with one record,
//!   what the checkout and the branch held when an index lock stopped it,
//!   why a merge stopped and whether anything of it was written,
//!   what came of writing its index entries and files,
//!   and the record of one merge that recovery visited.
//! - `merge_record_claim.rs`:
//!   the claim on one merge record that lets one finisher work on it at a time,
//!   and the takeover of a dead finisher's claim.
//! - `merge_install_guard.rs`:
//!   the one mark of a merge installing in a worktree,
//!   the clearing of a dead mark,
//!   and the removal a guard makes at its end.
//! - `merge_install_guard_waiting.rs`:
//!   the bounded wait a second merge makes for an install,
//!   its notices and its ceiling.
//! - `merge_isolation_recovery_refusals.rs`:
//!   the words a recovery refuses a merge with:
//!   each names the paths,
//!   the record and what the person can do.
//! - `merge_isolation_recovery_index_lock.rs`:
//!   whether the recovery of an interrupted merge may write the index now,
//!   and the clearing of a lock a killed Git left.
//! - `merge_isolation_recovery_notice.rs`:
//!   the line a recovery writes when it changes the branch or keeps a saved merge.
//! - `notices_of_saved_merges_not_made_again.rs`:
//!   the line a worktree hears when a saved merge of its branch was not made again.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_record_and_the_words_of_a_merge_in_isolation/index.ts: one `export * from './file'` per module below.
//! ```
/// The conflict paths and last-conflict marker of a parked merge's intent record.
pub mod merge_isolation_journal_conflict;

/// Whether the owner of a merge intent record still runs.
pub(crate) mod merge_isolation_journal_owner_liveness;

/// Which names in the merge record folder are records and which are claim siblings.
pub mod merge_record_names;

/// The durable intent record of an isolated merge.
pub mod merge_isolation_journal;

/// The vocabulary a merge's recovery record is written in,
/// including the awaited settle an automatic push is handed.
pub mod merge_isolation_recovery_record;

/// The sibling marker that says an install of one merge record began and has not finished.
pub mod merge_isolation_install_marker;

/// The claim on one merge record that lets one finisher work on it at a time.
pub mod merge_record_claim;

/// The one mark of a merge installing in a worktree,
/// the clearing of a dead mark,
/// and the removal a guard makes at its end.
pub mod merge_install_guard;

/// The bounded wait a second merge makes for an install,
/// its notices and its ceiling.
pub mod merge_install_guard_waiting;

/// The words a recovery refuses a merge with:
/// each names the paths,
/// the record and what the person can do.
pub mod merge_isolation_recovery_refusals;

/// The raw differences of an isolated merge and the worktree state of each changed path.
pub mod merge_isolation_changes;

/// Where recovery runs Git:
/// the real Git and its environment,
/// the directory every command starts in,
/// and the repository's common Git directory.
pub mod merge_isolation_recovery_place;

/// Whether the recovery of an interrupted merge may write the index now,
/// and the clearing of a lock a killed Git left.
pub mod merge_isolation_recovery_index_lock;

/// The line a recovery writes when it changes the branch or keeps a saved merge.
pub mod merge_isolation_recovery_notice;

/// The line a worktree hears when a saved merge of its branch was not made again.
pub mod notices_of_saved_merges_not_made_again;
