//! Places,
//! marks,
//! holds and reclaims `index.lock` for the service.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `index_lock_holder_words.rs`:
//!   the sentences about a lock's holder:
//!   its program,
//!   start time and the way to end it,
//!   and a summary of unreadable processes.
//! - `index_lock_evidence_words.rs`:
//!   the sentences a lock's evidence is reported in:
//!   the line naming a holder,
//!   the line at a wait's ceiling,
//!   and the diagnostic for a PID number this process table does not have.
//! - `is_the_lock_still_ours.rs`:
//!   whether the index lock is still the file the holder placed,
//!   and the record of a lock that could not be settled.
//! - `is_the_new_index_the_live_one.rs`:
//!   whether a new index file holds the live index's bytes.
//! - `holding_the_lock_after_it_is_placed.rs`:
//!   the service's hold on a placed index lock:
//!   the check that it is still the holder's,
//!   the release and the removal.
//! - `service_index_claim_files.rs`:
//!   what the file at one slot of the claim chain is,
//!   read without following a link or waiting on a pipe.
//! - `service_index_holder_look.rs`:
//!   what one look at the held index lock proves,
//!   and the words the person is told about its holder.
//! - `service_index_prestage_making_control_window.rs`:
//!   the one instant of a making a control may hold:
//!   the step the service's last sweep also takes.
//! - `service_index_refused_lock.rs`:
//!   the foreign index lock that already outlasted a commit's wait,
//!   so the commits queued behind it are not made to wait again.
//! - `staging_files_of_the_lock.rs`:
//!   the staging files of the index lock.
//! - `the_names_of_the_index_lock.rs`:
//!   the path of an index lock,
//!   how often a holder's line is repeated,
//!   what the wait tells the clients,
//!   why a wait gave up,
//!   and the code a storage error stands for.
//! - `watching_the_lock_folder.rs`:
//!   the inotify watch the wait for the index lock blocks on.
//! - `service_git_writer_look_paths_of_a_git_process.rs`:
//!   the path matching of a Git process against this index's Git directory.
//! - `service_git_writer_look.rs`:
//!   the look at live Git processes that may still be writing an index lock in this repository.
//! - `putting_the_marked_file_in_place_as_the_lock.rs`:
//!   how the service's marked file becomes the index lock,
//!   and the cleanup of staging files.
//! - `choosing_one_reclaimer_of_a_stale_lock.rs`:
//!   the claim chain that keeps two reclaimers apart where the file system gives no `flock`.
//! - `marker_of_the_next_batch.rs`:
//!   the marker of the next batch's index lock,
//!   made and flushed while the service is idle.
//! - `removing_a_stale_index_lock.rs`:
//!   the removal of a stale index lock,
//!   by a rename and a second look,
//!   and the pass that reclaims one whose holder is gone.
//! - `service_index_lock_without_a_wait.rs`:
//!   the one attempt to take the lock that never waits,
//!   and the stale lock it may remove before it tries again.
//! - `service_index_next_wake.rs`:
//!   how long one wait for the held index lock blocks before it looks again.
//! - `service_index_unheld_removal_proof.rs`:
//!   what a removal proved,
//!   the evidence of disuse it acted on,
//!   and the lines written to the journal and the person.
//! - `service_index_unheld_removal_set_aside.rs`:
//!   the identity recheck and the discarded folder where a removed lock and its stale PID file are set aside.
//! - `own_descriptors_that_write_the_lock.rs`:
//!   how many descriptors of this process hold a lock open for writing.
//! - `service_index_unheld_removal_content.rs`:
//!   whether an open index lock carries no service marker and its content may be removed.
//! - `service_index_unheld_removal_walk_reason_and_empty_folder.rs`:
//!   the holder scan source,
//!   unreadable-process reason and empty set-aside folder cleanup of a removal.
//! - `service_index_unheld_removal_after_the_proof.rs`:
//!   the judgement of an unheld index lock and the removal that follows its proof of disuse.
//! - `service_index_unheld_removal.rs`:
//!   the removal of an index lock that no process holds and no living record or live Git using this index stands behind,
//!   on a proof written to the service journal.
//! - `removing_a_dead_lock_before_a_command_begins.rs`:
//!   the one look a forwarded command takes at a lock that stands before it begins,
//!   with the same removal.
//! - `attempts_and_waiting_for_the_index_lock.rs`:
//!   the attempts and the wait of an acquisition of the index lock.
//! - `service_index_lock_with_a_wait.rs`:
//!   the attempt that waits for a foreign holder:
//!   the watch set before the first placement,
//!   the ceiling,
//!   and what the wait was for.
//! - `the_hold_on_the_index_lock.rs`:
//!   the faces the landing and the wrapper's own index writers call for the commit service's hold on Git's index lock,
//!   re-exporting the files beside it under the names callers use.
//! - `waiting_for_the_services_hold.rs`:
//!   the wait of a wrapped index writer for the commit service's own hold on the index.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // holding_the_index_lock_for_the_commit_service/index.ts: one `export * from './file'` per module below.
//! ```
/// How long one wait for the held index lock blocks before it looks again.
pub mod service_index_next_wake;

