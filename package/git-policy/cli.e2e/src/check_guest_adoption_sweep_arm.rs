//! What:
//!  Runs plan step 8's sweep arms inside the guest against its own pool.
//! Why:
//!  The sweep needs root-made layouts and its refusals,
//!  and its markers and
//!  measurements prove every arm ran.

use crate::check_guest_adoption_backend::AdoptionGuestTarget;
use crate::check_guest_adoption_detached::{
    detached_step,
    pull_log,
};
use crate::check_guest_adoption_fixture::{
    ARM_TIMEOUT_MILLISECONDS,
    CRATE_DIRECTORY,
    FINISH_MARGIN_MILLISECONDS,
    OPEN_ZFS_PATH,
    STORE_POOL,
    SWEEP_CHECKOUT,
    SWEEP_GUEST_VARIABLE,
    SWEEP_STALE_CHECKOUT,
    expected_sweep_markers,
    expected_sweep_measurements,
};
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_script_arm_log::require_markers;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_script_text::shell_quote;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;

/// The log the sweep arm writes inside the guest's shared folder.
pub const ARM_LOG: &str = "sweep-arm.log";

/// The log the arm's step writes inside the guest's shared folder.
pub const ARM_STEP_LOG: &str = "guest-sweep.log";

/// Run the sweep arms and refuse a log that only returned.
pub fn sweep_arms<Runner: ProgramRunner>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
) -> Result<String, GuestScriptRefusal> {
    let hostname: String = target.words.hostname_of(chosen.name.as_str());
    let mut lines: Vec<String> = vec![
        String::from("set -eu"),
        format!("export PATH={OPEN_ZFS_PATH}"),
        format!("for slot in {SWEEP_CHECKOUT}/.claude/worktrees/*; do umount --force \"$slot\" 2>/dev/null || true; done"),
        format!("for target in $(findmnt --list --noheadings --output TARGET | grep --fixed-strings {SWEEP_CHECKOUT} || true); do umount \"$target\" 2>/dev/null || true; done"),
        format!("umount --force {SWEEP_CHECKOUT} 2>/dev/null || true"),
        format!("for slot in {SWEEP_STALE_CHECKOUT}/.claude/worktrees/*; do umount --force \"$slot\" 2>/dev/null || true; done"),
        format!("umount --force {SWEEP_STALE_CHECKOUT} 2>/dev/null || true"),
        format!("zfs destroy -r -f {STORE_POOL}/step8 || true"),
        format!("zfs destroy -r -f {STORE_POOL}/step8-bound || true"),
        format!("zfs destroy -r -f {STORE_POOL}/step8-encrypted || true"),
        format!("zfs destroy -r -f {STORE_POOL}/step8-foreign || true"),
        format!("zfs destroy -r -f {STORE_POOL}/step8-stale || true"),
        format!("zfs destroy -r -f {STORE_POOL}/account-clones || true"),
        format!("zfs destroy -r -f {STORE_POOL}/nosnap || true"),
        String::from("others=$(findmnt --list --noheadings --output SOURCE --type zfs | grep --fixed-strings monochromatic-git-checkout | grep --invert-match \"git-policy-cli-store/step8\" | sort --unique || true)"),
        String::from("for other in $others; do zfs unmount \"$other\" 2>/dev/null || true; done"),
        format!("rm --recursive --force {SWEEP_CHECKOUT}"),
        format!("mkdir --parents {SWEEP_CHECKOUT}"),
        format!("cd {CRATE_DIRECTORY}/package/git-policy/cli"),
        String::from("export PATH=/root/.cargo/bin:$PATH"),
        format!("export {SWEEP_GUEST_VARIABLE}={hostname}"),
        format!("export CLI_GIT_ZFS_SWEEP_POOL={STORE_POOL}"),
        String::from("export CLI_GIT_ZFS_SWEEP_SBIN=/opt/openzfs-2.4.4/sbin"),
        format!("export CLI_GIT_ZFS_SWEEP_CHECKOUT={SWEEP_CHECKOUT}"),
        String::from("if cargo nextest run --release --locked --features test-only-switches --test native_binary --no-capture --no-fail-fast --status-level all --filterset \"test(zfs_sweep_guest)\" > /root/sweep-arm.log 2>&1; then status=0; else status=$?; fi"),
        String::from("tail --lines=60 /root/sweep-arm.log"),
        String::from("test \"$status\" = 0"),
        String::from("if grep --quiet '^SKIPPED' /root/sweep-arm.log; then echo 'the sweep arm returned without running'; exit 1; fi"),
    ];
    for marker in expected_sweep_markers() {
        lines.push(format!(
            "grep --quiet --fixed-strings {} /root/sweep-arm.log",
            shell_quote(marker.as_str())
        ));
    }
    for marker in expected_sweep_measurements() {
        lines.push(format!(
            "grep --quiet --fixed-strings {} /root/sweep-arm.log",
            shell_quote(marker.as_str())
        ));
    }
    lines.push(String::from("cp /root/sweep-arm.log /mnt/shared/sweep-arm.log"));
    lines.push(String::from("for other in $others; do zfs mount \"$other\" 2>/dev/null || true; done"));
    lines.push(format!("for target in $(findmnt --list --noheadings --output TARGET | grep --fixed-strings {SWEEP_CHECKOUT} || true); do umount \"$target\" 2>/dev/null || true; done"));
    lines.push(format!("umount {SWEEP_CHECKOUT} 2>/dev/null || true"));
    lines.push(format!("for layout in step8 step8-stale step8-encrypted step8-foreign step8-bound account-clones nosnap; do zfs destroy -r -f {STORE_POOL}/$layout 2>/dev/null || true; done"));
    let script: String = lines.join("\n");
    detached_step(
        runner,
        prepared,
        target,
        chosen,
        script.as_str(),
        ARM_STEP_LOG,
        ARM_TIMEOUT_MILLISECONDS * 2,
        (ARM_TIMEOUT_MILLISECONDS * 2) + FINISH_MARGIN_MILLISECONDS,
    )?;
    let pulled: String = pull_log(runner, target, chosen, ARM_LOG, "host-pull-sweep.log")?;
    require_markers(
        pulled.as_str(),
        &expected_sweep_markers(),
        "the pulled sweep-arm log",
        "the guest ran the arm without performing it",
    )?;
    return Ok(pulled);
}
