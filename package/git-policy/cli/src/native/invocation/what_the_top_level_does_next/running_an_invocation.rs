//! What:
//!  One invocation the top level runs:
//!  the work a command's start does,
//!  the planning of its action,
//!  and the action itself.
//! Why:
//!  `entry.rs` says what an invocation is;
//!  running one is what the loop does for the command a person typed
//!  and for each command a step hands up,
//!  and the two paths differ only in whether the start's own work runs
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  "Run this next").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function runAnInvocation(args, env, start, how): Ending
//! ```

/// The locks a killed command of this repository left,
/// which are met before this command reaches Git.
use crate::abandoned_locks::meet_the_locks_of_the_working_directory;
/// What the executable must do for one invocation.
use crate::action::Action;
use crate::action::failure;
/// The decision of what one invocation does,
/// and the failure it answers when this process's own facts cannot be read.
use crate::entry::plan_invocation;
/// The facts a planner needs about this process.
use crate::real_git::process_resolution_inputs;
/// The refusal of a command this wrapper is itself running as Git,
/// and what a test-only probe of the runtime asks for.
use crate::runtime_probe;
/// Where the command it runs starts.
use crate::start_directory::StartDirectory;
use crate::started_as_git::refusal_when_started_as_git;
/// What a step answers the loop with,
/// and how a command it handed up is run.
use crate::what_the_top_level_does_next::running_the_action::run_the_action;
use crate::what_the_top_level_does_next::what_a_step_answers::{
    Ending,
    HowItRuns,
};
/// Owned OS strings for Git arguments.
use std::ffi::OsString;

/// What:
///  Run one invocation with the real process facts and answer how it ended,
///  or with the step it handed its work to.
/// Why:
///   This is everything the executable's `main` does for one command,
///  and the same work serves a command a step handed up:
///  the runtime probe answers first,
///  traditional hooks go off before any real Git starts,
///  the locks a killed command left are met,
///  and the action the planner answers is performed.
///  The one difference a command a step handed up makes is that its start's own work does not run twice,
///  which is what `HowItRuns::KeepingTheWrapperAlive` says.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runAnInvocation(args, env, start, how): Ending
/// ```
pub(crate) fn run_an_invocation(
    arguments: &[OsString],
    environment: &[(OsString, OsString)],
    start: &StartDirectory,
    how: HowItRuns,
) -> Ending {
    if how == HowItRuns::AsThePersonTyped {
        // The test-only runtime probe answers before anything else of the wrapper runs (nothing in production sets its
        // variable).
        if runtime_probe::is_requested(environment) {
            return Ending::Done(runtime_probe::run());
        }
        // From here on every real-Git start of this process runs with traditional hooks off.
        crate::hooks_off::activate();
        // What: The locks a killed command of this repository left are met here, before this command reaches Git.
        // Why:  A lock whose holder the wrapper's own record proves gone protects nothing, and waiting a minute for that
        //       process would be a wait the wrapper could have known to skip. Nothing is cleared on a proof that is not
        //       complete, so a lock of a live Git, of an editor, or of another machine keeps the bounded wait and the
        //       report it always had.
        meet_the_locks_of_the_working_directory(environment, start);
    }
    let action: Action = match process_resolution_inputs(environment, start) {
        // A monochromatic-git-policy-cli executable that a wrapper started as Git stops before it plans anything or
        // starts anything.
        Ok(inputs) => {
            match refusal_when_started_as_git(environment, inputs.own_executable.as_path()) {
                Some(refusal) => failure(refusal.as_str()),
                None => plan_invocation(arguments, environment, &inputs),
            }
        }
        Err(error) => failure(
            format!(
                "cannot determine this executable or the current directory, so real Git \
                 cannot be selected safely: {error}"
            )
            .as_str(),
        ),
    };
    return run_the_action(action, how);
}
