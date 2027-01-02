//! What:
//!  A bounded shell-free host command and its gate-style refusals.
//! Why:
//!  Gate snapshot Git queries,
//!  the gate preparation's commands and the gate image steps run argument arrays under deadlines and report status,
//!  captured streams and timed-out or failed starts.
//!  Captured from `package/git-policy/cli/bin/native-gate-run.ts` and `native-verification-process.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // runGateCommand({ program, args, deadlineMilliseconds, environment, workingDirectory })
//! ```

/// What:
/// imports crate::gate_verdict_error::NativeGateError.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::gate_verdict_error::NativeGateError;
/// What:
/// imports git_policy_rented_try::guest_script_step_ending::last_lines.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use git_policy_rented_try::guest_script_step_ending::last_lines;
/// What:
/// imports monochromatic_starting_and_watching_programs::starting_programs_catching_signals.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
/// What:
/// imports std::path::Path.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use std::path::Path;
/// What:
/// imports std::process::Command.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use std::process::Command;
/// What:
/// imports std::process::Stdio.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use std::process::Stdio;
/// What:
/// imports std::time::Duration.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use std::time::Duration;

/// What:
///  `GateCommandOutcome` is one command's status,
///  both output streams,
///  deadline verdict and failed-start sentence.
/// Why:
///  Callers decide between a refusal,
///  a fallback and a successful answer from this record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateCommandOutcome = { readonly status: number; readonly stdout: string; readonly stderr: string; readonly timedOut: boolean; readonly problem?: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateCommandOutcome {
    /// Exit status,
    /// or `-1` when a signal ended the child or it never started.
    pub status: i32,
    /// Captured standard output as UTF-8 text.
    pub stdout: String,
    /// Captured standard error as UTF-8 text.
    pub stderr: String,
    /// Whether the deadline stopped the command.
    pub timed_out: bool,
    /// Why the command never ran to an exit,
    /// when it did not.
    pub problem: Option<String>,
}

/// What:
///  `GateCommandRequest` holds one command's complete argument array,
///  deadline and child-only environment changes.
/// Why:
///  Commands run without a shell and tests inject isolated child environments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateCommandRequest = { program: string; args: readonly string[]; deadlineMilliseconds: number; workingDirectory?: string; environmentAdditions: readonly [string, string][]; environmentRemovals: readonly string[] };
/// ```
pub struct GateCommandRequest<'a> {
    /// Program found on PATH.
    pub program: &'a str,
    /// Arguments each passed as one word.
    pub args: &'a [String],
    /// Milliseconds before the wait stops the child.
    pub deadline_milliseconds: u64,
    /// Directory the command runs in,
    /// or this process's directory when absent.
    pub working_directory: Option<&'a Path>,
    /// Variables set on the child after inherited ones.
    pub environment_additions: &'a [(String, String)],
    /// Inherited variables removed from the child.
    pub environment_removals: &'a [String],
}

/// What:
///  `GateCommandRunner` is the seam through which tests supply scripted command answers.
/// Why:
///  Production starts the real program,
///  while unit controls answer from recorded outcomes without starting anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface GateCommandRunner { runGate(request: GateCommandRequest): GateCommandOutcome }
/// ```
pub trait GateCommandRunner {
    /// Run one bounded command and answer how it ended.
    fn run_gate(
        &mut self,
        request: &GateCommandRequest<'_>,
    ) -> GateCommandOutcome;
}

/// What:
///  `PlainGateCommands` starts real programs with optional child-only environment changes.
/// Why:
///  Gate snapshot Git queries need a disposable HOME and no session bus in tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PlainGateCommands {
///   constructor(public additions: [string, string][] = [], public removals: string[] = []) {}
/// }
/// ```
pub struct PlainGateCommands {
    /// Variables added to every child.
    pub additions: Vec<(String, String)>,
    /// Variables removed from every child.
    pub removals: Vec<String>,
}

/// What:
/// implements this module trait or inherent methods.
/// Why:
/// callers read the behavior through this implementation block.
impl PlainGateCommands {
    /// What:
    ///  `new` builds a runner that inherits this process's environment unchanged.
    /// Why:
    ///  Production commands use the caller's own environment.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new PlainGateCommands([], []);
    /// ```
    pub fn new() -> Self {
        return Self {
            additions: Vec::new(),
            removals: Vec::new(),
        };
    }

