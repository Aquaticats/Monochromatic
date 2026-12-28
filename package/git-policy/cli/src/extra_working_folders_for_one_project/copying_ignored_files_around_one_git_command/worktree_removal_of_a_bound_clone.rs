//! What:
//!  What one `git worktree remove` of a slot a whole managed clone is bound to does,
//!  mounted or not:
//!  the whole removal,
//!  with the slot's state printed beside its report,
//!  or the refusal that proves nothing and changes nothing.
//! Why:
//!  Git's own removal deletes the registration and the slot's underlay folder,
//!  which is the pointer the add kept for `git worktree prune`,
//!  and the clone dataset with the person's checked-out files would then be reachable by nobody
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Unmounted,
//! pruned or moved worktrees";
//!  plan step 12).
//!  Only the states that prove a whole worktree take that path:
//!  a clone mounted at its slot,
//!  one unmounted from it,
//!  a slot a destruction plan names,
//!  and,
//!  with a force,
//!  a destruction plan that cannot be read and a clone an earlier removal's unmount left on its staging folder.
//!  An unfinished add can already own a clone.
//!  Its registration then stays with that clone.
//!  An add before clone creation keeps its ordinary cleanup,
//!  and a slot nothing proves stays Git's unless the reading is the mount no record names,
//!  the record of another path,
//!  or a mount table nobody could read,
//!  which refuse as the owner answered on 2026-11-26.
//!  A record filed under the slot's name that cannot be read refuses too,
//!  as the move already refuses,
//!  because nothing then proves the removal would not delete a managed clone's slot.
//!  Every spelling of `git worktree remove` that names such a slot takes this path,
//!  whatever options stand before the operand:
//!  `SPEC.md` exempts none,
//!  and Git's own lock hint steers a person to the double force,
//!  which would otherwise delete the registration and the underlay pointer
//!  while the clone stands
//!  (`worktree_remove_plan::parse_removal_target`).
//!  The whole removal is the wrapper's own,
//!  and this file only decides that the slot holds a whole clone and prints what it proved about it:
//!  the order,
//!  the batch,
//!  the head destroy,
//!  the origin cleanup,
//!  the settle and the records are
//!  `removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_command_path`
//!  (`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  step 16).
//!  The owner answered on 2026-11-28 that two forces pass every refusal this
//!  removal has and that one force passes the two states the removal can answer
//!  for itself,
//!  so this file passes the count to the order and refuses Git's own cleanliness reading without a force:
//!  "Two force does everything.
//! One force - you pick."
//!  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
//!  "What force does on a ZFS removal,
//! two refusals without it,
//! and the foundation pick").
//!  A clone unmounted from its slot has no worktree to read,
//!  and the owner's pick of the same day refuses an unforced removal there while
//!  a removal that resumes its own plan goes on,
//!  because its first run read the clone while it was mounted
//!  (that record's "An unforced removal of an unmounted clone refuses,
//! where no run of the removal read it while it was mounted").
//!  The clone's mount intent is read through the caller's reader,
//!  as the pool is,
//!  so a host control answers it without opening this machine's ZFS device.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const ending = theRemovalOfABoundClone({ target, commonDir, force, reads, cleanliness, sources }); // undefined leaves the removal to Git
//! ```

