//! Whole-run lifecycle,
//! reporter and all step of the ZFS doctor driver.

use crate::check_guest_doctor_constants::LIFECYCLE_LABEL;
use crate::check_guest_doctor_context::CheckGuestDoctorRunContext;
use crate::check_guest_doctor_steps::{
    run_check_guest_doctor_arm_step,
    run_check_guest_doctor_build_step,
    run_check_guest_doctor_create_step,
    run_check_guest_doctor_destroy_step,
    run_check_guest_doctor_prepare_step,
};
use crate::check_guest_doctor_stdout::CheckGuestDoctorStdout;
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_execution_whole_run::{
    GuestRunReporter,
    GuestRunStepSet,
    run_whole_guest_run,
};
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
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

impl<'stdout, 'writer, 'error, Writer: Write, ErrorWriter: Write> GuestRunReporter
    for CheckGuestDoctorReporter<'stdout, 'writer, 'error, Writer, ErrorWriter>
{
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
    runner: &'runner mut Runner,
    context: CheckGuestDoctorRunContext<'context>,
    prepared: &'prepared mut PreparedGuests,
    stdout: &'stdout CheckGuestDoctorStdout<'writer, Writer>,
}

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
    fn create(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        return run_check_guest_doctor_create_step(self.runner, &self.context, chosen);
    }

    fn prepare(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        return run_check_guest_doctor_prepare_step(self.runner, &self.context, chosen);
    }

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
