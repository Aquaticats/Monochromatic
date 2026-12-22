//! What:
//!  The step 19 arms other than the boot,
//!  changeover,
//!  migration and shutdown sequences:
//!  units,
//!  refusals,
//!  immutable entry,
//!  snapdir,
//!  enclosed unit,
//!  refused removal,
//!  built removal and claim owner.
//! Why:
//!  Each arm runs its captured script or library test and judges its marker
//!  lines through one shared checker.

use crate::check_guest_checkout_boot_arm_scripts::{
    refusals_script,
    snapdir_script,
    underlay_environment,
    underlay_prelude_script,
    units_environment,
};
use crate::check_guest_checkout_boot_boot::{
    install_the_plan,
    remove_the_plan,
};
use crate::check_guest_checkout_boot_constants::{
    ARM_TIMEOUT_MILLISECONDS,
    BOOT_TEST,
    EXPECTED_SNAPDIR_MARKERS,
    EXPECTED_UNDERLAY_MARKERS,
    EXPECTED_UNIT_MARKERS,
    UNDERLAY_TEST,
    owned_markers,
};
use crate::check_guest_checkout_boot_guest_ops::CheckoutBootGuest;
use crate::check_guest_checkout_boot_guest_test_arms::{
    BUILT_REMOVAL_MARKER,
    CLAIM_OWNER_TEST,
    ENCLOSED_UNIT_MARKER,
    ENCLOSED_UNIT_TEST,
    REFUSED_REMOVAL_MARKERS,
    REFUSED_REMOVAL_TESTS,
    built_removal_script,
    enclosed_unit_script,
    refused_removal_script,
};
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_script_arm_log::{
    holds_line_starting_with,
    require_markers,
};
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

fn require_static_markers(
    text: &str,
    markers: &[&str],
    subject: &str,
    because: &str,
) -> Result<(), GuestScriptRefusal> {
    return require_markers(text, owned_markers(markers).as_slice(), subject, because);
}

/// The units arm:
/// the plan written,
/// parsed and read back from the manager.
pub fn the_units_read_back<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
) -> Result<String, GuestScriptRefusal> {
    let pulled: String = guest.run_one_guest_test(
        BOOT_TEST,
        units_environment().as_slice(),
        "guest-step19-units.log",
        ARM_TIMEOUT_MILLISECONDS,
    )?;
    require_static_markers(
        pulled.as_str(),
        EXPECTED_UNIT_MARKERS,
        "the pulled units log",
        "the guest ran the arm without proving what it is named for",
    )?;
    return Ok(pulled);
}

/// The two offline-verifier refusals that changed the units arm.
pub fn the_refusals<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
) -> Result<String, GuestScriptRefusal> {
    let _installed: String = install_the_plan(guest)?;
    let pulled: String = guest.guest(
        refusals_script().as_str(),
        "guest-step19-refusals.log",
        ARM_TIMEOUT_MILLISECONDS,
    )?;
    let _removed: String = remove_the_plan(guest)?;
    return Ok(pulled);
}

/// The immutable covered-entry arm.
pub fn the_immutable_entry<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
) -> Result<String, GuestScriptRefusal> {
    let _prelude: String = guest.guest(
        underlay_prelude_script().as_str(),
        "guest-step19-underlay-prelude.log",
        300_000,
    )?;
    let pulled: String = guest.run_one_guest_test(
        UNDERLAY_TEST,
        underlay_environment().as_slice(),
        "guest-step19-underlay.log",
        ARM_TIMEOUT_MILLISECONDS,
    )?;
    require_static_markers(
        pulled.as_str(),
        EXPECTED_UNDERLAY_MARKERS,
        "the pulled immutable entry log",
        "the guest ran the arm without reading a real immutable folder",
    )?;
    return Ok(pulled);
}

/// The snapdir value and inheritance arm.
pub fn the_snapdir_inheritance<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
) -> Result<String, GuestScriptRefusal> {
    let pulled: String = guest.guest(
        snapdir_script().as_str(),
        "guest-step19-snapdir.log",
        ARM_TIMEOUT_MILLISECONDS,
    )?;
    require_static_markers(
        pulled.as_str(),
        EXPECTED_SNAPDIR_MARKERS,
        "the pulled snapdir log",
        "the guest ran the arm without setting the value or reading an inheritance",
    )?;
    return Ok(pulled);
}

/// The enclosed-unit arm.
pub fn the_enclosed_unit_arm<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
) -> Result<String, GuestScriptRefusal> {
    let hostname: String = guest
        .target
        .words
        .hostname_of(guest.chosen.name.as_str());
    let pulled: String = guest.guest(
        enclosed_unit_script(hostname.as_str()).as_str(),
        "guest-step19-enclosed-unit.log",
        ARM_TIMEOUT_MILLISECONDS,
    )?;
    if holds_line_starting_with(pulled.as_str(), "SKIPPED") {
        return Err(GuestScriptRefusal::guest_driver(String::from(
            "the pulled enclosed-unit log holds a SKIPPED line, so the arm did not run",
        )));
    }
    if !pulled.contains(ENCLOSED_UNIT_TEST) {
        return Err(GuestScriptRefusal::guest_driver(format!(
            "the pulled enclosed-unit log lacks the test {ENCLOSED_UNIT_TEST}"
        )));
    }
    require_static_markers(
        pulled.as_str(),
        &[ENCLOSED_UNIT_MARKER],
        "the pulled enclosed-unit log",
        "the guest ran the arm without removing the worktree while the enclosed unit held its copy",
    )?;
    return Ok(pulled);
}

/// The refused-removal arm.
pub fn the_refused_removal_arm<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
) -> Result<String, GuestScriptRefusal> {
    let hostname: String = guest
        .target
        .words
        .hostname_of(guest.chosen.name.as_str());
    let pulled: String = guest.guest(
        refused_removal_script(hostname.as_str()).as_str(),
        "guest-step19-refused-removal.log",
        ARM_TIMEOUT_MILLISECONDS,
    )?;
    if holds_line_starting_with(pulled.as_str(), "SKIPPED") {
        return Err(GuestScriptRefusal::guest_driver(String::from(
            "the pulled refused-removal log holds a SKIPPED line, so the arms did not run",
        )));
    }
    for test in REFUSED_REMOVAL_TESTS {
        if !pulled.contains(test) {
            return Err(GuestScriptRefusal::guest_driver(format!(
                "the pulled refused-removal log lacks the test {test}"
            )));
        }
    }
    require_static_markers(
        pulled.as_str(),
        REFUSED_REMOVAL_MARKERS,
        "the pulled refused-removal log",
        "the guest ran the arms without leaving the worktree mounted or reversing the killed removal",
    )?;
    return Ok(pulled);
}

/// The real-pool removal arm through root's installed copy.
pub fn the_built_removal_arm<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
) -> Result<String, GuestScriptRefusal> {
    let pulled: String = guest.guest(
        built_removal_script().as_str(),
        "guest-step19-built-removal.log",
        ARM_TIMEOUT_MILLISECONDS,
    )?;
    require_static_markers(
        pulled.as_str(),
        &[BUILT_REMOVAL_MARKER],
        "the pulled built-removal log",
        "the removal through root's installed copy did not finish with the clone gone and the slot unmounted",
    )?;
    return Ok(pulled);
}

/// The account-owned-claim control.
pub fn the_claim_owner_control<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
) -> Result<String, GuestScriptRefusal> {
    return guest.run_one_guest_test(
        CLAIM_OWNER_TEST,
        &[],
        "guest-step19-claim-owner.log",
        ARM_TIMEOUT_MILLISECONDS,
    );
}
