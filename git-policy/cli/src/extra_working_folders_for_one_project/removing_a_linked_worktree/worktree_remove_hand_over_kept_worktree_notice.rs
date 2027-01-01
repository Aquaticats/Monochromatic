//! What:
//!  What a removal says and records when it keeps a worktree:
//!  the reason,
//!  the commits a reference lock held,
//!  and the notice the next command of the repository shows.
//! Why:
//!  A worktree this program kept is the person's until they say otherwise,
//!  and the command that would have said so is over:
//!  the record is the only thing left that speaks,
//!  and the notice is what reaches the person on their next command.
//!  The verdict is a failure,
//!  because a `done` record means the worktree is gone,
//!  which this one is not.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! keepTheWorktree(item, target, registration, why, keptCommits): Verdict
//! ```

use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_kept_notices::{
    doctor_kept_worktree_lines as doctor_pending_kept_worktree_lines,
    doctor_line,
    parse_record,
    record_kept_worktree,
};
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_landed_registrations::branch_of_registration;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_tips_merged_into_a_destination::{
    KeptNoticeRecord,
    RememberedKept,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry::{
    decode,
    encode,
    kept_retry_directory,
    record_name,
    remembered_kept,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_kept_notice_meaning::reason_meaning;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_records_beside_the_registration::identity_standing_there;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_shown_then_removed::Notice;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file_unsynced;
use std::path::{
    Path,
    PathBuf,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::warn;

/// The tag used for diagnostics from this module.
const TAG: &str = "keptNotice";

/// The branch a notice names when nothing it reads says which branch the worktree has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_BRANCH = 'a head with no branch';
/// ```
const NO_BRANCH: &str = "a head with no branch";

/// What:
///  Keep the worktree,
///  say why in the repository's kept-worktree notices,
///  and answer the failing verdict that keeps the record from being read as a removal that happened.
/// Why:
///  A worktree this program kept is the person's until they say otherwise,
///  and the command that would have said so is over:
///  the record is the only thing left that speaks,
///  and the notice is what reaches the person on their next command.
///  The verdict is a failure because a `done` record means the worktree is gone,
///  which this one is not.
///
/// `registration` is the administrative directory whose `HEAD` names the branch,
///  and nothing when the removal could not read one,
///  which is the reading that keeps the worktree in the first place:
///  the notice then names no branch instead of guessing at one
///  (issue 6355).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// keepTheWorktree(item, target, registration ?? undefined, why): Verdict
/// ```
pub(crate) fn keep_the_worktree(
    item: &WorkItem,
    target: &Path,
    registration: Option<&Path>,
    why: &str,
    kept_commits: &[String],
) -> Verdict {
    // What:     `match registration { Some(admin) => ..., None => ... }` reads the branch from the registration's `HEAD`
    //           when there is a registration to read, and answers the notice's own words for a branch nobody can name.
    // Why:      A person who reads why their worktree stayed is told which branch it held wherever a record still says so.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const branch = registration === undefined ? NO_BRANCH : branchOfRegistration(registration) ?? NO_BRANCH;
    // ```
    let branch: String = match registration {
        Some(admin) => match branch_of_registration(admin) {
            Some(branch) => branch,
            None => String::from(NO_BRANCH),
        },
        None => String::from(NO_BRANCH),
    };
    // A commit a reference lock held reached a reference of this repository before anything was read here, and a person
    //  who reads why their worktree stayed should read that too.
    let extra: Vec<String> =
        crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_removed_notices::take_removal_extra(
            item.git_dir.as_path(),
            item.id().as_str(),
        );
    let all_commits: Vec<String> = kept_commits.iter().cloned().chain(extra).collect();
    let said: String = match all_commits.is_empty() {
        true => why.to_owned(),
        false => format!("{}. {why}", all_commits.join(". ")),
    };
    if let Err(reason) = record_kept_worktree_named_once(
        item.git_dir.as_path(),
        target,
        branch.as_str(),
        said.as_str(),
    ) {
        warn(format!(
            "the worktree {} was left in place and the notice about it could not be written: {reason}",
            target.display()
        ).as_str());
    }
    return Verdict::Failed(format!(
        "the worktree was left in place, and the next command of this repository names it: {said}"
    ));
}

/// What:
///  Record a kept worktree's notice unless its last printed notice gave the same reason.
/// Why:
///  A later landing keeps one worktree for one reason,
///  and repeating the line teaches people to skip it;
///  a new reason,
///  another branch,
///  or a worktree removed and made again is named again.
///  The state lives in the worktree's kept record,
///  so it goes when that record goes.
///
pub(crate) fn record_kept_worktree_named_once(
    common_dir: &Path,
    worktree: &Path,
    branch: &str,
    why: &str,
) -> Result<(), String> {
    if last_printed_notice_names_the_same_reason(common_dir, worktree, branch, why) {
        return Ok(());
    }
    record_kept_worktree(common_dir, worktree, branch, why)?;
    if let Err(problem) = store_kept_notice(common_dir, worktree, branch, why) {
        debug(TAG, problem.as_str());
    }
    return Ok(());
}

/// Whether the last printed notice of this worktree gave the same branch and meaning.
fn last_printed_notice_names_the_same_reason(
    common_dir: &Path,
    worktree: &Path,
    branch: &str,
    why: &str,
) -> bool {
    let Some((_path, record)): Option<(PathBuf, RememberedKept)> =
        retry_record_at(common_dir, worktree)
    else {
        return false;
    };
    let Some(notice) = record.notice.as_ref() else {
        return false;
    };
    if !notice.printed
        || notice.branch.as_str() != branch
        || notice.meaning.as_str() != reason_meaning(why).as_str()
    {
        return false;
    }
    return match identity_standing_there(worktree, record.registration.as_path()) {
        Ok(standing) => standing == record.identity,
        Err(_) => false,
    };
}

/// Keep the words of the notice just recorded in the worktree's kept record.
fn store_kept_notice(
    common_dir: &Path,
    worktree: &Path,
    branch: &str,
    why: &str,
) -> Result<(), String> {
    let Some((path, mut record)): Option<(PathBuf, RememberedKept)> =
        retry_record_at(common_dir, worktree)
    else {
        return Ok(());
    };
    record.notice = Some(KeptNoticeRecord {
        branch: branch.to_owned(),
        reason: why.trim_end_matches('\n').to_owned(),
        meaning: reason_meaning(why),
        printed: false,
    });
    return write_retry_record(path.as_path(), &record);
}

/// The kept record of this worktree when it stands and reads as this build's.
fn retry_record_at(
    common_dir: &Path,
    worktree: &Path,
) -> Option<(PathBuf, RememberedKept)> {
    let path: PathBuf = kept_retry_directory(common_dir).join(record_name(worktree));
    let text: String = read_plain_text(path.as_path()).ok()?;
    let record: RememberedKept = decode(path.as_path(), text.as_str()).ok()?;
    if record.worktree != worktree {
        return None;
    }
    return Some((path, record));
}

/// Write the kept record whole after its notice changed.
fn write_retry_record(
    path: &Path,
    record: &RememberedKept,
) -> Result<(), String> {
    return match replace_private_file_unsynced(path, encode(record).as_bytes()) {
        Ok(()) => Ok(()),
        Err(error) => Err(format!(
            "the kept-worktree record {} cannot be updated ({error})",
            path.display()
        )),
    };
}

/// What:
///  Mark the kept worktree's notice as claimed in its kept record,
///  so the next landing for the same reason writes no new notice.
/// Why:
///  The notice is claimed by one command only,
///  and that command shows it or gives it back for the next command.
///
pub(crate) fn note_kept_notice_claimed(
    common_dir: &Path,
    notice: &Notice,
) {
    let Ok(text) = read_plain_text(notice.claim.as_path()) else {
        return;
    };
    let Some((worktree, branch, why)) = parse_record(text.as_str()) else {
        return;
    };
    let Some((path, mut record)): Option<(PathBuf, RememberedKept)> =
        retry_record_at(common_dir, worktree.as_path())
    else {
        return;
    };
    let meaning: String = reason_meaning(why.as_str());
    let matching: bool = match record.notice.as_ref() {
        Some(current) => {
            !current.printed
                && current.branch.as_str() == branch.as_str()
                && current.meaning.as_str() == meaning.as_str()
        }
        None => false,
    };
    if !matching {
        return;
    }
    if let Some(current) = record.notice.as_mut() {
        current.printed = true;
    }
    if let Err(problem) = write_retry_record(path.as_path(), &record) {
        debug(TAG, problem.as_str());
    }
}

/// What:
///  Every kept worktree's doctor line,
///  from a pending notice and from the kept record that remembers one already claimed.
/// Why:
///  Doctor answers why a kept worktree stayed each time it is asked,
///  also after a command consumed the notice or a repeated reason wrote no new one.
///
pub(crate) fn doctor_kept_worktree_lines(common_dir: &Path) -> String {
    let mut lines: String = doctor_pending_kept_worktree_lines(common_dir);
    for record in remembered_kept(common_dir) {
        let Some(notice) = record.notice.as_ref() else {
            continue;
        };
        // What: a record whose directories are gone or are others now names no kept worktree.
        // Why:  a person who removed the worktree with another program would read that it was left in place until the
        //       next landing drops the record.
        let stands: bool =
            identity_standing_there(record.worktree.as_path(), record.registration.as_path())
                .is_ok_and(|standing| return standing == record.identity);
        if !stands {
            continue;
        }
        let line: String = doctor_line(
            record.worktree.as_path(),
            notice.branch.as_str(),
            notice.reason.as_str(),
        );
        if lines.contains(line.as_str()) {
            continue;
        }
        lines.push_str(line.as_str());
    }
    return lines;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_remove_hand_over_kept_worktree_notice_tests.rs"]
mod tests;
