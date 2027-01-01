//! Keeps the record of the work a landed commit leaves the service to finish later:
//! the field a push record carries until the programs its push needs arrive,
//! the words that record is named with,
//! the item's record and the one line it is written as,
//! the writing,
//! taking,
//! holding,
//! settling and recovering of an item,
//! and the names its writer wrote at the top of a worktree.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `worktree_turn.rs`:
//!   the one turn of each worktree that the service's two slow lanes share,
//!   and the weak map that lets its entry go when nobody holds or waits for it.
//! - `work_item_record.rs`:
//!   the durable work-item record of asynchronous work (review,
//!   push,
//!   maintenance) left for a resident consumer:
//!   the work directory it lives under,
//!   its fields,
//!   its one JSON line and the reader of that line.
//! - `work_item_names_a_writer_writes.rs`:
//!   the names one queued item says its writer writes at the top of a worktree.
//! - `push_record_waiting_for_its_programs.rs`:
//!   the field a push record of a moved branch carries while the programs its push must run with are still on their way,
//!   the rule that keeps a round from claiming such a record before they arrive,
//!   the memory of the values each push in flight still has,
//!   and the sentence a command says about one.
//! - `landed_sweep_one_per_repository.rs`:
//!   the right of one landed sweep to run for a repository while its thread is alive.
//! - `work_item_recovery_of_a_gone_claimant.rs`:
//!   what the recovery asks about a claim's holder before it asks the lease.
//! - `claim_expiry_and_temporary_names.rs`:
//!   the wait until a held claim may be looked at again,
//!   and a recovery's temporary file names.
//! - `a_filling_waits_for_a_relink_of_its_worktree.rs`:
//!   whether a filling record must stay pending while a relink of its worktree stands.
//! - `work_item_claim_taking.rs`:
//!   the steps that take one pending record out of the queue,
//!   and the stamp that keeps a claim's lease readable.
//! - `claim_owners_one_look_reads_once.rs`:
//!   whether a live command holds a claim,
//!   asked about many records with each folder of claims listed once.
//! - `claiming_a_batch_of_pending_records.rs`:
//!   claiming a bounded batch of pending records for one look of the drain.
//! - `work_item_settling.rs`:
//!   moving a held item's claim to its state,
//!   starting the claim's lease again,
//!   the age of the oldest pending item,
//!   and who a recovery tells about an item it gives up on.
//! - `work_item_enqueue.rs`:
//!   writing one producer's record,
//!   or a round of them,
//!   to the queue,
//!   and finding what is already there.
//! - `work_item_holding.rs`:
//!   the steps of a work item that waits for its producer's approval.
//! - `landed_sweep_progress.rs`:
//!   the worktrees one landed sweep has already looked at,
//!   so its next try goes on with the worktrees that are left.
//! - `work_item_recovery.rs`:
//!   returning claims whose lease ran out to `pending` or `failed`,
//!   and removing a recovery's stray temporary files.
//! - `service_handoff_queued_push_words.rs`:
//!   the words a waiting push record is named with:
//!   how long the record has waited and what was looked at to say who makes the push.
//! - `the_push_a_service_has_in_hand.rs`:
//!   which claimed push a running service holds.
//! - `what_one_command_was_told_about_a_queued_push.rs`:
//!   which command line a person ran,
//!   and the line it was already told.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // keeping_the_queue_of_work_a_landed_commit_leaves/index.ts: one `export * from './file'` per module below.
//! ```
/// The one turn of each worktree that the service's two slow lanes share,
/// and the weak map that lets its entry go when nobody holds or waits for it.
pub mod worktree_turn;

/// The durable work-item record of asynchronous work (review,
/// push,
/// maintenance) left for a resident consumer:
/// its fields,
/// its one JSON line and the reader of that line.
pub mod work_item_record;

/// The field a push record of a moved branch carries while the programs its push must run with are still on their way,
/// the rule that keeps a round from claiming such a record before they arrive,
/// the memory of the values each push in flight still has,
/// and the sentence a command says about one.
pub mod push_record_waiting_for_its_programs;

/// Whether a filling record must stay pending while a relink of its worktree stands.
pub mod a_filling_waits_for_a_relink_of_its_worktree;

/// The steps that take one pending record out of the queue,
/// and the stamp that keeps a claim's lease readable.
pub mod work_item_claim_taking;

/// Whether a live command holds a claim,
/// asked about many records with each folder of claims listed once.
pub mod claim_owners_one_look_reads_once;

/// Claiming every pending item of given kinds for a control.
#[cfg(test)]
pub mod claim_every_pending_record_for_controls;

/// Claiming a bounded batch of pending records for one look of the drain.
pub mod claiming_a_batch_of_pending_records;

/// Moving a held item's claim to its state,
/// starting the claim's lease again,
/// the age of the oldest pending item,
/// and who a recovery tells about an item it gives up on.
pub mod work_item_settling;

/// What one queued item says its writer writes at the top of a worktree,
/// which is what a removal holds a folder at a freed name to.
pub mod work_item_names_a_writer_writes;
/// What the recovery asks about a claim's holder before it asks the lease.
pub mod work_item_recovery_of_a_gone_claimant;

/// The worktrees one landed sweep has already looked at,
/// so its next try goes on with the worktrees that are left.
pub mod landed_sweep_progress;

/// The right of one landed sweep to run for a repository while its thread is alive.
pub mod landed_sweep_one_per_repository;

/// The wait until a held claim may be looked at again,
/// and a recovery's temporary file names.
pub mod claim_expiry_and_temporary_names;

/// Returning claims whose lease ran out to `pending` or `failed`,
/// and removing a recovery's stray temporary files.
pub mod work_item_recovery;

/// Writing one producer's record,
/// or a round of them,
/// to the queue,
/// and finding what is already there.
pub mod work_item_enqueue;

/// The steps of a work item that waits for its producer's approval.
pub mod work_item_holding;

/// The words a waiting push record is named with:
/// how long the record has waited and what was looked at to say who makes the push.
pub mod service_handoff_queued_push_words;

/// Which claimed push a running service holds.
pub mod the_push_a_service_has_in_hand;

/// Which command line a person ran,
/// and the queued line it was already told.
pub mod what_one_command_was_told_about_a_queued_push;
