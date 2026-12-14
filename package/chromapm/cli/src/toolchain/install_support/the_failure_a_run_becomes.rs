//! What:
//! What a program that did not succeed turns into:
//! the sentence naming the step and the tool (`failed_step`),
//! the run that turns a program this command ended at its deadline into its own failure
//! and any other non-zero exit into `failed_step` (`run_checked`),
//! and the long sentence a question ended at its deadline becomes (`the_deadline_failure`).
//! Why:
//! Every installer reports a failure the same way,
//! so a person reading the sync report always sees which tool and which step failed,
//! and a program this command had to end is kept apart from one that refused on its own:
//! a reader who took the first for the second would read a status the program never gave.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-failure-a-run-becomes.ts
//! export function failedStep(what: string, toolId: string, outcome: RunOutcome): ToolchainError
//! export function runChecked(ctx: Context, request: RunRequest, what: string, toolId: string): RunOutcome;  // throws
//! export function theDeadlineFailure(request: RunRequest, end: TheEndOfAProgram): ToolchainError
//! ```

/// Imports `Duration` from `std::time`,
/// a length of time,
/// whose siblings a reader might expect are the bare numbers of seconds or milliseconds a C API uses.
use std::time::Duration;

/// Imports `Context` from the toolchain context module,
/// the bundle of seams a run is started through.
use super::super::context::Context;
/// Imports `ToolchainError` from the toolchain error module,
/// the failure every sentence here builds.
use super::super::error::ToolchainError;
/// Imports the request,
/// the outcome,
/// the state a program ends in,
/// and the slowest honest answer the deadline rests on,
/// which the deadline's sentence quotes as a ratio.
use super::super::runner::{
    RunOutcome,
    RunRequest,
    THE_SLOWEST_HONEST_ANSWER_MEASURED,
    TheEndOfAProgram,
};

/// What:
/// The error text for a program that failed:
/// what was being done,
/// for which tool,
/// and what the program said.
/// Why:
/// Every installer reports failures the same way,
/// so a person reading the sync report always sees the tool and the tool's own message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function failedStep(what: string, tool: string, outcome: RunOutcome): ToolchainError
/// ```
pub fn failed_step(
    what: &str,
    tool_id: &str,
    outcome: &RunOutcome,
) -> ToolchainError {
    return ToolchainError::failure(format!(
        "{what} failed for {tool_id}: {}",
        outcome.failure_text()
    ));
}

/// Runs a request and turns a non-zero exit into a `failed_step` error naming `what` and the tool.
/// A program this command ended at its deadline is a failure of its own:
/// see `the_deadline_failure`.
pub fn run_checked(
    ctx: &Context,
    request: &RunRequest,
    what: &str,
    tool_id: &str,
) -> Result<RunOutcome, ToolchainError> {
    let outcome: RunOutcome = ctx.run(request);
    // What:
    // the two ways a run can end without an answer:
    // the program this command ended at its deadline,
    // and one that failed on its own.
    // Why:
    // An ended program's status is a signal's,
    // not the refusal its caller would read,
    // so it has to be reported as the deadline's own failure rather than as what the program said.
    // In TS you'd write (pseudocode):
    // ```ts
    // if (outcome.end.theDeadlineEndedIt()) throw theDeadlineFailure(request, outcome.end); if (!outcome.succeeded()) throw failedStep(what, toolId, outcome);
    // ```
    if outcome.end.the_deadline_ended_it() {
        return Err(the_deadline_failure(request, &outcome.end));
    }
    if !outcome.succeeded() {
        return Err(failed_step(what, tool_id, &outcome));
    }
    return Ok(outcome);
}

