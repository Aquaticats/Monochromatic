//! What:
//!  Runs one gate command without a shell under its deadline and reports its exit,
//!  its output and whether the deadline stopped it,
//!  and refuses a failed command in one sentence.
//! Why:
//!  The gate checks ask Git,
//!  systemd and other steps one bounded question each;
//!  a refusal names the step,
//!  its status or deadline,
//!  and the last lines it printed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = await runGateCommand({ program, args, deadlineMilliseconds });
//! const answered = await runGateCommandOrThrow({ program, args, deadlineMilliseconds });
//! ```

/// Import the shared bounded program runner.
use crate::gate_child_bounded_process::GateChildBoundedError;
/// Import the shared bounded request record.
use crate::gate_child_bounded_process::GateChildBoundedRequest;
/// Import the shared bounded program entry.
use crate::gate_child_bounded_process::run_bounded_program;
/// Import the gate's refusal error.
use crate::gate_verdict_error::NativeGateError;
/// Import JavaScript-compatible trimmed last lines.
use git_policy_rented_try::guest_script_step_ending::last_lines;
/// Import the ordered environment map.
use std::collections::BTreeMap;
/// Import working-directory path values.
use std::path::PathBuf;

/// Largest output a gate command may print on one stream before it is cut off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const captureLimitBytes = 16_777_216;
/// ```
pub const GATE_CAPTURE_LIMIT_BYTES: usize = 16_777_216;

/// What one gate command printed and how it ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateCommandOutcome = { status: number; stdout: string; stderr: string; timedOut: boolean; problem?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GateChildCommandOutcome {
    /// Status the command exited with,
    /// or minus one when it never ran to an exit.
    pub status: i32,
    /// What it printed on standard output.
    pub stdout: String,
    /// What it printed on standard error.
    pub stderr: String,
    /// Whether its deadline stopped it instead of it ending by itself.
    pub timed_out: bool,
    /// Why it never ran to an exit,
    /// when it never did.
    pub problem: Option<String>,
}

/// One gate command request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Request { program: string; args: string[]; deadlineMilliseconds: number; environment?: Record<string,string>; workingDirectory?: string }
/// ```
pub struct GateChildCommandRequest {
    /// The program found on `PATH` or given by path.
    pub program: String,
    /// Its arguments,
    /// each kept whole.
    pub args: Vec<String>,
    /// How long it may run before its process group is stopped.
    pub deadline_milliseconds: u64,
    /// Its explicit environment,
    /// or the inherited environment when absent.
    pub environment: Option<BTreeMap<String, String>>,
    /// Where it runs,
    /// or the current directory when absent.
    pub working_directory: Option<PathBuf>,
}

/// How a gate command is named in a refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stepNameOf({ program, args }): string { return args.length === 0 ? program : `${program} ${args[0]}`; }
/// ```
pub fn step_name_of(
    program: &str,
    args: &[String],
) -> String {
    if args.is_empty() {
        return program.to_owned();
    }
    let first: &str = args[0].as_str();
    return format!("{program} {first}");
}

/// Run one gate command and report how it ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runGateCommand(request): Promise<GateCommandOutcome>
/// ```
pub async fn run_gate_command(request: GateChildCommandRequest) -> GateChildCommandOutcome {
    let program: String = request.program.clone();
    let step_name: String = step_name_of(request.program.as_str(), request.args.as_slice());
    let bounded = GateChildBoundedRequest {
        program: request.program,
        args: request.args,
        environment: request.environment,
        working_directory: request.working_directory,
        capture: true,
        capture_limit_bytes: GATE_CAPTURE_LIMIT_BYTES,
        deadline_milliseconds: request.deadline_milliseconds,
    };
    return match run_bounded_program(bounded).await {
        Ok(outcome) => match outcome.status {
            Some(code) => GateChildCommandOutcome {
                status: code,
                stdout: outcome.stdout,
                stderr: outcome.stderr,
                timed_out: false,
                problem: None,
            },
            None => GateChildCommandOutcome {
                status: -1,
                stdout: outcome.stdout,
                stderr: outcome.stderr,
                timed_out: false,
                problem: Some(format!("Command failed: {program} {step_name}")),
            },
        },
        Err(error) => match error {
            GateChildBoundedError::TimedOut {
                ..
            } => GateChildCommandOutcome {
                status: -1,
                stdout: String::new(),
                stderr: String::new(),
                timed_out: true,
                problem: None,
            },
            GateChildBoundedError::Overflow {
                stream_name,
                stdout,
                stderr,
                ..
            } => GateChildCommandOutcome {
                status: -1,
                stdout,
                stderr,
                timed_out: false,
                problem: Some(format!("{stream_name} maxBuffer length exceeded")),
            },
            GateChildBoundedError::Refused {
                message,
            } => GateChildCommandOutcome {
                status: -1,
                stdout: String::new(),
                stderr: String::new(),
                timed_out: false,
                problem: Some(message),
            },
        },
    };
}

/// Run one gate command and refuse unless it ran to a zero exit inside its deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runGateCommandOrThrow(request): Promise<GateCommandOutcome> {
///   const outcome = await runGateCommand(request);
///   if (outcome.timedOut) throw new NativeGateError(`${step} was still running after ${ms} ms, the bound it is given, so it was stopped and told nothing.`);
///   if (outcome.problem !== undefined) throw new NativeGateError(`${step} could not be run: ${outcome.problem}`);
///   if (outcome.status !== 0) throw new NativeGateError(`${step} failed with status ${outcome.status} and said: ${lastLines(outcome.stderr + '\n' + outcome.stdout).join(' | ')}`);
///   return outcome;
/// }
/// ```
pub async fn run_gate_command_or_throw(
    request: GateChildCommandRequest
) -> Result<GateChildCommandOutcome, NativeGateError> {
    let step: String = step_name_of(request.program.as_str(), request.args.as_slice());
    let deadline: u64 = request.deadline_milliseconds;
    let outcome: GateChildCommandOutcome = run_gate_command(request).await;
    if outcome.timed_out {
        return Err(NativeGateError::new(format!(
            "{step} was still running after {deadline} ms, the bound it is given, so it was stopped and told nothing."
        )));
    }
    if let Some(problem) = outcome.problem.as_deref() {
        return Err(NativeGateError::new(format!(
            "{step} could not be run: {problem}"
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
