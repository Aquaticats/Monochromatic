//! What:
//!  The destroy step,
//!  the all-step lifecycle and the reporter of the guest snapshot schedule driver.
//! Why:
//!  Destroy either keeps the guest with one printed line or runs the recipe's destroy step,
//!  while all runs create,
//!  prepare,
//!  build,
//!  arm and destroy in order through the shared whole-run lifecycle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! async function destroy({ chosen, keepGuest }) { ... }
//! async function all({ chosen }) { await runWholeGuestRun({ label, chosen, keepGuest, steps }); }
//! ```

/// Import the shared whole-run lifecycle types and runner.
/// What:
///     `run_whole_guest_run` performs create,
///     prepare,
///     work and destroy in order and reports destruction failures beside the first refusal;
///     `GuestRunStepSet` and `GuestRunReporter` are its injected seams.
/// Why:
///     The all step must keep the same order and multiple-failure reporting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runWholeGuestRun } from './mvm-guest-whole-run.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_whole_run::{
    GuestRunReporter,
    GuestRunStepSet,
    run_whole_guest_run,
};
/// Import the shared guest recipe helper.
/// What:
///     `recipe` runs one visible recipe step over the injected runner;
///     the sibling `host` runs a logged required command.
/// Why:
///     Destroy and the all step's destroy both ask the recipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { recipe } from './mvm-guest-host-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_host_command::recipe;
/// Import the program runner trait and chosen/refusal records.
/// What:
///     `ProgramRunner` starts commands,
///     `GuestChosen` names the guest,
///     and `GuestScriptRefusal` carries typed refusals;
///     the sibling lifecycle reporter writes real process streams.
/// Why:
///     The lifecycle is generic over an injected runner and prints through the shared stdout record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestDriverError } from './mvm-guest-error.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the chosen guest name and log folder record.
/// What:
///     `GuestChosen` holds the guest's name and its log folder.
/// Why:
///     The destroy step,
///     the reporter methods and the step set take one to name the guest and find its logs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from './mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the typed refusal the steps and reporter keep.
/// What:
///     `GuestScriptRefusal` keeps the original error class,
///     `GuestDriverError` or a plain `Error`,
///     beside the exact sentence a person reads.
/// Why:
///     The destroy step answers one and the reporter keeps a failed write as one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new GuestDriverError('mvm recipe destroy exited 1; see guest-destroy.log');
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// Import the lifecycle label and the step functions.
/// What:
///     `LIFECYCLE_LABEL` is the fixed driver label,
///     and the step functions perform one part each;
///     the sibling constants file holds the rest of the driver's words.
/// Why:
///     The all step composes the same steps the other commands run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // steps are the driver's own create, prepare, buildAndRunTheArm and destroy functions.
/// ```
/// Import the fixed driver label.
/// What:
///     `LIFECYCLE_LABEL` is the label every line of this driver carries.
/// Why:
///     The reporter prefix the keep and failure lines with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIFECYCLE_LABEL = 'git-policy snapshot-schedule guest';
/// ```
use crate::check_guest_snapshot_schedule_constants::LIFECYCLE_LABEL;
/// Import the borrowed run context.
/// What:
///     `CheckGuestSnapshotScheduleRunContext` carries the backend,
///     package root and host environment.
/// Why:
///     The destroy step reads the backend from it and the step set holds one for its run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // backend, packageRoot and the host environment are module-level.
/// ```
use crate::check_guest_snapshot_schedule_context::CheckGuestSnapshotScheduleRunContext;
/// Import the driver's create step.
/// What:
///     `run_check_guest_snapshot_schedule_create_step` reads the machine listing and runs the recipe's create step.
/// Why:
///     The `all` step's step set runs creation through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCheckGuestSnapshotScheduleCreateStep } from './check-guest-snapshot-schedule-create-step.ts';
/// ```
use crate::check_guest_snapshot_schedule_create_step::run_check_guest_snapshot_schedule_create_step;
/// Import the guest-facts conversion.
/// What:
///     `facts_of_chosen(chosen)` copies the guest name and log folder into `GuestFacts`.
/// Why:
///     The destroy step hands one to the recipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = { name: chosen.name, logDir: chosen.logDir };
/// ```
use crate::check_guest_snapshot_schedule_environment::facts_of_chosen;
/// Import the driver's prepare,
/// build and arm steps.
/// What:
///     `run_check_guest_snapshot_schedule_prepare_step`,
///     `run_check_guest_snapshot_schedule_build_step` and `run_check_guest_snapshot_schedule_arm_step` run those three
///     parts inside the guest.
/// Why:
///     The `all` step's step set runs preparation through the first and both remaining steps through `work`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCheckGuestSnapshotScheduleArmStep, runCheckGuestSnapshotScheduleBuildStep, runCheckGuestSnapshotSchedulePrepareStep } from './check-guest-snapshot-schedule-guest-steps.ts';
/// ```
use crate::check_guest_snapshot_schedule_guest_steps::{
    run_check_guest_snapshot_schedule_arm_step,
    run_check_guest_snapshot_schedule_build_step,
    run_check_guest_snapshot_schedule_prepare_step,
};
/// Import the shared stdout writer.
/// What:
///     `CheckGuestSnapshotScheduleStdout` wraps one `Write` sink so the arm step and lifecycle reporter share one
///     ordered output stream.
/// Why:
///     The destroy step writes its keep line through it and the reporter holds one for the kept line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(`kept ${chosen.name}\n`);
/// ```
use crate::check_guest_snapshot_schedule_stdout::CheckGuestSnapshotScheduleStdout;
/// Import the standard `Write` trait bound.
/// What:
///     `Write` is the output trait the shared stdout record wraps;
///     the sibling `Read` covers input instead.
/// Why:
///     The destroy step and reporter write lines through the stdout record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(text);
/// ```
use std::io::Write;

