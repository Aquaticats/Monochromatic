//! What:
//!  The stop's fallback for a locked holder that is a service unit of this account's own user manager:
//!  which of the three states the stop was answered with,
//!  the unit's tasks ended through the signal stage,
//!  and the one read of the unit after the last signal.
//! Why:
//!  The owner's answer of 2026-11-23 stops such a unit through the person's own
//!  manager first and ends its processes only where the stop fails or the service comes back
//!  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
//!  "Two forces end a process of a system unit too",
//!  where the fourth decision is stated as taken from "Two force does everything.").
//!  The design's fourth decision carries that into a build and names the three states the fallback answers
//!  (`doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md`,
//!  "Question 4",
//!  Option A):
//!  the stop was refused,
//!  a task is still there at `T_stop`,
//!  or the unit is active again.
//!  The signal stage is the one the forced act already has:
//!  a pin taken before any signal,
//!  `SIGTERM`,
//!  the wait,
//!  and `SIGKILL` to a survivor
//!  (`blocker_end.rs`,
//!  and the design's fourth round).
//!  The stage's request entry point refuses a locked holder's task,
//!  because a request carries no stop and so cannot prove one was tried:
//!  this file enters the stage below that entry point,
//!  and only for the ending the table gives this kind
//!  (`holder_endings.rs`,
//!  `Ending::StopTheAccountsOwnUnitThenGoOn`).
//!  The unit may hold a clone again after it was stopped:
//!  the answers record settles that state at the design's own pick,
//!  "one read after the last signal,
//! reported and not acted on" (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
//!  "The two-forces design's five open states"),
//!  so the read is taken once here and travels in the answer rather than ending anything further.
//!  Nothing of this build calls the fallback:
//!  the act asks the signal stage and no manager,
//!  and the preflight that would read the unit answers no caller.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const fallback = endTheUnitsTasks({ the, answer, ending, tasks, window, wait, callerAlive, readTheState });
//! fallback.met;   // 'the-stop-was-refused' | 'the-unit-stayed' | 'the-unit-came-back'
//! fallback.stage; fallback.after;
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text_at;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::a_service_unit_stopped_through_the_accounts_manager::{
    TheUnitsStop,
    UnitNotStopped,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_units_state_after_the_last_signal::TheUnitsStateAfterTheLastSignal;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::blocker_end::{
    Blocker,
    MOST_BLOCKERS_ONE_ACT_HOLDS,
    SignalStage,
    end_the_blockers_checked,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::caller_chain_walk::CallerStillLives;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_arm_numbers::TimeoutWindow;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_endings::Ending;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_requesters_unit::{
    CONTROL_GROUP_ROOT,
    THE_TASKS_FILE,
    THE_TASKS_LIMIT,
    the_tasks_the_kernel_lists,
};
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The one ending the table gives a holder whose copy is locked and whose unit is this account's own:
///  the manager's stop first,
///  and this fallback where the stop did not end the unit.
/// Why:
///  The fallback is the second half of one row's ending and of no other row's,
///  so the table's own value is named once here rather than restated.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_FALLBACKS_ENDING = 'stop-the-accounts-own-unit-and-go-on';
/// ```
pub const THE_FALLBACKS_ENDING: Ending = Ending::StopTheAccountsOwnUnitThenGoOn;

/// What:
///  Which of the three states the manager's stop was answered with,
///  in the design's own words.
/// Why:
///  The act has to say which one it met,
///  and a person's next step differs:
///  a refused stop may be a unit the manager no longer holds,
///  a unit that stayed has tasks the manager left in their control group,
///  and a unit that came back has a `Restart=` policy of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhyTheStopDidNotEndIt = 'the-stop-was-refused' | 'the-unit-stayed' | 'the-unit-came-back';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WhyTheStopDidNotEndIt {
    /// The manager answered the stop with a failure,
    /// or the account's own bus could not be reached at all.
    TheStopWasRefused,
    /// The stop was accepted and a task was still in the unit's control group,
    /// or its namespace was still there,
    /// when the wait ended.
    TheUnitStayed,
    /// The manager reports the unit running again,
    /// which a unit with `Restart=` gives.
    TheUnitCameBack,
}

impl WhyTheStopDidNotEndIt {
    /// What:
    ///  The word the act's `units-tasks-ended` line and a report name this answer by.
    /// Why:
    ///  A reader of that line searches one spelling,
    ///  and the three words are the design's own states.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const word = answer.word(); // 'the-stop-was-refused' | ...
    /// ```
    pub fn word(self) -> &'static str {
        return match self {
            WhyTheStopDidNotEndIt::TheStopWasRefused => "the-stop-was-refused",
            WhyTheStopDidNotEndIt::TheUnitStayed => "the-unit-stayed",
            WhyTheStopDidNotEndIt::TheUnitCameBack => "the-unit-came-back",
        };
    }

    /// What:
    ///  The state the stop's own answer names,
    ///  in these three words.
    /// Why:
    ///  The stop answers four variants and the design names three states,
    ///  so the place that maps one to the other is one plain function:
    ///  a bus that could not be reached is a stop that was refused,
    ///  because the manager was never asked.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const met = whyTheStopDidNotEndIt(answer);
    /// ```
    pub fn of_the_stops_answer(answer: &UnitNotStopped) -> WhyTheStopDidNotEndIt {
        return match answer {
            UnitNotStopped::TheBusRefused {
                ..
            }
            | UnitNotStopped::TheStopRefused {
                ..
            } => WhyTheStopDidNotEndIt::TheStopWasRefused,
            UnitNotStopped::TheUnitStayed {
                ..
            } => WhyTheStopDidNotEndIt::TheUnitStayed,
            UnitNotStopped::TheUnitCameBack {
                ..
            } => WhyTheStopDidNotEndIt::TheUnitCameBack,
        };
    }
}

