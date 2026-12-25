//! What:
//!  The worktree a service removal goes on with to its second look,
//!  or the verdict that ends the removal before the look.
//! Why:
//!  The path check,
//!  the recorded holder,
//!  the cut-short finish,
//!  the pointer,
//!  the registration,
//!  the worktree identity,
//!  the branch,
//!  the pool,
//!  the Git setup,
//!  the held commits,
//!  the creation and the queued landing are read in this order
//!  before the look is built.
//!  It is its own file because `worktree_remove_hand_over_service_removal.rs` was at the crate's code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const worktree = theWorktreeASecondLookJudges(given, item, sight); // throws Verdict
//! ```

// What:     `use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;`
//           imports the debug line sink this file writes to.
// Why:      A path that is gone and another worktree at the same path each say a line in the journal.
//
// In TS you'd write (pseudocode):
// ```ts
// // No 1:1 equivalent — the package's own logger, called by tag.
// ```
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
// What:     `use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;`
//           imports the verdict one service removal returns.
// Why:      This step answers a `Verdict` when it stops before the second look.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Verdict } from './verdict';
// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
// What:     `use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;`
//           imports the durable record this service removal acts on.
// Why:      The path, the Git directory and the identity of the worktree come from that record.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { WorkItem } from './work_item_record';
// ```
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
// What:     `use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;`
//           imports the Git setup this removal runs its children in.
// Why:      The resolved Git is handed to the later probe of the worktree and to Git's own removal.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { GitContext } from './git_types';
// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
// What:     `use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::{Creation, UNVERIFIED_CREATION, creation_for_removal};`
//           imports the record that this program made the worktree and its reading beside the registration.
// Why:      A record without that proof keeps the worktree, and the creation is handed to the managed-clone route.
//
// In TS you'd write (pseudocode):
// ```ts
// import { creationForRemoval, UNVERIFIED_CREATION, type Creation } from './worktree_added_by_the_wrapper';
// ```
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::{
    Creation,
    UNVERIFIED_CREATION,
    creation_for_removal,
};
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_finished_removal::finished_removing;`
//           imports the finish of a removal whose cut-short attempt already ended.
// Why:      A removal that was killed after its registration ended is finished before the look.
//
// In TS you'd write (pseudocode):
// ```ts
// import { finishedRemoving } from './worktree_remove_hand_over_finished_removal';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_finished_removal::finished_removing;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_held_worktrees::{a_recorded_holder_keeps_this_removal, forget_a_gone_worktrees_held_record};`
//           imports the recorded holder that keeps this removal and the clearing of a gone worktree's record.
// Why:      A held clone waits for its holder, and a path already gone clears its held record.
//
// In TS you'd write (pseudocode):
// ```ts
// import { aRecordedHolderKeepsThisRemoval, forgetAGoneWorktreesHeldRecord } from './worktree_removal_held_worktrees';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_held_worktrees::{
    a_recorded_holder_keeps_this_removal,
    forget_a_gone_worktrees_held_record,
};
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_held_commits::{KeptCommits, keep_held_commits};`
//           imports the commits a reference lock held and the answer of keeping them.
// Why:      A commit no reference can keep stops the removal before anything goes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { keepHeldCommits, type KeptCommits } from './worktree_removal_held_commits';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_held_commits::{
    KeptCommits,
    keep_held_commits,
};
// What:     `use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::whether_this_service_sees_every_program::SightOfEveryProgram;`
//           imports the service's sight of every program.
// Why:      Finishing a cut-short removal asks whether a process works in the folder, through that sight.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { SightOfEveryProgram } from './whether_this_service_sees_every_program';
// ```
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::whether_this_service_sees_every_program::SightOfEveryProgram;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_the_checkout_a_landed_commit_is_compared_in::OwnedLanding;`
//           imports the branch a landing named and the commit that landed, as owned text.
// Why:      The queued landing is read here and lent to the second look.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { OwnedLanding } from './worktree_removal_the_checkout_a_landed_commit_is_compared_in';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_the_checkout_a_landed_commit_is_compared_in::OwnedLanding;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_begun_record::forget_begun;`
//           imports the clearing of the record that says a removal of this worktree began.
// Why:      A path that is gone already has nothing left for a later command to finish.
//
// In TS you'd write (pseudocode):
// ```ts
// import { forgetBegun } from './worktree_remove_hand_over_begun_record';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_begun_record::forget_begun;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_kept_worktree_notice::keep_the_worktree;`
//           imports the verdict that keeps the worktree and records why in the repository's notices.
// Why:      A registration that cannot be read or an unproven creation keeps the worktree this way.
//
// In TS you'd write (pseudocode):
// ```ts
// import { keepTheWorktree } from './worktree_remove_hand_over_kept_worktree_notice';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_kept_worktree_notice::keep_the_worktree;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_records_beside_the_registration::{compared_with_of, why_this_is_another_worktree};`
//           imports the recorded comparison checkout and the identity check beside the registration.
// Why:      A worktree added at the same path since the hand-over is another one and is left alone.
//
// In TS you'd write (pseudocode):
// ```ts
// import { comparedWithOf, whyThisIsAnotherWorktree } from './worktree_remove_hand_over_records_beside_the_registration';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_records_beside_the_registration::{
    compared_with_of,
    why_this_is_another_worktree,
};
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_service_git_and_pool::{the_pool_of, the_service_git};`
//           imports the Git a service removal starts and the pool of the worktree it removes.
// Why:      Both are read before Git deletes the worktree and its registration.
//
// In TS you'd write (pseudocode):
// ```ts
// import { thePoolOf, theServiceGit } from './worktree_remove_hand_over_service_git_and_pool';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_service_git_and_pool::{
    the_pool_of,
    the_service_git,
};
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::{Registration, registered_worktree};`
//           imports the registration of a worktree and the lookup that finds it.
// Why:      Every check is answered for the registration of the path the record names.
//
// In TS you'd write (pseudocode):
// ```ts
// import { registeredWorktree, type Registration } from './worktree_remove_registry';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::{
    Registration,
    registered_worktree,
};
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_finishes_a_removal_cut_short::finish_the_cut_short_removal;`
//           imports the finish of a removal a kill cut short.
// Why:      A removal killed after Git ended its registration is finished before the registration is read again.
//
// In TS you'd write (pseudocode):
// ```ts
// import { finishTheCutShortRemoval } from './worktree_removal_finishes_a_removal_cut_short';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_finishes_a_removal_cut_short::finish_the_cut_short_removal;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_puts_back_the_pointer_git_deleted::put_back_the_pointer_git_deleted;`
//           imports the rewriting of a `.git` file a killed removal deleted.
// Why:      The checks below cannot ask Git about the worktree without it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { putBackThePointerGitDeleted } from './worktree_removal_puts_back_the_pointer_git_deleted';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_puts_back_the_pointer_git_deleted::put_back_the_pointer_git_deleted;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_begun_record::TAG;`
//           imports the tag every log line of this subject carries.
// Why:      The journal lines this step writes carry that same tag.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TAG } from './worktree_remove_hand_over_begun_record';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_begun_record::TAG;
// What:     `use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log;`
//           imports the commit service's own log line writer.
// Why:      The sentences about kept commits are written to the service's log before the removal goes on.
//
// In TS you'd write (pseudocode):
// ```ts
// // No 1:1 equivalent — the package's own logger.
// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log;
// What:     `use std::path::{Path, PathBuf};` imports the borrowed path type and its owned sibling.
// Why:      The worktree path is made once as an owned path and its parts are lent to the checks.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Path, PathBuf } from '../paths';
// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The facts of one worktree that a service removal goes on with to its second look.
/// Why:
///  Every field is read before the look is built,
///  in the order the removal requires,
///  and the caller only builds the look from them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AWorktreeForTheSecondLook = {
///   target: string; registration: Registration; branch: string; pool?: [string, string];
///   context: GitContext; kept: KeptCommits; creation: Creation; source?: string;
///   landedOn?: OwnedLanding; remoteFetchIsNoReason: boolean;
/// };
/// ```
pub(crate) struct AWorktreeForTheSecondLook {
    /// The absolute path of the worktree the record names.
    pub(crate) target: PathBuf,
    /// The registration the path belongs to.
    pub(crate) registration: Registration,
    /// The branch the worktree held,
    /// or its absence text.
    pub(crate) branch: String,
    /// The pool of the worktree's shadow,
    /// read before Git deletes the worktree.
    pub(crate) pool: Option<(PathBuf, PathBuf)>,
    /// The Git setup this removal runs its children in.
    pub(crate) context: GitContext,
    /// The commits a reference lock held,
    /// with the sentences to report.
    pub(crate) kept: KeptCommits,
    /// The record that this program made the worktree.
    pub(crate) creation: Creation,
    /// The checkout the ignored files are compared with,
    /// as the record names it.
    pub(crate) source: Option<PathBuf>,
    /// The landing record read for this removal,
    /// when one stands.
    pub(crate) landed_on: Option<OwnedLanding>,
    /// Whether a network fetched commit is no reason to keep this worktree.
    pub(crate) remote_fetch_is_no_reason: bool,
}

