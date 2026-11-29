//! What:
//!  The top level's loop:
//!  run what a step hands up,
//!  answer that step with its status,
//!  and keep a stack for a handed-up command that stops and hands one up itself.
//! Why:
//!  The wrapper never starts itself,
//!  and two parts of the program used to plan and run another invocation inside their own frame:
//!  the push of an integrated race,
//!  and the finish of a stopped operation.
//!  Both answer with the command they need run,
//!  and this loop is the one place that runs a command,
//!  so no file outside this folder plans or runs an invocation
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  "Run this next").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const waiting: Pending[] = [];
//! let pending = first.handed, answered = undefined;
//! while (true) {
//!   const answer = ask(pending, answered, driving);
//!   if ('done' in answer) { if (!waiting.length) return answer.done; pending = waiting.pop(); answered = answer.done; continue; }
//!   waiting.push(answer.resume);
//!   const ran = runTheCommand(answer.command, answer.how);
//!   if ('done' in ran) { pending = waiting.pop(); answered = ran.done; } else { pending = ran.handed; answered = undefined; }
//! }
//! ```

/// The command a step hands the top level to run next.
use crate::a_command_to_run_next::NextCommand;
/// Where the command it runs starts.
use crate::start_directory::StartDirectory;
/// Running one invocation,
/// and what it answers with.
use crate::what_the_top_level_does_next::running_an_invocation::run_an_invocation;
use crate::what_the_top_level_does_next::what_a_step_answers::{
    Answer,
    Driving,
    Ending,
    HowItRuns,
    Pending,
    ask,
};

/// What:
///  Run one command a step handed up,
///  with this process's own start directory,
///  exactly as a command the person typed is run.
/// Why:
///   A nested invocation inherits the directory this process was started in
///  (which `run_nested_process` read the same way),
///  and a step names no directory of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runWhatAStepHandedUp(command, how): Ending { return runAnInvocation(command.arguments, command.environment, startDirectoryOfTheProcess(), how); }
/// ```
fn run_what_a_step_handed_up(
    command: &NextCommand,
    how: HowItRuns,
) -> Ending {
    let start: StartDirectory = StartDirectory::read_from_the_process();
    return run_an_invocation(
        command.arguments.as_slice(),
        command.environment.as_slice(),
        &start,
        how,
    );
}

/// What:
///  Drive one step, and everything it hands up, to its end,
///  and answer the status the outermost invocation ends with.
/// Why:
///   A step answers `Done` when it is over,
///  and then the step that handed a command up reads that status;
///  a command that stops and hands one up itself is run on the stack above the one that asked for it,
///  so the order of commands is the order the parts asked for them in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function drive(first: Ending): number
/// ```
pub(crate) fn drive(first: Ending) -> i32 {
    let mut driving: Driving = Driving::nothing();
    // The steps that handed a command up and wait for its status, outermost first.
    let mut waiting: Vec<Box<Pending>> = Vec::new();
    let (mut pending, mut answered): (Option<Pending>, Option<i32>) = match first {
        Ending::Done(code) => return code,
        Ending::Handed(step) => (Some(step), None),
    };
    loop {
        // What: `held` is the step the loop asks, which is set on every path below.
        // Why:  A loop that lost it would ask a step that was never handed to it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const held = pending; pending = undefined;
        // ```
        let Some(held) = pending.take() else {
            std::unreachable!("the loop asks a step it was handed");
        };
        if let Some(code) = answered.take() {
            driving.answered_with(code);
        }
        match ask(held, &mut driving) {
            Answer::Done(code) => match waiting.pop() {
                // A step answered, so the step below it reads that status.
                Some(below) => {
                    pending = Some(*below);
                    answered = Some(code);
                }
                // The outermost step answered, and that is the invocation's status.
                None => return code,
            },
            Answer::RunThis {
                command,
                resume,
                how,
            } => {
                waiting.push(resume);
                match run_what_a_step_handed_up(&command, how) {
                    // The command ended, so the step that handed it up reads its status.
                    Ending::Done(code) => {
                        let Some(below) = waiting.pop() else {
                            std::unreachable!(
                                "the step that handed a command up waits for its status"
                            );
                        };
                        pending = Some(*below);
                        answered = Some(code);
                    }
                    // The command stopped and handed one up itself, which the loop runs first.
                    Ending::Handed(inner) => {
                        pending = Some(inner);
                        answered = None;
                    }
                }
            }
        }
    }
}

/// What:
///  Run the program for one invocation:
///  run it,
///  then drive every step it handed its work to.
/// Why:
///   This is the one entry the executable calls,
///  and every command a part of the program hands up is run from here,
///  so no part of the program plans or runs an invocation of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runTheProgram(args, env, start): number { return drive(runAnInvocation(args, env, start, 'as the person typed')); }
/// ```
pub fn run_the_program(
    arguments: &[std::ffi::OsString],
    environment: &[(std::ffi::OsString, std::ffi::OsString)],
    start: &StartDirectory,
) -> i32 {
    return drive(run_an_invocation(
        arguments,
        environment,
        start,
        HowItRuns::AsThePersonTyped,
    ));
}
