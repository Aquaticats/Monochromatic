//! The injected unit-launch operation over the shared bounded runner.
//!
//! What:
//!  `UnitLauncher` names the one operation that queues a transient systemd unit,
//!  and `SharedUnitLauncher` implements it with the shared command runner over `systemd-run`.
//! Why:
//!  The start and main tip code depends on the injected operation instead of starting units directly,
//!  so tests can supply a native stand-in while production keeps the shared runner.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // startGateUnit called runGateCommandOrThrow with systemdRunProgram directly.
//! ```

/// Import the bounded command outcome and runner.
///
/// What:
///     `GateCommandInput`,
///     `GateCommandOutcome` and `run_gate_command_or_throw` start a program through the shared runner.
/// Why:
///     the production launcher keeps the same bound,
///     output capture and refusal sentences as the other gate steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGateCommandOrThrow } from './native-gate-run.ts';
/// ```
use crate::gate_scope_run::{
    GateCommandInput,
    GateCommandOutcome,
    run_gate_command_or_throw,
};
/// Import the gate refusal type.
///
/// What:
///     `NativeGateError` is the refusal a failed unit start returns.
/// Why:
///     callers report a refused start in their own words through this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
use crate::gate_verdict_error::NativeGateError;
/// Import the shared `systemd-run` program word.
///
/// What:
///     `SYSTEMD_RUN_PROGRAM` is `systemd-run`.
/// Why:
///     the production launcher names the program once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { systemdRunProgram } from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts/constants.ts';
/// ```
use crate::gate_scope_unit::SYSTEMD_RUN_PROGRAM;

/// The one operation that queues a transient systemd unit.
///
/// What:
///     `UnitLauncher::launch` takes the complete `systemd-run` argument array and its deadline,
///     answering the command outcome or the refusal;
///     its sibling a function pointer could carry no recorded test state.
/// Why:
///     injecting this operation lets tests use a native stand-in and production use the shared runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UnitLauncher = (args: readonly string[], deadlineMilliseconds: number) => Promise<GateCommandOutcome>;
/// ```
pub trait UnitLauncher {
    /// Queue one transient unit.
    ///
    /// What:
    ///     runs `systemd-run` with the complete arguments and bound,
    ///     or answers the outcome a stand-in returns.
    /// Why:
    ///     start code treats a refused start as one refusal and queues nothing else.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await launch(args, deadlineMilliseconds);
    /// ```
    fn launch(
        &mut self,
        arguments: &[String],
        deadline_milliseconds: u64,
    ) -> Result<GateCommandOutcome, NativeGateError>;
}

/// The production launcher over the shared bounded runner.
///
/// What:
///     `SharedUnitLauncher` is a unit struct whose launch calls `run_gate_command_or_throw` with `systemd-run`.
/// Why:
///     production must start units only through the shared runner,
///     with no direct process call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runGateCommandOrThrow({ program: systemdRunProgram, args: arguments, deadlineMilliseconds });
/// ```
pub struct SharedUnitLauncher;

/// Queues one transient unit through the shared bounded runner with the inherited environment and working directory.
impl UnitLauncher for SharedUnitLauncher {
    /// Queue one transient unit through the shared runner.
    ///
    /// What:
    ///     calls `run_gate_command_or_throw` with inherited environment and working directory.
    /// Why:
    ///     the gate commands keep the bounds and refusal sentences of every other step.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runGateCommandOrThrow({ program: 'systemd-run', args, deadlineMilliseconds });
    /// ```
    fn launch(
        &mut self,
        arguments: &[String],
        deadline_milliseconds: u64,
    ) -> Result<GateCommandOutcome, NativeGateError> {
        return run_gate_command_or_throw(GateCommandInput {
            program: SYSTEMD_RUN_PROGRAM,
            args: arguments,
            deadline_milliseconds,
            environment: None,
            working_directory: None,
        });
    }
}
