//! What:
//!  The root-copy changeover rehearsal over one reboot.
//! Why:
//!  The before half proves the old root copy and changeover steps,
//!  and the after half proves the boot and way back.

use crate::check_guest_checkout_boot_boot::reboot_the_guest;
use crate::check_guest_checkout_boot_changeover_scripts::{
    after_reboot_script,
    before_reboot_script,
};
use crate::check_guest_checkout_boot_constants::{
    EXPECTED_CHANGEOVER_AFTER_MARKERS,
    EXPECTED_CHANGEOVER_BEFORE_MARKERS,
    REBOOT_TIMEOUT_MILLISECONDS,
    owned_markers,
};
use crate::check_guest_checkout_boot_guest_ops::CheckoutBootGuest;
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_script_arm_log::require_markers;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// Run the changeover rehearsal:
/// before the reboot,
/// reboot,
/// and after it.
pub fn the_changeover<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
) -> Result<(), GuestScriptRefusal> {
    let before: String = guest.guest(
        before_reboot_script().as_str(),
        "guest-step19-changeover-before.log",
        REBOOT_TIMEOUT_MILLISECONDS,
    )?;
    require_markers(
        before.as_str(),
        owned_markers(EXPECTED_CHANGEOVER_BEFORE_MARKERS).as_slice(),
        "the pulled changeover-before log",
        "the guest ran the arm without proving the old root copy and the four changeover steps",
    )?;
    reboot_the_guest(guest)?;
    let after: String = guest.guest(
        after_reboot_script().as_str(),
        "guest-step19-changeover-after.log",
        REBOOT_TIMEOUT_MILLISECONDS,
    )?;
    require_markers(
        after.as_str(),
        owned_markers(EXPECTED_CHANGEOVER_AFTER_MARKERS).as_slice(),
        "the pulled changeover-after log",
        "the guest ran the arm without proving the boot after the changeover and the way back",
    )?;
    return Ok(());
}
