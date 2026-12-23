//! What:
//!  Drives plan step 9's holder-scan arms in the guest against the design's layout.
//! Why:
//!  The holder-scan script is shared with its unit control,
//!  and the pulled log must prove every scan arm ran.

/// Import the resolved adoption guest target.
///
/// What:
///     `AdoptionGuestTarget` pairs the backend record with the script words resolved for it;
///     its sibling a bare `GuestBackend` lacks the shared-folder words the pull path reads.
/// Why:
///     the arm's script and pull path read the target's words.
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
///     the holder-scan script needs the guest's shared folder and is started detached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { detachedStep } from './check-guest-adoption-detached.ts';
/// ```
use crate::check_guest_adoption_detached::detached_step;
/// Import the holder-scan arm's fixture constants and markers.
///
/// What:
///     `ARM_TIMEOUT_MILLISECONDS` bounds the arm,
///     `FINISH_MARGIN_MILLISECONDS` the host's extra wait,
///     and `expected_scan_markers` the lines the arm log must hold;
///     their sibling literals here would drift from the adoption fixture.
/// Why:
///     the arm script's bound and the pulled log's markers come from these fixture values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ARM_TIMEOUT_MILLISECONDS, FINISH_MARGIN_MILLISECONDS, expectedScanMarkers } from './check-guest-adoption-fixture.ts';
/// ```
use crate::check_guest_adoption_fixture::{
    ARM_TIMEOUT_MILLISECONDS,
    FINISH_MARGIN_MILLISECONDS,
    expected_scan_markers,
};
/// Import the shared builder of the holder-scan guest script.
///
/// What:
///     `holder_scan_script` builds the holder-scan script the guest and its unit control both run;
///     its sibling writing the script here would let the two drift apart.
/// Why:
///     the arm builds its script from the chosen guest and target words through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { holderScanScript } from './check-guest-adoption-scripts.ts';
/// ```
use crate::check_guest_adoption_scripts::holder_scan_script;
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
///     the arm reads the pulled holder-scan log back through it before judging it.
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
///     the arm's `host` call takes the log folder record.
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
///     the pulled holder-scan log must prove every scan arm ran.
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
///     the arm's script and pull path read the guest name and log folder from it.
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
