//! What:
//! The seam through which every command starts another program (`cargo`,
//! `rustup`,
//! `uv`,
//! `pnpm`,
//! `bin`,
//!           `tar`,
//! `unzip`,
//! `gh`):
//! a `Runner` trait,
//! the real implementation on `std::process::Command`,
//! and the
//!           environment those programs are given.
//! Why:
//! Tests pass a recording fake,
//! so a provider's tests assert the exact arguments it builds without
//!           installing anything or touching the real host.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // runner.ts
//! export type RunRequest = { command: string; args: string[]; env?: Record<string, string>; cwd?: string };
//! export type RunOutcome = { stdout: string; stderr: string; code: number };
//! export interface Runner { run(request: RunRequest): RunOutcome }
//! ```

/// Imports `BTreeMap` from `std::collections`.
use std::collections::BTreeMap;
/// Imports `PathBuf` from `std::path`.
use std::path::PathBuf;
/// Imports `Read` from `std::io`,
/// the trait that says a pipe can be read to its end.
use std::io::Read;
/// Imports what this module uses from `std::process`.
use std::process::{
    Child,
    Command,
    ExitStatus,
    Output,
    Stdio,
};
/// Imports the extension that builds an exit status from the raw word the system reports,
/// which is how the death by `SIGKILL` is named when there is no status to report.
use std::os::unix::process::ExitStatusExt;
/// Imports what this module uses from `std::sync`,
/// which carries the one wake-up the pipes give the wait when they reach their end.
use std::sync::{
    Condvar,
    Mutex,
};
/// Imports what this module uses from `std::time`:
/// `Duration`,
/// the length of a wait,
/// and `Instant`,
/// the moment a wait started.
use std::time::{
    Duration,
    Instant,
};

/// Imports `manager_native_bin_dirs` from `super::layout`.
use super::layout::{
    manager_native_bin_dirs,
    physical_pnpm_home,
};
/// Imports what this module uses from `super::scope`.
use super::scope::{
    EnvMap,
    Scope,
};

/// The arguments as owned texts.
fn texts(arguments: &[&str]) -> Vec<String> {
    let mut owned: Vec<String> = Vec::new();
    for argument in arguments {
        owned.push((*argument).to_string());
    }
    return owned;
}

/// What:
/// One program start:
/// the program (a name looked up on `PATH`,
/// or a path),
/// its arguments,
/// an optional full
///           environment and an optional working directory.
/// Why:
/// A plain value,
/// so a fake can record it and a test can compare it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunRequest = { command: string; args: string[]; env?: Record<string, string>; cwd?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RunRequest {
    /// The program name or path.
    pub command: String,
    /// The arguments,
    /// one per element,
    /// never split by a shell.
    pub args: Vec<String>,
    /// The complete environment of the child;
    /// `None` means it inherits this process's.
    pub env: Option<BTreeMap<String, String>>,
    /// The working directory;
    /// `None` means this process's.
    pub cwd: Option<PathBuf>,
    /// What:
    /// How long the program may take before this command ends it,
    /// or `None` for a wait that no deadline ends.
    /// Why:
    /// Most programs this command starts are waited for however long they need,
    /// so a slow download or a compile is read and not cut off;
    /// the two read-only `rustup` questions are the ones an owner's decision gives a deadline,
    /// because a hang on them stops an unattended run for ever and costs no state to end.
    pub deadline: Option<Duration>,
}

/// The methods of `RunRequest`.
impl RunRequest {
    /// A request with the process's own environment and working directory.
    pub fn new(
        command: &str,
        args: &[&str],
    ) -> RunRequest {
        return RunRequest {
            command: command.to_string(),
            args: texts(args),
            env: None,
            cwd: None,
            deadline: None,
        };
    }

    /// A copy with the child environment set.
    pub fn with_env(
        mut self,
        env: BTreeMap<String, String>,
    ) -> RunRequest {
        self.env = Some(env);
        return self;
    }

    /// A copy with the working directory set.
    pub fn with_cwd(
        mut self,
        cwd: PathBuf,
    ) -> RunRequest {
        self.cwd = Some(cwd);
        return self;
    }

    /// What:
    /// A copy that ends the program when `deadline` passes.
    /// Why:
    /// Only the two read-only `rustup` questions are given one,
    /// so a caller that sets it is saying it can read the question as unreadable rather than wait.
    pub fn with_deadline(
        mut self,
        deadline: Duration,
    ) -> RunRequest {
        self.deadline = Some(deadline);
        return self;
    }

    /// The request as one line (`cargo binstall --no-confirm ...`),
    /// for logs and test assertions.
    pub fn line(&self) -> String {
        let mut line: String = self.command.clone();
        for argument in &self.args {
            line.push(' ');
            line.push_str(argument);
        }
        return line;
    }
}

/// What a finished program printed and how it ended;
/// a program that could not start has code 1 and the reason in
/// `stderr`,
/// so callers handle one shape.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RunOutcome {
    /// Standard output as text (invalid UTF-8 replaced).
    pub stdout: String,
    /// Standard error as text.
    pub stderr: String,
    /// The exit code;
    /// 1 when the program could not start or was killed by a signal,
    /// and 1 as well when this command ended it at its deadline.
    pub code: i32,
    /// What:
    /// How the program ended,
    /// which is three states and not one:
    /// it ended of its own accord,
    /// this command stopped it and it ended,
    /// or this command stopped it and it was still there after the stop's own bound.
    /// Why:
    /// A question this command ended is not an answer:
    /// a caller that reads an empty standard output as "the toolchain holds nothing" would record a state the program never gave,
    /// so the fact is a field of its own and both streams are empty when it is set.
    /// The third state is the one a `kill` cannot reach:
    /// a program the kernel is holding does not act on a signal,
    /// and the sentence a person reads has to say so instead of promising an end that did not come.
    pub end: TheEndOfAProgram,
}

