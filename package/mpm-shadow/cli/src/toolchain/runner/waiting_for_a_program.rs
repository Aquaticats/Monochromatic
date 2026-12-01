//! What:
//! The wait for a program's answer:
//! one reader for each of its pipes,
//! the one line that names a wait which has passed its bound,
//! and the deadline that ends a question nobody answered.
//! Why:
//! Both pipes are read while the program runs,
//! because a child blocked on a full pipe never ends;
//! the readers are threads of their own rather than threads the wait must join,
//! because a program this command ended can leave a child of its own holding the pipe open;
//! and the one line exists because a wait with no deadline is otherwise silent,
//! so a stuck run and a working run look alike.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // waiting-for-a-program.ts
//! export function waitForTheProgram(child: Child, request: RunRequest, noticeBound: number, say: (line: string) => void, now: () => Instant): TheProgramsAnswer;
//! ```

/// Imports `Read` from `std::io`,
/// the trait that says a pipe can be read to its end.
use std::io::Read;
/// Imports what this module uses from `std::process`:
/// the started program this wait owns,
/// the exit status it reads once both pipes ended,
/// and the struct those three facts are handed back in.
use std::process::{
    Child,
    ExitStatus,
    Output,
};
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

/// Imports the pause between the asks about a program that closed its pipes.
use super::the_bounds_on_a_wait::THE_GRAIN_OF_A_PROGRAM_THAT_CLOSED_ITS_PIPES;
/// Imports what this file asks of the ending at a deadline:
/// whether one passed, and the ending itself.
use super::ending_a_program_at_its_deadline::{
    end_the_program_at_its_deadline,
    the_deadline_passed,
};
/// Imports what this module uses from `super::the_request_and_what_a_program_answers`.
use super::the_request_and_what_a_program_answers::{
    RunRequest,
    TheEndOfAProgram,
    TheProgramsAnswer,
};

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
pub(super) fn say_on_standard_error(line: &str) {
    crate::notices::say(line);
}