/// What one look at the held index lock proves,
/// and the words the person is told about its holder.
pub mod service_index_holder_look;

pub mod the_names_of_the_index_lock;

/// The attempts and the wait of an acquisition of the index lock.
pub mod attempts_and_waiting_for_the_index_lock;

/// The one attempt to take Git's index lock that never waits.
pub mod service_index_lock_without_a_wait;

/// The attempt that takes Git's index lock and waits for a foreign holder.
pub mod service_index_lock_with_a_wait;

/// The commit service's hold on Git's index lock across a landing:
/// the faces the landing and the wrapper's own index writers call.
pub mod the_hold_on_the_index_lock;

/// The foreign index lock that already outlasted a commit's wait,
/// so the commits queued behind it are not made to wait again.
pub mod service_index_refused_lock;

/// The one instant of a making a control may hold,
/// so a control of the service's last sweep meets a step another thread holds.
pub mod service_index_prestage_making_control_window;

pub mod marker_of_the_next_batch;

/// The service's hold on a placed index lock:
/// the check that it is still the holder's,
/// the release and the removal.
pub mod holding_the_lock_after_it_is_placed;

/// Whether the index lock is still the file the holder placed,
/// and the record of a lock that could not be settled.
pub mod is_the_lock_still_ours;

/// The staging files of the index lock.
pub mod staging_files_of_the_lock;

/// The path matching of a Git process against this index's Git directory.
pub mod service_git_writer_look_paths_of_a_git_process;

/// The look at live Git processes that may still be writing an index lock in this repository.
pub mod service_git_writer_look;

/// How the service's marked file becomes the index lock,
/// and the cleanup of staging files.
pub mod putting_the_marked_file_in_place_as_the_lock;

/// The inotify watch the wait for the index lock blocks on.
pub mod watching_the_lock_folder;

/// The wait of a wrapped index writer for the commit service's own hold on the index.
pub mod waiting_for_the_services_hold;

/// The removal of a stale index lock,
/// by a rename and a second look.
pub mod removing_a_stale_index_lock;

/// What a removal proved,
/// the evidence of disuse it acted on,
/// and the lines written to the journal and the person.
pub mod service_index_unheld_removal_proof;

/// The identity recheck and the discarded folder where a removed lock and its stale PID file are set aside.
pub mod service_index_unheld_removal_set_aside;

/// How many descriptors of this process hold a lock open for writing.
pub mod own_descriptors_that_write_the_lock;

/// Whether an open index lock carries no service marker and its content may be removed.
pub(crate) mod service_index_unheld_removal_content;

/// The holder scan source,
/// unreadable-process reason and empty set-aside folder cleanup of a removal.
pub mod service_index_unheld_removal_walk_reason_and_empty_folder;

/// The judgement of an unheld index lock and the removal that follows its proof of disuse.
pub mod service_index_unheld_removal_after_the_proof;

/// The removal of an index lock that no process holds and no Git lock PID file stands behind,
/// on a proof written to the service journal.
pub mod service_index_unheld_removal;

/// The look a forwarded command takes at a lock that stands before it begins.
pub mod removing_a_dead_lock_before_a_command_begins;

/// What the file at one slot of the claim chain is,
/// read without following a link or waiting on a pipe.
pub mod service_index_claim_files;

/// The claim chain that keeps two reclaimers apart where the file system gives no `flock`.
pub mod choosing_one_reclaimer_of_a_stale_lock;

/// Whether a new index file holds the live index's bytes.
pub mod is_the_new_index_the_live_one;

/// The sentences about a lock's holder:
/// its program,
/// start time and the way to end it,
/// and a summary of unreadable processes.
pub mod index_lock_holder_words;

/// The sentences a lock's evidence is reported in:
/// the line naming a holder,
/// the line at a wait's ceiling,
/// and the diagnostic for a PID number this process table does not have.
pub mod index_lock_evidence_words;

/// Controls of the records a command writes of itself and its children.
#[cfg(test)]
#[path = "lock_holder_records_tests.rs"]
mod lock_holder_records_tests;
