//! What:
//!  What a child watch is made of below its public face:
//! the terms a watch runs under,
//! the marks the waiting thread sends,
//!  the shared flags,
//! and the stopping of a child and the processes it started.
//! Why:
//!  `child_watch.rs` holds the watch itself and the running of watched steps;
//! these pieces do not use it,
//! so they sit in a
//!  file of their own and `child_watch.rs` re-exports the public ones.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type WatchTerms = { limitMs: number; intervalMs: number; variable: string };
//! function stopProcess(pid: number, locks: LockLedger, incoming: Receiver<Mark>): Promise<void>; // ask, wait the grace, kill, sweep
//! ```

use crate::watching_a_started_program_until_it_stops_making_progress::member_signalled_through_its_pidfd::{
    Delivered,
    kill_members,
    terminate_members,
};
use crate::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::{
    MemberRead,
    TreeMember,
    member_read,
    still_running,
};
use crate::watching_a_started_program_until_it_stops_making_progress::stop_waits_while_a_member_cannot_be_interrupted::escalation_waits;
use crate::watching_a_started_program_until_it_stops_making_progress::child_watch_signalling_only_the_child_that_was_started::RootPin;
use crate::watching_a_started_program_until_it_stops_making_progress::child_watch_signalling_only_the_child_that_was_started::descendants_of_a_root_that_still_runs;
use crate::watching_a_started_program_until_it_stops_making_progress::child_watch_signalling_only_the_child_that_was_started::send_to_the_root;
use crate::watching_a_started_program_until_it_stops_making_progress::child_watch_signalling_only_the_child_that_was_started::the_root_is_still_there;
use crate::watching_a_started_program_until_it_stops_making_progress::measuring_progress_of_a_program_and_what_it_started::{
    Clock,
    Patience,
};
use crate::watching_a_started_program_until_it_stops_making_progress::wait_notice_clock::{
    Cadence,
    Ticker,
};
use std::io::Write;
use std::sync::Arc;
use std::sync::atomic::{
    AtomicBool,
    AtomicU64,
    Ordering,
};
use std::time::{
    Duration,
    Instant,
};
use tokio::sync::mpsc::UnboundedReceiver;

/// How long a stopped child gets to end after the polite stop signal before it is killed,
/// and how long a stop waits after the kill for a member the kernel holds.
///  Citation:
/// partial.
/// The helpers of a stopped push were measured on 2026-11-03 to outlive it for 60 seconds,
/// and a `git-lfs` that
///  never answers for good,
/// and empty tracking-ref locks appeared about 37 seconds after a stop;
/// those justify the kill that
///  follows the grace and the sweep,
/// not five seconds,
/// and no measurement of how long Git takes to remove its own locks on a
///  polite stop exists.
/// An open question for the owner.
pub const STOP_GRACE: Duration = Duration::from_secs(5);

/// The shortest sleep of the watcher,
/// so a due moment that already passed cannot spin it.
pub(crate) const SHORTEST_SLEEP: Duration = Duration::from_millis(1);

