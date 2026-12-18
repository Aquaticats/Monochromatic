//! What:
//!  The words Git and curl print when a remote connection is refused or reset before any data moved,
//!  the host such a failure names,
//!  and the bounded pauses and printed line a retry of it uses.
//! Why:
//!  On 2026-12-18 pushes to `github.com` failed for several minutes with
//!  `Failed to connect to github.com:443 after N ms: Could not connect to server`,
//!  `Recv failure: Connection reset by peer` and once `Unexpected TLS EOF`,
//!  while GitHub's own status page said all systems were operational.
//!  Git retries only HTTP 429 (`http.maxRetries`,
//!  `man git-config` of Git 2.56.1),
//!  so the wrapper gives such a connection a few more tries,
//!  and the commit service waits seconds rather than the 80 seconds its growing schedule had reached.
//!  A failure the server answered (authentication,
//!  a rejected push,
//!  a missing repository) never counts,
//!  and neither does a transcript whose `remote:` lines carry a server's own words.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // connectionLostBeforeDataMoved(output) => boolean
//! // hostInConnectionFailure(output) => string | undefined
//! // waitAfterFailedConnection(tryNumber) => milliseconds | undefined
//! ```

/// What:
///  `Duration` is a span of time in nanoseconds and seconds,
///  owned by value.
///  Its siblings are `Instant`,
///  a clock reading,
///  and `SystemTime`,
///  a wall-clock time.
/// Why:
///  The retry waits are periods the caller sleeps for,
///  and a `Duration` is what `std::thread::sleep` takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A number of milliseconds.
/// ```
use std::time::Duration;

/// What:
///  The phrases Git's curl prints when the connection itself failed before the server answered.
/// Why:
///  These are the texts the 2026-12-18 capture and a local reset fixture printed;
///  a failure whose words name anything else is not retried here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONNECTION_LOSS_PHRASES = ['Could not connect to server', 'Failed to connect to ', 'Connection reset by peer', 'Connection refused', 'Unexpected TLS EOF'];
/// ```
const CONNECTION_LOSS_PHRASES: &[&str] = &[
    "Could not connect to server",
    "Failed to connect to ",
    "Connection reset by peer",
    "Connection refused",
    "Unexpected TLS EOF",
];

/// What:
///  The phrases that prove the server answered and refused the command itself.
/// Why:
///  Authentication,
///  a rejected push and a missing repository are answers from the server,
///  which a retry cannot mend;
///  none may be mistaken for a lost connection even when a server's message quotes connection words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVER_ANSWERED_PHRASES = ['[remote rejected]', '[rejected]', 'Authentication failed', 'terminal prompts disabled', 'returned error: 4', 'returned error: 5', 'Repository not found', 'does not appear to be a git repository', 'Could not read from remote repository', 'Permission denied (', 'GH006: Protected branch update failed', 'GH009: Git LFS object integrity could not be checked'];
/// ```
const SERVER_ANSWERED_PHRASES: &[&str] = &[
    "[remote rejected]",
    "[rejected]",
    "Authentication failed",
    "terminal prompts disabled",
    "returned error: 4",
    "returned error: 5",
    "Repository not found",
    "does not appear to be a git repository",
    "Could not read from remote repository",
    "Permission denied (",
    "GH006: Protected branch update failed",
    "GH009: Git LFS object integrity could not be checked",
];

/// What:
///  How many tries a person's command or the wrapper's own push query makes when its connection is lost.
/// Why:
///  At 15:05 on 2026-12-18 `github.com` refused 4 of 10 connections tried a second apart
///  (an earlier run lost 1 of 6),
///  so a refusal rate of 0.4 gives all six tries refused a chance of
///  0.4^6,
///  about 0.4 percent;
///  the measured rate is the reason for this bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONNECTION_RETRY_TRIES = 6;
/// ```
pub(crate) const CONNECTION_RETRY_TRIES: u32 = 6;