/// What:
///  Run the destroy step,
///  either printing the kept guest name or calling the recipe's destroy step.
///  `runner` starts the recipe command,
///  `context` supplies the backend,
///  `chosen` names the guest and logs,
///  `keep_guest` chooses between printing and destroying,
///  and `stdout` receives the keep line.
/// Why:
///  A run asked to keep its guest must leave the guest standing and say its name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function destroy({ chosen, keepGuest }) {
///   if (keepGuest) { process.stdout.write(`kept ${chosen.name}\n`); return; }
///   await recipe({ chosen, step: 'destroy' });
/// }
/// ```
pub fn run_check_guest_snapshot_schedule_destroy_step<
    Runner: ProgramRunner,
    Writer: Write,
>(
    runner: &mut Runner,
    context: &CheckGuestSnapshotScheduleRunContext<'_>,
    chosen: &GuestChosen,
    keep_guest: bool,
    stdout: &CheckGuestSnapshotScheduleStdout<'_, Writer>,
) -> Result<(), GuestScriptRefusal> {
    // What: Branch on whether this run keeps its guest.
    // Why: A kept guest is not destroyed and its name is printed once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (keepGuest) { process.stdout.write(`kept ${chosen.name}\n`); return; }
    // ```
    if keep_guest {
        // What: `kept_line` names the guest left standing.
        // Why: A person reading the run knows which guest stayed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const line = `kept ${chosen.name}\n`;
        // ```
        let kept_line: String = format!("kept {}\n", chosen.name);
        // What: Write the keep line to standard output.
        // Why: The driver's output reports the kept guest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.stdout.write(line);
        // ```
        stdout.write_text(kept_line.as_str())?;
        return Ok(());
    }
    // What: `facts` names the guest and log folder for the recipe step.
    // Why: The shared recipe helper takes `GuestFacts`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const facts = { name: chosen.name, logDir: chosen.logDir };
    // ```
    let facts = facts_of_chosen(chosen);
    // What: Run the recipe's destroy step.
    // Why: The recipe owns the backend's teardown commands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await recipe({ chosen: facts, step: 'destroy' });
    // ```
    return recipe(runner, &facts, "destroy", &[], context.backend);
}

