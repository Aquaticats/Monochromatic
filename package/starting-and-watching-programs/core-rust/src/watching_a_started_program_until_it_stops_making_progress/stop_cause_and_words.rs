//! What:
//!  The causes of a stop the wrapper gives a run,
//!  the report of one,
//!  which quiet window ended it,
//!  and the line a stalled push prints.
//! Why:
//!  `bounded_push.rs` runs the push and stops it,
//!  and this file holds what a stop means and says,
//!  so the runner stays inside the package's length limit
//!  (`rust/max-lines`).
//!  A stop names the window that fired because only one of the two is a setting:
//!  the stall window is `CLI_GIT_PUSH_DEADLINE_SECONDS`,
//!  and the connected window is fixed for every run,
//!  so a stop by the connected window must not offer that variable as its remedy.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // stop-cause-and-words.ts: StopCause, StopReport, StopWindow, stalledReason, PUSH_QUEUED_LINE
//! ```

/// Time spans.
use std::time::Duration;

/// What a person is told when a push is ended for showing no progress:
/// the owner's answer of 2026-11-03,
/// "Bound it,
/// keep retrying
///  (Recommended)",
/// is that the service's retry plan keeps the push and tries it again,
/// and the line says so.
pub const PUSH_QUEUED_LINE: &str =
    "The push is queued: the commit service keeps it in its retry plan and tries it again.";

/// What a person is told about the remote when a push was stopped:
/// that the wrapper does not know,
/// and that the retry is what settles it.
///  A stopped push proves nothing about the remote:
/// the wrapper cannot know which object Git really sent,
/// which of a
///  remote's push URLs went first or which configuration shaped the attempt,
/// so the report says what is known and the retry
///  answers the question,
/// because a push of something the remote already has succeeds.
pub const STOPPED_DELIVERY_IS_NOT_KNOWN: &str =
    "the remote may or may not have taken the push, and only the next push settles which";

/// Exit code recorded for a push that this wrapper stopped,
///  the convention of `timeout(1)`.
pub const STOPPED_EXIT_CODE: i64 = 124;

/// What a stop reports:
/// which quiet window ended the run,
/// the limit that was hit,
/// what the push had moved and how long it had run,
/// and,
/// for a run whose connection carried too little,
/// the bytes it carried and the floor they were judged on.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StopReport {
    /// The window that was hit:
    /// the stall window of a tree with no open connection,
    /// or the connected window of one that holds a connection.
    pub window: StopWindow,
    /// The limit that was hit:
    /// the window the run was stopped by.
    pub limit: Duration,
    /// The bytes the push and everything it started had read and written.
    pub moved: u64,
    /// How long the push had run.
    pub elapsed: Duration,
    /// The bytes the connection carried in the stretch that was judged,
    /// both directions;
    /// what was weighed against the floor.
    pub carried: u64,
    /// The least traffic the connection had to carry in one connected window to count as progress,
    /// and zero for a run whose transport bytes count by themselves.
    pub minimum: u64,
}

/// Which quiet window a stopped run was ended by.
///  The two are told apart in the words of a stop because only one of them is a setting:
/// the stall window is `CLI_GIT_PUSH_DEADLINE_SECONDS`,
/// and the connected window is fixed for every run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StopWindow = 'stall' | 'connected';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StopWindow {
    /// The run showed no sign of work for the stall window with no connection to a remote open.
    Stall,
    /// The run held a connection to the remote open and showed no sign of work for the connected window.
    Connected,
}

/// Why a push or query was stopped.
pub enum StopCause {
    /// The fixed deadline passed.
    Deadline,
    /// The push moved no data for the quiet window its report names.
    Stalled(StopReport),
    /// The output grew past the cap.
    Flood,
    /// The service was stopped,
    /// and its shutdown told every waiter to end its child.
    ServiceStopped,
}

/// What:
///  What a stop says the connection did while it was open:
///  nothing,
///  or too few bytes to count as progress,
///  with the least traffic the wrapper requires.
/// Why:
///   A silent remote and one that only sends keepalive packets look the same in a window that is judged on
///  bytes,
///  and a person reading a stop must be able to tell which they met,
///  and to change the floor that decided it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// carried === 0 ? 'with nothing moving' : `carrying only ${carried} bytes, less than the ${minimum} bytes ...`
/// ```
pub(crate) fn traffic_clause(report: &StopReport) -> String {
    if report.carried == 0 {
        return String::from("with nothing moving");
    }
    let seconds: u64 = report.limit.as_secs().max(1);
    return format!(
        "carrying only {} bytes in that time, fewer than the {} bytes the wrapper requires in it (about {} bytes per second, where \
         it saw about {}), and a server's own keepalive packets are that kind of traffic",
        report.carried,
        report.minimum,
        report.minimum / seconds,
        report.carried / seconds
    );
}

