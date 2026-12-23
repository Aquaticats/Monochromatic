//! What:
//! the start-probe arm functions that send one guest script each.
//! Why:
//! every arm builds its script from the fixture module and runs it
//! through the shared guest script operation and reviewed adoption binding.

/// What:
///  `AdoptionGuestTarget` pairs one resolved backend record with the backend words the guest script helpers read.
///  Its sibling `GuestBackend` is the backend record alone,
///  without the backend words derived for it.
/// Why:
///  every arm below hands the adopted guest's backend and words to `guest_script`
///  as this one record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AdoptionGuestTarget } from './check-guest-adoption-backend.ts';
/// ```
use crate::check_guest_adoption_backend::AdoptionGuestTarget;
/// What:
///  `guest_script` runs one generated shell script inside the guest through `mvm exec`
///  and answers the text of the log the guest wrote.
///  Its sibling `detached_step` starts a script detached and waits for it to finish.
/// Why:
///  every arm below sends its script synchronously and only reads the returned log text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestScript } from './check-guest-adoption-detached.ts';
/// ```
use crate::check_guest_adoption_detached::guest_script;
/// What:
///  `ARM_TIMEOUT_MILLISECONDS` is the bound one ordinary probe arm may take,
///  and its sibling `LONG_ARM_TIMEOUT_MILLISECONDS` is the longer bound for the kill matrix and timing arms.
///  The log name constants name the guest file each arm writes:
///  `RED_LOG` the red arm,
///  `PROBE_DATASET_LOG` the probe-dataset fixture arm,
///  `GREEN_LOG` the green arm,
///  `NO_CONFIGURATION_LOG` the no-configuration arm,
///  `M1_KEY_LOG` and `M1_READ_WRITE_LOG` the two M1 key controls,
///  `M2_CONTROLS_LOG` the M2 table control,
///  `M3_KILL_LOG` the M3 kill matrix,
///  `M7_SCAN_LOG` the M7 scan arm,
///  `M9_BUSY_LOG` the M9 extra-descriptor refusal,
///  `GATE_SKIP_LOG` the F10 gate-skip arm,
///  and `TIMINGS_LOG` the timing arm.
/// Why:
///  every arm function below passes its own bound and its own log name to `send_script`,
///  so one run's logs stay apart and a hung arm stops at its declared limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ARM_TIMEOUT_MILLISECONDS, LONG_ARM_TIMEOUT_MILLISECONDS, RED_LOG, PROBE_DATASET_LOG, GREEN_LOG, NO_CONFIGURATION_LOG, M1_KEY_LOG, M1_READ_WRITE_LOG, M2_CONTROLS_LOG, M3_KILL_LOG, M7_SCAN_LOG, M9_BUSY_LOG, GATE_SKIP_LOG, TIMINGS_LOG } from './check-guest-start-probe-fixture.ts';
/// ```
use crate::check_guest_start_probe_fixture::{
    ARM_TIMEOUT_MILLISECONDS,
    GATE_SKIP_LOG,
    GREEN_LOG,
    LONG_ARM_TIMEOUT_MILLISECONDS,
    M1_KEY_LOG,
    M1_READ_WRITE_LOG,
    M2_CONTROLS_LOG,
    M3_KILL_LOG,
    M7_SCAN_LOG,
    M9_BUSY_LOG,
    NO_CONFIGURATION_LOG,
    PROBE_DATASET_LOG,
    RED_LOG,
    TIMINGS_LOG,
};
/// What:
///  `red_script` and `probe_dataset_script` build the two fixture scripts:
///  the red arm that requires the mode to be absent before the probe exists,
///  and the arm that creates the probe dataset the other arms read.
/// Why:
///  the red and probe-dataset arms below send exactly these two scripts as their own body.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { probeDatasetScript, redScript } from './check-guest-start-probe-scripts-base.ts';
/// ```
use crate::check_guest_start_probe_scripts_base::{
    probe_dataset_script,
    red_script,
};
/// What:
///  `green_script` builds the green arm script,
///  which asserts every probe measurement claim itself and fails when one is missing.
/// Why:
///  the green arm below sends the one script captured from `green-arm.ts`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { greenScript } from './check-guest-start-probe-scripts-green.ts';
/// ```
use crate::check_guest_start_probe_scripts_green::green_script;
/// What:
///  `m1_key_script` builds the M1 control that reads the encrypted source with its key loaded and unloaded,
///  and its sibling `m1_read_write_script` builds the read-only against read-write superblock control.
/// Why:
///  the two M1 arm functions below send one script each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { m1KeyScript, m1ReadWriteScript } from './check-guest-start-probe-scripts-keys.ts';
/// ```
use crate::check_guest_start_probe_scripts_keys::{
    m1_key_script,
    m1_read_write_script,
};
/// What:
///  `m3_kill_script` builds the kill matrix script,
///  which kills each named hold point's processes and requires an unchanged mount table and a next passing run.
/// Why:
///  the M3 arm below sends this one script with the long arm bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { m3KillScript } from './check-guest-start-probe-scripts-kill.ts';
/// ```
use crate::check_guest_start_probe_scripts_kill::m3_kill_script;
/// What:
///  `no_configuration_script` builds the arm script that proves a missing
///  configuration file passes and a renamed dataset blocks with the setup commands named.
/// Why:
///  the no-configuration arm below sends this one script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { noConfigurationScript } from './check-guest-start-probe-scripts-no-configuration.ts';
/// ```
use crate::check_guest_start_probe_scripts_no_configuration::no_configuration_script;
/// What:
///  `gate_skip_script` builds the F10 arm that checks the gate's skipped record without the device,
///  and its sibling `m9_busy_script` builds the arm that checks the extra descriptor's EBUSY refusal.
/// Why:
///  the gate-skip and M9 arm functions below send one script each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateSkipScript, m9BusyScript } from './check-guest-start-probe-scripts-refusals.ts';
/// ```
use crate::check_guest_start_probe_scripts_refusals::{
    gate_skip_script,
    m9_busy_script,
};
/// What:
///  `m7_scan_script` builds the M7 scan script,
///  which checks the baseline scans,
///  a source held before the run,
///  a late mount during it and a pinned empty mount namespace.
/// Why:
///  the M7 arm below sends this one script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { m7ScanScript } from './check-guest-start-probe-scripts-scan.ts';
/// ```
use crate::check_guest_start_probe_scripts_scan::m7_scan_script;
/// What:
///  `m2_controls_script` builds the M2 control script,
///  which proves the fence sees a deliberate mount and a deliberate write and no idle
///  or read window holds a write.
/// Why:
///  the M2 arm below sends this one script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { m2ControlsScript } from './check-guest-start-probe-scripts-table.ts';
/// ```
use crate::check_guest_start_probe_scripts_table::m2_controls_script;
/// What:
///  `timings_script` builds the timing arm script,
///  which alternates the probe with its disabled control and keeps every round's reading in one guest log.
/// Why:
///  the timing arm below sends this one script with the long arm bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { timingsScript } from './check-guest-start-probe-scripts-timings.ts';
/// ```
use crate::check_guest_start_probe_scripts_timings::timings_script;
/// What:
///  `ProgramRunner` is the injectable runner that starts one program with an argument array and answers how it ended.
///  Its sibling in the same module is the production implementation over the shared program supervisor,
///  which tests replays recorded answers in place of.
/// Why:
///  every arm below is generic over it so a test can call the arm without starting `mvm`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from '@monochromatic-dev/git-policy-cli-container-tests/guest-execution-program-runner';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// What:
///  `GuestChosen` is the host-side identity of one guest run:
///  the guest name it drives and the folder its host logs land in.
///  Its sibling `GuestFacts` adds nothing new,
///  while the wider driver options types carry the whole command line.
/// Why:
///  every arm below needs that name and log folder to send its script and to name its log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from '@monochromatic-dev/git-policy-cli-container-tests/guest-script-chosen-run';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// What:
///  `GuestScriptRefusal` is the one failure type of a guest script step:
///  the sentence it carries and which error class it stands for,
///  `GuestDriverError` or a plain `Error`.
///  Its sibling `GuestScriptRefusalKind` names those two classes alone.
/// Why:
///  every arm below returns this refusal to its caller instead of throwing,
///  so a test can read the sentence and the class.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestScriptRefusal } from '@monochromatic-dev/git-policy-cli-container-tests/guest-script-refusal';
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// Send one generated script to the guest and discard the pulled log text.
fn send_script<Runner: ProgramRunner>(
    runner: &mut Runner,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
    script: &str,
    log: &str,
    timeout_milliseconds: i64,
) -> Result<(), GuestScriptRefusal> {
    let _printed: String = guest_script(
        runner,
        target,
        chosen,
        script,
        log,
        timeout_milliseconds,
    )?;
    return Ok(());
}

