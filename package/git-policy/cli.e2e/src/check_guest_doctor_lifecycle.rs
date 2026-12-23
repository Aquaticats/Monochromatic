//! Whole-run lifecycle,
//! reporter and all step of the ZFS doctor driver.

/// Import the label the whole-run lifecycle prints under.
/// What:
///     `LIFECYCLE_LABEL` is `ZFS doctor guest`,
///     the prefix of the keep,
///     no-destroy and destruction-failed lines.
/// Why:
///     `run_check_guest_doctor_all_step` passes it to `run_whole_guest_run` so the lines name this driver.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lifecycleLabel } from './check-guest-doctor-constants.ts';
/// ```
use crate::check_guest_doctor_constants::LIFECYCLE_LABEL;
/// Import the borrowed facts every step of one run reads.
/// What:
///     `CheckGuestDoctorRunContext` holds the selected backend,
///     the package root and the host environment record.
/// Why:
///     The step set stores a copy of the context and hands a borrowed one to each step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CheckGuestDoctorRunContext } from './check-guest-doctor-context.ts';
/// ```
use crate::check_guest_doctor_context::CheckGuestDoctorRunContext;
/// Import the five doctor step functions the step set runs.
/// What:
///     `run_check_guest_doctor_create_step` takes the recipe's create step after the listing check,
///     `run_check_guest_doctor_prepare_step` the prepare step,
///     `run_check_guest_doctor_build_step` the snapshot push and detached build,
///     `run_check_guest_doctor_arm_step` the three arms and their markers,
///     and `run_check_guest_doctor_destroy_step` the destroy step or kept line.
/// Why:
///     The production step set's create,
///     prepare,
///     `work` and destroy methods delegate to them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCheckGuestDoctorArmStep, runCheckGuestDoctorBuildStep, runCheckGuestDoctorCreateStep, runCheckGuestDoctorDestroyStep, runCheckGuestDoctorPrepareStep } from './check-guest-doctor-steps.ts';
/// ```
use crate::check_guest_doctor_steps::{
    run_check_guest_doctor_arm_step,
    run_check_guest_doctor_build_step,
    run_check_guest_doctor_create_step,
    run_check_guest_doctor_destroy_step,
    run_check_guest_doctor_prepare_step,
};
/// Import the shared standard-output writer this driver prints through.
/// What:
///     `CheckGuestDoctorStdout` wraps one mutable writer so several `&self` callers can write whole texts to it,
///     keeping the first write refusal.
/// Why:
///     The reporter and the lifecycle's arm and destroy steps share it,
///     so their lines reach one stream in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CheckGuestDoctorStdout } from './check-guest-doctor-stdout.ts';
/// ```
use crate::check_guest_doctor_stdout::CheckGuestDoctorStdout;
/// Import the injectable program boundary every command runs through.
/// What:
///     `ProgramRunner` is the trait a runner implements to run steps and host queries;
///     a production runner starts real `mvm`,
///     and a scripted runner records the commands instead.
/// Why:
///     The reporter and the step set are generic in `Runner: ProgramRunner` and `Writer: Write`,
///     so tests drive the whole lifecycle with stand-ins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the shared whole-run lifecycle and its two traits.
/// What:
///     `GuestRunReporter` is the trait the reporter implements for keep and failure lines;
///     `GuestRunStepSet` is the trait the step set implements with create,
///     prepare,
///     `work` and destroy;
///     `run_whole_guest_run` runs those steps in order and reports the outcome under its label.
/// Why:
///     `run_check_guest_doctor_all_step` delegates the `all` step to that lifecycle,
///     so destruction after a failed build or arm is the shared behaviour.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runWholeGuestRun, type GuestRunReporter, type GuestRunStepSet } from './mvm-guest-whole-run.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_whole_run::{
    GuestRunReporter,
    GuestRunStepSet,
    run_whole_guest_run,
};
/// Import the chosen guest name and log folder record.
/// What:
///     `GuestChosen` holds the guest's name and log folder,
///     which every keep and failure line names the guest by.
/// Why:
///     The reporter's three methods and the lifecycle's four steps take a `GuestChosen`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from './mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the typed refusal every step and stdout write answers with.
/// What:
///     `GuestScriptRefusal` keeps the original error class,
///     `GuestDriverError` or a plain `Error`,
///     beside the exact sentence a person reads.
/// Why:
///     The reporter keeps a failed stdout or stderr write as this type,
///     and the lifecycle's steps answer with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error('write failed: ...');
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// Import the record of which guests already had their shared folder prepared.
/// What:
///     `PreparedGuests` remembers each guest name whose shared folder was already made,
///     so the build and arm steps do not prepare it twice.
/// Why:
///     `CheckGuestDoctorLifecycle` holds a borrowed preparation state and passes it to the build and arm steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prepared = new Set<string>();
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
/// Import the shared output trait the generic writers are bound by.
/// What:
///     `Write` is the standard library trait a byte sink implements (`write_all`,
/// `flush`);
///     `stdout` and `stderr` are its usual implementations,
///     and `Vec<u8>` in tests is another.
/// Why:
///     The reporter and the step set are generic over their two writers,
///     so tests pass in-memory buffers and read back the lines a run would print.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Write { writeAll(bytes: Uint8Array): void }
/// ```
use std::io::Write;

