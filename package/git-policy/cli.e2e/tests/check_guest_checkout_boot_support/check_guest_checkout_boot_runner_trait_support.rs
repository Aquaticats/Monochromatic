//! What:
//!  The ProgramRunner implementation of the inert recording runner.
//! Why:
//!  Every step command and host query of the driver passes this recorded
//!  boundary without starting a real program.

use super::check_guest_checkout_boot_runner_support::RecordingRunner;
use git_policy_cli_container_tests::guest_execution_program_runner::{
    GuestHostCommandOutcome,
    ProgramRunner,
};
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_step_ending::{
    GuestHostCommandRequest,
    GuestQuietCommandRequest,
    GuestStepCommandRequest,
};

impl ProgramRunner for RecordingRunner {
    fn run_step(
        &mut self,
        request: &GuestStepCommandRequest,
    ) -> Result<i32, GuestScriptRefusal> {
        return self.step_command(request);
    }

    fn run_quiet(
        &mut self,
        request: &GuestQuietCommandRequest,
    ) -> Result<i32, GuestScriptRefusal> {
        return self.quiet_command(request);
    }

    fn run_visible(
        &mut self,
        request: &GuestQuietCommandRequest,
    ) -> Result<i32, GuestScriptRefusal> {
        return self.visible_command(request);
    }

    fn run_host(
        &mut self,
        request: &GuestHostCommandRequest,
    ) -> Result<GuestHostCommandOutcome, GuestScriptRefusal> {
        return self.host_command(request);
    }
}
