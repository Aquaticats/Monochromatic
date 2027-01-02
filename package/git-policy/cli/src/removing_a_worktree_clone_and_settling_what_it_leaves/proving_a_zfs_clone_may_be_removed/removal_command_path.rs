//! What:
//!  The removal a person's `git worktree remove` runs:
//!  one order over the live pool,
//!  the live unmount request,
//!  the live holder scan,
//!  the live settle and the one request budget.
//! Why:
//!  Plan steps 14 to 16 built the order,
//!  the batch,
//!  the head destroy,
//!  the origin cleanup,
//!  the settle and the finish pass,
//!  and no command reached any of them:
//!  `SPEC.md` said the switch "waits on two things besides this build",
//!  `cancel-worktree-removal` and a release whose printed sentences name only what it has,
//!  and both are here
//!  (`package/git-policy/cli/SPEC.md`,
//!  "Removal of a ZFS worktree clone").
//!  The seams are the live ones release code already carries,
//!  so this file only chooses them and turns the order's two answers into a line and a status:
//!  a finished removal prints its report and exits `0`,
//!  and every stop prints its own sentence and exits `1`,
//!  whether it is a refusal,
//!  a cancellation,
//!  or a removal handed to a child of its own session.
//!  It lives in the order's own folder because the wrapper's forwarded command
//!  path may name this folder and may not name the cancellation's,
//!  and the layout allow list may only shrink
//!  (`doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`).
//!  The fork a two-force removal makes is the forced arm's own,
//!  made where the arm's act weighs a holder the command may not end
//!  (`removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_childs_act`,
//!  over `the_detached_child`),
//!  and the plan that child rereads is the one the order's entry wrote
//!  (`removal_entry.rs`,
//!  `enter_the_removal_with_force`).
//!  The arm is asked by the order itself,
//!  twice,
//!  and both calls are in `removal_completion.rs`:
//!  before the entry asks the handler for the unmount,
//!  which is where the refusals a read can make are made,
//!  and again after the plan and before the first destroy.
//!  This file may not name the forced folder either:
//!  that folder already uses this one for its plan's shapes,
//!  and the crate's folder-uses rule holds the two in one loop it tolerates,
//!  and lets a round remove a use and never add one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = completeTheBoundClonesRemoval(commonDir, slot, cancelling);
//! console.error(answer.lines);
//! process.exit(answer.code);
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::TheHoldersAForceEnds;
use crate::converting_the_main_checkout::subvolume_command::REFUSED_EXIT_CODE;
use crate::converting_the_main_checkout::single_owner_claim_record::ClaimPurpose;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::ZfsDatasetReader;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::fresh_holder_scan::TheLiveHolderScan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_clock::TheLiveClock;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::held_worktree_record::clear_held_worktree;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion::complete_after_check_for_the_order;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::CleanupByFunction;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_inputs::RemovalCompletion;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_entry::RemovalEntry;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_force::RemovalForce;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_identities::read_the_recorded_binding;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_reads::LiveRemovalReads;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_settle::TheLiveSettle;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_staging_folder::LiveRemovalStagingFolder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_slot_claim::{
    TheRemovedWorktree,
    the_typed_removals_claim_wait,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_claim_sweep::report_staging_after_removal;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::spelling_the_numbers_and_the_start_time_a_removal_plan_writes::started_moment::now_with_offset;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_self_cancelling_seam::TheRemovalCancelling;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::live_removal_unmount::LiveRemovalUnmount;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::request_budget::the_removals_request_budget;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::waiting_for_a_holder_to_leave::TheWaitForAHolderToLeave;
use monochromatic_zfs_request_to_openzfs_kernel_device::ZfsDevice;
use std::path::Path;

/// The status a removal that finished ends in,
/// because the worktree is gone.
pub const REMOVED_EXIT_CODE: i32 = 0;

/// What:
///  What one command's removal step answers instead of running Git:
///  the lines the person reads and the status the command ends in.
/// Why:
///  A finished removal is no failure and no refusal,
///  and the forwarded command path has one shape for "this step answered and Git does not run",
///  so the status travels with the lines rather than the shape deciding it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Answer = { lines: string; code: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TheRemovalAnswer {
    /// The plain line or words the person reads on the terminal.
    pub lines: String,
    /// The whole report or stop sentence kept in the removal's log.
    pub report: String,
    /// The status the command ends in.
    pub code: i32,
}

impl TheRemovalAnswer {
    /// One sentence and the status a removal that changed nothing ends in.
    fn stopped(said: String) -> TheRemovalAnswer {
        let plain: String = crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::plain_removal_words::plain_removal_words(said.as_str());
        return TheRemovalAnswer {
            lines: plain,
            report: said,
            code: REFUSED_EXIT_CODE,
        };
    }
}