/// Reporter writing keep lines to stdout and failure lines to stderr.
pub struct CheckGuestDoctorReporter<
    'stdout,
    'writer,
    'error,
    Writer: Write,
    ErrorWriter: Write,
> {
    /// Shared standard output the keep and arm lines go to.
    pub stdout: &'stdout CheckGuestDoctorStdout<'writer, Writer>,
    /// Standard error the lifecycle failure lines go to.
    pub stderr: &'error mut ErrorWriter,
    /// First failed stream write kept until the lifecycle returns.
    pub error: Option<GuestScriptRefusal>,
}

/// What:
///     `impl GuestRunReporter for CheckGuestDoctorReporter` records the three whole-run messages a run's cleanup
///     prints:
///     a kept guest on the shared stdout writer,
///     a guest the run did not create on stderr,
///     and a destroy that also failed on stderr.
/// Why:
///     Each write refusal is kept in the reporter's `error` field until the lifecycle returns,
///     so a closed stream is reported after the cleanup rather than lost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CheckGuestDoctorReporter implements GuestRunReporter { keptGuest(...) {} noGuestDestroyed(...) {} destroyAlsoFailed(...) {} }
/// ```
impl<'stdout, 'writer, 'error, Writer: Write, ErrorWriter: Write> GuestRunReporter
    for CheckGuestDoctorReporter<'stdout, 'writer, 'error, Writer, ErrorWriter>
{
    /// What:
    ///     `fn kept_guest` builds the `<label>: --keep-guest kept '<name>' to inspect and destroy` line and writes it
    ///     through the shared stdout writer,
    ///     keeping the first write refusal in `error`.
    /// Why:
    ///     A run that kept its guest prints this line on standard output,
    ///     and a refused write is not swallowed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// this.stdout.write(`${label}: --keep-guest kept '${chosen.name}' to inspect and destroy\n`);
    /// ```
    fn kept_guest(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    ) {
        let line: String = format!(
            "{label}: --keep-guest kept '{}' to inspect and destroy\n",
            chosen.name
        );
        if let Err(write_refusal) = self.stdout.write_text(line.as_str())
            && self.error.is_none()
        {
            self.error = Some(write_refusal);
        }
    }

    /// What:
    ///     `fn no_guest_destroyed` builds the `<label>: no guest was destroyed, because this run did not create '<name>'`
    ///     line and writes it to standard error,
    ///     keeping the first write error as a plain refusal.
    /// Why:
    ///     The message warns that another run's guest was left standing,
    ///     and a failed write to stderr is kept for the caller.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// this.stderr.write(`${label}: no guest was destroyed, because this run did not create '${chosen.name}'\n`);
    /// ```
    fn no_guest_destroyed(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    ) {
        let line: String = format!(
            "{label}: no guest was destroyed, because this run did not create '{}'\n",
            chosen.name
        );
        if let Err(write_error) = self.stderr.write_all(line.as_bytes())
            && self.error.is_none()
        {
            self.error = Some(GuestScriptRefusal::plain(write_error.to_string()));
        }
    }

    /// What:
    ///     `fn destroy_also_failed` builds the `git-policy guest run: destroying '<name>' also failed: <class>: <message>`
    ///     line and writes it to standard error,
    ///     keeping the first write error as a plain refusal.
    /// Why:
    ///     A cleanup failure after a run error must not hide behind the first error,
    ///     and the line names the guest,
    ///     the refusal class and its sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// this.stderr.write(`git-policy guest run: destroying '${chosen.name}' also failed: ${destruction.name()}: ${destruction.message()}\n`);
    /// ```
    fn destroy_also_failed(
        &mut self,
        chosen: &GuestChosen,
        destruction: &GuestScriptRefusal,
    ) {
        let line: String = format!(
            "git-policy guest run: destroying '{}' also failed: {}: {}\n",
            chosen.name,
            destruction.name(),
            destruction.message()
        );
        if let Err(write_error) = self.stderr.write_all(line.as_bytes())
            && self.error.is_none()
        {
            self.error = Some(GuestScriptRefusal::plain(write_error.to_string()));
        }
    }
}