/// What:
/// How a program this command started ended,
/// as the callers have to tell the states apart:
/// `EndedOnItsOwn`,
/// `StoppedAtTheDeadline(Duration)`,
/// and `StillRunningAfterTheStop { at_the_deadline_after, stopped_for }`.
/// Why:
/// Two `Option<Duration>` fields could hold the impossible pair "no deadline ended it,
/// but a stop it did not answer",
/// and the sentence for a stopped question differs by whether the stop took:
/// an enumerated state makes the impossible pair unrepresentable,
/// and every reader of the outcome asks its question of that state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheEndOfAProgram =
///   | { kind: 'ended-on-its-own' }
///   | { kind: 'stopped-at-the-deadline'; waited: number }
///   | { kind: 'still-running-after-the-stop'; waited: number; stoppedFor: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TheEndOfAProgram {
    /// The program ended by itself,
    /// and its status is the one the answer carries.
    EndedOnItsOwn,
    /// The deadline passed,
    /// this command sent a stop, and the program was gone inside the bound.
    StoppedAtTheDeadline(
        /// How long this command waited,
        /// from starting the program to the status it read.
        Duration,
    ),
    /// What:
    /// The deadline passed,
    /// this command sent a stop, and the program was still there when the bound ran out.
    /// Why:
    /// Nothing this command can do ends such a program:
    /// one in an uninterruptible wait inside the kernel acts on no signal until that call returns.
    StillRunningAfterTheStop {
        /// How long this command waited,
        /// from starting the program to giving up on the stop.
        at_the_deadline_after: Duration,
        /// How long the program was asked to stop before this command gave up on it.
        stopped_for: Duration,
    },
}

/// The methods of `TheEndOfAProgram`.
impl TheEndOfAProgram {
    /// What:
    /// `fn the_deadline_ended_it(&self) -> bool` says whether this command's own deadline is what ended the wait.
    /// Why:
    /// The callers that must not read an ended question as an answer ask this one question,
    /// and the two stopped states answer it the same way.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function theDeadlineEndedIt(end: TheEndOfAProgram): boolean { return end.kind !== 'ended-on-its-own'; }
    /// ```
    pub fn the_deadline_ended_it(&self) -> bool {
        return match self {
            Self::EndedOnItsOwn => false,
            Self::StoppedAtTheDeadline(_) | Self::StillRunningAfterTheStop { .. } => true,
        };
    }

    /// What:
    /// `fn waited(&self) -> Option<Duration>` is how long this command waited before its deadline ended the wait,
    /// or `None` when the program ended by itself.
    /// Why:
    /// The sentence a person reads gives the figure,
    /// and a question nobody ended has none to give.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function waited(end: TheEndOfAProgram): number | undefined { return end.kind === 'ended-on-its-own' ? undefined : end.waited; }
    /// ```
    pub fn waited(&self) -> Option<Duration> {
        return match self {
            Self::EndedOnItsOwn => None,
            Self::StoppedAtTheDeadline(waited) => Some(*waited),
            Self::StillRunningAfterTheStop {
                at_the_deadline_after,
                ..
            } => Some(*at_the_deadline_after),
        };
    }

    /// What:
    /// `fn still_running_after_the_stop(&self) -> bool` says whether the stop did not end the program.
    /// Why:
    /// The failure sentence adds its clause about a program that may still be running on exactly this state,
    /// and no caller has to match the states itself.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function stillRunningAfterTheStop(end: TheEndOfAProgram): boolean { return end.kind === 'still-running-after-the-stop'; }
    /// ```
    pub fn still_running_after_the_stop(&self) -> bool {
        return matches!(self, Self::StillRunningAfterTheStop { .. });
    }
}

/// The methods of `RunOutcome`.
impl RunOutcome {
    /// Whether the program exited with code 0.
    pub fn succeeded(&self) -> bool {
        return self.code == 0;
    }

    /// Standard error if it printed any,
    /// otherwise standard output:
    /// the text to show when a command failed.
    pub fn failure_text(&self) -> String {
        if self.stderr.trim().is_empty() {
            return self.stdout.trim().to_string();
        }
        return self.stderr.trim().to_string();
    }
}

/// What:
/// How long a program this command starts,
/// and keeps no deadline for,
/// may run before one line on standard error names it and the wait.
/// Why:
/// A wait for a program whose answer this command cannot read as "could not be read" has no end of its own:
/// a cut-off there would tell a person a toolchain's parts could not be read when `rustup` was merely slow.
/// What is missing instead is any word while it waits,
/// so a run that is stuck and a run that is working look alike.
/// The bound is where that word becomes useful,
/// and it is not a decision about the wait's end.
/// What the bound rests on,
/// and what it does not:
/// the round that shipped the line measured three arms interleaved in each of 40 rounds on 2026-11-28 (`da10506b07`,
/// `doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md`).
/// Its control,
/// this machine's `rustup 1.29.3` answering `--version`,
/// took 4.39 ms at the median and 45.61 ms at its slowest,
/// and that 45.61 ms is the slowest answer any of the three arms gave.
/// The two questions were timed there against a stand-in,
/// whose `which` took 12.85 ms at the median and 26.58 ms at its slowest and whose `component list --installed` took 12.63 ms and 26.28 ms.
/// So a real `rustup` was never timed at either question that round,
/// and the 75 times and 157 times that round wrote here were the stand-in's figures:
/// 2 s over the stand-in's slowest 26.58 ms and over its two medians' mean 12.74 ms.
/// Against the one real question figure there was,
/// 2 s is 44 times the slowest answer.
/// This round timed the real questions,
/// 600 answers of each in two runs of 300 rounds,
/// each round holding the control,
/// `which`,
/// `component list --installed` and a spawn floor in a rotating order,
/// with 20 ms between calls and no load added to the machine:
/// the control took 12.928 ms and 12.572 ms at its medians in the two runs,
/// `which` 5.427 ms and 5.530 ms,
/// and `component list --installed` 21.073 ms and 21.081 ms;
/// the slowest answer of either question was 34.559 ms,
/// and the slower question's median 21.081 ms.
/// The figures are this machine's on 2026-11-30,
/// in the package's record `doc/the-deadline-of-the-two-read-only-rustup-questions-and-the-measurement-it-rests-on.md`.
/// So 2 s is 58 times the slowest answer of either question and 95 times the slower question's median.
/// It is above the whole `list` command the README's own measurement took (20 to 116 ms) and above the spread both rounds showed (a slowest sample 1.45 to 3.26 times its median).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_WAIT_LONGER_THAN_ORDINARY = 2000;
/// ```
pub const A_WAIT_LONGER_THAN_ORDINARY: Duration = Duration::from_secs(2);

