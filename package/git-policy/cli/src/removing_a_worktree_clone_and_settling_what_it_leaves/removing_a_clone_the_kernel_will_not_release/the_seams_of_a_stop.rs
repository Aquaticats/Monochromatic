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
//!  A control that states all six shows every answer of the stop without a
//!  manager,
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
pub(super) struct TheSeamsOfAStop<'a> {
    /// The manager's stop of one unit.
    pub(super) stop: Box<dyn Fn(&TheUnitsStop<'_>) -> Result<StoppedUnit, UnitNotStopped> + 'a>,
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
    pub(super) caller_alive: Box<dyn Fn() -> bool + 'a>,
    /// The manager's one answer about a unit after the last signal,
    /// asked about the unit whose tasks the stage ended.
    pub(super) state_after:
        Box<dyn Fn(&TheUnitsStop<'_>, &SignalStage) -> TheUnitsStateAfterTheLastSignal + 'a>,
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
    ///  and a control stating a different one is the whole reason these are
    ///  values.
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
            stop: Box::new(move |the| return stop_the_unit(bus_socket, the, wait)),
            line_of: Box::new(|file| {
                return read_plain_text_at(file, THE_LINE_LIMIT).map_err(|error| {
                    return format!("the kernel answered {error}");
                });
            }),
            tasks_of: Box::new(|cgroup| {
                return the_tasks_the_unit_holds(the_tasks_file_of(cgroup).as_path());
            }),
            // What: the release's own pause, which the stop of a locked holder's unit makes on the thread it runs on.
            // Why:  a control states this seam so no wait of the shipped lengths is spent, and the release answers it
            //       from the one function that owns every pause of that stop, so no second sleeping clock stands here
            //       (the runtime guard reads a `thread::sleep` in this file as a wait that could hold a worker).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // wait: (pause) => thePauseBeforeTheNextLook(pause),
            // ```
            wait: Box::new(|pause| return the_pause_before_the_next_look(pause)),
            caller_alive: Box::new(move || {
                return Blocker::read(requester.pid)
                    .is_some_and(|now| return now.started == requester.started);
            }),
            state_after: Box::new(move |the, _stage| {
                return the_units_state_after_the_last_signal(bus_socket, the.unit, wait);
            }),
        };
    }
}
