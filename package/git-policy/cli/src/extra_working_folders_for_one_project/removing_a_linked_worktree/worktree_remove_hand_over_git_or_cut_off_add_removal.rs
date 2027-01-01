//! What:
//!  The last step of a service removal of a whole worktree:
//!  the removal of a worktree whose add was cut off before its index by this program,
//!  or real Git's own removal with the force a cut-short earlier attempt needs.
//! Why:
//!  Git's own removal compares every tracked file of the branch with a missing index and refuses the worktree
//!  (issue 7002),
//!  so the exact cut-off state is removed here by the same steps the person's own removal takes.
//!  Everything else is Git's to remove,
//!  as before,
//!  and a command killed in the middle of that removal is finished by
//!  the next attempt with the one force that deletion needs.
//!  It is its own file because `worktree_remove_hand_over_service_removal.rs` is at the crate's code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const verdict = removeTheWorktreeWithGitOrAsACutOffAdd(work);
//! ```

use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_cut_off_add_gate::the_worktree_is_an_add_cut_off_before_its_index;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_begun_record::{
    begun_identity,
    record_begun,
    TAG,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_finished_removal::finished_removing;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_kept_worktree_notice::keep_the_worktree;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_records_beside_the_registration::read_removal_identity;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_operations::LinuxOperations;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_outcome::RemoveOutcome;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::Registration;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_request_and_last_look::RemoveRequest;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_when_every_condition_holds::remove_with;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::RemovePlan;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
/// Import the record written before Git removes a worktree and the look after it.
/// What:
///     `before_git_removes` writes the record,
/// `after_git_removed` deletes what Git left,
/// and `tell_what_stays` keeps the sentence about what cannot be deleted for the next command.
/// Why:
///     The commit service's removal ends the same way a typed one does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { beforeGitRemoves, afterGitRemoved, tellWhatStays } from './finishesWhatGitLeft';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_finishes_what_git_left::{
    HandedToGit,
    WhatGitLeft,
    after_git_removed,
    before_git_removes,
    tell_what_stays,
};
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// The request with its pathspecs declared the wrapper's own.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::global_arguments_pathspec_modes::own_pathspecs;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
    GitRequest,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  What the service's last removal step reads and where its answer goes.
/// Why:
///  The service already resolved Git,
///  the registration,
///  the kept commits and the branch,
///  and this step answers the verdict the service returns for the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheGitRemoval = { context, item, target, registration, pool, branch, keptSaid };
/// ```
pub(super) struct TheGitRemoval<'a> {
    /// How to start real Git and the repository it starts in.
    pub(super) context: &'a GitContext,
    /// The durable record this service removal acts on.
    pub(super) item: &'a WorkItem,
    /// The worktree path the record names.
    pub(super) target: &'a Path,
    /// The registration of the worktree in the repository.
    pub(super) registration: &'a Registration,
    /// The pool path read before the removal,
    /// and its administrative path.
    pub(super) pool: Option<(PathBuf, PathBuf)>,
    /// The branch the worktree held,
    /// for the finished-removal verdict.
    pub(super) branch: &'a str,
    /// The sentences about kept commits the service reports when it keeps the worktree.
    pub(super) kept_said: &'a [String],
    /// Whether a `FETCH_HEAD` line from a network remote is no reason to keep this worktree,
    /// which is so for a worktree whose branch landed.
    pub(super) remote_fetch_is_no_reason: bool,
}