/// What:
///  The pause after the first lost connection of a retry schedule.
/// Why:
///  The pause is short enough that a connection that clears within seconds succeeds without a long wait,
///  and it grows so a remote that stays unreachable is not asked in a tight loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_CONNECTION_RETRY_WAIT = 1000; // one second
/// ```
const FIRST_CONNECTION_RETRY_WAIT: Duration = Duration::from_secs(1);

/// What:
///  The longest pause one lost connection waits before its next try.
/// Why:
///  A push that keeps losing its connection is tried about every 16 seconds after the first five waits,
///  and the commit service still tries after seconds rather than the 80 seconds its other schedule reached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LONGEST_CONNECTION_RETRY_WAIT = 16000; // sixteen seconds
/// ```
const LONGEST_CONNECTION_RETRY_WAIT: Duration = Duration::from_secs(16);

/// What:
///  The prefix of the line a retried command prints:
///  `monochromatic-git-policy-cli`.
/// Why:
///  The line is the wrapper's own,
///  and the program's name has one definition.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MESSAGE_PREFIX } from '../waits_logs_names_and_checksums_used_everywhere/every_name_this_program_answers_to_and_keeps_on_disk/wrapper_names_old_and_new.ts';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::MESSAGE_PREFIX;

/// What:
///  Whether one output line says the server itself answered,
///  rather than only a connection's failure.
/// Why:
///  A server's own `remote:` line can quote the words of a connection failure inside a refusal,
///  and that refusal is not something a retry can mend.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function saysTheServerAnswered(output: string): boolean {
///   if (output.split('\n').some((line) => line.trimStart().startsWith('remote:'))) return true;
///   return SERVER_ANSWERED_PHRASES.some((phrase) => output.includes(phrase));
/// }
/// ```
fn says_the_server_answered(output: &str) -> bool {
    // What: `lines()` walks the output one line at a time, borrowing each slice.
    // Why:  A `remote:` line is the server's own message, whatever words it quotes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of output.split('\n')) if (line.trimStart().startsWith('remote:')) return true;
    // ```
    for line in output.lines() {
        // What: `trim_start` borrows the line without its leading white space.
        // Why:  Git indents some of the server's lines by a space.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const trimmed = line.trimStart();
        // ```
        let trimmed: &str = line.trim_start();
        if trimmed.starts_with("remote:") {
            return true;
        }
    }
    for phrase in SERVER_ANSWERED_PHRASES {
        if output.contains(phrase) {
            return true;
        }
    }
    return false;
}

/// What:
///  Whether Git's output names a connection refused or reset before any data moved.
/// Why:
///  The wrapper retries only this kind of failure,
///  and never one the server answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function connectionLostBeforeDataMoved(output: string): boolean {
///   if (saysTheServerAnswered(output)) return false;
///   return CONNECTION_LOSS_PHRASES.some((phrase) => output.includes(phrase));
/// }
/// ```
pub(crate) fn connection_lost_before_data_moved(output: &str) -> bool {
    if says_the_server_answered(output) {
        return false;
    }
    for phrase in CONNECTION_LOSS_PHRASES {
        if output.contains(phrase) {
            return true;
        }
    }
    return false;
}

