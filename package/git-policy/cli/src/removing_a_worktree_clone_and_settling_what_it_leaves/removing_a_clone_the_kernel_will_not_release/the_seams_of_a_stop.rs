//! What:
//!  The six answers one stop of a locked holder's unit is built from,
//!  each a value a caller states in place of the release's own:
//!  the manager's stop,
//!  the read of a task's control-group line,
//!  the read of a unit's tasks,
//!  the pause between a signal and the look after it,
//!  whether the process that asked still lives,
//!  and one read of a unit after the last signal.
//! Why:
//!  Every one of the six reaches something a control may not touch:
//!  a service manager on this machine,
//!  the control groups of the account's own manager,
//!  or a wait the release sizes from its own measurements.
//!  A control that states all six shows every answer of the stop without a manager,
//!  without a unit and without a signal,
//!  and the release answers them from one place,
//!  so no other file of the folder names the bus or a wait.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type TheSeamsOfAStop = { stop; lineOf; tasksOf; wait; callerAlive; stateAfter };
//! const seams = seamsOfTheRelease('/run/user/1000/bus', theStopWait(), requester);
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text_at;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::a_service_unit_stopped_through_the_accounts_manager::{
    StoppedUnit,
    TheUnitsStop,
    UnitNotStopped,
    stop_the_unit,
    the_pause_before_the_next_look,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_units_state_after_the_last_signal::{
    TheUnitsStateAfterTheLastSignal,
    the_units_state_after_the_last_signal,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::blocker_end::{
    Blocker,
    SignalStage,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_requesters_unit::THE_LINE_LIMIT;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_units_tasks_ended_where_the_stop_did_not::{
    TheFallbackThisCannotRun,
    the_tasks_file_of,
    the_tasks_the_unit_holds,
};
use std::path::Path;
use std::time::Duration;

/// What:
///  The six answers a stop is built from.
/// Why:
///  The stop itself is one function over these six,
///  so a control can show every one of its answers,
///  and the release has one place where the six are its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheSeamsOfAStop = { stop; lineOf; tasksOf; wait; callerAlive; stateAfter };
/// ```
/// What:
///  The manager's stop of one unit,
///  as a seam a control can replace.
pub(super) trait StopsTheUnit {
    /// Stop the unit the request names.
    fn stop(
        &self,
        the: &TheUnitsStop<'_>,
    ) -> Result<StoppedUnit, UnitNotStopped>;
}

impl<F> StopsTheUnit for F
where
    F: for<'a, 'b> Fn(&'a TheUnitsStop<'b>) -> Result<StoppedUnit, UnitNotStopped>,
{
    fn stop(
        &self,
        the: &TheUnitsStop<'_>,
    ) -> Result<StoppedUnit, UnitNotStopped> {
        return self(the);
    }
}

/// What:
///  Whether the process that asked still lives,
///  as a seam a control can replace.
pub(super) trait TellsIfTheCallerLives {
    /// Whether the requester's record still names the same process.
    fn caller_alive(&self) -> bool;
}

impl<F: Fn() -> bool> TellsIfTheCallerLives for F {
    fn caller_alive(&self) -> bool {
        return self();
    }
}

/// What:
///  One read of a unit after the last signal,
///  as a seam a control can replace.
pub(super) trait ReadsTheUnitsStateAfterTheLastSignal {
    /// The manager's answer about the unit after the stage's last signal.
    fn state_after(
        &self,
        the: &TheUnitsStop<'_>,
        stage: &SignalStage,
    ) -> TheUnitsStateAfterTheLastSignal;
}

impl<F> ReadsTheUnitsStateAfterTheLastSignal for F
where
    F: for<'a, 'b, 'c> Fn(&'a TheUnitsStop<'b>, &'c SignalStage) -> TheUnitsStateAfterTheLastSignal,
{
    fn state_after(
        &self,
        the: &TheUnitsStop<'_>,
        stage: &SignalStage,
    ) -> TheUnitsStateAfterTheLastSignal {
        return self(the, stage);
    }
}

/// What:
///  The release's stop of one unit on this account's own bus.
struct TheReleaseStop<'a> {
    /// The bus the manager listens on.
    bus_socket: &'a Path,
    /// The pause between a signal and the look after it.
    wait: Duration,
}

impl StopsTheUnit for TheReleaseStop<'_> {
    fn stop(
        &self,
        the: &TheUnitsStop<'_>,
    ) -> Result<StoppedUnit, UnitNotStopped> {
        return stop_the_unit(self.bus_socket, the, self.wait);
    }
}