/// What:
/// The longest either read-only `rustup` question may take before this command ends it:
/// `rustup which --toolchain <channel> rustc`,
/// which says which installed toolchain a channel is,
/// and `rustup component list --installed --toolchain <channel>`,
/// which says which parts that toolchain holds.
/// Why:
/// The owner's answer of 2026-11-30 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
/// "Which of `mpm-shadow`'s waits get a deadline") chose that these two end at a deadline with a failure saying the toolchain's parts could not be read,
/// and that the bound comes from a measurement of the slowest honest answer,
/// made first.
/// Every other program this command starts keeps no deadline,
/// so a download,
/// a compile or an installer is still waited for as long as it needs.
/// The measurement,
/// and how far the bound lies from it:
/// this round took 600 answers of each question in two runs of 300 rounds on 2026-11-30,
/// interleaved with the control `rustup --version` in the same rounds (the record is `doc/the-deadline-of-the-two-read-only-rustup-questions-and-the-measurement-it-rests-on.md`).
/// The slowest of the 1,200 answers was 34.559 ms,
/// and the control took 12.928 ms and 12.572 ms at its medians,
/// so each question's median was 0.42 and 1.65 times the control's in the same round.
/// 500 ms is 14 times that slowest answer,
/// which is the margin an ordinary answer keeps against the machine being slower than it was;
/// the same rounds showed a slowest sample up to 3.26 times its own median,
/// so a host three times slower again than its worst sample still answers inside the bound.
/// It is also below `A_WAIT_LONGER_THAN_ORDINARY`,
/// so neither question ever reaches the line that says no deadline ends a wait:
/// the deadline comes first and ends it.
/// What it gives up,
/// which the owner's answer names:
/// an honest answer slower than 500 ms is reported as unreadable.
/// A toolchain folder on a network file system,
/// the first question after a boot,
/// or a host loaded far past what these rounds saw can take longer than that,
/// and the command then says it could not read the toolchain's parts instead of waiting.
/// The way not taken is the 2 s the wait line already uses:
/// it would tolerate a host 58 times slower than the slowest answer measured,
/// at the cost of an unattended run hanging four times as long and of a wait line whose sentence ("no deadline ends that wait") would be false at the same instant as the deadline.
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS = 500;
/// ```
pub const THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS: Duration = Duration::from_millis(500);

/// What:
/// The slowest of the 1,200 ordinary answers the measurement behind the deadline took:
/// 600 answers of `rustup which --toolchain <channel> rustc` and 600 of `rustup component list --installed --toolchain <channel>`,
/// interleaved with the control in each of 600 rounds on 2026-11-30.
/// Why:
/// The deadline is stated as a multiple of this figure,
/// so the sentence a person reads and the constant they can read from source hold one derivation,
/// and a change to either of them without the other fails a control.
/// Its own record is `doc/the-deadline-of-the-two-read-only-rustup-questions-and-the-measurement-it-rests-on.md`.
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_SLOWEST_HONEST_ANSWER_MEASURED = 34.559;
/// ```
pub const THE_SLOWEST_HONEST_ANSWER_MEASURED: Duration = Duration::from_micros(34_559);

/// What:
/// How long this command keeps asking the system whether a program it stopped has ended,
/// before it stops asking and says that the program may still be running.
/// Why:
/// A stop is a request and not a fact.
/// The kernel acts on a pending signal when a process returns from kernel mode to user mode
/// (`signal(7)`,
/// section "Execution of signal handlers"),
/// so a program inside an uninterruptible wait the kernel put it in
/// (`D` in `/proc/<pid>/stat`,
/// `proc_pid_stat(5)` field 3,
/// "Waiting in uninterruptible disk sleep")
/// acts on `SIGKILL` only when that call returns,
/// and the wait for its status has no bound of its own (`wait(2)` takes no timeout).
/// Without this bound the deadline would end the program and then wait for it for ever,
/// printing nothing,
/// which is the silence the deadline exists to end.
/// Where the figure comes from,
/// measured on this machine on 2026-11-30:
/// the wait `kill()` followed by `wait()` for an ordinary program took 0.1830 ms at the median and 4.5965 ms at the slowest over 600 rounds for a program that had closed both pipes,
/// and 0.1903 ms and 5.8619 ms over 600 rounds for one that had not
/// which is 1,200 waits in all,
/// and both figures are in `doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md`.
/// 100 ms is 17 times the slowest of those 1,200 waits,
/// which is the room an ordinary stop keeps against a machine slower than the one measured,
/// and it is below the 500 ms a question waits before it is stopped at all,
/// so a whole ended question still costs under 0.6 s.
/// What it does not cover,
/// and cannot:
/// a program the kernel is holding does not end in any bound.
/// No control on this machine produced that state:
/// it needs a stalled disk or a file system whose server has stopped,
/// and the synthetic load that would stall one is banned.
/// So this is not a bound on the kernel,
/// it is the point at which this command stops asking and says the program may still be running.
/// What it gives up:
/// a stop that would have been answered after 200 ms is reported as unanswered,
/// which the failure sentence says in words rather than hiding.
/// Its own record is `doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md`.
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_BOUND_ON_ENDING_A_PROGRAM = 100;
/// ```
pub const THE_BOUND_ON_ENDING_A_PROGRAM: Duration = Duration::from_millis(100);

/// What:
/// The number the kernel gives `SIGKILL`,
/// 9 on Linux,
/// as `wait`'s status word carries a signal.
/// Why:
/// The status an unanswered stop carries has to name the signal this command sent,
/// and a state where the program is stopped and not yet gone has no exit code.
/// Its sibling `15` is `SIGTERM`,
/// which this command never sends,
/// and `0` would read as a program that ended well.
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_NUMBER_OF_SIGKILL = 9;
/// ```
const THE_NUMBER_OF_SIGKILL: i32 = 9;