/// What:
///  What the fallback came to:
///  which of the three it met,
///  what the manager or the wait said,
///  the stage's own endings,
///  and the one read of the unit after the last signal.
/// Why:
///  The act makes one line per stopped unit and one for a unit whose tasks it ended,
///  so the answer has to carry the cause and the evidence together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheStopsFallback = { met; said; stage; after };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TheStopsFallback {
    /// The state the stop was answered with.
    pub met: WhyTheStopDidNotEndIt,
    /// What the manager or the wait said when the stop did not end the unit.
    pub said: String,
    /// What became of each of the unit's tasks.
    pub stage: SignalStage,
    /// The manager's answer to one read of the unit after the last signal,
    /// reported and not acted on.
    pub after: TheUnitsStateAfterTheLastSignal,
}

/// What:
///  Why the fallback could not be made part of an act:
///  the sentence a report carries.
/// Why:
///  A kind whose ending is not this one,
///  or a list of tasks no scan could have answered,
///  would be an ending the table does not give,
///  so the fallback refuses the whole of it rather than ending part.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TheFallbackThisCannotRun extends Error { constructor(readonly said: string) {} }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TheFallbackThisCannotRun {
    /// What the fallback found and what it did instead.
    pub said: String,
}

impl std::fmt::Display for TheFallbackThisCannotRun {
    /// One sentence naming what refused the fallback.
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return write!(formatter, "{}", self.said);
    }
}

/// What:
///  Everything one fallback names:
///  the unit and the stop's own answer that led here,
///  the ending the table gave the kind,
///  the unit's tasks,
///  the window,
///  and the three seams a control hands in place of the release's own.
/// Why:
///  The stage waits,
///  reads whether the command that asked still lives,
///  and reads the manager once after the last signal,
///  and each of the three is a value here so a control shows the fallback
///  without spending a shipped wait or reaching this machine's manager.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheFallbacksWork = { the; answer; ending; tasks; window; wait; callerAlive; readTheState };
/// ```
/// What:
///  Whether the command that asked still lives,
///  as a seam a named fallback can state.
pub(super) trait TellsIfTheCallerStillLives {
    /// Whether the command that asked still lives.
    fn caller_alive(&self) -> bool;
}

impl<F: Fn() -> bool> TellsIfTheCallerStillLives for F {
    fn caller_alive(&self) -> bool {
        return self();
    }
}

/// What:
///  The one read of a unit after the last signal,
///  as a seam a named fallback can state.
pub(super) trait ReadsTheStateAfterTheStage {
    /// The manager's answer about the unit after the stage's last signal.
    fn read_the_state(
        self,
        stage: &SignalStage,
    ) -> TheUnitsStateAfterTheLastSignal;
}

impl<F: FnOnce(&SignalStage) -> TheUnitsStateAfterTheLastSignal> ReadsTheStateAfterTheStage for F {
    fn read_the_state(
        self,
        stage: &SignalStage,
    ) -> TheUnitsStateAfterTheLastSignal {
        return self(stage);
    }
}

