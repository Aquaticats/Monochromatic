//! What:
//!  Runs the root modes' adoption,
//!  store and killed-writer controls inside the guest.
//! Why:
//!  This is the adoption arm of the TypeScript driver,
//!  judged by its own markers
//!  and by the absence of a skip line.

/// Import the resolved backend record this arm's script words are read from.
///
/// What:
///     `AdoptionGuestTarget` pairs the backend record with the script words resolved for it;
///     its sibling a bare `GuestBackend` lacks the hostname words the arm script exports.
/// Why:
///     the arm script exports the guest's hostname through the target's words.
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
///     their sibling `guest_script` would hold the host command open for the arm's whole runtime.
/// Why:
///     the adoption arm runs as a detached step and its log is pulled after the step ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { detachedStep, pullLog } from './check-guest-adoption-detached.ts';
/// ```
use crate::check_guest_adoption_detached::{
    detached_step,
    pull_log,
};
/// Import the adoption fixture constants and expected marker lines.
///
/// What:
///     `ADOPTION_GUEST_VARIABLE` is the variable the adoption test reads,
///     `ARM_TIMEOUT_MILLISECONDS` the arm's own bound,
///     `CRATE_DIRECTORY` where the crate is unpacked in the guest,
///     `FINISH_MARGIN_MILLISECONDS` the host's extra wait,
///     and `expected_markers` the lines the arm log must hold;
///     their sibling literals here would drift from the fixture the other arms read.
/// Why:
///     the script exports the variable from the crate folder
///     and the pulled log is judged by those markers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///   ADOPTION_GUEST_VARIABLE, ARM_TIMEOUT_MILLISECONDS, CRATE_DIRECTORY, expectedMarkers,
/// } from './check-guest-adoption-fixture.ts';
/// ```
use crate::check_guest_adoption_fixture::{
    ADOPTION_GUEST_VARIABLE,
    ARM_TIMEOUT_MILLISECONDS,
    CRATE_DIRECTORY,
    FINISH_MARGIN_MILLISECONDS,
    expected_markers,
};
/// Import the injectable process boundary the guest commands run through.
///
/// What:
///     `ProgramRunner` is the trait whose real implementation starts host processes and whose fake records them;
///     its sibling calling the operating system directly would make the arm untestable without a guest.
/// Why:
///     the arm's step commands are passed a runner so tests can replay a captured script without a guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the two checks the pulled arm log is judged by.
///
/// What:
///     `holds_line_starting_with` says whether any line starts with a given word,
///     and `require_markers` refuses a log that lacks an expected line;
///     their sibling a substring search anywhere in the log would accept a marker in the wrong place.
/// Why:
///     the arm log must hold its markers and must not hold a `SKIPPED` line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { holdsLineStartingWith, requireMarkers } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_arm_log::{
    holds_line_starting_with,
    require_markers,
};
/// Import the record of the guest name and log folder this run chose.
///
/// What:
///     `GuestChosen` holds the guest's name and the folder its host logs go in;
///     its sibling passing the two strings separately would let them drift apart.
/// Why:
///     the arm's guest commands read the guest name and log folder from it.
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
///     each expected marker is pasted into a `grep` line of the guest script.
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
    lines.push(String::from(
        "cp /root/adoption-arm.log /mnt/shared/adoption-arm.log",
    ));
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
