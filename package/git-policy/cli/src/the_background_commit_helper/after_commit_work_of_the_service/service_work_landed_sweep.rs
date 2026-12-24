//! What:
//!  The commit service's own run of one `landed-sweep` work item:
//!  reading the record the merge wrote,
//!  examining the worktrees whose branches that merge landed,
//!  and recording notices for what was removed and what was left.
//! Why:
//!   The merge returns as soon as the merge is complete,
//!  while every examination the landed sweep makes happens here,
//!  at the moment a worktree goes:
//!  saving held commits and records,
//!  reading each worktree's ignored files against the source worktree,
//!  looking at the process table and the worktree's records,
//!  and handing a removal to the service's own removal record or destroying it here.
//!  A service killed while it holds this item leaves the item in its claim,
//!  and the next service that looks at this queue runs it again:
//!  every removal it already made took the worktree from the registration list,
//!  and every notice it already recorded is written again as the same statement.
//!  A branch whose tip moved after the merge landed it is kept here with its reason,
//!  because somebody began to work in that worktree again between the merge and this examination.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const verdict = handleLandedSweep(given, item, procRoot);
//! ```

use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_kept_notices::record_kept_worktree;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_landed_registrations::{
    RegisteredBefore,
    registered_worktrees,
};
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_removed_notices::{
    record_removal_extra,
    record_removed_worktree,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal::sweep_landed_worktrees_for_record;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::{
    LandedPlace,
    LandedSweep,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_notice::landed_sweep_lines;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::read_sweep_record;
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::UNVERIFIED_CREATION;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_goes_around_a_foreign_volume_records::record_left_in_place;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_service_git_and_pool::the_service_git;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_drain_landed_sweeps::no_wake;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault;
use crate::the_background_commit_helper::after_commit_work_of_the_service::which_user_namespace_the_service_stands_in::{
    UserNamespaceStanding,
    user_namespace_standing,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::{
    log,
    warn,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Take back at a service start every claimed landed sweep of the repositories this service watches.
/// Why:
///   A service killed while it held a landed sweep leaves the item claimed,
///  and the next service begins it rather than waiting a whole lease.
///  Only the landed-sweep kind is taken back here,
///  so another instance's claim of other work is untouched.
pub(crate) fn requeue_landed_sweeps_at_start(watched: &[PathBuf]) {
    let prefix: String = format!(
        "{}-",
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind::LandedSweep.name()
    );
    for directory in watched {
        let _moved: usize =
            crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_recovery::requeue_claims_matching_at_start(
                crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory(directory.as_path()).as_path(),
                &crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime::read(),
                crate::pushing_after_a_commit_and_pushing_by_hand::the_claim_watch_note_that_names_one_repository_and_the_kinds_each_wake_names::service_work_kinds_and_a_wake::MAX_TRIES,
                prefix.as_str(),
            );
    }
}

/// The instant in a sweep at which the record is read,
/// the claim is held,
/// and no worktree has been examined yet.
pub const LANDED_SWEEP_EXAMINING: &str = "landed-sweep-examining";

/// The instant in a sweep at which the service stops itself if a control armed a fault here.
pub const LANDED_SWEEP_BEFORE_EXAMINE: &str = "landed-sweep-before-examine";

/// What:
///  Record the notices for one finished sweep,
///  one line per worktree removed or left,
///  and log the sweep's own lines in the service journal.
/// Why:
///   A person learns what became of their worktrees on the next command of the repository,
///  from the same notice folders every other service work uses,
///  and nothing waits for the merge that asked for the sweep.
fn record_notices(
    common_dir: &Path,
    sweep: &LandedSweep,
) {
    for line in landed_sweep_lines(sweep) {
        log(line.as_str());
    }
    for removed in sweep.removed.iter().chain(sweep.removed_emptied.iter()) {
        if let Err(reason) = record_removed_worktree(
            common_dir,
            removed.worktree.as_path(),
            removed.branch.as_str(),
            sweep.landed_branch.as_str(),
            sweep.kept_commits.as_slice(),
        ) {
            warn(reason.as_str());
        }
    }
    for removed in &sweep.removed_around {
        if let Err(reason) = record_left_in_place(
            common_dir,
            removed.worktree.as_path(),
            removed.branch.as_str(),
            removed.left.as_slice(),
        ) {
            warn(reason.as_str());
        }
    }
    let kept_tail: String = match sweep.kept_commits.is_empty() {
        true => String::new(),
        false => format!(" {}", sweep.kept_commits.join(" ")),
    };
    for kept in sweep.kept.iter().chain(sweep.refused.iter()) {
        let why: String = format!("{}{kept_tail}", kept.why);
        if let Err(reason) = record_kept_worktree(
            common_dir,
            kept.worktree.as_path(),
            kept.branch.as_str(),
            why.as_str(),
        ) {
            warn(reason.as_str());
        }
    }
    for unfinished in &sweep.unfinished {
        let why: String = format!(
            "the files of the worktree went and its registration stayed: {}{kept_tail}",
            unfinished.report
        );
        if let Err(reason) = record_kept_worktree(
            common_dir,
            unfinished.worktree.as_path(),
            unfinished.branch.as_str(),
            why.as_str(),
        ) {
            warn(reason.as_str());
        }
    }
    for unproven in &sweep.unproven {
        let why: String = format!("{UNVERIFIED_CREATION}{kept_tail}");
        if let Err(reason) = record_kept_worktree(
            common_dir,
            unproven.worktree.as_path(),
            unproven.branch.as_str(),
            why.as_str(),
        ) {
            warn(reason.as_str());
        }
    }
}

/// What:
///  Tell the person about every candidate worktree a failed sweep left in place.
/// Why:
///   A sweep that stops before examining its candidates leaves the worktrees where they are,
///  and without these notices the person would learn nothing about them.
fn record_kept_for_a_failed_sweep(
    common_dir: &Path,
    sweep: &LandedSweep,
    record: &crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::LandedSweepRecord,
) {
    let Some(reason) = sweep.failed.as_ref() else {
        return;
    };
    if !sweep.refused_commits {
        return;
    }
    let Ok(registered) = registered_worktrees(common_dir) else {
        return;
    };
    let before: RegisteredBefore = RegisteredBefore::from_admins(record.registered_before.clone());
    for one in registered {
        let Some(branch) = one.branch.as_ref() else {
            continue;
        };
        let mut is_candidate: bool = false;
        for candidate in &record.candidates {
            if candidate.reference == *branch {
                is_candidate = true;
                break;
            }
        }
        if !is_candidate {
            continue;
        }
        if !before.holds(one.admin.as_path()) {
            continue;
        }
        let why: String = format!("the landed sweep stopped before looking at it: {reason}");
        if let Err(problem) = record_kept_worktree(
            common_dir,
            one.worktree.as_path(),
            branch.as_str(),
            why.as_str(),
        ) {
            warn(problem.as_str());
        }
    }
}

/// The one line a service in another user namespace than the machine's first one gives when a landed sweep is asked of it.
/// Why:
///  A service in another user namespace cannot place processes outside it in a worktree,
///  so it does not judge whether the worktree is in use:
///  the sweep stays queued for a service in the machine's first namespace that can see,
///  and the service journal tells the person why no worktree was examined.
const ANOTHER_USER_NAMESPACE_REASON: &str = "this commit service stands in another user namespace than the machine's first one, so it does not judge whether a landed worktree is in use and leaves that to a service that can see";

/// The one line the service gives when it cannot read which user namespace it stands in.
/// Why:
///  A hidden process keeps nothing on its own,
///  so judging with a process table whose own namespace cannot be read could remove a worktree somebody works in;
///  the worktree stays queued for a service that can read its namespace.
const UNREADABLE_USER_NAMESPACE_REASON: &str = "this commit service could not read which user namespace it stands in, so it does not judge whether a landed worktree is in use and leaves that to a service that can see";

/// What:
///  Run one merge's landed sweep:
///  read the record the merge wrote,
///  examine every candidate at the moment it goes,
///  record what was removed and what was left,
///  and answer whether the sweep finished,
///  in the user namespace this process's own process table names.
/// Why:
///   The merge returned as soon as the merge was complete,
///  so this is where the proof is made.
///  A service killed while it holds the item leaves the item claimed;
///  a later service runs the item again and every worktree it already removed is no longer registered.
///  A service in another user namespace than the machine's first one does not judge the worktree,
///  and hands it to a service that can see by answering a retry,
///  in one line of the service's log.
pub(crate) fn handle_landed_sweep(
    given: Option<&GitContext>,
    item: &WorkItem,
    proc_root: &Path,
) -> Verdict {
    // What: which user namespace this process stands in, read from the process table this service reads.
    // Why:  a service in another user namespace than the machine's first one must not judge the worktree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const standing = userNamespaceStanding(procRoot);
    // ```
    let standing: UserNamespaceStanding = user_namespace_standing(proc_root);
    // What: the sweep decision with that answer handed in,
    //       so a control can inject the answer without a real user namespace.
    // Why:  the first namespace judges, and another or unreadable answer leaves the worktree alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return handleLandedSweepInUserNamespace(given, item, procRoot, standing);
    // ```
    return handle_landed_sweep_in_user_namespace(given, item, proc_root, standing);
}

/// What:
///  The same sweep,
///  with the answer about this process's user namespace given in.
/// Why:
///  A control injects each answer here to show what another namespace,
///  the first one and an unreadable answer do;
///  a service in another namespace or with an unreadable answer returns a retry before reading the record,
///  so it never looks for holders and leaves the worktree in place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handleLandedSweepInUserNamespace(given, item, procRoot, standing) {
///   if (standing === 'another') return retry(ANOTHER_USER_NAMESPACE_REASON);
///   return handleLandedSweep(given, item, procRoot);
/// }
/// ```
pub(crate) fn handle_landed_sweep_in_user_namespace(
    given: Option<&GitContext>,
    item: &WorkItem,
    proc_root: &Path,
    standing: UserNamespaceStanding,
) -> Verdict {
    // What: the states that leave the sweep to a service that can read the process table's own namespace.
    // Why:  the sweep record stays queued for a service that can see the worktree's processes,
    //       and no process table is read for this one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (standing !== 'first') return { kind: 'retry', text: standing === 'another' ? ANOTHER_USER_NAMESPACE_REASON : UNREADABLE_USER_NAMESPACE_REASON };
    // ```
    match standing {
        UserNamespaceStanding::First => {}
        UserNamespaceStanding::Another => {
            return Verdict::Retry(String::from(ANOTHER_USER_NAMESPACE_REASON));
        }
        UserNamespaceStanding::Unreadable => {
            return Verdict::Retry(String::from(UNREADABLE_USER_NAMESPACE_REASON));
        }
    }
    let common_dir: &Path = item.git_dir.as_path();
    let record: crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::LandedSweepRecord =
        match read_sweep_record(common_dir, item.id().as_str()) {
            Ok(found) => found,
            Err(reason) => {
                return Verdict::Failed(format!(
                    "the sweep record {} of the worktree sweep cannot be read: {reason}",
                    item.id()
                ));
            }
        };
    let context: GitContext = match the_service_git(given, item) {
        Ok(found) => found,
        Err(reason) => return Verdict::Retry(reason),
    };
    service_fault::stall(LANDED_SWEEP_EXAMINING);
    service_fault::reach(LANDED_SWEEP_BEFORE_EXAMINE);
    let registered_before: RegisteredBefore =
        RegisteredBefore::from_admins(record.registered_before.clone());
    let cwd: &Path = record.source_root.as_deref().unwrap_or(common_dir);
    let place: LandedPlace<'_> = LandedPlace {
        context: &context,
        cwd,
        common_dir,
        current_root: record.source_root.as_deref(),
        proc_root,
        registered_before: &registered_before,
        git_dir: common_dir,
        told: &no_wake,
    };
    let sweep: LandedSweep = sweep_landed_worktrees_for_record(&place, &record);
    record_notices(common_dir, &sweep);
    for handed in &sweep.handed_over {
        if let Err(reason) = record_removal_extra(
            common_dir,
            handed.record.id().as_str(),
            sweep.kept_commits.as_slice(),
        ) {
            warn(reason.as_str());
        }
    }
    record_kept_for_a_failed_sweep(common_dir, &sweep, &record);
    if let Some(reason) = sweep.failed.as_ref() {
        if sweep.refused_commits {
            return Verdict::Failed(format!(
                "the landed sweep left every candidate worktree in place: {reason}"
            ));
        }
        return Verdict::Retry(format!("the landed sweep could not finish: {reason}"));
    }
    return Verdict::Done;
}
