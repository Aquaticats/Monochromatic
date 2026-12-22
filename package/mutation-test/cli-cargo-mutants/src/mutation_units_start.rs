//! What:
//!  Starting one transient systemd user unit and describing how it went.
//! Why:
//!  The launcher starts each planned unit through systemd-run and prints
//!  the captured refusal text when the unit was not accepted.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { startUnit } from './start-units.ts';
//! ```

/// Import the shared systemd-run program name.
use crate::container_options_constants::SYSTEMD_RUN_PROGRAM;
/// Import the typed command call and runner seam.
use crate::mutation_units_command::{
    CommandCall,
    CommandRunner,
    SharedCommandRunner,
};
/// Import the failure carrier returned by program starts.
use crate::mutation_units_failure::MutationUnitsError;
/// Import the start-line formatter.
use crate::mutation_units_report::format_start_line;
/// Import serialization for fixture comparisons.
use serde::Serialize;

/// What:
///  `StartedUnit` is the outcome of starting one unit:
///  its name,
///  whether systemd-run accepted it and the line the launcher prints.
///  `String` owns the unit name and line because the outcome outlives the call.
/// Why:
///  Launching collects these outcomes and reports the same line for every plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StartedUnit = { unit: string; started: boolean; line: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StartedUnit {
    /// Unit name passed to systemd-run.
    pub unit: String,
    /// True when systemd-run exited with status zero.
    pub started: bool,
    /// The printed line,
    /// either started or the trimmed error text.
    pub line: String,
}

/// What:
///  Start one transient unit with the injected command runner and describe its outcome.
/// Why:
///  The call passes the systemd-run arguments unchanged,
///  captures standard error and never starts a shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = await run({ program: 'systemd-run', args: systemdRunArguments, inheritStdio: false });
/// return { unit, started: outcome.status === 0, line: formatStartLine({ unit, status: outcome.status, stderr: outcome.stderr }) };
/// ```
pub async fn start_unit(
    unit: &str,
    systemd_run_arguments: &[String],
    runner: &mut dyn CommandRunner,
) -> Result<StartedUnit, MutationUnitsError> {
    // What: Build the captured systemd-run call with no environment replacement.
    // Why: The unit receives its environment through its own systemd-run arguments.
    let call: CommandCall = CommandCall {
        program: String::from(SYSTEMD_RUN_PROGRAM),
        args: systemd_run_arguments.to_vec(),
        capture: true,
        environment: None,
    };
    // What: Await the captured result through the injected runner.
    // Why: Tests hand in a recorded stand-in while production uses the shared runner.
    let outcome = runner.run(call).await?;
    // What: Record whether systemd-run exited with status zero.
    // Why: Only status zero means the unit started.
    let started: bool = outcome.status == 0;
    // What: Build the exact line the launcher prints.
    // Why: Failure lines carry the trimmed error or status fallback.
    let line: String = format_start_line(unit, outcome.status, outcome.stderr.as_str());
    // What: Return the typed outcome record.
    // Why: Launching reads the started flag and printed line from it.
    return Ok(StartedUnit {
        unit: String::from(unit),
        started,
        line,
    });
}

/// What:
///  Start one transient unit through the shared program runner.
/// Why:
///  This is the production integration point for actual execution later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await startUnit({ unit, systemdRunArguments });
/// ```
pub async fn start_unit_with_shared_runner(
    unit: &str,
    systemd_run_arguments: &[String],
) -> Result<StartedUnit, MutationUnitsError> {
    // What: Build a stateless shared command runner.
    // Why: Production starts systemd-run through the shared program-watching library.
    let mut runner: SharedCommandRunner = SharedCommandRunner;
    // What: Delegate to the injected entry point with that runner.
    // Why: One implementation covers stand-in and production paths.
    return start_unit(unit, systemd_run_arguments, &mut runner).await;
}
