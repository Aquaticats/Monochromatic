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
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::landed_sweep_one_per_repository::LandedSweepWaiting;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::LandedSweepControl;
use crate::the_background_commit_helper::landing_commits::housekeeping_of_one_round::LOOK_AGAIN_AFTER_DEFERRING;
use std::time::Duration;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::{
    LandedPlace,
    LandedSweep,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_notice::landed_sweep_lines;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::{
    forget_sweep_record,
    read_sweep_record,
};
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::UNVERIFIED_CREATION;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_goes_around_a_foreign_volume_records::record_left_in_place;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_service_git_and_pool::the_service_git;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_drain_housekeeping_and_upkeep::say_the_left_line_once;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_drain_landed_sweeps::no_wake;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::whether_this_service_sees_every_program::{
    SightOfEveryProgram,
    sight_of_every_program,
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
///  A service that cannot see every program,
///  by the process table `proc_root`,
///  takes none back.
///  Only the landed-sweep kind is taken back here,
///  so another instance's claim of other work is untouched.
pub(crate) fn requeue_landed_sweeps_at_start(
    watched: &[PathBuf],
    proc_root: &Path,
) {
    // A service that cannot see every program runs no sweep, and taking a claim back would spend one of its tries
    // while the service that holds it may still be at work.
    if sight_of_every_program(proc_root).is_err() {
        return;
    }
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
///  Say once in the journal which landed sweeps wait for the one that runs,
///  and set when to look again.
/// Why:
///  The waiting sweep keeps its tries and its place,
///  and the lane asks for another look after its own pause.
///  A sweep can run for minutes and the lane looks every few seconds,
///  so the same sweeps still waiting are not said again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function landedSweepsWaiting(workDir: string, waiting: LandedSweepWaiting[], lookAgain: { in?: number }): void
/// ```
pub(crate) fn landed_sweeps_waiting(
    work_dir: &Path,
    waiting: &[LandedSweepWaiting],
    look_again: &mut Option<Duration>,
) {
    let Some(first) = waiting.first() else {
        return;
    };
    // The ids decide whether anything changed since the line was said last.
    let ids: String = waiting
        .iter()
        .map(|one| return one.id.as_str())
        .collect::<Vec<&str>>()
        .join(" ");
    let line: String = format!("landed sweeps stay queued, because {}: {ids}", first.reason);
    let _said: bool = say_the_left_line_once(
        (work_dir, "waits for the sweep that runs"),
        ids.as_str(),
        line.as_str(),
    );
    *look_again = Some(match *look_again {
        Some(sooner) => sooner.min(LOOK_AGAIN_AFTER_DEFERRING),
        None => LOOK_AGAIN_AFTER_DEFERRING,
    });
}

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
    kept_are_judged: bool,
) {
    for line in landed_sweep_lines(sweep) {
        log(line.as_str());
    }
    for removed in sweep.removed.iter().chain(sweep.removed_emptied.iter()) {
        if let Err(reason) = record_removed_worktree(
            common_dir,
            removed.worktree.as_path(),
            removed.branch.as_str(),
            sweep.landed_on(removed.worktree.as_path()),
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
    // Nothing past here holds for a sweep that lost sight of the programs.
    if !kept_are_judged {
        return;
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

/// What:
///  Run one merge's landed sweep:
///  read the record the merge wrote,
///  examine every candidate at the moment it goes,
///  record what was removed and what was left,
///  and answer whether the sweep finished.
/// Why:
///   The merge returned as soon as the merge was complete,
///  so this is where the proof is made.
///  A service killed while it holds the item leaves the item claimed;
///  a later service runs the item again and every worktree it already removed is no longer registered.
///  A service that cannot see every program reads nothing and leaves the record for one that can.
pub(crate) fn handle_landed_sweep(
    given: Option<&GitContext>,
    item: &WorkItem,
    proc_root: &Path,
) -> Verdict {
    return handle_landed_sweep_with_control(given, item, proc_root, &LandedSweepControl::none());
}

/// What:
///  The same sweep with the stop request and stand-in its caller gives.
/// Why:
///  The service sets the stop when it stops waiting,
///  and a control's stand-in makes one look slow.
///
pub(crate) fn handle_landed_sweep_with_control(
    given: Option<&GitContext>,
    item: &WorkItem,
    proc_root: &Path,
    control: &LandedSweepControl,
) -> Verdict {
    // What: the sight of every program, or the verdict that leaves the record for a service that has it.
    // Why:  the sweep removes worktrees by this service's own judgement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let sight: SightOfEveryProgram;
    // try { sight = sightOfEveryProgram(procRoot); } catch (why) { return leftForAServiceThatSees(why); }
    // ```
    let sight: SightOfEveryProgram = match sight_of_every_program(proc_root) {
        Ok(found) => found,
        Err(why) => return Verdict::LeftForAServiceThatSees(why),
    };
    return handle_landed_sweep_by_sight_with_control(given, item, &sight, control);
}

/// What:
///  The sweep of a service that has the sight of every program.
/// Why:
///  A control hands in a sight whose table it then takes away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handleLandedSweepBySight(given, item, sight): Verdict
/// ```
#[cfg(test)]
pub(crate) fn handle_landed_sweep_by_sight(
    given: Option<&GitContext>,
    item: &WorkItem,
    sight: &SightOfEveryProgram,
) -> Verdict {
    return handle_landed_sweep_by_sight_with_control(
        given,
        item,
        sight,
        &LandedSweepControl::none(),
    );
}

/// What:
///  The sweep of a service that has the sight of every program,
///  paced by `control`.
/// Why:
///  The service stops the thread at its next worktree when it stops waiting.
///
pub(crate) fn handle_landed_sweep_by_sight_with_control(
    given: Option<&GitContext>,
    item: &WorkItem,
    sight: &SightOfEveryProgram,
    control: &LandedSweepControl,
) -> Verdict {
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
    let sweep_id_for_forget: String = item.id();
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
        sight,
        registered_before: &registered_before,
        git_dir: common_dir,
        told: &no_wake,
    };
    let sweep_id: String = item.id();
    let sweep: LandedSweep =
        sweep_landed_worktrees_for_record(&place, &record, control, Some(sweep_id.as_str()));
    // A table lost in the middle of the sweep makes "kept" no answer: only what was removed is told.
    let lost: Option<String> = sight.lost();
    record_notices(common_dir, &sweep, lost.is_none());
    for handed in &sweep.handed_over {
        if let Err(reason) = record_removal_extra(
            common_dir,
            handed.record.id().as_str(),
            sweep.kept_commits.as_slice(),
        ) {
            warn(reason.as_str());
        }
    }
    // What: `if let Some(lost)` runs when a walk of this sweep could not read the process table.
    // Why:  a candidate was not judged, so the record stays for a service that can see.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (lost !== undefined) return leftForAServiceThatSees(lost);
    // ```
    if let Some(reason) = lost {
        return Verdict::LeftForAServiceThatSees(reason);
    }
    record_kept_for_a_failed_sweep(common_dir, &sweep, &record);
    if let Some(reason) = sweep.failed.as_ref() {
        if sweep.refused_commits {
            forget_sweep_record(common_dir, sweep_id_for_forget.as_str());
            return Verdict::Failed(format!(
                "the landed sweep left every candidate worktree in place: {reason}"
            ));
        }
        return Verdict::Retry(format!("the landed sweep could not finish: {reason}"));
    }
    forget_sweep_record(common_dir, sweep_id_for_forget.as_str());
    return Verdict::Done;
}