/// The red arm,
/// requiring the mode's absence before the probe exists.
pub fn red<Runner: ProgramRunner>(
    runner: &mut Runner,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
) -> Result<(), GuestScriptRefusal> {
    let script: String = red_script();
    return send_script(
        runner,
        target,
        chosen,
        script.as_str(),
        RED_LOG,
        ARM_TIMEOUT_MILLISECONDS,
    );
}

/// The probe-dataset fixture arm.
pub fn probe_dataset_arm<Runner: ProgramRunner>(
    runner: &mut Runner,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
) -> Result<(), GuestScriptRefusal> {
    let script: String = probe_dataset_script();
    return send_script(
        runner,
        target,
        chosen,
        script.as_str(),
        PROBE_DATASET_LOG,
        ARM_TIMEOUT_MILLISECONDS,
    );
}

/// The green arm.
pub fn green<Runner: ProgramRunner>(
    runner: &mut Runner,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
) -> Result<(), GuestScriptRefusal> {
    let script: String = green_script();
    return send_script(
        runner,
        target,
        chosen,
        script.as_str(),
        GREEN_LOG,
        ARM_TIMEOUT_MILLISECONDS,
    );
}

/// The no-configuration arm.
pub fn no_configuration<Runner: ProgramRunner>(
    runner: &mut Runner,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
) -> Result<(), GuestScriptRefusal> {
    let script: String = no_configuration_script();
    return send_script(
        runner,
        target,
        chosen,
        script.as_str(),
        NO_CONFIGURATION_LOG,
        ARM_TIMEOUT_MILLISECONDS,
    );
}