use super::worktree_removal_of_a_bound_clone_proof::{
    pending_removal_refusal,
    the_removals_reading,
    with_set_aside_line,
};
use super::worktree_removal_of_a_bound_clone_set_aside::{
    SetAsideStep,
    set_aside_unmounted_slots_entries,
    settle_a_set_aside_clones_binding,
};
use super::worktree_removal_of_a_bound_clone_types::{
    BoundSlotRemovalAnswer,
    RemovalReads,
    TheRemovalsReadings,
    TheSlotRemoval,
};
use crate::converting_the_main_checkout::subvolume_command::REFUSED_EXIT_CODE;
// A pending add first records the clone identity at the cloned phase.
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::slot_state_mounts::{
    CloneMount,
    clone_mount_of,
    read_mount_rows,
    slot_mount_of,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_zfs_kernel_gate::gate_verdict::LiveGate;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::home_folder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_command_path::{
    TheRemovalAnswer,
    complete_the_bound_clones_removal,
};
use crate::making_and_mounting_a_worktree_clone::the_state_of_one_zfs_clone_slot::slot_state_classification::{
    ProofStoppedBy,
    SlotRouteState,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::reading_the_live_state_of_one_clone_slot::slot_state_live_read::{
    GatedCloneIntentReads,
    SlotReadingSources,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::slot_state_readings::{
    BindingReading,
    read_binding_reading,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::a_bound_slots_removal_sentences::{
    an_unmounted_clones_sentence,
    unproved_slot_sentence,
    unreadable_record_sentence,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::a_worktrees_cleanliness_sentence::a_worktrees_cleanliness_sentence;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_removal_said_before_it_runs::{
    TheOpeningLinesArm,
    TheRemovalSaidBeforeItRuns,
    TheRemovalsOpeningLine,
    say_then_run_the_removal,
    the_opening_line,
};
use crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_instance::LiveMountedDatasets;
use std::path::PathBuf;

/// What:
///  What one `git worktree remove` of a slot a whole managed clone is bound to does,
///  over the pool and the slot sources the release reads.
/// Why:
///  A command that answers instead of running Git carries its own lines and status,
///  and Git never runs against the slot.
///  This is the release's own wiring of the readings,
///  and a control calls `the_removal_with` with its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = theRemovalOfABoundClone({ target, commonDir, force, reads: { kind: 'live' }, cleanliness: liveCleanliness, sources });
/// ```
pub fn the_removal_of_a_bound_clone(
    request: &TheSlotRemoval<'_>
) -> Option<BoundSlotRemovalAnswer> {
    let mounts: LiveMountedDatasets = LiveMountedDatasets;
    let gate: LiveGate = LiveGate;
    let intents: GatedCloneIntentReads<'_> = GatedCloneIntentReads::new(&gate);
    let sources: SlotReadingSources<'_> = SlotReadingSources {
        mounts: &mounts,
        intents: &intents,
    };
    return the_removal_with(
        request,
        &TheRemovalsReadings {
            reads: RemovalReads::Live,
            sources: &sources,
        },
    );
}

/// What:
///  Complete this bound clone's removal with the slot and options this command read.
/// Why:
///  `TheRemovalSaidBeforeItRuns` takes a named type or a plain closure,
///  not a capturing closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CompleteTheBoundClonesRemoval { run() { return completeTheBoundClonesRemoval(this.request, this.slot); } }
/// ```
struct CompleteTheBoundClonesRemoval<'request, 'slot> {
    request: &'request TheSlotRemoval<'slot>,
    slot: String,
}

impl crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_removal_said_before_it_runs::TheRemovalToRun for CompleteTheBoundClonesRemoval<'_, '_> {
    fn run(&self) -> TheRemovalAnswer {
        return complete_the_bound_clones_removal(
            self.request.common_dir,
            self.slot.as_str(),
            crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::the_removals_cancelling(),
            self.request.force,
            self.request.forced_arm,
            self.request.compare_clone_cleanup,
        );
    }
}

/// What:
///  The same step over the pool reads and the slot sources a control answers.
/// Why:
///  A host control may not open the machine's ZFS device,
///  and the intent is the second raw ZFS request this step makes,
///  so every control of it runs through this call and the printed report is the command's own.
///  The mount table is a source too,
///  so a control can prove which read the step makes and which it does not.
///  The target is the directory the planner read from the command's own words,
///  in every spelling Git accepts,
///  so the step and the reading that fills it cannot disagree.
///  A control that scripts the pool,
///  or one whose pool cannot be read,
///  is answered with the proof's own lines rather than with a removal:
///  a control may not open this machine's ZFS device,
///  and the whole removal needs one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = theRemovalWith({ target, commonDir, force, reads, cleanliness, sources });
/// ```
pub fn the_removal_with(
    request: &TheSlotRemoval<'_>,
    readings: &TheRemovalsReadings<'_>,
) -> Option<BoundSlotRemovalAnswer> {
    let slot: String =
        crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::slot_of(request.target).ok()?;
    // A repository with no record folder holds no bound slot, so the answer is nothing and the mount table is never read:
    // this is every removal in a repository the route has never served.
    let home: PathBuf = home_folder(request.common_dir);
    if !home.is_dir() {
        return None;
    }
    // A record that cannot be read refuses before the mount table is read: it may name this very slot, and Git's own
    //  `-f -f` removal would delete the registration and the slot folder while nothing proved it safe
    //  (`doc/decision/cli-git-alpha-47-release-pass-two-removal-answers.md`).
    let mut binding: BindingReading = read_binding_reading(home.as_path(), slot.as_str());
    if let BindingReading::Unreadable {
        reason,
    } = &binding
    {
        return Some(BoundSlotRemovalAnswer {
            stderr: format!(
                "{}\n",
                unreadable_record_sentence(slot.as_str(), reason.as_str())
            ),
            code: REFUSED_EXIT_CODE,
        });
    }
    // What: whether the record's clone was already set aside for the commit service.
    // Why:  that clone is no longer this slot's, so the slot holds this add's half-filled checkout;
    //  without force the removal refuses and changes nothing,
    //  while with force the binding is dropped and the ordinary removal takes the slot.
    binding =
        match settle_a_set_aside_clones_binding(request, home.as_path(), slot.as_str(), binding) {
            Ok(settled) => settled,
            Err(answer) => return Some(answer),
        };
    let mut at = crate::extra_working_folders_for_one_project::reading_the_state_and_link_of_a_worktree_clone::the_slot_at_with(
        request.common_dir,
        slot.as_str(),
        request.target,
        readings.sources.mounts,
        readings.sources.intents,
    );
    if let SlotRouteState::CannotProve {
        reason,
        stopped_by,
    } = &at.state
        && stopped_by.refuses_a_removal(request.force.is_given())
    {
        return Some(BoundSlotRemovalAnswer {
            stderr: format!(
                "{}\n",
                unproved_slot_sentence(slot.as_str(), reason.as_str(), *stopped_by)
            ),
            code: REFUSED_EXIT_CODE,
        });
    }
    let forced_through: bool = request.force.is_given()
        && matches!(
            &at.state,
            SlotRouteState::CannotProve {
                stopped_by: ProofStoppedBy::ADestructionPlanThatCannotBeRead
                    | ProofStoppedBy::ACloneAtTheStagingFolder,
                ..
            }
        );
    // A pending add with a recorded clone and no mount can still resume. Its lone pointer
    // looks like an ordinary interrupted checkout. Removing just that folder and registration
    // would orphan the dataset when the proof fallback stopped after unmounting (issue 7191).
    let mut unmounted_clone: bool = matches!(
        &at.state,
        SlotRouteState::KnownUnmountedClone { .. }
            | SlotRouteState::PendingAdd {
                phase: Phase::Cloned | Phase::Settling,
                ..
            }
    );
    let whole_clone: bool = forced_through
        || unmounted_clone
        || matches!(
            at.state,
            SlotRouteState::MountedManagedClone { .. } | SlotRouteState::PendingRemoval { .. }
        );
    if !whole_clone {
        return None;
    }
    let mut set_aside_line: Option<String> = None;
    at = match set_aside_unmounted_slots_entries(request, readings, slot.as_str(), &at) {
        SetAsideStep::Unchanged => at,
        SetAsideStep::Changed {
            at: after,
            unmounted_clone: still_unmounted,
            set_aside_line: line,
        } => {
            unmounted_clone = still_unmounted;
            set_aside_line = Some(line);
            *after
        }
        SetAsideStep::Refused(answer) => return Some(answer),
    };
    let clone_being_removed: Option<&str> = match &at.state {
        SlotRouteState::MountedManagedClone {
            clone_dataset,
        }
        | SlotRouteState::PendingRemoval {
            clone_dataset,
            ..
        } => Some(clone_dataset.as_str()),
        _other => None,
    };
    let mounted_at_slot: bool = match clone_being_removed {
        Some(clone_dataset) => matches!(
            clone_mount_of(
                &read_mount_rows(readings.sources.mounts),
                &slot_mount_of(readings.sources.mounts, request.target),
                clone_dataset,
                request.target,
            ),
            CloneMount::AtItsSlot
        ),
        None => false,
    };
    if !request.force.is_given() && unmounted_clone {
        return Some(BoundSlotRemovalAnswer {
            stderr: with_set_aside_line(
                &set_aside_line,
                an_unmounted_clones_sentence(slot.as_str()),
            ),
            code: REFUSED_EXIT_CODE,
        });
    }
    if let Some(answer) = pending_removal_refusal(
        request,
        readings,
        slot.as_str(),
        &at,
        &binding,
        mounted_at_slot,
        &set_aside_line,
    ) {
        return Some(answer);
    }
    // Git runs its cleanliness proof only while the command carries no force, and this route answers before Git does, so the
    //  same reading has to be made here or a removal would destroy a worktree Git would have kept. A clone found mounted at
    //  its slot is read now, plan or no plan, because a Git command can mount a clone back after an earlier removal was
    //  killed and a person may have worked in it since.
    if !request.force.is_given()
        && mounted_at_slot
        && let BindingReading::Record(record) = &binding
        && let Some(registration) = record.registration_path()
        && let Err(refusal) = request.cleanliness.the_slot_is_clean(
            &crate::extra_working_folders_for_one_project::reading_attribute_files_and_proving_removal_cleanliness::the_slots_cleanliness::TheSlotToCheck {
                slot: request.target,
                registration: registration.as_path(),
                common_dir: request.common_dir,
            },
        )
    {
        return Some(BoundSlotRemovalAnswer {
            stderr: with_set_aside_line(&set_aside_line, a_worktrees_cleanliness_sentence(slot.as_str(), &refusal)),
            code: REFUSED_EXIT_CODE,
        });
    }
    // A standing plan is the record of what an earlier run destroyed, so the removal this spelling runs is the one
    //  that resumes it rather than a fresh one that would write a second plan beside it.
    let plan: Option<&std::path::Path> = match &at.state {
        SlotRouteState::PendingRemoval {
            plan,
            ..
        } => Some(plan.as_path()),
        _ => None,
    };
    // The slot holds a whole managed clone, so the wrapper removes it rather than Git. The slot's own report is said
    //  first either way, because it is what proves the step is about this clone; the removal's report or the control's
    //  reading follows it.
    //  A live removal says its lines to the terminal before the removal starts, so a person waiting can tell a removal
    //  that runs from one that hung and a kill leaves a line saying one was running; a control's reading is returned
    //  whole, because nothing runs there to announce.
    let mut stderr: String = the_opening_line(&TheRemovalsOpeningLine {
        target: request.target,
        plan,
        forces: request.force.count(),
        arm: match &readings.reads {
            RemovalReads::Live => TheOpeningLinesArm::Live,
            _ => TheOpeningLinesArm::Refused,
        },
    });
    if let Some(line) = &set_aside_line {
        stderr.push_str(line.as_str());
    }
    // The mount and the plan can change while this command runs.
    // Keep the evidence from the check and replace the advice for an idle worktree.
    at.report.next_safe_action = String::from(
        "Stay out of the worktree until this command finishes. The state and evidence describe the slot before the removal attempt. Follow the removal result. If the command was interrupted, keep its records and inspect the worktree with `git monochromatic-git-policy-cli doctor` before retrying.",
    );
    for line in at.lines() {
        stderr.push_str(line.as_str());
        stderr.push('\n');
    }
    return match &readings.reads {
        RemovalReads::Live => {
            // What: The crate's own stream of this process's standard error, which writes a line on a thread of its own
            //       and gives up at its ceiling rather than hold this call.
            // Why:  A terminal whose reader stopped draining must cost the person the line and never the removal.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const notices = new StandardErrorOffTheCallingThread();
            // ```
            let mut notices: crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::standard_error_off_the_calling_thread::StandardErrorOffTheCallingThread<
                crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::standard_error_off_the_calling_thread::StandardErrorHand,
            > = crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::standard_error_off_the_calling_thread::StandardErrorOffTheCallingThread::new();
            let answer: TheRemovalAnswer = say_then_run_the_removal(TheRemovalSaidBeforeItRuns {
                said: stderr.as_str(),
                said_to: &mut notices,
                the_removal: &CompleteTheBoundClonesRemoval {
                    request,
                    slot: slot.clone(),
                },
            });
            Some(BoundSlotRemovalAnswer {
                stderr: format!("{}\n", answer.lines),
                code: answer.code,
            })
        }
        scripted => {
            // A control answers the pool itself, and the whole removal needs this machine's device, so a control reads
            //  what a removal would prove and lose rather than removing anything.
            stderr.push_str(
                the_removals_reading(request.common_dir, slot.as_str(), scripted).as_str(),
            );
            Some(BoundSlotRemovalAnswer {
                stderr,
                code: REFUSED_EXIT_CODE,
            })
        }
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_removal_of_a_bound_clone_tests.rs"]
mod tests;
