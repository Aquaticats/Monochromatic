//! What:
//!  The runnable fuzz controls executable's workflow binding.
//!  It parses the command words with clap,
//!  calls the tested planted-controls workflow over the resolved source repository and working directory,
//!  and prints every line and refusal through the supplied output sink.
//! Why:
//!  This is the Rust equivalent of `package/git-policy/cli.fuzz/bin/planted-controls.ts`
//!  without duplicating the workflow,
//!  evidence or process runner logic.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const baseline = await controls({ root }); ... console.log(lines); throw error;
//! ```

/// What:
///  `FuzzCommandOutput`,
///  `stderr_line` and `stdout_line` write the report to an injectable sink.
///  Their sibling `println!` would write only to this process's streams and hide test output.
/// Why:
///  The binary passes `ProcessOutput` while tests capture both streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(line); console.error(`${name}: ${message}`);
/// ```
use crate::fuzz_command_output::{
    FuzzCommandOutput,
    stderr_line,
    stdout_line,
};
/// What:
///  `accept_arguments` validates the ignored command words through clap.
/// Why:
///  The TypeScript script accepts any arguments without changing its behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.argv.slice(2);
/// ```
use crate::fuzz_controls_executable_arguments::accept_arguments;
/// What:
///  `FuzzControlsExecutableError` carries the typed failure reported to callers.
/// Why:
///  The runner answers success or one typed refusal while printing the captured stderr line itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new NativeVerificationError(...);
/// ```
use crate::fuzz_controls_executable_error::FuzzControlsExecutableError;
/// What:
///  `FuzzControlsExecutableLocations` holds the resolved repository and working directory.
/// Why:
///  The workflow copies sources from the repository and writes evidence under the working directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Locations = { readonly repository: string; readonly workingDirectory: string };
/// ```
use crate::fuzz_controls_executable_location::FuzzControlsExecutableLocations;
/// What:
///  `RunsGeneratorControls` is the controls-runner seam the workflow accepts.
/// Why:
///  Production passes a supervised cargo runner while tests pass a recorded outcome or inert stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ControlsRunner = { controls(root: string): Promise<ControlsOutcome> };
/// ```
use crate::fuzz_controls_planted_run::RunsGeneratorControls;
/// What:
///  `run_planted_controls` is the tested top-level planted-control workflow.
/// Why:
///  The executable binds to it instead of duplicating copy,
///  edit,
///  evidence or refusal logic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // top-level await of planted-controls.ts
/// ```
use crate::fuzz_controls_planted_workflow::run_planted_controls;
/// What:
///  `Duration` is the controls run ceiling handed to the supervised runner.
///  Its sibling `Instant` would be a clock reading rather than a bound.
/// Why:
///  Every supported controls child run has a deadline so no caller waits indefinitely.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadlineMilliseconds = 60_000;
/// ```
use std::time::Duration;

/// What:
///  `GENERATOR_CONTROLS_DEADLINE_SECONDS` bounds one controls child run,
///  one hour in seconds.
///  The plan records one planted campaign of twenty-eight controls taking about 24 minutes,
///  so one hour keeps ample headroom for a single controls run over a fresh copy.
/// Why:
///  The TypeScript script has no timeout,
///  while the repository requires no unbounded wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadlineMilliseconds = 3_600_000;
/// ```
pub const GENERATOR_CONTROLS_DEADLINE_SECONDS: u64 = 3_600;

/// What:
///  `generator_controls_deadline` returns the bounded duration for one controls child run.
/// Why:
///  The binary builds `SupervisedGeneratorControls::cargo` with this one deadline value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadline = Duration.fromSeconds(3_600);
/// ```
pub fn generator_controls_deadline() -> Duration {
    // What: Build the duration from the named whole-second constant.
    // Why:  The limit value stays declared and justified in one place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Duration.ofSeconds(GENERATOR_CONTROLS_DEADLINE_SECONDS);
    // ```
    return Duration::from_secs(GENERATOR_CONTROLS_DEADLINE_SECONDS);
}

/// What:
///  `run_controls_executable` runs the planted controls workflow and writes its report through `output`.
///  It prints every line collected before a refusal to stdout,
///  then the refused error's `Name: message` line to stderr,
///  and returns the typed error.
/// Why:
///  This is the callable body of `planted-controls.ts` with the same stdout and refusal contract.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runPlantedControlsCli({ arguments, locations, controls, output }) {
///   ignore(arguments);
///   try {
///     const report = await runPlantedControls(locations.repository, locations.workingDirectory, controls);
///     for (const line of report.lines) output.stdoutLine(line);
///   } catch (failure) {
///     for (const line of failure.lines) output.stdoutLine(line);
///     output.stderrLine(`${failure.error.name}: ${failure.error.message}`);
///     throw failure.error;
///   }
/// }
/// ```
pub fn run_controls_executable(
    arguments: &[String],
    locations: &FuzzControlsExecutableLocations,
    controls: &dyn RunsGeneratorControls,
    output: &mut dyn FuzzCommandOutput,
) -> Result<(), FuzzControlsExecutableError> {
    // What: Parse every command word with clap while keeping the TypeScript ignore behavior.
    // Why:  A clap collection failure is the first refusal the executable can report.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // planted-controls.ts ignores process.argv.slice(2)
    // ```
    if let Err(error) = accept_arguments(
        crate::fuzz_controls_executable_arguments::EXECUTABLE_PROGRAM_NAME,
        arguments,
    ) {
        // What: Write the argument refusal line before returning it.
        // Why:  Every executable refusal appears on standard error once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.error(`${error.name}: ${error.message}`);
        // ```
        stderr_line(output, error.report().as_str());
        // What: Return the typed argument refusal to the caller.
        // Why:  The binary maps it to exit status one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw error;
        // ```
        return Err(error);
    }
    // What: Run the planted controls workflow over the resolved source and working locations.
    // Why:  The tested workflow owns copy, baseline, plants, evidence writes and refusal checks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = await runPlantedControls(locations.repository, locations.workingDirectory, controls);
    // ```
    match run_planted_controls(
        locations.repository.as_path(),
        locations.working_directory.as_path(),
        controls,
    ) {
        Ok(report) => {
            // What: Print every report line in captured order.
            // Why:  Baseline, plant observations and evidence line are the user-facing stdout.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const line of result.lines) console.log(line);
            // ```
            for line in &report.lines {
                stdout_line(output, line.as_str());
            }
            // What: Return success after every line is written.
            // Why:  A noticed plant set and retained evidence end with exit status zero.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return;
            // ```
            return Ok(());
        }
        Err(failure) => {
            // What: Print every line the workflow printed before refusing.
            // Why:  A baseline line or observed plants stay visible before the stderr refusal.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const line of failure.lines) console.log(line);
            // ```
            for line in &failure.lines {
                stdout_line(output, line.as_str());
            }
            // What: Wrap the workflow refusal in the executable error type.
            // Why:  The same report prints its TypeScript class name and sentence.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const error = failure.error;
            // ```
            let error: FuzzControlsExecutableError =
                FuzzControlsExecutableError::from(failure.error);
            // What: Write the one refusal line to standard error.
            // Why:  The captured rejection path is `Name: message` followed by a newline.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.error(`${error.name}: ${error.message}`);
            // ```
            stderr_line(output, error.report().as_str());
            // What: Return the typed refusal to the caller.
            // Why:  The binary maps it to exit status one without printing it twice.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw error;
            // ```
            return Err(error);
        }
    }
}