/// What:
///  The reporter that writes kept,
///  no-guest-destroyed and destruction-also-failed lines to the run's streams.
///  `stdout` and `stderr` are borrowed for the run,
///  and `error` remembers a failed write because the shared reporter trait returns no error.
/// Why:
///  The all step must print the same lines and ordering as the TypeScript
///  driver while staying testable with injected writers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(...); console.error(...);
/// ```
pub struct CheckGuestSnapshotScheduleReporter<
    'stdout,
    'writer,
    'error,
    Writer: Write,
    ErrorWriter: Write,
> {
    /// The shared standard-output record the kept line goes to.
    pub stdout: &'stdout CheckGuestSnapshotScheduleStdout<'writer, Writer>,
    /// The standard-error writer the failure lines go to.
    pub stderr: &'error mut ErrorWriter,
    /// The first failed write,
    /// kept until the lifecycle returns.
    pub error: Option<GuestScriptRefusal>,
}

/// What:
///     `impl GuestRunReporter for CheckGuestSnapshotScheduleReporter` prints the shared whole-run lifecycle's three
///     lines:
///     the kept line through the stdout writer,
///     and the no-guest-destroyed and destruction-also-failed lines through stderr.
/// Why:
///     The `all` step hands this reporter to `run_whole_guest_run` and checks its kept error afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(`${label}: --keep-guest kept '${chosen.name}' to inspect and destroy`); console.error(...);
/// ```
impl<'stdout, 'writer, 'error, Writer: Write, ErrorWriter: Write> GuestRunReporter
    for CheckGuestSnapshotScheduleReporter<'stdout, 'writer, 'error, Writer, ErrorWriter>
{
    /// What:
    ///  Print the line that a run kept its guest for inspection.
    ///  `label` and `chosen` are borrowed and the result is no value.
    /// Why:
    ///  A person inspecting a failed run reads which guest stayed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// console.log(`${label}: --keep-guest kept '${chosen.name}' to inspect and destroy`);
    /// ```
    fn kept_guest(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    ) {
        // What: Build the keep-guest line from the label and guest name.
        // Why: The text matches the shared terminal reporter.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // `${label}: --keep-guest kept '${chosen.name}' to inspect and destroy\n`;
        // ```
        let line: String = format!(
            "{label}: --keep-guest kept '{}' to inspect and destroy\n",
            chosen.name
        );
        // What: Write the line and keep the first write failure.
        // Why: The trait has no error return, so the caller checks this field.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.stdout.write(line);
        // ```
        if let Err(write_refusal) = self.stdout.write_text(line.as_str())
            && self.error.is_none()
        {
            self.error = Some(write_refusal);
        }
    }

    /// What:
    ///  Print the line that creation refused and no guest was destroyed.
    ///  `label` and `chosen` are borrowed and the result is no value.
    /// Why:
    ///  A failed creation leaves no guest this run owns to destroy.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// console.error(`${label}: no guest was destroyed, because this run did not create '${chosen.name}'`);
    /// ```
    fn no_guest_destroyed(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    ) {
        // What: Build the no-destroy line naming the label and guest.
        // Why: The line matches the TypeScript stderr text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // `${label}: no guest was destroyed, because this run did not create '${chosen.name}'\n`;
        // ```
        let line: String = format!(
            "{label}: no guest was destroyed, because this run did not create '{}'\n",
            chosen.name
        );
        // What: Write the line to standard error and keep any write failure.
        // Why: The work's refusal stays the reported error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.stderr.write(line);
        // ```
        if let Err(write_refusal) = self.stderr.write_all(line.as_bytes())
            && self.error.is_none()
        {
            self.error = Some(GuestScriptRefusal::plain(write_refusal.to_string()));
        }
    }

    /// What:
    ///  Print the line that destruction also failed beside the first refusal.
    ///  `chosen` and `destruction` are borrowed and the result is no value.
    /// Why:
    ///  A person sees both failures while the first refusal is still the one reported.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// console.error(`git-policy guest run: destroying '${chosen.name}' also failed: ${String(destruction)}`);
    /// ```
    fn destroy_also_failed(
        &mut self,
        chosen: &GuestChosen,
        destruction: &GuestScriptRefusal,
    ) {
        // What: Build the fixed-prefix destruction-failure line.
        // Why: The line matches the TypeScript Error string form.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // `git-policy guest run: destroying '${chosen.name}' also failed: ${destruction.name}: ${destruction.message}\n`;
        // ```
        let line: String = format!(
            "git-policy guest run: destroying '{}' also failed: {}: {}\n",
            chosen.name,
            destruction.name(),
            destruction.message()
        );
        // What: Write the destruction-failure line to standard error.
        // Why: The work's own refusal remains the reported failure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.stderr.write(line);
        // ```
        if let Err(write_refusal) = self.stderr.write_all(line.as_bytes())
            && self.error.is_none()
        {
            self.error = Some(GuestScriptRefusal::plain(write_refusal.to_string()));
        }
    }
}

