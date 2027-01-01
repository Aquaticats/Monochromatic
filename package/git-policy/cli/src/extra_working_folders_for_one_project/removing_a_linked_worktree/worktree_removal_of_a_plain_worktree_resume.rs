//! What:
//!  Resuming and finishing the recorded removal of a plain worktree whose command was killed.
//! Why:
//!  A kill after the clean record leaves either a half-deleted worktree or a registration whose folder is gone;
//!  the next removal or command finishes it,
//!  and anything newer than the removal keeps the worktree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = resumeARecordedPlainRemoval(request);
//! finishRecordedPlainRemovals(commonDir);
//! ```

use super::worktree_removal_of_a_plain_worktree::{
    PLAIN_REMOVALS_FOLDER,
    PlainRecord,
    RECORD_LIMIT,
    read_plain_removal,
    forget_plain_record,
    mark_destroyed,
    record_of_removal,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_clears_the_ahead_pool::clear_the_pools_ahead_of_a_worktree;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_finishes_an_interrupted_destroy::owner_may_be_running;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_only_deletions::{
    Reported,
    reported_outside,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_what_stood_when_it_was_allowed::what_is_newer;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_outcome::RemoveOutcome;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_request_and_last_look::{
    RemoveRequest,
    TAG,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::emptying_a_held_folder_step_by_step::{
    empty_directory_taking_last,
    verify_below,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::remove_at;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::{
    ObjectId,
    identity_of,
    identity_of_path,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_names::handle_path;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::{
    open_directory_at,
    open_root,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::removing_a_folder_tree_below_a_held_parent_folder::remove_tree_beneath;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::is_a_staging_name;
use std::ffi::OsStr;
use std::fs::File;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Finish a plain removal an earlier command wrote a record for,
///  or answer the refusal that keeps the worktree when something arrived after the removal began,
///  or nothing when no record names this worktree.
/// Why:
///  This is asked before the removal's conditions and its cleanliness proof,
///  because the record itself is the proof that the missing entries are this program's own;
///  only a tree whose remaining entries are unchanged and beside which nothing newer stands goes on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = resumeARecordedPlainRemoval(request); // RemoveOutcome | undefined
/// ```
pub(crate) fn resume_a_recorded_plain_removal(
    request: &RemoveRequest<'_>
) -> Option<RemoveOutcome> {
    let target: &Path = request.plan.target.as_path();
    let (record_path, record): (PathBuf, PlainRecord) =
        record_of_removal(request.common_dir, target)?;
    let recorded_admin: PathBuf = request
        .common_dir
        .join("worktrees")
        .join(record.id.as_str());
    if matches!(identity_of_path(recorded_admin.as_path()), Ok(found) if found != record.admin) {
        // What: a registration of the recorded name stands and is another one.
        // Why:  the old one was pruned and a new worktree was made at its place,
        //       so this record says nothing about it and the ordinary removal judges the new worktree.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (registration !== record.registration) { forget(record); return undefined; }
        // ```
        forget_plain_record(request.common_dir, target);
        return None;
    }
    if record.destroyed {
        return Some(finish_a_plain_registration(
            request.common_dir,
            target,
            &record,
        ));
    }
    let folder_stands: bool = std::fs::symlink_metadata(target).is_ok();
    if !folder_stands {
        mark_destroyed(record_path.as_path());
        return Some(finish_a_plain_registration(
            request.common_dir,
            target,
            &record,
        ));
    }
    let worktree_now: ObjectId = match identity_of_path(target) {
        Ok(found) => found,
        Err(error) => {
            return Some(RemoveOutcome::Incomplete(format!(
                "monochromatic-git-policy-cli: the worktree {} of a removal that began cannot be examined ({error}); nothing was removed and its record stays.",
                target.display()
            )));
        }
    };
    if worktree_now != record.worktree {
        forget_plain_record(request.common_dir, target);
        return Some(RemoveOutcome::Refused(format!(
            "monochromatic-git-policy-cli: the worktree {} is not the one an earlier removal judged clean, so that record was dropped and nothing was removed.",
            target.display()
        )));
    }
    let admin_path: PathBuf = request
        .common_dir
        .join("worktrees")
        .join(record.id.as_str());
    let reported: Reported = reported_outside(request.context, target, admin_path.as_path(), &[]);
    if reported == Reported::Something {
        return Some(RemoveOutcome::Refused(format!(
            "monochromatic-git-policy-cli: the removal of {} began and was cut short, and what stands there now is more than the entries it removed: a file was added or changed after the removal began. Nothing was removed; `git worktree remove --force -- {}` removes every entry of it together with what arrived, and moving that out first lets this removal go on.",
            target.display(),
            quoted_operand(target)
        )));
    }
    if let Some(newer) = what_is_newer(record_path.as_path(), target) {
        return Some(RemoveOutcome::Refused(format!(
            "monochromatic-git-policy-cli: the removal of {} began and was cut short, and {} is newer than it, so nothing was removed over it. Move or remove that entry and run the removal again; keep it and run `git worktree remove --force -- {}` if the whole worktree must go.",
            target.display(),
            newer.display(),
            quoted_operand(target)
        )));
    }
    debug(
        TAG,
        format!(
            "the plain removal of {} began and was cut short; this command finishes it",
            target.display()
        )
        .as_str(),
    );
    let parent_path: PathBuf = match target.parent() {
        Some(found) => found.to_path_buf(),
        None => {
            return Some(RemoveOutcome::Incomplete(String::from(
                "the worktree has no parent directory",
            )));
        }
    };
    let parent: File = match open_root(parent_path.as_path()) {
        Ok(found) => found,
        Err(error) => {
            return Some(RemoveOutcome::Incomplete(format!(
                "the directory {} cannot be opened ({error})",
                parent_path.display()
            )));
        }
    };
    let Some(name) = target.file_name() else {
        return Some(RemoveOutcome::Incomplete(String::from(
            "the worktree has no last component",
        )));
    };
    if let Err(reason) =
        remove_tree_beneath(parent_path.as_path(), &parent, name, Some(record.worktree))
    {
        return Some(RemoveOutcome::Incomplete(format!(
            "monochromatic-git-policy-cli: finishing the removal of {} stopped: {reason}. Its record stays for the next command.",
            target.display()
        )));
    }
    mark_destroyed(record_path.as_path());
    return Some(finish_a_plain_registration(
        request.common_dir,
        target,
        &record,
    ));
}

/// The operand of a printed command,
/// quoted and guarded against a leading dash.
pub(super) fn quoted_operand(target: &Path) -> String {
    return monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(target.as_os_str().as_encoded_bytes());
}

/// What:
///  Clear the registration a plain removal's record names,
///  and drop the record.
/// Why:
///  The folder is gone and the registration is all that is left;
///  the record's admin identity proves the registration is still the one proven clean.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = finishAPlainRegistration(request, record);
/// ```
fn finish_a_plain_registration(
    common_dir: &Path,
    target: &Path,
    record: &PlainRecord,
) -> RemoveOutcome {
    let worktrees_path: PathBuf = common_dir.join("worktrees");
    let admin_path: PathBuf = worktrees_path.join(record.id.as_str());
    let worktrees: File = match open_root(worktrees_path.as_path()) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            forget_plain_record(common_dir, target);
            crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_forgets_the_folder::forget_the_removed_folder(target, common_dir);
            return RemoveOutcome::RemovedFileByFile;
        }
        Err(error) => {
            return RemoveOutcome::Incomplete(format!(
                "the registrations in {} cannot be opened ({error})",
                worktrees_path.display()
            ));
        }
    };
    let admin: File = match open_directory_at(&worktrees, OsStr::new(record.id.as_str())) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            forget_plain_record(common_dir, target);
            crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_forgets_the_folder::forget_the_removed_folder(target, common_dir);
            return RemoveOutcome::RemovedFileByFile;
        }
        Err(error) => {
            return RemoveOutcome::Incomplete(format!(
                "{} cannot be opened ({error})",
                admin_path.display()
            ));
        }
    };
    match identity_of(&admin) {
        Ok(found) if found == record.admin => {}
        Ok(_other) => {
            // What: the record goes, the registration stays.
            // Why:  a record of a registration that is gone would speak for every later one of that name.
            // In TS you'd write (pseudocode):
            // ```ts
            // forget(record);
            // ```
            forget_plain_record(common_dir, target);
            return RemoveOutcome::Incomplete(format!(
                "monochromatic-git-policy-cli: {} is not the registration the removal was proven against, so it was left untouched.",
                admin_path.display()
            ));
        }
        Err(error) => {
            return RemoveOutcome::Incomplete(format!(
                "the identity of {} cannot be read ({error})",
                admin_path.display()
            ));
        }
    }
    if let Err(reason) =
        clear_the_pools_ahead_of_a_worktree(common_dir, handle_path(&admin).as_path())
    {
        return RemoveOutcome::Incomplete(format!(
            "the snapshots ahead in {} cannot be removed ({reason})",
            admin_path.display()
        ));
    }
    if let Err(error) = verify_below(&admin, admin_path.as_path())
        .and_then(|()| return empty_directory_taking_last(&admin, admin_path.as_path(), "gitdir"))
    {
        return RemoveOutcome::Incomplete(format!(
            "the registration {} cannot be emptied ({error})",
            admin_path.display()
        ));
    }
    drop(admin);
    if let Err(error) = remove_at(&worktrees, OsStr::new(record.id.as_str()), true) {
        return RemoveOutcome::Incomplete(format!(
            "the registration {} cannot be removed ({error})",
            admin_path.display()
        ));
    }
    let _kept = std::fs::remove_dir(worktrees_path.as_path());
    forget_plain_record(common_dir, target);
    crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_forgets_the_folder::forget_the_removed_folder(target, common_dir);
    debug(
        TAG,
        format!(
            "finished the recorded removal of {}: its registration is gone",
            target.display()
        )
        .as_str(),
    );
    return RemoveOutcome::RemovedFileByFile;
}

/// What:
///  Finish every recorded plain removal whose folder is gone,
///  on every command of the repository,
///  and leave a record whose folder still stands for the next removal to resume.
/// Why:
///  A kill between the folder's removal and its registration's leaves a registration naming nothing;
///  the record says the folder was proven clean and destroyed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const record of records) if (record.destroyed || !exists(record.target)) finish(record);
/// ```
pub(crate) fn finish_recorded_plain_removals(common_dir: &Path) {
    let folder: PathBuf = common_dir.join(PLAIN_REMOVALS_FOLDER);
    let Ok(listing) = std::fs::read_dir(folder.as_path()) else {
        return;
    };
    for entry in listing.flatten() {
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if is_a_staging_name(name.as_str()) {
            continue;
        }
        let Ok(bytes) = read_plain_file(entry.path().as_path(), RECORD_LIMIT) else {
            continue;
        };
        let Some(record) = read_plain_removal(bytes.as_slice()) else {
            continue;
        };
        if !record.destroyed && std::fs::symlink_metadata(record.target.as_path()).is_ok() {
            continue;
        }
        if owner_may_be_running(record.owner.as_ref()) {
            continue;
        }
        let _outcome = finish_a_plain_registration(common_dir, record.target.as_path(), &record);
    }
}
