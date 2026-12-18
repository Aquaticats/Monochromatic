//! What:
//!  A wrapper query of a remote that is tried again when Git's output names a connection lost before any data moved.
//! Why:
//!  A person's push first runs the manual-push probe's dry-run push and its ls-remote confirmation.
//!  On 2026-12-18 a refused connection to `github.com` failed that probe before the person's own push ran,
//!  so the probe's two network queries get the same bounded retries and printed lines as the forwarded command.
//!  A failure the server answered is returned unchanged and never repeated.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // runQueryRetryingLostConnection(git, args): QueryOutput
//! ```

/// The shared reading of a lost connection,
/// its host,
/// its wait and its line.
use crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::a_connection_git_lost_before_data_moved::{
    connection_lost_before_data_moved,
    connection_retry_line,
    host_in_connection_failure,
    wait_after_failed_connection,
};
/// The diagnostic line writer that never waits for a stopped reader.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::diagnostic_lines_off_the_calling_thread::write_line;
/// The query output shape and the failure a query may answer with.
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::bounded_query_run_of_one_command::QueryOutput;
/// The failure type the push coordination uses.
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::one_push_attempt_and_its_failure::SingleFlightError;
/// The real Git and the query runner the probe already uses.
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::{
    PushGit,
    run_query,
};
/// Owned OS strings of the query arguments.
use std::ffi::OsString;
/// The wait between two tries.
use std::time::Duration;

/// What:
///  The host a query's failure names,
///  or `the remote` when its words carry no URL.
/// Why:
///  The retry line must always name a host,
///  even when a signal or another program cut the output before Git printed it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostOfFailure(output: string): string {
///   return hostInConnectionFailure(output) ?? 'the remote';
/// }
/// ```
/// What:
///  The words a retry line uses for a remote whose host Git did not name.
/// Why:
///  The line still names what it could not reach.
fn a_remote_git_named_no_host_for() -> String {
    return String::from("the remote");
}

fn host_of_failure(output: &str) -> String {
    // What: `unwrap_or_else` takes the read host or builds the fallback only when Git named none.
    // Why:  The line still names the remote it could not reach.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return hostInConnectionFailure(output) ?? 'the remote';
    // ```
    return host_in_connection_failure(output).unwrap_or_else(a_remote_git_named_no_host_for);
}

/// What:
///  Run one remote query,
///  trying it again with the shared waits while Git reports a lost connection.
/// Why:
///  A refused connection is safe to repeat for the dry-run push and its ls-remote confirmation,
///  and a server's refusal is returned at once so its words stay the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runQueryRetryingLostConnection(git: PushGit, args: OsString[]): QueryOutput {
///   let failedTry = 1;
///   for (;;) {
///     const output = runQuery(git, args);
///     if (output.code === 0) return output;
///     const said = decode(output.stderr);
///     if (!connectionLostBeforeDataMoved(said)) return output;
///     const wait = waitAfterFailedConnection(failedTry);
///     if (wait === undefined) return output;
///     writeLine(connectionRetryLine(hostOfFailure(said), failedTry, wait));
///     sleep(wait);
///     failedTry += 1;
///   }
/// }
/// ```
pub(crate) fn run_query_retrying_a_lost_connection(
    git: &PushGit,
    arguments: &[OsString],
) -> Result<QueryOutput, SingleFlightError> {
    // What: `failed_try` counts the try that just ran, starting at the first.
    // Why:  The shared schedule and the printed line number tries from one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let failedTry = 1;
    // ```
    let mut failed_try: u32 = 1;
    loop {
        // What: `output` is the bounded query's captured status and streams.
        // Why:  A query that cannot run is the caller's failure, not a lost connection to retry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const output = runQuery(git, arguments);
        // ```
        let output: QueryOutput = run_query(git, arguments)?;
        if output.code == Some(0) {
            return Ok(output);
        }
        // What: `from_utf8_lossy` borrows the error text and replaces bytes that are not valid UTF-8.
        // Why:  Git's connection words are ASCII, and one stray byte must not hide them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const said = new TextDecoder().decode(output.stderr);
        // ```
        let said: std::borrow::Cow<'_, str> = String::from_utf8_lossy(output.stderr.as_slice());
        if !connection_lost_before_data_moved(said.as_ref()) {
            return Ok(output);
        }
        // What: `Some(wait)` is the pause before the next try and `None` ends the retry with Git's output.
        // Why:  The bound caps how many connections the wrapper charges to the remote.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const wait = waitAfterFailedConnection(failedTry);
        // if (wait === undefined) return output;
        // ```
        let Some(wait): Option<Duration> = wait_after_failed_connection(failed_try) else {
            return Ok(output);
        };
        // What: `write_line` prints one line naming the host, the try and the wait before sleeping.
        // Why:  A person watching the push sees the probe is still trying.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // writeLine(connectionRetryLine(hostOfFailure(said), failedTry, wait));
        // ```
        write_line(
            connection_retry_line(host_of_failure(said.as_ref()).as_str(), failed_try, wait)
                .as_str(),
        );
        // What: `sleep` holds the wrapper's own thread until the next try.
        // Why:  This query runs synchronously, before the person's push starts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await new Promise((resolve) => setTimeout(resolve, wait));
        // ```
        std::thread::sleep(wait);
        // What: One more failed try has been spent.
        // Why:  The next line reports the next try number and the next pause.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // failedTry += 1;
        // ```
        failed_try = failed_try.saturating_add(1);
    }
}

/// The controls of this retry against a loopback smart-HTTP remote.
#[cfg(test)]
#[path = "query_retried_after_a_lost_connection_tests.rs"]
mod tests;
