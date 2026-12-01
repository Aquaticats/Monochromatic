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
/// `use crate::bounded_run::{Bound, RunError, run_once, trace};` imports the bound of a call,
/// the error it answers,
/// the one attempt the run is made of,
/// and the trace.
/// Why:
/// This module decides how many attempts a call makes,
/// and each of them is `run_once`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Bound, RunError, runOnce, trace } from 'crate/bounded_run';
/// ```
use crate::bounded_run::{
    Bound,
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
/// The program never ran in that case:
/// both refusals come from the launcher before it becomes the program (`bounded_run_deadline_refusal`).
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
    let first: Result<Output, RunError> = run_once(command, input, bound, clean_environment, &containment);
    // What:     `refused` is the manager's refusal of the deadline read out of that run, and only a scope has a deadline to refuse.
    // Why:      A run that already went on in a process group started no launcher, so there is nothing to read.
    //           The property this call gave the launcher is handed in with the output, so the launcher's own sentence is held
    //           against the deadline this call derived and not against any sentence that looks like it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refused = first.ok && containment.kind === 'scope'
    //   ? theDeadlinesRefusal(first.value.status, first.value.stderr, runtimeMaxProperty(bound.scopeRuntimeMax()))
    //   : undefined
    // ```
    let refused: Option<String> = match (&containment, &first) {
        (Containment::Scope { .. }, Ok(output)) => {
            crate::bounded_run_deadline_refusal::the_deadlines_refusal(
                &output.status,
                &output.stderr,
                &crate::control_group::runtime_max_property(bound.scope_runtime_max()),
            )
        }
        _ => None,
    };
    // What:     `Some(reason)` keeps that reason for the rest of the process, prints the one line of the weaker path, and runs the
    //           command again inside the process group that line promises.
    // Why:      Every run after this one in the same process takes the weaker path without meeting the refusal again, and the
    //           command that never ran is the one the caller asked for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (refused !== undefined) {
    //   rememberTheRefusal(refused)
    //   const fallback = weaker({ reason: refused, stopsTheCall: false })
    //   return runOnce(command, input, bound, cleanEnvironment, fallback)
    // }
    // return first
    // ```
    let Some(reason) = refused else {
        return first;
    };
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
        });
    }
    let retry: Bound = Bound {
        limit: left,
        what: bound.what.clone(),
        rerun: bound.rerun.clone(),
    };
    return run_once(command, input, &retry, clean_environment, &fallback);
}
