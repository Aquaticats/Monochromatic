//! What:
//!  Turn what a removal snapshot kept into notices any worktree shows:
//! its notices and the record of each unfinished push.
//! Why:
//!  A worktree Git removed took its Git directory with it,
//! so what a snapshot holds is promoted to the directory whose notices any worktree shows,
//! and each item is removed from the snapshot as soon as it is promoted,
//! so a snapshot kept after a
//!  failure promotes only what is left on the next try and a notice already shown is not made again.
//! A failure is reported to the person and the snapshot stays,
//! because the snapshot is then the last copy of that record.
//! The promotion
//!  is its own file because the settle of every snapshot and the finish of an interrupted destroy both use it,
//! and neither may depend on the other's file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const complete = await promote(commonDir, snapshot, problems);
//! promoteSnapshot(commonDir, snapshot, problems);
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::{
    debug,
    warn,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::record_of_a_failed_backup_push::record_lost_push;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_record_text::ORPHAN_NOTICE_DIRECTORY;
use crate::waits_logs_names_and_checksums_used_everywhere::who_claimed_a_queued_push_and_whether_it_still_runs::claimant_record_and_its_push_programs::{
    Claimant,
    claimant_of,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    CLAIMED,
    parse_claim_name,
};
use std::path::{
    Path,
    PathBuf,
};

/// Tag used for diagnostics from this module.
const TAG: &str = "worktreeRemovalSnapshotPromotion";

/// Directory in a snapshot that holds copies of the notices.
pub(crate) const NOTICES: &str = "notices";

/// Directory in a snapshot that holds copies of the unfinished push records,
/// named `<state>-<record>`.
pub(crate) const WORK: &str = "work";

/// The files of a directory,
/// or none when it cannot be read.
pub(crate) fn files_of(directory: &Path) -> Vec<PathBuf> {
    let Ok(listing) = std::fs::read_dir(directory) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = Vec::new();
    for entry in listing.flatten() {
        let path: PathBuf = entry.path();
        if path.is_file() {
            paths.push(path);
        }
    }
    paths.sort();
    return paths;
}

/// The name of a file as text.
pub(crate) fn name_of(path: &Path) -> String {
    return match path.file_name() {
        Some(name) => name.to_string_lossy().into_owned(),
        None => String::new(),
    };
}

/// What:
///  The text of one record of a snapshot,
///  read as a plain file.
/// Why:
///  A record's name sits beside a checkout and may hold a named pipe,
///  and an open that waited for a writer there would hold the command that settles the snapshot for ever;
///  a record that is not text is one this command cannot promote,
///  which the caller reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// savedRecordText(path) // string; throws
/// ```
fn saved_record_text(path: &Path) -> std::io::Result<String> {
    let bytes: Vec<u8> = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file(
        path,
        crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::SMALL_FILE_LIMIT,
    )?;
    return String::from_utf8(bytes).map_err(std::io::Error::other);
}

/// What:
///  Whether a file in a snapshot's `work` folder is a claimed push whose process still runs.
/// Why:
///  A snapshot keeps a claimed push until the process the claim names has ended,
///  and only then does the next command report it as one that may not have finished.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// snapshotClaimedPushRuns(workDir, name) // name starts with 'claimed-push-' and claimantOf(workDir, generation) is 'runs' or 'push-runs'
/// ```
pub(crate) fn snapshot_claimed_push_runs(
    work_directory: &Path,
    name: &str,
) -> bool {
    // What: The claim's own file name behind the snapshot's state prefix.
    // Why:  the generation sits in the claim's name, which is the snapshot's prefix followed by the state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prefix = `${CLAIMED}-`; const claim = name.startsWith(prefix) ? name.slice(prefix.length) : undefined;
    // ```
    let prefix: String = format!("{CLAIMED}-");
    let Some(claim) = name.strip_prefix(prefix.as_str()) else {
        return false;
    };
    if !claim.starts_with(format!("{}-", WorkKind::Push.name()).as_str()) {
        return false;
    }
    // What: The generation of the claim and the clock reading it was stamped with,
    // or nothing for a name of an earlier release.
    // Why:  the generation names the folder of the process that holds the claim,
    //       and the reading says whether that process belonged to a boot this machine has left.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parsed = parseClaimName(claim); if (parsed === undefined) return false; const [generation, heldSince] = parsed;
    // ```
    let Some((generation, held_since)) = parse_claim_name(claim) else {
        return false;
    };
    // What: Whether the claim was stamped in another boot of this machine.
    // Why:  a restart ends every process of the boot before it, so no process the claim names can still run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ClaimTime.read().isPastTheBootOf(heldSince)) return false;
    // ```
    if ClaimTime::read().is_past_the_boot_of(&held_since) {
        return false;
    }
    // What: Whether the process the claim names still runs, or a push program it started does.
    // Why:  a file alone is no proof a push runs; a claim without a living process is settled and reported.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ['runs', 'push-runs'].includes(claimantOf(workDirectory, generation));
    // ```
    return matches!(
        claimant_of(work_directory, generation),
        Claimant::Runs | Claimant::PushRuns
    );
}

/// Moves one saved notice to the notices any worktree shows;
/// a notice another command already moved is not a failure.
pub(crate) fn promote_notice(
    orphans: &Path,
    path: &Path,
) -> std::io::Result<()> {
    create_private_directory_all(orphans)?;
    return match std::fs::rename(path, orphans.join(name_of(path))) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error),
        Ok(()) | Err(_) => Ok(()),
    };
}

