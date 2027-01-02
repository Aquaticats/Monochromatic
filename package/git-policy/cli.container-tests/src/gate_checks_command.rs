//! What:
//!  One bounded program run for the gate commands,
//!  its outcome record and its refusals.
//! Why:
//!  Gate commands start `systemd-run` and other programs without a shell,
//!  give each a deadline and quote only the last lines a failed step printed.
//!  Captured from `runGateCommand`,
//!  `runGateCommandOrThrow` and `stepNameOf` in `package/git-policy/cli/bin/native-gate-run.ts`.
//!  Program control comes from `monochromatic-starting-and-watching-programs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { runGateCommand, runGateCommandOrThrow, stepNameOf } from './native-gate-run.ts';
//! ```

/// Import the ordered environment map a run may carry.
///
/// What:
///  `BTreeMap` stores `NAME=value` entries in key order;
///  its sibling `HashMap` would not order entries for deterministic child environments.
/// Why:
///  a caller may hand an explicit environment when it wants one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // NodeJS.ProcessEnv is a record of names to values.
/// ```
use std::collections::BTreeMap;
/// Import path types for an optional working directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // cwd: string | undefined
/// ```
use std::path::Path;
/// Import the wait duration for one bounded run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // timeout: deadlineMilliseconds
/// ```
use std::time::Duration;

/// Import the gate command refusal type thrown by the or-throw variant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
use crate::gate_verdict_error::NativeGateError;
/// Import the last-lines formatter shared with the guest step ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lastLines } from './native-release-host-control-requirements.ts';
/// ```
use git_policy_rented_try::guest_script_step_ending::last_lines;
/// Import the shared supervisor's bounded client start and captured output reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { execFile } from 'node:child_process';
/// ```
use crate::scope_accounting_program_exit::{
    StartScopeClientInput,
    start_scope_client,
};

/// Milliseconds in one second,
/// unused here because deadlines arrive in milliseconds.
///
/// What:
///  `CAPTURE_LIMIT_BYTES` is the TypeScript runner's 16 MiB capture bound;
///  the shared supervisor's capture file holds the bytes this run reads.
/// Why:
///  the constant records the TS bound even though the shared capture reader applies its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const captureLimitBytes = 16_777_216;
/// ```
pub const CAPTURE_LIMIT_BYTES: usize = 16_777_216;

/// What one gate command was asked to run.
///
/// What:
///  `GateCommandRequest` borrows the program,
///  its complete argument array and optional environment and directory;
///  its sibling owned fields would make every test build extra copies.
/// Why:
///  one record carries every input of `runGateCommand` without a shell string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateCommandRequest = {
///   program: string; args: readonly string[]; deadlineMilliseconds: number;
///   environment?: NodeJS.ProcessEnv; workingDirectory?: string;
/// };
/// ```
#[derive(Debug)]
pub struct GateCommandRequest<'a> {
    /// The program found on `PATH`.
    pub program: &'a str,
    /// Its arguments,
    /// each kept whole.
    pub args: &'a [String],
    /// How long it may run before its tree is stopped.
    pub deadline_milliseconds: u64,
    /// Its explicit environment,
    /// or the inherited one when absent.
    pub environment: Option<&'a BTreeMap<String, String>>,
    /// Where it runs,
    /// or this process's directory when absent.
    pub working_directory: Option<&'a Path>,
}

/// What one gate command answered.
///
/// What:
///  `GateCommandOutcome` holds the exit status,
///  both captured streams,
///  whether the deadline stopped it and an optional start problem;
///  `i32` matches Node's exit code width,
///  where a narrower `u8` cannot hold minus one.
/// Why:
///  the or-throw formatter chooses its sentence from these fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateCommandOutcome = {
///   status: number; stdout: string; stderr: string; timedOut: boolean; problem?: string;
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateCommandOutcome {
    /// Exit status,
    /// or minus one when no exit code was given.
    pub status: i32,
    /// Standard output decoded as text.
    pub stdout: String,
    /// Standard error decoded as text.
    pub stderr: String,
    /// Whether the deadline stopped the command.
    pub timed_out: bool,
    /// Why the command never ran to an exit,
    /// when it never did.
    pub problem: Option<String>,
}

/// The execution layer a gate command runs through.
///
/// What:
///  `GateCommandLayer` answers one run with its outcome;
///  its sibling a free function would let a control bypass the injected layer.
/// Why:
///  tests hand inert layers while a real caller hands the shared supervisor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateCommandLayer = (request: GateCommandRequest) => Promise<GateCommandOutcome>;
/// ```
pub trait GateCommandLayer {
    /// Run one request and answer its outcome.
    fn run(
        &self,
        request: &GateCommandRequest<'_>,
    ) -> GateCommandOutcome;
}

/// The execution layer backed by the shared program supervisor.
///
/// What:
///  `DefaultGateCommandLayer` starts each command through `start_scope_client`,
///  which uses `monochromatic-starting-and-watching-programs` for bounded starts,
///  output capture and retry on a refused start.
/// Why:
///  production runs use one supervisor instead of a second process wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // execFile(program, [...args], { timeout: deadlineMilliseconds, killSignal: 'SIGKILL' });
/// ```
#[derive(Debug, Clone, Copy)]
pub struct DefaultGateCommandLayer;

