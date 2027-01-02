//! What:
//!  The words that tell a person how to change the push deadline,
//! for the program that is running the push.
//! Why:
//!  A push in a terminal reads `CLI_GIT_PUSH_DEADLINE_SECONDS` from that terminal's environment,
//! but the resident commit
//!  service pushes after the commit command returned and reads it from the environment of the command that started it
//!  (`child_environment.rs`),
//! so a variable set in another terminal never reaches it.
//! In the service the advice names the variable for the command that starts the service,
//!  and the wrapper's own `service stop` first,
//!  so the next command starts a service that reads the new value.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const advice = inService ? 'end the service with `git monochromatic-git-policy-cli service stop`, set VARIABLE for the command that starts it, and the next commit starts a service with it' : 'set VARIABLE';
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_messages_what_a_failure_gives_a_person::STOP_THE_SERVICE_COMMAND;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::how_long_a_push_may_show_nothing::PUSH_DEADLINE_VARIABLE;
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};

/// The stall window the service advice gives as its example,
/// in seconds.
pub const EXAMPLE_SECONDS: u32 = 120;

/// Whether this process is the resident commit service,
/// which says so once at its start.
static IN_SERVICE: AtomicBool = AtomicBool::new(false);

/// Says that this process is the resident commit service,
/// so that the advice it prints is the service's.
pub fn mark_service_process() {
    IN_SERVICE.store(true, Ordering::SeqCst);
}

/// Whether this process is the resident commit service.
fn runs_in_service() -> bool {
    return IN_SERVICE.load(Ordering::SeqCst);
}

/// What:
///  The stream a notice goes to:
///  this process's standard error when a person typed the command,
///  and a writer to the same descriptor that never waits when this process is the commit service.
/// Why:
///  In the service standard error is the journal,
/// a pipe or a FIFO,
/// and a reader that stops draining would hold the work that says its line;
/// in a command a person typed the line is said as it always was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noticesWriter = () => inService() ? nonBlockingStderr() : process.stderr;
/// ```
pub(crate) fn notices_writer() -> Box<dyn std::io::Write + Send> {
    // What:     The service's writer writes only when the stream shows room, and a typed command's writes as before.
    // Why:      A notice must not hold the work that says it for a reader that stopped draining the service's log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (inService()) return nonBlockingStderr();
    // return process.stderr;
    // ```
    if runs_in_service() {
        return Box::new(crate::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_stream_writer::StreamWriter::stderr());
    }
    return Box::new(std::io::stderr());
}

/// What:
///  The clause that says how to allow a push more time,
/// for the given program.
/// Why:
///   It reads after a semicolon or a comma in the messages of a stopped push.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// extendClause(inService)
/// ```
pub fn extend_clause_for(service: bool) -> String {
    if service {
        return format!(
            "run `{STOP_THE_SERVICE_COMMAND}` and then set `{PUSH_DEADLINE_VARIABLE}={EXAMPLE_SECONDS}` for the command that starts the service, so the next command starts a service with it (a variable set in a terminal after that command never reaches the commit service)",
        );
    }
    return format!("set {PUSH_DEADLINE_VARIABLE} to allow longer");
}

/// What:
///  The clause that says what sets the push limit,
/// for the given program.
/// Why:
///   The messages of a push that was not started or was stopped name the setting,
/// and the setting is reached differently in the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// limitClause(inService)
/// ```
pub fn limit_clause_for(service: bool) -> String {
    if service {
        return extend_clause_for(true);
    }
    return format!("{PUSH_DEADLINE_VARIABLE} sets the limit");
}

/// The clause for allowing a push longer,
/// in the program that is running.
pub fn extend_clause() -> String {
    return extend_clause_for(runs_in_service());
}

/// The clause for what sets the push limit,
/// in the program that is running.
pub fn limit_clause() -> String {
    return limit_clause_for(runs_in_service());
}

/// Advice controls stay out of the release executable.
#[cfg(test)]
#[path = "push_deadline_advice_tests.rs"]
mod tests;