/// What:
///  The four steps one all run performs over one injected runner and stdout.
/// Why:
///  The shared whole-run lifecycle calls these methods in its fixed order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const steps = { create, prepare, work: buildAndRunTheArm, destroy };
/// ```
struct CheckGuestSnapshotScheduleLifecycle<
    'runner,
    'context,
    'stdout,
    'writer,
    Runner: ProgramRunner,
    Writer: Write,
> {
    /// The runner every step starts its commands through.
    runner: &'runner mut Runner,
    /// The borrowed backend,
    /// package root and environment values.
    context: CheckGuestSnapshotScheduleRunContext<'context>,
    /// The shared stdout writer the arm claim line goes to.
    stdout: &'stdout CheckGuestSnapshotScheduleStdout<'writer, Writer>,
}

/// What:
///     `impl GuestRunStepSet for CheckGuestSnapshotScheduleLifecycle` supplies the four steps the `all` lifecycle calls:
///     create and prepare through the driver's steps,
///     `work` running the build and arm steps,
///     and destroy through the driver's destroy step.
/// Why:
///     `run_whole_guest_run` runs those four in order and destroys the guest after a refused step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const steps = { create, prepare, work, destroy };
/// ```
impl<'runner, 'context, 'stdout, 'writer, Runner: ProgramRunner, Writer: Write>
    GuestRunStepSet
    for CheckGuestSnapshotScheduleLifecycle<
        'runner,
        'context,
        'stdout,
        'writer,
        Runner,
        Writer,
    >
{
    /// What:
    ///  Create the guest through the driver's create step.
    ///  `chosen` names the guest and the result reports a refusal.
    /// Why:
    ///  The whole run refuses to continue when creation refused.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await create({ chosen });
    /// ```
    fn create(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        // What: Delegate to the create step with this lifecycle's runner and
        // context.
        // Why: The steps stay shared with the single-step commands.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return await create({ chosen });
        // ```
        return run_check_guest_snapshot_schedule_create_step(
            self.runner,
            &self.context,
            chosen,
        );
    }

    /// What:
    ///  Prepare the guest through the driver's prepare step.
    ///  `chosen` names the guest and the result reports a refusal.
    /// Why:
    ///  Preparation precedes the build and arm work.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await prepare({ chosen });
    /// ```
    fn prepare(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        // What: Delegate to the prepare step with this lifecycle's runner and
        // context.
        // Why: The recipe and install script stay shared.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return await prepare({ chosen });
        // ```
        return run_check_guest_snapshot_schedule_prepare_step(
            self.runner,
            &self.context,
            chosen,
        );
    }

    /// What:
    ///  Build the crate and run the coverage arm as the work step.
    ///  `chosen` names the guest and the result reports the first refusal.
    /// Why:
    ///  The arm runs only after the crate build succeeded.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await build({ chosen }); await arm({ chosen });
    /// ```
    fn work(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        // What: Build the crate inside the guest first.
        // Why: The test binary must exist before the arm runs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await build({ chosen });
        // ```
        run_check_guest_snapshot_schedule_build_step(self.runner, &self.context, chosen)?;
        // What: Run the coverage arm and print its claim line.
        // Why: The arm judges the snapshot schedule coverage claims.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await arm({ chosen });
        // ```
        return run_check_guest_snapshot_schedule_arm_step(
            self.runner,
            &self.context,
            chosen,
            self.stdout,
        );
    }

    /// What:
    ///  Destroy the guest through the driver's destroy step without keeping it.
    ///  `chosen` names the guest and the result reports a refusal.
    /// Why:
    ///  The whole run destroys the guest after work fails or succeeds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await destroy({ chosen, keepGuest: false });
    /// ```
    fn destroy(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        // What: Run the destroy step with keeping disabled.
        // Why: The shared lifecycle never calls destroy when keeping is asked.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return await destroy({ chosen, keepGuest: false });
        // ```
        return run_check_guest_snapshot_schedule_destroy_step(
            self.runner,
            &self.context,
            chosen,
            false,
            self.stdout,
        );
    }
}

