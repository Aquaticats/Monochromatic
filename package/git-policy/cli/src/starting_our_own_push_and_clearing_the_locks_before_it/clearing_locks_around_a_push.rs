//! What:
//!  The wrapper's own fetch and push,
//! run after the reference locks of a killed Git in their repository have been judged
//!  and the provably stale ones removed.
//! Why:
//!  The commit service pushes unattended,
//! and the reconcile fetch runs inside it,
//! so a lock that a killed Git left blocks
//!  them with nobody there to clear it.
//! Clearing before every start also covers every repetition of a push (each repetition
//!  starts through here),
//! and nothing is waited for.
//! A failed attempt carries the notice,
//! so the person who reads the
//!  failure (or the refusal Git prints and still exits 0 on) finds what was removed,
//! what was left,
//! and the command that clears a lock the wrapper will not remove.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = clearStaleRefLocks(rootsOfCommand(command), judge);
//! const attempt = await runBoundedPushOnce(command);
//! if (attempt.exitCode !== 0) attempt.output += outcome.notice();
//! ```
//!
//! The faces a caller starts the wrapper's own fetch and push with stand here too:
//! one that adds the judge of a stale reference lock and one that adds the server a stop names.
//! The bounded run itself stays in `bounded_push.rs`,
//! so this file is the one a caller names for a push and the only one that names the run.

use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn;
use crate::running_the_real_git_program::clearing_leftover_reference_locks::judging_one_reference_lock::Judge;
use crate::running_the_real_git_program::clearing_leftover_reference_locks::clearing_all_stale_reference_locks::clear_stale_ref_locks;
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::bounded_push::run_bounded_push_once_naming;
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::one_push_attempt_and_its_failure::{
    PushAttempt,
    SingleFlightError,
};
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::measuring_progress_of_a_program_and_what_it_started::Patience;
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::git_folder_roots::roots_of_command;
use std::ffi::OsString;
use std::process::Command;
use std::time::Duration;

/// Tag used for diagnostics from this module.
const TAG: &str = "monochromatic-git-policy-cli";

/// What Git prints when another process holds the lock of a reference it updates,
/// also from a push that exits 0.
const REFERENCE_LOCK_REFUSAL: &str = "cannot lock ref";

/// Run `command` as `run_bounded_push_once` does,
/// after the stale reference locks of its repository are cleared by `judge`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runClearingLocks({ command, patience, grace, environment, judge }): Promise<PushAttempt>;
/// ```
pub fn run_clearing_locks(
    command: Command,
    patience: Patience,
    grace: Duration,
    environment: &[(OsString, OsString)],
    judge: &Judge,
) -> Result<PushAttempt, SingleFlightError> {
    return run_clearing_locks_naming(command, patience, grace, environment, judge, None);
}

/// What:
///  The same clearing and run,
/// with the server a stop names when the caller already knows it,
/// as an upload's plan does.
/// Why:
///   The name travels with the run,
///  so the stop of an upload names the LFS server it was connected to and never the push's destination.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ...clearStaleLocks(command); const attempt = await runBoundedPushNamed({ command, server }); }
/// ```
pub fn run_clearing_locks_naming(
    command: Command,
    patience: Patience,
    grace: Duration,
    environment: &[(OsString, OsString)],
    judge: &Judge,
    server: Option<&str>,
) -> Result<PushAttempt, SingleFlightError> {
    let outcome = clear_stale_ref_locks(roots_of_command(&command).as_slice(), judge);
    let notice: String = outcome.notice();
    let mut attempt: PushAttempt =
        run_bounded_push_once_naming(command, patience, grace, environment, server)?;
    // A push that delivered but could not update its tracking reference prints the refusal and exits 0, so the refusal is
    //  looked for as well as the exit status (the service repeats such a push on the same words).
    let failed: bool = attempt.exit_code != 0 || attempt.output.contains(REFERENCE_LOCK_REFUSAL);
    if failed && !notice.is_empty() {
        // The service shows this output, so the notice is not logged a second time.
        attempt.output = if attempt.output.is_empty() {
            notice.trim_end().to_owned()
        } else {
            format!("{}\n{}", attempt.output, notice.trim_end())
        };
    } else if !notice.is_empty() {
        warn(TAG, notice.trim_end());
    }
    return Ok(attempt);
}

/// What:
///  Run a push command to its end or its deadline and capture its interleaved output,
/// after the reference locks that a
///  killed Git left in its repository have been cleared when their holder is proven gone.
/// Why:
///   Every start of the wrapper's own fetch and push,
/// the repetitions of a push included,
/// goes through here,
///  so a caller that knows nothing of locks still gets a push that can take the lock it needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runBoundedPush({ command, patience, grace, environment }): Promise<PushAttempt>;
/// ```
pub fn run_bounded_push(
    command: Command,
    patience: Patience,
    grace: Duration,
    environment: &[(OsString, OsString)],
) -> Result<PushAttempt, SingleFlightError> {
    // The server a stop names is unknown here, so the naming face is given none.
    return run_bounded_push_naming(command, patience, grace, environment, None);
}

/// What:
///  The same run,
/// with the server a stop names when the caller already knows it.
/// Why:
///   An upload's plan knows the LFS server from the configuration,
///  and a stop of the upload must name that server and not the push's destination.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runClearingLocksNamed({ command, patience, grace, environment, server })
/// ```
pub fn run_bounded_push_naming(
    command: Command,
    patience: Patience,
    grace: Duration,
    environment: &[(OsString, OsString)],
    server: Option<&str>,
) -> Result<PushAttempt, SingleFlightError> {
    // The judge of a stale reference lock is read from the repository the command runs in.
    return run_clearing_locks_naming(
        command,
        patience,
        grace,
        environment,
        &Judge::here(),
        server,
    );
}

/// Controls for the clearing before the wrapper's own fetch and push.
#[cfg(test)]
#[path = "clearing_locks_around_a_push_tests.rs"]
mod tests;