/// What:
///  When a watched wait prints and where it stops the child,
///  in terms a program of any kind can build.
/// Why:
///   The watcher is a library's job:
/// it knows what a quiet window and a notice are,
///  and nothing of the classes of step a Git wrapper runs or of the variable that sets one of those class's
///  bounds.
///  So the caller states the quiet window,
/// the notice grace,
/// the quiet window of a connected transfer,
/// the name of the variable that changes the window
/// and the words a notice of a wait begins with,
///  and the production entry of the program builds them from its own kinds of step;
///  a control states short ones and reads the notices from a buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WatchTerms = { limitMs: number; cadence: Cadence; notices: Writable; connectedWindowMs: number; variable: string; messagePrefix: string };
/// ```
pub struct WatchTerms {
    /// The quiet window:
    /// how long one wait may show no sign of work before the child is ended.
    pub limit: Duration,
    /// When the notices of a wait are due.
    pub cadence: Cadence,
    /// Where the notices go.
    pub notices: Box<dyn Write + Send>,
    /// Whether the run that starts this step is the commit service's landing,
    ///  which the step's count of unfinished work needs
    ///  and which the run's own context says
    ///  (`current_step_record.rs`).
    pub on_a_landing: bool,
    /// How long a run whose connection to a remote is open may show no sign of work
    ///  before it is a stall (the caller's own figure).
    pub connected_window: Duration,
    /// The name of the variable that changes the quiet window,
    ///  which the sentence of a stopped wait names (the caller's own figure).
    pub window_variable: &'static str,
    /// What a notice of this wait starts with,
    ///  such as `monochromatic-git-policy-cli`,
    ///  and the colon and space that follow it
    ///  (the caller's own words).
    /// Why the caller gives it:
    ///  a library that names the program in its own sentences cannot stand beside another program,
    ///  so the program says what its notices are called and this file only builds them.
    pub message_prefix: &'static str,
}

/// What:
///  How long a wait runs before its first notice,
/// for the step's own `notice_grace`,
/// a notice `interval`,
/// and a `limit`.
/// Why:
///   The step's grace,
/// shortened so that a short interval still announces a wait quickly,
/// and so that a bound set below the grace still gets a notice before the step is stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Math.min(noticeGrace, interval, limit / 2)
/// ```
pub fn grace_for(
    notice_grace: Duration,
    interval: Duration,
    limit: Duration,
) -> Duration {
    return notice_grace.min(interval).min(limit / 2);
}

/// What:
///  What the waiting thread tells the watcher:
/// a wait began at a moment,
/// or the wait ended.
/// Why:
///   The watcher owns the marks it acts on (when the wait began,
/// when its next notice is due,
/// how many notices went out),
///  so no state is shared and no lock is held:
/// the waiting thread only sends,
/// and the watcher reads at its own pace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Mark = { kind: 'begin'; at: number } | { kind: 'end' };
/// ```
pub(crate) enum Mark {
    /// A wait on the child began at this moment.
    Begin(Instant),
    /// The wait ended.
    End,
}

/// How often a stopped step is looked at while it ends.
pub(crate) const STOP_POLL: Duration = Duration::from_millis(10);

/// The marks of the wait the watcher is watching,
/// kept by the watcher task alone.
pub(crate) struct Marks {
    /// When the current wait began,
    /// or nothing between waits.
    pub(crate) since: Option<Instant>,
    /// When the current wait's next notice is due.
    pub(crate) ticker: Ticker,
    /// How many notices the current wait printed.
    pub(crate) printed: u32,
    /// The clock that reads the signs of work of the child during the current wait;
    /// nothing between waits.
    pub(crate) clock: Option<Clock>,
    /// The child.
    pub(crate) pid: u32,
    /// The quiet window.
    pub(crate) window: Duration,
    /// The quiet window of a run whose connection to a remote is open.
    pub(crate) connected_window: Duration,
    /// The longest quiet gap of any wait on this child,
    /// in microseconds,
    /// read by the waiting thread.
    pub(crate) longest: Arc<AtomicU64>,
}

impl Marks {
    /// Take one mark from the waiting thread into account;
    /// a wait that begins starts a clock on the child with the window as its
    ///  stall and no wall-clock fallback,
    /// because elapsed time alone never ends a step.
    pub(crate) fn apply(
        &mut self,
        mark: Mark,
        cadence: Cadence,
    ) {
        match mark {
            Mark::Begin(at) => {
                self.since = Some(at);
                self.ticker = Ticker::new(cadence);
                self.printed = 0;
                // What: The clock of this wait, with the two windows its caller stated: the quiet one, and the one a tree
                //       whose connection is open is waited for.
                // Why:  Both are the caller's figures (`WatchTerms`), so the watcher names no bound of the program's.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // clock = Clock.start(pid, { kind: 'progress', stall: window }, connectedWindow).withoutWallFallback();
                // ```
                self.clock = Some(
                    Clock::start(
                        self.pid,
                        Patience::Progress {
                            stall: self.window,
                            connected: self.connected_window,
                        },
                    )
                    .without_wall_fallback(),
                );
            }
            Mark::End => self.end(),
        }
    }

