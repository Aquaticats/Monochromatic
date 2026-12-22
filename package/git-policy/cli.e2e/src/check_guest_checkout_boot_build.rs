//! What:
//!  The checkout boot driver's build,
//!  install and record steps.
//! Why:
//!  The release binary and library test harness build detached from one pushed
//!  snapshot,
//!  and the installed handler records the checkout before the arms run.

use crate::check_guest_checkout_boot_build_scripts::{
    BUILD_LOG,
    build_guest_script,
    harness_guest_script,
};
use crate::check_guest_checkout_boot_constants::{
    CRATE_BUILD_TIMEOUT_MILLISECONDS,
    FINISH_MARGIN_MILLISECONDS,
    RELEASE_BINARY,
};
use crate::check_guest_checkout_boot_guest_ops::CheckoutBootGuest;
use crate::check_guest_checkout_boot_layout_scripts::{
    install_the_program_script,
    record_the_checkout_script,
};
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// Push this checkout and build the release binary and test targets.
pub fn build_in_guest<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
    fresh: bool,
) -> Result<String, GuestScriptRefusal> {
    guest.push_snapshot()?;
    return guest.detached(
        build_guest_script(fresh).as_str(),
        BUILD_LOG,
        CRATE_BUILD_TIMEOUT_MILLISECONDS,
        CRATE_BUILD_TIMEOUT_MILLISECONDS + FINISH_MARGIN_MILLISECONDS,
    );
}

/// Build only the library test harness over the tree the last build left.
pub fn harness_in_guest<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
) -> Result<String, GuestScriptRefusal> {
    guest.push_snapshot()?;
    return guest.detached(
        harness_guest_script().as_str(),
        "guest-step19-harness.log",
        CRATE_BUILD_TIMEOUT_MILLISECONDS,
        CRATE_BUILD_TIMEOUT_MILLISECONDS + FINISH_MARGIN_MILLISECONDS,
    );
}

/// Install the built release at the root-owned path every unit names.
pub fn install_the_program<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
    release_binary: &str,
) -> Result<String, GuestScriptRefusal> {
    return guest.guest(
        install_the_program_script(release_binary).as_str(),
        "guest-step19-program.log",
        300_000,
    );
}

/// Record the checkout with the wrapper's own root mode.
pub fn record_the_checkout<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
) -> Result<(), GuestScriptRefusal> {
    let _pulled: String = guest.guest(
        record_the_checkout_script().as_str(),
        "guest-step19-record-checkout.log",
        300_000,
    )?;
    return Ok(());
}

/// Build,
/// install the release and record the checkout.
pub fn build_and_install<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
) -> Result<(), GuestScriptRefusal> {
    let _built: String = build_in_guest(guest, true)?;
    let _installed: String = install_the_program(guest, RELEASE_BINARY)?;
    return record_the_checkout(guest);
}
