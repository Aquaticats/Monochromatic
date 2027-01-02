//! What:
//!     Runs one configured program with its words and a deadline that an ending signal also ends.
//! Why:
//!     Beam create and container create both run one long call they must stop and clean up after,
//! and both keep what the call wrote before its deadline.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // create.ts and beam-command-runner.ts: one call with a deadline and an abort signal.
//! ```

/// Import who asked for this command and its ending request.
/// What:
///     `WhoAsked` holds the caller's environment,
///     working folder and ending request.
///     Its sibling is the library's `AskedToEnd`,
/// which holds the ending request alone.
/// Why:
///     A started program gets the caller's environment and working folder,
///     and its wait watches that caller's ending request rather than this process's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the standard-input and stream kinds.
/// What:
///     `Stdio::null` gives the child an empty input and `Stdio::piped` opens a stream.
///     Their sibling `Stdio::inherit` shares one of this process's streams.
/// Why:
///     The call writes its answer on both streams and reads nothing from this process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: spawn(..., { stdio: ['ignore', 'pipe', 'pipe'] }).
/// ```
use std::process::Stdio;

/// Import the process builder that can be given up at a deadline or a signal.
/// What:
///     tokio's `Command` starts a program whose output is awaited.
///     Its sibling `std::process::Command` blocks and knows no deadline.
/// Why:
///     Linux,
/// macOS and Windows give this one call the same meaning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use tokio::process::Command;

/// Import the wait and its answer,
/// shared by every signal-watching call.
/// What:
///     `WaitAnswer` holds the kept output,
///     the deadline flag and the ending signal,
///     and `wait_for_a_started_program_to_end` races the child against its deadline and the signal.
///     Its sibling is today's `runCommandKeepingItsOutput` with an abort signal.
/// Why:
///     Every waiting call ends its tree and keeps its output the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitForAStartedProgramToEnd } from './waiting-for-a-started-program.ts';
/// ```
use super::waiting_for_a_started_program::{
    WaitAnswer,
    wait_for_a_started_program_to_end,
};

/// Run one program with its words,
/// a deadline and the ending signal that may end it first.
/// What:
///     `pub(crate) fn run_program_ending_on_a_signal` starts `executable` with `leading` and `args`
///     in who asked's environment and working folder,
///     gives it no input and reads both output streams,
///     waits with the deadline and who asked's ending signal,
///     and answers the wait's kept output and ending signal,
///     or the operating system's start error.
///     Its sibling is today's `runPodman` with an abort signal.
/// Why:
///     A stopped create kills the call and keeps what it wrote before its deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runProgramEndingOnASignal(who, executable, leading, args, deadlineMs): Promise<WaitAnswer> { ... }
/// ```
pub(crate) fn run_program_ending_on_a_signal(
    who: &WhoAsked,
    executable: &str,
    leading: &[String],
    args: &[&str],
    deadline_ms: u64,
) -> Result<WaitAnswer, std::io::Error> {
    // What: the complete command builder with the executable and its leading words.
    // Why:  the caller's own words follow them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = spawn(executable, [...leading, ...args]);
    // ```
    let mut command: Command = Command::new(executable);
    command.args(leading);
    command.args(args);
    // What: this command's own environment rather than this process's.
    // Why:  a server starts each command's program with that caller's environment.
    command.env_clear();
    command.envs(who.environment_entries().iter());
    // What: this command's working folder when one is known.
    // Why:  relative paths passed to the program resolve against the caller's folder.
    if let Some(folder) = who.working_folder() {
        command.current_dir(folder);
    }
    command.stdin(Stdio::null());
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());
    // What: kill the child if this program drops it.
    // Why:  a panic or early exit must not leave the started program running.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Node kills its child at exit through the abort listener.
    // ```
    command.kill_on_drop(true);
    // What: the runtime that awaits one child and its clock on this thread; `?` returns a failed build's error.
    // Why:  one call needs no worker threads beyond the pipes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // async function main() { ... }
    // ```
    let runtime: tokio::runtime::Runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    return runtime.block_on(async {
        // What: the started child, or the operating system's start error.
        // Why:  its number names the tree to end and its output carries the answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const child = spawn(executable, words);
        // ```
        let child = command.spawn()?;
        // What: the child's process number before its output is awaited.
        // Why:  the number names the tree to end at the deadline or on a signal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const childPid = child.pid;
        // ```
        let child_number: Option<u32> = child.id();
        // What: the future that reads both streams and answers the finished child.
        // Why:  the streams close before it answers, so a killed child still yields what it wrote.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const closed = once(child, 'close');
        // ```
        let waited = child.wait_with_output();
        // What: the present variant wrapping the shared wait's answer,
        // the tail expression.
        // Why:  the caller reads the ending signal and the kept output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return await waitForAStartedProgramToEnd(...);
        // ```
        return Ok(wait_for_a_started_program_to_end(
            waited,
            child_number,
            Some(deadline_ms),
            Some(who),
        )
        .await);
    });
}