/// What:
///  The host part of a URL,
///  without any user information and without its port.
/// Why:
///  A retry line names the host,
///  and a URL's password must never reach a line a person reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostOfUrl(url: string): string | undefined {
///   const scheme = url.indexOf('://');
///   if (scheme < 0) return undefined;
///   let authority = url.slice(scheme + 3).split('/')[0];
///   const at = authority.lastIndexOf('@');
///   if (at >= 0) authority = authority.slice(at + 1);
///   if (authority.startsWith('[')) {
///     const close = authority.indexOf(']');
///     return close > 1 ? authority.slice(1, close) : undefined;
///   }
///   const host = authority.split(':')[0];
///   return host === '' ? undefined : host;
/// }
/// ```
fn host_of_url(url: &str) -> Option<String> {
    // What: `split_once("://")` answers the scheme and what follows it, or nothing when the URL has no scheme.
    // Why:  Only an HTTP(S) URL names an authority whose host the line may print.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts = url.split('://');
    // if (parts.length < 2) return undefined;
    // ```
    let (_scheme, after_the_scheme) = url.split_once("://")?;
    // What: `next` takes the first authority segment before any slash.
    // Why:  The host ends where the URL's path begins.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let authority = afterTheScheme.split('/')[0];
    // ```
    let mut authority: &str = after_the_scheme.split('/').next().unwrap_or("");
    // What: `rsplit_once('@')` answers the last user separator and the host after it.
    // Why:  A password in the URL's user information must not be read as the host.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = authority.lastIndexOf('@');
    // if (at >= 0) authority = authority.slice(at + 1);
    // ```
    if let Some((_user, after_the_user)) = authority.rsplit_once('@') {
        authority = after_the_user;
    }
    // What: `strip_prefix('[')` recognises a bracketed IPv6 address.
    // Why:  Its colons name the address and not a port.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (authority.startsWith('[')) {
    //   const close = authority.indexOf(']');
    //   return close > 1 ? authority.slice(1, close) : undefined;
    // }
    // ```
    if let Some(inside) = authority.strip_prefix('[') {
        let close = inside.find(']')?;
        let address: &str = inside.get(..close).unwrap_or("");
        if address.is_empty() {
            return None;
        }
        // What: `to_owned` copies the host into text the caller owns; the sibling `&str` borrows the input.
        // Why:  The answer outlives the output string in some callers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return address;
        // ```
        return Some(address.to_owned());
    }
    // What: `next` takes the host before any optional port.
    // Why:  The line names the host and not the port Git chose.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const host = authority.split(':')[0];
    // ```
    let host: &str = authority.split(':').next().unwrap_or("");
    if host.is_empty() {
        return None;
    }
    // What: `to_owned` returns an owned `String` for the same reason as the bracketed branch.
    // Why:  The caller may keep the host after the output is dropped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return host;
    // ```
    return Some(host.to_owned());
}

/// What:
///  The host a connection failure's `unable to access '<url>'` line names,
///  or nothing when no line gives one.
/// Why:
///  The retry line names the host,
///  and the URL Git prints on that line is the one it actually tried.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostInConnectionFailure(output: string): string | undefined {
///   for (const line of output.split('\n')) {
///     const marker = "unable to access '";
///     const at = line.indexOf(marker);
///     if (at < 0) continue;
///     const rest = line.slice(at + marker.length);
///     const end = rest.indexOf("'");
///     const url = end < 0 ? rest : rest.slice(0, end);
///     const host = hostOfUrl(url);
///     if (host) return host;
///   }
///   return undefined;
/// }
/// ```
pub(crate) fn host_in_connection_failure(output: &str) -> Option<String> {
    /// What:
    ///  The words Git prints before the URL of the remote it could not reach.
    /// Why:
    ///  The URL after this marker is the one whose host the retry line names.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const REMOTE_URL_MARKER = "unable to access '";
    /// ```
    const REMOTE_URL_MARKER: &str = "unable to access '";
    for line in output.lines() {
        let Some((_before, after_the_marker)) = line.split_once(REMOTE_URL_MARKER) else {
            continue;
        };
        // What: `split_once('\'')` answers the URL before its closing quote.
        // Why:  Git quotes the whole URL so no later word of the line becomes part of the host.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const url = afterTheMarker.split("'")[0];
        // ```
        let url: &str = match after_the_marker.split_once('\'') {
            Some((url, _after)) => url,
            None => after_the_marker,
        };
        let host: Option<String> = host_of_url(url);
        if host.is_some() {
            return host;
        }
    }
    return None;
}

