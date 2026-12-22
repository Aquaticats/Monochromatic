//! What:
//!  Runs the root modes' adoption,
//!  store and killed-writer controls inside the guest.
//! Why:
//!  This is the adoption arm of the TypeScript driver,
//!  judged by its own markers
//!  and by the absence of a skip line.

use crate::check_guest_adoption_backend::AdoptionGuestTarget;
use crate::check_guest_adoption_detached::{
    detached_step,
    pull_log,
};
use crate::check_guest_adoption_fixture::{
    ADOPTION_GUEST_VARIABLE,
    ARM_TIMEOUT_MILLISECONDS,
    CRATE_DIRECTORY,
    FINISH_MARGIN_MILLISECONDS,
    expected_markers,
};
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_script_arm_log::{
    holds_line_starting_with,
    require_markers,
};
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_script_text::shell_quote;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;

/// The log the adoption arm writes inside the guest's shared folder.
pub const ARM_LOG: &str = "adoption-arm.log";

/// The log the arm's step writes inside the guest's shared folder.
pub const ARM_STEP_LOG: &str = "guest-adoption.log";

/// Run the adoption control and refuse a log that only returned.
pub fn run_the_adoption<Runner: ProgramRunner>(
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
        format!("export {ADOPTION_GUEST_VARIABLE}={hostname}"),
        String::from(
            "if cargo nextest run --release --locked --features test-only-switches --test native_binary --no-capture --no-fail-fast --status-level all --filterset \"test(zfs_adoption_guest)\" > /root/adoption-arm.log 2>&1; then status=0; else status=$?; fi",
        ),
        String::from("tail --lines=40 /root/adoption-arm.log"),
        String::from("test \"$status\" = 0"),
        String::from(
            "if grep --quiet '^SKIPPED' /root/adoption-arm.log; then echo 'the adoption arm returned without running'; exit 1; fi",
        ),
    ];
    for marker in expected_markers() {
        lines.push(format!(
            "grep --quiet --fixed-strings {} /root/adoption-arm.log",
            shell_quote(marker.as_str())
        ));
    }
    lines.push(String::from("cp /root/adoption-arm.log /mnt/shared/adoption-arm.log"));
    let script: String = lines.join("\n");
    detached_step(
        runner,
        prepared,
        target,
        chosen,
        script.as_str(),
        ARM_STEP_LOG,
        ARM_TIMEOUT_MILLISECONDS,
        ARM_TIMEOUT_MILLISECONDS + FINISH_MARGIN_MILLISECONDS,
    )?;
    let pulled: String = pull_log(runner, target, chosen, ARM_LOG, "host-pull-adoption.log")?;
    require_markers(
        pulled.as_str(),
        &expected_markers(),
        "the pulled arm log",
        "the guest ran the arm without performing it",
    )?;
    if holds_line_starting_with(pulled.as_str(), "SKIPPED") {
        return Err(GuestScriptRefusal::plain(String::from(
            "the pulled arm log holds a SKIPPED line, so the adoption arm did not run",
        )));
    }
    return Ok(pulled);
}

/// Sidecar tests for the arm command guards.
#[cfg(test)]
#[path = "check_guest_adoption_adoption_arm_tests.rs"]
mod tests;
