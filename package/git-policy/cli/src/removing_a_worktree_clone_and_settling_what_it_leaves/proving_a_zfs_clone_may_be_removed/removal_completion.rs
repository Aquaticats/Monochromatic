//! What:
//!  One removal's whole order:
//!  the slot's per-slot claim at the order's first step,
//!  the two paths a removal starts from,
//!  and the claim released as the order's last step.
//! Why:
//!  This is the whole order,
//!  and the removal a person's `git worktree remove` runs is this function
//!  over the live seams `removal_command_path.rs` chooses
//!  (`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  step 16).
//!  The order is the origin cleanup design's fourteen steps,
//!  and its first and last are the claim:
//!  taken before anything reads a record,
//!  and released after the plan is proved gone,
//!  so an add or a second removal of the same slot meets it rather than interleaving with this one's writes
//!  (`doc/planning/cli-git-zfs-origin-cleanup-record-design.md`,
//!  "The removal's one order of writes and removals").
//!  Every refusal before a destroy leaves the clone unmounted with its records kept
//!  (`doc/planning/cli-git-zfs-origin-cleanup-record-design.md`,
//!  "The removal's one order of writes and removals").
//!  What the order drives is `removal_completion_inputs.rs`,
//!  the names it asks about are `plan_names_and_states.rs`,
//!  and the two paths are `removal_completion_head_present.rs`
//!  and `removal_completion_head_gone.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const done = completeTheRemoval({ entry, reads, unmount, clock, check, probe, ... });
//! console.log(done.lines().join('\n'));
//! ```

