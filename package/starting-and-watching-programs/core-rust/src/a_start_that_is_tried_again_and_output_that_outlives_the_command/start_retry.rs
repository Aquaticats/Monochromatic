//! What:
//!  Starting a child process again when the operating system refuses it for lack of processes.
//! Why:
//!  A host that has run out of processes (a process limit,
//! a cgroup limit) refuses a start with `EAGAIN`,
//!  which Rust reports as `ErrorKind::WouldBlock`.
//!  A refused start started nothing,
//! so starting again is always safe,
//!  and such a shortage usually ends within moments.
//!  Without this the first refusal ends a commit that the next attempt would have finished.
//!  The wait is bounded,
//! so the wrapper still never stalls:
//! a shortage that outlasts the budget fails with the same error as before plus how often the start was refused.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (let delay = 10; ; delay = Math.min(delay * 2, 500)) { try { return start(); } catch (error) { if (!isEagain(error) || waited > 5000) throw error; await wait(delay); } }
//! ```

/// Error kinds,
/// and the result type of a start.
use std::io::{
    Error,
    ErrorKind,
    Result,
};
/// The child process types a start produces.
use std::process::{
    Child,
    Command,
    ExitStatus,
    Output,
};
/// Requested sleeps use a duration.
/// The actual interval uses the monotonic clock.
use std::time::{
    Duration,
    Instant,
};

/// How long a refused start may wait in total,
/// summed over its pauses.
///
/// On 2026-12-13 the project chose to keep five seconds for Git and the package manager.
/// Reassess when a real refusal supplies timing and limit evidence.
/// See `doc/decision/five-seconds-for-a-process-start-refused-by-the-system.md`.
pub const START_RETRY_BUDGET: Duration = Duration::from_secs(5);

/// The first pause after a refusal.
const FIRST_PAUSE: Duration = Duration::from_millis(10);

/// The longest single pause;
/// the pauses double until they reach it.
const LONGEST_PAUSE: Duration = Duration::from_millis(500);

/// Log tag of the retry warnings.
const TAG: &str = "startRetry";

/// What:
///  One start that the operating system may refuse for lack of processes,
/// and that the retry runs again.
///  A `trait` is a named set of methods that different types can each supply,
/// like a TypeScript `interface`.
/// Why:
///   The retry runs the start again after a refusal,
/// so the start is a value that holds what it needs (the command,
/// the request,
///  the output it keeps) and can be called more than once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface RefusableStart<T> { start(): T } // throws the refusal
/// ```
pub trait RefusableStart<T> {
    /// Try the start once.
    fn start(&mut self) -> Result<T>;
}

/// Keep the time since the first refusal separate from the pauses charged to the budget.
struct RefusalSchedule {
    /// How many times the start was refused so far.
    refusals: u32,
    /// Set only on refusal.
    /// An immediate success needs no clock read.
    first_refusal: Option<Instant>,
    /// The sum of the pauses requested so far.
    paused: Duration,
    /// The pause that follows the next refusal.
    delay: Duration,
}

impl RefusalSchedule {
    /// A run that has seen no refusal.
    const fn new() -> Self {
        return Self {
            refusals: 0,
            first_refusal: None,
            paused: Duration::ZERO,
            delay: FIRST_PAUSE,
        };
    }

    /// What:
    ///  Counts one refusal and returns the pause that follows it,
    /// or the final error when the budget cannot hold that pause.
    /// Why:
    ///   The sleeping loop and the awaiting loop share one schedule,
    /// so they charge the same pauses even if the scheduler wakes one later.
    /// The final error reports the time actually spent after the first refusal separately.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// schedule.pauseAfter(what, budgetMs, error) // the pause to take, or throws the final error
    /// ```
    fn pause_after(
        &mut self,
        what: &str,
        budget: Duration,
        error: Error,
    ) -> Result<Duration> {
        let first_refusal = self.first_refusal.get_or_insert_with(Instant::now);
        self.refusals += 1;
        if self.paused + self.delay > budget {
            return Err(Error::new(
                ErrorKind::WouldBlock,
                format!(
                    "{error}. The start was refused {} times over {} ms after the first refusal. \
                     Requested pauses totalled {} ms",
                    self.refusals,
                    first_refusal.elapsed().as_millis(),
                    self.paused.as_millis()
                ),
            ));
        }
        tracing::warn!(tag = TAG, message = format!(
                "starting {what} was refused for lack of processes ({error}); trying again in {} ms",
                self.delay.as_millis()
            )
            .as_str(),
        );
        let pause: Duration = self.delay;
        self.paused += pause;
        self.delay = (self.delay * 2).min(LONGEST_PAUSE);
        return Ok(pause);
    }
}