/// What:
/// The failure a question becomes when this command ended the program at its deadline:
/// which question it was,
/// how long it waited,
/// that the toolchain's parts could not be read,
/// whether the stop itself was answered,
/// where the bound comes from,
/// and what a person can do next.
/// Why:
/// The two read-only `rustup` questions end at a deadline,
/// and the sentence has to keep their ending apart from an answer:
/// a reader who took it for "the toolchain holds nothing" would believe a state nobody observed,
/// and a reader who did not know the bound came from ordinary answers would take a slow machine for a missing toolchain.
/// A stop the kernel did not act on is a third state again,
/// and a sentence that promised the program ended would be false exactly when a person most needs to know why nothing came back.
/// The measurement is named as one taken for this release,
/// on one machine and on a date,
/// because a sentence that said "on this machine" claimed the figures described the reader's own.
/// In TS you'd write (pseudocode):
/// ```ts
/// function theDeadlineFailure(request: RunRequest, end: TheEndOfAProgram): ToolchainError { return failure(`\`${request.line()}\` was still running ${seconds(end.waited())} s after this command started it,
/// ...`); }
/// ```
pub fn the_deadline_failure(
    request: &RunRequest,
    end: &TheEndOfAProgram,
) -> ToolchainError {
    // What:
    // how long this command waited before its deadline ended the wait,
    // which the sentence gives to a person.
    // Why:
    // The figure is a fact of the run and not of the request,
    // so it comes from the end and not from the bound.
    // In TS you'd write (pseudocode):
    // ```ts
    // const waited = end.waited() ?? 0;
    // ```
    let waited: Duration = end.waited().unwrap_or(Duration::ZERO);
    // What:
    // the sentence about the stop itself,
    // which is one of two:
    // the program ended when this command asked,
    // or it was still there when this command stopped asking.
    // Why:
    // The second is the state a bound cannot remove and words can still describe honestly,
    // so the sentence names what the kernel is holding and what ends it.
    // In TS you'd write (pseudocode):
    // ```ts
    // const stopped = end.stillRunningAfterTheStop() ? ' The program was still there ' + seconds(end.stoppedFor()) + ' s after that stop, so this command stopped waiting for the program itself as well: a program the kernel is holding inside a call acts on no signal until that call returns, so it may still be in the process table and ends when that call does.' : '';
    // ```
    let stopped: String = match end {
        TheEndOfAProgram::StillRunningAfterTheStop {
            stopped_for,
            ..
        } => format!(
            " The program was still there {:.1} s after this command asked it to end, so this command stopped \
             waiting for the program itself as well: a program the kernel is holding inside a call acts on no \
             signal until that call returns, so it may still be in the process table and ends when that call does.",
            stopped_for.as_secs_f64()
        ),
        TheEndOfAProgram::EndedOnItsOwn | TheEndOfAProgram::StoppedAtTheDeadline(_) => {
            String::new()
        }
    };
    // What:
    // the bound this command gave the question,
    // which is the length of the wait a person has to compare their machine against.
    // Why:
    // The command waits exactly the bound and then stops,
    // so the bound is what a person compares their machine against,
    // and the wait this command really made is a separate figure the sentence's first number gives.
    // In TS you'd write (pseudocode):
    // ```ts
    // const bound = request.deadline ?? waited;
    // ```
    let bound: Duration = request.deadline.unwrap_or(waited);
    // What:
    // how many times the slowest honest answer measured the bound is,
    // worked out from the two constants so the sentence cannot drift from them.
    // Why:
    // A stranger reading "0.5 s" has no way to know whether that is generous or tight,
    // and the ratio is what makes the figure judgeable against their own machine.
    // In TS you'd write (pseudocode):
    // ```ts
    // const times = Math.round(bound / THE_SLOWEST_HONEST_ANSWER_MEASURED);
    // ```
    let times: u128 = bound.as_micros() / THE_SLOWEST_HONEST_ANSWER_MEASURED.as_micros().max(1);
    return ToolchainError::failure(format!(
        "`{}` gave no answer within {:.1} s of this command starting it, so this command stopped waiting for it, \
         ending it if it was still running, and the toolchain's parts could not be read.{stopped} That is not an answer \
         that the toolchain holds nothing: this command stops rather than act on an answer that never came, so nothing \
         is installed, removed or written down on the strength of it. The bound is {:.1} s because that is about \
         {times} times the slowest of 1,200 ordinary answers these two questions gave in a measurement taken for this \
         release, on one machine, on 2026-11-30, so a machine whose ordinary answers are slower than that one's gets \
         less room than {times} times. A busy machine, the first question after a boot, or a toolchain folder on a \
         network file system can be slower than the measurement was. Run the command again when the machine is \
         quieter, and if the same question still does not answer, run `{}` yourself: what that prints, or the \
         toolchain folders it reads, is then what to look at",
        request.line(),
        waited.as_secs_f64(),
        bound.as_secs_f64(),
        request.line()
    ));
}