    /// What:
    ///  Ends the wait the watcher holds,
    /// as the waiting thread's end mark does,
    /// and keeps the quiet gap it measured.
    /// Why:
    ///   A wait can end without a mark:
    /// the pin of the child reports it gone,
    /// a stop of the service ends it,
    ///  and the watcher itself ends it after a quiet window or a ceiling.
    /// Every one of those ends the same way,
    /// so the watcher
    ///  waits for the next mark instead of taking the same branch again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// marks.end(); // keepGap(); since = undefined; clock = undefined;
    /// ```
    pub(crate) fn end(&mut self) {
        self.keep_gap();
        self.since = None;
        self.clock = None;
    }

    /// Keep the longest quiet gap of the wait that is ending,
    /// the one still running included.
    pub(crate) fn keep_gap(&self) {
        // A clock that reads nothing (no `/proc`) has no quiet gap to keep: its figure would be the elapsed time.
        if let Some(clock) = self.clock.as_ref()
            && clock.measures()
        {
            let micros: u64 = u64::try_from(clock.longest_quiet().as_micros()).unwrap_or(u64::MAX);
            self.longest.fetch_max(micros, Ordering::AcqRel);
        }
    }
}

/// What:
///  Whether the stop keeps waiting after it has killed what it could.
/// Why:
///   The wait after the kill ends with a grace of its own,
/// extended only while a member is in uninterruptible
///  sleep and up to the stop's ceiling,
/// as the wait before the kill does,
/// so nothing waits for good.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const waitAfterTheKill = (elapsed, tree) => escalationWaits(elapsed, grace, tree) && tree.some(stillRunning);
/// ```
#[cfg(unix)]
pub(crate) fn the_wait_after_the_kill(
    elapsed: Duration,
    tree: &[TreeMember],
) -> bool {
    return escalation_waits(elapsed, STOP_GRACE, tree) && tree.iter().any(still_running);
}

/// What:
///  What a step's caller wants done once the watch has ended its child and the processes below it,
///  handed to the watch as a value.
/// Why:
///   The sweep of a stopped step's lock files runs inside the watch's task today,
///  which is the one moment a caller cannot be in when it cancels its own wait;
/// a value the watch runs keeps that moment without the watch naming the lock folder,
/// which is in the program,
/// above this library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface AfterTheStop { afterTheStop(): void }
/// ```
pub trait AfterTheStop: Send + Sync {
    /// Run after the child and the processes below it are gone.
    fn after_the_stop(&self);
}

/// What:
///  What a step's caller wants written down about the child a watched run starts,
///  handed to the run as a value.
/// Why:
///   A lock file a Git that was killed left behind is explained by the record of the children this process started,
///  and that record is the program's,
///  above this library;
/// a value the caller hands in writes the note without the run naming the record or the folder it lives in.
///  The run writes the note between the child's start and the publication of its number,
/// and that order is the one issue 6535 fixed:
///  a client that ends the child signals the number it finds in the cell a caller holds,
/// so a note written after that signal names a process that has already exited,
///  for which the platform reports no birth identity,
/// the note is dropped,
/// and the record holds nothing that explains a lock this child took.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface NoteTheChildStarted { noteTheChildStarted(pid: number): void }
/// ```
pub trait NoteTheChildStarted: Send + Sync {
    /// Write down that this process started `pid`,
    /// before its number can reach a client that ends it.
    fn note_the_child_started(
        &self,
        pid: u32,
    );
}

