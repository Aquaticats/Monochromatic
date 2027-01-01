//! What:
//!  Drives plan step 9's staging mechanics and unmount arms in the guest.
//! Why:
//!  The arm's markers prove every staging and kill case ran,
//!  and its log is pulled with the shared host command and read back before judging.

/// Import the resolved adoption guest target.
///
/// What:
///     `AdoptionGuestTarget` pairs the backend record with the script words resolved for it;
///     its sibling a bare `GuestBackend` lacks the hostname and shared-folder words the arm reads.
/// Why:
///     the arm's script exports the target hostname and its pull path reads the target's words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AdoptionGuestTarget } from './check-guest-adoption-backend.ts';
/// ```
use crate::check_guest_adoption_backend::AdoptionGuestTarget;
/// Import the detached-step starter this arm runs through.
///
/// What:
///     `detached_step` starts one script that outlives its start command and waits for its status line;
///     its sibling `guest_script` would hold the host command open through the arm.
/// Why:
///     the unmount arms run as a detached step with the guest's shared folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { detachedStep } from './check-guest-adoption-detached.ts';
/// ```
use crate::check_guest_adoption_detached::detached_step;
/// Import the unmount arm's fixture constants and markers.
///
/// What:
///     `ARM_TIMEOUT_MILLISECONDS` bounds the arm and `CRATE_DIRECTORY` is where the crate sits in the guest,
///     `FINISH_MARGIN_MILLISECONDS` the host's extra wait,
///     `STORE_POOL` the pool the arm's layouts stand on,
///     `SWEEP_CHECKOUT` the checkout the arm mounts at,
///     `UNMOUNT_GUEST_VARIABLE` the variable the unmount test reads,
///     and `expected_unmount_markers` the lines the arm log must hold;
///     their sibling literals here would drift from the adoption fixture.
/// Why:
///     the arm script exports those paths and the pulled log is judged by those markers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///   ARM_TIMEOUT_MILLISECONDS, CRATE_DIRECTORY, FINISH_MARGIN_MILLISECONDS, STORE_POOL, SWEEP_CHECKOUT,
///   UNMOUNT_GUEST_VARIABLE, expectedUnmountMarkers,
/// } from './check-guest-adoption-fixture.ts';
/// ```
use crate::check_guest_adoption_fixture::{
    ARM_TIMEOUT_MILLISECONDS,
    CRATE_DIRECTORY,
    FINISH_MARGIN_MILLISECONDS,
    STORE_POOL,
    SWEEP_CHECKOUT,
    UNMOUNT_GUEST_VARIABLE,
    expected_unmount_markers,
};
/// Import the visible host command runner.
///
/// What:
///     `host` runs one logged host command and refuses a nonzero exit status;
///     its sibling calling the operating system here would skip the step log.
/// Why:
///     the arm pulls its guest log through the visible `mvm pull` host command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { host } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_host_command::host;
/// Import the injectable process boundary the guest commands run through.
///
/// What:
///     `ProgramRunner` is the trait whose real implementation starts host processes and whose fake records them;
///     its sibling calling the operating system directly would make the arm untestable without a guest.
/// Why:
///     the arm's detached step and host pull run through the passed runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the reader of one pulled host log file.
///
/// What:
///     `read_log` reads a host log file as text;
///     its sibling `std::fs::read_to_string` would answer a raw error instead of the shared refusal.
/// Why:
///     the arm reads the pulled unmount log back through it before judging it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readLog } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_step_commands::read_log;
/// Import the timeout bound for one visible host command.
///
/// What:
///     `HOST_COMMAND_TIMEOUT_MS` is the bound in milliseconds one visible host command may take;
///     its sibling a literal here would drift from the shared bounds.
/// Why:
///     the arm's `mvm pull` host command is bounded by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HOST_COMMAND_TIMEOUT_MS } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::HOST_COMMAND_TIMEOUT_MS;
/// Import the record of a guest's log folder.
///
/// What:
///     `GuestLogFolder` wraps the host log folder one guest command writes its step logs in;
///     its sibling a bare string would let a caller forget to wrap it.
/// Why:
///     the arm's `host` pull takes the log folder record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestLogFolder } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_options_guest_facts::GuestLogFolder;
/// Import the check that refuses a log lacking an expected line.
///
/// What:
///     `require_markers` refuses a log that misses an expected line;
///     its sibling a substring search anywhere in the log would accept a marker in the wrong place.
/// Why:
///     the pulled unmount log must prove every staging and kill case ran.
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
/// Import the POSIX path joiner for guest paths.
///
/// What:
///     `join_posix` joins path segments with forward slashes regardless of the host's separator;
///     its sibling `std::path::join` would use the host separator inside the guest's POSIX paths.
/// Why:
///     the arm's pulled log path is a guest-side POSIX path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { joinPosix } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;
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
///     each expected marker is pasted into a `grep` line of the arm script.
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
        String::from(
            "if cargo nextest run --release --locked --features test-only-switches --test native_binary --no-capture --no-fail-fast --status-level all --filterset \"test(zfs_unmount_guest)\" > /root/unmount-arm.log 2>&1; then status=0; else status=$?; fi",
        ),
        String::from("tail --lines=60 /root/unmount-arm.log"),
        String::from("test \"$status\" = 0"),
        String::from(
            "if grep --quiet '^SKIPPED' /root/unmount-arm.log; then echo 'the unmount arm returned without running'; exit 1; fi",
        ),
    ];
    for marker in expected_unmount_markers() {
        lines.push(format!(
            "grep --quiet --fixed-strings {} /root/unmount-arm.log",
            shell_quote(marker.as_str())
        ));
    }
    lines.push(String::from(
        "cp /root/unmount-arm.log /mnt/shared/unmount-arm.log",
    ));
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
    let pulled_path: String = join_posix(&[chosen.log_dir.clone(), String::from(ARM_LOG)]);
    let log_folder: GuestLogFolder = GuestLogFolder {
        log_dir: chosen.log_dir.clone(),
    };
    let mut pull_words: Vec<String> = target.backend.mvm_argument_words.clone();
    pull_words.push(String::from("pull"));
    pull_words.push(chosen.name.clone());
    pull_words.push(format!("{}/{}", target.words.guest_shared_folder, ARM_LOG));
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
