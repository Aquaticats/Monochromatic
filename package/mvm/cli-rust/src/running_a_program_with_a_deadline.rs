//! What:
//!     Reads a program command from its environment variable,
//!     and runs one program with its words,
//!     optional environment entries and optional deadline.
//! Why:
//!     Beam's,
//!     Podman's and libvirt's listings each start one configured program with today's words and limit,
//!     and keeping that in one file keeps their answers and failure cases alike.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/spawn.ts and libvirt-tools.ts: parseToolCommand and spawn.
//! ```

/// Import the JSON value type that parses a configured command.
/// What:
///     `Value` is one JSON value of any shape.
///     Its sibling is a typed `Vec<String>`,
/// which refuses every other shape with its own error message.
/// Why:
///     Today's parser accepts only a JSON array of non-empty strings and hands every other value to today's refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(text).
/// ```
use serde_json::Value;

/// Import the environment reader for a configured command.
/// What:
///     `std::env::var` reads one variable's text value.
///     Its sibling `var_os` reads a value that need not be UTF-8 text.
/// Why:
///     Each listing's command comes from the same variable today's program reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.env.
/// ```
use std::env;

/// Import the error kind that names a program not found.
/// What:
///     `ErrorKind::NotFound` is the standard library's name for a path with no entry.
///     Its sibling `ErrorKind::PermissionDenied` names a program that exists but may not run.
/// Why:
///     Beam's destroy prints today's missing-program sentence only for `NotFound`,
/// and quotes another start failure as it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: error.code === 'ENOENT'.
/// ```
use std::io::ErrorKind;

/// Import the standard-input kind.
/// What:
///     `Stdio::null` gives a child an empty standard input.
///     Its sibling `Stdio::piped` opens a pipe,
/// which `output` sets for both output streams itself.
/// Why:
///     Every configured tool is asked with no standard input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: spawn(..., { stdio: ['ignore', 'pipe', 'pipe'] }).
/// ```
use std::process::Stdio;

/// Import the completed child's output type.
/// What:
///     `Output` holds a finished child's exit status and both output streams.
///     Its sibling `Child` is a still-running process.
/// Why:
///     One answer carries these fields to each listing's reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: { status, stdout, stderr } from child_process.
/// ```
use std::process::Output;

/// Import the span type that names a deadline.
/// What:
///     `Duration` is a length of time.
///     Its sibling `Instant` is a moment on the clock.
/// Why:
///     A listing may run at most its configured number of milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: AbortSignal.timeout(60_000).
/// ```
use std::time::Duration;

/// Import the process builder that can be given up at a deadline.
/// What:
///     tokio's `Command` starts a program whose `output` is awaited.
///     Its sibling `std::process::Command` blocks until the program ends and knows no deadline.
/// Why:
///     Linux,
/// macOS and Windows give this one call the same meaning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use tokio::process::Command;

/// What one program run answered.
/// What:
///     `ProgramAnswer` holds the exit status when the program ended by itself,
///     both streams and whether the deadline ended it.
///     Its sibling is the TypeScript answer types of Beam,
///     Podman and libvirt,
/// which also carry a signal name the listings never read.
/// Why:
///     Every listing words its failures from these fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProgramAnswer = { status?: number; stdout: string; stderr: string; timedOut: boolean };
/// ```
pub(crate) struct ProgramAnswer {
    /// Exit status,
    /// or nothing when a signal or the deadline ended the program.
    pub(crate) status: Option<i32>,
    /// Everything the program wrote on standard output.
    pub(crate) stdout: String,
    /// Everything the program wrote on standard error.
    pub(crate) stderr: String,
    /// Whether this call's deadline ended the program.
    pub(crate) timed_out: bool,
}

/// Why one program call did not start.
/// What:
///     `NotFound` means no executable stood at the named path or on `PATH`,
///     and `Other` carries the operating system's own failure text.
///     Its sibling is the TypeScript `ExecutableNotFoundError` and raw spawn error pair.
/// Why:
///     A listing hands over for either kind,
/// while Beam's destroy writes today's missing-program sentence only for `NotFound`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProgramStartFailure = { kind: 'notFound' } | { kind: 'other'; message: string };
/// ```
pub(crate) enum ProgramStartFailure {
    /// No executable stood at the chosen name or path.
    NotFound,
    /// Starting failed for another reason.
    Other {
        /// The operating system's own failure text.
        message: String,
    },
}

/// Turn one failed start into the two cases callers tell apart.
/// What:
///     `fn start_failure_of` answers `NotFound` for a missing executable and `Other` with the error text otherwise.
///     Its sibling is the two branches of `run_program` that call it.
/// Why:
///     Both the deadline path and the no-deadline path report start failures the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const startFailureOf = (error) => error.code === 'ENOENT' ? { kind: 'notFound' } : { kind: 'other', message: String(error) };
/// ```
fn start_failure_of(error: std::io::Error) -> ProgramStartFailure {
    if error.kind() == ErrorKind::NotFound {
        return ProgramStartFailure::NotFound;
    }
    return ProgramStartFailure::Other {
        message: error.to_string(),
    };
}

