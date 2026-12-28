//! What:
//!  One candidate of a landed sweep:
//!  the conditions it must meet,
//!  the last look a removal asks again inside the window it destroys in,
//!  the fast destroy or the hand over to the commit service,
//!  and what the attempt came to.
//! Why:
//!   Each answer is a decision a person can read,
//!  and the removal runs only when all of them hold,
//!  so a worktree someone is still using is never the one that goes.
//!  The removal here is the fast destroy,
//!  or the record a service performs,
//!  because removing a worktree Git removes reads every tracked file and may not be run twice,
//!  and a merge that ran it kept the person's command open for as long as the deletion took.
//!  The last look is asked first here,
//!  so a candidate that would lose a record or a nested worktree costs no proof of cleanliness.
//!  It is a file of its own because the sweep that drives it is over the line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const examined = examineAndRemove(place, told, registration, registrations, operations);
//! ```

use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::subvolume_remove_walk_boundary_and_refusal::Boundary;
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::{Creation, creation_for_removal};
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::RemovePlan;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_landed_registrations::RegisteredWorktree;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::LandedPlace;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_a_worktree_inside_keeps_the_outer_one::{
    nested_worktree_reason,
    worktrees_inside,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_clears_the_pool::clear_the_pool_of_a_removed_worktree;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_second_look::{
    SecondLook,
    why_the_worktree_stays,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake_hand_over::hand_over_worktree_removal_recording;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_operations::RemoveOperations;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_outcome::RemoveOutcome;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_request_and_last_look::RemoveRequest;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_when_every_condition_holds::remove_with;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log;
use std::ffi::OsString;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_the_checkout_of_a_branch::checkout_of_branch;
/// What:
///  `Landed` is the branch a landing named and the commit that landed.
/// Why:
///  The look is handed both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Landed } from './worktree_removal_the_checkout_a_landed_commit_is_compared_in';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_the_checkout_a_landed_commit_is_compared_in::Landed;
use std::path::{
    Path,
    PathBuf,
};

/// Tag used for diagnostics from this module.
const TAG: &str = "worktreeLandedRemoval";

/// What:
///  What one attempt to remove a candidate came to.
/// Why:
///   A removal that destroyed the files and could not empty the registration must be told apart from one that changed
///  nothing,
/// because the sweep's line about it says what happened,
/// not only why it stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Attempt = { kind: 'removed' } | { kind: 'unfinished'; report: string } | { kind: 'refused'; report: string } | { kind: 'handed'; record } | { kind: 'kept'; why: string };
/// ```
enum Attempt {
    /// The worktree and its registration are gone.
    Removed,
    /// The files are gone and the registration stayed,
    /// with what finishes it.
    Unfinished(String),
    /// The removal refused,
    /// so nothing changed and this says what clears the way.
    Refused(String),
    /// Nothing was removed,
    /// for this reason.
    Kept(String),
    /// The removal is recorded for the commit service,
    /// which performs it on its own with Git's own judgment of what it would keep.
    Handed(WorkItem),
    /// The worktree and its registration are gone,
    /// and what someone else put inside it stands where it was.
    RemovedAround(Vec<Boundary>),
    /// The worktree and its registration are gone,
    /// and the volume it went around had gone by the time its pass ended.
    EmptiedAround,
}

/// What:
///  Remove one worktree here when the fast destroy can take it,
///  and hand it to the commit service when Git must remove it.
/// Why:
///  On btrfs the destroy is what gives the snapshot's space back,
///  and it is one kernel call behind a rename the person does not wait for;
///  Git's own removal is the line every other case keeps,
///  and it is also the answer when the mount forbids the destroy:
///  it deletes what Git ignores and refuses what it would keep,
///  so nothing a person wrote that Git keeps is lost,
///  and its own words say why when it refuses.
///  That read of every tracked file is the step a merge may not run:
///  it can take minutes,
///  and the wrapper never ends a step that may not be run twice,
///  so it is recorded for the service and this command returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// removeHereOrHandOver(place, registration) // an Attempt: removed here, handed to the service, or kept with its reason
/// ```
fn remove_here_or_hand_over(
    place: &LandedPlace<'_>,
    told: &dyn crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake_hand_over::TheServiceTold,
    operations: &dyn RemoveOperations,
    one: &RegisteredWorktree,
    source_root: Option<&Path>,
) -> Attempt {
    let plan: RemovePlan = RemovePlan {
        target: one.worktree.clone(),
        operand: OsString::from(one.worktree.as_os_str()),
        force: false,
    };
    // Asked again inside the removal, in the window it destroys in: its proof of cleanliness starts Git and walks the
    // tree, which is long enough for a command to add a worktree inside this one and for the service to record a refused
    // push (a cross-vendor review of the landed sweep, round 208).
    let look: NothingNewWouldGoWithIt<'_> = NothingNewWouldGoWithIt {
        context: place.context,
        common_dir: place.common_dir,
        one,
    };
    let request: RemoveRequest<'_> = RemoveRequest {
        context: place.context,
        plan: &plan,
        common_dir: place.common_dir,
        last_look: Some(&look),
        remote_fetch_is_no_reason: true,
    };
    let recorded_deletions: Option<String> = match remove_with(operations, &request) {
        RemoveOutcome::Removed => {
            crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
                TAG,
                format!("destroyed the subvolume of {}", one.worktree.display()).as_str(),
            );
            return Attempt::Removed;
        }
        RemoveOutcome::Incomplete(report) => return Attempt::Unfinished(report),
        RemoveOutcome::Refused(report) => return Attempt::Refused(report),
        RemoveOutcome::DestroyedInPlace | RemoveOutcome::RemovedFileByFile => {
            return Attempt::Removed;
        }
        RemoveOutcome::RemovedAround(left) => return Attempt::RemovedAround(left),
        // The volume went away during the pass, so the emptied root went with one `rmdir` and nothing of this removal's
        // deleted files is what freed the space its snapshot held: the sweep says so in its own line.
        RemoveOutcome::RemovedAroundNothingLeft => return Attempt::EmptiedAround,
        RemoveOutcome::LeftToGit => None,
        RemoveOutcome::LeftToGitAfterRecording(fingerprint) => fingerprint,
    };
    let record: WorkItem = match hand_over_worktree_removal_recording(
        place.context,
        place.git_dir,
        one.worktree.as_path(),
        one.admin.as_path(),
        source_root,
        told,
        recorded_deletions.as_deref(),
    ) {
        Ok(record) => record,
        Err(reason) => return Attempt::Kept(reason),
    };
    return Attempt::Handed(record);
}

