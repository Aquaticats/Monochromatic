//! What:
//!  One captured command run for the latency benchmark,
//!  started and awaited through the shared program watcher.
//! Why:
//!  The benchmark's Git commands,
//!  stand-ins and cleanup calls share one argument-array runner
//!  with the reference error messages and no shell interpretation.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { runCommand } from './native-verification-process.ts';
//! ```

/// What:
///  `output_of` starts a program with captured output through the shared program watcher.
/// Why:
///  Program control belongs to the program-watching crate and writes no shell command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCommand } from './native-verification-process.ts';
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of;
/// What:
///  `ExitStatusExt` reads the signal number when a command ended by signal.
/// Why:
///  The reference command error separates the exit status from the signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // outcome.signal
/// ```
use std::os::unix::process::ExitStatusExt;
/// What:
///  `PathBuf` owns the optional working directory of one command.
/// Why:
///  Each command gets its directory without changing this process's directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { string } from 'node:path';
/// ```
use std::path::PathBuf;
/// What:
///  `Command` and `Stdio` describe the program,
///  its arguments,
///  environment and standard input.
/// Why:
///  Arguments cross no shell and the command runs with only the variables its caller names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Stdio,
};

/// What:
///  `RunRequest` describes one captured command:
///  the program,
///  its argument array,
///  an optional working directory,
///  whether to clear the inherited environment and the variables to set,
///  and whether a nonzero exit is an outcome rather than a failure.
///       Its text fields own `String` values (sibling `&str`) because requests are built before the await.
/// Why:
///  One typed request carries every option the reference runner's callers use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunRequest = { program: string; arguments: readonly string[]; cwd?: string; clearEnvironment?: boolean; environment?: readonly [string, string][]; allowFailure?: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RunRequest {
    /// Program name or absolute path to start.
    pub program: String,
    /// Argument array passed one element per argument.
    pub arguments: Vec<String>,
    /// Directory to run in;
    /// absent inherits this process's directory.
    pub cwd: Option<PathBuf>,
    /// Whether to start from an empty environment instead of inheriting this process's variables.
    pub clear_environment: bool,
    /// Environment variables to set in order.
    pub environment: Vec<(String, String)>,
    /// Whether a nonzero exit returns an outcome instead of a command failure.
    pub allow_failure: bool,
}

/// What:
///  `CommandOutcome` keeps the finish status,
///  signal,
///  captured standard output and captured standard error of one command.
///       `status` and `signal` are optional signed integers (siblings `u32`,
///  `i32`) because either is absent on the other ending.
/// Why:
///  Callers read status and stderr for samples and setup failures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommandOutcome = { status?: number; signal?: string; stdout: string; stderr: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommandOutcome {
    /// Exit code when the program exited by itself.
    pub status: Option<i32>,
    /// Signal number when a signal ended the program.
    pub signal: Option<i32>,
    /// Captured standard output text.
    pub stdout: String,
    /// Captured standard error text.
    pub stderr: String,
}

/// What:
///  Return the reference name of a signal number.
/// Why:
///  A command failure sentence names the signal as `SIGTERM` rather than its number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signalName(signal: number | null): string { return signal === null ? 'none' : signal; }
/// ```
fn signal_name(signal: Option<i32>) -> String {
    // What: Match the absent signal first, then the common signal numbers.
    // Why:  every caller prints `none` for an exit by code.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (signal === undefined) return 'none';
    // ```
    let Some(number) = signal else {
        // What: `String::from("none")` builds the owned word for an absent signal.
        // Why:  the failure sentence always prints a signal field.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 'none';
        // ```
        return String::from("none");
    };
    // What: Match the signal number to the POSIX spelling the reference prints.
    // Why:  the captured command error names its signal text exactly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return signalNameFromNumber(signal);
    // ```
    return match number {
        1 => String::from("SIGHUP"),
        2 => String::from("SIGINT"),
        3 => String::from("SIGQUIT"),
        6 => String::from("SIGABRT"),
        9 => String::from("SIGKILL"),
        11 => String::from("SIGSEGV"),
        13 => String::from("SIGPIPE"),
        14 => String::from("SIGALRM"),
        15 => String::from("SIGTERM"),
        // What: `format!` builds a fallback label for another signal number.
        // Why:  an uncommon signal still has a printable name in a failure message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `SIG${String(signal)}`;
        // ```
        other => format!("SIG{other}"),
    };
}