/// What:
/// The line printed once a wait for a program has passed the bound,
/// naming the program and every argument it was started with.
/// Why:
/// The reader has to learn which question is outstanding,
/// because the answer belongs to that command and the run prints nothing else until it comes.
/// It says whether anything ends the wait,
/// so a person does not wait for a cut-off that does not exist,
/// and does not stop the run for one that does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theWaitNotice(request: RunRequest, waited: Duration): string {
/// const tail = request.
/// deadline === undefined ?
/// 'no deadline ends that wait' :
/// `this command ends that wait ${seconds(request.deadline)} s after it started it`;
/// return `mpm-shadow: still waiting for \`${request.
/// line()}\` to answer, ${seconds} s after this command started it; ${tail}`;
/// }
/// ```
fn the_wait_notice(
    request: &RunRequest,
    waited: Duration,
) -> String {
    // What:
    // the half of the sentence that says what happens to this wait,
    // which is a different fact for a question that has a deadline and for a program that has none.
    // Why:
    // The line says the truth about the request it names:
    // the two read-only `rustup` questions end at their deadline,
    // and every other program is still waited for with no end.
    // In TS you'd write (pseudocode):
    // ```ts
    // const tail = request.deadline === undefined ? 'no deadline ends that wait' : `this command ends that wait at ${request.
    // deadline} s`;
    // ```
    let tail: String = match request.deadline {
        Some(deadline) => format!(
            "this command ends that wait {:.1} s after it started it",
            deadline.as_secs_f64()
        ),
        None => "no deadline ends that wait".to_string(),
    };
    return format!(
        "mpm-shadow: still waiting for `{}` to answer, {:.1} s after this command started it; {tail}",
        request.line(),
        waited.as_secs_f64()
    );
}

/// What:
/// What waiting for a program answered:
/// the exit status,
/// the two streams it printed,
/// and how the program ended.
/// Why:
/// The caller builds its outcome from this,
/// and the deadline has to travel beside the answer so a question this command ended is never read as one the program gave;
/// a plain `Output` has no room for that fact,
/// and a program the stop did not end has no status to give.
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheProgramsAnswer = { output: Output; end: TheEndOfAProgram };
/// ```
pub(crate) struct TheProgramsAnswer {
    /// The exit status and the two streams.
    pub output: Output,
    /// How the program ended.
    pub end: TheEndOfAProgram,
}

/// What:
/// Waits for `child`,
/// saying `the_wait_notice` once through `say` when the wait has passed `notice_bound`,
/// reading both of its pipes while it runs,
/// and ending it when the request's deadline passes.
/// Why:
/// The child's answer is what the caller acts on,
/// so its output is read as it comes;
/// the one line is all a wait with no deadline adds,
/// and it is added once however long the wait lasts.
/// A request with a deadline is ended and reaped at that deadline instead,
/// so an unattended run cannot hang on the two read-only `rustup` questions.
/// `notice_bound`,
/// `say` and `now` are arguments so a control can pass a bound it can wait out,
/// read what was said,
/// and decide the deadline from a stand-in clock instead of waiting for the shipped one;
/// the shipped call passes `A_WAIT_LONGER_THAN_ORDINARY`,
/// writes to standard error,
/// and reads the machine's own clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForTheProgram(child:
/// Child,
/// request:
/// RunRequest,
/// noticeBound:
/// number,
/// say:
/// (line:
/// string) => void,
/// now:
/// () => Instant):
/// TheProgramsAnswer
/// ```
pub(in crate::toolchain) fn wait_for_the_program(
    mut child: Child,
    request: &RunRequest,
    notice_bound: Duration,
    say: &dyn Fn(&str),
    now: &dyn Fn() -> Instant,
) -> std::io::Result<TheProgramsAnswer> {
    // What:
    // the moment the wait started,
    // which every bound below is measured from.
    // Why:
    // The deadline and the notice are both "this long after the program was started",
    // so one start time answers both without two clocks to keep in step.
    // In TS you'd write (pseudocode):
    // ```ts
    // const started = now();
    // ```
    let started: Instant = now();
    // What:
    // the two pipes,
    // taken out of the child before its handle is shared with the readers,
    // because `Child::stdout` can only be taken while nothing else borrows the child.
    // Why:
    // The readers must reach the end of each pipe while the main thread owns the child:
    // reading them inside `wait_with_output` would put the child in the reader's hands,
    // and the thread that has to end it could not reach it.
    // In TS you'd write (pseudocode):
    // ```ts
    // const stdoutPipe = child.stdout; const stderrPipe = child.stderr;
    // ```
    let Some(stdout_pipe) = child.stdout.take() else {
        return Err(std::io::Error::other(
            "the program's standard output was not captured",
        ));
    };
    let Some(stderr_pipe) = child.stderr.take() else {
        return Err(std::io::Error::other(
            "the program's standard error was not captured",
        ));
    };
    // What:
    // how many of the two readers have reached the end of their pipe,
    // and the wake-up they give the wait.
    // Why:
    // A reader is the only one that knows a pipe ended,
    // so a condition beats a poll loop: the waiting side wakes as soon as the answer is in,
    // and no ordinary answer is slowed by a bound's grain.
    // In TS you'd write (pseudocode):
    // ```ts
    // const ended = { readers: 0 }; const woke = new Condvar();
    // ```
    // What: how many of the two readers have reached the end of their pipe, and the wake-up they give the wait, in a form two threads and this one can share. Why: The readers are threads of their own rather than threads the wait must wait for, because a program this command ended can leave a child of its own holding the pipe open: the wait has to be able to leave that state behind, and a thread it must join would keep it there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ended = new AtomicU8(0);
    // const woke = new Condvar();
    // ```
    let ended: std::sync::Arc<Mutex<u8>> = std::sync::Arc::new(Mutex::new(0));
    let woke: std::sync::Arc<Condvar> = std::sync::Arc::new(Condvar::new());
    {
        // What:
        // one reader for each pipe,
        // each counting itself when its pipe reaches its end.
        // Why:
        // Both pipes must be drained while the program runs or a full pipe stops it,
        // and each reader is the one signal the wait below wakes on.
        // In TS you'd write (pseudocode):
        // ```ts
        // spawn(() => { const bytes = readToTheEnd(stdoutPipe); countAndWake(); return bytes; });
        // ```
        let counting = std::sync::Arc::clone(&ended);
        let waking = std::sync::Arc::clone(&woke);
        let reading_out = std::thread::spawn(move || {
            let bytes: Vec<u8> = read_to_the_end(stdout_pipe);
            count_a_finished_reader(&counting, &waking);
            return bytes;
        });
        let counting_the_second = std::sync::Arc::clone(&ended);
        let waking_the_second = std::sync::Arc::clone(&woke);
        let reading_err = std::thread::spawn(move || {
            let bytes: Vec<u8> = read_to_the_end(stderr_pipe);
            count_a_finished_reader(&counting_the_second, &waking_the_second);
            return bytes;
        });
        return wait_with_both_readers(
            &mut child,
            request,
            notice_bound,
            say,
            now,
            started,
            &ended,
            &woke,
            reading_out,
            reading_err,
        );
    }
}

