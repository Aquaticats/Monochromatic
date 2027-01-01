//! What:
//!  The removal of an `index.lock` that holds no whole index and that no living record names and no live Git using this index stands behind,
//! by the service that is waiting for it or by a forwarded command it stands in the way of
//!  (`removing_a_dead_lock_before_a_command_begins.rs`),
//! with the proof it acted on written to the journal and told to the person.
//! Why:
//!  On 2026-11-07 four commits stopped after up to twenty minutes behind one empty `index.lock`
//! (no Git lock PID file,
//! no process with it open,
//! maker unknown) until an agent removed it by hand.
//! The owner's answer (2026-11-07,
//! "Service removes it"):
//! after a complete scan of every readable process finds no holder and there is no Git PID file,
//! the service removes the lock and lands the commit.
//! The limit stated with the question stands:
//! a process in another user namespace,
//! or in the same one but not readable,
//! cannot be seen,
//! so the removal can take a lock that is in fact held.
//!  Measured on 2026-11-07 with Git 2.56.0 in a throwaway repository:
//! `git commit --all`,
//! `git commit --only <path>` and `git commit <path>` keep `index.lock` through their editor with the whole index written into it
//! (193 bytes there) and no process holding it open (`/proc/<pid>/fd` of every process named it in none),
//! and write no PID file unless `core.lockfilePid` is on;
//! a plain `git commit` of the staged index holds no lock then.
//! So a lock that holds a whole index with no holder is what a person's editor-phase commit looks like,
//! and removing it would make that commit fail when the editor closes
//! (the end-to-end scenario `foreign-index-lock-unproven` is exactly that holder).
//! A Git holds the lock's descriptor from its creation until it has written the index into it and closed it,
//! so an empty lock,
//! or one whose content is not a whole index,
//! that no readable process has open for writing is one a Git left when it was killed before the last byte.
//! A whole index stays as before,
//! waited for to the ceiling and then refused with the way to clear it,
//! and so does content whose index cannot be judged (unknown version,
//!  read error,
//!  split index).
//! An empty lock keeps its own rule from 2026-11-07,
//! including one whose PID file names a number this table does not have,
//! and is cleared in any namespace release 0.6.1-alpha.149 allowed.
//! A lock with content that is not a whole index is cleared only where this process stands in the computer's first
//! process namespace and first user namespace,
//! with no PID file and no live Git using this index,
//! or where a record of the wrapper's own commands proves that very process ended;
//! outside those namespaces it is kept,
//! and the person or command is told why it stays and how to remove it by hand.
//! where its PID file names a number this table does not have and no record of the wrapper's commands names it,
//! the lock stays,
//! because a Git in another PID namespace or container may be writing at that moment.
//!  The judgement and removal after the proof of disuse live beside this file in
//!  `service_index_unheld_removal_after_the_proof.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! removeIfUnowned(platform, index, scan) // open; empty and unmarked? no living record? no live Git using this index? scan complete and empty; no own descriptor open for writing; same file; set aside
//! ```

use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::putting_the_marked_file_in_place_as_the_lock::Platform;
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_scan_evidence::HolderEvidence;
use crate::waiting_your_turn_to_change_git_files::gathering_the_evidence_about_a_foreign_index_lock::index_lock_evidence::HoldersWalk;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::service_index_unheld_removal_proof::{
    Disuse,
    Unheld,
};
use std::path::Path;
#[cfg(test)]
use std::os::unix::fs::MetadataExt;
#[cfg(test)]
use std::path::PathBuf;
#[cfg(test)]
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::own_descriptors_that_write_the_lock::own_descriptors_of;
use super::service_index_unheld_removal_after_the_proof::remove_when;
use super::service_index_unheld_removal_walk_reason_and_empty_folder::Walk;

/// What:
///  Removes the empty `index.lock` of `index` when no living program can still need it:
///  no readable process holds it open in every namespace this account can see,
///  no record names a live maker,
///  and no live Git process started at or before the lock.
/// Why:
///  This is the proof for a lock beside a stale `index~pid.lock` of an earlier holder,
///  a PID file whose number another process has now,
///  or no usable PID file at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// removeIfUnowned(platform, index, scan)
/// ```
pub(crate) fn remove_if_unowned(
    platform: &Platform,
    index: &Path,
    scan: &dyn Fn(&Path, u64, u64) -> HolderEvidence,
) -> Unheld {
    return remove_when(platform, index, Walk::Given(scan), Disuse::Unowned);
}

/// `remove_if_unowned`,
/// recording the holder walk for the caller's later look.
pub(crate) fn remove_if_unowned_recording_the_walk(
    platform: &Platform,
    index: &Path,
    holders_walked: &std::cell::RefCell<Option<HoldersWalk>>,
) -> Unheld {
    return remove_when(
        platform,
        index,
        Walk::Recording(holders_walked),
        Disuse::Unowned,
    );
}

/// The pieces of the proof are controlled in the test module.
#[cfg(test)]
#[path = "service_index_unheld_removal_tests.rs"]
mod tests;