/// Read a configured command from its text value.
/// What:
///     `pub(crate) fn parse_json_command(value: &str) -> Option<(String, Vec<String>)>`
///     answers the parsed JSON array's first word and the rest,
///     or nothing when the text is not a non-empty array of non-empty strings.
///     Its sibling is `command_from_variable`,
/// which supplies a default executable for an unset variable.
/// Why:
///     A malformed variable is handed over to today's precise refusal before the program starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseToolCommand(value: string): readonly [string, ...string[]] | undefined { ... }
/// ```
pub(crate) fn parse_json_command(value: &str) -> Option<(String, Vec<String>)> {
    // What: the parsed JSON value, or nothing when the text is not JSON.
    // Why:  a malformed variable is today's refusal to print.
    let parsed: Value = serde_json::from_str(value).ok()?;
    // What: the array elements.
    // Why:  every element must be a non-empty string.
    let elements = parsed.as_array()?;
    if elements.is_empty() {
        return None;
    }
    // What: the array's words collected in order.
    // Why:  the first is the executable and the rest lead its arguments.
    let mut words: Vec<String> = Vec::with_capacity(elements.len());
    for element in elements {
        // What: this element as text, or a hand-over for any other JSON shape.
        // Why:  today's parser accepts only non-empty strings.
        let word: &str = element.as_str()?;
        if word.is_empty() {
            return None;
        }
        words.push(word.to_owned());
    }
    // What: the words split into executable and leading arguments.
    // Why:  Command::new takes only the executable.
    let mut iterator = words.into_iter();
    let executable: String = iterator.next()?;
    let leading: Vec<String> = iterator.collect();
    return Some((executable, leading));
}

/// Read a listing's command from its environment variable.
/// What:
///     `pub(crate) fn command_from_variable(variable: &str, default_executable: &str) -> Option<(String, Vec<String>)>`
///     answers the bare default executable when the variable is unset or empty,
///     or the parsed JSON array's first word and the rest.
///     Its sibling is `parse_json_command`,
///which reads the value without a default.
/// Why:
///     An unset variable means the program name on PATH,
/// and a malformed one is handed over to today's precise refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function beamCommand(): readonly [string, ...string[]] { const value = process.env.MVM_BEAM_COMMAND ?? ''; return value === '' ? ['beam'] : parseToolCommand(value); }
/// ```
pub(crate) fn command_from_variable(
    variable: &str,
    default_executable: &str,
) -> Option<(String, Vec<String>)> {
    // What: the variable's text value, empty when unset.
    // Why:  empty means the bare executable name on PATH.
    let value: String = env::var(variable).unwrap_or_default();
    if value.is_empty() {
        return Some((default_executable.to_owned(), Vec::new()));
    }
    return parse_json_command(value.as_str());
}

/// Build one answer from a finished child.
/// What:
///     `fn answer_from_output(output: Output, timed_out: bool) -> ProgramAnswer` copies the status and decodes both streams lossily.
///     Its sibling is `run_program`,
///which obtains the output.
/// Why:
///     Node's stream collector decodes text with replacement characters,
/// so lossy UTF-8 matches what today's program prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answerFromOutput = (output, timedOut) => ({ status: output.status.code(), stdout: output.stdout.toString(), stderr: output.stderr.toString(), timedOut });
/// ```
fn answer_from_output(
    output: Output,
    timed_out: bool,
) -> ProgramAnswer {
    return ProgramAnswer {
        status: output.status.code(),
        stdout: String::from_utf8_lossy(output.stdout.as_slice()).into_owned(),
        stderr: String::from_utf8_lossy(output.stderr.as_slice()).into_owned(),
        timed_out,
    };
}

/// Run one program with its words,
/// optional environment entries and optional deadline.
/// What:
///     `pub(crate) fn run_program` starts `executable` with `leading` and `args`,
///     overlays `env` on the inherited environment,
///     waits with the deadline when one is given and answers its streams and status,
///     or the reason it could not start.
///     Its sibling is today's `spawn`,
///which also trims its standard output and raises typed errors.
/// Why:
///     Every listing needs one complete answer or a hand-over before the program starts,
/// and destroy needs to know whether the program was missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runProgram(executable, leading, args, env, deadlineMs) { ... }
/// ```
pub(crate) fn run_program(
    executable: &str,
    leading: &[String],
    args: &[&str],
    env_entries: &[(&str, &str)],
    deadline_ms: Option<u64>,
) -> Result<ProgramAnswer, ProgramStartFailure> {
    // What: the complete command builder with the executable and leading words.
    // Why:  the caller's own words and environment entries follow it.
    let mut command: Command = Command::new(executable);
    command.args(leading);
    command.args(args);
    command.stdin(Stdio::null());
    for (name, value) in env_entries {
        command.env(name, value);
    }
    // A program given up at the deadline is killed instead of running on.
    command.kill_on_drop(true);
    // What: the loop that waits for the program and for the clock on this thread.
    // Why:  one call needs no second thread.
    let runtime: tokio::runtime::Runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(built) => built,
        Err(error) => {
            return Err(ProgramStartFailure::Other {
                message: error.to_string(),
            });
        }
    };
    // What: the child's answer when a deadline was given.
    // Why:  the deadline ends a program that never answers.
    match deadline_ms {
        Some(limit_ms) => {
            let ended = runtime.block_on(async {
                return tokio::time::timeout(Duration::from_millis(limit_ms), command.output())
                    .await;
            });
            return match ended {
                // The program ended by itself or by a signal; its streams are decoded like Node's collector.
                Ok(Ok(output)) => Ok(answer_from_output(output, false)),
                // The program could not start; the caller decides whether a missing program reads differently.
                Ok(Err(cannot_start)) => Err(start_failure_of(cannot_start)),
                // The deadline ended the program; the caller words the timeout itself.
                Err(_deadline) => Ok(ProgramAnswer {
                    status: None,
                    stdout: String::new(),
                    stderr: String::new(),
                    timed_out: true,
                }),
            };
        }
        None => {
            // What: the child's answer when no deadline was given.
            // Why:  some probes may run as long as the program takes.
            let waited = runtime.block_on(async {
                return command.output().await;
            });
            return match waited {
                // The program ended by itself or by a signal.
                Ok(output) => Ok(answer_from_output(output, false)),
                // The program could not start.
                Err(cannot_start) => Err(start_failure_of(cannot_start)),
            };
        }
    }
}
