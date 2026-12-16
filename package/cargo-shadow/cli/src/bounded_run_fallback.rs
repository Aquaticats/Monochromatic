//! What:
//! The run of one call and the fallback a refused scope deadline ends it in:
//! choosing the containment,
//! running the command inside it,
//! and running it once more in a process group of its own when the manager refused the deadline a scope is given.
//! Why:
//! Split out of `bounded_run.rs`,
//! which starts and stops the child it runs,
//! to keep that file under the code-line limit.
//! The retry is what makes the deadline safe to send to any manager:
//! a host whose scopes take no `RuntimeMaxSec=` refuses the scope instead of ignoring the property,
//! and the refusal is read from the launcher's own words (`bounded_run_deadline_refusal`),
//! so no run pays a question first and every run of such a host still runs its command.
//! The words are never enough:
//! a launcher and the command it starts write on one standard error,
//! so a command that prints those words would be run twice,
//! and the retry stands only where the start's own mark shows that no command was reached
//! (`scope_start_mark`).
//! A start that cannot be read is not repeated:
//! it ends with the first start's status and one line saying so.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // bounded_run_fallback.ts: runBounded(command, input, bound, cleanEnvironment)
//! ```

/// What:
/// `use std::process::{Command, Output};` imports the builder of a child process and the output a finished one leaves.
/// Why:
/// The run is handed a command to start and answers what it printed and how it ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Command and Output from node:child_process
/// ```
use std::process::{
    Command,
    Output,
};

/// What:
/// `use std::time::{Duration, Instant};` imports a span and a reading of the monotonic clock.
/// Why:
/// The retry is given what is left of the call's bound,
/// and that is the difference between two readings of one clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date.now() and a number of milliseconds
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
/// `use crate::bounded_run::{Bound, OneAttempt, RunError, run_once};` imports the bound of a call,
/// what one attempt leaves,
/// the error it answers,
/// and the one attempt the run is made of.
/// Why:
/// This module decides how many attempts a call makes,
/// and each of them is `run_once`;
/// what an attempt leaves is read here before a second one is made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Bound, OneAttempt, RunError, runOnce } from 'crate/bounded_run';
/// ```
use crate::bounded_run::{
    Bound,
    OneAttempt,
    RunError,
    run_once,
};
/// What:
/// `use crate::bounded_run_containment::{Containment, contain, weaker};` imports the containment,
/// and the two ways it is chosen:
/// discovery,
/// and the weaker path a missing capability is given.
/// Why:
/// The first attempt runs inside what discovery chose,
/// and a refused deadline runs in the weaker containment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Containment, contain, weaker } from 'crate/bounded_run_containment';
/// ```
use crate::bounded_run_containment::{
    Containment,
    contain,
    weaker,
};
/// What:
/// `use crate::control_group::GroupUnavailable;` imports the missing capability in words that name it.
/// Why:
/// A manager that refuses the deadline is one more capability a host may lack,
/// and it reaches the weaker path the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // interface GroupUnavailable { reason: string; stopsTheCall: boolean }
/// ```
use crate::control_group::GroupUnavailable;
/// What:
/// `use crate::scope_start_mark::StartVerdict;` imports what the end of a start shows about the command.
/// Why:
/// Only a start shown not to have reached the command may be repeated,
/// so the decision this module makes is a comparison with that enum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StartVerdict } from 'crate/scope_start_mark';
/// ```
use crate::scope_start_mark::StartVerdict;

