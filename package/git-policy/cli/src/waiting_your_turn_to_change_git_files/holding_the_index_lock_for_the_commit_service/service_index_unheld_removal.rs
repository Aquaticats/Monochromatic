//! What:
//!  The removal of an empty `index.lock` that no living record names and no live Git using this index stands behind,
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
//! This release removes only an empty lock,
//! which is narrower than the answer and open to the owner's widening.
//! Measured on 2026-11-07 with Git 2.56.0 in a throwaway repository:
//! `git commit --all`,
//! `git commit --only <path>` and `git commit <path>` keep `index.lock` through their editor with the whole index written into it
//! (193 bytes there) and no process holding it open (`/proc/<pid>/fd` of every process named it in none),
//! and write no PID file unless `core.lockfilePid` is on;
//! a plain `git commit` of the staged index holds no lock then.
//! So a non-empty lock with no holder is what a person's editor-phase commit looks like,
//! and removing it would make that commit fail when the editor closes
//! (the end-to-end scenario `foreign-index-lock-unproven` is exactly that holder).
//! A Git holds the lock's descriptor from its creation until it has written the index into it,
//! so an empty lock that no readable process has open for writing is one a Git left when it was killed between creating and writing.
//! A descriptor without write access is no holder:
//! whoever makes a lock opens it for writing,
//!  while a judge opens it read-only.
//! A non-empty lock stays as before:
//! waited for to the ceiling,
//! then refused with the way to clear it.
//! The removal is one action:
//! the file is opened first and judged through that descriptor (its device,
//! inode and size are the identity the proof names),
//! the scan is of that identity,
//! the name is looked at once more just before the rename,
//! the file moved aside is compared with the opened one,
//! and a file that differs is linked back at its name when that name is free.
//! When a third Git's lock took the name while the wrong file was aside,
//! the moved lock stays at the set-aside path and its Git's rename onto the index fails,
//! so the third Git's lock and nobody's index are overwritten.
//!  A merge whose wait met a Git lock PID file naming a number this process table does not have removes that
//!  very lock here too,
//!  on the same proof and with the one requirement on the PID file changed (`Disuse`,
//!  `remove_if_the_owner_is_gone`),
//!  so a merge repairs what a commit repairs
//!  (`doc/planning/cli-git-merge-and-repair-route-findings-on-main.md`,
//!  finding 3).
//!  Only an empty lock is removed,
//!  so a live Git's editor-phase lock (the whole index written into it) is out of reach of both.
//! A lock that carries a marker of the service is not judged here:
//! `service_index_reclaim.rs` removes a dead service's lock and waits for a live one's.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! removeIfUnowned(platform, index, scan) // open; empty and unmarked? no living record? no live Git using this index? scan complete and empty; no own descriptor open for writing; same file; set aside
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::service_index_marker::marker_of_file;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::putting_the_marked_file_in_place_as_the_lock::Platform;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::rename_that_never_replaces::rename_unsupported;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::removing_a_stale_index_lock::{
    open_to_judge,
    same_file,
};
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::the_names_of_the_index_lock::lock_path_of;
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_scan_evidence::HolderEvidence;
use crate::waiting_your_turn_to_change_git_files::gathering_the_evidence_about_a_foreign_index_lock::index_lock_evidence::{
    HoldersWalk,
    LockMetadata,
    PidFile,
    host_pid_process,
    read_pid_file_evidence,
};
use crate::running_the_real_git_program::clearing_leftover_reference_locks::lock_birth_times::birth_time_of;
use crate::running_the_real_git_program::clearing_leftover_reference_locks::judging_one_reference_lock::Judge;
use crate::waits_logs_names_and_checksums_used_everywhere::the_record_limits_and_printed_words_of_a_judged_lock::stale_ref_lock_found::PidFile as JudgedPidFile;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::file_steps_that_report_why_they_failed::lock_pid_path;
use std::os::unix::fs::MetadataExt;
use std::path::{
    Path,
    PathBuf,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::error as service_error_line;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::warn;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::reach;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::own_descriptors_that_write_the_lock::own_descriptors_of;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::service_index_unheld_removal_proof::{
    Disuse,
    Proof,
    Unheld,
    journal_words,
};
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::service_index_unheld_removal_set_aside::{
    set_aside_folder,
    set_aside_name,
    still_the_judged_file,
    still_the_judged_file_after_a_rename_on,
    still_the_judged_file_on,
};

/// What every reason of a scan begins with when one process's descriptors were refused,
/// as opposed to a scan cut at its bound or unable to list the processes,
/// which say something else.
/// Why:
///  A process this account may not look into says nothing about whether a lock is used,
///  while a scan that did not finish has not proved the lock unheld.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNREADABLE_PROCESS_REASON = 'PID ';
/// ```
pub(crate) const UNREADABLE_PROCESS_REASON: &str = "PID ";

/// What:
///  The removal a merge makes:
/// the empty `index.lock` of `index` whose PID file names a number this process table does not have,
///  on the same proof as the service's removal,
///  saying what it acted on.
/// Why:
///   A Git killed under `core.lockfilePid` leaves exactly that,
/// and a merge that waited on it once repeated its wait and then refused with advice that could not work
/// (`doc/planning/cli-git-merge-and-repair-route-findings-on-main.md`,
/// finding 3);
/// the commit service repaired what a merge refused.
/// A lock with content,
/// one carrying the service's marker,
/// a PID file naming a process this table has,
/// a holder the scan saw,
/// a scan that did not finish,
/// and a lock that is not a plain file all leave it where it is.
///  Only Linux can scan every process,
/// so elsewhere nothing is proven and nothing is removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// removeIfTheOwnerIsGone(platform, index, scan) // 'removed' | 'changed' | 'kept'
/// ```
pub(crate) fn remove_if_the_owner_is_gone(
    platform: &Platform,
    index: &Path,
    scan: &dyn Fn(&Path, u64, u64) -> HolderEvidence,
) -> Unheld {
    return remove_when(
        platform,
        index,
        Walk::Given(scan),
        Disuse::PidFileOfAGoneProcess,
    );
}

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

/// What:
///  Where the holder scan of a removal comes from.
/// Why:
///  Tests hand a scan of their own,
///  and the waiter records the scan it makes for its later look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Walk = { kind: 'given'; scan: (path, device, inode) => HolderEvidence }
///   | { kind: 'recording'; holders: { current: HoldersWalk | undefined } };
/// ```
enum Walk<'a> {
    /// A scan the caller states.
    Given(&'a dyn Fn(&Path, u64, u64) -> HolderEvidence),
    /// The platform's own scan,
    /// recorded in the waiter's slot.
    Recording(&'a std::cell::RefCell<Option<HoldersWalk>>),
}

/// What:
///  Removes the set-aside folder when nothing was moved into it.
/// Why:
///  A removal that failed before a file was set aside must leave no empty folder in the discarded store.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// removeEmptyFolder(folder) // rmdir(folder), ignore failure
/// ```
fn remove_empty_set_aside_folder(folder: &Path) {
    let _removed = std::fs::remove_dir(folder);
}

/// What:
///  `remove_if_unowned` with the evidence of disuse given.
/// Why:
///   One body judges and removes,
/// so the identity that was opened,
/// scanned and removed is the same in both callers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeWhen(platform, index, scan, disuse): Unheld;
/// ```
fn remove_when(
    platform: &Platform,
    index: &Path,
    walk: Walk<'_>,
    disuse: Disuse,
) -> Unheld {
    if !cfg!(target_os = "linux") {
        return Unheld::Kept;
    }
    let lock: PathBuf = lock_path_of(index);
    let file: std::fs::File = match open_to_judge(lock.as_path()) {
        Ok(opened) => opened,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Unheld::Changed,
        Err(_) => return Unheld::Kept,
    };
    let Ok(opened) = file.metadata() else {
        return Unheld::Kept;
    };
    // A lock with content is a Git's editor-phase or hook-phase lock as readily as a dead one's (see the module's measurement).
    if !opened.is_file() || opened.len() != 0 || marker_of_file(&file).is_some() {
        return Unheld::Kept;
    }
    let identity: LockMetadata = LockMetadata {
        device: opened.dev(),
        inode: opened.ino(),
        ctime_ms: opened.ctime() * 1000 + opened.ctime_nsec() / 1_000_000,
    };
    // A PID file that names a living process keeps the lock, while one that names nobody is no record of a live maker.
    let pid_file: PidFile =
        read_pid_file_evidence(lock_pid_path(index).as_path(), host_pid_process);
    let pid_meta: Option<std::fs::Metadata> =
        std::fs::symlink_metadata(lock_pid_path(index).as_path()).ok();
    let lock_born: Option<std::time::SystemTime> = birth_time_of(lock.as_path());
    let pid_state: JudgedPidFile = Judge::pid_file_state(lock.as_path(), lock_born);
    let mut stale_pid_file: bool = matches!(&pid_file, PidFile::Owner(_, owner) if owner.gone());
    let no_live_writer: bool = (platform.live_git_writer)(index, identity.ctime_ms);
    let disuse_proved: bool = match disuse {
        // A number this table does not have may also be a live Git's of another PID namespace; the empty lock and the
        //  complete scan that finds no holder are the rest of the proof, and only an empty lock is reached here
        //  (cross-vendor review of 2026-11-09, findings 1 and 2).
        Disuse::PidFileOfAGoneProcess => {
            matches!(&pid_file, PidFile::Owner(_, owner) if owner.gone()) && no_live_writer
        }
        Disuse::Unowned => match &pid_file {
            // A PID file that names nobody says nothing, so the other proofs decide and it goes with the lock.
            PidFile::Absent => no_live_writer,
            PidFile::Malformed(_) | PidFile::Unreadable(_) => {
                stale_pid_file = true;
                no_live_writer
            }
            PidFile::Owner(_, owner) => match pid_state {
                JudgedPidFile::Names(_) if owner.names_git() && !owner.starts_after(&identity) => {
                    false
                }
                JudgedPidFile::Names(_) | JudgedPidFile::Unproven(_) if owner.gone() => true,
                JudgedPidFile::Names(_) | JudgedPidFile::Unproven(_)
                    if owner.starts_after(&identity) =>
                {
                    stale_pid_file = true;
                    true
                }
                // A PID file born strictly before the lock belongs to an earlier holder, so it is no record of this lock's maker.
                JudgedPidFile::Older(_) => {
                    stale_pid_file = owner.gone() || owner.starts_after(&identity);
                    no_live_writer
                }
                _ => false,
            },
        },
    };
    if !disuse_proved {
        return Unheld::Kept;
    }
    let scanned: HolderEvidence = match walk {
        Walk::Given(scan) => scan(lock.as_path(), identity.device, identity.inode),
        Walk::Recording(holders_walked) => {
            let evidence: HolderEvidence =
                (platform.scan)(lock.as_path(), identity.device, identity.inode);
            *holders_walked.borrow_mut() = Some(HoldersWalk {
                device: identity.device,
                inode: identity.inode,
                evidence: evidence.clone(),
            });
            evidence
        }
    };
    if !scanned.holders.is_empty() {
        return Unheld::Kept;
    }
    // A descriptor whose record named the lock and that the kernel refused to copy is a process that may hold it:
    // the scan did not finish, so it proves nothing (cross-vendor review of 2026-11-09, finding 2).
    if !scanned.unresolvable.is_empty() {
        return Unheld::Kept;
    }
    let mut unreadable: usize = 0;
    for reason in &scanned.partial {
        if !reason.starts_with(UNREADABLE_PROCESS_REASON) {
            // A scan cut at its bound, or unable to list the processes, did not look at every readable process,
            //  so the wait goes on and the next look makes the scan again.
            return Unheld::Kept;
        }
        // An unreadable process keeps nothing, as the owner accepted when the scan's limit was set.
        unreadable += 1;
    }
    // The scan leaves this process out; the judge's own descriptor was opened read-only and is no holder,
    //  while any write descriptor of this process on the lock is one (another landing placing one where no file is made whole).
    if own_descriptors_of(identity.device, identity.inode) != 0 {
        return Unheld::Kept;
    }
    // A control reaches here to act as another program would after the scan.
    reach("unheld-scanned");
    // A Git that writes the index into this lock while the scan runs and closes its descriptor is the editor-phase holder the
    // module measured, and the scan sees no holder of it then: the file is judged again here, through the descriptor it was
    // opened with and as late as the removal can be decided, so the emptiness the removal rests on is the file's at the moment
    // of the removal (cross-vendor review of 2026-11-09, finding 1).
    let Ok(filled) = file.metadata() else {
        return Unheld::Kept;
    };
    if !filled.is_file() || filled.len() != 0 || marker_of_file(&file).is_some() {
        return Unheld::Kept;
    }
    match same_file(lock.as_path(), &file) {
        Ok(true) => {}
        Ok(false) => return Unheld::Changed,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Unheld::Changed,
        Err(error) => {
            service_error_line(format!(
                "the index lock {} that no process holds cannot be looked at ({error}), so it is not removed",
                lock.display()
            ).as_str());
            return Unheld::Kept;
        }
    }
    let gone_pid: Option<i64> = match (&pid_file, disuse) {
        (PidFile::Owner(pid, owner), Disuse::PidFileOfAGoneProcess) if owner.gone() => Some(*pid),
        (PidFile::Owner(pid, owner), Disuse::Unowned)
            if owner.gone() || owner.starts_after(&identity) =>
        {
            Some(*pid)
        }
        _ => None,
    };
    let mut proof: Proof = Proof {
        lock: lock.clone(),
        disuse,
        gone_pid,
        device: identity.device,
        inode: identity.inode,
        size: opened.len(),
        unreadable,
        set_aside: Vec::new(),
    };
    // A control reaches a kill between the judgement and the rename.
    reach("unheld-judged");
    // The file must still be the one that was opened and judged: inode, size, change time and modification time.
    // A name that is gone belongs to a removal that went before this one, so the placement is worth another try;
    //  a name that holds another file is that file's and keeps it.
    let on_path: std::fs::Metadata = match std::fs::symlink_metadata(lock.as_path()) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Unheld::Changed,
        Err(_) => return Unheld::Kept,
    };
    if !still_the_judged_file_on(&on_path, &opened) {
        return Unheld::Kept;
    }
    // A control reaches a kill between the last look and the rename.
    reach("unheld-renaming");
    let now_ms: i64 = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64;
    let folder: PathBuf = match set_aside_folder(index, now_ms) {
        Ok(made) => made,
        Err(error) => {
            service_error_line(format!(
                "the index lock {} that no process holds could not be set aside because the discarded folder cannot be made ({error}), so it stays",
                lock.display()
            ).as_str());
            return Unheld::Kept;
        }
    };
    let lock_aside: PathBuf = folder.join(set_aside_name(lock.as_path(), identity.inode));
    let pid_aside: Option<PathBuf> = if stale_pid_file && pid_meta.is_some() {
        Some(folder.join(set_aside_name(
            lock_pid_path(index).as_path(),
            identity.inode,
        )))
    } else {
        None
    };
    // The proof is journaled before the removal, so a removal that is then cut short still has its reason on record.
    warn(format!("{}", journal_words(&proof)).as_str());
    match (platform.rename)(lock.as_path(), lock_aside.as_path()) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            remove_empty_set_aside_folder(folder.as_path());
            return Unheld::Changed;
        }
        Err(error) if rename_unsupported(&error) => {
            // The filesystem has no rename that never replaces; a hard link is exclusive too, and the name is
            //  unlinked only after the same check that it still names the judged file.
            match (platform.link)(lock.as_path(), lock_aside.as_path()) {
                Ok(()) => {
                    let on_path: std::fs::Metadata = match std::fs::symlink_metadata(lock.as_path()) {
                        Ok(found) => found,
                        Err(metadata_error) if metadata_error.kind() == std::io::ErrorKind::NotFound => {
                            let _removed = std::fs::remove_file(lock_aside.as_path());
                            remove_empty_set_aside_folder(folder.as_path());
                            return Unheld::Changed;
                        }
                        Err(_) => {
                            let _removed = std::fs::remove_file(lock_aside.as_path());
                            remove_empty_set_aside_folder(folder.as_path());
                            return Unheld::Kept;
                        }
                    };
                    if !still_the_judged_file_on(&on_path, &opened) {
                        let _removed = std::fs::remove_file(lock_aside.as_path());
                        remove_empty_set_aside_folder(folder.as_path());
                        return Unheld::Kept;
                    }
                    match (platform.unlink)(lock.as_path()) {
                        Ok(()) => {}
                        Err(unlink_error) if unlink_error.kind() == std::io::ErrorKind::NotFound => {
                            let _removed = std::fs::remove_file(lock_aside.as_path());
                            remove_empty_set_aside_folder(folder.as_path());
                            return Unheld::Changed;
                        }
                        Err(unlink_error) => {
                            let _removed = std::fs::remove_file(lock_aside.as_path());
                            remove_empty_set_aside_folder(folder.as_path());
                            service_error_line(format!(
                                "the index lock {} that no process holds could not be unlinked after a hard link ({unlink_error}); remove it by hand, and clear its immutable attribute or fix the directory's permissions first if that is why it stays",
                                lock.display()
                            ).as_str());
                            return Unheld::Kept;
                        }
                    }
                }
                Err(link_error) if link_error.kind() == std::io::ErrorKind::NotFound => {
                    remove_empty_set_aside_folder(folder.as_path());
                    return Unheld::Changed;
                }
                Err(link_error) if link_error.kind() == std::io::ErrorKind::AlreadyExists => {
                    remove_empty_set_aside_folder(folder.as_path());
                    return Unheld::Kept;
                }
                Err(link_error) => {
                    remove_empty_set_aside_folder(folder.as_path());
                    service_error_line(format!(
                        "the index lock {} that no process holds could not be set aside (renaming without replacing failed ({error}) and hard links failed ({link_error})); remove it by hand, and clear its immutable attribute or fix the directory's permissions first if that is why it stays",
                        lock.display()
                    ).as_str());
                    return Unheld::Kept;
                }
            }
        }
        Err(error) => {
            remove_empty_set_aside_folder(folder.as_path());
            service_error_line(format!(
                "the index lock {} that no process holds could not be set aside ({error}); remove it by hand, and clear its immutable attribute or fix the directory's permissions first if that is why it stays",
                lock.display()
            ).as_str());
            return Unheld::Kept;
        }
    }
    let Ok(moved) = std::fs::symlink_metadata(lock_aside.as_path()) else {
        remove_empty_set_aside_folder(folder.as_path());
        return Unheld::Kept;
    };
    if !still_the_judged_file_after_a_rename_on(&moved, &opened) {
        // The rename took another file: a live Git made a new lock after the last look. Put it back whole when
        //  its name is free, and never write over a third Git's lock that took the name meanwhile.
        match (platform.link)(lock_aside.as_path(), lock.as_path()) {
            Ok(()) => {
                let _removed = std::fs::remove_file(lock_aside.as_path());
                remove_empty_set_aside_folder(folder.as_path());
                warn(format!(
                    "{} was taken again after it was judged; the new lock was put back",
                    lock.display()
                ).as_str());
            }
            Err(error) => {
                warn(format!(
                    "{} was taken again after it was judged and could not be put back ({error}); it is left at {}",
                    lock.display(),
                    lock_aside.display()
                ).as_str());
            }
        }
        return Unheld::Kept;
    }
    proof.set_aside.push(lock_aside);
    if let (Some(pid_aside_path), Some(meta)) = (pid_aside, pid_meta.as_ref()) {
        let current_pid: PathBuf = lock_pid_path(index);
        if still_the_judged_file(current_pid.as_path(), meta) {
            match (platform.rename)(current_pid.as_path(), pid_aside_path.as_path()) {
                Ok(()) => proof.set_aside.push(pid_aside_path),
                Err(error) => service_error_line(format!(
                    "the dead Git lock PID file {} could not be set aside ({error}), so it stays beside the removed lock",
                    current_pid.display()
                ).as_str()),
            }
        }
    }
    return Unheld::Removed(proof);
}

/// The pieces of the proof are controlled in the test module.
#[cfg(test)]
#[path = "service_index_unheld_removal_tests.rs"]
mod tests;