/// What:
///  Run the all step for one chosen guest.
///  `runner` starts every command,
///  `context` and `chosen` are borrowed for the run,
///  `keep_guest` keeps the guest instead of destroying it,
///  `stdout` receives arm and keep lines,
///  and `stderr` receives lifecycle failure lines.
/// Why:
///  One command runs the whole guest lifecycle in the fixed order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function all({ chosen }) {
///   await runWholeGuestRun({ label: 'git-policy sanoid-coverage guest', chosen, keepGuest: chosen.keepGuest, steps: { create, prepare, work: buildAndRunTheArm, destroy } });
/// }
/// ```
pub fn run_check_guest_snapshot_schedule_all_step<
    Runner: ProgramRunner,
    Writer: Write,
    ErrorWriter: Write,
>(
    runner: &mut Runner,
    context: &CheckGuestSnapshotScheduleRunContext<'_>,
    chosen: &GuestChosen,
    keep_guest: bool,
    stdout: &CheckGuestSnapshotScheduleStdout<'_, Writer>,
    stderr: &mut ErrorWriter,
) -> Result<(), GuestScriptRefusal> {
    // What: `steps` binds the four driver steps to this runner and stdout.
    // Why: The shared lifecycle calls them in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const steps = { create, prepare, work: buildAndRunTheArm, destroy };
    // ```
    let mut steps = CheckGuestSnapshotScheduleLifecycle {
        runner,
        context: *context,
        stdout,
    };
    // What: `reporter` prints the lifecycle lines to this run's streams.
    // Why: The production terminal reporter is fixed to real stdio.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reporter = { log: console.log, error: console.error };
    // ```
    let mut reporter = CheckGuestSnapshotScheduleReporter {
        stdout,
        stderr,
        error: None,
    };
    // What: Run the shared lifecycle and keep its result.
    // Why: Destruction still runs after a prepare or work refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await runWholeGuestRun({ label, chosen, keepGuest, steps });
    // ```
    let outcome: Result<(), GuestScriptRefusal> = run_whole_guest_run(
        LIFECYCLE_LABEL,
        chosen,
        keep_guest,
        &mut steps,
        &mut reporter,
    );
    // What: `write_error` takes any line-writing failure the reporter kept.
    // Why: A broken output stream must not be hidden behind a success verdict.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (reporter.error) throw reporter.error;
    // ```
    let write_error: Option<GuestScriptRefusal> = reporter.error.take();
    if let Some(reported_refusal) = write_error {
        return Err(reported_refusal);
    }
    return outcome;
}