/// What:
///  Run one captured command and return its outcome or a reference failure.
/// Why:
///  The benchmark's Git,
///  signing,
///  copy,
///  eviction and service checks share one runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = await runCommand({ command: request.program, args: request.arguments, capture: true, allowFailure: request.allowFailure, cwd: request.cwd, env: request.environment });
/// ```
pub async fn run_command(
    request: &RunRequest
) -> Result<CommandOutcome, crate::measure_git_error::MeasureGitError> {
    // What: `step` names the command and its first argument for a failure sentence.
    // Why:  the reference runner names the step without echoing every argument.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const step = request.arguments[0] === undefined ? request.program : `${request.program} ${request.arguments[0]}`;
    // ```
    let step: String = match request.arguments.first() {
        Some(first) => format!("{} {first}", request.program),
        None => request.program.clone(),
    };
    // What: `command` is the standard-library command description for the watcher.
    // Why:  the shared watcher starts it and captures both streams in anonymous files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = spawn(request.program, request.arguments, ...);
    // ```
    let mut command: Command = Command::new(request.program.as_str());
    command.args(request.arguments.as_slice());
    command.stdin(Stdio::null());
    if let Some(directory) = request.cwd.as_ref() {
        // `directory` borrows the request's directory; `current_dir` copies it into the command.
        command.current_dir(directory);
    }
    if request.clear_environment {
        // What: `.env_clear()` drops every inherited variable from the child.
        // Why:  a measured sample sees only the variables its environment builder names.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // env: {}
        // ```
        command.env_clear();
    }
    for (name, value) in request.environment.as_slice() {
        // `name` and `value` borrow one pair; `.env` copies both into the command.
        command.env(name, value);
    }
    // What: `finished` is the watcher's result with the exit status and both output streams.
    // Why:  a failed start and a nonzero exit are classified differently below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = await runStartedCommand({ child, step, allowFailure });
    // ```
    let finished = match output_of(&mut command).await {
        Ok(output) => output,
        Err(error) => {
            // What: Build the reference start-or-read failure sentence with the watcher's reason.
            // Why:  callers see the same step wording when a program cannot start.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new NativeVerificationError(`${step} could not start or its output could not be read.`, { cause });
            // ```
            let text: String =
                format!("{step} could not start or its output could not be read. ({error})");
            return Err(crate::measure_git_error::MeasureGitError::command_failure(
                text,
            ));
        }
    };
    // What: Split the exit status into its code and signal number.
    // Why:  the public outcome names each independently.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = outcome.status; const signal = outcome.signal;
    // ```
    let status: Option<i32> = finished.status.code();
    let signal: Option<i32> = finished.status.signal();
    // What: Decode both captured streams as lossy UTF-8 text.
    // Why:  the reference runner decodes bytes to text and keeps the message readable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stdout = captured.stdout.toString('utf8'); const stderr = captured.stderr.toString('utf8');
    // ```
    let stdout: String = String::from_utf8_lossy(finished.stdout.as_slice()).into_owned();
    let stderr: String = String::from_utf8_lossy(finished.stderr.as_slice()).into_owned();
    // What: `outcome` is the returned status, signal and text.
    // Why:  an allowed failure and a successful command both return it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { status, signal, stdout, stderr };
    // ```
    let outcome: CommandOutcome = CommandOutcome {
        status,
        signal,
        stdout,
        stderr,
    };
    if !request.allow_failure && outcome.status != Some(0) {
        // What: Render the status field as the number or `none`.
        // Why:  the reference sentence prints `none` when no exit code exists.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const statusText = outcome.status === undefined ? 'none' : String(outcome.status);
        // ```
        let status_text: String = match outcome.status {
            Some(code) => code.to_string(),
            None => String::from("none"),
        };
        // What: Render the signal field through the signal-name helper.
        // Why:  the failure sentence names the signal in POSIX spelling.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const signalText = outcome.signal ?? 'none';
        // ```
        let signal_text: String = signal_name(outcome.signal);
        // What: Build the reference failed-step sentence with the captured stderr.
        // Why:  a setup or signing failure reaches the caller with Git's own words.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new NativeVerificationError(`${step} failed (status ${statusText}, signal ${signalText}). ${stderr}`);
        // ```
        let text: String = format!(
            "{step} failed (status {status_text}, signal {signal_text}). {}",
            outcome.stderr
        );
        return Err(crate::measure_git_error::MeasureGitError::command_failure(
            text,
        ));
    }
    // What: Return the accepted command outcome.
    // Why:  callers with an allowed failure or a zero exit read its fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return outcome;
    // ```
    return Ok(outcome);
}