/// What:
///  The fallback's caller-liveness seam as the blocker stage reads it.
struct TheFallbacksCallerAlive<'a, CallerAlive> {
    /// Whether the command that asked still lives.
    caller_alive: &'a CallerAlive,
}

impl<CallerAlive: TellsIfTheCallerStillLives> CallerStillLives
    for TheFallbacksCallerAlive<'_, CallerAlive>
{
    fn still_lives(&self) -> bool {
        return self.caller_alive.caller_alive();
    }
}

pub struct TheFallbacksWork<'a, Wait, CallerAlive, ReadTheState> {
    /// The unit,
    /// its control group,
    /// the task's own control-group file and namespace,
    /// and the namespace's identity.
    pub the: &'a TheUnitsStop<'a>,
    /// What the stop of that unit was answered with.
    pub answer: &'a UnitNotStopped,
    /// The ending the table gives the kind,
    /// which must be the one above.
    pub ending: Ending,
    /// The unit's tasks,
    /// each by the number and start time a pin is taken with.
    pub tasks: &'a [Blocker],
    /// The waits the stage runs with.
    pub window: TimeoutWindow,
    /// The wait between a signal and the look that follows it.
    pub wait: Wait,
    /// Whether the command that asked still lives.
    pub caller_alive: CallerAlive,
    /// The one read of the unit after the last signal,
    /// which is handed the stage so a reader cannot take it sooner.
    pub read_the_state: ReadTheState,
}

/// What:
///  The kernel's file that lists one control group's tasks,
///  below the unified hierarchy's root,
///  built from the control-group path a task's line printed.
/// Why:
///  A unit's tasks are what the kernel lists in the unit's own control group,
///  which is the one set that covers a task the unit restarted into as well as the one it started with,
///  and the file is named in one place so no caller spells the path itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const file = theTasksFileOf('/user.slice/user-0.slice/user@0.service/app.slice/one.service');
/// ```
pub fn the_tasks_file_of(cgroup: &str) -> PathBuf {
    return Path::new(CONTROL_GROUP_ROOT)
        .join(cgroup.trim_start_matches('/'))
        .join(THE_TASKS_FILE);
}

/// What:
///  The tasks the kernel lists in one control group,
///  each by the number and start time a pin is taken with.
/// Why:
///  The stage signals a task by its pin,
///  and a unit that was stopped and restarted holds a task the preflight never saw,
///  so this read is made after the stop rather than carried from before it.
///  A control group that is gone holds no task,
///  which is not a blind read;
///  a file that cannot be read,
///  or that holds something other than process numbers,
///  is a read this act may not conclude from,
///  so it answers a sentence instead of an empty list.
///
/// # Errors
/// The file could not be read,
/// or it holds something other than one process number per line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tasks = theTasksTheUnitHolds(tasksFile);   // [{ pid, started }, ...]
/// ```
pub fn the_tasks_the_unit_holds(
    tasks_file: &Path
) -> Result<Vec<Blocker>, TheFallbackThisCannotRun> {
    // What: the kernel's own list, read through the reader a path another program controls is read with.
    // Why:  the file is opened so it cannot block and under a size bound, and a group that is gone is no task at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let listed: string; try { listed = readPlainTextAt(tasksFile, THE_TASKS_LIMIT); } catch (e) { if (e.code === 'ENOENT') return []; throw e; }
    // ```
    let listed: String = match read_plain_text_at(tasks_file, THE_TASKS_LIMIT) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(TheFallbackThisCannotRun {
                said: format!(
                    "the act could not read the tasks of the unit whose stop did not end it, at {}: {error}",
                    tasks_file.display()
                ),
            });
        }
    };
    // What: the process numbers the kernel listed, or the refusal that the file is no list.
    // Why:  a set read from a file some other program wrote would name numbers nobody holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const numbers = theTasksTheKernelLists(listed); if (numbers === undefined) throw new TheFallbackThisCannotRun(`…`);
    // ```
    let Some(numbers) = the_tasks_the_kernel_lists(listed.as_str()) else {
        return Err(TheFallbackThisCannotRun {
            said: format!(
                "the tasks file at {} holds something other than one process number per line",
                tasks_file.display()
            ),
        });
    };
    // What: the tasks read so far, one blocker per number the kernel still shows.
    // Why:  a number that has gone between the list and the read holds nothing, and the stage would answer it as gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tasks: Blocker[] = [];
    // ```
    let mut tasks: Vec<Blocker> = Vec::with_capacity(numbers.len());
    for number in numbers {
        let listed_task: Option<Blocker> = Blocker::read(number);
        if let Some(blocker) = listed_task {
            tasks.push(blocker);
        }
    }
    return Ok(tasks);
}