/// What:
///  The one moment this command's own records carry,
///  which is the moment the plan's `started=` field and the origin cleanup record's `startedAt` field both name.
/// Why:
///  The origin cleanup record's reader accepts one spelling of a moment,
///  the design's own whole second with the machine's offset
///  (`doc/planning/cli-git-zfs-origin-cleanup-record-design.md`,
///  "`startedAt` is when the writing command first wrote the record",
///  whose example reads `2026-11-22T18:28:41-05:00`),
///  and the plan's `started=` field writes the same one
///  (`started_moment.rs`).
///  So this file reads it through one function that its control calls the same way the command does,
///  and a change of the clock is caught there rather than in a guest.
///  A run reads the moment twice:
///  here for the origin cleanup record,
///  and again when the plan's facts are made after the unmount,
///  through `TheLiveClock::started`,
///  which is the same `started_moment::now_with_offset`.
///  The two spellings agree because they come from that one function,
///  and nothing in this release reads a moment a record's reader refuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const now = nowWithOffset();
/// ```
fn the_moment_the_records_carry() -> String {
    return now_with_offset();
}

/// What:
///  The whole removal of one slot a whole managed clone is bound to,
///  over the live seams of this machine.
/// Why:
///  The person's command is the only caller,
///  and it has already proved the slot holds a whole clone,
///  so this file opens what the order drives and nothing else.
///  A pool that cannot be read and a binding that cannot be read answer
///  before anything is written,
///  with the order's own sentence where it has one.
///  The arm the order hands a two-force removal's holders to is given,
///  because the crate root builds it and this folder may not name the folder
///  that holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = completeTheBoundClonesRemoval(commonDir, slot, cancelling, beforeRemoval);
/// ```
pub fn complete_the_bound_clones_removal(
    common_dir: &Path,
    slot: &str,
    cancelling: &dyn TheRemovalCancelling,
    force: RemovalForce,
    forced_arm: &dyn TheHoldersAForceEnds,
    before_removal: &dyn Fn() -> Result<(), String>,
    compare_clone_cleanup: &dyn Fn(&Path, &str) -> Result<(), String>,
) -> TheRemovalAnswer {
    return remove_after_check(
        common_dir,
        slot,
        cancelling,
        force,
        forced_arm,
        before_removal,
        compare_clone_cleanup,
        Some(TheWaitForAHolderToLeave::for_a_typed_removal()),
        ClaimPurpose::Removal,
    );
}