/// What:
///  Remove the worktree by this program when its add was cut off before its index,
///  and by real Git otherwise,
///  answering the verdict for the record.
/// Why:
///  A cut-off add has no index and Git's own removal refuses it as if every tracked file were deleted,
///  so the exact state takes the same removal steps as the person's own command.
///  A worktree with an index,
///  or one whose cut-off shape a guard refuses,
///  keeps its words and Git's own removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const verdict = removeTheWorktreeWithGitOrAsACutOffAdd(work);
/// ```
pub(super) fn remove_the_worktree_with_git_or_as_a_cut_off_add(work: TheGitRemoval<'_>) -> Verdict {
    let TheGitRemoval {
        context,
        item,
        target,
        registration,
        pool,
        branch,
        kept_said,
        remote_fetch_is_no_reason,
    } = work;
    let identity = match read_removal_identity(target, registration.admin.as_path()) {
        Ok(identity) => identity,
        Err(reason) => {
            return keep_the_worktree(item, target, Some(&registration.admin), &reason, kept_said);
        }
    };
    let begun: Option<String> = begun_identity(item.git_dir.as_path(), item.id().as_str());
    record_begun(
        item.git_dir.as_path(),
        item.id().as_str(),
        identity.current.as_str(),
    );
    let mut force: bool = false;
    let mut recorded: bool = false;
    if let Some(before) = begun {
        if !identity.matches(&before) {
            return keep_the_worktree(
                item,
                target,
                Some(registration.admin.as_path()),
                "a removal of another worktree at this path began and was cut short, so nothing here is this record's to finish",
                kept_said,
            );
        }
        if !crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_only_deletions::only_deletions(
            context,
            target,
            registration.admin.as_path(),
        ) {
            return keep_the_worktree(
                item,
                target,
                Some(registration.admin.as_path()),
                "a removal of this worktree began and a kill cut it short, and this worktree now holds a file Git would keep, so the removal is not finished over it",
                kept_said,
            );
        }
        force = true;
        debug(
            TAG,
            format!(
                "the removal of {} began and was cut short; it is finished now",
                target.display()
            )
            .as_str(),
        );
    }
    if !force {
        match the_worktree_is_an_add_cut_off_before_its_index(
            context,
            target,
            registration.admin.as_path(),
            item.git_dir.as_path(),
        ) {
            Ok(true) => {
                let plan: RemovePlan = RemovePlan {
                    target: target.to_path_buf(),
                    operand: target.as_os_str().to_os_string(),
                    force: false,
                };
                let request: RemoveRequest<'_> = RemoveRequest {
                    context,
                    plan: &plan,
                    common_dir: item.git_dir.as_path(),
                    last_look: None,
                    remote_fetch_is_no_reason,
                };
                match remove_with(&LinuxOperations, &request) {
                    RemoveOutcome::Removed
                    | RemoveOutcome::RemovedFileByFile
                    | RemoveOutcome::RenamedAside
                    | RemoveOutcome::DestroyedInPlace
                    | RemoveOutcome::RemovedAround(_)
                    | RemoveOutcome::RemovedAroundNothingLeft => {
                        return finished_removing(item, pool, branch);
                    }
                    RemoveOutcome::Refused(report) | RemoveOutcome::Incomplete(report) => {
                        return keep_the_worktree(
                            item,
                            target,
                            Some(registration.admin.as_path()),
                            report.as_str(),
                            kept_said,
                        );
                    }
                    RemoveOutcome::LeftToGit => {}
                    RemoveOutcome::LeftToGitAfterRecording(fingerprint) => {
                        if let Some(written_fingerprint) = fingerprint.as_deref() {
                            crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_deletions_for_service_work::remember_recorded_deletions_for_work_item(
                                item.git_dir.as_path(),
                                item,
                                written_fingerprint,
                            );
                        }
                        recorded = true;
                    }
                }
            }
            Ok(false) => {}
            Err(reason) => {
                return keep_the_worktree(
                    item,
                    target,
                    Some(registration.admin.as_path()),
                    reason.as_str(),
                    kept_said,
                );
            }
        }
    }
    // The proof was made before this hand-over, and Git's own removal starts here: a commit on a detached `HEAD`, or a
    // file behind an `assume-unchanged` mark, made since that reading is Git work this destroy would delete, so the
    // question is asked once more in the moment the destroy is decided.
    if let Some(why) =
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_git_work_it_would_destroy::git_work_it_would_destroy(
            context,
            item.git_dir.as_path(),
            target,
            registration.admin.as_path(),
            remote_fetch_is_no_reason,
        )
    {
        return keep_the_worktree(
            item,
            target,
            Some(registration.admin.as_path()),
            why.as_str(),
            kept_said,
        );
    }
    if !recorded {
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_deletions::record_the_entries_a_removal_takes_for_service_work(
            context,
            item.git_dir.as_path(),
            registration.admin.as_path(),
            target,
            item,
        );
    }
    let mut arguments: Vec<OsString> = vec![OsString::from("worktree"), OsString::from("remove")];
    if force {
        arguments.push(OsString::from("--force"));
    }
    arguments.push(target.to_path_buf().into_os_string());
    // The record of the folder is written before Git can end the registration, so a kill leaves something to finish.
    let handed: Option<HandedToGit> = before_git_removes(item.git_dir.as_path(), target);
    let removal: GitRequest = GitRequest::new(item.repository.as_path(), arguments.as_slice());
    let ran: Result<GitOutput, _> = run_git(context, &removal);
    // A test ends the service here.
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::reach(
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::WORKTREE_REMOVAL_GIT_ENDED,
    );
    // What:     `if let Some(record) = ..` runs the block only when the record is there.
    // Why:      A removal Git ended part way is finished here, and what cannot be deleted is told.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (handed) { const left = afterGitRemoved(gitDir, handed); if (left !== 'nothing') return finished(); }
    // ```
    if let Some(record) = handed.as_ref() {
        // `match` picks what follows from what was found; `Nothing` leaves Git's own answer to be read below.
        match after_git_removed(item.git_dir.as_path(), record) {
            WhatGitLeft::Finished => return finished_removing(item, pool, branch),
            WhatGitLeft::Stays(report) => {
                tell_what_stays(item.git_dir.as_path(), target, report.as_str());
                return finished_removing(item, pool, branch);
            }
            WhatGitLeft::Nothing => {}
        }
    }
    let mut output: GitOutput = match ran {
        Ok(finished) => finished,
        Err(error) => {
            return Verdict::Retry(format!(
                "Git could not be started to remove {} ({error})",
                target.display()
            ));
        }
    };
    if !force
        && output.code != Some(0)
        && String::from_utf8_lossy(output.stderr.as_slice()).contains("modified or untracked files")
    {
        // Ask the worktree's status and drop only stale folder entries; if
        // nothing else is listed, Git refused over a folder that no longer
        // holds an untracked file, and the removal is retried without the cache.
        let status: GitRequest = GitRequest::new(
            target,
            &[
                "--no-optional-locks",
                "status",
                "--porcelain",
                "--untracked-files=normal",
            ],
        );
        if let Ok(listed) = run_git(context, &status)
            && listed.code == Some(0)
        {
            let cleaned: Vec<u8> =
                crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::does_this_worktree_hold_uncommitted_state::without_stale_untracked_folders(
                    listed.stdout.as_slice(),
                    false,
                    |query_arguments: &[OsString]| {
                        let question: GitRequest =
                            own_pathspecs(GitRequest::new(target, query_arguments));
                        let answer: std::io::Result<GitOutput> = run_git(context, &question);
                        let Ok(finished) = answer else {
                            return None;
                        };
                        if finished.code != Some(0) {
                            return None;
                        }
                        return Some(
                            crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::does_this_worktree_hold_uncommitted_state::nul_separated_paths(finished.stdout.as_slice()),
                        );
                    },
                );
            if cleaned.iter().all(|byte| return *byte == b'\n') {
                let mut retry: GitRequest =
                    GitRequest::new(item.repository.as_path(), arguments.as_slice());
                retry.environment.push((
                    std::ffi::OsString::from("GIT_DISABLE_UNTRACKED_CACHE"),
                    std::ffi::OsString::from("1"),
                ));
                if let Ok(again) = run_git(context, &retry) {
                    output = again;
                }
            }
        }
    }
    if output.code != Some(0) {
        let words: String = String::from_utf8_lossy(output.stderr.as_slice())
            .trim()
            .to_owned();
        // Git kept it, and the merge that asked for the removal is over: the person reads why on their next command, not
        // only in this service's journal.
        return keep_the_worktree(
            item,
            target,
            Some(registration.admin.as_path()),
            format!("Git refused to remove it: {words}").as_str(),
            kept_said,
        );
    }
    return finished_removing(item, pool, branch);
}