/// What:
///  End the unit's tasks where the manager's stop did not end them,
///  and read the unit once after the last signal.
/// Why:
///  This is the second half of the one ending the table gives a locked holder
///  that is this account's own unit,
///  and the design orders it after the manager's own stop has failed in one of the three ways.
///  The stage's request entry point is not used:
///  it refuses a locked holder's task,
///  because a request carries no stop and so cannot prove one was tried.
///
/// # Errors
/// The ending is not the one the table gives this kind,
/// or more tasks were found than one act's scan holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fallback = endTheUnitsTasks(work);   // throws TheFallbackThisCannotRun
/// ```
pub fn end_the_units_tasks<Wait, CallerAlive, ReadTheState>(
    work: TheFallbacksWork<'_, Wait, CallerAlive, ReadTheState>
) -> Result<TheStopsFallback, TheFallbackThisCannotRun>
where
    Wait: FnMut(std::time::Duration),
    CallerAlive: Fn() -> bool,
    ReadTheState: FnOnce(&SignalStage) -> TheUnitsStateAfterTheLastSignal,
{
    return end_the_units_tasks_with_named_seams(work);
}

/// What:
///  The fallback over named seams a sibling states.
/// Why:
///  A sibling's six seams are named values rather than closures,
///  and the fallback still runs the same stage and the same one read.
pub(super) fn end_the_units_tasks_with_named_seams<Wait, CallerAlive, ReadTheState>(
    work: TheFallbacksWork<'_, Wait, CallerAlive, ReadTheState>
) -> Result<TheStopsFallback, TheFallbackThisCannotRun>
where
    Wait: FnMut(std::time::Duration),
    CallerAlive: TellsIfTheCallerStillLives,
    ReadTheState: ReadsTheStateAfterTheStage,
{
    if work.ending != THE_FALLBACKS_ENDING {
        // What: a kind whose ending is the manager's stop alone, or another ending entirely, never reaches this stage.
        // Why:  the stage below the request ends tasks no stop was tried for, and a table change must be one line here too.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (ending !== THE_FALLBACKS_ENDING) throw new TheFallbackThisCannotRun(`… ${ending} …`);
        // ```
        return Err(TheFallbackThisCannotRun {
            said: format!(
                "the removal asked the stop's fallback to end the tasks of {}, and the table gives that kind the ending {}, which is not the manager's stop and its fallback: nothing was sent to any task",
                work.the.unit,
                work.ending.word()
            ),
        });
    }
    if work.tasks.len() > MOST_BLOCKERS_ONE_ACT_HOLDS {
        // What: a list longer than one scan answers, which the stage would silently serve as nothing.
        // Why:  an act that reported "the tasks went" over an empty stage would be a lie, so the fallback refuses whole.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (tasks.length > MOST_BLOCKERS_ONE_ACT_HOLDS) throw new TheFallbackThisCannotRun(`…`);
        // ```
        return Err(TheFallbackThisCannotRun {
            said: format!(
                "the removal found {} tasks in the unit {}, and one act holds at most {MOST_BLOCKERS_ONE_ACT_HOLDS}: nothing was sent to any of them and nothing is concluded",
                work.tasks.len(),
                work.the.unit
            ),
        });
    }
    // What: the stage's own work, which asks each task and kills only a survivor.
    // Why:  the ask, the wait and the kill are the forced act's one mechanism, and the fallback takes it unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stage = endTheBlockers(tasks, window, wait, callerAlive);
    // ```
    let stage: SignalStage = end_the_blockers_checked(
        work.tasks,
        work.window,
        work.wait,
        TheFallbacksCallerAlive {
            caller_alive: &work.caller_alive,
        },
    );
    // What: the manager's one answer about the unit, taken after the stage's last signal.
    // Why:  the answers record settles this state at one read, reported and not acted on, and the stage is handed in so
    //       the read cannot be taken before the signals.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const after = readTheState(stage);
    // ```
    let after: TheUnitsStateAfterTheLastSignal = work.read_the_state.read_the_state(&stage);
    return Ok(TheStopsFallback {
        met: WhyTheStopDidNotEndIt::of_the_stops_answer(work.answer),
        said: work.answer.said(),
        stage,
        after,
    });
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_units_tasks_ended_where_the_stop_did_not_tests.rs"]
mod tests;
