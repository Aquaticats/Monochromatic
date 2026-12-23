//! What:
//!  The checkout boot driver's build,
//!  install and record steps.
//! Why:
//!  The release binary and library test harness build detached from one pushed snapshot,
//!  and the installed handler records the checkout before the arms run.

/// Import the two guest build scripts and the log name the first writes.
/// What:
///     `BUILD_LOG` is the log name `guest-step19-build.log` the build's detached step is recorded under;
///     `build_guest_script(fresh)` is the shell text that unpacks the pushed snapshot into the guest's crate directory,
///     ensures the swap file and builds the release binary and both test targets,
///     removing the crate directory first when `fresh` is true;
///     `harness_guest_script` unpacks the same snapshot and builds only the library test harness.
/// Why:
///     The build step and the harness step each push the snapshot and run one of these scripts detached,
///     so this file needs the script text and the log name together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildGuestScript, buildLog, harnessGuestScript } from './build.ts';
/// ```
use crate::check_guest_checkout_boot_build_scripts::{
    BUILD_LOG,
    build_guest_script,
    harness_guest_script,
};
/// Import the guest build's time bounds and installed binary path.
/// What:
///     `CRATE_BUILD_TIMEOUT_MILLISECONDS` is 5,400,000 milliseconds,
///     the bound the guest's build may take;
///     `FINISH_MARGIN_MILLISECONDS` is 180,000 milliseconds the host gives a detached script past its own bound;
///     `RELEASE_BINARY` is the release binary's path inside the guest's build.
/// Why:
///     The detached build and harness steps pass the build bound and the added finish margin to `detached`,
///     and `build_and_install` names the built binary by its constant path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { crateBuildTimeoutMilliseconds, finishMarginMilliseconds, releaseBinary } from './fixture.ts';
/// ```
use crate::check_guest_checkout_boot_constants::{
    CRATE_BUILD_TIMEOUT_MILLISECONDS,
    FINISH_MARGIN_MILLISECONDS,
    RELEASE_BINARY,
};
/// Import the shared handle of one checkout boot guest run.
/// What:
///     `CheckoutBootGuest` holds the runner,
///     the backend target,
///     the chosen guest name and log folder,
///     and the reporter;
///     its `push_snapshot` pushes the checkout,
///     `detached` runs a long script detached under a bound and a finish margin,
///     and `guest` runs one script and returns its log.
/// Why:
///     The build and install steps here run through that handle,
///     so the pushed snapshot and the logs land where the driver configured them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestFacts } from '../../bin/mvm-guest-guest-facts.ts';
/// ```
use crate::check_guest_checkout_boot_guest_ops::CheckoutBootGuest;
/// Import the install and checkout-record scripts.
/// What:
///     `install_the_program_script(release_binary)` is the shell text that copies the built release to the root-owned path every unit line names;
///     `record_the_checkout_script` is the shell text that runs the wrapper's own root mode to write the checkout record.
/// Why:
///     The install step and the record step run these scripts through the guest handle,
///     and the record step discards the pulled log because the record's own file is the evidence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { installTheProgramScript, recordTheCheckoutScript } from './layout.ts';
/// ```
use crate::check_guest_checkout_boot_layout_scripts::{
    install_the_program_script,
    record_the_checkout_script,
};
/// Import the injectable program boundary every guest command runs through.
/// What:
///     `ProgramRunner` is the trait a guest runner implements to run one step with both streams in its log,
///     run a quiet step and run a host query;
///     a production runner starts real `mvm`,
///     and a stand-in records the commands instead.
/// Why:
///     Every step here is generic in `Runner: ProgramRunner` so tests pass a recording stand-in and run no guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from '../../bin/mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the typed refusal the guest helpers return.
/// What:
///     `GuestScriptRefusal` keeps the original error class,
///     `GuestDriverError` or a plain `Error`,
///     beside the exact sentence a person reads.
/// Why:
///     Every step here answers `Result<_, GuestScriptRefusal>`,
///     so a failed push,
///     detached script or install reaches the caller with the class and words the ported tests assert.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new GuestDriverError('the pushed snapshot could not be started: ...');
/// ```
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
