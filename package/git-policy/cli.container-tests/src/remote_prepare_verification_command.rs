//! What:
//!  Run one verification command through an injected runner and turn failures into
//!  NativeVerificationError.
//! Why:
//!  The image and build-context steps capture command output,
//!  reject a failed start or nonzero status,
//!  and report the step name and status in one sentence.
//!  Captured from `package/git-policy/cli/bin/native-verification-process.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // await runCommand({ command, args, capture: true, allowFailure: false, deadlineMilliseconds })
//! ```

/// What:
/// imports GateCommandOutcome,
/// GateCommandRequest,
/// GateCommandRunner,
/// gate_command_step_nam.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_gate_command::{
    GateCommandOutcome,
    GateCommandRequest,
    GateCommandRunner,
    gate_command_step_name,
};
/// What:
/// imports crate::remote_prepare_verification_error::NativeVerificationError.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_verification_error::NativeVerificationError;

/// What:
///  `status_text` renders a command status the way the TypeScript message spells it.
/// Why:
///  A command with no exit code prints `none` beside its warning or refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(outcome.status ?? 'none');
/// ```
pub fn status_text(outcome: &GateCommandOutcome) -> String {
    if outcome.status == -1 || outcome.timed_out || outcome.problem.is_some() {
        return String::from("none");
    }
    return outcome.status.to_string();
}

/// What:
///  `run_verification_command_or_throw` runs one captured command and refuses on failure.
/// Why:
///  Build-context metadata,
///  vendoring and image inspection fail the step with a typed sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runCommand({ command, args, capture: true, allowFailure: false, deadlineMilliseconds }): Promise<CommandOutcome>
/// ```
pub fn run_verification_command_or_throw(
    runner: &mut dyn GateCommandRunner,
    request: &GateCommandRequest<'_>,
) -> Result<GateCommandOutcome, NativeVerificationError> {
    let outcome: GateCommandOutcome = runner.run_gate(request);
    let step: String = gate_command_step_name(request.program, request.args);
    if outcome.timed_out {
        return Err(NativeVerificationError::new(format!(
            "{step} was still running after {} ms, the bound it is given, so it and everything it started were stopped.",
            request.deadline_milliseconds
        )));
    }
    if let Some(problem) = outcome.problem.as_deref() {
        return Err(NativeVerificationError::new(format!(
            "{step} could not be run: {problem}"
        )));
    }
    if outcome.status != 0 {
        return Err(NativeVerificationError::new(format!(
            "{step} failed (status {}, signal none). {}",
            outcome.status, outcome.stderr
        )));
    }
    return Ok(outcome);
}