/// What:
///  Ends a process the way a watched wait does when it crosses its bound:
/// a catchable request first,
/// a bounded grace,
///  then the kill,
/// and then the removal of the lock files it could not remove itself.
/// Why:
///   Git removes its lock files only when it is asked to end with a signal it catches,
/// so a step that is killed at once
///  leaves its `.lock` files and every later Git command on the same files fails.
/// A step that answers the request ends
///  in the grace;
/// one that does not (it was stopped by the kernel in an uninterruptible call) is killed,
/// and its locks are
///  swept after it is gone.
/// The blocked read or wait on that process then returns,
/// and the waiting thread reports the
///  bound.
/// The processes the child started end with it.
///  Its root is pinned when the child starts,
/// while it is this process's own unreaped child,
/// so a signal reaches that
///  process and never one that took its number afterwards,
/// and every wait of the stop is bounded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.kill(pid, 'SIGTERM'); await Promise.race([exited, delay(graceMs)]) || process.kill(pid, 'SIGKILL'); after?.afterTheStop();
/// ```
#[cfg(unix)]
pub(crate) async fn stop_process(
    pid: u32,
    after_the_stop: Option<std::sync::Arc<dyn AfterTheStop>>,
    incoming: &mut UnboundedReceiver<Mark>,
    root_pin: &RootPin,
) {
    let Ok(raw) = i32::try_from(pid) else {
        return;
    };
    // The processes below the child are read before it is stopped, because a process's link to its parent is gone once the
    // parent has exited; a step's helpers (a transport, a hook) would otherwise outlive it and hold its output open, and the
    // wait for that output would outlast the bound by as long as they live.
    // Nothing about the tree is read once the pin says the root ended: the number may name another process by then, and the
    //  children of that process are not this step's (the fourth review's finding 1).
    let below: Vec<TreeMember> = descendants_of_a_root_that_still_runs(root_pin, raw);
    // Three answers, not two: a record that could not be read is not a process that has gone, so nothing is signalled for it
    //  and nothing is concluded either.
    let root: MemberRead = if the_root_is_still_there(root_pin) {
        member_read(raw)
    } else {
        MemberRead::Gone
    };
    let mut tree: Vec<TreeMember> = match &root {
        MemberRead::Found {
            member,
            ..
        } => vec![member.clone()],
        MemberRead::Gone | MemberRead::Unreadable => Vec::new(),
    };
    tree.extend(below.iter().cloned());
    // The signals go through the pin the watch took when this child started, not one taken from a number now: by this moment
    //  the child can have ended and been reaped, and the number can name another command (the third review's finding 1).
    // A process number can be reused once the waiting thread has reaped the child, and the child is reaped as soon as it
    // ends, which may be well before the grace is over (a helper below it can outlive it). Both signals therefore go through
    // the one pin taken when the child started, and never to a number read now: where that start proved nothing, nothing is
    // signalled, and one line says so.
    // Nothing is claimed before the signals: a number in a pid file does not say which PID namespace wrote it
    //  (cross-vendor review of 2026-11-09, finding 1).
    let _asked_delivered: Delivered = send_to_the_root(root_pin, raw, libc::SIGTERM);
    let _below_delivered: Vec<Delivered> = terminate_members(below.as_slice());
    let asked: Instant = Instant::now();
    while escalation_waits(asked.elapsed(), STOP_GRACE, tree.as_slice())
        && tree.iter().any(still_running)
    {
        tokio::time::sleep(STOP_POLL).await;
    }
    let _killed_delivered: Delivered = send_to_the_root(root_pin, raw, libc::SIGKILL);
    let _killed_below: Vec<Delivered> = kill_members(below.as_slice());
    // The waiting thread reaps the child, so the watcher only looks. A member in an uninterruptible call ends when the kernel
    // lets it go, which can be after the grace; that wait is bounded as the grace before the kill was, so a member whose record
    // cannot be read ends the stop here rather than keeping it waiting. The locks the tree leaves are swept then, or when the
    // watch is dropped, whichever comes first.
    let killed: Instant = Instant::now();
    while the_wait_after_the_kill(killed.elapsed(), tree.as_slice()) {
        // A mark that arrives is ignored, and a timeout is the next look; a closed channel means the watch was dropped, so nobody
        // is left to tell and the locks are swept below.
        if let Ok(None) = tokio::time::timeout(STOP_POLL, incoming.recv()).await {
            break;
        }
    }
    // What the caller wanted done after the stop reads and removes files in the repository, which can wait on a disk, so it
    // runs on the blocking pool; where no thread can start it is not run (the owner, 2026-11-07, "Fail plainly": no inline
    // run of a call that can wait on storage), and the next Git command that meets such a lock names it.
    after_the_stop_of(pid, after_the_stop).await;
}