/// The sweep's own last look and what a removal deletes beside the files Git keeps,
/// which is asked again inside the removal.
#[path = "worktree_landed_removal_last_look.rs"]
mod last_look;
use self::last_look::{
    NothingNewWouldGoWithIt,
    nothing_new_would_go_with_it,
};

/// What one candidate came to.
pub(crate) enum Examined {
    /// The worktree and its registration are gone.
    Removed,
    /// The removal refused,
    /// so nothing there changed and the report says what clears the way.
    Refused(String),
    /// The files are gone and the registration stayed,
    /// with what finishes it.
    Unfinished(String),
    /// The removal is recorded for the commit service,
    /// which performs it on its own.
    Handed(WorkItem),
    /// It stays,
    /// for this reason.
    Kept(String),
    /// It is gone and something someone else put inside it stayed.
    RemovedAround(Vec<Boundary>),
    /// It is gone and the volume it went around had gone by the time its pass ended.
    EmptiedAround,
    /// Nothing proves the wrapper made it.
    Unproven,
    /// Its earlier removal found a holder that still runs,
    /// so this sweep leaves it alone.
    Held,
}

/// What:
///  The conditions one worktree must meet,
///  and its removal.
/// Why:
///   Each answer is a decision a person can read,
///  and the removal runs only when all of them hold,
///  so a worktree someone is still using is never the one that goes.
///  The list of registrations the sweep read at its start answers early,
///  and it is not what the removal rests on:
///  what a removal deletes beside the files Git keeps is asked here first,
///  so a candidate that would lose one costs no proof of cleanliness,
///  and the removal asks it again in the window it destroys in
///  (`nothing_new_would_go_with_it`);
///  everything else such a removal deletes is read again here,
///  immediately before it runs,
///  because a worktree a command adds inside this one while the sweep runs,
///  and a push failure recorded in this one's own Git directory,
///  appear only after that first reading
///  (`worktree_removal_second_look.rs`).
///  The service that performs a handed-over removal makes that same reading again before it destroys anything,
///  because this one is spent as soon as the record is written
///  (`remove_the_worktree_of`).
///  The `operations` are the kernel and Git a control replaces,
///  exactly as `worktree_remove.rs` lets a control replace them for the person's own removal.
///  The proof reads the process table once and uses the same answer for the words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// examineAndRemove(place, registration, registered, operations)
/// ```
pub(crate) fn examine_and_remove(
    place: &LandedPlace<'_>,
    told: &dyn crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake_hand_over::TheServiceTold,
    one: &RegisteredWorktree,
    registered: &[RegisteredWorktree],
    operations: &dyn RemoveOperations,
    landing: Option<&crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_tips_merged_into_a_destination::RememberedKept>,
) -> Examined {
    // What: the worktree's turn, the same turn the filling lane holds while it writes this worktree's build folder.
    // Why: the sweep's item names the main checkout, so the lane's own key does not order the sweep with a filling;
    //      holding the candidate's turn here keeps a removal from making a folder anew, an ignored marker from keeping
    //      the worktree, and a filling from failing on a folder the removal took.
    let _turn = crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::worktree_turn::hold_the_worktrees_turn_blocking(one.worktree.as_path());
    let Some(creation) = creation_for_removal(place.common_dir, &one.admin, &one.worktree) else {
        return Examined::Unproven;
    };
    // Save the decision before the service can be woken. A service that
    // finishes immediately may retire the record before the sweep returns.
    // What: `(Option<Landed<'_>>, Option<PathBuf>)` is a pair: the branch and commit of the landing, and a folder.
    // Why:  the look finds the checkout to compare with itself; the folder is what the hand-over writes for the service,
    //       and for a candidate with no landing it is also what is compared.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [landedOn, comparedWith] = landing ? [landing.destination, checkoutOf(landing.destination)] : [undefined, currentRoot];
    // ```
    let (landed_on, compared_with): (Option<Landed<'_>>, Option<PathBuf>) = match landing {
        Some(record) => {
            if let Err(reason) = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry::remember_kept(place.common_dir, record) {
                return Examined::Kept(reason);
            }
            // What: `.ok().flatten()` turns a failure or an absent checkout into nothing.
            // Why:  the look below says either one to the person; the folder here is only written down.
            let checkout: Option<PathBuf> = checkout_of_branch(
                place.context,
                place.common_dir,
                record.destination.as_str(),
                one.worktree.as_path(),
            )
            .ok()
            .flatten();
            // What: `Landed { .. }` builds the record from two borrowed texts.
            // Why:  the look compares with a checkout that holds this commit.
            let landed: Landed<'_> = Landed {
                branch: record.destination.as_str(),
                tip: record.tip.as_str(),
            };
            (Some(landed), checkout)
        }
        None => (None, place.current_root.map(Path::to_path_buf)),
    };
    let source_root: Option<&Path> = compared_with.as_deref();
    let inside: Vec<&RegisteredWorktree> = worktrees_inside(one.worktree.as_path(), registered);
    if !inside.is_empty() {
        return Examined::Kept(nested_worktree_reason(inside.as_slice()));
    }
    // What the removal deletes beside the files Git keeps is asked here first, so a candidate that would lose a record or
    // a nested worktree costs no proof of cleanliness, and the same question is asked again inside the removal, in the
    // window it destroys in (`nothing_new_would_go_with_it`).
    if let Err(reason) = nothing_new_would_go_with_it(place.common_dir, one) {
        return Examined::Kept(reason);
    }
    // What: whether the destination branch still contains the recorded tip, asked before any file is read.
    // Why:  a branch reason needs no file content, so a worktree kept for it costs no comparison of copied files.
    if let Some(record) = landing {
        // Even a first sweep may have waited in the queue through a rewind.
        match crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_tips_merged_into_a_destination::landing_still_stands(
            place.context, place.common_dir, record,
        ) {
            Ok(true) => {}
            Ok(false) => {
                return Examined::Kept(format!(
                    "the branch {} no longer has the same tip merged into {}, so the worktree stays",
                    record.branch, record.destination
                ));
            }
            Err(reason) => return Examined::Kept(reason),
        }
    }
    let look: SecondLook<'_> = SecondLook {
        context: place.context,
        common_dir: place.common_dir,
        proc_root: place.proc_root,
        landed_on,
        source: source_root,
        file_comparison: None,
    };
    // What: the complete list of processes that keep this worktree, when processes kept it.
    // Why:  the person's message names only a few, and the service's log keeps every process once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let complete: string | undefined;
    // ```
    let mut complete: Option<String> = None;
    if let Some(why) = why_the_worktree_stays(
        &look,
        one.worktree.as_path(),
        one.admin.as_path(),
        &creation,
        &mut complete,
    ) {
        // What: the complete list written once to the service's log.
        // Why:  a person reading the journal still finds every process the message counted but did not name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (complete !== undefined) log(`the complete list of processes keeping ${one.worktree}: ${complete}`);
        // ```
        if let Some(every) = complete {
            log(format!(
                "the complete list of processes keeping the worktree {}: {every}",
                one.worktree.display()
            )
            .as_str());
        }
        return Examined::Kept(why);
    }
    // Keep the request's own proof with the registration. A later sweep
    // can retire a retry without cancelling a removal already in flight.
    if let Some(record) = landing {
        // Even a first sweep may have waited in the queue through a rewind, and the look above may have read files for minutes,
        // so the branch is asked again.
        match crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_tips_merged_into_a_destination::landing_still_stands(
            place.context, place.common_dir, record,
        ) {
            Ok(true) => {}
            Ok(false) => {
                return Examined::Kept(format!(
                    "the branch {} no longer has the same tip merged into {}, so the worktree stays",
                    record.branch, record.destination
                ));
            }
            Err(reason) => return Examined::Kept(reason),
        }
        if let Err(reason) = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry::remember_kept(&one.admin, record) {
            return Examined::Kept(reason);
        }
    }
    // What: queue clones directly, even when a filesystem optimization could remove a tree here.
    // Why: only the service's unforced ZFS path can check the live dataset and the clone's origin.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (creation.kind === 'clone') return queueForService(creation)
    // ```
    #[cfg(target_os = "linux")]
    if matches!(&creation, Creation::Clone(_)) {
        if crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_held_worktrees::the_worktree_is_still_held(
            place.common_dir,
            one.worktree.as_path(),
        ) {
            return Examined::Held;
        }
        return match crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake_hand_over::hand_over_created_worktree(
            place.context,
            place.git_dir,
            &one.worktree,
            &one.admin,
            source_root,
            told,
            &creation,
        ) {
            Ok(item) => Examined::Handed(item),
            Err(reason) => Examined::Kept(reason),
        };
    }
    let removal: Attempt = remove_here_or_hand_over(place, told, operations, one, source_root);
    if matches!(removal, Attempt::Removed) {
        // A pool names the worktree it serves in every member's config and sits in the common Git directory, which no
        // removal deletes, so the removal that just proved the worktree is gone takes it (`worktree_removal_clears_the_pool.rs`).
        clear_the_pool_of_a_removed_worktree(place.common_dir, one.admin.as_path());
    }
    return match removal {
        Attempt::Removed => Examined::Removed,
        Attempt::Unfinished(report) => Examined::Unfinished(report),
        Attempt::Refused(report) => Examined::Refused(report),
        Attempt::Handed(record) => Examined::Handed(record),
        Attempt::Kept(why) => Examined::Kept(why),
        Attempt::RemovedAround(left) => Examined::RemovedAround(left),
        Attempt::EmptiedAround => Examined::EmptiedAround,
    };
}