/// What:
///  Turns what a snapshot of a removed worktree kept into notices any worktree shows,
/// and removes what it promoted;
/// whether everything was promoted.
/// Why:
///   Each item is removed from the snapshot as soon as it is promoted,
/// so a snapshot kept after a failure promotes only what is
///  left on the next try and a notice already shown is not made again.
/// A failure is reported to the person and the snapshot stays,
/// because the snapshot is then the last copy of that record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const complete = await promote(commonDir, snapshot, problems)
/// ```
pub(crate) fn promote(
    common_dir: &Path,
    snapshot: &Path,
    problems: &mut Vec<String>,
) -> bool {
    let orphans: PathBuf = common_dir.join(ORPHAN_NOTICE_DIRECTORY);
    let mut complete: bool = true;
    for path in files_of(snapshot.join(NOTICES).as_path()) {
        if let Err(error) = promote_notice(orphans.as_path(), path.as_path()) {
            complete = false;
            let said: String = format!(
                "The push failure notice {} of a removed worktree could not be kept for you ({error}). It stays in {}; once that is fixed, any git command shows it.",
                name_of(path.as_path()),
                snapshot.display()
            );
            debug(TAG, said.as_str());
            problems.push(said);
        }
    }
    let work_directory: PathBuf = snapshot.join(WORK);
    for path in files_of(work_directory.as_path()) {
        if snapshot_claimed_push_runs(work_directory.as_path(), name_of(path.as_path()).as_str()) {
            complete = false;
            continue;
        }
        // A plain file, so a name that holds a named pipe is a record that cannot be read rather than a wait with no end.
        let text: String = match saved_record_text(path.as_path()) {
            Ok(read) => read,
            // Another command promoted it first.
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => {
                complete = false;
                let said: String = format!(
                    "The saved record {} of a removed worktree's unfinished push could not be read ({error}); it stays in {}.",
                    name_of(path.as_path()),
                    snapshot.display()
                );
                debug(TAG, said.as_str());
                problems.push(said);
                continue;
            }
        };
        match WorkItem::decode(text.as_str()) {
            Ok(found) => {
                match record_lost_push(common_dir, found.branch_ref.as_str(), found.oid.as_str()) {
                    Ok(()) => {
                        // Removed now, so that a try after a failure elsewhere in this snapshot does not record the push again.
                        if let Err(error) = std::fs::remove_file(path.as_path()) {
                            warn(
                                TAG,
                                format!(
                                    "removing the promoted record {} failed: {error}",
                                    path.display()
                                )
                                .as_str(),
                            );
                        }
                    }
                    Err(reason) => {
                        complete = false;
                        let said: String = format!(
                            "The backup push of {} for commit {} had not finished when its worktree was removed, and noting that failed ({reason}). \
                         The record stays in {}; once that is fixed, any git command shows it.",
                            found.branch_ref,
                            found.oid,
                            snapshot.display()
                        );
                        debug(TAG, said.as_str());
                        problems.push(said);
                    }
                }
            }
            Err(reason) => {
                // A record that cannot be read now cannot be read later: it is said once and dropped.
                let said: String = format!(
                    "A saved record of an unfinished push of a removed worktree is unreadable ({reason}), so that push is not reported: {}",
                    path.display()
                );
                debug(TAG, said.as_str());
                problems.push(said);
                let _dropped = std::fs::remove_file(path.as_path());
            }
        }
    }
    return complete;
}

/// What:
///  Promote what one snapshot kept and remove it when everything went through.
/// Why:
///   Two callers settle one snapshot:
/// the settle of every snapshot,
/// and the finish of an interrupted destroy,
/// which promotes the snapshot it just took before that registration goes.
/// A failure keeps the snapshot,
/// which is then the last copy of that record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// promoteSnapshot(commonDir, snapshot, problems)
/// ```
pub(crate) fn promote_snapshot(
    common_dir: &Path,
    snapshot: &Path,
    problems: &mut Vec<String>,
) {
    if promote(common_dir, snapshot, problems) {
        let _settled = std::fs::remove_dir_all(snapshot);
    }
}
