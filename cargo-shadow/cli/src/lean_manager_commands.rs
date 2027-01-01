//! What:
//! How `cargo-shadow lean service-install` runs the programs the shared install steps ask for.
//! Why:
//! The steps that never reload the user manager are in `package/installing-a-user-unit/core-rust`,
//! which `podman-shadow lean` uses too and which starts no program itself;
//! here each call runs through this crate's bounded runner,
//! as every program cargo-shadow starts does.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // lean-manager-commands.ts
//! export const runForTheInstall: RunProgram = (program, args, limit) => ...
//! ```

/// Imports the bounded child runner from this crate.
/// What:
/// `output_within` runs one command with a deadline,
/// `Bound` names that deadline and the words of a timeout,
/// and `RunError` is the failure it returns.
/// Why:
/// The user manager and the login manager can both be slow to answer,
/// and a wait must end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { outputWithin, type Bound, type RunError } from 'crate/bounded-run';
/// ```
use crate::bounded_run::{
    Bound,
    RunError,
    output_within,
};
/// Re-exports the bound of one manager question,
/// which the mount rule gives its `zfs` question too.
/// What:
/// `pub(crate) use` passes an imported name on to the rest of this crate.
/// Why:
/// The bound is stated once,
/// in the shared package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { COMMAND_LIMIT } from 'installing-a-user-unit';
/// ```
pub(crate) use monochromatic_installing_a_user_unit::manager_commands::COMMAND_LIMIT;
/// Imports the child-process builder and the output type from the standard library.
/// What:
/// `Command` starts `systemctl` and `loginctl`,
/// and `Output` is what a finished one leaves.
/// Why:
/// Every manager question is one bounded program start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
};
/// Imports a span of time from the standard library.
/// What:
/// `Duration` states the bound of a call.
/// Why:
/// The shared steps say how long each call may take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a number of milliseconds
/// ```
use std::time::Duration;

/// What:
/// `pub(crate) fn run_for_the_install(program: &str, arguments: &[&str], limit: Duration) -> Result<Output, String>`
/// runs one program under a deadline and answers how it ended,
/// or why it could not.
/// Why:
/// The shared install steps take this,
/// and a timeout's words name the command a person can rerun.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runForTheInstall(program: string, args: string[], limitMs: number): Output  // throws
/// ```
pub(crate) fn run_for_the_install(
    program: &str,
    arguments: &[&str],
    limit: Duration,
) -> Result<Output, String> {
    // The bound whose timeout message names the command a person can rerun.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bound = { limit, what: `${program} ${args.join(' ')}`, rerun: 'cargo-shadow lean service-install' };
    // ```
    let bound: Bound = Bound {
        limit,
        what: format!("{program} {}", arguments.join(" ")),
        rerun: String::from("cargo-shadow lean service-install"),
    };
    // Runs the command under that bound and turns a failure into one reason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return outputWithin(new Command(program).args(args), bound); } catch (e) { throw errorText(e); }
    // ```
    return match output_within(Command::new(program).args(arguments), None, &bound) {
        Ok(output) => Ok(output),
        Err(RunError::TimedOut {
            what,
            limit: waited,
            ..
        }) => Err(format!(
            "{what} did not answer within {} s",
            waited.as_secs()
        )),
        Err(other) => Err(other.to_string()),
    };
}