/// What:
///  The words a kept-for-a-builder line carries,
///  after writing the retry record a later sweep reads.
/// Why:
///  A worktree kept because another branch builds on it is no candidate of a later merge,
///  so without the record it would hold its snapshot for ever.
pub(super) fn kept_for_a_builder(
    place: &LandedPlace<'_>,
    one: &RegisteredWorktree,
    branch: &str,
    tip: &str,
    destination: &str,
    landing_commit: Option<&str>,
    builder: &str,
) -> String {
    let why: String = format!(
        "the branch {builder} contains its tip and is still built on, so the worktree stays"
    );
    let record_problem: Option<String> =
        match crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_records_beside_the_registration::identity_standing_there(
            &one.worktree,
            &one.admin,
        ) {
            Ok(standing) => {
                let checkout: Option<PathBuf> = checkout_of_branch(
                    place.context,
                    place.common_dir,
                    destination,
                    one.worktree.as_path(),
                )
                .ok()
                .flatten();
                let remembered = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_tips_merged_into_a_destination::RememberedKept {
                    worktree: one.worktree.clone(),
                    registration: one.admin.clone(),
                    identity: standing,
                    branch: branch.to_owned(),
                    destination: destination.to_owned(),
                    tip: tip.to_owned(),
                    landed_commit: landing_commit.map(str::to_owned),
                    source_root: checkout,
                    notice: None,
                };
                crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry::remember_kept(
                    place.common_dir,
                    &remembered,
                )
                .err()
            }
            Err(reason) => Some(reason),
        };
    return match record_problem {
        None => why,
        Some(reason) => format!("{why}; no retry record was written ({reason})"),
    };
}