/// Proof for Cargo that an observed clone mount has been retired.
#[path = "retired_clone_mount.rs"]
mod retired_clone_mount;

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::{
    TheRestOfTheAct,
    TheRestOfTheRemoval,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_inventory::EntryKind;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::a_stops_first_act::{
    a_stop_naming_what_force_did_for,
    the_stop_naming_what_force_did,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::loss_names::NamesToBeLost;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_publication::{
    PlanFolder,
    a_plan_folder_or_its_stop,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_act_the_order_asks_for::the_act_the_removal_asks_for;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_head_gone::the_head_gone_path;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_head_present::the_head_present_path;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_inputs::RemovalCompletion;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_forced_acts::ForcedActs;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_report::TheRemovalDone;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_resume::start_the_removal_with_force;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_self_cancelling_step::at_the_unmount;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_identities::read_the_recorded_binding;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_slot_claim::{
    RemovalClaim,
    TheClaimTheOrderTook,
    TheRemovedWorktree,
    hand_the_claim_to_the_child,
    release_at_the_last_step,
    take_the_claim_for_the_order,
    the_removed_worktree_of_a_recorded_binding,
    the_typed_removals_claim_wait,
};
use crate::converting_the_main_checkout::single_owner_claim_record::ClaimPurpose;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::waiting_for_a_holder_to_leave::TheWaitForAHolderToLeave;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_start_inputs::{
    TheStart,
    TheStartingRemoval,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::{
    RemovalStop,
    WhatThisRunDidToTheClone,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_record_of_a_handed_on_removal::write_the_finished_record;
use std::sync::OnceLock;

/// What:
///  One whole removal,
///  from the slot's claim to the report and the claim's release.
/// Why:
///  The report is the removal's only trace beyond its records,
///  and the value keeps what was destroyed beside what remains,
///  so no caller can print one without the other.
///
/// # Throws
/// A refusal at any step,
/// each naming what it left and the way forward.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const done = completeTheRemoval(input);
/// ```
fn the_check_that_always_passes() -> Result<(), String> {
    return Ok(());
}

fn a_kept_worktree(reason: String) -> RemovalStop {
    return RemovalStop::WorktreeKept(reason);
}

fn at_the_unmount_of<T>(
    result: Result<T, RemovalStop>,
    input: &RemovalCompletion<'_>,
) -> Result<T, RemovalStop> {
    return match result {
        Ok(value) => Ok(value),
        Err(stop) => Err(at_the_unmount(
            input.entry,
            input.cancelling,
            input.force,
            stop,
        )),
    };
}

fn a_hand_over_naming_what_force_did_for<T>(
    result: Result<T, RemovalStop>,
    forced: &ForcedActs,
) -> Result<T, RemovalStop> {
    return match result {
        Ok(value) => Ok(value),
        Err(stop) => Err(the_hand_over_naming_what_force_did(stop, forced)),
    };
}

pub fn complete_the_removal(input: &RemovalCompletion<'_>) -> Result<TheRemovalDone, RemovalStop> {
    return complete_the_removal_waiting_for_a_claim_holder(
        input,
        Some(the_typed_removals_claim_wait()),
    );
}

/// The worktree and registration paths a removal's binding names,
/// when it reads.
fn the_removed_worktree_from_the_binding(
    input: &RemovalCompletion<'_>
) -> Option<(std::path::PathBuf, std::path::PathBuf)> {
    let recorded = read_the_recorded_binding(input.entry.common_dir, input.entry.slot).ok()?;
    return Some(the_removed_worktree_of_a_recorded_binding(
        input.entry.common_dir,
        &recorded,
    ));
}

/// What:
///  The same completion with the wait a control hands for a claim holder.
/// Why:
///  A control of the typed command's wait runs the order over the scripted ZFS seams
///  and bounds its own wait,
///  so it never spends the command's measured bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const done = completeTheRemovalWaitingForAClaimHolder(input, wait);
/// ```
pub(crate) fn complete_the_removal_waiting_for_a_claim_holder(
    input: &RemovalCompletion<'_>,
    wait: Option<TheWaitForAHolderToLeave>,
) -> Result<TheRemovalDone, RemovalStop> {
    let paths = the_removed_worktree_from_the_binding(input);
    let removed = paths.as_ref().map(|(worktree, registration)| {
        return TheRemovedWorktree {
            worktree: worktree.as_path(),
            registration: registration.as_path(),
        };
    });
    return complete_after_check_for_the_order(
        input,
        &the_check_that_always_passes,
        ClaimPurpose::Removal,
        wait,
        removed.as_ref(),
    );
}

/// What:
///  Check the service's permission after claiming this slot and before the first removal step.
/// Why:
///  Checking before the claim leaves time for a second command to replace the clone.
///  A refusal returns through the same claim cleanup as any other stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// using claim = takeClaim(slot)
/// check()
/// return orderedRemoval(input, claim)
/// ```
#[cfg(test)]
pub(crate) fn complete_after_check(
    input: &RemovalCompletion<'_>,
    check: &dyn Fn() -> Result<(), String>,
) -> Result<TheRemovalDone, RemovalStop> {
    let paths = the_removed_worktree_from_the_binding(input);
    let removed = paths.as_ref().map(|(worktree, registration)| {
        return TheRemovedWorktree {
            worktree: worktree.as_path(),
            registration: registration.as_path(),
        };
    });
    return complete_after_check_for_the_order(
        input,
        check,
        ClaimPurpose::Removal,
        Some(the_typed_removals_claim_wait()),
        removed.as_ref(),
    );
}

/// What:
///  The order's check with the claim purpose,
///  the wait and the paths a removal holder would take.
/// Why:
///  A typed removal waits for a removal holder and the commit service's own removal refuses at once,
///  so the caller says which removal this is and what wait it has.
///
pub(crate) fn complete_after_check_for_the_order(
    input: &RemovalCompletion<'_>,
    check: &dyn Fn() -> Result<(), String>,
    purpose: ClaimPurpose,
    wait: Option<TheWaitForAHolderToLeave>,
    removed: Option<&TheRemovedWorktree<'_>>,
) -> Result<TheRemovalDone, RemovalStop> {
    // Step 1: the claim before any read, so an add or a second removal of this slot meets it here rather than
    // interleaving with this run's records.
    let mut claim: RemovalClaim = match take_the_claim_for_the_order(
        input.entry.common_dir,
        input.entry.slot,
        purpose,
        wait.as_ref(),
        removed,
    )? {
        TheClaimTheOrderTook::Held(claim) => claim,
        TheClaimTheOrderTook::JustRemoved {
            by,
        } => {
            return Err(RemovalStop::TheSlotWasJustRemoved {
                slot: String::from(input.entry.slot),
                by,
            });
        }
    };
    check().map_err(a_kept_worktree)?;
    let mounted = if input.force.is_given() {
        None
    } else {
        retired_clone_mount::MountedClone::observe(input.entry)
    };
    // What: nothing here reads the person's lock.
    // Why:  every act of force travels out of the step that made it, so a stop names the lock where the entry had
    //  already deleted it, and a stop before that unlink says nothing about a lock that still stands (the alpha.56
    //  read's L2).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const done = theOrderedRemoval(input);
    // ```
    let mut done: TheRemovalDone = match the_ordered_removal(input, &claim) {
        Ok(done) => done,
        // What: a stop that hands the act to a child of its own session leaves the claim to that child,
        //       whether or not the child said which session it started.
        // Why:  the child renames its own record over the claim file before it says which session it started,
        //  so a release here would put a released record over the child's own claim and let a second
        //  command destroy the same clone while the child still works (the alpha.58 read's finding 4),
        //  and a command that stopped waiting for that line cannot tell a child that has renamed from one that has not
        //  (issue 6899). Left alone, the file names this command until the child takes it, and the child takes it
        //  only while this file is still the newest generation; a child that never comes leaves a claim naming
        //  a process that has gone, which the next command takes over under the claim's own rule.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // catch (stop) { if (stop.kind === 'the-act-went-to-a-child-of-its-own-session') handTheClaimToTheChild(claim); throw stop; }
        // ```
        Err(RemovalStop::TheActWentToAChildOfItsOwnSession {
            said,
        }) => {
            hand_the_claim_to_the_child(&mut claim);
            return Err(RemovalStop::TheActWentToAChildOfItsOwnSession {
                said,
            });
        }
        Err(stop) => return Err(stop),
    };
    if let Some(found) = mounted {
        found.publish(input.entry, &done);
    }
    // Step 14: the release is last, after the plan is proved gone, so no command sees a free slot whose removal's
    // last witness still stands. Every way out before this line gives the claim back through its own drop.
    done.claim = release_at_the_last_step(&mut claim);
    return Ok(done);
}

/// What:
///  The stops of one removal,
///  which names the plan folder,
///  takes the path its plan proves the clone gone or still there,
///  and leaves the claim to its caller.
/// Why:
///  The claim is the order's first and last step,
///  and what force did before a stop is carried inside the steps that made it,
///  so the whole path in the middle is one function a caller can wrap.
///
/// # Throws
/// A refusal at any step,
/// each naming what it left and the way forward.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const done = theOrderedRemoval(input);
/// ```
fn the_ordered_removal(
    input: &RemovalCompletion<'_>,
    claim: &RemovalClaim,
) -> Result<TheRemovalDone, RemovalStop> {
    let started: TheStart = at_the_unmount_of(
        start_the_removal_with_force(&TheStartingRemoval {
            entry: input.entry,
            reads: input.reads,
            unmount: input.unmount,
            clock: input.clock,
            staging: input.staging,
            probe: input.probe,
            force: input.force,
            holders: Some(input.holders),
            forced_arm: Some(input.forced_arm),
            compare_clone_cleanup: input.compare_clone_cleanup,
        }),
        input,
    )?;
    // What: what this run did to the clone, which the sentence of a stop at the plan folder names:
    //       the entry unmounted it, or an earlier run had already taken it away.
    // Why:  the folder is opened before the two paths split and the sentence is read after that,
    //       so the fact is taken from the start rather than decided twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const did = started.kind === 'present' ? 'the-clone-is-unmounted-and-its-plan-stands' : 'the-clone-was-already-gone-and-its-plan-stands';
    // ```
    let what_this_run_did: WhatThisRunDidToTheClone = match &started {
        TheStart::Present {
            ..
        } => WhatThisRunDidToTheClone::TheCloneIsUnmountedAndItsPlanStands,
        TheStart::Gone {
            ..
        } => WhatThisRunDidToTheClone::TheCloneWasAlreadyGoneAndItsPlanStands,
    };
    // What: the acts of force the entry made before this line, which a stop here carries.
    // Why:  the report that prints them is written only by a removal that finishes,
    //       so a stop at the plan folder would otherwise lose the line of a person's lock this command deleted and the
    //       lines of the processes it ended, which no later command restores (the alpha.62 read's L1).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const acts = started.kind === 'present' ? started.entered.forced : ForcedActs.nothing();
    // ```
    let the_acts_the_entry_made: ForcedActs = match &started {
        TheStart::Present {
            entered,
        } => entered.forced.clone(),
        TheStart::Gone {
            ..
        } => ForcedActs::nothing(),
    };
    let folder: PlanFolder = match a_plan_folder_or_its_stop(
        PlanFolder::open_or_create(input.entry.common_dir),
        input.entry.slot,
        input.entry.common_dir,
        what_this_run_did,
    ) {
        Ok(folder) => folder,
        Err(stop) => {
            return Err(the_stop_naming_what_force_did(
                stop,
                &the_acts_the_entry_made,
            ));
        }
    };
    return match started {
        TheStart::Gone {
            plan,
            plan_path,
            lost,
            pool,
        } => the_head_gone_path(input, folder, plan, plan_path, lost, pool),
        TheStart::Present {
            mut entered,
        } => {
            // What: the act's own caller, once, after the entry's unmount and plan and before this removal's first destroy.
            // Why:  a holder that is the command's own session or one of its ancestors can be ended by no
            //  process this command started in place, and the plan the child rereads is the one the entry
            //  just wrote, so the order asks after the plan and before its first destroy.
            //  The refusals a read can make were made before the unmount instead, by the same arm's
            // `the_read_and_its_refusals_before_the_locks_answer`,
            // so this ask meets a holder that appeared in between.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let forced = entered.forced;
            // if (input.force.isTwice()) theActTheRemovalAsksFor(input, entered.plan, forced);
            // ```
            let mut forced: ForcedActs = entered.forced.clone();
            if input.force.is_twice() {
                // What: the rest of this removal, which a child of the act's own session makes.
                // Why:  the child is a copy of this process, so the value the act is handed is the whole of
                //  what the child's last steps are made from, and the report they leave is kept in it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const rest = new TheRestOfOneRemoval(input, folder, entered, new SettleOnce());
                // ```
                let rest: TheRestOfOneRemoval<'_> = TheRestOfOneRemoval {
                    input,
                    folder: folder.clone(),
                    entered: entered.clone(),
                    report: OnceLock::new(),
                };
                // What: the acts the entry already made travel ahead of the line a hand-over prints.
                // Why:  a hand-over is what a person's command ends with, and its own line is the whole of what they
                //  read, so a lock the entry deleted before it unmounted the clone is named nowhere else once the
                //  child holds the terminal's removal (round E3 of the unmount build plan).
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // theActTheRemovalAsksFor(...).catch((stop) => theHandOverNamingWhatForceDid(stop, forced));
                // ```
                a_hand_over_naming_what_force_did_for(
                    the_act_the_removal_asks_for(input, &entered.plan, &mut forced, &rest, claim),
                    &forced,
                )?;
                entered.forced = forced;
            }
            let lost: NamesToBeLost = entered.lost.clone();
            // What: what force did travels out of a stop too, because the report that prints it is written only by a removal that finishes.
            // Why: a run that destroyed a clone the pool answered with another GUID has that line as its only trace of the object that went,
            //  and a stop after the destroy would otherwise leave the person with no record of it (issue 6672).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const acts = entered.forced;
            // const done = theHeadPresentPath(...).catch(stop => theStopNamingWhatForceDid(stop, acts));
            // ```
            let acts_a_force_made: ForcedActs = entered.forced.clone();
            return a_stop_naming_what_force_did_for(
                the_head_present_path(input, folder, entered, lost),
                &acts_a_force_made,
            );
        }
    };
}

/// What:
///  The one stop a hand-over takes,
///  with the acts the entry already made ahead of the line it carries.
/// Why:
///  The hand-over's line is the whole of what a person's command ends with,
///  and an act of force made before it is named in the report alone,
///  which only a removal that finishes writes.
///  A stop names the lines it carries after the words "then this removal stopped",
///  and a hand-over is no stop of the removal:
///  the rest of the work goes on in the child,
///  so the acts get a sentence of their own ahead of the line,
///  in the order they were made.
///  A hand-over after no act of force keeps the line it had.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stop = theHandOverNamingWhatForceDid(stop, forced);   // the acts, then the child's own line
/// ```
fn the_hand_over_naming_what_force_did(
    stop: RemovalStop,
    acts: &ForcedActs,
) -> RemovalStop {
    // What: the words naming what force did, and nothing at all where it did nothing.
    // Why:  a removal that made no act gains no sentence, which is what the hand-over's line said before this round.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (acts.lines.length === 0) return stop;
    // ```
    if acts.lines.is_empty() {
        return stop;
    }
    return match stop {
        // What: the hand-over's own line, behind one sentence naming each act in the order it was made.
        // Why:  the sentence says the removal was handed on and never that it stopped, because the child makes the rest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'the-act-went-to-a-child': return { ...stop, said: `what force did before this removal was handed on, in the order it did it:\n  ${acts.lines.join('\n  ')}\n${stop.said}` };
        // ```
        RemovalStop::TheActWentToAChildOfItsOwnSession {
            said,
        } => RemovalStop::TheActWentToAChildOfItsOwnSession {
            said: format!(
                "what force did before this removal was handed on, in the order it did it:\n  {}\n{said}",
                acts.lines.join("\n  ")
            ),
        },
        other => other,
    };
}

/// What:
///  The rest of one removal after its act,
///  which a detached child makes and the command makes only when no detach happened.
/// Why:
///  The plan,
///  its folder and the entry were read before the fork,
///  and the child is a copy of this process,
///  so the child makes the same order's remaining steps from the same values
///  and no step is written twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TheRestOfOneRemoval implements TheRestOfTheRemoval { makeTheRest() { return theHeadPresentPath(input, folder, entered, lost); } }
/// ```
struct TheRestOfOneRemoval<'a> {
    /// Everything the order drives.
    input: &'a RemovalCompletion<'a>,
    ///  The plan's own folder,
    ///  opened before the act.
    folder: PlanFolder,
    /// The entry the order made before the act.
    entered: crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_entry::EnteredRemoval,
    /// What:
    ///  The report a rest that finished left,
    ///  kept here because the value the rest answers carries only whether it finished.
    /// Why:
    ///  A rest is made once in the process that finishes the removal,
    ///  so a slot filled once is the whole of what the child reads back out of it,
    ///  and the trait hands this value over as a shared reference,
    ///  so a `OnceLock` keeps the report where a plain field could not be given one.
    ///  A field on the value the rest answers was the other way,
    ///  and it would edit every stand-in rest another round's control states.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const report = new SettleOnce<string[]>();
    /// ```
    report: OnceLock<Vec<String>>,
}

impl TheRestOfTheRemoval for TheRestOfOneRemoval<'_> {
    fn make_the_rest(&self) -> TheRestOfTheAct {
        let lost: NamesToBeLost = self.entered.lost.clone();
        return match the_head_present_path(
            self.input,
            self.folder.clone(),
            self.entered.clone(),
            lost,
        ) {
            Ok(done) => {
                // What: the lines this removal's report holds, kept for the child to file.
                // Why:  a removal that detaches has no terminal left to print the report into,
                //  and the report is the only trace of the destruction past the removal's own records
                //  (finding M1 of the second-pass read of 0.6.1-alpha.59).
                //  A rest is made once in the process that finishes the removal,
                //  so the first report stands and a second answer, which would be a second removal, is dropped.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // report.set(done.lines());   // the second call would keep the first
                // ```
                let _kept: Result<(), Vec<String>> = self.report.set(done.lines());
                // What: the record of this hand-over gains what the report it kept came to.
                // Why: the child removed the binding the receipt's reader starts from,
                // so the report reaches nobody afterwards unless the record the command wrote
                // under this slot's name says work is left
                // (round C7 of the unmount build plan; `the_record_of_a_handed_on_removal.rs`).
                // The judgement is the report's own (`TheRemovalDone::names_something_a_person_has_to_do`),
                // and no printed line of the report changes.
                // A write that fails leaves the record the command wrote without a finish,
                // so no later command of this slot names the report:
                // the child has no terminal left to say it in,
                // and the work itself stands in the lines file the report was filed in.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // writeTheFinishedRecord({ commonDir, slot, cloneGuid, namesWork: done.namesSomethingAPersonHasToDo() }).catch(() => {});
                // ```
                let _recorded: Result<(), String> = write_the_finished_record(
                    self.input.entry.common_dir,
                    self.input.entry.slot,
                    self.entered.plan.facts.clone_guid,
                    done.names_something_a_person_has_to_do(),
                );
                // What: the answer that the removal's last steps finished, in the value a receipt carries.
                // Why:  the receipt's grammar has one word for a rest that finished, and the report travels
                //  beside it rather than inside it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return { kind: 'done' };
                // ```
                TheRestOfTheAct::Done
            }
            Err(stop) => TheRestOfTheAct::Stopped {
                said: stop.message(),
            },
        };
    }

    fn the_report_of_the_rest(&self) -> Vec<String> {
        // What: the lines the finished rest kept, or a list with nothing in it where it kept none.
        // Why:  the child files them only after a rest that finished, so the empty answer is the one
        //  a rest that stopped or a stand-in a control states gives.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return report.get() ?? [];
        // ```
        return match self.report.get() {
            Some(lines) => lines.clone(),
            None => Vec::new(),
        };
    }
}

pub const BOOKMARK_KIND: EntryKind = EntryKind::Bookmark;

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "removal_completion_tests.rs"]
mod tests;
