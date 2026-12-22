//! What:
//!  Drives plan step 9's holder-scan arms in the guest against the design's layout.
//! Why:
//!  The holder-scan script is shared with its unit control,
//!  and the pulled log
//!  must prove every scan arm ran.

use crate::check_guest_adoption_backend::AdoptionGuestTarget;
use crate::check_guest_adoption_detached::detached_step;
use crate::check_guest_adoption_fixture::{
    ARM_TIMEOUT_MILLISECONDS,
    FINISH_MARGIN_MILLISECONDS,
    expected_scan_markers,
};
use crate::check_guest_adoption_scripts::holder_scan_script;
use git_policy_cli_container_tests::guest_execution_host_command::host;
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_execution_step_commands::read_log;
use git_policy_cli_container_tests::guest_options_bounds::HOST_COMMAND_TIMEOUT_MS;
use git_policy_cli_container_tests::guest_options_guest_facts::GuestLogFolder;
use git_policy_cli_container_tests::guest_script_arm_log::require_markers;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;

/// The log the holder-scan arm writes inside the guest's shared folder.
pub const ARM_LOG: &str = "holder-scan-arm.log";

/// The log the arm's step writes inside the guest's shared folder.
pub const ARM_STEP_LOG: &str = "guest-holder-scan.log";

/// How many arm bounds one holder-scan step gets.
const SCAN_ARM_BOUNDS: i64 = 3;

/// Run the holder-scan arms and refuse a log that only returned.
pub fn holder_scan_arms<Runner: ProgramRunner>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
) -> Result<String, GuestScriptRefusal> {
    let script: String = holder_scan_script(chosen, ARM_LOG, &target.words);
    let scan_timeout: i64 = ARM_TIMEOUT_MILLISECONDS * SCAN_ARM_BOUNDS;
    detached_step(
        runner,
        prepared,
        target,
        chosen,
        script.as_str(),
        ARM_STEP_LOG,
        scan_timeout,
        scan_timeout + FINISH_MARGIN_MILLISECONDS,
    )?;
    let pulled_path: String = join_posix(&[
        chosen.log_dir.clone(),
        String::from(ARM_LOG),
    ]);
    let log_folder: GuestLogFolder = GuestLogFolder {
        log_dir: chosen.log_dir.clone(),
    };
    let mut pull_words: Vec<String> = target.backend.mvm_argument_words.clone();
    pull_words.push(String::from("pull"));
    pull_words.push(chosen.name.clone());
    pull_words.push(format!(
        "{}/{}",
        target.words.guest_shared_folder, ARM_LOG
    ));
    pull_words.push(pulled_path.clone());
    host(
        runner,
        &log_folder,
        "mvm",
        pull_words.as_slice(),
        "host-pull-holder-scan.log",
        HOST_COMMAND_TIMEOUT_MS,
    )?;
    let pulled: String = read_log(pulled_path.as_str())?;
    require_markers(
        pulled.as_str(),
        &expected_scan_markers(),
        "the pulled holder-scan log",
        "the guest ran the arm without performing it",
    )?;
    return Ok(pulled);
}