/// What:
///  Read the worktree a service removal goes on with to its second look,
///  or answer the verdict that ends the removal before the look.
/// Why:
///  The order of these checks and every sentence they write stay exactly as they were
///  when they stood at the top of the removal function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theWorktreeASecondLookJudges(given: GitContext | undefined, item: WorkItem, sight: SightOfEveryProgram): AWorktreeForTheSecondLook
/// ```
pub(crate) fn the_worktree_a_second_look_judges(
    given: Option<&GitContext>,
    item: &WorkItem,
    sight: &SightOfEveryProgram,
) -> Result<AWorktreeForTheSecondLook, Verdict> {
    let target: PathBuf = PathBuf::from(item.parent.as_str());
    if !target.is_absolute() {
        return Err(Verdict::Failed(format!(
            "the record names no absolute path to remove: {}",
            item.parent
        )));
    }
    if !target.exists() {
        debug(
            TAG,
            format!("{} is gone already; nothing to remove", target.display()).as_str(),
        );
        forget_begun(item.git_dir.as_path(), item.id().as_str());
        forget_a_gone_worktrees_held_record(item.git_dir.as_path(), target.as_path());
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry::forget_kept(
            item.git_dir.as_path(),
            target.as_path(),
        );
        return Err(Verdict::Done);
    }
    // A worktree whose earlier removal found its clone held is not tried again while a recorded holder still runs,
    // and is tried once every one of them is gone.
    if let Some(reason) =
        a_recorded_holder_keeps_this_removal(item.git_dir.as_path(), target.as_path())
    {
        return Err(Verdict::Skipped(reason));
    }
    // The instant this removal's record is claimed and nothing of the worktree has been read yet: a control that holds
    // this point measures the wait for a hand-over, never a proof of this removal's.
    // A release build reads neither stall variable (`service_fault.rs`).
    // A removal killed after Git ended the registration is finished before the registration is asked for again.
    if let Some(ending) =
        finish_the_cut_short_removal(item.git_dir.as_path(), target.as_path(), sight)
    {
        return Err(match ending {
            Verdict::Done => finished_removing(item, None, "a head with no branch"),
            other => other,
        });
    }
    // A removal killed inside Git's own deletion may have lost the worktree's `.git` file, without which the checks below
    // cannot ask Git about the worktree.
    // A pointer that could not be written, as on a full disk, leaves the removal to be tried again.
    if let Err(reason) = put_back_the_pointer_git_deleted(
        item.git_dir.as_path(),
        item.id().as_str(),
        target.as_path(),
    ) {
        return Err(Verdict::Retry(reason));
    }
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::stall(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::WORKTREE_REMOVAL_CLAIMED);
    let registration: Registration =
        match registered_worktree(item.git_dir.as_path(), target.as_path()) {
            Ok(found) => found,
            // A directory the repository does not register under that path is no worktree this record may remove, and Git
            // would refuse to remove it too. The directory stands, so the person reads why on their next command as they read
            // it for every other worktree this service keeps, and the registration that would say which branch it held is
            // the reading that failed.
            Err(reason) => {
                return Err(keep_the_worktree(
                    item,
                    target.as_path(),
                    None,
                    reason.as_str(),
                    &[],
                ));
            }
        };
    // A path names whatever stands there when this service runs, so the worktree in front of this removal has to be the
    // one the proof was made for: the hand-over wrote that worktree's identity beside the registration, and a worktree a
    // person added at the same path since is another directory with another identity.
    if let Some(why) =
        why_this_is_another_worktree(item, target.as_path(), registration.admin.as_path())
    {
        debug(TAG, format!("{why}").as_str());
        // A read failure can be temporary. Only a sweep that can prove
        // the registration changed may retire its retry.
        return Err(Verdict::Skipped(why));
    }
    let branch: String = match crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_landed_registrations::branch_of_registration(
        registration.admin.as_path(),
    ) {
        Some(branch) => branch,
        None => String::from("a head with no branch"),
    };
    // Read before Git deletes the worktree: the registration names the pool this worktree's shadow lives in, and a path
    //  that is gone names nothing.
    let pool: Option<(PathBuf, PathBuf)> = the_pool_of(target.as_path());
    let context: GitContext = match the_service_git(given, item) {
        Ok(found) => found,
        Err(reason) => return Err(Verdict::Retry(reason)),
    };
    // A commit a reference lock holds lives on the worktree's own reference and in its own Git directory, and the removal
    // deletes both. The sweep kept what was held when it ran; a batch that met a reference lock afterwards is held since.
    // A commit no reference can keep stops the removal, because nothing else would name it once the directory is gone.
    let kept: KeptCommits = keep_held_commits(item.git_dir.as_path(), &context);
    for line in &kept.said {
        log(format!("{line}").as_str());
    }
    if !kept.refused.is_empty() {
        return Err(keep_the_worktree(
            item,
            target.as_path(),
            Some(registration.admin.as_path()),
            kept.refused.join("\n").as_str(),
            kept.said.as_slice(),
        ));
    }
    let Some(creation) = creation_for_removal(&item.git_dir, &registration.admin, &target) else {
        return Err(keep_the_worktree(
            item,
            target.as_path(),
            Some(registration.admin.as_path()),
            UNVERIFIED_CREATION,
            kept.said.as_slice(),
        ));
    };
    if !creation.matches_request(&item.oid) {
        return Err(Verdict::Skipped(String::from(
            "the queued removal belongs to a different worktree creation, so this registration stays",
        )));
    }
    let source: Option<PathBuf> = compared_with_of(registration.admin.as_path());
    // What: `match` takes the branch and commit, or the failure; a failure keeps the worktree.
    // Why:  they say which checkout the ignored files are compared with, whatever folder the hand-over wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const landedOn = queuedLanding(target, admin); // throws, then keep
    // ```
    let landed_on: Option<OwnedLanding> = match crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry_queued_landing::queued_landing(
        target.as_path(),
        registration.admin.as_path(),
    ) {
        Ok(found) => found,
        Err(reason) => {
            return Err(keep_the_worktree(
                item,
                target.as_path(),
                Some(registration.admin.as_path()),
                reason.as_str(),
                kept.said.as_slice(),
            ));
        }
    };
    let remote_fetch_is_no_reason: bool = landed_on.is_some();
    return Ok(AWorktreeForTheSecondLook {
        target,
        registration,
        branch,
        pool,
        context,
        kept,
        creation,
        source,
        landed_on,
        remote_fetch_is_no_reason,
    });
}
