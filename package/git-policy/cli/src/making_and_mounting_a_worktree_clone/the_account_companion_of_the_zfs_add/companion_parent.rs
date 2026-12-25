//! What:
//!  The lines the add's preflight calls the companion through:
//!  the account's runtime folder,
//!  the run before the add's first write,
//!  and the one run inside a folder the caller resolved.
//! Why:
//!  The add resolves the folder once and hands it to the check as an input,
//!  so the check reads no environment and every control passes a folder of its own;
//!  the run itself,
//!  its bounded wait and its verdict are
//!  `crate::making_and_mounting_a_worktree_clone::the_account_companion_of_the_zfs_add::companion_parent_run`'s and
//!  `crate::making_and_mounting_a_worktree_clone::the_account_companion_of_the_zfs_add::companion_parent_verdict`'s.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! beforeTheAdd(runtime, quiet) { return runUnderWaiting(runtime, switchFromEnvironment(), sayOnStandardError(quiet)); }
//! ```

/// The verdict a run answers with,
/// and the refusals a person reads.
use super::companion_lines::{
    CompanionVerdict,
    Refusal,
    the_waiting_line,
};
/// The run's own steps,
/// from the scratch directory to the child's ending.
use super::companion_parent_run::run_the_check;
/// The verdict one ended run answers with,
/// which the controls here judge on its own.
#[cfg(test)]
use super::companion_parent_verdict::the_verdict;
/// The runtime folder the caller resolves and the run's directory under it.
use super::companion_scratch::{
    RunDirectory,
    RuntimeFolder,
    make_run_directory,
};
/// The three settings a skip line prints.
use super::companion_settings::{
    self,
    Settings,
};
/// The test-only switch and the fixtures it names.
use super::companion_test_switch::{
    Switch,
    from_environment,
};
/// When a wait that goes on says so,
/// and the interface of who hears it.
use super::companion_wait_until_the_child_ends::{
    HearsThatTheWaitGoesOn,
    Waiting,
};
/// The cadence an add that is still waiting speaks at,
/// which the whole add already uses.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::{
    ADD_STANDING_NOTICE_REPEAT,
    add_standing_notice_after,
};
/// A span of time.
use std::time::Duration;

/// What:
///  The check as the add calls it,
///  with the runtime folder the add resolved:
///  prints every line the run carries and answers whether the managed attach may go ahead.
/// Why:
///  Every line goes out on this one path,
///  so no call site decides what a person reads,
///  and a refusal leaves the route at once,
///  which is what puts the slot on the reflink or ordinary Git route.
pub fn the_managed_attach_may_go_ahead(
    runtime: &RuntimeFolder,
    quiet: bool,
) -> bool {
    let verdict: CompanionVerdict = before_the_add(runtime, quiet);
    verdict.report();
    return verdict.the_managed_attach_goes_ahead();
}

/// What:
///  The account's runtime folder as this process's environment names it,
///  or the line a person reads when it names none.
/// Why:
///  The add route resolves the folder once and hands it to the check as an input,
///  so the check reads no environment and every control passes a folder of its own;
///  the words of a missing folder stay beside the other refusals,
///  where a person's line is written.
pub fn the_accounts_runtime_folder() -> Option<RuntimeFolder> {
    return match RuntimeFolder::from_environment() {
        Ok(folder) => Some(folder),
        Err(refusal) => {
            let refused: CompanionVerdict = CompanionVerdict::Refused {
                refusal: Refusal::Scratch {
                    message: refusal.message,
                },
            };
            refused.report();
            None
        }
    };
}

/// What:
///  Run the companion and answer what the add does with it.
/// Why:
///  The add calls this before its first write,
///  so a refusal leaves no managed object,
///  and a skip lets the managed attach go ahead.
///  `quiet` is the add's own `--quiet`,
///  which silences the line about waiting and not the wait.
pub fn before_the_add(
    runtime: &RuntimeFolder,
    quiet: bool,
) -> CompanionVerdict {
    let switch: Switch = from_environment();
    // What:     `&mut SaysOnStandardError { .. }` makes the value and lends it to the wait, which calls its method.
    // Why:      the line goes to standard error, where the add's other lines go.
    return run_under_waiting(
        runtime,
        switch,
        &mut Waiting {
            first_after: add_standing_notice_after(),
            repeat: ADD_STANDING_NOTICE_REPEAT,
            hears: &mut SaysOnStandardError {
                quiet,
            },
        },
    );
}

/// What:
///  The add's own hearer of a wait that goes on.
/// Why:
///  An add asked for no lines (`--quiet`) waits all the same and says nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SaysOnStandardError implements HearsThatTheWaitGoesOn { constructor(readonly quiet: boolean) {} }
/// ```
struct SaysOnStandardError {
    quiet: bool,
}

impl HearsThatTheWaitGoesOn for SaysOnStandardError {
    fn still_waiting(
        &mut self,
        pid: libc::pid_t,
        waited: Duration,
    ) {
        use std::io::Write as _;
        if self.quiet {
            return;
        }
        // What:     `let _written` keeps the write's result and ignores it.
        // Why:      a line that cannot be printed must not fail the add it describes.
        let _written: std::io::Result<()> =
            writeln!(std::io::stderr(), "{}", the_waiting_line(pid, waited));
    }
}

/// What:
///  One run inside the runtime folder the caller resolved,
///  with the switch and the times of the waiting named rather than read,
///  which is what the controls use so no test changes another's environment.
pub fn run_under_waiting(
    runtime: &RuntimeFolder,
    switch: Switch,
    waiting: &mut Waiting<'_>,
) -> CompanionVerdict {
    if switch == Switch::Disabled {
        return CompanionVerdict::NotRun;
    }
    let settings: Settings = companion_settings::read();
    let run: RunDirectory = match make_run_directory(runtime) {
        Ok(run) => run,
        Err(refusal) => {
            return CompanionVerdict::Refused {
                refusal: Refusal::Scratch {
                    message: refusal.message,
                },
            };
        }
    };
    let verdict: CompanionVerdict = run_the_check(&run, switch, &settings, waiting);
    return verdict;
}

/// What:
///  One run for a control that judges the verdict and not the lines of the waiting.
#[cfg(test)]
pub(super) fn run_under(
    runtime: &RuntimeFolder,
    switch: Switch,
) -> CompanionVerdict {
    return run_under_waiting(
        runtime,
        switch,
        &mut Waiting {
            first_after: ADD_STANDING_NOTICE_REPEAT,
            repeat: ADD_STANDING_NOTICE_REPEAT,
            hears: &mut HearsNothing,
        },
    );
}

/// A hearer that keeps the lines of a control's wait to itself.
#[cfg(test)]
struct HearsNothing;

#[cfg(test)]
impl HearsThatTheWaitGoesOn for HearsNothing {
    fn still_waiting(
        &mut self,
        _pid: libc::pid_t,
        _waited: Duration,
    ) {
    }
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "companion_parent_tests.rs"]
mod tests;

/// The measurement this round's deadline cites,
/// which is no control and runs only when it is asked for.
#[cfg(test)]
#[path = "companion_cost_measurement_tests.rs"]
mod measurement;

/// The measurement of one companion run in a guest,
/// beside this crate's own build and beside an idle one,
/// with the controls that hold the record to its lines.
#[cfg(test)]
#[path = "companion_guest_cost_measurement_tests.rs"]
mod guest_measurement;