/// What:
/// The body of the wait,
/// with the two readers and the condition they count themselves on handed to it.
/// Why:
/// The readers are started in one place and this asks what became of the program,
/// so the wait itself names nothing it did not receive.
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitWithBothReaders(child, request, noticeBound, say, now, started, ended, woke, readingOut, readingErr): TheProgramsAnswer
/// ```
#[allow(clippy::too_many_arguments)]
fn wait_with_both_readers(
    child: &mut Child,
    request: &RunRequest,
    notice_bound: Duration,
    say: &dyn Fn(&str),
    now: &dyn Fn() -> Instant,
    started: Instant,
    ended: &std::sync::Arc<Mutex<u8>>,
    woke: &std::sync::Arc<Condvar>,
    reading_out: std::thread::JoinHandle<Vec<u8>>,
    reading_err: std::thread::JoinHandle<Vec<u8>>,
) -> std::io::Result<TheProgramsAnswer> {
        // What:
        // the first moment something happens to this wait:
        // the notice's bound,
        // or the deadline when that is nearer.
        // Why:
        // Whichever comes first is the only thing that can happen before an ordinary answer,
        // and with the shipped figures it is the deadline for the two questions and the notice for every other program.
        // In TS you'd write (pseudocode):
        // ```ts
        // const first = request.deadline !== undefined && request.deadline < noticeBound ? request.deadline : noticeBound;
        // ```
        let first: Duration = match request.deadline {
            Some(deadline) if deadline < notice_bound => deadline,
            _ => notice_bound,
        };
        // What:
        // whether both pipes ended before the first moment above.
        // Why:
        // An ordinary answer ends them at once,
        // and a program this command keeps no deadline for may end them after any length of time,
        // so the two waits below cover both.
        // In TS you'd write (pseudocode):
        // ```ts
        // const answered = waitUntilThePipesEnded(ended, woke, first);
        // ```
        let answered_in_time: bool = wait_until_the_pipes_ended(ended, woke, Some(first));
        // What:
        // whether this question's deadline had passed by the time its answer was complete,
        // which is checked before the answer is read and whatever the two waits above answered.
        // Why:
        // The rule is that an answer arriving after the deadline is not used and the command does not wait for it,
        // so an answer that came just too late is read as no answer at all,
        // and the two read-only `rustup` questions are the only requests that carry a deadline.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (theDeadlinePassed(request,
        // started,
        // now())) return endTheProgramAtItsDeadline(child,
        // started,
        // now);
        // ```
        if the_deadline_passed(request, started, now()) {
            return end_the_program_at_its_deadline(child, started, now);
        }
        if !answered_in_time {
            say(&the_wait_notice(request, notice_bound));
            // What:
            // how much of the deadline is left once the notice has been said,
            // or `None` for a request whose wait has no deadline.
            // Why:
            // The second wait has one moment left to honour,
            // and a program with no deadline has none,
            // so it is waited for however long it needs.
            // In TS you'd write (pseudocode):
            // ```ts
            // const left = request.deadline?.minus(elapsed(now(), started));
            // ```
            let left: Option<Duration> = request
                .deadline
                .map(|deadline| return deadline.saturating_sub(now().duration_since(started)));
            if !wait_until_the_pipes_ended(ended, woke, left) {
                return end_the_program_at_its_deadline(child, started, now);
            }
        }
        // What:
        // the exit status,
        // waited for after both pipes ended:
        // by the blocking wait when the request has no deadline,
        // and by asking with a pause between the asks when it has one.
        // Why:
        // A pipe that ends is not the same fact as a program that ended,
        // and a program can close its streams before it exits.
        // A request with no deadline has nothing to check while it waits,
        // so the blocking wait is both free and the only one that never mistakes a slow program for a stuck one;
        // the asking exists for the one thing a wait with no deadline has not, which is a moment to check.
        // In TS you'd write (pseudocode):
        // ```ts
        // const status: ExitStatus = request.deadline === undefined ? child.wait() : askUntilItEndsOrTheDeadlinePasses(child);
        // ```
        let status: ExitStatus = match request.deadline {
            None => child.wait()?,
            Some(_) => {
                loop {
                    if let Some(ended_status) = child.try_wait()? {
                        break ended_status;
                    }
                    if the_deadline_passed(request, started, now()) {
                        return end_the_program_at_its_deadline(child, started, now);
                    }
                    std::thread::sleep(THE_GRAIN_OF_A_PROGRAM_THAT_CLOSED_ITS_PIPES);
                }
            }
        };
        // What:
        // the bytes each reader collected,
        // joined from the two threads.
        // Why:
        // A reader that panicked proves nothing about what the program printed,
        // so its join is read as an empty stream rather than ending the command.
        // In TS you'd write (pseudocode):
        // ```ts
        // const stdout = readingOut.join() ?? []; const stderr = readingErr.join() ?? [];
        // ```
        let stdout: Vec<u8> = reading_out.join().unwrap_or_default();
        let stderr: Vec<u8> = reading_err.join().unwrap_or_default();
        return Ok(TheProgramsAnswer {
            output: Output {
                status,
                stdout,
                stderr,
            },
            end: TheEndOfAProgram::EndedOnItsOwn,
        });
}

/// What:
/// How long the wait pauses between asks whether a program that closed its pipes has exited,
/// while a request with a deadline is checking that deadline.
/// Why:
/// A program that closed both streams before it exits is asked about here,
/// and only a request with a deadline reaches this loop at all (`wait_with_both_readers`:
/// a request with no deadline blocks in `wait` instead),
/// so the whole of what this figure costs is spent inside one deadline.
/// It is a trade between two figures,
/// and both are measured:
/// what one ask costs,
/// and how many asks a second this process really makes.
/// What it costs:
/// one ask is a `waitpid` with `WNOHANG`,
/// measured at 0.4045 microseconds over 2,000 asks against a program that was still running (its record is `doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md`,
/// section "What one ask costs,
/// 2,000 asks").
/// There are two ways to count the second figure,
/// and the record holds both,
/// so both are given here:
/// by the grain alone,
/// a millisecond between asks is a thousand asks a second while such a program runs,
/// which is 0.405 milliseconds of this process's own CPU per second,
/// and the whole 0.5 s a `rustup` question may spend here is 500 asks and 0.203 milliseconds;
/// measured,
/// the same loop made 911 to 925 asks a second in the record's ten rounds of three seconds (the section "The asking loop at two grains,
/// ten rounds of three seconds"),
/// which is about 0.37 milliseconds of CPU per second and 458 asks and 0.185 milliseconds in one deadline,
/// because a `sleep` of a millisecond really takes a little longer than a millisecond.
/// The control `the_grain_spends_the_cpu_per_second_the_record_says` holds the nominal figures,
/// and says so.
/// A tenfold longer pause would save the difference between the two grains,
/// about 0.36 milliseconds of CPU per second of waiting at the grain's own count and 0.33 at the measured rate.
/// What it gives up:
/// a program that ends just after an ask is reported up to one millisecond later,
/// so this is the lag a longer grain would grow and a shorter one would shrink;
/// a measured round's ask took a little longer than the millisecond it asked for,
/// so a program's end is reported up to that much later again.
/// The way not taken is the ten milliseconds above:
/// it delays that report ten times as far to save a third of a millisecond of CPU per second.
/// Its own record is `doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md`.
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_GRAIN_OF_A_PROGRAM_THAT_CLOSED_ITS_PIPES = 1;
/// ```
pub(in crate::toolchain) const THE_GRAIN_OF_A_PROGRAM_THAT_CLOSED_ITS_PIPES: Duration = Duration::from_millis(1);