/// Start one request through the shared supervisor and map its outcome.
impl GateCommandLayer for DefaultGateCommandLayer {
    /// Run one command with its deadline and capture both streams.
    fn run(
        &self,
        request: &GateCommandRequest<'_>,
    ) -> GateCommandOutcome {
        let input = StartScopeClientInput {
            program: request.program,
            args: request.args,
            deadline: Duration::from_millis(request.deadline_milliseconds),
            environment: request.environment,
            working_directory: request.working_directory,
        };
        let exit = start_scope_client(input);
        let captured = exit.output();
        return GateCommandOutcome {
            status: exit.status,
            stdout: captured.stdout,
            stderr: captured.stderr,
            timed_out: exit.timed_out,
            problem: exit.problem,
        };
    }
}

/// How a refusal names one command:
/// its program and first argument.
///
/// What:
///  appends the first argument after one space when arguments exist,
///  and answers the program alone otherwise.
/// Why:
///  the name tells steps apart without echoing every argument.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stepNameOf({ program, args }): string {
///   return args.length === 0 ? program : `${program} ${args[0] ?? ''}`;
/// }
/// ```
pub fn step_name_of(
    program: &str,
    args: &[String],
) -> String {
    match args.first() {
        Some(first) => {
            return format!("{program} {first}");
        }
        None => {
            return String::from(program);
        }
    }
}

/// Turn one outcome into the or-throw answer.
///
/// What:
///  leaves a zero exit alone and otherwise refuses with the deadline sentence,
///  the start-problem sentence or the failed-status sentence quoting the last lines.
/// Why:
///  every gate step needs the same refusal wording for its failed command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resultOrThrow({ step, deadlineMilliseconds, outcome }): GateCommandOutcome { ... }
/// ```
pub fn outcome_or_refusal(
    step: &str,
    deadline_milliseconds: u64,
    outcome: GateCommandOutcome,
) -> Result<GateCommandOutcome, NativeGateError> {
    if outcome.timed_out {
        return Err(NativeGateError::new(format!(
            "{step} was still running after {deadline_milliseconds} ms, the bound it is given, so it was stopped and told nothing."
        )));
    }
    if let Some(problem_text) = outcome.problem.as_deref() {
        return Err(NativeGateError::new(format!(
            "{step} could not be run: {problem_text}"
        )));
    }
    if outcome.status != 0 {
        let combined: String = format!("{}\n{}", outcome.stderr, outcome.stdout);
        let quoted: String = last_lines(combined.as_str()).join(" | ");
        return Err(NativeGateError::new(format!(
            "{step} failed with status {} and said: {quoted}",
            outcome.status
        )));
    }
    return Ok(outcome);
}

/// Run one gate command through an injected layer.
///
/// What:
///  delegates to the layer with the same request.
/// Why:
///  callers that vary execution use this seam without changing the request shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await layer.run(request);
/// ```
pub fn run_gate_command_with<L: GateCommandLayer + ?Sized>(
    layer: &L,
    request: &GateCommandRequest<'_>,
) -> GateCommandOutcome {
    return layer.run(request);
}

/// Run one gate command through the shared supervisor.
///
/// What:
///  builds the default layer and runs the request.
/// Why:
///  the exported TypeScript function is called without an injected runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runGateCommand({ program, args, deadlineMilliseconds });
/// ```
pub fn run_gate_command(request: &GateCommandRequest<'_>) -> GateCommandOutcome {
    let layer = DefaultGateCommandLayer;
    return run_gate_command_with(&layer, request);
}

/// Run one gate command through an injected layer and refuse unless it exited zero.
///
/// What:
///  runs the request and applies `outcome_or_refusal` with its step name.
/// Why:
///  controls inject inert outcomes while callers get the exact refusal sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runGateCommandOrThrow({ program, args, deadlineMilliseconds });
/// ```
pub fn run_gate_command_or_throw_with<L: GateCommandLayer + ?Sized>(
    layer: &L,
    request: &GateCommandRequest<'_>,
) -> Result<GateCommandOutcome, NativeGateError> {
    let step = step_name_of(request.program, request.args);
    let outcome = run_gate_command_with(layer, request);
    return outcome_or_refusal(step.as_str(), request.deadline_milliseconds, outcome);
}

/// Run one gate command through the shared supervisor and refuse unless it exited zero.
///
/// What:
///  builds the default layer and calls the or-throw helper.
/// Why:
///  the gate launcher starts `systemd-run` with this function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runGateCommandOrThrow({ program, args, deadlineMilliseconds });
/// ```
pub fn run_gate_command_or_throw(
    request: &GateCommandRequest<'_>
) -> Result<GateCommandOutcome, NativeGateError> {
    let layer = DefaultGateCommandLayer;
    return run_gate_command_or_throw_with(&layer, request);
}

/// Sidecar controls for the command outcomes and refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // native-gate-run cases in the gate checks corpus and inert program runs.
/// ```
#[cfg(test)]
#[path = "gate_checks_command_tests.rs"]
mod tests;