/// What:
///  Share the live unmount,
///  destruction and settlement path with the commit service.
/// Why:
///  The service has one additional condition under the claim and cannot authorize force.
///  The live devices and the ordering of the removal stay the same on both paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return removeAfterCheck(common, slot, cancelling, force, forcedArm, check)
/// ```
pub(crate) fn remove_after_check(
    common_dir: &Path,
    slot: &str,
    cancelling: &dyn TheRemovalCancelling,
    force: RemovalForce,
    forced_arm: &dyn TheHoldersAForceEnds,
    before_removal: &dyn Fn() -> Result<(), String>,
    compare_clone_cleanup: &dyn Fn(&Path, &str) -> Result<(), String>,
    wait: Option<TheWaitForAHolderToLeave>,
    claim_purpose: ClaimPurpose,
) -> TheRemovalAnswer {
    let entry: RemovalEntry<'_> = RemovalEntry {
        common_dir,
        slot,
    };
    // The unmount request names the clone before the order takes the claim, and the order reads the binding again
    //  under it, so a record rewritten between the two reads still decides the order and not this line.
    let recorded = match read_the_recorded_binding(common_dir, slot) {
        Ok(recorded) => recorded,
        Err(stop) => return TheRemovalAnswer::stopped(stop.message()),
    };
    let unmount = match LiveRemovalUnmount::open(common_dir, recorded.clone_dataset.as_str()) {
        Ok(unmount) => unmount.with_the_wait(wait),
        Err(stop) => return TheRemovalAnswer::stopped(stop.message()),
    };
    let reads = match LiveRemovalReads::open() {
        Ok(reads) => reads,
        Err(reason) => {
            return TheRemovalAnswer::stopped(format!(
                "the removal's lineage proof could not run, because {reason}\nNothing was unmounted and nothing was written, so every snapshot, bookmark, record and registration still stands."
            ));
        }
    };
    let check: ZfsDatasetReader = match ZfsDatasetReader::open() {
        Ok(check) => check,
        Err(error) => {
            return TheRemovalAnswer::stopped(format!(
                "the removal's checks could not read the pool, because {error}\nNothing was unmounted and nothing was written, so every snapshot, bookmark, record and registration still stands."
            ));
        }
    };
    let snapshots: ZfsDevice = match ZfsDevice::open() {
        Ok(device) => device,
        Err(error) => {
            return TheRemovalAnswer::stopped(format!(
                "the removal's snapshot requests could not be sent, because {error}\nNothing was unmounted and nothing was written, so every snapshot, bookmark, record and registration still stands."
            ));
        }
    };
    // What: the staging seam holds this removal attempt's staging claim until `remove_after_check` returns.
    // Why:  a long-lived service keeps no claim after its attempt ended, while a killed attempt leaves a claim naming its dead process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const staging = LiveRemovalStagingFolder.new();
    // ```
    let staging = LiveRemovalStagingFolder::new();
    // The moment the origin cleanup record carries is read here; the plan's own `started=` comes from `TheLiveClock` after the
    // unmount, through the same `started_moment::now_with_offset`, so the two spellings agree without being one read.
    let now: String = the_moment_the_records_carry();
    let cleanup: CleanupByFunction<'_> = CleanupByFunction {
        call: compare_clone_cleanup,
    };
    let input: RemovalCompletion<'_> = RemovalCompletion {
        entry: &entry,
        reads: &reads,
        unmount: &unmount,
        staging: &staging,
        clock: &TheLiveClock,
        check: &check,
        probe: &check,
        snapshots: &snapshots,
        head: &snapshots,
        holders: &TheLiveHolderScan,
        compare_clone_cleanup: &cleanup,
        settle: &TheLiveSettle,
        cancelling: Some(cancelling),
        budget: the_removals_request_budget(),
        now: now.as_str(),
        force,
        forced_arm,
        after_a_wait: Some(before_removal),
    };
    // What: the completed order's answer is held before this attempt's staging claim is decided.
    // Why:  a two-force hand-over leaves the rest of the removal to a child of this process,
    //       so this parent's claim must not be marked ended while that child works.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const completed = completeAfterCheck(input, beforeRemoval);
    // if (completed.kind === 'the-act-went-to-a-child-of-its-own-session') staging.leaveClaimForTheChild();
    // const answer = completed.kind === 'done' ? doneAnswer : stopAnswer(completed);
    // ```
    // An attempt this call runs is the one that tries the removal again,
    // so an earlier held record is cleared unless this attempt writes a new one.
    clear_held_worktree(common_dir, slot);
    let claim_wait: Option<TheWaitForAHolderToLeave> = match claim_purpose {
        ClaimPurpose::Removal => Some(the_typed_removals_claim_wait()),
        _other => None,
    };
    let removed: TheRemovedWorktree =
        TheRemovedWorktree::of_recorded_binding(common_dir, &recorded);
    let completed = complete_after_check_for_the_order(
        &input,
        before_removal,
        claim_purpose,
        claim_wait,
        Some(removed),
    );
    if matches!(
        &completed,
        Err(RemovalStop::TheActWentToAChildOfItsOwnSession { .. })
    ) {
        staging.leave_claim_for_the_child();
    }
    let mut answer = match completed {
        Ok(done) => {
            clear_held_worktree(common_dir, slot);
            TheRemovalAnswer {
                lines: format!(
                    "The worktree at `{}` is removed; its branch and commits stay in the repository.",
                    done.slot
                ),
                report: done.text(),
                code: REMOVED_EXIT_CODE,
            }
        }
        Err(stop) => the_answer_of_a_stop(stop),
    };
    // What: this repository's staging notices, placed above the removal's own lines.
    // Why:  a script that reads the end of this output must find the refusal's reason there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // reportStagingAfterRemoval(commonDir, recorded.cloneGuid, answer.lines);
    // ```
    report_staging_after_removal(common_dir, recorded.clone_guid, &mut answer.lines);
    return answer;
}

/// What:
///  The answer one stop of a removal ends the command in:
///  its own line and the status that line belongs with.
/// Why:
///  A stop's status is what a person's script reads,
///  and one stop is not the ordinary refusal:
///  a forced act that went on in a child of the command's own session left the removal unfinished,
///  so its status is the one every unfinished removal answers with and not `REMOVED_EXIT_CODE`,
///  which says the worktree is gone
///  (the alpha.58 read's finding 5).
///  The mapping lives here rather than inline,
///  so a control reads the status without a pool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = theAnswerOfAStop(stop);   // { lines, code }
/// ```
pub(crate) fn the_answer_of_a_stop(stop: RemovalStop) -> TheRemovalAnswer {
    let plain = |said: String| -> TheRemovalAnswer {
        let words: String = crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::plain_removal_words::plain_removal_words(said.as_str());
        return TheRemovalAnswer {
            lines: words,
            report: said,
            code: REFUSED_EXIT_CODE,
        };
    };
    return match stop {
        // What: the act went to a child of the command's own session, whose line is the person's and whose work is
        //       still going.
        // Why:  the owner's answer gives up the terminal's removal output and the exit status, because the shell dies
        //  with the session the child ends; the plan and the receipt are where the removal's own lines stand, and this
        //  line is the one thing a person whose terminal survives can read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'the-act-went-to-a-child-of-its-own-session': return { lines: said, code: REFUSED_EXIT_CODE };
        // ```
        RemovalStop::TheActWentToAChildOfItsOwnSession {
            said,
        } => TheRemovalAnswer {
            lines: crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::plain_removal_words::plain_removal_words(said.as_str()),
            report: said,
            code: REFUSED_EXIT_CODE,
        },
        just_removed @ RemovalStop::TheSlotWasJustRemoved {
            ..
        } => TheRemovalAnswer {
            lines: crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::plain_removal_words::plain_removal_words(&just_removed.message()),
            report: just_removed.message(),
            code: REMOVED_EXIT_CODE,
        },
        other => plain(other.message()),
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "removal_command_path_tests.rs"]
mod tests;
