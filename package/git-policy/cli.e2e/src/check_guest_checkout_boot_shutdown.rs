//! What:
//!  The shutdown stop-line arm and its holder cleanup.
//! Why:
//!  The scene is built,
//!  the guest reboots,
//!  and the reading judges the previous boot's stop line and holder end.

use crate::check_guest_checkout_boot_boot::{
    install_the_plan,
    reboot_the_guest,
};
use crate::check_guest_checkout_boot_build::{
    build_in_guest,
    install_the_program,
};
use crate::check_guest_checkout_boot_constants::{
    ARM_TIMEOUT_MILLISECONDS,
    REBOOT_TIMEOUT_MILLISECONDS,
    RELEASE_BINARY,
    owned_markers,
};
use crate::check_guest_checkout_boot_guest_ops::CheckoutBootGuest;
use crate::check_guest_checkout_boot_guest_test_arms::{
    STOP_READING_MARKERS,
    STOP_SCENE_MARKERS,
    end_holder_script,
    stop_phase_script,
};
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_script_arm_log::{
    holds_line_starting_with,
    require_markers,
};
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// End the holder the arm started,
/// wherever the run stopped.
pub fn end_the_holder<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
) -> Result<String, GuestScriptRefusal> {
    return guest.guest(
        end_holder_script().as_str(),
        "guest-step19-stop-holder-end.log",
        REBOOT_TIMEOUT_MILLISECONDS,
    );
}

fn run_the_phase<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
    phase: &str,
) -> Result<String, GuestScriptRefusal> {
    let log: String = format!("guest-step19-stop-{phase}.log");
    let hostname: String = guest
        .target
        .words
        .hostname_of(guest.chosen.name.as_str());
    let pulled: String = guest.guest(
        stop_phase_script(hostname.as_str(), phase).as_str(),
        log.as_str(),
        ARM_TIMEOUT_MILLISECONDS,
    )?;
    if holds_line_starting_with(pulled.as_str(), "SKIPPED") {
        return Err(GuestScriptRefusal::guest_driver(format!(
            "the pulled {phase} log holds a SKIPPED line, so the arm did not run"
        )));
    }
    let markers = if phase == "scene" {
        STOP_SCENE_MARKERS
    } else {
        STOP_READING_MARKERS
    };
    require_markers(
        pulled.as_str(),
        owned_markers(markers).as_slice(),
        format!("the pulled {phase} log").as_str(),
        "the guest ran the arm without performing the claim that line is named for",
    )?;
    return Ok(pulled);
}

/// Build the scene,
/// reboot,
/// and read the previous boot's stop line.
pub fn the_stops_pass_in_a_real_shutdown<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
) -> Result<String, GuestScriptRefusal> {
    let outcome: Result<String, GuestScriptRefusal> = (|| {
        let _built: String = build_in_guest(guest, false)?;
        let _installed: String = install_the_program(guest, RELEASE_BINARY)?;
        let _plan: String = install_the_plan(guest)?;
        reboot_the_guest(guest)?;
        let _scene: String = run_the_phase(guest, "scene")?;
        reboot_the_guest(guest)?;
        return run_the_phase(guest, "reading");
    })();
    let holder_result = end_the_holder(guest);
    return match outcome {
        Ok(reading) => {
            let _ended: String = holder_result?;
            Ok(reading)
        }
        Err(error) => {
            let _ended = holder_result;
            Err(error)
        }
    };
}
