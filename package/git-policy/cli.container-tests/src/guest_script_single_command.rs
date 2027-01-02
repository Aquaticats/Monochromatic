//! What:
//!  The argument words one guest script is started with through `mvm exec`,
//!  and the refusal a nonzero exit earns.
//! Why:
//!  The guest script runs as one argument after the guest's name and `--`,
//!  and a nonzero `mvm exec` status is reported with the log to read.
//!  Captured from `package/git-policy/cli/bin/mvm-guest-script.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { guest } from './mvm-guest-script.ts';
//! ```

/// Import the backend words record whose `mvm` words and guest rules are placed into the exec argument array.
use git_policy_rented_try::guest_script_backend_words::GuestScriptBackendWords;
/// Import the guest driver refusal type a nonzero `mvm exec` status answers.
use git_policy_rented_try::guest_script_refusal::GuestScriptRefusal;

/// The `mvm` subcommand that runs one command inside a named guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXEC_SUBCOMMAND = 'exec';
/// ```
pub const EXEC_SUBCOMMAND: &str = "exec";

/// The `mvm` argument words that run one guest script command line.
///
/// The guest command line itself comes from the command-line helper that is outside this corpus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [...backend.mvmArgumentWords, 'exec', chosen.name, '--', guestCommandLine(...)];
/// ```
pub fn guest_step_argument_words(
    backend: &GuestScriptBackendWords,
    name: &str,
    guest_command_line: &str,
) -> Vec<String> {
    let mut words: Vec<String> = backend.mvm_argument_words.clone();
    words.push(String::from(EXEC_SUBCOMMAND));
    words.push(name.to_owned());
    words.push(String::from("--"));
    words.push(guest_command_line.to_owned());
    return words;
}

/// The refusal `guest` throws when `mvm exec` exited nonzero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (status !== 0) throw new GuestDriverError(`mvm exec exited ${String(status)}; see ${log}`);
/// ```
pub fn guest_command_exit_refusal(
    status: i32,
    log: &str,
) -> GuestScriptRefusal {
    return GuestScriptRefusal::guest_driver(format!("mvm exec exited {status}; see {log}"));
}

/// Accept a zero `mvm exec` status and refuse any other status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (status !== 0) throw new GuestDriverError(`mvm exec exited ${String(status)}; see ${log}`);
/// ```
pub fn guest_exit_status(
    status: i32,
    log: &str,
) -> Result<(), GuestScriptRefusal> {
    if status == 0 {
        return Ok(());
    }
    return Err(guest_command_exit_refusal(status, log));
}

/// Sidecar tests for the single guest script command helpers.
#[cfg(test)]
#[path = "guest_script_single_command_tests.rs"]
mod tests;