/// What:
///  The requester's record read as the proof this command lives.
struct TheStoppedRequestersRecord {
    /// The process that asked for the removal.
    requester: Blocker,
}

impl TellsIfTheCallerLives for TheStoppedRequestersRecord {
    fn caller_alive(&self) -> bool {
        let Some(now) = Blocker::read(self.requester.pid) else {
            return false;
        };
        return now.started == self.requester.started;
    }
}

/// What:
///  The manager's read of the unit after the last signal.
struct TheUnitsStateAfterTheRelease<'a> {
    /// The bus the manager listens on.
    bus_socket: &'a Path,
    /// The pause between a signal and the look after it.
    wait: Duration,
}

impl ReadsTheUnitsStateAfterTheLastSignal for TheUnitsStateAfterTheRelease<'_> {
    fn state_after(
        &self,
        the: &TheUnitsStop<'_>,
        _stage: &SignalStage,
    ) -> TheUnitsStateAfterTheLastSignal {
        return the_units_state_after_the_last_signal(self.bus_socket, the.unit, self.wait);
    }
}

/// What:
///  One task's control-group line as the kernel answers it.
fn the_line_as_the_kernel_answered(file: &Path) -> Result<String, String> {
    return match read_plain_text_at(file, THE_LINE_LIMIT) {
        Ok(text) => Ok(text),
        Err(error) => Err(format!("the kernel answered {error}")),
    };
}

/// What:
///  The tasks one unit's control group lists.
fn the_tasks_of_a_control_group(cgroup: &str) -> Result<Vec<Blocker>, TheFallbackThisCannotRun> {
    return the_tasks_the_unit_holds(the_tasks_file_of(cgroup).as_path());
}

pub(super) struct TheSeamsOfAStop<'a> {
    /// The manager's stop of one unit.
    pub(super) stop: Box<dyn StopsTheUnit + 'a>,
    /// One task's control-group line,
    /// or what the read answered.
    pub(super) line_of: Box<dyn Fn(&Path) -> Result<String, String> + 'a>,
    /// The tasks one unit's control group lists.
    pub(super) tasks_of: Box<dyn Fn(&str) -> Result<Vec<Blocker>, TheFallbackThisCannotRun> + 'a>,
    /// The pause between a signal and the look that follows it,
    /// which the stop of a locked holder's unit takes on the thread it runs on
    /// (`the_pause_before_the_next_look`).
    pub(super) wait: Box<dyn Fn(Duration) + 'a>,
    /// Whether the process that asked for this removal still lives.
    pub(super) caller_alive: Box<dyn TellsIfTheCallerLives + 'a>,
    /// The manager's one answer about a unit after the last signal,
    /// asked about the unit whose tasks the stage ended.
    pub(super) state_after: Box<dyn ReadsTheUnitsStateAfterTheLastSignal + 'a>,
}

impl TheSeamsOfAStop<'_> {
    /// What:
    ///  The six answers the release gives:
    ///  the manager's stop on this account's own bus,
    ///  the kernel's own files,
    ///  the release's own pause,
    ///  the requester's record as the proof this command lives,
    ///  and one read of the unit after the last signal.
    /// Why:
    ///  The release has exactly one of each,
    ///  and a control stating a different one is the whole reason these are values.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const seams = seamsOfTheRelease('/run/user/1000/bus', theStopWait(), requester);
    /// ```
    pub(super) fn of_the_release(
        bus_socket: &Path,
        wait: Duration,
        requester: Blocker,
    ) -> TheSeamsOfAStop<'_> {
        return TheSeamsOfAStop {
            stop: Box::new(TheReleaseStop {
                bus_socket,
                wait,
            }),
            line_of: Box::new(the_line_as_the_kernel_answered),
            tasks_of: Box::new(the_tasks_of_a_control_group),
            // What: the release's own pause, which the stop of a locked holder's unit makes on the thread it runs on.
            // Why:  a control states this seam so no wait of the shipped lengths is spent, and the release answers it
            //       from the one function that owns every pause of that stop, so no second sleeping clock stands here
            //       (the runtime guard reads a `thread::sleep` in this file as a wait that could hold a worker).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // wait: (pause) => thePauseBeforeTheNextLook(pause),
            // ```
            wait: Box::new(the_pause_before_the_next_look),
            caller_alive: Box::new(TheStoppedRequestersRecord {
                requester,
            }),
            state_after: Box::new(TheUnitsStateAfterTheRelease {
                bus_socket,
                wait,
            }),
        };
    }
}