/// What:
/// Reads `pipe` to its end and answers the bytes it gave,
/// standing in for none when the read failed.
/// Why:
/// A read that failed leaves the bytes already read,
/// which are what the program printed before the failure,
/// and a reader that stopped the whole command for its own error would turn a program's answer into this command's fault.
/// In TS you'd write (pseudocode):
/// ```ts
/// function readToTheEnd(pipe: Readable): number[] { const bytes = []; try { pipe.readAll(bytes); } catch {} return bytes; }
/// ```
fn read_to_the_end(mut pipe: impl Read) -> Vec<u8> {
    let mut bytes: Vec<u8> = Vec::new();
    let _ = pipe.read_to_end(&mut bytes);
    return bytes;
}

/// What:
/// Counts one reader as finished and wakes the wait.
/// Why:
/// Each reader is one pipe's end,
/// and the wait is over when both have counted themselves,
/// so the second one is what takes the waiting side on.
/// In TS you'd write (pseudocode):
/// ```ts
/// function countAFinishedReader(ended: {readers: number}, woke: Condvar): void { ended.readers += 1; woke.notifyAll(); }
/// ```
fn count_a_finished_reader(
    ended: &Mutex<u8>,
    woke: &Condvar,
) {
    let mut finished = ended
        .lock()
        .unwrap_or_else(|poisoned| return poisoned.into_inner());
    *finished += 1;
    drop(finished);
    woke.notify_all();
}

/// What:
/// Whether the deadline `request` carries has passed since `started`,
/// read from the clock `now` hands in.
/// Why:
/// The rule about a late answer is stated in one place,
/// so the wait's two moments and the pause after a program closed its pipes all decide it the same way;
/// a request with no deadline never has passed it.
/// In TS you'd write (pseudocode):
/// ```ts
/// function theDeadlinePassed(request: RunRequest, started: Instant, now: Instant): boolean { return request.deadline !== undefined && now - started >= request.deadline; }
/// ```
fn the_deadline_passed(
    request: &RunRequest,
    started: Instant,
    now: Instant,
) -> bool {
    return request
        .deadline
        .is_some_and(|deadline| return now.duration_since(started) >= deadline);
}

/// What:
/// Ends the program at its deadline,
/// waits `THE_BOUND_ON_ENDING_A_PROGRAM` for the system to report it gone,
/// and answers a result that carries the wait's length,
/// how the program ended,
/// and neither stream.
/// Why:
/// An ended question is not an answer:
/// the status of a stopped program is no answer's exit code,
/// and what it printed before the deadline is not what it would have answered,
/// so both streams are left empty and the caller says the parts could not be read.
/// The wait is what leaves no zombie behind,
/// and the deadline ends the one program this command started and nothing else.
/// The wait is bounded because a stop is a request and not a fact:
/// a program in an uninterruptible wait inside the kernel acts on no signal until the call it is inside returns,
/// and a wait for such a program with no bound is the silence this whole deadline exists to prevent.
/// What the bound costs when it runs out is one process this command no longer waits for:
/// it ends when the kernel's call returns,
/// and the sentence a person reads says so.
/// In TS you'd write (pseudocode):
/// ```ts
/// function endTheProgramAtItsDeadline(child, started, now): TheProgramsAnswer { try { child.kill(); } catch {} const stopSent = now(); const end = waitForTheSystemToReportItGone(child, THE_BOUND_ON_ENDING_A_PROGRAM, now); return { output: { status: end.status ?? killedByNine, stdout: [], stderr: [] }, end }; }
/// ```
pub(in crate::toolchain) fn end_the_program_at_its_deadline(
    child: &mut Child,
    started: Instant,
    now: &dyn Fn() -> Instant,
) -> std::io::Result<TheProgramsAnswer> {
    // What:
    // the attempt to end the program,
    // whose refusal is dropped.
    // Why:
    // A program that ended between the deadline and this line answers a refusal here,
    // and that is not a failure of this command:
    // the wait below reads the status it already gave.
    // In TS you'd write (pseudocode):
    // ```ts
    // try { child.kill(); } catch { /* it ended first; its status is read below */ }
    // ```
    let _ = child.kill();
    // What:
    // the moment this command asked the program to end,
    // which is where the bound on that request is measured from.
    // Why:
    // A person's wait is the deadline plus however long the stop took to be answered,
    // and the sentence gives both figures from one moment.
    // In TS you'd write (pseudocode):
    // ```ts
    // const asked = now();
    // ```
    let asked: Instant = now();
    // What:
    // the status the system gave within the bound,
    // or nothing when the program was still there at it.
    // Why:
    // The bound is the whole point: without one this call waited for as long as the kernel held the program,
    // with nothing printed, which is exactly the silence the deadline was added to end.
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = waitForTheSystemToReportItGone(child, THE_BOUND_ON_ENDING_A_PROGRAM, now);
    // ```
    let status: Option<ExitStatus> = wait_for_the_system_to_report_it_gone(
        child,
        THE_BOUND_ON_ENDING_A_PROGRAM,
        now,
        asked,
    )?;
    // What:
    // how long the wait lasted,
    // read from the clock handed in,
    // which is what the failure sentence says to a person.
    // Why:
    // The bound is what the code asked for and the wait is what happened,
    // and the sentence has to give the second.
    // In TS you'd write (pseudocode):
    // ```ts
    // const waited = now() - started;
    // ```
    let waited: Duration = now().duration_since(started);
    // What:
    // the status this answer carries,
    // which is the one the system gave when it gave one,
    // and otherwise the death by the signal this command sent,
    // which is what the system will report when the program's call returns.
    // Why:
    // `Output` has no room for "no status yet",
    // and a made-up success would be read as one by any caller that forgot to look at the end.
    // A death by `SIGKILL` gives no exit code,
    // which is a failure in every caller here,
    // and it is the state the program really is in: stopped and not yet gone.
    // In TS you'd write (pseudocode):
    // ```ts
    // const carried = status ?? ExitStatus.from('killed by SIGKILL');
    // ```
    let carried: ExitStatus = match status {
        Some(given) => given,
        None => ExitStatus::from_raw(THE_NUMBER_OF_SIGKILL),
    };
    // What:
    // the two stopped states,
    // one with a status the system gave inside the bound,
    // and one without.
    // Why:
    // The failure sentence adds its clause about a program that may still be running on the second alone.
    // In TS you'd write (pseudocode):
    // ```ts
    // const end = status !== undefined ? { kind: 'stopped-at-the-deadline', waited } : { kind: 'still-running-after-the-stop', waited, stoppedFor: now() - asked };
    // ```
    let end: TheEndOfAProgram = match status {
        Some(_) => TheEndOfAProgram::StoppedAtTheDeadline(waited),
        None => TheEndOfAProgram::StillRunningAfterTheStop {
            at_the_deadline_after: waited,
            stopped_for: now().duration_since(asked),
        },
    };
    return Ok(TheProgramsAnswer {
        output: Output {
            status: carried,
            stdout: Vec::new(),
            stderr: Vec::new(),
        },
        end,
    });
}

