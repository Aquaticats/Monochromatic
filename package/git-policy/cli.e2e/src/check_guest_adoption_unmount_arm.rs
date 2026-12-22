//! What:
//!  Drives plan step 9's staging mechanics and unmount arms in the guest.
//! Why:
//!  The arm's markers prove every staging and kill case ran,
//!  and its log is
//!  pulled with the shared host command and read back before judging.

use crate::check_guest_adoption_backend::AdoptionGuestTarget;
use crate::check_guest_adoption_detached::detached_step;
use crate::check_guest_adoption_fixture::{
    ARM_TIMEOUT_MILLISECONDS,
    CRATE_DIRECTORY,
    FINISH_MARGIN_MILLISECONDS,
    STORE_POOL,
    SWEEP_CHECKOUT,
    UNMOUNT_GUEST_VARIABLE,
    expected_unmount_markers,
};
use git_policy_cli_container_tests::guest_execution_host_command::host;
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_execution_step_commands::read_log;
use git_policy_cli_container_tests::guest_options_bounds::HOST_COMMAND_TIMEOUT_MS;
use git_policy_cli_container_tests::guest_options_guest_facts::GuestLogFolder;
use git_policy_cli_container_tests::guest_script_arm_log::require_markers;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_script_text::shell_quote;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;

/// The log the unmount arm writes inside the guest's shared folder.
pub const ARM_LOG: &str = "unmount-arm.log";

/// The log the arm's step writes inside the guest's shared folder.
pub const ARM_STEP_LOG: &str = "guest-unmount.log";

/// Milliseconds one unmount arm may take.
const UNMOUNT_ARM_TIMEOUT_MILLISECONDS: i64 = ARM_TIMEOUT_MILLISECONDS * 2;

/// Run the unmount arms and refuse a log that only returned.
pub fn unmount_arms<Runner: ProgramRunner>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
) -> Result<String, GuestScriptRefusal> {
    let hostname: String = target.words.hostname_of(chosen.name.as_str());
    let mut lines: Vec<String> = vec![
        String::from("set -eu"),
        format!("cd {CRATE_DIRECTORY}/package/git-policy/cli"),
        String::from("export PATH=/root/.cargo/bin:$PATH"),
        format!("export {UNMOUNT_GUEST_VARIABLE}={hostname}"),
        format!("export CLI_GIT_ZFS_SWEEP_POOL={STORE_POOL}"),
        String::from("export CLI_GIT_ZFS_SWEEP_SBIN=/opt/openzfs-2.4.4/sbin"),
        format!("export CLI_GIT_ZFS_SWEEP_CHECKOUT={SWEEP_CHECKOUT}"),
        String::from("if cargo nextest run --release --locked --features test-only-switches --test native_binary --no-capture --no-fail-fast --status-level all --filterset \"test(zfs_unmount_guest)\" > /root/unmount-arm.log 2>&1; then status=0; else status=$?; fi"),
        String::from("tail --lines=60 /root/unmount-arm.log"),
        String::from("test \"$status\" = 0"),
        String::from("if grep --quiet '^SKIPPED' /root/unmount-arm.log; then echo 'the unmount arm returned without running'; exit 1; fi"),
    ];
    for marker in expected_unmount_markers() {
        lines.push(format!(
            "grep --quiet --fixed-strings {} /root/unmount-arm.log",
            shell_quote(marker.as_str())
        ));
    }
    lines.push(String::from("cp /root/unmount-arm.log /mnt/shared/unmount-arm.log"));
    let script: String = lines.join("\n");
    detached_step(
        runner,
        prepared,
        target,
        chosen,
        script.as_str(),
        ARM_STEP_LOG,
        UNMOUNT_ARM_TIMEOUT_MILLISECONDS,
        UNMOUNT_ARM_TIMEOUT_MILLISECONDS + FINISH_MARGIN_MILLISECONDS,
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
        "host-pull-unmount.log",
        HOST_COMMAND_TIMEOUT_MS,
    )?;
    let pulled: String = read_log(pulled_path.as_str())?;
    require_markers(
        pulled.as_str(),
        &expected_unmount_markers(),
        "the pulled unmount-arm log",
        "the guest ran the arm without performing it",
    )?;
    return Ok(pulled);
}