/// What:
///  The clause that names the floor a stop by the connected window was judged on,
///  and how a slower line is allowed.
/// Why:
///   The floor is a setting and the window is not,
/// so a person on a line slower than the floor is told which of the two to change.
///  A connection that carried nothing is not that case:
///  no line speed is what stopped it,
///  no smaller number lets a server that sent nothing through,
///  and offering the setting would remove the only bound there is
///  (`package/git-policy/cli/SPEC.md`,
///  "A connection that carried nothing keeps the older wording,
///  which is the true one there:
/// nothing moved").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// report.minimum === 0 || report.carried === 0 ? '' : `set ${minimumRateVariable} to a smaller number ...`
/// ```
pub(crate) fn floor_clause(
    report: &StopReport,
    minimum_rate_variable: &str,
) -> String {
    if report.minimum == 0 || report.carried == 0 {
        return String::new();
    }
    return format!(
        " Hint: {minimum_rate_variable} sets the least traffic a connection must carry in one window of {} seconds to count \
         as progress, and a smaller number lets a line slower than this one through.",
        report.limit.as_secs()
    );
}

/// What:
///  The words a stopped push is told in,
/// as the program that starts the push states them:
/// what was run,
/// the server it named,
/// how a person allows it longer,
/// the names of the two settings a stop may point at,
/// and the word its line begins with.
/// Why:
///   The words of a stop are this file's job and the names in them are the program's:
/// the variable that sets the stall window,
/// the variable that sets the least traffic a window must carry,
/// and the advice that changes the window are the program's own,
/// so the watcher that stops a run reads them from the caller and names no setting itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PushStopWords = { label: string; named?: string; advice: string; stallVariable: string; minimumRateVariable: string; messagePrefix: string };
/// ```
pub(crate) struct PushStopWords<'a> {
    /// What was run,
    /// as the notice of the wait names it.
    pub(crate) label: &'a str,
    /// The server the run named,
    /// or nothing when its destination said nothing about one.
    pub(crate) named: Option<&'a str>,
    /// How a person allows the push longer,
    /// in the words of the program that runs it.
    pub(crate) advice: &'a str,
    /// The name of the variable that sets the stall window.
    pub(crate) stall_variable: &'a str,
    /// The name of the variable that sets the least traffic a window must carry.
    pub(crate) minimum_rate_variable: &'a str,
    /// What the line begins with,
    /// the colon and space that follow it included,
    /// which is the program's own word for itself.
    /// Why the caller gives it:
    ///  a library that names the program in its own sentences cannot be lifted beside another program,
    ///  so the program says what its lines are called and this file only builds them.
    pub(crate) message_prefix: &'a str,
}

/// What:
///  The line that ends a run the clock stopped as stalled,
/// in the words of the window that was hit,
/// naming the run and the server it waited for when the run knew it.
/// Why:
///  A person reading a stop must be able to change the cause it names.
/// The stall window is
///  `CLI_GIT_PUSH_DEADLINE_SECONDS`,
/// and the connected window is fixed for every run,
/// so advice to set the variable after a connected stop
///  would name a limit that setting cannot move.
///  A connected stop also says what the connection carried,
///  because a remote that trickles a byte now and then
///  reaches it as a silent one does,
///  and only the floor is a setting there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${label} held its connection to ${server ? `the server \`${server}\`` : 'the remote'} open ... fixed at ${limit} seconds`
/// ```
pub(crate) fn stalled_reason(
    words: &PushStopWords<'_>,
    report: &StopReport,
) -> String {
    let label: &str = words.label;
    // What the line calls the other end: the server the run named, or the remote a destination says nothing about.
    let other_end: String = match words.named {
        Some(host) => format!("the server `{host}`"),
        None => String::from("the remote"),
    };
    return match report.window {
        StopWindow::Stall => format!(
            "{}: {label} made no progress for {} seconds and was stopped (limit=stall, bytes_moved={}, \
             elapsed_seconds={}); {}. {PUSH_QUEUED_LINE} {STOPPED_DELIVERY_IS_NOT_KNOWN}. Hint: if you were pushing over a slow or \
             offline connection, your commit is already saved; push again when the connection works.",
            words.message_prefix,
            report.limit.as_secs(),
            report.moved,
            report.elapsed.as_secs(),
            words.advice
        ),
        StopWindow::Connected => format!(
            "{}: {label} held its connection to {other_end} open for {} seconds {} and was stopped \
             (limit=connected, carried_bytes={}, minimum_bytes_per_window={}, elapsed_seconds={}); {} does not change this window, \
             which is fixed at {} seconds.{} {PUSH_QUEUED_LINE} {STOPPED_DELIVERY_IS_NOT_KNOWN}. Hint: a remote that keeps the \
             connection open for longer than this stops every attempt, and the retry settles whether the push landed; your commit is \
             already saved.",
            words.message_prefix,
            report.limit.as_secs(),
            traffic_clause(report),
            report.carried,
            report.minimum,
            report.elapsed.as_secs(),
            words.stall_variable,
            report.limit.as_secs(),
            floor_clause(report, words.minimum_rate_variable)
        ),
    };
}