    /// What:
    ///  `with_environment` builds a runner with extra child env additions and removals.
    /// Why:
    ///  Disposable fixture tests isolate HOME,
    ///  XDG folders and Git configuration without changing this process's env.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new PlainGateCommands(additions, removals);
    /// ```
    pub fn with_environment(
        additions: Vec<(String, String)>,
        removals: Vec<String>,
    ) -> Self {
        return Self {
            additions,
            removals,
        };
    }
}

/// What:
/// implements this module trait or inherent methods.
/// Why:
/// callers read the behavior through this implementation block.
impl Default for PlainGateCommands {
    /// Build a runner with no extra environment changes.
    fn default() -> Self {
        return Self::new();
    }
}

/// What:
///  `PlainGateCommands::run_gate` starts one program with pipes and a deadline.
/// Why:
///  Every command runs from its argument array with no shell and no unbounded wait.
impl GateCommandRunner for PlainGateCommands {
    /// Run one bounded command and capture its output.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// try { const done = await execFileAsync(...); return { status: 0, stdout, stderr, timedOut: false }; } catch (caught) { return failureOf(caught); }
    /// ```
    fn run_gate(
        &mut self,
        request: &GateCommandRequest<'_>,
    ) -> GateCommandOutcome {
        let mut command: Command = Command::new(request.program);
        command.args(request.args);
        command.stdin(Stdio::null());
        if let Some(directory) = request.working_directory {
            command.current_dir(directory);
        }
        for (name, value) in &self.additions {
            command.env(name, value);
        }
        for (name, value) in request.environment_additions {
            command.env(name, value);
        }
        for name in &self.removals {
            command.env_remove(name);
        }
        for name in request.environment_removals {
            command.env_remove(name);
        }
        let bound: Duration = Duration::from_millis(request.deadline_milliseconds);
        match output_of_within_bound(&mut command, bound) {
            Ok(output) => {
                let status: i32 = output.status.code().unwrap_or(-1);
                return GateCommandOutcome {
                    status,
                    stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
                    stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
                    timed_out: false,
                    problem: None,
                };
            }
            Err(error) => {
                let timed_out: bool = error.kind() == std::io::ErrorKind::TimedOut;
                let problem: Option<String> = if timed_out {
                    None
                } else {
                    Some(error.to_string())
                };
                return GateCommandOutcome {
                    status: -1,
                    stdout: String::new(),
                    stderr: String::new(),
                    timed_out,
                    problem,
                };
            }
        }
    }
}

/// What:
///  `gate_command_step_name` is the program and first argument a refusal names.
/// Why:
///  A refusal names the step without echoing every argument.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stepNameOf({ program, args }) { return args.length === 0 ? program : `${program} ${args[0] ?? ''}`; }
/// ```
pub fn gate_command_step_name(
    program: &str,
    args: &[String],
) -> String {
    match args.first() {
        Some(first) => return format!("{program} {first}"),
        None => return program.to_owned(),
    }
}

/// What:
///  `run_gate_command_or_throw` runs one command and refuses on timeout,
///  failed start or nonzero status.
/// Why:
///  Gate snapshot Git queries and image steps need one exact refusal shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runGateCommandOrThrow({ program, args, deadlineMilliseconds, environment, workingDirectory }): Promise<GateCommandOutcome>
/// ```
pub fn run_gate_command_or_throw(
    runner: &mut dyn GateCommandRunner,
    request: &GateCommandRequest<'_>,
) -> Result<GateCommandOutcome, NativeGateError> {
    let outcome: GateCommandOutcome = runner.run_gate(request);
    let step: String = gate_command_step_name(request.program, request.args);
    if outcome.timed_out {
        return Err(NativeGateError::new(format!(
            "{step} was still running after {} ms, the bound it is given, so it was stopped and told nothing.",
            request.deadline_milliseconds
        )));
    }
    if let Some(problem) = outcome.problem.as_deref() {
        return Err(NativeGateError::new(format!(
            "{step} could not be run: {problem}"
        )));
    }
    if outcome.status != 0 {
        let combined: String = format!("{}\n{}", outcome.stderr, outcome.stdout);
        let lines: Vec<String> = last_lines(combined.as_str());
        return Err(NativeGateError::new(format!(
            "{step} failed with status {} and said: {}",
            outcome.status,
            lines.join(" | ")
        )));
    }
    return Ok(outcome);
}
