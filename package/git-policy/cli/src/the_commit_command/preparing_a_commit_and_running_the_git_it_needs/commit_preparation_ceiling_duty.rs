//! What:
//!  The duty one native commit hands the wait that owns its step:
//!  the spot the step's number is published into,
//!  and its ceiling with everything that wait is told about the step.
//! Why:
//!   A ceiling has two enforcers,
//!  the notice's thread and the wait that owns the child,
//!  and the wait owns what it is told:
//!  the two moments that end the step,
//!  one look at the kernel's answer about the step,
//!  the one decision both enforcers read,
//!  the queue the command's lines go through,
//!  and the words of a commit.
//!  All of it is the commit's,
//!  so it is built here from the notice and from the two statics of the commit's own step records,
//!  and no file of the library names any of them.
//!  `rust/max-lines` caps `commit_preparation.rs`,
//!  so the construction sits in a file of its own beside it,
//!  named for what it builds.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const duty = ceilingDutyOf(notice); // { told: notice.stepNumber(), ceiling?: { ceilings, told: { look, stall, lines, linesAboutTheStep } }, afterTheStop: undefined }
//! ```

/// The notice of the commit Git builds in the scratch repository,
/// which the duty's figures and its shared decision are read from.
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::native_commit_waiting_notice::NativeCommitNotice;
/// The two moments that end the step,
/// and everything else the wait that owns it is told.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::child_awaited_until_it_exits_the_stop_or_the_ceiling::{
    Ceilings,
    WhatTheCeilingIsTold,
};
/// The duty itself,
/// as the guard that starts the child hands it to the wait.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::signal_relay_child_published_to_the_handler::CeilingDuty;
/// One ceiling with everything its wait is told,
/// held as a value so a bound never travels without them.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::signal_relay_child_published_to_the_handler::TheCeilingOfAWatchedStep;
/// The span a ceiling is given,
/// which a person sets and a control may plant.
use std::time::Duration;

/// What:
///  `of(notice)` is the duty one native commit hands the wait that owns its step.
/// Why:
///   The wait that owns the child is a file of the library,
///  so its look at the kernel's answer,
///  its one shared decision,
///  its queue and the commit's words all arrive from the program;
///  this function is the one place that builds them,
///  and a commit under no ceiling,
///  which may open an editor,
///  carries nothing a ceiling would need.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function of(notice: NativeCommitNotice): CeilingDuty  // throws nothing
/// ```
pub(crate) fn of(notice: &NativeCommitNotice) -> CeilingDuty<'_> {
    // What: The duty, with the ceiling built only when the notice has one.
    // Why:  A commit that opens an editor runs under no ceiling, and a value built for it would name a bound nobody set.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { told: notice.stepNumber(), ceiling: notice.ceilingThatApplies() ? ceilingOf(notice, c) : undefined };
    // ```
    let mut ceiling = None;
    if let Some(the_ceiling) = notice.ceiling_that_applies() {
        ceiling = Some(ceiling_of(notice, the_ceiling));
    }
    return CeilingDuty {
        told: notice.step_number(),
        ceiling,
        // What: Nothing for the stop to sweep once it has ended the step.
        // Why:  The step commits into the scratch repository against a private copy of the commit index
        //       (`commit_preparation.rs`), so the reference locks a sweep judges belong to the real repository
        //       and no run of this step can have written one. That judgement is the caller's, which is why it is
        //       said here and not by the library's stop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // afterTheStop: undefined
        // ```
        after_the_stop: None,
    };
}

/// What:
///  `ceiling_of(notice, the_ceiling)` is one ceiling of the step,
///  with everything its wait is told.
/// Why:
///   The two bounds and the four things the wait is told belong to one value,
///  so a caller cannot build a bound with no look at the step,
///  and the notice owns three of the four.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ceilingOf(notice: NativeCommitNotice, theCeiling: Duration): TheCeilingOfAWatchedStep {
///   return { ceilings: Ceilings.of(theCeiling, stallCeilingOf(theCeiling)), told: { look: THE_LOOK_AT_THE_STEPS_KERNEL, stall: notice.theStallDecidedOnce(), lines: notice.linesForTheWait(), linesAboutTheStep: THE_LINES_ABOUT_THE_COMMIT_STEP } };
/// }
/// ```
fn ceiling_of(
    notice: &NativeCommitNotice,
    the_ceiling: Duration,
) -> TheCeilingOfAWatchedStep<'_> {
    return TheCeilingOfAWatchedStep {
        // What: The two bounds of this step, both decided here: the ceiling the notice applies, and the bound the
        //       program's own rule turns it into for a step the kernel holds.
        // Why:  The rule that picks a bound belongs to the program
        //       (`native_commit_waiting_notice_watch.rs` asks it for the notice's own ceiling),
        //       so the wait that owns the child takes both figures and asks no rule of its own.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ceilings: Ceilings.of(theCeiling, stallCeilingOf(theCeiling))
        // ```
        ceilings: Ceilings::of(
            the_ceiling,
            crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::stall_ceiling_of(the_ceiling),
        ),
        told: WhatTheCeilingIsTold {
            look: &crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::scratch_step_look_below::THE_LOOK_AT_THE_STEPS_KERNEL,
            stall: notice.the_stall_decided_once(),
            lines: notice.lines_for_the_wait(),
            lines_about_the_step:
                &crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::scratch_step_held_by_the_kernel::THE_LINES_ABOUT_THE_COMMIT_STEP,
        },
    };
}

/// The duty's own controls stay out of the release executable.
#[cfg(test)]
#[path = "commit_preparation_ceiling_duty_tests.rs"]
mod tests;
