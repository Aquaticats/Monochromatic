//! What:
//!  Shows what each value of the guest's `snapdir` property does.
//! Why:
//!  The matrix runs the shared snapdir script and judges its markers,
//!  as the TypeScript arm does.

use crate::check_guest_adoption_backend::AdoptionGuestTarget;
use crate::check_guest_adoption_detached::guest_script;
use crate::check_guest_adoption_fixture::{
    ARM_TIMEOUT_MILLISECONDS,
    expected_snapdir_markers,
};
use crate::check_guest_adoption_scripts::snapdir_script;
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_script_arm_log::require_markers;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// The log the snapdir arm writes inside the run's log folder.
pub const SNAPDIR_LOG: &str = "guest-snapdir.log";

/// Run the property matrix and refuse a log that does not prove it.
pub fn snapdir_matrix<Runner: ProgramRunner>(
    runner: &mut Runner,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
) -> Result<String, GuestScriptRefusal> {
    let script: String = snapdir_script();
    let pulled: String = guest_script(
        runner,
        target,
        chosen,
        script.as_str(),
        SNAPDIR_LOG,
        ARM_TIMEOUT_MILLISECONDS,
    )?;
    require_markers(
        pulled.as_str(),
        &expected_snapdir_markers(),
        "the snapdir log",
        "the guest ran the arm without proving it",
    )?;
    return Ok(pulled);
}