/// What:
///  Run `start` until it is not refused for lack of processes,
/// pausing between tries.
/// Why:
///   Only `WouldBlock` is retried;
/// every other error is the caller's,
/// at once.
///  A test can drive it with a recording pause and no real waiting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await retryRefusedStart({ what, budgetMs, pause, start });
/// ```
pub fn retry_refused_start_with<T>(
    what: &str,
    budget: Duration,
    pause: &mut dyn FnMut(Duration),
    start: &mut dyn RefusableStart<T>,
) -> Result<T> {
    // `mut` lets the loop count its refusals and the time it has paused.
    let mut schedule: RefusalSchedule = RefusalSchedule::new();
    loop {
        let error: Error = match start.start() {
            Ok(started) => return Ok(started),
            Err(error) if error.kind() == ErrorKind::WouldBlock => error,
            Err(error) => return Err(error),
        };
        pause(schedule.pause_after(what, budget, error)?);
    }
}

/// What:
///  Run `start` until it is not refused for lack of processes,
/// waiting between tries on the runtime's timer.
/// Why:
///   The caller is a task of the runtime,
/// so the pause must not hold the worker it runs on:
/// a worker that sleeps for the whole budget is a worker no other task can use.
/// The schedule and the budget are those of `retry_refused_start_with`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await retryRefusedStartAwaiting({ what, budgetMs, start });
/// ```
pub async fn retry_refused_start_awaiting_within<T, Start: RefusableStart<T>>(
    what: &str,
    budget: Duration,
    start: &mut Start,
) -> Result<T> {
    let mut schedule: RefusalSchedule = RefusalSchedule::new();
    loop {
        let error: Error = match start.start() {
            Ok(started) => return Ok(started),
            Err(error) if error.kind() == ErrorKind::WouldBlock => error,
            Err(error) => return Err(error),
        };
        tokio::time::sleep(schedule.pause_after(what, budget, error)?).await;
    }
}

/// What:
///  One start that is awaited between two pauses of the runtime's timer,
/// such as a Git step whose child is awaited rather than blocked on.
/// Why:
///   `RefusableStart` runs a start that returns at once and sleeps between tries;
/// a start that itself awaits (a watched Git step on the runtime,
/// `transaction/transaction_git_awaiting.rs`) must be awaited by the same budget rather than blocked,
///  so it needs a face of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface RefusableAwaitingStart<T> { start(): Promise<T> }
/// ```
pub trait RefusableAwaitingStart<T> {
    /// Try the start once,
    /// awaiting the run it makes.
    fn start(&mut self) -> impl std::future::Future<Output = Result<T>> + Send;
}

/// What:
///  Run an awaited `start` until it is not refused for lack of processes,
/// pausing on the runtime's timer between tries,
/// and give Git's own last words when the budget is spent on a refusal.
/// Why:
///   The same budget and the same schedule as `retry_refused_start_awaiting_within`,
/// for a start that must itself be awaited;
/// a worker thread that slept through the budget would be a worker no other task could use,
/// and one that blocked on the child would be worse.
///  A refusal whose last output says the system refused Git is the caller's answer once the budget is spent,
/// as `run_git_pausing` reads it for a synchronous caller.
///
///  The future is boxed and declared `Send` here,
///  from the bounds written on `T` and `Start`,
/// so a caller awaiting it inside its own `Send` future never has to prove that through the start's opaque future:
/// Rust `nightly-2026-12-18` could no longer prove it across the caller's lifetimes and refused the Git wrapper with
/// `higher-ranked lifetime error`,
///  which `nightly-2026-12-17` accepted on the same code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await retryRefusedAwaitingStart({ what, budgetMs, start }); // resolves with Git's last words after the budget
/// ```
pub fn retry_refused_awaiting_start<
    'a,
    T: Send + 'a,
    Start: RefusableAwaitingStart<T> + Send + 'a,
