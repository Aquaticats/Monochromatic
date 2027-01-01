//! What:
//!  Running the generator controls in a disposable root through the shared supervisor.
//!  The command is `cargo nextest run --lib --offline --locked`,
//!  started in `package/git-policy/cli.fuzz` with `CARGO_TARGET_DIR` under the copy root.
//! Why:
//!  The TypeScript `controls` helper starts that exact argument list and parses its outcome,
//!  and the Rust runner adds a deadline so no run waits forever.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { controls } from './running-the-generator-controls-in-a-copy.ts';
//! ```

/// What:
///  `output_of_within_bound` runs one prepared child to its end and returns its status and output,
///  ending it at the given ceiling.
///  Its sibling `Command::output` blocks with no ceiling.
/// Why:
///  The repository requires program control from the shared library and no unbounded wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCommand } from '../../cli/bin/native-verification-process.ts';
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
/// What:
///  `fmt` supplies `Display` and `Formatter` for the refusal sentences.
/// Why:
///  The planted workflow reports Start and deadline errors with the TypeScript class name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeVerificationError extends Error {}
/// ```
use std::fmt;
/// What:
///  `Path` is a borrowed filesystem path for the disposable copy root.
/// Why:
///  The runner builds its working and target directories below that root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::Path;
/// What:
///  `Command` and `Stdio` describe one child program without a shell.
///  `Stdio::null()` keeps standard input away from the caller's terminal.
/// Why:
///  The TypeScript runner starts a complete argument array with captured streams.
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
///  `Duration` is the ceiling span the shared supervisor accepts.
///  Its sibling `Instant` is a clock reading rather than a bound.
/// Why:
///  The controls run must end at a caller-chosen time bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadlineMilliseconds = 60_000;
/// ```
use std::time::Duration;

/// What:
///  `parse_controls_outcome` and `ControlsOutcome` are the pure outcome parser and its record.
/// Why:
///  The runner turns captured status and streams into the same typed outcome as the capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseControlsOutcome, type ControlsOutcome } from './fuzz_controls_outcome.rs';
/// ```
use crate::fuzz_controls_outcome::{
    ControlsOutcome,
    parse_controls_outcome,
};

/// What:
///  `GENERATOR_CONTROLS_PROGRAM` is the `cargo` word on the caller's path.
/// Why:
///  The TypeScript controls function names this program for the sidecar run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const command = 'cargo';
/// ```
pub const GENERATOR_CONTROLS_PROGRAM: &str = "cargo";
/// What:
///  `GENERATOR_CONTROLS_ARGUMENTS` is the exact nextest argument array.
/// Why:
///  The captured invocation records these five words in this order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const args = ['nextest', 'run', '--lib', '--offline', '--locked'];
/// ```
pub const GENERATOR_CONTROLS_ARGUMENTS: &[&str] =
    &["nextest", "run", "--lib", "--offline", "--locked"];

/// What:
///  `GeneratorControlsError` is the typed failure of starting or bounding one controls run.
///  `CouldNotStart` covers a refused start or unreadable output,
///  and `DeadlineReached` covers the wait ceiling ending the run.
/// Why:
///  Callers can tell a missing program or working folder from a run that took too long,
///  while the displayed sentence stays useful.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GeneratorControlsError =
///   | { kind: 'could-not-start'; program: string; message: string }
///   | { kind: 'deadline-reached'; program: string; message: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GeneratorControlsError {
    /// The child could not start or its output could not be read.
    CouldNotStart {
        /// The program word that was started.
        program: String,
        /// The sentence reported to the caller.
        message: String,
    },
    /// The deadline ended the child before it finished.
    DeadlineReached {
        /// The program word that was started.
        program: String,
        /// The deadline message reported by the shared supervisor.
        message: String,
    },
}

/// What:
///  `impl GeneratorControlsError` names and explains a controls command that could not start or outlasted its deadline:
///  `name` gives the TypeScript class name and `message` the sentence without it.
/// Why:
///  the captured output prints both,
///  and tests compare the class name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.name; error.message;
/// ```
impl GeneratorControlsError {
    /// What:
    ///  Return the TypeScript error class name for this failure.
    /// Why:
    ///  TypeScript's runCommand throws a `NativeVerificationError` for both cases.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name; // 'NativeVerificationError'
    /// ```
    pub fn name(&self) -> &'static str {
        return "NativeVerificationError";
    }
}

/// What:
///  `impl Display for GeneratorControlsError` writes the failure sentence for the caller.
/// Why:
///  the error is printed through `{}` by the CLI and by tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.message;
/// ```
impl fmt::Display for GeneratorControlsError {
    /// What:
    ///  Write the failure sentence for the caller.
    /// Why:
    ///  The captured start failure compares this exact message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// override toString(): string { return this.message; }
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // What: Match both failure kinds to their stored sentences.
        // Why:  The message was built when the failure was classified.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.message;
        // ```
        match self {
            GeneratorControlsError::CouldNotStart {
                message,
                ..
            } => {
                return formatter.write_str(message);
            }
            GeneratorControlsError::DeadlineReached {
                message,
                ..
            } => {
                return formatter.write_str(message);
            }
        }
    }
}