/// What:
///  The pause after the given failed try of a lost connection:
///  one second,
///  then doubling to sixteen.
/// Why:
///  The same schedule serves the person's command and the commit service's push retry,
///  so neither waits a long growing pause while the connection is only briefly lost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function connectionRetryWait(attempt: number): number {
///   const doublings = Math.min(Math.max(attempt - 1, 0), 30);
///   return Math.min(1000 * 2 ** doublings, 16000);
/// }
/// ```
pub(crate) fn connection_retry_wait(attempt: u32) -> Duration {
    // What: `saturating_sub` keeps the zero attempt at the first pause.
    // Why:  A caller numbering tries from zero adds one before calling, and one numbering from one passes one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const doublings = Math.min(Math.max(attempt - 1, 0), 30);
    // ```
    let doublings: u32 = attempt.saturating_sub(1).min(30);
    // What: `1_u64 << doublings` is two to the doublings power, and the multiplication cannot overflow.
    // Why:  The doubling is a power of two and the wait is capped before it is handed out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seconds = Math.min(FIRST_CONNECTION_RETRY_WAIT.as_secs() * 2 ** doublings, LONGEST_CONNECTION_RETRY_WAIT.as_secs());
    // ```
    let seconds: u64 = FIRST_CONNECTION_RETRY_WAIT
        .as_secs()
        .saturating_mul(1_u64 << doublings)
        .min(LONGEST_CONNECTION_RETRY_WAIT.as_secs());
    // What: `Duration::from_secs` wraps the whole seconds into the type the sleep takes.
    // Why:  The schedule's pauses are whole seconds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return seconds * 1000;
    // ```
    return Duration::from_secs(seconds);
}

/// What:
///  The pause before the next try after `failed_try`,
///  or nothing when `CONNECTION_RETRY_TRIES` is spent.
/// Why:
///  One function bounds a person's command and its wrapper queries alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitAfterFailedConnection(failedTry: number): number | undefined {
///   return failedTry >= CONNECTION_RETRY_TRIES ? undefined : connectionRetryWait(failedTry);
/// }
/// ```
pub(crate) fn wait_after_failed_connection(failed_try: u32) -> Option<Duration> {
    if failed_try >= CONNECTION_RETRY_TRIES {
        return None;
    }
    // What: `Some(...)` wraps the pause in the present variant of `Option`.
    // Why:  Nothing means the bound is spent and the caller must show Git's own failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return connectionRetryWait(failedTry);
    // ```
    return Some(connection_retry_wait(failed_try));
}

/// What:
///  One complete line saying which host failed on which try and how long the next try waits.
/// Why:
///  Every retry prints this line so a person sees the command is still trying and why it waited.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function connectionRetryLine(host: string, failedTry: number, wait: Duration): string {
///   return `${MESSAGE_PREFIX.current}: the connection to ${host} failed before any data moved (try ${failedTry} of ${CONNECTION_RETRY_TRIES}); trying again in ${wait.as_secs()} second${wait.as_secs() === 1 ? '' : 's'}\\n`;
/// }
/// ```
pub(crate) fn connection_retry_line(
    host: &str,
    failed_try: u32,
    wait: Duration,
) -> String {
    // What: `as_secs` reads the whole seconds the wait prints.
    // Why:  The schedule's waits are whole seconds and the line names them in seconds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seconds = wait.as_secs();
    // ```
    let seconds: u64 = wait.as_secs();
    // What: `unit` is `second` for one second and `seconds` otherwise.
    // Why:  The line is plain English a person reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unit = seconds === 1 ? 'second' : 'seconds';
    // ```
    let unit: &str = if seconds == 1 { "second" } else { "seconds" };
    // What: `format!` builds the whole line, prefix, host, try, bound and wait.
    // Why:  One line holds every fact a reader needs to know the next try is coming.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${MESSAGE_PREFIX.current}: ...`;
    // ```
    return format!(
        "{}: the connection to {host} failed before any data moved (try {failed_try} of {CONNECTION_RETRY_TRIES}); trying again in {seconds} {unit}\n",
        MESSAGE_PREFIX.current
    );
}

/// The controls of the words,
/// host and schedule this file answers.
#[cfg(test)]
#[path = "a_connection_git_lost_before_data_moved_tests.rs"]
mod tests;