>(
    what: &'a str,
    budget: Duration,
    start: &'a mut Start,
) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<T>> + Send + 'a>> {
    return Box::pin(async move {
        // `mut` lets the loop count its refusals and the time it has paused.
        let mut schedule: RefusalSchedule = RefusalSchedule::new();
        loop {
            let error: Error = match start.start().await {
                Ok(started) => return Ok(started),
                Err(error) if error.kind() == ErrorKind::WouldBlock => error,
                Err(error) => return Err(error),
            };
            tokio::time::sleep(schedule.pause_after(what, budget, error)?).await;
        }
    });
}

/// What:
///  Run `start`,
/// pausing for real between refused tries within the standard budget.
/// Why:
///   The production entry;
/// tests use `retry_refused_start_with`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await retryRefusedStart({ what, start });
/// ```
pub fn retry_refused_start<T>(
    what: &str,
    start: &mut dyn RefusableStart<T>,
) -> Result<T> {
    return retry_refused_start_with(what, START_RETRY_BUDGET, &mut sleep_for, start);
}

/// Wait for `delay` on this thread:
/// the pause between two refused starts.
fn sleep_for(delay: Duration) {
    std::thread::sleep(delay);
}

/// Starts of a command that ride out a short shortage of processes.
pub trait RetryStart {
    /// Start the child without waiting for it.
    fn spawn_retrying(&mut self) -> Result<Child>;
    /// Start the child and collect its output.
    fn output_retrying(&mut self) -> Result<Output>;
    /// Start the child with inherited streams and wait for it.
    fn status_retrying(&mut self) -> Result<ExitStatus>;
}

/// What:
///  The open-file limit this process had before its service raised its soft limit to the hard one,
///  as the pair a child program gets back.
/// Why:
///   A child program that finds a huge soft limit may loop over every possible descriptor;
///  so every child started after the raise gets the limit this process had when it started.
///  The pair is stored once,
///  by the service's start,
///  and read at each start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let oldOpenFileLimit: [number, number] | undefined;
/// ```
static CHILD_OPEN_FILE_LIMIT: std::sync::OnceLock<(u64, u64)> = std::sync::OnceLock::new();

/// What:
///  Remember the open-file limit every child program of this process gets instead of the raised one.
/// Why:
///   The service raises its own soft limit to the hard one,
///  and a child that inherited that raise could loop over every descriptor it names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keepTheOldOpenFileLimitForChildPrograms(soft, hard) { oldOpenFileLimit = [soft, hard]; }
/// ```
pub fn keep_the_old_open_file_limit_for_child_programs(
    soft: u64,
    hard: u64,
) {
    let _stored = CHILD_OPEN_FILE_LIMIT.set((soft, hard));
}

/// What:
///  Put the remembered old open-file limit on a command about to start a child.
/// Why:
///   A soft limit raised for the service belongs to the service alone;
///  a child program keeps the limit the service started with,
///  and a process that remembered none leaves the command as it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function putTheOldOpenFileLimitOn(command) { const old = oldOpenFileLimit; if (old) command.pre_exec(() => setrlimit(RLIMIT_NOFILE, old)); }
/// ```
#[cfg(unix)]
fn put_the_old_open_file_limit_on(command: &mut Command) {
    let Some(&(soft, hard)) = CHILD_OPEN_FILE_LIMIT.get() else {
        return;
    };
    use std::os::unix::process::CommandExt as _;
    // SAFETY: between fork and exec only `setrlimit`, an async-signal-safe call, runs.
    unsafe {
        let _added = command.pre_exec(move || {
            let limit: libc::rlimit = libc::rlimit {
                rlim_cur: soft,
                rlim_max: hard,
            };
            if libc::setrlimit(libc::RLIMIT_NOFILE, &raw const limit) != 0 {
                return Err(Error::last_os_error());
            }
            return Ok(());
        });
    }
}

/// What:
///  A command on a platform where no open-file limit is put back.
/// Why:
///   Every other file of this crate builds for Linux;
///  this keeps the call sites the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function putTheOldOpenFileLimitOn(command) {}
/// ```
#[cfg(not(unix))]
fn put_the_old_open_file_limit_on(_command: &mut Command) {}

