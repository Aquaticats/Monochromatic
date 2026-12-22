//! What:
//!  The layout step that lays the design's datasets and provider units.
//! Why:
//!  The first arms run after this guest script has built the layout.

use crate::check_guest_checkout_boot_guest_ops::CheckoutBootGuest;
use crate::check_guest_checkout_boot_layout_scripts::guest_layout_script;
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// Run the guest layout script.
pub fn guest_layout<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
) -> Result<String, GuestScriptRefusal> {
    return guest.guest(
        guest_layout_script().as_str(),
        "guest-step19-layout.log",
        600_000,
    );
}
