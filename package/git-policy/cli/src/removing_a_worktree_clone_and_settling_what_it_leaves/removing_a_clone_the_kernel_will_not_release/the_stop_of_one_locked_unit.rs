//! What:
//!  The stop of one locked holder that is a service unit of this account's own user manager:
//!  the unit's name read again where the act names it to the manager,
//!  the manager's stop,
//!  and the tasks ended through this build's own signal stage where the stop did not end the unit.
//! Why:
//!  The owner answered "Build the stop (Recommended)" at 2026-12-02T05:07:20-05:00:
//!  after every refusal the removal can make from a read,
//!  the wrapper asks the account's own user manager to stop that unit,
//!  ends its processes only if the stop fails or the service comes back,
//!  and then removes the worktree
//!  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//!  the section of that time).
//!  A reader of the answer's scope,
//!  taken from the design's own option,
//!  adds this:
//!  a locked holder that is no such unit has no manager to stop it through,
//!  and the design's refusal stands for it
//!  (`doc/decision/cli-git-zfs-step-17-forced-and-cancelled-removal-designs-accepted.md`,
//!  "A holder whose copy is locked (V10)").
//!  The unit's name is read here rather than carried from the act's weighing,
//!  because this is the act that names it to the manager:
//!  the clone left its slot between the two reads,
//!  and a name a stop never proved is no name to ask a manager for.
//!  The three answers that do not end the unit are the design's own,
//!  and each has the unit's tasks ended through the one signal stage this build already ends a holder with
//!  (`the_units_tasks_ended_where_the_stop_did_not.rs`).
//!  Nothing here waits for the journal and nothing here fails on one,
//!  so an absent journal costs a removal that already stopped a unit nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lines = stopTheUnits({ slot, weighed, journal, requester }, seams);   // throws AHolderItCannotEnd
//! // one sentence per unit stopped, and one per unit whose tasks this act ended
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::AHolderItCannotEnd;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::a_locked_holders_own_unit::the_unit_of_the_accounts_manager;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::a_service_unit_stopped_through_the_accounts_manager::{
    TheUnitsStop,
    UnitNotStopped,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::blocker_end::{
    Blocker,
    EndResult,
    SignalStage,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_arm_numbers::TimeoutWindow;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_endings::HolderKind;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_acts_journal_lines::{
    AStoppedUnit,
    AUnitsTasksEnded,
    TheActsJournal,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_journal_entry_of_one_ending::{
    the_stopped_units_line_and_its_entry,
    the_units_tasks_line_and_its_entry,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_requesters_unit::the_path_the_line_prints;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_seams_of_a_stop::TheSeamsOfAStop;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_sentences_of_the_stops::{
    the_line_that_cannot_be_read,
    the_sentence_of_a_stopped_unit,
    the_sentence_of_a_units_tasks_ended,
    the_stop_that_could_not_be_followed,
    the_unit_that_is_no_longer_ours,
    the_units_tasks_that_would_not_end,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_units_tasks_ended_where_the_stop_did_not::{
    ReadsTheStateAfterTheStage,
    THE_FALLBACKS_ENDING,
    TellsIfTheCallerStillLives,
    TheFallbacksWork,
    end_the_units_tasks_with_named_seams,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_weighing_the_act_makes::AHolderTheActWeighed;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Everything one act's stop of its locked units is asked about:
///  the slot its sentences name,
///  the holders the act weighed,
///  the clone and the request the journal's lines repeat,
///  and the process that asked for the removal.
/// Why:
///  The slot is what a person reads and acts on,
///  the weighed holders are the only list a locked unit can come from,
///  the journal's two fields tie a line to the clone and to the request that asked for it,
///  and the requester is the authority the stage proves to live before each signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheStopsTheActMakes = { slot; weighed; journal; requester };
/// ```
pub(super) struct TheStopsTheActMakes<'a> {
    /// The slot the removal is about.
    pub(super) slot: &'a str,
    /// One entry per task the act weighed,
    /// of which only a locked holder of this account's own unit is stopped here.
    pub(super) weighed: &'a [AHolderTheActWeighed],
    /// The clone and the request every line of this act repeats.
    pub(super) journal: TheActsJournal<'a>,
    /// The process that asked for this removal,
    /// which the stage proves to live before each signal.
    pub(super) requester: Blocker,
}

/// What:
///  Stop every locked holder's unit the act weighed,
///  end the tasks of a unit the stop did not end,
///  and answer one sentence and one journal line per unit,
///  in the act's own order.
/// Why:
///  The design stops each locked unit before another namespace is changed,
///  and a list that named only the units the manager ended would leave the ones
///  whose tasks this act ended unmentioned,
///  which is the record the project keeps in the journal.
///
/// # Errors
/// A task's control-group line could not be read,
/// the line no longer names a unit of this account's own manager,
/// a unit's tasks could not be read,
/// a wait this build must run with has no value,
/// a task outlived the stage that ended it,
/// or a stage found the process that asked gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = stopTheUnits(work, seams);   // throws AHolderItCannotEnd
/// ```
pub(super) fn stop_the_units(
    work: &TheStopsTheActMakes<'_>,
    seams: &TheSeamsOfAStop<'_>,
) -> Result<Vec<String>, AHolderItCannotEnd> {
    // What: the lines of this act's stops and endings, in the order it met them.
    // Why:  one list is what the act puts in front of its own endings,
    //       so a unit's line cannot be separated from the tasks it ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines: string[] = [];
    // ```
    let mut lines: Vec<String> = Vec::new();
    // SAFETY: `geteuid` reads this process's credentials and cannot fail.
    let ours: u32 = unsafe { libc::geteuid() };
    for holder in work.weighed {
        if holder.proved.kind != HolderKind::LockedUnitHolder {
            continue;
        }
        // What: the unit, its control group and the task's own two files,
        //       read again where this act names them.
        // Why:  the act names the unit to the manager here,
        //       so the name is read here and not carried from the weighing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const named = theUnitTheStopNames(slot, holder, seams, geteuid()) ?? throw;
        // ```
        let named: TheNamedUnit = the_unit_the_stop_names(work.slot, holder, seams, ours)?;
        // What: the one stop of this holder,
        //       made of the named unit and the namespace the act weighed.
        // Why:  the manager is asked for the unit,
        //       the wait reads the task's own two files,
        //       and the lines name the unit, its group and the namespace.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const the = named.asTheStop(holder.namespace);
        // ```
        let the: TheUnitsStop<'_> = named.as_the_stop(holder.namespace.as_str());
        match seams.stop.stop(&the) {
            // What: the manager ended the unit,
            //       so this act prints the one sentence and files the one entry
            //       for a stopped unit.
            // Why:  the person has to know which unit went and the line that starts
            //       it again, and the project's record of who this removal ended is
            //       the journal's entry of the same words.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // lines.push(theSentenceOfAStoppedUnit(slot, holder, stopped));
            // lines.push(theStoppedUnitsLineAndItsEntry(journal, stopped));
            // ```
            Ok(stopped) => {
                lines.push(the_sentence_of_a_stopped_unit(work.slot, holder, &stopped));
                lines.push(the_stopped_units_line_and_its_entry(
                    &work.journal,
                    &AStoppedUnit {
                        unit: stopped.unit.as_str(),
                        cgroup: stopped.cgroup.as_str(),
                        namespace: stopped.namespace.as_str(),
                    },
                ));
            }
            // What: the manager did not end the unit,
            //       so this act ends its tasks and prints the state it met.
            // Why:  the owner's answer ends the unit's processes only where the stop
            //       fails or the service comes back, and a person has to read which
            //       of the three happened before starting the unit again.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const answered = theUnitsTasksEnded(work, seams, the, notStopped) ?? throw;
            // const one = answered.asTheLine(the.cgroup, holder.namespace);
            // lines.push(theSentenceOfAUnitsTasksEnded(slot, holder, one));
            // lines.push(theUnitsTasksLineAndItsEntry(journal, one));
            // ```
            Err(not_stopped) => {
                let answered: TheEndOfItsTasks =
                    the_units_tasks_ended(work, seams, &the, &not_stopped)?;
                let one: AUnitsTasksEnded<'_> =
                    answered.as_the_line(the.cgroup, holder.namespace.as_str());
                lines.push(the_sentence_of_a_units_tasks_ended(work.slot, holder, &one));
                lines.push(the_units_tasks_line_and_its_entry(&work.journal, &one));
            }
        }
    }
    return Ok(lines);
}

/// What:
///  Everything one stop names,
///  each value owned by the act that reads it:
///  the unit's name,
///  the unit's control-group path,
///  the task's own control-group file,
///  and the task's own namespace descriptor.
/// Why:
///  The stop's own shape lends these four to the manager and to the wait,
///  and a value the act read has to outlive that lending,
///  so they are owned here and lent where the stop is made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheNamedUnit = { unit; cgroup; tasksCgroup; namespace };
/// ```
struct TheNamedUnit {
    /// The unit's name as the manager spells it.
    unit: String,
    /// The unit's control-group path,
    /// as the task's line printed it.
    cgroup: String,
    /// The task's own `/proc/<pid>/cgroup`.
    tasks_cgroup: PathBuf,
    /// The task's own `/proc/<pid>/ns/mnt`.
    namespace: PathBuf,
}

impl TheNamedUnit {
    /// What:
    ///  The one stop these four values name,
    ///  with the namespace identity the act weighed.
    /// Why:
    ///  The stop takes its fields borrowed,
    ///  so one call lends them for exactly the stop that names them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const the = { unit, cgroup, tasksCgroup, namespace, identity };
    /// ```
    fn as_the_stop<'a>(
        &'a self,
        identity: &'a str,
    ) -> TheUnitsStop<'a> {
        return TheUnitsStop {
            unit: self.unit.as_str(),
            cgroup: self.cgroup.as_str(),
            tasks_cgroup: self.tasks_cgroup.as_path(),
            namespace: self.namespace.as_path(),
            identity,
        };
    }
}

/// What:
///  The unit,
///  its control group and the task's own two files,
///  read again from the task's own control-group line,
///  or the sentence a person reads when that read refuses.
/// Why:
///  The manager is asked for a unit of this account alone,
///  so a line that cannot be read,
///  or that names no such unit,
///  stops the removal before it stops anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const named = theUnitTheStopNames(slot, holder, seams, geteuid()) ?? throw;
/// ```
fn the_unit_the_stop_names(
    slot: &str,
    holder: &AHolderTheActWeighed,
    seams: &TheSeamsOfAStop<'_>,
    ours: u32,
) -> Result<TheNamedUnit, AHolderItCannotEnd> {
    // What: the task's own control-group file,
    //       which the stop reads again to name the unit.
    // Why:  the name is read where the act names it to the manager,
    //       and the file's name is built once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tasksCgroup = `/proc/${holder.proved.pid}/cgroup`;
    // ```
    let tasks_cgroup: String = format!("/proc/{}/cgroup", holder.proved.pid);
    // What: the line that file prints now,
    //       or the sentence a person reads when it cannot be read.
    // Why:  the stop names the unit that line names,
    //       so a line this account cannot read stops the removal before
    //       anything of it is stopped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = seams.lineOf(tasksCgroup) ?? throw;
    // ```
    let line: String = match (seams.line_of)(Path::new(tasks_cgroup.as_str())) {
        Ok(text) => text,
        Err(said) => {
            return Err(the_line_that_cannot_be_read(
                slot,
                holder,
                tasks_cgroup.as_str(),
                said.as_str(),
            ));
        }
    };
    // What: the unit that line names now,
    //       or the sentence a person reads when it names no unit of this
    //       account's own manager.
    // Why:  the act stops a unit of that manager and nothing else,
    //       so a task that has left one is a state this act may not guess at.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unit = theUnitOfTheAccountsManager(line, geteuid()) ?? throw;
    // ```
    let unit: String = match the_unit_of_the_accounts_manager(line.as_str(), ours) {
        Ok(unit) => unit,
        Err(not_ours) => {
            return Err(the_unit_that_is_no_longer_ours(
                slot,
                holder,
                not_ours.word(),
            ));
        }
    };
    // What: the control-group path the same line prints,
    //       which the unit's tasks file is built from.
    // Why:  a line with no path names no group whose tasks could be read,
    //       and the sentence says which read refused.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cgroup = thePathTheLinePrints(line) ?? throw;
    // ```
    let Some(cgroup): Option<String> = the_path_the_line_prints(line.as_str()) else {
        return Err(the_line_that_cannot_be_read(
            slot,
            holder,
            tasks_cgroup.as_str(),
            "it names no control-group path",
        ));
    };
    // What: the four owned values one stop names.
    // Why:  the manager and the wait are lent them,
    //       and the act that read them keeps them until the stop answers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { unit, cgroup, tasksCgroup, namespace: `/proc/${holder.proved.pid}/ns/mnt` };
    // ```
    return Ok(TheNamedUnit {
        unit,
        cgroup,
        tasks_cgroup: PathBuf::from(tasks_cgroup),
        namespace: PathBuf::from(format!("/proc/{}/ns/mnt", holder.proved.pid)),
    });
}

/// What:
///  One unit whose tasks this act ended,
///  as the values both its sentence and its journal line are built from.
/// Why:
///  The two places that answer for one ending read one value,
///  so a person and the journal cannot name different tasks or a different state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheEndOfItsTasks = { unit; why; ended; after; said };
/// ```
struct TheEndOfItsTasks {
    /// The unit's name.
    unit: String,
    /// Which of the three states the manager's stop was answered with.
    why: &'static str,
    /// Each task's number and what became of it.
    ended: Vec<(i32, EndResult)>,
    /// The word one read of the unit after the last signal gave.
    after: &'static str,
    /// What that read said.
    said: String,
}

impl TheEndOfItsTasks {
    /// What:
    ///  What became of one unit and each of its tasks,
    ///  in the shape the sentence and the journal line are built from.
    /// Why:
    ///  The two are built from one value,
    ///  and the unit's group and the holder's namespace are lent here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const one = { unit: this.unit, cgroup, namespace, why: this.why, ended: this.ended, after: this.after, said: this.said };
    /// ```
    fn as_the_line<'a>(
        &'a self,
        cgroup: &'a str,
        namespace: &'a str,
    ) -> AUnitsTasksEnded<'a> {
        return AUnitsTasksEnded {
            unit: self.unit.as_str(),
            cgroup,
            namespace,
            why: self.why,
            ended: self.ended.as_slice(),
            after: self.after,
            said: self.said.as_str(),
        };
    }
}

/// What:
///  Whether one task's answer from the stage is an end of it.
/// Why:
///  A task the stage could not pin,
///  and one that outlived the kill,
///  both still hold what they held,
///  and only the three other answers are endings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ended = result === 'exited-after-the-ask' || result === 'killed' || result === 'gone';
/// ```
fn the_task_was_ended(result: EndResult) -> bool {
    return match result {
        EndResult::ExitedAfterTheAsk | EndResult::Killed | EndResult::Gone => true,
        EndResult::Survived | EndResult::Unproven => false,
    };
}

/// What:
///  The unit's tasks ended through this build's own signal stage,
///  with the state the stop met and the one read of the unit after the last signal.
/// Why:
///  The owner's answer ends the unit's processes only where the stop fails or the service comes back,
///  and the person has to read which of the three happened before starting the unit again.
///
/// # Errors
/// The unit's tasks could not be read,
/// a wait this build must run with has no value,
/// a task outlived the stage,
/// or the process that asked went before the last task was ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ended = theUnitsTasksEnded(work, seams, the, notStopped);   // throws
/// ```
struct TheSeamsCallerAlive<'a, 'b> {
    seams: &'a TheSeamsOfAStop<'b>,
}

impl TellsIfTheCallerStillLives for TheSeamsCallerAlive<'_, '_> {
    fn caller_alive(&self) -> bool {
        return self.seams.caller_alive.caller_alive();
    }
}

struct TheSeamsStateAfter<'a, 'b, 'c> {
    seams: &'a TheSeamsOfAStop<'b>,
    the: &'a TheUnitsStop<'c>,
}