/// `Command::spawn` as a start the retry can run again.
struct SpawnStart<'a> {
    /// The command to start.
    command: &'a mut Command,
}

impl RefusableStart<Child> for SpawnStart<'_> {
    fn start(&mut self) -> Result<Child> {
        put_the_old_open_file_limit_on(self.command);
        return self.command.spawn();
    }
}

/// What:
///  Start a command without waiting for it,
/// pausing on the runtime's timer between refused tries within the standard budget.
/// Why:
///   The start of a child by a task of the runtime;
/// synchronous callers use `RetryStart::spawn_retrying`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const child = await spawnRetryingWithoutBlocking(command);
/// ```
pub async fn spawn_retrying_without_blocking(command: &mut Command) -> Result<Child> {
    let what: String = command.get_program().to_string_lossy().into_owned();
    return retry_refused_start_awaiting_within(
        what.as_str(),
        START_RETRY_BUDGET,
        &mut SpawnStart {
            command,
        },
    )
    .await;
}

/// `Command::output` as a start the retry can run again.
struct OutputStart<'a> {
    /// The command to start.
    command: &'a mut Command,
}

impl RefusableStart<Output> for OutputStart<'_> {
    fn start(&mut self) -> Result<Output> {
        put_the_old_open_file_limit_on(self.command);
        return self.command.output();
    }
}

/// `Command::status` as a start the retry can run again.
struct StatusStart<'a> {
    /// The command to start.
    command: &'a mut Command,
}

impl RefusableStart<ExitStatus> for StatusStart<'_> {
    fn start(&mut self) -> Result<ExitStatus> {
        put_the_old_open_file_limit_on(self.command);
        return self.command.status();
    }
}

/// The three ways of starting a command,
/// each retried when the start is refused.
impl RetryStart for Command {
    /// `Command::spawn`,
    /// retried.
    fn spawn_retrying(&mut self) -> Result<Child> {
        let what: String = self.get_program().to_string_lossy().into_owned();
        return retry_refused_start(
            what.as_str(),
            &mut SpawnStart {
                command: self,
            },
        );
    }

    /// `Command::output`,
    /// retried.
    ///  A refusal comes only from the start,
    /// so no child has run when it is retried.
    fn output_retrying(&mut self) -> Result<Output> {
        let what: String = self.get_program().to_string_lossy().into_owned();
        return retry_refused_start(
            what.as_str(),
            &mut OutputStart {
                command: self,
            },
        );
    }

    /// `Command::status`,
    /// retried.
    fn status_retrying(&mut self) -> Result<ExitStatus> {
        let what: String = self.get_program().to_string_lossy().into_owned();
        return retry_refused_start(
            what.as_str(),
            &mut StatusStart {
                command: self,
            },
        );
    }
}

/// What:
///  The action in place for `signal` in this process,
/// read with a null new action,
/// which changes nothing.
/// Why:
///  A process replacement puts `SIGPIPE` back to the kernel's default in the process that tries it,
///  which is `library/std/src/sys/process/unix/unix.rs:374`,
///  and a start that cannot run its program returns and leaves that default behind.
///  The action a process had is read before such a call,
///  so it can go back after it.
///
/// A caller outside this file reads the action before a replacement it makes itself:
///  the start of a server as a process of its own forks and calls `execv` (`server_start_as_a_process_of_its_own.rs`),
///  and the Git wrapper's scan that holds every file to putting the action back reads that call too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theActionInPlace(signal: number): Sigaction { return sigaction(signal, null); }
/// ```
#[cfg(unix)]
pub fn the_action_in_place(signal: libc::c_int) -> libc::sigaction {
    // What: `std::mem::zeroed()` starts an all-zero action, which the read overwrites whole.
    // Why:  the call writes the action into this variable, so its first value never matters.
    // SAFETY: every field of `sigaction` is an integer or a set of signals, for which all zeroes are valid.
    let mut in_place: libc::sigaction = unsafe { std::mem::zeroed() };
    // SAFETY: a null new action only reads the action in place into `in_place`, and touches no other memory.
    let read: libc::c_int = unsafe { libc::sigaction(signal, std::ptr::null(), &mut in_place) };
    // What: a refused read is a signal number the kernel does not know, and no action can be put back from it.
    // Why:  going on with an all-zero action would set the default, which is the state this code exists to leave behind.
    assert_eq!(
        read,
        0,
        "reading the action in place for signal {signal} failed: {}",
        std::io::Error::last_os_error()
    );
    return in_place;
}

