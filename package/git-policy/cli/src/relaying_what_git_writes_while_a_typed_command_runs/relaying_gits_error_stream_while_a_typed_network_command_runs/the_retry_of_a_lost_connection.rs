//! What:
//!  The line and the wait between two tries of a typed network command whose HTTP(S) connection was refused or reset.
//! Why:
//!  Git retries only HTTP 429,
//!  so a connection that fails for a few minutes ends a fetch,
//!  pull,
//!  ls-remote,
//!  clone,
//!  remote update or push the wrapper could have repeated.
//!  The wrapper prints one line per failed try that names the host,
//!  the try and the wait,
//!  then waits the bounded growing pause before the next try.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // waitAndSayAfterLostConnection(host, failedTry): boolean
//! ```

/// The wait after a lost connection and the line that announces it.
use crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::a_connection_git_lost_before_data_moved::{
    connection_retry_line,
    wait_after_failed_connection,
};
/// The diagnostic line writer that never waits for a stopped reader.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::diagnostic_lines_off_the_calling_thread::write_line;
/// The number of seconds the wait takes.
use std::time::Duration;

/// What:
///  Print the line for a failed try and wait before the next one,
///  or answer false once the bound is spent.
/// Why:
///  The relay calls this after Git's failure ended with a lost connection,
///  and a false answer tells it to end with Git's own last words instead of starting another child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitAndSayAfterLostConnection(host: string, failedTry: number): boolean {
///   const wait = waitAfterFailedConnection(failedTry);
///   if (wait === undefined) return false;
///   writeLine(connectionRetryLine(host, failedTry, wait));
///   sleep(wait);
///   return true;
/// }
/// ```
pub(crate) fn wait_and_say_after_a_lost_connection(
    host: &str,
    failed_try: u32,
) -> bool {
    // What: `Some(wait)` is the pause the bound allows, and `None` means the last try has failed.
    // Why:  The bound belongs to the shared schedule, and no wait is taken after the last try.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wait = waitAfterFailedConnection(failedTry);
    // if (wait === undefined) return false;
    // ```
    let Some(wait): Option<Duration> = wait_after_failed_connection(failed_try) else {
        return false;
    };
    // What: `write_line` hands the complete line to the thread that writes standard error.
    // Why:  The person sees the host, the try and the wait while the command is still trying.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeLine(connectionRetryLine(host, failedTry, wait));
    // ```
    write_line(connection_retry_line(host, failed_try, wait).as_str());
    // What: `std::thread::sleep` pauses this process for the whole wait.
    // Why:  No Git child is running between tries, so the command's own thread is the one that waits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await new Promise((resolve) => setTimeout(resolve, wait));
    // ```
    std::thread::sleep(wait);
    // What: `true` tells the relay another child may start.
    // Why:  The failed try has a next try and the command is not over yet.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return true;
    // ```
    return true;
}