/// What:
/// `pub(crate) fn run_bounded(command, input, bound, clean_environment) -> Result<Output, RunError>` is the run itself:
/// it chooses the containment,
/// runs the command once inside it,
/// and runs it once more in a process group of its own when the manager refused the scope's deadline.
/// Why:
/// See `output_within`.
/// The retry is what makes the deadline safe to send to any manager:
/// a host whose scopes take no `RuntimeMaxSec=` refuses the scope instead of ignoring the property,
/// and its refusal is read here rather than asked for beforehand,
/// so no run pays a question and every run of such a host still runs its command.
/// What the retry rests on:
/// not the words,
/// which a command can print too,
/// but the start's mark,
/// which only the program this tool puts between the launcher and the command can write
/// (`scope_start_mark`).
/// A start whose mark is gone with no byte is a launcher that never reached the command;
/// a mark that arrived is the command running,
/// whose own result then stands;
/// and a mark that cannot be read is not told,
/// so the command is not started again and the line says which of these happened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runBounded(command: Command, input: Buffer | undefined, bound: Bound, cleanEnvironment: boolean): Output  // throws RunError
/// ```
pub(crate) fn run_bounded(
    command: &mut Command,
    input: Option<&[u8]>,
    bound: &Bound,
    clean_environment: bool,
    quiet: Option<Duration>,
) -> Result<Output, RunError> {
    // What:     `contain` answers the containment the run is given, and `?` gives the caller the refusal instead, which is the
    //           route no wait of this tool ends.
    // Why:      A refused route stops the run before anything is started, so no program writes a file behind another unit's stop.
    //           A process that already met a manager refusing the deadline is given the weaker path here without a second start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const containment: Containment = contain()  // throws RunError
    // ```
    let containment: Containment = contain()?;
    // What:     `began` is the moment this call started, and the retry below is given what is left of the bound because of it.
    // Why:      A call's bound is the whole call's, so a second attempt inside it may not spend a second bound as well.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const began = Date.now()
    // ```
    let began: Instant = Instant::now();
    // What:     `first` is the run inside that containment, and `?` is not used on it: a refusal of the deadline has to be read
    //           before it is reported as the run's result.
    // Why:      A launcher that refused the deadline left no program behind, so its output is not the run's output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = runOnce(command, input, bound, cleanEnvironment, containment)
    // ```
    let first: Result<OneAttempt, RunError> = run_once(
        command,
        input,
        bound,
        clean_environment,
        quiet,
        &containment,
    );
    // What:     `words` is the manager's refusal of this call's deadline read out of that run's output, and only a scope has a
    //           deadline to refuse.
    // Why:      A run that already went on in a process group started no launcher, so there is nothing to read.
    //           The property this call gave the launcher is handed in with the output, so the launcher's own sentence is held
    //           against the deadline this call derived and not against any sentence that looks like it.
    //           These are words and nothing more: what they mean about the command is decided by the mark (`crate::scope_start_mark`),
    //           since the launcher and the command write on one standard error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = first.ok && containment.kind === 'scope'
    //   ? theDeadlinesRefusal(first.value.output.status, first.value.output.stderr, runtimeMaxProperty(bound.scopeRuntimeMax()))
    //   : undefined
    // ```
    let words: Option<String> = match (&containment, &first) {
        (
            Containment::Scope {
                ..
            },
            Ok(attempt),
        ) => crate::bounded_run_deadline_refusal::the_deadlines_refusal(
            &attempt.output.status,
            &attempt.output.stderr,
            &crate::control_group::runtime_max_property(bound.scope_runtime_max()),
        ),
        _ => None,
    };
    // What:     `Some(matched)` means the error output contains a possible refusal. Only a start the mark shows
    //           never to have reached the command may be repeated.
    // Why:      A command that prints the launcher's words is the case this whole reading exists for:
    //           its start is `Ran`, so its own exit status and its own words are the run's answer, and a second start is what a
    //           person must not get.
    //           A start whose mark cannot be read is `Unknown`: the words may be the command's, so the command may have run, and it
    //           is not started again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (words === undefined) return first.map((attempt) => attempt.output)
    // const attempt = first.value
    // if (attempt.start !== StartVerdict.DidNotRun) { print the line; return attempt.output }
    // ```
    let Some(matched) = words else {
        return first.map(|answered| return answered.output);
    };
    let attempt: OneAttempt = first?;
    if attempt.start != StartVerdict::DidNotRun {
        // What:     `line` is the one line that says what the words meant, what the start shows, and what a person can do.
        // Why:      The command's own answer is the run's answer here, and the line is what keeps a person from reading the refuse
        //           words as this tool's refusal to run their command.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const line = theLineOfAStartNotRunAgain(attempt.start, matched, bound.rerun)
        // ```
        let line: String = crate::scope_start_mark::the_line_of_a_start_not_run_again(
            attempt.start,
            &matched,
            &bound.rerun,
        );
        // A test reads the very line the run prints, so a control does not format a text of its own (TAE).
        #[cfg(test)]
        crate::bounded_run::trace_text(format!("start not run again {line}"));
        eprintln!("{line}");
        return Ok(attempt.output);
    }
    // What:     Name the refusal only after the pipe ended without a start byte.
    // Why:      This reason is also remembered for later commands in this process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reason = `systemd-run refused the scope deadline before the command started. ${matched}`
    // ```
    let reason: String =
        format!("systemd-run refused the scope deadline before the command started. {matched}");
    crate::bounded_run_deadline_refusal::remember_the_deadline_refusal(&reason);
    let fallback: Containment = weaker(GroupUnavailable {
        reason,
        stops_the_call: false,
    });
    // What:     `left` is the span the first attempt did not use, and `retry` is that span with the same words as the call's bound.
    // Why:      The second attempt is inside the same call, so the caller's bound covers both:
    //           a span already spent is not given again, and a call whose bound is gone ends at once as timed out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const left = Math.max(0, bound.limit - (Date.now() - began))
    // const retry = { ...bound, limit: left }
    // ```
    let left: Duration = bound.limit.saturating_sub(began.elapsed());
    // What:     `left.is_zero()` ends the call here, before a second start, with the timeout the exhausted bound is.
    // Why:      `run_once` starts its child before it looks at the clock, so a retry with no span left would run the
    //           command and only then end it: a call whose bound is gone may not start its program at all.
    //           This is the one race a run cannot lose: the first attempt only answers the refusal when its launcher
    //           exited before the deadline the wait loop checks, so the span left is zero only when that exit and that
    //           check fell within one poll of each other, and no control stages that window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (left === 0) throw { timedOut: true, what: bound.what, limit: bound.limit, rerun: bound.rerun }
    // ```
    if left.is_zero() {
        return Err(RunError::TimedOut {
            what: bound.what.clone(),
            limit: bound.limit,
            rerun: bound.rerun.clone(),
            waited_for: None,
        });
    }
    let retry: Bound = Bound {
        limit: left,
        what: bound.what.clone(),
        rerun: bound.rerun.clone(),
    };
    return run_once(command, input, &retry, clean_environment, quiet, &fallback)
        .map(|retried| return retried.output);
}