/// What:
/// Asks the system whether `child` has gone,
/// `bound` after `asked`,
/// and answers its status when it has.
/// Why:
/// This is the bound on ending a program,
/// in one place so the loop that honours it and the sentence that reports it read the same figure;
/// the asking rather than the blocking wait is what makes the bound expressible at all.
/// What it does not do is end the program or reap its pipes:
/// the caller has already sent the stop,
/// and a reader still holds each pipe,
/// so this waits for the system's record of the program and nothing else.
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForTheSystemToReportItGone(child, bound, now, asked): ExitStatus | undefined { for (;;) { if (now() - asked >= bound) return undefined; const status = child.tryWait(); if (status !== undefined) return status; sleep(THE_GRAIN_OF_A_PROGRAM_THAT_CLOSED_ITS_PIPES); } }
/// ```
fn wait_for_the_system_to_report_it_gone(
    child: &mut Child,
    bound: Duration,
    now: &dyn Fn() -> Instant,
    asked: Instant,
) -> std::io::Result<Option<ExitStatus>> {
    loop {
        // What:
        // whether the bound has run out,
        // read from the clock handed in before the system is asked about the program,
        // which a control moves instead of sleeping for a second.
        // Why:
        // The bound is what keeps this wait from being the unbounded one it replaces,
        // and it stands before the ask so that a clock which has already spent it answers at once
        // rather than after one more ask.
        // That order is what makes the control of the state
        // `a_program_the_stop_does_not_end_is_reported_after_the_bound_and_never_waited_for`
        // deterministic: with this clock the bound has run out before the first ask,
        // so the control holds the shipped wait and never the question of whether the kernel had
        // already reaped the program it stopped.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (now() - asked >= bound) return undefined;
        // ```
        if now().duration_since(asked) >= bound {
            return Ok(None);
        }
        if let Some(given) = child.try_wait()? {
            return Ok(Some(given));
        }
        std::thread::sleep(THE_GRAIN_OF_A_PROGRAM_THAT_CLOSED_ITS_PIPES);
    }
}

/// What:
/// Waits until both readers have reached the end of their pipes,
/// for at most `bound` when one is given,
/// and answers whether they had.
/// Why:
/// The two waits in `wait_for_the_program` are the same question with and without a bound,
/// and the answer is what decides whether the one line is printed or the program is ended;
/// a bound of `None` is the wait that has no end and no deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitUntilThePipesEnded(ended:
/// { readers:
/// number },
/// woke:
/// Condvar,
/// bound?:
/// number):
/// boolean
/// ```
fn wait_until_the_pipes_ended(
    ended: &Mutex<u8>,
    woke: &Condvar,
    bound: Option<Duration>,
) -> bool {
    // What:
    // the two pipes' readers,
    // counted,
    // held by the wait until both have counted themselves.
    // Why:
    // The count is the condition the wake-up names,
    // so it is read under the same lock the readers count under.
    // In TS you'd write (pseudocode):
    // ```ts
    // const readers = ended.lock();
    // ```
    let readers = ended
        .lock()
        .unwrap_or_else(|poisoned| return poisoned.into_inner());
    if let Some(bounded) = bound {
        // What:
        // the count after waiting at most `bounded`,
        // either because both readers ended or because the bound passed.
        // Why:
        // The two outcomes are told apart by the count itself,
        // which is what the caller decides on.
        // In TS you'd write (pseudocode):
        // ```ts
        // const after = woke.waitTimeoutWhile(readers, bounded, (count) => count < 2);
        // ```
        let (after, _timeout) = woke
            .wait_timeout_while(readers, bounded, |count| return *count < 2)
            .unwrap_or_else(|poisoned| return poisoned.into_inner());
        return *after >= 2;
    }
    // What:
    // the count once both readers have ended,
    // which is the wait no deadline ends.
    // Why:
    // A program the caller keeps no deadline for is waited for however long it needs.
    // In TS you'd write (pseudocode):
    // ```ts
    // const after = woke.waitWhile(readers, (count) => count < 2);
    // ```
    let after = woke
        .wait_while(readers, |count| return *count < 2)
        .unwrap_or_else(|poisoned| return poisoned.into_inner());
    return *after >= 2;
}

/// What:
/// Writes one line about a wait to standard error,
/// which is where this program's messages about what it is doing belong.
/// Why:
/// The reports go to standard output and the wait is not part of one,
/// so a reader piping the report nowhere sees the line and a parser of the report does not.
/// The line is a courtesy and not the command's result,
/// so it goes through the crate's notice writer,
/// which drops a write the stream refuses:
/// `0.2.7-alpha.20` wrote it with `eprintln!`,
/// and a full or broken standard error then ended the whole install with `SIGABRT`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sayOnStandardError(line: string): void { say(line); }
/// ```
fn say_on_standard_error(line: &str) {
    crate::notices::say(line);
}