/// The four lifecycle steps bound to one runner,
/// context and stdout.
struct CheckGuestDoctorLifecycle<
    'runner,
    'context,
    'prepared,
    'stdout,
    'writer,
    Runner: ProgramRunner,
    Writer: Write,
> {
    /// The runner every lifecycle step's commands run through.
    runner: &'runner mut Runner,
    /// The selected backend,
    /// package root and host environment every step reads.
    context: CheckGuestDoctorRunContext<'context>,
    /// The shared-folder preparation state the build and arm steps pass on.
    prepared: &'prepared mut PreparedGuests,
    /// The shared output writer the arm and destroy steps print their lines to.
    stdout: &'stdout CheckGuestDoctorStdout<'writer, Writer>,
}

/// What:
///     `impl GuestRunStepSet for CheckGuestDoctorLifecycle` supplies the four steps the shared whole-run lifecycle
///     calls:
///     create,
///     prepare,
///     `work` (build then arm) and destroy,
///     each delegating to its doctor step function.
/// Why:
///     The lifecycle runs those four in order against the one runner,
///     context,
///     prepared state and stdout writer the set holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const steps = { create, prepare, work, destroy };
/// ```
impl<
    'runner,
    'context,
    'prepared,
    'stdout,
    'writer,
    Runner: ProgramRunner,
    Writer: Write,
> GuestRunStepSet
    for CheckGuestDoctorLifecycle<
        'runner,
        'context,
        'prepared,
        'stdout,
        'writer,
        Runner,
        Writer,
    >
{
    /// What:
    ///     `fn create` runs the doctor's create step:
    ///     it reads the machine listing and then takes the recipe's create step.
    /// Why:
    ///     The shared lifecycle calls this first,
    ///     and the create step refuses a name already listed or a listing that could not be read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runCheckGuestDoctorCreateStep(self.runner, self.context, chosen);
    /// ```
    fn create(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        return run_check_guest_doctor_create_step(self.runner, &self.context, chosen);
    }

    /// What:
    ///     `fn prepare` runs the doctor's prepare step,
    ///     which takes the recipe's prepare step to install OpenZFS,
    ///     Rust and nextest in the guest.
    /// Why:
    ///     The shared lifecycle calls this between create and `work`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runCheckGuestDoctorPrepareStep(self.runner, self.context, chosen);
    /// ```
    fn prepare(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        return run_check_guest_doctor_prepare_step(self.runner, &self.context, chosen);
    }

    /// What:
    ///     `fn work` runs the doctor's build step and then its arm step,
    ///     so the snapshot is pushed and built before the three arms run and judge their markers.
    /// Why:
    ///     The shared lifecycle calls this once between prepare and destroy,
    ///     and the arm step needs the test binaries the build step just made.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runCheckGuestDoctorBuildStep(...); runCheckGuestDoctorArmStep(...);
    /// ```
    fn work(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        run_check_guest_doctor_build_step(
            self.runner,
            self.prepared,
            &self.context,
            chosen,
        )?;
        return run_check_guest_doctor_arm_step(
            self.runner,
            self.prepared,
            &self.context,
            chosen,
            self.stdout,
        );
    }

    /// What:
    ///     `fn destroy` runs the doctor's destroy step with `keep_guest` false,
    ///     so the guest is destroyed through the recipe.
    /// Why:
    ///     The shared lifecycle keeps the guest separately when a caller asked to keep it,
    ///     so this step always destroys after a failed or finished run.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runCheckGuestDoctorDestroyStep(self.runner, self.context, chosen, false, self.stdout);
    /// ```
    fn destroy(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        return run_check_guest_doctor_destroy_step(
            self.runner,
            &self.context,
            chosen,
            false,
            self.stdout,
        );
    }
}

/// Run all five lifecycle steps in order and report failures.
pub fn run_check_guest_doctor_all_step<
    Runner: ProgramRunner,
    Writer: Write,
    ErrorWriter: Write,
>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    context: &CheckGuestDoctorRunContext<'_>,
    chosen: &GuestChosen,
    keep_guest: bool,
    stdout: &CheckGuestDoctorStdout<'_, Writer>,
    stderr: &mut ErrorWriter,
) -> Result<(), GuestScriptRefusal> {
    let mut steps = CheckGuestDoctorLifecycle {
        runner,
        context: *context,
        prepared,
        stdout,
    };
    let mut reporter = CheckGuestDoctorReporter {
        stdout,
        stderr,
        error: None,
    };
    let outcome: Result<(), GuestScriptRefusal> = run_whole_guest_run(
        LIFECYCLE_LABEL,
        chosen,
        keep_guest,
        &mut steps,
        &mut reporter,
    );
    if let Some(write_refusal) = reporter.error.take() {
        return Err(write_refusal);
    }
    return outcome;
}