/// What:
///  Runs what a caller asked to happen once a stop has ended its child and everything below it,
///  and says so when the pool that runs it refused a thread.
/// Why:
///   The action reads and removes files in the repository,
///   which can wait on a disk,
///   so it runs on the blocking pool
///   and never on the worker that polls tasks;
///   where no thread can start it is not run
///   (the owner,
///   2026-11-07,
///   "Fail plainly":
///   no inline run of a call that can wait on storage);
///   the next Git command that meets such a lock names it.
///   Two stops of this library hand their caller's value here,
///   so one body says that
///   and one line reports a pool that refused it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runBlockingJob(afterTheStop?.afterTheStop); // a refusal is logged, never thrown
/// ```
pub(crate) async fn after_the_stop_of(
    pid: u32,
    after_the_stop: Option<Arc<dyn AfterTheStop>>,
) {
    let Some(the_action) = after_the_stop else {
        return;
    };
    if let Err(error) = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_job::run_blocking_job(move || {
        the_action.after_the_stop();
    })
    .await
    {
        tracing::debug!(
            tag = "childWatch",
            message = format!(
                "what the caller wanted done after the stop of step {pid} did not run: {error}"
            )
            .as_str(),
        );
    }
}

/// A platform without signals cannot end the child from the watcher;
/// the wait is only announced.
// UNTESTED ON WINDOWS: no gate compiles or runs this branch (the crate does not build for Windows; README, Requirements).
#[cfg(not(unix))]
pub(crate) async fn stop_process(
    _pid: u32,
    _after_the_stop: Option<std::sync::Arc<dyn AfterTheStop>>,
    _incoming: &mut UnboundedReceiver<Mark>,
    _root_pin: &RootPin,
) {
}

/// What:
///  The flags the waiting thread and the watcher task share.
/// Why:
///   They travel together to the watcher,
/// which writes `expired` and `longest` and reads `stoppable`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WatchFlags = { expired: AtomicBoolean; stoppable: AtomicBoolean; longest: AtomicNumber };
/// ```
pub(crate) struct WatchFlags {
    /// Raised by the watcher when it ended the child for being quiet.
    pub(crate) expired: Arc<AtomicBool>,
    /// Whether a quiet child may be ended.
    pub(crate) stoppable: Arc<AtomicBool>,
    /// The longest quiet gap so far,
    /// in microseconds.
    pub(crate) longest: Arc<AtomicU64>,
    /// How long one wait may last in all,
    /// in microseconds,
    /// whatever the child shows;
    /// the largest value means no ceiling.
    pub(crate) ceiling: Arc<AtomicU64>,
    /// Raised by the watcher when the child was ended because the ceiling passed,
    /// not because it was quiet.
    pub(crate) ceiling_hit: Arc<AtomicBool>,
    /// Raised by the watcher when the child was ended because the service was stopped,
    /// before the child is signalled,
    /// so the thread that its end releases reads it as true.
    pub(crate) stopped: Arc<AtomicBool>,
    /// How long the command waits for a step it never ends before it stops waiting and leaves it running,
    /// in microseconds,
    /// or zero when it waits for as long as the step lives.
    /// The watcher says it,
    /// because that is the bound its notices name.
    pub(crate) left_running_after: Arc<AtomicU64>,
}
