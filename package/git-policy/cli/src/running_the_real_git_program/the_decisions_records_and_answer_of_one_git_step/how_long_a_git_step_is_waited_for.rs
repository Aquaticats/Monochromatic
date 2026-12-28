//! What:
//!  How long a Git step is waited for and what happens at the bound:
//! ended at the class ceiling,
//! never ended but left running after the ceiling plus a short wait,
//! or unbounded on the landing thread.
//! Why:
//!  The runner (`transaction_git.rs`) asks for the bound of each step it watches;
//! the choice depends on the step's
//!  class and on the rules for which steps may be ended (`transaction_git_step_rerun_and_end_rules.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // stepBound(request): StepBound
//! ```

/// The kind of step a command belongs to,
/// and its bounded waits.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::kinds_of_git_step::{
    ChildClass,
    class_of,
};
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_step_limits_and_errors::StepBound;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::{
    OBJECT_STEP_CEILING,
    PLUMBING_STEP_CEILING,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitRequest,
};
use crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::which_git_steps_run_again_or_end_early::{
    is_side_ref_write,
    may_be_ended,
};
/// A span of time,
/// for the ceilings.
use std::time::Duration;

/// What:
///  How long the request's step is waited for,
/// and what happens then.
/// Why:
///   A step that can be run twice is ended at the ceiling of its class,
/// whatever it shows.
/// A step that cannot is never ended
///  (owner,
/// 2026-11-04:
/// "Never cut a branch write (Recommended)"):
/// on the commit service's landing thread it is waited for,
/// and the clients that wait behind it are told what it is stuck in (`service_busy.rs`);
/// anywhere else the command that started it stops waiting at the bound of the step's class plus the short extra wait,
/// with an error saying the result is not known,
/// and the step is left running.
/// In a unit test the bound of the class can be shortened for the thread that runs the control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stepBound(request): StepBound { return !cannotRunTwice(request) ? endAt(classCeiling) : onLandingThread() ? unbounded : leaveRunning(classCeiling, SHORT_EXTRA_WAIT) }
/// ```
pub(crate) fn step_bound(
    context: &GitContext,
    request: &GitRequest,
) -> StepBound {
    #[cfg(test)]
    let shortened: Option<Duration> = STEP_CEILING_FOR_THIS_THREAD.with(std::cell::Cell::get);
    #[cfg(not(test))]
    let shortened: Option<Duration> = None;
    let class_ceiling: Duration =
        shortened.unwrap_or(match class_of(request.arguments.as_slice()) {
            ChildClass::Plumbing => PLUMBING_STEP_CEILING,
            ChildClass::Object => OBJECT_STEP_CEILING,
        });
    if may_be_ended(request) {
        return StepBound::EndAt(class_ceiling);
    }
    // A write of one of the wrapper's own side refs is never ended, but it is not the branch write the owner's "Never cut a branch write
    //  (Recommended)" is about, and "nothing should ever wait forever or indefinitely" holds for it: even the landing thread stops
    //  waiting at the bound and leaves it running, with the not-known error.
    if is_side_ref_write(request) {
        return leave_running_bound(class_ceiling);
    }
    return not_ended_bound(class_ceiling, context.step_record.on_a_landing());
}

/// The bound of a step that is never ended and never waited for without a bound,
/// on any thread:
/// left running after the class ceiling
///  plus the short extra wait.
fn leave_running_bound(class_ceiling: Duration) -> StepBound {
    #[cfg(test)]
    let extra: Duration = EXTRA_WAIT_FOR_THIS_THREAD
        .with(std::cell::Cell::get)
        .unwrap_or(crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::SHORT_EXTRA_WAIT);
    #[cfg(not(test))]
    let extra: Duration = crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::SHORT_EXTRA_WAIT;
    return StepBound::LeaveRunning {
        after: class_ceiling,
        extra,
    };
}

/// What:
///  The bound of a step that is never ended:
/// unbounded on the landing thread,
/// else left running after the class ceiling plus the short extra wait.
/// Why:
///   Both `step_bound` and `step_bound_checked` give a step this bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// onLandingThread() ? unbounded : leaveRunning(classCeiling, SHORT_EXTRA_WAIT)
/// ```
fn not_ended_bound(
    class_ceiling: Duration,
    on_a_landing: bool,
) -> StepBound {
    if on_a_landing {
        return StepBound::Unbounded;
    }
    return leave_running_bound(class_ceiling);
}

/// The switch a control sets to shorten the wait for a held reference lock,
/// in whole milliseconds.
/// Why:
///  A control of a lock that never goes has to reach the ceiling,
///  and waiting the shipping seven seconds for every such control would add seven seconds to every round;
///  production reads `REFERENCE_LOCK_WAIT`.
#[cfg(feature = "test-only-switches")]
const REFERENCE_LOCK_WAIT_VARIABLE: &str = "CLI_GIT_TEST_ONLY_REFERENCE_LOCK_WAIT_MS";

/// What:
///  How long a landing waits for a reference lock after its branch write was refused,
///  which a control may shorten for its own thread.
/// Why:
///  The shipped wait is unchanged;
///  a control that only needs the refusal answered keeps its test off the clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// referenceLockWait(): REFERENCE_LOCK_WAIT;
/// ```
pub(crate) fn reference_lock_wait() -> Duration {
    // A release build reads no switch and keeps the shipping wait.
    #[cfg(feature = "test-only-switches")]
    if let Some(text) = crate::waits_logs_names_and_checksums_used_everywhere::the_one_read_every_test_only_switch_of_the_program_goes_through::test_only_switches::text(REFERENCE_LOCK_WAIT_VARIABLE)
        && let Ok(milliseconds) = text.parse::<u64>()
        && milliseconds > 0
    {
        return Duration::from_millis(milliseconds);
    }
    #[cfg(test)]
    {
        return REFERENCE_LOCK_WAIT_FOR_THIS_THREAD
            .with(std::cell::Cell::get)
            .unwrap_or(crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::REFERENCE_LOCK_WAIT);
    }
    #[cfg(not(test))]
    {
        return crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::REFERENCE_LOCK_WAIT;
    }
}

#[cfg(test)]
thread_local! {
    /// A shortened ceiling for the steps the current thread starts,
    /// so a control ends a step in a moment.
    pub(crate) static STEP_CEILING_FOR_THIS_THREAD: std::cell::Cell<Option<Duration>> = const { std::cell::Cell::new(None) };
    /// A shortened extra wait for the steps the current thread leaves running.
    pub(crate) static EXTRA_WAIT_FOR_THIS_THREAD: std::cell::Cell<Option<Duration>> = const { std::cell::Cell::new(None) };
    /// A shortened reference lock wait for a control that only needs the refusal answered.
    pub(crate) static REFERENCE_LOCK_WAIT_FOR_THIS_THREAD: std::cell::Cell<Option<Duration>> = const { std::cell::Cell::new(None) };
}
