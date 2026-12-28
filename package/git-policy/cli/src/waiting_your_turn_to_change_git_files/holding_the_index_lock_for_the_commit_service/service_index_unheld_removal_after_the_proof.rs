//! What:
//!  The judgement of an unheld `index.lock` and the removal that follows its proof of disuse:
//!  opening the lock,
//!  rechecking that it is still the judged empty unmarked file,
//!  scanning for holders and own writers,
//!  setting it aside
//!  and journaling the proof.
//! Why:
//!  The empty lock no living record and no live Git stands behind is removed only on a complete proof;
//!  the identity opened,
//!  scanned and removed must be the same in both callers,
//!  and a file a third Git made meanwhile is put back rather than overwritten.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function removeWhen(platform, index, scan, disuse): Unheld;
//! ```

use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::reach;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::error as service_error_line;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::warn;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::file_steps_that_report_why_they_failed::lock_pid_path;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::rename_that_never_replaces::rename_unsupported;
use crate::waits_logs_names_and_checksums_used_everywhere::the_record_limits_and_printed_words_of_a_judged_lock::stale_ref_lock_found::PidFile as JudgedPidFile;
use crate::running_the_real_git_program::clearing_leftover_reference_locks::judging_one_reference_lock::Judge;
use crate::running_the_real_git_program::clearing_leftover_reference_locks::lock_birth_times::birth_time_of;
use crate::waiting_your_turn_to_change_git_files::gathering_the_evidence_about_a_foreign_index_lock::index_lock_evidence::*;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::own_descriptors_that_write_the_lock::own_descriptors_of;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::putting_the_marked_file_in_place_as_the_lock::Platform;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::removing_a_stale_index_lock::*;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::service_index_unheld_removal_proof::*;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::service_index_unheld_removal_set_aside::*;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::the_names_of_the_index_lock::lock_path_of;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::service_index_unheld_removal_content::{
    RemovableIndexContent,
    removable_content,
};
use crate::waiting_your_turn_to_change_git_files::clearing_the_locks_left_by_processes_that_have_ended::lock_holder_record_reads::proved_gone_writer;
use crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::common_directory_of_a_git_directory::common_directory_of;
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_scan_evidence::HolderEvidence;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::path::PathBuf;
use super::service_index_unheld_removal_walk_reason_and_empty_folder::*;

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
pub(crate) fn remove_when(
    platform: &Platform,
    index: &Path,
    walk: Walk<'_>,
    disuse: Disuse,
) -> Unheld {
    if !cfg!(target_os = "linux") {
        return Unheld::Kept;
    }
    let lock: PathBuf = lock_path_of(index);
    let mut file: std::fs::File = match open_to_judge(lock.as_path()) {
        Ok(opened) => opened,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Unheld::Changed,
        Err(_) => return Unheld::Kept,
    };
    let Ok(opened) = file.metadata() else {
        return Unheld::Kept;
    };
    let Some(content) = (if opened.is_file() {
        removable_content(&mut file, index)
    } else {
        None
    }) else {
        return Unheld::Kept;
    };
    let cut_content: bool = content == RemovableIndexContent::NotWholeIndex;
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
    // A cut lock whose PID file names a number this table does not have is cleared only where a record of our own
    // commands proves that very process ended: a Git of another PID namespace writes such a number too.
    let pid_gone_without_record: bool = cut_content
        && matches!(&pid_file, PidFile::Owner(pid, owner) if owner.gone() && proved_gone_writer(common_directory_of(index.parent().unwrap_or(Path::new("."))).as_path(), *pid).is_none());
    let disuse_proved: bool = match disuse {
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
    if !disuse_proved || (cut_content && pid_gone_without_record) {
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
    if !filled.is_file() || removable_content(&mut file, index) != Some(content) {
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
    let gone_pid: Option<i64> = match &pid_file {
        PidFile::Owner(pid, owner) if owner.gone() => Some(*pid),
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
                    let on_path_now: std::fs::Metadata =
                        match std::fs::symlink_metadata(lock.as_path()) {
                            Ok(found) => found,
                            Err(metadata_error)
                                if metadata_error.kind() == std::io::ErrorKind::NotFound =>
                            {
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
                    if !still_the_judged_file_after_a_rename_on(&on_path_now, &opened) {
                        let _removed = std::fs::remove_file(lock_aside.as_path());
                        remove_empty_set_aside_folder(folder.as_path());
                        return Unheld::Kept;
                    }
                    match (platform.unlink)(lock.as_path()) {
                        Ok(()) => {}
                        Err(unlink_error)
                            if unlink_error.kind() == std::io::ErrorKind::NotFound =>
                        {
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
                warn(
                    format!(
                        "{} was taken again after it was judged; the new lock was put back",
                        lock.display()
                    )
                    .as_str(),
                );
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