impl ReadsTheStateAfterTheStage for TheSeamsStateAfter<'_, '_, '_> {
    fn read_the_state(self, stage: &SignalStage) -> crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_units_state_after_the_last_signal::TheUnitsStateAfterTheLastSignal{
        return self.seams.state_after.state_after(self.the, stage);
    }
}

fn the_units_tasks_ended(
    work: &TheStopsTheActMakes<'_>,
    seams: &TheSeamsOfAStop<'_>,
    the: &TheUnitsStop<'_>,
    not_stopped: &UnitNotStopped,
) -> Result<TheEndOfItsTasks, AHolderItCannotEnd> {
    // What: the tasks the kernel lists in that unit's own control group,
    //       read after the stop rather than carried from before it.
    // Why:  a unit the manager restarted holds a task the act never weighed,
    //       and a list read before the stop would leave that one unsignalled.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tasks = seams.tasksOf(the.cgroup) ?? throw;
    // ```
    let tasks: Vec<Blocker> = match (seams.tasks_of)(the.cgroup) {
        Ok(tasks) => tasks,
        Err(cannot) => {
            return Err(AHolderItCannotEnd {
                said: format!(
                    "{}\n{}",
                    cannot.said,
                    the_stop_that_could_not_be_followed(work.slot),
                ),
            });
        }
    };
    // What: the waits the stage keeps, which the release's constants fix.
    // Why:  a stage waiting forever would hold on a task that never leaves.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const window = TimeoutWindow.ofTheConstants() ?? throw;
    // ```
    let window: TimeoutWindow = match TimeoutWindow::of_the_constants() {
        Ok(window) => window,
        Err(refused) => {
            return Err(AHolderItCannotEnd {
                said: format!(
                    "two forces were given, and this removal met a locked holder whose stop did not end it, and the waits its stage is given have no value in this build ({refused}), so its tasks were not signalled and nothing was concluded"
                ),
            });
        }
    };
    // What: the stage's own ending of the unit's tasks,
    //       at the row's own ending for this kind.
    // Why:  the stage is the one mechanism the forced act ends a process with,
    //       and the fallback refuses a kind whose row gives another ending.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fallback = endTheUnitsTasks({ the, answer: notStopped, ending: THE_FALLBACKS_ENDING, tasks, window, wait, callerAlive, readTheState });
    // ```
    let fallback = match end_the_units_tasks_with_named_seams(TheFallbacksWork {
        the,
        answer: not_stopped,
        ending: THE_FALLBACKS_ENDING,
        tasks: tasks.as_slice(),
        window,
        wait: seams.wait.as_ref(),
        caller_alive: TheSeamsCallerAlive {
            seams,
        },
        read_the_state: TheSeamsStateAfter {
            seams,
            the,
        },
    }) {
        Ok(fallback) => fallback,
        Err(cannot) => {
            return Err(AHolderItCannotEnd {
                said: format!(
                    "{}\n{}",
                    cannot.said,
                    the_stop_that_could_not_be_followed(work.slot),
                ),
            });
        }
    };
    if fallback.stage.caller_gone {
        return Err(AHolderItCannotEnd {
            said: format!(
                "two forces were given, and this removal met a locked holder whose stop did not end it, and the process that asked went before every task of that unit was ended, so no further signal was sent and nothing further was concluded.\n{}",
                the_stop_that_could_not_be_followed(work.slot),
            ),
        });
    }
    // What: each task's number and the word the stage gave its end.
    // Why:  one list is what the sentence and the journal line are built from,
    //       so the person and the record cannot name different endings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ended = fallback.stage.endings.map(([blocker, result]) => [blocker.pid, result]);
    // ```
    let mut ended: Vec<(i32, EndResult)> = Vec::with_capacity(fallback.stage.endings.len());
    // What: the tasks the stage did not end, which still hold what they held.
    // Why:  an act that printed an ending for one would claim an ending that never
    //       happened.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const left = fallback.stage.endings.filter(([, result]) => !theTaskWasEnded(result));
    // ```
    let mut left: Vec<(i32, EndResult)> = Vec::new();
    for (blocker, result) in &fallback.stage.endings {
        ended.push((blocker.pid, *result));
        if !the_task_was_ended(*result) {
            left.push((blocker.pid, *result));
        }
    }
    if !left.is_empty() {
        return Err(the_units_tasks_that_would_not_end(
            work.slot,
            the.unit,
            left.as_slice(),
        ));
    }
    // What: what became of the unit and each of its tasks,
    //       as the one value both lines are built from.
    // Why:  the sentence and the entry carry the same facts,
    //       and one value is what keeps them from disagreeing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { unit: the.unit, why: fallback.met.word(), ended, after: fallback.after.word(), said: fallback.said };
    // ```
    return Ok(TheEndOfItsTasks {
        unit: String::from(the.unit),
        why: fallback.met.word(),
        ended,
        after: fallback.after.word(),
        said: fallback.said,
    });
}
