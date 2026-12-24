//! What:
//!  Runs plan step 8's sweep arms inside the guest against its own pool.
//! Why:
//!  The sweep needs root-made layouts and its refusals,
//!  and its markers and measurements prove every arm ran.

/// Import the resolved adoption guest target.
///
/// What:
///     `AdoptionGuestTarget` pairs the backend record with the script words resolved for it;
///     its sibling a bare `GuestBackend` lacks the hostname rule the sweep script exports.
/// Why:
///     the sweep arm exports the guest hostname from the target's words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AdoptionGuestTarget } from './check-guest-adoption-backend.ts';
/// ```
use crate::check_guest_adoption_backend::AdoptionGuestTarget;
/// Import this package's detached-step starter and its log puller.
///
/// What:
///     `detached_step` starts one script that outlives its start command and waits for its status line,
///     and `pull_log` copies one guest log into the host's log folder;
///     their sibling `guest_script` would hold the host command open for the sweep's whole runtime.
/// Why:
///     the sweep arms run as a detached step and their log is pulled after the step ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { detachedStep, pullLog } from './check-guest-adoption-detached.ts';
/// ```
use crate::check_guest_adoption_detached::{
    detached_step,
    pull_log,
};
/// Import the sweep arm's fixture constants and expected markers.
///
/// What:
///     `ARM_TIMEOUT_MILLISECONDS` bounds the arm and `CRATE_DIRECTORY` is where the crate sits in the guest,
///     `FINISH_MARGIN_MILLISECONDS` the host's extra wait,
///     `OPEN_ZFS_PATH` the guest's OpenZFS userspace path,
///     `STORE_POOL` the pool the sweep destroys layouts in,
///     `SWEEP_CHECKOUT` and `SWEEP_STALE_CHECKOUT` the two checkouts the arms mount at,
///     `SWEEP_GUEST_VARIABLE` the variable the sweep test reads,
///     `expected_sweep_markers` and `expected_sweep_measurements` the lines and measurements the log must hold;
///     their sibling literals here would drift from the adoption fixture.
/// Why:
///     the sweep script exports and cleans those paths and the pulled log is judged by those lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///   ARM_TIMEOUT_MILLISECONDS, CRATE_DIRECTORY, FINISH_MARGIN_MILLISECONDS, OPEN_ZFS_PATH, STORE_POOL,
///   SWEEP_CHECKOUT, SWEEP_GUEST_VARIABLE, SWEEP_STALE_CHECKOUT, expectedSweepMarkers,
///   expectedSweepMeasurements,
/// } from './check-guest-adoption-fixture.ts';
/// ```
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
/// Import the injectable process boundary the guest commands run through.
///
/// What:
///     `ProgramRunner` is the trait whose real implementation starts host processes and whose fake records them;
///     its sibling calling the operating system directly would make the arm untestable without a guest.
/// Why:
///     the sweep's detached step and log pull run through the passed runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the check that refuses a log lacking an expected line.
///
/// What:
///     `require_markers` refuses a log that misses an expected line;
///     its sibling a substring search anywhere in the log would accept a marker in the wrong place.
/// Why:
///     the pulled sweep log must prove every arm and measurement ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { requireMarkers } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_arm_log::require_markers;
/// Import the record of the guest name and log folder this run chose.
///
/// What:
///     `GuestChosen` holds the guest's name and the folder its host logs go in;
///     its sibling passing the two strings separately would let them drift apart.
/// Why:
///     the arm's script and log pull read the guest name and log folder from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestChosen } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the refusal type this arm answers on a failed step or a bad log.
///
/// What:
///     `GuestScriptRefusal` carries the refusal's class name and its sentence;
///     its sibling a bare `String` would lose the class name captured refusals compare.
/// Why:
///     the arm's errors leave this function in that shared type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestScriptRefusal } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// Import the quoting helper for one single-quoted shell word.
///
/// What:
///     `shell_quote` quotes one text as one single-quoted shell word;
///     its sibling raw interpolation would let a marker's spaces split the `grep` pattern.
/// Why:
///     each expected marker and measurement is pasted into a `grep` line of the sweep script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shellQuote } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_script_text::shell_quote;
/// Import the shared-folder preparation state the detached step hands on.
///
/// What:
///     `PreparedGuests` records which guests already have a shared folder so it is made once;
///     its sibling passing a fresh value each step would re-create the folder.
/// Why:
///     the detached step makes the guest's shared folder only once through this state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PreparedGuests } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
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
        format!(
            "for slot in {SWEEP_CHECKOUT}/.claude/worktrees/*; do umount --force \"$slot\" 2>/dev/null || true; done"
        ),
        format!(
            "for target in $(findmnt --list --noheadings --output TARGET | grep --fixed-strings {SWEEP_CHECKOUT} || true); do umount \"$target\" 2>/dev/null || true; done"
        ),
        format!("umount --force {SWEEP_CHECKOUT} 2>/dev/null || true"),
        format!(
            "for slot in {SWEEP_STALE_CHECKOUT}/.claude/worktrees/*; do umount --force \"$slot\" 2>/dev/null || true; done"
        ),
        format!("umount --force {SWEEP_STALE_CHECKOUT} 2>/dev/null || true"),
        format!("zfs destroy -r -f {STORE_POOL}/step8 || true"),
        format!("zfs destroy -r -f {STORE_POOL}/step8-bound || true"),
        format!("zfs destroy -r -f {STORE_POOL}/step8-encrypted || true"),
        format!("zfs destroy -r -f {STORE_POOL}/step8-foreign || true"),
        format!("zfs destroy -r -f {STORE_POOL}/step8-stale || true"),
        format!("zfs destroy -r -f {STORE_POOL}/account-clones || true"),
        format!("zfs destroy -r -f {STORE_POOL}/nosnap || true"),
        String::from(
            "others=$(findmnt --list --noheadings --output SOURCE --type zfs | grep --fixed-strings monochromatic-git-checkout | grep --invert-match \"git-policy-cli-store/step8\" | sort --unique || true)",
        ),
        String::from("for other in $others; do zfs unmount \"$other\" 2>/dev/null || true; done"),
        format!("rm --recursive --force {SWEEP_CHECKOUT}"),
        format!("mkdir --parents {SWEEP_CHECKOUT}"),
        format!("cd {CRATE_DIRECTORY}/package/git-policy/cli"),
        String::from("export PATH=/root/.cargo/bin:$PATH"),
        format!("export {SWEEP_GUEST_VARIABLE}={hostname}"),
        format!("export CLI_GIT_ZFS_SWEEP_POOL={STORE_POOL}"),
        String::from("export CLI_GIT_ZFS_SWEEP_SBIN=/opt/openzfs-2.4.4/sbin"),
        format!("export CLI_GIT_ZFS_SWEEP_CHECKOUT={SWEEP_CHECKOUT}"),
        String::from(
            "if cargo nextest run --release --locked --features test-only-switches --test native_binary --no-capture --no-fail-fast --status-level all --filterset \"test(zfs_sweep_guest)\" > /root/sweep-arm.log 2>&1; then status=0; else status=$?; fi",
        ),
        String::from("tail --lines=60 /root/sweep-arm.log"),
        String::from("test \"$status\" = 0"),
        String::from(
            "if grep --quiet '^SKIPPED' /root/sweep-arm.log; then echo 'the sweep arm returned without running'; exit 1; fi",
        ),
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
    lines.push(String::from(
        "cp /root/sweep-arm.log /mnt/shared/sweep-arm.log",
    ));
    lines.push(String::from(
        "for other in $others; do zfs mount \"$other\" 2>/dev/null || true; done",
    ));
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