/// The M1 unloaded-key control arm.
pub fn m1_key<Runner: ProgramRunner>(
    runner: &mut Runner,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
) -> Result<(), GuestScriptRefusal> {
    let script: String = m1_key_script();
    return send_script(
        runner,
        target,
        chosen,
        script.as_str(),
        M1_KEY_LOG,
        ARM_TIMEOUT_MILLISECONDS,
    );
}

/// The M1 read-only against read-write control arm.
pub fn m1_read_write<Runner: ProgramRunner>(
    runner: &mut Runner,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
) -> Result<(), GuestScriptRefusal> {
    let script: String = m1_read_write_script();
    return send_script(
        runner,
        target,
        chosen,
        script.as_str(),
        M1_READ_WRITE_LOG,
        ARM_TIMEOUT_MILLISECONDS,
    );
}

/// The M2 table and transaction-group control arm.
pub fn m2_controls<Runner: ProgramRunner>(
    runner: &mut Runner,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
) -> Result<(), GuestScriptRefusal> {
    let script: String = m2_controls_script();
    return send_script(
        runner,
        target,
        chosen,
        script.as_str(),
        M2_CONTROLS_LOG,
        ARM_TIMEOUT_MILLISECONDS,
    );
}

/// The M3 kill matrix arm.
pub fn m3_kill<Runner: ProgramRunner>(
    runner: &mut Runner,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
) -> Result<(), GuestScriptRefusal> {
    let script: String = m3_kill_script();
    return send_script(
        runner,
        target,
        chosen,
        script.as_str(),
        M3_KILL_LOG,
        LONG_ARM_TIMEOUT_MILLISECONDS,
    );
}

/// The M7 scan arm.
pub fn m7_scan<Runner: ProgramRunner>(
    runner: &mut Runner,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
) -> Result<(), GuestScriptRefusal> {
    let script: String = m7_scan_script();
    return send_script(
        runner,
        target,
        chosen,
        script.as_str(),
        M7_SCAN_LOG,
        ARM_TIMEOUT_MILLISECONDS,
    );
}

/// The M9 extra-descriptor refusal arm.
pub fn m9_busy<Runner: ProgramRunner>(
    runner: &mut Runner,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
) -> Result<(), GuestScriptRefusal> {
    let script: String = m9_busy_script();
    return send_script(
        runner,
        target,
        chosen,
        script.as_str(),
        M9_BUSY_LOG,
        ARM_TIMEOUT_MILLISECONDS,
    );
}

/// The F10 gate-skip arm.
pub fn gate_skip<Runner: ProgramRunner>(
    runner: &mut Runner,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
) -> Result<(), GuestScriptRefusal> {
    let script: String = gate_skip_script();
    return send_script(
        runner,
        target,
        chosen,
        script.as_str(),
        GATE_SKIP_LOG,
        ARM_TIMEOUT_MILLISECONDS,
    );
}

/// The timing arm.
pub fn timings<Runner: ProgramRunner>(
    runner: &mut Runner,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
) -> Result<(), GuestScriptRefusal> {
    let script: String = timings_script();
    return send_script(
        runner,
        target,
        chosen,
        script.as_str(),
        TIMINGS_LOG,
        LONG_ARM_TIMEOUT_MILLISECONDS,
    );
}
