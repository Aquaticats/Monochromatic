//! What:
//!     Runs one `beam vm new` call that its deadline and an ending signal can end.
//! Why:
//!     A create that is stopped must first remove the machine Beam may have made,
//! and the call answers with what it wrote before its deadline.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/beam/runner.ts with an abort signal.
//! ```

/// Import who asked for this command and its ending request.
/// What:
///     `WhoAsked` holds the caller's environment,
/// working folder and ending request.
///     Its sibling is the library's `AskedToEnd`,
/// which holds the ending request alone.
/// Why:
///     This provider still reads this process's value until it takes the caller's,
/// and the call it starts needs that value's ending request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import one program call's streams,
/// status and deadline flag.
/// What:
///     `ProgramAnswer` holds the exit status when the program ended by itself,
///     both streams and whether its deadline stopped it.
///     Its sibling is the streaming answer that carries bounded tails.
/// Why:
///     The create flow words its failures from this same answer type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BeamAnswer } from './backend/beam-command-runner.ts';
/// ```
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::{
    ProgramAnswer,
    answer_from_result,
};

/// Import the shared run that ends time and a signal end the same way.
/// What:
///     `run_program_ending_on_a_signal` starts one program and answers its kept output and the ending signal.
///     Its sibling is today's `runBeam` with an abort signal.
/// Why:
///     A stopped create ends the whole tree the same way every command does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runProgramEndingOnASignal } from '../ending-a-started-program/running-a-program-that-ends-on-a-signal.ts';
/// ```
use crate::ending_a_started_program::running_a_program_that_ends_on_a_signal::run_program_ending_on_a_signal;

/// Run one `beam vm new` call with today's words and a deadline that a signal can also end.
/// What:
///     `pub(crate) fn run_beam_new(executable, leading, args, deadline_ms)` starts the configured Beam command
///     with `--no-input --json` before this call's words,
///     and answers its answer,
///     or nothing when an ending signal stopped the call.
///     Its sibling is today's `runBeam` with an abort signal.
/// Why:
///     A create can be interrupted during its one long call and still remove the machine Beam made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runBeamNew(executable, leading, args, deadlineMs): Promise<BeamAnswer | undefined> { ... }
/// ```
pub(crate) fn run_beam_new(
    executable: &str,
    leading: &[String],
    args: &[String],
    deadline_ms: u64,
) -> Result<Option<ProgramAnswer>, std::io::Error> {
    // What: this call's words after today's fixed Beam options,
    // which every Beam call carries before its own words.
    // Why:  the shared run takes leading words and this call's words separately.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = ['--no-input', '--json', ...args];
    // ```
    let mut words: Vec<&str> = Vec::with_capacity(args.len() + 2);
    words.push("--no-input");
    words.push("--json");
    for arg in args {
        words.push(arg.as_str());
    }
    // What: the shared wait's answer, or the operating system's start error.
    // Why:  the deadline and the ending signal end the tree the one way every caller shares.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = await runProgramEndingOnASignal(executable, leading, words, deadlineMs);
    // ```
    let found = run_program_ending_on_a_signal(
        &WhoAsked::of_this_process(),
        executable,
        leading,
        words.as_slice(),
        deadline_ms,
    )?;
    if found.signal.is_some() {
        // What: the nothing variant of `Option`, because an ending signal stopped the call.
        // Why:  a stopped create ignores the answer and leaves cleanup to the create flow.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return Ok(Option::None);
    }
    // What: the present variant wrapping the finished or deadline-ended call's answer,
    // the tail expression.
    // Why:  today's timeout answer quotes the partial words the command wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return answerFromResult(executable, found.result, found.timedOut);
    // ```
    return Ok(Some(answer_from_result(
        executable,
        found.result,
        found.timed_out,
    )));
}

/// What:
///     The control of a create call that never answers.
/// Why:
///     The deadline and its sentence are shown without waiting out the real five minutes.
#[cfg(test)]
#[path = "beam_new_call_tests.rs"]
mod tests;