/// What:
///  `impl Error for GeneratorControlsError` makes the controls refusal a standard Rust error so `?` accepts it.
/// Why:
///  `run_generator_controls` answers `Result<_, GeneratorControlsError>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeVerificationError extends Error {}
/// ```
impl std::error::Error for GeneratorControlsError {}

/// What:
///  `run_generator_controls_with_program` starts one program with the nextest arguments in the copy root.
///  Its sibling `run_generator_controls` passes the production word `cargo`,
///  and tests pass an inert stand-in program path.
/// Why:
///  The captured fixture can check the invocation and outcome without running real cargo.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function controls({ root }) {
///   const run = await runCommand({
///     command: 'cargo',
///     args: ['nextest', 'run', '--lib', '--offline', '--locked'],
///     capture: true,
///     allowFailure: true,
///     cwd: join(root, 'package/git-policy/cli.fuzz'),
///     env: { ...process.env, CARGO_TARGET_DIR: join(root, 'target') },
///   });
///   return parseControlsOutcome(run.status, run.stdout, run.stderr);
/// }
/// ```
pub fn run_generator_controls_with_program(
    root: &Path,
    program: &str,
    deadline: Duration,
) -> Result<ControlsOutcome, GeneratorControlsError> {
    // What: Build the child from the injected program word without a shell.
    // Why:  Each argument stays a separate word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawn(program, args, { cwd, env, stdio: ['ignore', 'pipe', 'pipe'] });
    // ```
    let mut command: Command = Command::new(program);
    // What: Add every nextest word in captured order.
    // Why:  The invocation fixture records this exact argument array.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // args.forEach((word) => child.pushArgument(word));
    // ```
    for argument in GENERATOR_CONTROLS_ARGUMENTS {
        command.arg(argument);
    }
    // What: Run in the copied fuzz sidecar folder.
    // Why:  nextest reads the package manifest there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // cwd: join(root, 'package/git-policy/cli.fuzz');
    // ```
    let fuzz_folder: std::path::PathBuf = root.join("package").join("git-policy").join("cli.fuzz");
    command.current_dir(fuzz_folder);
    // What: Point Cargo's target folder inside the disposable copy or test root.
    // Why:  The TypeScript sets `CARGO_TARGET_DIR` for the child only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // env: { ...process.env, CARGO_TARGET_DIR: join(root, 'target') };
    // ```
    let target_folder: std::path::PathBuf = root.join("target");
    command.env("CARGO_TARGET_DIR", target_folder);
    // What: Give the child no terminal input.
    // Why:  TypeScript's capture mode ignores standard input.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // stdio: ['ignore', 'pipe', 'pipe'];
    // ```
    command.stdin(Stdio::null());
    // What: Run the child under the shared ceiling and capture its output.
    // Why:  A stuck controls run is ended at the deadline and output never blocks a pipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const run = await runCommand({ ..., allowFailure: true, deadlineMilliseconds });
    // ```
    let output = match output_of_within_bound(&mut command, deadline) {
        Ok(captured) => captured,
        Err(error) => {
            if error.kind() == std::io::ErrorKind::TimedOut {
                // What: Return the deadline failure kind with the supervisor's sentence.
                // Why:  The caller can tell a bound from a start refusal.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // throw new CommandStoppedAtItsDeadlineError(error.message);
                // ```
                return Err(GeneratorControlsError::DeadlineReached {
                    program: String::from(program),
                    message: error.to_string(),
                });
            }
            // What: Return the captured start/read refusal sentence.
            // Why:  TypeScript's runCommand throws this sentence when the child cannot start.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new NativeVerificationError(`${program} nextest could not start or its output could not be read.`);
            // ```
            return Err(GeneratorControlsError::CouldNotStart {
                program: String::from(program),
                message: format!(
                    "{program} nextest could not start or its output could not be read."
                ),
            });
        }
    };
    // What: Keep the exit code when the child exited by itself.
    // Why:  A signal leaves no code and the outcome status is absent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = child.exitCode ?? undefined;
    // ```
    let status: Option<i32> = output.status.code();
    // What: Decode both captured streams lossily as UTF-8.
    // Why:  JavaScript decodes child output with replacement for invalid bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stdout = capturedStdout.toString('utf8');
    // ```
    let stdout = String::from_utf8_lossy(output.stdout.as_slice());
    // What: Decode standard error with the same rule.
    // Why:  Both streams join into the outcome output text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stderr = capturedStderr.toString('utf8');
    // ```
    let stderr = String::from_utf8_lossy(output.stderr.as_slice());
    // What: Parse the captured run into the typed outcome.
    // Why:  Failed names, pass count and combined output match the capture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return parseControlsOutcome(status, stdout, stderr);
    // ```
    return Ok(parse_controls_outcome(
        status,
        stdout.as_ref(),
        stderr.as_ref(),
    ));
}

/// What:
///  `run_generator_controls` runs the production `cargo` word in one disposable copy root.
/// Why:
///  Callers that need no test seam call this one-argument runner beside its deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await controls({ root });
/// ```
pub fn run_generator_controls(
    root: &Path,
    deadline: Duration,
) -> Result<ControlsOutcome, GeneratorControlsError> {
    // What: Delegate to the injectable runner with the production program word.
    // Why:
    //  Production and tests share one command construction.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return controls({ root });
    // ```
    return run_generator_controls_with_program(root, GENERATOR_CONTROLS_PROGRAM, deadline);
}