/// What:
///  Put back the action for `signal` that `the_action_in_place` read.
/// Why:
///  A write to a pipe nobody reads must answer `EPIPE` in this process,
///  which is what a Rust program starts with and does its own work under.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function putTheActionBack(signal: number, action: Sigaction): void { sigaction(signal, action, null); }
/// ```
#[cfg(unix)]
pub fn put_the_action_back(
    signal: libc::c_int,
    action: &libc::sigaction,
) {
    // SAFETY: `action` is an action `sigaction` read for this same signal, put back into the kernel; no other memory of
    //  this process is touched, and a refusal would leave the action as it is, which the controls beside this call read.
    let _restored: libc::c_int = unsafe { libc::sigaction(signal, action, std::ptr::null_mut()) };
}

/// What:
///  Replace this process with the program of `command`,
/// and put back the action this process had for `SIGPIPE` when the start fails.
/// Why:
///  `Command::exec` returns only when nothing was replaced,
///  and before it tries it sets `SIGPIPE` to the kernel's default in the process that called it,
///  which is `do_exec` in `library/std/src/sys/process/unix/unix.rs` at line 374,
///  as `doc/troubleshooting/rust-exec-leaves-sigpipe-at-its-default-in-the-calling-process.md` records it.
///  Every path through this call goes on after a failed start:
///  the retry says on standard error that a start was refused,
///  and the caller says why it could not start Git and ends with status `2`,
///  in `invocation/entry.rs` and `invocation/entry_run_forwarded_actions.rs`.
///  So the action goes back after every failed try,
///  and those writes answer `EPIPE` as every other write of this process does.
///  Ending by `SIGPIPE` is not what is meant here:
///  that is a Git of the person's own that a signal ended,
///  which `forwarding::end_as_git_ended` relays,
///  and a start that failed ran no Git at all.
/// Gotcha:
///  A start that succeeds never returns,
///  so nothing is put back,
///  and the program that replaces this one begins with the kernel's default for `SIGPIPE`,
///  as native Git does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function execKeepingTheSignalAction(command: Command): Error {
///   const before = theActionInPlace(SIGPIPE); const error = command.exec(); putTheActionBack(SIGPIPE, before); return error;
/// }
/// ```
#[cfg(unix)]
fn exec_keeping_the_signal_action(command: &mut Command) -> Error {
    /// The Unix extension that adds `exec` to a command.
    use std::os::unix::process::CommandExt;
    let before: libc::sigaction = the_action_in_place(libc::SIGPIPE);
    let error: Error = command.exec();
    put_the_action_back(libc::SIGPIPE, &before);
    return error;
}

/// `Command::exec` as a start the retry can run again:
/// it returns only the error that ended the replacement.
#[cfg(unix)]
struct ExecStart<'a> {
    /// The command that replaces this process.
    command: &'a mut Command,
}

#[cfg(unix)]
impl RefusableStart<()> for ExecStart<'_> {
    fn start(&mut self) -> Result<()> {
        return Err(exec_keeping_the_signal_action(self.command));
    }
}

/// What:
///  Replace this process with the command,
/// trying again when the replacement is refused for lack of processes.
///  Returns only the error that ended the attempts.
/// Why:
///   `exec` returns only when it failed,
/// and a failed `exec` replaced nothing.
///  The action this process had for `SIGPIPE` goes back after every failed try (`exec_keeping_the_signal_action`),
///  so a caller that says why Git could not start writes under the action this process began with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.execve(command) with the same retry
/// ```
#[cfg(unix)]
pub fn exec_retrying(command: &mut Command) -> Error {
    let what: String = command.get_program().to_string_lossy().into_owned();
    let refused: Result<()> = retry_refused_start(
        what.as_str(),
        &mut ExecStart {
            command,
        },
    );
    match refused {
        Err(error) => return error,
        // `exec` never returns success; the start above only ever returns an error.
        Ok(()) => return Error::other("exec returned without an error"),
    }
}

/// Retry controls stay out of the release executable.
#[cfg(test)]
#[path = "start_retry_tests.rs"]
mod tests;
