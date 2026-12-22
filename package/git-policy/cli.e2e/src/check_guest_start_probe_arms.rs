//! What:
//! the start-probe arm functions that send one guest script each.
//! Why:
//! every arm builds its script from the fixture module and runs it
//! through the shared guest script operation and reviewed adoption binding.

use crate::check_guest_adoption_backend::AdoptionGuestTarget;
use crate::check_guest_adoption_detached::guest_script;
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
use crate::check_guest_start_probe_scripts_base::{
    probe_dataset_script,
    red_script,
};
use crate::check_guest_start_probe_scripts_green::green_script;
use crate::check_guest_start_probe_scripts_keys::{
    m1_key_script,
    m1_read_write_script,
};
use crate::check_guest_start_probe_scripts_kill::m3_kill_script;
use crate::check_guest_start_probe_scripts_no_configuration::no_configuration_script;
use crate::check_guest_start_probe_scripts_refusals::{
    gate_skip_script,
    m9_busy_script,
};
use crate::check_guest_start_probe_scripts_scan::m7_scan_script;
use crate::check_guest_start_probe_scripts_table::m2_controls_script;
use crate::check_guest_start_probe_scripts_timings::timings_script;
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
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
