//! What:
//! What this command does when a request's deadline passes:
//! it sends the stop,
//! waits `THE_BOUND_ON_ENDING_A_PROGRAM` for the system to report the program gone,
//! and answers an ended question that carries no stream,
//! in the state that says whether the stop was answered.
//! Why:
//! An ended question is not an answer,
//! so both streams are dropped and the state says so,
//! and the wait after the stop is bounded because a stop is a request and not a fact:
//! a program the kernel is holding inside an uninterruptible call acts on no signal until that call returns,
//! and a wait with no bound is the silence the deadline exists to end.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // ending-a-program-at-its-deadline.ts
//! export function theDeadlinePassed(request: RunRequest, started: Instant, now: Instant): boolean;
//! export function endTheProgramAtItsDeadline(child: Child, started: Instant, now: () => Instant): TheProgramsAnswer;
//! ```

/// Imports the extension that builds an exit status from the raw word the system reports,
/// which is how the death by `SIGKILL` is named when there is no status to report.
use std::os::unix::process::ExitStatusExt;
/// Imports what this module uses from `std::process`:
/// the started program it ends and the status the system gives for it.
use std::process::{
    Child,
    ExitStatus,
    Output,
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

/// Imports the two figures this file keeps:
/// the bound on waiting for a stopped program and the pause between its asks.
use super::the_bounds_on_a_wait::{
    THE_BOUND_ON_ENDING_A_PROGRAM,
    THE_GRAIN_OF_A_PROGRAM_THAT_CLOSED_ITS_PIPES,
};
/// Imports what this module uses from `super::the_request_and_what_a_program_answers`.
use super::the_request_and_what_a_program_answers::{
    RunRequest,
    TheEndOfAProgram,
    TheProgramsAnswer,
};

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
pub(super) fn the_deadline_passed(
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
        // deterministic: with that clock the bound has run out before the first ask,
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
