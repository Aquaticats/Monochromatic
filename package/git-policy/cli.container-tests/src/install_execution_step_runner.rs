//! What:
//!  Runs one planned install step and prints its exit status and summary lines.
//! Why:
//!  The captured step runner names a failed step before its refusal,
//!  prints the lines carrying the step's markers,
//!  and returns both streams for the caller's next decision.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { runStep } from './native-install-step-runner.ts';
//! ```

/// Import the command request,
/// runner seam,
/// refusal builder and real bounded runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGateCommandOrThrow } from './native-gate-run.ts';
/// import { promptlessGitSettings } from './native-gate-paths.ts';
/// ```
use crate::install_execution_command::{
    InstallCommandOutcome,
    InstallCommandRequest,
    InstallCommandRunner,
    RealInstallCommandRunner,
    environment_with_promptless_git_settings,
    run_command_or_throw,
};
/// Import the refusal type shared with the installation helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // new NativeGateError(message)
/// ```
use crate::installation_gate_error::InstallationGateError;
/// Import the planned step record and the printed step name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type InstallStep, stepNameOf } from './native-install-steps.ts';
/// ```
use crate::installation_steps::{
    InstallStep,
    step_name_of,
    summary_lines_of,
};
/// Import `Duration` for how long the step may run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // deadlineMilliseconds
/// ```
use std::time::Duration;

/// What:
///  `run_step_with` runs one step through the given command runner,
///  prints its exit line and summary lines,
///  and answers both streams combined with one newline between them.
///  Its sibling `run_step` uses the real process runner and this process's
///  environment.
/// Why:
///  Tests can supply scripted outcomes without changing process-wide variables,
///  while the binary runs the real bounded commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runStep({ step, deadlineMilliseconds }): Promise<string> {
///   const answered = await runStepCommand({ step, deadlineMilliseconds });
///   printLine(`== ${stepNameOf({ step })}: exit ${answered.status}`);
///   for (const line of summaryLinesOf({ output: `${answered.stdout}\n${answered.stderr}`, markers: step.markers })) printLine(line);
///   return `${answered.stdout}\n${answered.stderr}`;
/// }
/// ```
pub fn run_step_with(
    runner: &mut dyn InstallCommandRunner,
    step: &InstallStep,
    deadline: Duration,
    environment: &[(String, String)],
    print_line: &mut dyn FnMut(&str),
) -> Result<String, InstallationGateError> {
    // What:
    //  `request` owns the command request with the step's checkout as the
    //  working directory and the promptless Git settings overlaid.
    //  Its siblings would be a borrowed request (needs the overlay vector to
    //  outlive the call) or process-wide environment changes (forbidden).
    // Why:
    //  The captured runner gives every install step those Git settings and runs
    //  it in the step's repository.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = {
    //   program: step.program,
    //   args: step.args,
    //   deadlineMilliseconds,
    //   environment: { ...process.env, ...promptlessGitSettings },
    //   workingDirectory: step.repository,
    // };
    // ```
    let request: InstallCommandRequest = InstallCommandRequest {
        program: step.program.clone(),
        args: step.args.clone(),
        deadline,
        environment: environment_with_promptless_git_settings(environment),
        working_directory: std::path::PathBuf::from(step.repository.as_str()),
    };
    // What: `outcome` is the runner's captured result for this step.
    // Why:  The refusal builder checks timeout, problem and exit status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = await runGateCommand(request);
    // ```
    let outcome: InstallCommandOutcome = runner.run(&request);
    // What:
    //  `answered` is the successful outcome or the captured refusal.
    // Why:
    //  A failed step is refused before any exit line or summary line prints.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answered = await runGateCommandOrThrow(request);
    // ```
    let answered: InstallCommandOutcome = match run_command_or_throw(&request, outcome) {
        Ok(completed) => completed,
        Err(error) => {
            // What:
            //  `wrapped` names the whole step before the captured refusal
            //  sentence, as the TypeScript catch block does.
            // Why:
            //  A coordinator reads which step failed, not only its first
            //  argument.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new NativeGateError(`the step ${stepNameOf({ step })} did not succeed: ${error.message}`, { cause: error });
            // ```
            let wrapped: InstallationGateError = InstallationGateError::new(format!(
                "the step {} did not succeed: {}",
                step_name_of(step),
                error.message()
            ));
            // What: `Err` returns the wrapped step refusal.
            // Why:  The caller reports the named step.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw wrapped;
            // ```
            return Err(wrapped);
        }
    };
    // What: `exit_line` is the captured exit status line for this step.
    // Why:
    //  The install's printed log shows each step and its status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const exitLine = `== ${stepNameOf({ step })}: exit ${answered.status}`;
    // ```
    let exit_line: String = format!("== {}: exit {}", step_name_of(step), answered.status);
    // What: `print_line` writes the exit status line.
    // Why:
    //  The line is product output of the install, not a log record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // printLine(exitLine);
    // ```
    print_line(exit_line.as_str());
    // What:
    //  `combined` owns standard output then a newline then standard error.
    // Why:
    //  Both the summary filter and the returned value read this join.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = `${answered.stdout}\n${answered.stderr}`;
    // ```
    let combined: String = format!("{}\n{}", answered.stdout, answered.stderr);
    // What:
    //  `summary_lines` selects at most forty lines holding a step marker.
    // Why:
    //  The report keeps moved,
    //  wrote and installed lines and drops download noise.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const summary = summaryLinesOf({ output: combined, markers: step.markers });
    // ```
    let summary_lines: Vec<String> = summary_lines_of(combined.as_str(), step.markers.as_slice());
    // What: `for` prints each kept summary line in output order.
    // Why:
    //  Every kept line is product output of the install.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of summary) printLine(line);
    // ```
    for line in &summary_lines {
        // What: `line.as_str()` lends one summary line to the printer.
        // Why:  The printer only reads the text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // printLine(line);
        // ```
        print_line(line.as_str());
    }
    // What: `combined` returns both captured streams with one newline between.
    // Why:
    //  The install checks whether the update step printed anything.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${answered.stdout}\n${answered.stderr}`;
    // ```
    return Ok(combined);
}

/// What:
///  `run_step` runs one step through the real bounded process runner and this
///  process's environment.
///  Its sibling `run_step_with` takes an injected runner and explicit environment.
/// Why:
///  The captured `runStep` reads this process's environment and starts the real
///  program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function runStep({ step, deadlineMilliseconds }): Promise<string> {
///   return await runStepWith(realRunner, step, deadlineMilliseconds, process.env, printLine);
/// }
/// ```
pub fn run_step(
    step: &InstallStep,
    deadline: Duration,
    print_line: &mut dyn FnMut(&str),
) -> Result<String, InstallationGateError> {
    // What:
    //  `environment` owns this process's environment pairs for the child
    //  command (sibling slice would borrow a temporary map).
    // Why:
    //  The real child receives the process environment plus promptless Git
    //  settings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = Object.entries(process.env).filter(([, value]) => value !== undefined);
    // ```
    let environment: Vec<(String, String)> = std::env::vars().collect();
    // What: `runner` is a value of the real command runner type.
    // Why:
    //  The captured function uses the real process runner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runner = realRunner;
    // ```
    let mut runner: RealInstallCommandRunner = RealInstallCommandRunner;
    // What: `run_step_with` runs the step and returns its combined output.
    // Why:
    //  One implementation serves both the binary and the scripted tests.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await runStepWith(runner, step, deadlineMilliseconds, environment, printLine);
    // ```
    return run_step_with(
        &mut runner,
        step,
        deadline,
        environment.as_slice(),
        print_line,
    );
}