/// What:
/// The seam:
/// something that can start a program and report what it did.
/// Why:
/// `&self` and not `&mut self` so one runner is shared by every provider;
/// the fake records through interior
///           mutability.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Runner { run(request: RunRequest): RunOutcome }
/// ```
pub trait Runner {
    /// Starts the program,
    /// waits for it and reports the outcome.
    fn run(
        &self,
        request: &RunRequest,
    ) -> RunOutcome;
}

/// The real runner:
/// `std::process::Command` with captured output and no standard input.
#[derive(Clone, Copy, Debug, Default)]
pub struct ProcessRunner;

/// Implements `Runner` for `ProcessRunner`.
impl Runner for ProcessRunner {
    /// What:
    /// Starts the program with captured output,
    /// says one line on standard error when the wait for its answer passes `A_WAIT_LONGER_THAN_ORDINARY`,
    /// and ends the program when the request's deadline passes.
    /// Why:
    /// The line names a wait a person would otherwise not see;
    /// the deadline is the one thing that ends a wait,
    /// and only a request that carries one is ever ended.
    fn run(
        &self,
        request: &RunRequest,
    ) -> RunOutcome {
        let mut command: Command = Command::new(&request.command);
        command.args(&request.args);
        command.stdin(Stdio::null());
        command.stdout(Stdio::piped());
        command.stderr(Stdio::piped());
        if let Some(env) = &request.env {
            command.env_clear();
            command.envs(env);
        }
        if let Some(directory) = &request.cwd {
            command.current_dir(directory);
        }
        // What: the started program, or the failure to start it.
        // Why: `spawn` and the wait below are two steps here where `output` was one,
        //  so a child that has not answered can be named while the caller still waits for it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const started = command.spawn();
        // ```
        let child: Child = match command.spawn() {
            Ok(started) => started,
            Err(error) => {
                return RunOutcome {
                    stdout: String::new(),
                    stderr: format!("cannot start {}: {error}", request.command),
                    code: 1,
                    // A program that never started was never waited for,
                    // so no deadline ended it.
                    end: TheEndOfAProgram::EndedOnItsOwn,
                };
            }
        };
        return match wait_for_the_program(
            child,
            request,
            A_WAIT_LONGER_THAN_ORDINARY,
            &say_on_standard_error,
            &Instant::now,
        ) {
            // What:
            // the answer,
            // or the fact that this command ended the program at its deadline.
            // Why:
            // The two are different results for the caller:
            // an ended program has no status and no streams to read,
            // and only the field saying how it ended says so.
            // In TS you'd write (pseudocode):
            // ```ts
            // const answer = waitForTheProgram(...); return { stdout: decode(answer.output.stdout), stderr: decode(answer.output.stderr), code: answer.output.status?.code ?? 1, end: answer.end };
            // ```
            Ok(answer) => RunOutcome {
                stdout: String::from_utf8_lossy(&answer.output.stdout).to_string(),
                stderr: String::from_utf8_lossy(&answer.output.stderr).to_string(),
                code: answer.output.status.code().unwrap_or(1),
                end: answer.end,
            },
            Err(error) => RunOutcome {
                stdout: String::new(),
                stderr: format!("cannot start {}: {error}", request.command),
                code: 1,
                end: TheEndOfAProgram::EndedOnItsOwn,
            },
        };
    }
}

/// What:
/// The environment tool installs run with:
/// the whole given environment,
/// `HOME` set to the scope's home,
/// and
///           `PATH` led by the scope's exposure,
/// toolchain,
/// cargo,
/// uv,
/// pnpm and npm bin directories.
/// Why:
/// `cargo binstall`,
/// `pnpm add --global` and `uv tool install` find each other and the freshly installed
///           tools through `PATH`,
/// and must write into the scope's home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function toolchainPathEnv(scope: Scope, env: EnvMap): Record<string, string>
/// ```
pub fn toolchain_path_env(
    scope: &Scope,
    env: &EnvMap,
) -> BTreeMap<String, String> {
    let mut merged: BTreeMap<String, String> = env.all().clone();
    merged.insert("HOME".to_string(), scope.home.to_string_lossy().to_string());
    let mut directories: Vec<PathBuf> = manager_native_bin_dirs(scope, env);
    if let Some(existing) = env.get("PATH") {
        directories.extend(std::env::split_paths(existing));
    }
    let joined: String = match std::env::join_paths(&directories) {
        Ok(path) => path.to_string_lossy().to_string(),
        // A directory name holding the separator cannot be joined; fall back to the inherited PATH alone.
        Err(_) => env.get("PATH").unwrap_or("").to_string(),
    };
    merged.insert("PATH".to_string(), joined);
    return merged;
}

/// What:
/// The environment `pnpm` runs with:
/// the toolchain environment with `PNPM_HOME` set to the physical spelling of the pnpm home,
/// and that home's `bin` directory first on `PATH` in the same spelling.
/// Why:
/// pnpm links a global package relative to the spelling of its home,
/// so a home reached through a symbolic link makes `pnpm add --global` write links `pnpm list --global` cannot read,
/// and pnpm refuses a global bin directory that `PATH` holds in another spelling than `PNPM_HOME`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function pnpmEnv(scope: Scope, env: EnvMap): Record<string, string>
/// ```
pub fn pnpm_env(
    scope: &Scope,
    env: &EnvMap,
) -> BTreeMap<String, String> {
    let mut merged: BTreeMap<String, String> = toolchain_path_env(scope, env);
    let physical_home: PathBuf = physical_pnpm_home(env, &scope.home);
    let mut directories: Vec<PathBuf> = vec![physical_home.join("bin")];
    if let Some(existing) = merged.get("PATH") {
        directories.extend(std::env::split_paths(existing));
    }
    // A directory name holding the separator cannot be joined; the toolchain PATH then stands as it was.
    if let Ok(path) = std::env::join_paths(&directories) {
        merged.insert("PATH".to_string(), path.to_string_lossy().to_string());
    }
    merged.insert(
        "PNPM_HOME".to_string(),
        physical_home.to_string_lossy().to_string(),
    );
    return merged;
}
